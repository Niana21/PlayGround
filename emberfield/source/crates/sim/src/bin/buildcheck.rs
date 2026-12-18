//! Exhaustive legal-vow stress matrix, not a balance or phone benchmark.
use emberfield_sim::{
    Balance, Game, Phase, Upgrade, V2, arsenal::Hero, save::Profile, vows::Vow, world::Biome,
};
fn main() {
    let mut slots = vec![[None; 2]];
    for a in Vow::ALL {
        slots.push([Some(a), None]);
    }
    for (i, a) in Vow::ALL.into_iter().enumerate() {
        for b in Vow::ALL.into_iter().skip(i + 1) {
            if a.compatible(b) {
                slots.push([Some(a), Some(b)]);
            }
        }
    }
    assert_eq!(slots.len(), 35);
    println!(
        "biome,hero,vow1,vow2,ticks,kills,peak_enemies,peak_bolts,peak_arcs,peak_zones,vow_bursts,vow_healing"
    );
    for biome in Biome::ALL {
        for hero in Hero::ALL {
            for loadout in &slots {
                let mut g = Game::in_biome(20261207, Balance::bundled().unwrap(), biome);
                g.select_hero(hero);
                g.apply_progression(&Profile {
                    talents: [5; 6],
                    ..Default::default()
                });
                g.apply_vows(*loadout).unwrap();
                g.set_view_half(V2::new(1066.0, 360.0));
                // Deliberately injected late build for interaction/cap coverage, not natural progression.
                for u in [
                    Upgrade::Damage,
                    Upgrade::Haste,
                    Upgrade::Speed,
                    Upgrade::Magnet,
                    Upgrade::Regen,
                    Upgrade::Critical,
                    Upgrade::Multishot,
                    Upgrade::Orbit,
                    Upgrade::Nova,
                    Upgrade::Lightning,
                    Upgrade::Flame,
                    Upgrade::Frost,
                ] {
                    for _ in 0..5 {
                        g.grant_upgrade(u);
                    }
                }
                g.evolutions = [true; 6];
                for i in 0..60 {
                    let a = i as f32 * 2.39996;
                    g.spawn_enemy(
                        emberfield_sim::stage::species(biome)[i % 2],
                        V2::new(a.cos(), a.sin()) * (100.0 + (i % 20) as f32 * 8.0),
                    );
                }
                let (mut peak, mut bolts, mut arcs, mut zones) = (0, 0, 0, 0);
                for tick in 0..1800 {
                    g.player.hp = g.player.max_hp * 0.5;
                    while g.phase == Phase::Choosing {
                        g.choose(0);
                    }
                    if tick % 180 == 0 {
                        g.dash();
                    }
                    let a = tick as f32 * 0.017;
                    let input = if tick % 240 < 120 {
                        V2::ZERO
                    } else {
                        V2::new(a.cos(), a.sin())
                    };
                    g.tick(input);
                    assert!(
                        g.player.pos.finite()
                            && g.player.hp.is_finite()
                            && g.metrics.damage_dealt.is_finite()
                    );
                    assert!(g.enemies.iter().all(|e| e.pos.finite() && e.hp.is_finite()));
                    assert!(
                        g.bolts
                            .iter()
                            .all(|b| b.pos.finite() && b.damage.is_finite())
                    );
                    assert!(
                        g.remains
                            .iter()
                            .all(|r| r.pos.finite() && r.velocity.finite())
                    );
                    assert!(
                        g.enemies.len() <= g.balance.max_enemies
                            && g.bolts.len() <= 256
                            && g.arcs.len() <= 32
                            && g.zones.len() <= 12
                            && g.hazards.len() <= 128
                            && g.gems.len() <= 600
                            && g.remains.len() <= 768
                            && g.numbers.len() <= 96
                            && g.loot.len() <= 32
                    );
                    assert!(matches!(g.phase, Phase::Running | Phase::Choosing));
                    peak = peak.max(g.enemies.len());
                    bolts = bolts.max(g.bolts.len());
                    arcs = arcs.max(g.arcs.len());
                    zones = zones.max(g.zones.len());
                }
                println!(
                    "{biome:?},{hero:?},{},{},{},{},{peak},{bolts},{arcs},{zones},{},{:.1}",
                    loadout[0].map_or("none", Vow::key),
                    loadout[1].map_or("none", Vow::key),
                    g.ticks,
                    g.kills,
                    g.metrics.vow_bursts,
                    g.metrics.vow_healing
                );
            }
        }
    }
}
