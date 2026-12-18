use emberfield_sim::{
    Balance, DT, Game, Phase, Upgrade, V2, combat_stats::DamageSource as S, vows::Vow,
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    b.max_enemies = 1; // The reserved boss slot leaves no ordinary spawn capacity.
    Game::new(42, b)
}
fn ticks(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.tick(V2::ZERO);
    }
}
#[test]
fn starting_weapon_has_a_clock_even_without_targets_or_damage() {
    let mut g = game();
    ticks(&mut g, 30);
    assert!((g.combat_stats.equipped_seconds(S::Shots) - 1.0).abs() < 1e-6);
    assert_eq!(g.combat_stats.equipped_dps(S::Shots), Some(0.0));
    assert_eq!(g.combat_stats.equipped_dps(S::Flame), None);
}
#[test]
fn late_weapon_denominator_is_time_owned_not_run_time() {
    let mut g = game();
    ticks(&mut g, 30);
    g.grant_upgrade(Upgrade::Flame);
    ticks(&mut g, 30);
    // Explicit damage for denominator arithmetic; real source wiring has separate integration tests.
    g.combat_stats.sources[S::Flame.index()].damage = 120.0;
    assert!((g.combat_stats.dps(S::Flame, g.elapsed) - 60.0).abs() < 0.001);
    assert!((g.combat_stats.equipped_dps(S::Flame).unwrap() - 120.0).abs() < 0.001);
}
#[test]
fn all_non_running_phases_freeze_equipment_clocks_and_new_game_resets_them() {
    let mut g = game();
    ticks(&mut g, 10);
    let ledger = g.combat_stats.clone();
    for phase in [Phase::Choosing, Phase::Lost, Phase::Won] {
        g.phase = phase;
        ticks(&mut g, 100);
        assert_eq!(g.combat_stats, ledger);
    }
    assert_eq!(game().combat_stats.equipped_seconds(S::Shots), 0.0);
}
#[test]
fn all_six_weapons_and_vanguard_are_timed_but_pickup_bombs_are_not() {
    let mut g = game();
    g.apply_vows([Some(Vow::Vanguard), None]).unwrap();
    for u in [
        Upgrade::Orbit,
        Upgrade::Nova,
        Upgrade::Lightning,
        Upgrade::Flame,
        Upgrade::Frost,
    ] {
        assert!(g.grant_upgrade(u));
    }
    ticks(&mut g, 1);
    for source in S::ALL {
        if source == S::Bomb {
            assert_eq!(g.combat_stats.equipped_dps(source), None);
        } else {
            assert!(
                (g.combat_stats.equipped_seconds(source) - f64::from(DT)).abs() < 1e-10,
                "{source:?}"
            );
        }
    }
}
#[test]
fn evolution_and_rank_upgrade_do_not_reset_ownership() {
    let mut g = game();
    g.grant_upgrade(Upgrade::Flame);
    ticks(&mut g, 30);
    g.grant_upgrade(Upgrade::Flame);
    g.evolutions[3] = true;
    ticks(&mut g, 30);
    assert!((g.combat_stats.equipped_seconds(S::Flame) - 2.0).abs() < 1e-6);
}
#[test]
fn vow_granted_shots_have_a_clock_even_without_base_shot_rank() {
    let mut g = game();
    g.player.shots = 0;
    g.apply_vows([Some(Vow::Fusillade), None]).unwrap();
    ticks(&mut g, 30);
    assert!(g.combat_stats.equipped_seconds(S::Shots) > 0.99);
}
