//!64 live grounded actors chasing a moving invulnerable hero, no spawn extras.
use emberfield_sim::{Balance, Game, V2, stage, world::Biome};
fn main() {
    println!("version,biome,radius,ticks,actors,ever_near_100,wall_violations,kills,remains");
    for b in Biome::ALL {
        for r in [10.0, 30.0] {
            let mut balance = Balance::bundled().unwrap();
            balance.max_enemies = 65;
            balance.spawn_interval = 10000.0;
            balance.boss_at = 10000.0;
            balance.run_seconds = 10000.0;
            balance.enemies[0].radius = r;
            balance.enemies[0].speed = 100.0;
            balance.enemies[0].hp = 100000.0;
            let mut g = Game::in_biome(42, balance, b);
            g.player.invuln = 10000.0;
            g.player.damage = 0.0;
            g.player.speed = 60.0;
            g.set_view_half(V2::new(2048.0, 1440.0));
            g.tick(V2::ZERO);
            g.enemies.clear();
            g.bolts.clear();
            for n in 0..64 {
                let a = n as f32 * std::f32::consts::TAU / 64.0;
                g.spawn_enemy(0, V2::new(a.cos(), a.sin()) * 700.0);
            }
            let ids: Vec<_> = g.enemies.iter().map(|e| e.id).collect();
            let mut near = [false; 64];
            let mut violations = 0;
            for tick in 0..1800 {
                let a = tick as f32 * 0.005;
                g.tick(V2::new(a.cos(), a.sin()));
                assert_eq!(g.enemies.len(), 64);
                for e in &g.enemies {
                    assert!(e.pos.finite());
                    let i = ids.iter().position(|id| *id == e.id).unwrap();
                    near[i] |= (e.pos - g.player.pos).length() < 100.0;
                    violations += usize::from(stage::resolve(42, b, e.pos, e.radius) != e.pos);
                }
            }
            assert_eq!(violations, 0);
            println!(
                "{},{b:?},{r},1800,64,{},0,{},{}",
                env!("CARGO_PKG_VERSION"),
                near.iter().filter(|x| **x).count(),
                g.kills,
                g.remains.len()
            );
        }
    }
}
