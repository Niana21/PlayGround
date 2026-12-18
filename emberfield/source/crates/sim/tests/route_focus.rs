use emberfield_sim::{
    Balance, Game, V2,
    arsenal::{Loot, LootKind},
};
#[test]
fn full_loot_pool_does_not_guide_to_an_unbreakable_supply() {
    let mut g = Game::new(42, Balance::bundled().unwrap());
    g.player.hp = 10.0;
    g.shrines = (0..16).map(|n| (n, n)).collect();
    for id in 0..32 {
        g.loot.push(Loot {
            id,
            pos: V2::new(9000.0, 9000.0),
            kind: LootKind::Magnet,
        });
    }
    assert!(
        g.guide_target().is_none(),
        "guide recommends a supply that the full loot pool prevents breaking"
    );
}

#[test]
fn supply_guidance_agrees_with_real_reward_and_caps_across_seeds_and_negative_cells() {
    use emberfield_sim::{builds::GuideKind, stage, supplies};
    for seed in 0..96 {
        let mut g = Game::new(seed, Balance::bundled().unwrap());
        g.shrines = (0..16).map(|n| (n, n)).collect();
        g.player.hp = 10.0;
        g.player.pos = V2::new((seed as f32 - 48.0) * 399.0, (32.0 - seed as f32) * 517.0);
        let t = g
            .guide_target()
            .expect("at least one healing vessel in bounded search");
        assert_eq!(t.kind, GuideKind::Supply);
        let x = (t.pos.x / stage::CELL).floor() as i32;
        let y = (t.pos.y / stage::CELL).floor() as i32;
        assert!(supplies::is_supply(x, y));
        assert_eq!(supplies::reward(seed, x, y), LootKind::Heal);
        g.supplies.push((x, y));
        let next = g.guide_target().unwrap();
        assert_ne!((next.pos - t.pos).length_sq(), 0.0);
        g.supplies = (0..64).map(|n| (n, n)).collect();
        assert!(g.guide_target().is_none());
    }
}

#[test]
fn dropped_healing_takes_priority_only_below_half_health_and_nearest_wins() {
    use emberfield_sim::builds::GuideKind;
    let mut g = Game::new(42, Balance::bundled().unwrap());
    let p = g.player.pos;
    g.loot = vec![
        Loot {
            id: 1,
            pos: p + V2::new(400.0, 0.0),
            kind: LootKind::Heal,
        },
        Loot {
            id: 2,
            pos: p + V2::new(200.0, 0.0),
            kind: LootKind::Heal,
        },
        Loot {
            id: 3,
            pos: p + V2::new(100.0, 0.0),
            kind: LootKind::Chest,
        },
    ];
    g.player.hp = g.player.max_hp * 0.5;
    assert_eq!(g.guide_target().unwrap().kind, GuideKind::Chest);
    g.player.hp -= 0.1;
    let t = g.guide_target().unwrap();
    assert_eq!(t.kind, GuideKind::Heal);
    assert_eq!((t.pos - p).length_sq(), 40000.0);
    // Ground drops remain collectable even with a capped loot pool.
    while g.loot.len() < 32 {
        g.loot.push(Loot {
            id: 90 + g.loot.len() as u64,
            pos: p,
            kind: LootKind::Magnet,
        });
    }
    assert_eq!(g.guide_target().unwrap().kind, GuideKind::Heal);
}

#[test]
fn survey_marks_heal_and_routes_to_the_same_cell() {
    use emberfield_sim::{
        cartography::{Marker, Survey},
        stage,
    };
    let mut g = Game::new(42, Balance::bundled().unwrap());
    g.player.hp = 1.0;
    let cx = (g.player.pos.x / stage::CELL).floor() as i32;
    let cy = (g.player.pos.y / stage::CELL).floor() as i32;
    g.loot.push(Loot {
        id: 1,
        pos: emberfield_sim::supplies::center(cx + 1, cy),
        kind: LootKind::Heal,
    });
    let map = Survey::around(&g);
    assert_eq!(map.cells[map.target.unwrap()].marker, Marker::Heal);
    assert_eq!(map.route.last().copied(), map.target);
}
#[test]
fn indexed_survey_markers_match_naive_overlay_including_ties_and_offscreen_drops() {
    use emberfield_sim::{
        cartography::{Marker, Survey},
        stage::{self, Region},
        supplies,
    };
    for seed in 0..64 {
        let mut g = Game::new(seed, Balance::bundled().unwrap());
        g.player.pos = V2::new(seed as f32 * 197.0 - 6304.0, seed as f32 * -239.0 + 7648.0);
        let cx = (g.player.pos.x / stage::CELL).floor() as i32;
        let cy = (g.player.pos.y / stage::CELL).floor() as i32;
        for id in 0..32 {
            let kind = match id % 4 {
                0 => LootKind::Chest,
                1 => LootKind::Heal,
                _ => LootKind::Magnet,
            };
            // Pairs share cells; some fall outside the33x17survey, others on player cell.
            let x = cx + ((id / 2) * 7 % 43) as i32 - 21;
            let y = cy + ((id / 2) * 3 % 21) as i32 - 10;
            g.loot.push(Loot {
                id,
                pos: supplies::center(x, y),
                kind,
            });
        }
        for cell in Survey::around(&g).cells {
            let at = |kind| {
                g.loot.iter().any(|l| {
                    l.kind == kind
                        && (l.pos.x / stage::CELL).floor() as i32 == cell.x
                        && (l.pos.y / stage::CELL).floor() as i32 == cell.y
                })
            };
            let want = if cell.x == cx && cell.y == cy {
                Marker::Player
            } else if at(LootKind::Chest) {
                Marker::Chest
            } else if at(LootKind::Heal) {
                Marker::Heal
            } else if cell.region == Region::Shrine {
                Marker::Altar
            } else if supplies::is_supply(cell.x, cell.y) {
                Marker::Supply
            } else {
                Marker::None
            };
            assert_eq!(cell.marker, want, "seed{seed} cell{},{}", cell.x, cell.y);
        }
    }
}
