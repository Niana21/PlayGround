use emberfield_sim::{
    Balance, Bolt, Game, Phase, Upgrade, V2,
    arsenal::{Hero, Loot, LootKind},
    builds::{Evolution, PASSIVE_SLOTS},
    save::Profile,
    vows::{self, LoadoutError, Vow},
    world::Biome,
};
fn game(slots: [Option<Vow>; 2]) -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 1e6;
    b.boss_at = 1e6;
    let mut g = Game::new(77, b);
    g.apply_vows(slots).unwrap();
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g.player.damage = 0.0;
    g
}
fn one(v: Vow) -> Game {
    game([Some(v), None])
}
fn target(g: &mut Game, pos: V2) -> u64 {
    g.spawn_enemy(2, pos);
    let e = g.enemies.last_mut().unwrap();
    e.hp = 10000.0;
    e.max_hp = e.hp;
    e.speed = 0.0;
    e.damage = 0.0;
    e.id
}
fn strike(g: &mut Game, chill: bool) -> f32 {
    g.enemies.clear();
    g.bolts.clear();
    let id = target(g, V2::new(250.0, 0.0));
    let e = g.enemies.last_mut().unwrap();
    e.chill = if chill { 2.0 } else { 0.0 };
    let p = e.pos;
    g.bolts.push(Bolt {
        id: 999001,
        pos: p,
        prev: p,
        velocity: V2::ZERO,
        damage: 10.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    10000.0 - g.enemies.iter().find(|e| e.id == id).unwrap().hp
}
#[test]
fn selection_is_optional_and_does_not_occupy_passive_slots() {
    let g = game([None; 2]);
    assert_eq!(g.vows(), [None; 2]);
    assert_eq!(g.passive_slots(), 0);
    assert_eq!(PASSIVE_SLOTS, 6);
}
#[test]
fn toggle_compacts_and_removes_without_changing_other_slot() {
    let mut s = [None; 2];
    vows::toggle(&mut s, Vow::Blood).unwrap();
    vows::toggle(&mut s, Vow::Vanguard).unwrap();
    vows::toggle(&mut s, Vow::Blood).unwrap();
    assert_eq!(s, [Some(Vow::Vanguard), None]);
}
#[test]
fn full_selection_rejection_is_atomic() {
    let mut s = [Some(Vow::Blood), Some(Vow::Vanguard)];
    let before = s;
    assert_eq!(
        vows::toggle(&mut s, Vow::Fusillade),
        Err(LoadoutError::Full)
    );
    assert_eq!(s, before);
}
#[test]
fn conflict_is_symmetric_and_does_not_mutate() {
    for (a, b) in [(Vow::Stillwater, Vow::Pilgrim), (Vow::Cinders, Vow::Rime)] {
        for (a, b) in [(a, b), (b, a)] {
            let mut s = [Some(a), None];
            assert!(!a.compatible(b));
            assert_eq!(vows::toggle(&mut s, b), Err(LoadoutError::Conflict));
            assert_eq!(s, [Some(a), None]);
        }
    }
}
#[test]
fn exactly_35_legal_unordered_loadouts() {
    let pairs = Vow::ALL
        .iter()
        .enumerate()
        .map(|(i, a)| {
            Vow::ALL[i + 1..]
                .iter()
                .filter(|b| a.compatible(**b))
                .count()
        })
        .sum::<usize>();
    assert_eq!(pairs + 8 + 1, 35);
}
#[test]
fn invalid_initial_loadout_can_be_corrected_before_commit() {
    let mut g = Game::new(1, Balance::bundled().unwrap());
    assert_eq!(
        g.apply_vows([Some(Vow::Blood), Some(Vow::Blood)]),
        Err(LoadoutError::Conflict)
    );
    assert_eq!(
        g.apply_vows([None, Some(Vow::Blood)]),
        Err(LoadoutError::Conflict)
    );
    assert!(g.apply_vows([Some(Vow::Blood), None]).is_ok());
}
#[test]
fn loadout_cannot_be_reapplied_or_changed_after_start() {
    let mut g = Game::new(1, Balance::bundled().unwrap());
    g.apply_vows([None; 2]).unwrap();
    assert_eq!(
        g.apply_vows([Some(Vow::Blood), None]),
        Err(LoadoutError::Locked)
    );
    let mut g = Game::new(1, Balance::bundled().unwrap());
    g.tick(V2::ZERO);
    assert_eq!(g.apply_vows([None; 2]), Err(LoadoutError::Locked));
}
#[test]
fn choosing_and_terminal_phases_reject_initial_loadouts() {
    for phase in [Phase::Choosing, Phase::Won, Phase::Lost] {
        let mut g = Game::new(1, Balance::bundled().unwrap());
        g.phase = phase;
        assert_eq!(g.apply_vows([None; 2]), Err(LoadoutError::Locked));
    }
}
#[test]
fn every_hero_and_forge_preserve_base_stats_and_no_vow_ranks() {
    for hero in Hero::ALL {
        let mut g = Game::new(1, Balance::bundled().unwrap());
        g.select_hero(hero);
        let p = Profile {
            talents: [5; 6],
            ..Default::default()
        };
        g.apply_progression(&p);
        let base = (
            g.player.max_hp,
            g.player.speed,
            g.player.damage,
            g.player.armor,
            g.player.regen,
        );
        g.apply_vows([Some(Vow::Blood), Some(Vow::Vanguard)])
            .unwrap();
        assert_eq!(
            (
                g.player.max_hp,
                g.player.speed,
                g.player.damage,
                g.player.armor,
                g.player.regen
            ),
            base
        );
        assert_eq!(g.passive_slots(), 0);
    }
}
#[test]
fn no_vows_keep_damage_dash_and_lifetimes_unchanged() {
    let mut g = game([None; 2]);
    assert!((strike(&mut g, false) - 10.0).abs() < 0.01);
    assert_eq!(g.dash_recharge(), 5.0);
    assert_eq!(g.incoming_factor(), 1.0);
    assert_eq!(g.flame_duration(), 2.6);
    assert_eq!(g.frost_slow_duration(), 2.5);
}
#[test]
fn stillwater_builds_from_actual_stillness_and_resets_on_motion() {
    let mut g = one(Vow::Stillwater);
    for _ in 0..65 {
        g.tick(V2::ZERO);
    }
    assert!((g.vow_damage_factor() - 1.4).abs() < 0.001);
    assert!((strike(&mut g, false) - 14.0).abs() < 0.02);
    g.tick(V2::new(1.0, 0.0));
    assert_eq!(g.vow_damage_factor(), 1.0);
    assert_eq!(g.dash_recharge(), 7.0);
}
#[test]
fn pilgrim_needs_real_movement_and_stillness_has_a_cost() {
    let mut g = one(Vow::Pilgrim);
    assert_eq!(g.incoming_factor(), 1.2);
    for _ in 0..35 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert!((g.vow_damage_factor() - 1.25).abs() < 0.001);
    assert_eq!(g.incoming_factor(), 1.0);
    g.tick(V2::ZERO);
    assert_eq!(g.vow_damage_factor(), 1.0);
    assert_eq!(g.incoming_factor(), 1.2);
}
#[test]
fn blocked_movement_is_not_free_pilgrim_charge() {
    let mut g = one(Vow::Pilgrim);
    g.player.speed = 0.0;
    for _ in 0..40 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert_eq!(g.vow_damage_factor(), 1.0);
}
#[test]
fn choosing_freezes_charge_and_all_vow_pulses() {
    let mut g = one(Vow::Stillwater);
    g.phase = Phase::Choosing;
    let a = g.vow_damage_factor();
    for _ in 0..120 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.vow_damage_factor(), a);
}
#[test]
fn blood_heals_once_per_eight_real_kills() {
    let mut g = one(Vow::Blood);
    g.player.hp = 50.0;
    for n in 0..8 {
        target(&mut g, V2::new(400.0, n as f32));
        g.enemies.last_mut().unwrap().hp = 0.0;
    }
    g.tick(V2::ZERO);
    assert_eq!(g.kills, 8);
    assert_eq!(g.player.hp, 52.0);
    assert_eq!(g.metrics.vow_healing, 2.0);
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, 52.0);
    assert!((24..=32).contains(&g.remains.len()));
}
#[test]
fn blood_never_overheals_or_revives() {
    for hp in [0.0, 99.0, 100.0] {
        let mut g = one(Vow::Blood);
        g.player.hp = hp;
        g.kills = 7;
        target(&mut g, V2::new(400.0, 0.0));
        g.enemies.last_mut().unwrap().hp = 0.0;
        g.tick(V2::ZERO);
        assert_eq!(g.player.hp, if hp == 0.0 { 0.0 } else { 100.0 });
    }
}
#[test]
fn distant_culls_do_not_pay_blood() {
    let mut g = one(Vow::Blood);
    g.kills = 7;
    g.player.hp = 50.0;
    target(&mut g, V2::new(20000.0, 0.0));
    g.ticks = 14;
    g.tick(V2::ZERO);
    assert_eq!(g.kills, 7);
    assert_eq!(g.player.hp, 50.0);
}
#[test]
fn incoming_prices_stack_before_armor() {
    let mut g = game([Some(Vow::Blood), Some(Vow::Vanguard)]);
    g.player.hp = 100.0;
    g.player.armor = 2.0;
    target(&mut g, V2::ZERO);
    g.enemies[0].damage = 10.0;
    g.tick(V2::ZERO);
    assert!((g.player.hp - (100.0 - (10.0 * 1.25 * 1.15 - 2.0))).abs() < 0.01);
}
#[test]
fn vanguard_recharge_and_single_bounded_shockwave() {
    let mut g = one(Vow::Vanguard);
    g.player.damage = 1.0;
    target(&mut g, V2::new(80.0, 0.0));
    assert!(g.dash());
    assert!((g.player.dash_cd - 3.2).abs() < 0.001);
    assert!(!g.dash());
    g.tick(V2::ZERO);
    assert_eq!(g.metrics.vow_bursts, 1);
    assert!(g.enemies[0].hp <= 9950.0);
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.metrics.vow_bursts, 1);
    assert!(g.flashes.len() <= 96);
}
#[test]
fn stillwater_multiplies_vanguard_recharge_instead_of_overwriting() {
    let g = game([Some(Vow::Stillwater), Some(Vow::Vanguard)]);
    assert!((g.dash_recharge() - 4.48).abs() < 0.001);
}
#[test]
fn conductor_has_a_real_projectile_price_and_bounded_chain() {
    let mut g = one(Vow::Conductor);
    g.player.lightning = 5;
    assert_eq!(g.lightning_targets(), 8);
    assert_eq!(g.bolt_factor(), 0.75);
    g.evolutions[5] = true;
    assert_eq!(g.lightning_targets(), 10);
}
#[test]
fn fusillade_changes_volley_not_weapon_rank() {
    let mut g = one(Vow::Fusillade);
    assert_eq!(g.upgrade_rank(Upgrade::Multishot), 1);
    assert_eq!(g.volley_size(), 3);
    assert_eq!(g.bolt_factor(), 0.65);
    g.player.shots = 5;
    assert_eq!(g.volley_size(), 7);
}
#[test]
fn projectile_prices_multiply_in_combined_loadout() {
    let g = game([Some(Vow::Conductor), Some(Vow::Fusillade)]);
    assert!((g.bolt_factor() - 0.4875).abs() < 0.0001);
}
#[test]
fn cinders_and_rime_have_explicit_opposite_element_prices() {
    let mut a = one(Vow::Cinders);
    assert!((a.flame_duration() - 4.16).abs() < 0.01);
    assert_eq!(a.frost_slow_duration(), 1.0);
    a.evolutions[2] = true;
    assert_eq!(a.frost_slow_duration(), 1.0);
    a.evolutions[3] = true;
    assert_eq!(a.flame_duration(), 6.4);
    let mut b = one(Vow::Rime);
    assert!((b.flame_duration() - 1.56).abs() < 0.01);
    b.player.frost = 5;
    b.evolutions[2] = true;
    assert_eq!(b.frost_radius(), 250.0);
}
#[test]
fn rime_damage_bonus_needs_chill() {
    let mut g = one(Vow::Rime);
    assert!((strike(&mut g, false) - 10.0).abs() < 0.01);
    assert!((strike(&mut g, true) - 12.0).abs() < 0.01);
}
fn chest(g: &mut Game) {
    g.loot.push(Loot {
        id: 900001,
        pos: g.player.pos,
        kind: LootKind::Chest,
    });
    g.tick(V2::ZERO);
}
#[test]
fn new_evolutions_require_rank_support_and_new_chest() {
    for (e, u) in [
        (Evolution::Crossfire, Upgrade::Multishot),
        (Evolution::Tempest, Upgrade::Lightning),
    ] {
        let mut g = game([None; 2]);
        g.player.speed = 205.0;
        g.player.haste = 1.5;
        assert!(!g.evolution_ready(e));
        while g.upgrade_rank(u) < 5 {
            assert!(g.grant_upgrade(u));
        }
        assert!(g.evolution_ready(e));
        assert!(!g.evolutions[e.index()]);
        chest(&mut g);
        assert!(g.evolutions[e.index()]);
    }
}
#[test]
fn new_recipes_reject_just_below_threshold_and_banished_weapon() {
    let mut g = game([None; 2]);
    g.player.shots = 5;
    g.player.lightning = 5;
    g.player.speed = 204.0;
    g.player.haste = 1.49;
    assert!(!g.evolution_ready(Evolution::Crossfire));
    assert!(!g.evolution_ready(Evolution::Tempest));
    g.player.speed = 205.0;
    g.player.haste = 1.5;
    g.banned = vec![Upgrade::Multishot, Upgrade::Lightning];
    assert!(!g.evolution_ready(Evolution::Crossfire));
    assert!(!g.evolution_ready(Evolution::Tempest));
}
#[test]
fn one_chest_never_grants_both_new_evolutions() {
    let mut g = game([None; 2]);
    g.player.shots = 5;
    g.player.lightning = 5;
    g.player.speed = 205.0;
    g.player.haste = 1.5;
    chest(&mut g);
    assert!(g.shots_evolved());
    assert!(!g.lightning_evolved());
    chest(&mut g);
    assert!(g.lightning_evolved());
}
#[test]
fn crossfire_fires_opposite_fans_instead_of_inflating_item_rank() {
    let mut g = one(Vow::Fusillade);
    g.player.damage = 1.0;
    g.player.shots = 5;
    g.evolutions[4] = true;
    target(&mut g, V2::new(400.0, 0.0));
    for _ in 0..30 {
        g.tick(V2::ZERO);
        if g.bolts.len() >= 14 {
            break;
        }
    }
    assert!(g.bolts.iter().any(|b| b.velocity.x > 0.0));
    assert!(g.bolts.iter().any(|b| b.velocity.x < 0.0));
    assert_eq!(g.player.shots, 5);
    assert!(g.bolts.len() <= 256);
}
#[test]
fn sky_sunder_and_conductor_reach_ten_unique_chilled_targets() {
    let mut g = one(Vow::Conductor);
    g.player.lightning = 5;
    g.evolutions[5] = true;
    g.player.damage = 1.0;
    for n in 0..10 {
        target(
            &mut g,
            V2::new(150.0 + (n % 5) as f32 * 30.0, 80.0 + (n / 5) as f32 * 30.0),
        );
    }
    for _ in 0..20 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.enemies.iter().filter(|e| e.chill > 0.0).count(), 10);
    assert!(g.arcs.len() <= 32);
}
#[test]
fn new_evolution_flags_are_stable_after_support_changes() {
    let mut g = game([None; 2]);
    g.evolutions[4] = true;
    g.evolutions[5] = true;
    g.player.speed = 165.0;
    g.player.haste = 1.0;
    assert!(g.shots_evolved() && g.lightning_evolved());
    assert!(!g.evolution_ready(Evolution::Crossfire));
}
#[test]
fn six_recipe_weapons_and_supports_are_unique_and_valid() {
    assert_eq!(Evolution::ALL.len(), 6);
    let weapons: std::collections::HashSet<_> = Evolution::ALL
        .iter()
        .map(|e| e.weapon().index().unwrap())
        .collect();
    assert_eq!(weapons.len(), 6);
    assert!(Evolution::ALL.iter().all(|e| !e.support().is_weapon()));
}
#[test]
fn all_legal_pairs_keep_finite_multipliers_across_heroes_maps() {
    for a in Vow::ALL {
        for b in Vow::ALL {
            if !a.compatible(b) {
                continue;
            }
            for biome in Biome::ALL {
                for hero in Hero::ALL {
                    let mut g = Game::in_biome(77, Balance::bundled().unwrap(), biome);
                    g.select_hero(hero);
                    g.apply_vows([Some(a), Some(b)]).unwrap();
                    assert!(g.vow_damage_factor().is_finite());
                    assert!(g.incoming_factor().is_finite());
                    assert!(g.dash_recharge() > 0.0);
                    assert!(g.volley_size() <= 7);
                    assert!(g.lightning_targets() <= 10);
                }
            }
        }
    }
}
#[test]
fn a_new_game_has_no_leaked_vows_evolutions_or_charges() {
    let mut old = one(Vow::Stillwater);
    for _ in 0..70 {
        old.tick(V2::ZERO);
    }
    old.evolutions = [true; 6];
    let g = Game::new(77, Balance::bundled().unwrap());
    assert_eq!(g.vows(), [None; 2]);
    assert_eq!(g.evolutions, [false; 6]);
    assert_eq!(g.vow_damage_factor(), 1.0);
}
#[test]
fn vow_none_application_preserves_seeded_spawn_sequence() {
    let b = Balance::bundled().unwrap();
    let mut a = Game::new(77, b.clone());
    let mut c = Game::new(77, b);
    c.apply_vows([None; 2]).unwrap();
    for _ in 0..90 {
        a.tick(V2::ZERO);
        c.tick(V2::ZERO);
    }
    assert_eq!(a.enemies.len(), c.enemies.len());
    for (x, y) in a.enemies.iter().zip(&c.enemies) {
        assert_eq!((x.kind, x.pos, x.hp), (y.kind, y.pos, y.hp));
    }
}
