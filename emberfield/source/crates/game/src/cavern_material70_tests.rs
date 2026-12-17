//!70: protect opaque material bulk, keep open-space/rim fog and actor masks exact69.
use super::*;
use shadow70_reference_view69 as old;
fn scene() -> Cave {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(600.5, 606.5);
    g.shots.clear();
    g.motes.clear();
    g.feedback.cues.clear();
    g.foes.clear();
    g.world.benches.clear();
    g.world.caches.clear();
    g.offers.clear();
    g.relics = [true; 3];
    g.world.exit = V2::new(1000., 1000.);
    g.field.rect(625, 460, 30, 280, Matter::Rock);
    g.field.rect(630, 530, 15, 85, Matter::Crystal);
    g
}
fn bulk(g: &Cave, x: i32, y: i32) -> bool {
    [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .all(|(dx, dy)| g.field.get(x + dx, y + dy).solid())
}
fn factors(v: &view67::Vision) -> Vec<u8> {
    let mut b = vec![255; WIDTH * HEIGHT * 4];
    v.shade_terrain(&mut b);
    b.chunks_exact(4).map(|p| p[0]).collect()
}
fn old_factors(v: &old::Vision) -> Vec<u8> {
    let mut b = vec![255; WIDTH * HEIGHT * 4];
    v.shade_terrain(&mut b);
    b.chunks_exact(4).map(|p| p[0]).collect()
}
fn pair(g: &Cave, o: (i32, i32)) -> (view67::Vision, old::Vision) {
    let (mut a, mut b) = (view67::Vision::default(), old::Vision::default());
    for _ in 0..40 {
        a.update_at(g, g.pos, o, 1. / 60.);
        b.update_at(g, g.pos, o, 1. / 60.);
    }
    (a, b)
}
fn assert_contract(g: &Cave, o: (i32, i32), a: &view67::Vision, b: &old::Vision) {
    assert_eq!(a.current_mask(), b.current_mask());
    assert_eq!(a.alpha, b.alpha);
    assert_eq!(a.owned_bytes(), b.owned_bytes());
    let (fa, fb) = (factors(a), old_factors(b));
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (wx, wy) = (o.0 + x as i32, o.1 + y as i32);
            let i = y * WIDTH + x;
            if wy >= cave::surface::GROUND && bulk(g, wx, wy) {
                assert_eq!(fa[i], 255, "bulk {wx},{wy}");
            } else {
                assert_eq!(fa[i], fb[i], "open/rim/sky {wx},{wy}");
            }
        }
    }
}
#[test]
fn enclosed_material_colors_are_preserved_not_just_green() {
    let mut g = scene();
    let o = (408, 490);
    for mat in [
        Matter::Rock,
        Matter::Soil,
        Matter::Sand,
        Matter::Wood,
        Matter::Crystal,
        Matter::Bedrock,
    ] {
        g.field.rect(630, 530, 15, 85, mat);
        let (a, b) = pair(&g, o);
        assert_contract(&g, o, &a, &b);
        for rgb in [
            [25, 180, 75],
            [190, 45, 20],
            [40, 70, 220],
            [0, 0, 0],
            [255, 255, 255],
        ] {
            let mut pixels: Vec<u8> = (0..WIDTH * HEIGHT)
                .flat_map(|_| [rgb[0], rgb[1], rgb[2], 137])
                .collect();
            a.shade_terrain(&mut pixels);
            let i = ((570 - o.1) as usize * WIDTH + (640 - o.0) as usize) * 4;
            assert_eq!(&pixels[i..i + 4], &[rgb[0], rgb[1], rgb[2], 137]);
        }
    }
}
#[test]
fn open_air_liquids_and_gases_keep_exact69_shadow() {
    let mut g = scene();
    for mat in [
        Matter::Air,
        Matter::Water,
        Matter::Oil,
        Matter::Fire,
        Matter::Steam,
        Matter::Smoke,
    ] {
        g.field.rect(680, 540, 30, 50, mat);
        let (a, b) = pair(&g, (408, 490));
        assert_contract(&g, (408, 490), &a, &b);
        assert_eq!(factors(&a)[(560 - 490) * WIDTH + 690 - 408], 77);
    }
}
#[test]
fn thin_walls_and_exposed_surfaces_are_not_mistaken_for_bulk() {
    let mut g = scene();
    g.field.rect(625, 460, 30, 280, Matter::Air);
    for (x, w) in [(625, 1), (650, 2), (680, 3)] {
        g.field.rect(x, 460, w, 280, Matter::Rock);
    }
    let (a, b) = pair(&g, (408, 490));
    assert_contract(&g, (408, 490), &a, &b);
    assert_eq!(a.current(V2::new(700., 606.)), 0);
    assert_eq!(a.alpha[(606 - 490) * WIDTH + 700 - 408], 0);
}
#[test]
fn same_tick_dig_reclassifies_new_air_and_neighbouring_rims_immediately() {
    let mut g = scene();
    let o = (408, 490);
    let (mut a, mut b) = pair(&g, o);
    let tick = g.tick;
    // Sealed internal cavity: no entity reveal, yet the new air MUST be fogged.
    g.field.rect(637, 555, 3, 16, Matter::Air);
    a.update_at(&g, g.pos, o, 0.);
    b.update_at(&g, g.pos, o, 0.);
    assert_eq!(g.tick, tick);
    assert!(!a.geometry_reused);
    assert_contract(&g, o, &a, &b);
    assert_eq!(factors(&a)[(560 - 490) * WIDTH + 638 - 408], 77);
    assert_eq!(factors(&a)[(560 - 490) * WIDTH + 636 - 408], 77);
    g.field.rect(637, 555, 3, 16, Matter::Crystal);
    a.update_at(&g, g.pos, o, 0.);
    b.update_at(&g, g.pos, o, 0.);
    assert_contract(&g, o, &a, &b);
}
#[test]
fn camera_edges_and_world_bounds_use_exact_existing_halo() {
    let g = scene();
    for o in [
        (625, 540),
        (255, 500),
        (630, 324),
        (-20, 490),
        (cave::W as i32 - 200, 500),
        (408, -100),
    ] {
        let (a, b) = pair(&g, o);
        assert_contract(&g, o, &a, &b);
    }
}
#[test]
fn movement_teleport_reset_and_tick_rewind_do_not_import_bulk_into_air() {
    let mut g = scene();
    let (mut a, mut b) = pair(&g, (408, 490));
    for i in 0..24 {
        g.tick = if i == 16 { 0 } else { i };
        if i == 8 {
            g.pos.x += 90.;
        }
        if i == 18 {
            g.world.seed = 2;
        }
        let o = (408 + i as i32 * 3, 490 + i as i32 % 3);
        a.update_at(&g, g.pos, o, 1. / 120.);
        b.update_at(&g, g.pos, o, 1. / 120.);
        assert_contract(&g, o, &a, &b);
    }
}
#[test]
fn diagonal_pinhole_does_not_open_actor_sight() {
    let mut g = scene();
    g.field.rect(610, 580, 20, 60, Matter::Rock);
    g.field.put(620, 605, Matter::Air);
    g.field.put(621, 606, Matter::Air);
    let (a, b) = pair(&g, (408, 490));
    assert_contract(&g, (408, 490), &a, &b);
    assert_eq!(a.alpha[(605 - 490) * WIDTH + 620 - 408], 0);
}
#[test]
fn material_substitution_keeps_geometry_reuse_and_updates_pigment() {
    let mut g = scene();
    let o = (408, 490);
    let (mut a, mut b) = pair(&g, o);
    g.field.rect(630, 530, 15, 85, Matter::Soil);
    a.update_at(&g, g.pos, o, 1. / 60.);
    b.update_at(&g, g.pos, o, 1. / 60.);
    assert!(a.geometry_reused);
    assert_contract(&g, o, &a, &b);
    let mut l = lighting67::Lighting::default();
    l.prepare(&g, g.pos, o, &a);
    let mut pixels = vec![0; WIDTH * HEIGHT * 4];
    draw_terrain_lit(
        &g,
        V2::new(600., 598.),
        &mut pixels,
        &mut DrawCache::default(),
        Some(&l),
    );
    let initial = pixels.clone();
    a.shade_terrain(&mut pixels);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if bulk(&g, o.0 + x as i32, o.1 + y as i32) {
                let i = (y * WIDTH + x) * 4;
                assert_eq!(&pixels[i..i + 4], &initial[i..i + 4]);
            }
        }
    }
}
#[test]
fn natural_generated_worlds_keep_every_non_bulk_factor_and_actor_pixel_exact69() {
    for seed in [0, 1, 41] {
        let mut g = Cave::new(seed);
        for room in [2, 8, 30] {
            g.pos = g.world.rooms[room].center;
            let cam = camera_at(g.pos);
            let o = (
                cam.x.round() as i32 - WIDTH as i32 / 2,
                cam.y.round() as i32 - HEIGHT as i32 / 2,
            );
            let (a, b) = pair(&g, o);
            assert_contract(&g, o, &a, &b);
        }
    }
}
#[test]
#[ignore = "paired69/70 update+shade CPU, not GPU/fullframe/phone"]
fn paired_material70_cpu() {
    let mut records = vec![];
    for mode in 0..5 {
        let mut g = scene();
        if mode == 0 {
            g.field = cave::Field::empty();
        }
        if mode == 2 {
            g.field
                .rect(408, 490, WIDTH as i32, HEIGHT as i32, Matter::Rock);
        }
        let (mut a, mut b) = pair(&g, (408, 490));
        let mut pixels = vec![128; WIDTH * HEIGHT * 4];
        let mut run = |before: bool| {
            let t = std::time::Instant::now();
            for frame in 0..16 {
                let o = (408 + if mode == 3 { frame % 4 } else { 0 }, 490);
                if mode == 4 {
                    g.field.rect(
                        637,
                        555,
                        3,
                        16,
                        if frame % 2 == 0 {
                            Matter::Air
                        } else {
                            Matter::Rock
                        },
                    );
                }
                if before {
                    b.update_at(&g, g.pos, o, 1. / 60.);
                    b.shade_terrain(&mut pixels);
                } else {
                    a.update_at(&g, g.pos, o, 1. / 60.);
                    a.shade_terrain(&mut pixels);
                }
                std::hint::black_box(&pixels);
            }
            t.elapsed().as_secs_f64() * 1000. / 16.
        };
        run(true);
        run(false);
        let (mut old_samples, mut new_samples) = (vec![], vec![]);
        for i in 0..15 {
            if i % 2 == 0 {
                old_samples.push(run(true));
                new_samples.push(run(false));
            } else {
                new_samples.push(run(false));
                old_samples.push(run(true));
            }
        }
        let p = |v: &[f64], q: usize| {
            let mut v = v.to_vec();
            v.sort_by(f64::total_cmp);
            v[(v.len() - 1) * q / 100]
        };
        records.push(serde_json::json!({"mode":mode,"before69_ms":old_samples,"after70_ms":new_samples,"before69_p50":p(&old_samples,50),"after70_p50":p(&new_samples,50),"before69_p95":p(&old_samples,95),"after70_p95":p(&new_samples,95),"owned_vision_bytes_before":b.owned_bytes(),"owned_vision_bytes_after":a.owned_bytes()}));
    }
    std::fs::write(std::env::var("EMBERFIELD_MATERIAL70_CPU").unwrap(),serde_json::to_vec_pretty(&serde_json::json!({"scenes":records,"pairs":15,"frames_per_sample":16,"scope":"Frozen69Vision/current70Vision, geometry snapshot+update+full shade multiply included. open/staticwall/dense/movingcamera/same-tickdig; no lighting preparation, terrain draw, GPU, fullframe or phone FPS."})).unwrap()).unwrap();
}
#[test]
#[ignore = "actual production raster prepared cameras, not natural play"]
fn material70_raster_sequence() {
    let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_MATERIAL70_FRAMES").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let mut records = vec![];
    for mode in 0..6 {
        let mut g = scene();
        let mut o = (408, 490);
        match mode {
            0 => {
                g.field.rect(625, 460, 120, 280, Matter::Soil);
                g.field.rect(645, 530, 65, 95, Matter::Crystal);
            }
            1 => {
                g.field.rect(625, 550, 30, 35, Matter::Air);
            }
            2 => {
                g.field.rect(637, 555, 3, 16, Matter::Air);
            }
            3 => {
                g.field.rect(625, 460, 30, 280, Matter::Air);
                g.field.rect(625, 460, 1, 280, Matter::Rock);
                g.field.rect(650, 460, 80, 280, Matter::Soil);
            }
            _ => {
                g = Cave::new(41);
                g.pos = g.world.rooms[if mode == 4 { 8 } else { 30 }].center;
                let cam = camera_at(g.pos);
                o = (
                    cam.x.round() as i32 - WIDTH as i32 / 2,
                    cam.y.round() as i32 - HEIGHT as i32 / 2,
                );
            }
        }
        let (a, b) = pair(&g, o);
        assert_contract(&g, o, &a, &b);
        let mut l = lighting67::Lighting::default();
        l.prepare(&g, g.pos, o, &a);
        let cam = V2::new(
            (o.0 + WIDTH as i32 / 2) as f32,
            (o.1 + HEIGHT as i32 / 2) as f32,
        );
        let mut cache = DrawCache::default();
        let mut original = vec![0; WIDTH * HEIGHT * 4];
        draw_terrain_lit(&g, cam, &mut original, &mut cache, Some(&l));
        let mut before = original.clone();
        b.shade_terrain(&mut before);
        let mut after = original.clone();
        a.shade_terrain(&mut after);
        let mut changed = 0;
        let mut preserved = 0;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let i = (y * WIDTH + x) * 4;
                if before[i..i + 3] != after[i..i + 3] {
                    assert!(bulk(&g, o.0 + x as i32, o.1 + y as i32));
                    changed += 1;
                }
                if bulk(&g, o.0 + x as i32, o.1 + y as i32) {
                    assert_eq!(&after[i..i + 4], &original[i..i + 4]);
                    preserved += 1;
                }
            }
        }
        assert!(changed > 0);
        for (name, mut bytes) in [("69", before), ("70", after)] {
            let mut p = Paint::new(&mut bytes);
            p.visibility = Some(&a.alpha);
            art52::emissives(&mut p, &g, o.0, o.1);
            view66::draw(&mut p, &g, o.0, o.1);
            let file = format!("material-{mode}-{name}.ppm");
            let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
            for c in bytes.chunks_exact(4) {
                ppm.extend_from_slice(&c[..3]);
            }
            std::fs::write(dir.join(&file), ppm).unwrap();
            records.push(serde_json::json!({"file":file,"scene":mode,"version":name,"changed_rgb_pixels":changed,"preserved_bulk_pixels":preserved,"non_bulk_exact69":true,"entity_masks_exact69":true}));
        }
    }
    std::fs::write(dir.join("material-sequence.json"),serde_json::to_vec_pretty(&serde_json::json!({"frames":records,"scope":"Frozen69Vision versus70Vision; same production lighting/terrain/object raster. First4prepared fields, last2generated seed41prepared cameras. No natural gameplay or phone claim."})).unwrap()).unwrap();
}
