//! Original authored sprite families and bounded, terrain-occluded emissive cues.
use super::*;
pub(super) const ENEMIES: &[u8] = include_bytes!("../../../assets/cave/enemies80.rgba");
pub(super) const PROPS: &[u8] = include_bytes!("../../../assets/cave/props54.rgba");
pub(super) fn enemy(
    p: &mut Paint,
    at: (i32, i32),
    kind: u8,
    tick: u32,
    biome: Biome,
    flash: bool,
) {
    // Compatibility helper for legacy preview paths: choose one canonical
    // province per depth band. The live renderer selects the actual room skin.
    let province = match biome {
        Biome::Mine => Province::Timber,
        Biome::Cistern => Province::Karst,
        Biome::Cinders => Province::Basalt,
    };
    let frame = (province as usize * 5 + kind.min(4) as usize) * 6 + (tick as usize / 4) % 6;
    let i = frame * 24 * 24 * 4;
    p.sprite_tint(
        (at.0 - 12, at.1 - 12),
        (24, 24),
        &ENEMIES[i..i + 2304],
        false,
        if flash { Some([215, 202, 161]) } else { None },
    );
}
pub(super) fn prop(p: &mut Paint, at: (i32, i32), kind: usize) {
    let i = kind.min(12) * 32 * 32 * 4;
    p.sprite_tint(
        (at.0 - 16, at.1 - 16),
        (32, 32),
        &PROPS[i..i + 4096],
        false,
        None,
    );
}
fn halo(p: &mut Paint, g: &Cave, at: V2, origin: (i32, i32), color: [u8; 3], radius: i32) {
    if p.visibility.is_none() && !view66::visible(g, at, origin) {
        return;
    }
    let (cx, cy) = (
        at.x.round() as i32 - origin.0,
        at.y.round() as i32 - origin.1,
    );
    if cx < -radius || cy < -radius || cx >= WIDTH as i32 + radius || cy >= HEIGHT as i32 + radius {
        return;
    }
    let source_alpha = p.pixel_alpha(cx, cy) as i32;
    if source_alpha == 0 {
        return;
    }
    let r2 = radius * radius;
    for yy in (cy - radius).max(0)..=(cy + radius).min(HEIGHT as i32 - 1) {
        for xx in (cx - radius).max(0)..=(cx + radius).min(WIDTH as i32 - 1) {
            let d2 = (xx - cx).pow(2) + (yy - cy).pow(2);
            if d2 >= r2 {
                continue;
            }
            let world = V2::new((xx + origin.0) as f32, (yy + origin.1) as f32);
            if g.field.get(world.x as i32, world.y as i32) != Matter::Air
                || !cave::sight::clear(&g.field, at, world)
            {
                continue;
            }
            // Integer radial falloff. Read/modify original framebuffer, no blur,
            // no glow through terrain, no simulation emitter or heat injection.
            let strength = (r2 - d2) * 42 / r2 * source_alpha / 255 * p.pixel_alpha(xx, yy) as i32
                / 255
                * p.opacity as i32
                / 255;
            let i = (yy as usize * WIDTH + xx as usize) * 4;
            for (k, &c) in color.iter().enumerate() {
                p.data[i + k] = p.data[i + k].saturating_add((c as i32 * strength / 255) as u8);
            }
        }
    }
}
pub(super) fn emissives(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for (i, &at) in g.world.seals.iter().enumerate() {
        if !g.relics[i] {
            halo(
                p,
                g,
                at,
                (ox, oy),
                [[65, 175, 154], [216, 155, 61], [152, 97, 208]][i],
                13,
            );
        }
    }
    if g.relics.iter().all(|x| *x) {
        halo(p, g, g.world.exit, (ox, oy), [59, 180, 153], 16);
    }
    let mut used = 0;
    for s in &g.shots {
        if s.hostile
            || !s.pos.finite()
            || s.pos.x - ox as f32 <= -9.
            || s.pos.y - oy as f32 <= -9.
            || s.pos.x - (ox as f32) >= WIDTH as f32 + 9.
            || s.pos.y - (oy as f32) >= HEIGHT as f32 + 9.
            || p.pixel_alpha(s.pos.x.round() as i32 - ox, s.pos.y.round() as i32 - oy) == 0
            || p.visibility.is_none() && !view66::visible(g, s.pos, (ox, oy))
        {
            continue;
        }
        if used == 4 {
            break;
        }
        used += 1;
        halo(
            p,
            g,
            s.pos,
            (ox, oy),
            if s.kind == 1 {
                [229, 119, 56]
            } else {
                [73, 168, 186]
            },
            9,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_authored_enemy_frame_is_bounded_binary_alpha_and_nonempty() {
        assert_eq!(ENEMIES.len(), 6 * 5 * 6 * 24 * 24 * 4);
        for f in ENEMIES.chunks_exact(2304) {
            let n = f.chunks_exact(4).filter(|p| p[3] > 0).count();
            assert!((25..300).contains(&n), "{n}");
            assert!(f.chunks_exact(4).all(|p| p[3] == 0 || p[3] == 255));
        }
    }
    #[test]
    fn province_enemy_skins_preserve_source_alpha_and_have_six_distinct_looks() {
        const SOURCE: &[u8] = include_bytes!("../../../assets/cave/enemies52.rgba");
        const SOURCE_BIOME: [usize; 6] = [0, 0, 1, 1, 2, 2];
        for kind in 0..5 {
            for frame in 0..6 {
                let mut skins = std::collections::BTreeSet::new();
                for province in 0..6 {
                    let output_index = (province * 5 + kind) * 6 + frame;
                    let source_index = (SOURCE_BIOME[province] * 5 + kind) * 6 + frame;
                    let out = &ENEMIES[output_index * 2304..(output_index + 1) * 2304];
                    let src = &SOURCE[source_index * 2304..(source_index + 1) * 2304];
                    assert!(
                        skins.insert(out.to_vec()),
                        "duplicate province skin {province}/{kind}/{frame}"
                    );
                    for (dst, original) in out.chunks_exact(4).zip(src.chunks_exact(4)) {
                        assert_eq!(dst[3], original[3], "alpha/collision silhouette changed");
                    }
                }
            }
        }
    }
    #[test]
    fn all_thirteen_prop_frames_are_distinct_nonempty_and_transparent() {
        assert_eq!(PROPS.len(), 13 * 4096);
        let f = PROPS
            .chunks_exact(4096)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(f.len(), 13);
        for f in f {
            let n = f.chunks_exact(4).filter(|p| p[3] > 0).count();
            assert!((4..450).contains(&n));
        }
    }
    #[test]
    fn light_is_blocked_by_real_stone_and_never_edits_the_field() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100., 100.);
        g.field.rect(107, 80, 3, 40, Matter::Rock);
        let before = g.field.cells.clone();
        let mut bytes = vec![10; WIDTH * HEIGHT * 4];
        halo(
            &mut Paint::new(&mut bytes),
            &g,
            V2::new(100., 100.),
            (0, 0),
            [200, 100, 70],
            16,
        );
        assert!(bytes[(100 * WIDTH + 104) * 4] > 10);
        assert_eq!(bytes[(100 * WIDTH + 112) * 4], 10);
        assert_eq!(g.field.cells, before);
    }
    #[test]
    fn offscreen_light_cannot_touch_the_framebuffer() {
        let g = Cave::new(41);
        let mut bytes = vec![17; WIDTH * HEIGHT * 4];
        let before = bytes.clone();
        halo(
            &mut Paint::new(&mut bytes),
            &g,
            V2::new(-100., -100.),
            (0, 0),
            [255; 3],
            12,
        );
        assert_eq!(before, bytes);
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;
    #[test]
    fn wood_grain_follows_beam_orientation_without_mutation() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(80, 80, 40, 5, Matter::Wood);
        let before = g.field.cells.clone();
        let a = wood_index(&g, 90, 82, false);
        assert!((1..=3).contains(&a));
        assert_eq!(wood_index(&g, 90, 80, true), 3);
        assert_eq!(before, g.field.cells);
    }
    #[test]
    fn mineral_forms_are_seeded_bounded_and_world_locked() {
        for mat in [Matter::Crystal, Matter::Bedrock] {
            let mut values = std::collections::BTreeSet::new();
            for y in 0..50 {
                for x in 0..50 {
                    let n = mineral_index(41, x, y, mat, false);
                    assert!(n < 5);
                    values.insert(n);
                }
            }
            assert!(values.len() >= 3);
            assert_eq!(
                mineral_index(41, 17, 35, mat, false),
                mineral_index(41, 17, 35, mat, false)
            );
        }
    }
    #[test]
    fn gas_and_flame_use_finite_palette_indices() {
        for t in [0, 17, 999] {
            for x in -30..30 {
                assert!((1..=3).contains(&gas_index(41, x, 15, t, true)));
                assert!((2..=4).contains(&flame_index(x, 15, t)));
            }
        }
    }
}
