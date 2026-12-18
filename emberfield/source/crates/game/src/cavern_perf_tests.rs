//! Direct slow oracle for CURRENT shading, not a historical-version comparison.
//! Frozen production0.60-vs0.61 measurements live in cavern_raster61_tests.rs.
use super::*;
fn draw_terrain_reference(game: &Cave, cam: V2, bytes: &mut [u8]) {
    let mut p = Paint::new(bytes);
    let ox = cam.x.round() as i32 - WIDTH as i32 / 2;
    let oy = cam.y.round() as i32 - HEIGHT as i32 / 2;
    let mut lights = Vec::with_capacity(24);
    for yy in (0..HEIGHT as i32).step_by(4) {
        for xx in (0..WIDTH as i32).step_by(4) {
            if lights.len() < 24 && game.field.hot(ox + xx, oy + yy) {
                lights.push((ox + xx, oy + yy));
            }
        }
    }
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let wx = ox + x;
            let wy = oy + y;
            let mat = game.field.get(wx, wy);
            if mat == Matter::Air {
                p.dot(x, y, backdrop(game, wx, wy));
                continue;
            }
            let exposed = game.field.get(wx, wy - 1) == Matter::Air;
            let side = game.field.get(wx - 1, wy) == Matter::Air;
            let right = game.field.get(wx + 1, wy) == Matter::Air;
            let underside = game.field.get(wx, wy + 1) == Matter::Air;
            let body = if matches!(mat, Matter::Rock | Matter::Soil) {
                pixel::stratum(
                    game.world.seed,
                    wx,
                    wy,
                    mat == Matter::Soil,
                    Biome::at(wy as f32),
                )
            } else {
                2
            };
            let mut index = pixel::rim(
                game.world.seed,
                wx,
                wy,
                [exposed, side, right, underside],
                body,
            );
            if mat == Matter::Sand {
                index = sand_index(game.world.seed, wx, wy, exposed, side, underside);
            }
            if mat == Matter::Wood {
                index = wood_index(game, wx, wy, exposed);
            }
            if mat.liquid() {
                index = liquid_index(game, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Crystal | Matter::Bedrock) {
                index = mineral_index(game.world.seed, wx, wy, mat, exposed);
            }
            if matches!(mat, Matter::Steam | Matter::Smoke) {
                index = gas_index(game.world.seed, wx, wy, game.tick, mat == Matter::Steam);
            }
            if mat == Matter::Fire {
                index = flame_index(wx, wy, game.tick);
            }
            let dx = wx as f32 - game.pos.x;
            let dy = wy as f32 - game.pos.y;
            let mut hero = ((1. - ((dx * dx + dy * dy) / 18000.).min(1.)) * 31.) as usize;
            if mat.solid() {
                let far = ((1. - ((dx * dx + dy * dy) / 64000.).min(1.)) * 22.) as usize;
                hero = hero.max(far).max(13);
            }
            let fire = lights
                .iter()
                .map(|&(lx, ly)| {
                    let dx = lx - wx;
                    let dy = ly - wy;
                    let r = dx * dx + dy * dy;
                    if r < 900 {
                        ((900 - r) * 255 / 900) as u8
                    } else {
                        0
                    }
                })
                .max()
                .unwrap_or(0);
            let level = hero.max(fire as usize * 31 / 255).min(31);
            let mut color = shade(mat, index, Biome::at(wy as f32), level);
            color = province55::depth_color(wy, mat, index, level, color);
            color = province55::skin(game.world.seed, wx, wy, mat, color);
            if fire > 0 && !matches!(mat, Matter::Fire | Matter::Crystal) {
                color[0] = color[0].saturating_add(fire / 22);
                color[1] = color[1].saturating_add(fire / 60);
            }
            let color = material_finish(game, wx, wy, mat, color);
            p.dot(x, y, surface54::skin(game, wx, wy, mat, color));
        }
    }
}

fn fixture(kind: usize) -> (Cave, V2) {
    let mut g = Cave::new([41, 778, 42, 123456][kind]);
    let room = [0, 15, 29, 48][kind];
    g.pos = g.world.rooms[room].center;
    let cam = camera_at(g.pos);
    if kind == 1 {
        // Deliberately hit all 24 sampled fire lights on a mostly solid scene.
        g.field.rect(
            cam.x.round() as i32 - WIDTH as i32 / 2,
            cam.y.round() as i32 - HEIGHT as i32 / 2,
            WIDTH as i32,
            HEIGHT as i32,
            Matter::Rock,
        );
        for y in 0..4 {
            for x in 0..6 {
                g.field.put(
                    cam.x.round() as i32 - WIDTH as i32 / 2 + 40 + x * 8,
                    cam.y.round() as i32 - HEIGHT as i32 / 2 + 32 + y * 8,
                    Matter::Fire,
                );
            }
        }
    }
    (g, cam)
}
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    })
}
#[test]
fn cached_soft_light_matches_direct_reference() {
    let mut cache = DrawCache::default();
    for kind in 0..4 {
        let (mut g, cam) = fixture(kind);
        for tick in [0, 1, 12, 999] {
            for offset in [
                V2::ZERO,
                V2::new(1., 1.),
                V2::new(319., 179.),
                V2::new(-200., -100.),
            ] {
                let cam = cam + offset;
                g.tick = tick;
                let mut a = vec![0; WIDTH * HEIGHT * 4];
                let mut b = a.clone();
                draw_terrain_reference(&g, cam, &mut a);
                draw_terrain(&g, cam, &mut b, &mut cache);
                assert_eq!(a, b, "scene {kind} tick {tick}");
            }
        }
    }
}
#[test]
fn scanline_hoisting_preserves_pixels_at_biome_boundaries() {
    let mut cache = DrawCache::default();
    let grid_top = emberfield_sim::cave_world::GRID_TOP as i32;
    let layer = emberfield_sim::cave_world::LAYER_HEIGHT as i32;
    for kind in 0..4 {
        let (mut g, base) = fixture(kind);
        let observer_x = g.pos.x + 0.375;
        for boundary in [grid_top, grid_top + layer, grid_top + 2 * layer] {
            for delta in [-1, 0, 1] {
                let origin_y = boundary + delta;
                let cam = V2::new(base.x, (origin_y + HEIGHT as i32 / 2) as f32);
                // Fractional observer coordinates exercise the exact same
                // floating-point light curve before and after row hoisting.
                g.pos = V2::new(observer_x, boundary as f32 + 0.25);
                g.tick = 17;
                let mut reference = vec![0; WIDTH * HEIGHT * 4];
                let mut optimized = reference.clone();
                draw_terrain_reference(&g, cam, &mut reference);
                draw_terrain(&g, cam, &mut optimized, &mut cache);
                assert_eq!(
                    reference, optimized,
                    "scene {kind}, biome boundary {boundary}, row offset {delta}"
                );
            }
        }
    }
}

#[test]
#[ignore = "timed CPU-only benchmark; run explicitly with --nocapture --test-threads=1"]
fn terrain_cpu_benchmark() {
    for kind in 0..5 {
        let (g, base) = fixture(kind % 4);
        let mut cache = DrawCache::default();
        let mut a = vec![0; WIDTH * HEIGHT * 4];
        let mut b = a.clone();
        let lights = (0..HEIGHT as i32)
            .step_by(4)
            .flat_map(|y| (0..WIDTH as i32).step_by(4).map(move |x| (x, y)))
            .filter(|(x, y)| {
                g.field.get(
                    base.x.round() as i32 - WIDTH as i32 / 2 + x,
                    base.y.round() as i32 - HEIGHT as i32 / 2 + y,
                ) == Matter::Fire
            })
            .count()
            .min(24);
        if kind == 1 {
            assert_eq!(lights, 24);
        }
        let cold = std::time::Instant::now();
        draw_terrain(&g, base, &mut b, &mut cache);
        let cold_ms = cold.elapsed().as_secs_f64() * 1000.;
        let mut old = Vec::new();
        let mut new = Vec::new();
        for i in 0..320 {
            let cam = base
                + if kind == 4 {
                    V2::new((i % 80) as f32, (i % 20) as f32)
                } else {
                    V2::ZERO
                };
            for path in if i % 2 == 0 { [0, 1] } else { [1, 0] } {
                let start = std::time::Instant::now();
                if path == 0 {
                    draw_terrain_reference(std::hint::black_box(&g), cam, &mut a);
                } else {
                    draw_terrain(std::hint::black_box(&g), cam, &mut b, &mut cache);
                }
                std::hint::black_box((&a, &b));
                let ms = start.elapsed().as_secs_f64() * 1000.;
                if i >= 20 {
                    if path == 0 {
                        old.push(ms);
                    } else {
                        new.push(ms);
                    }
                }
            }
        }
        assert_eq!(a, b);
        old.sort_by(f64::total_cmp);
        new.sort_by(f64::total_cmp);
        println!(
            "CPU_PAIRED scene={kind} lights={lights} old_p50_ms={:.4} old_p95_ms={:.4} old_p99_ms={:.4} new_p50_ms={:.4} new_p95_ms={:.4} new_p99_ms={:.4} new_cold_ms={cold_ms:.4} digest={:016x} samples_each=300",
            old[149],
            old[284],
            old[296],
            new[149],
            new[284],
            new[296],
            digest(&b)
        );
    }
}

#[test]
fn heated_surface_has_visible_warm_warning() {
    let mut g = Cave::new(41);
    g.field.put(100, 50, Matter::Rock);
    let cold = material_finish(&g, 100, 50, Matter::Rock, [80, 80, 80]);
    g.field.add_heat(100, 50, 720);
    let hot = material_finish(&g, 100, 50, Matter::Rock, [80, 80, 80]);
    assert!(hot[0] > cold[0] + 50 && hot[2] < cold[2]);
    assert_eq!(
        material_finish(&g, 100, 50, Matter::Bedrock, [80, 80, 80]),
        [80, 80, 80]
    );
}

#[test]
fn blast_wave_zero_spokes_draw_no_false_ring() {
    let mut data = vec![0; WIDTH * HEIGHT * 4];
    let mut q = emberfield_sim::cave_feedback::Feedback::default();
    q.push_blast(V2::ZERO, 14, [0; 16]);
    draw_blast_wave(
        &mut Paint::new(&mut data),
        &q.cues[0],
        (100, 80),
        0.5,
        [200, 140, 90],
    );
    assert!(data.iter().all(|&v| v == 0));
}
#[test]
fn blast_wave_respects_authored_wall_envelope() {
    let mut data = vec![0; WIDTH * HEIGHT * 4];
    let mut q = emberfield_sim::cave_feedback::Feedback::default();
    let mut spokes = [0; 16];
    spokes[0] = 4;
    spokes[8] = 18;
    q.push_blast(V2::ZERO, 14, spokes);
    draw_blast_wave(
        &mut Paint::new(&mut data),
        &q.cues[0],
        (100, 80),
        0.9,
        [200, 140, 90],
    );
    assert_eq!(
        &data[(80 * WIDTH + 104) * 4..(80 * WIDTH + 104) * 4 + 3],
        &[200, 140, 90]
    );
    assert_eq!(
        &data[(80 * WIDTH + 82) * 4..(80 * WIDTH + 82) * 4 + 3],
        &[200, 140, 90]
    );
    assert!((105..120).all(|x| data[(80 * WIDTH + x) * 4] == 0));
}
#[test]
fn blast_wave_outside_view_is_clipped() {
    let mut data = vec![0; WIDTH * HEIGHT * 4];
    let mut q = emberfield_sim::cave_feedback::Feedback::default();
    q.push_blast(V2::ZERO, 24, [29; 16]);
    draw_blast_wave(
        &mut Paint::new(&mut data),
        &q.cues[0],
        (-100, -100),
        1.,
        [200, 140, 90],
    );
    assert!(data.iter().all(|&v| v == 0));
}

fn old_sprite(
    p: &mut Paint,
    at: (i32, i32),
    size: (usize, usize),
    raw: &[u8],
    flip: bool,
    tint: Option<[u8; 3]>,
) {
    let (x, y) = at;
    let (w, h) = size;
    for yy in 0..h {
        for xx in 0..w {
            let i = (yy * w + xx) * 4;
            if raw[i + 3] != 0 {
                let c = if let Some(t) = tint {
                    std::array::from_fn(|k| ((raw[i + k] as u16 + t[k] as u16 * 2) / 3) as u8)
                } else {
                    [raw[i], raw[i + 1], raw[i + 2]]
                };
                p.dot(
                    x + if flip { (w - 1 - xx) as i32 } else { xx as i32 },
                    y + yy as i32,
                    c,
                );
            }
        }
    }
}
fn sprite_equivalence(raw: &[u8], size: (usize, usize)) {
    for x in [-1000, -17, -16, -15, -1, 0, 1, 370, 383, 384, 1000] {
        for y in [-1000, -24, -15, -1, 0, 1, 201, 215, 216, 1000] {
            for flip in [false, true] {
                for tint in [None, Some([0, 0, 0]), Some([211, 207, 167])] {
                    let mut a = vec![31; WIDTH * HEIGHT * 4];
                    let mut b = a.clone();
                    old_sprite(&mut Paint::new(&mut a), (x, y), size, raw, flip, tint);
                    Paint::new(&mut b).sprite_tint((x, y), size, raw, flip, tint);
                    assert_eq!(a, b, "{x},{y} flip{flip} tint{tint:?}");
                }
            }
        }
    }
}
#[test]
fn clipped_enemy_sprite_matches_old_for_flip_tint_and_edges() {
    sprite_equivalence(
        &include_bytes!("../../../assets/cave/foes41.rgba")[..1024],
        (16, 16),
    );
}
#[test]
fn clipped_hero_sprite_matches_old_for_flip_tint_and_edges() {
    sprite_equivalence(
        &include_bytes!("../../../assets/cave/hero52.rgba")[..1536],
        (16, 24),
    );
}
#[test]
fn clipped_sprite_binary_alpha_matches_historical_path() {
    let raw: Vec<u8> = (0..16 * 16)
        .flat_map(|i| [(i % 251) as u8, 90, 150, if i % 2 == 0 { 0 } else { 255 }])
        .collect();
    sprite_equivalence(&raw, (16, 16));
}
#[test]
fn entirely_offscreen_sprite_does_not_access_source_pixels() {
    let mut bytes = vec![31; WIDTH * HEIGHT * 4];
    let before = bytes.clone();
    Paint::new(&mut bytes).sprite_tint((1000, 1000), (16, 16), &[], false, Some([200; 3]));
    assert_eq!(bytes, before);
}
#[test]
#[ignore = "CPU-only old/new sprite benchmark, not clientFPS"]
fn sprite_cpu_benchmark() {
    let raw = &include_bytes!("../../../assets/cave/foes41.rgba")[..1024];
    let mut a = vec![0; WIDTH * HEIGHT * 4];
    let mut b = a.clone();
    let positions: Vec<_> = (0..128)
        .map(|i| ((i % 16) * 70 - 350, (i / 16) * 80 - 200))
        .collect();
    let (mut old, mut new) = (vec![], vec![]);
    for k in 0..320 {
        for path in if k % 2 == 0 { [0, 1] } else { [1, 0] } {
            let t = std::time::Instant::now();
            for &at in &positions {
                if path == 0 {
                    old_sprite(
                        &mut Paint::new(&mut a),
                        at,
                        (16, 16),
                        std::hint::black_box(raw),
                        false,
                        Some([211, 207, 167]),
                    );
                } else {
                    Paint::new(&mut b).sprite_tint(
                        at,
                        (16, 16),
                        std::hint::black_box(raw),
                        false,
                        Some([211, 207, 167]),
                    );
                }
            }
            let ms = t.elapsed().as_secs_f64() * 1000.;
            std::hint::black_box((&a, &b));
            if k >= 20 {
                if path == 0 {
                    old.push(ms);
                } else {
                    new.push(ms);
                }
            }
        }
    }
    assert_eq!(a, b);
    old.sort_by(f64::total_cmp);
    new.sort_by(f64::total_cmp);
    println!(
        "SPRITE_PAIRED instances=128 samples_each=300 old_p50_ms={:.6} old_p95_ms={:.6} new_p50_ms={:.6} new_p95_ms={:.6} digest={:016x}",
        old[149],
        old[284],
        new[149],
        new[284],
        digest(&b)
    );
}
