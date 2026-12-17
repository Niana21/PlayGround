//! One-shot event grammar. No renderer-owned timers, gameplay hits or emitters.
use super::*;
use emberfield_sim::cave_feedback::Cue;
fn axis(v: V2) -> V2 {
    if v.finite() && v.length_sq() > 0.0001 {
        v.normalized()
    } else {
        V2::new(1., 0.)
    }
}
/// Ray-clip each cosmetic branch from its true source. A pixel behind a thin
/// wall is not justified merely because a different sight ray reveals it.
fn branch(p: &mut Paint, g: &Cave, c: &Cue, o: (i32, i32), delta: V2, color: [u8; 3]) {
    let point = c.pos + delta;
    if cave::flask::visible(&g.field, c.pos, point) {
        p.dot(
            point.x.round() as i32 - o.0,
            point.y.round() as i32 - o.1,
            color,
        );
    }
}
pub(super) fn cue(p: &mut Paint, g: &Cave, c: &Cue, o: (i32, i32)) -> bool {
    if matches!(
        c.kind,
        CueKind::Step | CueKind::Land | CueKind::Splash | CueKind::Bubble
    ) {
        return false;
    }
    if !c.duration.is_finite()
        || c.duration <= 0.
        || !c.remaining.is_finite()
        || c.remaining <= 0.
        || !c.pos.finite()
    {
        return true;
    }
    let age = (1. - c.remaining / c.duration).clamp(0., 1.);
    let old = p.opacity;
    // Fade coverage, not RGB: a spent cue must not leave a darkening cross behind.
    p.opacity = (old as f32 * (1. - age).powi(2)).round() as u8;
    let d = axis(c.velocity);
    let n = V2::new(-d.y, d.x);
    match c.kind {
        CueKind::Cast => {
            for t in 0..4 {
                let q = d * (t as f32 + age * 3.);
                branch(p, g, c, o, q, [226, 204, 146]);
                if t > 1 {
                    for s in [-1., 1.] {
                        branch(p, g, c, o, q + n * s, [176, 142, 98]);
                    }
                }
            }
        }
        CueKind::Hit => {
            for side in [-1., 1.] {
                for j in 0..3 {
                    let q = d * (-1. - age * 3.) + n * (side * (1. + j as f32 + age * 3.));
                    branch(p, g, c, o, q, [205, 185, 140]);
                }
            }
        }
        CueKind::Damage => {
            let r = 8. - age * 4.;
            for side in [-1., 1.] {
                for dy in -2..=2 {
                    branch(p, g, c, o, V2::new(side * r, dy as f32), [184, 112, 104]);
                }
                branch(p, g, c, o, V2::new(side * (r - 1.), -3.), [211, 146, 121]);
            }
        }
        CueKind::Cache => {
            for j in 0..5 {
                let x = (j - 2) as f32 * 2.;
                let y = -2. - age * 9. + age * age * 8. + (j % 2) as f32;
                branch(p, g, c, o, V2::new(x, y), [201, 176, 103]);
            }
        }
        CueKind::Seal => {
            let radius = 3. + age * 10.;
            for j in 0..8 {
                let a = j as f32 * std::f32::consts::TAU / 8. + age * 0.8;
                branch(
                    p,
                    g,
                    c,
                    o,
                    V2::new(a.cos() * radius, a.sin() * radius * 0.7),
                    [135, 190, 170],
                );
            }
        }
        CueKind::Rest => {
            for side in [-1., 1.] {
                for j in 0..4 {
                    branch(
                        p,
                        g,
                        c,
                        o,
                        V2::new(side * (3. + j as f32), 4. - age * 9. + (j % 2) as f32),
                        [149, 183, 141],
                    );
                }
            }
        }
        CueKind::Blast => {
            draw_blast_wave(
                p,
                c,
                (c.pos.x.round() as i32 - o.0, c.pos.y.round() as i32 - o.1),
                age,
                [194, 145, 94],
            );
        }
        _ => {}
    }
    p.opacity = old;
    true
}
/// Same velocity basis drives tail, head and rune glyphs, with a stable basis at rest.
pub(super) fn shot_direction(v: V2) -> V2 {
    axis(v)
}
