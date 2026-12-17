//! Boundary/cadence regressions, not balance playtesting.
use emberfield_sim::{Balance, DT, Game, V2, arsenal::Zone, combat_stats::DamageSource, vows::Vow};
fn scene(age: f32, pulse: f32) -> Game {
    let mut b = Balance::bundled().unwrap();
    b.spawn_interval = 10000.0;
    b.boss_at = 10000.0;
    let mut g = Game::new(42, b);
    g.player.shots = 0;
    g.player.invuln = 10000.0;
    g.spawn_enemy(0, V2::new(64.0, 0.0));
    let e = &mut g.enemies[0];
    e.pos = V2::new(64.0, 0.0);
    e.prev = e.pos;
    e.hp = 100000.0;
    e.max_hp = e.hp;
    e.speed = 0.0;
    g.zones.push(Zone {
        id: 90001,
        pos: e.pos,
        age,
        pulse,
        radius: 60.0,
        damage: 1.0,
    });
    g
}
fn hits(g: &Game) -> u64 {
    g.combat_stats.sources[DamageSource::Flame.index()].hits
}
#[test]
fn an_expired_zone_cannot_deal_a_final_phantom_hit() {
    let mut g = scene(2.6, 0.0);
    g.tick(V2::ZERO);
    assert_eq!(hits(&g), 0);
    assert!(g.zones.is_empty());
}
#[test]
fn nearly_expired_zone_does_not_tick_beyond_its_live_fraction() {
    let mut g = scene(2.6 - DT * 0.1, DT * 0.5);
    g.tick(V2::ZERO);
    assert_eq!(hits(&g), 0);
    assert!(g.zones.is_empty());
}
#[test]
fn long_burning_zone_keeps_the_authored_point_three_five_second_cadence() {
    let mut g = scene(0.0, 0.0);
    g.evolutions[3] = true;
    g.apply_vows([Some(Vow::Cinders), None]).unwrap();
    for _ in 0..200 {
        g.tick(V2::ZERO);
    }
    assert_eq!(
        hits(&g),
        19,
        "events at0,.35,..,6.30; resetting each timer drops an intended pulse"
    );
}
#[test]
fn a_pulse_inside_the_last_live_fraction_is_not_lost() {
    let mut g = scene(2.6 - DT * 0.9, DT * 0.1);
    g.tick(V2::ZERO);
    assert_eq!(hits(&g), 1);
    assert!(g.zones.is_empty());
}
#[test]
fn a_pulse_exactly_at_expiry_is_outside_the_zone_lifetime() {
    let mut g = scene(2.6 - DT * 0.5, DT * 0.5);
    g.tick(V2::ZERO);
    assert_eq!(hits(&g), 0);
}
#[test]
fn cadence_matches_the_schedule_for_each_real_duration_and_vow() {
    for evolved in [false, true] {
        for vow in [None, Some(Vow::Cinders), Some(Vow::Rime)] {
            let mut g = scene(0.0, 0.0);
            g.evolutions[3] = evolved;
            g.apply_vows([vow, None]).unwrap();
            let duration = g.flame_duration();
            let mut expected_event = 0_u64;
            for _ in 0..210 {
                let before = hits(&g);
                g.tick(V2::ZERO);
                if hits(&g) > before {
                    let scheduled = expected_event as f32 * 0.35;
                    assert!(scheduled < duration);
                    assert!(
                        g.elapsed + 1e-5 >= scheduled && g.elapsed <= scheduled + DT + 1e-4,
                        "{evolved} {vow:?}:{} vs {scheduled}",
                        g.elapsed
                    );
                    expected_event += 1;
                }
            }
            let expected = ((duration - 1e-5) / 0.35).ceil() as u64;
            assert_eq!(hits(&g), expected, "{evolved} {vow:?}");
            assert!(g.zones.is_empty());
        }
    }
}
#[test]
fn menu_pause_does_not_age_fire_or_accumulate_pulses() {
    let mut g = scene(1.0, 0.2);
    g.phase = emberfield_sim::Phase::Choosing;
    for _ in 0..120 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.zones[0].age, 1.0);
    assert_eq!(g.zones[0].pulse, 0.2);
    assert_eq!(hits(&g), 0);
    g.phase = emberfield_sim::Phase::Running;
    for _ in 0..6 {
        g.tick(V2::ZERO);
    }
    assert_eq!(hits(&g), 1);
}
#[test]
fn overlapping_fields_keep_independent_schedules_and_damage_credit() {
    let mut g = scene(0.0, 0.0);
    let mut second = g.zones[0].clone();
    second.id += 1;
    second.pulse = 0.175;
    g.zones.push(second);
    for _ in 0..80 {
        g.tick(V2::ZERO);
    }
    assert_eq!(hits(&g), 15);
    assert_eq!(g.combat_stats.total_damage(), 15.0);
}
