//! Original organic geometry, finite deposits and context-placed debris.
//! Logical connectivity is separate from its curved raster embedding.
#[path = "cave_ruins.rs"]
pub mod ruins;
#[path = "cave_sites.rs"]
mod sites;
use super::{Biome, Edge, Province, Room, RoutePoint, Scene, World, geology, roll};
use crate::{
    V2,
    cave::{Cell, Field, H, Matter, W},
};
#[derive(Clone, Debug)]
pub struct Detail {
    pub pos: V2,
    pub kind: u8,
    pub variant: u32,
}
fn point(pos: V2, rest: bool) -> RoutePoint {
    RoutePoint { pos, rest }
}
fn lobes(r: &Room) -> [(f32, f32, f32, f32); 3] {
    let v = r.variant;
    let (sx, sy) = match v % 5 {
        0 => (0.58, 1.15),
        1 => (1.10, 1.04),
        2 => (0.76, 0.64),
        3 => (0.60, 1.37),
        _ => (0.91, 0.88),
    };
    let (bx, by) = match r.biome {
        Biome::Mine => (0.94, 0.91),
        Biome::Cistern => (1.08, 1.05),
        Biome::Cinders => (0.87, 1.14),
    };
    let (sx, sy) = (sx * bx, sy * by);
    [
        (
            0.,
            -4.,
            (38. + (v % 27) as f32) * sx,
            (28. + ((v >> 5) % 24) as f32) * sy,
        ),
        (
            (-22. - ((v >> 10) % 19) as f32) * sx,
            -14. + ((v >> 14) % 29) as f32,
            (24. + ((v >> 18) % 22) as f32) * sx,
            (20. + ((v >> 22) % 19) as f32) * sy,
        ),
        (
            (22. + ((v >> 7) % 22) as f32) * sx,
            -18. + ((v >> 16) % 33) as f32,
            (25. + ((v >> 21) % 21) as f32) * sx,
            (21. + ((v >> 26) % 18) as f32) * sy,
        ),
    ]
}
fn outline(r: &Room, x: i32) -> Option<(i32, i32)> {
    let mut roof = i32::MAX;
    let mut floor = i32::MIN;
    for (dx, dy, rx, ry) in lobes(r) {
        let t = (x as f32 - r.center.x - dx) / rx;
        if t.abs() <= 1. {
            let extent = (1. - t * t).max(0.).sqrt() * ry;
            roof = roof.min((r.center.y + dy - extent) as i32);
            floor = floor.max((r.center.y + dy + extent) as i32);
        }
    }
    if roof == i32::MAX {
        None
    } else {
        let dx = x as f32 - r.center.x;
        let v = r.variant;
        let wide = 54. + ((v >> 9) % 22) as f32;
        let t = (dx / wide).abs();
        // Six province-specific cross-sections, plus the original multi-lobe
        // chamber. The graph route reserve is carved only after these profiles.
        let profile = if r.refuge || v.is_multiple_of(7) {
            None
        } else if t > 1. {
            return None;
        } else {
            let (up, down) = r.province.relief(t, dx, v);
            Some((
                r.center.y as i32 - up as i32,
                r.center.y as i32 + down as i32,
            ))
        };
        let (roof, floor) = profile.unwrap_or((roof, floor));
        let broad = geology::noise(v ^ 91, x, 0, 29, 1) / 80 - 6;
        let teeth = geology::noise(v ^ 187, x, 0, 6, 1) / 170 - 3;
        Some((roof + broad + teeth, floor + broad / 2 - teeth / 2))
    }
}
/// Smoothly bent polylines rather than rectangular center-to-center highways.
fn connector(seed: u32, a: V2, b: V2, id: usize) -> Vec<V2> {
    let bend = (roll(seed, 61, id) % 31) as f32 - 15.;
    let d = b - a;
    let normal = if d.x.abs() > d.y.abs() {
        V2::new(0., 1.)
    } else {
        V2::new(1., 0.)
    };
    (0..=8)
        .map(|i| {
            let t = i as f32 / 8.;
            a + d * t
                + normal
                    * ((std::f32::consts::PI * t).sin() * bend
                        + (t * std::f32::consts::TAU).sin() * bend * 0.25)
        })
        .collect()
}
fn shaft(w: &World, e: &Edge) -> Vec<V2> {
    let a = w.rooms[e.a].center;
    let b = w.rooms[e.b].center;
    connector(
        w.seed,
        V2::new(e.shaft_x, a.y),
        V2::new(e.shaft_x, b.y),
        e.a * 79 + e.b,
    )
}
pub fn spine(w: &World, e: &Edge) -> Vec<V2> {
    let a = w.rooms[e.a].center;
    let b = w.rooms[e.b].center;
    if e.a / super::COLS == e.b / super::COLS {
        connector(w.seed, a, b, e.a * 71 + e.b)
    } else {
        let mut out = connector(w.seed, a, V2::new(e.shaft_x, a.y), e.a * 89 + e.b);
        out.extend(shaft(w, e).into_iter().skip(1));
        out.extend(
            connector(w.seed, V2::new(e.shaft_x, b.y), b, e.a * 97 + e.b)
                .into_iter()
                .skip(1),
        );
        out
    }
}
fn station(w: &World, e: &Edge, k: usize) -> V2 {
    shaft(w, e)[k]
}
fn bay(s: V2) -> V2 {
    V2::new((s.x - 32.).max(17.), s.y)
}
/// Same geometry used for carving and audit. Upward shafts have explicit small
/// resting bays; no global flat floor is inserted under every connection.
pub fn edge_route(w: &World, e: &Edge, from: usize) -> Vec<RoutePoint> {
    let forward = from == e.a;
    let mut path = if e.a / super::COLS == e.b / super::COLS {
        spine(w, e)
    } else {
        let a = w.rooms[e.a].center;
        let b = w.rooms[e.b].center;
        let mut p = connector(w.seed, a, V2::new(e.shaft_x, a.y), e.a * 89 + e.b);
        if forward {
            p.extend(shaft(w, e).into_iter().skip(1));
        } else {
            // Construct a forward representation of the reverse climb, then reverse it below.
            let mut ascent = vec![V2::new(e.shaft_x, b.y)];
            let s = shaft(w, e);
            for k in (1..8).rev() {
                let c = s[k];
                if k == 3 || k == 6 {
                    ascent.push(V2::new(c.x, c.y - 12.));
                    ascent.push(bay(c));
                    ascent.push(V2::new(c.x, c.y - 12.));
                }
                ascent.push(c);
            }
            ascent.push(V2::new(e.shaft_x, a.y));
            ascent.reverse();
            p.extend(ascent.into_iter().skip(1));
        }
        p.extend(
            connector(w.seed, V2::new(e.shaft_x, b.y), b, e.a * 97 + e.b)
                .into_iter()
                .skip(1),
        );
        p
    };
    if !forward {
        path.reverse();
    }
    let end = if forward { e.b } else { e.a };
    path.into_iter()
        .skip(1)
        .map(|p| {
            let rest = p == w.rooms[end].center
                || (!forward
                    && [3, 6].iter().any(|k| {
                        let s = station(w, e, *k);
                        p == bay(s)
                    }));
            point(p, rest)
        })
        .collect()
}
fn carve_segment(f: &mut Field, a: V2, b: V2, seed: u32) {
    let d = b - a;
    if d.x.abs() >= d.y.abs() {
        let lo = a.x.min(b.x).floor() as i32;
        let hi = a.x.max(b.x).ceil() as i32;
        for x in lo..=hi {
            let t = if d.x.abs() > 0.01 {
                (x as f32 - a.x) / d.x
            } else {
                0.
            };
            let y = a.y + d.y * t;
            let roof = 16 + geology::noise(seed, x, 0, 23, 1) / 70;
            let floor = 11 + geology::noise(seed ^ 71, x, 0, 29, 1) / 95;
            f.rect(x, y.floor() as i32 - roof, 1, roof + floor + 1, Matter::Air);
        }
    } else {
        let lo = a.y.min(b.y).floor() as i32;
        let hi = a.y.max(b.y).ceil() as i32;
        for y in lo..=hi {
            let t = (y as f32 - a.y) / d.y;
            let x = a.x + d.x * t;
            let left = 18 + geology::noise(seed, 0, y, 1, 21) / 115;
            let right = 17 + geology::noise(seed ^ 71, 0, y, 1, 27) / 95;
            f.rect(x.floor() as i32 - left, y, left + right + 1, 1, Matter::Air);
        }
    }
}
fn carve_path(f: &mut Field, p: &[V2], seed: u32) {
    for pair in p.windows(2) {
        carve_segment(f, pair[0], pair[1], seed);
    }
}
fn ellipse(f: &mut Field, c: V2, rx: i32, ry: i32, mat: Matter) {
    for x in -rx..=rx {
        let t = x as f32 / rx as f32;
        let h = ((1. - t * t).max(0.).sqrt() * ry as f32) as i32;
        f.rect(c.x as i32 + x, c.y as i32 - h, 1, h * 2 + 1, mat);
    }
}
pub fn details(w: &World) -> Vec<Detail> {
    let mut out = Vec::new();
    for (i, r) in w.rooms.iter().enumerate() {
        for j in 0..(6 + (r.variant % 7) as usize + if r.scene == Scene::Grove { 8 } else { 0 }) {
            let v = roll(w.seed, 72, i * 31 + j);
            let x = r.center.x as i32 + (v % 101) as i32 - 50;
            if let Some((roof, floor)) = outline(r, x) {
                let kind = match (r.biome, r.scene, j % 4) {
                    (_, Scene::Grove, 0..=1) => 5,
                    (Biome::Cistern, _, 0) => 7,
                    (Biome::Cistern, _, 1) => 6,
                    _ => ((v >> 9) % 8) as u8,
                };
                let y = if kind == 4 { roof - 1 } else { floor + 1 };
                if x <= 5 || x >= (W - 5) as i32 || y <= 5 || y >= (H - 5) as i32 {
                    continue;
                }
                out.push(Detail {
                    pos: V2::new(x as f32, y as f32),
                    kind,
                    variant: v,
                });
            }
        }
    }
    out
}
/// Noita-inspired chemical pockets: lava in the deep ash biome, acid and
/// gunpowder in the mines, sludge and alcohol in flooded/industrial rooms.
/// Variant-gated so every seed keeps its own spread of hazards.
fn pockets(w: &World, f: &mut Field) {
    for (i, r) in w.rooms.iter().enumerate() {
        if r.refuge {
            continue;
        }
        let x = r.center.x as i32;
        let side = if i % 2 == 0 { 1 } else { -1 };
        let (px, pw) = (
            x + side * (44 - (r.variant % 5) as i32),
            9 + (r.variant % 7) as i32,
        );
        let (_roof, floor) = match outline(r, px) {
            Some(v) => v,
            None => continue,
        };
        let depth = 5 + (r.variant % 4) as i32;
        match (r.biome, r.variant % 16) {
            (Biome::Cinders, 0..=1) => {
                f.rect(px - pw, floor - depth, pw * 2 + 1, depth, Matter::Lava);
            }
            (Biome::Mine, 4..=5) => {
                f.rect(px - pw, floor - depth, pw * 2 + 1, depth, Matter::Acid);
            }
            (Biome::Cistern, 8) => {
                f.rect(px - pw, floor - depth, pw * 2 + 1, depth, Matter::Sludge);
            }
            (Biome::Mine, 9) => {
                let h = 3 + (r.variant % 3) as i32;
                f.rect(px - 4, floor - h, 9, h, Matter::Gunpowder);
            }
            (Biome::Cinders, 6) => {
                f.rect(px - pw, floor - depth, pw * 2 + 1, depth, Matter::Alcohol);
            }
            _ => {}
        }
    }
}
fn features(w: &World, f: &mut Field) {
    for (i, r) in w.rooms.iter().enumerate() {
        if r.refuge {
            continue;
        }
        let x = r.center.x as i32;
        let y = r.center.y as i32;
        match r.scene {
            Scene::SandShelf => {
                for xx in x - 52..=x + 48 {
                    if let Some((_, floor)) = outline(r, xx) {
                        let h = ((1. - ((xx - x) as f32 / 52.).powi(2)).max(0.) * 17.) as i32;
                        f.rect(xx, floor - h + 1, 1, h, Matter::Sand);
                    }
                }
            }
            Scene::Reservoir | Scene::OilWorks => {
                let width = if r.scene == Scene::Reservoir {
                    40 + (r.variant % 18) as i32
                } else {
                    27 + (r.variant % 12) as i32
                };
                let surface = y + 21;
                for dx in -width..=width {
                    let depth = ((1. - (dx as f32 / width as f32).powi(2)).max(0.)
                        * if r.scene == Scene::Reservoir {
                            19.
                        } else {
                            12.
                        }) as i32;
                    if depth < 1 {
                        continue;
                    }
                    f.rect(x + dx, surface + depth, 1, 4, Matter::Rock);
                    f.rect(
                        x + dx,
                        surface,
                        1,
                        depth,
                        if r.scene == Scene::Reservoir {
                            Matter::Water
                        } else {
                            Matter::Oil
                        },
                    );
                }
            }
            Scene::Pillars | Scene::Crystals => {
                for side in [-1, 1] {
                    let xx = x + side * (27 + (r.variant % 17) as i32);
                    if let Some((_, floor)) = outline(r, xx) {
                        let h = 9 + (roll(w.seed, 74, i) % 14) as i32;
                        for dy in 0..h {
                            let radius = (h - dy) / 5 + 1;
                            f.rect(
                                xx - radius,
                                floor - dy,
                                radius * 2 + 1,
                                1,
                                if r.scene == Scene::Crystals {
                                    Matter::Crystal
                                } else {
                                    Matter::Rock
                                },
                            );
                        }
                    }
                }
            }
            Scene::Grove | Scene::Waterfall | Scene::Geode => sites::feature(r, f),
            Scene::Gallery => {
                for side in [-1, 1] {
                    let xx = x + side * 43;
                    if let Some((_, floor)) = outline(r, xx) {
                        let h = 8 + ((r.variant >> (if side < 0 { 4 } else { 8 })) % 19) as i32;
                        f.rect(xx, floor - h, 2, h, Matter::Wood);
                    }
                }
            }
        }
        // Roof grammar follows the province instead of adding the same three
        // stalactites to every mine gallery/basalt/oil room.
        for j in 0..3 {
            let xx = x - 38 + j * 31 + (r.variant % 9) as i32;
            if let Some((roof, _)) = outline(r, xx) {
                use super::Province;
                let h = 5 + ((r.variant >> (j * 3)) % 11) as i32;
                match r.province {
                    Province::Karst => {
                        for dy in 0..h {
                            let radius = (h - dy) / 5;
                            f.rect(xx - radius, roof + dy, radius * 2 + 1, 1, Matter::Rock);
                        }
                    }
                    Province::Basalt => {
                        f.rect(xx - 2, roof, 5, (h / 2).max(3), Matter::Rock);
                    }
                    Province::Shale => {
                        f.rect(xx - 8, roof, 17, 2, Matter::Rock);
                    }
                    // Roots/fungi already have their own support-driven layer.
                    Province::Timber | Province::Mycelium | Province::Oil => {}
                }
            }
        }
    }
}
fn detail_materials(w: &World, f: &mut Field) {
    for d in &w.details {
        let x = d.pos.x as i32;
        let y = d.pos.y as i32;
        if d.kind == 4 {
            if f.get(x, y).solid() && !f.get(x, y + 1).solid() {
                // Hanging roots curve with depth; timber/mycelium provinces grow
                // the longest strands. Only Air is filled, never materials.
                let long = matches!(
                    Province::at(w.seed, x, y),
                    Province::Timber | Province::Mycelium
                );
                let length = (4 + (d.variant % 11) as i32) * if long { 2 } else { 1 };
                let dir = if d.variant & 1 == 0 { 1 } else { -1 };
                for j in 1..length {
                    let sway = j * j / 14 * dir;
                    if f.get(x + sway, y + j) == Matter::Air {
                        f.put(x + sway, y + j, Matter::Wood);
                    }
                }
            }
            continue;
        }
        if !f.get(x, y).solid() || f.get(x, y - 1) != Matter::Air {
            continue;
        }
        if d.kind <= 1 && !d.variant.is_multiple_of(4) {
            continue;
        }
        match d.kind {
            0 => {
                let length = 5 + (d.variant % 12) as i32;
                for dx in -length / 2..=length / 2 {
                    let yy = y - 1 + (dx * (if d.variant & 1 == 0 { 1 } else { -1 })) / 8;
                    if f.get(x + dx, yy) == Matter::Air {
                        f.put(x + dx, yy, Matter::Wood);
                    }
                }
            }
            1 => ellipse(
                f,
                V2::new(x as f32, (y - 1) as f32),
                2 + (d.variant % 3) as i32,
                2,
                Matter::Rock,
            ),
            _ => {}
        }
    }
}
/// Mine timbering: a horizontal roof beam on the ceiling line, with a decay
/// gap, applied after every late carve so no pass can strip the supports.
/// Wood burns and blasts, so beams stay destructible cover, not indestructible.
fn timbering(w: &World, reserve: &Field, f: &mut Field) {
    for r in &w.rooms {
        if r.biome != Biome::Mine || r.refuge || r.variant % 4 != 1 {
            continue;
        }
        let x = r.center.x as i32;
        let gap = ((r.variant >> 6) % 21) as i32 - 10;
        for xx in x - 40..=x + 40 {
            if let Some((roof, floor)) = outline(r, xx) {
                if (xx - x - gap).abs() < 4 {
                    continue;
                }
                // Beam follows the actual local ceiling: the first solid cell
                // with air below, near the authored roof line. Neighbouring
                // chambers and late cuts may open the roof higher than this
                // room's own outline, so the search reaches well above it.
                let ceiling = (roof - 18..=roof + 8)
                    .find(|&y| f.get(xx, y).solid() && f.get(xx, y + 1) == Matter::Air);
                if let Some(y) = ceiling {
                    // Timbering runs after every route carve, so no beam or
                    // prop may occupy a cell of the swept actor reserve.
                    if reserve.get(xx, y + 1) != Matter::Air {
                        f.put(xx, y + 1, Matter::Wood);
                    }
                    // Props under the beam: every ninth column a post grows
                    // downward with a diagonal brace foot, visibly carrying
                    // the roof mass. The reserve check keeps every route,
                    // cache path and enemy box open.
                    if (xx - x + gap).rem_euclid(9) < 2 {
                        let mut reach = 0;
                        for dy in 2..=((floor - 1).min(y + 29) - y).max(1) {
                            let yy = y + dy;
                            if f.get(xx, yy) != Matter::Air || reserve.get(xx, yy) == Matter::Air {
                                break;
                            }
                            f.put(xx, yy, Matter::Wood);
                            reach = dy;
                        }
                        if reach > 2 {
                            let dir = if xx <= x + gap { 1 } else { -1 };
                            let fy = y + reach + 1;
                            if f.get(xx + dir, fy) == Matter::Air
                                && reserve.get(xx + dir, fy) != Matter::Air
                            {
                                f.put(xx + dir, fy, Matter::Wood);
                            }
                        }
                    }
                }
            }
        }
    }
}
pub fn rasterize(w: &World) -> Field {
    let mut f = rasterize_base(w);
    let seams = super::seams::plan(w, &f);
    super::seams::apply(&mut f, &seams);
    f
}
/// Common generation before optional seams; paired audits use this exact base.
pub fn rasterize_base(w: &World) -> Field {
    let mut f = Field {
        cells: vec![Cell::default(); W * H],
        turn: 0,
        moved: vec![0; (W * H).div_ceil(64)],
        reacted: vec![0; (W * H).div_ceil(64)],
        blasts: Vec::new(),
    };
    for y in 0..H {
        for x in 0..W {
            let mat = if x < 5 || y < 5 || x >= W - 5 || y >= H - 5 {
                Matter::Bedrock
            } else {
                geology::substrate(w.seed, x as i32, y as i32)
            };
            let i = y * W + x;
            f.cells[i].mat = mat;
        }
    }
    for r in &w.rooms {
        for x in r.center.x as i32 - 90..=r.center.x as i32 + 90 {
            if let Some((roof, floor)) = outline(r, x) {
                f.rect(x, roof, 1, floor - roof + 1, Matter::Air);
            }
        }
        // Optional meandering side pocket, connected but never mandatory.
        if !r.refuge && r.variant.is_multiple_of(3) {
            let v = r.variant;
            let a = r.center + V2::new(if v & 1 == 0 { -34. } else { 34. }, -4.);
            let b = a + V2::new(
                if v & 1 == 0 { -22. } else { 22. },
                -22. - ((v >> 4) % 17) as f32,
            );
            carve_segment(&mut f, a, b, v);
            ellipse(
                &mut f,
                b,
                13 + (v % 10) as i32,
                12 + ((v >> 7) % 9) as i32,
                Matter::Air,
            );
        }
    }
    geology::coat_floors(w.seed, &mut f);
    features(w, &mut f);
    pockets(w, &mut f);
    detail_materials(w, &mut f);
    province_features(w, &mut f);
    super::landmarks::build(w, &mut f);
    settle_columns(&mut f);
    // Carve finite real connections AFTER deposits/debris. No flat stone highway.
    for e in &w.edges {
        super::reaches::carve_main(w, &mut f, e);
        if e.a / super::COLS != e.b / super::COLS {
            for k in [3, 6] {
                let p = station(w, e, k);
                ellipse(&mut f, bay(p) + V2::new(2., -4.), 19, 18, Matter::Air);
                f.rect(bay(p).x as i32 - 6, p.y as i32 + 10, 13, 3, Matter::Rock);
            }
        }
    }
    super::reaches::excavate(w, &mut f);
    for (i, c) in w.caches.iter().enumerate() {
        if !w.reaches.iter().any(|s| s.cache == Some(i)) {
            carve_path(&mut f, &super::reaches::cache_path(w, i), 0x43414348);
        }
        ellipse(&mut f, c.pos, 12, 13, Matter::Air);
        f.rect(
            c.pos.x as i32 - 10,
            c.pos.y as i32 + 10,
            21,
            3,
            Matter::Rock,
        );
    }
    for (p, _) in &w.enemy_spawns {
        f.rect(p.x as i32 - 7, p.y as i32 - 9, 15, 19, Matter::Air);
    }
    crate::cave::ancient::carve(w, &mut f);
    // Supported rounded outcrops, not floating uniform slabs.
    for r in &w.rooms {
        ellipse(
            &mut f,
            r.center + V2::new(0., -3.),
            if r.refuge { 36 } else { 18 },
            24,
            Matter::Air,
        );
        for dx in -27..=27 {
            let x = r.center.x as i32 + dx;
            if let Some((_, floor)) = outline(r, x) {
                let relief = match r.variant % 5 {
                    0 => dx * dx / 48,
                    1 => dx.abs() / 3,
                    2 => {
                        if dx < 0 {
                            (-dx) / 8
                        } else {
                            dx / 2
                        }
                    }
                    3 => (dx.abs() / 9) * 2,
                    _ => dx * dx / 80 + dx.abs() / 7,
                };
                let top = r.center.y as i32 + 10 + relief;
                if floor + 5 > top {
                    let mat = if r.scene == Scene::Grove
                        && (dx + (r.variant % 19) as i32 - 9).abs() < 17
                    {
                        Matter::Soil
                    } else {
                        geology::substrate(w.seed, x, floor + 3)
                    };
                    f.rect(
                        x,
                        top,
                        1,
                        floor + 6 - top,
                        if mat == Matter::Sand {
                            Matter::Soil
                        } else {
                            mat
                        },
                    );
                }
            }
        }
        if r.refuge {
            f.rect(
                r.center.x as i32 - 16,
                r.center.y as i32 + 10,
                33,
                3,
                Matter::Bedrock,
            );
        }
    }
    let reserve = actor_reserve(w);
    ruins::build(w, &mut f);
    super::landmarks::furnish(w, &mut f);
    // Preserve the actual finite bearing cells of old room/rest landings;
    // optional side-nook excavation must not silently remove their support.
    let mut bearing = Vec::new();
    for e in &w.edges {
        for from in [e.a, e.b] {
            for p in edge_route(w, e, from).into_iter().filter(|p| p.rest) {
                for dy in 10..=14 {
                    for dx in -8..=8 {
                        let x = p.pos.x.floor() as i32 + dx;
                        let y = p.pos.y.floor() as i32 + dy;
                        if f.get(x, y).solid() {
                            let i = y as usize * W + x as usize;
                            bearing.push((i, f.cells[i]));
                        }
                    }
                }
            }
        }
    }
    super::reaches::furnish(w, &mut f, &reserve);
    for (i, c) in bearing {
        f.cells[i] = c;
    }
    // Restore finite shaft landing pads after optional excavations. These
    // are explicit original ascent rests, never an added global highway.
    for e in &w.edges {
        if e.a / super::COLS != e.b / super::COLS {
            for k in [3, 6] {
                let p = station(w, e, k);
                f.rect(bay(p).x as i32 - 6, p.y as i32 + 10, 13, 3, Matter::Rock);
            }
        }
    }
    // Exact swept-body reserve, not an added straight corridor or level floor.
    // Local pads/deposits may meet a sloping connection; trim only its actor tube.
    for e in &w.edges {
        let mut route = vec![w.rooms[e.a].center];
        route.extend(edge_route(w, e, e.a).into_iter().map(|p| p.pos));
        clear_actor_path(&mut f, &route);
        let mut route = vec![w.rooms[e.b].center];
        route.extend(edge_route(w, e, e.b).into_iter().map(|p| p.pos));
        clear_actor_path(&mut f, &route);
    }
    for (i, _) in w.caches.iter().enumerate() {
        clear_actor_path(&mut f, &super::reaches::cache_path(w, i));
    }
    for s in &w.reaches {
        clear_actor_path(&mut f, &s.path);
    }
    // Never turn exposed Sand into an artificial Soil/Rock retaining skin.
    // Settle final selective failures after ALL late actor cuts below.
    // Reserve actors after late ruins/outcrops too; a timber post must never
    // spawn inside the full seven-by-nine enemy collision body.
    for (p, _) in &w.enemy_spawns {
        f.rect(p.x as i32 - 7, p.y as i32 - 9, 15, 19, Matter::Air);
    }
    timbering(w, &strict_actor_reserve(w), &mut f);
    // Predict loose overburden BEFORE play. The already excavated swept actor
    // reserve carries its spoil away; it must not be kept open by cementing sand.
    // Static rock/wood/competent soil outside the real cuts stay untouched.
    crate::cave::surface::build(w, &mut f);
    let outlets: Vec<_> = reserve.cells.iter().map(|c| c.mat == Matter::Air).collect();
    loop {
        let changed = f.relax_sediment_roofs((5, W as i32 - 6, 5, H as i32 - 6));
        let (removed, moved) = f.settle_excavated_sand(&outlets);
        if changed == 0 && removed == 0 && moved == 0 {
            break;
        }
    }
    // Outer shell is restored last; overshooting ellipses cannot perforate it.
    for y in 0..H {
        for x in 0..W {
            if x < 5 || y < 5 || x >= W - 5 || y >= H - 5 {
                f.cells[y * W + x] = Cell {
                    mat: Matter::Bedrock,
                    ..Cell::default()
                };
            }
        }
    }
    f
}

/// Exact shared mask, used by content placement and final spoil settling.
pub fn actor_reserve(w: &World) -> Field {
    let mut reserve = Field::empty();
    // Build the mask explicitly, since an empty Field has Air everywhere.
    reserve.cells.fill(Cell {
        mat: Matter::Rock,
        ..Cell::default()
    });
    for e in &w.edges {
        for start in [e.a, e.b] {
            let mut route = vec![w.rooms[start].center];
            route.extend(edge_route(w, e, start).into_iter().map(|p| p.pos));
            clear_actor_path(&mut reserve, &route);
        }
    }
    for (i, _) in w.caches.iter().enumerate() {
        clear_actor_path(&mut reserve, &super::reaches::cache_path(w, i));
    }
    for s in &w.reaches {
        clear_actor_path(&mut reserve, &s.path);
    }
    for (p, _) in &w.enemy_spawns {
        reserve.rect(p.x as i32 - 7, p.y as i32 - 9, 15, 19, Matter::Air);
    }

    clear_actor_path(&mut reserve, &crate::cave::surface::route(w));
    reserve
}

/// The exact standing body box (the audit's `blocked` envelope), sampled with
/// the audits' own segment subdivision, so every audited sample rect is fully
/// covered. Late props may still occupy the wider carve margin rows.
pub fn strict_actor_reserve(w: &World) -> Field {
    let mut reserve = Field::empty();
    reserve.cells.fill(Cell {
        mat: Matter::Rock,
        ..Cell::default()
    });
    let mut segments: Vec<Vec<V2>> = Vec::new();
    for e in &w.edges {
        for start in [e.a, e.b] {
            let mut route = vec![w.rooms[start].center];
            route.extend(edge_route(w, e, start).into_iter().map(|p| p.pos));
            segments.push(route);
        }
    }
    for (i, _) in w.caches.iter().enumerate() {
        segments.push(super::reaches::cache_path(w, i));
    }
    for s in &w.reaches {
        segments.push(s.path.clone());
    }
    segments.push(crate::cave::surface::route(w));
    for points in &segments {
        for pair in points.windows(2) {
            let d = pair[1] - pair[0];
            let n = (d.length()).ceil().max(1.) as usize;
            for k in 0..=n {
                let p = pair[0] + d * (k as f32 / n as f32);
                reserve.rect(
                    p.x.floor() as i32 - 3,
                    p.y.floor() as i32 - 8,
                    7,
                    17,
                    Matter::Air,
                );
            }
        }
    }
    for (p, _) in &w.enemy_spawns {
        reserve.rect(p.x as i32 - 7, p.y as i32 - 9, 15, 19, Matter::Air);
    }
    reserve
}

fn clear_actor_path(f: &mut Field, points: &[V2]) {
    for pair in points.windows(2) {
        let d = pair[1] - pair[0];
        let n = (d.length() * 2.).ceil().max(1.) as usize;
        for k in 0..=n {
            let p = pair[0] + d * (k as f32 / n as f32);
            f.rect(
                p.x.floor() as i32 - 4,
                p.y.floor() as i32 - 9,
                9,
                19,
                Matter::Air,
            );
        }
    }
}

pub fn cache_site(r: &Room, variant: u32) -> V2 {
    let x = r.center.x as i32
        + if variant & 1 == 0 { -1 } else { 1 } * (30 + ((variant >> 4) % 16) as i32);
    let floor = outline(r, x).map_or(r.center.y as i32 + 25, |(_, f)| f);
    V2::new(x as f32, (floor - 9) as f32)
}
#[cfg(test)]
#[path = "cave_nature_tests.rs"]
mod tests;

fn settle_columns(f: &mut Field) {
    for x in 5..W - 5 {
        let mut floor = H - 6;
        for y in (5..H - 5).rev() {
            let i = y * W + x;
            match f.cells[i].mat {
                Matter::Air => {}
                Matter::Sand | Matter::Gunpowder => {
                    if floor > y {
                        f.cells.swap(i, floor * W + x);
                    }
                    floor = floor.saturating_sub(1);
                }
                _ => {
                    floor = y.saturating_sub(1);
                }
            }
        }
    }
}

fn province_features(w: &World, f: &mut Field) {
    use super::Province;
    for r in w.rooms.iter().filter(|r| !r.refuge) {
        let (cx, cy) = (r.center.x as i32, r.center.y as i32);
        let side = if r.variant & 1 == 0 { -1 } else { 1 };
        let x = cx + side * 53;
        let Some((roof, floor)) = outline(r, x) else {
            continue;
        };
        match r.province {
            Province::Timber => {
                // Beam ends meet both ceiling and floor; cuts remain physical.
                for dx in [-48, 48] {
                    if let Some((top, bottom)) = outline(r, cx + dx) {
                        f.rect(cx + dx, top - 2, 3, bottom - top + 5, Matter::Wood);
                        for xx in cx - 48..=cx + 50 {
                            if let Some((t, _)) = outline(r, xx) {
                                f.rect(xx, t + 2, 1, 3, Matter::Wood);
                            }
                        }
                    }
                }
            }
            Province::Shale => {
                for xx in x - 19..=x + 19 {
                    if let Some((_, bottom)) = outline(r, xx) {
                        let h = (19 - (xx - x).abs()) / 2;
                        f.rect(xx, bottom - h, 1, h + 1, Matter::Sand);
                    }
                }
            }
            Province::Karst | Province::Oil => {
                let y = cy - 26;
                // Rock neck attaches the finite cell vessel to native roof.
                f.rect(x - 3, roof - 4, 7, (y - 10 - roof + 5).max(1), Matter::Rock);
                super::province::vessel(
                    f,
                    V2::new(x as f32, y as f32),
                    if r.province == Province::Karst {
                        Matter::Water
                    } else {
                        Matter::Oil
                    },
                    Matter::Rock,
                    -side,
                );
                // A small real catch basin, not a painted waterfall.
                f.rect(x - 19, floor + 1, 39, 4, Matter::Rock);
                if r.province == Province::Karst {
                    // Rimstone dams: stepped travertine shelves holding shallow
                    // pools, each sill one cell lower than the one behind it.
                    let count = 2 + (r.variant % 3) as i32;
                    for j in 0..count {
                        let dx = -30 + j * 21 + ((r.variant >> (j * 2)) % 7) as i32;
                        let sill = 1 + ((r.variant >> (j * 3 + 1)) % 3) as i32;
                        let Some((_, bottom)) = outline(r, cx + dx) else {
                            continue;
                        };
                        f.rect(cx + dx - 5, bottom - sill, 11, sill + 1, Matter::Rock);
                        f.rect(cx + dx - 4, bottom - sill + 1, 9, 2, Matter::Water);
                    }
                }
            }
            Province::Mycelium => {
                for dx in -22_i32..=22 {
                    let xx = x + dx;
                    if let Some((_, bottom)) = outline(r, xx) {
                        f.rect(xx, bottom + 1, 1, 5, Matter::Soil);
                    }
                }
                f.rect(x + side * 16 - 5, floor, 10, 4, Matter::Water);
                // Root bundles are finite Wood, later real actor clearance wins.
                for j in [-1, 1] {
                    for k in 0..15 {
                        let xx = x + j * (8 + k / 5);
                        if f.get(xx, roof + k) == Matter::Air {
                            f.put(xx, roof + k, Matter::Wood);
                        }
                    }
                }
                // Fungal pustules: stalked soil caps away from the water line.
                for j in 0..3 {
                    let xx = cx - 34 + j * 23 + ((r.variant >> (j % 8)) % 9) as i32;
                    let Some((_, bottom)) = outline(r, xx) else {
                        continue;
                    };
                    let h = 3 + ((r.variant >> (j + 3)) % 3) as i32;
                    for dy in 0..h {
                        if f.get(xx, bottom - dy) == Matter::Air {
                            f.put(xx, bottom - dy, Matter::Wood);
                        }
                    }
                    if f.get(xx, bottom - h) == Matter::Air {
                        f.rect(xx - 2, bottom - h, 5, 2, Matter::Soil);
                    }
                }
            }
            Province::Basalt => {
                for dx in [-55, -39, 39, 55] {
                    let xx = cx + dx;
                    if let Some((_, bottom)) = outline(r, xx) {
                        let h = 10 + ((r.variant >> ((dx.abs() / 10) % 9)) % 17) as i32;
                        f.rect(xx - 3, bottom - h, 7, h + 6, Matter::Rock);
                        f.rect(xx - 2, bottom - h - 1, 5, 2, Matter::Crystal);
                    }
                }
                // Free-standing crystal druses: self-lit shards rising from the
                // floor between the wall columns, lighting the dark basalt.
                for j in 0..3 {
                    let xx = cx - 14 + j * 27 + ((r.variant >> (j * 5)) % 11) as i32;
                    let Some((_, bottom)) = outline(r, xx) else {
                        continue;
                    };
                    let h = 4 + ((r.variant >> (j * 4 + 2)) % 6) as i32;
                    for dy in 0..h {
                        let w = (h - dy) / 3 + 1;
                        for dx in -w..=w {
                            if f.get(xx + dx, bottom - 1 - dy) == Matter::Air {
                                f.put(xx + dx, bottom - 1 - dy, Matter::Crystal);
                            }
                        }
                    }
                }
            }
        }
    }
}
