//! Controls-only after explicitly prepared, rock-supported staging arrival.
//! Reports every failure; round trips must land/refuel at both ends.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Outcome},
    cave_world::{World, nature, seams},
};
fn clear(g: &Cave, s: &seams::Seam) -> bool {
    (s.x - 4..=s.x + s.width + 4).all(|x| !g.blocked(V2::new(x as f32, s.y as f32)))
}
pub fn attempt(
    g: &mut Cave,
    s: &seams::Seam,
    access: seams::access::Access,
    start_right: bool,
) -> serde_json::Value {
    let seed = g.world.seed;
    let start_tick = g.tick;
    let (home, away) = if start_right {
        (access.right, access.left)
    } else {
        (access.left, access.right)
    };
    let mut phase = 0;
    let mut opened_at = None;
    let mut arrival = None;
    let mut finish = None;
    let mut grounded_shots = 0;
    let mut recharging = false;
    for t in 0..3000 {
        let opened = clear(g, s);
        if opened && opened_at.is_none() {
            opened_at = Some(t);
        }
        if phase == 0 && g.grounded && g.fuel > 96. {
            phase = 1;
        }
        if phase == 1 && opened {
            phase = 2;
        }
        if phase == 3 && g.grounded && g.fuel > 96. && (g.pos - away).length() < 3. {
            arrival = Some(t);
            phase = 4;
        }
        if phase == 5 && g.grounded && g.fuel > 96. && (g.pos - home).length() < 3. {
            finish = Some(t);
            break;
        }
        let towards_right = if phase < 4 { !start_right } else { start_right };
        let far = if towards_right { s.right() } else { s.left() };
        let crossed = if towards_right {
            g.pos.x >= far.x
        } else {
            g.pos.x <= far.x
        };
        if phase == 2 && crossed {
            phase = 3;
        }
        if phase == 4 && crossed {
            phase = 5;
        }
        if g.fuel < 24. {
            recharging = true;
        }
        if g.grounded && g.fuel > 96. {
            recharging = false;
        }
        let mouth = if start_right {
            s.right() + V2::new(3., 0.)
        } else {
            s.left() - V2::new(3., 0.)
        };
        let target = match phase {
            0 => home,
            1 => {
                if recharging {
                    home
                } else {
                    mouth
                }
            }
            2 | 4 => far,
            3 => away,
            _ => home,
        };
        let mut dx = target.x - g.pos.x;
        if (phase == 2 || phase == 4) && (g.pos.y - s.y as f32).abs() > 2. {
            dx = 0.;
        }
        let landing = (matches!(phase, 0 | 3 | 5) || phase == 1 && recharging)
            && (g.pos - target).x.abs() < 2.
            && g.pos.y < target.y + 1.;
        let thrust = !recharging && !landing && g.pos.y + g.vel.y * 0.10 > target.y - 0.3;
        let sweep = ((t / 7) % 5) as f32 * 4. - 8.;
        let face = if start_right {
            s.x - 1
        } else {
            s.x + s.width + 1
        };
        // Preserve original1500tick policy for direct historical comparison.
        // Then permit an explicitly reported controls-only nearest-cell retry.
        let row = s.y + sweep as i32;
        let blocker = if start_right {
            (s.x..s.x + s.width)
                .rev()
                .find(|&x| g.field.get(x, row).solid())
        } else {
            (s.x..s.x + s.width).find(|&x| g.field.get(x, row).solid())
        };
        let aim_x = if t < 1500 {
            face
        } else {
            blocker.unwrap_or(face)
        };
        let aim = V2::new(aim_x as f32 - g.pos.x, row as f32 - g.pos.y);
        let fire = phase == 1 && !opened && !recharging;
        if fire && g.grounded {
            grounded_shots += 1;
        }
        g.step(Controls {
            axis: (dx * 0.35).clamp(-1., 1.),
            jump: false,
            thrust,
            fire,
            aim,
            wand: 0,
        });
        if g.outcome != Outcome::Playing {
            break;
        }
    }
    let passed = finish.is_some();
    println!(
        "seed{seed} {:?} right{start_right} pass{passed} phase{phase} open{opened_at:?} away{arrival:?} pos{:?} hp{} fuel{}",
        s.province, g.pos, g.hp, g.fuel
    );
    serde_json::json!({"seed":seed,"province":format!("{:?}",s.province),"seam":[s.x,s.y,s.width],"start_right":start_right,"home":[home.x,home.y],"away":[away.x,away.y],"passed":passed,"open_tick":opened_at,"away_landed_and_recharged_tick":arrival,"home_landed_and_recharged_tick":finish,"grounded_firing_ticks":grounded_shots,"end_hp":g.hp,"end_fuel":g.fuel,"end_phase":phase,"end_position":[g.pos.x,g.pos.y],"ticks":g.tick-start_tick,"passed_in_legacy_1500_budget":finish.is_some_and(|t|t<1500),"pilot_policy":"Original far-lip pilot first1500ticks unchanged; remaining1500 retry nearest real blocking cell using same stock resources; no reset/teleport/heal"})
}
fn run(seed: u32, s: &seams::Seam, start_right: bool) -> serde_json::Value {
    let mut g = Cave::new(seed);
    let access = seams::access::inspect(&g.field, s).unwrap();
    let (home, _away) = if start_right {
        (access.right, access.left)
    } else {
        (access.left, access.right)
    };
    g.pos = home;
    g.vel = V2::ZERO;
    g.foes.clear();
    g.flora = Default::default();
    g.offers.clear();
    for c in &mut g.world.caches {
        c.taken = true;
    }
    attempt(&mut g, s, access, start_right)
}
fn main() {
    let mut rows = Vec::new();
    for seed in [0, 1, 2, 41, 42, 778, 123456, u32::MAX] {
        let w = World::plan(seed);
        let f = nature::rasterize_base(&w);
        for s in seams::plan(&w, &f) {
            for side in [false, true] {
                rows.push(run(seed, &s, side));
            }
        }
    }
    let pass = rows.iter().filter(|r| r["passed"] == true).count();
    let status = pass >= 6;
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":if status{"PASS"}else{"FAIL"},"attempts":rows,"successful_round_trips":pass,"prepared_rock_landing_arrival":true,"enemies_and_flora_suppressed":true,"controls_only_after_preparation":true,"stock_hero_stats_starter_wand_regeneration_and_terrain":true,"limits":"Not surface arrival,not all seams/approaches/all seeds or combat balance. Every attempt/failure retained. Landing and fuel observed at both ends; no terrain edits or boosted fuel after preparation.","physical_android_tested":false});
    if let Some(p) = std::env::args().nth(1) {
        std::fs::write(p, serde_json::to_string_pretty(&out).unwrap() + "\n").unwrap();
    }
    assert!(status, "Only{pass}roundtrips");
}
