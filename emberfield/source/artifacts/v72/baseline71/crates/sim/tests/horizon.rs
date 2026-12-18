use emberfield_sim::{
    Balance, DT, Game, Phase, V2,
    stage::{self, CELL, Region},
    supplies::{self, MAX_SUPPLIES},
    world::{self, Biome},
};
fn game() -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    b.run_seconds = 10000.0;
    let mut g = Game::new(42, b);
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g.player.damage = 0.0;
    g
}
fn at_vessel() -> Game {
    let mut g = game();
    g.player.pos = supplies::center(-3, 3) - V2::new(48.0, 0.0);
    g.player.prev = g.player.pos;
    g.player.heading = V2::new(1.0, 0.0);
    g
}
#[test]
fn supply_sites_are_floor_on_all_maps() {
    for b in Biome::ALL {
        for seed in 0..10 {
            for x in -4..5 {
                for y in -4..5 {
                    let (xx, yy) = (x * 12 - 3, y * 12 + 3);
                    assert!(supplies::is_supply(xx, yy));
                    assert_eq!(stage::region(seed, b, xx, yy), Region::Floor);
                }
            }
        }
    }
}
#[test]
fn nearest_site_handles_negative_coordinates() {
    for x in -4..5 {
        for y in -4..5 {
            let p = supplies::center(x * 12 - 3, y * 12 + 3);
            assert_eq!(supplies::nearest_center(p), p);
        }
    }
}
#[test]
fn props_leave_a_clear_supply_approach() {
    for b in Biome::ALL {
        for x in -5..6 {
            for y in -5..6 {
                for p in world::chunk_props(7, b, x, y) {
                    assert!((p.pos - supplies::nearest_center(p.pos)).length() >= 72.0);
                }
            }
        }
    }
}
#[test]
fn walking_does_not_break_supply() {
    let mut g = at_vessel();
    for _ in 0..8 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert!(g.supplies.is_empty());
}
#[test]
fn dash_breaks_supply_once() {
    let mut g = at_vessel();
    assert!(g.dash());
    for _ in 0..4 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert_eq!(g.supplies, vec![(-3, 3)]);
    assert!(g.supply_pulse > 0.0);
    assert!(g.loot.len() <= 1);
    let n = g.supplies.len();
    for _ in 0..10 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.supplies.len(), n);
}
#[test]
fn dash_miss_does_not_break_supply() {
    let mut g = at_vessel();
    g.player.pos.y += 100.0;
    g.dash();
    for _ in 0..4 {
        g.tick(V2::new(1.0, 0.0));
    }
    assert!(g.supplies.is_empty());
}
#[test]
fn supply_reward_is_deterministic() {
    for x in -100..100 {
        assert_eq!(supplies::reward(42, x, 3), supplies::reward(42, x, 3));
    }
}
#[test]
fn supplies_do_not_consume_shrine_rewards() {
    let mut g = at_vessel();
    g.dash();
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.supplies.len(), 1);
    assert!(g.shrines.is_empty());
}
#[test]
fn supply_limit_is_hard() {
    let mut g = at_vessel();
    g.supplies = (0..MAX_SUPPLIES).map(|x| (x as i32 * 12 + 9, 3)).collect();
    g.dash();
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.supplies.len(), MAX_SUPPLIES);
    assert!(!g.supplies.contains(&(-3, 3)));
}
#[test]
fn full_loot_pool_does_not_destroy_reward() {
    use emberfield_sim::arsenal::{Loot, LootKind};
    let mut g = at_vessel();
    for n in 0..32 {
        g.loot.push(Loot {
            id: n,
            pos: V2::new(3000.0, 3000.0),
            kind: LootKind::Heal,
        });
    }
    g.dash();
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    assert!(g.supplies.is_empty());
    assert_eq!(g.loot.len(), 32);
}
#[test]
fn supply_pause_freezes_pulse() {
    let mut g = at_vessel();
    g.dash();
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    let p = g.supply_pulse;
    g.phase = Phase::Choosing;
    g.tick(V2::ZERO);
    assert_eq!(g.supply_pulse, p);
}
#[test]
fn a_new_run_resets_supplies() {
    let mut g = at_vessel();
    g.dash();
    for _ in 0..4 {
        g.tick(V2::ZERO);
    }
    assert!(!g.supplies.is_empty());
    assert!(game().supplies.is_empty());
}
#[test]
fn view_bounds_reject_nan() {
    let mut g = game();
    let old = g.view_half;
    g.set_view_half(V2::new(f32::NAN, 2.0));
    assert_eq!(g.view_half, old);
    g.set_view_half(V2::new(-1.0, 9000.0));
    assert_eq!(g.view_half, V2::new(320.0, 1440.0));
}
#[test]
fn offset_uses_wide_and_tall_screen_edges() {
    for b in Biome::ALL {
        for half in [V2::new(1066.0, 360.0), V2::new(640.0, 480.0)] {
            for side in 0..4 {
                let p = stage::offset_for_view(b, side, 0.2, half);
                assert!(p.x.abs() > half.x || p.y.abs() > half.y);
                if b == Biome::Crypt {
                    assert!(p.x.abs() > half.x);
                }
                if b == Biome::Storm {
                    assert!(p.y.abs() > half.y);
                }
            }
        }
    }
}
#[test]
fn natural_spawns_start_outside_real_screen() {
    for b in Biome::ALL {
        for seed in 0..8 {
            for half in [
                V2::new(1066.0, 360.0),
                V2::new(640.0, 480.0),
                V2::new(640.0, 360.0),
            ] {
                let mut g = Game::in_biome(seed, Balance::bundled().unwrap(), b);
                g.set_view_half(half);
                g.tick(V2::ZERO);
                assert!(!g.enemies.is_empty());
                for e in &g.enemies {
                    let p = e.prev - g.player.pos;
                    assert!(
                        p.x.abs() > half.x || p.y.abs() > half.y,
                        "{b:?} {seed} {half:?} {p:?}"
                    );
                }
            }
        }
    }
}
#[test]
fn all_map_road_vessels_can_be_dashed() {
    for b in Biome::ALL {
        let mut g = at_vessel();
        g.biome = b;
        g.dash();
        for _ in 0..4 {
            g.tick(V2::ZERO);
        }
        assert_eq!(g.supplies.len(), 1, "{b:?}");
    }
}
#[test]
fn sleeping_piece_wakes_when_player_returns() {
    use emberfield_sim::remains::Remain;
    let mut g = game();
    g.player.pos = V2::new(-80.0, 0.0);
    g.remains.push(Remain {
        id: 999,
        pos: V2::ZERO,
        prev: V2::ZERO,
        velocity: V2::ZERO,
        age: 2.0,
        variant: 0,
        turn: 0,
        settled: false,
    });
    g.tick(V2::ZERO);
    assert!(g.remains[0].settled);
    let p = g.remains[0].pos;
    g.player.pos = V2::new(-15.0, 0.0);
    g.tick(V2::new(1.0, 0.0));
    assert!(g.remains[0].pos.x > p.x);
}
#[test]
fn supply_mechanic_does_not_advance_time_while_choosing() {
    let mut g = at_vessel();
    g.dash();
    g.phase = Phase::Choosing;
    g.tick(V2::new(1.0, 0.0));
    assert_eq!(g.elapsed, DT);
    assert!(g.supplies.is_empty());
    assert_eq!(g.player.pos, supplies::center(-3, 3) - V2::new(48.0, 0.0));
}
#[test]
fn districts_keep_their_scale() {
    assert_eq!(
        supplies::center(9, 3) - supplies::center(-3, 3),
        V2::new(CELL * 12.0, 0.0)
    );
}
