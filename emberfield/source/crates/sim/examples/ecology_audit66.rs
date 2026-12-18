//! Paired native CPU kernel audit: unchanged published65 steering vs current.
//! Artificial arenas, not whole-frame, phone, balance or FPS evidence.
use emberfield_sim::{V2, cave::*};
use std::{hint::black_box, time::Instant};
#[allow(dead_code)]
#[path = "reference66/ecology65.rs"]
mod old;
fn foe(kind: u8) -> Foe {
    Foe {
        pos: V2::new(100., 100.),
        origin: V2::new(100., 100.),
        hp: creatures::health(kind),
        kind,
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        cooldown: 1.,
        phase: 0.,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(100., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
fn run(f: &Field, previous: bool) -> (f64, u64, usize, Vec<Foe>) {
    let mut actors: Vec<_> = (0..16).map(|i| foe(i % 5)).collect();
    let mut expanded = 0;
    let mut searches = 0;
    let clock = Instant::now();
    for _ in 0..120 {
        for a in &mut actors {
            let goal = black_box(V2::new(140., 100.));
            if previous {
                old::steer(black_box(f), a, goal);
            } else {
                let work = ecology::steer(black_box(f), a, goal);
                assert!(work as usize <= ecology::EXPANSIONS);
                expanded += u64::from(work);
                searches += usize::from(work > 0);
            }
            black_box(a.pos);
        }
    }
    (
        clock.elapsed().as_secs_f64() * 1000.,
        expanded,
        searches,
        actors,
    )
}
fn pct(a: &[f64], p: usize) -> f64 {
    let mut a = a.to_vec();
    a.sort_by(f64::total_cmp);
    a[(a.len() - 1) * p / 100]
}
fn main() {
    let path = std::env::args().nth(1).expect("output JSON");
    let mut scenes = vec![];
    for mode in ["open", "sealed", "detour", "heat"] {
        let mut f = Field::empty();
        match mode {
            "sealed" => {
                f.rect(96, 94, 9, 13, Matter::Bedrock);
                f.rect(97, 95, 7, 11, Matter::Air);
            }
            "detour" => f.rect(108, 94, 2, 13, Matter::Rock),
            "heat" => {
                f.rect(108, 90, 2, 20, Matter::Oil);
                f.ignite(108, 100);
            }
            _ => (),
        }
        run(&f, true);
        run(&f, false);
        let (mut before, mut after) = (vec![], vec![]);
        let (mut nodes, mut searches) = (0, 0);
        for i in 0..15 {
            let (a, b) = if i % 2 == 0 {
                (run(&f, true), run(&f, false))
            } else {
                let b = run(&f, false);
                (run(&f, true), b)
            };
            before.push(a.0);
            after.push(b.0);
            nodes = b.1;
            searches = b.2;
            for actor in &b.3 {
                assert!(!ecology::blocked(&f, actor.pos));
            }
            if mode == "sealed" {
                assert_eq!(searches, 16 * 120);
                assert!(b.3.iter().all(|a| a.pos == V2::new(100., 100.)));
            }
            if mode == "open" {
                for (a, b) in a.3.iter().zip(&b.3) {
                    assert_eq!(a.pos, b.pos);
                }
            }
        }
        scenes.push(serde_json::json!({"mode":mode,"actors":16,"ticks":120,
            "paired_samples":15,"old_ms":before,"new_ms":after,
            "old_p50_ms":pct(&before,50),"new_p50_ms":pct(&after,50),
            "old_p95_ms":pct(&before,95),"new_p95_ms":pct(&after,95),
            "new_expanded_nodes":nodes,"new_bfs_searches":searches}));
    }
    let report = serde_json::json!({"status":"PASS","baseline":"published65 unchanged source copy",
        "scope":"native CPU steering kernel / artificial arenas / not frame time or FPS", "scenes":scenes});
    std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    println!("AUDIT66_STEERING_PASS {report}");
}
