use emberfield_sim::{
    Balance, Game, Upgrade, V2,
    arsenal::{Loot, LootKind},
    builds::{ChestReward, Evolution},
};
fn game() -> Game {
    Game::new(42, Balance::bundled().unwrap())
}
#[test]
fn pin_changes_neither_rng_choices_nor_stats() {
    let mut a = game();
    let mut b = game();
    b.planned_evolution = Some(Evolution::Winter);
    a.xp = 11;
    b.xp = 11;
    a.tick(V2::ZERO);
    b.tick(V2::ZERO);
    assert_eq!(a.choices, b.choices);
    assert_eq!(a.player.hp, b.player.hp);
    assert_eq!(a.player.damage, b.player.damage);
}
#[test]
fn plan_highlights_only_missing_available_components() {
    for e in Evolution::ALL {
        let mut g = game();
        g.planned_evolution = Some(e);
        assert!(g.advances_plan(e.weapon()));
        for _ in 0..5 {
            g.grant_upgrade(e.weapon());
        }
        assert!(!g.advances_plan(e.weapon()));
        for _ in 0..5 {
            g.grant_upgrade(e.support());
        }
        assert!(!g.advances_plan(e.support()));
        assert!(!g.advances_plan(Upgrade::Mend));
        assert!(!g.advances_plan(Upgrade::Salvage));
    }
}
#[test]
fn unavailable_banished_active_and_full_slot_supports_not_suggested() {
    let mut g = game();
    g.planned_evolution = Some(Evolution::Winter);
    g.banned.push(Upgrade::Frost);
    assert!(!g.advances_plan(Upgrade::Frost));
    assert!(!g.advances_plan(Upgrade::Regen));
    g.banned.clear();
    g.evolutions[Evolution::Winter.index()] = true;
    assert!(!g.advances_plan(Upgrade::Regen));
    g.evolutions[Evolution::Winter.index()] = false;
    for u in [
        Upgrade::Damage,
        Upgrade::Haste,
        Upgrade::Speed,
        Upgrade::Magnet,
        Upgrade::Armor,
        Upgrade::Critical,
    ] {
        assert!(g.grant_upgrade(u));
    }
    assert!(!g.advances_plan(Upgrade::Regen));
}
#[test]
fn ready_pin_wins_chest_but_unready_pin_does_not_block_other_ready_recipe() {
    for e in Evolution::ALL {
        let mut g = game();
        // Enable all requirements directly to isolate chest selection, not passive-slot limits.
        g.player.shots = 5;
        g.player.orbit = 5;
        g.player.nova = 5;
        g.player.frost = 5;
        g.player.flame = 5;
        g.player.lightning = 5;
        g.player.magnet = 200.0;
        g.player.damage = 2.0;
        g.player.regen = 1.0;
        g.player.critical = 0.2;
        g.player.speed = 250.0;
        g.player.haste = 2.0;
        g.planned_evolution = Some(e);
        assert_eq!(g.ready_evolution(), Some(e));
        g.loot.push(Loot {
            id: 1,
            pos: g.player.pos,
            kind: LootKind::Chest,
        });
        g.tick(V2::ZERO);
        assert_eq!(g.last_treasure.first(), Some(&ChestReward::Evolution(e)));
        assert_eq!(g.evolutions.into_iter().filter(|x| *x).count(), 1);
    }
    let mut g = game();
    g.planned_evolution = Some(Evolution::Winter);
    g.player.orbit = 5;
    g.player.magnet = 200.0;
    assert_eq!(g.ready_evolution(), Some(Evolution::Eclipse));
}
#[test]
fn new_run_has_no_inherited_plan() {
    assert_eq!(game().planned_evolution, None);
}
#[test]
fn blocked_support_is_explicit_but_existing_stats_can_still_satisfy_recipe() {
    use emberfield_sim::builds::EvolutionStatus;
    let mut g = game();
    let e = Evolution::Winter;
    g.planned_evolution = Some(e);
    g.banned.push(Upgrade::Regen);
    assert_eq!(g.evolution_status(e), EvolutionStatus::SupportBlocked);
    assert!(!g.advances_plan(Upgrade::Frost));
    g.player.regen = 0.5;
    assert_eq!(g.evolution_status(e), EvolutionStatus::NeedWeapon);
    assert!(g.advances_plan(Upgrade::Frost));
    g.player.frost = 5;
    assert_eq!(g.evolution_status(e), EvolutionStatus::Ready);
}
