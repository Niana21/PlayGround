//! Regional passage grammar and optional physical bypasses on existing edges.
//! No new mandatory goal, reward stock, particle type or copied tile layout.
use super::{Edge, GRID_TOP, Province, World, geology, nature, roll};
use crate::{
    V2,
    cave::{Field, H, Matter, W},
};
#[derive(Clone, Debug)]
pub struct Reach {
    pub a: usize,
    pub b: usize,
    pub province: Province,
    pub path: Vec<V2>,
    pub cache: Option<usize>,
    pub variant: u32,
}
impl Reach {
    pub fn name(&self) -> &'static str {
        match self.province {
            Province::Timber => "верхний обход крепи",
            Province::Shale => "боковая осыпная галерея",
            Province::Karst => "карстовая петля",
            Province::Mycelium => "корневой обход",
            Province::Basalt => "обход каменного ребра",
            Province::Oil => "боковая нефтяная камера",
        }
    }
    pub fn center(&self) -> V2 {
        self.path[self.path.len() / 2]
    }
}
fn sample(path: &[V2], t: f32) -> V2 {
    if t <= 0. {
        return path[0];
    }
    if t >= 1. {
        return *path.last().unwrap();
    }
    let total: f32 = path.windows(2).map(|p| (p[1] - p[0]).length()).sum();
    let mut left = t * total;
    for pair in path.windows(2) {
        let d = pair[1] - pair[0];
        let n = d.length();
        if left <= n {
            return pair[0] + d * (left / n.max(0.001));
        }
        left -= n;
    }
    *path.last().unwrap()
}
pub fn distance(path: &[V2], p: V2) -> f32 {
    path.windows(2)
        .map(|pair| {
            let d = pair[1] - pair[0];
            let q = p - pair[0];
            let t = ((q.x * d.x + q.y * d.y) / d.length_sq().max(0.001)).clamp(0., 1.);
            (p - (pair[0] + d * t)).length()
        })
        .fold(f32::INFINITY, f32::min)
}
fn loop_path(w: &World, e: &Edge, side: f32) -> Vec<V2> {
    let base = nature::spine(w, e);
    let d = w.rooms[e.b].center - w.rooms[e.a].center;
    let normal = V2::new(-d.y, d.x).normalized() * side;
    let p = w.rooms[e.a].province;
    let reach = match p {
        Province::Timber => 83.,
        Province::Shale => 89.,
        Province::Karst => 104.,
        Province::Mycelium => 97.,
        Province::Basalt => 94.,
        Province::Oil => 86.,
    };
    (0..=12)
        .map(|i| {
            let t = i as f32 / 12.;
            let mut h = (std::f32::consts::PI * t).sin().max(0.) * reach;
            match p {
                Province::Timber => h = (h / 4.).round() * 4.,
                Province::Shale => h = (h / 6.).round() * 6.,
                Province::Mycelium => h *= 1. + 0.13 * (t * std::f32::consts::TAU * 2.).sin(),
                Province::Basalt => h = (h / 7.).round() * 7.,
                Province::Oil => h *= 0.88 + 0.12 * (t * std::f32::consts::TAU * 2.).cos(),
                _ => {}
            }
            if i == 0 || i == 12 {
                h = 0.;
            }
            sample(&base, t) + normal * h
        })
        .collect()
}
/// Up to two non-overlapping, context-valid bypasses per province. Refuges,
/// old set-pieces and the giant tree's root are protected, never displaced.
pub fn plan(w: &World) -> Vec<Reach> {
    plan_with_cap(w, 2)
}
/// Deeper floors weave more province bypasses: the same grammar, a higher cap.
pub fn plan_with_cap(w: &World, cap: usize) -> Vec<Reach> {
    let mut out: Vec<Reach> = Vec::new();
    let ancient = crate::cave::ancient::specimen(w).root;
    let rests: Vec<_> = w
        .edges
        .iter()
        .flat_map(|e| nature::edge_route(w, e, e.b))
        .filter(|p| p.rest)
        .map(|p| p.pos)
        .collect();
    for province in Province::ALL {
        let mut edges: Vec<_> = w
            .edges
            .iter()
            .filter(|e| {
                [e.a, e.b].iter().all(|&i| {
                    let r = &w.rooms[i];
                    r.province == province
                        && !r.refuge
                        && r.center != w.exit
                        && !w.landmarks.iter().any(|s| s.room == i)
                })
            })
            .collect();
        edges.sort_by_key(|e| {
            (
                u8::from(!w.caches.iter().any(|c| c.room == e.a || c.room == e.b)),
                roll(w.seed, 181, e.a * 97 + e.b),
            )
        });
        for e in edges {
            if out.iter().filter(|s| s.province == province).count() >= cap {
                break;
            }
            if out
                .iter()
                .any(|s| [s.a, s.b].contains(&e.a) || [s.a, s.b].contains(&e.b))
            {
                continue;
            }
            let first = if roll(w.seed, 182, e.a * 97 + e.b) & 1 == 0 {
                -1.
            } else {
                1.
            };
            let found = [first, -first]
                .into_iter()
                .map(|side| loop_path(w, e, side))
                .find(|path| {
                    distance(&nature::spine(w, e), path[6]) > 45.
                        && rests.iter().all(|r| {
                            path.windows(2).all(|pair| {
                                let d = pair[1] - pair[0];
                                let n = (d.length() * 2.).ceil().max(1.) as usize;
                                (0..=n).all(|i| {
                                    let p = pair[0] + d * (i as f32 / n as f32);
                                    (p.x - r.x).abs() > 12. || p.y < r.y + 0.5 || p.y > r.y + 23.
                                })
                            })
                        })
                        && path.iter().enumerate().all(|(k, p)| {
                            p.x > 27.
                                && p.x < (W - 28) as f32
                                && p.y > (GRID_TOP + 27) as f32
                                && p.y < (H - 28) as f32
                                && (k == 0
                                    || k == 12
                                    || Province::at(w.seed, p.x as i32, p.y as i32) == province)
                                && (p.x - ancient.x).abs().max((p.y - ancient.y).abs()) > 48.
                                && w.rooms
                                    .iter()
                                    .enumerate()
                                    .filter(|(i, r)| {
                                        r.refuge || w.landmarks.iter().any(|s| s.room == *i)
                                    })
                                    .all(|(_, r)| (r.center - *p).length_sq() > 76_f32.powi(2))
                                && out.iter().all(|s| {
                                    s.path
                                        .iter()
                                        .all(|q| (*p - *q).length_sq() > 38_f32.powi(2))
                                })
                        })
                });
            if let Some(path) = found {
                let cache = w.caches.iter().position(|c| c.room == e.a || c.room == e.b);
                out.push(Reach {
                    a: e.a,
                    b: e.b,
                    province,
                    path,
                    cache,
                    variant: roll(w.seed, 183, e.a * 97 + e.b),
                });
            }
        }
    }
    out
}
/// The same polyline is used for broad excavation, body reserve, spoil mask
/// and optional cache access. Never re-cut a straight shortcut to the cache.
pub fn cache_path(w: &World, index: usize) -> Vec<V2> {
    let cache = &w.caches[index];
    if let Some(s) = w.reaches.iter().find(|s| s.cache == Some(index)) {
        if cache.room == s.a {
            s.path[..=6].to_vec()
        } else {
            s.path[6..].iter().copied().rev().collect()
        }
    } else {
        vec![w.rooms[cache.room].center, cache.pos]
    }
}
pub fn profile(seed: u32, p: V2, vertical: bool) -> (i32, i32) {
    let x = p.x.floor() as i32;
    let y = p.y.floor() as i32;
    let n = geology::noise(seed ^ 0x52454138, x, y, 31, 37);
    let s = (geology::noise(seed ^ 0x4c4f4238, x, y, 11, 19) / 120).max(0);
    let (a, b) = match Province::at(seed, x, y) {
        Province::Timber => (17 + n / 145, 12 + n / 240),
        Province::Shale => (16 + (n / 190) * 3, 14 + (s / 2) * 3),
        Province::Karst => {
            if vertical {
                (26 + n / 75, 23 + n / 100)
            } else {
                (28 + n / 49, 16 + n / 120)
            }
        }
        Province::Mycelium => (18 + n / 59 + s, 14 + n / 105),
        Province::Basalt => {
            if vertical {
                (19 + (n / 160) * 2, 19 + (n / 160) * 2)
            } else {
                (24 + (n / 170) * 3, 17 + n / 95)
            }
        }
        Province::Oil => (17 + n / 97, 13 + (n / 210) * 2),
    };
    (a, b)
}
pub fn carve_main(w: &World, f: &mut Field, e: &Edge) {
    let path = nature::spine(w, e);
    for pair in path.windows(2) {
        let d = pair[1] - pair[0];
        let n = d.length().ceil().max(1.) as usize;
        let vertical = d.y.abs() > d.x.abs();
        for k in 0..=n {
            let p = pair[0] + d * (k as f32 / n as f32);
            let protected = w
                .rooms
                .iter()
                .any(|r| (r.center - p).length_sq() < 35_f32.powi(2))
                || w.landmarks
                    .iter()
                    .any(|s| (s.center - p).length_sq() < 73_f32.powi(2));
            let (a, b) = if protected {
                if vertical { (22, 23) } else { (27, 20) }
            } else {
                profile(w.seed, p, vertical)
            };
            if vertical {
                f.rect(
                    p.x.floor() as i32 - a,
                    p.y.floor() as i32,
                    a + b + 1,
                    1,
                    Matter::Air,
                );
            } else {
                f.rect(
                    p.x.floor() as i32,
                    p.y.floor() as i32 - a,
                    1,
                    a + b + 1,
                    Matter::Air,
                );
            }
        }
    }
}
fn ellipse(f: &mut Field, p: V2, rx: i32, ry: i32, m: Matter) {
    for dx in -rx..=rx {
        let dy = ((1. - (dx as f32 / rx as f32).powi(2)).max(0.).sqrt() * ry as f32) as i32;
        f.rect(p.x as i32 + dx, p.y as i32 - dy, 1, dy * 2 + 1, m);
    }
}
pub fn excavate(w: &World, f: &mut Field) {
    for s in &w.reaches {
        for pair in s.path.windows(2) {
            let d = pair[1] - pair[0];
            let n = d.length().ceil().max(1.) as usize;
            for k in 0..=n {
                let p = pair[0] + d * (k as f32 / n as f32);
                ellipse(f, p, 12, 15, Matter::Air);
            }
        }
        for k in [4, 6, 8] {
            let (rx, ry) = match s.province {
                Province::Timber => (23, 18),
                Province::Shale => (27, 21),
                Province::Karst => (22, 32),
                Province::Mycelium => (25, 25),
                Province::Basalt => (18, 31),
                Province::Oil => (28, 18),
            };
            ellipse(f, s.path[k], rx, ry, Matter::Air);
        }
    }
}
fn basin(f: &mut Field, p: V2, m: Matter) {
    let (x, y) = (p.x as i32, p.y as i32 + 14);
    f.rect(x - 19, y, 39, 16, Matter::Rock);
    f.rect(x - 16, y - 2, 33, 15, Matter::Air);
    f.rect(x - 16, y + 3, 33, 10, m);
}
/// Lower niche footprint is selected against the SAME final body/spoil mask.
/// A vertical corridor cannot silently drill through a basin placed below it.
pub fn material_site(w: &World, s: &Reach, reserve: &Field) -> Option<V2> {
    let mut offsets = Vec::new();
    for dy in (0..=48).step_by(8) {
        for dx in (-64_i32..=64).step_by(8) {
            offsets.push((dx, dy));
        }
    }
    offsets.sort_by_key(|(dx, dy)| dx * dx + dy * dy);
    for k in [6, 4, 8, 3, 9, 5, 7, 2, 10] {
        for &(dx, dy) in &offsets {
            let p = s.path[k] + V2::new(dx as f32, dy as f32);
            let (x, y) = (p.x as i32, p.y as i32);
            if x < 34
                || x > W as i32 - 35
                || y < GRID_TOP as i32 + 34
                || y > H as i32 - 40
                || Province::at(w.seed, x, y) != s.province
            {
                continue;
            }
            if w.rooms.iter().enumerate().any(|(i, r)| {
                (r.refuge || w.landmarks.iter().any(|l| l.room == i))
                    && (r.center - p).length_sq() < 115_f32.powi(2)
            }) {
                continue;
            }
            if (11..=34).all(|dy| (-24..=24).all(|dx| reserve.get(x + dx, y + dy) != Matter::Air)) {
                return Some(p);
            }
        }
    }
    None
}
pub fn furnish(w: &World, f: &mut Field, reserve: &Field) {
    for s in &w.reaches {
        // Small real ledges and side rest nooks; final body reserve always wins.
        for k in [3, 6, 9] {
            let at = s.path[k];
            let d = s.path[(k + 1).min(12)] - s.path[k - 1];
            let n = if d.y.abs() > d.x.abs() {
                V2::new(if s.variant & 1 == 0 { -18. } else { 18. }, 0.)
            } else {
                V2::new(0., 0.)
            };
            let rest = at + n;
            ellipse(f, rest, 14, 18, Matter::Air);
            f.rect(rest.x as i32 - 9, rest.y as i32 + 10, 19, 3, Matter::Rock);
        }
        let Some(p) = material_site(w, s, reserve) else {
            continue;
        };
        let (x, y) = (p.x as i32, p.y as i32);
        let source = *s.path[2..=10]
            .iter()
            .filter(|q| q.y <= p.y + 0.01)
            .min_by(|a, b| (**a - p).length_sq().total_cmp(&(**b - p).length_sq()))
            .unwrap();
        let delta = p - source;
        let n = delta.length().ceil().max(1.) as usize;
        for i in 0..=n {
            ellipse(
                f,
                source + delta * (i as f32 / n as f32),
                9,
                11,
                Matter::Air,
            );
        }
        ellipse(f, p + V2::new(0., 8.), 25, 30, Matter::Air);
        match s.province {
            Province::Timber => {
                for dx in [-21, 20] {
                    f.rect(x + dx, y + 12, 3, 21, Matter::Wood);
                }
                f.rect(x - 21, y + 30, 44, 3, Matter::Wood);
                f.rect(x - 21, y + 11, 44, 3, Matter::Wood);
            }
            Province::Shale => basin(f, p, Matter::Sand),
            Province::Karst => basin(f, p, Matter::Water),
            Province::Mycelium => {
                f.rect(x - 23, y + 12, 47, 8, Matter::Soil);
                for dx in [-19, -7, 7, 19] {
                    f.rect(x + dx, y + 20, 3, 12, Matter::Wood);
                }
            }
            Province::Basalt => {
                for dx in [-18, 14] {
                    f.rect(x + dx, y + 19, 5, 15, Matter::Rock);
                    f.rect(x + dx, y + 12, 5, 7, Matter::Crystal);
                }
            }
            Province::Oil => {
                basin(f, p, Matter::Oil);
                f.rect(x - 21, y + 11, 44, 3, Matter::Wood);
            }
        }
    }
}
pub fn at(w: &World, p: V2) -> Option<&Reach> {
    w.reaches.iter().find(|s| {
        s.path[3..=9]
            .iter()
            .any(|q| (*q - p).length_sq() < 28_f32.powi(2))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_reaches_stay_on_real_edges_and_avoid_required_sites() {
        for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
            let w = World::plan(seed);
            assert!(!w.reaches.is_empty());
            let mut used = std::collections::BTreeSet::new();
            for s in &w.reaches {
                assert!(w.edges.iter().any(|e| e.a == s.a && e.b == s.b));
                for i in [s.a, s.b] {
                    assert!(used.insert(i));
                    assert!(!w.rooms[i].refuge);
                    assert!(!w.landmarks.iter().any(|l| l.room == i));
                }
                assert_eq!(s.path.len(), 13);
                assert_eq!(s.path[0], w.rooms[s.a].center);
                assert!((s.path[12] - w.rooms[s.b].center).length() < 0.01);
                assert!(
                    distance(
                        &nature::spine(
                            &w,
                            w.edges.iter().find(|e| e.a == s.a && e.b == s.b).unwrap()
                        ),
                        s.center()
                    ) > 45.
                );
            }
        }
    }
    #[test]
    fn profile_is_six_distinct_geometries_not_colours() {
        let mut set = std::collections::BTreeSet::new();
        for (x, y) in [
            (200, 400),
            (900, 400),
            (200, 900),
            (900, 900),
            (200, 1400),
            (900, 1400),
        ] {
            set.insert(
                (0..40)
                    .map(|d| profile(0, V2::new((x + d) as f32, y as f32), false))
                    .collect::<Vec<_>>(),
            );
        }
        assert_eq!(set.len(), 6);
    }
    #[test]
    fn optional_cache_routes_end_at_existing_relocated_cache_without_extra_stock() {
        for seed in [0, 1, 41, 778] {
            let w = World::plan(seed);
            for s in &w.reaches {
                if let Some(i) = s.cache {
                    let p = cache_path(&w, i);
                    assert_eq!(*p.last().unwrap(), w.caches[i].pos);
                    assert_eq!(p[0], w.rooms[w.caches[i].room].center);
                    assert_eq!(w.caches[i].pos, s.center());
                }
            }
        }
    }
    #[test]
    fn every_optional_swept_body_and_cache_survives_final_raster() {
        for seed in [0, 41, 778] {
            let w = World::plan(seed);
            let f = w.rasterize();
            for s in &w.reaches {
                for pair in s.path.windows(2) {
                    let d = pair[1] - pair[0];
                    let n = d.length().ceil().max(1.) as usize;
                    for k in 0..=n {
                        let p = pair[0] + d * (k as f32 / n as f32);
                        for dy in -8..=8 {
                            for dx in -3..=3 {
                                assert!(
                                    !f.get(p.x.floor() as i32 + dx, p.y.floor() as i32 + dy)
                                        .solid(),
                                    "seed{seed} {:?} {p:?}",
                                    s.province
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn no_hidden_emitter_new_seal_or_goal_is_added() {
        let w = World::plan(41);
        assert_eq!(w.seals.len(), 3);
        assert_eq!(w.benches.len(), 4);
        assert!(
            w.reaches
                .iter()
                .all(|s| s.cache.is_none_or(|i| i < w.caches.len()))
        );
    }
    #[test]
    fn bypass_plan_is_repeatable_and_seed_varies() {
        let sig = |w: &World| {
            w.reaches
                .iter()
                .map(|s| (s.a, s.b, s.center().x as i32, s.center().y as i32))
                .collect::<Vec<_>>()
        };
        assert_eq!(sig(&World::plan(41)), sig(&World::plan(41)));
        assert_ne!(sig(&World::plan(41)), sig(&World::plan(42)));
    }
}
