//! Synchronized prepared movement intervals, resolved through the real grid/projectile path.
use super::*;
fn scene(enemy_from: V2, enemy_to: V2, bolt_from: V2, velocity: V2, ttl: f32) -> Game {
    let mut g = Game::new(42, Balance::bundled().unwrap());
    g.player.shots = 0;
    g.spawn_enemy(0, enemy_to);
    let e = &mut g.enemies[0];
    e.prev = enemy_from;
    e.pos = enemy_to;
    e.radius = 1.0;
    e.hp = 10000.0;
    e.max_hp = 10000.0;
    e.speed = 0.0;
    g.bolts.push(Bolt {
        id: 90000,
        pos: bolt_from,
        prev: bolt_from,
        velocity,
        damage: 10.0,
        ttl,
    });
    g
}
fn resolve(g: &mut Game, existing: usize) {
    g.rebuild_grid();
    g.projectiles(existing);
}
fn hit(g: &Game) -> bool {
    g.enemies[0].hp < 10000.0
}
#[test]
fn crossing_enemy_and_shot_meet_between_both_endpoints() {
    let mut g = scene(
        V2::new(10.0, -12.0),
        V2::new(10.0, 12.0),
        V2::ZERO,
        V2::new(600.0, 0.0),
        1.0,
    );
    resolve(&mut g, 1);
    assert!(hit(&g));
    assert!(g.bolts.is_empty());
}
#[test]
fn parallel_enemy_behind_shot_cannot_be_hit_retroactively() {
    let mut g = scene(
        V2::new(-8.0, 0.0),
        V2::new(12.0, 0.0),
        V2::ZERO,
        V2::new(600.0, 0.0),
        1.0,
    );
    resolve(&mut g, 1);
    assert!(!hit(&g));
    assert_eq!(g.bolts.len(), 1);
}
#[test]
fn moving_enemy_cannot_be_hit_after_the_bolt_has_expired() {
    let mut g = scene(V2::new(20.0, 0.0), V2::ZERO, V2::ZERO, V2::ZERO, DT * 0.1);
    resolve(&mut g, 1);
    assert!(!hit(&g));
    assert!(g.bolts.is_empty());
}
#[test]
fn early_contact_before_expiry_is_not_lost_when_enemy_leaves() {
    let mut g = scene(V2::ZERO, V2::new(20.0, 0.0), V2::ZERO, V2::ZERO, DT * 0.1);
    resolve(&mut g, 1);
    assert!(hit(&g));
    assert!(g.bolts.is_empty());
}
#[test]
fn new_shot_does_not_hit_the_enemys_past_motion() {
    let mut g = scene(
        V2::ZERO,
        V2::new(20.0, 20.0),
        V2::new(10.0, 0.0),
        V2::new(0.0, 600.0),
        1.0,
    );
    resolve(&mut g, 0);
    assert!(!hit(&g));
    assert_eq!(g.bolts.len(), 1);
}
#[test]
fn new_shot_can_hit_current_enemy_position() {
    let mut g = scene(
        V2::new(20.0, 20.0),
        V2::new(10.0, 10.0),
        V2::new(10.0, 0.0),
        V2::new(0.0, 600.0),
        1.0,
    );
    resolve(&mut g, 0);
    assert!(hit(&g));
    assert!(g.bolts.is_empty());
}
#[test]
fn earliest_synchronized_contact_wins_not_nearest_end_position() {
    let mut g = scene(
        V2::new(2.0, 0.0),
        V2::new(100.0, 0.0),
        V2::ZERO,
        V2::new(600.0, 0.0),
        1.0,
    );
    g.spawn_enemy(0, V2::new(14.0, 0.0));
    let e = &mut g.enemies[1];
    e.pos = V2::new(14.0, 0.0);
    e.prev = e.pos;
    e.radius = 1.0;
    e.hp = 10000.0;
    resolve(&mut g, 1);
    assert!(hit(&g));
    assert_eq!(g.enemies[1].hp, 10000.0);
}
#[test]
fn broad_phase_keeps_an_enemy_that_left_the_old_68unit_margin() {
    let mut g = scene(V2::ZERO, V2::new(250.0, 0.0), V2::ZERO, V2::ZERO, 1.0);
    resolve(&mut g, 1);
    assert!(hit(&g));
}
#[test]
fn stationary_enemy_keeps_the_original_swept_hit() {
    let mut g = scene(
        V2::new(10.0, 0.0),
        V2::new(10.0, 0.0),
        V2::ZERO,
        V2::new(600.0, 0.0),
        1.0,
    );
    resolve(&mut g, 1);
    assert!(hit(&g));
}
#[test]
fn reset_prev_after_teleport_does_not_create_an_invisible_damage_trail() {
    let mut g = scene(
        V2::new(100.0, 0.0),
        V2::new(100.0, 0.0),
        V2::ZERO,
        V2::ZERO,
        1.0,
    );
    resolve(&mut g, 1);
    assert!(!hit(&g));
}
#[test]
fn expired_prefix_does_not_turn_a_new_shot_into_an_existing_shot() {
    let mut g = scene(
        V2::ZERO,
        V2::new(20.0, 20.0),
        V2::new(200.0, 200.0),
        V2::ZERO,
        0.0,
    );
    g.bolts.push(Bolt {
        id: 90001,
        pos: V2::new(10.0, 0.0),
        prev: V2::new(10.0, 0.0),
        velocity: V2::new(0.0, 600.0),
        damage: 10.0,
        ttl: 1.0,
    });
    resolve(&mut g, 1);
    assert!(!hit(&g));
    assert_eq!(g.bolts.len(), 1);
    assert_eq!(g.bolts[0].id, 90001);
}

#[test]
fn exact_time_ties_prefer_stable_enemy_id_not_vector_order() {
    for reverse in [false, true] {
        let mut g = scene(
            V2::new(10.0, 0.0),
            V2::new(10.0, 0.0),
            V2::ZERO,
            V2::new(600.0, 0.0),
            1.0,
        );
        g.spawn_enemy(0, V2::new(10.0, 0.0));
        let e = &mut g.enemies[1];
        e.pos = V2::new(10.0, 0.0);
        e.prev = e.pos;
        e.radius = 1.0;
        e.hp = 10000.0;
        let id = g.enemies[0].id;
        if reverse {
            g.enemies.reverse();
        }
        resolve(&mut g, 1);
        assert!(g.enemies.iter().find(|e| e.id == id).unwrap().hp < 10000.0);
        assert_eq!(g.enemies.iter().filter(|e| e.hp < 10000.0).count(), 1);
    }
}
#[test]
fn relative_kernel_agrees_with_independent_f64_time_sampling() {
    let mut checked = 0;
    for n in 0..2048 {
        let a = n as f32 * 0.371;
        let enemy_from = V2::new((n % 17) as f32 * 3.0 - 24.0, (n % 23) as f32 * 2.0 - 22.0);
        let enemy_to = enemy_from + V2::new(a.cos(), a.sin()) * 21.0;
        let from = V2::new(-10.0, 7.0);
        let to = from + V2::new((a * 0.7).cos(), (a * 0.7).sin()) * 23.0;
        let ratio = [0.05, 0.25, 0.5, 1.0][n % 4];
        let end = enemy_from + (enemy_to - enemy_from) * ratio;
        let bolt_to = from + (to - from) * ratio;
        let mut min = f64::INFINITY;
        let mut first = None;
        for k in 0..=4096 {
            let t = k as f64 / 4096.0;
            let x = f64::from(from.x - enemy_from.x)
                + f64::from((bolt_to.x - from.x) - (end.x - enemy_from.x)) * t;
            let y = f64::from(from.y - enemy_from.y)
                + f64::from((bolt_to.y - from.y) - (end.y - enemy_from.y)) * t;
            let d = x * x + y * y;
            min = min.min(d);
            if d <= 25.0 && first.is_none() {
                first = Some(t);
            }
        }
        if (min - 25.0).abs() < 0.01 {
            continue;
        }
        let actual = math::first_circle_intersection(from - enemy_from, bolt_to - end, 5.0);
        assert_eq!(actual.is_some(), min < 25.0, "case{n}");
        if let (Some(actual), Some(expected)) = (actual, first) {
            assert!(
                (f64::from(actual) - expected).abs() < 0.0005,
                "case{n}:{actual}/{expected}"
            );
        }
        checked += 1;
    }
    assert!(checked >= 2000);
}

#[test]
fn kernel_handles_tangent_zero_length_and_subpixel_entry() {
    assert_eq!(
        math::first_circle_intersection(V2::new(0.0, 5.0), V2::new(0.0, 5.0), 5.0),
        Some(0.0)
    );
    assert_eq!(
        math::first_circle_intersection(V2::new(0.0, 6.0), V2::new(0.0, 6.0), 5.0),
        None
    );
    let tangent =
        math::first_circle_intersection(V2::new(-10.0, 5.0), V2::new(10.0, 5.0), 5.0).unwrap();
    assert!((tangent - 0.5).abs() < 0.00001);
    assert!(
        math::first_circle_intersection(V2::new(5.000001, 0.0), V2::new(4.999999, 0.0), 5.0)
            .is_some()
    );
}
#[test]
fn real_grid_victim_matches_independent_f64_exhaustive_search() {
    for case in 0..512 {
        let mut g = Game::new(42, Balance::bundled().unwrap());
        for n in 0..32 {
            let a = (case * 73 + n * 131) as f32 * 0.017;
            let start = V2::new(a.cos() * ((n * 17 % 250) as f32), (a * 1.7).sin() * 220.0);
            let end = start + V2::new((a * 0.7).cos(), (a * 1.3).sin()) * 80.0;
            g.spawn_enemy(0, end);
            let e = g.enemies.last_mut().unwrap();
            e.prev = start;
            e.pos = end;
            e.radius = [1.0, 10.0, 13.0, 30.0][n % 4];
            e.hp = 10000.0;
        }
        let a = case as f32 * 0.71;
        let from = V2::new(a.cos() * 90.0, a.sin() * 90.0);
        let velocity = V2::new((a * 0.3).cos(), (a * 0.7).sin()) * 6000.0;
        let ttl = [0.0, DT * 0.1, DT * 0.5, 1.0][case % 4];
        let live = ttl.min(DT);
        let to = from + velocity * live;
        let existing = case % 3 != 0;
        let mut expected: Option<(f64, u64)> = None;
        if ttl > 0.0 {
            for e in &g.enemies {
                let start = if existing { e.prev } else { e.pos };
                let end = start + (e.pos - start) * (live / DT);
                let x = f64::from(from.x - start.x);
                let y = f64::from(from.y - start.y);
                let dx = f64::from((to.x - from.x) - (end.x - start.x));
                let dy = f64::from((to.y - from.y) - (end.y - start.y));
                let r = f64::from(e.radius + 4.0);
                let c = x * x + y * y - r * r;
                let a = dx * dx + dy * dy;
                let b = x * dx + y * dy;
                let time = if c <= 0.0 {
                    Some(0.0)
                } else if a == 0.0 || b >= 0.0 || b * b - a * c < 0.0 {
                    None
                } else {
                    let t = (-b - (b * b - a * c).sqrt()) / a;
                    (0.0..=1.0).contains(&t).then_some(t)
                };
                if let Some(t) = time
                    && expected.is_none_or(|(best, id)| t < best || (t == best && e.id < id))
                {
                    expected = Some((t, e.id));
                }
            }
        }
        g.bolts.push(Bolt {
            id: 90000,
            pos: from,
            prev: from,
            velocity,
            damage: 10.0,
            ttl,
        });
        resolve(&mut g, usize::from(existing));
        let hit: Vec<_> = g
            .enemies
            .iter()
            .filter(|e| e.hp < 10000.0)
            .map(|e| e.id)
            .collect();
        assert_eq!(
            hit,
            expected.map(|(_, id)| vec![id]).unwrap_or_default(),
            "case{case}"
        );
    }
}
