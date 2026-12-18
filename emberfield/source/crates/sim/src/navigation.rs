//! Shared radius-aware pursuit grids. Original EMBERFIELD implementation,
//! not a claim about Vampire Survivors internals. Static props block both nodes
//! and edges; no per-actor A*. Flying actors and committed dashes bypass it.
use crate::{
    V2, stage,
    world::{Biome, Prop},
};
pub const CELL: f32 = 64.0;
pub const WIDTH: usize = 97;
pub const HEIGHT: usize = 73;
pub const CELLS: usize = WIDTH * HEIGHT;
const INF: u16 = u16::MAX;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub rebuilds: u64,
    pub reroutes: u64,
    pub visibility_queries: u64,
    pub allocated_cells: usize,
    pub mask_builds: u64,
    pub mask_reuses: u64,
    pub prop_chunks: usize,
    pub fallback_cells: usize,
}
#[derive(Default)]
struct Layer {
    blocked: Vec<bool>,
    edges: Vec<u8>,
    distance: Vec<u16>,
    visible: Vec<u8>,
    queue: Vec<usize>,
    scratch_blocked: Vec<bool>,
    scratch_edges: Vec<u8>,
}
#[derive(Default)]
pub struct Field {
    key: Option<(u64, Biome, i32, i32)>,
    layers: [Layer; 2],
    props: std::collections::HashMap<(i32, i32), Vec<Prop>>,
    stats: Stats,
    fallback: Option<Box<crate::navigation_fallback::Field>>,
    fallback_used: bool,
}
impl Field {
    pub fn used_fallback(&self) -> bool {
        self.fallback_used
    }
    pub fn stats(&self) -> Stats {
        let mut stats = self.stats;
        stats.fallback_cells = if self.fallback.is_some() {
            crate::navigation_fallback::CELLS
        } else {
            0
        };
        stats
    }
    fn point(key: (u64, Biome, i32, i32), at: usize) -> V2 {
        V2::new(
            (key.2 + (at % WIDTH) as i32 - (WIDTH / 2) as i32) as f32 * CELL + CELL * 0.5,
            (key.3 + (at / WIDTH) as i32 - (HEIGHT / 2) as i32) as f32 * CELL + CELL * 0.5,
        )
    }
    pub fn prepare(&mut self, seed: u64, b: Biome, target: V2) {
        if !target.finite() {
            self.key = None;
            return;
        }
        let key = (
            seed,
            b,
            (target.x / CELL).floor() as i32,
            (target.y / CELL).floor() as i32,
        );
        if self.key == Some(key) {
            return;
        }
        let previous = self.key;
        if self.key.map(|k| (k.0, k.1)) != Some((seed, b)) {
            self.props.clear();
        }
        self.key = Some(key);
        self.stats.rebuilds += 1;
        let low = Self::point(key, 0) - V2::new(128.0, 128.0);
        let high = Self::point(key, CELLS - 1) + V2::new(128.0, 128.0);
        self.props.retain(|&(x, y), _| {
            x >= (low.x / 256.0).floor() as i32
                && x <= (high.x / 256.0).floor() as i32
                && y >= (low.y / 256.0).floor() as i32
                && y <= (high.y / 256.0).floor() as i32
        });
        for y in (low.y / 256.0).floor() as i32..=(high.y / 256.0).floor() as i32 {
            for x in (low.x / 256.0).floor() as i32..=(high.x / 256.0).floor() as i32 {
                self.props
                    .entry((x, y))
                    .or_insert_with(|| crate::world::chunk_props(seed, b, x, y).collect());
            }
        }
        for (layer, r) in self.layers.iter_mut().zip([16.0, 30.0]) {
            layer.blocked.resize(CELLS, false);
            layer.edges.resize(CELLS, 15);
            layer.distance.resize(CELLS, INF);
            layer.distance.fill(INF);
            layer.visible.resize(CELLS, 0);
            layer.visible.fill(0);
            layer.queue.clear();
            layer.scratch_blocked.resize(CELLS, false);
            layer.scratch_edges.resize(CELLS, 15);
            for at in 0..CELLS {
                let old = previous.filter(|k| k.0 == seed && k.1 == b).and_then(|k| {
                    let x = (at % WIDTH) as i32 + key.2 - k.2;
                    let y = (at / WIDTH) as i32 + key.3 - k.3;
                    if x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
                        Some(y as usize * WIDTH + x as usize)
                    } else {
                        None
                    }
                });
                let (blocked, edges) = if let Some(old) = old {
                    self.stats.mask_reuses += 1;
                    (layer.blocked[old], layer.edges[old])
                } else {
                    self.stats.mask_builds += 1;
                    Self::mask(&self.props, key, at, r)
                };
                layer.scratch_blocked[at] = blocked;
                layer.scratch_edges[at] = edges;
            }
            std::mem::swap(&mut layer.blocked, &mut layer.scratch_blocked);
            std::mem::swap(&mut layer.edges, &mut layer.scratch_edges);
            let center = HEIGHT / 2 * WIDTH + WIDTH / 2;
            // A large body may not fit at the hero's cell centre. Seed nearby reachable
            // centres only within the actual contact neighbourhood, never across a wall.
            for at in 0..CELLS {
                if !layer.blocked[at]
                    && (at == center
                        || (Self::point(key, at) - target).length_sq() < 60.0_f32.powi(2))
                {
                    layer.distance[at] = 0;
                    layer.queue.push(at);
                }
            }
            let mut head = 0;
            while head < layer.queue.len() {
                let at = layer.queue[head];
                head += 1;
                let cost = layer.distance[at] + 1;
                for (d, next) in neighbours(at).into_iter().enumerate() {
                    if let Some(next) = next
                        && layer.edges[at] & (1 << d) != 0
                        && !layer.blocked[next]
                        && layer.distance[next] == INF
                    {
                        layer.distance[next] = cost;
                        layer.queue.push(next);
                    }
                }
            }
        }
        self.stats.allocated_cells = self.layers.iter().map(|l| l.distance.len()).sum();
        self.stats.prop_chunks = self.props.len();
    }
    fn mask(
        props: &std::collections::HashMap<(i32, i32), Vec<Prop>>,
        key: (u64, Biome, i32, i32),
        at: usize,
        r: f32,
    ) -> (bool, u8) {
        let p = Self::point(key, at);
        let mut blocked = stage::blocked(key.0, key.1, p, r);
        let mut edges = 15;
        let cx = (p.x / 256.0).floor() as i32;
        let cy = (p.y / 256.0).floor() as i32;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                if let Some(props) = props.get(&(x, y)) {
                    for prop in props {
                        let radius = r + prop.radius + 0.5;
                        let delta = (p - prop.pos).length_sq();
                        if delta > (radius + CELL).powi(2) {
                            continue;
                        }
                        blocked |= delta < radius * radius;
                        for (d, v) in [
                            V2::new(-CELL, 0.0),
                            V2::new(CELL, 0.0),
                            V2::new(0.0, -CELL),
                            V2::new(0.0, CELL),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            if crate::math::segment_distance_sq(prop.pos, p, p + v)
                                < radius * radius
                            {
                                edges &= !(1 << d);
                            }
                        }
                    }
                }
            }
        }
        (blocked, edges)
    }
    fn index(&self, p: V2) -> Option<usize> {
        if !p.finite() {
            return None;
        }
        let k = self.key?;
        let x = (p.x / CELL).floor() as i32 - k.2 + (WIDTH / 2) as i32;
        let y = (p.y / CELL).floor() as i32 - k.3 + (HEIGHT / 2) as i32;
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            None
        } else {
            Some(y as usize * WIDTH + x as usize)
        }
    }
    pub fn distance(&self, p: V2) -> Option<u16> {
        let d = self.layers[0].distance[self.index(p)?];
        (d != INF).then_some(d)
    }
    fn clear_segment(&self, from: V2, to: V2, r: f32) -> bool {
        let k = self.key.unwrap();
        let delta = to - from;
        let steps = (delta.length() / 16.0).ceil().max(1.0) as usize;
        if !(1..=steps)
            .all(|n| !stage::blocked(k.0, k.1, from + delta * (n as f32 / steps as f32), r))
        {
            return false;
        }
        let cx = (from.x / 256.0).floor() as i32;
        let cy = (from.y / 256.0).floor() as i32;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                if let Some(props) = self.props.get(&(x, y)) {
                    for p in props {
                        let rr = r + p.radius + 0.25;
                        if crate::math::segment_distance_sq(p.pos, from, to) < rr * rr
                            && ((from - p.pos).length_sq() >= rr * rr
                                || (to - p.pos).length_sq() <= (from - p.pos).length_sq())
                        {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
    pub fn steer(&mut self, pos: V2, velocity: V2, r: f32) -> Option<V2> {
        self.fallback_used = false;
        if velocity.length_sq() < 0.0001 || !r.is_finite() || r > 30.0 {
            return None;
        }
        let at = self.index(pos)?;
        let n = usize::from(r > 16.0);
        let layer = &self.layers[n];
        let cost = layer.distance[at];
        let k = self.key?;
        if cost == 0 {
            return None;
        }
        if cost == INF {
            // Recover from a body entering a cell whose centre is obstructed. Search only
            // immediate neighbours, never teleport or ignore collision.
            let mut goal = None;
            let mut score = f32::INFINITY;
            for next in neighbours(at).into_iter().flatten() {
                if layer.distance[next] != INF {
                    let p = Self::point(k, next);
                    let d = (p - pos).length() + layer.distance[next] as f32 * CELL;
                    if d < score && self.clear_segment(pos, p, r) {
                        score = d;
                        goal = Some(p);
                    }
                }
            }
            if goal.is_none() {
                let fallback = self
                    .fallback
                    .get_or_insert_with(|| Box::new(crate::navigation_fallback::Field::default()));
                // The target centre is stable inside this fine cell; coarse fallback
                // still caches its own128-unit target cell.
                fallback.prepare(k.0, k.1, Self::point(k, HEIGHT / 2 * WIDTH + WIDTH / 2));
                if let Some(v) = fallback.steer(pos, velocity, r) {
                    self.fallback_used = true;
                    return Some(v);
                }
            }
            return goal.map(|g| (g - pos).normalized() * velocity.length());
        }
        if layer.visible[at] == 0 {
            let clear = self.clear_line(n, at);
            self.layers[n].visible[at] = if clear { 1 } else { 2 };
            self.stats.visibility_queries += 1;
        }
        if self.layers[n].visible[at] == 1 {
            return None;
        }
        let layer = &self.layers[n];
        let mut goal = None;
        let mut score = f32::INFINITY;
        for (d, next) in neighbours(at).into_iter().enumerate() {
            if let Some(next) = next {
                if layer.edges[at] & (1 << d) == 0 || layer.distance[next] >= cost {
                    continue;
                }
                let p = Self::point(k, next);
                let value = (p - pos).length_sq();
                if value < score {
                    score = value;
                    goal = Some(p);
                }
            }
        }
        let mut goal = goal?;
        if !self.clear_segment(pos, goal, r) {
            goal = Self::point(k, at);
        }
        let delta = goal - pos;
        if delta.length_sq() < 0.0001 {
            return None;
        }
        self.stats.reroutes += 1;
        Some(delta.normalized() * velocity.length())
    }
    fn clear_line(&self, n: usize, at: usize) -> bool {
        let l = &self.layers[n];
        let near = |at: usize| {
            l.blocked[at]
                || l.edges[at] != 15
                || neighbours(at)
                    .into_iter()
                    .flatten()
                    .any(|i| l.blocked[i] || l.edges[i] != 15)
        };
        let mut x = at % WIDTH;
        let mut y = at / WIDTH;
        let tx = WIDTH / 2;
        let ty = HEIGHT / 2;
        let nx = x.abs_diff(tx);
        let ny = y.abs_diff(ty);
        let sx = if tx > x { 1 } else { -1 };
        let sy = if ty > y { 1 } else { -1 };
        let (mut ix, mut iy) = (0, 0);
        if near(at) {
            return false;
        }
        while ix < nx || iy < ny {
            let a = (1 + 2 * ix) * ny;
            let b = (1 + 2 * iy) * nx;
            if a == b {
                let xx = (x as i32 + sx) as usize;
                let yy = (y as i32 + sy) as usize;
                if near(y * WIDTH + xx) || near(yy * WIDTH + x) {
                    return false;
                }
                x = xx;
                y = yy;
                ix += 1;
                iy += 1;
            } else if a < b {
                x = (x as i32 + sx) as usize;
                ix += 1;
            } else {
                y = (y as i32 + sy) as usize;
                iy += 1;
            }
            if near(y * WIDTH + x) {
                return false;
            }
        }
        true
    }
}
fn neighbours(at: usize) -> [Option<usize>; 4] {
    let x = at % WIDTH;
    let y = at / WIDTH;
    [
        if x > 0 { Some(at - 1) } else { None },
        if x + 1 < WIDTH { Some(at + 1) } else { None },
        if y > 0 { Some(at - WIDTH) } else { None },
        if y + 1 < HEIGHT {
            Some(at + WIDTH)
        } else {
            None
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn larger_body_masks_include_small_body_blockers() {
        let mut f = Field::default();
        f.prepare(42, Biome::Forest, V2::ZERO);
        for at in 0..CELLS {
            if f.layers[0].blocked[at] {
                assert!(f.layers[1].blocked[at]);
            }
            assert_eq!(
                f.layers[1].edges[at] & f.layers[0].edges[at],
                f.layers[1].edges[at]
            );
        }
    }
    #[test]
    fn reachable_edges_respect_prop_segments_and_radius() {
        for b in [Biome::Forest, Biome::Desert, Biome::Crypt, Biome::Storm] {
            let mut f = Field::default();
            f.prepare(42, b, V2::ZERO);
            let k = f.key.unwrap();
            for (n, r) in [16.0, 30.0].into_iter().enumerate() {
                for at in (0..CELLS).step_by(7) {
                    if f.layers[n].blocked[at] {
                        continue;
                    }
                    for (d, next) in neighbours(at).into_iter().enumerate() {
                        if let Some(next) = next
                            && !f.layers[n].blocked[next]
                            && f.layers[n].edges[at] & (1 << d) != 0
                        {
                            assert!(
                                f.clear_segment(Field::point(k, at), Field::point(k, next), r),
                                "{b:?} layer{n} {at}->{next}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn hash_map_randomisation_does_not_change_routes() {
        let mut a = Field::default();
        let mut b = Field::default();
        a.prepare(999, Biome::Forest, V2::ZERO);
        b.prepare(999, Biome::Forest, V2::ZERO);
        for n in 0..500 {
            let p = V2::new(n as f32 * 7.3 - 1800.0, (n as f32 * 0.3).sin() * 1200.0);
            let v = (V2::ZERO - p).normalized() * 100.0;
            assert_eq!(a.steer(p, v, 30.0), b.steer(p, v, 30.0));
        }
    }
    #[test]
    fn prop_cache_stays_bounded_and_invalidates_for_seed_and_biome() {
        let mut f = Field::default();
        for n in 0..40 {
            f.prepare(
                42,
                Biome::Forest,
                V2::new(n as f32 * 300.0, -n as f32 * 700.0),
            );
            assert!(f.props.len() <= 600);
        }
        f.prepare(999, Biome::Crypt, V2::ZERO);
        let mut fresh = Field::default();
        fresh.prepare(999, Biome::Crypt, V2::ZERO);
        assert_eq!(f.layers[0].blocked, fresh.layers[0].blocked);
        assert_eq!(f.layers[1].distance, fresh.layers[1].distance);
    }
}

#[cfg(test)]
mod sliding_tests {
    use super::*;
    #[test]
    fn sliding_masks_and_routes_match_full_rebuilds() {
        for biome in [Biome::Forest, Biome::Crypt, Biome::Storm] {
            let mut reused = Field::default();
            for (x, y) in [(0, 0), (1, 0), (1, -1), (-1, -1), (-2, 0), (80, -80)] {
                let target = V2::new(x as f32 * CELL + CELL * 0.5, y as f32 * CELL + CELL * 0.5);
                reused.prepare(42, biome, target);
                let mut fresh = Field::default();
                fresh.prepare(42, biome, target);
                for n in 0..2 {
                    assert_eq!(reused.layers[n].blocked, fresh.layers[n].blocked);
                    assert_eq!(reused.layers[n].edges, fresh.layers[n].edges);
                    assert_eq!(reused.layers[n].distance, fresh.layers[n].distance);
                }
            }
        }
    }
    #[test]
    fn one_cell_scroll_builds_only_incoming_column() {
        let mut f = Field::default();
        f.prepare(42, Biome::Forest, V2::new(32.0, 32.0));
        let before = f.stats();
        f.prepare(42, Biome::Forest, V2::new(96.0, 32.0));
        let after = f.stats();
        assert_eq!(after.mask_builds - before.mask_builds, HEIGHT as u64 * 2);
        assert_eq!(
            after.mask_reuses - before.mask_reuses,
            (CELLS - HEIGHT) as u64 * 2
        );
    }
}
