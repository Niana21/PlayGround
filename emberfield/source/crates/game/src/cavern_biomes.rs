//! Original small procedural flora/enemy silhouettes; no external art.
use super::*;
#[cfg(test)]
fn plant(p: &mut Paint, x: i32, y: i32, kind: u8, variant: u32, biome: Biome, tick: u32) {
    let green = match biome {
        Biome::Mine => [93, 124, 78],
        Biome::Cistern => [87, 143, 126],
        Biome::Cinders => [134, 113, 99],
    };
    let dark = [green[0] / 2, green[1] / 2, green[2] / 2];
    let h = 7 + (variant % 8) as i32;
    match kind {
        5 => {
            p.line(x, y - 1, x, y - h, green);
            for side in [-1, 1] {
                for j in 0..4 {
                    let yy = y - 3 - j * 2;
                    let span = (5 - j).max(2);
                    p.line(x, yy, x + side * span, yy - 2, green);
                    p.dot(x + side * span, yy - 3, dark);
                }
            }
        }
        6 => {
            for (dx, hh) in [(-3, h), (0, h + 3), (3, h - 2)] {
                p.line(x + dx, y - 1, x + dx, y - hh, green);
                p.line(x + dx, y - hh, x + dx + 1, y - hh - 3, [151, 134, 87]);
            }
            p.line(x - 5, y - 2, x - 7, y - 8, dark);
        }
        7 => {
            p.line(x, y - 1, x - 1, y - h, [114, 140, 115]);
            p.line(x + 1, y - 1, x, y - h, [69, 100, 89]);
            for j in 0..4 {
                let span = 6 - j;
                p.line(
                    x - span,
                    y - h - j,
                    x + span,
                    y - h - j,
                    if j == 0 { [62, 91, 92] } else { green },
                );
            }
            p.dot(x - 2, y - h - 3, [165, 187, 138]);
            if (tick / 20 + variant).is_multiple_of(3) {
                p.dot(x + 6, y - h - 5, [99, 137, 118]);
            }
            p.line(x + 3, y - 2, x + 3, y - 6, dark);
            p.line(x + 1, y - 6, x + 5, y - 6, green);
        }
        _ => {}
    }
}
#[cfg(test)]
pub(super) fn creature(
    p: &mut Paint,
    x: i32,
    y: i32,
    kind: u8,
    tick: u32,
    _warning: f32,
    flash: bool,
) {
    art52::enemy(p, (x, y), kind, tick, Biome::Mine, flash);
}
/// Geometry and individual branch loss come from the actual simulation.
pub(super) fn living_flora(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    use cave::flora::{BodyKind, Species};
    let project = |at: V2| (at.x.round() as i32 - ox, at.y.round() as i32 - oy);
    for a in &game.flora.plants {
        let (x, y) = project(a.root);
        if !a.alive
            || x < -65
            || x > WIDTH as i32 + 65
            || y < -5
            || y > HEIGHT as i32 + a.length() as i32 + 20
        {
            continue;
        }
        let v = a.variant;
        let tint = ((v >> 18) % 15) as u8;
        let mut leaf = match Biome::at(a.root.y) {
            Biome::Mine => [71_u8 + tint, 123 + tint, 66],
            Biome::Cistern => [62, 132 + tint, 114 + tint],
            Biome::Cinders => [135 + tint, 102 + tint, 77],
        };
        use cave::habitat::Form;
        if a.form != Form::Fissure {
            leaf = match a.form {
                Form::Pale => [162 + tint / 2, 120 + tint, 145 + tint],
                Form::Blue => [69 + tint / 2, 161 + tint, 178 + tint],
                Form::Amber => [182 + tint, 113 + tint / 2, 64 + tint],
                Form::Fissure => leaf,
            };
        }
        if a.moisture < 0.22 {
            leaf = [139 + tint, 111 + tint, 59];
        }
        if a.heat > 180. {
            leaf = [157, 91, 43];
        }
        if a.fuel < 0.5 {
            leaf = [66, 55, 48];
        }
        leaf = leaf.map(|c| (c as u16 * 89 / 100) as u8);
        let dark = [
            leaf[0] / 2,
            (leaf[1] as u16 * 2 / 3) as u8,
            (leaf[2] as u16 * 2 / 3) as u8,
        ];
        let bright = [
            leaf[0].saturating_add(22),
            leaf[1].saturating_add(22),
            leaf[2].saturating_add(10),
        ];
        let bark = if a.heat > 220. {
            [86, 57, 41]
        } else {
            [102 + tint, 78 + tint / 2, 53]
        };
        let woody = matches!(a.species, Species::Tree | Species::Bush);
        let divisions = if a.ancient { 60 } else { 14 };
        for k in 0..divisions {
            let (x, y) = project(a.point(k as f32 / divisions as f32));
            let (xx, yy) = project(a.point((k + 1) as f32 / divisions as f32));
            if a.ancient {
                let w = 2 + ((1. - k as f32 / divisions as f32) * 4.) as i32;
                for dx in -w..=w {
                    let fold = (dx + ((k / 7) % 2)).rem_euclid(4);
                    let col = match fold {
                        0 => [43, 44, 55],
                        1 => [76, 66, 83],
                        2 => [102, 80, 105],
                        _ => [61, 56, 72],
                    };
                    p.line(x + dx, y, xx + dx, yy, col);
                    if k % 7 == 0 && dx.abs() < w {
                        p.dot(x + dx, y, [120, 103, 126]);
                    }
                }
            }
            p.line(x, y, xx, yy, if woody { bark } else { dark });
            if woody && k % 3 == 0 {
                p.dot(
                    x - 1,
                    y,
                    [
                        bark[0].saturating_add(24),
                        bark[1].saturating_add(17),
                        bark[2].saturating_add(11),
                    ],
                );
            }
            if a.species == Species::Tree {
                p.line(x + 1, y, xx + 1, yy, [49, 45, 43]);
                if k % 4 < 2 {
                    p.line(x - 1, y, xx - 1, yy, [116 + tint / 2, 91, 67]);
                }
            }
        }
        if a.ancient && !a.cut {
            // One dominant crown, with radial underside gills; not merely a
            // small-plant sprite stretched vertically into a featureless pole.
            let (cx, cy) = project(a.point(1.));
            organic53::crown(p, (cx, cy), 25, v, [65, 133, 145]);
            for side in [-1, 1] {
                for j in 1..=3 {
                    let (rx, ry) = project(a.root);
                    p.line(
                        rx + side,
                        ry - 8,
                        rx + side * (j * 4 + 2),
                        ry - 1,
                        [104, 77, 115],
                    );
                    p.line(
                        rx + side * (j * 4 + 2),
                        ry - 1,
                        rx + side * (j * 4 + 5),
                        ry,
                        [68, 119, 134],
                    );
                }
            }
        }
        for k in 0..a.limb_count() {
            let Some((base, end)) = a.limb(k) else {
                continue;
            };
            let (x, y) = project(base);
            let (xx, yy) = project(end);
            let z = hash(v ^ k.wrapping_mul(7919));
            p.line(x, y, xx, yy, if woody { bark } else { leaf });
            match a.species {
                Species::Grass => {
                    if z.is_multiple_of(4) {
                        p.dot(xx + 1, yy - 1, bright);
                    }
                }
                Species::Reed => {
                    if k == 0 || z.is_multiple_of(3) {
                        p.line(xx, yy, xx, yy - 3 - (z % 3) as i32, [161, 121, 69]);
                    }
                }
                Species::Fern => {
                    for j in 1..4 {
                        let mid = base + (end - base) * (j as f32 / 4.);
                        let (mx, my) = project(mid);
                        let side = if end.x < base.x { -1 } else { 1 };
                        p.line(
                            mx,
                            my,
                            mx + side * (4 - j),
                            my - 2,
                            if j == 1 { bright } else { leaf },
                        );
                        p.dot(mx + side * (4 - j), my - 1, dark);
                    }
                    if k % 3 == 0 {
                        organic53::motif(p, (xx, yy), 3, z, leaf, end.x < base.x);
                    }
                }
                Species::Fungus => {
                    organic53::motif(
                        p,
                        (xx, yy),
                        if v & 4 == 0 { 0 } else { 1 },
                        z,
                        leaf,
                        z & 1 == 0,
                    );
                    p.line(xx, yy + 2, xx + 1, yy + 4, dark);
                }
                Species::Tree | Species::Bush => {
                    if a.form != cave::habitat::Form::Fissure {
                        if a.ancient {
                            organic53::crown(p, (xx, yy), 8 + (z % 8) as i32, z, leaf);
                        } else {
                            organic53::motif(
                                p,
                                (xx, yy),
                                if a.form == Form::Blue && z & 1 == 0 {
                                    2
                                } else {
                                    1
                                },
                                z,
                                leaf,
                                z & 1 == 0,
                            );
                        }
                        continue;
                    }
                    let form = (v >> 4) % 4;
                    let w = ((2. + (z % 3) as f32) * a.growth).ceil() as i32;
                    if form == 2 {
                        for j in -w..=w {
                            p.line(xx + j, yy, xx + j - 1, yy + 2 + (j.abs() % 3), leaf);
                        }
                    } else if form == 0 {
                        for row in 0..3 {
                            p.line(
                                xx - w + row,
                                yy - row,
                                xx + w - row,
                                yy - row,
                                if row == 0 { dark } else { leaf },
                            );
                        }
                    } else {
                        for row in -2_i32..=1 {
                            let span = (w - row.abs()).max(1);
                            p.line(
                                xx - span,
                                yy + row,
                                xx + span,
                                yy + row,
                                if row > 0 { dark } else { leaf },
                            );
                        }
                    }
                    if z & 3 == 0 {
                        p.dot(xx, yy - 2, bright);
                    }
                    if a.species == Species::Bush && (v >> 11) % 5 == 0 {
                        p.dot(xx + 1, yy - 1, [173, 92, 88]);
                    }
                }
            }
        }
        if a.burning && game.tick % 5 < 3 {
            let (x, y) = project(a.point(0.6));
            p.line(x, y, x + 1, y - 4, [231, 143, 54]);
        }
    }
    for b in &game.flora.branches {
        let (x, y) = project(b.point(0.));
        let (xx, yy) = project(b.point(1.));
        if b.kind == BodyKind::Bone {
            organic53::bone(p, (x, y), (xx, yy), 0);
            continue;
        }
        if b.ancient {
            // A severed ancient trunk keeps the standing fungal fold palette,
            // and its crown falls with the top piece: still the same mushroom.
            let scorch = b.heat > 280.;
            for dx in -2_i32..=2 {
                let fold = (dx + 1).rem_euclid(4);
                let col = match fold {
                    0 => [43, 44, 55],
                    1 => [76, 66, 83],
                    2 => [102, 80, 105],
                    _ => [61, 56, 72],
                };
                p.line(
                    x + dx,
                    y,
                    xx + dx,
                    yy,
                    if scorch { [83, 55, 42] } else { col },
                );
            }
            if b.crown {
                organic53::crown(p, (xx, yy), 14, b.variant, [65, 133, 145]);
            }
            continue;
        }
        if b.kind == BodyKind::Frond {
            // The cut-off part stays the same plant: organic flesh palette by
            // species, not wood sticks.
            let col = match b.species {
                1 => [84, 140, 70],
                2 => [98, 128, 66],
                3 => [150, 152, 74],
                4 => [172, 150, 166],
                _ => [96, 138, 62],
            };
            let col = if b.heat > 180. {
                [157, 91, 43]
            } else if b.fuel < 0.5 {
                [66, 55, 48]
            } else {
                col
            };
            p.line(x, y, xx, yy, col);
            p.line(x, y + 1, xx, yy + 1, [col[0] / 2, col[1] / 2, col[2] / 2]);
            p.dot(
                xx,
                yy,
                [
                    col[0].saturating_add(18),
                    col[1].saturating_add(18),
                    col[2].saturating_add(10),
                ],
            );
            continue;
        }
        let color = if b.heat > 280. {
            [83, 55, 42]
        } else {
            [118, 84, 49]
        };
        p.line(x, y, xx, yy, color);
        p.line(x + 1, y, xx + 1, yy, [52, 45, 40]);
        p.dot(x, y, [146, 116, 78]);
    }
}
pub(super) fn remnants(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    for a in &game.flora.remnants {
        let x = a.root.x as i32 - ox;
        let y = a.root.y as i32 - oy;
        if x < -80 || x > WIDTH as i32 + 80 || y < -5 || y > HEIGHT as i32 + 35 {
            continue;
        }
        if a.mine {
            if !game.field.get(a.root.x as i32, a.root.y as i32).solid() {
                continue;
            }
            let v = a.variant;
            let length = 17 + (v % 17) as i32;
            p.line(x - length, y - 1, x + length, y - 1, [97, 83, 63]);
            for dx in (-length..length).step_by(5 + (v % 4) as usize) {
                if !hash(v ^ dx as u32).is_multiple_of(5) {
                    p.line(x + dx, y - 2, x + dx + 3, y - 2, [67, 52, 39]);
                }
            }
            art52::prop(p, (x, y - 6), 12);
        } else {
            for b in &a.bones {
                if b.loose {
                    continue;
                }
                let a = (b.a.x.round() as i32 - ox, b.a.y.round() as i32 - oy);
                let end = (b.b.x.round() as i32 - ox, b.b.y.round() as i32 - oy);
                organic53::bone(p, a, end, b.tint);
            }
        }
    }
}

/// Sparse local dust/spores. Visual atmosphere only, never a material emitter.
pub(super) fn ambience(p: &mut Paint, game: &Cave, ox: i32, oy: i32) {
    for i in 0_u32..22 {
        let v = hash(game.world.seed ^ i.wrapping_mul(17389));
        let wx = (ox.div_euclid(128) * 128
            + (v % 512) as i32
            + ((game.tick / (11 + i % 13)) % 17) as i32) as f32;
        let wy = (oy.div_euclid(96) * 96 + ((v >> 10) % 288) as i32) as f32
            + ((game.tick as f32 * 0.012) + (i as f32)).sin() * 3.;
        if game.field.get(wx as i32, wy as i32) != Matter::Air
            || (V2::new(wx, wy) - game.pos).length_sq() > 140_f32.powi(2)
        {
            continue;
        }
        let color = match Province::at(game.world.seed, wx as i32, wy as i32) {
            Province::Timber => [73, 76, 62],
            Province::Shale => [70, 74, 79],
            Province::Karst => [56, 84, 92],
            Province::Mycelium => [86, 70, 99],
            Province::Basalt => [60, 64, 82],
            Province::Oil => [80, 62, 60],
        };
        p.dot(wx as i32 - ox, wy as i32 - oy, color);
    }
}

/// Anchored nonblocking cave growth and mineral objects. Support/heat mortality
/// is simulation data; these emit no imaginary water/resources on every frame.
pub(super) fn colonies(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    use cave::habitat::ColonyKind;
    for c in &g.flora.colonies {
        if !c.alive || !c.supported(&g.field) {
            continue;
        }
        let (x, y) = (c.root.x as i32 - ox, c.root.y as i32 - oy);
        if x < -25 || x > WIDTH as i32 + 25 || y < -30 || y > HEIGHT as i32 + 30 {
            continue;
        }
        let v = c.variant;
        let n = c.normal;
        let side = if n.x < 0. { -1 } else { 1 };
        let color: [u8; 3] = match c.kind {
            ColonyKind::Shelf => {
                if c.root.y
                    > (emberfield_sim::cave_world::GRID_TOP
                        + 2 * emberfield_sim::cave_world::LAYER_HEIGHT) as f32
                {
                    [193, 124, 70]
                } else if v & 1 == 0 {
                    [88, 170, 183]
                } else {
                    [175, 116, 164]
                }
            }
            ColonyKind::Threads => [103, 150, 157],
            ColonyKind::Calcite => [151, 174, 185],
            ColonyKind::Salt => [155, 147, 186],
            ColonyKind::Sulfur => [185, 157, 70],
            ColonyKind::RootCurtain => [122, 90, 63],
        };
        let mut dot = |xx: i32, yy: i32, col: [u8; 3]| {
            if !g.field.get(xx + ox, yy + oy).solid() {
                p.dot(xx, yy, col);
            }
        };
        match c.kind {
            ColonyKind::Shelf => {
                for j in 0..3 {
                    let w = 4 + ((v >> (j * 4)) % 6) as i32;
                    let yy = y + j * 4;
                    for dx in 1..=w {
                        let arch = if dx < w / 3 {
                            2
                        } else if dx < w - 1 {
                            3
                        } else {
                            1
                        };
                        for dy in -arch..=1 {
                            let col = if dy == 1 {
                                color.map(|c| c / 3)
                            } else if dy == -arch && dx < w - 1 {
                                color.map(|c| c.saturating_add(16))
                            } else if (dx + j) % 4 == 0 {
                                color.map(|c| (c as u16 * 3 / 4) as u8)
                            } else {
                                color
                            };
                            dot(x + side * dx, yy + dy, col);
                        }
                    }
                }
            }
            ColonyKind::Threads => {
                for j in 0..4 {
                    for k in 1..8 {
                        let xx = x + side * (k / 3 + 1);
                        let yy = y + k + (j - 2) * 3;
                        dot(xx, yy, color);
                        if k % 3 == 0 {
                            dot(xx + side, yy - 1, color);
                        }
                    }
                }
            }
            ColonyKind::Calcite | ColonyKind::Salt | ColonyKind::Sulfur => {
                for j in -2_i32..=2 {
                    let len = 3 + ((v >> ((j + 2) * 3)) % 8) as i32;
                    for k in 1..len {
                        dot(
                            x + n.x as i32 * k + j,
                            y + n.y as i32 * k - j.abs(),
                            if k % 3 == 0 {
                                [
                                    color[0].saturating_add(24),
                                    color[1].saturating_add(20),
                                    color[2].saturating_add(14),
                                ]
                            } else {
                                color
                            },
                        );
                    }
                }
            }
            ColonyKind::RootCurtain => {
                for j in -2_i32..=2 {
                    let len = 5 + ((v >> ((j + 2) * 3)) % 13) as i32;
                    for k in 1..len {
                        let curve = (k / 5 + j).rem_euclid(3) - 1;
                        let xx = x + j * 2 + curve;
                        dot(
                            xx,
                            y + k,
                            if k % 4 == 0 {
                                color.map(|c| c.saturating_add(14))
                            } else {
                                color.map(|c| (c as u16 * 3 / 4) as u8)
                            },
                        );
                        if k % 5 == 0 {
                            dot(xx - 1, y + k + 1, color.map(|c| c / 2));
                        }
                    }
                }
            }
        }
        if matches!(c.kind, ColonyKind::Shelf | ColonyKind::Threads) && g.tick % 120 < 45 {
            let drift = (g.tick / 12) as i32 % 6;
            dot(x + side * (8 + drift / 2), y - drift, [70, 108, 127]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_creatures_have_distinct_nonempty_silhouettes() {
        let mut hashes = std::collections::BTreeSet::new();
        for k in 2..5 {
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            creature(&mut Paint::new(&mut bytes), 30, 30, k, 0, 0., false);
            assert!(bytes.iter().filter(|v| **v > 0).count() > 90);
            hashes.insert(bytes);
        }
        assert_eq!(hashes.len(), 3);
    }
    #[test]
    fn ancient_crown_is_drawn_when_root_is_below_view() {
        let mut g = Cave::new(41);
        let a = g.flora.plants.iter().find(|p| p.ancient).unwrap().clone();
        let oy = a.point(0.85).y as i32 - 100;
        let ox = a.root.x as i32 - 192;
        g.flora.plants = vec![a];
        g.flora.branches.clear();
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        living_flora(&mut Paint::new(&mut bytes), &g, ox, oy);
        assert!(bytes.iter().any(|b| *b > 0));
    }
    #[test]
    fn severed_ancient_crown_and_frond_debris_render_as_the_same_plant() {
        use cave::flora::{BodyKind, Branch, Species};
        let mut g = Cave::new(41);
        let a = g.flora.plants.iter().find(|p| p.ancient).unwrap().clone();
        let ox = a.root.x as i32 - 60;
        let oy = a.root.y as i32 - 220;
        let tip = a.point(0.9);
        let mut crown = Branch::new(a.point(0.6), tip, V2::ZERO, a.variant, BodyKind::Wood);
        crown.ancient = true;
        crown.crown = true;
        let mut frond = Branch::new(
            V2::new(a.root.x, a.root.y - 20.),
            V2::new(a.root.x + 4., a.root.y - 26.),
            V2::ZERO,
            7,
            BodyKind::Frond,
        );
        frond.species = Species::Fungus as u8;
        g.flora.plants.clear();
        g.flora.branches = vec![crown, frond];
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        living_flora(&mut Paint::new(&mut bytes), &g, ox, oy);
        let at = |x: f32, y: f32| {
            let (px, py) = (x as i32 - ox, y as i32 - oy);
            assert!((0..WIDTH as i32).contains(&px), "px {px}");
            assert!((0..HEIGHT as i32).contains(&py), "py {py}");
            let i = (py * WIDTH as i32 + px) as usize * 4;
            [bytes[i], bytes[i + 1], bytes[i + 2]]
        };
        // The falling crown keeps its teal cap at the piece tip.
        let cap = at(tip.x, tip.y);
        assert!(
            cap[1] > cap[2] / 2 && cap[1] > 60,
            "crown cap missing at {tip:?}: {cap:?}"
        );
        // The falling soft piece carries the fungal flesh palette, not wood.
        let mid = g.flora.branches[1].point(0.5);
        let flesh = at(mid.x, mid.y);
        assert!(
            flesh == [172, 150, 166] || flesh == [86, 75, 83],
            "frond flesh color {flesh:?}"
        );
    }
    #[test]
    fn real_flora_renderer_covers_all_species_biomes_and_varied_pigments() {
        use cave::flora::{Plant, Species};
        let mut g = Cave::new(41);
        g.flora.branches.clear();
        let mut bytes = vec![0; WIDTH * HEIGHT * 4];
        for y in [300., 800., 1300.] {
            for seed in 0..24 {
                for species in [
                    Species::Grass,
                    Species::Fern,
                    Species::Bush,
                    Species::Reed,
                    Species::Fungus,
                    Species::Tree,
                ] {
                    let mut a = Plant::new(V2::new(100., y), species, hash(seed));
                    a.growth = 0.9;
                    g.flora.plants = vec![a];
                    bytes.fill(0);
                    living_flora(&mut Paint::new(&mut bytes), &g, 0, y as i32 - 140);
                    assert!(bytes.iter().any(|v| *v > 0));
                }
            }
        }
    }
    #[test]
    fn individual_plant_geometry_changes_silhouette() {
        use cave::flora::{Plant, Species};
        let mut silhouettes = std::collections::BTreeSet::new();
        for v in 0..32 {
            let mut a = Plant::new(V2::new(100., 120.), Species::Tree, v);
            a.growth = 0.9;
            let geometry: Vec<_> = (0..a.limb_count())
                .filter_map(|k| a.limb(k))
                .map(|(a, b)| [a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits()])
                .collect();
            silhouettes.insert(geometry);
        }
        assert_eq!(silhouettes.len(), 32);
    }
    #[test]
    fn cut_tree_has_no_teleported_canopy() {
        use cave::flora::{Plant, Species};
        let mut a = Plant::new(V2::new(100., 120.), Species::Tree, 41);
        assert!(a.limb(0).is_some());
        a.cut = true;
        assert!(a.limb(0).is_none());
    }
    #[test]
    fn each_new_plant_is_drawn_and_clips() {
        for k in 5..8 {
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            plant(
                &mut Paint::new(&mut bytes),
                20,
                30,
                k,
                41,
                Biome::Cistern,
                10,
            );
            assert!(bytes.iter().any(|v| *v > 0));
            plant(
                &mut Paint::new(&mut bytes),
                -8,
                -5,
                k,
                41,
                Biome::Cistern,
                10,
            );
        }
    }
}
