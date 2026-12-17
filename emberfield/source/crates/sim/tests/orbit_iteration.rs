use emberfield_sim::{Balance, Game, V2};
#[test]
fn stackless_iteration_exactly_matches_the_previous_geometry_and_order() {
    let mut g = Game::new(42, Balance::bundled().unwrap());
    for rank in 0..=5 {
        for evolved in [false, true] {
            for time in [0.0, 0.5, 31.3, 299.9] {
                for origin in [V2::ZERO, V2::new(-129.0, 271.0)] {
                    g.player.orbit = rank;
                    g.evolutions[0] = evolved;
                    g.elapsed = time;
                    g.player.pos = origin;
                    let count = if rank == 0 {
                        0
                    } else if evolved {
                        7
                    } else {
                        (rank + 1).min(5)
                    };
                    let old: Vec<_> = (0..count)
                        .map(|i| {
                            let a = time * 2.8 + i as f32 * std::f32::consts::TAU / count as f32;
                            origin + V2::new(a.cos(), a.sin()) * if evolved { 95.0 } else { 70.0 }
                        })
                        .collect();
                    let iter = g.orbit_positions_iter();
                    assert_eq!(iter.len(), old.len());
                    assert_eq!(iter.collect::<Vec<_>>(), old);
                    assert_eq!(g.orbit_positions(), old);
                }
            }
        }
    }
}
#[test]
fn iterator_is_a_snapshot_not_a_borrow_that_forces_combat_allocations() {
    let mut g = Game::new(42, Balance::bundled().unwrap());
    g.player.orbit = 5;
    let expected = g.orbit_positions();
    let iter = g.orbit_positions_iter();
    g.player.pos = V2::new(1000.0, 0.0);
    assert_eq!(iter.collect::<Vec<_>>(), expected);
}
