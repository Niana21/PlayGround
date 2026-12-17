//! Frozen60-vs61 exact-pixel regressions and paired O2 CPU measurements.
use super::*;
fn scene(kind: usize) -> (Cave, V2) {
    let mut g = Cave::new([41, 778, 42, 123456][kind % 4]);
    g.pos = if kind == 0 {
        g.world.spawn
    } else {
        g.world.rooms[[13, 27, 48, 78][(kind - 1) % 4]].center
    };
    let cam = camera_at(g.pos);
    if kind == 5 {
        let ox = cam.x as i32 - 192;
        let oy = cam.y as i32 - 108;
        g.field.rect(ox, oy, 384, 216, Matter::Rock);
        for y in 0..4 {
            for x in 0..6 {
                g.field.put(ox + 40 + x * 8, oy + 32 + y * 8, Matter::Fire);
            }
        }
    }
    if kind == 7 {
        g.field = cave::Field::empty();
    }
    (g, cam)
}
fn pair(
    g: &Cave,
    cam: V2,
    a: &mut [u8],
    b: &mut [u8],
    old: &mut reference60::Cache,
    new: &mut DrawCache,
) {
    reference60::draw(g, cam, a, old);
    draw_terrain(g, cam, b, new);
    //75 deliberately removes false humus/clay colour from competent Rock.
    // Frozen60 oracle is untouched. All other pixels must remain EXACT; the
    // independent current slow oracle still checks the full cached raster.
    let ox = cam.x.round() as i32 - WIDTH as i32 / 2;
    let oy = cam.y.round() as i32 - HEIGHT as i32 / 2;
    use cave::habitat::{Deposit, deposit};
    for (i, (old, new)) in a.chunks_exact(4).zip(b.chunks_exact(4)).enumerate() {
        if old == new {
            continue;
        }
        let x = ox + (i % WIDTH) as i32;
        let y = oy + (i / WIDTH) as i32;
        assert_eq!(g.field.get(x, y), Matter::Rock, "unrelated delta {x},{y}");
        assert!(
            matches!(deposit(g.world.seed, x, y), Deposit::Clay | Deposit::Humus),
            "unrelated deposit {x},{y}"
        );
        assert!(
            old[..3]
                .iter()
                .zip(&new[..3])
                .all(|(a, b)| a.abs_diff(*b) <= 8),
            "excessive colour delta {x},{y}: {old:?}->{new:?}"
        );
        assert_eq!(old[3], new[3]);
    }
}
fn buffers() -> (Vec<u8>, Vec<u8>) {
    (vec![0; WIDTH * HEIGHT * 4], vec![0; WIDTH * HEIGHT * 4])
}
#[test]
fn historical60_raster_has_only_documented75_rock_deposit_delta() {
    let (mut old, mut new) = (reference60::Cache::default(), DrawCache::default());
    let (mut a, mut b) = buffers();
    for kind in 0..8 {
        let (mut g, cam) = scene(kind);
        for tick in [0, 1, 12, 999] {
            g.tick = tick;
            for d in [
                V2::ZERO,
                V2::new(1.4, -1.6),
                V2::new(319., 179.),
                V2::new(-200., -100.),
            ] {
                pair(&g, cam + d, &mut a, &mut b, &mut old, &mut new);
            }
        }
    }
}
#[test]
fn all_dynamic_materials_heat_wet_edges_and_destruction_invalidate_naturally() {
    let (mut g, cam) = scene(2);
    let (mut old, mut new) = (reference60::Cache::default(), DrawCache::default());
    let (mut a, mut b) = buffers();
    let ox = cam.x as i32 - 40;
    let oy = cam.y as i32 - 20;
    for (t, m) in [
        Matter::Rock,
        Matter::Water,
        Matter::Soil,
        Matter::Oil,
        Matter::Fire,
        Matter::Steam,
        Matter::Smoke,
        Matter::Sand,
        Matter::Crystal,
        Matter::Bedrock,
        Matter::Wood,
        Matter::Air,
    ]
    .into_iter()
    .enumerate()
    {
        g.field.rect(ox, oy, 70, 30, m);
        g.field.rect(ox - 1, oy - 2, 1, 35, Matter::Water);
        g.field.add_heat(ox + 10, oy + 10, 720);
        if matches!(m, Matter::Oil | Matter::Wood) {
            g.field.ignite(ox + 4, oy + 4);
        }
        g.tick = t as u32 * 41;
        pair(&g, cam, &mut a, &mut b, &mut old, &mut new);
    }
}
#[test]
fn static_row_blends_equal_old_procedure_for_all_depths_and_provinces() {
    for seed in [0, 41, u32::MAX] {
        for y in (-10..1740).step_by(9) {
            let r = province55::RowStyle::new(seed, y);
            for x in [0, 199, 490, 591, 700, 990, 1183] {
                for m in [Matter::Rock, Matter::Soil, Matter::Sand] {
                    for c in [[0; 3], [255; 3], [73, 82, 91]] {
                        if y >= emberfield_sim::cave_world::GRID_TOP as i32 {
                            assert_eq!(r.apply(x, c), province55::skin(seed, x, y, m, c));
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn deposit_and_ink_tags_survive_seed_switch_and_ring_collisions() {
    let mut g = Cave::new(41);
    let mut c = DrawCache::default();
    for seed in [41, 778, 41] {
        g.world.seed = seed;
        c.prepare(&g);
        for (x, y) in [(99, 399), (483, 615), (99, 399), (-10, -11), (1185, 1740)] {
            for soil in [false, true] {
                assert_eq!(
                    c.ink(&g, x, y, soil),
                    pixel::stratum(seed, x, y, soil, Biome::at(y as f32))
                );
                assert_eq!(c.deposit_at(x, y), cave::habitat::deposit(seed, x, y));
            }
            assert_eq!(
                c.province_row(seed, y).apply(x, [89; 3]),
                province55::RowStyle::new(seed, y).apply(x, [89; 3])
            );
        }
    }
}
#[test]
fn bounded_owned_cache_still_fits_original_two_megabyte_budget() {
    let c = DrawCache::default();
    assert_eq!(std::mem::size_of::<cave::habitat::Deposit>(), 1);
    assert!(c.owned_bytes() < 2_000_000);
    assert_eq!(c.deposits.len(), WIDTH * HEIGHT);
    assert_eq!(c.province_rows.len(), HEIGHT);
}
#[test]
fn raster_does_not_mutate_particles_turn_statuses_or_aim() {
    let (mut g, cam) = scene(1);
    g.foes[0].coating.oil = 0.8;
    let cells = g.field.cells.clone();
    let before = (
        g.tick,
        g.field.turn,
        g.pos,
        g.aim,
        g.foes[0].coating,
        g.flask.clone(),
    );
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    let mut c = DrawCache::default();
    for i in 0..4 {
        draw_terrain(&g, cam + V2::new(i as f32, 0.), &mut b, &mut c);
    }
    assert_eq!(g.field.cells, cells);
    assert_eq!(
        before,
        (
            g.tick,
            g.field.turn,
            g.pos,
            g.aim,
            g.foes[0].coating,
            g.flask.clone()
        )
    );
}
#[test]
fn every_boundary_row_and_neighbor_edit_keeps_exact_pixels() {
    let (mut g, _) = scene(1);
    let (mut old, mut new) = (reference60::Cache::default(), DrawCache::default());
    let (mut a, mut b) = buffers();
    for y in [190., 191., 192., 683., 703., 723., 1195., 1215., 1235.] {
        g.pos = V2::new(590., y);
        let cam = camera_at(g.pos);
        pair(&g, cam, &mut a, &mut b, &mut old, &mut new);
        g.field.rect(580, y as i32 - 2, 8, 4, Matter::Air);
        g.field.rect(588, y as i32 - 2, 3, 6, Matter::Water);
        pair(&g, cam, &mut a, &mut b, &mut old, &mut new);
    }
}
#[test]
fn live_material_ticks_do_not_leave_ghost_edges_heat_or_fire() {
    let (mut g, cam) = scene(2);
    let ox = cam.x as i32 - 70;
    let oy = cam.y as i32 - 40;
    g.field.rect(ox, oy, 140, 80, Matter::Air);
    g.field.rect(ox, oy + 70, 140, 4, Matter::Rock);
    for (n, m) in [Matter::Water, Matter::Oil, Matter::Sand, Matter::Wood]
        .into_iter()
        .enumerate()
    {
        g.field.rect(ox + 10 + n as i32 * 30, oy + 8, 20, 14, m);
    }
    g.field.ignite(ox + 101, oy + 15);
    g.field.add_heat(ox + 12, oy + 12, 1000);
    let (mut old, mut new) = (reference60::Cache::default(), DrawCache::default());
    let (mut a, mut b) = buffers();
    let mut fingerprints = std::collections::BTreeSet::new();
    for tick in 0..90 {
        g.field.tick(g.pos);
        g.tick = tick;
        if tick % 3 == 0 {
            pair(&g, cam, &mut a, &mut b, &mut old, &mut new);
            fingerprints.insert(digest(&b));
        }
    }
    assert!(fingerprints.len() > 15, "fixture must actually evolve");
}
#[test]
fn cache_buffers_keep_their_allocations_during_render_seed_and_camera_changes() {
    let mut c = DrawCache::default();
    let ptrs = (
        c.deposits.as_ptr(),
        c.province_rows.as_ptr(),
        c.ink.as_ptr(),
        c.background.as_ptr(),
        c.fire.as_ptr(),
    );
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    for kind in 0..4 {
        let (g, cam) = scene(kind);
        for delta in [0., 1., 216., 384., -400.] {
            draw_terrain(&g, cam + V2::new(delta, delta), &mut b, &mut c);
            assert_eq!(
                ptrs,
                (
                    c.deposits.as_ptr(),
                    c.province_rows.as_ptr(),
                    c.ink.as_ptr(),
                    c.background.as_ptr(),
                    c.fire.as_ptr()
                )
            );
        }
    }
}
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ *b as u64).wrapping_mul(0x100000001b3)
    })
}
#[test]
#[ignore = "Paired O2 CPU microbenchmark, run explicitly without concurrent builds"]
fn paired_raster61_benchmark() {
    for kind in 0..8 {
        let (mut g, base) = scene(kind);
        let (mut old, mut new) = (reference60::Cache::default(), DrawCache::default());
        let (mut a, mut b) = buffers();
        let start = std::time::Instant::now();
        reference60::draw(&g, base, &mut a, &mut old);
        let cold_old = start.elapsed().as_secs_f64() * 1000.;
        let start = std::time::Instant::now();
        draw_terrain(&g, base, &mut b, &mut new);
        let cold_new = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(a, b);
        let (mut os, mut ns) = (vec![], vec![]);
        for i in 0..216 {
            g.tick = i;
            let cam = base
                + if kind == 6 {
                    V2::new((i % 80) as f32, (i % 20) as f32)
                } else {
                    V2::ZERO
                };
            for path in if i % 2 == 0 { [0, 1] } else { [1, 0] } {
                let start = std::time::Instant::now();
                if path == 0 {
                    reference60::draw(std::hint::black_box(&g), cam, &mut a, &mut old);
                } else {
                    draw_terrain(std::hint::black_box(&g), cam, &mut b, &mut new);
                }
                let ms = start.elapsed().as_secs_f64() * 1000.;
                if i >= 16 {
                    if path == 0 {
                        os.push(ms);
                    } else {
                        ns.push(ms);
                    }
                }
            }
            assert_eq!(a, b);
            std::hint::black_box((&a, &b));
        }
        os.sort_by(f64::total_cmp);
        ns.sort_by(f64::total_cmp);
        println!(
            "RASTER61 scene={kind} samples=200 old_p50={:.6} old_p95={:.6} old_p99={:.6} new_p50={:.6} new_p95={:.6} new_p99={:.6} old_cold={cold_old:.6} new_cold={cold_new:.6} cache_bytes={} digest={:016x}",
            os[99],
            os[189],
            os[197],
            ns[99],
            ns[189],
            ns[197],
            new.owned_bytes(),
            digest(&b)
        );
    }
}
