use emberfield_sim::{
    Balance, Game, Gem, Phase, V2,
    arsenal::{Loot, LootKind},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.invuln = 10000.0;
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g
}
fn gem(id: u64, x: f32, value: u32) -> Gem {
    Gem {
        id,
        pos: V2::new(x, 0.0),
        value,
        attracted: false,
        prev: V2::new(x, 0.0),
        attraction_time: 0.0,
    }
}
#[test]
fn vacuum_starts_flight_instead_of_teleporting_xp() {
    let mut g = game();
    g.gems.push(gem(800, 640.0, 1));
    g.loot.push(Loot {
        id: 801,
        pos: g.player.pos,
        kind: LootKind::Magnet,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.xp, 0);
    assert_eq!(g.gems.len(), 1);
    assert!(g.gems[0].attracted);
    assert!(g.gems[0].pos.x > 600.0);
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    assert!(g.gems.is_empty());
    assert_eq!(g.xp, 1);
}
#[test]
fn magnet_latches_when_hero_leaves_pickup_radius() {
    let mut g = game();
    g.player.magnet = 80.0;
    g.gems.push(gem(800, 70.0, 1));
    g.tick(V2::ZERO);
    assert!(g.gems[0].attracted);
    g.player.pos = V2::new(-500.0, 0.0);
    let before = (g.gems[0].pos - g.player.pos).length();
    g.tick(V2::ZERO);
    assert!((g.gems[0].pos - g.player.pos).length() < before);
}
#[test]
fn vacuum_does_not_capture_future_drops_or_other_distant_loot() {
    let mut g = game();
    g.loot.push(Loot {
        id: 801,
        pos: g.player.pos,
        kind: LootKind::Magnet,
    });
    g.loot.push(Loot {
        id: 802,
        pos: V2::new(600.0, 0.0),
        kind: LootKind::Heal,
    });
    g.tick(V2::ZERO);
    g.gems.push(gem(803, 640.0, 1));
    g.tick(V2::ZERO);
    assert!(!g.gems[0].attracted);
    assert_eq!(g.gems[0].pos.x, 640.0);
    assert_eq!(g.loot.len(), 1);
}
#[test]
fn flight_and_xp_pause_during_level_choice() {
    let mut g = game();
    let mut a = gem(800, 640.0, 10);
    a.attracted = true;
    g.gems.push(a);
    g.phase = Phase::Choosing;
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.gems[0].pos.x, 640.0);
    assert_eq!(g.xp, 0);
}
#[test]
fn simultaneous_arrivals_preserve_total_xp_and_queued_levels() {
    let mut g = game();
    g.gems = vec![gem(800, 1.0, 20), gem(801, 2.0, 30), gem(802, 3.0, 40)];
    g.tick(V2::ZERO);
    let mut spent = 11;
    assert_eq!(g.level, 2);
    assert_eq!(g.xp + spent, 90);
    while g.phase == Phase::Choosing {
        let cost = g.xp_needed();
        assert!(g.choose(0));
        if g.phase == Phase::Choosing {
            spent += cost;
        }
        assert_eq!(g.xp + spent, 90);
    }
    assert!(g.gems.is_empty());
}
#[test]
fn captured_gem_accelerates_and_catches_max_speed_hero() {
    let mut g = game();
    g.player.speed = 340.0;
    let mut a = gem(800, 0.0, 1);
    a.pos = V2::new(0.0, -300.0);
    a.prev = a.pos;
    a.attracted = true;
    g.gems.push(a);
    for _ in 0..120 {
        g.tick(V2::new(0.0, 1.0));
        if g.gems.is_empty() {
            break;
        }
    }
    assert!(g.gems.is_empty());
    assert_eq!(g.xp, 1);
}
#[test]
fn flight_speed_is_bounded_and_render_history_tracks_previous_position() {
    let mut g = game();
    let mut a = gem(800, 10000.0, 1);
    a.attracted = true;
    g.gems.push(a);
    for _ in 0..100 {
        let before = g.gems[0].pos;
        g.tick(V2::ZERO);
        let a = &g.gems[0];
        assert_eq!(a.prev, before);
        assert!((a.pos - a.prev).length() <= 40.001);
        assert!(a.attraction_time <= 2.0);
    }
}
#[test]
fn untouched_gem_does_not_accelerate_or_drift() {
    let mut g = game();
    g.gems.push(gem(800, 1000.0, 1));
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    let a = &g.gems[0];
    assert_eq!(a.pos, a.prev);
    assert_eq!(a.attraction_time, 0.0);
    assert!(!a.attracted);
}
#[test]
fn acceleration_and_history_pause_with_simulation() {
    let mut g = game();
    let mut a = gem(800, 1000.0, 1);
    a.attracted = true;
    g.gems.push(a);
    g.tick(V2::ZERO);
    let before = g.gems[0].clone();
    g.phase = Phase::Choosing;
    for _ in 0..60 {
        g.tick(V2::ZERO);
    }
    let after = &g.gems[0];
    assert_eq!(after.pos, before.pos);
    assert_eq!(after.prev, before.prev);
    assert_eq!(after.attraction_time, before.attraction_time);
}
