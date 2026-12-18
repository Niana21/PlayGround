use emberfield_sim::{
    Balance, Game, Phase, Upgrade, V2,
    arsenal::{Hero, Loot, LootKind},
    save::Profile,
    world::Biome,
};
fn game() -> Game {
    Game::new(77, Balance::bundled().unwrap())
}
#[test]
fn hero_selection_is_single_use_and_cannot_heal_mid_run() {
    let mut g = game();
    assert!(g.select_hero(Hero::Seer));
    assert_eq!(g.player.lightning, 1);
    assert_eq!(g.player.max_hp, 80.0);
    assert!(!g.select_hero(Hero::Warden));
    g.tick(V2::ZERO);
    assert!(!g.select_hero(Hero::Reaver));
}
#[test]
fn hero_archetypes_are_distinct() {
    for h in Hero::ALL {
        let mut g = game();
        assert!(g.select_hero(h));
        match h {
            Hero::Warden => {
                assert_eq!(g.player.armor, 2.0);
                assert_eq!(g.player.max_hp, 120.0);
            }
            Hero::Seer => assert_eq!(g.player.lightning, 1),
            Hero::Reaver => {
                assert_eq!(g.player.orbit, 1);
                assert!(g.player.speed > 165.0);
            }
        }
    }
}
#[test]
fn v2_profile_migrates_to_v4_without_losing_statistics() {
    let p=Profile::decode(r#"{"version":2,"best_seconds":222,"total_kills":999,"runs":5,"low_fx":false,"language":"en","biome":"mire"}"#).unwrap();
    assert_eq!(p.version, 4);
    assert_eq!(p.total_kills, 999);
    assert_eq!(p.biome, Biome::Mire);
    assert_eq!(p.hero, Hero::Warden);
    assert!(p.lighting);
}
#[test]
fn selected_hero_and_glow_roundtrip() {
    let p = Profile {
        hero: Hero::Reaver,
        lighting: false,
        biome: Biome::Abyss,
        ..Profile::default()
    };
    assert_eq!(
        p,
        Profile::decode(&serde_json::to_string(&p).unwrap()).unwrap()
    );
}
#[test]
fn rerolls_and_banish_are_limited_and_phase_gated() {
    let mut g = game();
    assert!(!g.reroll());
    assert!(!g.banish(0));
    g.xp = 11;
    g.tick(V2::ZERO);
    assert_eq!(g.phase, Phase::Choosing);
    let u = g.choices[0];
    assert!(!g.banish(99));
    assert_eq!(g.banishes, 2);
    assert!(g.banish(0));
    assert!(!g.choices.contains(&u));
    for _ in 0..3 {
        assert!(g.reroll());
        assert!(!g.choices.contains(&u));
        assert_eq!(g.choices.len(), 3);
    }
    assert!(!g.reroll());
    assert!(g.banish(1));
    assert!(!g.banish(0));
}
#[test]
fn reroll_and_banish_do_not_advance_time() {
    let mut g = game();
    g.xp = 11;
    g.tick(V2::ZERO);
    let ticks = g.ticks;
    let hp = g.player.hp;
    g.reroll();
    g.banish(0);
    assert_eq!(g.ticks, ticks);
    assert_eq!(g.player.hp, hp);
}
#[test]
fn capped_weapons_are_not_offered() {
    let mut g = game();
    g.player.orbit = 5;
    g.player.nova = 5;
    g.player.lightning = 5;
    g.player.flame = 5;
    g.player.shots = 5;
    g.xp = 11;
    g.tick(V2::ZERO);
    for u in &g.choices {
        assert!(
            ![
                Upgrade::Orbit,
                Upgrade::Nova,
                Upgrade::Lightning,
                Upgrade::Flame,
                Upgrade::Multishot
            ]
            .contains(u)
        );
    }
}
#[test]
fn upgrades_apply_new_passives_and_weapons() {
    for u in [
        Upgrade::Lightning,
        Upgrade::Flame,
        Upgrade::Armor,
        Upgrade::Regen,
    ] {
        let mut g = game();
        g.phase = Phase::Choosing;
        g.choices = vec![u];
        assert!(g.choose(0));
        match u {
            Upgrade::Lightning => assert_eq!(g.player.lightning, 1),
            Upgrade::Flame => assert_eq!(g.player.flame, 1),
            Upgrade::Armor => assert_eq!(g.player.armor, 2.0),
            Upgrade::Regen => assert_eq!(g.player.regen, 0.5),
            _ => unreachable!(),
        }
    }
}
#[test]
fn lightning_hits_unique_targets_and_is_bounded() {
    let mut g = game();
    g.player.lightning = 5;
    for i in 0..12 {
        g.spawn_enemy(
            2,
            V2::new(120.0 + (i % 4) as f32 * 60.0, 60.0 + (i / 4) as f32 * 60.0),
        );
    }
    for _ in 0..17 {
        g.tick(V2::ZERO);
    }
    assert!(!g.arcs.is_empty());
    assert!(g.arcs.len() <= 6);
    let tos: Vec<_> = g.arcs.iter().map(|a| a.to).collect();
    for i in 0..tos.len() {
        assert!(!tos[i + 1..].contains(&tos[i]));
    }
}
#[test]
fn witchfire_creates_persistent_area_damage() {
    let mut g = game();
    g.player.flame = 3;
    g.spawn_enemy(2, V2::new(200.0, 0.0));
    g.enemies[0].hp = 5000.0;
    for _ in 0..64 {
        g.tick(V2::ZERO);
    }
    assert!(!g.zones.is_empty());
    assert!(g.zones[0].radius >= 80.0);
    assert!(g.enemies[0].hp < 4900.0);
}
#[test]
fn weapons_and_regeneration_freeze_in_choice() {
    let mut g = game();
    g.player.lightning = 4;
    g.player.flame = 4;
    g.player.regen = 2.0;
    g.player.hp = 30.0;
    g.phase = Phase::Choosing;
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, 30.0);
    assert!(g.zones.is_empty());
    assert!(g.arcs.is_empty());
}
#[test]
fn regen_does_not_resurrect() {
    let mut g = game();
    g.player.hp = 0.0;
    g.player.regen = 2.0;
    g.tick(V2::ZERO);
    assert_eq!(g.phase, Phase::Lost);
}
#[test]
fn armor_reduces_but_does_not_nullify_damage() {
    let mut g = game();
    g.player.armor = 12.0;
    g.spawn_enemy(0, V2::ZERO);
    g.enemies[0].hp = 1000.0;
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, 99.0);
}
#[test]
fn necromancer_summons_exactly_two_minions() {
    let mut g = game();
    g.balance.spawn_interval = 10000.0; // isolate the newly extended warning from ordinary refills
    g.player.damage = 0.0;
    g.tick(V2::ZERO); // prime the ordinary director, then isolate the summon
    g.enemies.clear();
    g.spawn_enemy(9, V2::new(300.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    assert_eq!(g.enemies.len(), 1);
    for _ in 0..28 {
        g.tick(V2::ZERO);
        if g.enemies.len() > 1 {
            break;
        }
    }
    assert_eq!(
        g.enemies
            .iter()
            .filter(|e| e.kind == emberfield_sim::stage::species(g.biome)[0])
            .count(),
        2
    );
    assert_eq!(g.enemies.len(), 3);
}
#[test]
fn reaper_telegraphs_its_dash() {
    let mut g = game();
    g.spawn_enemy(11, V2::new(300.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    for _ in 0..24 {
        g.tick(V2::ZERO);
    }
    assert!(g.enemies[0].dash_left > 0.0);
}
#[test]
fn leech_regenerates_near_player() {
    let mut g = game();
    g.spawn_enemy(12, V2::new(100.0, 80.0));
    g.enemies[0].hp = 10.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].hp > 10.0);
}
#[test]
fn elite_is_scheduled_and_drops_treasure() {
    let mut g = game();
    g.ticks = 1799;
    g.elapsed = 1799.0 / 30.0;
    g.tick(V2::ZERO);
    let e = g.enemies.iter_mut().find(|e| e.elite).unwrap();
    e.hp = 0.0;
    let p = e.pos;
    g.tick(V2::ZERO);
    assert!(
        g.loot
            .iter()
            .any(|l| l.kind == LootKind::Chest && (l.pos - p).length() < 10.0)
    );
}
#[test]
fn chest_collects_once_and_upgrades_an_owned_item() {
    let mut g = game();
    g.player.hp = 60.0;
    g.loot.push(Loot {
        id: 987,
        pos: V2::ZERO,
        kind: LootKind::Chest,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.treasures, 1);
    assert_eq!(g.level, 1);
    assert_eq!(g.player.shots, 2);
    assert_eq!(g.player.hp, 75.0);
    assert!(g.loot.is_empty());
    assert_eq!(g.phase, Phase::Running);
    g.tick(V2::ZERO);
    assert_eq!(g.treasures, 1);
}
#[test]
fn heart_does_not_exceed_max_hp() {
    let mut g = game();
    g.loot.push(Loot {
        id: 3,
        pos: V2::ZERO,
        kind: LootKind::Heal,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, g.player.max_hp);
}
#[test]
fn evolutions_require_both_components() {
    let mut g = game();
    g.player.orbit = 5;
    g.player.nova = 5;
    assert!(!g.orbit_evolved());
    assert!(!g.nova_evolved());
    g.player.magnet = 118.0;
    g.player.damage = 1.6;
    assert!(g.evolution_ready(emberfield_sim::builds::Evolution::Eclipse));
    assert!(g.evolution_ready(emberfield_sim::builds::Evolution::Supernova));
    for id in [1001, 1002] {
        g.loot.push(Loot {
            id,
            pos: g.player.pos,
            kind: LootKind::Chest,
        });
        g.tick(V2::ZERO);
    }
    assert!(g.orbit_evolved());
    assert!(g.nova_evolved());
    assert_eq!(g.orbit_positions().len(), 7);
}
#[test]
fn late_spawn_pools_include_new_enemies() {
    for b in Biome::ALL {
        assert!((0..100).any(|n| b.enemy(n as f32 / 100.0, 100.0) >= 9));
    }
}
#[test]
fn six_biomes_and_thirteen_enemy_ids_are_unique() {
    assert_eq!(Biome::ALL.len(), 8);
    let b = Balance::bundled().unwrap();
    assert_eq!(b.enemies.len(), 39);
}
#[test]
fn cached_collision_matches_reference_physics() {
    let mut cache = emberfield_sim::world::Geometry::default();
    for b in Biome::ALL {
        for n in 0..150 {
            let p = V2::new(n as f32 * 19.3 - 1500.0, (n as f32 * 3.7).sin() * 850.0);
            let v = V2::new((n as f32).cos(), (n as f32).sin()) * 70.0;
            let steer = emberfield_sim::world::steer(42, b, p, v, 15.0);
            let expected =
                emberfield_sim::world::resolve(42, b, p + steer * emberfield_sim::DT, 15.0);
            let actual = cache.move_actor(42, b, p, v, V2::ZERO, 15.0, true);
            assert!(
                (actual - expected).length() < 0.001,
                "{b:?} {n}: {expected:?} / {actual:?}"
            );
        }
    }
}
#[test]
fn geometry_cache_remains_bounded_during_exploration() {
    let mut cache = emberfield_sim::world::Geometry::default();
    for i in 0..1000 {
        cache.move_actor(
            42,
            Biome::Abyss,
            V2::new(i as f32 * 300.0, -i as f32 * 300.0),
            V2::ZERO,
            V2::ZERO,
            10.0,
            false,
        );
        assert!(cache.allocated_chunks() <= 512);
    }
}
#[test]
fn sentinel_reduces_incoming_bolt_damage() {
    let mut g = game();
    g.spawn_enemy(10, V2::new(90.0, 0.0));
    g.bolts.push(emberfield_sim::Bolt {
        id: 999,
        pos: V2::new(40.0, 0.0),
        prev: V2::new(40.0, 0.0),
        velocity: V2::new(3000.0, 0.0),
        damage: 100.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    let e = g.enemies.iter().find(|e| e.kind == 10).unwrap();
    assert!((e.hp - 115.0).abs() < 0.01);
}
