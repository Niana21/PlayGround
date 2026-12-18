//! Cross-layer rendering contracts and comparable CPU evidence for release67.
use super::*;
#[path = "cavern_raster66_reference.rs"]
mod baseline66;
#[test]
fn first_surface_mask_closes_box_in_every_octant() {
    let mut f = cave::Field::empty();
    f.rect(80, 80, 41, 1, Matter::Rock);
    f.rect(80, 120, 41, 1, Matter::Rock);
    f.rect(80, 80, 1, 41, Matter::Rock);
    f.rect(120, 80, 1, 41, Matter::Rock);
    let before = f.cells.clone();
    let mut out = vec![0; 200 * 200];
    occlusion67::build(&f, V2::new(100.5, 100.5), (0, 0), (200, 200), 100, &mut out);
    for y in 0..200 {
        for x in 0..200 {
            if !(80..=120).contains(&x) || !(80..=120).contains(&y) {
                assert_eq!(out[y * 200 + x], 0, "{x},{y}");
            }
        }
    }
    assert_eq!(out[100 * 200 + 120], 2);
    assert_eq!(out[100 * 200 + 121], 0);
    assert_eq!(f.cells, before);
}
#[test]
fn symmetric_open_octants_and_invalid_origins_fail_closed() {
    let f = cave::Field::empty();
    let mut out = vec![0; 200 * 200];
    occlusion67::build(&f, V2::new(100.5, 100.5), (0, 0), (200, 200), 80, &mut out);
    for dy in 1..70 {
        for dx in 1..70 {
            let a = out[(100 + dy) * 200 + 100 + dx];
            assert_eq!(a, out[(100 - dy) * 200 + 100 - dx]);
            assert_eq!(a, out[(100 + dx) * 200 + 100 - dy]);
        }
    }
    for eye in [
        V2::new(f32::NAN, 100.),
        V2::new(100., f32::INFINITY),
        V2::new(-10., 100.),
        V2::new(1000., 1000.),
    ] {
        assert_eq!(
            occlusion67::build(&f, eye, (0, 0), (200, 200), 80, &mut out),
            0
        );
        assert!(out.iter().all(|x| *x == 0));
    }
}
#[test]
fn hostile_tracer_has_priority_only_inside_nonzero_mask_and_restores_paint() {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(100.5, 100.5);
    g.foes.clear();
    g.offers.clear();
    g.motes.clear();
    g.feedback.cues.clear();
    g.world.caches.clear();
    g.world.benches.clear();
    g.relics = [true; 3];
    g.world.exit = V2::new(1000., 1000.);
    g.shots = vec![cave::Shot {
        pos: V2::new(154., 100.),
        vel: V2::new(30., 0.),
        kind: 0,
        hostile: true,
        life: 1.,
        damage: 9.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    }];
    let mut mask = vec![1; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        mask[y * WIDTH + 152..(y + 1) * WIDTH].fill(0);
    }
    let mut bytes = vec![19; WIDTH * HEIGHT * 4];
    let mut p = Paint::new(&mut bytes);
    p.visibility = Some(&mask);
    view66::draw(&mut p, &g, 0, 0);
    assert_eq!(p.visibility_floor, 0);
    assert!(p.terrain_clip.is_none());
    assert!(bytes[(100 * WIDTH + 150) * 4] > 60);
    assert_eq!(bytes[(100 * WIDTH + 154) * 4], 19);
}
#[test]
fn fixed_point_reveal_math_is_bounded_at_all_rate_extremes() {
    for target in [0_u16, 16320, 32640, 52224, 65280] {
        for was in [0_u16, 1, 16320, 32640, 52224, 65279, 65280] {
            for rate in [0_u32, 1, 8192, 32768, 65535, 65536] {
                let got = if target >= was {
                    was + ((((target - was) as u32 * rate) + 32768) >> 16) as u16
                } else {
                    was - ((((was - target) as u32 * rate) + 32768) >> 16) as u16
                };
                assert!(got >= was.min(target) && got <= was.max(target));
                let exact = was as f64 + (target as f64 - was as f64) * rate as f64 / 65536.;
                assert!((got as f64 - exact).abs() <= 0.50001);
            }
        }
    }
}
#[test]
fn untouched_unlit_reference_terrain_remains_pixel_exact66() {
    let mut g = Cave::new(41);
    g.pos = g.world.rooms[8].center;
    let cam = camera_at(g.pos);
    let mut old = vec![0; WIDTH * HEIGHT * 4];
    let mut new = old.clone();
    let mut a = DrawCache::default();
    let mut b = DrawCache::default();
    baseline66::draw_terrain(&g, cam, &mut old, &mut a);
    draw_terrain(&g, cam, &mut new, &mut b);
    assert_eq!(old, new);
}
#[test]
#[ignore = "paired terrain/object raster CPU pipeline, NOT GPU/phone/frame FPS"]
fn paired_raster67_release_cpu() {
    use std::{hint::black_box, time::Instant};
    let mut rows = vec![];
    for mode in 0..8 {
        let mut g = Cave::new([0, 42, 778, 123456][mode % 4]);
        if mode < 4 {
            g.pos = g.world.rooms[[8, 26, 48, 78][mode]].center;
        } else {
            g.field = cave::Field::empty();
            g.pos = V2::new(600.5, 600.5);
            let template = g.foes[0];
            g.foes = (0..64)
                .map(|i| {
                    let mut a = template;
                    a.pos = g.pos + V2::new(30. + (i % 8) as f32 * 14., (i / 8) as f32 * 12. - 40.);
                    a.warning = 0.4;
                    a
                })
                .collect();
            if mode == 5 {
                g.field.rect(620, 490, 1, 220, Matter::Bedrock);
            }
            if mode == 6 {
                g.field.rect(590, 590, 120, 60, Matter::Fire);
            }
            if mode == 7 {
                for i in 0..80 {
                    g.shots.push(cave::Shot {
                        pos: g.pos + V2::new((i % 10) as f32 * 8., (i / 10) as f32 * 8.),
                        vel: V2::new(20., 0.),
                        kind: (i % 3) as u8,
                        hostile: i % 2 == 0,
                        life: 1.,
                        damage: 9.,
                        bounced: 0,
                        flight: Default::default(),
                        hit_mask: 0,
                    });
                }
            }
            g.field.rect(420, 650, 370, 8, Matter::Rock);
        }
        let cam = camera_at(g.pos);
        let origin = (
            cam.x.round() as i32 - WIDTH as i32 / 2,
            cam.y.round() as i32 - HEIGHT as i32 / 2,
        );
        let mut vision = view67::Vision::default();
        let mut lighting = lighting67::Lighting::default();
        let mut cache = DrawCache::default();
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        let mut run = |new: bool| {
            let t = Instant::now();
            for _ in 0..8 {
                if new {
                    vision.update_at(black_box(&g), g.pos, origin, 1. / 60.);
                    lighting.prepare(&g, g.pos, origin, &vision);
                    draw_terrain_lit(&g, cam, &mut bytes, &mut cache, Some(&lighting));
                    vision.shade_terrain(&mut bytes);
                    let mut p = Paint::new(&mut bytes);
                    p.visibility = Some(&vision.alpha);
                    art52::emissives(&mut p, &g, origin.0, origin.1);
                    view66::draw(&mut p, &g, origin.0, origin.1);
                } else {
                    baseline66::draw_terrain(&g, cam, &mut bytes, &mut cache);
                    let mut p = Paint::new(&mut bytes);
                    art52::emissives(&mut p, &g, origin.0, origin.1);
                    view66::draw(&mut p, &g, origin.0, origin.1);
                }
                black_box(&bytes);
            }
            t.elapsed().as_secs_f64() * 1000. / 8.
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
        rows.push(serde_json::json!({"mode":mode,"seed":g.world.seed,"actors":g.foes.len(),"shots":g.shots.len(),
            "baseline_ms":old,"release_ms":new,"baseline_p50":pct(&old,50),"release_p50":pct(&new,50),"baseline_p95":pct(&old,95),"release_p95":pct(&new,95),
            "vision_bytes":vision.owned_bytes(),"lighting_bytes":lighting.owned_bytes(),"vision_visits":vision.visits,"light_visits":lighting.visits,"light_sources":lighting.sources}));
    }
    let out = serde_json::json!({"status":"PASS","pairs":11,"frames_per_sample":8,"scenes":rows,"scope":"terrain + meaningful objects + emissives; release adds player occlusion/temporal terrain shadow and occluded physical local lights. Frozen66terrain function, shared current Paint/object art in66anchor mode. Excludes rear decoration, hero, UI, GPU, presentation, physical Android; NOT full frame or FPS."});
    std::fs::write(
        std::env::var("EMBERFIELD_RASTER67_CPU").unwrap(),
        serde_json::to_vec_pretty(&out).unwrap(),
    )
    .unwrap();
}
