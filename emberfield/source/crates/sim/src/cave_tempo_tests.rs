use super::*;
fn arena() -> Cave {
    let mut c = Cave::new(43);
    c.field = Field::empty();
    // Isolated laboratory: do not retain plants from the generated surface.
    c.flora = Default::default();
    c.field.rect(10, 159, 870, 4, Matter::Bedrock);
    c.pos = V2::new(100., 150.);
    c.vel = V2::ZERO;
    c.foes.clear();
    c
}
fn enemy(kind: u8) -> Foe {
    Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: V2::new(100., 100.),
        origin: V2::new(100., 100.),
        hp: 18.,
        cooldown: 1.,
        phase: 0.,
        kind,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(100., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
#[test]
fn hero_covers_a_clear_room_in_under_two_seconds() {
    let mut c = arena();
    for _ in 0..60 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    assert!(c.pos.x > 230. && c.pos.x < 237., "{:?}", c.pos);
}
#[test]
fn hero_reaches_commanded_speed_without_long_ramp() {
    let mut c = arena();
    for _ in 0..3 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    assert!(c.vel.x > 65.);
    assert!(c.vel.x <= tempo::WALK);
}
#[test]
fn releasing_movement_brakes_without_gliding_for_seconds() {
    let mut c = arena();
    for _ in 0..8 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    let x = c.pos.x;
    for _ in 0..6 {
        c.step(Controls::default());
    }
    assert!(c.vel.x.abs() < 0.2);
    assert!(c.pos.x - x < 2.);
}
#[test]
fn reversing_input_crosses_zero_on_first_tick() {
    let mut c = arena();
    for _ in 0..8 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    c.step(Controls {
        axis: -1.,
        ..Default::default()
    });
    assert!(c.vel.x < 0.);
}
#[test]
fn faster_running_cannot_tunnel_a_one_cell_wall() {
    let mut c = arena();
    c.field.rect(130, 100, 1, 59, Matter::Bedrock);
    for _ in 0..60 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
        assert!(!c.blocked(c.pos));
    }
    assert!(c.pos.x < 127.);
}
#[test]
fn fast_fall_stops_on_a_one_cell_floor() {
    let mut c = arena();
    c.pos = V2::new(100., 100.);
    c.vel.y = tempo::FALL;
    for _ in 0..30 {
        c.step(Controls::default());
        assert!(!c.blocked(c.pos));
    }
    assert!(c.grounded && c.pos.y < 152.);
}
#[test]
fn flight_has_higher_speed_without_faster_fuel_drain() {
    let mut c = arena();
    c.pos.y = 140.;
    for _ in 0..30 {
        c.step(Controls {
            thrust: true,
            ..Default::default()
        });
    }
    assert!(c.pos.y < 92., "{:?}", c.pos);
    assert!(c.fuel >= 59.9 && c.fuel <= 60.1);
    assert_eq!(c.vel.y, -tempo::FLIGHT);
}
#[test]
fn ceiling_still_stops_faster_flight() {
    let mut c = arena();
    c.field.rect(90, 100, 30, 1, Matter::Bedrock);
    for _ in 0..60 {
        c.step(Controls {
            thrust: true,
            ..Default::default()
        });
        assert!(!c.blocked(c.pos));
    }
    assert!(c.pos.y >= 106.);
}
#[test]
fn enemy_clear_space_speed_matches_tuning_instead_of_waypoint_cap() {
    let f = Field::empty();
    for kind in [0, 1] {
        let mut a = enemy(kind);
        for _ in 0..30 {
            ecology::steer(&f, &mut a, V2::new(400., 100.));
        }
        let distance = a.pos.x - 100.;
        assert!(
            (distance - tempo::foe_speed(kind)).abs() < 0.02,
            "kind{kind} distance{distance}"
        );
    }
}
#[test]
fn clear_pursuer_has_no_idle_frames_between_waypoints() {
    let f = Field::empty();
    let mut a = enemy(0);
    for _ in 0..60 {
        let before = a.pos;
        ecology::steer(&f, &mut a, V2::new(400., 100.));
        assert!((a.pos - before).length() > 0.79);
    }
}
#[test]
fn shooter_hold_cancels_an_old_approach_immediately() {
    let f = Field::empty();
    let mut a = enemy(1);
    ecology::steer(&f, &mut a, V2::new(400., 100.));
    let before = a.pos;
    ecology::steer(&f, &mut a, before);
    assert_eq!(a.pos, before);
}
#[test]
fn newly_blocked_path_rethinks_without_waiting_out_cached_timer() {
    let mut f = Field::empty();
    let mut a = enemy(0);
    ecology::steer(&f, &mut a, V2::new(400., 100.));
    let x = (a.pos.x + 3.).floor() as i32;
    f.rect(x, 94, 1, 13, Matter::Rock);
    ecology::steer(&f, &mut a, V2::new(400., 100.));
    assert_eq!(a.rethink, 0.);
}
#[test]
fn initial_shot_delay_is_bounded_for_late_spawn_indices() {
    for i in 0..10000 {
        let t = tempo::first_shot_delay(i);
        assert!((0.59..=1.15).contains(&t));
    }
    let c = Cave::new(43);
    assert!(c.foes.iter().all(|f| f.cooldown <= 1.15));
}
#[test]
fn faster_npc_remains_outside_obstacles_and_fire() {
    for m in [Matter::Rock, Matter::Fire] {
        let mut f = Field::empty();
        f.rect(108, 94, 2, 13, m);
        let mut a = enemy(0);
        for _ in 0..300 {
            ecology::steer(&f, &mut a, V2::new(125., 100.));
            assert!(!ecology::blocked(&f, a.pos));
            assert_eq!(ecology::risk(&f, a.pos), 0);
        }
        assert!((a.pos - V2::new(125., 100.)).length() < 3.);
    }
}
#[test]
fn standalone_flame_consumes_its_shortened_finite_life() {
    let mut f = Field::empty();
    f.rect(99, 99, 3, 3, Matter::Bedrock);
    f.put(100, 100, Matter::Fire);
    for _ in 0..tempo::FIRE_LIFE - 1 {
        f.tick(V2::new(100., 100.));
        assert_eq!(f.get(100, 100), Matter::Fire);
    }
    f.tick(V2::new(100., 100.));
    assert_eq!(f.get(100, 100), Matter::Smoke);
}
#[test]
fn default_fuel_budget_is_shorter_not_replenished_during_burn() {
    for (m, fuel) in [
        (Matter::Wood, tempo::WOOD_FUEL),
        (Matter::Oil, tempo::OIL_FUEL),
    ] {
        let mut f = Field::empty();
        f.rect(99, 99, 3, 3, Matter::Bedrock);
        f.put(100, 100, m);
        assert_eq!(f.cells[100 * W + 100].fuel, fuel);
        f.ignite(100, 100);
        for _ in 0..fuel {
            f.tick(V2::new(100., 100.));
        }
        assert_eq!(f.get(100, 100), Matter::Smoke);
        assert!(!f.ignite(100, 100));
    }
}
#[test]
fn oil_and_wood_still_have_distinct_burn_durations() {
    let mut f = Field::empty();
    f.put(100, 100, Matter::Wood);
    f.put(110, 100, Matter::Oil);
    f.put(120, 100, Matter::Fire);
    let wood = f.cells[100 * W + 100].fuel;
    let oil = f.cells[100 * W + 110].fuel;
    let fire = f.cells[100 * W + 120].life;
    assert!(wood > oil && oil > fire);
    assert!(wood < 120 && oil < 75);
}

#[test]
fn smoke_dissipates_without_turning_into_water() {
    let mut f = Field::empty();
    f.rect(99, 99, 3, 3, Matter::Bedrock);
    f.put(100, 100, Matter::Smoke);
    for _ in 0..tempo::SMOKE_LIFE {
        f.tick(V2::new(100., 100.));
    }
    assert_eq!(f.get(100, 100), Matter::Air);
}
#[test]
fn steam_did_not_gain_a_new_age_based_disappearance() {
    let mut f = Field::empty();
    f.rect(99, 99, 3, 3, Matter::Bedrock);
    f.put(100, 100, Matter::Steam);
    f.cells[100 * W + 100].life = 1;
    for _ in 0..tempo::SMOKE_LIFE {
        f.tick(V2::new(100., 100.));
    }
    assert_eq!(f.get(100, 100), Matter::Steam);
}
#[test]
fn dry_afterburn_ends_in_under_one_and_a_half_seconds() {
    let mut c = arena();
    c.burning = tempo::DRY_BURN;
    for _ in 0..43 {
        c.step(Controls::default());
    }
    assert_eq!(c.burning, 0.);
    assert_eq!(c.outcome, Outcome::Playing);
}
#[test]
fn oil_afterburn_is_longer_but_no_longer_five_seconds() {
    let mut c = arena();
    c.oil_coat = 1.;
    c.burning = tempo::OILY_BURN;
    for _ in 0..110 {
        c.step(Controls::default());
    }
    assert_eq!(c.burning, 0.);
}
#[test]
fn water_still_extinguishes_immediately_at_the_new_tempo() {
    let mut c = arena();
    c.burning = tempo::OILY_BURN;
    c.oil_coat = 1.;
    c.field.rect(95, 142, 12, 17, Matter::Water);
    c.step(Controls::default());
    assert_eq!(c.burning, 0.);
    assert!(c.wetness > 0.9);
}
#[test]
fn bomb_fuse_does_not_speed_up_with_hero_movement() {
    let mut c = arena();
    c.shots.push(Shot {
        pos: V2::new(200., 120.),
        vel: V2::ZERO,
        life: 1.45,
        kind: 2,
        hostile: false,
        damage: 32.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    for _ in 0..42 {
        c.step(Controls {
            axis: 1.,
            ..Default::default()
        });
    }
    assert_eq!(c.shots.len(), 1);
    for _ in 0..3 {
        c.step(Controls::default());
    }
    assert!(c.shots.is_empty());
}
