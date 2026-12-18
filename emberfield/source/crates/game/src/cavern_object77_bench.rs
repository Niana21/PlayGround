//! Shared instrumentation copied verbatim to the frozen0.76 benchmark tree.
//! Common input state only: legacy cues lack medium/velocity snapshots.
use super::*;
#[test]
#[ignore = "Controlled objects-layer CPU pairs; not whole frame/GPU/phone FPS"]
fn object77_cpu_benchmark() {
    for scene in 0..3 {
        let mut g = Cave::new(41);
        let template = g.foes[0];
        g.field = cave::Field::empty();
        g.pos = V2::new(192., 108.);
        g.foes.clear();
        g.shots.clear();
        g.motes.clear();
        g.feedback.cues.clear();
        g.tick = 18;
        g.motion.pose = if scene == 0 {
            cave::journey73::Pose::Fall
        } else {
            cave::journey73::Pose::Rise
        };
        let count = if scene == 0 {
            0
        } else if scene == 1 {
            20
        } else {
            5
        };
        for i in 0..count {
            let mut f = template;
            f.pos = V2::new(30. + (i % 10) as f32 * 30., 60. + (i / 10) as f32 * 70.);
            f.origin = f.pos;
            f.kind = (i % 5) as u8;
            f.warning = if i % 3 == 0 { 0.4 } else { 0. };
            f.coating.wet = 0.6;
            f.locked_aim = V2::new(-1., 0.);
            g.foes.push(f);
        }
        if scene > 0 {
            for i in 0..32 {
                g.shots.push(cave::Shot {
                    pos: V2::new(30. + (i % 12) as f32 * 28., 80. + (i / 12) as f32 * 40.),
                    vel: V2::new(180., 20.),
                    life: 0.8,
                    kind: (i % 3) as u8,
                    hostile: i % 7 == 0,
                    damage: 1.,
                    flight: Default::default(),
                    hit_mask: 0,
                    bounced: 0,
                });
            }
            for i in 0..120 {
                g.motes.push(cave::Mote {
                    pos: V2::new(20. + (i % 40) as f32 * 8., 100. + (i / 40) as f32 * 20.),
                    vel: V2::ZERO,
                    life: 0.1,
                    kind: (i % 5) as u8,
                });
            }
        }
        if scene == 2 {
            g.field.rect(220, 25, 1, 170, Matter::Rock);
            g.field.rect(30, 150, 100, 30, Matter::Water);
            for i in 0..32 {
                g.feedback.push(
                    V2::new(45. + (i % 10) as f32 * 24., 95. + (i / 10) as f32 * 20.),
                    [
                        CueKind::Cast,
                        CueKind::Hit,
                        CueKind::Blast,
                        CueKind::Damage,
                        CueKind::Cache,
                        CueKind::Seal,
                        CueKind::Rest,
                        CueKind::Step,
                    ][i % 8],
                );
            }
        }
        let mut b = vec![24; WIDTH * HEIGHT * 4];
        let mask = vec![192; WIDTH * HEIGHT];
        let mut times = Vec::new();
        for i in 0..200 {
            b.fill(24);
            let start = std::time::Instant::now();
            let mut p = Paint::new(&mut b);
            p.visibility = Some(&mask);
            art52::emissives(&mut p, &g, 0, 0);
            view66::draw_current(&mut p, &g, 0, 0);
            p.visibility = None;
            style76::hero(&mut p, &g, (192, 108), 0);
            style76::flask(&mut p, &g, g.pos, cave::flask::Action::Fill, (0, 0));
            std::hint::black_box(&b);
            if i >= 20 {
                times.push(start.elapsed().as_secs_f64() * 1000.);
            }
        }
        if let Ok(dir) = std::env::var("EMBERFIELD_OBJECT77_FRAMES") {
            std::fs::create_dir_all(&dir).unwrap();
            let mut ppm = format!("P6\n{} {}\n255\n", WIDTH, HEIGHT).into_bytes();
            for pixel in b.chunks_exact(4) {
                ppm.extend_from_slice(&pixel[..3]);
            }
            std::fs::write(
                std::path::Path::new(&dir).join(format!("objects-{scene}.ppm")),
                ppm,
            )
            .unwrap();
        }
        times.sort_by(f64::total_cmp);
        let hash = b.iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ *b as u64).wrapping_mul(0x100000001b3)
        });
        println!(
            "OBJECT77 scene={scene} p50_ms={:.5} p95_ms={:.5} digest={hash:016x}",
            times[89], times[170]
        );
    }
}
