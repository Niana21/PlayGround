//! Conservative generation-time staging certificate, not flight/AI simulation.
//! Both sides need existing rock-supported dry landings and an empty approach
//! rectangle. No platform placement, digging, fuel changes or runtime registry.
use super::{Seam, SolidPrefix};
use crate::{
    V2,
    cave::{Field, Matter},
};
pub const MAX_RISE: i32 = 40;
pub const MAX_OFFSET: i32 = 24;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Access {
    pub left: V2,
    pub right: V2,
}
fn landing(f: &Field, prefix: &SolidPrefix, s: &Seam, right: bool) -> Option<V2> {
    let mouth = if right { s.right() } else { s.left() };
    let mx = mouth.x as i32;
    // Lowest rise first, deterministic closest staging position for ties.
    for rise in 0..=MAX_RISE {
        for offset in (4..=MAX_OFFSET).step_by(4) {
            let x = mx + if right { offset } else { -offset };
            let y = s.y + rise;
            let x0 = mx.min(x) - 3;
            let width = (mx - x).abs() + 7;
            if prefix.count(x0, s.y - 8, width, rise + 17) != 0 {
                continue;
            }
            // Stable native rock, not a destructible new seam, settling grain,
            // branch, resource, or assumed platform beneath an airborne point.
            if (-2..=1).all(|dx| {
                !(f.get(x + dx, y + 9) == Matter::Rock && f.get(x + dx + 1, y + 9) == Matter::Rock)
            }) {
                continue;
            }
            // Prefix stores solids only: explicitly exclude liquids/gas from
            // the entire swept approach and landing body, not only its center.
            if (s.y - 8..=y + 8).any(|yy| (x0..x0 + width).any(|xx| f.get(xx, yy) != Matter::Air)) {
                continue;
            }
            return Some(V2::new(x as f32, y as f32));
        }
    }
    None
}
pub(super) fn with_prefix(f: &Field, prefix: &SolidPrefix, s: &Seam) -> Option<Access> {
    Some(Access {
        left: landing(f, prefix, s, false)?,
        right: landing(f, prefix, s, true)?,
    })
}
/// Diagnostic recomputation only. Production planner reuses its existing table.
/// Do not call per-frame: it allocates a whole-field temporary prefix table.
pub fn inspect(f: &Field, s: &Seam) -> Option<Access> {
    with_prefix(f, &SolidPrefix::new(f), s)
}
#[cfg(test)]
#[path = "cave_seam_access65_tests.rs"]
mod tests;
