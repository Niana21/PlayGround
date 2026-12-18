//! Analytical fixtures + seeded conservation checks, not comparison with obsolete37 rules.
use super::*;
fn count(f: &Field, m: Matter) -> usize {
    f.cells.iter().filter(|c| c.mat == m).count()
}
fn step(f: &mut Field) {
    f.tick(V2::new(120., 100.));
}
#[test]
fn water_falls_exactly_one_cell() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Water);
    step(&mut f);
    assert_eq!(f.get(100, 51), Matter::Water);
    assert_eq!(count(&f, Matter::Water), 1);
}
#[test]
fn density_swap_does_not_move_oil_twice() {
    let mut f = Field::empty();
    f.rect(99, 49, 3, 4, Matter::Bedrock);
    f.put(100, 50, Matter::Water);
    f.put(100, 51, Matter::Oil);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Oil);
    assert_eq!(f.get(100, 51), Matter::Water);
}
#[test]
fn sand_sinks_into_water_without_deleting_it() {
    let mut f = Field::empty();
    f.rect(99, 49, 3, 4, Matter::Bedrock);
    f.put(100, 50, Matter::Sand);
    f.put(100, 51, Matter::Water);
    step(&mut f);
    assert_eq!(f.get(100, 51), Matter::Sand);
    assert_eq!(f.get(100, 50), Matter::Water);
}
#[test]
fn density_cannot_exchange_sideways() {
    let mut f = Field::empty();
    f.rect(98, 49, 6, 4, Matter::Bedrock);
    f.put(100, 50, Matter::Water);
    f.put(101, 50, Matter::Oil);
    for _ in 0..8 {
        step(&mut f);
    }
    assert_eq!(f.get(100, 50), Matter::Water);
    assert_eq!(f.get(101, 50), Matter::Oil);
}
#[test]
fn horizontal_flow_does_not_tunnel() {
    let mut f = Field::empty();
    f.rect(95, 51, 15, 2, Matter::Bedrock);
    f.rect(99, 48, 1, 3, Matter::Bedrock);
    f.rect(101, 48, 1, 3, Matter::Bedrock);
    f.put(100, 50, Matter::Water);
    for _ in 0..8 {
        step(&mut f);
    }
    assert_eq!(f.get(100, 50), Matter::Water);
}
#[test]
fn water_lateral_speed_is_bounded() {
    let mut f = Field::empty();
    f.rect(70, 51, 70, 2, Matter::Bedrock);
    f.put(100, 50, Matter::Water);
    step(&mut f);
    let (i, _) = f
        .cells
        .iter()
        .enumerate()
        .find(|(_, c)| c.mat == Matter::Water)
        .unwrap();
    assert!((i as i32 % W as i32 - 100).abs() <= 2);
    assert_eq!(i / W, 50);
}
#[test]
fn viscous_oil_has_slower_lateral_travel() {
    let mut a = Field::empty();
    a.rect(70, 51, 70, 2, Matter::Bedrock);
    a.put(100, 50, Matter::Water);
    let mut b = a.clone();
    b.put(100, 50, Matter::Oil);
    step(&mut a);
    step(&mut b);
    let position = |f: &Field, m| f.cells.iter().position(|c| c.mat == m).unwrap() % W;
    assert_eq!((position(&a, Matter::Water) as i32 - 100).abs(), 2);
    assert!((position(&b, Matter::Oil) as i32 - 100).abs() <= 1);
}
#[test]
fn steam_spreads_under_flat_roof() {
    let mut f = Field::empty();
    f.rect(95, 49, 11, 1, Matter::Bedrock);
    f.put(100, 50, Matter::Steam);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Air);
    assert_eq!(count(&f, Matter::Steam), 1);
    let c = f.cells.iter().find(|c| c.mat == Matter::Steam).unwrap();
    assert_eq!(c.life, 150); // Steam no longer ages into water.
}
#[test]
fn gas_cannot_age_more_than_once_in_a_step() {
    let mut f = Field::empty();
    f.rect(95, 49, 11, 1, Matter::Bedrock);
    f.rect(98, 50, 5, 1, Matter::Smoke);
    for x in 98..103 {
        f.cells[50 * W + x].life = 77;
    }
    step(&mut f);
    assert!(
        f.cells
            .iter()
            .filter(|c| c.mat == Matter::Smoke)
            .all(|c| c.life == 76)
    );
    assert_eq!(count(&f, Matter::Smoke), 5);
}
#[test]
fn newborn_steam_waits_until_next_tick() {
    let mut f = Field::empty();
    f.rect(99, 49, 4, 4, Matter::Bedrock);
    f.put(100, 50, Matter::Bedrock);
    f.put(101, 50, Matter::Water);
    f.cells[50 * W + 101].heat = thermal::BOIL;
    step(&mut f);
    assert_eq!(f.get(101, 50), Matter::Steam);
    assert_eq!(f.cells[50 * W + 101].heat, thermal::BOIL - thermal::LATENT);
}
#[test]
fn condensation_returns_exactly_one_water() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Steam);
    f.cells[50 * W + 100].heat = 0;
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Water);
    assert_eq!(count(&f, Matter::Water), 1);
    assert_eq!(count(&f, Matter::Steam), 0);
}
#[test]
fn ignition_keeps_wood_solid() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Wood);
    assert!(f.ignite(100, 50));
    assert!(f.get(100, 50).solid());
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Wood);
    assert_eq!(f.cells[50 * W + 100].life, tempo::WOOD_FUEL - 1);
}
#[test]
fn reignition_does_not_refill_fuel() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Wood);
    f.ignite(100, 50);
    step(&mut f);
    assert!(!f.ignite(100, 50));
    assert_eq!(f.cells[50 * W + 100].life, tempo::WOOD_FUEL - 1);
}
#[test]
fn burning_oil_moves_with_its_fuel() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Oil);
    f.ignite(100, 50);
    step(&mut f);
    assert_eq!(f.get(100, 51), Matter::Oil);
    assert_eq!(f.cells[51 * W + 100].life, tempo::OIL_FUEL - 1);
    assert!(f.hot(100, 51));
}
#[test]
fn water_quenches_wood_without_erasing_it() {
    let mut f = Field::empty();
    f.rect(94, 44, 13, 13, Matter::Bedrock);
    f.rect(95, 45, 11, 11, Matter::Water);
    f.put(100, 50, Matter::Wood);
    f.ignite(100, 50);
    for _ in 0..12 {
        step(&mut f);
    }
    assert_eq!(f.get(100, 50), Matter::Wood);
    assert!(!f.hot(100, 50));
    assert_eq!(count(&f, Matter::Water) + count(&f, Matter::Steam), 120);
}

#[test]
fn burning_wood_expires_in_bounded_time() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Wood);
    f.ignite(100, 50);
    for _ in 0..tempo::WOOD_FUEL {
        step(&mut f);
    }
    assert_eq!(f.get(100, 50), Matter::Smoke);
    assert!(!f.hot(100, 50));
}
#[test]
fn two_touching_fuels_do_not_reset_each_other() {
    let mut f = Field::empty();
    f.rect(100, 50, 2, 1, Matter::Wood);
    f.ignite(100, 50);
    f.ignite(101, 50);
    for _ in 0..120 {
        step(&mut f);
    }
    assert_eq!(count(&f, Matter::Wood), 0);
}
#[test]
fn no_ignition_of_water_or_bedrock() {
    let mut f = Field::empty();
    for (x, m) in [(100, Matter::Water), (101, Matter::Bedrock)] {
        f.put(x, 50, m);
        assert!(!f.ignite(x, 50));
        assert!(!f.hot(x, 50));
    }
}
#[test]
fn scratch_memory_is_fixed_and_reused() {
    let mut f = Field::empty();
    assert_eq!((f.moved.len() + f.reacted.len()) * 8, 511488);
    let a = f.moved.as_ptr();
    let b = f.reacted.as_ptr();
    for _ in 0..5 {
        step(&mut f);
    }
    assert_eq!(a, f.moved.as_ptr());
    assert_eq!(b, f.reacted.as_ptr());
}
#[test]
fn deterministic_under_mixed_reactions() {
    let mut a = Field::empty();
    a.rect(90, 70, 40, 1, Matter::Wood);
    a.rect(90, 65, 20, 4, Matter::Water);
    a.rect(110, 65, 20, 4, Matter::Oil);
    a.ignite(120, 70);
    let mut b = a.clone();
    for _ in 0..90 {
        step(&mut a);
        step(&mut b);
        assert_eq!(a.cells, b.cells);
    }
}
#[test]
fn sealed_mixture_conserves_each_nonreacting_material() {
    for seed in 0..12_u32 {
        let mut f = Field::empty();
        f.rect(80, 50, 70, 70, Matter::Bedrock);
        f.rect(81, 51, 68, 68, Matter::Air);
        for y in 55..80 {
            for x in 85..145 {
                let m = [Matter::Water, Matter::Oil, Matter::Sand, Matter::Air]
                    [(hash(seed ^ x as u32 ^ (y as u32 * 713)) % 4) as usize];
                f.put(x, y, m);
            }
        }
        let before = [
            count(&f, Matter::Water),
            count(&f, Matter::Oil),
            count(&f, Matter::Sand),
        ];
        for _ in 0..120 {
            step(&mut f);
        }
        assert_eq!(
            before,
            [
                count(&f, Matter::Water),
                count(&f, Matter::Oil),
                count(&f, Matter::Sand)
            ],
            "seed{seed}"
        );
    }
}
#[test]
fn water_equivalent_is_conserved_across_quench_and_condensation() {
    let mut f = Field::empty();
    f.rect(80, 50, 50, 50, Matter::Bedrock);
    f.rect(81, 51, 48, 48, Matter::Air);
    f.rect(90, 70, 20, 10, Matter::Water);
    f.rect(90, 69, 20, 1, Matter::Fire);
    let n = count(&f, Matter::Water);
    for _ in 0..240 {
        step(&mut f);
        assert_eq!(count(&f, Matter::Water) + count(&f, Matter::Steam), n);
    }
}
#[test]
fn terrain_resistance_has_ordered_tiers() {
    assert!(Matter::Sand.blast_resistance() < Matter::Soil.blast_resistance());
    assert!(Matter::Soil.blast_resistance() < Matter::Rock.blast_resistance());
    assert_eq!(Matter::Bedrock.blast_resistance(), i32::MAX);
}
#[test]
fn oil_submersion_uses_breath() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.rect(35, 80, 40, 50, Matter::Oil);
    let b = c.breath;
    c.step(Controls::default());
    assert!(c.breath < b);
}
#[test]
fn young_steam_scalds_without_igniting_the_actor() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.rect(40, 95, 30, 35, Matter::Steam);
    c.step(Controls::default());
    assert_eq!(c.hp, 98.);
    assert_eq!(c.last_damage, "ГОРЯЧИЙ ПАР");
    assert_eq!(c.burning, 0.);
}
#[test]
fn cooled_steam_does_not_scald() {
    let mut c = Cave::fixture(41);
    c.foes.clear();
    c.field.rect(40, 95, 30, 35, Matter::Steam);
    for y in 95..130 {
        for x in 40..70 {
            c.field.cells[y * W + x].heat = 80;
        }
    }
    c.step(Controls::default());
    assert_eq!(c.hp, 100.);
}

#[test]
fn material_turn_wrap_does_not_overflow() {
    let mut f = Field::empty();
    f.rect(95, 51, 15, 2, Matter::Bedrock);
    f.put(100, 50, Matter::Oil);
    f.turn = u32::MAX - 1;
    step(&mut f);
    step(&mut f);
    assert_eq!(f.turn, 0);
    assert_eq!(count(&f, Matter::Oil), 1);
}
