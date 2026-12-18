//! Full fixed-tick regression, including player movement and geometry, not just the kernel.
use emberfield_sim::{Balance, DT, Game, Hazard, V2};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    b.max_enemies = 1; // reserves the single slot for the boss; no ordinary spawn
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.regen = 0.0;
    g.player.heading = V2::new(1.0, 0.0);
    g.player.dash_left = 0.2;
    g.player.invuln = 0.0; // isolate collision, not the normal dash invulnerability
    g
}
fn hazard(g: &mut Game, offset: V2, velocity: V2, ttl: f32) {
    let p = g.player.pos + offset;
    g.hazards.push(Hazard {
        id: 9000,
        pos: p,
        prev: p,
        velocity,
        damage: 20.0,
        ttl,
    });
}
fn verify_motion(g: &Game) {
    assert!((g.player.pos.x - g.player.prev.x - 650.0 * DT).abs() < 0.001);
    assert_eq!(g.player.pos.y, g.player.prev.y);
}
#[test]
fn actual_dash_catches_a_grazing_stationary_shot_between_frames() {
    let mut g = game();
    hazard(&mut g, V2::new(10.0, 14.0), V2::ZERO, 1.0);
    g.tick(V2::ZERO);
    verify_motion(&g);
    assert!(g.player.hp < g.player.max_hp);
    assert!(g.hazards.is_empty());
}
#[test]
fn actual_parallel_dash_does_not_take_phantom_damage() {
    let mut g = game();
    hazard(&mut g, V2::new(20.0, 10.0), V2::new(650.0, 0.0), 1.0);
    g.tick(V2::ZERO);
    verify_motion(&g);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
}
#[test]
fn actual_dash_does_not_hit_after_short_shot_expiry() {
    let mut g = game();
    hazard(&mut g, V2::new(20.0, 0.0), V2::ZERO, DT * 0.1);
    g.tick(V2::ZERO);
    verify_motion(&g);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert!(g.hazards.is_empty());
}
#[test]
fn normal_dash_immunity_still_prevents_damage() {
    let mut g = game();
    g.player.invuln = 0.2;
    hazard(&mut g, V2::new(10.0, 14.0), V2::ZERO, 1.0);
    g.tick(V2::ZERO);
    verify_motion(&g);
    assert_eq!(g.player.hp, g.player.max_hp);
}
#[test]
fn shot_born_in_real_enemy_attack_does_not_hit_the_past_path() {
    let mut g = game();
    let p = g.player.pos;
    g.balance.max_enemies = 2;
    g.spawn_enemy(5, p + V2::new(0.0, 14.5));
    let e = &mut g.enemies[0];
    e.speed = 0.0;
    e.radius = 0.0; // remove contact from this projectile-only fixture
    e.attack_clock = 0.0;
    e.windup = DT;
    e.dash_dir = V2::new(0.0, -1.0);
    e.damage = 20.0;
    g.tick(V2::ZERO);
    verify_motion(&g);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
    assert!(g.enemies[0].action_left > 0.0);
}
fn walking() -> (Game, f32) {
    let mut g = game();
    g.player.dash_left = 0.0;
    let speed = g.player.speed * emberfield_sim::stage::travel(g.seed, g.biome, g.player.pos);
    (g, speed)
}
#[test]
fn ordinary_walking_catches_grazing_crossing_without_removing_dash_immunity() {
    let (mut g, speed) = walking();
    hazard(&mut g, V2::new(speed * DT * 0.5, 14.95), V2::ZERO, 1.0);
    g.tick(V2::new(1.0, 0.0));
    assert!((g.player.pos.x - g.player.prev.x - speed * DT).abs() < 0.001);
    assert!(g.player.hp < g.player.max_hp);
}
#[test]
fn ordinary_walking_keeps_constant_safe_separation() {
    let (mut g, speed) = walking();
    hazard(&mut g, V2::new(16.0, 0.0), V2::new(speed, 0.0), 1.0);
    g.tick(V2::new(1.0, 0.0));
    assert!((g.player.pos.x - g.player.prev.x - speed * DT).abs() < 0.001);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
}
#[test]
fn ordinary_walking_cannot_collide_after_shot_has_expired() {
    let (mut g, speed) = walking();
    hazard(&mut g, V2::new(17.0, 0.0), V2::ZERO, DT * 0.1);
    g.tick(V2::new(1.0, 0.0));
    assert!((g.player.pos.x - g.player.prev.x - speed * DT).abs() < 0.001);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert!(g.hazards.is_empty());
}
