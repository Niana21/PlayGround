//! Original organic rendering grammar. Physical attachment points stay in sim.
use super::*;
const MOTIFS: &[u8] = include_bytes!("../../../assets/cave/organic53.idx");
pub(super) fn motif(
    p: &mut Paint,
    at: (i32, i32),
    family: usize,
    v: u32,
    leaf: [u8; 3],
    flip: bool,
) {
    let frame = family.min(3) * 8 + (v % 8) as usize;
    let pal = [
        [0; 3],
        leaf.map(|c| (c as u16 * 27 / 100) as u8),
        leaf.map(|c| (c as u16 * 55 / 100) as u8),
        leaf,
        leaf.map(|c| c.saturating_add(26)),
        [
            (leaf[0] as u16 * 3 / 4 + 27) as u8,
            (leaf[1] as u16 * 2 / 3 + 12) as u8,
            (leaf[2] as u16 * 3 / 4 + 20) as u8,
        ],
    ];
    for yy in 0..24 {
        for xx in 0..24 {
            let sx = if flip { 23 - xx } else { xx };
            let ix = MOTIFS[frame * 576 + yy * 24 + sx] as usize;
            if ix > 0 {
                p.dot(at.0 + xx as i32 - 12, at.1 + yy as i32 - 12, pal[ix]);
            }
        }
    }
}
/// Worn ribbed cap for large living fungi: broken shoulders, a folded underside,
/// small inclusions only on the lit side. Not repeated flat cyan shelves.
pub(super) fn crown(p: &mut Paint, at: (i32, i32), width: i32, v: u32, leaf: [u8; 3]) {
    let h = (width / 3).max(3);
    let (x, y) = at;
    for dy in -h..=3 {
        for dx in -width..=width {
            let wobble = ((dx + v as i32 % 7).div_euclid(5)).rem_euclid(3) - 1;
            let edge = if dy < 0 {
                width - (dy * dy * width / (h * h + 1))
            } else {
                width - dy * 2
            };
            if dx.abs() > edge + wobble {
                continue;
            }
            let mut col = if dy >= 1 {
                leaf.map(|c| (c as u16 * 43 / 100) as u8)
            } else if dx > width / 3 {
                leaf.map(|c| (c as u16 * 70 / 100) as u8)
            } else {
                leaf
            };
            if dy > 0 && (dx - dy).rem_euclid(4) == 0 {
                col = leaf.map(|c| (c as u16 * 69 / 100) as u8);
            }
            let z = hash(v ^ (dx as u32).wrapping_mul(197) ^ (dy as u32).wrapping_mul(919));
            if dy < 0 {
                let nodule = hash(
                    v ^ (dx.div_euclid(3) as u32).wrapping_mul(431)
                        ^ (dy.div_euclid(2) as u32).wrapping_mul(1717),
                );
                if nodule.is_multiple_of(13) {
                    col = [
                        col[0].saturating_add(24),
                        col[1].saturating_sub(15),
                        col[2].saturating_add(9),
                    ];
                } else if nodule.is_multiple_of(7) && dx < width / 2 {
                    col = col.map(|c| c.saturating_add(12));
                }
                if dx < width / 3 && z.is_multiple_of(17) {
                    col = col.map(|c| c.saturating_add(24));
                }
            }
            if dy < -h + 2 && dx < 0 {
                col = col.map(|c| c.saturating_add(12));
            }
            p.dot(x + dx, y + dy, col);
        }
    }
}
/// Render exactly the existing bone endpoints: joints and cortex, no invented
/// skull attached after detachment, and no collider inflation.
pub(super) fn bone(p: &mut Paint, a: (i32, i32), b: (i32, i32), tint: u8) {
    let c = match tint % 4 {
        0 => [164, 150, 116],
        1 => [137, 136, 116],
        2 => [183, 163, 123],
        _ => [123, 127, 110],
    };
    p.line(a.0, a.1 + 1, b.0, b.1 + 1, [46, 48, 44]);
    p.line(a.0, a.1, b.0, b.1, c);
    let light = [
        c[0].saturating_add(18),
        c[1].saturating_add(15),
        c[2].saturating_add(10),
    ];
    let len = (a.0 - b.0).abs().max((a.1 - b.1).abs());
    if len > 3 {
        p.dot(a.0 - 1, a.1, light);
        p.dot(a.0, a.1 - 1, c);
        p.dot(b.0 + 1, b.1, c);
    }
    if len > 7 {
        p.dot((a.0 + b.0) / 2, (a.1 + b.1) / 2, [99, 96, 80]);
    }
}
/// Contextual far-wall structures belong to rooms, not a global grid. Draws
/// only through air, always darker than foreground; no collision/loot changes.
pub(super) fn rear(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for r in &g.world.rooms {
        let (cx, cy) = (r.center.x as i32 - ox, r.center.y as i32 - oy);
        if cx < -100 || cx > WIDTH as i32 + 100 || cy < -100 || cy > HEIGHT as i32 + 100 {
            continue;
        }
        let v = r.variant;
        if !r.refuge && !v.is_multiple_of(4) {
            continue;
        }
        let mut line = |a: (i32, i32), b: (i32, i32), c: [u8; 3]| {
            let n = (a.0 - b.0).abs().max((a.1 - b.1).abs()).max(1);
            for k in 0..=n {
                let (x, y) = (a.0 + (b.0 - a.0) * k / n, a.1 + (b.1 - a.1) * k / n);
                if g.field.get(x + ox, y + oy) == Matter::Air {
                    p.dot(x, y, c);
                }
            }
        };
        if r.refuge {
            // A worn recessed wall, not a floating rectangular picture-frame.
            // Unequal broken courses, top lintel and pilasters; no bottom rim.
            for row in 0..7 {
                let yy = cy - 27 + row * 10;
                for col in -2_i32..=1 {
                    let xx = cx + col * 22 + (row % 2) * 10;
                    let z =
                        hash(v ^ (row as u32).wrapping_mul(197) ^ (col as u32).wrapping_mul(919));
                    if z.is_multiple_of(9) {
                        continue;
                    }
                    for dy in 1..9 {
                        let inset = if dy == 1 { 2 } else { 0 };
                        line(
                            (xx + inset, yy + dy),
                            (xx + 20 - inset, yy + dy),
                            if dy == 1 {
                                [24, 29, 32]
                            } else if z & 3 == 0 {
                                [18, 23, 28]
                            } else {
                                [15, 21, 26]
                            },
                        );
                    }
                    if z & 1 == 0 {
                        line((xx + 4, yy + 2), (xx + 9, yy + 2), [28, 32, 33]);
                    }
                }
            }
            for dy in 0..4 {
                line(
                    (cx - 47, cy - 31 + dy),
                    (cx + 42 - dy * 3, cy - 31 + dy),
                    if dy == 0 { [32, 35, 35] } else { [21, 27, 31] },
                );
            }
            for side in [-1, 1] {
                for dx in 0..5 {
                    let x = cx + side * (42 + dx);
                    line(
                        (x, cy - 27),
                        (x, cy + 42),
                        if dx == 0 { [28, 33, 34] } else { [18, 24, 29] },
                    );
                    for j in 0..5 {
                        let y = cy - 23 + j * 13;
                        line((x, y), (x, y + 2), [12, 18, 24]);
                    }
                }
            }
        } else {
            match r.biome {
                Biome::Mine => {
                    let top = cy - 35;
                    let bottom = cy + 43;
                    for side in [-1, 1] {
                        let x = cx + side * 34;
                        for dx in 0..3 {
                            line(
                                (x + dx, top),
                                (x + dx, bottom),
                                if dx == 0 { [31, 30, 29] } else { [21, 24, 28] },
                            );
                        }
                        line((x, top + 17), (x - side * 17, top), [28, 28, 28]);
                    }
                    for j in 0..3 {
                        line(
                            (cx - 37, top + j * 2),
                            (cx + 38, top + j * 2),
                            if j == 0 { [32, 31, 29] } else { [22, 25, 29] },
                        );
                    }
                    for j in 0..5 {
                        let x = cx - 23 + j * 10;
                        line((x, cy + 17), (x, cy + 40 - (j % 3) * 4), [20, 27, 31]);
                    }
                }
                _ => {
                    // Background root buttresses are angular/chamber scale, with
                    // quiet internal folds; unlike foreground living cuttable tree.
                    let base = if r.biome == Biome::Cistern {
                        [16, 31, 35]
                    } else {
                        [31, 22, 35]
                    };
                    for side in [-1, 1] {
                        let x = cx + side * 47;
                        for dx in 0..6 {
                            let a = (x + dx, cy - 50);
                            let b = (x - side * 13 + dx, cy + 8);
                            let c = (x + side * 10 + dx, cy + 48);
                            line(a, b, base);
                            line(b, c, base);
                        }
                        line(
                            (x, cy - 50),
                            (x - side * 16, cy + 8),
                            base.map(|c| c.saturating_add(4)),
                        );
                        line(
                            (x - side * 16, cy + 8),
                            (x + side * 8, cy + 48),
                            base.map(|c| c.saturating_add(4)),
                        );
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_motifs_have_32_bounded_transparent_slots() {
        assert_eq!(MOTIFS.len(), 32 * 576);
        let mut unique = std::collections::BTreeSet::new();
        for f in MOTIFS.chunks_exact(576) {
            assert!(f.iter().all(|i| *i < 6));
            let n = f.iter().filter(|i| **i > 0).count();
            assert!((20..260).contains(&n));
            unique.insert(f);
        }
        // Eight variants include differently sized cap/frond geometry and folds.
        assert!(unique.len() >= 24);
    }
    #[test]
    fn motifs_and_bones_clip_without_touching_offscreen_frame() {
        let mut bytes = vec![7; WIDTH * HEIGHT * 4];
        let old = bytes.clone();
        let mut p = Paint::new(&mut bytes);
        motif(&mut p, (-100, -100), 3, 7, [90, 140, 125], true);
        bone(&mut p, (-100, -100), (-50, -80), 1);
        assert_eq!(old, bytes);
    }
    #[test]
    fn crown_has_a_dark_gilled_underside_and_asymmetric_lit_surface() {
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        crown(
            &mut Paint::new(&mut bytes),
            (70, 70),
            25,
            41,
            [77, 140, 149],
        );
        let top = bytes[(68 * WIDTH + 65) * 4 + 1];
        let bottom = bytes[(72 * WIDTH + 65) * 4 + 1];
        assert!(top > bottom);
        assert!(bottom > 0);
    }
    #[test]
    fn rear_structures_are_air_only_nonmutating_and_bounded_in_value() {
        let mut g = Cave::new(41);
        let at = g.world.rooms.iter().find(|r| r.refuge).unwrap().center;
        let (ox, oy) = (at.x as i32 - 192, at.y as i32 - 108);
        g.field = cave::Field::empty();
        g.field.rect(ox + 150, oy + 30, 80, 140, Matter::Rock);
        let before = g.field.cells.clone();
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        rear(&mut Paint::new(&mut bytes), &g, ox, oy);
        assert_eq!(before, g.field.cells);
        assert!(bytes.chunks_exact(4).any(|p| p[3] > 0));
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let p = &bytes[(y * WIDTH + x) * 4..][..4];
                if p[3] > 0 {
                    assert_eq!(g.field.get(ox + x as i32, oy + y as i32), Matter::Air);
                    assert!(p[..3].iter().all(|v| *v <= 40));
                }
            }
        }
    }
}
