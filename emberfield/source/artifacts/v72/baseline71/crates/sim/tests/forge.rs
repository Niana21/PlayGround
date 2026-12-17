use emberfield_sim::{
    Balance, Game, Phase, Upgrade, V2,
    arsenal::Hero,
    progression::Talent,
    save::{Language, Profile},
    world::Biome,
};
fn game() -> Game {
    Game::new(702, Balance::bundled().unwrap())
}
fn durable_enemy(g: &mut Game, kind: usize, p: V2) {
    g.spawn_enemy(kind, p);
    let e = g.enemies.last_mut().unwrap();
    e.hp = 10000.0;
    e.max_hp = 10000.0;
}
fn steps(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.player.hp = g.player.max_hp;
        while g.phase == Phase::Choosing {
            g.choose(0);
        }
        g.tick(V2::ZERO);
    }
}
#[test]
fn profile_v3_migrates_without_inventing_currency() {
    let p=Profile::decode(r#"{"version":3,"best_seconds":250,"total_kills":700,"runs":8,"low_fx":false,"language":"en","hero":"seer","biome":"abyss"}"#).unwrap();
    assert_eq!(p.version, 4);
    assert_eq!(p.embers, 0);
    assert_eq!(p.talents, [0; 6]);
    assert_eq!(p.runs, 8);
    assert_eq!(p.language, Language::En);
    assert_eq!(p.hero, Hero::Seer);
    assert!(p.particles);
}
#[test]
fn invalid_talent_rank_is_rejected() {
    let p = Profile {
        talents: [6, 0, 0, 0, 0, 0],
        ..Profile::default()
    };
    assert!(Profile::decode(&serde_json::to_string(&p).unwrap()).is_err());
}
#[test]
fn forge_costs_and_ranks_are_bounded() {
    let mut p = Profile {
        embers: 1000,
        ..Profile::default()
    };
    for rank in 0..5 {
        let cost = 20 + rank as u64 * 15;
        assert_eq!(p.talent_cost(Talent::Might), Some(cost));
        let old = p.embers;
        assert!(p.purchase(Talent::Might));
        assert_eq!(p.embers, old - cost);
    }
    let old = p.clone();
    assert!(!p.purchase(Talent::Might));
    assert_eq!(p, old);
    assert_eq!(p.talent_cost(Talent::Might), None);
}
#[test]
fn unaffordable_purchase_is_a_noop() {
    let mut p = Profile {
        embers: 19,
        ..Profile::default()
    };
    let old = p.clone();
    assert!(!p.purchase(Talent::Vitality));
    assert_eq!(p, old);
}
#[test]
fn settings_reset_keeps_talents_and_wallet() {
    let mut p = Profile {
        embers: 87,
        talents: [1, 2, 3, 4, 5, 1],
        particles: false,
        high_contrast: true,
        ..Profile::default()
    };
    p.reset_settings();
    assert_eq!(p.embers, 87);
    assert_eq!(p.talents, [1, 2, 3, 4, 5, 1]);
    assert!(p.particles);
    assert!(!p.high_contrast);
}
#[test]
fn progression_applies_once_after_hero() {
    let mut g = game();
    g.select_hero(Hero::Warden);
    let p = Profile {
        talents: [2, 3, 2, 4, 3, 5],
        ..Profile::default()
    };
    assert!(g.apply_progression(&p));
    assert_eq!(g.player.max_hp, 140.0);
    assert_eq!(g.player.hp, 140.0);
    assert!((g.player.damage - 1.12).abs() < 0.001);
    assert!((g.player.haste - 1.06).abs() < 0.001);
    assert_eq!(g.player.magnet, 80.0);
    assert_eq!(g.player.armor, 5.0);
    assert!((g.player.regen - 0.5).abs() < 0.001);
    assert!(!g.apply_progression(&p));
    assert!(!g.select_hero(Hero::Seer));
}
#[test]
fn invalid_progression_cannot_change_player() {
    let mut g = game();
    let p = Profile {
        talents: [0, 0, 9, 0, 0, 0],
        ..Profile::default()
    };
    assert!(!g.apply_progression(&p));
    assert_eq!(g.player.haste, 1.0);
}
#[test]
fn progression_cannot_be_applied_during_run() {
    let mut g = game();
    g.tick(V2::ZERO);
    assert!(!g.apply_progression(&Profile::default()));
}
#[test]
fn running_run_cannot_claim_reward() {
    let mut g = game();
    let mut p = Profile::default();
    assert!(!p.claim_result(&mut g));
    assert_eq!(p.runs, 0);
    assert_eq!(g.ember_reward(), 0);
}
#[test]
fn result_reward_is_idempotent() {
    let mut g = game();
    g.phase = Phase::Won;
    g.elapsed = 300.0;
    g.kills = 250;
    g.treasures = 2;
    assert_eq!(g.ember_reward(), 65);
    let mut p = Profile::default();
    assert!(p.claim_result(&mut g));
    assert!(!p.claim_result(&mut g));
    assert_eq!(p.embers, 65);
    assert_eq!(p.runs, 1);
    assert_eq!(p.total_kills, 250);
}
#[test]
fn losing_run_has_no_victory_bonus() {
    let mut g = game();
    g.phase = Phase::Lost;
    g.elapsed = 120.0;
    g.kills = 50;
    assert_eq!(g.ember_reward(), 12);
}
#[test]
fn currency_saturates_without_overflow() {
    let mut p = Profile {
        embers: u64::MAX - 1,
        ..Profile::default()
    };
    let mut g = game();
    g.phase = Phase::Won;
    assert!(p.claim_result(&mut g));
    assert_eq!(p.embers, u64::MAX);
}
#[test]
fn dash_has_cooldown_and_phase_guard() {
    let mut g = game();
    g.phase = Phase::Choosing;
    assert!(!g.dash());
    g.phase = Phase::Running;
    assert!(g.dash());
    assert!(!g.dash());
    assert_eq!(g.player.dash_cd, 5.0);
    assert!(g.player.invuln >= 0.25);
}
#[test]
fn dash_is_faster_than_walking() {
    let mut a = game();
    let mut b = game();
    a.dash();
    a.tick(V2::new(1.0, 0.0));
    b.tick(V2::new(1.0, 0.0));
    assert!(a.player.pos.x > b.player.pos.x * 3.0);
    assert!(a.player.pos.finite());
}
#[test]
fn dash_cooldown_expires() {
    let mut g = game();
    g.dash();
    steps(&mut g, 151);
    assert_eq!(g.player.dash_cd, 0.0);
    assert!(g.dash());
}
#[test]
fn cooldown_and_status_freeze_during_choice() {
    let mut g = game();
    g.dash();
    durable_enemy(&mut g, 2, V2::new(100.0, 0.0));
    g.enemies[0].chill = 2.0;
    g.phase = Phase::Choosing;
    g.tick(V2::ZERO);
    assert_eq!(g.player.dash_cd, 5.0);
    assert_eq!(g.enemies[0].chill, 2.0);
}
#[test]
fn ice_halo_deals_damage_and_slows_movement() {
    let mut a = game();
    let mut b = game();
    for g in [&mut a, &mut b] {
        durable_enemy(g, 2, V2::new(120.0, 20.0));
    }
    a.player.frost = 3;
    steps(&mut a, 40);
    steps(&mut b, 40);
    assert!(a.enemies[0].chill > 0.0);
    assert!(a.frost_pulse > 0.0);
    assert!(a.enemies[0].hp < b.enemies[0].hp);
    assert!(
        (a.enemies[0].pos - a.player.pos).length() > (b.enemies[0].pos - b.player.pos).length()
    );
}
#[test]
fn guaranteed_critical_hit_is_counted_and_visible() {
    let mut g = game();
    g.player.critical = 1.0;
    durable_enemy(&mut g, 2, V2::new(80.0, 0.0));
    g.bolts.push(emberfield_sim::Bolt {
        id: 999,
        pos: V2::new(40.0, 0.0),
        prev: V2::new(40.0, 0.0),
        velocity: V2::new(3000.0, 0.0),
        damage: 100.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.metrics.critical_hits, 1);
    assert!((g.enemies[0].hp - 9830.0).abs() < 0.1);
    assert!(g.numbers.iter().any(|n| n.critical));
}
#[test]
fn new_upgrades_respect_caps() {
    let mut g = game();
    for n in 0..9 {
        for u in [Upgrade::Frost, Upgrade::Critical] {
            g.phase = Phase::Choosing;
            g.choices = vec![u];
            assert_eq!(g.choose(0), n < 5);
        }
    }
    assert_eq!(g.player.frost, 5);
    assert!((g.player.critical - 0.25).abs() < 0.001);
    g.phase = Phase::Choosing;
    for _ in 0..3 {
        g.reroll();
        assert!(!g.choices.contains(&Upgrade::Frost));
        assert!(!g.choices.contains(&Upgrade::Critical));
    }
}
#[test]
fn thornbloom_fires_three_projectiles() {
    let mut g = game();
    durable_enemy(&mut g, 13, V2::new(300.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty() && g.enemies[0].windup > 0.0);
    for _ in 0..22 {
        g.tick(V2::ZERO);
        if !g.hazards.is_empty() {
            break;
        }
    }
    assert_eq!(g.hazards.len(), 3);
}
#[test]
fn shade_telegraphs_then_blinks() {
    let mut g = game();
    durable_enemy(&mut g, 14, V2::new(260.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    let target = g.enemies[0].target;
    assert!(g.enemies[0].windup > 0.0);
    assert!((target - g.player.pos).length() > 250.0);
    steps(&mut g, 31);
    assert!((g.enemies[0].pos - target).length() < 6.0);
}
#[test]
fn bellkeeper_winds_up_a_ring() {
    let mut g = game();
    durable_enemy(&mut g, 15, V2::new(320.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    assert!(g.hazards.is_empty());
    steps(&mut g, 31);
    assert_eq!(g.hazards.len(), 8);
}
#[test]
fn siren_fires_twelve_shots() {
    let mut g = game();
    durable_enemy(&mut g, 16, V2::new(350.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    steps(&mut g, 31);
    assert_eq!(g.hazards.len(), 12);
}
#[test]
fn regent_telegraphs_a_dash_and_fan() {
    let mut g = game();
    durable_enemy(&mut g, 17, V2::new(350.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    steps(&mut g, 28);
    assert!(g.enemies[0].dash_left > 0.0);
    assert_eq!(g.hazards.len(), 5);
}
#[test]
fn each_biome_spawns_its_boss_even_near_cap() {
    for b in Biome::ALL {
        let mut balance = Balance::bundled().unwrap();
        balance.max_enemies = 2;
        let mut g = Game::in_biome(42, balance, b);
        g.spawn_enemy(0, V2::new(400.0, 100.0));
        g.ticks = 5399;
        g.tick(V2::ZERO);
        assert!(g.enemies.iter().any(|e| e.kind == b.boss()), "{b:?}");
        assert!(g.enemies.len() <= 2);
    }
}
#[test]
fn normal_pools_do_not_spawn_bosses() {
    for b in Biome::ALL {
        for i in 0..1000 {
            let kind = b.enemy(i as f32 / 1000.0, 100.0);
            assert!(kind < 39 && !emberfield_sim::is_boss(kind));
        }
    }
}
#[test]
fn all_talent_and_new_upgrade_translations_exist() {
    for lang in [Language::Ru, Language::En] {
        for t in Talent::ALL {
            for suffix in ["name", "desc"] {
                assert_ne!(
                    emberfield_sim::i18n::tr(lang, &format!("talent.{}.{suffix}", t.key())),
                    "[missing translation]"
                );
            }
        }
        for u in ["frost", "critical"] {
            assert_ne!(
                emberfield_sim::i18n::tr(lang, &format!("upgrade.{u}.desc")),
                "[missing translation]"
            );
        }
    }
}
#[test]
fn profile_v4_roundtrip_preserves_forge_and_accessibility() {
    let p = Profile {
        embers: 99,
        talents: [1, 2, 3, 4, 5, 1],
        particles: false,
        high_contrast: true,
        biome: Biome::Storm,
        ..Profile::default()
    };
    assert_eq!(
        p,
        Profile::decode(&serde_json::to_string(&p).unwrap()).unwrap()
    );
}

#[test]
fn every_boss_drops_a_chest() {
    for kind in [3, 16, 17] {
        let mut g = game();
        g.spawn_enemy(kind, V2::new(250.0, 0.0));
        g.enemies[0].hp = 0.0;
        g.tick(V2::ZERO);
        assert!(
            g.loot
                .iter()
                .any(|item| item.kind == emberfield_sim::arsenal::LootKind::Chest),
            "boss {kind}"
        );
    }
}
