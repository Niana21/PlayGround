use emberfield_sim::{Balance, Game, Phase, Upgrade, V2};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    Game::new(42, b)
}
#[test]
fn spitter_warning_clears_when_player_leaves_cast_range() {
    let mut g = game();
    let p = g.player.pos;
    g.spawn_enemy(5, p + V2::new(140.0, 0.0));
    g.enemies[0].attack_clock = 0.5;
    g.enemies[0].speed = 0.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    g.player.pos += V2::new(2000.0, 0.0);
    g.player.prev = g.player.pos;
    g.tick(V2::ZERO);
    assert!((g.enemies[0].pos - g.player.pos).length() > 650.0);
    assert_eq!(
        g.enemies[0].windup, 0.0,
        "stale spitter warning outside cast range"
    );
    assert!(g.hazards.is_empty());
}
#[test]
fn targeted_banish_preserves_the_other_two_cards_and_pause() {
    let mut g = game();
    g.phase = Phase::Choosing;
    g.choices = vec![Upgrade::Orbit, Upgrade::Damage, Upgrade::Frost];
    let before = (g.ticks, g.level, g.xp, g.player.hp);
    assert!(g.banish(1));
    assert_eq!(g.choices[0], Upgrade::Orbit);
    assert_eq!(g.choices[2], Upgrade::Frost);
    assert!(!g.choices.contains(&Upgrade::Damage));
    assert_eq!(g.banned, vec![Upgrade::Damage]);
    assert_eq!(g.banishes, 1);
    assert_eq!(g.phase, Phase::Choosing);
    assert_eq!((g.ticks, g.level, g.xp, g.player.hp), before);
}
#[test]
fn last_possible_banish_does_not_remove_another_valid_card() {
    let mut g = game();
    g.banned = Upgrade::ALL
        .into_iter()
        .filter(|u| ![Upgrade::Orbit, Upgrade::Frost].contains(u))
        .collect();
    g.phase = Phase::Choosing;
    g.choices = vec![Upgrade::Orbit, Upgrade::Frost];
    assert!(g.banish(0));
    assert_eq!(g.choices, vec![Upgrade::Frost]);
    assert!(g.banish(0));
    assert_eq!(g.choices, vec![Upgrade::Mend, Upgrade::Salvage]);
    assert_eq!(g.phase, Phase::Choosing);
    assert!(!g.banish(0));
    assert!(g.choose(1));
    assert_eq!(g.run_embers, 3);
}
#[test]
fn banish_invalid_requests_do_not_spend_or_mutate() {
    let mut g = game();
    assert!(!g.banish(0));
    g.phase = Phase::Choosing;
    g.choices = vec![Upgrade::Orbit, Upgrade::Damage, Upgrade::Frost];
    assert!(!g.banish(3));
    g.banishes = 0;
    assert!(!g.banish(1));
    assert!(g.banned.is_empty());
    assert_eq!(
        g.choices,
        vec![Upgrade::Orbit, Upgrade::Damage, Upgrade::Frost]
    );
}
#[test]
fn targeted_banish_many_seeds_preserves_unique_eligible_choices() {
    for seed in 0..128 {
        for index in 0..3 {
            let mut g = Game::new(seed, Balance::bundled().unwrap());
            g.phase = Phase::Choosing;
            g.choices = vec![Upgrade::Orbit, Upgrade::Damage, Upgrade::Frost];
            let before = g.choices.clone();
            assert!(g.banish(index));
            for (i, u) in g.choices.iter().enumerate() {
                assert!(g.upgrade_available(*u));
                assert!(!g.choices[..i].contains(u));
                if i != index {
                    assert_eq!(*u, before[i]);
                }
            }
        }
    }
}
#[test]
fn all_evolution_states_follow_the_existing_thresholds() {
    use emberfield_sim::builds::{Evolution, EvolutionStatus};
    for e in Evolution::ALL {
        let mut g = game();
        assert_eq!(g.evolution_status(e), EvolutionStatus::NeedWeapon);
        while g.upgrade_rank(e.weapon()) < 5 {
            assert!(g.grant_upgrade(e.weapon()));
        }
        assert_eq!(g.evolution_status(e), EvolutionStatus::NeedSupport);
        while !g.evolution_ready(e) {
            assert!(g.grant_upgrade(e.support()));
        }
        assert_eq!(g.evolution_status(e), EvolutionStatus::Ready);
        g.banned.push(e.weapon());
        assert_eq!(g.evolution_status(e), EvolutionStatus::Banished);
        g.evolutions[e.index()] = true;
        assert_eq!(g.evolution_status(e), EvolutionStatus::Active);
    }
}
#[test]
fn evolution_support_uses_meta_stat_not_passive_rank() {
    use emberfield_sim::builds::{Evolution, EvolutionStatus};
    let mut g = game();
    g.player.orbit = 5;
    g.player.magnet = 118.0;
    assert_eq!(g.upgrade_rank(Upgrade::Magnet), 0);
    assert_eq!(
        g.evolution_status(Evolution::Eclipse),
        EvolutionStatus::Ready
    );
}
