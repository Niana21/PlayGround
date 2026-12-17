//!69: visible terrain quality, exact entity safety, identity caches and paired68cost.
use super::*;
use shadow69_reference as old;
fn scene() -> Cave {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(600.5, 606.5);
    g.shots.clear();
    g.foes.truncate(1);
    g.foes[0].pos = V2::new(690.5, 610.5);
    g.foes[0].origin = g.foes[0].pos;
    g.foes[0].warning = 0.4;
    g.foes[0].locked_aim = V2::new(-1., 0.);
    g.world.benches.clear();
    g.world.caches.clear();
    g.offers.clear();
    g.motes.clear();
    g.feedback.cues.clear();
    g.flora = Default::default();
    g.relics = [true; 3];
    g.world.exit = V2::new(1000., 1000.);
    g.field.rect(420, 650, 370, 8, Matter::Rock);
    g
}
fn shot(at: V2) -> cave::Shot {
    cave::Shot {
        pos: at,
        vel: V2::new(20., 0.),
        kind: 1,
        hostile: true,
        life: 1.,
        damage: 9.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    }
}
fn factor(v: &view67::Vision) -> Vec<u8> {
    let mut b = vec![255; WIDTH * HEIGHT * 4];
    v.shade_terrain(&mut b);
    b.chunks_exact(4).map(|p| p[0]).collect()
}
fn settle(v: &mut view67::Vision, g: &Cave, o: (i32, i32)) {
    for _ in 0..50 {
        v.update_at(g, g.pos, o, 1. / 30.);
    }
}
#[test]
fn rational_slopes_match_frozen68_on_seeded_dense_open_and_edge_fields() {
    let mut g = scene();
    let origin = (408, 490);
    let mut geo = occlusion68::Geometry::default();
    let mut legacy = old::occlusion68::Geometry::default();
    for mode in 0..12 {
        g.field = cave::Field::empty();
        let mut rng = hash(mode + 19);
        if mode != 0 {
            for _ in 0..1800 {
                rng = hash(rng);
                let x = 410 + (rng % 380) as i32;
                rng = hash(rng);
                let y = 490 + (rng % 216) as i32;
                g.field.put(x, y, Matter::Rock);
            }
        }
        let eye = V2::new(600.5, 600.5);
        g.field.put(600, 600, Matter::Air);
        geo.refresh(&g.field, origin);
        legacy.refresh(&g.field, origin);
        for radius in [0, 1, 8, 30, 128, 256] {
            let mut a = vec![0; WIDTH * HEIGHT];
            let mut b = a.clone();
            occlusion68::build(&geo, eye, origin, (WIDTH, HEIGHT), radius, &mut a);
            old::occlusion68::build(&legacy, eye, origin, (WIDTH, HEIGHT), radius, &mut b);
            assert_eq!(a, b, "scene{mode}r{radius}");
        }
    }
}
#[test]
fn entity_alpha_remains_exact68_during_smooth_camera_and_same_tick_edits() {
    let mut g = scene();
    g.field.rect(625, 580, 2, 70, Matter::Rock);
    let (mut a, mut b) = (view67::Vision::default(), old::view67::Vision::default());
    for i in 0..48 {
        if i % 7 == 0 {
            g.field.rect(
                625,
                590,
                2,
                10,
                if i % 2 == 0 {
                    Matter::Air
                } else {
                    Matter::Rock
                },
            );
        }
        let at = g.pos + V2::new((i % 4) as f32 * 0.4, -(i % 9) as f32);
        let origin = (408 + i % 5, 490);
        a.update_at(&g, at, origin, 1. / 60.);
        b.update_at(&g, at, origin, 1. / 60.);
        assert_eq!(a.current_mask(), b.current_mask());
        assert_eq!(a.alpha, b.alpha);
    }
}
#[test]
fn remembered_terrain_is_calmer_but_never_remembers_hidden_actors() {
    let mut g = scene();
    let origin = (408, 490);
    let mut v = view67::Vision::default();
    settle(&mut v, &g, origin);
    g.field.rect(625, 490, 1, 216, Matter::Rock);
    v.update_at(&g, g.pos, origin, 1. / 60.);
    assert_eq!(v.alpha[(610 - 490) * WIDTH + 690 - 408], 0);
    settle(&mut v, &g, origin);
    let f = factor(&v);
    assert_eq!(f[(610 - 490) * WIDTH + 690 - 408], 176);
    let mut virgin = view67::Vision::default();
    settle(&mut virgin, &g, origin);
    let f = factor(&virgin);
    assert_eq!(f[(610 - 490) * WIDTH + 690 - 408], 77);
}
#[test]
fn first_wall_faces_stay_legible_and_back_faces_stay_hidden() {
    let mut g = scene();
    g.field.rect(625, 490, 3, 216, Matter::Rock);
    let o = (408, 490);
    let mut v = view67::Vision::default();
    settle(&mut v, &g, o);
    let f = factor(&v);
    assert_eq!(v.current(V2::new(625., 600.)), 2);
    assert!(f[(600 - 490) * WIDTH + 625 - 408] >= 254);
    assert_eq!(v.current(V2::new(628., 600.)), 0);
    assert_eq!(v.alpha[(600 - 490) * WIDTH + 628 - 408], 0);
}
#[test]
fn wider_terrain_edge_changes_real_shading_without_expanding_entity_sight() {
    let mut g = scene();
    g.field.rect(625, 580, 2, 70, Matter::Rock);
    let o = (408, 490);
    let (mut a, mut b) = (view67::Vision::default(), old::view67::Vision::default());
    for _ in 0..50 {
        a.update_at(&g, g.pos, o, 1. / 30.);
        b.update_at(&g, g.pos, o, 1. / 30.);
    }
    assert_eq!(a.alpha, b.alpha);
    let x = factor(&a);
    let mut y = vec![255; WIDTH * HEIGHT * 4];
    b.shade_terrain(&mut y);
    assert!(
        x.iter()
            .zip(y.chunks_exact(4))
            .filter(|(a, b)| **a != b[0])
            .count()
            > 100
    );
    let values: std::collections::BTreeSet<u8> =
        x.iter().copied().filter(|x| *x > 176 && *x < 255).collect();
    assert!(values.len() >= 5);
}
#[test]
fn identity_cache_keeps_lighting_pixel_exact_when_nearest_fire_ranks_change() {
    let mut g = scene();
    g.field.rect(562, 562, 80, 64, Matter::Fire);
    let o = (408, 490);
    for i in 0..4 {
        g.shots.push(shot(V2::new(630. + i as f32 * 3., 580.)));
    }
    let (mut a, mut b) = (view67::Vision::default(), old::view67::Vision::default());
    let (mut la, mut lb) = (
        lighting67::Lighting::default(),
        old::lighting67::Lighting::default(),
    );
    let mut avoided = false;
    for i in 0..9 {
        g.pos.x = 600.5 + i as f32;
        a.update_at(&g, g.pos, o, 1. / 60.);
        b.update_at(&g, g.pos, o, 1. / 60.);
        la.prepare(&g, g.pos, o, &a);
        lb.prepare(&g, g.pos, o, &b);
        assert_eq!(la.hero, lb.hero);
        assert_eq!(la.warm, lb.warm);
        assert_eq!(la.cool, lb.cool);
        assert_eq!(la.sources, 16);
        avoided |= la.masks_reused > lb.masks_reused;
    }
    assert!(avoided, "fixture must exercise cache rank churn");
}
#[test]
fn fast_local_capture_matches_solidity_at_all_viewport_edges() {
    let mut g = scene();
    g.field.rect(450, 520, 200, 2, Matter::Rock);
    let mut geo = occlusion68::Geometry::default();
    let mut legacy = old::occlusion68::Geometry::default();
    geo.refresh(&g.field, (408, 490));
    legacy.refresh(&g.field, (408, 490));
    for at in [(378, 460), (408, 490), (760, 670), (350, 450)] {
        let mut a = vec![0; 61 * 61];
        let mut b = a.clone();
        assert_eq!(geo.capture(at, &mut a, 61), legacy.capture(at, &mut b, 61));
        assert_eq!(a, b);
        assert!(!geo.capture(at, &mut a, 61));
    }
}
#[test]
fn material_changes_same_tick_reset_cached_terrain_goal() {
    let mut g = scene();
    let o = (408, 490);
    let mut v = view67::Vision::default();
    settle(&mut v, &g, o);
    g.field.rect(625, 490, 1, 216, Matter::Rock);
    v.update_at(&g, g.pos, o, 0.1);
    assert!(!v.geometry_reused);
    assert_eq!(v.current(V2::new(650., 600.)), 0);
    g.field.rect(625, 550, 1, 100, Matter::Air);
    v.update_at(&g, g.pos, o, 0.1);
    assert!(!v.geometry_reused);
    assert_eq!(v.current(V2::new(650., 600.)), 1);
    assert!(v.alpha[(600 - 490) * WIDTH + 650 - 408] > 0);
}
#[test]
fn owned_buffers_stay_bounded_and_updates_do_not_edit_simulation() {
    let g = scene();
    let cells = g.field.cells.clone();
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    let n = v.owned_bytes() + l.owned_bytes();
    assert!(n < 2 * 1024 * 1024);
    for i in 0..6 {
        v.update_at(&g, g.pos, (408 + i, 490), 1. / 60.);
        l.prepare(&g, g.pos, (408 + i, 490), &v);
        assert_eq!(n, v.owned_bytes() + l.owned_bytes());
    }
    assert_eq!(cells, g.field.cells);
}

#[test]
#[ignore = "frozen68/current69 paired kernels, includes target preparation; NOT full-frame/phoneFPS"]
fn paired_shadow69_cpu() {
    use std::{hint::black_box, time::Instant};
    let mut rows = vec![];
    for mode in 0..8 {
        let mut g = scene();
        if mode == 1 {
            g.field.rect(620, 490, 1, 220, Matter::Rock);
        }
        if [2, 3, 6].contains(&mode) {
            g.field.rect(562, 562, 100, 64, Matter::Fire);
        }
        if [3, 4, 7].contains(&mode) {
            for i in 0..80 {
                g.shots.push(shot(V2::new(
                    610. + (i % 10) as f32 * 8.,
                    570. + (i / 10) as f32 * 8.,
                )));
            }
        }
        if mode == 5 {
            g.field.rect(620, 560, 1, 90, Matter::Rock);
        }
        let (mut a, mut b) = (view67::Vision::default(), old::view67::Vision::default());
        let (mut la, mut lb) = (
            lighting67::Lighting::default(),
            old::lighting67::Lighting::default(),
        );
        let mut run = |new: bool| {
            let t = Instant::now();
            for frame in 0..12 {
                let o = if mode == 6 {
                    (408 + frame, 490)
                } else {
                    (408, 490)
                };
                let at = if mode == 4 {
                    g.pos + V2::new(frame as f32 * 0.6, 0.)
                } else {
                    g.pos
                };
                if mode == 5 {
                    g.field.put(
                        620,
                        590,
                        if frame % 2 == 0 {
                            Matter::Air
                        } else {
                            Matter::Rock
                        },
                    );
                }
                if mode == 7 {
                    g.shots[0].pos.x = 630. + frame as f32;
                }
                if new {
                    a.update_at(black_box(&g), at, o, 1. / 60.);
                    la.prepare(&g, at, o, &a);
                    black_box((&a.alpha, &la.warm));
                } else {
                    b.update_at(black_box(&g), at, o, 1. / 60.);
                    lb.prepare(&g, at, o, &b);
                    black_box((&b.alpha, &lb.warm));
                }
            }
            t.elapsed().as_secs_f64() * 1000. / 12.
        };
        run(false);
        run(true);
        let (mut before, mut after) = (vec![], vec![]);
        for i in 0..11 {
            if i % 2 == 0 {
                before.push(run(false));
                after.push(run(true));
            } else {
                after.push(run(true));
                before.push(run(false));
            }
        }
        let pct = |a: &[f64], p: usize| {
            let mut a = a.to_vec();
            a.sort_by(f64::total_cmp);
            a[(a.len() - 1) * p / 100]
        };
        rows.push(serde_json::json!({"mode":mode,"baseline68_ms":before,"current69_ms":after,"baseline68_p50":pct(&before,50),"current69_p50":pct(&after,50),"baseline68_p95":pct(&before,95),"current69_p95":pct(&after,95),"owned_bytes":a.owned_bytes()+la.owned_bytes(),"sources":la.sources,"vision_visits":a.visits,"light_visits":la.visits,"light_reuses":la.masks_reused}));
    }
    std::fs::write(std::env::var("EMBERFIELD_SHADOW69_CPU").unwrap(),serde_json::to_vec_pretty(&serde_json::json!({"status":"PASS","pairs":11,"frames_per_sample":12,"scenes":rows,"scope":"Frozen68 versus69 Vision/Lighting, snapshot refresh and new terrain target preparation included.8loads:open,wall,fire,fire+shots,movingobserver,same-tickwall,movingcamera+fire,movingshot. Not terrain/object raster, GPU, fullframe or physical Android."})).unwrap()).unwrap();
}
#[test]
#[ignore = "prepared before/after production raster, not natural gameplay"]
fn shadow69_quality_sequence() {
    let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_QUALITY69_FRAMES").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let mut records = vec![];
    for mode in 0..6 {
        let mut g = scene();
        let mut o = (408, 490);
        match mode {
            0 => {
                g.pos = V2::new(420.5, 498.5);
                o = (300, 398);
                g.field.rect(280, 529, 410, 8, Matter::Rock);
                g.field.rect(450, 498, 4, 31, Matter::Rock);
                g.foes[0].pos = V2::new(482.5, 500.5);
            }
            1 => {
                g.field.rect(625, 490, 3, 216, Matter::Rock);
            }
            2 => {}
            3 => {
                g.pos = V2::new(660.5, 526.5);
                o = (470, 450);
                g.field.rect(641, 580, 1, 26, Matter::Rock);
                g.shots.push(shot(V2::new(630.5, 590.5)));
            }
            4 => {
                g.field.rect(625, 490, 2, 216, Matter::Rock);
            }
            _ => {
                g = Cave::new(41);
                g.pos = g.world.rooms[8].center;
                let cam = camera_at(g.pos);
                o = (
                    cam.x.round() as i32 - WIDTH as i32 / 2,
                    cam.y.round() as i32 - HEIGHT as i32 / 2,
                );
            }
        }
        let (mut a, mut b) = (view67::Vision::default(), old::view67::Vision::default());
        for _ in 0..50 {
            a.update_at(&g, g.pos, o, 1. / 30.);
            b.update_at(&g, g.pos, o, 1. / 30.);
        }
        if mode == 2 {
            g.field.rect(625, 490, 2, 216, Matter::Rock);
            for _ in 0..50 {
                a.update_at(&g, g.pos, o, 1. / 30.);
                b.update_at(&g, g.pos, o, 1. / 30.);
            }
        }
        if mode == 4 {
            g.field.rect(625, 570, 2, 65, Matter::Air);
            for _ in 0..6 {
                a.update_at(&g, g.pos, o, 1. / 120.);
                b.update_at(&g, g.pos, o, 1. / 120.);
            }
        }
        assert_eq!(a.current_mask(), b.current_mask());
        assert_eq!(a.alpha, b.alpha);
        let (mut la, mut lb) = (
            lighting67::Lighting::default(),
            old::lighting67::Lighting::default(),
        );
        la.prepare(&g, g.pos, o, &a);
        lb.prepare(&g, g.pos, o, &b);
        assert_eq!(la.warm, lb.warm);
        assert_eq!(la.cool, lb.cool);
        assert_eq!(la.hero, lb.hero);
        let mut pair = vec![];
        for before in [true, false] {
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            let mut cache = DrawCache::default();
            let cam = V2::new(
                (o.0 + WIDTH as i32 / 2) as f32,
                (o.1 + HEIGHT as i32 / 2) as f32,
            );
            draw_terrain_lit(&g, cam, &mut bytes, &mut cache, Some(&la));
            if before {
                b.shade_terrain(&mut bytes);
            } else {
                a.shade_terrain(&mut bytes);
            }
            let mut p = Paint::new(&mut bytes);
            p.visibility = Some(&a.alpha);
            art52::emissives(&mut p, &g, o.0, o.1);
            view66::draw(&mut p, &g, o.0, o.1);
            let file = format!("quality-{mode}-{}.ppm", if before { "68" } else { "69" });
            let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
            for c in bytes.chunks_exact(4) {
                ppm.extend_from_slice(&c[..3]);
            }
            std::fs::write(dir.join(&file), ppm).unwrap();
            pair.push(bytes);
            records.push(serde_json::json!({"file":file,"scene":mode,"before68":before,"capture_kind":"prepared-production-raster/frozen68kernels-vs69/NOT-natural-input","description":(["corner-partial","first-wall-faces","remembered-return","finite-occluder-shot","excavation-50ms","natural-world-prepared-camera"][mode])}));
        }
        let count = pair[0]
            .chunks_exact(4)
            .zip(pair[1].chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            count > 0,
            "quality scene{mode} must change production output"
        );
        for r in records.iter_mut().rev().take(2) {
            r["changed_rgb_pixels"] = serde_json::json!(count);
        }
    }
    std::fs::write(dir.join("quality-sequence.json"),serde_json::to_vec_pretty(&serde_json::json!({"version":"0.69.0","frames":records,"entity_mask_exact68":true,"lighting_buffers_exact68":true,"scope":"Frozen68Vision/Lighting compared to69; same unchanged production terrain/object draw, not a frozen68executable. Prepared cameras/terrain except natural generated world; all frames direct raster, not window captures."})).unwrap()).unwrap();
}
