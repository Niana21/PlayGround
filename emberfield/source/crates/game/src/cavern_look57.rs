//! Original material art direction: quiet polygonal masses, broken bevels,
//! non-colliding rear silhouettes, actual-material animation and hero poses.
use super::*;
use emberfield_sim::cave_world::Province;
pub(super) const HERO: &[u8] = include_bytes!("../../../assets/cave/hero57.rgba");
/// Jittered anisotropic plates. Edges are interrupted; never a black crack net.
pub(super) fn stratum(seed: u32, x: i32, y: i32, soil: bool, b: Biome) -> usize {
    landscape75::stratum(seed, x, y, soil, b)
}

fn mix(a: [u8; 3], b: [u8; 3], t: u16, n: u16) -> [u8; 3] {
    std::array::from_fn(|k| ((a[k] as u16 * (n - t) + b[k] as u16 * t) / n) as u8)
}
/// Actual shape bevel. All shading remains INSIDE the material silhouette.
#[cfg(test)]
pub(super) fn stone(g: &Cave, x: i32, y: i32, m: Matter, c: [u8; 3]) -> [u8; 3] {
    if !matches!(m, Matter::Rock | Matter::Soil) {
        return c;
    }
    stone_with_deposit(g, x, y, m, c, cave::habitat::deposit(g.world.seed, x, y))
}
pub(super) fn stone_with_deposit(
    g: &Cave,
    x: i32,
    y: i32,
    m: Matter,
    mut c: [u8; 3],
    deposit: cave::habitat::Deposit,
) -> [u8; 3] {
    if !matches!(m, Matter::Rock | Matter::Soil) {
        return c;
    }
    let get = |dx, dy| g.field.get(x + dx, y + dy);
    let above = get(0, -1);
    let below = get(0, 1);
    let left = get(-1, 0);
    let right = get(1, 0);
    let top = above == Matter::Air;
    let bottom = below == Matter::Air;
    let h = hash(
        g.world.seed
            ^ (x.div_euclid(3) as u32).wrapping_mul(197)
            ^ (y.div_euclid(2) as u32).wrapping_mul(7919),
    );
    let rim = match (m, Biome::at(y as f32)) {
        (Matter::Soil, _) => [130, 119, 79],
        (_, Biome::Mine) => [124, 132, 117],
        (_, Biome::Cistern) => [121, 151, 157],
        (_, Biome::Cinders) => [145, 125, 137],
    };
    if top {
        c = mix(c, rim, if h.is_multiple_of(5) { 1 } else { 2 }, 5);
    } else if get(0, -2) == Matter::Air && h % 5 < 2 {
        c = mix(c, rim, 1, 7);
    } else if bottom || right == Matter::Air {
        c = c.map(|v| (v as u16 * 72 / 100) as u8);
    } else if left == Matter::Air && h % 7 < 4 {
        c = mix(c, rim, 1, 8);
    }
    // Short overhead shelter shadow, not a global black contour or fake cavity.
    if above.solid() && left == Matter::Air && get(-1, -2).solid() {
        c = c.map(|v| (v as u16 * 86 / 100) as u8);
    }
    if [above, right, left].contains(&Matter::Water) {
        c = water_stain(c);
    } else {
        c = chemical_stain(g, x, y, above, right, left, c);
    }
    // Keep geological deposits readable but stop uniformly bright grit.
    use cave::habitat::Deposit;
    let shift = match deposit {
        Deposit::Clay if m == Matter::Soil => (6_i16, 0, -2),
        Deposit::Humus if m == Matter::Soil => (-7, 1, -3),
        Deposit::Salt => (2, 4, 8),
        Deposit::Sulfur => (7, 6, -5),
        Deposit::Gold | Deposit::Coal => vein_glint(g, x, y, deposit == Deposit::Gold),
        _ => (0, 0, 0),
    };
    c = [
        (c[0] as i16 + shift.0).clamp(0, 255) as u8,
        (c[1] as i16 + shift.1).clamp(0, 255) as u8,
        (c[2] as i16 + shift.2).clamp(0, 255) as u8,
    ];
    c
}
/// Noita liquid_stains: wet walls carry a trace of the touching liquid.
/// The frozen-era Water darkening keeps its exact historical formula.
pub(super) fn water_stain(c: [u8; 3]) -> [u8; 3] {
    [
        (c[0] as u16 * 79 / 100) as u8,
        (c[1] as u16 * 9 / 10) as u8,
        c[2].saturating_add(5),
    ]
}
/// New-material stains only: blood, acid, oil, sludge, alcohol, lava.
pub(super) fn chemical_stain(
    g: &Cave,
    x: i32,
    y: i32,
    above: Matter,
    left: Matter,
    right: Matter,
    mut c: [u8; 3],
) -> [u8; 3] {
    let near = |m: Matter| above == m || left == m || right == m;
    let s =
        hash(g.world.seed ^ (x as u32).wrapping_mul(2654435761) ^ (y as u32).wrapping_mul(40503));
    if near(Matter::Lava) {
        // Scorched rock beside lava, cooling with distance from the vein.
        let heat = if s.is_multiple_of(3) { 16 } else { 9 };
        c = [
            c[0].saturating_add(heat),
            c[1].saturating_add(heat / 4),
            (c[2] as u16 * 88 / 100) as u8,
        ];
    } else if near(Matter::Blood) {
        c = [
            c[0].saturating_add(if s.is_multiple_of(4) { 18 } else { 10 }),
            (c[1] as u16 * 82 / 100) as u8,
            (c[2] as u16 * 82 / 100) as u8,
        ];
    } else if near(Matter::Oil) {
        c = [
            (c[0] as u16 * 86 / 100) as u8 + 3,
            (c[1] as u16 * 86 / 100) as u8,
            (c[2] as u16 * 86 / 100) as u8,
        ];
    } else if near(Matter::Sludge) {
        c = [
            (c[0] as u16 * 92 / 100) as u8,
            c[1].saturating_add(6),
            (c[2] as u16 * 88 / 100) as u8,
        ];
    } else if near(Matter::Acid) {
        c = [
            c[0].saturating_add(8),
            c[1].saturating_add(12),
            c[2].saturating_add(4),
        ];
    } else if near(Matter::Alcohol) {
        c = [
            c[0].saturating_add(5),
            c[1].saturating_add(5),
            c[2].saturating_add(9),
        ];
    }
    c
}
/// Noita gold and coal veins: rare bright nuggets inside a dimmed matrix.
pub(super) fn vein_glint(g: &Cave, x: i32, y: i32, gold: bool) -> (i16, i16, i16) {
    let s = hash(g.world.seed ^ (x as u32).wrapping_mul(8191) ^ (y as u32).wrapping_mul(131071));
    if gold {
        if s % 11 < 2 { (40, 31, -8) } else { (6, 4, -4) }
    } else if s % 9 < 2 {
        (-38, -36, -30)
    } else {
        (-8, -8, -7)
    }
}
/// Render colour alpha straight from Noita materials.xml <graphics color>:
/// water A0376259, acid 4B00ed32, oil e63D3728. Lava stays opaque.
pub(super) fn liquid_alpha(m: Matter) -> Option<u16> {
    match m {
        Matter::Water => Some(160),
        Matter::Acid => Some(75),
        Matter::Oil => Some(230),
        Matter::Alcohol => Some(150),
        Matter::Sludge => Some(238),
        Matter::Blood => Some(235),
        _ => None,
    }
}
/// Semi-transparent liquid body: the biome backdrop shows through, exactly
/// like Noita's alpha-carrying material colours. Shared by both rasters.
pub(super) fn translucent_liquid(g: &Cave, x: i32, y: i32, m: Matter, c: [u8; 3]) -> [u8; 3] {
    match liquid_alpha(m) {
        None => c,
        Some(a) => {
            let bg = backdrop(g, x, y);
            std::array::from_fn(|k| {
                ((c[k] as u16 * a + bg[k] as u16 * (255 - a) + 127) / 255) as u8
            })
        }
    }
}
/// Deep silhouettes are distinct large masses, with the quiet rear face inside.
/// Coordinates and contrast are stable; not a camera vignette or physical wall.
pub(super) fn background(seed: u32, x: i32, y: i32, p: Province) -> [u8; 3] {
    landscape75::background(seed, x, y, p)
}
/// Original two forest distances with irregular crown groups, no physical trees.
pub(super) fn forest(seed: u32, x: i32, y: i32, mut c: [u8; 3]) -> [u8; 3] {
    for (period, ground, base, col) in [(73, 157, 105, [35, 48, 52]), (57, 158, 83, [26, 43, 43])] {
        let q = x.div_euclid(period);
        for k in q - 1..=q + 1 {
            let z = hash(seed ^ (k as u32).wrapping_mul(11587) ^ period as u32);
            if z.is_multiple_of(7) {
                continue;
            }
            let cx = k * period + period / 2 + (z % 17) as i32 - 8;
            let top = base + ((z >> 8) % 26) as i32;
            let dy = y - top;
            let dx = x - cx;
            if dy < 0 || y >= ground {
                continue;
            }
            let trunk = dx.abs() <= 1 + (ground - y) / 43;
            let crown = if z.is_multiple_of(3) {
                // Overlapping offset lobes; interruptions belong to the edge,
                // not to diagonal holes across the entire crown.
                let rag = (hash(
                    z ^ (dx.div_euclid(2) as u32).wrapping_mul(173)
                        ^ (dy.div_euclid(2) as u32).wrapping_mul(919),
                ) % 3) as i32
                    - 1;
                [
                    (0, 12, 10, 12),
                    (-8, 22, 9, 11),
                    (8, 22, 10, 10),
                    (-5, 31, 9, 8),
                    (5, 31, 10, 8),
                ]
                .iter()
                .any(|&(cx, cy, rx, ry)| {
                    let a = dx - cx;
                    let b = dy - cy;
                    a * a * ry * ry + b * b * rx * rx < (rx * rx * ry * ry) + (rag * rx * ry * 5)
                })
            } else {
                let width = ((dy * 2 / 5).min(21) - (dy.rem_euclid(11) / 3)).max(0);
                dx.abs() <= width && dy < ground - top - 8
            };
            if trunk || crown {
                c = col;
            }
        }
    }
    c
}
/// Noita-style per-material surface animation for the new chemical liquids.
/// Deterministic per (tick, x, y); the frozen-era liquids fall through to the
/// historical water/oil logic unchanged.
fn new_liquid_surface(g: &Cave, x: i32, m: Matter) -> Option<usize> {
    let t = (g.tick / 4) as i32;
    Some(match m {
        // Glowing cracks drifting slowly over a darker crust.
        Matter::Lava => {
            let drift = (x + t / 2).rem_euclid(53);
            if drift < 4 && hash((x as u32) ^ (t as u32) ^ 0x1a7a) & 3 < 2 {
                4
            } else if drift < 4 {
                3
            } else {
                2
            }
        }
        // Fast acid fizz.
        Matter::Acid => {
            let fizz = (x * 5 + t * 3).rem_euclid(17);
            if fizz < 2 {
                4
            } else if fizz < 6 {
                3
            } else {
                2
            }
        }
        // Slow dark ripples.
        Matter::Blood => {
            let ripple = (x + t).rem_euclid(31);
            if ripple < 2 { 3 } else { 1 }
        }
        // Murk: mostly flat with rare slow swirls.
        Matter::Sludge => {
            let murk = (x / 2 + t / 3).rem_euclid(23);
            if murk < 2 { 2 } else { 1 }
        }
        // Clear and quicker than water.
        Matter::Alcohol => {
            let q = (x + t * 2).rem_euclid(19);
            if q < 2 { 4 } else { 3 }
        }
        _ => return None,
    })
}
/// Noita-style body animation for the new chemical liquids: lava convection
/// hotspots, acid bubbles, murk swirls. Frozen-era liquids return None.
fn new_liquid_body(g: &Cave, x: i32, y: i32, m: Matter) -> Option<usize> {
    let t = (g.tick / 4) as i32;
    Some(match m {
        Matter::Lava => {
            let blob = (x / 7 + y / 5 - t / 2).rem_euclid(11);
            if blob < 2 {
                3
            } else if blob < 4 {
                2
            } else {
                1
            }
        }
        Matter::Acid => {
            let fizz = hash((x as u32) ^ ((y as u32) << 8) ^ ((t as u32).wrapping_mul(7))) % 23;
            if fizz < 2 {
                4
            } else if fizz < 6 {
                3
            } else {
                2
            }
        }
        Matter::Blood => {
            if (x + y).rem_euclid(17) < 2 && t % 3 == 0 {
                2
            } else {
                1
            }
        }
        Matter::Sludge => {
            if (x / 3 - y + t / 4).rem_euclid(19) < 2 {
                2
            } else {
                1
            }
        }
        Matter::Alcohol => {
            if (x + t).rem_euclid(13) < 2 {
                3
            } else {
                2
            }
        }
        _ => return None,
    })
}
pub(super) fn liquid_index(g: &Cave, x: i32, y: i32, m: Matter, top: bool) -> usize {
    let tick = (g.tick / 4) as i32;
    if top {
        if let Some(i) = new_liquid_surface(g, x, m) {
            return i;
        }
        let q = (x + tick).rem_euclid(if m == Matter::Water { 29 } else { 47 });
        return if q < 3 {
            4
        } else if m == Matter::Oil && q >= 10 {
            2
        } else {
            3
        };
    }
    if let Some(i) = new_liquid_body(g, x, y, m) {
        return i;
    }
    if m == Matter::Water && g.field.get(x - 2, y) != m && g.field.get(x + 2, y) != m {
        return if (y - tick * 2 + x.rem_euclid(3)).rem_euclid(13) < 3 {
            3
        } else {
            2
        };
    }
    let shallow = (1..=4).any(|d| g.field.get(x, y - d) != m);
    if shallow {
        if (x / 3 + y + tick / 3).rem_euclid(37) < 2 {
            3
        } else {
            2
        }
    } else {
        1
    }
}
pub(super) fn flame_index(x: i32, y: i32, t: u32) -> usize {
    let flow = (y * 2 - x.div_euclid(3) - (t / 2) as i32).rem_euclid(17);
    if flow < 3 {
        4
    } else if flow < 10 {
        3
    } else {
        2
    }
}
/// Cosmetic falling glints start only below actual exposed Water, stop at any
/// non-Air cell and do not emit material, moisture, damage, sound or light.
/// Noita-style biome weather: mine dust sifting under overhangs, ceiling
/// drips in the flooded depth, embers rising off hot ground in the ash.
/// Pixel-only, seeded phases; every lit pixel is verified Air; never emit
/// material, heat, damage, sound or light.
///
/// Anchor grid is world-locked (camera-aligned sampling would re-hash different
/// world cells every frame while the camera moves, making particles flicker and
/// appear to multiply). Drift uses triangle waves, so a glint never teleports
/// back to its anchor at the end of a phase.
fn glide(age: i32, span: i32) -> i32 {
    let t = (age * 2).rem_euclid(span * 2);
    if t >= span { span * 2 - t } else { t }
}
pub(super) fn weather(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    let x0 = ox - ox.rem_euclid(6);
    let y0 = oy - oy.rem_euclid(6);
    for y in (y0..oy + HEIGHT as i32).step_by(6) {
        for x in (x0..ox + WIDTH as i32).step_by(6) {
            if g.field.get(x, y) != Matter::Air {
                continue;
            }
            let z =
                hash(g.world.seed ^ (x as u32).wrapping_mul(2837) ^ (y as u32).wrapping_mul(947));
            // Provincial ambient life: fireflies drift through the timber half
            // of the mine band; fungal spores rise through the mycelium half of
            // the flooded band. Cosmetic only, every pixel verified Air, no
            // material, heat, damage, sound or light. The province hash is only
            // paid where the biome band can actually host life.
            let biome = Biome::at(y as f32);
            if biome == Biome::Mine
                && z.is_multiple_of(43)
                && Province::at(g.world.seed, x, y) == Province::Timber
            {
                let age = (g.tick.wrapping_add(z) % 97) as i32;
                let xx = x + (((z >> 4) % 7) as i32 - 3) * glide(age, 11) / 11;
                let yy = y + (((z >> 8) % 5) as i32 - 2) * glide(age + 17, 7) / 7;
                if g.field.get(xx, yy) == Matter::Air {
                    let pulse = if age % 24 < 12 {
                        [196, 178, 96]
                    } else {
                        [96, 88, 54]
                    };
                    p.dot(xx - ox, yy - oy, pulse);
                }
            } else if biome == Biome::Cistern
                && z.is_multiple_of(31)
                && Province::at(g.world.seed, x, y) == Province::Mycelium
            {
                let age = (g.tick.wrapping_add(z) % 61) as i32;
                let xx = x + (((z >> 6) % 5) as i32 - 2) * glide(age, 19) / 19;
                let yy = y - age / 3;
                if g.field.get(xx, yy) == Matter::Air {
                    p.dot(
                        xx - ox,
                        yy - oy,
                        if age < 40 {
                            [142, 122, 168]
                        } else {
                            [86, 74, 104]
                        },
                    );
                }
            }
            let above = g.field.get(x, y - 1);
            // Surface valley: drifting pollen motes over the grass, felt as a
            // light wind rather than weather. Cosmetic only, world-locked.
            if y < emberfield_sim::cave_world::GRID_TOP as i32 && z.is_multiple_of(23) {
                let age = (g.tick.wrapping_add(z) % 83) as i32;
                let xx = x + glide(age, 31) - 8;
                let yy = y + ((z >> 6) % 5) as i32 - 2 + glide(age + 29, 13) / 4;
                if g.field.get(xx, yy) == Matter::Air {
                    let soft = if age % 33 < 16 {
                        [168, 178, 122]
                    } else {
                        [116, 124, 96]
                    };
                    p.dot(xx - ox, yy - oy, soft);
                }
            }
            match biome {
                Biome::Mine => {
                    if !above.solid() || !z.is_multiple_of(7) {
                        continue;
                    }
                    let age = (g.tick.wrapping_add(z) % 29) as i32;
                    let xx = x + (((z >> 5) % 3) as i32 - 1) * glide(age, 9) / 9;
                    let yy = y + age / 2;
                    if g.field.get(xx, yy) == Matter::Air {
                        p.dot(
                            xx - ox,
                            yy - oy,
                            if age < 19 { [86, 88, 73] } else { [54, 56, 49] },
                        );
                    }
                }
                Biome::Cistern => {
                    if !above.solid() || !z.is_multiple_of(7) {
                        continue;
                    }
                    let age = (g.tick.wrapping_add(z) % 53) as i32;
                    if age > 25 {
                        continue;
                    }
                    let dy = age * age / 10 + 1;
                    let yy = y + dy;
                    if g.field.get(x, yy) == Matter::Air {
                        p.dot(x - ox, yy - oy, [94, 146, 156]);
                        if dy > 3 {
                            p.dot(x - ox, yy - 1 - oy, [44, 82, 96]);
                        }
                    }
                }
                Biome::Cinders => {
                    // Settling volcanic ash through open air, independent of
                    // the embers rising from lava below.
                    if above == Matter::Air && z.is_multiple_of(9) {
                        let age = (g.tick.wrapping_add(z) % 91) as i32;
                        let xx = x + ((z >> 9) % 5) as i32 - 2 + glide(age, 23) / 5;
                        let yy = y + age / 3;
                        if g.field.get(xx, yy) == Matter::Air {
                            p.dot(
                                xx - ox,
                                yy - oy,
                                if age % 29 < 15 {
                                    [96, 92, 90]
                                } else {
                                    [62, 60, 60]
                                },
                            );
                        }
                    }
                    let below = g.field.get(x, y + 1);
                    if (!below.solid() && below != Matter::Lava)
                        || !(below == Matter::Lava || g.field.hot(x, y + 1))
                        || !z.is_multiple_of(7)
                    {
                        continue;
                    }
                    let age = (g.tick.wrapping_add(z) % 37) as i32;
                    if age > 18 {
                        continue;
                    }
                    let xx = x + (((z >> 7) % 5) as i32 - 2) * glide(age, 8) / 8;
                    let yy = y - (age / 2 + 1);
                    if g.field.get(xx, yy) == Matter::Air {
                        p.dot(
                            xx - ox,
                            yy - oy,
                            if age < 11 {
                                [174, 94, 46]
                            } else {
                                [104, 54, 40]
                            },
                        );
                    }
                }
            }
        }
    }
}
pub(super) fn wet_glints(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    let x0 = ox - ox.rem_euclid(5);
    let y0 = oy - oy.rem_euclid(5);
    for y in (y0..oy + HEIGHT as i32).step_by(5) {
        for x in (x0..ox + WIDTH as i32).step_by(5) {
            if g.field.get(x, y) != Matter::Water || g.field.get(x, y + 1) != Matter::Air {
                continue;
            }
            let z =
                hash(g.world.seed ^ (x as u32).wrapping_mul(1717) ^ (y as u32).wrapping_mul(611));
            if !z.is_multiple_of(3) {
                continue;
            }
            let age = (g.tick.wrapping_add(z) % 43) as i32;
            if age > 17 {
                continue;
            }
            let dy = age * age / 18 + 1;
            let mut clear = true;
            for yy in y + 1..=y + dy {
                if g.field.get(x, yy) != Matter::Air {
                    clear = false;
                    break;
                }
            }
            if clear {
                p.dot(x - ox, y + dy - oy, [72, 124, 139]);
                if dy > 2 {
                    p.dot(x - ox, y + dy - 1 - oy, [32, 65, 81]);
                }
            }
        }
    }
}
/// Cosmetic embers above exposed Lava and fizz bubbles above exposed Acid.
/// Pixel-only, seeded phases; never emit material, heat, damage, sound or
/// light, and every lit pixel is verified Air, like wet_glints.
pub(super) fn chemical_glints(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for y in (oy..oy + HEIGHT as i32).step_by(4) {
        for x in (ox..ox + WIDTH as i32).step_by(4) {
            let m = g.field.get(x, y);
            if !matches!(m, Matter::Lava | Matter::Acid) || g.field.get(x, y + 1) != Matter::Air {
                continue;
            }
            let z =
                hash(g.world.seed ^ (x as u32).wrapping_mul(1913) ^ (y as u32).wrapping_mul(733));
            if !z.is_multiple_of(3) {
                continue;
            }
            let rising = m == Matter::Lava;
            let span: i32 = if rising { 23 } else { 9 };
            let age = (g.tick.wrapping_add(z) % (span as u32 + 7)) as i32;
            if age > span {
                continue;
            }
            let dy = if rising {
                age * age / 12 + 1
            } else {
                age / 2 + 1
            };
            let mut clear = true;
            for yy in y + 1..=y + dy {
                if g.field.get(x, yy) != Matter::Air {
                    clear = false;
                    break;
                }
            }
            if !clear {
                continue;
            }
            let color = if rising {
                let r = (248 - dy * 8).max(120);
                let gr = (132 - dy * 4).max(36);
                [r as u8, gr as u8, 26]
            } else {
                [96, 190, 70]
            };
            p.dot(x - ox, y + dy - oy, color);
            if rising && dy > 3 {
                p.dot(x - ox, y + dy - 1 - oy, [96, 42, 18]);
            }
        }
    }
}
/// Preserve family52 drawings but use individual seeded phases and distinct
/// cadence. A real attack warning holds a readable anticipation pose; this
/// never changes the actual attack timer, hitbox or projectile emission.
pub(super) fn enemy_clock(foe: &cave::Foe, tick: u32, seed: u32) -> u32 {
    if foe.flash > 0. || foe.stagger > 0. {
        return 0;
    }
    if foe.warning < 0. {
        return 12;
    }
    if foe.recovery > 0. {
        return 20;
    }
    let phase = hash(
        seed ^ (foe.origin.x as u32).wrapping_mul(181) ^ (foe.origin.y as u32).wrapping_mul(919),
    ) % 6;
    let period = match foe.kind {
        0 => 3,
        1 => 8,
        2 => 10,
        3 => 2,
        _ => 7,
    };
    let frame = if foe.warning > 0. {
        if foe.warning > 0.28 { 2 } else { 4 }
    } else {
        ((tick / period) + phase) % 6
    };
    frame * 4
}
#[derive(Default)]
pub(super) struct ActorMotion {
    seed: Option<u32>,
    last: Option<(u32, V2)>,
    phase: f32,
}
impl ActorMotion {
    pub(super) fn frame(&mut self, g: &Cave) -> usize {
        if self.seed != Some(g.world.seed) {
            self.seed = Some(g.world.seed);
            self.last = None;
            self.phase = 0.;
        }
        if let Some((tick, at)) = self.last
            && tick != g.tick
        {
            let d = (g.pos.x - at.x).abs();
            if g.grounded && d < 32. {
                self.phase = (self.phase + d / 4.).rem_euclid(6.);
            }
        }
        self.last = Some((g.tick, g.pos));
        if !g.grounded && g.vel.y.abs() > 5. {
            12 + (g.tick as usize / 5) % 6
        } else if g.grounded && g.vel.x.abs() > 3. {
            self.phase as usize % 6
        } else {
            6 + (g.tick as usize / 10) % 6
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hero_has_eighteen_new_distinct_poses_with_binary_alpha() {
        assert_eq!(HERO.len(), 18 * 1536);
        let all = HERO
            .chunks_exact(1536)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(all.len(), 18);
        assert_ne!(
            HERO,
            &include_bytes!("../../../assets/cave/hero52.rgba")[..]
        );
        for f in HERO.chunks_exact(1536) {
            let n = f.chunks_exact(4).filter(|c| c[3] > 0).count();
            assert!((70..210).contains(&n), "{n}");
            assert!(f.chunks_exact(4).all(|c| c[3] == 0 || c[3] == 255));
        }
    }
    #[test]
    fn facet_grammars_are_six_unique_quiet_clustered_patterns() {
        let mut maps = std::collections::BTreeSet::new();
        for (x, y) in [
            (200, 400),
            (900, 400),
            (200, 900),
            (900, 900),
            (200, 1400),
            (900, 1400),
        ] {
            let m: Vec<_> = (0..96)
                .flat_map(|dy| {
                    (0..96).map(move |dx| stratum(0, x + dx, y + dy, false, Biome::at(y as f32)))
                })
                .collect();
            assert!(m.iter().filter(|v| **v == 2).count() > m.len() / 2);
            assert!(m.iter().all(|v| *v > 0 && *v < 4));
            let equal = m
                .chunks_exact(96)
                .map(|r| r.windows(2).filter(|p| p[0] == p[1]).count())
                .sum::<usize>();
            assert!(equal * 100 / (96 * 95) > 65);
            maps.insert(m);
        }
        assert_eq!(maps.len(), 6);
    }
    #[test]
    fn facet_lookup_handles_negative_world_coordinates() {
        for y in -32..16 {
            for x in -32..16 {
                assert!((1..=3).contains(&stratum(41, x, y, false, Biome::Mine)));
            }
        }
    }
    #[test]
    fn rear_faces_are_dark_and_seeded_not_bright_foreground() {
        for p in Province::ALL {
            for y in 300..350 {
                for x in -30..30 {
                    let c = background(41, x, y, p);
                    assert_eq!(c, background(41, x, y, p));
                    assert!(c.iter().all(|v| *v < 50));
                }
            }
        }
    }
    #[test]
    fn real_upper_lip_is_brighter_than_real_underside() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(100, 300, 25, 15, Matter::Rock);
        let old = g.field.cells.clone();
        let a = stone(&g, 110, 300, Matter::Rock, [70; 3]);
        let b = stone(&g, 110, 314, Matter::Rock, [70; 3]);
        assert!(
            a.iter().map(|v| *v as u32).sum::<u32>() > b.iter().map(|v| *v as u32).sum::<u32>()
        );
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn stone_finish_does_not_recolour_unrelated_materials() {
        let g = Cave::new(41);
        for m in [Matter::Air, Matter::Water, Matter::Fire, Matter::Wood] {
            assert_eq!(stone(&g, 100, 300, m, [45; 3]), [45; 3]);
        }
    }
    #[test]
    fn fluid_and_flame_indices_animate_without_editing_field() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(100, 300, 40, 12, Matter::Water);
        let old = g.field.cells.clone();
        let mut frames = std::collections::BTreeSet::new();
        for t in [0, 12, 24, 48] {
            g.tick = t;
            frames.insert(
                (100..140)
                    .map(|x| liquid_index(&g, x, 300, Matter::Water, true))
                    .collect::<Vec<_>>(),
            );
            for x in 100..140 {
                assert!((1..=4).contains(&liquid_index(&g, x, 300, Matter::Water, true)));
                assert!((2..=4).contains(&flame_index(x, 300, t)));
            }
        }
        assert!(frames.len() >= 3);
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn wet_glints_are_air_masked_and_nonmutating() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(40, 40, 260, 1, Matter::Water);
        g.field.rect(40, 49, 260, 4, Matter::Rock);
        let old = g.field.cells.clone();
        for tick in [0, 5, 12, 28, u32::MAX] {
            g.tick = tick;
            let mut b = vec![0; WIDTH * HEIGHT * 4];
            wet_glints(&mut Paint::new(&mut b), &g, 0, 0);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if b[(y * WIDTH + x) * 4 + 3] != 0 {
                        assert_eq!(g.field.get(x as i32, y as i32), Matter::Air);
                    }
                }
            }
        }
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn chemical_glints_are_air_masked_and_nonmutating() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(40, 40, 130, 1, Matter::Lava);
        g.field.rect(170, 40, 130, 1, Matter::Acid);
        g.field.rect(40, 49, 260, 4, Matter::Rock);
        let old = g.field.cells.clone();
        let mut any = false;
        for tick in [0, 5, 12, 28, 40, u32::MAX] {
            g.tick = tick;
            let mut b = vec![0; WIDTH * HEIGHT * 4];
            chemical_glints(&mut Paint::new(&mut b), &g, 0, 0);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if b[(y * WIDTH + x) * 4 + 3] != 0 {
                        any = true;
                        assert_eq!(g.field.get(x as i32, y as i32), Matter::Air);
                    }
                }
            }
        }
        assert!(any, "glints should render somewhere over the liquids");
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn enemy_phases_are_individual_and_real_warning_is_readable() {
        let g = Cave::new(41);
        let mut f = g.foes[0];
        f.warning = 0.;
        let phases: std::collections::BTreeSet<_> = (0..24)
            .map(|i| {
                f.origin.x = i as f32 * 11.;
                enemy_clock(&f, 0, 41)
            })
            .collect();
        assert!(phases.len() > 1);
        f.warning = 0.7;
        assert_eq!(enemy_clock(&f, 0, 41), enemy_clock(&f, 10, 41));
        f.warning = 0.1;
        assert_eq!(enemy_clock(&f, 0, 41), 16);
    }
    #[test]
    fn walking_phase_is_distance_driven_and_frozen_at_same_tick() {
        let mut g = Cave::new(41);
        let mut a = ActorMotion::default();
        g.grounded = true;
        g.vel = V2::new(30., 0.);
        let f = a.frame(&g);
        for _ in 0..20 {
            assert_eq!(a.frame(&g), f);
        }
        g.pos.x += 8.;
        g.tick += 1;
        assert_eq!(a.frame(&g), 2);
        g.tick += 1;
        assert_eq!(a.frame(&g), 2);
    }
    #[test]
    fn new_airborne_and_idle_banks_do_not_require_simulation_mutation() {
        let mut g = Cave::new(41);
        let mut a = ActorMotion::default();
        g.grounded = false;
        g.vel.y = 30.;
        assert!((12..18).contains(&a.frame(&g)));
        g.grounded = true;
        g.vel = V2::new(0., 0.);
        assert!((6..12).contains(&a.frame(&g)));
    }
    #[test]
    fn weather_is_air_masked_deterministic_and_nonmutating() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(30, 40, 300, 1, Matter::Rock);
        g.field.rect(30, 41, 300, 30, Matter::Air);
        g.field.rect(30, 71, 300, 1, Matter::Lava);
        g.field.rect(30, 72, 300, 30, Matter::Air);
        g.field.rect(30, 102, 300, 1, Matter::Rock);
        let old = g.field.cells.clone();
        for tick in [0, 7, 19, 40, u32::MAX] {
            g.tick = tick;
            let mut b = vec![0; WIDTH * HEIGHT * 4];
            weather(&mut Paint::new(&mut b), &g, 0, 0);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if b[(y * WIDTH + x) * 4 + 3] != 0 {
                        assert_eq!(g.field.get(x as i32, y as i32), Matter::Air);
                    }
                }
            }
        }
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn provincial_ambient_life_stays_in_its_province_and_air_masked() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(6, 241, cave::W as i32 - 12, 1, Matter::Rock);
        g.field.rect(6, 725, cave::W as i32 - 12, 1, Matter::Rock);
        let scan = |g: &Cave, ox: i32, oy: i32| {
            let mut fireflies = std::collections::BTreeSet::new();
            let mut spores = std::collections::BTreeSet::new();
            let mut gg = {
                let mut c = Cave::new(g.world.seed);
                c.field = g.field.clone();
                c
            };
            for tick in 0..97u32 {
                gg.tick = tick;
                let mut b = vec![0; WIDTH * HEIGHT * 4];
                weather(&mut Paint::new(&mut b), &gg, ox, oy);
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let i = (y * WIDTH + x) * 4;
                        if b[i + 3] == 0 {
                            continue;
                        }
                        let (wx, wy) = (x as i32 + ox, y as i32 + oy);
                        assert_eq!(g.field.get(wx, wy), Matter::Air);
                        let c = [b[i], b[i + 1], b[i + 2]];
                        if c == [196, 178, 96] || c == [96, 88, 54] {
                            assert_eq!(
                                Province::at(g.world.seed, wx, wy),
                                Province::Timber,
                                "firefly outside timber province at {wx},{wy}"
                            );
                            fireflies.insert(c);
                        }
                        if c == [142, 122, 168] || c == [86, 74, 104] {
                            assert_eq!(
                                Province::at(g.world.seed, wx, wy),
                                Province::Mycelium,
                                "spore outside mycelium province at {wx},{wy}"
                            );
                            spores.insert(c);
                        }
                    }
                }
            }
            (fireflies, spores)
        };
        let (fireflies, _) = scan(&g, 768, 216);
        assert!(
            !fireflies.is_empty(),
            "timber half of the mine band must glow with fireflies"
        );
        let (_, spores) = scan(&g, 0, 700);
        assert!(
            !spores.is_empty(),
            "mycelium half of the flooded band must release spores"
        );
    }
    #[test]
    fn liquid_alphas_come_from_noita_materials_xml() {
        assert_eq!(liquid_alpha(Matter::Water), Some(160));
        assert_eq!(liquid_alpha(Matter::Acid), Some(75));
        assert_eq!(liquid_alpha(Matter::Oil), Some(230));
        assert_eq!(liquid_alpha(Matter::Alcohol), Some(150));
        assert_eq!(liquid_alpha(Matter::Sludge), Some(238));
        assert_eq!(liquid_alpha(Matter::Blood), Some(235));
        assert_eq!(liquid_alpha(Matter::Lava), None);
        assert_eq!(liquid_alpha(Matter::Rock), None);
        assert_eq!(liquid_alpha(Matter::Fire), None);
    }
    #[test]
    fn translucent_liquid_blends_toward_backdrop_and_lava_stays_opaque() {
        let g = Cave::new(41);
        let (x, y) = (100, 400);
        let c = [180, 90, 60];
        for m in [Matter::Water, Matter::Acid, Matter::Oil] {
            let out = translucent_liquid(&g, x, y, m, c);
            let a = liquid_alpha(m).unwrap();
            let bg = backdrop(&g, x, y);
            let want: [u8; 3] = std::array::from_fn(|k| {
                ((c[k] as u16 * a + bg[k] as u16 * (255 - a) + 127) / 255) as u8
            });
            assert_eq!(out, want, "{m:?}");
            assert_ne!(out, c);
        }
        assert_eq!(translucent_liquid(&g, x, y, Matter::Lava, c), c);
    }
    #[test]
    fn chemical_stains_need_a_touching_liquid_and_water_keeps_frozen_formula() {
        let stained = |m: Matter| {
            let mut g = Cave::new(41);
            g.field.put(100, 101, Matter::Rock);
            g.field.put(100, 100, m);
            stone_with_deposit(
                &g,
                100,
                101,
                Matter::Rock,
                [90, 88, 84],
                cave::habitat::Deposit::Stone,
            )
        };
        let plain = stained(Matter::Air);
        let red = stained(Matter::Blood);
        assert_ne!(plain, red);
        assert_ne!(stained(Matter::Water), plain);
        let g = Cave::new(41);
        let base = [90, 88, 84];
        assert_eq!(
            chemical_stain(&g, 100, 101, Matter::Air, Matter::Air, Matter::Air, base),
            base
        );
        let red = chemical_stain(&g, 100, 101, Matter::Blood, Matter::Air, Matter::Air, base);
        assert!(red[0] > base[0] && red[1] < base[1] && red[2] < base[2]);
        assert_eq!(water_stain(base), [71, 79, 89]);
    }
    #[test]
    fn vein_glints_are_rare_inside_dimmed_matrix() {
        let g = Cave::new(41);
        let mut bright = 0;
        let mut n = 0;
        for y in (250..340).step_by(2) {
            for x in 200..280 {
                let (dr, dg, db) = vein_glint(&g, x, y, true);
                n += 1;
                if dr > 20 {
                    bright += 1;
                    assert!(dg > 20 && db < 0);
                } else {
                    assert_eq!((dr, dg, db), (6, 4, -4));
                }
            }
        }
        assert!(bright * 4 < n, "nugget rarity {bright}/{n}");
        assert!(bright > 0, "no nuggets at all");
    }
}
