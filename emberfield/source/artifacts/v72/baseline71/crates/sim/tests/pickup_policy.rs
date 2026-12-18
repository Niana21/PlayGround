use emberfield_sim::{
    Balance, Game, V2,
    arsenal::{Loot, LootKind},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    Game::new(42, b)
}
fn drop(g: &mut Game, kind: LootKind, id: u64) {
    g.loot.push(Loot {
        id,
        pos: g.player.pos,
        kind,
    });
}
#[test]
fn hourglass_never_shortens_an_existing_longer_freeze() {
    let mut g = game();
    g.time_stop = 8.0;
    drop(&mut g, LootKind::Hourglass, 9000);
    g.tick(V2::ZERO);
    assert!(
        g.time_stop > 7.9,
        "a pickup shortened an existing stronger effect: {}",
        g.time_stop
    );
    assert!(g.loot.is_empty());
}
#[test]
fn full_health_keeps_the_flask_for_later_damage() {
    let mut g = game();
    drop(&mut g, LootKind::Heal, 9000);
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 1);
    g.player.hp -= 31.0;
    g.tick(V2::ZERO);
    assert!(g.loot.is_empty());
    assert_eq!(g.player.hp, g.player.max_hp - 1.0);
}
#[test]
fn simultaneous_flasks_stop_being_spent_once_health_is_full() {
    let mut g = game();
    g.player.hp = g.player.max_hp - 31.0;
    for id in 9000..9004 {
        drop(&mut g, LootKind::Heal, id);
    }
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.loot.len(), 2);
}
#[test]
fn short_freeze_refreshes_to_four_seconds_without_stacking() {
    let mut g = game();
    g.time_stop = 1.0;
    drop(&mut g, LootKind::Hourglass, 9000);
    drop(&mut g, LootKind::Hourglass, 9001);
    g.tick(V2::ZERO);
    assert_eq!(g.time_stop, 4.0);
    assert!(g.loot.is_empty());
}
#[test]
fn choosing_freezes_reserves_and_duration() {
    let mut g = game();
    g.time_stop = 8.0;
    g.player.hp -= 20.0;
    drop(&mut g, LootKind::Heal, 9000);
    g.phase = emberfield_sim::Phase::Choosing;
    for _ in 0..30 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.time_stop, 8.0);
    assert_eq!(g.loot.len(), 1);
    assert_eq!(g.ticks, 0);
}
#[test]
fn a_dead_player_cannot_spend_a_reserve_to_resurrect() {
    let mut g = game();
    g.player.hp = 0.0;
    drop(&mut g, LootKind::Heal, 9000);
    g.tick(V2::ZERO);
    assert_eq!(g.phase, emberfield_sim::Phase::Lost);
    assert_eq!(g.loot.len(), 1);
}
#[test]
fn distant_flasks_are_not_consumed() {
    let mut g = game();
    g.player.hp -= 40.0;
    drop(&mut g, LootKind::Heal, 9000);
    g.loot[0].pos += V2::new(27.0, 0.0);
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 1);
    assert_eq!(g.player.hp, g.player.max_hp - 40.0);
}
