use super::*;
fn count(f: &Field, m: Matter) -> usize {
    f.cells.iter().filter(|c| c.mat == m).count()
}
fn setup(m: Matter) -> (Field, Flask, V2, V2) {
    let mut f = Field::empty();
    f.rect(111, 94, 4, 13, m);
    (f, Flask::default(), V2::new(100.5, 100.5), V2::new(1., 0.))
}
fn fill(f: &mut Field, b: &mut Flask, pos: V2, aim: V2) {
    for _ in 0..3 {
        b.tick(f, pos, aim, Action::Fill);
    }
}
#[test]
fn new_run_vessel_is_empty_and_generates_no_water() {
    let c = Cave::new(41);
    assert_eq!(c.flask.amount(), 0);
    assert_eq!(c.flask.material(), None);
}
#[test]
fn exact_water_transfer_preserves_cells_heat_and_fuel() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    for y in 94..107 {
        for x in 111..115 {
            f.cells[y * W + x].heat = 73;
        }
    }
    let n = count(&f, Matter::Water);
    let energy: f64 = f.cells.iter().map(|c| c.enthalpy() as f64).sum();
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 4);
    assert_eq!(count(&f, Matter::Water) + b.amount(), n);
    assert!(b.contents().iter().all(|c| c.heat == 73));
    assert_eq!(
        f.cells.iter().map(|c| c.enthalpy() as f64).sum::<f64>() + b.enthalpy() as f64,
        energy
    );
}
#[test]
fn empty_pour_is_a_noop() {
    let mut f = Field::empty();
    let mut b = Flask::default();
    assert_eq!(
        b.tick(&mut f, V2::new(80., 80.), V2::new(0., 1.), Action::Pour),
        0
    );
    assert_eq!(b.report, Report::Empty);
    assert_eq!(count(&f, Matter::Water), 0);
}
#[test]
fn cooldown_caps_rate_and_release_does_not_transfer() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 4);
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
    let n = b.amount();
    for _ in 0..5 {
        b.tick(&mut f, p, a, Action::None);
    }
    assert_eq!(b.amount(), n);
    assert_eq!(b.report, Report::Idle);
}
#[test]
fn one_cell_solid_wall_blocks_both_directions() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    f.rect(106, 88, 1, 25, Matter::Rock);
    let n = b.amount();
    let before = f.cells.clone();
    for action in [Action::Fill, Action::Pour] {
        b.wait = 0;
        assert_eq!(b.tick(&mut f, p, a, action), 0);
        assert_eq!(b.report, Report::Blocked);
        assert_eq!(b.amount(), n);
        assert_eq!(f.cells, before);
    }
}
#[test]
fn sealed_diagonal_corner_is_not_a_nozzle() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Rock);
    f.put(100, 101, Matter::Rock);
    assert!(!visible(&f, V2::new(100.5, 100.5), V2::new(112.5, 112.5)));
}
#[test]
fn endpoint_solid_is_also_blocked() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    f.put(112, 100, Matter::Rock);
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
    assert_eq!(b.report, Report::Blocked);
}
#[test]
fn cannot_take_remote_liquid_without_mouth_contact() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    f.rect(111, 94, 4, 13, Matter::Air);
    f.rect(118, 94, 8, 13, Matter::Water);
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
    assert_eq!(b.report, Report::Dry);
}
#[test]
fn mixing_liquids_keeps_every_admitted_cell_instead_of_rejecting_it() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    f.rect(111, 94, 4, 13, Matter::Oil);
    let n = b.amount();
    let oil = count(&f, Matter::Oil);
    let water = b.count(Matter::Water);
    b.wait = 0;
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 4);
    assert_eq!(b.amount(), n + 4);
    assert_eq!(b.count(Matter::Water), water);
    assert_eq!(count(&f, Matter::Oil) + b.count(Matter::Oil), oil);
    assert!(b.mixed());
    assert!(b.label().contains("Масло"));
}
#[test]
fn full_vessel_never_discards_overflow() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    for _ in 0..120 {
        f.rect(111, 94, 4, 13, Matter::Water);
        b.tick(&mut f, p, a, Action::Fill);
    }
    assert_eq!(b.amount(), CAPACITY);
    let before = f.cells.clone();
    b.wait = 0;
    assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
    assert_eq!(b.report, Report::Full);
    assert_eq!(f.cells, before);
}
#[test]
fn hot_water_and_burning_oil_are_not_frozen_in_inventory() {
    for m in [Matter::Water, Matter::Oil] {
        let (mut f, mut b, p, a) = setup(m);
        for y in 94..107 {
            for x in 111..115 {
                f.cells[y * W + x].heat = thermal::SCALD;
            }
        }
        let before = f.cells.clone();
        assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
        assert_eq!(b.report, Report::TooHot);
        assert_eq!(f.cells, before);
        if m == Matter::Oil {
            for y in 94..107 {
                for x in 111..115 {
                    let c = &mut f.cells[y * W + x];
                    c.heat = 80;
                    c.life = 1;
                }
            }
            b.wait = 0;
            assert_eq!(b.tick(&mut f, p, a, Action::Fill), 0);
            assert_eq!(b.report, Report::TooHot);
        }
    }
}
#[test]
fn hot_air_energy_is_not_lost_when_pouring() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    let target = V2::new(200.5, 100.5);
    f.rect(211, 94, 4, 13, Matter::Air);
    for y in 94..107 {
        for x in 211..215 {
            f.cells[y * W + x].heat = 95;
        }
    }
    let e = f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>() + b.enthalpy();
    b.wait = 0;
    assert!(b.tick(&mut f, target, a, Action::Pour) > 0);
    assert_eq!(
        f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>() + b.enthalpy(),
        e
    );
}
#[test]
fn pouring_does_not_overwrite_existing_liquid_solid_or_steam() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    for m in [Matter::Water, Matter::Oil, Matter::Rock, Matter::Steam] {
        f.rect(211, 94, 4, 13, m);
        b.wait = 0;
        let n = b.amount();
        let before = f.cells.clone();
        assert_eq!(b.tick(&mut f, V2::new(200.5, 100.5), a, Action::Pour), 0);
        assert_eq!(b.amount(), n);
        assert_eq!(f.cells, before);
    }
}
#[test]
fn oil_fuel_survives_transfer_and_can_ignite_after_pouring() {
    let (mut f, mut b, p, a) = setup(Matter::Oil);
    fill(&mut f, &mut b, p, a);
    assert!(
        b.contents()
            .iter()
            .all(|c| c.fuel == tempo::OIL_FUEL && c.life == 0)
    );
    let n = b.amount();
    b.wait = 0;
    let moved = b.tick(&mut f, V2::new(200.5, 100.5), a, Action::Pour);
    assert!(moved > 0);
    assert_eq!(b.amount() + moved, n);
    assert!(f.ignite(212, 100));
}
#[test]
fn invalid_vectors_and_shell_do_not_lose_contents() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    let n = b.amount();
    for (p, a) in [
        (p, V2::ZERO),
        (V2::new(f32::NAN, 50.), a),
        (p, V2::new(f32::INFINITY, 0.)),
        (V2::new(4., 4.), V2::new(-1., 0.)),
    ] {
        b.wait = 0;
        assert_eq!(b.tick(&mut f, p, a, Action::Pour), 0);
        assert_eq!(b.amount(), n);
    }
}
#[test]
fn after_emptying_another_liquid_can_be_admitted() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    fill(&mut f, &mut b, p, a);
    for i in 0..15 {
        b.wait = 0;
        b.tick(&mut f, V2::new(200.5, 100.5 + i as f32), a, Action::Pour);
    }
    assert_eq!(b.material(), None);
    f.rect(111, 94, 4, 13, Matter::Oil);
    b.wait = 0;
    assert!(b.tick(&mut f, p, a, Action::Fill) > 0);
    assert_eq!(b.material(), Some(Matter::Oil));
}
#[test]
fn closed_game_cannot_transfer_and_cannot_fire_with_flask() {
    let mut c = Cave::new(0);
    c.outcome = Outcome::Escaped;
    let n = c.flask.amount();
    let t = c.tick;
    c.step_with_flask(Controls::default(), Action::Fill);
    assert_eq!(c.tick, t);
    assert_eq!(c.flask.amount(), n);
    c.outcome = Outcome::Playing;
    c.step_with_flask(
        Controls {
            fire: true,
            aim: V2::new(1., 0.),
            ..Default::default()
        },
        Action::Fill,
    );
    assert!(c.shots.is_empty());
}
#[test]
fn exact_payload_and_cooldown_carry_between_real_gate_api() {
    let mut c = Cave::new(41);
    let p = c.pos;
    let tip = Flask::nozzle(p, V2::new(1., 0.));
    c.field
        .rect(tip.x as i32, tip.y as i32 - 3, 3, 7, Matter::Water);
    c.flask.tick(&mut c.field, p, V2::new(1., 0.), Action::Fill);
    assert!(c.flask.amount() > 0);
    let before = c.flask.clone();
    c.relics = [true; 3];
    c.outcome = Outcome::Escaped;
    assert!(c.descend());
    assert_eq!(c.flask, before);
}

#[test]
fn mixed_vessel_alternates_components_without_mass_or_energy_loss() {
    let (mut f, mut b, p, a) = setup(Matter::Water);
    for _ in 0..2 {
        b.wait = 0;
        b.tick(&mut f, p, a, Action::Fill);
    }
    f.rect(111, 94, 4, 13, Matter::Oil);
    for _ in 0..2 {
        b.wait = 0;
        b.tick(&mut f, p, a, Action::Fill);
    }
    assert_eq!(b.count(Matter::Water), 5);
    assert_eq!(b.count(Matter::Oil), 5);
    f.rect(111, 94, 4, 13, Matter::Air);
    let (mut water, mut oil) = (0, 0);
    let expected_energy = b.enthalpy();
    let mut released_energy = 0;
    while b.amount() > 0 {
        let old = b.amount();
        b.wait = 0;
        assert!(b.tick(&mut f, p, a, Action::Pour) > 0);
        let dw = count(&f, Matter::Water);
        let doil = count(&f, Matter::Oil);
        assert!((dw as isize - doil as isize).abs() <= 1);
        assert_eq!(old - b.amount(), dw + doil);
        water += dw;
        oil += doil;
        released_energy += f.cells.iter().map(|c| c.enthalpy() as u64).sum::<u64>();
        assert_eq!(b.enthalpy() + released_energy, expected_energy);
        assert_eq!(b.count(Matter::Water) + water, 5);
        assert_eq!(b.count(Matter::Oil) + oil, 5);
        f.rect(111, 94, 4, 13, Matter::Air);
    }
    assert_eq!((water, oil), (5, 5));
}
