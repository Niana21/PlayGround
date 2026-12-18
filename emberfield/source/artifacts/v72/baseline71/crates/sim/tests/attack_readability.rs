use emberfield_sim::{Balance, Game, V2, world::Biome};
fn quiet(kind: usize) -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    b.max_enemies = 2;
    let mut g = Game::in_biome(42, b, Biome::Forest);
    g.player.invuln = 10000.0;
    g.player.damage = 0.0;
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.spawn_enemy(kind, V2::new(220.0, 0.0));
    let e = &mut g.enemies[0];
    e.attack_clock = 0.0;
    e.speed = 0.0;
    g
}
#[test]
fn forest_boss_gives_a_real_warning_before_radial_volley() {
    let mut g = quiet(3);
    g.tick(V2::ZERO);
    assert!(
        g.enemies[0].windup >= 0.65,
        "forest boss fired without a warning"
    );
    assert!(g.hazards.is_empty());
    for _ in 0..17 {
        g.tick(V2::ZERO);
        assert!(g.hazards.is_empty());
    }
    for _ in 0..6 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.hazards.len(), 8);
    assert!(g.enemies[0].windup == 0.0);
}
#[test]
fn real_release_pose_freezes_with_time_stop_and_expires_normally() {
    let mut g = quiet(5);
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty());
    assert!(g.enemies[0].windup > 0.0);
    for _ in 0..20 {
        g.tick(V2::ZERO);
        if !g.hazards.is_empty() {
            break;
        }
    }
    assert_eq!(g.hazards.len(), 1);
    let left = g.enemies[0].action_left;
    assert!(left > 0.0);
    g.time_stop = 1.0;
    for _ in 0..10 {
        g.tick(V2::ZERO);
        assert_eq!(g.enemies[0].action_left, left);
    }
    g.time_stop = 0.0;
    for _ in 0..7 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.enemies[0].action_left, 0.0);
}
#[test]
fn no_release_pose_for_a_projectile_suppressed_by_full_capacity() {
    let mut g = quiet(34);
    g.enemies[0].windup = emberfield_sim::DT;
    for n in 0..128 {
        g.hazards.push(emberfield_sim::Hazard {
            id: 50000 + n,
            pos: V2::new(800.0, 800.0),
            prev: V2::new(800.0, 800.0),
            velocity: V2::ZERO,
            damage: 0.0,
            ttl: 2.0,
        });
    }
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].action_left, 0.0);
    assert_eq!(g.hazards.len(), 128);
}
