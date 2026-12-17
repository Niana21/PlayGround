//! Focused no-flame combat replay for orbital-allocation compatibility.
use emberfield_sim::{Balance, Game, V2, arsenal::Hero};
use std::hash::{DefaultHasher, Hash, Hasher};
fn main() {
    println!("seed,hero,haste,state_hash,distinct_bolts");
    for seed in 0..32 {
        for hero in Hero::ALL {
            for haste in [1.0, 3.0, 5.0] {
                let mut b = Balance::bundled().unwrap();
                b.spawn_interval = 10000.0;
                b.boss_at = 10000.0;
                let mut g = Game::new(seed, b);
                g.select_hero(hero);
                g.player.hp = 10000.0;
                g.player.max_hp = 10000.0;
                g.player.haste = haste;
                g.player.flame = 0;
                g.player.lightning = 2;
                g.player.frost = 2;
                g.player.orbit = 3;
                g.player.critical = 0.15;
                for n in 0..16 {
                    let a = n as f32 * std::f32::consts::TAU / 16.0;
                    g.spawn_enemy(n % 3, g.player.pos + V2::new(a.cos(), a.sin()) * 180.0);
                    g.enemies[n].hp = 100000.0;
                }
                let mut hasher = DefaultHasher::new();
                let mut fired = std::collections::BTreeSet::new();
                for tick in 0..90 {
                    g.tick(if tick < 45 {
                        V2::new(1.0, 0.0)
                    } else {
                        V2::new(0.0, 1.0)
                    });
                    for b in &g.bolts {
                        fired.insert(b.id);
                    }
                    let mut p = g.player.clone();
                    p.attack_flash = 0.0;
                    format!(
                        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}",
                        p, g.enemies, g.bolts, g.zones, g.arcs, g.phase, g.kills
                    )
                    .hash(&mut hasher);
                }
                println!(
                    "{seed},{},{haste},{:016x},{}",
                    hero.key(),
                    hasher.finish(),
                    fired.len()
                );
            }
        }
    }
}
