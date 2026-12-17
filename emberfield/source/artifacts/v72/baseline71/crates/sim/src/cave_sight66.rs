//! Bounded shared perception contract, compatible with published65 sampling.
//! The experimental supercover query is deferred: it changed live route results.
//! Not fog of war or a proof against all subpixel diagonal grazing cases.
use super::{Field, H, V2, W};
pub const MAX_CELLS: usize = 768;
pub fn clear(f: &Field, a: V2, b: V2) -> bool {
    if !a.finite() || !b.finite() {
        return false;
    }
    let in_world = |p: V2| p.x >= 3. && p.y >= 3. && p.x < (W - 3) as f32 && p.y < (H - 3) as f32;
    if !in_world(a) || !in_world(b) || (b - a).length_sq() > (MAX_CELLS as f32).powi(2) {
        return false;
    }
    !f.get(a.x as i32, a.y as i32).solid()
        && !f.get(b.x as i32, b.y as i32).solid()
        && f.line_clear(a, b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perception_sampling_matches65_for_clear_endpoints_in_all_octants() {
        let mut f = Field::empty();
        let a = V2::new(100.5, 100.5);
        f.put(110, 109, super::super::Matter::Rock);
        for dx in -30..=30 {
            for dy in -30..=30 {
                let b = a + V2::new(dx as f32, dy as f32);
                if !f.get(b.x as i32, b.y as i32).solid() {
                    assert_eq!(clear(&f, a, b), f.line_clear(a, b));
                }
            }
        }
    }
    #[test]
    fn long_or_nonfinite_segment_fails_closed_without_sampling_entire_world() {
        let f = Field::empty();
        assert!(!clear(&f, V2::new(100.5, 100.5), V2::new(1100.5, 1600.5)));
        assert!(!clear(&f, V2::new(f32::NAN, 100.), V2::new(100., 100.)));
        assert!(!clear(&f, V2::new(100., 100.), V2::new(1e30, 1e30)));
    }
}
