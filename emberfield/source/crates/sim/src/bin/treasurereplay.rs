//! Frozen single-chest replay: compare reward sequence before/after allocation changes.
use emberfield_sim::{
    Balance, Game, Upgrade, V2,
    arsenal::{Loot, LootKind},
};
fn main() {
    println!("seed,case,chest,rewards,embers,evolutions,player");
    for seed in 0..64 {
        for case in 0..3 {
            let mut balance = Balance::bundled().unwrap();
            balance.spawn_interval = 10000.0;
            balance.boss_at = 10000.0;
            let mut g = Game::new(seed, balance);
            if case == 1 {
                for (i, u) in [
                    Upgrade::Damage,
                    Upgrade::Haste,
                    Upgrade::Vitality,
                    Upgrade::Speed,
                    Upgrade::Magnet,
                    Upgrade::Armor,
                ]
                .into_iter()
                .enumerate()
                {
                    for _ in 0..1 + ((seed as usize + i) % 3) {
                        g.grant_upgrade(u);
                    }
                }
            }
            if case > 0 {
                g.player.orbit = if case == 1 { 3 } else { 5 };
                g.player.nova = 5;
                g.player.frost = 5;
                g.player.flame = 5;
                g.player.shots = 5;
                g.player.lightning = 5;
                g.player.magnet = 118.0;
                g.player.damage = 1.6;
                g.player.regen = 0.5;
                g.player.critical = 0.15;
                g.player.haste = 1.5;
                g.player.speed = 205.0;
            }
            for chest in 0..12 {
                g.loot.push(Loot {
                    id: 90000 + chest,
                    pos: g.player.pos,
                    kind: LootKind::Chest,
                });
                g.tick(V2::ZERO);
                println!(
                    "{seed},{case},{chest},{:?},{},{:?},{:?}",
                    g.last_treasure, g.run_embers, g.evolutions, g.player
                );
            }
        }
    }
}
