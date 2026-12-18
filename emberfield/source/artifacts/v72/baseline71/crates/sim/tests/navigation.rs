use emberfield_sim::{
    Balance, DT, Game, V2,
    navigation::{CELL, CELLS, Field},
    stage::{self, Region},
    world::Biome,
};
#[test]
fn field_rebuilds_only_on_macrocell_seed_or_biome_changes() {
    let mut f = Field::default();
    f.prepare(42, Biome::Forest, V2::new(20.0, 20.0));
    for _ in 0..100 {
        f.prepare(42, Biome::Forest, V2::new(48.0, 40.0));
    }
    assert_eq!(f.stats().rebuilds, 1);
    assert_eq!(f.stats().allocated_cells, CELLS * 2);
    f.prepare(42, Biome::Forest, V2::new(-1.0, 20.0));
    assert_eq!(f.stats().rebuilds, 2);
    f.prepare(43, Biome::Forest, V2::new(-1.0, 20.0));
    f.prepare(43, Biome::Storm, V2::new(-1.0, 20.0));
    assert_eq!(f.stats().rebuilds, 4);
}
#[test]
fn all_reachable_cells_have_descending_walkable_neighbour() {
    for b in Biome::ALL {
        for seed in [1, 42, 999] {
            let mut f = Field::default();
            f.prepare(seed, b, V2::ZERO);
            for y in -17..=17 {
                for x in -23..=23 {
                    let p = V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                    if stage::at(seed, b, p) == Region::Wall {
                        assert!(f.distance(p).is_none());
                        continue;
                    }
                    if let Some(d) = f.distance(p)
                        && d > 0
                    {
                        assert!(
                            [
                                V2::new(CELL, 0.0),
                                V2::new(-CELL, 0.0),
                                V2::new(0.0, CELL),
                                V2::new(0.0, -CELL)
                            ]
                            .into_iter()
                            .any(|v| f.distance(p + v) == Some(d - 1)),
                            "{b:?} {seed} {x} {y}"
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn open_control_keeps_native_heading_and_outside_field_falls_back() {
    let mut f = Field::default();
    f.prepare(42, Biome::Abyss, V2::ZERO);
    assert!(
        f.steer(V2::new(80.0, 80.0), V2::new(-30.0, -20.0), 10.0)
            .is_none()
    );
    assert!(
        f.steer(V2::new(100000.0, 0.0), V2::new(-30.0, 0.0), 10.0)
            .is_none()
    );
    assert!(f.steer(V2::new(f32::NAN, 0.0), V2::ZERO, 10.0).is_none());
}
#[test]
fn field_memory_stays_bounded_while_exploring() {
    let mut f = Field::default();
    for x in 0..100 {
        f.prepare(42, Biome::Forest, V2::new(x as f32 * CELL, 0.0));
        assert_eq!(f.stats().allocated_cells, CELLS * 2);
    }
}
fn solo(b: Biome) -> Game {
    let mut balance = Balance::bundled().unwrap();
    balance.spawn_interval = 10000.0;
    balance.boss_at = 10000.0;
    balance.run_seconds = 10000.0;
    let mut g = Game::in_biome(42, balance, b);
    g.player.invuln = 10000.0;
    g.player.damage = 0.0;
    g.tick(V2::ZERO);
    g.enemies.clear();
    g.bolts.clear();
    g
}
#[test]
fn grounded_pursuit_routes_around_gallery_wall() {
    let mut g = solo(Biome::Crypt);
    g.spawn_enemy(0, V2::new(-64.0, -448.0));
    for _ in 0..1800 {
        g.tick(V2::ZERO);
        if (g.enemies[0].pos - g.player.pos).length() < 80.0 {
            return;
        }
        assert_ne!(stage::at(42, Biome::Crypt, g.enemies[0].pos), Region::Wall);
    }
    panic!("grounded actor failed to reach gallery hero");
}
#[test]
fn frozen_enemy_does_not_move_after_navigation_preparation() {
    let mut g = solo(Biome::Forest);
    g.spawn_enemy(0, V2::new(-320.0, 320.0));
    let p = g.enemies[0].pos;
    g.time_stop = 1.0;
    for _ in 0..10 {
        g.tick(V2::ZERO);
        assert_eq!(g.enemies[0].pos, p);
    }
    assert!(g.time_stop < 1.0 - DT);
}
