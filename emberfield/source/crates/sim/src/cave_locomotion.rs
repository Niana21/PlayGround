//! Conservative four-cell walking curb assist. Never a jump, wall mantle or
//! collision bypass: the full body is swept up, across and down to support.
use super::*;
pub const CURB: i32 = 4;
impl Cave {
    /// Loose sand or newly sleeping timber may occupy the previous pose.
    /// Minimum bounded translation only; never edits terrain or crosses a wall.
    pub(super) fn recover_overlap(&mut self) {
        if !self.blocked(self.pos) {
            return;
        }
        for distance in 1..=6 {
            for delta in [
                V2::new(0., -distance as f32),
                V2::new(-(distance as f32), 0.),
                V2::new(distance as f32, 0.),
            ] {
                if delta.x.abs() > 3. {
                    continue;
                }
                let at = self.pos + delta;
                if !self.blocked(at) {
                    self.pos = at;
                    if delta.y < 0. {
                        self.vel.y = self.vel.y.min(0.);
                    }
                    return;
                }
            }
        }
    }
    pub(super) fn walk_curb(&self, next: V2) -> Option<V2> {
        if self.vel.y < -0.1 || !self.grounded || (next.x - self.pos.x).abs() > 0.5 {
            return None;
        }
        for up in 1..=CURB {
            let lifted = self.pos + V2::new(0., -(up as f32));
            let across = V2::new(next.x, lifted.y);
            let clear = (1..=up * 4)
                .all(|k| !self.blocked(self.pos + V2::new(0., -k as f32 * 0.25)))
                && !self.blocked(across);
            if clear && self.blocked(across + V2::new(0., 1.1)) {
                return Some(across);
            }
        }
        None
    }
    pub(super) fn walk_snap(&mut self, old_y: f32) {
        if self.vel.y < 0. || self.pos.y < old_y - 0.1 {
            return;
        }
        let mut last = self.pos;
        for k in 1..=CURB * 4 {
            let at = self.pos + V2::new(0., k as f32 * 0.25);
            if self.blocked(at) {
                self.pos = last;
                self.grounded = true;
                self.vel.y = 0.;
                return;
            }
            last = at;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn arena() -> Cave {
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.field.rect(10, 140, 400, 10, Matter::Bedrock);
        c.flora = flora::Flora::default();
        c.foes.clear();
        c.pos = V2::new(75., 131.99);
        c.grounded = true;
        c
    }
    fn walk(c: &mut Cave, n: u32, axis: f32) {
        for _ in 0..n {
            c.step(Controls {
                axis,
                ..Controls::default()
            });
            assert!(!c.blocked(c.pos));
        }
    }
    #[test]
    fn walks_over_one_pixel_without_jump_both_directions() {
        for dir in [-1., 1.] {
            let mut c = arena();
            let x = if dir > 0. { 100 } else { 40 };
            c.field.rect(x, 139, 25, 1, Matter::Rock);
            c.pos.x = if dir > 0. { 75. } else { 145. };
            walk(&mut c, 60, dir);
            assert!(
                if dir > 0. {
                    c.pos.x > 160.
                } else {
                    c.pos.x < 30.
                },
                "{:?}",
                c.pos
            );
        }
    }
    #[test]
    fn two_pixel_curbs_are_walkable() {
        let mut c = arena();
        c.field.rect(100, 138, 35, 2, Matter::Soil);
        walk(&mut c, 60, 1.);
        assert!(c.pos.x > 150.);
    }
    #[test]
    fn no_five_pixel_mantle() {
        let mut c = arena();
        c.field.rect(100, 135, 35, 5, Matter::Rock);
        walk(&mut c, 60, 1.);
        assert!(c.pos.x < 97.);
    }
    #[test]
    fn low_ceiling_prevents_head_tunnelling() {
        let mut c = arena();
        c.field.rect(90, 122, 30, 2, Matter::Bedrock);
        c.field.rect(100, 139, 35, 1, Matter::Rock);
        walk(&mut c, 40, 1.);
        assert!(c.pos.x < 97.);
    }
    #[test]
    fn airborne_side_collision_never_steps() {
        let mut c = arena();
        c.pos = V2::new(95., 110.);
        c.grounded = false;
        c.field.rect(99, 114, 30, 25, Matter::Rock);
        c.vel = V2::new(70., 0.);
        let y = c.pos.y;
        walk(&mut c, 1, 1.);
        assert!(c.pos.y >= y);
    }
    #[test]
    fn gentle_descent_tracks_surface_without_falling_off_cliff() {
        let mut c = arena();
        c.field.rect(10, 138, 90, 2, Matter::Soil);
        c.pos = V2::new(80., 129.99);
        walk(&mut c, 20, 1.);
        assert!(c.pos.x > 110. && c.pos.y > 131.);
    }
    #[test]
    fn curb_does_not_spend_flight_fuel() {
        let mut c = arena();
        c.field.rect(100, 139, 15, 1, Matter::Rock);
        walk(&mut c, 35, 1.);
        assert_eq!(c.fuel, 100.);
    }
    #[test]
    fn repeated_stepping_is_deterministic() {
        let mut a = arena();
        a.field.rect(100, 139, 15, 1, Matter::Rock);
        let mut b = arena();
        b.field = a.field.clone();
        walk(&mut a, 50, 1.);
        walk(&mut b, 50, 1.);
        assert_eq!(a.pos, b.pos);
    }
}

#[cfg(test)]
mod rough_ground_tests {
    use super::*;
    fn arena() -> Cave {
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.field.rect(10, 160, 500, 8, Matter::Bedrock);
        c.flora = flora::Flora::default();
        c.foes.clear();
        c.pos = V2::new(40., 151.99);
        c.grounded = true;
        c
    }
    #[test]
    fn isolated_junk_and_chained_four_cell_curbs_both_directions() {
        for direction in [1., -1.] {
            let mut c = arena();
            for (x, h) in [(80, 1), (98, 3), (119, 4), (144, 2), (161, 4), (190, 1)] {
                c.field
                    .rect(x, 160 - h, if x % 2 == 0 { 2 } else { 9 }, h, Matter::Wood);
            }
            if direction < 0. {
                c.pos.x = 230.;
            }
            for _ in 0..100 {
                c.step(Controls {
                    axis: direction,
                    ..Controls::default()
                });
                assert!(!c.blocked(c.pos));
            }
            assert!(
                if direction > 0. {
                    c.pos.x > 240.
                } else {
                    c.pos.x < 25.
                },
                "{:?}",
                c.pos
            );
            assert_eq!(c.fuel, 100.);
        }
    }
    #[test]
    fn loose_grain_overlap_recovers_without_editing_field() {
        let mut c = arena();
        c.field.put(40, 159, Matter::Sand);
        let before = c.field.cells.clone();
        assert!(c.blocked(c.pos));
        c.recover_overlap();
        assert!(!c.blocked(c.pos));
        assert!(c.pos.y > 145.);
        assert_eq!(c.field.cells, before);
    }
    #[test]
    fn overlap_recovery_cannot_escape_enclosed_cavity() {
        let mut c = arena();
        c.field.rect(25, 130, 40, 40, Matter::Rock);
        let pos = c.pos;
        c.recover_overlap();
        assert_eq!(c.pos, pos);
    }
    #[test]
    fn curb_ceiling_is_still_respected_at_four_cells() {
        let mut c = arena();
        c.field.rect(70, 156, 20, 4, Matter::Rock);
        c.field.rect(60, 140, 40, 3, Matter::Bedrock);
        for _ in 0..60 {
            c.step(Controls {
                axis: 1.,
                ..Controls::default()
            });
        }
        assert!(c.pos.x < 67.);
    }
}
