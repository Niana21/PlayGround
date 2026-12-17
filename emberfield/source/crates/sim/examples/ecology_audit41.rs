//! Reproducible local-AI/material audit; CPU timings are not client/phone FPS.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Field, Foe, Matter, ecology},
    cave_world::{Biome, World},
};
use std::{hint::black_box, time::Instant};
fn actor() -> Foe {
    Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: V2::new(100., 100.),
        origin: V2::new(100., 100.),
        hp: 18.,
        cooldown: 1.,
        phase: 0.,
        kind: 0,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(100., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
fn timing(mut values: Vec<f64>) -> serde_json::Value {
    values.sort_by(f64::total_cmp);
    serde_json::json!({"samples":values.len(),"p50_ms":values[values.len()/2],"p95_ms":values[values.len()*95/100],"p99_ms":values[values.len()*99/100]})
}
fn main() {
    let mut out = serde_json::json!({"status":"PASS","version":env!("CARGO_PKG_VERSION"),"physical_android_tested":false,"minimum_120fps_verified":false,"scope":"Local bounded steering, generated geology and simulation kernel only; not full-client FPS or global pathfinding"});
    let mut scenes = vec![];
    for (name, material) in [
        ("rock", Matter::Rock),
        ("hot-fire", Matter::Fire),
        ("oil", Matter::Oil),
        ("water", Matter::Water),
    ] {
        let mut f = Field::empty();
        f.rect(108, 94, 2, 13, material);
        let mut a = actor();
        let mut path = vec![];
        for tick in 0..600 {
            ecology::steer(&f, &mut a, V2::new(120., 100.));
            assert!(!ecology::blocked(&f, a.pos));
            if material != Matter::Rock {
                assert_eq!(ecology::risk(&f, a.pos), 0);
            }
            if tick % 30 == 0 {
                path.push(serde_json::json!([a.pos.x, a.pos.y]));
            }
        }
        assert!(
            (a.pos - V2::new(120., 100.)).length() < 3.,
            "{name} {:?}",
            a.pos
        );
        scenes.push(serde_json::json!({"scene":name,"ticks":600,"reached_local_goal":true,"no_body_intersection":true,"trajectory_1hz":path}));
    }
    out["local_detours"] = serde_json::json!(scenes);
    let mut shares = vec![];
    let mut runs = vec![];
    for seed in [0, 1, 41, 42, 778, u32::MAX] {
        let w = World::plan(seed);
        let f = w.rasterize();
        let mut solid = [0usize; 3];
        let mut soil = [0usize; 3];
        let mut ranged = [0usize; 3];
        let mut all = [0usize; 3];
        let bi = |y: f32| match Biome::at(y) {
            Biome::Mine => 0,
            Biome::Cistern => 1,
            Biome::Cinders => 2,
        };
        for y in 5..emberfield_sim::cave::H - 5 {
            for x in 5..emberfield_sim::cave::W - 5 {
                let m = f.get(x as i32, y as i32);
                let b = bi(y as f32);
                solid[b] += usize::from(matches!(m, Matter::Rock | Matter::Soil));
                soil[b] += usize::from(m == Matter::Soil);
            }
        }
        for (p, k) in &w.enemy_spawns {
            let b = bi(p.y);
            all[b] += 1;
            ranged[b] += usize::from(*k == 1);
            assert!(!ecology::blocked(&f, *p));
        }
        shares.push(serde_json::json!({"seed":seed,"rock_plus_soil":solid,"soil":soil,"enemies":all,"ranged":ranged}));
        let mut c = Cave::new(seed);
        let mut times = vec![];
        let mut samples = 0;
        let mut intersections = 0;
        for room in [0, 10, 24, 43] {
            c.pos = c.world.rooms[room].center;
            for _ in 0..120 {
                let start = Instant::now();
                c.step(Controls::default());
                times.push(start.elapsed().as_secs_f64() * 1000.);
                for a in &c.foes {
                    if ecology::awake(a.pos, c.pos) {
                        samples += 1;
                        intersections += usize::from(ecology::blocked(&c.field, a.pos));
                    }
                }
            }
        }
        // Dynamic sand can entomb NPCs; report rather than silently allowing teleport.
        runs.push(serde_json::json!({"seed":seed,"ticks":480,"active_body_samples":samples,"dynamic_body_intersections_reported":intersections,"simulation_tick_cpu":timing(times)}));
    }
    out["generated_worlds"] = serde_json::json!(shares);
    out["ordinary_world_runs"] = serde_json::json!(runs);
    let mut f = Field::empty();
    f.rect(104, 70, 3, 60, Matter::Rock);
    let mut times = vec![];
    let mut maximum = 0;
    for _ in 0..1000 {
        let t = Instant::now();
        let p = black_box(ecology::plan(
            black_box(&f),
            V2::new(100., 100.),
            V2::new(140., 100.),
        ));
        times.push(t.elapsed().as_secs_f64() * 1000.);
        maximum = maximum.max(p.expanded);
    }
    assert!(maximum as usize <= ecology::EXPANSIONS);
    out["blocked_plan_cpu"] = timing(times);
    out["maximum_search_expansions"] = serde_json::json!(maximum);
    out["queue_nodes"] = serde_json::json!(ecology::NODES);
    let path = std::env::args().nth(1).expect("output json");
    std::fs::write(path, serde_json::to_string_pretty(&out).unwrap() + "\n").unwrap();
    println!(
        "PASS4local600tick detours/6generated480tick worlds/1000bounded plans; no phone/FPS claim"
    );
}
