use emberfield_sim::{
    Balance, Game, Phase, V2, is_boss,
    stage::{self, CELL, Region},
    world::Biome,
};
fn game(b: Biome) -> Game {
    Game::in_biome(42, Balance::bundled().unwrap(), b)
}
fn find(b: Biome, r: Region) -> V2 {
    for y in -8..9 {
        for x in -8..9 {
            if stage::region(42, b, x, y) == r {
                return V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
            }
        }
    }
    panic!("missing {r:?}")
}
#[test]
fn eight_distinct_bosses() {
    let mut ids: Vec<_> = Biome::ALL.map(Biome::boss).into();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8);
    assert!(ids.iter().all(|k| is_boss(*k)));
}
#[test]
fn exclusive_species_from_the_opening_to_the_finale() {
    let mut used = std::collections::HashSet::new();
    for b in Biome::ALL {
        for k in stage::species(b) {
            assert!(used.insert(k));
            assert!(!is_boss(k));
        }
        for time in [0.0, 12.0, 61.0, 125.0, 185.0, 299.0] {
            for n in 0..100 {
                assert!(stage::species(b).contains(&b.enemy(n as f32 / 100.0, time)));
            }
        }
    }
}
#[test]
fn specialist_pressure_increases() {
    for b in Biome::ALL {
        let count = |t| {
            (0..100)
                .filter(|n| b.enemy(*n as f32 / 100.0, t) == stage::species(b)[1])
                .count()
        };
        assert!(count(240.0) > count(0.0));
    }
}
#[test]
fn all_stage_layouts_differ() {
    let maps: Vec<Vec<_>> = Biome::ALL
        .into_iter()
        .map(|b| {
            (-9..10)
                .flat_map(|y| (-9..10).map(move |x| stage::region(42, b, x, y)))
                .collect()
        })
        .collect();
    for a in 0..8 {
        for b in a + 1..8 {
            assert_ne!(maps[a], maps[b]);
        }
    }
}
#[test]
fn python_previews_and_rust_collision_share_the_layout() {
    let cases: Vec<[i32; 5]> =
        serde_json::from_str(include_str!("../../../assets/data/stage-fixtures.json")).unwrap();
    assert!(cases.len() > 2000);
    for [b, s, x, y, r] in cases {
        let a = stage::region(s as u64, Biome::ALL[b as usize], x, y);
        let expected = [
            Region::Floor,
            Region::Wall,
            Region::Water,
            Region::Ember,
            Region::Shrine,
            Region::Bridge,
        ][r as usize];
        assert_eq!(a, expected, "{b} {s} {x} {y}");
    }
}
#[test]
fn origin_is_safe_on_all_maps_and_seeds() {
    for b in Biome::ALL {
        for seed in 0..25 {
            for x in -1..=1 {
                for y in -1..=1 {
                    assert_eq!(stage::region(seed, b, x, y), Region::Floor);
                }
            }
            assert_eq!(stage::resolve(seed, b, V2::ZERO, 30.0), V2::ZERO);
        }
    }
}
#[test]
fn guaranteed_district_roads_remain_open() {
    for b in Biome::ALL {
        for n in -30..30 {
            assert_eq!(stage::region(42, b, -3, n), Region::Floor);
            assert_eq!(stage::region(42, b, n, -3), Region::Floor);
        }
    }
}
#[test]
fn shrines_reachable_by_walkable_cells() {
    for b in Biome::ALL {
        let mut reached = std::collections::HashSet::from([(0, 0)]);
        let mut q = std::collections::VecDeque::from([(0, 0)]);
        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let p = (x + dx, y + dy);
                if p.0 >= -12
                    && p.0 <= 12
                    && p.1 >= -12
                    && p.1 <= 12
                    && stage::region(42, b, p.0, p.1) != Region::Wall
                    && reached.insert(p)
                {
                    q.push_back(p);
                }
            }
        }
        for y in -10..11 {
            for x in -10..11 {
                if stage::region(42, b, x, y) == Region::Shrine {
                    assert!(reached.contains(&(x, y)), "{b:?} {x} {y}");
                }
            }
        }
    }
}
#[test]
fn walls_are_solid_and_match_rendered_cell_bounds() {
    for b in [
        Biome::Forest,
        Biome::Desert,
        Biome::Frost,
        Biome::Crypt,
        Biome::Storm,
    ] {
        let p = find(b, Region::Wall);
        let q = stage::resolve(42, b, p, 10.0);
        assert!(q.finite());
        assert_ne!(stage::at(42, b, q), Region::Wall);
        assert!((q - p).length() >= CELL / 2.0);
    }
}
#[test]
fn water_really_slows_player_movement() {
    let mut g = game(Biome::Abyss);
    g.player.pos = find(g.biome, Region::Water);
    let p = g.player.pos;
    g.tick(V2::new(1.0, 0.0));
    assert!((g.player.pos - p).length() < g.player.speed * emberfield_sim::DT * 0.70);
    assert!(stage::travel(42, g.biome, p) < 1.0);
}
#[test]
fn hazard_has_two_seconds_warning_then_two_active() {
    assert_eq!(stage::hazard_phase(5.9), 0);
    assert_eq!(stage::hazard_phase(6.0), 1);
    assert_eq!(stage::hazard_phase(7.99), 1);
    assert_eq!(stage::hazard_phase(8.0), 2);
    assert_eq!(stage::hazard_phase(10.0), 0);
}
#[test]
fn lava_hurts_only_in_active_phase() {
    for (ticks, hurt) in [(210, false), (270, true)] {
        let mut g = game(Biome::Volcano);
        g.player.pos = find(g.biome, Region::Ember);
        g.ticks = ticks;
        let hp = g.player.hp;
        g.tick(V2::ZERO);
        assert_eq!(g.player.hp < hp, hurt);
    }
}
#[test]
fn hourglass_suppresses_environment_damage() {
    let mut g = game(Biome::Storm);
    g.player.pos = find(g.biome, Region::Ember);
    g.ticks = 270;
    g.time_stop = 4.0;
    let hp = g.player.hp;
    g.tick(V2::ZERO);
    assert_eq!(hp, g.player.hp);
}
#[test]
fn choosing_freezes_environment_clock() {
    let mut g = game(Biome::Volcano);
    g.ticks = 239;
    g.elapsed = g.ticks as f32 * emberfield_sim::DT;
    g.phase = Phase::Choosing;
    let time = g.elapsed;
    g.tick(V2::ZERO);
    assert_eq!(time, g.elapsed);
}
#[test]
fn shrine_awards_one_chest_per_run() {
    let mut g = game(Biome::Crypt);
    g.player.pos = find(g.biome, Region::Shrine);
    g.tick(V2::ZERO);
    assert_eq!(g.treasures, 1);
    assert_eq!(g.shrines.len(), 1);
    while g.phase == Phase::Choosing {
        g.choose(0);
    }
    g.tick(V2::ZERO);
    assert_eq!(g.treasures, 1);
}
#[test]
fn shrine_collection_is_bounded() {
    let mut g = game(Biome::Forest);
    g.shrines = (0..16).map(|x| (x, 99)).collect();
    g.player.pos = find(g.biome, Region::Shrine);
    g.tick(V2::ZERO);
    assert_eq!(g.shrines.len(), 16);
    assert_eq!(g.treasures, 0);
}
#[test]
fn crypt_and_storm_have_different_spawn_axes() {
    for n in 0..4 {
        assert_eq!(stage::offset(Biome::Crypt, n, 0.0).x.abs(), 690.0);
        assert_eq!(stage::offset(Biome::Storm, n, 0.0).y.abs(), 410.0);
    }
}
#[test]
fn five_new_bosses_telegraph_before_different_volleys() {
    let mut counts = Vec::new();
    for kind in 34..39 {
        let mut g = game(Biome::Forest);
        g.player.invuln = 999.0;
        g.spawn_enemy(kind, V2::new(240.0, 0.0));
        g.enemies[0].attack_clock = 0.0;
        g.tick(V2::ZERO);
        assert!(g.enemies[0].windup > 0.0);
        assert!(g.hazards.is_empty());
        for _ in 0..38 {
            g.tick(V2::ZERO);
        }
        counts.push(g.hazards.len());
    }
    assert_eq!(counts, [7, 16, 8, 10, 13]);
}
#[test]
fn new_bosses_respect_projectile_cap() {
    for kind in 34..39 {
        let mut g = game(Biome::Forest);
        g.spawn_enemy(kind, V2::new(240.0, 0.0));
        g.enemies[0].windup = 0.01;
        for id in 0..127 {
            g.hazards.push(emberfield_sim::Hazard {
                id,
                pos: V2::new(500.0, 0.0),
                prev: V2::new(500.0, 0.0),
                velocity: V2::ZERO,
                damage: 1.0,
                ttl: 5.0,
            });
        }
        g.tick(V2::ZERO);
        assert!(g.hazards.len() <= 128);
    }
}
#[test]
fn every_native_boss_drops_a_chest() {
    for b in Biome::ALL {
        let mut g = game(b);
        g.spawn_enemy(b.boss(), V2::new(240.0, 0.0));
        g.enemies[0].hp = 0.0;
        g.tick(V2::ZERO);
        assert!(
            g.loot
                .iter()
                .any(|l| l.kind == emberfield_sim::arsenal::LootKind::Chest)
        );
    }
}
#[test]
fn native_mire_split_does_not_spawn_shared_bats() {
    let mut g = game(Biome::Mire);
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.spawn_enemy(24, V2::new(240.0, 0.0));
    g.enemies[0].hp = 0.0;
    g.tick(V2::ZERO);
    assert_eq!(g.enemies.iter().filter(|e| e.kind == 25).count(), 2);
    assert!(!g.enemies.iter().any(|e| e.kind == 4));
}
#[test]
fn elite_and_minute_pressure_use_native_species() {
    for b in Biome::ALL {
        let mut g = game(b);
        g.ticks = 1799;
        g.player.invuln = 999.0;
        g.tick(V2::ZERO);
        assert!(g.enemies.iter().any(|e| e.elite));
        assert!(
            g.enemies
                .iter()
                .all(|e| stage::species(b).contains(&e.kind))
        );
    }
}
