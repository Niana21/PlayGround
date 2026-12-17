//! Original, pixel-authored additions; no borrowed game imagery.
use super::*;
use cave::journey73::Pose;
pub(super) const ACTION_HERO: &[u8] = include_bytes!("../../../assets/cave/hero73.rgba");
/// A separate illustrated title vista, not a live view leaking the player's map.
#[cfg(test)]
pub(super) fn title(bytes: &mut [u8], seed: u32) {
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let mut c = [
                13 + (y / 24) as u8,
                26 + (y / 17) as u8,
                34 + (y / 14) as u8,
            ];
            let ridge1 = 83
                + ((x as f32 * 0.024).sin() * 17.) as i32
                + ((x as f32 * 0.071).sin() * 5.) as i32;
            let ridge2 = 122 + ((x as f32 * 0.018 + 1.).sin() * 21.) as i32;
            if y > ridge1 {
                c = [24, 43, 48];
            }
            if y > ridge2 {
                c = [22, 37, 40];
            }
            // Near ledges leave a quiet negative-space centre.
            if x < 80 && y > 154 - (x / 11) * 2 || x > 320 && y > 143 + (x - 320) / 6 {
                c = [30, 43, 42];
            }
            if y > 183 {
                c = if (x + y / 3).rem_euclid(37) < 3 {
                    [44, 72, 72]
                } else {
                    [22, 47, 53]
                };
            }
            // Broken pump-house, intentionally architectural, not terrain noise.
            if (125..185).contains(&x) && (112..184).contains(&y) {
                c = [38, 55, 53];
                if (142..170).contains(&x) && y > 131 {
                    c = [13, 31, 35];
                }
            }
            if (120..190).contains(&x) && (108..114).contains(&y) {
                c = [67, 78, 66];
            }
            if (137..174).contains(&x) && (105..109).contains(&y) {
                c = [86, 95, 74];
            }
            if x == 139 && y > 132 && y < 183 {
                c = [80, 99, 82];
            }
            if y > 183 && x > 135 && x < 172 && (x + y).rem_euclid(11) < 2 {
                c = [71, 98, 85];
            }
            if x < 112
                && y > 34
                && y < 102
                && hash(seed ^ (x as u32 / 3).wrapping_mul(199) ^ (y as u32 / 2).wrapping_mul(97))
                    .is_multiple_of(1800)
            {
                c = [98, 123, 118];
            }
            let i = (y as usize * WIDTH + x as usize) * 4;
            bytes[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
}
/// A pose anchor, not a second simulation projectile origin.
pub(super) fn hand(g: &Cave, hero: V2) -> V2 {
    let bob = if g.grounded && g.vel.x.abs() > 3. {
        if (g.motion.stride as usize).is_multiple_of(3) {
            1.
        } else {
            0.
        }
    } else {
        0.
    };
    hero + V2::new(
        if g.facing_left { -3. } else { 3. },
        bob + if g.motion.pose == Pose::Land { 2. } else { 0. },
    )
}
pub(super) fn wand_tip(g: &Cave, hero: V2) -> V2 {
    let mut tip = hero;
    let recoil = if g.motion.cast > 0. { 2. } else { 0. };
    for i in 1..=(12. - recoil) as i32 {
        let n = hero + g.aim * i as f32;
        if !cave::flask::visible(&g.field, tip, n) {
            break;
        }
        tip = n;
    }
    tip
}
/// Local, mask-clipped material response. No terrain mutation or generated light.
pub(super) fn cue(
    p: &mut Paint,
    g: &Cave,
    c: &emberfield_sim::cave_feedback::Cue,
    origin: (i32, i32),
) -> bool {
    let age = (1. - c.remaining / c.duration).clamp(0., 1.);
    let x = c.pos.x.round() as i32 - origin.0;
    let y = c.pos.y.round() as i32 - origin.1;
    match c.kind {
        CueKind::Step => {
            for dx in [-2, 2] {
                p.dot(
                    x + dx + (dx.signum() * (age * 2.) as i32),
                    y - (age * 2.) as i32,
                    [98, 110, 95],
                );
            }
            true
        }
        CueKind::Splash => {
            for side in [-1, 1] {
                for j in 0..3 {
                    let xx = x + side * (2 + j + (age * (5 + j) as f32) as i32);
                    let yy = y - ((1. - age) * age * 22.) as i32 - j;
                    if g.field.get(xx + origin.0, yy + origin.1) == Matter::Air {
                        p.dot(xx, yy, [85, 151, 162]);
                    }
                }
            }
            true
        }
        CueKind::Bubble => {
            let yy = y - (age * 8.) as i32;
            if g.field.get(x + origin.0, yy + origin.1).liquid() {
                for (dx, dy, c) in [
                    (-1, 0, [89, 154, 169]),
                    (1, 0, [89, 154, 169]),
                    (0, -1, [113, 174, 184]),
                ] {
                    if g.field.get(x + dx + origin.0, yy + dy + origin.1).liquid() {
                        p.dot(x + dx, yy + dy, c);
                    }
                }
            }
            true
        }
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn own_action_art_has_24_bounded_binary_frames() {
        assert_eq!(ACTION_HERO.len(), 24 * 1536);
        for f in ACTION_HERO.chunks_exact(1536) {
            assert!(f.chunks_exact(4).all(|c| c[3] == 0 || c[3] == 255));
            assert!(f.chunks_exact(4).filter(|c| c[3] > 0).count() > 35);
        }
    }
    #[test]
    fn title_is_deterministic_opaque_and_not_world_state() {
        let mut a = vec![0; WIDTH * HEIGHT * 4];
        let mut b = a.clone();
        title(&mut a, 41);
        title(&mut b, 41);
        assert_eq!(a, b);
        assert!(a.chunks_exact(4).all(|c| c[3] == 255));
        assert!(a.iter().any(|v| *v > 80));
    }
    #[test]
    fn muzzle_stops_on_near_side_of_wall() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100., 100.);
        g.aim = V2::new(1., 0.);
        g.field.rect(106, 80, 2, 40, Matter::Rock);
        assert!(wand_tip(&g, g.pos).x < 106.);
    }
}
