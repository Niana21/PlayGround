//! Thermal invariants, independent small-grid oracle, gameplay integration.
use super::*;
use thermal::*;
fn energy(f: &Field) -> u64 {
    f.cells.iter().map(|c| c.enthalpy() as u64).sum()
}
fn mats() -> [Matter; 18] {
    [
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
        Matter::Lava,
        Matter::Acid,
        Matter::Sludge,
        Matter::Blood,
        Matter::Alcohol,
        Matter::Gunpowder,
    ]
}
fn mixed_reaction_mats() -> [Matter; 12] {
    [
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
}
#[test]
fn heat_pair_conserves_sensible_energy_for_all_material_pairs() {
    let mut f = Field::empty();
    let (a, b) = (50 * W + 100, 50 * W + 101);
    for ma in mats() {
        for mb in mats() {
            for (ha, hb) in [(0, 4095), (4095, 0), (65535, 1), (1, 65535), (128, 127)] {
                f.cells[a] = Cell {
                    mat: ma,
                    life: 0,
                    fuel: 0,
                    heat: ha,
                };
                f.cells[b] = Cell {
                    mat: mb,
                    life: 0,
                    fuel: 0,
                    heat: hb,
                };
                f.exchange_pair(a, b);
                assert_eq!(
                    f.cells[a].heat as u32 + f.cells[b].heat as u32,
                    ha as u32 + hb as u32
                );
            }
        }
    }
}
#[test]
fn exchange_never_creates_a_new_extremum() {
    let mut f = Field::empty();
    let (a, b) = (50 * W + 100, 50 * W + 101);
    for ma in mats() {
        for mb in mats() {
            f.cells[a] = Cell {
                mat: ma,
                life: 0,
                fuel: 0,
                heat: 3800,
            };
            f.cells[b] = Cell {
                mat: mb,
                life: 0,
                fuel: 0,
                heat: 7,
            };
            f.exchange_pair(a, b);
            assert!((7..=3800).contains(&f.cells[a].heat));
            assert!((7..=3800).contains(&f.cells[b].heat));
        }
    }
}
#[test]
fn pair_exchange_is_symmetric() {
    let mut f = Field::empty();
    let (a, b) = (50 * W + 100, 50 * W + 101);
    for ma in mats() {
        for mb in mats() {
            f.cells[a] = Cell {
                mat: ma,
                life: 0,
                fuel: 0,
                heat: 1234,
            };
            f.cells[b] = Cell {
                mat: mb,
                life: 0,
                fuel: 0,
                heat: 17,
            };
            let mut g = f.clone();
            f.exchange_pair(a, b);
            g.exchange_pair(b, a);
            assert_eq!(f.cells, g.cells);
        }
    }
}
#[test]
fn insulation_blocks_pair_transport() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Rock);
    f.put(101, 50, Matter::Bedrock);
    f.add_heat(100, 50, 1000);
    f.exchange_pair(50 * W + 100, 50 * W + 101);
    assert_eq!(f.heat_at(100, 50), 1000);
    assert_eq!(f.heat_at(101, 50), 0);
}
#[test]
fn closed_conduction_conserves_global_enthalpy() {
    let mut f = Field::empty();
    f.rect(90, 50, 20, 20, Matter::Rock);
    f.add_heat(100, 60, 3000);
    let e = energy(&f);
    for i in 0..100 {
        f.turn = i;
        f.conduct((90, 109, 50, 69));
        assert_eq!(energy(&f), e);
    }
}
#[test]
fn conduction_does_not_cross_active_boundary() {
    let mut f = Field::empty();
    f.rect(100, 50, 2, 1, Matter::Rock);
    f.add_heat(100, 50, 1000);
    f.conduct((100, 100, 50, 50));
    assert_eq!(f.heat_at(101, 50), 0);
}
#[test]
fn uniform_heat_has_zero_flux() {
    let mut f = Field::empty();
    f.rect(90, 50, 20, 20, Matter::Rock);
    for y in 50..70 {
        for x in 90..110 {
            f.cells[y * W + x].heat = 300;
        }
    }
    let before = f.cells.clone();
    for _ in 0..10 {
        f.conduct((90, 109, 50, 69));
    }
    assert_eq!(f.cells, before);
}
#[test]
fn hot_spot_spreads_and_peak_falls() {
    let mut f = Field::empty();
    f.rect(90, 50, 20, 20, Matter::Rock);
    f.add_heat(100, 60, 3000);
    f.conduct((90, 109, 50, 69));
    assert!(f.heat_at(100, 60) < 3000);
    assert!(f.heat_at(101, 60) > 0);
}
#[test]
fn energy_moves_with_material_swap() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Water);
    f.put(100, 51, Matter::Oil);
    f.add_heat(100, 50, 150);
    let e = energy(&f);
    assert!(f.swap(100, 50, 100, 51));
    assert_eq!(f.get(100, 51), Matter::Water);
    assert_eq!(f.heat_at(100, 51), 150);
    assert_eq!(energy(&f), e);
}
#[test]
fn boiling_conserves_sensible_plus_latent() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Water);
    f.add_heat(100, 50, BOIL);
    let i = 50 * W + 100;
    let before = f.cells[i].enthalpy();
    assert!(f.phase_cell(i));
    assert_eq!(f.cells[i].mat, Matter::Steam);
    assert_eq!(f.cells[i].heat, BOIL - LATENT);
    assert_eq!(f.cells[i].enthalpy(), before);
}
#[test]
fn condensation_releases_latent_without_energy_creation() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Steam);
    let i = 50 * W + 100;
    f.cells[i].heat = CONDENSE;
    let e = f.cells[i].enthalpy();
    assert!(f.phase_cell(i));
    assert_eq!(f.cells[i].mat, Matter::Water);
    assert_eq!(f.cells[i].heat, CONDENSE + LATENT);
    assert_eq!(f.cells[i].enthalpy(), e);
}
#[test]
fn phase_hysteresis_prevents_instant_oscillation() {
    let mut f = Field::empty();
    let i = 50 * W + 100;
    f.put(100, 50, Matter::Water);
    f.cells[i].heat = BOIL;
    assert!(f.phase_cell(i));
    let e = energy(&f);
    for _ in 0..100 {
        assert!(!f.phase_cell(i));
    }
    assert_eq!(energy(&f), e);
    f.cells[i].heat = CONDENSE;
    assert!(f.phase_cell(i));
    for _ in 0..100 {
        assert!(!f.phase_cell(i));
    }
}
#[test]
fn warm_water_does_not_boil_below_threshold() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Water);
    f.cells[50 * W + 100].heat = BOIL - 1;
    assert!(!f.phase_cell(50 * W + 100));
}
#[test]
fn hot_steam_does_not_condense_by_age() {
    let mut f = Field::empty();
    f.rect(99, 49, 3, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Steam);
    f.cells[50 * W + 100].life = 1;
    for _ in 0..30 {
        f.tick(V2::new(100., 50.));
    }
    assert_eq!(f.get(100, 50), Matter::Steam);
}
#[test]
fn cold_steam_condenses_even_when_young() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Steam);
    f.cells[50 * W + 100].heat = 0;
    f.tick(V2::new(100., 50.));
    assert_eq!(f.get(100, 50), Matter::Water);
}
#[test]
fn scalding_is_heat_not_age() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Steam);
    f.cells[50 * W + 100].life = 1;
    assert!(f.scalding(100, 50));
    f.cells[50 * W + 100].heat = SCALD - 1;
    f.cells[50 * W + 100].life = 150;
    assert!(!f.scalding(100, 50));
}
#[test]
fn ambient_cooling_is_a_nonnegative_explicit_sink() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Steam);
    let i = 50 * W + 100;
    let e = f.cells[i].enthalpy();
    f.cool_cell(i);
    assert!(f.cells[i].enthalpy() < e);
    for _ in 0..5000 {
        f.cool_cell(i);
    }
    assert_eq!(f.cells[i].heat, 0);
    assert_eq!(f.cells[i].enthalpy(), LATENT as u32);
}
#[test]
fn thermal_input_is_clamped_and_reports_admitted_energy() {
    let mut f = Field::empty();
    assert_eq!(f.add_heat(100, 50, u16::MAX), MAX_HEAT);
    assert_eq!(f.add_heat(100, 50, 10), 0);
    assert_eq!(f.add_heat(-1, 0, 100), 0);
}
#[test]
fn fuel_can_ignite_from_conducted_heat() {
    let mut f = Field::empty();
    f.rect(99, 49, 4, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Fire);
    f.put(101, 50, Matter::Oil);
    for _ in 0..90 {
        f.tick(V2::new(100., 50.));
        if f.hot(101, 50) {
            return;
        }
    }
    panic!("oil did not ignite from contact heat");
}
#[test]
fn cold_fuel_does_not_ignite_without_source() {
    let mut f = Field::empty();
    f.rect(100, 50, 8, 8, Matter::Wood);
    for _ in 0..30 {
        f.tick(V2::new(100., 50.));
    }
    assert!(
        f.cells
            .iter()
            .filter(|c| c.mat == Matter::Wood)
            .all(|c| c.life == 0 && c.heat == 0)
    );
}
#[test]
fn water_cools_nearby_heated_rock() {
    let mut f = Field::empty();
    f.rect(99, 49, 4, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Rock);
    f.put(101, 50, Matter::Water);
    f.add_heat(100, 50, 500);
    f.conduct((99, 102, 49, 51));
    assert!(f.heat_at(101, 50) > 0);
    assert!(f.heat_at(100, 50) < 500);
}
#[test]
fn hot_rock_keeps_heat_without_becoming_fire() {
    let mut f = Field::empty();
    f.rect(99, 49, 3, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Rock);
    f.add_heat(100, 50, 500);
    for _ in 0..60 {
        f.tick(V2::new(100., 50.));
    }
    assert_eq!(f.get(100, 50), Matter::Rock);
    assert!(f.heat_at(100, 50) > 400);
    assert!(!f.hot(100, 50));
}
#[test]
fn rock_contact_causes_heat_damage_not_burning() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.put(55, 115, Matter::Air);
    c.field.add_heat(55, 115, 500);
    c.step(Controls::default());
    assert_eq!(c.hp, 98.);
    assert_eq!(c.last_damage, "ГОРЯЧАЯ СРЕДА");
    assert_eq!(c.burning, 0.);
}
#[test]
fn dense_smoke_uses_breath() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.rect(45, 90, 30, 40, Matter::Smoke);
    let before = c.breath;
    c.step(Controls::default());
    assert!(c.breath < before);
}
#[test]
fn steam_uses_breath_even_when_not_scalding() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.rect(45, 90, 30, 40, Matter::Steam);
    for cell in &mut c.field.cells {
        if cell.mat == Matter::Steam {
            cell.heat = 90;
        }
    }
    c.step(Controls::default());
    assert!(c.breath < 100.);
    assert_eq!(c.hp, 100.);
}
#[test]
fn breath_recovers_in_air() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.breath = 50.;
    c.step(Controls::default());
    assert!(c.breath > 50.);
}
#[test]
fn far_heat_is_frozen_outside_active_window() {
    let mut f = Field::empty();
    f.put(800, 800, Matter::Rock);
    f.add_heat(800, 800, 1000);
    for _ in 0..10 {
        f.tick(V2::new(100., 100.));
    }
    assert_eq!(f.heat_at(800, 800), 1000);
}
#[test]
fn thermal_memory_cost_is_explicit() {
    assert_eq!(std::mem::size_of::<Cell>(), 6);
    assert_eq!(W * H * std::mem::size_of::<Cell>(), 12_275_712);
}
#[test]
fn heat_world_edges_are_safe() {
    let mut f = Field::empty();
    for p in [V2::ZERO, V2::new(W as f32, H as f32)] {
        f.tick(p);
    }
    assert_eq!(f.heat_at(-1, -1), 0);
    assert_eq!(f.add_heat(W as i32, 0, 20), 0);
}
#[test]
fn heat_model_is_deterministic_at_counter_wrap() {
    let mut a = Field::empty();
    a.rect(90, 50, 20, 20, Matter::Wood);
    a.ignite(100, 60);
    a.turn = u32::MAX - 1;
    let mut b = a.clone();
    for _ in 0..5 {
        a.tick(V2::new(100., 60.));
        b.tick(V2::new(100., 60.));
        assert_eq!(a.cells, b.cells);
    }
}
#[test]
#[allow(clippy::needless_range_loop)]
fn pair_scheduler_matches_independent_small_grid_oracle() {
    let mut f = Field::empty();
    let mut q = [[0i32; 8]; 8];
    for (y, row) in q.iter_mut().enumerate() {
        for (x, t) in row.iter_mut().enumerate() {
            *t = (hash((y * 8 + x) as u32) % 3000) as i32;
            f.put(100 + x as i32, 50 + y as i32, Matter::Rock);
            f.cells[(50 + y) * W + 100 + x].heat = *t as u16;
        }
    }
    for turn in 0..20 {
        f.turn = turn;
        f.conduct((100, 107, 50, 57));
        for stage in 0..4 {
            let phase = (stage + (turn as usize % 2) * 2) % 4;
            for y in 0..8 {
                for x in 0..8 {
                    let target = if phase < 2 && x < 7 && x % 2 == phase {
                        Some((x + 1, y))
                    } else if phase >= 2 && y < 7 && y % 2 == phase - 2 {
                        Some((x, y + 1))
                    } else {
                        None
                    };
                    if let Some((xx, yy)) = target {
                        let flux = (q[y][x] - q[yy][xx]) / 8;
                        q[y][x] -= flux;
                        q[yy][xx] += flux;
                    }
                }
            }
        }
        for (y, row) in q.iter().enumerate() {
            for (x, t) in row.iter().enumerate() {
                assert_eq!(
                    f.heat_at(100 + x as i32, 50 + y as i32),
                    *t as u16,
                    "turn{turn} ({x},{y})"
                );
            }
        }
    }
}

#[test]
fn extinguish_and_relight_never_refill_fuel() {
    let mut f = Field::empty();
    f.rect(99, 49, 3, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Wood);
    let i = 50 * W + 100;
    let mut total = 0;
    while f.get(100, 50) == Matter::Wood {
        assert!(f.ignite(100, 50));
        let remaining = f.cells[i].fuel;
        assert_eq!(remaining, tempo::WOOD_FUEL - total);
        f.tick(V2::new(100., 50.));
        total += 1;
        if f.get(100, 50) != Matter::Wood {
            break;
        }
        f.cells[i].heat = 0;
        f.tick(V2::new(100., 50.));
        assert_eq!(f.cells[i].life, 0);
        assert_eq!(f.cells[i].fuel, remaining - 1);
    }
    assert_eq!(total, tempo::WOOD_FUEL);
    assert!(!f.ignite(100, 50));
    assert_eq!(f.get(100, 50), Matter::Smoke);
}
#[test]
fn burning_wood_transmits_ignition_to_adjacent_wood() {
    let mut f = Field::empty();
    f.rect(99, 49, 5, 3, Matter::Bedrock);
    f.rect(100, 50, 3, 1, Matter::Wood);
    f.ignite(100, 50);
    for _ in 0..240 {
        f.tick(V2::new(100., 50.));
        if f.hot(101, 50) {
            return;
        }
    }
    panic!("no conducted wood ignition");
}
#[test]
fn insulated_fuel_cannot_ignite_across_barrier() {
    let mut f = Field::empty();
    f.rect(99, 49, 5, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Fire);
    f.put(102, 50, Matter::Wood);
    for _ in 0..240 {
        f.tick(V2::new(100., 50.));
        assert!(!f.hot(102, 50));
        assert_eq!(f.heat_at(102, 50), 0);
    }
}
#[test]
fn mixed_ticks_do_not_refill_chemical_fuel_or_create_unbudgeted_heat() {
    let mut f = Field::empty();
    f.rect(90, 40, 20, 20, Matter::Bedrock);
    for y in 41..59 {
        for x in 91..109 {
            let h = hash((y * W + x) as u32);
            let mixed_mats = mixed_reaction_mats();
            let mat = mixed_mats[h as usize % mixed_mats.len()];
            f.put(x as i32, y as i32, mat);
            f.add_heat(x as i32, y as i32, (h % 900) as u16);
        }
    }
    let fuel = |f: &Field| -> u64 {
        f.cells
            .iter()
            .map(|c| {
                c.fuel as u64
                    + if c.mat == Matter::Fire {
                        c.life as u64
                    } else {
                        0
                    }
            })
            .sum()
    };
    let water = |f: &Field| {
        f.cells
            .iter()
            .filter(|c| matches!(c.mat, Matter::Water | Matter::Steam))
            .count()
    };
    let mass = water(&f);
    for _ in 0..120 {
        let before = energy(&f);
        let chemical = fuel(&f);
        f.tick(V2::new(100., 50.));
        let after = fuel(&f);
        assert!(after <= chemical);
        assert!(energy(&f) <= before + 32 * (chemical - after));
        assert_eq!(water(&f), mass);
        assert!(f.cells.iter().all(|c| c.heat <= MAX_HEAT));
    }
}
#[test]
fn fuel_reserve_is_advected_with_oil() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Oil);
    f.cells[50 * W + 100].fuel = 17;
    f.ignite(100, 50);
    f.tick(V2::new(100., 50.));
    assert_eq!(f.get(100, 51), Matter::Oil);
    assert_eq!(f.cells[51 * W + 100].fuel, 16);
    assert_eq!(f.cells[51 * W + 100].life, 16);
}
