//! Independent frozen67 differential, same-tick invalidation, work and cost audits.
use super::*;
use shadow68_reference as reference;
fn scene() -> Cave {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(600.5, 606.5);
    g.shots.clear();
    g.field.rect(420, 650, 370, 8, Matter::Rock);
    g
}
fn shot(pos: V2) -> cave::Shot {
    cave::Shot {
        pos,
        vel: V2::ZERO,
        kind: 1,
        hostile: true,
        life: 1.,
        damage: 9.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    }
}
fn same_vision(a: &view67::Vision, b: &reference::view67::Vision) {
    assert_eq!(a.current_mask(), b.current_mask());
    assert_eq!(a.alpha, b.alpha);
    //69 revises terrain transitions intentionally. This legacy oracle still
    //requires exact current/temporal ENTITY pixels; terrain has dedicated69tests.
}
#[test]
fn stationary_geometry_reuses_cast_but_not_temporal_time() {
    let g = scene();
    let (mut a, mut b) = (
        view67::Vision::default(),
        reference::view67::Vision::default(),
    );
    let origin = (408, 490);
    a.update_at(&g, g.pos, origin, 1. / 120.);
    b.update_at(&g, g.pos, origin, 1. / 120.);
    assert!(!a.geometry_reused);
    let initial = a.alpha.clone();
    for _ in 0..16 {
        a.update_at(&g, g.pos, origin, 1. / 120.);
        b.update_at(&g, g.pos, origin, 1. / 120.);
        assert!(a.geometry_reused);
        assert_eq!(a.visits, 0);
        same_vision(&a, &b);
    }
    assert!(a.alpha.iter().zip(initial).any(|(&x, y)| x > y));
}
#[test]
fn same_tick_wall_edits_invalidate_vision_and_light_immediately() {
    let mut g = scene();
    let origin = (408, 490);
    g.shots.push(shot(V2::new(630.5, 590.5)));
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.masks_reused, 1);
    assert_eq!(l.visits, 0);
    let tick = g.tick;
    g.field.rect(640, 550, 1, 90, Matter::Rock);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert!(!v.geometry_reused);
    assert_eq!(l.masks_reused, 0);
    assert!(l.visits > 0);
    assert_eq!(l.warm[(590 - 490) * WIDTH + 645 - 408], 0);
    g.field.rect(640, 550, 1, 90, Matter::Air);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert!(l.warm[(590 - 490) * WIDTH + 645 - 408] > 0);
    assert_eq!(g.tick, tick);
}
#[test]
fn camera_motion_revalidates_local_cache_in_world_space() {
    let mut g = scene();
    g.shots.push(shot(V2::new(630.5, 590.5)));
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, (408, 490), 0.1);
    l.prepare(&g, g.pos, (408, 490), &v);
    let before = l.warm.clone();
    v.update_at(&g, g.pos, (409, 490), 0.1);
    l.prepare(&g, g.pos, (409, 490), &v);
    assert_eq!(l.masks_reused, 1);
    assert_eq!(l.visits, 0);
    for y in 0..HEIGHT {
        for x in 0..WIDTH - 1 {
            assert_eq!(before[y * WIDTH + x + 1], l.warm[y * WIDTH + x]);
        }
    }
}
#[test]
fn nonblocking_material_changes_do_not_invalidate_occlusion() {
    let mut g = scene();
    let mut v = view67::Vision::default();
    let origin = (408, 490);
    v.update_at(&g, g.pos, origin, 0.1);
    let stamp = v.geometry.stamp;
    for mat in [
        Matter::Water,
        Matter::Oil,
        Matter::Smoke,
        Matter::Steam,
        Matter::Fire,
    ] {
        g.field.rect(640, 550, 4, 4, mat);
        v.update_at(&g, g.pos, origin, 0.1);
        assert_eq!(v.geometry.stamp, stamp);
        assert!(v.geometry_reused);
    }
    g.field.put(640, 550, Matter::Sand);
    v.update_at(&g, g.pos, origin, 0.1);
    assert_ne!(v.geometry.stamp, stamp);
    assert!(!v.geometry_reused);
}
#[test]
fn light_removal_kind_and_hidden_source_changes_do_not_leave_cached_glow() {
    let mut g = scene();
    let origin = (408, 490);
    g.shots.push(shot(V2::new(630.5, 590.5)));
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert!(l.warm.iter().any(|x| *x > 0));
    g.shots[0].kind = 0;
    l.prepare(&g, g.pos, origin, &v);
    assert!(l.warm.iter().all(|x| *x == 0));
    assert!(l.cool.iter().any(|x| *x > 0));
    g.field.rect(620, 490, 1, HEIGHT as i32, Matter::Rock);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().chain(&l.cool).all(|x| *x == 0));
    g.shots.clear();
    l.prepare(&g, g.pos, origin, &v);
    assert!(l.warm.iter().chain(&l.cool).all(|x| *x == 0));
}
#[test]
fn snapshot_caster_is_pixel_exact67_in_random_and_world_edge_rectangles() {
    let mut g = scene();
    let mut state = 53_u32;
    for _ in 0..1800 {
        state = hash(state);
        let x = 410 + (state % 380) as i32;
        state = hash(state);
        let y = 480 + (state % 220) as i32;
        g.field.put(x, y, Matter::Rock);
    }
    for origin in [(408, 490), (-28, -15), (950, 1580), (406, 488)] {
        let eye = if origin.0 < 0 {
            V2::new(5.5, 6.5)
        } else if origin.0 > 900 {
            V2::new(1100.5, 1650.5)
        } else {
            V2::new(600.5, 600.5)
        };
        g.field.put(eye.x as i32, eye.y as i32, Matter::Air);
        let mut geometry = occlusion68::Geometry::default();
        geometry.refresh(&g.field, origin);
        for radius in [0, 1, 8, 30, 128, 256] {
            let mut a = vec![0; WIDTH * HEIGHT];
            let mut b = a.clone();
            occlusion67::build(&g.field, eye, origin, (WIDTH, HEIGHT), radius, &mut a);
            occlusion68::build(&geometry, eye, origin, (WIDTH, HEIGHT), radius, &mut b);
            assert_eq!(a, b, "{origin:?}, r={radius}");
        }
    }
}
#[test]
fn temporal_entity_sequence_remains_pixel_exact67_across_resets_and_edits() {
    let mut g = scene();
    g.field.rect(625, 590, 2, 70, Matter::Rock);
    let (mut a, mut b) = (
        view67::Vision::default(),
        reference::view67::Vision::default(),
    );
    for i in 0..48 {
        let origin = (408 + (i % 7) - 3, 490 + (i % 3) - 1);
        let observer = g.pos + V2::new((i % 9) as f32 * 0.2, -(i % 6) as f32);
        if i == 12 {
            g.field.rect(625, 600, 2, 8, Matter::Air);
        }
        if i == 18 {
            g.field.rect(625, 600, 2, 8, Matter::Rock);
        }
        if i == 24 {
            g.world.seed = 42;
        }
        if i == 36 {
            g.tick = 0;
        } else {
            g.tick += 1;
        }
        let dt = [0., 1. / 30., 1. / 60., 1. / 120., f32::NAN, 0.25][i as usize % 6];
        a.update_at(&g, observer, origin, dt);
        b.update_at(&g, observer, origin, dt);
        same_vision(&a, &b);
    }
}
#[test]
fn light_feather_only_attenuates67_and_never_opens_a_wall() {
    let mut g = scene();
    let origin = (408, 490);
    g.field.rect(641, 570, 1, 40, Matter::Rock);
    g.shots.push(shot(V2::new(630.5, 590.5)));
    let (mut a, mut b) = (
        view67::Vision::default(),
        reference::view67::Vision::default(),
    );
    let (mut la, mut lb) = (
        lighting67::Lighting::default(),
        reference::lighting67::Lighting::default(),
    );
    a.update_at(&g, g.pos, origin, 0.1);
    b.update_at(&g, g.pos, origin, 0.1);
    lb.prepare(&g, g.pos, origin, &b);
    la.prepare(&g, g.pos, origin, &a);
    assert_eq!(la.hero, lb.hero);
    assert!(la.warm.iter().zip(&lb.warm).all(|(a, b)| a <= b));
    assert!(la.warm.iter().zip(&lb.warm).any(|(a, b)| a < b));
    assert!(la.cool.iter().zip(&lb.cool).all(|(a, b)| a <= b));
    let first = la.warm.clone();
    la.prepare(&g, g.pos, origin, &a);
    assert_eq!(first, la.warm);
    assert_eq!(la.masks_reused, 1);
}
#[test]
fn exact_local_revalidation_ignores_far_edit_but_not_same_tick_near_edit() {
    let mut g = scene();
    let origin = (408, 490);
    g.shots.push(shot(V2::new(630.5, 590.5)));
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    g.field.put(450, 500, Matter::Rock);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.masks_reused, 1);
    assert_eq!(l.visits, 0);
    g.field.put(635, 590, Matter::Rock);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.masks_reused, 0);
    assert!(l.visits > 0);
}
#[test]
fn buffers_remain_bounded_and_no_simulation_state_is_written() {
    let mut g = scene();
    g.field.rect(590, 550, 100, 60, Matter::Fire);
    for i in 0..80 {
        g.shots.push(shot(V2::new(610. + i as f32, 590.)));
    }
    let before = g.field.cells.clone();
    let hp = g.hp;
    let tick = g.tick;
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    let bytes = v.owned_bytes() + l.owned_bytes();
    assert!(bytes < 2 * 1024 * 1024);
    for frame in 0..4 {
        let origin = (408 + frame, 490);
        v.update_at(&g, g.pos, origin, 1. / 60.);
        l.prepare(&g, g.pos, origin, &v);
        assert_eq!(l.sources, 16);
        assert_eq!(bytes, v.owned_bytes() + l.owned_bytes());
    }
    assert_eq!(g.field.cells, before);
    assert_eq!(g.hp, hp);
    assert_eq!(g.tick, tick);
}

#[test]
#[ignore = "paired frozen67/current68 shadow kernels, NOT full-frame/GPU/phone FPS"]
fn paired_shadow68_cpu() {
    use std::{hint::black_box, time::Instant};
    let mut rows = vec![];
    for mode in 0..8 {
        let mut g = scene();
        if mode == 1 {
            g.field.rect(620, 490, 1, 220, Matter::Rock);
        }
        if mode == 2 || mode == 3 || mode == 6 {
            g.field.rect(590, 550, 120, 60, Matter::Fire);
        }
        if mode == 3 || mode == 4 || mode == 7 {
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
        let (mut a, mut b) = (
            view67::Vision::default(),
            reference::view67::Vision::default(),
        );
        let (mut la, mut lb) = (
            lighting67::Lighting::default(),
            reference::lighting67::Lighting::default(),
        );
        let mut run = |new: bool| {
            let t = Instant::now();
            for frame in 0..12 {
                let origin = if mode == 6 {
                    (408 + frame, 490)
                } else {
                    (408, 490)
                };
                let observer = if mode == 4 {
                    g.pos + V2::new(frame as f32 * 0.06, 0.)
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
                    a.update_at(black_box(&g), observer, origin, 1. / 60.);
                    la.prepare(&g, observer, origin, &a);
                    black_box((&a.alpha, &la.warm));
                } else {
                    b.update_at(black_box(&g), observer, origin, 1. / 60.);
                    lb.prepare(&g, observer, origin, &b);
                    black_box((&b.alpha, &lb.warm));
                }
            }
            t.elapsed().as_secs_f64() * 1000. / 12.
        };
        run(false);
        run(true);
        let (mut old, mut new) = (vec![], vec![]);
        for i in 0..11 {
            if i % 2 == 0 {
                old.push(run(false));
                new.push(run(true));
            } else {
                new.push(run(true));
                old.push(run(false));
            }
        }
        let pct = |a: &[f64], p: usize| {
            let mut a = a.to_vec();
            a.sort_by(f64::total_cmp);
            a[(a.len() - 1) * p / 100]
        };
        rows.push(serde_json::json!({"mode":mode,"baseline67_ms":old,"current68_ms":new,"baseline67_p50":pct(&old,50),"current68_p50":pct(&new,50),"baseline67_p95":pct(&old,95),"current68_p95":pct(&new,95),"owned_bytes":a.owned_bytes()+la.owned_bytes(),"last_vision_visits":a.visits,"last_light_visits":la.visits,"last_light_reuses":la.masks_reused,"sources":la.sources}));
    }
    let out = serde_json::json!({"status":"PASS","pairs":11,"frames_per_sample":12,"scenes":rows,"scope":"Vision update including exact solidity refresh, temporal/memory; Lighting selection, hero buffer, occluded warm/cool. Frozen released67 kernels versus current68 kernels in same harness.68 adds inward-only local light feather; no lowered visibility resolution/source cap. Not terrain/object draw, full frame, GPU or physical Android/FPS. Modes0static,1sealedwall,2fire12,3fire12+shots4,4subpixelobserver+shots,5same-tickalternatingwall,6movingcamera+fire,7movingshot."});
    std::fs::write(
        std::env::var("EMBERFIELD_SHADOW68_CPU").unwrap(),
        serde_json::to_vec_pretty(&out).unwrap(),
    )
    .unwrap();
}

#[test]
fn fire_selection_refreshes_even_when_solidity_cache_is_reused() {
    let mut g = scene();
    let origin = (408, 490);
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.sources, 0);
    g.field.rect(626, 578, 8, 8, Matter::Fire);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert!(v.geometry_reused);
    assert!(l.sources > 0);
    assert!(l.warm.iter().any(|x| *x > 0));
    g.field.rect(626, 578, 8, 8, Matter::Air);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert!(v.geometry_reused);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().all(|x| *x == 0));
}
#[test]
fn observer_teleport_invalid_eye_and_low_ceiling_match_frozen67() {
    let mut g = scene();
    let origin = (408, 490);
    g.field.rect(590, 598, 30, 1, Matter::Rock);
    let (mut a, mut b) = (
        view67::Vision::default(),
        reference::view67::Vision::default(),
    );
    for eye in [
        g.pos,
        V2::new(700.5, 610.5),
        g.pos,
        V2::new(f32::NAN, 600.),
        V2::new(-10., 500.),
        g.pos,
    ] {
        a.update_at(&g, eye, origin, 0.1);
        b.update_at(&g, eye, origin, 0.1);
        same_vision(&a, &b);
    }
}
#[test]
fn cached_light_reuse_never_bypasses_a_new_player_occluder_outside_light_radius() {
    let mut g = scene();
    let origin = (408, 490);
    g.shots.push(shot(V2::new(680.5, 590.5)));
    let (mut v, mut l) = (view67::Vision::default(), lighting67::Lighting::default());
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.sources, 1);
    g.field.rect(630, 490, 1, 216, Matter::Bedrock);
    v.update_at(&g, g.pos, origin, 0.1);
    l.prepare(&g, g.pos, origin, &v);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().all(|x| *x == 0));
}

#[test]
#[ignore = "prepared real production raster and diagnostic light buffers, NOT natural gameplay"]
fn soft_edge68_raster_sequence() {
    let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_EDGE68_FRAMES").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = scene();
    let origin = (470, 450);
    g.pos = V2::new(660.5, 526.5);
    g.field.rect(641, 580, 1, 26, Matter::Rock);
    g.shots.push(shot(V2::new(630.5, 590.5)));
    g.foes.clear();
    g.offers.clear();
    g.motes.clear();
    g.feedback.cues.clear();
    g.world.benches.clear();
    g.world.caches.clear();
    g.relics = [true; 3];
    g.world.exit = V2::new(1000., 1000.);
    g.flora = Default::default();
    let (mut a, mut b) = (
        view67::Vision::default(),
        reference::view67::Vision::default(),
    );
    for _ in 0..30 {
        a.update_at(&g, g.pos, origin, 1. / 60.);
        b.update_at(&g, g.pos, origin, 1. / 60.);
    }
    let (mut la, mut lb) = (
        lighting67::Lighting::default(),
        reference::lighting67::Lighting::default(),
    );
    la.prepare(&g, g.pos, origin, &a);
    lb.prepare(&g, g.pos, origin, &b);
    assert_eq!(la.sources, 1);
    assert_eq!(la.hero, lb.hero);
    assert!(la.warm.iter().zip(&lb.warm).all(|(x, y)| x <= y));
    let warm_changed = la.warm.iter().zip(&lb.warm).filter(|(x, y)| x != y).count();
    assert!(warm_changed > 0);
    let current_warm = la.warm.clone();
    let current_cool = la.cool.clone();
    let mut frames = vec![];
    let mut rasters = vec![];
    let save = |name: &str, bytes: &[u8]| {
        let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
        for px in bytes.chunks_exact(4) {
            ppm.extend_from_slice(&px[..3]);
        }
        std::fs::write(dir.join(name), ppm).unwrap();
    };
    let cam = V2::new(
        (origin.0 + WIDTH as i32 / 2) as f32,
        (origin.1 + HEIGHT as i32 / 2) as f32,
    );
    for before in [true, false] {
        la.warm
            .copy_from_slice(if before { &lb.warm } else { &current_warm });
        la.cool
            .copy_from_slice(if before { &lb.cool } else { &current_cool });
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        let mut cache = DrawCache::default();
        draw_terrain_lit(&g, cam, &mut bytes, &mut cache, Some(&la));
        a.shade_terrain(&mut bytes);
        let mut paint = Paint::new(&mut bytes);
        paint.visibility = Some(&a.alpha);
        art52::emissives(&mut paint, &g, origin.0, origin.1);
        view66::draw(&mut paint, &g, origin.0, origin.1);
        let name = if before {
            "edge-0-frozen67-light.ppm"
        } else {
            "edge-1-current68-light.ppm"
        };
        save(name, &bytes);
        rasters.push(bytes);
        frames.push(serde_json::json!({"file":name,"stage":if before{"frozen67 lighting buffers in current production terrain/object draw"}else{"current68 full lighting buffers in same production draw"},"capture_kind":"direct-production-raster/prepared-comparison/NOT-real-input"}));
        let mut diagnostic = vec![255; WIDTH * HEIGHT * 4];
        for (i, px) in diagnostic.chunks_exact_mut(4).enumerate() {
            let w = la.warm[i];
            let block = g
                .field
                .get(origin.0 + (i % WIDTH) as i32, origin.1 + (i / WIDTH) as i32)
                .solid();
            px[0] = if block { 48 } else { w };
            px[1] = if block { 72 } else { w / 2 };
            px[2] = if block { 84 } else { 0 };
        }
        let name = if before {
            "edge-2-diagnostic67-warm.ppm"
        } else {
            "edge-3-diagnostic68-warm.ppm"
        };
        save(name, &diagnostic);
        frames.push(serde_json::json!({"file":name,"stage":"Actual warm buffer visualisation: R=warm,G=warm/2; blue-grey=solid. NOT game screenshot.","capture_kind":"diagnostic-real-light-buffer/prepared/NOT-game-screenshot"}));
    }
    let raster_changed = rasters[0]
        .chunks_exact(4)
        .zip(rasters[1].chunks_exact(4))
        .filter(|(x, y)| x != y)
        .count();
    assert!(
        raster_changed > 0,
        "fixture must exercise visible production output, not only hidden buffer values"
    );
    let out = serde_json::json!({"version":"0.68.0","frames":frames,"warm_pixels_changed":warm_changed,"production_pixels_changed":raster_changed,"no_extra_light_vs67":true,"player_current_mask_identical":a.current_mask()==b.current_mask(),"scope":"Prepared comparison, real frozen67/current68 buffers; same current production draw. Diagnostic images explicitly distinct. Not a full frozen67 executable, natural input or phone."});
    std::fs::write(
        dir.join("soft-edge-sequence.json"),
        serde_json::to_vec_pretty(&out).unwrap(),
    )
    .unwrap();
}
