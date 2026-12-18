use super::*;
fn room() -> Cave {
    let mut g = Cave::new(41);
    g.field = Field::empty();
    g.pos = V2::new(100., 100.);
    g.foes.clear();
    g.world.rested = [true; 3];
    g.world.caches.clear();
    g.flora = Default::default();
    g
}
#[test]
fn bug73_damage_must_not_heal_or_accept_nonfinite() {
    let mut g = room();
    g.hp = 50.;
    g.hurt(-12.);
    assert_eq!(g.hp, 50.);
    g.invuln = 0.;
    g.hurt(f32::NAN);
    assert_eq!(g.hp, 50.);
    assert_eq!(g.invuln, 0.);
}
#[test]
fn bug73_purchase_updates_active_mirrors_immediately() {
    let mut g = room();
    let i = g.offers.iter().position(|o| o.price == 0).unwrap();
    g.pos = g.offers[i].pos;
    g.wand = 1;
    g.mana = 1.;
    assert!(g.take_offer(i, 1));
    assert_eq!(g.mana, g.wands[1].mana);
    assert_eq!(g.cooldown, g.wands[1].wait());
}
#[test]
fn bug73_swimming_must_not_burn_flight_fuel() {
    let mut g = room();
    g.field.rect(65, 65, 70, 70, Matter::Water);
    g.fuel = 50.;
    g.step(Controls {
        thrust: true,
        ..Default::default()
    });
    assert_eq!(g.fuel, 50.);
}
#[test]
fn bug73_rest_must_not_reach_through_wall() {
    let mut g = room();
    g.hp = 20.;
    g.pos = V2::new(100., 100.);
    g.world.seals[0] = V2::new(115., 100.);
    g.world.rested[0] = false;
    g.field.rect(108, 70, 2, 70, Matter::Bedrock);
    g.step(Controls::default());
    assert!(!g.world.rested[0]);
    assert_eq!(g.hp, 20.);
}
#[test]
fn bug73_exit_must_not_activate_through_wall() {
    let mut g = room();
    g.relics = [true; 3];
    g.world.exit = V2::new(110., 100.);
    g.field.rect(106, 70, 2, 70, Matter::Bedrock);
    g.step(Controls::default());
    assert_eq!(g.outcome, Outcome::Playing);
}
#[test]
fn bug73_contact_rejects_nonfinite_positions() {
    let f = Field::empty();
    let c = combat_materials::Contact::sample(&f, V2::new(100., f32::NAN));
    assert!(c.buried);
    assert!(!c.water);
}
#[test]
fn bug73_rest_refreshes_mana_mirror_in_same_tick() {
    let mut g = room();
    g.world.seals[0] = g.pos;
    g.world.rested[0] = false;
    g.wands[0].mana = 1.;
    g.step(Controls::default());
    assert!(g.world.rested[0]);
    assert_eq!(g.mana, g.wands[0].mana);
}
#[test]
fn expansion73_heavy_impact_cancels_once_with_poise_grace() {
    let mut g = room();
    let mut f = Cave::new(41).foes[0];
    f.warning = 0.4;
    creatures::impact(&mut f, 12.);
    assert_eq!(f.warning, 0.);
    assert!(f.stagger > 0.);
    f.stagger = 0.;
    f.warning = 0.3;
    creatures::impact(&mut f, 20.);
    assert_eq!(f.warning, 0.3);
    assert_eq!(f.stagger, 0.);
    g.foes.push(f);
}
#[test]
fn expansion73_armour_resists_small_interrupt() {
    let mut f = Cave::new(41).foes[0];
    f.kind = 4;
    f.warning = 0.4;
    creatures::impact(&mut f, 15.);
    assert_eq!(f.warning, 0.4);
    creatures::impact(&mut f, 20.);
    assert_eq!(f.warning, 0.);
}
#[test]
fn expansion73_reclaim_preserves_both_wands_without_money_or_copies() {
    let mut g = room();
    let i = g.offers.iter().position(|o| o.price == 0).unwrap();
    g.pos = g.offers[i].pos;
    g.wands[0].mana = 13.;
    let original = g.wands[0].deck;
    let new = g.offers[i].wand.deck;
    assert!(g.take_offer(i, 0));
    assert_eq!(g.wands[0].deck, new);
    assert!(g.reclaim_wand(0));
    assert_eq!(g.wands[0].deck, original);
    assert_eq!(g.wands[0].mana, 13.);
    assert_eq!(g.exchange.as_ref().unwrap().1.deck, new);
    assert_eq!(g.gold, 0);
    assert!(g.wands[0].wait() > 0.);
    let p = g.pos;
    g.pos += V2::new(80., 0.);
    assert!(!g.reclaim_wand(0));
    g.pos = p;
    g.outcome = Outcome::Dead;
    assert!(!g.reclaim_wand(0));
}
#[test]
fn expansion73_journal_persists_across_floor_not_retry() {
    let mut g = room();
    g.journey.casts = 12;
    g.journey.known = 7;
    g.relics = [true; 3];
    g.outcome = Outcome::Escaped;
    assert!(g.descend());
    assert_eq!(g.journey.casts, 12);
    assert_eq!(g.journey.known, 7);
    assert_eq!(g.journey.deepest, 2);
    assert!(g.exchange.is_none());
}
#[test]
fn expansion73_coating_uses_side_contact_and_cannot_wash_through_solid() {
    let mut f = Field::empty();
    let p = V2::new(100., 100.);
    f.put(103, 98, Matter::Water);
    assert!(combat_materials::Contact::body(&f, p, 8).water);
    f.put(100, 100, Matter::Rock);
    let c = combat_materials::Contact::body(&f, p, 8);
    assert!(c.buried);
    assert!(!c.water);
}
#[test]
fn expansion73_invalid_damage_has_no_feedback_or_false_cause() {
    let mut g = room();
    g.hurt_as(-1., "INVALID");
    assert_eq!(g.last_damage, "");
    assert!(g.feedback.cues.is_empty());
}
#[test]
fn expansion73_supported_swimmer_can_restore_flight_reserve() {
    let mut g = room();
    g.field.rect(65, 65, 70, 44, Matter::Water);
    g.field.rect(65, 109, 70, 3, Matter::Bedrock);
    g.grounded = true;
    g.fuel = 10.;
    g.step(Controls::default());
    assert!(g.fuel > 10.);
}
