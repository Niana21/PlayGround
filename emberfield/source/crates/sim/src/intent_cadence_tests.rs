use super::*;
fn quiet(kind: usize) -> Game {
    let mut g = Game::new(41, Balance::bundled().unwrap());
    g.balance.boss_at = 10000.0;
    g.balance.spawn_interval = 10000.0;
    g.player.shots = 0;
    g.player.invuln = 10000.0;
    g.spawn_enemy(kind, V2::new(400.0, 0.0));
    g.balance.max_enemies = 1;
    let e = &mut g.enemies[0];
    e.speed = 0.0;
    e.hp = 100000.0;
    e.max_hp = e.hp;
    e.attack_clock = -5.0;
    g
}
#[test]
fn overdue_archer_must_begin_a_full_warning() {
    let mut g = quiet(5);
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty());
    assert!(g.enemies[0].windup >= 0.54);
}
#[test]
fn overdue_fan_caster_must_begin_a_full_warning() {
    let mut g = quiet(13);
    g.tick(V2::ZERO);
    assert!(g.hazards.is_empty());
    assert!(g.enemies[0].windup >= 0.69);
}
#[test]
fn overdue_summoner_must_begin_a_full_warning() {
    let mut g = quiet(9);
    g.tick(V2::ZERO);
    assert!(g.summons.is_empty());
    assert!(g.enemies[0].windup >= 0.89);
}
#[test]
fn ranged_warning_locks_the_shot_direction() {
    for kind in [5, 13] {
        let mut g = quiet(kind);
        g.enemies[0].attack_clock = 0.4;
        g.tick(V2::ZERO);
        assert!(g.enemies[0].windup > 0.0);
        g.player.pos = V2::new(0.0, 220.0);
        g.player.prev = g.player.pos;
        for _ in 0..40 {
            g.tick(V2::ZERO);
            if !g.hazards.is_empty() {
                break;
            }
        }
        assert!(!g.hazards.is_empty());
        let h = &g.hazards[g.hazards.len() / 2];
        assert!(
            h.velocity.x < 0.0 && h.velocity.y.abs() < 0.01,
            "kind{kind}: {:?}",
            h.velocity
        );
    }
}
#[test]
fn nova_haste_reduces_actual_recast_time() {
    let mut g = quiet(0);
    g.player.nova = 1;
    g.player.haste = 2.25;
    g.nova_clock = 0.0;
    g.area_weapons();
    assert!(
        (g.nova_clock - (3.5 / 1.5 - DT)).abs() < 0.001,
        "{}",
        g.nova_clock
    );
}
#[test]
fn nova_cadence_carries_fractional_tick_remainder() {
    let mut g = quiet(0);
    g.player.nova = 1;
    g.nova_clock = 0.005;
    g.area_weapons();
    assert!(
        (g.nova_clock - (3.5 + 0.005 - DT)).abs() < 0.001,
        "{}",
        g.nova_clock
    );
}

#[test]
fn all_regional_ranged_species_get_full_warnings() {
    for kind in [5, 9, 13, 19, 21, 27, 31] {
        let mut g = quiet(kind);
        g.tick(V2::ZERO);
        assert!(g.hazards.is_empty());
        assert_eq!(g.enemies[0].windup, intent::duration(kind).unwrap());
    }
}
#[test]
fn leaving_range_cancels_and_reentry_restarts_a_full_warning() {
    for kind in [5, 9, 13] {
        let mut e = quiet(kind).enemies.remove(0);
        let d = V2::new(-1.0, 0.0);
        let full = intent::duration(kind).unwrap();
        assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        for _ in 0..4 {
            assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        }
        assert!(e.windup < full);
        assert!(!intent::ranged(&mut e, d, false, true, 3.0));
        assert_eq!(e.windup, 0.0);
        for _ in 0..120 {
            e.attack_clock -= DT;
            assert!(!intent::ranged(&mut e, d, false, true, 3.0));
        }
        e.attack_clock -= DT;
        assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        assert_eq!(e.windup, full);
    }
}
#[test]
fn capacity_recovery_requires_new_preparation_not_instant_shot() {
    for kind in [5, 9, 13] {
        let mut e = quiet(kind).enemies.remove(0);
        let d = V2::new(-1.0, 0.0);
        assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        e.windup = DT;
        assert!(!intent::ranged(&mut e, d, true, false, 3.0));
        assert_eq!(e.windup, 0.0);
        assert_eq!(e.action_left, 0.0);
        e.attack_clock -= DT;
        assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        assert_eq!(e.windup, intent::duration(kind).unwrap());
    }
}
#[test]
fn ranged_preparation_releases_only_after_complete_fixed_step_warning() {
    for kind in [5, 9, 13] {
        let mut e = quiet(kind).enemies.remove(0);
        let d = V2::new(-1.0, 0.0);
        assert!(!intent::ranged(&mut e, d, true, true, 3.0));
        let mut ticks = 0;
        while !intent::ranged(&mut e, V2::new(0.0, 1.0), true, true, 3.0) {
            ticks += 1;
            assert!(ticks < 40);
        }
        ticks += 1;
        let elapsed = ticks as f32 * DT;
        assert!(elapsed + 1e-5 >= intent::duration(kind).unwrap());
        assert!(elapsed < intent::duration(kind).unwrap() + DT + 1e-5);
        assert_eq!(e.dash_dir, d);
        assert_eq!(e.windup, 0.0);
        assert_eq!(e.attack_clock, 3.0);
        assert_eq!(e.action_left, 0.18);
    }
}
#[test]
fn time_stop_and_choice_do_not_consume_ranged_warnings() {
    let mut g = quiet(13);
    g.tick(V2::ZERO);
    let w = g.enemies[0].windup;
    g.time_stop = 3.0;
    for _ in 0..30 {
        g.tick(V2::ZERO);
        assert_eq!(g.enemies[0].windup, w);
    }
    g.phase = Phase::Choosing;
    g.time_stop = 0.0;
    for _ in 0..30 {
        g.tick(V2::ZERO);
        assert_eq!(g.enemies[0].windup, w);
    }
}
#[test]
fn cadence_has_no_idle_debt_and_never_queues_catchup() {
    for old in [-1000.0, -3.0, 0.0, DT] {
        let next = weapon_timing::rearm(old, 0.65);
        assert_eq!(next, 0.65);
    }
    assert!((weapon_timing::rearm(-0.01, 0.65) - 0.64).abs() < 1e-6);
}
#[test]
fn carried_cadence_stays_within_one_tick_of_ideal_over_five_minutes() {
    for period in [
        0.65,
        0.5 / 1.75,
        2.1 / 1.75_f32.sqrt(),
        2.8 / 1.75_f32.sqrt(),
        3.5,
        1.7 / 1.75_f32.sqrt(),
        3.2,
        2.2 / 1.75_f32.sqrt(),
    ] {
        let mut clock = period;
        let mut casts = 0;
        for _ in 0..9000 {
            clock -= DT;
            if clock <= 0.0 {
                casts += 1;
                clock = weapon_timing::rearm(clock, period);
            }
        }
        assert!(
            (casts as f32 - 300.0 / period).abs() <= 1.01,
            "period{period} casts{casts}"
        );
    }
}
#[test]
fn weapon_periods_match_all_evolutions_and_haste_levels() {
    for haste in [1.0, 1.15, 1.75, 2.25] {
        for evolved in [false, true] {
            let mut g = quiet(0);
            g.player.haste = haste;
            g.evolutions = [evolved; 6];
            for (u, base) in [
                (Upgrade::Nova, if evolved { 1.7 } else { 3.5 }),
                (Upgrade::Flame, if evolved { 2.1 } else { 2.8 }),
                (Upgrade::Frost, if evolved { 2.2 } else { 3.2 }),
                (Upgrade::Lightning, 2.1),
            ] {
                assert!((g.weapon_period(u).unwrap() - base / haste.sqrt()).abs() < 1e-6);
            }
            assert!(g.weapon_period(Upgrade::Orbit).is_none());
        }
    }
}
#[test]
fn pulse_rank_previews_are_monotone_pure_and_match_casts() {
    let mut g = quiet(0);
    g.player.damage = 1.8;
    for u in [Upgrade::Nova, Upgrade::Frost, Upgrade::Flame] {
        let mut last = g.pulse_profile(u, 0).unwrap();
        for rank in 1..=5 {
            let p = g.pulse_profile(u, rank).unwrap();
            assert!(p.damage > last.damage && p.radius > last.radius);
            last = p;
        }
        assert_eq!(g.pulse_profile(u, 99), Some(last));
    }
    assert_eq!(g.player.nova, 0);
    assert_eq!(g.ticks, 0);
    g.player.nova = 3;
    g.nova_clock = 0.0;
    let p = g.pulse_profile(Upgrade::Nova, 3).unwrap();
    g.area_weapons();
    assert_eq!(g.flashes[0].radius, p.radius);
    assert_eq!(g.nova_clock, p.period - DT);
    g.player.frost = 4;
    assert_eq!(
        g.frost_radius(),
        g.pulse_profile(Upgrade::Frost, 4).unwrap().radius
    );
}
#[test]
fn incursion_warning_sides_match_all_five_events_in_all_biomes() {
    for biome in world::Biome::ALL {
        let mut g = Game::in_biome(41, Balance::bundled().unwrap(), biome);
        for i in 0..director::EVENT_COUNT {
            let expected = director::Incursion::at(biome, i).unwrap();
            g.elapsed = expected.starts_at - 3.0;
            let (event, left) = g.incursion().unwrap();
            assert_eq!(event, expected);
            assert_eq!(left, 3.0);
            for n in 0..event.total {
                assert!(event.side_for(n) < 4 && event.lane(n).abs() < 0.75);
            }
            g.elapsed = expected.starts_at + 3.1;
            assert!(g.incursion().is_none());
        }
    }
}

#[test]
fn empty_flame_search_does_not_spend_the_next_cast() {
    let mut g = quiet(0);
    g.enemies.clear();
    g.rebuild_grid();
    g.player.flame = 1;
    g.flame_clock = 0.0;
    g.arsenal_tick();
    assert!(g.zones.is_empty());
    assert!(g.flame_clock <= 0.0);
}
#[test]
fn empty_lightning_search_does_not_spend_the_next_cast() {
    let mut g = quiet(0);
    g.enemies.clear();
    g.rebuild_grid();
    g.player.lightning = 1;
    g.lightning_clock = 0.0;
    g.arsenal_tick();
    assert!(g.arcs.is_empty());
    assert!(g.lightning_clock <= 0.0);
}
#[test]
fn late_incursions_deepen_local_ecology_without_larger_spawn_bursts() {
    for b in world::Biome::ALL {
        for i in 0..5 {
            let e = director::Incursion::at(b, i).unwrap();
            let species = stage::species(b);
            let specialist = (0..e.total)
                .filter(|&n| e.enemy_kind(b, n) == species[1])
                .count();
            assert_eq!(specialist, [2, 3, 5, 10, 12][i]);
            assert!(e.total / 4 <= director::MAX_REFILL);
            for n in 0..e.total {
                assert!(species.contains(&e.enemy_kind(b, n)));
            }
        }
    }
}
