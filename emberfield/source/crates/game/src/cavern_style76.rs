//! Original pixel-cluster finish. Source research: sprite offsets/hotspots,
//! non-looping state banks, independent visual particles and real hit events.
//! Does not mutate a cell/entity, advance time, consume RNG, or emit gameplay hits.
use super::*;
use cave::journey73::Pose;
fn covered(raw: &[u8], w: usize, h: usize, x: i32, y: i32) -> bool {
    x >= 0
        && y >= 0
        && (x as usize) < w
        && (y as usize) < h
        && raw[(y as usize * w + x as usize) * 4 + 3] > 0
}
/// Selective INSIDE contour: no silhouette/collider inflation or rectangular aura.
pub(super) fn sprite(
    p: &mut Paint,
    at: (i32, i32),
    size: (usize, usize),
    raw: &[u8],
    flip: bool,
    tint: Option<[u8; 3]>,
) {
    let (w, h) = size;
    for y in 0..h as i32 {
        let yy = at.1 + y;
        if !(0..HEIGHT as i32).contains(&yy) {
            continue;
        }
        for x in 0..w as i32 {
            let xx = at.0 + x;
            if !(0..WIDTH as i32).contains(&xx) {
                continue;
            }
            let sx = if flip { w as i32 - 1 - x } else { x };
            let i = (y as usize * w + sx as usize) * 4;
            if raw[i + 3] == 0 {
                continue;
            }
            let mut c = [raw[i], raw[i + 1], raw[i + 2]];
            let shadow = !covered(raw, w, h, sx, y + 1)
                || !covered(raw, w, h, sx + if flip { -1 } else { 1 }, y);
            let light = !covered(raw, w, h, sx, y - 1) && x < w as i32 / 2;
            if shadow {
                c = c.map(|v| (v as u16 * 73 / 100) as u8);
            } else if light {
                c = c.map(|v| v.saturating_add(12));
            }
            if let Some(t) = tint {
                c = std::array::from_fn(|k| ((c[k] as u16 + t[k] as u16 * 2) / 3) as u8);
            }
            p.write_coverage(xx, yy, c, raw[i + 3]);
        }
    }
}
const AERIAL77: &[u8] = include_bytes!("../../../assets/cave/aerial77.rgba");
fn hero_frame(g: &Cave, walking: usize) -> &'static [u8] {
    if matches!(g.motion.pose, Pose::Rise | Pose::Fall) {
        let i = usize::from(g.motion.pose == Pose::Fall) * 1536;
        return &AERIAL77[i..i + 1536];
    }
    let bank = match g.motion.pose {
        Pose::Fly => Some(0),
        Pose::Swim => Some(1),
        Pose::Land => Some(2),
        Pose::Hurt => Some(3),
        Pose::Cast => Some(4),
        Pose::Dead => Some(5),
        _ => None,
    };
    if let Some(b) = bank {
        let phase = if (2..=4).contains(&b) {
            (g.motion.age * 24.).clamp(0., 3.) as usize
        } else {
            (g.motion.age.max(0.) * 9.) as usize % 4
        };
        let i = (b * 4 + phase) * 1536;
        &graphics73::ACTION_HERO[i..i + 1536]
    } else {
        let i = walking * 1536;
        &look57::HERO[i..i + 1536]
    }
}
/// Coating is written only on authored body pixels, not fixed screen dots.
fn coat(
    p: &mut Paint,
    raw: &[u8],
    size: (usize, usize),
    at: (i32, i32),
    flip: bool,
    stains: (f32, f32, f32),
) {
    let (wet, oil, blood) = stains;
    if wet < 0.01 && oil < 0.01 && blood < 0.01 {
        return;
    }
    let (w, h) = size;
    for y in 0..h {
        for x in 0..w {
            let sx = if flip { w - 1 - x } else { x };
            let a = raw[(y * w + sx) * 4 + 3];
            if a == 0 {
                continue;
            }
            // Independent interleaved clusters: simultaneous coatings remain legible.
            let water = (x + 2 * y) % 7 == 0 && wet >= 0.01;
            let oily = (2 * x + y) % 9 == 2 && oil >= 0.01;
            let bloodied = (3 * x + y) % 11 == 4 && blood >= 0.01;
            let (c, strength) = if oily {
                ([119, 84, 127], oil)
            } else if water {
                ([79, 143, 156], wet)
            } else if bloodied {
                // Noita blood wang aa830000.
                ([131, 0, 0], blood)
            } else {
                continue;
            };
            p.write_coverage(
                at.0 + x as i32,
                at.1 + y as i32,
                c,
                (a as f32 * 155. / 255. * strength.clamp(0., 1.)).round() as u8,
            );
        }
    }
}
pub(super) fn hero(p: &mut Paint, g: &Cave, at: (i32, i32), walking: usize) {
    let raw = hero_frame(g, walking);
    let top = (at.0 - 8, at.1 - 14);
    let tint = if g.motion.pose == Pose::Hurt || g.invuln > 0. && g.tick % 4 < 2 {
        Some([202, 166, 137])
    } else {
        None
    };
    sprite(p, top, (16, 24), raw, g.facing_left, tint);
    coat(
        p,
        raw,
        (16, 24),
        top,
        g.facing_left,
        (g.wetness, g.oil_coat, g.blood_coat),
    );
}
fn enemy_frame_index(g: &Cave, f: &cave::Foe, clock: u32) -> usize {
    let province = Province::at(g.world.seed, f.origin.x as i32, f.origin.y as i32);
    (province as usize * 5 + f.kind.min(4) as usize) * 6 + (clock as usize / 4) % 6
}
pub(super) fn enemy(p: &mut Paint, g: &Cave, f: &cave::Foe, at: (i32, i32)) {
    let clock = look57::enemy_clock(f, g.tick, g.world.seed);
    let frame = enemy_frame_index(g, f, clock);
    let i = frame * 2304;
    let raw = &art52::ENEMIES[i..i + 2304];
    let flip = if f.warning != 0. || f.recovery > 0. {
        f.locked_aim.x < 0.
    } else {
        f.last_seen.x < f.pos.x && f.memory > 0.
    };
    sprite(
        p,
        (at.0 - 12, at.1 - 12),
        (24, 24),
        raw,
        flip,
        if f.flash > 0. {
            Some([215, 202, 161])
        } else {
            None
        },
    );
    coat(
        p,
        raw,
        (24, 24),
        (at.0 - 12, at.1 - 12),
        flip,
        (f.coating.wet, f.coating.oil, f.coating.blood),
    );
    // Shared individual clock avoids synchronized appendages on idle foes.
    graphics74::anatomy(p, f, at, clock);
}
pub(super) fn prop(p: &mut Paint, at: (i32, i32), kind: usize) {
    let i = kind.min(12) * 4096;
    sprite(
        p,
        (at.0 - 16, at.1 - 16),
        (32, 32),
        &art52::PROPS[i..i + 4096],
        false,
        None,
    );
}
/// Visual anchor starts at the pose's hand; no second projectile/nozzle origin.
pub(super) fn wand_tip(g: &Cave, hero: V2) -> V2 {
    let start = graphics73::hand(g, hero);
    let tip = graphics73::wand_tip(g, hero);
    if cave::flask::visible(&g.field, start, tip) {
        tip
    } else {
        start
    }
}
pub(super) fn flask<'a>(
    p: &mut Paint<'a>,
    g: &'a Cave,
    hero: V2,
    mode: cave::flask::Action,
    origin: (i32, i32),
) {
    let saved_clip = p.terrain_clip;
    p.terrain_clip = Some((&g.field, origin.0, origin.1));
    let hand = graphics73::hand(g, hero);
    let tip = if mode == cave::flask::Action::Douse {
        hero + V2::new(0., -4.)
    } else {
        wand_tip(g, hero)
    };
    let project = |v: V2| (v.x.round() as i32 - origin.0, v.y.round() as i32 - origin.1);
    let (hx, hy) = project(hand);
    let (tx, ty) = project(tip);
    p.line(hx, hy, tx, ty, [139, 126, 93]);
    let (bx, by) = (tx - 3, ty - 3);
    for (a, b, c, d) in [
        (1, -3, 4, -3),
        (2, -2, 2, 0),
        (0, 1, 0, 7),
        (0, 7, 6, 7),
        (6, 7, 6, 1),
        (0, 1, 2, -1),
        (6, 1, 4, -1),
    ] {
        p.line(bx + a, by + b, bx + c, by + d, [124, 164, 159]);
    }
    let (fill, water) = flask_rows(g.flask.amount(), g.flask.count(Matter::Water));
    for dy in 0..fill {
        let c = if dy < water {
            [62, 139, 162]
        } else {
            [129, 85, 117]
        };
        p.line(bx + 1, by + 6 - dy, bx + 5, by + 6 - dy, c);
    }
    if matches!(
        g.flask.report,
        cave::flask::Report::Blocked | cave::flask::Report::TooHot
    ) {
        p.line(bx, by, bx + 6, by + 6, [209, 122, 89]);
    }
    p.dot(bx + 1, by + 2, [181, 208, 192]);
    p.terrain_clip = saved_clip;
}
pub(super) fn flask_rows(amount: usize, water: usize) -> (i32, i32) {
    if amount == 0 {
        return (0, 0);
    }
    let fill = (amount * 6).div_ceil(cave::flask::CAPACITY).min(6);
    let water = if water == 0 {
        0
    } else if water >= amount {
        fill
    } else if fill > 1 {
        (water * fill / amount).clamp(1, fill - 1)
    } else {
        usize::from(water * 2 >= amount)
    };
    (fill as i32, water as i32)
}
pub(super) fn tail_length(velocity: V2) -> f32 {
    (velocity.length() / 35.).clamp(0., 7.)
}
/// Trace from the head backwards; never resume behind the first obstruction.
pub(super) fn trail_tip(g: &Cave, s: &cave::Shot) -> V2 {
    let mut tip = s.pos;
    let d = s.vel.normalized() * -1.;
    for i in 1..=tail_length(s.vel).ceil() as i32 {
        let n = s.pos + d * i as f32;
        if !cave::flask::visible(&g.field, tip, n) {
            break;
        }
        tip = n;
    }
    tip
}
pub(super) fn shot(p: &mut Paint, g: &Cave, s: &cave::Shot, origin: (i32, i32)) {
    let project = |v: V2| (v.x.round() as i32 - origin.0, v.y.round() as i32 - origin.1);
    let (x, y) = project(s.pos);
    let (tx, ty) = project(trail_tip(g, s));
    let color = if s.hostile {
        [173, 207, 132]
    } else {
        match s.kind {
            1 => [239, 143, 66],
            5 => [180, 151, 191],
            _ => [135, 201, 188],
        }
    };
    p.line(tx, ty, x, y, color.map(|v| (v as u16 * 65 / 100) as u8));
    let d = effects77::shot_direction(s.vel);
    let n = V2::new(-d.y, d.x);
    let at = |along: f32, across: f32| project(s.pos + d * along + n * across);
    p.dot(x, y, color);
    let (a, b) = at(0., -1.);
    p.dot(a, b, color.map(|v| v.saturating_add(26)));
    if !s.hostile && s.kind == 1 {
        let (a, b) = at(-1., 0.);
        p.dot(a, b, [209, 89, 47]);
        let (a, b) = at(1., 0.);
        p.dot(a, b, [246, 181, 91]);
    }
    if !s.hostile && s.kind == 5 {
        for j in -1..=1 {
            let (a, b) = at(j as f32, -(j as f32));
            p.dot(a, b, [204, 183, 205]);
        }
    }
    let side = |sign: f32| project(s.pos + n * sign * 2.);
    if s.flight.homing {
        let (a, b) = side(1.);
        p.dot(a, b, [185, 162, 201]);
    }
    if s.flight.bounces > 0 {
        let (a, b) = side(-1.);
        p.dot(a, b, [161, 190, 148]);
    }
    if s.flight.pierce > 0 {
        let (a, b) = project(s.pos + d * 2.);
        p.dot(a, b, [213, 191, 143]);
    }
}
pub(super) fn mote(p: &mut Paint, m: &cave::Mote, origin: (i32, i32)) {
    let old = p.opacity;
    p.opacity = ((old as f32) * (m.life / 0.18).clamp(0., 1.)).round() as u8;
    p.dot(
        m.pos.x.round() as i32 - origin.0,
        m.pos.y.round() as i32 - origin.1,
        match m.kind {
            1 => [213, 136, 73],
            2 => [211, 175, 103],
            3 => [126, 185, 132],
            4 => [199, 170, 103],
            _ => [129, 128, 101],
        },
    );
    p.opacity = old;
}
fn medium(g: &Cave, x: i32, y: i32) -> Matter {
    for dy in [0, 1, 2, 3, 5, 9] {
        let m = g.field.get(x, y + dy);
        if m != Matter::Air {
            return m;
        }
    }
    Matter::Rock
}
fn dust(m: Matter) -> [u8; 3] {
    match m {
        Matter::Soil => [131, 103, 71],
        Matter::Sand => [174, 148, 98],
        Matter::Wood => [138, 109, 76],
        Matter::Oil => [135, 95, 137],
        Matter::Water => [87, 151, 170],
        _ => [119, 129, 123],
    }
}
/// Event-driven dust/splash: reads an actual local material, no inferred hit.
pub(super) fn cue(
    p: &mut Paint,
    g: &Cave,
    c: &emberfield_sim::cave_feedback::Cue,
    origin: (i32, i32),
) -> bool {
    if !matches!(
        c.kind,
        CueKind::Step | CueKind::Splash | CueKind::Land | CueKind::Bubble
    ) {
        return false;
    }
    let age = (1. - c.remaining / c.duration).clamp(0., 1.);
    let (x, y) = (
        c.pos.x.round() as i32 - origin.0,
        c.pos.y.round() as i32 - origin.1,
    );
    let mat = c
        .medium
        .unwrap_or_else(|| medium(g, c.pos.x.floor() as i32, c.pos.y.floor() as i32));
    let color = dust(mat);
    let old = p.opacity;
    p.opacity = (old as f32 * (1. - age)).round() as u8;
    match c.kind {
        CueKind::Step | CueKind::Land => {
            let n = if c.kind == CueKind::Land { 4 } else { 2 };
            for side in [-1, 1] {
                for j in 0..n {
                    let xx = x
                        + side * (2 + j + (age * 5.) as i32)
                        + (c.velocity.x * age * 0.035) as i32;
                    let impact = if c.kind == CueKind::Land && c.velocity.y > 0. {
                        (c.velocity.y / 55.).clamp(0.6, 1.8)
                    } else {
                        1.
                    };
                    let yy = y - (age * (1. + j as f32) * impact).round() as i32;
                    if g.field.get(xx + origin.0, yy + origin.1) == Matter::Air
                        && cave::flask::visible(
                            &g.field,
                            c.pos,
                            V2::new((xx + origin.0) as f32, (yy + origin.1) as f32),
                        )
                    {
                        p.dot(xx, yy, color);
                    }
                }
            }
        }
        CueKind::Splash => {
            for side in [-1, 1] {
                for j in 0..3 {
                    let xx = x + side * (2 + j + (age * (5 + j) as f32) as i32);
                    let yy = y
                        - ((1. - age) * age * (12. + c.velocity.y.abs().min(120.) * 0.15)) as i32
                        - j;
                    if g.field.get(xx + origin.0, yy + origin.1) == Matter::Air
                        && cave::flask::visible(
                            &g.field,
                            c.pos,
                            V2::new((xx + origin.0) as f32, (yy + origin.1) as f32),
                        )
                    {
                        p.dot(xx, yy, color);
                    }
                }
            }
        }
        CueKind::Bubble => {
            let yy = y - (age * 8.) as i32;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1)] {
                let here = g.field.get(x + dx + origin.0, yy + dy + origin.1);
                let through = (yy + dy + origin.1..=c.pos.y.floor() as i32)
                    .all(|wy| g.field.get(x + origin.0, wy) == mat);
                if here.liquid() && (c.medium.is_none() || here == mat && through) {
                    p.dot(x + dx, yy + dy, color);
                }
            }
        }
        _ => {}
    }
    p.opacity = old;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lab() -> Cave {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(90., 90.);
        g.foes.clear();
        g.shots.clear();
        g.motes.clear();
        g.feedback.cues.clear();
        g
    }
    fn canvas() -> Vec<u8> {
        vec![0; WIDTH * HEIGHT * 4]
    }
    fn foe() -> cave::Foe {
        let g = Cave::new(41);
        g.foes[0]
    }
    fn projectile() -> cave::Shot {
        cave::Shot {
            pos: V2::new(90., 90.),
            vel: V2::new(210., 0.),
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
    fn enemy_skin_is_selected_by_spawn_province_and_does_not_flicker_on_travel() {
        let g = lab();
        let mut seen = std::collections::BTreeSet::new();
        for province in Province::ALL {
            let point = (5..cave::W as i32 - 5)
                .flat_map(|x| (220..cave::H as i32 - 5).step_by(7).map(move |y| (x, y)))
                .find(|&(x, y)| Province::at(g.world.seed, x, y) == province)
                .expect("every province must have a sample point");
            let mut f = foe();
            f.kind = 2;
            f.origin = V2::new(point.0 as f32, point.1 as f32);
            f.pos = f.origin;
            assert_eq!(enemy_frame_index(&g, &f, 0), province as usize * 30 + 12);
            seen.insert(enemy_frame_index(&g, &f, 0) / 30);
            f.pos = V2::new((point.0 + 80) as f32, point.1 as f32);
            assert_eq!(enemy_frame_index(&g, &f, 0) / 30, province as usize);
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn all_hero_pose_banks_receive_the_same_invulnerability_signal() {
        let mut g = lab();
        for pose in [
            Pose::Idle,
            Pose::Walk,
            Pose::Fly,
            Pose::Swim,
            Pose::Land,
            Pose::Cast,
            Pose::Fall,
            Pose::Dead,
        ] {
            g.motion.pose = pose;
            g.tick = 0;
            g.invuln = 0.;
            let mut a = canvas();
            hero(&mut Paint::new(&mut a), &g, (90, 90), 0);
            g.invuln = 0.2;
            let mut b = canvas();
            hero(&mut Paint::new(&mut b), &g, (90, 90), 0);
            assert!(a != b, "{pose:?}");
            assert!(
                a.chunks_exact(4)
                    .zip(b.chunks_exact(4))
                    .all(|(a, b)| a[3] == b[3])
            );
        }
    }
    #[test]
    fn hero_finish_stays_inside_authored_silhouette() {
        let mut g = lab();
        g.wetness = 1.;
        g.oil_coat = 1.;
        for flip in [false, true] {
            g.facing_left = flip;
            let mut b = canvas();
            hero(&mut Paint::new(&mut b), &g, (90, 90), 0);
            let raw = hero_frame(&g, 0);
            for y in 0..24 {
                for x in 0..16 {
                    let sx = if flip { 15 - x } else { x };
                    assert_eq!(
                        b[((76 + y) * WIDTH + 82 + x) * 4 + 3] > 0,
                        raw[(y * 16 + sx) * 4 + 3] > 0
                    );
                }
            }
        }
    }
    #[test]
    fn selective_contour_changes_values_not_body_coverage() {
        let g = lab();
        let raw = hero_frame(&g, 0);
        let mut a = canvas();
        let mut b = canvas();
        Paint::new(&mut a).sprite_tint((80, 80), (16, 24), raw, false, None);
        sprite(
            &mut Paint::new(&mut b),
            (80, 80),
            (16, 24),
            raw,
            false,
            None,
        );
        assert!(a != b);
        assert!(
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .all(|(a, b)| a[3] == b[3])
        );
    }
    #[test]
    fn wet_coating_does_not_create_rectangular_or_floating_pixels() {
        let mut g = lab();
        g.invuln = 0.;
        let mut a = canvas();
        hero(&mut Paint::new(&mut a), &g, (90, 90), 0);
        g.wetness = 1.;
        let mut b = canvas();
        hero(&mut Paint::new(&mut b), &g, (90, 90), 0);
        assert!(a != b);
        assert!(
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .all(|(a, b)| a[3] == b[3])
        );
    }
    #[test]
    fn blood_coating_does_not_create_rectangular_or_floating_pixels() {
        let mut g = lab();
        g.invuln = 0.;
        let mut a = canvas();
        hero(&mut Paint::new(&mut a), &g, (90, 90), 0);
        g.blood_coat = 1.;
        let mut b = canvas();
        hero(&mut Paint::new(&mut b), &g, (90, 90), 0);
        assert!(a != b);
        assert!(
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .all(|(a, b)| a[3] == b[3])
        );
    }
    #[test]
    fn enemy_coating_and_contour_keep_solid_pixels_untouched() {
        let mut g = lab();
        g.field.rect(90, 70, 1, 40, Matter::Rock);
        let mut f = foe();
        f.pos = g.pos;
        f.coating.wet = 1.;
        let mut b = vec![23; WIDTH * HEIGHT * 4];
        let mut p = Paint::new(&mut b);
        p.terrain_clip = Some((&g.field, 0, 0));
        enemy(&mut p, &g, &f, (90, 90));
        for y in 70..110 {
            assert_eq!(b[(y * WIDTH + 90) * 4], 23);
        }
    }
    #[test]
    fn individual_idle_clocks_reach_distinct_rendered_frames() {
        let g = lab();
        let mut f = foe();
        f.kind = 0;
        f.warning = 0.;
        f.recovery = 0.;
        let mut frames = std::collections::BTreeSet::new();
        for i in 0..24 {
            f.origin.x = i as f32 * 11.;
            let mut b = canvas();
            enemy(&mut Paint::new(&mut b), &g, &f, (90, 90));
            frames.insert(b);
        }
        assert!(frames.len() > 1);
    }
    #[test]
    fn aiming_left_flips_enemy_body_coverage() {
        let g = lab();
        let mut f = foe();
        f.kind = 1;
        f.warning = 0.5;
        f.recovery = 0.;
        f.coating = Default::default();
        f.locked_aim = V2::new(1., 0.);
        let mut a = canvas();
        enemy(&mut Paint::new(&mut a), &g, &f, (90, 90));
        f.locked_aim = V2::new(-1., 0.);
        let mut b = canvas();
        enemy(&mut Paint::new(&mut b), &g, &f, (90, 90));
        assert!(a != b);
    }
    #[test]
    fn prop_finish_preserves_all_thirteen_authored_silhouettes() {
        for kind in 0..13 {
            let mut a = canvas();
            let mut b = canvas();
            art52::prop(&mut Paint::new(&mut a), (90, 90), kind);
            prop(&mut Paint::new(&mut b), (90, 90), kind);
            assert!(
                a.chunks_exact(4)
                    .zip(b.chunks_exact(4))
                    .all(|(a, b)| a[3] == b[3])
            );
        }
    }
    #[test]
    fn one_real_liquid_cell_is_not_drawn_as_an_empty_bottle() {
        assert_eq!(flask_rows(0, 0), (0, 0));
        assert_eq!(flask_rows(1, 1), (1, 1));
        assert_eq!(flask_rows(1, 0), (1, 0));
    }
    #[test]
    fn mixed_bottle_is_quantized_from_real_fraction_not_capacity() {
        for amount in 1..=cave::flask::CAPACITY {
            for water in 0..=amount {
                let (f, w) = flask_rows(amount, water);
                assert!((1..=6).contains(&f) && w <= f && w >= 0);
                if water == amount {
                    assert_eq!(w, f);
                }
                if water == 0 {
                    assert_eq!(w, 0);
                }
                if f > 1 && water > 0 && water < amount {
                    assert!(w > 0 && w < f);
                }
            }
        }
        assert_eq!(flask_rows(64, 32), (2, 1));
    }
    #[test]
    fn hand_to_wand_segment_cannot_cross_a_wall() {
        let mut g = lab();
        g.aim = V2::new(1., 0.);
        g.field.rect(96, 70, 2, 40, Matter::Rock);
        assert!(wand_tip(&g, g.pos).x < 96.);
    }
    #[test]
    fn projectile_trail_stops_at_first_obstruction() {
        let mut g = lab();
        g.field.put(87, 90, Matter::Rock);
        let s = projectile();
        assert!(trail_tip(&g, &s).x > 87.);
    }
    #[test]
    fn stationary_projectile_has_no_false_four_pixel_tail() {
        assert_eq!(tail_length(V2::ZERO), 0.);
        assert!(tail_length(V2::new(35., 0.)) < tail_length(V2::new(210., 0.)));
        assert!(tail_length(V2::new(100000., 0.)) <= 7.);
    }
    #[test]
    fn spark_fire_and_drill_do_not_share_the_same_head_icon() {
        let g = lab();
        let mut s = projectile();
        let mut fs = std::collections::BTreeSet::new();
        for k in [0, 1, 5] {
            s.kind = k;
            let mut b = canvas();
            shot(&mut Paint::new(&mut b), &g, &s, (0, 0));
            fs.insert(b);
        }
        assert_eq!(fs.len(), 3);
    }
    #[test]
    fn flight_modifiers_rotate_with_velocity_not_screen_axes() {
        let g = lab();
        let mut s = projectile();
        s.flight.homing = true;
        s.flight.bounces = 2;
        s.flight.pierce = 2;
        let mut a = canvas();
        shot(&mut Paint::new(&mut a), &g, &s, (0, 0));
        s.vel = V2::new(0., 210.);
        let mut b = canvas();
        shot(&mut Paint::new(&mut b), &g, &s, (0, 0));
        assert!(a != b);
    }
    #[test]
    fn particle_expiry_fades_and_restores_caller_opacity() {
        let mut m = cave::Mote {
            pos: V2::new(90., 90.),
            vel: V2::ZERO,
            life: 0.,
            kind: 1,
        };
        let mut b = canvas();
        let mut p = Paint::new(&mut b);
        p.opacity = 127;
        mote(&mut p, &m, (0, 0));
        assert_eq!(p.opacity, 127);
        assert!(p.data.iter().all(|x| *x == 0));
        m.life = 0.09;
        mote(&mut p, &m, (0, 0));
        assert!(p.data[(90 * WIDTH + 90) * 4] > 0 && p.data[(90 * WIDTH + 90) * 4] < 213);
    }
    fn event_frame(kind: CueKind, mat: Matter) -> Vec<u8> {
        let mut g = lab();
        g.field.rect(70, 91, 40, 5, mat);
        let mut q = emberfield_sim::cave_feedback::Feedback::default();
        q.push(V2::new(90., 90.), kind);
        let mut b = canvas();
        cue(&mut Paint::new(&mut b), &g, &q.cues[0], (0, 0));
        b
    }
    #[test]
    fn footstep_dust_uses_the_actual_support_material() {
        assert!(
            event_frame(CueKind::Step, Matter::Soil) != event_frame(CueKind::Step, Matter::Sand)
        );
        assert!(
            event_frame(CueKind::Step, Matter::Wood) != event_frame(CueKind::Step, Matter::Rock)
        );
    }
    #[test]
    fn oil_splash_is_not_painted_like_water() {
        assert!(
            event_frame(CueKind::Splash, Matter::Oil)
                != event_frame(CueKind::Splash, Matter::Water)
        );
    }
    #[test]
    fn landing_is_a_contact_fan_not_a_solid_horizontal_bar() {
        let b = event_frame(CueKind::Land, Matter::Soil);
        assert!(b.chunks_exact(4).filter(|v| v[3] > 0).count() <= 8);
        assert!(b[(90 * WIDTH + 90) * 4 + 3] == 0);
    }
    #[test]
    fn new_object_style_keeps_zero_visibility_strict() {
        let mut g = lab();
        let mut f = foe();
        f.pos = g.pos;
        g.foes.push(f);
        g.shots.push(projectile());
        let old = g.field.cells.clone();
        let mut b = vec![23; WIDTH * HEIGHT * 4];
        let mask = vec![0; WIDTH * HEIGHT];
        let mut p = Paint::new(&mut b);
        p.visibility = Some(&mask);
        view66::draw_current(&mut p, &g, 0, 0);
        assert!(b.iter().all(|v| *v == 23));
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn lazy_ink_can_switch_material_without_stale_or_speculative_family() {
        let g = lab();
        let mut c = DrawCache::default();
        c.prepare(&g);
        let (x, y) = (100, 300);
        let index = y as usize % HEIGHT * WIDTH + x as usize % WIDTH;
        let rock = c.ink(&g, x, y, false);
        assert_eq!(c.ink[index][1], u8::MAX);
        let soil = c.ink(&g, x, y, true);
        assert_eq!(rock, pixel::stratum(41, x, y, false, Biome::Mine));
        assert_eq!(soil, pixel::stratum(41, x, y, true, Biome::Mine));
    }
    #[test]
    fn lower_water_contact_preserves_the_frozen_terrain_contract() {
        let mut g = lab();
        g.field.rect(90, 290, 30, 30, Matter::Rock);
        let a = look57::stone_with_deposit(
            &g,
            100,
            300,
            Matter::Rock,
            [80; 3],
            cave::habitat::Deposit::Stone,
        );
        g.field.put(100, 301, Matter::Water);
        let b = look57::stone_with_deposit(
            &g,
            100,
            300,
            Matter::Rock,
            [80; 3],
            cave::habitat::Deposit::Stone,
        );
        assert_eq!(a, b);
    }
    #[test]
    fn buried_east_buttress_does_not_draw_a_bright_exposed_stripe() {
        let g = lab();
        let cx = g.world.rooms[g.world.start_room].center.x as i32;
        assert_eq!(
            surface54::skin(&g, cx + 108, 100, Matter::Bedrock, [27, 32, 32]),
            [27, 32, 32]
        );
    }
    #[test]
    fn coating_strength_follows_authoritative_remaining_amount() {
        let mut g = lab();
        g.wetness = 0.02;
        let mut a = canvas();
        hero(&mut Paint::new(&mut a), &g, (90, 90), 0);
        g.wetness = 1.;
        let mut b = canvas();
        hero(&mut Paint::new(&mut b), &g, (90, 90), 0);
        assert_ne!(a, b);
    }
    #[test]
    fn styled_bubble_stays_in_its_medium_and_restores_opacity() {
        let mut g = lab();
        g.field.put(90, 90, Matter::Oil);
        let mut f = emberfield_sim::cave_feedback::Feedback::default();
        f.push(V2::new(90., 90.), CueKind::Bubble);
        let mut b = canvas();
        let mut p = Paint::new(&mut b);
        p.opacity = 97;
        assert!(cue(&mut p, &g, &f.cues[0], (0, 0)));
        assert_eq!(p.opacity, 97);
        assert!(b.iter().all(|v| *v == 0));
    }
}
