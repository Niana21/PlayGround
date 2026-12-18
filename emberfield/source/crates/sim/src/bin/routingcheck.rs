//! Frozen pursuit fixtures shared by pre/post versions. Single grounded actor,
//! stationary invulnerable hero, no build injection beyond zero outgoing damage.
//! Arrival is within80units, not a guarantee about800-enemy crowd navigation.
use emberfield_sim::{
    Balance, Game, V2,
    stage::{self, CELL, Region},
    world::Biome,
};
fn occluded(seed: u64, b: Biome, p: V2) -> bool {
    (1..40).any(|n| stage::at(seed, b, p * (n as f32 / 40.0)) == Region::Wall)
}
// Keep the frozen audition angles byte-identical across baseline/current.
#[allow(clippy::approx_constant)]
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let extended = args.iter().any(|a| a == "--extended");
    let isolated = extended || args.iter().any(|a| a == "--isolated");
    assert!(args.iter().all(|a| a == "--extended" || a == "--isolated"));
    let seeds: &[u64] = if extended {
        &[1, 42, 999, 77, 65537]
    } else {
        &[1, 42, 999]
    };
    println!("version,biome,seed,radius,case,start_x,start_y,arrived,seconds,remaining");
    for b in Biome::ALL {
        for &seed in seeds {
            for &radius in if extended {
                &[10.0, 16.0, 30.0][..]
            } else {
                &[10.0, 30.0][..]
            } {
                let mut starts = Vec::new();
                let bound = if extended { 12 } else { 7 };
                for y in -bound..=bound {
                    for x in -bound..=bound {
                        let p = V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                        if stage::at(seed, b, p) != Region::Wall
                            && p.length() > 400.0
                            && p.length() < if extended { 1800.0 } else { 1100.0 }
                            && occluded(seed, b, p)
                        {
                            starts.push(p);
                        }
                    }
                }
                starts.sort_by(|a, b| a.length_sq().total_cmp(&b.length_sq()));
                // Abyss has no opaque walls: also retain open-field control fixtures.
                if starts.is_empty() {
                    starts = (0..if extended { 12 } else { 6 })
                        .map(|i| {
                            let a = i as f32 * if extended { 0.5235 } else { 1.047 };
                            V2::new(a.cos(), a.sin()) * 640.0
                        })
                        .collect();
                }
                if extended && starts.len() > 12 {
                    let len = starts.len();
                    starts = (0..12).map(|n| starts[n * (len - 1) / 11]).collect();
                }
                for (case, start) in starts
                    .into_iter()
                    .take(if extended { 12 } else { 6 })
                    .enumerate()
                {
                    let mut balance = Balance::bundled().unwrap();
                    if isolated {
                        balance.max_enemies = 2;
                        // Configure footprint BEFORE spawn resolves geometry.
                        balance.enemies[0].radius = radius;
                    }
                    balance.spawn_interval = 10000.0;
                    balance.boss_at = 10000.0;
                    balance.run_seconds = 10000.0;
                    let mut g = Game::in_biome(seed, balance, b);
                    g.set_view_half(V2::new(2048.0, 1440.0));
                    g.player.invuln = 10000.0;
                    g.player.damage = 0.0;
                    g.tick(V2::ZERO);
                    g.enemies.clear();
                    g.bolts.clear();
                    g.spawn_enemy(0, start);
                    g.enemies[0].radius = radius;
                    g.enemies[0].speed = 100.0;
                    g.enemies[0].hp = 100000.0;
                    g.enemies[0].max_hp = 100000.0;
                    let mut arrived = false;
                    let mut ticks = 0;
                    for _ in 0..1800 {
                        g.tick(V2::ZERO);
                        if isolated {
                            assert_eq!(g.enemies.len(), 1);
                        }
                        ticks += 1;
                        if (g.enemies[0].pos - g.player.pos).length() < 80.0 {
                            arrived = true;
                            break;
                        }
                    }
                    println!(
                        "{},{b:?},{seed},{radius},{case},{:.1},{:.1},{arrived},{:.3},{:.2}",
                        env!("CARGO_PKG_VERSION"),
                        start.x,
                        start.y,
                        ticks as f32 / 30.0,
                        (g.enemies[0].pos - g.player.pos).length()
                    );
                }
            }
        }
    }
}
