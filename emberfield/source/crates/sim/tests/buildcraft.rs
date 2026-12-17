use emberfield_sim::{
    Balance, Game, Phase, Upgrade, V2,
    arsenal::{Hero, Loot, LootKind},
    builds::{ChestReward, Evolution, GuideKind},
    progression::Talent,
    save::Profile,
    stage::{self, Region},
    world::Biome,
};
fn game() -> Game {
    let mut g = Game::new(808, Balance::bundled().unwrap());
    g.balance.spawn_interval = 10000.0;
    g
}
fn chest(g: &mut Game) {
    g.loot.push(Loot {
        id: 900001,
        pos: g.player.pos,
        kind: LootKind::Chest,
    });
    g.tick(V2::ZERO);
}
fn choose(g: &mut Game, u: Upgrade) {
    g.phase = Phase::Choosing;
    g.choices = vec![u];
    assert!(g.choose(0));
}
fn ready(g: &mut Game) {
    g.player.orbit = 5;
    g.player.nova = 5;
    g.player.frost = 5;
    g.player.flame = 5;
    g.player.magnet = 118.0;
    g.player.damage = 1.6;
    g.player.regen = 0.5;
    g.player.critical = 0.15;
}
#[test]
fn base_weapon_counts_as_rank_one() {
    let g = game();
    assert_eq!(g.upgrade_rank(Upgrade::Multishot), 1);
    assert_eq!(g.passive_slots(), 0);
}
#[test]
fn hero_starting_weapons_have_real_ranks() {
    let mut g = game();
    g.select_hero(Hero::Seer);
    assert_eq!(g.upgrade_rank(Upgrade::Lightning), 1);
    assert_eq!(g.passive_slots(), 0);
}
#[test]
fn forged_bonuses_do_not_consume_slots() {
    let mut g = game();
    let mut p = Profile::default();
    p.talents[Talent::Armor.index()] = 5;
    g.apply_progression(&p);
    assert_eq!(g.passive_slots(), 0);
    assert!(g.player.armor >= 5.0);
}
#[test]
fn six_passives_exclude_only_new_passives() {
    let mut g = game();
    for u in [
        Upgrade::Damage,
        Upgrade::Haste,
        Upgrade::Vitality,
        Upgrade::Magnet,
        Upgrade::Regen,
        Upgrade::Critical,
    ] {
        assert!(g.grant_upgrade(u));
    }
    assert_eq!(g.passive_slots(), 6);
    assert!(!g.upgrade_available(Upgrade::Speed));
    assert!(!g.upgrade_available(Upgrade::Armor));
    assert!(g.upgrade_available(Upgrade::Damage));
    assert!(g.upgrade_available(Upgrade::Frost));
}
#[test]
fn passives_stop_at_five_ranks() {
    let mut g = game();
    for _ in 0..5 {
        assert!(g.grant_upgrade(Upgrade::Damage));
    }
    assert_eq!(g.upgrade_rank(Upgrade::Damage), 5);
    assert!(!g.grant_upgrade(Upgrade::Damage));
    assert!((g.player.damage - 2.0).abs() < 0.001);
}
#[test]
fn no_capped_stat_noop_is_offered() {
    let mut g = game();
    g.player.armor = 12.0;
    g.player.regen = 2.5;
    g.player.speed = 340.0;
    g.player.haste = 5.0;
    g.player.magnet = 500.0;
    g.player.critical = 0.3;
    for u in [
        Upgrade::Armor,
        Upgrade::Regen,
        Upgrade::Speed,
        Upgrade::Haste,
        Upgrade::Magnet,
        Upgrade::Critical,
    ] {
        assert!(!g.upgrade_available(u));
    }
}
#[test]
fn even_level_has_an_owned_option() {
    let mut g = game();
    g.xp = g.xp_needed();
    g.tick(V2::ZERO);
    assert_eq!(g.level, 2);
    assert!(g.choices.contains(&Upgrade::Multishot));
}
#[test]
fn choices_remain_unique_and_eligible_for_many_seeds() {
    for seed in 1..120 {
        let mut g = Game::new(seed, Balance::bundled().unwrap());
        g.xp = 500;
        g.tick(V2::ZERO);
        for _ in 0..8 {
            if g.phase != Phase::Choosing {
                break;
            }
            let mut seen = vec![];
            for &u in &g.choices {
                assert!(!seen.contains(&u));
                assert!(g.upgrade_available(u));
                seen.push(u);
            }
            assert!(g.choose(0));
        }
    }
}
#[test]
fn maxed_inventory_has_health_and_ember_fallback() {
    let mut g = game();
    g.banned = Upgrade::ALL.to_vec();
    g.xp = g.xp_needed();
    g.tick(V2::ZERO);
    assert_eq!(g.choices, vec![Upgrade::Mend, Upgrade::Salvage]);
    g.choose(1);
    assert_eq!(g.run_embers, 3);
    assert_eq!(g.phase, Phase::Running);
}
#[test]
fn fallback_cannot_be_banished_rerolled_or_skipped() {
    let mut g = game();
    g.banned = Upgrade::ALL.to_vec();
    g.xp = 11;
    g.tick(V2::ZERO);
    assert!(!g.banish(0));
    assert!(!g.reroll());
    assert!(!g.skip_level());
    assert_eq!((g.rerolls, g.banishes, g.skips), (3, 2, 2));
}
#[test]
fn health_fallback_caps_at_max() {
    let mut g = game();
    g.player.hp = 90.0;
    choose(&mut g, Upgrade::Mend);
    assert_eq!(g.player.hp, g.player.max_hp);
}
#[test]
fn choice_grants_resume_protection() {
    let mut g = game();
    choose(&mut g, Upgrade::Orbit);
    assert!(g.player.invuln >= 0.5);
}
#[test]
fn skip_consumes_charge_and_preserves_twenty_percent_xp() {
    let mut g = game();
    g.xp = 11;
    g.tick(V2::ZERO);
    let gained = g.xp_needed() / 5;
    assert!(g.skip_level());
    assert_eq!(g.xp, gained);
    assert_eq!(g.skips, 1);
    assert!(g.banned.is_empty());
    assert_eq!(g.phase, Phase::Running);
    assert!(g.player.invuln >= 0.5);
}
#[test]
fn skip_outside_choice_is_noop() {
    let mut g = game();
    assert!(!g.skip_level());
    assert_eq!(g.skips, 2);
}
#[test]
fn skip_zero_charges_is_noop() {
    let mut g = game();
    g.xp = 11;
    g.tick(V2::ZERO);
    g.skips = 0;
    assert!(!g.skip_level());
    assert_eq!(g.phase, Phase::Choosing);
}
#[test]
fn banish_prevents_owned_chest_upgrades() {
    let mut g = game();
    g.banned.push(Upgrade::Multishot);
    chest(&mut g);
    assert_eq!(g.player.shots, 1);
    assert!(
        g.last_treasure
            .iter()
            .all(|r| matches!(r, ChestReward::Embers(_)))
    );
}
#[test]
fn chest_never_unlocks_unowned_weapons_or_passives() {
    let mut g = game();
    for _ in 0..8 {
        chest(&mut g);
    }
    for u in Upgrade::ALL {
        if u != Upgrade::Multishot {
            assert_eq!(g.upgrade_rank(u), 0);
        }
    }
    assert_eq!(g.level, 1);
    assert_eq!(g.xp, 0);
}
#[test]
fn chest_ranks_respect_caps() {
    let mut g = game();
    for _ in 0..30 {
        chest(&mut g);
    }
    assert_eq!(g.player.shots, 5);
    assert!(g.run_embers > 0);
    assert!(g.last_treasure.len() <= 5);
}
#[test]
fn every_treasure_tier_occurs_deterministically() {
    let mut counts = [false; 6];
    for seed in 1..200 {
        let mut a = Game::new(seed, Balance::bundled().unwrap());
        let mut b = Game::new(seed, Balance::bundled().unwrap());
        chest(&mut a);
        chest(&mut b);
        assert_eq!(a.last_treasure, b.last_treasure);
        let n = a.last_treasure.len();
        assert!([1, 3, 5].contains(&n));
        counts[n] = true;
    }
    assert!(counts[1] && counts[3] && counts[5]);
}
#[test]
fn a_past_chest_does_not_evolve_a_later_build() {
    let mut g = game();
    chest(&mut g);
    ready(&mut g);
    assert!(g.evolutions.iter().all(|&e| !e));
    assert!(g.evolution_ready(Evolution::Eclipse));
}
#[test]
fn each_chest_evolves_at_most_one_ready_weapon() {
    let mut g = game();
    ready(&mut g);
    for count in 1..=4 {
        chest(&mut g);
        assert_eq!(g.evolutions.iter().filter(|&&e| e).count(), count);
    }
    assert!(g.orbit_evolved() && g.nova_evolved() && g.frost_evolved() && g.flame_evolved());
}
#[test]
fn evolution_is_stable_after_activation() {
    let mut g = game();
    ready(&mut g);
    chest(&mut g);
    g.player.magnet = 48.0;
    assert!(g.orbit_evolved());
    assert!(!g.evolution_ready(Evolution::Eclipse));
}
#[test]
fn banned_weapon_cannot_evolve() {
    let mut g = game();
    ready(&mut g);
    g.banned.push(Upgrade::Orbit);
    chest(&mut g);
    assert!(!g.orbit_evolved());
    assert!(g.nova_evolved());
}
#[test]
fn chest_checks_recipe_before_its_rank_upgrades() {
    let mut g = game();
    g.player.orbit = 4;
    g.player.magnet = 118.0;
    g.banned = Upgrade::ALL
        .into_iter()
        .filter(|&u| u != Upgrade::Orbit)
        .collect();
    chest(&mut g);
    assert_eq!(g.player.orbit, 5);
    assert!(!g.orbit_evolved());
    chest(&mut g);
    assert!(g.orbit_evolved());
}
#[test]
fn chest_does_not_change_phase_or_force_an_xp_choice() {
    let mut g = game();
    chest(&mut g);
    assert_eq!(g.phase, Phase::Running);
    assert!(g.choices.is_empty());
}
#[test]
fn chest_pulse_and_rewards_are_frozen_in_choice() {
    let mut g = game();
    chest(&mut g);
    let pulse = g.treasure_pulse;
    let rewards = g.last_treasure.clone();
    g.phase = Phase::Choosing;
    g.tick(V2::new(1.0, 0.0));
    assert_eq!(g.treasure_pulse, pulse);
    assert_eq!(g.last_treasure, rewards);
}
#[test]
fn bonus_embers_are_paid_only_on_run_settlement() {
    let mut g = game();
    g.run_embers = 9;
    assert_eq!(g.ember_reward(), 0);
    g.phase = Phase::Lost;
    assert_eq!(g.ember_reward(), 9);
    let mut p = Profile::default();
    let n = p.embers;
    assert!(p.claim_result(&mut g));
    assert_eq!(p.embers, n + 9);
    assert!(!p.claim_result(&mut g));
}
#[test]
fn guide_prefers_existing_chest() {
    let mut g = game();
    let pos = V2::new(1600.0, 900.0);
    g.loot.push(Loot {
        id: 12,
        pos,
        kind: LootKind::Chest,
    });
    let target = g.guide_target().unwrap();
    assert_eq!(target.kind, GuideKind::Chest);
    assert_eq!(target.pos, pos);
}
#[test]
fn guide_targets_valid_unused_altar_on_every_biome() {
    for biome in Biome::ALL {
        let mut g = game();
        g.biome = biome;
        let target = g.guide_target().unwrap();
        assert_eq!(target.kind, GuideKind::Altar);
        assert_eq!(stage::at(g.seed, biome, target.pos), Region::Shrine);
        let x = (target.pos.x / stage::CELL).floor() as i32;
        let y = (target.pos.y / stage::CELL).floor() as i32;
        g.shrines.push((x, y));
        assert_ne!(g.guide_target().unwrap().pos, target.pos);
    }
}
#[test]
fn guide_handles_negative_coordinates() {
    let mut g = game();
    g.player.pos = V2::new(-5300.0, -7000.0);
    let t = g.guide_target().unwrap();
    assert!(t.pos.finite());
    assert!((t.pos - g.player.pos).length() < 2200.0);
}
#[test]
fn guide_can_lead_low_health_player_to_supply() {
    let mut g = game();
    // This fixture must actually contain healing, not the old seed808 magnet.
    g.seed = 810;
    g.player.pos = emberfield_sim::supplies::center(9, 3) - V2::new(100.0, 0.0);
    g.player.hp = 10.0;
    assert_eq!(g.guide_target().unwrap().kind, GuideKind::Supply);
}
#[test]
fn guide_respects_exhausted_altar_and_supply_caps() {
    let mut g = game();
    for i in 0..16 {
        g.shrines.push((i, 0));
    }
    for i in 0..64 {
        g.supplies.push((i, 0));
    }
    g.player.hp = 10.0;
    assert!(g.guide_target().is_none());
}
#[test]
fn full_loot_pool_does_not_consume_altar() {
    let mut g = game();
    g.player.pos = emberfield_sim::supplies::center(3, 3);
    g.player.prev = g.player.pos;
    for id in 0..32 {
        g.loot.push(Loot {
            id,
            pos: V2::new(3000.0, 3000.0),
            kind: LootKind::Heal,
        });
    }
    g.tick(V2::ZERO);
    assert!(g.shrines.is_empty());
    g.loot.clear();
    g.tick(V2::ZERO);
    assert_eq!(g.shrines.len(), 1);
    assert_eq!(g.treasures, 1);
}
#[test]
fn elite_chest_replaces_an_ordinary_item_at_loot_cap() {
    let mut g = game();
    for id in 0..32 {
        g.loot.push(Loot {
            id,
            pos: V2::new(5000.0, 5000.0),
            kind: LootKind::Heal,
        });
    }
    g.spawn_enemy(18, V2::new(400.0, 0.0));
    g.enemies[0].elite = true;
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 32);
    assert!(g.loot.iter().any(|l| l.kind == LootKind::Chest));
}
#[test]
fn full_chest_pool_stays_bounded_without_replacing_existing_chests() {
    let mut g = game();
    for id in 0..32 {
        g.loot.push(Loot {
            id,
            pos: V2::new(5000.0 + id as f32, 5000.0),
            kind: LootKind::Chest,
        });
    }
    g.spawn_enemy(18, V2::new(400.0, 0.0));
    g.enemies[0].elite = true;
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.loot.len(), 32);
    assert_eq!(g.loot[0].id, 0);
}
