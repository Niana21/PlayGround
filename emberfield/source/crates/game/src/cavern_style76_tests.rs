//! Audit-first contracts, first executed against production0.75 inputs.
use super::*;
fn lab() -> Cave {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(90., 90.);
    g
}
#[test]
fn zero_length_line_blends_once_not_twice() {
    let m = vec![128; WIDTH * HEIGHT];
    let mut a = vec![20; WIDTH * HEIGHT * 4];
    let mut b = a.clone();
    let mut p = Paint::new(&mut a);
    p.visibility = Some(&m);
    p.line(40, 40, 40, 40, [200; 3]);
    let mut q = Paint::new(&mut b);
    q.visibility = Some(&m);
    q.dot(40, 40, [200; 3]);
    assert_eq!(
        &a[(40 * WIDTH + 40) * 4..][..4],
        &b[(40 * WIDTH + 40) * 4..][..4]
    );
}
#[test]
fn sprite_uses_source_alpha_not_just_nonzero() {
    let mut b = vec![20; WIDTH * HEIGHT * 4];
    Paint::new(&mut b).sprite_tint((40, 40), (1, 1), &[200, 200, 200, 128], false, None);
    assert_eq!(b[(40 * WIDTH + 40) * 4], 110);
}
#[test]
fn fixtures_restore_caller_terrain_mask() {
    let g = lab();
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    let mut p = Paint::new(&mut b);
    p.terrain_clip = Some((&g.field, 11, 13));
    graphics74::fixtures(&mut p, &g, 0, 0);
    assert!(p.terrain_clip.is_some_and(|(_, x, y)| x == 11 && y == 13));
}
#[test]
fn own_trace_restores_caller_terrain_mask() {
    let g = lab();
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    let mut p = Paint::new(&mut b);
    p.terrain_clip = Some((&g.field, 11, 13));
    graphics74::trail(&mut p, &g, 0, 0);
    assert!(p.terrain_clip.is_some_and(|(_, x, y)| x == 11 && y == 13));
}
#[test]
fn object_layer_restores_caller_terrain_mask() {
    let g = lab();
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    let mut p = Paint::new(&mut b);
    p.terrain_clip = Some((&g.field, 11, 13));
    view66::draw(&mut p, &g, 0, 0);
    assert!(p.terrain_clip.is_some_and(|(_, x, y)| x == 11 && y == 13));
}
#[test]
fn water_refraction_does_not_ignore_zero_visibility() {
    let mut g = lab();
    g.field.rect(20, 20, 20, 20, Matter::Water);
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    for y in 20..40 {
        for x in 20..40 {
            b[(y * WIDTH + x) * 4] = ((x % 2) * 100) as u8;
        }
    }
    let old = b.clone();
    let mask = vec![0; WIDTH * HEIGHT];
    let mut p = Paint::new(&mut b);
    p.visibility = Some(&mask);
    graphics74::liquids(&mut p, &g, 0, 0);
    assert!(b == old, "refraction leaked across zero-alpha destination");
}
#[test]
fn bubble_rim_does_not_escape_its_liquid() {
    let mut g = lab();
    g.field.put(40, 40, Matter::Water);
    let mut q = emberfield_sim::cave_feedback::Feedback::default();
    q.push(V2::new(40., 40.), CueKind::Bubble);
    let mut b = vec![0; WIDTH * HEIGHT * 4];
    graphics73::cue(&mut Paint::new(&mut b), &g, &q.cues[0], (0, 0));
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if b[(y * WIDTH + x) * 4 + 3] != 0 {
                assert!(
                    g.field.get(x as i32, y as i32).liquid(),
                    "bubble escaped medium at{x}/{y}"
                );
            }
        }
    }
}
#[test]
fn visible_emissive_not_starved_by_offscreen_shots() {
    let mut g = lab();
    g.world.seals = [V2::new(-100., -100.); 3];
    let shot = cave::Shot {
        pos: V2::new(-100., -100.),
        vel: V2::ZERO,
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 1.,
        flight: Default::default(),
        hit_mask: 0,
        bounced: 0,
    };
    g.shots = vec![shot; 5];
    g.shots[4].pos = V2::new(90., 90.);
    let mut b = vec![10; WIDTH * HEIGHT * 4];
    art52::emissives(&mut Paint::new(&mut b), &g, 0, 0);
    assert!(
        b[(90 * WIDTH + 92) * 4] > 10,
        "visible shot lost bounded emissive slot to offscreen sources"
    );
}

#[test]
fn emissive_respects_solid_shadow_and_caller_opacity() {
    let mut g = lab();
    g.world.seals = [V2::new(-100., -100.); 3];
    g.shots = vec![cave::Shot {
        pos: V2::new(90., 90.),
        vel: V2::ZERO,
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 1.,
        flight: Default::default(),
        hit_mask: 0,
        bounced: 0,
    }];
    g.field.rect(93, 70, 1, 40, Matter::Rock);
    let mut b = vec![10; WIDTH * HEIGHT * 4];
    let mut p = Paint::new(&mut b);
    p.opacity = 0;
    art52::emissives(&mut p, &g, 0, 0);
    assert!(p.data.iter().all(|v| *v == 10));
    p.opacity = 255;
    art52::emissives(&mut p, &g, 0, 0);
    assert!(b[(90 * WIDTH + 91) * 4] > 10);
    assert_eq!(b[(90 * WIDTH + 95) * 4], 10);
}
#[test]
fn actual_style76_renderer_atlas() {
    let Ok(dir) = std::env::var("EMBERFIELD_STYLE76_FRAMES") else {
        return;
    };
    let mut g = lab();
    g.pos = V2::new(190., 110.);
    let mut b = vec![24; WIDTH * HEIGHT * 4];
    for px in b.chunks_exact_mut(4) {
        px[3] = 255;
    }
    let mut p = Paint::new(&mut b);
    use cave::journey73::Pose;
    for (i, pose) in [
        Pose::Idle,
        Pose::Walk,
        Pose::Fly,
        Pose::Swim,
        Pose::Land,
        Pose::Hurt,
        Pose::Cast,
        Pose::Dead,
    ]
    .into_iter()
    .enumerate()
    {
        g.motion.pose = pose;
        g.motion.age = 0.08;
        g.invuln = 0.;
        g.wetness = if i % 2 == 0 { 1. } else { 0. };
        style76::hero(&mut p, &g, (24 + i as i32 * 44, 40), i % 4);
    }
    let mut f = g.foes[0];
    for i in 0..10 {
        f.kind = (i % 5) as u8;
        f.warning = if i < 5 { 0. } else { 0.4 };
        f.coating.wet = if i % 2 == 0 { 1. } else { 0. };
        f.locked_aim = V2::new(-1., 0.);
        style76::enemy(&mut p, &g, &f, (22 + i * 37, 87));
    }
    for i in 0..13 {
        style76::prop(&mut p, (16 + i * 29, 130), i as usize);
    }
    for i in 0..6 {
        let s = cave::Shot {
            pos: V2::new((30 + i * 60) as f32, 170.),
            vel: V2::new(210., 0.),
            life: 1.,
            kind: if i % 3 == 2 { 5 } else { (i % 3) as u8 },
            hostile: false,
            damage: 1.,
            flight: Default::default(),
            hit_mask: 0,
            bounced: 0,
        };
        style76::shot(&mut p, &g, &s, (0, 0));
    }
    std::fs::create_dir_all(&dir).unwrap();
    let mut ppm = format!("P6\n{} {}\n255\n", WIDTH, HEIGHT).into_bytes();
    for px in b.chunks_exact(4) {
        ppm.extend_from_slice(&px[..3]);
    }
    std::fs::write(std::path::Path::new(&dir).join("style76-actual.ppm"), ppm).unwrap();
}
