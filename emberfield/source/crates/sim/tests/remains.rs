use emberfield_sim::{
    Balance, Game, Phase, V2,
    remains::{MAX_REMAINS, Remain},
    world::Biome,
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 1_000_000.0;
    b.boss_at = 1_000_000.0;
    b.run_seconds = 1_000_000.0;
    let mut g = Game::new(42, b);
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g.remains.clear();
    g.player.damage = 0.0;
    g.player.invuln = 1000.0;
    g
}
fn piece(p: V2) -> Remain {
    Remain {
        id: 99999,
        pos: p,
        prev: p,
        velocity: V2::ZERO,
        age: 1.0,
        variant: 0,
        turn: 0,
        settled: false,
    }
}
fn kill(g: &mut Game, k: usize) {
    let i = g.enemies.len();
    g.spawn_enemy(k, V2::new(100.0, 70.0));
    g.enemies[i].hp = 0.0;
    g.tick(V2::ZERO);
    g.phase = Phase::Running;
}
#[test]
fn every_species_leaves_three_or_four_pieces() {
    for k in 0..39 {
        let mut g = game();
        kill(&mut g, k);
        assert!((3..=4).contains(&g.remains.len()), "kind {k}");
        assert!(
            g.remains
                .iter()
                .all(|p| p.pos.finite() && p.velocity.finite() && p.variant < 4 && p.turn < 4)
        );
    }
}
#[test]
fn scatter_is_deterministic_and_has_variation() {
    let mut a = game();
    let mut b = game();
    for k in 0..10 {
        kill(&mut a, k);
        kill(&mut b, k);
    }
    assert_eq!(a.remains, b.remains);
    assert!(a.remains.iter().any(|p| p.variant != a.remains[0].variant));
}
#[test]
fn dead_creature_does_not_drop_remains_twice() {
    let mut g = game();
    kill(&mut g, 0);
    let n = g.remains.len();
    g.tick(V2::ZERO);
    assert_eq!(g.remains.len(), n);
}
#[test]
fn player_pushes_pieces() {
    let mut g = game();
    g.remains.push(piece(V2::new(16.0, 0.0)));
    g.tick(V2::new(1.0, 0.0));
    assert!(g.remains[0].pos.x > 16.0);
    assert!(g.remains[0].velocity.x > 0.0);
}
#[test]
fn living_enemy_pushes_pieces() {
    let mut g = game();
    g.player.pos = V2::new(100.0, 0.0);
    g.remains.push(piece(V2::ZERO));
    g.spawn_enemy(0, V2::new(-10.0, 0.0));
    g.enemies[0].radius = 8.0;
    g.enemies[0].speed = 90.0;
    g.tick(V2::ZERO);
    assert!(g.remains[0].pos.x > 0.0);
}
#[test]
fn dead_enemy_does_not_push_existing_piece() {
    let mut g = game();
    g.player.pos = V2::new(100.0, 0.0);
    g.remains.push(piece(V2::ZERO));
    g.spawn_enemy(0, V2::new(-10.0, 0.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.remains[0].pos, V2::ZERO);
}
#[test]
fn dash_cannot_tunnel_through_a_piece() {
    let mut g = game();
    g.remains.push(piece(V2::new(10.0, 0.0)));
    g.dash();
    g.tick(V2::new(1.0, 0.0));
    assert_ne!(g.remains[0].pos, V2::new(10.0, 0.0));
}
#[test]
fn pause_freezes_scatter_and_age() {
    let mut g = game();
    kill(&mut g, 0);
    g.phase = Phase::Choosing;
    let before = g.remains.clone();
    for _ in 0..20 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert_eq!(g.remains, before);
}
#[test]
fn friction_stops_pieces_without_a_lifetime_timeout() {
    let mut g = game();
    g.player.pos = V2::new(-100.0, 0.0);
    let mut p = piece(V2::ZERO);
    p.velocity = V2::new(30.0, 0.0);
    p.age = 3599.0;
    g.remains.push(p);
    for _ in 0..90 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.remains.len(), 1);
    assert_eq!(g.remains[0].velocity, V2::ZERO);
    let pos = g.remains[0].pos;
    g.tick(V2::ZERO);
    assert_eq!(g.remains[0].pos, pos);
}
#[test]
fn coincident_centres_stay_finite() {
    let mut g = game();
    g.remains.push(piece(V2::ZERO));
    g.tick(V2::ZERO);
    assert!(g.remains[0].pos.finite());
    assert!(g.remains[0].velocity.finite());
    assert!(g.remains[0].pos.length() > 0.0);
}
#[test]
fn old_pieces_are_recycled_at_a_hard_cap() {
    let mut g = game();
    for _ in 0..280 {
        kill(&mut g, 0);
    }
    assert!(g.remains.len() <= MAX_REMAINS);
    assert!(g.remains.len() >= MAX_REMAINS - 3);
    assert!(g.remains.iter().all(|p| p.id >= 4));
    let mut ids: Vec<_> = g.remains.iter().map(|p| p.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), g.remains.len());
}
#[test]
fn remains_do_not_block_or_damage_the_player() {
    let mut a = game();
    let mut b = game();
    for n in 0..150 {
        a.remains.push(piece(V2::new(n as f32 * 2.0, 0.0)));
    }
    for _ in 0..40 {
        a.tick(V2::new(1.0, 0.0));
        b.tick(V2::new(1.0, 0.0));
    }
    assert_eq!(a.player.pos, b.player.pos);
    assert_eq!(a.player.hp, b.player.hp);
}
#[test]
fn pieces_are_kept_outside_map_walls() {
    use emberfield_sim::stage::{self, CELL, Region};
    for b in Biome::ALL {
        let mut g = game();
        g.biome = b;
        if let Some(p) = (-10..10)
            .flat_map(|x| (-10..10).map(move |y| (x, y)))
            .find(|&(x, y)| stage::region(g.seed, b, x, y) == Region::Wall)
            .map(|(x, y)| V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL))
        {
            g.remains.push(piece(p));
            g.tick(V2::ZERO);
            assert_ne!(stage::at(g.seed, b, g.remains[0].pos), Region::Wall);
        }
    }
}
#[test]
fn debris_does_not_change_combat_randomness() {
    let mut a = game();
    let mut b = game();
    for k in 0..30 {
        b.remains.clear();
        kill(&mut a, k % 18);
        kill(&mut b, k % 18);
        assert_eq!(a.gems.len(), b.gems.len());
        assert_eq!(a.loot.len(), b.loot.len());
        assert_eq!(a.kills, b.kills);
        assert_eq!(
            a.enemies.iter().map(|e| e.id).collect::<Vec<_>>(),
            b.enemies.iter().map(|e| e.id).collect::<Vec<_>>()
        );
    }
}
