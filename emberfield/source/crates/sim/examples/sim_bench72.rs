//! Bounded prepared CPU workloads; never a GPU/phone/FPS measurement.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Field, Matter},
    cave_wand::Rune,
};
use std::time::Instant;
fn main() {
    let mut rows = vec![];
    for name in [
        "idle71",
        "combat71",
        "crowd71",
        "dig72",
        "homing72",
        "bounce72",
        "stress-dig72",
        "stress-homing72",
        "stress-bounce72",
    ] {
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.pos = V2::new(150., 130.);
        c.world.benches.clear();
        c.world.caches.clear();
        c.world.rested = [true; 3];
        c.flora = Default::default();
        c.offers.clear();
        c.field.rect(50, 139, 800, 3, Matter::Bedrock);
        c.field.rect(250, 90, 1, 49, Matter::Bedrock);
        if name != "crowd71" && !name.contains("homing72") {
            c.foes.clear();
        }
        if name == "crowd71" || name.contains("homing72") {
            for (i, f) in c.foes.iter_mut().enumerate() {
                f.pos = V2::new(180. + (i % 12) as f32 * 4., 100. + (i / 12) as f32 * 5.);
                f.origin = f.pos;
                f.hp = 1000.;
                f.cooldown = 100.;
                f.kind = 2;
            }
        }
        let find = |s: &str| Rune::ALL.into_iter().find(|r| r.name() == s);
        let special = match name {
            "dig72" | "stress-dig72" => find("БУР"),
            "homing72" | "stress-homing72" => find("НАВЕДЕНИЕ"),
            "bounce72" | "stress-bounce72" => find("ОТСКОК"),
            _ => None,
        };
        if name.ends_with("72") && special.is_none() {
            continue;
        }
        if let Some(r) = special {
            c.wands[0].deck = [r, Rune::Twin, Rune::Spark];
        }
        if name == "dig72" {
            c.field.rect(171, 98, 60, 40, Matter::Soil);
        }
        for w in &mut c.wands {
            w.maximum = 10000.;
            w.mana = 10000.;
            w.regen = 2000.;
            w.delay = 0.034;
            w.recharge = 0.034;
        }
        let fire = name != "idle71" && name != "crowd71";
        let mut times = vec![];
        let mut peak = 0;
        for t in 0..150 {
            c.pos = V2::new(150., 130.);
            c.vel = V2::ZERO;
            c.hp = 100.;
            c.invuln = 1.;
            let input = Controls {
                fire,
                aim: V2::new(1., -0.15),
                ..Default::default()
            };
            if name.starts_with("stress-")
                && let Some(mut s) = c.shots.first().copied()
            {
                s.pos = V2::new(150., 110.);
                s.life = 1.;
                s.vel = V2::new(65., 0.);
                c.shots.clear();
                c.shots.resize(160, s);
            }
            let start = Instant::now();
            c.step(input);
            let ns = start.elapsed().as_nanos() as u64;
            if t >= 30 {
                times.push(ns);
            }
            peak = peak.max(c.shots.len());
        }
        times.sort_unstable();
        rows.push(serde_json::json!({"scene":name,"p50_ns":times[60],"p95_ns":times[114],"max_ns":times[119],"ticks":120,"peak_shots":peak,"shot_bytes":std::mem::size_of::<emberfield_sim::cave::Shot>(),"flask_bytes":std::mem::size_of::<emberfield_sim::cave::flask::Flask>()}));
    }
    println!("{}", serde_json::to_string(&rows).unwrap());
}
