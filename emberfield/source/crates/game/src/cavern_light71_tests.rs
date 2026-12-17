//! Regression71: every visible sparse flame, not only four bucket probes.
use super::*;
fn scene() -> (Cave, view67::Vision, Lighting) {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(100.5, 506.5);
    g.shots.clear();
    (g, view67::Vision::default(), Lighting::default())
}
#[test]
fn a_single_flame_emits_at_every_position_inside_world_bucket() {
    let (mut g, mut v, mut l) = scene();
    for y in 488..496 {
        for x in 128..136 {
            g.field.put(x, y, Matter::Fire);
            v.update_at(&g, g.pos, (0, 400), 0.1);
            l.prepare(&g, g.pos, (0, 400), &v);
            assert_eq!(l.sources, 1, "missed visible flame{x},{y}");
            assert!(l.warm[(y as usize - 400) * WIDTH + x as usize] > 0);
            g.field.put(x, y, Matter::Air);
        }
    }
}
#[test]
fn unsampled_burning_wood_and_oil_emit_but_hot_rock_and_cold_fuel_do_not() {
    let (mut g, mut v, mut l) = scene();
    for mat in [Matter::Wood, Matter::Oil] {
        g.field.put(129, 489, mat);
        v.update_at(&g, g.pos, (0, 400), 0.1);
        l.prepare(&g, g.pos, (0, 400), &v);
        assert_eq!(l.sources, 0);
        assert!(g.field.ignite(129, 489));
        l.prepare(&g, g.pos, (0, 400), &v);
        assert_eq!(l.sources, 1, "unsampled burning{mat:?}");
        g.field.put(129, 489, Matter::Air);
    }
    g.field.put(129, 489, Matter::Rock);
    g.field.add_heat(129, 489, 1000);
    v.update_at(&g, g.pos, (0, 400), 0.1);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, 0);
}
#[test]
fn hidden_sparse_fire_never_emits_even_when_a_visible_bucket_probe_is_cold() {
    let (mut g, mut v, mut l) = scene();
    g.field.rect(120, 400, 1, 216, Matter::Rock);
    g.field.put(129, 489, Matter::Fire);
    v.update_at(&g, g.pos, (0, 400), 0.1);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().all(|x| *x == 0));
    g.field.rect(120, 470, 1, 40, Matter::Air);
    v.update_at(&g, g.pos, (0, 400), 0.1);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, 1);
    g.field.rect(120, 470, 1, 40, Matter::Rock);
    v.update_at(&g, g.pos, (0, 400), 0.);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().all(|x| *x == 0));
}
#[test]
fn extinguishing_fire_in_same_tick_clears_light_without_changing_geometry() {
    let (mut g, mut v, mut l) = scene();
    g.field.put(129, 489, Matter::Fire);
    v.update_at(&g, g.pos, (0, 400), 0.1);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, 1);
    let tick = g.tick;
    g.field.put(129, 489, Matter::Water);
    v.update_at(&g, g.pos, (0, 400), 0.);
    assert!(v.geometry_reused);
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(g.tick, tick);
    assert_eq!(l.sources, 0);
    assert!(l.warm.iter().all(|x| *x == 0));
}
#[test]
fn sparse_flame_and_its_existing_cast_mask_remain_world_locked_when_camera_moves() {
    let (mut g, mut v, mut l) = scene();
    g.field.put(129, 489, Matter::Fire);
    let mut identity = None;
    for dx in 0..8 {
        v.update_at(&g, g.pos, (dx, 400), 0.1);
        l.prepare(&g, g.pos, (dx, 400), &v);
        let e = l.emitters[0].unwrap();
        let key = (e.at.x as i32, e.at.y as i32);
        if let Some(previous) = identity {
            assert_eq!(key, previous);
        }
        identity = Some(key);
        assert_eq!(l.sources, 1);
        if dx > 0 {
            assert_eq!(l.masks_reused, 1);
        }
    }
}
#[test]
fn dense_preferred_probe_scenes_keep_exact70_light_and_no_new_buffers() {
    use super::super::light71_reference70 as old;
    let (mut g, mut v, mut l) = scene();
    let mut before = old::Lighting::default();
    g.field.rect(128, 488, 64, 64, Matter::Fire);
    for x in 0..6 {
        v.update_at(&g, g.pos, (x, 400), 0.1);
        l.prepare(&g, g.pos, (x, 400), &v);
        before.prepare(&g, g.pos, (x, 400), &v);
        assert_eq!(l.hero, before.hero);
        assert_eq!(l.warm, before.warm);
        assert_eq!(l.cool, before.cool);
        assert_eq!(l.owned_bytes(), before.owned_bytes());
    }
}
#[test]
fn all_materials_and_life_states_use_exact_field_hot_contract() {
    let (mut g, mut v, _) = scene();
    for mat in [
        Matter::Air,
        Matter::Rock,
        Matter::Soil,
        Matter::Sand,
        Matter::Water,
        Matter::Oil,
        Matter::Wood,
        Matter::Fire,
        Matter::Steam,
        Matter::Smoke,
        Matter::Crystal,
        Matter::Bedrock,
    ] {
        for life in [0, 1, 10] {
            g.field.put(129, 489, mat);
            g.field.cells[489 * cave::W + 129].life = life;
            v.update_at(&g, g.pos, (0, 400), 0.1);
            assert_eq!(
                Lighting::hot_source(&g, &v, 16, 61).is_some(),
                g.field.hot(129, 489),
                "{mat:?}/{life}"
            );
        }
    }
}
#[test]
fn sparse_candidate_collection_handles_world_and_viewport_edges_without_hidden_halo() {
    let (mut g, mut v, mut l) = scene();
    for (o, at) in [
        ((-20, 400), (0, 489)),
        ((1000, 400), (1183, 489)),
        ((0, -20), (129, 0)),
        ((0, 1600), (129, 1727)),
        ((0, 400), (384, 489)),
    ] {
        g.field = cave::Field::empty();
        g.field.put(at.0, at.1, Matter::Fire);
        v.update_at(&g, g.pos, o, 0.1);
        l.prepare(&g, g.pos, o, &v);
        assert_eq!(l.sources, 0);
    }
}
#[test]
fn exact_sparse_selection_keeps_hot_cap_and_reserves_all_four_projectile_slots() {
    let (mut g, mut v, mut l) = scene();
    for y in (472..536).step_by(8) {
        for x in (112..208).step_by(8) {
            g.field.put(x + 1, y + 1, Matter::Fire);
        }
    }
    for i in 0..8 {
        g.shots.push(cave::Shot {
            pos: V2::new(110. + i as f32, 500.),
            vel: V2::ZERO,
            kind: 0,
            hostile: true,
            life: 1.,
            damage: 9.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        });
    }
    v.update_at(&g, g.pos, (0, 400), 0.1);
    let bytes = l.owned_bytes();
    l.prepare(&g, g.pos, (0, 400), &v);
    assert_eq!(l.sources, CAP);
    assert_eq!(bytes, l.owned_bytes());
    assert_eq!(l.emitters[HOT_CAP..].iter().flatten().count(), SHOT_CAP);
}
#[test]
#[ignore = "paired70/71Vision+Lighting CPU; not GPU/fullframe/phone"]
fn paired_light71_cpu() {
    use super::super::light71_reference70 as old;
    let mut rows = vec![];
    for mode in 0..7 {
        let (mut g, _, mut a) = scene();
        let mut b = old::Lighting::default();
        let (mut va, mut vb) = (view67::Vision::default(), view67::Vision::default());
        if mode == 1 {
            g.field.rect(128, 488, 64, 64, Matter::Fire);
        }
        if mode == 3 {
            g.field.rect(128, 480, 1, 120, Matter::Rock);
        }
        if mode == 6 {
            for y in (472..536).step_by(8) {
                for x in (112..208).step_by(8) {
                    g.field.put(x + 1, y + 1, Matter::Fire);
                }
            }
        }
        let mut run = |new: bool| {
            let t = std::time::Instant::now();
            for frame in 0..16 {
                let o = (if mode == 4 { frame % 8 } else { 0 }, 400);
                if [2, 3, 4, 5].contains(&mode) {
                    g.field.rect(130, 488, 8, 8, Matter::Air);
                    if mode != 5 || frame % 2 == 0 {
                        g.field.put(130 + frame % 8, 489, Matter::Fire);
                    }
                }
                if new {
                    va.update_at(&g, g.pos, o, 1. / 60.);
                    a.prepare(&g, g.pos, o, &va);
                    std::hint::black_box(&a.warm);
                } else {
                    vb.update_at(&g, g.pos, o, 1. / 60.);
                    b.prepare(&g, g.pos, o, &vb);
                    std::hint::black_box(&b.warm);
                }
            }
            t.elapsed().as_secs_f64() * 1000. / 16.
        };
        run(false);
        run(true);
        let (mut before, mut after) = (vec![], vec![]);
        for i in 0..15 {
            if i % 2 == 0 {
                before.push(run(false));
                after.push(run(true));
            } else {
                after.push(run(true));
                before.push(run(false));
            }
        }
        let p = |v: &[f64], q: usize| {
            let mut v = v.to_vec();
            v.sort_by(f64::total_cmp);
            v[(v.len() - 1) * q / 100]
        };
        rows.push(serde_json::json!({"mode":mode,"before70_ms":before,"after71_ms":after,"before70_p50":p(&before,50),"after71_p50":p(&after,50),"before70_p95":p(&before,95),"after71_p95":p(&after,95),"before_sources":b.sources,"after_sources":a.sources,"owned_before":vb.owned_bytes()+b.owned_bytes(),"owned_after":va.owned_bytes()+a.owned_bytes()}));
    }
    std::fs::write(std::env::var("EMBERFIELD_LIGHT71_CPU").unwrap(),serde_json::to_vec_pretty(&serde_json::json!({"pairs":15,"frames_per_sample":16,"scenes":rows,"scope":"Frozen70Lighting vs71Lighting, same current70unchangedVision. Includes fresh geometry snapshot+Vision.update+Lighting.prepare. Cold,densefire,movingsparseflame,hiddenflame,movingcamera+flame,extinguishsame-tick,12sparsefires. Sparse baseline did not do equivalent illumination. Not terrain/object/shade multiply/GPU/fullframe/phone."})).unwrap()).unwrap();
}
#[test]
#[ignore = "prepared production70/71lighting rasters and unchanged71Vision, not natural gameplay"]
fn light71_raster_sequence() {
    use super::super::light71_reference70 as old;
    let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_LIGHT71_FRAMES").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let mut records = vec![];
    for mode in 0..8 {
        let (mut g, mut v, mut l) = scene();
        let mut before = old::Lighting::default();
        g.world.benches.clear();
        g.world.caches.clear();
        g.offers.clear();
        g.flora = Default::default();
        g.motes.clear();
        g.feedback.cues.clear();
        g.foes.clear();
        g.relics = [true; 3];
        g.world.exit = V2::new(1000., 1000.);
        g.field.rect(0, 525, WIDTH as i32, 10, Matter::Rock);
        g.field.rect(160, 460, 30, 65, Matter::Soil);
        g.field.rect(166, 470, 12, 45, Matter::Crystal);
        match mode {
            0 => g.field.put(129, 490, Matter::Fire),
            1 => g.field.put(130, 490, Matter::Fire),
            2 => g.field.put(131, 490, Matter::Fire),
            3 => {
                g.field.put(129, 489, Matter::Wood);
                assert!(g.field.ignite(129, 489));
            }
            4 => {
                g.field.put(129, 489, Matter::Fire);
                g.field.rect(120, 400, 1, 216, Matter::Rock);
            }
            5 => g.field.rect(128, 488, 8, 8, Matter::Fire),
            6 => g.field.put(129, 489, Matter::Fire),
            _ => g.field.put(129, 489, Matter::Fire),
        }
        for _ in 0..40 {
            v.update_at(&g, g.pos, (0, 400), 1. / 60.);
        }
        if mode == 6 {
            l.prepare(&g, g.pos, (0, 400), &v);
            g.field.put(129, 489, Matter::Water);
            v.update_at(&g, g.pos, (0, 400), 0.);
        }
        if mode == 7 {
            g.field.rect(120, 400, 1, 216, Matter::Rock);
            v.update_at(&g, g.pos, (0, 400), 0.);
        }
        l.prepare(&g, g.pos, (0, 400), &v);
        before.prepare(&g, g.pos, (0, 400), &v);
        assert_eq!(l.hero, before.hero);
        let mut pair = vec![];
        for (ver, light) in [("70", false), ("71", true)] {
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            let mut cache = super::super::DrawCache::default();
            // Both lights share the unchanged concrete raster type; copying the
            // baseline outputs changes no formulas and avoids a second renderer.
            let (mut warm, mut cool) = (l.warm.clone(), l.cool.clone());
            if !light {
                std::mem::swap(&mut l.warm, &mut warm);
                std::mem::swap(&mut l.cool, &mut cool);
                l.warm.copy_from_slice(&before.warm);
                l.cool.copy_from_slice(&before.cool);
            }
            super::super::draw_terrain_lit(
                &g,
                V2::new(WIDTH as f32 / 2., 400. + HEIGHT as f32 / 2.),
                &mut bytes,
                &mut cache,
                Some(&l),
            );
            if !light {
                std::mem::swap(&mut l.warm, &mut warm);
                std::mem::swap(&mut l.cool, &mut cool);
            }
            v.shade_terrain(&mut bytes);
            let mut p = super::super::Paint::new(&mut bytes);
            p.visibility = Some(&v.alpha);
            super::super::art52::emissives(&mut p, &g, 0, 400);
            super::super::view66::draw(&mut p, &g, 0, 400);
            let file = format!("light-{mode}-{ver}.ppm");
            let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
            for c in bytes.chunks_exact(4) {
                ppm.extend_from_slice(&c[..3]);
            }
            std::fs::write(dir.join(&file), ppm).unwrap();
            records.push(serde_json::json!({"file":file,"scene":mode,"version":ver,"before_sources":before.sources,"after_sources":l.sources,"description":(["sparse-before-probe","sparse-on-probe","sparse-after-probe","burning-wood-unsampled","hidden-fire-control","dense-preferred-control","extinguished-same-tick-control","closed-wall-same-tick-control"][mode])}));
            pair.push(bytes);
        }
        let changed = pair[0]
            .chunks_exact(4)
            .zip(pair[1].chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count();
        if [0, 2, 3].contains(&mode) {
            assert!(changed > 0);
        } else {
            assert_eq!(changed, 0);
        }
        for r in records.iter_mut().rev().take(2) {
            r["changed_rgb_pixels"] = serde_json::json!(changed);
        }
    }
    std::fs::write(dir.join("light-sequence.json"),serde_json::to_vec_pretty(&serde_json::json!({"frames":records,"scope":"Prepared field/cameras, actual production raster with frozen70vs71Lighting buffers, same unchanged70Vision/material70RGBpolicy and draw. No natural route/phone/executable70claim. Zero-difference safety/control scenes deliberately retained."})).unwrap()).unwrap();
}
