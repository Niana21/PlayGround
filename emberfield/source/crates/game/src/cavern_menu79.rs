//! Main-menu title art: a hell cave backdrop, a pixel Satan roughly half the
//! screen tall, and a slow minimalist violet pentagram turning around him.
//! Pure canvas painting, deterministic per seed and frame, world state and
//! RNG are never sampled, so the menu reveals nothing about the run.
use super::*;

/// Three compositions of the same brief. The build ships the default; the
/// environment override exists so previews and QA can render each variant.
pub(super) const VARIANTS: u8 = 3;
pub(super) const DEFAULT_VARIANT: u8 = 0;

pub(super) fn current() -> u8 {
    std::env::var("EMBERFIELD_MENU_VARIANT")
        .ok()
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|v| *v < VARIANTS)
        .unwrap_or(DEFAULT_VARIANT)
}

const VIOLET: [u8; 3] = [172, 108, 232];
const VIOLET_DIM: [u8; 3] = [104, 62, 156];
const VIOLET_FAINT: [u8; 3] = [64, 38, 100];

fn span(p: &mut Paint, x0: f32, x1: f32, y: i32, c: [u8; 3]) {
    if y < 0 || y >= HEIGHT as i32 {
        return;
    }
    let lo = x0.round().max(0.) as i32;
    let hi = x1.round().min(WIDTH as f32 - 1.) as i32;
    for x in lo..=hi {
        p.dot(x, y, c);
    }
}

fn ellipse(p: &mut Paint, cx: f32, cy: f32, rx: f32, ry: f32, c: [u8; 3]) {
    for dy in -(ry.ceil() as i32)..=(ry.ceil() as i32) {
        let t = 1. - (dy * dy) as f32 / (ry * ry);
        let w = (rx * rx * t).max(0.).sqrt();
        span(p, cx - w, cx + w, cy as i32 + dy, c);
    }
}

/// Filled triangle via scanline interpolation; wings, horns and arrowheads.
fn tri(p: &mut Paint, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: [u8; 3]) {
    let mut pts = [a, b, c];
    pts.sort_by(|x, y| x.1.total_cmp(&y.1));
    let [top, mid, bot] = pts;
    let edge = |t: (f32, f32), q: (f32, f32), y: f32| {
        if (q.1 - t.1).abs() < 1e-4 {
            t.0
        } else {
            t.0 + (q.0 - t.0) * (y - t.1) / (q.1 - t.1)
        }
    };
    let y0 = top.1.ceil() as i32;
    let y1 = bot.1.floor() as i32;
    for y in y0..=y1 {
        let fy = y as f32;
        let (mut xa, mut xb) = if fy < mid.1 {
            (edge(top, mid, fy), edge(top, bot, fy))
        } else {
            (edge(mid, bot, fy), edge(top, bot, fy))
        };
        if xa > xb {
            std::mem::swap(&mut xa, &mut xb);
        }
        span(p, xa, xb, y, col);
    }
}

fn thick(p: &mut Paint, a: (f32, f32), b: (f32, f32), w: f32, col: [u8; 3]) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let (nx, ny) = (-dy / len * w * 0.5, dx / len * w * 0.5);
    tri(
        p,
        (a.0 + nx, a.1 + ny),
        (a.0 - nx, a.1 - ny),
        (b.0 - nx, b.1 - ny),
        col,
    );
    tri(
        p,
        (a.0 + nx, a.1 + ny),
        (b.0 + nx, b.1 + ny),
        (b.0 - nx, b.1 - ny),
        col,
    );
}

/// Dotted circle plus the five-chord star, slowly turning. Behind the figure
/// the chords stay visible around him, so the ring reads as "rotating around".
fn pentagram(p: &mut Paint, cx: f32, cy: f32, r: f32, angle: f32, dim: bool) {
    let steps = (r * 25.).max(120.) as i32;
    for i in 0..steps {
        if dim && i % 3 != 0 {
            continue;
        }
        let a = angle + i as f32 * std::f32::consts::TAU / steps as f32;
        let (sx, sy) = (cx + r * a.cos(), cy - r * a.sin());
        if sx >= 0. && sy >= 0. && sx < WIDTH as f32 && sy < HEIGHT as f32 {
            p.dot(
                sx as i32,
                sy as i32,
                if dim { VIOLET_FAINT } else { VIOLET_DIM },
            );
        }
    }
    for k in 0..5 {
        let v = |i: f32| {
            let a = angle + i * std::f32::consts::TAU / 5.;
            (cx + r * a.cos(), cy - r * a.sin())
        };
        let (x0, y0) = v(k as f32);
        let (x1, y1) = v((k + 2) as f32);
        p.line(x0 as i32, y0 as i32, x1 as i32, y1 as i32, VIOLET);
        p.dot(x0 as i32, y0 as i32, [214, 168, 255]);
    }
}

struct DevilPalette {
    membrane: [u8; 3],
    rib: [u8; 3],
    body: [u8; 3],
    shade: [u8; 3],
    light: [u8; 3],
    horn: [u8; 3],
    horn_dark: [u8; 3],
    eye: [u8; 3],
    mouth: [u8; 3],
    fang: [u8; 3],
    metal: [u8; 3],
    metal_dark: [u8; 3],
    hoof: [u8; 3],
}

const RED_DEVIL: DevilPalette = DevilPalette {
    membrane: [52, 11, 20],
    rib: [30, 5, 12],
    body: [138, 30, 40],
    shade: [96, 16, 28],
    light: [172, 52, 58],
    horn: [216, 198, 170],
    horn_dark: [150, 132, 110],
    eye: [255, 210, 74],
    mouth: [40, 5, 10],
    fang: [226, 214, 192],
    metal: [170, 170, 186],
    metal_dark: [102, 102, 120],
    hoof: [44, 8, 16],
};

const SILHOUETTE_DEVIL: DevilPalette = DevilPalette {
    membrane: [12, 7, 18],
    rib: [7, 4, 12],
    body: [24, 12, 26],
    shade: [16, 8, 18],
    light: [46, 22, 52],
    horn: [86, 62, 110],
    horn_dark: [58, 40, 78],
    eye: [255, 74, 52],
    mouth: [8, 3, 8],
    fang: [120, 90, 110],
    metal: [70, 62, 92],
    metal_dark: [46, 40, 62],
    hoof: [10, 5, 12],
};

/// The Morning Star himself, drawn upward from the feet at (cx, feet). One
/// art unit is `s` canvas pixels; the full figure stands about 30 units tall.
fn satan(p: &mut Paint, cx: f32, feet: f32, s: f32, d: &DevilPalette) {
    let x = |u: f32| cx + u * s;
    let y = |v: f32| feet - v * s;
    // Wings behind everything: two membrane fans with ribs, kept below the
    // horns so the silhouette reads devil, not sail.
    for side in [-1., 1.] {
        tri(
            p,
            (x(side * 3.0), y(15.8)),
            (x(side * 11.5), y(23.5)),
            (x(side * 7.5), y(14.5)),
            d.membrane,
        );
        tri(
            p,
            (x(side * 7.5), y(14.5)),
            (x(side * 9.8), y(10.8)),
            (x(side * 3.0), y(11.6)),
            d.membrane,
        );
        thick(
            p,
            (x(side * 3.0), y(15.6)),
            (x(side * 11.2), y(23.2)),
            0.4,
            d.rib,
        );
        thick(
            p,
            (x(side * 3.0), y(15.4)),
            (x(side * 9.6), y(11.0)),
            0.4,
            d.rib,
        );
    }
    // Legs and hooves.
    for side in [-1., 1.] {
        span(
            p,
            x(side * 2.1) - s * 0.85,
            x(side * 2.1) + s * 0.85,
            y(0.) as i32 - 1,
            d.hoof,
        );
        for v in 1..((7.5 * s) as i32) {
            let vv = v as f32 / s;
            let w = 0.85 - vv * 0.03;
            span(
                p,
                x(side * 2.1) - w * s,
                x(side * 2.1) + w * s,
                y(vv) as i32,
                d.shade,
            );
        }
    }
    // Tail curling out to the right, spade tip joined to the curve end.
    thick(p, (x(2.4), y(7.8)), (x(6.2), y(10.2)), 0.7, d.shade);
    thick(p, (x(6.2), y(10.2)), (x(8.2), y(14.6)), 0.7, d.shade);
    tri(
        p,
        (x(8.2), y(14.6)),
        (x(9.4), y(13.4)),
        (x(7.2), y(13.2)),
        d.light,
    );
    // Torso: a tapering column with a lit left edge, a shaded right edge and
    // a belt to break the robe read.
    for step in 0..((18. - 7.) * s) as i32 {
        let v = 7. + step as f32 / s;
        let t = (v - 7.) / 11.;
        let hw = 4.6 - 2.0 * t;
        span(p, x(-hw), x(hw), y(v) as i32, d.body);
        span(p, x(-hw), x(-hw + 1.1), y(v) as i32, d.light);
        span(p, x(hw - 1.1), x(hw), y(v) as i32, d.shade);
        if (11.5..12.3).contains(&v) {
            span(p, x(-hw), x(hw), y(v) as i32, d.shade);
        }
    }
    // Arms down-out from the shoulders; the left grips the trident staff.
    for side in [-1., 1.] {
        thick(
            p,
            (x(side * 4.3), y(16.2)),
            (x(side * 7.0), y(9.8)),
            1.2,
            d.body,
        );
        span(
            p,
            x(side * 7.0) - s * 0.6,
            x(side * 7.0) + s * 0.6,
            y(9.8) as i32,
            d.shade,
        );
    }
    // Head, ears, brows, eyes, mouth with fangs.
    ellipse(p, x(0.), y(21.2), 3.1 * s, 2.5 * s, d.body);
    span(p, x(-1.6), x(1.6), y(19.4) as i32, d.body);
    span(p, x(-2.5), x(2.5), y(22.1) as i32, d.shade);
    for side in [-1., 1.] {
        tri(
            p,
            (x(side * 2.6), y(21.4)),
            (x(side * 3.9), y(21.9)),
            (x(side * 2.6), y(20.4)),
            d.body,
        );
        span(
            p,
            x(side * 1.35) - s * 0.55,
            x(side * 1.35) + s * 0.55,
            y(21.7) as i32,
            d.eye,
        );
    }
    span(p, x(-1.15), x(1.15), y(19.9) as i32, d.mouth);
    p.dot(x(-0.85) as i32, y(19.75) as i32, d.fang);
    p.dot(x(0.9) as i32, y(19.75) as i32, d.fang);
    // Horns curving up-out from the crown.
    for side in [-1., 1.] {
        thick(
            p,
            (x(side * 1.7), y(23.4)),
            (x(side * 3.1), y(26.4)),
            1.0,
            d.horn,
        );
        thick(
            p,
            (x(side * 3.1), y(26.4)),
            (x(side * 4.5), y(29.8)),
            0.8,
            d.horn,
        );
        p.dot(x(side * 4.5) as i32, y(29.8) as i32, d.horn_dark);
    }
    // Trident held in the left hand: solid shaft, crossbar, three prongs.
    for v in 2..((26. * s) as i32) {
        let vv = v as f32 / s;
        span(p, x(-7.6), x(-6.9), y(vv) as i32, d.metal);
        span(p, x(-7.6), x(-7.35), y(vv) as i32, d.metal_dark);
    }
    span(p, x(-8.8), x(-5.7), y(26.) as i32, d.metal);
    thick(p, (x(-7.25), y(26.)), (x(-7.25), y(30.2)), 0.9, d.metal);
    thick(p, (x(-8.6), y(26.)), (x(-8.1), y(29.2)), 0.8, d.metal);
    thick(p, (x(-5.9), y(26.)), (x(-6.4), y(29.2)), 0.8, d.metal);
    p.dot(x(-7.25) as i32, y(30.2) as i32, d.metal_dark);
}

fn vault_top(seed: u32, x: i32) -> i32 {
    22 + noise(seed ^ 0x41443031, x, 0, 97, 1) / 26
}

fn stalactite(seed: u32, x: i32) -> i32 {
    if x.rem_euclid(9) > 1 {
        return 0;
    }
    (hash(seed ^ (x.div_euclid(9) as u32).wrapping_mul(677)) % 34) as i32
}

fn floor_line(seed: u32, x: i32) -> i32 {
    198 + noise(seed ^ 0x464c4f31, x, 0, 61, 1) / 44
}

/// The hell cave itself: vaulted black-red rock, hanging fangs, a lava floor
/// with hot seams, and a glow that lifts toward the pit. Variant 1 swaps the
/// lava for a quiet dark ground and a violet haze.
fn hell_background(bytes: &mut [u8], seed: u32, variant: u8) {
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let t = y as f32 / HEIGHT as f32;
            let mut c = if variant == 1 {
                [
                    (9. + 6. * t) as u8,
                    (6. + 4. * t) as u8,
                    (12. + 6. * t) as u8,
                ]
            } else {
                [
                    (13. + 14. * t) as u8,
                    (6. + 6. * t) as u8,
                    (8. + 7. * t) as u8,
                ]
            };
            let top = vault_top(seed, x) - stalactite(seed, x);
            if y < top {
                c = if y > top - 3 {
                    [26, 10, 12]
                } else {
                    [10, 4, 6]
                };
            }
            let ground = floor_line(seed, x);
            if y > ground {
                c = if variant == 1 {
                    [14, 8, 18]
                } else {
                    [16, 7, 10]
                };
            }
            if variant != 1 && y >= 207 {
                let hot = hash(seed ^ (x as u32).wrapping_mul(131) ^ 0x4c415641) % 11;
                c = if hot < 2 {
                    [226, 108, 34]
                } else if hot < 5 {
                    [168, 54, 22]
                } else {
                    [116, 30, 14]
                };
                if y == 207 {
                    c = [196, 74, 26];
                }
            }
            // Pit glow: the lowest air picks up light from the lava or haze.
            if y > 150 && y < 207 && y >= top && y <= ground {
                let lift = ((y - 150) as f32 / 57.).clamp(0., 1.);
                let glow = if variant == 1 {
                    [26, 12, 40]
                } else {
                    [64, 20, 10]
                };
                c = [
                    c[0] + (glow[0] as f32 * lift) as u8,
                    c[1] + (glow[1] as f32 * lift) as u8,
                    c[2] + (glow[2] as f32 * lift) as u8,
                ];
            }
            let i = (y as usize * WIDTH + x as usize) * 4;
            bytes[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
}

/// The standing rock the devil commands from; lava laps at its sides.
fn ledge(p: &mut Paint, seed: u32, cx: i32, variant: u8) {
    if variant == 1 {
        span(p, (cx - 46) as f32, (cx + 46) as f32, 203, [22, 12, 26]);
        span(p, (cx - 42) as f32, (cx + 42) as f32, 204, [16, 9, 20]);
        return;
    }
    for y in 199..207 {
        let w = 44 - (y - 199) * 2;
        let edge = hash(seed ^ (y as u32).wrapping_mul(97)) % 5;
        span(
            p,
            (cx - w - edge as i32) as f32,
            (cx + w) as f32,
            y,
            [19, 9, 12],
        );
        if y < 201 {
            span(p, (cx - w) as f32, (cx + w) as f32, y, [30, 13, 14]);
        }
    }
}

/// Sparse embers riding the updraft; deterministic, dim, never dense.
fn embers(p: &mut Paint, seed: u32, frame: u64, variant: u8) {
    if variant == 1 {
        return;
    }
    for i in 0..12u32 {
        let h = hash(seed ^ i.wrapping_mul(7919) ^ 0x454d42);
        let x = (h % 360) as i32 + 12;
        let speed = 2 + (h >> 8) % 3;
        let age = ((frame * speed as u64 + (h >> 16) as u64) % 220) as i32;
        let y = 206 - age;
        if !(40..206).contains(&y) {
            continue;
        }
        let drift = ((age as f32 * 0.11 + i as f32).sin() * 3.).round() as i32;
        let c = if age < 90 {
            [206, 96, 34]
        } else {
            [110, 44, 22]
        };
        p.dot(x + drift, y, c);
    }
}

/// One full menu frame. `frame` advances at 10 Hz (the title gate), so the
/// pentagram completes a turn in roughly twenty seconds.
pub(super) fn title(bytes: &mut [u8], seed: u32, frame: u64, variant: u8) {
    hell_background(bytes, seed, variant);
    let mut p = Paint::new(bytes);
    let (cx, feet) = match variant {
        1 => (132, 203),
        2 => (192, 203),
        _ => (150, 203),
    };
    let silhouette = variant == 1;
    let d = if silhouette {
        &SILHOUETTE_DEVIL
    } else {
        &RED_DEVIL
    };
    let angle = frame as f32 * 0.03;
    match variant {
        1 => {
            pentagram(&mut p, cx as f32 - 10., 108., 66., -angle, true);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 4., d);
        }
        2 => {
            pentagram(&mut p, cx as f32, 156., 60., angle, false);
            pentagram(&mut p, cx as f32, 143., 30., -angle * 1.6, true);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 4., d);
        }
        _ => {
            pentagram(&mut p, cx as f32, 152., 58., angle, false);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 4., d);
        }
    }
    embers(&mut p, seed, frame, variant);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_variants_are_deterministic_opaque_and_animated() {
        for variant in 0..VARIANTS {
            let mut a = vec![0; WIDTH * HEIGHT * 4];
            let mut b = a.clone();
            title(&mut a, 41, 30, variant);
            title(&mut b, 41, 30, variant);
            assert_eq!(a, b);
            assert!(a.chunks_exact(4).all(|c| c[3] == 255));
            let mut c = a.clone();
            title(&mut c, 41, 90, variant);
            assert_ne!(a, c, "variant {variant} must animate");
        }
    }

    #[test]
    fn menu_variants_differ_and_stay_dark_outside_the_scene() {
        let mut seen = std::collections::BTreeSet::new();
        for variant in 0..VARIANTS {
            let mut a = vec![0; WIDTH * HEIGHT * 4];
            title(&mut a, 7, 12, variant);
            let bright = a
                .chunks_exact(4)
                .filter(|c| c[0] > 180 || c[1] > 180 || c[2] > 180)
                .count();
            assert!(
                bright > 40 && bright < WIDTH * HEIGHT / 3,
                "variant {variant} contrast {bright}"
            );
            seen.insert(a);
        }
        assert_eq!(seen.len(), VARIANTS as usize);
    }

    #[test]
    fn env_pick_is_bounded() {
        unsafe { std::env::set_var("EMBERFIELD_MENU_VARIANT", "1") };
        assert_eq!(current(), 1);
        unsafe { std::env::set_var("EMBERFIELD_MENU_VARIANT", "9") };
        assert_eq!(current(), DEFAULT_VARIANT);
        unsafe { std::env::remove_var("EMBERFIELD_MENU_VARIANT") };
        assert_eq!(current(), DEFAULT_VARIANT);
    }

    #[test]
    #[ignore = "Set EMBERFIELD_MENU_PREVIEW=<dir> to dump one raw RGBA frame per variant"]
    fn menu79_preview_dump() {
        let Some(dir) = std::env::var_os("EMBERFIELD_MENU_PREVIEW") else {
            return;
        };
        std::fs::create_dir_all(&dir).expect("preview dir");
        for variant in 0..VARIANTS {
            let mut a = vec![0; WIDTH * HEIGHT * 4];
            title(&mut a, 41, 24, variant);
            std::fs::write(format!("{}/menu-variant-{variant}.rgba", dir.display()), &a)
                .expect("preview frame");
        }
    }
}
