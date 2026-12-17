//! Identical harness for0.12/0.13: run at340 while a captured gem follows.
use emberfield_sim::{Balance, Game, V2, world::Biome};
fn main() {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.max_enemies = 2;
    b.boss_at = 10000.0;
    let mut g = Game::in_biome(42, b, Biome::Storm);
    g.player.invuln = 10000.0;
    g.player.damage = 0.0;
    g.player.speed = 340.0;
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g.spawn_enemy(0, V2::new(0.0, -300.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.gems.len(), 1);
    g.gems[0].attracted = true;
    println!("version,collected,seconds,distance,xp");
    let mut ticks = 0;
    for _ in 0..120 {
        g.tick(V2::new(0.0, 1.0));
        ticks += 1;
        if g.gems.is_empty() {
            break;
        }
    }
    println!(
        "{},{},{:.3},{:.3},{}",
        env!("CARGO_PKG_VERSION"),
        g.gems.is_empty(),
        ticks as f32 / 30.0,
        g.gems
            .first()
            .map_or(0.0, |a| (a.pos - g.player.pos).length()),
        g.xp
    );
}
