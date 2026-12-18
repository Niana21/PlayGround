use super::*;
use crate::cave_wand::{Flight, Rune, Wand};
fn wand(deck: [Rune; 3], mana: f32) -> Wand {
    Wand {
        deck,
        mana,
        ..Wand::starter(0)
    }
}
fn shot(p: V2) -> Shot {
    Shot {
        pos: p,
        vel: V2::new(120., 0.),
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 9.,
        bounced: 0,
        flight: Flight::default(),
        hit_mask: 0,
    }
}
fn foe(p: V2) -> Foe {
    Foe {
        pos: p,
        origin: p,
        hp: 100.,
        cooldown: 100.,
        kind: 2,
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        phase: 0.,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: p,
        waypoint: p,
        rethink: 0.,
    }
}
fn arena() -> Cave {
    let mut c = Cave::new(41);
    c.field = Field::empty();
    c.pos = V2::new(80., 100.);
    c.vel = V2::ZERO;
    c.foes.clear();
    c.flora = Default::default();
    c.offers.clear();
    c.world.caches.clear();
    c.world.benches = vec![c.pos];
    c.world.rested = [true; 3];
    c
}
fn wet(v: f32) -> combat_materials::Coating {
    combat_materials::Coating {
        wet: v,
        ..Default::default()
    }
}
fn contact_fire() -> combat_materials::Contact {
    combat_materials::Contact {
        ignites: true,
        risk: 8,
        ..Default::default()
    }
}
#[test]
fn low_wet_still_protects_and_fire_spends_it() {
    let mut w = wet(0.15);
    let before = w.wet;
    assert_eq!(w.tick(contact_fire(), 0), 0.);
    assert!(!w.on_fire());
    assert!(w.wet < before);
    for _ in 0..10 {
        w.tick(contact_fire(), 0);
    }
    assert!(w.on_fire());
}
#[test]
fn dry_scorch_is_not_a_free_water_immunity() {
    let mut w = wet(0.2);
    let d = w.tick(
        combat_materials::Contact {
            risk: 4,
            ..Default::default()
        },
        0,
    );
    assert!(d > 0.);
    assert!(!w.on_fire());
}
#[test]
fn mixed_wet_oil_only_burns_while_in_fire() {
    let mut w = combat_materials::Coating {
        wet: 1.,
        oil: 1.,
        blood: 0.,
        burning: 0.,
    };
    w.tick(contact_fire(), 0);
    assert!(w.on_fire());
    w.tick(Default::default(), 0);
    assert!(!w.on_fire());
}
#[test]
fn submersion_wins_over_oily_surface_and_heat() {
    let mut w = combat_materials::Coating {
        wet: 0.,
        oil: 1.,
        blood: 0.,
        burning: 4.,
    };
    w.surface_tick(
        combat_materials::Contact {
            oil: true,
            submerged: true,
            ..contact_fire()
        },
        0,
    );
    assert!(!w.on_fire());
    assert_eq!(w.oil, 1.);
}
#[test]
fn oil_puddle_is_not_complete_immersion() {
    let mut f = Field::empty();
    let p = V2::new(100.5, 100.5);
    f.rect(97, 104, 7, 5, Matter::Oil);
    assert!(!combat_materials::submerged(&f, p, 8));
    f.rect(97, 92, 7, 17, Matter::Oil);
    assert!(combat_materials::submerged(&f, p, 8));
}
#[test]
fn head_in_liquid_alone_is_not_immersion() {
    let mut f = Field::empty();
    f.put(100, 92, Matter::Oil);
    assert!(!combat_materials::submerged(&f, V2::new(100.5, 100.5), 8));
}
#[test]
fn invalid_position_cannot_be_submerged() {
    assert!(!combat_materials::submerged(
        &Field::empty(),
        V2::new(f32::NAN, 0.),
        8
    ));
}
#[test]
fn digging_removes_only_soft_real_terrain() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Soil);
    f.put(100, 101, Matter::Wood);
    f.put(99, 100, Matter::Sand);
    f.put(100, 98, Matter::Rock);
    f.put(98, 100, Matter::Bedrock);
    f.put(102, 100, Matter::Crystal);
    assert_eq!(dig(&mut f, V2::new(100.5, 100.5)), 3);
    assert_eq!(f.get(100, 98), Matter::Rock);
    assert_eq!(f.get(98, 100), Matter::Bedrock);
    assert_eq!(f.get(102, 100), Matter::Crystal);
    assert!(f.cells.iter().all(|c| c.heat == 0));
}
#[test]
fn digging_cannot_cut_a_soft_cell_behind_hard_cover() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Bedrock);
    f.put(102, 100, Matter::Soil);
    dig(&mut f, V2::new(100.5, 100.5));
    assert_eq!(f.get(102, 100), Matter::Soil);
}
#[test]
fn digging_leaves_liquid_mass_alone() {
    let mut f = Field::empty();
    f.rect(98, 98, 5, 5, Matter::Water);
    let old = f.cells.clone();
    assert_eq!(dig(&mut f, V2::new(100.5, 100.5)), 0);
    assert_eq!(f.cells, old);
}
#[test]
fn diagonal_shot_segment_cannot_cut_through_a_corner() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Rock);
    assert!(obstruction(
        &f,
        V2::new(100.9, 100.9),
        V2::new(101.1, 101.1)
    ));
}
#[test]
fn unobstructed_segments_and_liquid_remain_traversable() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Water);
    assert!(!obstruction(
        &f,
        V2::new(100.9, 100.5),
        V2::new(101.1, 100.5)
    ));
}
#[test]
fn bounce_reflects_wall_axis_and_loses_energy() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Rock);
    let mut s = shot(V2::new(100.9, 100.5));
    s.vel.y = 20.;
    bounce(&f, &mut s, V2::new(101.1, 100.6));
    assert_eq!(s.vel.x, -96.);
    assert_eq!(s.vel.y, 20.);
    assert_eq!(s.bounced, 1);
}
#[test]
fn ceiling_bounce_does_not_reverse_horizontal_velocity() {
    let mut f = Field::empty();
    f.put(100, 99, Matter::Rock);
    let mut s = shot(V2::new(100.5, 100.1));
    s.vel.y = -30.;
    bounce(&f, &mut s, V2::new(100.6, 99.9));
    assert_eq!(s.vel.x, 120.);
    assert_eq!(s.vel.y, 24.);
}
#[test]
fn bounce_and_lifetime_modify_the_same_shot_state() {
    let p = wand([Rune::Bounce, Rune::Lifetime, Rune::Spark], 100.).preview_available();
    assert_eq!(p.count, 1);
    assert_eq!(p.projectiles[0].flight.bounces, 3);
    assert_eq!(p.projectiles[0].life, 2.6);
}
#[test]
fn lifetime_changes_bomb_fuse_not_damage() {
    let p = wand([Rune::Lifetime, Rune::Bomb, Rune::Empty], 100.).preview_available();
    assert_eq!(p.projectiles[0].life, 2.45);
    assert_eq!(p.projectiles[0].damage, 32.);
}
#[test]
fn gravity_changes_velocity_not_damage_or_position_in_helper() {
    let f = Field::empty();
    let mut s = shot(V2::new(100., 100.));
    let old = s;
    s.flight.gravity = 120.;
    accelerate(&f, &[], &mut s);
    assert_eq!(s.vel.y, 4.);
    assert_eq!(s.vel.x, old.vel.x);
    assert_eq!(s.pos, old.pos);
    assert_eq!(s.damage, old.damage);
}
#[test]
fn gravity_has_a_terminal_speed() {
    let f = Field::empty();
    let mut s = shot(V2::new(100., 100.));
    s.flight.gravity = 360.;
    s.vel.y = 239.;
    accelerate(&f, &[], &mut s);
    assert_eq!(s.vel.y, 240.);
}
#[test]
fn homing_turns_toward_visible_target() {
    let f = Field::empty();
    let mut s = shot(V2::new(100.5, 100.5));
    s.flight.homing = true;
    accelerate(&f, &[foe(V2::new(110.5, 110.5))], &mut s);
    assert!(s.vel.y > 0.);
}
#[test]
fn homing_does_not_discover_a_target_behind_a_wall() {
    let mut f = Field::empty();
    f.rect(105, 90, 1, 25, Matter::Rock);
    let mut s = shot(V2::new(100.5, 100.5));
    s.flight.homing = true;
    let v = s.vel;
    accelerate(&f, &[foe(V2::new(110.5, 110.5))], &mut s);
    assert_eq!(s.vel, v);
}
#[test]
fn homing_skips_dead_far_and_previously_pierced_targets() {
    let f = Field::empty();
    let mut s = shot(V2::new(100.5, 100.5));
    s.flight.homing = true;
    s.hit_mask = 1;
    let mut dead = foe(V2::new(105., 105.));
    dead.hp = 0.;
    let v = s.vel;
    accelerate(
        &f,
        &[foe(V2::new(110., 110.)), dead, foe(V2::new(160., 160.))],
        &mut s,
    );
    assert_eq!(s.vel, v);
}
#[test]
fn damper_removes_recoil_without_changing_projectile_speed() {
    let p = wand([Rune::Damper, Rune::Bomb, Rune::Empty], 100.).preview_available();
    assert_eq!(p.recoil, 0.);
    assert_eq!(p.projectiles[0].speed, 70.);
}
#[test]
fn multicast_accumulates_one_cast_impulse() {
    let p = wand([Rune::Twin, Rune::Bomb, Rune::Spark], 100.).preview_available();
    assert_eq!(p.recoil, 16.);
}
#[test]
fn mana_gain_is_ordered_and_not_a_retroactive_coupon() {
    let mut a = wand([Rune::Mana, Rune::Bomb, Rune::Empty], 0.);
    let p = a.cast().unwrap();
    assert_eq!(p.count, 1);
    assert_eq!(p.cost, -6.);
    assert_eq!(a.mana, 6.);
    let b = wand([Rune::Bomb, Rune::Mana, Rune::Spark], 0.).preview_available();
    assert_eq!(b.projectiles[0].kind, 0);
    assert_eq!(b.count, 1);
    assert!(b.skipped[0]);
    assert_eq!(b.cost, -27.);
    assert!(!b.wrapped);
    let wrap = wand([Rune::Bomb, Rune::Mana, Rune::Empty], 0.).preview_available();
    assert!(wrap.skipped[0] && wrap.wrapped);
    assert_eq!(wrap.projectiles[0].kind, 2);
    assert_eq!(wrap.cost, -6.);
}
#[test]
fn negative_cost_cannot_bypass_projectile_pool_transaction() {
    let mut w = wand([Rune::Mana, Rune::Bomb, Rune::Empty], 0.);
    let old = w.clone();
    assert!(w.cast_with_capacity(0).is_none());
    assert_eq!(w, old);
}
#[test]
fn overflow_is_available_inside_cast_but_not_as_starting_extra_mana() {
    let mut w = wand([Rune::Mana, Rune::Bomb, Rune::Empty], 100.);
    w.cast();
    assert_eq!(w.mana, 106.);
    w.cast_wait = 0.;
    w.recharge_wait = 0.;
    let p = w.preview_available();
    let expected = 100. - p.cost;
    w.cast();
    assert_eq!(w.mana, expected);
}
#[test]
fn empty_slots_are_not_draws_or_paid_spells() {
    let p = wand([Rune::Empty, Rune::Spark, Rune::Empty], 100.).preview_available();
    assert_eq!(p.reads, 1);
    assert_eq!(p.slots[0], 1);
    assert_eq!(p.cost, 3.);
    assert!(p.ends_cycle);
}
#[test]
fn wholly_empty_wand_cannot_spawn_a_default_spark() {
    let mut w = wand([Rune::Empty; 3], 0.);
    let p = w.preview_available();
    assert_eq!(p.reads, 0);
    assert_eq!(p.count, 0);
    assert_eq!(p.recoil, 0.);
    assert!(w.cast().is_none());
    assert_eq!(w.mana, 0.);
}
#[test]
fn empty_gap_does_not_block_modifier_draw() {
    let p = wand([Rune::Power, Rune::Empty, Rune::Spark], 100.).preview_available();
    assert_eq!(p.reads, 2);
    assert_eq!(p.projectiles[0].damage, 15.);
}
#[test]
fn slot_swap_preserves_cards_mana_and_pending_timers() {
    let mut w = wand([Rune::Mana, Rune::Spark, Rune::Bomb], 17.);
    w.cast_wait = 5.;
    w.recharge_wait = 4.;
    assert!(w.swap_slots(0, 2));
    assert_eq!(w.deck, [Rune::Bomb, Rune::Spark, Rune::Mana]);
    assert_eq!(w.mana, 17.);
    assert_eq!(w.wait(), 5.);
    assert_eq!(w.recharge_wait, 4.);
}
#[test]
fn invalid_swap_is_a_strict_noop() {
    let mut w = Wand::starter(0);
    let old = w.clone();
    assert!(!w.swap_slots(0, 99));
    assert!(!w.swap_slots(1, 1));
    assert_eq!(w, old);
}
#[test]
fn piercing_reduces_damage_and_carries_two_extra_hits() {
    let p = wand([Rune::Pierce, Rune::Spark, Rune::Empty], 100.).preview_available();
    assert_eq!(p.projectiles[0].flight.pierce, 2);
    assert!((p.projectiles[0].damage - 5.85).abs() < 0.0001);
}
#[test]
fn removing_a_dead_target_remaps_survivors_in_both_directions() {
    assert_eq!(remove_target(0b110101, 2), 0b11001);
    assert_eq!(remove_target(u128::MAX, 127), u128::MAX >> 1);
    assert_eq!(remove_target(17, 128), 17);
}
#[test]
fn real_oil_immersion_extinguishes_hero_without_water() {
    let mut c = arena();
    c.burning = 4.;
    c.field.rect(76, 89, 9, 25, Matter::Oil);
    c.step(Controls::default());
    assert_eq!(c.burning, 0.);
    assert!(c.oil_coat > 0.9);
    assert_eq!(c.wetness, 0.);
}
#[test]
fn oil_surface_contact_does_not_extinguish_hero() {
    let mut c = arena();
    c.burning = 4.;
    c.field.rect(76, 104, 9, 4, Matter::Oil);
    c.step(Controls::default());
    assert!(c.burning > 0.);
}
#[test]
fn oil_changes_ground_braking_without_changing_collision_box() {
    let mut dry = arena();
    dry.field.rect(60, 109, 140, 3, Matter::Bedrock);
    dry.pos.y = 100.5;
    dry.grounded = true;
    dry.vel.x = 60.;
    let mut oil = arena();
    oil.field = dry.field.clone();
    oil.pos = dry.pos;
    oil.grounded = dry.grounded;
    oil.vel = dry.vel;
    oil.oil_coat = 1.;
    dry.step(Controls::default());
    oil.step(Controls::default());
    assert!(oil.vel.x > dry.vel.x + 20.);
    assert!(!oil.blocked(oil.pos));
}
#[test]
fn burning_increases_commanded_walk_speed() {
    let mut a = arena();
    a.burning = 2.;
    let mut b = arena();
    b.burning = 0.;
    let input = Controls {
        axis: 1.,
        ..Default::default()
    };
    a.step(input);
    b.step(input);
    assert!((a.vel.x / b.vel.x - 1.15).abs() < 0.0001);
}
#[test]
fn real_cast_kicks_hero_once_in_opposite_direction() {
    let mut c = arena();
    c.wands[0].deck = [Rune::Bomb, Rune::Empty, Rune::Empty];
    c.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    assert_eq!(c.vel.x, -16.);
    let old = c.shots.len();
    c.step(Controls::default());
    assert_eq!(c.shots.len(), old);
    assert!(c.vel.x > -16.);
}
#[test]
fn rearrangement_is_denied_away_from_a_bench() {
    let mut c = arena();
    c.world.benches.clear();
    let old = c.wands[0].clone();
    assert!(!c.swap_runes(0, 0, 2));
    assert_eq!(old, c.wands[0]);
}
#[test]
fn piercing_hits_each_enemy_once_even_over_many_substeps() {
    let mut c = arena();
    let mut s = shot(V2::new(110., 80.));
    s.vel = V2::new(10., 0.);
    s.flight.pierce = 2;
    c.shots.push(s);
    c.foes = vec![foe(V2::new(111., 80.))];
    for _ in 0..5 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes[0].hp, 91.);
    assert_eq!(c.shots.len(), 1);
    assert_eq!(c.shots[0].hit_mask, 1);
}
#[test]
fn piercing_still_stops_at_a_thin_wall() {
    let mut c = arena();
    let mut s = shot(V2::new(110., 80.));
    s.flight.pierce = 2;
    c.shots.push(s);
    c.field.rect(112, 65, 1, 30, Matter::Bedrock);
    c.foes = vec![foe(V2::new(116., 80.))];
    for _ in 0..5 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes[0].hp, 100.);
    assert!(c.shots.is_empty());
}
#[test]
fn ricochet_survives_a_wall_but_eventually_expires() {
    let mut c = arena();
    c.field.rect(112, 65, 1, 30, Matter::Bedrock);
    let mut s = shot(V2::new(111.5, 80.));
    s.flight.bounces = 3;
    c.shots.push(s);
    c.step(Controls::default());
    assert_eq!(c.shots.len(), 1);
    assert!(c.shots[0].vel.x < 0.);
    assert!(c.shots[0].pos.x < 112.);
    for _ in 0..40 {
        c.step(Controls::default());
    }
    assert!(c.shots.is_empty());
}
#[test]
fn old_hostile_shots_do_not_gain_player_modifiers() {
    let mut s = shot(V2::new(100., 100.));
    s.hostile = true;
    s.flight.homing = true;
    let v = s.vel;
    accelerate(&Field::empty(), &[foe(V2::new(110., 110.))], &mut s);
    assert_eq!(v, s.vel);
}
#[test]
fn piercing_can_reach_three_distinct_foes_not_three_hits_on_the_first() {
    let mut c = arena();
    c.foes = vec![
        foe(V2::new(110., 80.)),
        foe(V2::new(124., 80.)),
        foe(V2::new(138., 80.)),
    ];
    let mut s = shot(V2::new(103., 80.));
    s.flight.pierce = 2;
    c.shots.push(s);
    for _ in 0..12 {
        c.step(Controls::default());
    }
    assert!(c.foes.iter().all(|f| f.hp <= 91. && f.hp >= 90.));
    assert!(c.shots.is_empty());
}
#[test]
fn enemy_removal_does_not_reenable_an_old_piercing_hit() {
    let mut c = arena();
    let mut a = foe(V2::new(110., 80.));
    a.hp = 1.;
    c.foes = vec![a, foe(V2::new(111., 80.))];
    let mut s = shot(V2::new(109., 80.));
    s.vel = V2::new(5., 0.);
    s.flight.pierce = 2;
    c.shots.push(s);
    for _ in 0..7 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes.len(), 1);
    assert_eq!(c.foes[0].hp, 91.);
    assert_eq!(c.shots[0].hit_mask, 1);
}
#[test]
fn modifier_after_multicast_projectile_updates_its_gravity() {
    let p = wand([Rune::Twin, Rune::Spark, Rune::Gravity], 100.).preview_available();
    assert_eq!(p.count, 1);
    assert_eq!(p.projectiles[0].flight.gravity, 120.);
}
#[test]
fn saturated_projectile_pool_does_not_apply_a_recoil_impulse() {
    let mut c = arena();
    c.wands[0].deck = [Rune::Bomb, Rune::Empty, Rune::Empty];
    c.shots = vec![shot(V2::new(150., 70.)); SHOT_CAP];
    let before = c.wands[0].mana;
    c.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    assert_eq!(c.vel.x, 0.);
    assert_eq!(c.wands[0].mana, before);
}

#[test]
fn digging_does_not_pass_between_touching_hard_corners() {
    let mut f = Field::empty();
    f.put(101, 100, Matter::Bedrock);
    f.put(100, 101, Matter::Bedrock);
    f.put(102, 102, Matter::Soil);
    dig(&mut f, V2::new(100.5, 100.5));
    assert_eq!(f.get(102, 102), Matter::Soil);
}
#[test]
fn homing_range_is_not_accidentally_shorter_on_diagonals() {
    let f = Field::empty();
    let mut s = shot(V2::new(100.5, 100.5));
    s.flight.homing = true;
    accelerate(&f, &[foe(V2::new(143.5, 134.5))], &mut s);
    assert!(s.vel.y > 0.);
}

#[test]
fn low_energy_starter_bolts_preserve_precision_without_recoil_drift() {
    let p = wand([Rune::Spark; 3], 100.).preview_available();
    assert_eq!(p.recoil, 0.);
    let p = wand([Rune::Power, Rune::Spark, Rune::Empty], 100.).preview_available();
    assert_eq!(p.recoil, 6.);
}
#[test]
fn hostile_projectile_cannot_cross_a_touching_terrain_corner() {
    let mut c = arena();
    c.field.put(101, 80, Matter::Bedrock);
    let mut s = shot(V2::new(100.9, 80.9));
    s.vel = V2::new(6., 6.);
    s.hostile = true;
    c.shots.push(s);
    c.step(Controls::default());
    assert!(c.shots.is_empty());
}
#[test]
fn legacy_point_spark_keeps_its_cell_contact_without_actor_wall_leaks() {
    let mut c = arena();
    c.field.put(101, 80, Matter::Bedrock);
    let mut s = shot(V2::new(100.9, 80.9));
    s.vel = V2::new(6., 6.);
    c.shots.push(s);
    c.step(Controls::default());
    assert_eq!(c.shots.len(), 1);
    assert!(c.shots[0].pos.x > 101.);
    assert!(!flask::visible(
        &c.field,
        V2::new(100.9, 80.9),
        c.shots[0].pos
    ));
}
