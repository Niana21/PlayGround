//! Deterministic two-pointer ownership. Bevy supplies stable touch IDs, not indices.
use bevy::{input::touch::TouchPhase, prelude::*};
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    pub centers: [Vec2; 2],
    pub radius: f32,
}
impl Layout {
    pub fn new(size: Vec2, insets: [f32; 4]) -> Self {
        let [l, t, r, b] = insets;
        let width = (size.x - l - r).max(100.);
        let height = (size.y - t - b).max(100.);
        let radius = (height * 0.17).clamp(42., 74.).min(width * 0.18);
        let y = (size.y - b - radius - 22.).max(t + radius + 80.);
        Self {
            centers: [
                Vec2::new(l + radius + 26., y),
                Vec2::new(size.x - r - radius - 26., y),
            ],
            radius,
        }
    }
    pub fn hit(&self, p: Vec2) -> Option<usize> {
        (0..2).find(|&i| p.distance(self.centers[i]) <= self.radius * 1.28)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Signal {
    pub axis: f32,
    pub thrust: bool,
    pub jump: bool,
    pub aim: Option<Vec2>,
    pub fire: bool,
}
#[derive(Resource)]
pub(super) struct TwinSticks {
    pub layout: Layout,
    owners: [Option<u64>; 2],
    pub displacement: [Vec2; 2],
    active: BTreeSet<u64>,
    enabled: bool,
    blocked: bool,
    thrust: bool,
    fire: bool,
    jump: bool,
}
impl Default for TwinSticks {
    fn default() -> Self {
        Self {
            layout: Layout::new(Vec2::new(1280., 720.), [0.; 4]),
            owners: [None; 2],
            displacement: [Vec2::ZERO; 2],
            active: BTreeSet::new(),
            enabled: false,
            blocked: true,
            thrust: false,
            fire: false,
            jump: false,
        }
    }
}
fn radial(v: Vec2) -> Vec2 {
    let length = v.length();
    if !length.is_finite() || length <= 0.18 {
        return Vec2::ZERO;
    }
    v / length * ((length.min(1.) - 0.18) / 0.82)
}
impl TwinSticks {
    fn reset(&mut self) {
        self.owners = [None; 2];
        self.displacement = [Vec2::ZERO; 2];
        self.thrust = false;
        self.fire = false;
        self.jump = false;
    }
    pub fn cancel_all(&mut self) {
        self.reset();
        self.active.clear();
        self.blocked = true;
    }
    pub fn configure(&mut self, layout: Layout, enabled: bool) {
        if layout != self.layout || !enabled {
            self.reset();
            self.blocked = true;
        }
        self.layout = layout;
        self.enabled = enabled;
        if enabled && self.active.is_empty() {
            self.blocked = false;
        }
    }
    pub fn feed(&mut self, id: u64, phase: TouchPhase, p: Vec2) {
        match phase {
            TouchPhase::Started => {
                // Duplicate starts cannot give one pointer ownership of both sticks.
                if !self.active.insert(id) {
                    return;
                }
                if !self.enabled || self.blocked || !p.is_finite() {
                    return;
                }
                if let Some(i) = self.layout.hit(p)
                    && self.owners[i].is_none()
                {
                    self.owners[i] = Some(id);
                    self.move_owner(i, p);
                }
            }
            TouchPhase::Moved => {
                if let Some(i) = self.owners.iter().position(|owner| *owner == Some(id)) {
                    self.move_owner(i, p);
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                self.active.remove(&id);
                if let Some(i) = self.owners.iter().position(|owner| *owner == Some(id)) {
                    self.owners[i] = None;
                    self.displacement[i] = Vec2::ZERO;
                    if i == 0 {
                        self.thrust = false;
                        self.jump = false;
                    } else {
                        self.fire = false;
                    }
                }
                if self.enabled && self.active.is_empty() {
                    self.blocked = false;
                }
            }
        }
    }
    fn move_owner(&mut self, i: usize, p: Vec2) {
        if !p.is_finite() {
            return;
        }
        self.displacement[i] =
            ((p - self.layout.centers[i]) / self.layout.radius).clamp_length_max(1.);
        if i == 0 {
            let up = -self.displacement[0].y;
            let on = up > if self.thrust { 0.24 } else { 0.40 };
            self.jump |= on && !self.thrust;
            self.thrust = on;
        } else {
            self.fire = self.displacement[1].length() > if self.fire { 0.22 } else { 0.32 };
        }
    }
    pub fn firing(&self) -> bool {
        self.fire
    }
    pub fn owned(&self, i: usize) -> bool {
        self.owners[i].is_some()
    }
    pub fn signal(&mut self) -> Signal {
        let movement = radial(self.displacement[0]);
        let aim = radial(self.displacement[1]);
        let jump = std::mem::take(&mut self.jump);
        Signal {
            axis: movement.x,
            thrust: self.thrust,
            jump,
            aim: if self.fire && aim.length_squared() > 0. {
                Some(aim.normalize())
            } else {
                None
            },
            fire: self.fire,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pad() -> TwinSticks {
        let mut p = TwinSticks::default();
        p.configure(p.layout, true);
        p
    }
    fn start(p: &mut TwinSticks, id: u64, i: usize, delta: Vec2) {
        let c = p.layout.centers[i];
        let r = p.layout.radius;
        p.feed(id, TouchPhase::Started, c);
        p.feed(id, TouchPhase::Moved, c + delta * r);
    }
    #[test]
    fn independent_two_fingers_and_reversed_order() {
        for order in [[0, 1], [1, 0]] {
            let mut p = pad();
            for i in order {
                start(
                    &mut p,
                    100 + i as u64,
                    i,
                    if i == 0 {
                        Vec2::new(-0.7, -0.7)
                    } else {
                        Vec2::new(0.8, 0.4)
                    },
                );
            }
            let s = p.signal();
            assert!(s.axis < -0.5 && s.thrust && s.jump && s.fire);
            assert!(s.aim.unwrap().x > 0.8);
            assert!(!p.signal().jump);
        }
    }
    #[test]
    fn deadzone_taps_never_fire() {
        let mut p = pad();
        start(&mut p, 1, 1, Vec2::new(0.17, 0.));
        assert!(!p.signal().fire);
        p.feed(1, TouchPhase::Ended, p.layout.centers[1]);
        assert!(!p.signal().fire);
    }
    #[test]
    fn fire_hysteresis_stops_on_release() {
        let mut p = pad();
        start(&mut p, 9, 1, Vec2::new(0.4, 0.));
        let c = p.layout.centers[1];
        let r = p.layout.radius;
        assert!(p.signal().fire);
        p.feed(9, TouchPhase::Moved, c + Vec2::new(r * 0.25, 0.));
        assert!(p.signal().fire);
        p.feed(9, TouchPhase::Moved, c + Vec2::new(r * 0.20, 0.));
        assert!(!p.signal().fire);
    }
    #[test]
    fn crossing_midline_never_switches_roles() {
        let mut p = pad();
        start(&mut p, 1, 0, Vec2::ZERO);
        p.feed(1, TouchPhase::Moved, p.layout.centers[1]);
        assert!(p.owned(0) && !p.owned(1));
        assert!(!p.signal().fire);
    }
    #[test]
    fn third_finger_does_not_steal() {
        let mut p = pad();
        start(&mut p, 1, 0, Vec2::X);
        start(&mut p, 2, 1, Vec2::X);
        start(&mut p, 3, 1, -Vec2::X);
        assert!(p.signal().aim.unwrap().x > 0.99);
        p.feed(3, TouchPhase::Ended, Vec2::ZERO);
        assert!(p.signal().fire);
    }
    #[test]
    fn cancellation_is_independent() {
        let mut p = pad();
        start(&mut p, 1, 0, Vec2::X);
        start(&mut p, 2, 1, Vec2::X);
        p.feed(2, TouchPhase::Canceled, Vec2::ZERO);
        let s = p.signal();
        assert!(s.axis > 0.99 && !s.fire);
        p.feed(1, TouchPhase::Canceled, Vec2::ZERO);
        assert_eq!(p.signal().axis, 0.);
    }
    #[test]
    fn pause_requires_all_old_fingers_up() {
        let mut p = pad();
        start(&mut p, 2, 1, Vec2::X);
        p.configure(p.layout, false);
        p.configure(p.layout, true);
        p.feed(2, TouchPhase::Moved, p.layout.centers[1] + Vec2::X * 70.);
        assert!(!p.signal().fire);
        p.feed(2, TouchPhase::Ended, Vec2::ZERO);
        start(&mut p, 3, 1, Vec2::X);
        assert!(p.signal().fire);
    }
    #[test]
    fn resize_and_insets_cancel() {
        let mut p = pad();
        start(&mut p, 1, 0, Vec2::X);
        let l = Layout::new(Vec2::new(900., 420.), [40., 20., 30., 25.]);
        p.configure(l, true);
        assert_eq!(p.signal().axis, 0.);
        assert!(!p.owned(0));
        assert!(l.centers[0].x - l.radius > 40.);
        assert!(l.centers[1].x + l.radius < 870.);
        assert!(l.centers[0].y + l.radius < 395.);
    }
    #[test]
    fn nonfinite_and_duplicate_ids_are_safe() {
        let mut p = pad();
        start(&mut p, 1, 0, Vec2::X);
        p.feed(1, TouchPhase::Started, p.layout.centers[1]);
        p.feed(1, TouchPhase::Moved, Vec2::splat(f32::NAN));
        assert!(!p.owned(1));
        assert!(p.signal().axis.is_finite());
    }
    #[test]
    fn focus_cancellation_does_not_require_missing_os_up_event() {
        let mut p = pad();
        start(&mut p, 17, 1, Vec2::X);
        p.cancel_all();
        p.configure(p.layout, true);
        p.feed(17, TouchPhase::Moved, p.layout.centers[1] + Vec2::X * 70.);
        assert!(!p.signal().fire);
        start(&mut p, 91, 1, Vec2::X);
        assert!(p.signal().fire);
    }
    #[test]
    fn menu_and_outside_touches_do_not_arm() {
        let mut p = pad();
        p.feed(1, TouchPhase::Started, Vec2::new(800., 40.));
        assert!(!p.owned(0) && !p.owned(1));
        p.configure(p.layout, false);
        start(&mut p, 2, 1, Vec2::X);
        assert!(!p.signal().fire);
    }
}
