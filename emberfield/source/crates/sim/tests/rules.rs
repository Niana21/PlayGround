use emberfield_sim::{Balance, DT, Game, MAX_GEMS, Phase, V2};
use emberfield_sim::{math::segment_distance_sq, save::Profile, spatial::Grid};
fn game() -> Game {
    Game::new(42, Balance::bundled().unwrap())
}
#[test]
fn bundled_content_validates() {
    assert!(Balance::bundled().is_ok());
}
#[test]
fn bad_content_rejected() {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = f32::NAN;
    assert!(b.validate().is_err());
    b = Balance::bundled().unwrap();
    b.enemies[0].radius = 100.0;
    assert!(b.validate().is_err());
}
#[test]
fn diagonal_speed_normalized() {
    let mut a = game();
    let mut b = game();
    a.tick(V2::new(1.0, 0.0));
    b.tick(V2::new(1.0, 1.0));
    assert!((a.player.pos.length() - b.player.pos.length()).abs() < 0.001);
}
#[test]
fn invalid_input_is_safe() {
    let mut g = game();
    g.tick(V2::new(f32::NAN, f32::INFINITY));
    assert_eq!(g.player.pos, V2::ZERO);
}
#[test]
fn paused_choice_does_not_advance() {
    let mut g = game();
    g.xp = 100;
    g.tick(V2::ZERO);
    assert_eq!(g.phase, Phase::Choosing);
    let ticks = g.ticks;
    g.tick(V2::new(1.0, 0.0));
    assert_eq!(g.ticks, ticks);
}
#[test]
fn choices_are_unique_and_bad_index_safe() {
    let mut g = game();
    g.xp = 11;
    g.tick(V2::ZERO);
    assert_eq!(g.choices.len(), 3);
    assert_ne!(g.choices[0], g.choices[1]);
    assert_ne!(g.choices[1], g.choices[2]);
    assert_ne!(g.choices[0], g.choices[2]);
    assert!(!g.choose(3));
    assert!(g.choose(0));
}
#[test]
fn overflow_xp_processes_multiple_levels() {
    let mut g = game();
    g.xp = 100;
    g.tick(V2::ZERO);
    let mut choices = 0;
    while g.phase == Phase::Choosing {
        g.choose(0);
        choices += 1;
        assert!(choices < 20);
    }
    assert!(choices > 1);
}
#[test]
fn contact_has_invulnerability_window() {
    let mut g = game();
    g.spawn_enemy(2, V2::ZERO);
    g.tick(V2::ZERO);
    let hp = g.player.hp;
    assert!(hp < g.player.max_hp);
    g.tick(V2::ZERO);
    assert_eq!(hp, g.player.hp);
}
#[test]
fn dead_enemy_cannot_hurt_player() {
    let mut g = game();
    g.spawn_enemy(2, V2::ZERO);
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.kills, 1);
}
#[test]
fn swept_collision_catches_fast_projectile() {
    let p = V2::new(15.0, 3.0);
    assert_eq!(segment_distance_sq(p, V2::ZERO, V2::new(30.0, 0.0)), 9.0);
    assert_eq!(
        segment_distance_sq(V2::new(40.0, 0.0), V2::ZERO, V2::new(30.0, 0.0)),
        100.0
    );
}
#[test]
fn spatial_handles_negative_coordinates() {
    let mut grid = Grid::default();
    grid.insert(V2::new(-1.0, -65.0), 7);
    let mut found = vec![];
    grid.query(V2::new(-2.0, -66.0), V2::new(0.0, -64.0), &mut found);
    assert_eq!(found, vec![7]);
    grid.clear();
    grid.prune();
    assert_eq!(grid.allocated_cells(), 0);
}
#[test]
fn seed_is_repeatable() {
    let mut a = game();
    let mut b = game();
    for _ in 0..120 {
        a.tick(V2::new(1.0, 0.2));
        b.tick(V2::new(1.0, 0.2));
    }
    assert_eq!(a.enemies.len(), b.enemies.len());
    assert_eq!(a.kills, b.kills);
    for (a, b) in a.enemies.iter().zip(&b.enemies) {
        assert_eq!(a.pos, b.pos);
        assert_eq!(a.hp, b.hp);
    }
}
#[test]
fn enemy_cap_is_respected() {
    let mut g = game();
    for _ in 0..1100 {
        g.spawn_enemy(0, V2::new(100.0, 100.0));
    }
    assert_eq!(g.enemies.len(), g.balance.max_enemies - 1);
    g.spawn_enemy(3, V2::new(100.0, 100.0));
    assert_eq!(g.enemies.len(), g.balance.max_enemies);
}
#[test]
fn boss_spawns_once() {
    let mut b = Balance::bundled().unwrap();
    b.boss_at = DT;
    let mut g = Game::new(1, b);
    for _ in 0..5 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.enemies.iter().filter(|e| e.kind == 3).count(), 1);
}
#[test]
fn run_has_terminal_state() {
    let mut b = Balance::bundled().unwrap();
    b.boss_at = DT;
    b.run_seconds = DT * 2.0;
    let mut g = Game::new(1, b);
    for _ in 0..5 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.phase, Phase::Won);
    let t = g.ticks;
    g.tick(V2::ZERO);
    assert_eq!(t, g.ticks);
}
#[test]
fn gem_cap_preserves_xp() {
    let mut g = game();
    for i in 0..MAX_GEMS {
        g.gems.push(emberfield_sim::Gem {
            id: i as u64 + 10000,
            pos: V2::new(500.0, 500.0),
            value: 1,
            attracted: false,
            prev: V2::new(500.0, 500.0),
            attraction_time: 0.0,
        });
    }
    g.spawn_enemy(0, V2::new(510.0, 500.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.gems.len(), MAX_GEMS);
    assert_eq!(
        g.gems.iter().map(|x| x.value).sum::<u32>(),
        MAX_GEMS as u32 + 2
    );
}
#[test]
fn profile_roundtrip_and_future_rejected() {
    let p = Profile::default();
    let text = serde_json::to_string(&p).unwrap();
    assert_eq!(Profile::decode(&text).unwrap(), p);
    assert!(
        Profile::decode(
            "{\"version\":5,\"best_seconds\":0,\"total_kills\":0,\"runs\":0,\"low_fx\":false}"
        )
        .is_err()
    );
    assert!(Profile::decode("bad").is_err());
}
#[test]
fn profile_atomic_write() {
    let dir = std::env::temp_dir().join(format!("emberfield-test-{}", std::process::id()));
    let path = dir.join("profile.json");
    let p = Profile::default();
    p.store(&path).unwrap();
    assert_eq!(Profile::load(&path).unwrap(), p);
    assert!(!path.with_extension("tmp").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn boss_has_reserved_capacity() {
    let mut b = Balance::bundled().unwrap();
    b.boss_at = DT;
    b.max_enemies = 10;
    let mut g = Game::new(42, b);
    for _ in 0..20 {
        g.spawn_enemy(0, V2::new(300.0, 300.0));
    }
    assert_eq!(g.enemies.len(), 9);
    g.tick(V2::ZERO);
    assert!(g.enemies.iter().any(|e| e.kind == 3));
    assert_eq!(g.enemies.len(), 10);
}

#[test]
fn projectile_sweep_hits_without_tunneling() {
    let mut g = game();
    g.spawn_enemy(0, V2::new(100.0, 0.0));
    g.enemies[0].speed = 0.0;
    g.enemies[0].hp = 10.0;
    g.bolts.push(emberfield_sim::Bolt {
        id: 9000,
        pos: V2::ZERO,
        prev: V2::ZERO,
        velocity: V2::new(6000.0, 0.0),
        damage: 20.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.kills, 1);
    assert!(!g.bolts.iter().any(|b| b.id == 9000));
}
#[test]
fn projectile_selects_first_intersection_not_insertion_order() {
    let mut g = game();
    g.spawn_enemy(0, V2::new(100.0, 0.0));
    g.spawn_enemy(0, V2::new(50.0, 0.0));
    for e in &mut g.enemies {
        e.hp = 100.0;
        e.speed = 0.0;
    }
    g.bolts.push(emberfield_sim::Bolt {
        id: 9000,
        pos: V2::ZERO,
        prev: V2::ZERO,
        velocity: V2::new(6000.0, 0.0),
        damage: 1.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].hp, 100.0);
    assert_eq!(g.enemies[1].hp, 99.0);
}
#[test]
fn orbital_blades_have_per_enemy_cooldown() {
    let mut g = game();
    g.player.orbit = 1;
    g.spawn_enemy(2, V2::new(70.0, 0.0));
    g.enemies[0].speed = 0.0;
    g.enemies[0].hp = 1000.0;
    g.tick(V2::ZERO);
    let hp = g.enemies[0].hp;
    assert!(hp < 1000.0);
    g.tick(V2::ZERO);
    assert_eq!(g.enemies[0].hp, hp);
}
#[test]
fn death_rewards_are_not_duplicated() {
    let mut g = game();
    g.spawn_enemy(0, V2::new(100.0, 0.0));
    g.enemies[0].hp = 0.0;
    for _ in 0..10 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.kills, 1);
    assert_eq!(g.gems.iter().map(|g| g.value).sum::<u32>(), 2);
}
#[test]
fn invalid_enemy_requests_do_not_spawn() {
    let mut g = game();
    g.spawn_enemy(99, V2::ZERO);
    g.spawn_enemy(0, V2::new(f32::NAN, 0.0));
    assert!(g.enemies.is_empty());
}
#[test]
fn invulnerability_expires() {
    let mut g = game();
    g.spawn_enemy(2, V2::ZERO);
    g.enemies[0].hp = 10000.0;
    g.enemies[0].speed = 0.0;
    g.tick(V2::ZERO);
    let hp = g.player.hp;
    for _ in 0..21 {
        g.tick(V2::ZERO);
    }
    assert!(g.player.hp < hp);
}
#[test]
fn bad_content_ids_are_rejected() {
    let mut b = Balance::bundled().unwrap();
    b.enemies[1].id = "husk".into();
    assert!(b.validate().is_err());
}
#[test]
fn different_seed_changes_spawns() {
    let mut a = game();
    let mut b = Game::new(43, Balance::bundled().unwrap());
    a.tick(V2::ZERO);
    b.tick(V2::ZERO);
    assert_ne!(a.enemies[0].pos, b.enemies[0].pos);
}
