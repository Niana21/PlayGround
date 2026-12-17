//! Relative-motion regressions. Coordinates are deterministic prepared states,
//! not wall-clock/render fixtures. Full-tick integration is in tests/hostile_motion.rs.
use super::*;
fn scene(start: V2, end: V2, shot: V2, velocity: V2, ttl: f32) -> Game {
    let mut g = Game::new(42, Balance::bundled().unwrap());
    g.player.prev = start;
    g.player.pos = end;
    g.hazards.push(Hazard {
        id: 9000,
        pos: shot,
        prev: shot,
        velocity,
        damage: 20.0,
        ttl,
    });
    g
}
fn resolve(g: &mut Game, existing: usize) {
    g.enemy_projectiles(existing);
}
#[test]
fn crossing_a_live_shot_between_endpoints_hits() {
    let mut g = scene(
        V2::new(-10.0, 14.0),
        V2::new(11.666667, 14.0),
        V2::ZERO,
        V2::ZERO,
        1.0,
    );
    resolve(&mut g, 1);
    assert!(
        g.player.hp < g.player.max_hp,
        "moving player crossed the live collision circle"
    );
    assert!(g.hazards.is_empty());
}
#[test]
fn parallel_motion_cannot_backdate_a_hit_to_the_shots_start() {
    let delta = V2::new(650.0 * DT, 0.0);
    let mut g = scene(
        V2::ZERO,
        delta,
        V2::new(20.0, 10.0),
        V2::new(650.0, 0.0),
        1.0,
    );
    resolve(&mut g, 1);
    assert_eq!(
        g.player.hp, g.player.max_hp,
        "separation was constant and greater than radius"
    );
    assert_eq!(g.hazards.len(), 1);
}
#[test]
fn expired_midstep_shot_cannot_hit_later_player_motion() {
    let mut g = scene(
        V2::ZERO,
        V2::new(650.0 * DT, 0.0),
        V2::new(20.0, 0.0),
        V2::ZERO,
        DT * 0.1,
    );
    resolve(&mut g, 1);
    assert_eq!(
        g.player.hp, g.player.max_hp,
        "player only approached after expiry"
    );
    assert!(g.hazards.is_empty());
}
#[test]
fn early_crossing_before_expiry_is_not_lost() {
    let mut g = scene(
        V2::ZERO,
        V2::new(650.0 * DT, 0.0),
        V2::new(0.0, 14.0),
        V2::ZERO,
        DT * 0.1,
    );
    resolve(&mut g, 1);
    assert!(g.player.hp < g.player.max_hp);
}
#[test]
fn newly_spawned_shot_does_not_reach_back_along_player_path() {
    let mut g = scene(
        V2::new(-20.0, 0.0),
        V2::new(20.0, 0.0),
        V2::ZERO,
        V2::ZERO,
        1.0,
    );
    resolve(&mut g, 0);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
}
#[test]
fn stationary_player_keeps_existing_swept_hit() {
    let mut g = scene(
        V2::ZERO,
        V2::ZERO,
        V2::new(-60.0, 0.0),
        V2::new(3600.0, 0.0),
        1.0,
    );
    resolve(&mut g, 1);
    assert!(g.player.hp < g.player.max_hp);
}
#[test]
fn freeze_does_not_age_or_hit_even_when_player_crosses() {
    let mut g = scene(
        V2::new(-20.0, 0.0),
        V2::new(20.0, 0.0),
        V2::ZERO,
        V2::new(30.0, 0.0),
        1.0,
    );
    g.time_stop = 1.0;
    resolve(&mut g, 1);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards[0].ttl, 1.0);
    assert_eq!(g.hazards[0].pos, V2::ZERO);
}
#[test]
fn invulnerability_absorbs_shot_without_damage() {
    let mut g = scene(V2::ZERO, V2::ZERO, V2::ZERO, V2::ZERO, 1.0);
    g.player.invuln = 1.0;
    resolve(&mut g, 1);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert!(g.hazards.is_empty());
}
#[test]
fn removing_expired_prefix_does_not_backdate_a_new_shot() {
    let mut g = scene(
        V2::new(-20.0, 0.0),
        V2::new(20.0, 0.0),
        V2::ZERO,
        V2::ZERO,
        0.0,
    );
    g.hazards.push(Hazard {
        id: 9001,
        pos: V2::ZERO,
        prev: V2::ZERO,
        velocity: V2::ZERO,
        damage: 20.0,
        ttl: 1.0,
    });
    resolve(&mut g, 1);
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards.len(), 1);
    assert_eq!(g.hazards[0].id, 9001);
}
#[test]
fn new_shot_still_hits_the_current_player_position() {
    let mut g = scene(
        V2::new(-40.0, 0.0),
        V2::ZERO,
        V2::new(-20.0, 0.0),
        V2::new(600.0, 0.0),
        1.0,
    );
    resolve(&mut g, 0);
    assert!(g.player.hp < g.player.max_hp);
}
#[test]
fn choosing_cannot_mutate_the_projectile_or_player() {
    let mut g = scene(V2::ZERO, V2::ZERO, V2::ZERO, V2::new(100.0, 0.0), 1.0);
    g.phase = Phase::Choosing;
    for _ in 0..100 {
        g.tick(V2::ZERO);
    }
    assert_eq!(g.player.hp, g.player.max_hp);
    assert_eq!(g.hazards[0].ttl, 1.0);
    assert_eq!(g.hazards[0].pos, V2::ZERO);
    assert_eq!(g.ticks, 0);
}
#[test]
fn combined_live_shots_keep_strongest_hit_and_one_iframe() {
    let mut g = scene(V2::ZERO, V2::ZERO, V2::ZERO, V2::ZERO, 1.0);
    g.hazards.push(Hazard {
        id: 9001,
        pos: V2::ZERO,
        prev: V2::ZERO,
        velocity: V2::ZERO,
        damage: 35.0,
        ttl: 1.0,
    });
    resolve(&mut g, 2);
    assert_eq!(g.player.hp, g.player.max_hp - 35.0);
    assert_eq!(g.player.invuln, 0.65);
    assert!(g.hazards.is_empty());
}
#[test]
fn relative_sweep_matches_dense_independent_f64_time_samples() {
    let mut checked = 0;
    for n in 0..1024 {
        let start = V2::new(-7.0, 3.0);
        let a = n as f32 * 0.37;
        let end = start + V2::new(a.cos(), a.sin()) * (650.0 * DT);
        let shot = V2::new((n % 17) as f32 * 4.0 - 32.0, (n % 23) as f32 * 3.0 - 30.0);
        let velocity = V2::new(
            ((n * 13) % 31) as f32 * 70.0 - 1000.0,
            ((n * 7) % 29) as f32 * 70.0 - 900.0,
        );
        let ttl = DT * [0.05, 0.1, 0.5, 1.0, 2.0][n % 5];
        let duration = f64::from(ttl.min(DT));
        let mut nearest = f64::INFINITY;
        for sample in 0..=1024 {
            let t = duration * f64::from(sample) / 1024.0;
            let px = f64::from(start.x) + f64::from(end.x - start.x) * t / f64::from(DT);
            let py = f64::from(start.y) + f64::from(end.y - start.y) * t / f64::from(DT);
            let x = f64::from(shot.x) + f64::from(velocity.x) * t - px;
            let y = f64::from(shot.y) + f64::from(velocity.y) * t - py;
            nearest = nearest.min(x * x + y * y);
        }
        // Sampling is an independent finite oracle, not an exact boundary proof.
        if (nearest.sqrt() - 15.0).abs() < 0.05 {
            continue;
        }
        let mut g = scene(start, end, shot, velocity, ttl);
        resolve(&mut g, 1);
        assert_eq!(
            g.player.hp < g.player.max_hp,
            nearest < 225.0,
            "case {n}, sampled distance {nearest}"
        );
        checked += 1;
    }
    assert!(
        checked >= 1000,
        "unexpectedly many ambiguous tangencies: {checked}"
    );
}
