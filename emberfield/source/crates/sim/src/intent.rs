//! Fixed-step preparation shared with presentation. No wall-clock timing or allocation.
use crate::{DT, Enemy, V2, stage};
/// None for enemies without a prepared ability.
pub fn duration(kind: usize) -> Option<f32> {
    Some(match stage::behavior(kind) {
        5 => 0.55,
        6 | 11 => 0.75,
        9 | 17 => 0.9,
        3 | 13 => 0.7,
        14..=16 => 1.0,
        34..=38 => 1.2,
        _ => return None,
    })
}
pub fn progress(kind: usize, remaining: f32) -> f32 {
    duration(kind).map_or(0.0, |total| (1.0 - remaining / total).clamp(0.0, 1.0))
}
/// Cooldown normally includes the warning, as before. Re-entry/capacity recovery
/// restarts a FULL preparation; there is no overdue instant shot or hidden backlog.
/// Once started, ranged aim is committed. A dodge can actually evade the warning.
pub(crate) fn ranged(
    e: &mut Enemy,
    direction: V2,
    in_range: bool,
    capacity: bool,
    cooldown: f32,
) -> bool {
    let warning = duration(e.kind).expect("prepared ranged species");
    if !in_range || !capacity {
        e.windup = 0.0;
        e.attack_clock = e.attack_clock.max(warning);
        return false;
    }
    if e.windup > 0.0 {
        e.windup = (e.windup - DT).max(0.0);
        if e.windup <= 0.0 {
            e.attack_clock = cooldown;
            e.action_left = 0.18;
            return true;
        }
    } else if e.attack_clock <= warning {
        e.windup = warning;
        e.dash_dir = if direction.length_sq() > 0.0 {
            direction
        } else {
            V2::new(1.0, 0.0)
        };
    }
    false
}
