//! Noita-inspired chemistry fixtures: deterministic per (turn, cell), so the
//! conversion loops below assert on the fixed hash outcome, not on statistics.
use super::*;
fn count(f: &Field, m: Matter) -> usize {
    f.cells.iter().filter(|c| c.mat == m).count()
}
fn step(f: &mut Field) {
    f.tick(V2::new(120., 100.));
}
/// One-cell-wide bedrock column so nothing flows sideways; floor at y+h.
fn column(f: &mut Field, cells: i32) {
    f.rect(97, 48, 7, 8, Matter::Bedrock);
    f.rect(100, 50, 1, cells, Matter::Air);
}
#[test]
fn lava_hardens_into_rock_against_water() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 51, Matter::Lava);
    f.put(100, 50, Matter::Water);
    let mut hardened = false;
    for _ in 0..16 {
        step(&mut f);
        if f.get(100, 51) == Matter::Rock {
            hardened = true;
            break;
        }
    }
    assert!(hardened);
    assert_eq!(count(&f, Matter::Rock), 1);
}
#[test]
fn lava_turns_blood_to_steam_and_rock() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 51, Matter::Lava);
    f.put(100, 50, Matter::Blood);
    let mut hardened = false;
    for _ in 0..24 {
        step(&mut f);
        if f.get(100, 51) == Matter::Rock {
            hardened = true;
            break;
        }
    }
    assert!(hardened);
}
#[test]
fn lava_ignites_adjacent_alcohol() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 51, Matter::Lava);
    f.put(100, 50, Matter::Alcohol);
    let mut lit = false;
    for _ in 0..8 {
        step(&mut f);
        let i = 50 * W + 100;
        if f.cells[i].life > 0 || f.get(100, 50) == Matter::Fire {
            lit = true;
            break;
        }
    }
    assert!(lit);
}
#[test]
fn acid_eats_soil_below_it() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 50, Matter::Acid);
    f.put(100, 51, Matter::Soil);
    let mut eaten = false;
    for _ in 0..40 {
        step(&mut f);
        if f.get(100, 51) == Matter::Air {
            eaten = true;
            break;
        }
    }
    assert!(eaten);
}
#[test]
fn gunpowder_next_to_lava_is_primed_and_detonates() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 50, Matter::Lava);
    f.put(100, 51, Matter::Gunpowder);
    step(&mut f);
    assert_eq!(f.get(100, 51), Matter::Fire);
    assert!(f.blasts.contains(&(100, 51)));
    assert!(f.cells[51 * W + 100].heat >= thermal::GUNPOWDER_HEAT);
}
#[test]
fn gunpowder_detonates_at_contact_heat() {
    let mut f = Field::empty();
    column(&mut f, 1);
    f.put(100, 50, Matter::Gunpowder);
    f.add_heat(100, 50, thermal::GUNPOWDER_HEAT);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Fire);
    assert!(f.blasts.contains(&(100, 50)));
}
#[test]
fn cold_gunpowder_never_detonates() {
    let mut f = Field::empty();
    column(&mut f, 1);
    f.put(100, 50, Matter::Gunpowder);
    for _ in 0..16 {
        step(&mut f);
    }
    assert_eq!(f.get(100, 50), Matter::Gunpowder);
    assert!(f.blasts.is_empty());
}
#[test]
fn blood_sinks_below_water_by_density() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 50, Matter::Blood);
    f.put(100, 51, Matter::Water);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Water);
    assert_eq!(f.get(100, 51), Matter::Blood);
}
#[test]
fn water_sinks_through_alcohol() {
    let mut f = Field::empty();
    column(&mut f, 2);
    f.put(100, 50, Matter::Water);
    f.put(100, 51, Matter::Alcohol);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Alcohol);
    assert_eq!(f.get(100, 51), Matter::Water);
}
#[test]
fn liquids_stack_by_density_oil_acid_water() {
    let mut f = Field::empty();
    column(&mut f, 3);
    f.put(100, 50, Matter::Oil);
    f.put(100, 51, Matter::Water);
    f.put(100, 52, Matter::Acid);
    step(&mut f);
    assert_eq!(f.get(100, 50), Matter::Oil);
    assert_eq!(f.get(100, 51), Matter::Acid);
    assert_eq!(f.get(100, 52), Matter::Water);
}
