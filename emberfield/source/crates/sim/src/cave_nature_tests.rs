use super::*;
#[test]
fn correlated_noise_is_bounded_for_negative_coordinates() {
    for x in -200..200 {
        for y in [-91, -1, 0, 91] {
            assert!((0..=1023).contains(&geology::noise(41, x, y, 37, 29)));
        }
    }
}
#[test]
fn noise_has_no_lattice_seam_jump() {
    for x in -200..200 {
        let a = geology::noise(42, x, 81, 37, 29);
        let b = geology::noise(42, x + 1, 81, 37, 29);
        assert!((a - b).abs() <= 29);
    }
}
#[test]
fn seed_changes_regional_materials_not_only_grain() {
    assert!(
        (0..800).step_by(10).any(|x| (80..240)
            .step_by(7)
            .any(|y| geology::substrate(41, x, y) != geology::substrate(42, x, y)))
    );
}
#[test]
fn room_centers_do_not_form_level_rows() {
    for seed in 0..32 {
        let w = World::plan(seed);
        for row in w.rooms.chunks(6) {
            let unique: std::collections::BTreeSet<_> =
                row.iter().map(|r| r.center.y as i32).collect();
            assert!(unique.len() >= 3);
        }
    }
}
#[test]
fn chamber_dimensions_vary_in_both_axes() {
    let w = World::plan(41);
    let widths: Vec<_> = w.rooms.iter().map(|r| lobes(r)[0].2).collect();
    let heights: Vec<_> = w.rooms.iter().map(|r| lobes(r)[0].3).collect();
    assert!(
        widths.iter().copied().fold(0_f32, f32::max)
            > widths.iter().copied().fold(999_f32, f32::min) * 2.
    );
    assert!(
        heights.iter().copied().fold(0_f32, f32::max)
            > heights.iter().copied().fold(999_f32, f32::min) * 2.
    );
}
#[test]
fn most_connections_bend_away_from_their_chord() {
    let w = World::plan(41);
    let bent = w
        .edges
        .iter()
        .filter(|e| {
            let p = spine(&w, e);
            let a = p[0];
            let b = *p.last().unwrap();
            p.iter()
                .any(|p| ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)).abs() > 100.)
        })
        .count();
    assert!(bent > w.edges.len() * 2 / 3);
}
#[test]
fn edge_geometry_reverses_endpoints_consistently() {
    let w = World::plan(42);
    for e in &w.edges {
        let a = edge_route(&w, e, e.a);
        let b = edge_route(&w, e, e.b);
        assert_eq!(a.last().unwrap().pos, w.rooms[e.b].center);
        assert_eq!(b.last().unwrap().pos, w.rooms[e.a].center);
    }
}
#[test]
fn vertical_climb_has_two_real_rest_bays() {
    let w = World::plan(41);
    for e in w
        .edges
        .iter()
        .filter(|e| e.a / crate::cave_world::COLS != e.b / crate::cave_world::COLS)
    {
        let up = edge_route(&w, e, e.b);
        assert_eq!(up.iter().filter(|p| p.rest).count(), 3);
    }
}
#[test]
fn no_rest_segment_exceeds_flight_fuel_height() {
    let w = World::plan(42);
    for e in w
        .edges
        .iter()
        .filter(|e| e.a / crate::cave_world::COLS != e.b / crate::cave_world::COLS)
    {
        let mut last = w.rooms[e.b].center;
        for p in edge_route(&w, e, e.b) {
            if p.rest {
                assert!(last.y - p.pos.y < 105.);
                last = p.pos;
            }
        }
    }
}
#[test]
fn cache_owner_is_explicit_even_across_a_chart_cell_boundary() {
    for seed in 0..20 {
        let w = World::plan(seed);
        for (i, c) in w.caches.iter().enumerate() {
            let r = &w.rooms[c.room];
            assert!(c.room < w.rooms.len());
            if let Some(s) = w.reaches.iter().find(|s| s.cache == Some(i)) {
                assert!([s.a, s.b].contains(&c.room));
                assert_eq!(c.pos, s.center());
                assert_eq!(
                    *super::super::reaches::cache_path(&w, i).last().unwrap(),
                    c.pos
                );
            } else {
                assert!((c.pos.x - r.center.x).abs() <= 46.);
                assert_eq!(c.pos, nature_cache(r, roll(seed, 82, c.room)));
            }
        }
    }
}
fn nature_cache(r: &Room, v: u32) -> V2 {
    cache_site(r, v)
}
#[test]
fn details_are_seeded_and_have_multiple_context_types() {
    let a = World::plan(41);
    let b = World::plan(41);
    assert_eq!(format!("{:?}", a.details), format!("{:?}", b.details));
    let kinds: std::collections::BTreeSet<_> = a.details.iter().map(|d| d.kind).collect();
    assert_eq!(kinds.len(), 8);
    assert!(a.details.len() > 100);
}
#[test]
fn details_do_not_depend_on_visited_or_loot_taken_state() {
    let mut w = World::plan(41);
    let before = format!("{:?}", details(&w));
    w.visited.fill(true);
    for c in &mut w.caches {
        c.taken = true;
    }
    assert_eq!(before, format!("{:?}", details(&w)));
}
#[test]
fn physical_wood_is_finite_and_keeps_standard_fuel() {
    let w = World::plan(41);
    let f = w.rasterize();
    let wood: Vec<_> = f.cells.iter().filter(|c| c.mat == Matter::Wood).collect();
    assert!(wood.len() > 50 && wood.len() < 10000);
    assert!(wood.iter().all(|c| c.fuel == crate::cave::tempo::WOOD_FUEL));
}
#[test]
fn finite_sand_pockets_remain_inside_a_competent_rock_host() {
    let w = World::plan(41);
    let f = w.rasterize();
    let sand = f.cells.iter().filter(|c| c.mat == Matter::Sand).count();
    let stone = f.cells.iter().filter(|c| c.mat == Matter::Rock).count();
    //75 removes mobile sand from the infinite substrate field, not from
    // authored finite pockets. No minimum powder quota in intact rock.
    assert!((200..10000).contains(&sand), "finite sand {sand}");
    assert!(stone > sand);
}
#[test]
fn finite_pools_are_not_infinite_sources() {
    let f = World::plan(41).rasterize();
    let liquids = f.cells.iter().filter(|c| c.mat.liquid()).count();
    assert!(liquids > 100 && liquids < 50000);
}
#[test]
fn outer_five_cell_shell_is_restored_after_organic_cuts() {
    let f = World::plan(u32::MAX).rasterize();
    for x in 0..W {
        for y in [0, 1, 4, H - 5, H - 1] {
            assert_eq!(f.get(x as i32, y as i32), Matter::Bedrock);
        }
    }
    for y in 0..H {
        for x in [0, 1, 4, W - 5, W - 1] {
            assert_eq!(f.get(x as i32, y as i32), Matter::Bedrock);
        }
    }
}
#[test]
fn all_details_positions_stay_inside_the_shell() {
    for seed in 0..32 {
        let w = World::plan(seed);
        for d in &w.details {
            assert!(
                d.pos.x > 5.
                    && d.pos.x < (W - 5) as f32
                    && d.pos.y > 5.
                    && d.pos.y < (H - 5) as f32
            );
        }
    }
}
#[test]
fn raster_generation_never_advances_material_time() {
    assert_eq!(World::plan(42).rasterize().turn, 0);
}
#[test]
fn small_curved_tunnel_has_a_nonflat_variable_profile() {
    let mut f = Field::empty();
    f.rect(10, 10, 300, 200, Matter::Rock);
    let a = V2::new(40., 100.);
    let b = V2::new(250., 120.);
    carve_path(&mut f, &connector(41, a, b, 19), 91);
    let mut floors = std::collections::BTreeSet::new();
    for x in 50..240 {
        let y = (20..200).find(|y| f.get(x, *y) == Matter::Air).unwrap();
        let floor = (y..200).find(|y| f.get(x, *y).solid()).unwrap();
        floors.insert(floor);
    }
    assert!(floors.len() > 10);
}
#[test]
fn optional_pockets_are_not_attached_to_every_chamber() {
    let w = World::plan(41);
    let n = w
        .rooms
        .iter()
        .filter(|r| !r.refuge && r.variant.is_multiple_of(3))
        .count();
    assert!(n > crate::cave_world::COUNT / 10 && n < crate::cave_world::COUNT * 5 / 9);
}
#[test]
fn generation_settles_sand_without_crossing_solid_support() {
    let mut f = Field::empty();
    f.put(20, 25, Matter::Rock);
    f.put(20, 20, Matter::Sand);
    f.put(20, 30, Matter::Sand);
    let n = f.cells.iter().filter(|c| c.mat == Matter::Sand).count();
    settle_columns(&mut f);
    assert_eq!(f.get(20, 24), Matter::Sand);
    assert_eq!(f.get(20, 25), Matter::Rock);
    assert_eq!(f.get(20, (H - 6) as i32), Matter::Sand);
    assert_eq!(f.cells.iter().filter(|c| c.mat == Matter::Sand).count(), n);
    assert_eq!(f.turn, 0);
}
#[test]
fn exposed_sand_skin_is_not_cemented_to_hold_a_hanging_lens() {
    let mut f = Field::empty();
    f.rect(20, 20, 20, 20, Matter::Sand);
    let before = f.cells.clone();
    f.relax_sediment_roofs((5, 100, 5, 100));
    assert_eq!(f.cells, before);
    f.tick(V2::new(30., 40.));
    assert_eq!(f.get(30, 40), Matter::Sand);
}
#[test]
fn settled_generation_is_seed_repeatable() {
    let a = World::plan(778).rasterize();
    let b = World::plan(778).rasterize();
    assert!(
        a.cells
            .iter()
            .zip(&b.cells)
            .all(|(a, b)| a.mat == b.mat && a.heat == b.heat && a.fuel == b.fuel)
    );
}
#[test]
fn all_five_chamber_profiles_are_represented() {
    let w = World::plan(41);
    let modes: std::collections::BTreeSet<_> = w.rooms.iter().map(|r| r.variant % 5).collect();
    assert_eq!(modes.len(), 5);
}
#[test]
fn mine_rooms_get_roof_timbering_with_decay_gaps() {
    let mut found = 0;
    for seed in 0..24u32 {
        let w = World::plan(seed);
        let f = rasterize(&w);
        for (i, r) in w.rooms.iter().enumerate() {
            if r.biome != Biome::Mine || r.refuge || r.variant % 4 != 1 {
                continue;
            }
            found += 1;
            let x = r.center.x as i32;
            let beam = (-40..=40)
                .filter(|&dx| match outline(r, x + dx) {
                    Some((roof, _)) => (roof - 18..=roof + 11)
                        .any(|y| f.get(x + dx, y) == Matter::Wood && f.get(x + dx, y - 1).solid()),
                    None => false,
                })
                .count();
            assert!(
                beam >= 2,
                "seed {seed} room {i} has only {beam} timber cells"
            );
        }
    }
    assert!(found > 0, "some seed must roll timbered mine rooms");
}
#[test]
fn hanging_roots_curve_with_depth_and_fill_only_air() {
    let mut f = Field::empty();
    for x in 90..110 {
        f.put(x, 100, Matter::Rock);
    }
    let mut w = World::plan(7);
    w.details = vec![Detail {
        pos: V2::new(100., 100.),
        kind: 4,
        variant: 4,
    }];
    detail_materials(&w, &mut f);
    assert_eq!(f.get(100, 101), Matter::Wood);
    assert_eq!(f.get(100, 103), Matter::Wood);
    assert_eq!(f.get(101, 104), Matter::Wood, "sway must start at j=4");
    assert_eq!(f.get(100, 104), Matter::Air);
    assert_eq!(f.get(101, 103), Matter::Air);
}
#[test]
fn root_sway_side_follows_the_variant_bit() {
    for (variant, dx) in [(5, -1), (4, 1)] {
        let mut f = Field::empty();
        for x in 90..110 {
            f.put(x, 100, Matter::Rock);
        }
        let mut w = World::plan(7);
        w.details = vec![Detail {
            pos: V2::new(100., 100.),
            kind: 4,
            variant,
        }];
        detail_materials(&w, &mut f);
        assert_eq!(f.get(100 + dx, 104), Matter::Wood, "variant {variant}");
    }
}
