//! Prepared starts at unchanged generated seams; real controls thereafter.
//! Not natural surface approaches, all-seam traversability or Android proof.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, flora},
    cave_world::{World, nature, seams},
};
fn main() {
    let mut rows = Vec::new();
    for seed in [0, 41, 42] {
        let w = World::plan(seed);
        let base = nature::rasterize_base(&w);
        let ss = seams::plan(&w, &base);
        for (index, s) in ss.iter().enumerate() {
            let mut g = Cave::new(seed);
            g.pos = s.left();
            g.vel = V2::ZERO;
            g.foes.clear();
            g.flora = flora::Flora::default();
            g.offers.clear();
            for c in &mut g.world.caches {
                c.taken = true;
            }
            let mut opened = false;
            let mut crossed = false;
            let mut corridor_cross = true;
            let mut open_tick = 0;
            let mut recharging = false;
            for tick in 0..600 {
                let clear = (s.x - 4..=s.x + s.width + 4)
                    .all(|x| !g.blocked(V2::new(x as f32, s.y as f32)));
                if clear && !opened {
                    opened = true;
                    open_tick = tick;
                }
                let x_goal = if opened {
                    s.right().x + 5.
                } else {
                    s.left().x - 3.
                };
                let mut axis = ((x_goal - g.pos.x) * 0.3).clamp(-1., 1.);
                if opened && (g.pos.y - s.y as f32).abs() > 2.5 {
                    axis = 0.;
                }
                let target_y = s.y as f32;
                if g.fuel < 10. {
                    recharging = true;
                }
                if g.grounded && g.fuel > 95. {
                    recharging = false;
                }
                let thrust = !recharging && g.pos.y + g.vel.y * 0.1 > target_y - 0.5;
                let sweep = (((tick / 5) % 5) as f32 - 2.) * 5.;
                let aim = V2::new(
                    (s.x + s.width + 3) as f32 - g.pos.x,
                    target_y + sweep - g.pos.y,
                );
                g.step(Controls {
                    axis,
                    jump: !recharging && g.grounded && g.pos.y > target_y + 3.,
                    thrust,
                    aim,
                    fire: !opened,
                    wand: 0,
                });
                if opened && g.pos.x > s.x as f32 + 3. && g.pos.x < (s.x + s.width - 3) as f32 {
                    corridor_cross &= (g.pos.y - target_y).abs() < 4.;
                }
                if opened && g.pos.x > s.right().x && corridor_cross {
                    crossed = true;
                    break;
                }
                if g.hp <= 0. || (g.pos.y - target_y).abs() > 160. {
                    break;
                }
            }
            println!(
                "seed{seed} index{index} {:?} opened{opened} crossed{crossed} at{:?} hp{} tick{}",
                s.province, g.pos, g.hp, g.tick
            );
            if crossed {
                rows.push(serde_json::json!({"seed":seed,"index":index,"province":format!("{:?}",s.province),"seam":[s.x,s.y,s.width],"detour":s.detour,"direct":s.direct(),"open_tick":open_tick,"ticks":g.tick,"hp":g.hp,"fuel":g.fuel,"crossed_in_corridor":true}));
            }
        }
    }
    let pass = rows.len() >= 3;
    let out = serde_json::json!({"status":if pass{"PASS"}else{"FAIL"},"version":env!("CARGO_PKG_VERSION"),"successful_selected_cases":rows,"prepared_start_and_enemy_flora_suppression":true,"terrain_hero_stats_wands_unedited_after_start":true,"controls_only_after_preparation":true,"limits":"Starts relocated to real generated seam mouths; enemies/flora disabled, caches taken for isolation. Natural terrain and starterSpark/regen/fuel unchanged. Failed approaches retained in log; not all seams/fuel trajectories/surface approaches proven.","physical_android_tested":false});
    if let Some(p) = std::env::args().nth(1) {
        std::fs::write(p, serde_json::to_string_pretty(&out).unwrap() + "\n").unwrap();
    }
    assert!(pass);
}
