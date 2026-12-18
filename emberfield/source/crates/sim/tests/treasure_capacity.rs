//! Expanded conservation contract: capped ground entities must not erase elite treasure.
use emberfield_sim::{
    Balance, Game, V2,
    arsenal::{Loot, LootKind},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    b.max_enemies = 100;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.invuln = 10000.0;
    // Advance and remove the initial wave before staging the reward-only scene.
    // A long spawn interval alone does not disable that initial wave.
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g.hazards.clear();
    g
}
fn fill(g: &mut Game, kind: LootKind, n: u64) {
    for id in 10000..10000 + n {
        g.loot.push(Loot {
            id,
            pos: g.player.pos + V2::new(500.0, 0.0),
            kind,
        });
    }
}
fn dead_elites(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.spawn_enemy(0, g.player.pos + V2::new(400.0, 0.0));
        let e = g.enemies.last_mut().unwrap();
        e.elite = true;
        e.hp = 0.0;
    }
}
fn collect_all(g: &mut Game) {
    for l in &mut g.loot {
        l.pos = g.player.pos;
    }
    for _ in 0..5 {
        g.tick(V2::ZERO);
    }
}
#[test]
fn thirty_third_elite_chest_is_not_erased_by_full_chest_pool() {
    let mut g = game();
    fill(&mut g, LootKind::Chest, 32);
    dead_elites(&mut g, 1);
    let ids: Vec<_> = g.loot.iter().map(|l| l.id).collect();
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 32);
    assert_eq!(g.loot.iter().map(|l| l.id).collect::<Vec<_>>(), ids);
    collect_all(&mut g);
    assert_eq!(g.treasures, 33);
}
#[test]
fn dense_elite_batch_preserves_all_seventy_two_treasures() {
    let mut g = game();
    fill(&mut g, LootKind::Chest, 32);
    dead_elites(&mut g, 40);
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 32);
    collect_all(&mut g);
    assert_eq!(g.treasures, 72);
}
#[test]
fn bomb_death_pass_also_preserves_the_chest_that_exceeds_capacity() {
    let mut g = game();
    fill(&mut g, LootKind::Chest, 31);
    g.loot.push(Loot {
        id: 20000,
        pos: g.player.pos,
        kind: LootKind::Bomb,
    });
    for _ in 0..2 {
        g.spawn_enemy(0, g.player.pos + V2::new(400.0, 0.0));
        let e = g.enemies.last_mut().unwrap();
        e.elite = true;
        e.hp = 1.0;
        e.speed = 0.0;
    }
    g.tick(V2::ZERO);
    assert_eq!(g.kills, 2);
    assert_eq!(g.loot.len(), 32);
    collect_all(&mut g);
    assert_eq!(g.treasures, 33);
}
#[test]
fn ordinary_drop_replacement_policy_still_preserves_existing_chests() {
    let mut g = game();
    fill(&mut g, LootKind::Heal, 32);
    dead_elites(&mut g, 1);
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 32);
    assert_eq!(
        g.loot.iter().filter(|l| l.kind == LootKind::Heal).count(),
        31
    );
    collect_all(&mut g);
    assert_eq!(g.treasures, 1);
}

#[test]
fn capacity_conservation_holds_in_every_biome_across_four_seeds() {
    for biome in emberfield_sim::world::Biome::ALL {
        for seed in [1, 42, 999, u64::MAX] {
            let mut b = Balance::bundled().unwrap();
            b.spawn_interval = 10000.0;
            b.boss_at = 10000.0;
            b.max_enemies = 100;
            let mut g = Game::in_biome(seed, b, biome);
            g.player.shots = 0;
            g.player.invuln = 10000.0;
            g.tick(V2::ZERO);
            g.enemies.clear();
            g.bolts.clear();
            g.hazards.clear();
            fill(&mut g, LootKind::Chest, 32);
            dead_elites(&mut g, 10);
            g.tick(V2::ZERO);
            assert_eq!(g.loot.len(), 32);
            collect_all(&mut g);
            assert_eq!(g.treasures, 42, "{biome:?}/{seed}");
        }
    }
}
