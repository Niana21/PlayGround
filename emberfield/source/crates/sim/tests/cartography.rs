use emberfield_sim::{
    Balance, Game, Phase, V2,
    arsenal::{Loot, LootKind},
    cartography::{COLS, Marker, ROWS, Survey},
    stage::{self, CELL, Region},
    world::{self, Biome},
};
use std::collections::{HashSet, VecDeque};
fn game(b: Biome) -> Game {
    Game::in_biome(42, Balance::bundled().unwrap(), b)
}
#[test]
fn authored_layouts_have_valid_dimensions_symbols_and_fixed_sites() {
    let maps: Vec<Vec<String>> =
        serde_json::from_str(include_str!("../../../assets/data/stage-layouts.json")).unwrap();
    assert_eq!(maps.len(), 8);
    for m in maps {
        assert_eq!(m.len(), 12);
        for row in &m {
            assert_eq!(row.len(), 12);
            assert!(row.bytes().all(|c| b".#~!S=".contains(&c)));
        }
        assert_eq!(m[6].as_bytes()[6], b'S');
    }
}
#[test]
fn all_passable_interior_cells_are_connected_across_district_seams() {
    for b in Biome::ALL {
        for seed in [0, 1, 2, 7, 42, 999, u64::MAX] {
            let mut seen = HashSet::from([(0, 0)]);
            let mut q = VecDeque::from([(0, 0)]);
            while let Some((x, y)) = q.pop_front() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let p = (x + dx, y + dy);
                    if (-25..=25).contains(&p.0)
                        && (-25..=25).contains(&p.1)
                        && stage::region(seed, b, p.0, p.1) != Region::Wall
                        && seen.insert(p)
                    {
                        q.push_back(p);
                    }
                }
            }
            for y in -13..=13 {
                for x in -13..=13 {
                    if stage::region(seed, b, x, y) != Region::Wall {
                        assert!(seen.contains(&(x, y)), "{b:?} {seed} {x} {y}");
                    }
                }
            }
        }
    }
}
#[test]
fn reflection_changes_organic_geometry_but_not_sites_or_roads() {
    for b in [
        Biome::Forest,
        Biome::Desert,
        Biome::Frost,
        Biome::Mire,
        Biome::Volcano,
    ] {
        let samples = |seed| {
            (-12..=12)
                .flat_map(move |y| (-12..=12).map(move |x| stage::region(seed, b, x, y)))
                .collect::<Vec<_>>()
        };
        assert!((1..12).any(|seed| samples(seed) != samples(0)), "{b:?}");
        for seed in 0..16 {
            for k in -2..=2 {
                assert_eq!(stage::region(seed, b, 3 + k * 12, 3), Region::Shrine);
                assert_eq!(stage::region(seed, b, -3, 3 + k * 12), Region::Floor);
            }
        }
    }
}
#[test]
fn crypt_keeps_its_horizontal_main_gallery() {
    for seed in 0..8 {
        for x in -36..=36 {
            for y in -1..=1 {
                assert_ne!(stage::region(seed, Biome::Crypt, x, y), Region::Wall);
            }
        }
    }
}
#[test]
fn storm_keeps_its_vertical_main_nave() {
    for seed in 0..8 {
        for y in -36..=36 {
            for x in -1..=1 {
                assert_ne!(stage::region(seed, Biome::Storm, x, y), Region::Wall);
            }
        }
    }
}
#[test]
fn connected_wall_bits_are_symmetric() {
    for b in Biome::ALL {
        for y in -14..14 {
            for x in -14..14 {
                if stage::region(42, b, x, y) != Region::Wall {
                    continue;
                }
                let m = stage::connections(42, b, x, y);
                for (dx, dy, bit, opposite) in [(1, 0, 2, 1), (0, 1, 8, 4)] {
                    let joins = stage::region(42, b, x + dx, y + dy) == Region::Wall;
                    assert_eq!(m & bit != 0, joins);
                    if joins {
                        assert_ne!(stage::connections(42, b, x + dx, y + dy) & opposite, 0);
                    }
                }
            }
        }
    }
}
#[test]
fn water_joins_bridges_but_not_solid_banks() {
    let mut bridges = 0;
    let mut banks = 0;
    for b in Biome::ALL {
        for y in -12..12 {
            for x in -12..12 {
                if stage::region(42, b, x, y) != Region::Water {
                    continue;
                }
                let m = stage::connections(42, b, x, y);
                for (dx, dy, bit) in [(-1, 0, 1), (1, 0, 2), (0, -1, 4), (0, 1, 8)] {
                    let r = stage::region(42, b, x + dx, y + dy);
                    assert_eq!(m & bit != 0, matches!(r, Region::Water | Region::Bridge));
                    bridges += usize::from(r == Region::Bridge);
                    banks += usize::from(r == Region::Floor);
                }
            }
        }
    }
    assert!(bridges > 0 && banks > 0);
}
#[test]
fn no_props_clutter_primary_trails_or_constructed_floors() {
    let mut total = 0;
    for b in Biome::ALL {
        for y in -6..6 {
            for x in -6..6 {
                for p in world::chunk_props(42, b, x, y) {
                    total += 1;
                    assert!(!matches!(
                        stage::surface(
                            42,
                            b,
                            (p.pos.x / CELL).floor() as i32,
                            (p.pos.y / CELL).floor() as i32
                        ),
                        1 | 2
                    ));
                    assert_eq!(stage::resolve(42, b, p.pos, 48.0), p.pos);
                }
            }
        }
    }
    assert!(total > 500);
}
#[test]
fn removing_wall_interiors_still_resolves_all_actor_sizes() {
    for b in Biome::ALL {
        for y in -12..12 {
            for x in -12..12 {
                if stage::region(42, b, x, y) != Region::Wall {
                    continue;
                }
                let p = V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                for radius in [3.0, 10.0, 30.0] {
                    let out = stage::resolve(42, b, p, radius);
                    assert!(out.finite());
                    assert_ne!(stage::at(42, b, out), Region::Wall);
                    assert_eq!(stage::resolve(42, b, out, radius), out);
                }
            }
        }
    }
}
#[test]
fn surface_is_only_decoration_and_does_not_hide_slowdowns() {
    for b in Biome::ALL {
        for y in -12..12 {
            for x in -12..12 {
                assert!(stage::surface(42, b, x, y) < 4);
                let p = V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                assert_eq!(
                    stage::travel(42, b, p),
                    if stage::at(42, b, p) == Region::Water {
                        0.68
                    } else {
                        1.0
                    }
                );
            }
        }
    }
}
#[test]
fn landmarks_are_floor_level_and_periodic_without_hidden_collision() {
    for b in Biome::ALL {
        assert!(stage::landmark(42, b, 0, 0));
        for y in -15..15 {
            for x in -15..15 {
                if stage::landmark(42, b, x, y) {
                    assert_eq!(stage::region(42, b, x, y), Region::Floor);
                    assert_eq!(x.rem_euclid(12), 0);
                    assert_eq!(y.rem_euclid(12), 0);
                }
            }
        }
    }
}
#[test]
fn survey_is_bounded_centered_and_north_up() {
    for b in Biome::ALL {
        let mut g = game(b);
        for pos in [V2::ZERO, V2::new(-5000.0, -3000.0), V2::new(9999.0, 8888.0)] {
            g.player.pos = pos;
            let s = Survey::around(&g);
            assert_eq!(s.cells.len(), COLS * ROWS);
            let center = ROWS / 2 * COLS + COLS / 2;
            assert_eq!(s.cells[center].marker, Marker::Player);
            assert_eq!(s.cells[center].x, (pos.x / CELL).floor() as i32);
            assert_eq!(s.cells[center].y, (pos.y / CELL).floor() as i32);
            assert_eq!(s.cells[0].y - s.cells[COLS * ROWS - 1].y, (ROWS - 1) as i32);
            assert!(s.world_center(COLS * ROWS).is_none());
        }
    }
}
#[test]
fn every_survey_cell_matches_real_collision_and_surface() {
    for b in Biome::ALL {
        let g = game(b);
        let s = Survey::around(&g);
        for c in s.cells {
            assert_eq!(c.region, stage::region(g.seed, b, c.x, c.y));
            assert_eq!(c.surface, stage::surface(g.seed, b, c.x, c.y));
        }
    }
}
#[test]
fn routes_end_on_the_real_guide_target_and_never_cross_walls() {
    for b in Biome::ALL {
        let g = game(b);
        let s = Survey::around(&g);
        assert!(!s.route.is_empty(), "{b:?}");
        assert_eq!(s.route.last().copied(), s.target);
        assert_eq!(
            s.world_center(*s.route.last().unwrap()),
            g.guide_target().map(|t| t.pos)
        );
        for pair in s.route.windows(2) {
            let a = &s.cells[pair[0]];
            let b = &s.cells[pair[1]];
            assert_eq!((a.x - b.x).abs() + (a.y - b.y).abs(), 1);
            assert_ne!(b.region, Region::Wall);
        }
    }
}
#[test]
fn map_tracks_consumed_altars_and_vessels_without_regranting_rewards() {
    let mut g = game(Biome::Forest);
    g.shrines.push((3, 3));
    g.supplies.push((-3, 3));
    let s = Survey::around(&g);
    assert_eq!(
        s.cells
            .iter()
            .find(|c| c.x == 3 && c.y == 3)
            .unwrap()
            .marker,
        Marker::None
    );
    assert_eq!(
        s.cells
            .iter()
            .find(|c| c.x == -3 && c.y == 3)
            .unwrap()
            .marker,
        Marker::None
    );
    assert_eq!(g.treasures, 0);
}
#[test]
fn map_respects_hard_collection_limits() {
    let mut g = game(Biome::Mire);
    g.shrines = (0..16).map(|x| (x, 100)).collect();
    g.supplies = (0..64).map(|x| (x, 100)).collect();
    assert!(
        Survey::around(&g)
            .cells
            .iter()
            .all(|c| !matches!(c.marker, Marker::Altar | Marker::Supply))
    );
}
#[test]
fn chest_marker_and_route_use_actual_loot_not_a_procedural_fake() {
    let mut g = game(Biome::Crypt);
    let p = V2::new(320.0, 64.0);
    g.loot.push(Loot {
        id: 500,
        pos: p,
        kind: LootKind::Chest,
    });
    let s = Survey::around(&g);
    assert_eq!(
        s.cells.iter().filter(|c| c.marker == Marker::Chest).count(),
        1
    );
    let target = &s.cells[s.target.unwrap()];
    assert_eq!((target.x, target.y), (2, 0));
    g.loot.clear();
    assert!(
        !Survey::around(&g)
            .cells
            .iter()
            .any(|c| c.marker == Marker::Chest)
    );
}
#[test]
fn offsurvey_chest_has_no_fake_local_route() {
    let mut g = game(Biome::Forest);
    g.loot.push(Loot {
        id: 500,
        pos: V2::new(10000.0, 0.0),
        kind: LootKind::Chest,
    });
    let s = Survey::around(&g);
    assert!(s.route.is_empty());
    assert!(s.target.is_none());
}
#[test]
fn building_a_survey_never_advances_time_or_consumes_a_choice() {
    let mut g = game(Biome::Forest);
    g.xp = 11;
    g.tick(V2::ZERO);
    assert_eq!(g.phase, Phase::Choosing);
    let before = (
        g.elapsed,
        g.ticks,
        g.choices.clone(),
        g.player.pos,
        g.xp,
        g.loot.len(),
    );
    for _ in 0..5 {
        let _ = Survey::around(&g);
    }
    assert_eq!(
        before,
        (
            g.elapsed,
            g.ticks,
            g.choices.clone(),
            g.player.pos,
            g.xp,
            g.loot.len()
        )
    );
    assert_eq!(g.phase, Phase::Choosing);
}
#[test]
fn routing_is_deterministic() {
    for b in Biome::ALL {
        let g = game(b);
        let a = Survey::around(&g);
        let b = Survey::around(&g);
        assert_eq!(a.route, b.route);
        assert_eq!(a.target, b.target);
    }
}
#[test]
fn python_visual_masks_and_surfaces_match_rust_in_all_quadrants() {
    let cases: Vec<[i32; 6]> = serde_json::from_str(include_str!(
        "../../../assets/data/stage-visual-fixtures.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 7200);
    for [b, seed, x, y, mask, surface] in cases {
        let b = Biome::ALL[b as usize];
        assert_eq!(
            stage::connections(seed as u64, b, x, y),
            mask as usize,
            "{b:?} {seed} {x} {y}"
        );
        assert_eq!(
            stage::surface(seed as u64, b, x, y),
            surface as usize,
            "{b:?} {seed} {x} {y}"
        );
    }
}

#[test]
fn props_reserve_clearance_for_large_bodies_next_to_walls() {
    let mut checked = 0;
    for b in Biome::ALL {
        for seed in [1, 42, 999, 65537] {
            for y in -5..=5 {
                for x in -5..=5 {
                    for p in world::chunk_props(seed, b, x, y) {
                        assert_eq!(
                            stage::resolve(seed, b, p.pos, 60.0),
                            p.pos,
                            "wall-adjacent prop blocks large bodies: {b:?} {seed} {x},{y}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 500);
}
