//! Audit-first contracts: execute against SHA-frozen production0.76 before fixes.
use super::*;
use cave::journey73::Pose;
fn lab() -> Cave {
    let mut g = Cave::new(41);
    g.field = cave::Field::empty();
    g.pos = V2::new(90.5, 90.5);
    g.foes.clear();
    g.shots.clear();
    g.motes.clear();
    g.feedback.cues.clear();
    g.invuln = 0.;
    g
}
fn blank() -> Vec<u8> {
    vec![0; WIDTH * HEIGHT * 4]
}
fn body(g: &Cave) -> Vec<u8> {
    let mut b = blank();
    style76::hero(&mut Paint::new(&mut b), g, (90, 90), 0);
    b
}
fn shot() -> cave::Shot {
    cave::Shot {
        pos: V2::new(90.5, 90.5),
        vel: V2::new(105., 105.),
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 1.,
        flight: Default::default(),
        hit_mask: 0,
        bounced: 0,
    }
}
#[test]
fn death_pose_holds_terminal_authored_frame() {
    let mut g = lab();
    g.motion.pose = Pose::Dead;
    g.motion.age = 0.;
    let a = body(&g);
    g.motion.age = 0.34;
    assert_eq!(a, body(&g));
}
#[test]
fn rising_and_falling_do_not_use_identical_grounded_bank() {
    let mut g = lab();
    g.motion.pose = Pose::Rise;
    let a = body(&g);
    g.motion.pose = Pose::Fall;
    assert_ne!(a, body(&g));
}
#[test]
fn wet_coating_does_not_hide_additional_oil() {
    let mut g = lab();
    g.wetness = 1.;
    let a = body(&g);
    g.oil_coat = 1.;
    assert_ne!(a, body(&g));
}
#[test]
fn quiet_mode_suppresses_landing_dust() {
    let mut g = lab();
    let mut a = blank();
    let mut p = Paint::new(&mut a);
    p.quiet = true;
    view66::draw_current(&mut p, &g, 0, 0);
    g.feedback.push(V2::new(90., 90.), CueKind::Land);
    let mut b = blank();
    let mut p = Paint::new(&mut b);
    p.quiet = true;
    view66::draw_current(&mut p, &g, 0, 0);
    assert_eq!(a, b);
}
#[test]
fn wet_enemy_status_bar_is_not_oil_purple() {
    let mut g = lab();
    let mut f = Cave::new(41).foes[0];
    f.pos = V2::new(90., 90.);
    f.warning = 0.;
    f.flash = 0.;
    f.coating = Default::default();
    f.coating.wet = 1.;
    g.foes.push(f);
    let mut b = blank();
    view66::draw_current(&mut Paint::new(&mut b), &g, 0, 0);
    assert_eq!(&b[(77 * WIDTH + 90) * 4..][..3], &[93, 175, 185]);
}
#[test]
fn trail_cannot_cut_a_closed_diagonal_corner() {
    let mut g = lab();
    g.field.put(89, 90, Matter::Rock);
    let s = shot();
    assert_eq!(style76::trail_tip(&g, &s), s.pos);
}
#[test]
fn aim_warning_cannot_cut_a_closed_diagonal_corner() {
    let mut g = lab();
    g.field.put(91, 90, Matter::Rock);
    assert_eq!(view66::warning_tip(&g.field, g.pos, V2::new(1., 1.)), g.pos);
}
#[test]
fn flask_drawing_does_not_paint_over_rock() {
    let mut g = lab();
    g.aim = V2::new(1., 0.);
    g.field.rect(103, 80, 6, 25, Matter::Rock);
    let mut b = vec![23; WIDTH * HEIGHT * 4];
    style76::flask(
        &mut Paint::new(&mut b),
        &g,
        g.pos,
        cave::flask::Action::Fill,
        (0, 0),
    );
    for y in 80..105 {
        for x in 103..109 {
            assert_eq!(b[(y * WIDTH + x) * 4], 23);
        }
    }
}
#[test]
fn stationary_modified_shot_keeps_glyphs_outside_head() {
    let g = lab();
    let mut s = shot();
    s.pos = V2::new(90., 90.);
    s.vel = V2::ZERO;
    s.flight.homing = true;
    s.flight.bounces = 2;
    let mut b = blank();
    style76::shot(&mut Paint::new(&mut b), &g, &s, (0, 0));
    assert_eq!(&b[(90 * WIDTH + 90) * 4..][..3], &[135, 201, 188]);
    assert!(b[(92 * WIDTH + 90) * 4 + 3] > 0);
}
#[test]
fn cast_flash_is_at_the_simulation_spawn_not_twelve_cells_ahead() {
    let mut g = lab();
    g.step(Controls {
        fire: true,
        aim: V2::new(1., 0.),
        ..Default::default()
    });
    let c = g
        .feedback
        .cues
        .iter()
        .find(|c| c.kind == CueKind::Cast)
        .unwrap();
    assert!((c.pos - g.pos).length() <= 2.01);
}
#[test]
fn last_fuel_tick_still_has_thrust_animation() {
    let mut g = lab();
    g.fuel = 0.1;
    g.step(Controls {
        thrust: true,
        ..Default::default()
    });
    assert!(g.motion.thrusting);
    assert_eq!(g.motion.pose, Pose::Fly);
}
#[test]
fn stagger_does_not_freeze_hit_flash_forever() {
    let mut g = lab();
    let mut f = Cave::new(41).foes[0];
    f.pos = V2::new(110., 90.);
    f.stagger = 0.5;
    f.flash = 0.1;
    g.foes.push(f);
    g.step(Controls::default());
    assert!(g.foes[0].flash < 0.1);
}
#[test]
fn sleeping_enemy_recovery_uses_same_frozen_clock_as_stagger() {
    let mut g = lab();
    let mut f = Cave::new(41).foes[0];
    f.pos = V2::new(1000., 1000.);
    f.recovery = 0.5;
    g.foes.push(f);
    g.step(Controls::default());
    assert_eq!(g.foes[0].recovery, 0.5);
}
#[test]
fn water_reserve_does_not_block_available_oil_in_mixed_outlet() {
    let mut g = lab();
    let p = V2::new(90., 90.);
    g.field.put(102, 90, Matter::Water);
    g.field.put(102, 89, Matter::Oil);
    let mut f = cave::flask::Flask::default();
    assert_eq!(
        f.tick(&mut g.field, p, V2::new(1., 0.), cave::flask::Action::Fill),
        2
    );
    f.keep_water = true;
    f.wait = 0;
    assert_eq!(
        f.tick(&mut g.field, p, V2::new(1., 0.), cave::flask::Action::Pour),
        1
    );
    assert_eq!(f.count(Matter::Water), 1);
    assert_eq!(f.count(Matter::Oil), 0);
}

fn effect(kind: CueKind, age: f32, velocity: V2) -> Vec<u8> {
    let g = lab();
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(V2::new(90., 90.), kind, Matter::Air, velocity);
    f.cues[0].remaining = f.cues[0].duration * (1. - age);
    let mut b = blank();
    assert!(effects77::cue(
        &mut Paint::new(&mut b),
        &g,
        &f.cues[0],
        (0, 0)
    ));
    b
}
fn contact_effect(kind: CueKind, medium: Matter, velocity: V2) -> Vec<u8> {
    let mut g = lab();
    g.field.rect(60, 91, 80, 6, medium);
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(V2::new(90., 90.), kind, medium, velocity);
    f.cues[0].remaining *= 0.55;
    let mut b = blank();
    style76::cue(&mut Paint::new(&mut b), &g, &f.cues[0], (0, 0));
    b
}
#[test]
fn low_priority_footsteps_cannot_evict_damage_or_blast() {
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    for _ in 0..32 {
        f.push(V2::ZERO, CueKind::Damage);
    }
    f.push(V2::ZERO, CueKind::Step);
    assert!(f.cues.iter().all(|c| c.kind == CueKind::Damage));
    f.push_blast(V2::ZERO, 11, [4; 16]);
    assert_eq!(f.cues.last().unwrap().blast_spokes, [4; 16]);
    assert_eq!(f.cues.len(), 32);
}
#[test]
fn real_step_producer_captures_contact_material_and_velocity() {
    let mut g = lab();
    g.field.rect(70, 99, 60, 4, Matter::Rock);
    g.grounded = true;
    g.motion.step_distance = 9.9;
    g.vel.x = 40.;
    g.step(Controls {
        axis: 1.,
        ..Default::default()
    });
    let c = g
        .feedback
        .cues
        .iter()
        .find(|c| c.kind == CueKind::Step)
        .unwrap();
    assert_eq!(c.medium, Some(Matter::Rock));
    assert!(c.velocity.x > 0.);
}
#[test]
fn splash_keeps_the_departed_water_when_current_cell_becomes_air() {
    let mut g = lab();
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(V2::new(90., 90.), CueKind::Splash, Matter::Water, V2::ZERO);
    let mut a = blank();
    style76::cue(&mut Paint::new(&mut a), &g, &f.cues[0], (0, 0));
    g.field.rect(90, 91, 1, 9, Matter::Oil);
    let mut b = blank();
    style76::cue(&mut Paint::new(&mut b), &g, &f.cues[0], (0, 0));
    assert_eq!(a, b);
    assert!(a.chunks_exact(4).any(|p| p[..3] == [87, 151, 170]));
}
#[test]
fn step_snapshot_does_not_recolour_after_support_is_removed() {
    let mut g = lab();
    g.field.rect(70, 91, 40, 3, Matter::Soil);
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(V2::new(90., 90.), CueKind::Step, Matter::Soil, V2::ZERO);
    let mut a = blank();
    style76::cue(&mut Paint::new(&mut a), &g, &f.cues[0], (0, 0));
    g.field.rect(70, 91, 40, 3, Matter::Sand);
    let mut b = blank();
    style76::cue(&mut Paint::new(&mut b), &g, &f.cues[0], (0, 0));
    assert_eq!(a, b);
}
#[test]
fn tagged_bubble_cannot_teleport_into_a_disconnected_upper_pool() {
    let mut g = lab();
    g.field.rect(85, 84, 12, 3, Matter::Water);
    g.field.put(90, 90, Matter::Water);
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(V2::new(90., 90.), CueKind::Bubble, Matter::Water, V2::ZERO);
    f.cues[0].remaining *= 0.5;
    let mut b = blank();
    style76::cue(&mut Paint::new(&mut b), &g, &f.cues[0], (0, 0));
    assert!(b.iter().all(|v| *v == 0));
}
#[test]
fn step_dust_carries_actor_horizontal_momentum() {
    assert_ne!(
        contact_effect(CueKind::Step, Matter::Soil, V2::new(-100., 0.)),
        contact_effect(CueKind::Step, Matter::Soil, V2::new(100., 0.))
    );
}
#[test]
fn landing_fan_height_depends_on_recorded_impact_speed() {
    assert_ne!(
        contact_effect(CueKind::Land, Matter::Rock, V2::new(0., 40.)),
        contact_effect(CueKind::Land, Matter::Rock, V2::new(0., 120.))
    );
}
#[test]
fn splash_height_depends_on_recorded_crossing_velocity() {
    assert_ne!(
        contact_effect(CueKind::Splash, Matter::Water, V2::new(0., 10.)),
        contact_effect(CueKind::Splash, Matter::Water, V2::new(0., 120.))
    );
}
#[test]
fn dust_does_not_resume_behind_a_thin_local_wall() {
    let mut g = lab();
    g.field.rect(93, 80, 1, 20, Matter::Rock);
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(
        V2::new(90., 90.),
        CueKind::Land,
        Matter::Soil,
        V2::new(0., 100.),
    );
    f.cues[0].remaining *= 0.5;
    let mut b = blank();
    style76::cue(&mut Paint::new(&mut b), &g, &f.cues[0], (0, 0));
    for y in 80..100 {
        for x in 94..110 {
            assert_eq!(b[(y * WIDTH + x) * 4 + 3], 0);
        }
    }
}
#[test]
fn cosmetic_motes_do_not_cross_grid_walls() {
    let mut g = lab();
    g.field.rect(104, 70, 1, 50, Matter::Rock);
    g.motes.push(cave::Mote {
        pos: V2::new(102.5, 90.5),
        vel: V2::new(180., 0.),
        life: 1.,
        kind: 0,
    });
    g.step(Controls::default());
    assert!(g.motes.is_empty());
}
#[test]
fn head_and_tail_share_the_velocity_basis() {
    let g = lab();
    let mut s = shot();
    s.pos = V2::new(90., 90.);
    s.kind = 1;
    s.vel = V2::new(210., 0.);
    let mut a = blank();
    style76::shot(&mut Paint::new(&mut a), &g, &s, (0, 0));
    s.vel = V2::new(0., 210.);
    let mut b = blank();
    style76::shot(&mut Paint::new(&mut b), &g, &s, (0, 0));
    for y in -8..=8 {
        for x in -8..=8 {
            let ia = ((90 + y) as usize * WIDTH + (90 + x) as usize) * 4;
            let ib = ((90 + x) as usize * WIDTH + (90 - y) as usize) * 4;
            assert_eq!(&a[ia..ia + 4], &b[ib..ib + 4]);
        }
    }
}
#[test]
fn cast_cone_is_oriented_by_the_emitted_projectile_direction() {
    assert_ne!(
        effect(CueKind::Cast, 0., V2::new(1., 0.)),
        effect(CueKind::Cast, 0., V2::new(0., 1.))
    );
}
#[test]
fn hit_splinters_follow_actual_incident_direction() {
    assert_ne!(
        effect(CueKind::Hit, 0.2, V2::new(1., 0.)),
        effect(CueKind::Hit, 0.2, V2::new(0., 1.))
    );
}
#[test]
fn damage_is_a_body_bracket_not_a_top_bottom_cross() {
    let b = effect(CueKind::Damage, 0., V2::ZERO);
    assert!(b[(90 * WIDTH + 82) * 4 + 3] > 0);
    assert_eq!(b[(82 * WIDTH + 90) * 4 + 3], 0);
}
#[test]
fn cache_glints_rise_from_the_actual_opened_cache() {
    let b = effect(CueKind::Cache, 0.3, V2::ZERO);
    assert!(b.chunks_exact(4).any(|p| p[3] > 0));
    for y in 91..HEIGHT {
        assert!(
            b[y * WIDTH * 4..(y + 1) * WIDTH * 4]
                .iter()
                .all(|v| *v == 0)
        );
    }
}
#[test]
fn seal_uses_a_bounded_eight_cluster_ellipse() {
    let b = effect(CueKind::Seal, 0.3, V2::ZERO);
    let n = b.chunks_exact(4).filter(|p| p[3] > 0).count();
    assert_eq!(n, 8);
}
#[test]
fn rest_has_two_green_updrafts_not_a_fake_blast() {
    let b = effect(CueKind::Rest, 0.4, V2::ZERO);
    assert!(b.chunks_exact(4).filter(|p| p[3] > 0).count() <= 8);
    assert!(b.chunks_exact(4).filter(|p| p[3] > 0).all(|p| p[1] > p[0]));
}
#[test]
fn expired_blast_and_all_other_cues_leave_no_black_cross() {
    for k in [
        CueKind::Cast,
        CueKind::Hit,
        CueKind::Damage,
        CueKind::Cache,
        CueKind::Seal,
        CueKind::Rest,
        CueKind::Blast,
    ] {
        let mut g = lab();
        let mut f = emberfield_sim::cave_feedback::Feedback::default();
        f.push(V2::new(90., 90.), k);
        f.cues[0].remaining = 0.;
        let mut b = vec![87; WIDTH * HEIGHT * 4];
        let mut p = Paint::new(&mut b);
        p.opacity = 91;
        assert!(effects77::cue(&mut p, &g, &f.cues[0], (0, 0)));
        assert_eq!(p.opacity, 91);
        assert!(b.iter().all(|v| *v == 87));
        g.tick += 1;
    }
}
#[test]
fn each_new_event_grammar_is_distinct() {
    let mut s = std::collections::BTreeSet::new();
    for k in [
        CueKind::Cast,
        CueKind::Hit,
        CueKind::Damage,
        CueKind::Cache,
        CueKind::Seal,
        CueKind::Rest,
        CueKind::Blast,
    ] {
        s.insert(effect(k, 0.2, V2::new(1., 0.)));
    }
    assert_eq!(s.len(), 7);
}
#[test]
fn effect_branches_respect_terrain_visibility_and_caller_opacity() {
    let mut g = lab();
    g.field.rect(93, 70, 1, 40, Matter::Rock);
    let mut f = emberfield_sim::cave_feedback::Feedback::default();
    f.push_context(
        V2::new(90., 90.),
        CueKind::Cast,
        Matter::Air,
        V2::new(1., 0.),
    );
    let mut b = blank();
    let zero = vec![0; WIDTH * HEIGHT];
    let mut p = Paint::new(&mut b);
    p.visibility = Some(&zero);
    effects77::cue(&mut p, &g, &f.cues[0], (0, 0));
    assert!(b.iter().all(|v| *v == 0));
}
#[test]
fn real_landing_event_records_impact_before_vertical_velocity_is_zeroed() {
    let mut g = lab();
    g.pos = V2::new(90.5, 95.);
    g.grounded = false;
    g.vel = V2::new(0., 120.);
    g.field.rect(70, 104, 60, 4, Matter::Rock);
    g.step(Controls::default());
    let c = g
        .feedback
        .cues
        .iter()
        .find(|c| c.kind == CueKind::Land)
        .unwrap();
    assert_eq!(c.velocity.y, 120.);
    assert_eq!(c.medium, Some(Matter::Rock));
    assert_eq!(g.vel.y, 0.);
}
#[test]
fn cosmetic_collision_does_not_change_rock_cells_or_heat() {
    let mut g = lab();
    g.field.rect(104, 70, 1, 50, Matter::Rock);
    g.motes.push(cave::Mote {
        pos: V2::new(102.5, 90.5),
        vel: V2::new(180., 0.),
        life: 1.,
        kind: 1,
    });
    g.step(Controls::default());
    assert!(g.motes.is_empty());
    for y in 70..120 {
        assert_eq!(g.field.get(104, y), Matter::Rock);
        assert_eq!(g.field.heat_at(104, y), 0);
    }
}
