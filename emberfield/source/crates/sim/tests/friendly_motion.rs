//! Fixed-tick integration with real charger velocity, geometry and ordinary radii.
use emberfield_sim::{Balance, Bolt, DT, Game, V2};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.max_enemies = 1;
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.invuln = 10000.0;
    g.tick(V2::ZERO);
    g.balance.max_enemies = 2;
    let p = g.player.pos + V2::new(100.0, 0.0);
    g.spawn_enemy(6, p);
    let e = &mut g.enemies[0];
    e.pos = p;
    e.prev = p;
    e.speed = 0.0;
    e.hp = 10000.0;
    e.max_hp = 10000.0;
    e.dash_dir = V2::new(1.0, 0.0);
    e.dash_left = 0.2;
    g
}
fn bolt(g: &mut Game, pos: V2, velocity: V2, ttl: f32) {
    g.bolts.push(Bolt {
        id: 90000,
        pos,
        prev: pos,
        velocity,
        damage: 10.0,
        ttl,
    });
}
fn moved(g: &Game) {
    assert!((g.enemies[0].pos.x - g.enemies[0].prev.x - 320.0 * DT).abs() < 0.001);
}
#[test]
fn actual_charger_grazes_a_live_bolt_between_frame_endpoints() {
    let mut g = game();
    let p = g.enemies[0].pos + V2::new(320.0 * DT * 0.5, 16.99);
    bolt(&mut g, p, V2::ZERO, 1.0);
    g.tick(V2::ZERO);
    moved(&g);
    assert_eq!(g.enemies[0].hp, 9990.0);
    assert!(g.bolts.is_empty());
}
#[test]
fn real_parallel_enemy_and_bolt_keep_safe_separation() {
    let mut g = game();
    let p = g.enemies[0].pos + V2::new(20.0, 0.0);
    bolt(&mut g, p, V2::new(320.0, 0.0), 1.0);
    g.tick(V2::ZERO);
    moved(&g);
    assert_eq!(g.enemies[0].hp, 10000.0);
    assert_eq!(g.bolts.len(), 1);
}
#[test]
fn actual_charge_cannot_hit_a_bolt_after_its_lifetime_ends() {
    let mut g = game();
    let p = g.enemies[0].pos + V2::new(26.0, 0.0);
    bolt(&mut g, p, V2::ZERO, DT * 0.1);
    g.tick(V2::ZERO);
    moved(&g);
    assert_eq!(g.enemies[0].hp, 10000.0);
    assert!(g.bolts.is_empty());
}
#[test]
fn real_new_volley_targets_current_enemy_positions_not_their_past_path() {
    let mut g = game();
    let p = g.player.pos;
    g.balance.max_enemies = 3;
    g.enemies[0].pos = p + V2::new(15.0, 0.0);
    g.enemies[0].prev = g.enemies[0].pos;
    g.spawn_enemy(0, p + V2::new(10.0, 0.0));
    let e = &mut g.enemies[1];
    e.pos = p + V2::new(10.0, 0.0);
    e.prev = e.pos;
    e.radius = 1.0;
    e.hp = 10000.0;
    e.max_hp = 10000.0;
    e.speed = 0.0;
    g.player.shots = 1;
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].hp, 10000.0);
    assert!(g.enemies[1].hp < 10000.0);
    assert_eq!(
        g.combat_stats.sources[emberfield_sim::combat_stats::DamageSource::Shots.index()].hits,
        1
    );
}
#[test]
fn time_stop_freezes_charger_but_friendly_bolts_can_still_hit() {
    let mut g = game();
    let p = g.enemies[0].pos;
    let left = g.enemies[0].dash_left;
    g.time_stop = 1.0;
    bolt(&mut g, p - V2::new(50.0, 0.0), V2::new(3000.0, 0.0), 1.0);
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].pos, p);
    assert_eq!(g.enemies[0].dash_left, left);
    assert_eq!(g.enemies[0].hp, 9990.0);
}
