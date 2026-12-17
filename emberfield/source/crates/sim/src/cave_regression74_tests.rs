use super::*;
fn arena() -> Cave {
    let mut g = Cave::new(41);
    g.field = Field::empty();
    g.pos = V2::new(100.5, 100.5);
    g.world.seals = [V2::new(500., 500.); 3];
    g.world.exit = V2::new(800., 800.);
    g.world.benches = vec![g.pos];
    g.world.caches.clear();
    g.world.rested = [true; 3];
    g.foes.clear();
    g.flora = Default::default();
    g
}
#[test]
fn bug74_fatal_environment_cannot_commit_player_cast() {
    let mut g = arena();
    g.hp = 1.;
    g.breath = 0.;
    g.field.rect(94, 84, 14, 32, Matter::Water);
    let before = g.wands[0].mana;
    g.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    assert_eq!(g.outcome, Outcome::Dead);
    assert_eq!(g.journey.casts, 0);
    assert!(g.wands[0].mana >= before);
}
#[test]
fn bug74_edit_mirror_is_immediate() {
    let mut g = arena();
    assert!(g.edit_rune(0, 0));
    assert_eq!(g.cooldown, g.wands[0].wait());
}
#[test]
fn bug74_buried_bench_is_not_accessible() {
    let mut g = arena();
    let p = g.pos + V2::new(20., 0.);
    g.world.benches = vec![p];
    g.field.put(p.x as i32, p.y as i32, Matter::Bedrock);
    assert!(!g.can_edit());
}
#[test]
fn bug74_douse_does_not_depend_on_aim() {
    let mut f = Field::empty();
    let p = V2::new(100.5, 100.5);
    f.rect(112, 98, 1, 5, Matter::Water);
    let mut v = flask::Flask::default();
    assert!(v.tick(&mut f, p, V2::new(1., 0.), flask::Action::Fill) > 0);
    v.wait = 0;
    assert!(v.tick(&mut f, p, V2::ZERO, flask::Action::Douse) > 0);
}
#[test]
fn bug74_real_side_contact_unlocks_water_note() {
    let mut g = arena();
    g.field.put(103, 100, Matter::Water);
    g.step(Controls::default());
    assert!(g.wetness > 0.);
    assert!(g.journey.knows(0));
}
#[test]
fn bug74_escape_objective_is_not_find_gate() {
    let mut g = arena();
    g.relics = [true; 3];
    g.outcome = Outcome::Escaped;
    assert!(!g.objective().contains("Найди нижние врата"));
}
#[test]
fn guard74_invalid_damage_already_rejected() {
    let mut g = arena();
    g.hurt(-1.);
    assert_eq!(g.hp, 100.);
}
