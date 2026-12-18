use emberfield_sim::{
    Balance, DT, Game, Phase, V2, i18n,
    save::{Language, Profile, Quality},
    world::{self, Biome},
};
use std::collections::BTreeSet;
fn game() -> Game {
    Game::new(42, Balance::bundled().unwrap())
}
#[test]
fn thirteen_enemy_definitions() {
    assert_eq!(Balance::bundled().unwrap().enemies.len(), 39);
}
#[test]
fn legacy_profile_migrates() {
    let p = Profile::decode(
        r#"{"version":1,"best_seconds":123,"total_kills":45,"runs":3,"low_fx":true}"#,
    )
    .unwrap();
    assert_eq!(p.version, 4);
    assert_eq!(p.best_seconds, 123);
    assert_eq!(p.language, Language::Ru);
    assert_eq!(p.quality, Quality::Low);
    assert_eq!(p.fps_limit, 60);
}
#[test]
fn v2_settings_roundtrip() {
    let p = Profile {
        language: Language::En,
        quality: Quality::High,
        fps_limit: 30,
        show_damage: false,
        screen_shake: false,
        show_joystick: false,
        large_controls: true,
        biome: Biome::Mire,
        ..Profile::default()
    };
    assert_eq!(
        Profile::decode(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
}
#[test]
fn invalid_frame_cap_rejected() {
    let p = Profile {
        fps_limit: 0,
        ..Profile::default()
    };
    assert!(Profile::decode(&serde_json::to_string(&p).unwrap()).is_err());
}
#[test]
fn settings_reset_keeps_progress_and_language() {
    let mut p = Profile {
        best_seconds: 200,
        total_kills: 123,
        runs: 7,
        language: Language::En,
        fps_limit: 30,
        biome: Biome::Frost,
        ..Profile::default()
    };
    p.reset_settings();
    assert_eq!(p.best_seconds, 200);
    assert_eq!(p.runs, 7);
    assert_eq!(p.total_kills, 123);
    assert_eq!(p.language, Language::En);
    assert_eq!(p.biome, Biome::Frost);
    assert_eq!(p.fps_limit, 60);
}
#[test]
fn locales_have_identical_keys() {
    let ru = i18n::catalog(Language::Ru);
    let en = i18n::catalog(Language::En);
    let edition = env!("CARGO_PKG_VERSION").rsplit_once('.').unwrap().0;
    assert!(ru["edition"].ends_with(edition));
    assert!(en["edition"].ends_with(edition));
    assert_eq!(ru.keys().collect::<Vec<_>>(), en.keys().collect::<Vec<_>>());
    assert!(ru.len() >= 100);
    assert!(ru.values().all(|s| !s.is_empty()));
    assert!(en.values().all(|s| !s.is_empty()));
}
fn placeholders(s: &str) -> BTreeSet<&str> {
    s.split('{')
        .skip(1)
        .filter_map(|s| s.split_once('}').map(|(k, _)| k))
        .collect()
}
#[test]
fn locales_have_identical_placeholders() {
    for (key, value) in i18n::catalog(Language::Ru) {
        assert_eq!(
            placeholders(value),
            placeholders(i18n::tr(Language::En, key)),
            "{key}"
        );
    }
}
#[test]
fn formatting_replaces_placeholders() {
    let s = i18n::format(Language::Ru, "level.subtitle", &[("level", "7".into())]);
    assert!(s.contains('7'));
    assert!(!s.contains('{'));
}
#[test]
fn all_enemy_and_biome_translations_exist() {
    for lang in [Language::Ru, Language::En] {
        for e in Balance::bundled().unwrap().enemies {
            for suffix in ["name", "desc"] {
                assert_ne!(
                    i18n::tr(lang, &format!("enemy.{}.{suffix}", e.id)),
                    "[missing translation]"
                );
            }
        }
        for b in Biome::ALL {
            for suffix in ["name", "desc", "detail"] {
                assert_ne!(
                    i18n::tr(lang, &format!("biome.{}.{suffix}", b.key())),
                    "[missing translation]"
                );
            }
        }
    }
}
#[test]
fn geometry_is_repeatable_and_biomes_differ() {
    let a = world::props_in(
        42,
        Biome::Forest,
        V2::new(-500.0, -500.0),
        V2::new(500.0, 500.0),
    );
    assert_eq!(
        a,
        world::props_in(
            42,
            Biome::Forest,
            V2::new(-500.0, -500.0),
            V2::new(500.0, 500.0)
        )
    );
    assert_ne!(
        a,
        world::props_in(
            42,
            Biome::Desert,
            V2::new(-500.0, -500.0),
            V2::new(500.0, 500.0)
        )
    );
}
#[test]
fn spawn_origin_clear() {
    for b in Biome::ALL {
        let p = world::resolve(42, b, V2::ZERO, 10.0);
        assert_eq!(p, V2::ZERO);
    }
}
#[test]
fn obstacle_projection_resolves_center() {
    for b in Biome::ALL {
        let p = world::props_in(42, b, V2::new(-512.0, -512.0), V2::new(512.0, 512.0))
            .into_iter()
            .next()
            .unwrap();
        let result = world::resolve(42, b, p.pos, 10.0);
        assert!(result.finite());
        assert!((result - p.pos).length() + 0.01 >= p.radius + 10.0);
    }
}
#[test]
fn steering_goes_around_obstacle() {
    let p = world::props_in(
        42,
        Biome::Forest,
        V2::new(-1024.0, -256.0),
        V2::new(1024.0, 100.0),
    )
    .into_iter()
    .find(|p| {
        [-120.0, 0.0, 120.0].into_iter().all(|dx| {
            [-80.0, 0.0, 80.0].into_iter().all(|dy| {
                let point = p.pos + V2::new(dx, dy);
                emberfield_sim::stage::at(42, Biome::Forest, point)
                    == emberfield_sim::stage::Region::Floor
            })
        })
    })
    .unwrap();
    let start = p.pos - V2::new(80.0, 0.0);
    let target = p.pos + V2::new(110.0, 0.0);
    let mut pos = start;
    for _ in 0..300 {
        let v = world::steer(
            42,
            Biome::Forest,
            pos,
            (target - pos).normalized() * 50.0,
            10.0,
        );
        pos = world::resolve(42, Biome::Forest, pos + v * DT, 10.0);
    }
    assert!(
        (target - pos).length() < 40.0,
        "pos={pos:?},target={target:?}"
    );
}
#[test]
fn biome_spawn_pools_are_valid_and_different() {
    let pools: Vec<_> = Biome::ALL
        .into_iter()
        .map(|b| {
            (0..100)
                .map(|n| b.enemy(n as f32 / 100.0, 60.0))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(pools.iter().flatten().all(|n| *n < 39 && *n != 3));
    assert_ne!(pools[0], pools[1]);
}
#[test]
fn spitter_creates_projectile() {
    let mut g = game();
    g.spawn_enemy(5, V2::new(220.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.enemies[0].hp = 10000.0;
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty() && g.enemies[0].windup > 0.0);
    for _ in 0..18 {
        g.tick(V2::ZERO);
        if !g.hazards.is_empty() {
            break;
        }
    }
    assert!(!g.hazards.is_empty());
    assert!(g.hazards[0].velocity.x < 0.0);
}
#[test]
fn charger_telegraphs_then_dashes() {
    let mut g = game();
    g.spawn_enemy(6, V2::new(240.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.enemies[0].hp = 10000.0;
    g.tick(V2::ZERO);
    assert!(g.enemies[0].windup > 0.0);
    for _ in 0..24 {
        g.tick(V2::ZERO);
    }
    let e = g.enemies.iter().find(|e| e.kind == 6).unwrap();
    assert!(e.dash_left > 0.0);
}
#[test]
fn splitter_releases_exactly_two_bats() {
    let mut g = game();
    g.spawn_enemy(8, V2::new(300.0, 0.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.enemies.iter().filter(|e| e.kind == 4).count(), 2);
    assert_eq!(g.kills, 1);
}
#[test]
fn boss_fires_radial_volley() {
    let mut g = game();
    g.spawn_enemy(3, V2::new(240.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty());
    assert!(g.enemies[0].windup > 0.0);
    for _ in 0..23 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.hazards.len(), 8);
}
#[test]
fn hostile_projectile_hits_with_sweep() {
    let mut g = game();
    g.hazards.push(emberfield_sim::Hazard {
        id: 9999,
        pos: V2::new(-100.0, 0.0),
        prev: V2::new(-100.0, 0.0),
        velocity: V2::new(6000.0, 0.0),
        damage: 8.0,
        ttl: 1.0,
    });
    g.tick(V2::ZERO);
    assert_eq!(g.player.hp, 92.0);
    assert!(g.hazards.is_empty());
}
#[test]
fn hostile_projectiles_freeze_during_choice() {
    let mut g = game();
    g.spawn_enemy(5, V2::new(220.0, 0.0));
    g.enemies[0].attack_clock = 0.0;
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty());
    for _ in 0..18 {
        g.tick(V2::ZERO);
        if !g.hazards.is_empty() {
            break;
        }
    }
    g.phase = Phase::Choosing;
    let pos = g.hazards[0].pos;
    g.tick(V2::ZERO);
    assert_eq!(g.hazards[0].pos, pos);
}
#[test]
fn damage_numbers_are_bounded() {
    let mut g = game();
    g.player.orbit = 5;
    g.player.nova = 5;
    for n in 0..200 {
        g.spawn_enemy(0, V2::new(60.0 + (n % 8) as f32, ((n / 8) % 8) as f32));
    }
    for _ in 0..40 {
        g.player.hp = 10000.0;
        if g.phase == Phase::Choosing {
            g.choose(0);
        }
        g.tick(V2::ZERO);
        assert!(g.numbers.len() <= 96);
        assert!(g.hazards.len() <= 128);
    }
}
#[test]
fn each_biome_can_run_without_nonfinite_state() {
    for b in Biome::ALL {
        let mut g = Game::in_biome(42, Balance::bundled().unwrap(), b);
        for i in 0..1000 {
            g.player.hp = 10000.0;
            while g.phase == Phase::Choosing {
                g.choose(0);
            }
            let a = i as f32 * 0.02;
            g.tick(V2::new(a.cos(), a.sin()));
            assert!(g.player.pos.finite());
            assert!(g.enemies.iter().all(|e| e.pos.finite()));
        }
    }
}
