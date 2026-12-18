use emberfield_sim::{
    Balance, Game, Phase, V2,
    arsenal::{Loot, LootKind},
    builds::{ChestReward, Evolution},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    Game::new(42, b)
}
fn chest(g: &mut Game, id: u64) {
    g.loot.push(Loot {
        id,
        pos: g.player.pos,
        kind: LootKind::Chest,
    });
}
#[test]
fn simultaneous_chests_retain_every_granted_reward_in_feedback() {
    let mut batch = game();
    let mut sequential = game();
    for id in 0..3 {
        chest(&mut batch, id);
    }
    let mut expected = Vec::new();
    for id in 0..3 {
        chest(&mut sequential, id);
        sequential.tick(V2::ZERO);
        expected.extend_from_slice(&sequential.last_treasure);
    }
    batch.tick(V2::ZERO);
    assert_eq!(batch.treasures, 3);
    assert_eq!(batch.player.shots, sequential.player.shots);
    assert_eq!(batch.run_embers, sequential.run_embers);
    assert_eq!(
        batch.last_treasure, expected,
        "all applied rewards,not only final chest,must remain readable"
    );
}
#[test]
fn simultaneous_chests_do_not_hide_the_first_evolution_receipt() {
    let mut g = game();
    g.player.orbit = 5;
    g.player.magnet = 118.0;
    chest(&mut g, 1);
    chest(&mut g, 2);
    g.tick(V2::ZERO);
    assert!(g.orbit_evolved());
    assert!(
        g.last_treasure
            .contains(&ChestReward::Evolution(Evolution::Eclipse)),
        "evolution was granted but its feedback was overwritten"
    );
    assert_eq!(g.phase, Phase::Running);
}
#[test]
fn next_pickup_resets_batch_counter_and_receipt_instead_of_growing_forever() {
    let mut g = game();
    for id in 0..3 {
        chest(&mut g, id);
    }
    g.tick(V2::ZERO);
    assert_eq!(g.last_treasure_chests, 3);
    chest(&mut g, 9);
    g.tick(V2::ZERO);
    assert_eq!(g.last_treasure_chests, 1);
    assert!(g.last_treasure.len() <= 5);
    assert_eq!(g.treasures, 4);
}
#[test]
fn full_natural_loot_pool_has_at_most_160_receipt_items_and_same_rewards() {
    let mut batch = game();
    let mut sequential = game();
    let mut expected = Vec::new();
    for id in 0..32 {
        chest(&mut batch, id);
        chest(&mut sequential, id);
        sequential.tick(V2::ZERO);
        expected.extend_from_slice(&sequential.last_treasure);
    }
    batch.tick(V2::ZERO);
    assert_eq!(batch.last_treasure, expected);
    assert!(batch.last_treasure.len() <= 160);
    assert_eq!(batch.last_treasure_chests, 32);
    assert_eq!(batch.run_embers, sequential.run_embers);
    assert_eq!(batch.player.shots, sequential.player.shots);
}
#[test]
fn a_level_choice_freezes_the_entire_batch_receipt_and_pulse() {
    let mut g = game();
    chest(&mut g, 1);
    chest(&mut g, 2);
    g.tick(V2::ZERO);
    let rewards = g.last_treasure.clone();
    let pulse = g.treasure_pulse;
    g.phase = Phase::Choosing;
    for _ in 0..30 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.last_treasure, rewards);
    assert_eq!(g.last_treasure_chests, 2);
    assert_eq!(g.treasure_pulse, pulse);
}
#[test]
fn ready_indicator_respects_bans_and_activated_evolutions() {
    let mut g = game();
    assert_eq!(g.ready_evolution(), None);
    g.player.orbit = 5;
    g.player.magnet = 118.0;
    assert_eq!(g.ready_evolution(), Some(Evolution::Eclipse));
    g.banned.push(emberfield_sim::Upgrade::Orbit);
    assert_eq!(g.ready_evolution(), None);
    g.banned.clear();
    chest(&mut g, 1);
    g.tick(V2::ZERO);
    assert_eq!(g.ready_evolution(), None);
}
#[test]
fn scanning_readiness_does_not_consume_rng_or_change_chest_contents() {
    let mut a = game();
    let mut b = game();
    for _ in 0..100 {
        assert_eq!(a.ready_evolution(), None);
    }
    chest(&mut a, 1);
    chest(&mut b, 1);
    a.tick(V2::ZERO);
    b.tick(V2::ZERO);
    assert_eq!(a.last_treasure, b.last_treasure);
    assert_eq!(a.run_embers, b.run_embers);
    assert_eq!(a.player.shots, b.player.shots);
}
