//! Embedded abandoned workings; finite wood cells are cut/burned by ordinary
//! material rules. Actor-route reserve is applied after construction.
use super::*;
pub fn build(w: &World, f: &mut Field) {
    // Finite foreground masonry. Real cells attach to the existing floor,
    // accept normal rock blasts, and are trimmed by the later actor reserve.
    for r in w.rooms.iter().filter(|r| r.refuge) {
        let (cx, cy) = (r.center.x as i32, r.center.y as i32);
        for side in [-1, 1] {
            let x = cx + side * 32;
            if let Some((_, floor)) = outline(r, x) {
                for yy in cy - 30..=floor + 3 {
                    for xx in x - 1..=x + 1 {
                        if f.get(xx, yy) == Matter::Air {
                            f.put(xx, yy, Matter::Rock);
                        }
                    }
                }
            }
        }
        for yy in cy - 32..cy - 27 {
            for xx in cx - 34..=cx + 34 {
                if f.get(xx, yy) == Matter::Air {
                    f.put(xx, yy, Matter::Rock);
                }
            }
        }
    }

    for r in &w.rooms {
        if r.refuge || r.biome != Biome::Mine || r.variant % 3 != 1 {
            continue;
        }
        for side in [-1, 1] {
            let x = r.center.x as i32 + side * 39;
            if let Some((roof, floor)) = outline(r, x) {
                let (roof, floor) = (roof + 3, floor - 1);
                // Intentionally broken posts, not a repeated intact arch.
                for yy in roof..=floor {
                    if (yy - roof + (r.variant % 9) as i32) % 31 < 4 {
                        continue;
                    }
                    if f.get(x, yy) == Matter::Air {
                        f.put(x, yy, Matter::Wood);
                    }
                }
                for dx in -14..=14 {
                    for dy in 0..2 {
                        if f.get(x + dx, roof + dy) == Matter::Air {
                            f.put(x + dx, roof + dy, Matter::Wood);
                        }
                    }
                }
                for dx in -15..=15 {
                    if f.get(x + dx, floor) == Matter::Air {
                        f.put(x + dx, floor, Matter::Wood);
                    }
                }
            }
        }
    }
}
#[derive(Clone, Debug)]
pub struct Remnant {
    pub root: V2,
    pub variant: u32,
    pub mine: bool,
    pub bones: Vec<BonePiece>,
}
pub fn remnants(w: &World, f: &Field) -> Vec<Remnant> {
    let mut a = Vec::new();
    for r in &w.rooms {
        if r.refuge {
            continue;
        }
        let mine = r.biome == Biome::Mine && r.variant % 3 == 1;
        if !mine && r.variant % 4 != 0 {
            continue;
        }
        let x = (r.center.x as i32 + if r.variant & 1 == 0 { -33 } else { 33 })
            .clamp(22, W as i32 - 23);
        if let Some(y) = ((r.center.y as i32 - 4)..(r.center.y as i32 + 65))
            .find(|y| f.get(x, *y).solid() && f.get(x, *y - 1) == Matter::Air)
        {
            a.push(Remnant {
                root: V2::new(x as f32, y as f32),
                variant: r.variant,
                mine,
                bones: if mine {
                    Vec::new()
                } else {
                    skeleton(V2::new(x as f32, y as f32), r.variant)
                },
            });
        }
    }
    a
}

#[derive(Clone, Debug)]
pub struct BonePiece {
    pub a: V2,
    pub b: V2,
    pub loose: bool,
    pub tint: u8,
}
/// Procedural anatomy, not one mirrored stock sprite. Six body plans, variable
/// rib count/spacing, posture, tail, skull, limb loss and old fractures.
pub fn skeleton(root: V2, seed: u32) -> Vec<BonePiece> {
    let mut out = Vec::new();
    let mut add = |a: V2, b: V2, id: u32| {
        out.push(BonePiece {
            a: root + a,
            b: root + b,
            loose: false,
            tint: (crate::cave::hash(seed ^ id) % 4) as u8,
        })
    };
    let plan = seed % 6;
    let flip = if seed & 32 == 0 { 1. } else { -1. };
    let count = 6 + (crate::cave::hash(seed) % 9) as usize;
    let spacing = 2. + ((seed >> 11) % 9) as f32 * 0.22;
    let total = count as f32 * spacing;
    let arch = if plan == 2 { 5. } else { 2. };
    let spine = |i: usize| {
        let t = i as f32 / count as f32;
        V2::new(
            (t - 0.5) * total * flip,
            -3. - (t * std::f32::consts::PI).sin() * arch + ((i as u32 ^ seed) % 3) as f32 * 0.35,
        )
    };
    for i in 0..count {
        let a = spine(i);
        let b = spine(i + 1);
        add(a, b, i as u32);
        if i > 0 && i < count - 1 && !crate::cave::hash(seed ^ i as u32).is_multiple_of(7) {
            let h = (3. + ((seed >> 6) % 5) as f32) * (1. - i as f32 / (count as f32 * 1.6));
            let rib = a + V2::new(-flip * 1.5, -h);
            add(a, rib, 80 + i as u32);
            add(rib, rib + V2::new(-flip * 2.5, 1.8), 110 + i as u32);
        }
    }
    let head = spine(count);
    let jaw = if plan == 0 || plan == 3 { 8. } else { 4. };
    let nose = head + V2::new(flip * jaw, -1.);
    let brow = head + V2::new(flip * 2., -4.);
    add(head, brow, 201);
    add(brow, nose, 202);
    add(nose, head + V2::new(flip, 1.), 203);
    if plan == 3 {
        add(brow, brow + V2::new(-flip * 2., -4.), 204);
        add(nose, nose + V2::new(flip * 2., 3.), 205);
    }
    let tail = spine(0);
    let tail_len = if plan == 1 || plan == 4 { 14. } else { 5. };
    let mid = tail + V2::new(-flip * tail_len * 0.55, 1.);
    add(tail, mid, 210);
    add(mid, mid + V2::new(-flip * tail_len * 0.45, -2.), 211);
    if plan != 1 {
        for i in [count / 4, count * 3 / 4] {
            if crate::cave::hash(seed ^ i as u32 ^ 731).is_multiple_of(5) {
                continue;
            }
            let a = spine(i);
            let span = if plan == 2 { 12. } else { 5. };
            let elbow = a + V2::new(-flip * span, -if plan == 2 { 7. } else { -1. });
            add(a, elbow, 230 + i as u32);
            add(
                elbow,
                elbow + V2::new(-flip * span * 0.7, if plan == 2 { -2. } else { 1. }),
                250 + i as u32,
            );
        }
    }
    out
}
