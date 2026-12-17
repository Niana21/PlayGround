//! Version-agnostic measurements, also compiled against pinned0.42baseline.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Field, Foe, Matter, ecology},
};
fn arena() -> Cave {
    let mut c = Cave::new(43);
    c.field = Field::empty();
    // Isolated laboratory: do not retain plants from the generated surface.
    c.flora = Default::default();
    c.field.rect(10, 159, 870, 4, Matter::Bedrock);
    c.pos = V2::new(100., 150.);
    c.vel = V2::ZERO;
    c.foes.clear();
    c
}
fn enemy(kind: u8) -> Foe {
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
        kind,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(100., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
fn main() {
    let mut c = arena();
    for _ in 0..60 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    let run = c.pos.x - 100.;
    let velocity = c.vel.x;
    for _ in 0..6 {
        c.step(Controls::default());
    }
    let stopped = c.vel.x;
    let mut flight = arena();
    flight.pos.y = 140.;
    for _ in 0..30 {
        flight.step(Controls {
            thrust: true,
            ..Default::default()
        });
    }
    let f = Field::empty();
    let mut foes = vec![];
    for kind in [0, 1] {
        let mut a = enemy(kind);
        let mut idle = 0;
        for _ in 0..30 {
            let before = a.pos;
            ecology::steer(&f, &mut a, V2::new(400., 100.));
            idle += usize::from((a.pos - before).length_sq() < 0.00001);
        }
        foes.push(serde_json::json!({"kind":kind,"distance_one_sim_second":a.pos.x-100.,"idle_ticks":idle}));
    }
    let mut burns = vec![];
    for (m, name) in [
        (Matter::Fire, "Fire"),
        (Matter::Wood, "Wood"),
        (Matter::Oil, "Oil"),
        (Matter::Smoke, "Smoke"),
    ] {
        let mut f = Field::empty();
        f.rect(99, 99, 3, 3, Matter::Bedrock);
        f.put(100, 100, m);
        if matches!(m, Matter::Wood | Matter::Oil) {
            assert!(f.ignite(100, 100));
        }
        let mut ticks = 0;
        while f.get(100, 100) == m && ticks < 300 {
            f.tick(V2::new(100., 100.));
            ticks += 1;
        }
        assert!(ticks < 300);
        burns.push(serde_json::json!({"matter":name,"ticks":ticks,"sim_seconds":ticks as f64/30.}));
    }
    let mut afterburn = vec![];
    for oil in [false, true] {
        let mut c = arena();
        if oil {
            c.oil_coat = 1.;
        }
        c.field.put(100, 150, Matter::Fire);
        c.step(Controls::default());
        c.field.put(100, 150, Matter::Air);
        let mut ticks = 1;
        while c.burning > 0. && ticks < 300 {
            c.step(Controls::default());
            ticks += 1;
        }
        afterburn.push(
            serde_json::json!({"oil_coated":oil,"ticks":ticks,"sim_seconds":ticks as f64/30.}),
        );
    }
    let g = Cave::new(43);
    let largest = g.foes.iter().map(|f| f.cooldown).fold(0f32, f32::max);
    let report = serde_json::json!({"status":"PASS","version":env!("CARGO_PKG_VERSION"),"scope":"Prepared clear movement strip and insulated single-cell fire fixtures; SIMseconds, not wallFPS or naturalbalance", "hero_run_distance_two_seconds":run,"hero_run_velocity":velocity,"hero_velocity_after_six_release_ticks":stopped,"hero_flight_rise_one_second":140.-flight.pos.y,"hero_flight_fuel_spent":100.-flight.fuel,"foes":foes,"burns":burns,"afterburn":afterburn,"largest_initial_enemy_cooldown_seed43":largest,"physical_android_tested":false,"minimum_120fps_verified":false});
    let path = std::env::args().nth(1).expect("output json");
    std::fs::write(path, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!(
        "PASStempo quantitative fixtures {}",
        env!("CARGO_PKG_VERSION")
    );
}
