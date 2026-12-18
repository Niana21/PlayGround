use super::*;
fn stock(n: usize) -> (Flask, Field, V2) {
    let mut f = Field::empty();
    let pos = V2::new(100.5, 100.5);
    let mut v = Flask::default();
    for _ in 0..n.div_ceil(4) {
        f.rect(112, 98, 1, 5, Matter::Water);
        v.wait = 0;
        v.tick(&mut f, pos, V2::new(1., 0.), Action::Fill);
    }
    f.rect(105, 90, 20, 24, Matter::Air);
    (v, f, pos)
}
#[test]
fn metered_hold_moves_exactly_sixteen_until_release() {
    let (mut v, mut f, p) = stock(48);
    v.metered = true;
    let before = v.amount();
    let mut moved = 0;
    for _ in 0..120 {
        f.rect(110, 95, 8, 14, Matter::Air);
        moved += v.tick(&mut f, p, V2::new(1., 0.), Action::Pour);
    }
    assert_eq!(moved, 16);
    assert_eq!(before - v.amount(), 16);
    assert_eq!(v.report, Report::DoseComplete);
    v.tick(&mut f, p, V2::new(1., 0.), Action::None);
    for _ in 0..30 {
        f.rect(110, 95, 8, 14, Matter::Air);
        moved += v.tick(&mut f, p, V2::new(1., 0.), Action::Pour);
    }
    assert_eq!(moved, 32);
}
#[test]
fn reserve_holds_sixteen_but_douse_can_use_it() {
    let (mut v, mut f, p) = stock(24);
    v.keep_water = true;
    for _ in 0..50 {
        f.rect(110, 95, 8, 14, Matter::Air);
        v.tick(&mut f, p, V2::new(1., 0.), Action::Pour);
    }
    assert_eq!(v.count(Matter::Water), 16);
    assert_eq!(v.report, Report::Reserved);
    v.wait = 0;
    assert!(v.tick(&mut f, p, V2::ZERO, Action::Douse) > 0);
    assert_eq!(v.count(Matter::Water), 12);
}
#[test]
fn blocked_dose_does_not_spend_budget() {
    let (mut v, mut f, p) = stock(24);
    v.metered = true;
    f.rect(107, 90, 1, 30, Matter::Bedrock);
    for _ in 0..20 {
        v.tick(&mut f, p, V2::new(1., 0.), Action::Pour);
    }
    assert_eq!(v.dose_left, 16);
    assert_eq!(v.amount(), 24);
}
#[test]
fn combined_locks_preserve_mass_enthalpy_and_partial_burst() {
    let (mut v, mut f, p) = stock(20);
    v.metered = true;
    v.keep_water = true;
    let initial = v.enthalpy() + f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>();
    for _ in 0..30 {
        v.tick(&mut f, p, V2::new(1., 0.), Action::Pour);
    }
    assert_eq!(v.count(Matter::Water), 16);
    assert_eq!(v.dose_left, 12);
    assert_eq!(
        v.enthalpy() + f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>(),
        initial
    );
    assert_eq!(
        f.cells.iter().filter(|c| c.mat == Matter::Water).count() + v.amount(),
        20
    );
}
