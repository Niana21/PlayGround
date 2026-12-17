//! Convert the pointer in the same pixel grid as the displayed actor.
//! The prior frame's camera/interpolated actor are still in Run at input time.
//! No speed, collision, camera follow constant or simulation frequency changes.
use super::*;
pub(super) fn pointer_aim(pointer: Vec2, size: Vec2, cam: V2, hero: V2) -> V2 {
    let (scale, offset) = fit(size.x, size.y);
    let p = (pointer - offset) / scale;
    // Mirrors render()'s project(): both camera origin and actor are rounded.
    let shown = Vec2::new(
        hero.x.round() - cam.x.round() + HALF_W,
        hero.y.round() - cam.y.round() + HALF_H,
    );
    V2::new(p.x - shown.x, p.y - shown.y)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_roundtrip_matches_independent_raster_projection() {
        let mut cases = 0;
        for (w, h) in [
            (768., 432.),
            (1536., 864.),
            (1001., 701.),
            (432., 768.),
            (1920., 800.),
        ] {
            for (cx, cy) in [(192.49_f32, 108.51_f32), (618.51, 800.49), (991.9, 1619.1)] {
                for (hx, hy) in [(cx - 2.49, cy + 5.51), (cx + 21.6, cy - 6.49)] {
                    let origin = (cx.round() as i32 - 192, cy.round() as i32 - 108);
                    let pixel = (
                        (hx.round() as i32 - origin.0) as f32,
                        (hy.round() as i32 - origin.1) as f32,
                    );
                    let scale = (w / 384_f32).max(h / 216_f32);
                    let pad = Vec2::new((w - 384. * scale) / 2., (h - 216. * scale) / 2.);
                    for x in -27..=27 {
                        for y in -27..=27 {
                            let pointer =
                                pad + Vec2::new(pixel.0 + x as f32, pixel.1 + y as f32) * scale;
                            let a = pointer_aim(
                                pointer,
                                Vec2::new(w, h),
                                V2::new(cx, cy),
                                V2::new(hx, hy),
                            );
                            assert!(
                                (a.x - x as f32).abs() < 0.0001 && (a.y - y as f32).abs() < 0.0001,
                                "{w}x{h} {a:?}"
                            );
                            cases += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(cases, 90_750);
    }
    #[test]
    fn interpolation_does_not_reverse_close_pointer_direction() {
        let physical = V2::new(401., 500.);
        let shown = V2::new(399., 500.);
        let cam = V2::new(400.49, 500.49);
        let pointer = Vec2::new(192., 108.);
        let corrected = pointer_aim(pointer, Vec2::new(384., 216.), cam, shown);
        let old = V2::new(
            pointer.x + cam.x - 192. - physical.x,
            pointer.y + cam.y - 108. - physical.y,
        );
        assert!(corrected.x > 0. && old.x < 0.);
    }
    #[test]
    fn actor_center_is_zero_without_nan_or_arbitrary_normalization() {
        let a = pointer_aim(
            Vec2::new(192., 108.),
            Vec2::new(384., 216.),
            V2::new(400.49, 500.49),
            V2::new(400.49, 500.49),
        );
        assert_eq!(a, V2::ZERO);
        assert!(a.finite());
    }
    #[test]
    fn mapping_stays_stable_until_raster_pixel_changes() {
        let p = Vec2::new(250., 110.);
        let size = Vec2::new(384., 216.);
        let a = pointer_aim(p, size, V2::new(400.1, 500.1), V2::new(403.1, 507.1));
        let b = pointer_aim(p, size, V2::new(400.4, 500.4), V2::new(403.4, 507.4));
        assert_eq!(a, b);
    }
}
