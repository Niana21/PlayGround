//! Three additional bounded enemy behaviours. No terrain editing or teleport.
use super::*;
pub fn name(kind: u8) -> &'static str {
    match kind {
        0 => "ПЕЩЕРНЫЙ ОХОТНИК",
        1 => "БОЛОТНЫЙ СТРЕЛОК",
        2 => "СПОРОВИК",
        3 => "СЛАНЦЕВЫЙ РЫВОК",
        _ => "ОСКОЛОЧНЫЙ СТРАЖ",
    }
}
/// Heavy confirmed hit can cancel a windup; armour resists, 0.9s poise grace prevents stun-lock.
pub fn impact(foe: &mut Foe, damage: f32) {
    let threshold = if foe.kind == 4 { 20. } else { 12. };
    if damage.is_finite() && damage >= threshold && foe.poise_wait <= 0. {
        foe.stagger = 0.18;
        foe.poise_wait = 0.9;
        foe.warning = 0.;
        foe.cooldown = foe.cooldown.max(0.65);
    }
}
pub fn health(kind: u8) -> f32 {
    match kind {
        2 => 22.,
        3 => 16.,
        4 => 28.,
        _ => 18.,
    }
}
fn volley(foe: &Foe, shots: &mut Vec<Shot>) {
    let (count, spread, speed, damage, kind, life) = if foe.kind == 2 {
        (3, 0.27, 32., 6., 3, 3.5)
    } else {
        (2, 0.09, 66., 7., 4, 2.7)
    };
    if shots.len() + count > SHOT_CAP {
        return;
    }
    for i in 0..count {
        let a = (i as f32 - (count - 1) as f32 * 0.5) * spread;
        let d = foe.locked_aim;
        let dir = V2::new(d.x * a.cos() - d.y * a.sin(), d.x * a.sin() + d.y * a.cos());
        shots.push(Shot {
            pos: foe.pos,
            vel: dir * speed,
            damage,
            kind,
            life,
            hostile: true,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        });
    }
}
pub fn step(field: &Field, foe: &mut Foe, hero: V2, visible: bool, shots: &mut Vec<Shot>) {
    let shot_count = shots.len();
    let was_warning = foe.warning;
    step_inner(field, foe, hero, visible, shots);
    if shots.len() > shot_count || (was_warning > 0. && foe.warning < 0.) {
        foe.recovery = 0.24;
    }
}
fn step_inner(field: &Field, foe: &mut Foe, hero: V2, visible: bool, shots: &mut Vec<Shot>) {
    foe.cooldown = (foe.cooldown - STEP).max(0.);
    if foe.kind == 3 {
        if foe.warning > 0. {
            foe.warning -= STEP;
            if !visible {
                foe.warning = 0.;
                foe.cooldown = 0.8;
            } else if foe.warning <= 0. {
                foe.warning = -0.32;
                foe.cooldown = 2.8;
            }
        } else if foe.warning < 0. {
            let next = foe.pos + foe.locked_aim * (110. * STEP);
            let (obstacle, risk) = ecology::sweep(field, foe.pos, next);
            if !obstacle && risk <= ecology::risk(field, foe.pos) {
                foe.pos = next;
            } else {
                foe.warning = 0.;
            }
            foe.warning = (foe.warning + STEP).min(0.);
        } else if visible && foe.cooldown <= 0. && (hero - foe.pos).length_sq() < 105_f32.powi(2) {
            foe.warning = 0.75;
            foe.locked_aim = (hero - foe.pos).normalized();
        } else {
            let goal = if visible {
                hero
            } else if foe.memory > 0. {
                foe.last_seen
            } else {
                foe.origin
            };
            ecology::steer(field, foe, goal);
        }
        return;
    }
    if foe.warning > 0. {
        foe.warning -= STEP;
        if !visible {
            foe.warning = 0.;
            foe.cooldown = 0.8;
        } else if foe.warning <= 0. {
            volley(foe, shots);
            foe.cooldown = if foe.kind == 2 { 2.6 } else { 2.2 };
        }
    } else if visible && foe.cooldown <= 0. {
        foe.warning = if foe.kind == 2 { 0.95 } else { 0.8 };
        foe.locked_aim = (hero - foe.pos).normalized();
    } else if foe.kind == 4 {
        let to = hero - foe.pos;
        let goal = if visible {
            if to.length_sq() < 60_f32.powi(2) {
                foe.pos - to.normalized() * 15.
            } else if to.length_sq() > 95_f32.powi(2) {
                hero
            } else {
                foe.pos + V2::new(-to.y, to.x).normalized() * 10.
            }
        } else if foe.memory > 0. {
            foe.last_seen
        } else {
            foe.origin
        };
        ecology::steer(field, foe, goal);
    } else if ecology::risk(field, foe.pos) > 0 {
        ecology::steer(field, foe, foe.origin + V2::new(0., -15.));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn foe(kind: u8) -> Foe {
        Foe {
            stagger: 0.,
            poise_wait: 0.,
            recovery: 0.,
            coating: Default::default(),
            pos: V2::new(100., 100.),
            origin: V2::new(100., 100.),
            hp: health(kind),
            cooldown: 0.,
            phase: 0.,
            kind,
            warning: 0.,
            locked_aim: V2::new(1., 0.),
            flash: 0.,
            memory: 0.,
            last_seen: V2::new(140., 100.),
            waypoint: V2::new(100., 100.),
            rethink: 0.,
        }
    }
    #[test]
    fn five_roles_have_names_and_distinct_health() {
        let names: std::collections::BTreeSet<_> = (0..5).map(name).collect();
        assert_eq!(names.len(), 5);
        assert!(health(4) > health(3));
    }
    #[test]
    fn spore_winds_up_before_three_slow_projectiles() {
        let field = Field::empty();
        let mut f = foe(2);
        let mut shots = vec![];
        step(&field, &mut f, V2::new(140., 100.), true, &mut shots);
        assert!(f.warning > 0.9 && shots.is_empty());
        for _ in 0..31 {
            step(&field, &mut f, V2::new(140., 100.), true, &mut shots);
        }
        assert_eq!(shots.len(), 3);
        assert!(shots[0].vel.y < 0. && shots[2].vel.y > 0.);
        assert!(
            shots
                .iter()
                .all(|s| s.hostile && s.kind == 3 && s.damage == 6.)
        );
    }
    #[test]
    fn sentry_fires_a_pair_not_a_recolored_single() {
        let field = Field::empty();
        let mut f = foe(4);
        let mut shots = vec![];
        for _ in 0..27 {
            step(&field, &mut f, V2::new(170., 100.), true, &mut shots);
        }
        assert_eq!(shots.len(), 2);
        assert_eq!(shots[0].kind, 4);
    }
    #[test]
    fn cover_cancels_every_new_windup() {
        for k in 2..5 {
            let field = Field::empty();
            let mut f = foe(k);
            let mut shots = vec![];
            step(&field, &mut f, V2::new(140., 100.), true, &mut shots);
            for _ in 0..40 {
                step(&field, &mut f, V2::new(140., 100.), false, &mut shots);
            }
            assert!(shots.is_empty());
            assert!(f.warning >= 0.);
        }
    }
    #[test]
    fn full_pool_does_not_emit_partial_spore_fan() {
        let f = foe(2);
        let s = Shot {
            pos: f.pos,
            vel: V2::ZERO,
            life: 1.,
            kind: 0,
            hostile: false,
            damage: 1.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        };
        let mut shots = vec![s; SHOT_CAP - 2];
        volley(&f, &mut shots);
        assert_eq!(shots.len(), SHOT_CAP - 2);
    }
    #[test]
    fn dash_has_fixed_aim_and_swept_terrain_collision() {
        let mut field = Field::empty();
        field.rect(107, 50, 2, 100, Matter::Rock);
        let mut f = foe(3);
        f.warning = -0.32;
        let start = f.pos;
        for _ in 0..12 {
            step(&field, &mut f, V2::new(140., 130.), true, &mut vec![]);
        }
        assert!(f.pos.x < 104.);
        assert_eq!(f.pos.y, start.y);
        assert!(!ecology::blocked(&field, f.pos));
    }
    #[test]
    fn dash_is_telegraphed_and_faster_than_pursuit() {
        let field = Field::empty();
        let mut f = foe(3);
        let start = f.pos;
        step(&field, &mut f, V2::new(170., 100.), true, &mut vec![]);
        assert!(f.warning > 0.7);
        assert_eq!(f.pos, start);
        for _ in 0..27 {
            step(&field, &mut f, V2::new(170., 100.), true, &mut vec![]);
        }
        assert!(f.pos.x > start.x + 10.);
    }
}
