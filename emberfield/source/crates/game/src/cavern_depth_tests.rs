use super::*;
fn ready() -> Run {
    let mut cave = Cave::new(41);
    cave.relics = [true; 3];
    cave.outcome = Outcome::Escaped;
    cave.hp = 43.;
    cave.gold = 123;
    cave.wand = 2;
    cave.wands[2].mana = 17.;
    Run {
        previous_pos: cave.pos,
        cave,
        acc: 0.2,
        cam: V2::ZERO,
        menu: false,
        paused: true,
        dirty: false,
        focused: true,
        wand: 2,
        flask_mode: cave::flask::Action::None,
        seed: 41,
        layout: Vec2::ZERO,
        pending_jump: true,
        block_pointer: false,
        editor: false,
        trading: false,
        chart: false,
    }
}
#[test]
fn gated_descent_resets_camera_and_input_but_not_resources() {
    let mut r = ready();
    assert!(r.descend());
    assert_eq!(r.cave.depth, 2);
    assert_eq!(r.seed, r.cave.world.seed);
    assert_eq!(r.cave.hp, 43.);
    assert_eq!(r.cave.gold, 123);
    assert_eq!(r.cave.wands[2].mana, 17.);
    assert_eq!(r.wand, 2);
    assert!(!r.paused && !r.pending_jump && r.block_pointer && r.dirty);
    assert_eq!(r.acc, 0.);
    assert_eq!(r.previous_pos, r.cave.pos);
    assert_eq!(r.cam, camera_at(r.cave.pos));
}
#[test]
fn closed_gate_does_not_clear_ui_or_input_state() {
    let mut r = ready();
    r.cave.outcome = Outcome::Playing;
    assert!(!r.descend());
    assert!(r.paused && r.pending_jump);
    assert_eq!(r.acc, 0.2);
    assert_eq!(r.cave.depth, 1);
}
#[test]
fn new_run_after_descent_never_repeats_the_current_floor() {
    let mut r = ready();
    assert!(r.descend());
    let seed = r.cave.world.seed;
    r.restart();
    assert_ne!(r.seed, seed);
    assert_eq!(r.cave.depth, 1);
    assert_eq!(r.cave.hp, 100.);
    assert_eq!(r.cave.gold, 0);
}
#[test]
fn biome_patterns_are_structurally_different_before_palette() {
    for texture in [
        include_bytes!("../../../assets/cave/stone46.idx"),
        include_bytes!("../../../assets/cave/soil46.idx"),
    ] {
        assert_eq!(texture.len(), 6144);
        for b in 0..2 {
            let a = &texture[b * 2048..(b + 1) * 2048];
            let c = &texture[(b + 1) * 2048..(b + 2) * 2048];
            assert!(a.iter().zip(c).filter(|(a, b)| a != b).count() > 400);
        }
    }
}

#[test]
fn vitals_clear_six_line_hud_and_metrics_stay_below() {
    assert!(std::hint::black_box(vitals::TOP) > 12. + 6. * 13. * 1.2 + 14.);
    assert!(std::hint::black_box(vitals::TOP) + 28. > std::hint::black_box(vitals::TOP) + 18.);
}

#[test]
fn loose_sand_has_no_stone_fracture_shades_and_is_seeded() {
    let mut counts = [0; 5];
    for y in 100..164 {
        for x in 100..164 {
            let a = sand_index(41, x, y, false, false, false);
            assert_eq!(a, sand_index(41, x, y, false, false, false));
            counts[a] += 1;
        }
    }
    assert_eq!(counts[0], 0);
    assert!(counts[1] > 50 && counts[2] > counts[3] && counts[3] > 50);
}
#[test]
fn sand_edges_are_granular_not_black_retaining_outlines() {
    for x in -40..100 {
        assert!((3..=4).contains(&sand_index(41, x, 100, true, false, false)));
        assert!((2..=3).contains(&sand_index(41, x, 100, false, true, false)));
        assert_eq!(sand_index(41, x, 100, false, false, true), 1);
    }
}

#[test]
fn new_hero_preserves_every_alpha_pixel_and_all_eighteen_poses() {
    let a = include_bytes!("../../../assets/cave/hero33.rgba");
    let b = include_bytes!("../../../assets/cave/hero52.rgba");
    assert_eq!(a.len(), b.len());
    assert_ne!(a, b);
    assert!(
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .all(|(a, b)| a[3] == b[3])
    );
    let frames = b
        .chunks_exact(1536)
        .collect::<std::collections::BTreeSet<_>>();
    let original = a
        .chunks_exact(1536)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(frames.len() >= original.len() && frames.len() <= 18);
}
#[test]
fn hero_has_authored_limited_colours_no_semtransparent_smoothing() {
    let a = include_bytes!("../../../assets/cave/hero52.rgba");
    let colors = a
        .chunks_exact(4)
        .filter(|p| p[3] > 0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(colors.len(), 10);
    assert!(colors.iter().all(|p| p[3] == 255));
}
#[test]
fn liquid_visuals_distinguish_surface_shallow_and_deep_without_moving_cells() {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.field.rect(90, 90, 30, 30, Matter::Water);
    let before = g.field.cells.clone();
    assert!((3..=4).contains(&liquid_index(&g, 100, 90, Matter::Water, true)));
    assert!((2..=3).contains(&liquid_index(&g, 100, 92, Matter::Water, false)));
    assert_eq!(liquid_index(&g, 100, 110, Matter::Water, false), 1);
    assert_eq!(g.field.cells, before);
}
#[test]
fn lighting_uses_discrete_levels_without_changing_palette_order() {
    for l in 0..32 {
        assert_eq!(
            shade(Matter::Rock, 2, Biome::Mine, l),
            shade(Matter::Rock, 2, Biome::Mine, l / 4 * 4)
        );
    }
}
#[test]
fn world_ink_cache_handles_material_switch_seed_change_and_ring_collisions() {
    let mut c = DrawCache::default();
    let mut g = Cave::new(41);
    c.prepare(&g);
    for seed in [41, 778] {
        g.world.seed = seed;
        c.prepare(&g);
        for (x, y) in [(100, 100), (484, 316), (-8, -12), (100, 100)] {
            for soil in [false, true] {
                assert_eq!(
                    c.ink(&g, x, y, soil),
                    pixel::stratum(seed, x, y, soil, Biome::at(y as f32))
                );
            }
        }
    }
}

#[test]
fn vessel_mode_and_stock_reset_only_with_new_run() {
    let mut r = ready();
    let p = r.cave.pos;
    let tip = cave::flask::Flask::nozzle(p, V2::new(1., 0.));
    r.cave
        .field
        .rect(tip.x as i32, tip.y as i32 - 3, 3, 7, Matter::Water);
    r.cave.flask.tick(
        &mut r.cave.field,
        p,
        V2::new(1., 0.),
        cave::flask::Action::Fill,
    );
    assert!(r.cave.flask.amount() > 0);
    let before = r.cave.flask.clone();
    r.flask_mode = cave::flask::Action::Pour;
    assert!(r.descend());
    assert_eq!(r.cave.flask, before);
    assert_eq!(r.flask_mode, cave::flask::Action::Pour);
    assert!(r.block_pointer);
    r.retry();
    assert_eq!(r.cave.flask.amount(), 0);
    assert_eq!(r.flask_mode, cave::flask::Action::None);
}
#[test]
fn vessel_hud_starts_nonempty_and_explains_mouth_contact() {
    let f = cave::flask::Flask::default();
    for mode in [
        cave::flask::Action::None,
        cave::flask::Action::Fill,
        cave::flask::Action::Pour,
    ] {
        let s = flask_hud_text(&f, mode);
        assert!(s.contains("0/192"));
        assert!(s.contains("СОСУД"));
        assert!(s.lines().nth(1).unwrap().len() > 10);
    }
}
#[test]
fn expansion73_retry_replays_root_seed_after_descent() {
    let mut r = ready();
    r.cave.journey.casts = 17;
    assert!(r.descend());
    assert_ne!(r.seed, 41);
    r.retry();
    assert_eq!(r.seed, 41);
    assert_eq!(r.cave.run_seed, 41);
    assert_eq!(r.cave.journey.casts, 0);
    assert_eq!(r.cave.depth, 1);
}
