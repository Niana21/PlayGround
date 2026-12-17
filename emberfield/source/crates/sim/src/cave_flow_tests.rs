//! Exact-state comparison with the frozen0.41 algorithm; no physics retuning.
use super::*;
fn compare(mut f: Field, center: V2, n: usize) {
    let mut old = f.clone();
    for i in 0..n {
        old.tick_reference42(center);
        f.tick(center);
        assert_eq!(f.turn, old.turn);
        assert_eq!(f.cells, old.cells, "tick{i}");
        assert_eq!(f.moved, old.moved, "moved tick{i}");
        assert_eq!(f.reacted, old.reacted, "reacted tick{i}");
    }
}
#[test]
fn zero_heat_has_empty_support() {
    let f = Field::empty();
    assert_eq!(f.heat_support((3, 451, 3, 259)), None);
}
#[test]
fn support_has_conservative_four_cell_halo() {
    let mut f = Field::empty();
    f.add_heat(100, 100, 1000);
    assert_eq!(f.heat_support((3, 451, 3, 259)), Some((96, 104, 96, 104)));
}
#[test]
fn fresh_support_observes_public_cell_edits() {
    let mut f = Field::empty();
    assert_eq!(f.heat_support((3, 451, 3, 259)), None);
    f.cells[100 * W + 100].heat = 1;
    assert!(f.heat_support((3, 451, 3, 259)).is_some());
    f.cells[100 * W + 100].heat = 0;
    assert_eq!(f.heat_support((3, 451, 3, 259)), None);
}
#[test]
fn outside_window_heat_cannot_leak_into_support() {
    let mut f = Field::empty();
    f.add_heat(452, 100, 4095);
    assert_eq!(f.heat_support((3, 451, 3, 259)), None);
    compare(f, V2::new(100., 100.), 3);
}
#[test]
fn all_cold_materials_match_including_zero_heat_gas_and_burning_fuel() {
    let mut f = Field::empty();
    for (i, m) in [
        Matter::Air,
        Matter::Rock,
        Matter::Soil,
        Matter::Sand,
        Matter::Water,
        Matter::Oil,
        Matter::Wood,
        Matter::Fire,
        Matter::Steam,
        Matter::Smoke,
        Matter::Crystal,
        Matter::Bedrock,
    ]
    .into_iter()
    .enumerate()
    {
        let x = 100 + i as i32 * 6;
        f.put(x, 100, m);
        let c = &mut f.cells[100 * W + x as usize];
        c.heat = 0;
        c.life = 3;
    }
    compare(f, V2::new(200., 128.), 8);
}
#[test]
fn parity_and_sparse_conduction_match_dense_scan() {
    for turn in 0..4 {
        for (x0, y0) in [(3, 3), (4, 4), (3, 4), (4, 3)] {
            let mut a = Field::empty();
            a.turn = turn;
            a.rect(x0, y0, 32, 32, Matter::Rock);
            a.add_heat(x0 + 13, y0 + 15, 4095);
            let mut b = a.clone();
            a.conduct((x0, x0 + 31, y0, y0 + 31));
            b.conduct_reference42((x0, x0 + 31, y0, y0 + 31));
            assert_eq!(a.cells, b.cells);
        }
    }
}
#[test]
fn every_corner_and_edge_matches_reference() {
    for (x, y) in [
        (3, 3),
        (451, 3),
        (3, 259),
        (451, 259),
        (200, 3),
        (200, 259),
        (3, 100),
        (451, 100),
    ] {
        let mut f = Field::empty();
        f.put(x, y, Matter::Water);
        f.add_heat(x, y, 4095);
        compare(f, V2::new(100., 100.), 6);
    }
}
#[test]
fn one_cell_and_thin_bounds_preserve_pair_parity() {
    for bounds in [
        (80, 80, 80, 80),
        (80, 80, 80, 91),
        (80, 91, 80, 80),
        (81, 90, 83, 94),
    ] {
        for turn in 0..2 {
            let mut a = Field::empty();
            a.turn = turn;
            let (x0, _, y0, _) = bounds;
            a.add_heat(x0, y0, 4095);
            let mut b = a.clone();
            a.conduct(bounds);
            b.conduct_reference42(bounds);
            assert_eq!(a.cells, b.cells);
        }
    }
}
#[test]
fn distant_hotspots_are_not_culled_between_each_other() {
    let mut f = Field::empty();
    f.add_heat(10, 10, 2000);
    f.add_heat(440, 248, 1000);
    compare(f, V2::new(200., 128.), 8);
}
#[test]
fn burning_wood_and_oil_keep_finite_fuel_semantics() {
    let mut f = Field::empty();
    f.rect(90, 100, 10, 8, Matter::Wood);
    f.rect(105, 100, 10, 8, Matter::Oil);
    f.ignite(95, 100);
    f.ignite(110, 100);
    f.rect(100, 105, 4, 4, Matter::Water);
    compare(f, V2::new(200., 128.), 32);
}
#[test]
fn mixed_sparse_random_cells_and_heat_match_for_both_sweep_directions() {
    for seed in [0u32, 1, 42, u32::MAX] {
        let mut f = Field::empty();
        for i in 0..150u32 {
            let h = hash(seed ^ i);
            let x = 30 + (h % 380) as usize;
            let y = 30 + ((h >> 12) % 190) as usize;
            f.cells[y * W + x] = Cell {
                mat: [
                    Matter::Air,
                    Matter::Rock,
                    Matter::Water,
                    Matter::Steam,
                    Matter::Wood,
                    Matter::Oil,
                    Matter::Smoke,
                    Matter::Fire,
                    Matter::Sand,
                ][i as usize % 9],
                heat: ((h >> 20) % 1024) as u16,
                life: (h % 15) as u8,
                fuel: (h % 24) as u8,
            };
        }
        compare(f, V2::new(220., 130.), 12);
    }
}
#[test]
fn dense_heat_matches_and_uses_full_window() {
    let mut f = Field::empty();
    for y in 3..260 {
        for x in 3..452 {
            f.cells[y * W + x] = Cell {
                mat: Matter::Rock,
                heat: (hash((y * W + x) as u32) % 4096) as u16,
                ..Default::default()
            };
        }
    }
    assert_eq!(f.heat_support((3, 451, 3, 259)), Some((3, 451, 3, 259)));
    compare(f, V2::new(220., 130.), 3);
}
/// The frozen0.41 oracle predates the Noita material set: pockets-injected
/// Lava/Acid/Sludge/Blood/Alcohol/Gunpowder are normalized to their0.41
/// behavioural equivalents so the oracle comparison stays about the frozen
/// materials only.
fn normalize_new_materials(f: &mut Field) {
    for c in &mut f.cells {
        c.mat = match c.mat {
            Matter::Lava => Matter::Oil,
            Matter::Acid | Matter::Sludge | Matter::Blood | Matter::Alcohol => Matter::Water,
            Matter::Gunpowder => Matter::Sand,
            other => other,
        };
    }
}
#[test]
fn generated_worlds_remain_identical_across_material_steps() {
    for seed in [0, 1, 42, 778] {
        let world = crate::cave_world::World::plan(seed);
        let mut f = world.rasterize();
        normalize_new_materials(&mut f);
        compare(f, world.rooms[0].center, 16);
    }
}
#[test]
fn shifted_window_and_wrap_turn_are_exact() {
    let mut f = Field::empty();
    f.turn = u32::MAX - 1;
    f.put(800, 1000, Matter::Steam);
    f.rect(796, 1001, 9, 1, Matter::Water);
    compare(f, V2::new(890., 1140.), 8);
}
#[test]
fn max_heat_and_bedrock_isolation_are_not_approximated() {
    let mut f = Field::empty();
    f.rect(97, 97, 7, 7, Matter::Bedrock);
    f.put(100, 100, Matter::Rock);
    f.add_heat(100, 100, 4095);
    compare(f, V2::new(200., 128.), 24);
}

#[test]
fn opposite_hot_corners_prove_full_support_for_either_diagonal() {
    for reverse in [false, true] {
        let mut f = Field::empty();
        if reverse {
            f.add_heat(3, 259, 1);
            f.add_heat(451, 3, 1);
        } else {
            f.add_heat(3, 3, 1);
            f.add_heat(451, 259, 1);
        }
        assert_eq!(f.heat_support((3, 451, 3, 259)), Some((3, 451, 3, 259)));
        compare(f, V2::new(220., 130.), 3);
    }
}
