//! Main-menu title art: a hell cave backdrop, a pixel Satan roughly half the
//! screen tall, and a slow minimalist violet pentagram turning around him.
//! Pure canvas painting, deterministic per seed and frame, world state and
//! RNG are never sampled, so the menu reveals nothing about the run.
use super::*;

/// Three compositions of the same brief. The build ships the default; the
/// environment override exists so previews and QA can render each variant.
pub(super) const VARIANTS: u8 = 3;
pub(super) const DEFAULT_VARIANT: u8 = 2;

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
}

/// The cave foes' own palette: the purple bank with the ink outline, gold
/// horns and amber eyes taken straight from the enemy sprite sheets.
const RED_DEVIL: DevilPalette = DevilPalette {
    membrane: [42, 40, 62],
    rib: [74, 68, 100],
    body: [101, 77, 120],
    shade: [62, 46, 80],
    light: [148, 114, 172],
    horn: [219, 176, 98],
    horn_dark: [160, 120, 60],
    eye: [244, 218, 148],
    mouth: [20, 23, 34],
    fang: [235, 225, 205],
    metal: [182, 184, 196],
    metal_dark: [116, 118, 132],
};

const SILHOUETTE_DEVIL: DevilPalette = DevilPalette {
    membrane: [12, 7, 18],
    rib: [26, 16, 34],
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
};

const SATAN_ART: [&str; 120] = [
    "................................................................................................",
    "...........................................................................................kkk..",
    "........................................................................................kkkwrtk.",
    ".......................................................................................krwkkrk..",
    ".....................................................................................kkrkkkdk...",
    "....................................................................................ktwkkkwk....",
    ".....................................................k............................kkwkkkkktk....",
    "....................................................kkk.........................kktwkkkkktk.....",
    "...........k........................................kggk.......................ktrkkkkkkkk......",
    "..........kmk.......................................kgggk.....................ktdkkkkkkkdk......",
    ".........kdwwkk......................................kggk....................krwkkkkwkkwkk......",
    "..........kwkkwkkk....................kk.............kgdgk..................kdwwwwwwwwwwk.......",
    "..........kdkkkkwmk..................kggk.............kkkk................kkwwwwwwwwwwwrk.......",
    "...........kwkkkkwwkkk...............kggk.............kkkgk..............kmwwwwwwwwwwwwtk.......",
    "...........ktwkkwwwwdkk.............kgggk...........kkkwkkk.............kmwwwwwwwwwwwwwkk.......",
    "............kwwwwwwwwwtkk..........ktgggk...kk...kkkkkgwkkgk..........kkmwwwwwwwwwwwwwdkk.......",
    "............ktwwwwwwwwwttk.........kgggggkkkkkkkkkttttgwkkgk.........kkdwwwwwwwwwwwwwwmk........",
    ".............kwwwwwwwwwwrtk........kdwgggkkkktmmmrrmrgwkkkgk.........kdwwwwwwwwwwwwwwwmk........",
    ".............krwwwwwwwwwwwtk.......kkkgggtkkmrdddrrdkkkkkkgk........kdwwwwwwwwwwwwwwwwmk........",
    "..............kwwwwwwwwwwwdtk......kkkggwwrmddwwwwwkkkkkkrgk.......krwwwwwwwwwwwwwwwwwtk........",
    "..............kdwwwwwwwwwwwwmk.....kwkkkkkwdwwwwwwwkkkkkdmkk.....kkrwwwwwwwwwwwwwwwwwwwk........",
    "..............kdwwwwwwwwwwwwwtk....ktkkkkkwwwwwwwwwwkkkdrkkkk...kkrkkwwwwwwwwwwwwwwwwwwk........",
    "..............ktwwwwwwwwwwwwwwtk....kkkkkkwwwwwwwwwwkkdrkkkkkk.kkkwkkwwwwwwwwwwwwwwwwwwk........",
    "...............kwwwwwwwwwwwwwwwkk..kkkkkkwwwwwwwwwkkwwddkkkkkkkkkkwkkwwwwwwwwwwwwwwwwwwk........",
    "...............kwwwwwwwwwwwwwwwdkkkkkkkwwwwwkkwddwkkkdddkkkkkkkkkkwkkwwwwwwwwwwwwwwwwwwk........",
    "...............kdwwwwddddwwwwwwwrkkkkkkkwwkkkkwwddkkkwdtkkkkkkkkkkdkkwwwwwwwwwwwwwwwwwtk........",
    "...............krwwwddddddwwwwwwwtkkkkkkrwkkkkwdmdkkkwddtkkkkkkkkkrkkwwwwwwwwwwwwwwwwwtk........",
    "...............krwwwddddddwwwwwwwwkkkkkkmmdkkkwwwwkkwwdddrkkk.kkkkrkkwwwwwwwwwwwwwwwwwrk........",
    "...............krwwwddddddwwwwwwwwkkkkkkmmdkkkwwwwwwwwdddrkkk..kkkrwwwwwwwwwwwwwwwwwwwdkk.......",
    "...............krwwwwddwwwwwwwwwwtkkkkkkmwkkwwwwwwwwwwwwtkkkk....kdwwwwwdddwwwwwwwwwwwdkk.......",
    "...............krdwwwwwwwwwwwwwwwmkkkkkkwkkkwwwwwwwwkkwdkkkk....kmwwwwwddddddwwwwwwwwwwkk.......",
    "...............kmdwwwwwwwwwwwwwwwrkkkkkkdkkkwwwwwwkkkkkwkkk....kkwwwwwwwddddddwwwwwwwwwk........",
    "...............ktmwwwwwwwwwwwwwwwwkkkkkktkkkeeewwkkkeeewmkk..kkkdwwwwwwwwwddddddwwwwwwk.........",
    "................ktwwwwwwwwddddwwwwdkkkkkkrkkeeewkkkkeeewdmkkkkkrwwwdddwwwwwddddddwwwtk..........",
    "................ktmwwwwwwdddddwwwwwmkkkkkkwkkkkkkkkkkkwdddmkkkmdwwddddddwwwwdddddwwwwk..........",
    ".................ktddwwwdddddwwwwwwwkkkkkkkkkkkkkkkkkwdddddddddddddddddddwwwwddddwwwk...........",
    ".................kkddwwwdddddwwwwwwkwmkkkkkkkkkkkkwwwddddddddddddddddddddwwwwddddddkk...........",
    "..................krdwwddddddwwwwwwkkwmkkktkkkkkkwddddddddddddddddddddddddwwwwddddmkk...........",
    "..................kmdwwddddddwwwwwwwwwwrmmwkkkkkdddddddddddddddddddddddddddwwwwdddtk............",
    "..................ktdwwdddddwwwwddwwwwddddwkkkddddddddddddddddddddddddddddddwwwwdddk............",
    "..................kktddddddwwwddddwwwmmddddwwddddddddddddddddddddddddddddddddwwwdddk............",
    ".................kkkkrddddddwdddddddmmmdddddddddddddddddddddddddddddddddddddddwwdddk............",
    "..................kkkkrddddddddddddrmddddddddddddddddddddddddddddddddddddddddddddddk............",
    "....................kkkrddddddddddddddddddddddddddddddddddwwwddddddddddddddddddddddk............",
    "......................ktdddddddddddddddddddddddddddddddddwkkwwdddddddddddtdddddmrdkk............",
    "......................kkddddddddddddddddddddddddddddddddwkkkkdddddddddddtttddddkkkkk............",
    "......................ktdddddddddddwdddddddddddddddddddwwkkkwdddddddddddttttddkkkkkk............",
    "......................kkddddmdddrdwwwddddddwwwwwwwwwwwwkkkkkwdddddddddddmttttkk..kk.............",
    "......................kkmdddddddddkkwwwwdddwwwwwwwwwwwwkkkkkkwdddddddddddttttkkk................",
    "......................kkkkkkkkkktdkkkwwwddddwwwwwwwwwwwwwwkkkwwdddddddddddtttkkk................",
    ".......................kkk.....kmdkkkkddddddddddddddwwwwwwkkkkwwddddddddddttkkk.................",
    "...............................kmdkkkddddddddddddddddwwwwwwkkkkwwwdddddddmdkkk..................",
    "...............................ktwkkwddddddddddddddddwwwwwwkkkkkwwwwdddddddkk...................",
    "...............................ktkkwwwwddddddddddddddwwwwwwkkkkkkkkwwdddddtk....................",
    "..............................kkmkkwwwwdddddddddddddddwwwwkkkkkkwkkkwdddddrk....................",
    "..............................kkrkkwwwddddddddddddddddwwwkkkkkkkkwkwdddddddk....................",
    "..............................kkdkkwwwddddddddddddddddwwkkkwkkkkkkdddddddddk....................",
    "..............................kdkkkwwwwwddddddddddddddwwwkdkkkkkkkdddddddddk....................",
    ".............................kdwkkkwwwwwwddddddddddddwwwwdkkkk...kwwdddddddrk...................",
    "............................kwwwkkkwwwwwwdddddddddddwwwwwwkk....kkwwwdddddddmk..................",
    "...........................kwwwkkkkwwwwwwdddddddddddwwwwwwk.....kkkkwwwwwwwwdkk.................",
    "..........................kmwkkkkkkwwwwwwwdddddddddwwwwwwwk......kwkkwwwwwwwwmk.................",
    ".........................ktwkkkkkkwwwwwwwwddddddddwwwwkkwkk......kwkkkkwwwwwwdk.................",
    ".........................kwkkkkkkkwwwwwwwwddddwdwwwwwkkkkgk......kkkkkkkkwkkwdk.................",
    ".........................kkkkkkkkkwwwwwwwdddwwwwwkkkkkkkkdk......kkkkkkkkkkkkrk.................",
    "........................kkkkkkkkkwwwkwwwdddwwwwwkkkkkkkkkkgk......kkkkkkkkkkktk.................",
    ".......................kktkkkkkkkwwkkkwwmmwwwwkkkkkkkkkkkkmk......kkkkkkkkkkwkk.................",
    ".......................ktkkkkkkkkkkkkkwdmmwwkkkkkkkkkkkkkwmkk....ktkkkkkkkkktk..................",
    ".......................kwkkkkkkkkkkkkkwddwkkkkkkkkkkkkkkwdmkk....kwkkkkkkkktk...................",
    "......................ktkkkkkkkrkkkkkkkwwkkkkkkkkkkkdddddddkk..kkwwwwkkkkkdk....................",
    ".....................ktkkkkkkkrtmkkkkkkkkkkkkkkkkkwddddddddmkkkkwwwwwwkkkdkk....................",
    "....................kwkkkkkkkkkmmkkkkkkkkkkkkkkkkwddddddddddkkkwkwwwddwwdkk.....................",
    "...................kwkkkkkkkkdkkwkkkkkkkkkkkkkkkwddddddddddddddkkkwwddwwtk......................",
    "..................ktkkkkkkkkkklwwkkkkkkkkkkkkkkkwdddddddddddddwkkkwwddwwtk......................",
    "..................ktkkkkkkkkkktmwkkkkkkkkkkkkkkwwddddddddddwwwkkkkwwddwwtk......................",
    "..................ktkkkkkkkkkrmwwkkkkkkkkkkkkkkwwddddddddddwkkkkwwwwwwwwtk......................",
    "..................ktkkkkkkkkkwwwwwkkkkkkkkkkkkkwdddddddddddwkkkwwwwwwwwwtk......................",
    "..................kwkkkkkkkkkkwwwwkkkkkkkkkkkkwwdddddddddddwkkkwwwwkkwwwwk......................",
    ".................krkkrrwkkmwkkwwwwwkkkkkkkkkkkwwwdddddddddddwkkkwwrkkkkwwk......................",
    "................ktkkmkkttkkktwwwwwwwkkkkkkkkkkwwwdddddddddddwwkwwwwwkkkkk.......................",
    "...............ktkkmkkkkkkkkktwwwwwwkkkkkkkkkkwwwdddddddddddddddwwwkkkkk........................",
    "..............ktkkdkk.......kkwwwwwwkkkkkkkkkkwwwwddddddddddddrmrkkkkkk.........................",
    ".............ktkkwkk.........kwwwwwwkkkkkkkkkkkwwwddddddddddddddddk.............................",
    "............kkkkkkk..........kwwwwwwwkkkkkkkkkkwwdddddddddddddddddkk............................",
    "...........kkwkktk...........kwwwwwwwkkkkkkkkkkkwwdddddddddddddddmkk............................",
    "..........kkdkkkk............kwwwwwwwkkkkkkkkkkkwwwwddddddddddddmmmk............................",
    ".........kkdkktk.............kwwwwwwwkkkkkkkkkkkwwwwwwddddddddddmmmkk...........................",
    ".......kkkdkkdk..............kwwwwwwwwkkkkkkkkkkwwwwwwwdddddddddmmmkk...........................",
    "......kdwwwkdkk..............kwkwwwwwwwkkkkkkkkkwwwwwwwwwwddddddmmmkk...........................",
    ".....kdwwwwwkk...............kmkkwwwwwwkkkkkkkkkkwwwwwwwwwwwddmmmmmkk...........................",
    ".....kdwwwwtk................ktkkkwwwwwkkkkkkkkkkwwwwwwwwwwwwddmmmkk............................",
    "....kmwwwwtk..................kwkkkwwwkkkkkkkkkkkkwwwwwwkkwwwwdmmkk.............................",
    "...kkwwwwtk...................ktkkkkwwkkkkkkkkkkkkwwwwwwkkkkwwrkkk..............................",
    "...kktwdtk.....................kkkkkkkkkkkkkkkwrwkkkkwwwwkkkwwwkk...............................",
    "...ktktkk......................ktkkkkkkkkkkkkktkkkkkkkwwwwwkkwwk................................",
    "....kkkk.......................kkkkkkkkkkkkkkkkkktkkkkkwwwwwkwwk................................",
    "................................kkkkkkkkkkkkkkk..ktkkkkwwwwkwwrk................................",
    "................................kkkkkkkkkkkkmk....ktkkkkwwkkkwwrk...............................",
    "................................kkkkkkkkkkkrkk.....kdkkkkkkkkkwwrk..............................",
    "................................kkkkkkkkkkkrk......kkkkkkkkkkkwwddkk............................",
    "..............................kkwkkkkkkkkkkkk.......kkkkkkkkkkwwddddk...........................",
    ".............................kwkkkkkkkkkkkkkk........kwkkkkkkkwwwddddk..........................",
    ".............................kwkkkkkkkkkkkkktk.......kwkkkkkkkwwwwwwdtk.........................",
    ".............................krkkkkkkkkkkkkkwk.......kwkkkkkkkwwwwwwwmk.........................",
    ".............................ktkkkkkkkkkkkkkkk.......kkkkkkkkkkwwwwwwwk.........................",
    ".............................ktkkkkkkkkkkkkkkdk......kkkkkkkkkkkkkwwkwk.........................",
    ".............................ktkkkkkkkkkkkkkkdk......kkkkkkkkkkkkkkkkkk.........................",
    ".............................kkkkkkkkkkkkkkkkdk......kkkkkkkkkkkkkkkkkk.........................",
    "..............................ktkkkkkkkkkkkkkrk......ktkkkkkkkkkkkkkkrk.........................",
    "...............................kkkkkkkkkkkkkkmk......kkkkkkkkkkkkkkkktk.........................",
    "...............................kkkkkkkkkkkkkktk.......krkkkkkkkkkkkkkkk.........................",
    "................................krkkkkkkkkkkkkk.......kkkkkkkkkkkkkkkkk.........................",
    "................................ktkkkkkkkkkkkk.........kkrkkkkkkkkkkkkk.........................",
    "................................ktkkkkkkkkkrk...........kkwkkkkkkkkkkkk.........................",
    "................................kkkkkkkkkkkkk............kkkkkkkkkkkkkk.........................",
    ".................................kkkkkkkkktk..............kkkkkkkkkkktk.........................",
    ".................................kkkkkkkkkkk...............ktkkkkkkkktk.........................",
    ".................................kkkkkkkkkk................kkkkkkkkkkkk.........................",
    ".................................kkkkkkkkkk.................kkkkkkkkkkk.........................",
    "................................kkkkkkkkkwk.................kkkkkkwkkkk.........................",
];

/// The Morning Star himself, drawn upward from the feet at (cx, feet). One
/// art unit is `s` canvas pixels; the sprite stands 40 units tall.
fn satan(p: &mut Paint, cx: f32, feet: f32, s: i32, d: &DevilPalette) {
    let (w, h) = (96i32, 120i32);
    let x0 = (cx - w as f32 * s as f32 / 2.) as i32;
    let y0 = feet as i32 - h * s;
    for (row, line) in SATAN_ART.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let c = match ch {
                'k' => d.mouth,
                'd' => d.shade,
                'm' => d.body,
                'l' => d.light,
                'e' => d.eye,
                'g' => d.horn,
                't' => d.metal,
                'w' => d.membrane,
                'r' | 'b' => d.rib,
                'f' => d.fang,
                _ => continue,
            };
            let px = x0 + col as i32 * s;
            let py = y0 + row as i32 * s;
            for dy in 0..s {
                span(p, px as f32, (px + s) as f32 - 1., py + dy, c);
            }
        }
    }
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
            pentagram(&mut p, cx as f32, 140., 76., -angle, true);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 1, d);
        }
        2 => {
            pentagram(&mut p, cx as f32, 140., 80., angle, false);
            pentagram(&mut p, cx as f32, 140., 90., -angle * 1.6, true);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 1, d);
        }
        _ => {
            pentagram(&mut p, cx as f32, 140., 78., angle, false);
            ledge(&mut p, seed, cx, variant);
            satan(&mut p, cx as f32, feet as f32, 1, d);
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
