//! Reproducible scripted diagnostics, NOT a human playtest or Android benchmark.
use emberfield_sim::{Balance, Game, Phase, Upgrade, V2, arsenal::Hero, world::Biome};
fn main() {
    println!(
        "biome,hero,seed,route,seconds,result,level,kills,hp,peak_enemies,culls,priority_returns,event_spawns,passives,evolutions"
    );
    for biome in Biome::ALL {
        for hero in Hero::ALL {
            for seed in [77, 20261207] {
                for straight in [false, true] {
                    let mut g = Game::in_biome(seed, Balance::bundled().unwrap(), biome);
                    g.select_hero(hero);
                    g.set_view_half(V2::new(800.0, 360.0));
                    let mut peak = 0;
                    for tick in 0..9001 {
                        while g.phase == Phase::Choosing {
                            let desired = [
                                Upgrade::Orbit,
                                Upgrade::Damage,
                                Upgrade::Multishot,
                                Upgrade::Regen,
                                Upgrade::Magnet,
                                Upgrade::Haste,
                                Upgrade::Frost,
                                Upgrade::Vitality,
                                Upgrade::Armor,
                            ];
                            let choice = desired
                                .iter()
                                .find_map(|u| g.choices.iter().position(|c| c == u))
                                .unwrap_or(0);
                            assert!(g.choose(choice));
                        }
                        if g.phase != Phase::Running {
                            break;
                        }
                        let angle = if straight { 0.25 } else { tick as f32 * 0.003 };
                        if tick % 180 == 0 {
                            g.dash();
                        }
                        g.tick(V2::new(angle.cos(), angle.sin()));
                        peak = peak.max(g.enemies.len());
                        assert!(g.player.pos.finite() && g.player.hp.is_finite());
                        assert!(g.enemies.len() <= g.balance.max_enemies);
                        assert!(g.remains.len() <= emberfield_sim::remains::MAX_REMAINS);
                    }
                    println!(
                        "{biome:?},{hero:?},{seed},{},{:.1},{:?},{},{},{:.1},{peak},{},{},{},{},{}",
                        if straight { "travel" } else { "circle" },
                        g.elapsed,
                        g.phase,
                        g.level,
                        g.kills,
                        g.player.hp,
                        g.metrics.distant_culls,
                        g.metrics.priority_returns,
                        g.metrics.event_spawns,
                        g.passive_slots(),
                        g.evolutions.iter().filter(|e| **e).count()
                    );
                }
            }
        }
    }
}
