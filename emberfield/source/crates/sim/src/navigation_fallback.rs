//! Frozen0.12 wall-only fallback, used only when the radius-aware graph has no node route.
//! Shared, bounded pursuit field for grounded enemies. One reverse BFS per
//! hero macro-cell/seed/biome, not one A* per enemy/frame. Fine prop avoidance
//! and actor-radius collision remain in Geometry. Flying/committed attacks bypass it.
use crate::{
    V2,
    stage::{self, CELL, Region},
    world::Biome,
};
pub const WIDTH: usize = 49;
pub const HEIGHT: usize = 37;
pub const CELLS: usize = WIDTH * HEIGHT;
const UNREACHED: u16 = u16::MAX;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub rebuilds: u64,
    pub reroutes: u64,
    pub visibility_queries: u64,
    pub allocated_cells: usize,
}
#[derive(Default)]
pub(crate) struct Field {
    key: Option<(u64, Biome, i32, i32)>,
    blocked: Vec<bool>,
    distances: Vec<u16>,
    visibility: Vec<u8>,
    queue: Vec<usize>,
    stats: Stats,
}
impl Field {
    pub fn prepare(&mut self, seed: u64, biome: Biome, target: V2) {
        if !target.finite() {
            self.key = None;
            return;
        }
        let x = (target.x / CELL).floor() as i32;
        let y = (target.y / CELL).floor() as i32;
        let key = (seed, biome, x, y);
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        self.stats.rebuilds += 1;
        self.blocked.resize(CELLS, false);
        self.distances.resize(CELLS, UNREACHED);
        self.visibility.resize(CELLS, 0);
        self.distances.fill(UNREACHED);
        self.visibility.fill(0);
        self.queue.clear();
        for row in 0..HEIGHT {
            for col in 0..WIDTH {
                self.blocked[row * WIDTH + col] = stage::region(
                    seed,
                    biome,
                    x + col as i32 - (WIDTH / 2) as i32,
                    y + row as i32 - (HEIGHT / 2) as i32,
                ) == Region::Wall;
            }
        }
        let center = HEIGHT / 2 * WIDTH + WIDTH / 2;
        if !self.blocked[center] {
            self.distances[center] = 0;
            self.queue.push(center);
            let mut head = 0;
            while head < self.queue.len() {
                let at = self.queue[head];
                head += 1;
                let cost = self.distances[at] + 1;
                for next in neighbours(at).into_iter().flatten() {
                    if !self.blocked[next] && self.distances[next] == UNREACHED {
                        self.distances[next] = cost;
                        self.queue.push(next);
                    }
                }
            }
        }
        self.stats.allocated_cells = self.distances.len();
    }
    fn index(&self, p: V2) -> Option<usize> {
        if !p.finite() {
            return None;
        }
        let (_, _, x, y) = self.key?;
        let col = (p.x / CELL).floor() as i32 - x + (WIDTH / 2) as i32;
        let row = (p.y / CELL).floor() as i32 - y + (HEIGHT / 2) as i32;
        if col < 0 || row < 0 || col >= WIDTH as i32 || row >= HEIGHT as i32 {
            return None;
        }
        Some(row as usize * WIDTH + col as usize)
    }
    /// None retains the native movement pattern when line of sight is clear,
    /// outside the field, or unreachable. Never normalise a zero vector.
    pub fn steer(&mut self, pos: V2, velocity: V2, radius: f32) -> Option<V2> {
        let at = self.index(pos)?;
        let cost = self.distances[at];
        if cost == 0 || cost == UNREACHED || velocity.length_sq() < 0.0001 {
            return None;
        }
        if self.visibility[at] == 0 {
            self.visibility[at] = if self.clear_line(at) { 1 } else { 2 };
            self.stats.visibility_queries += 1;
        }
        if self.visibility[at] == 1 {
            return None;
        }
        let (_, _, cx, cy) = self.key?;
        let mut waypoint = None;
        let mut nearest = f32::INFINITY;
        for next in neighbours(at).into_iter().flatten() {
            if self.distances[next] >= cost {
                continue;
            }
            let p = V2::new(
                (cx + (next % WIDTH) as i32 - (WIDTH / 2) as i32) as f32 * CELL + CELL * 0.5,
                (cy + (next / WIDTH) as i32 - (HEIGHT / 2) as i32) as f32 * CELL + CELL * 0.5,
            );
            let d = (p - pos).length_sq();
            if d < nearest {
                nearest = d;
                waypoint = Some(p);
            }
        }
        let mut goal = waypoint?;
        // First align inside this cell if the diagonal towards the next centre
        // would clip a wall corner with this actor's footprint.
        if !self.segment_clear(pos, goal, radius) {
            goal = V2::new(
                (cx + (at % WIDTH) as i32 - (WIDTH / 2) as i32) as f32 * CELL + CELL * 0.5,
                (cy + (at / WIDTH) as i32 - (HEIGHT / 2) as i32) as f32 * CELL + CELL * 0.5,
            );
        }
        let delta = goal - pos;
        if delta.length_sq() < 0.0001 {
            return None;
        }
        self.stats.reroutes += 1;
        Some(delta.normalized() * velocity.length())
    }
    fn segment_clear(&self, from: V2, to: V2, r: f32) -> bool {
        let delta = to - from;
        let steps = (delta.length() / 16.0).ceil() as usize;
        for n in 1..=steps.max(1) {
            let p = from + delta * (n as f32 / steps.max(1) as f32);
            for dy in [-r, 0.0, r] {
                for dx in [-r, 0.0, r] {
                    if let Some(i) = self.index(p + V2::new(dx, dy))
                        && self.blocked[i]
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
    fn near_wall(&self, at: usize) -> bool {
        self.blocked[at]
            || neighbours(at)
                .into_iter()
                .flatten()
                .any(|i| self.blocked[i])
    }
    // Conservative supercover: diagonal corner cutting is not declared visible.
    fn clear_line(&self, at: usize) -> bool {
        let mut x = at % WIDTH;
        let mut y = at / WIDTH;
        let tx = WIDTH / 2;
        let ty = HEIGHT / 2;
        let nx = x.abs_diff(tx);
        let ny = y.abs_diff(ty);
        let sx = if tx > x { 1 } else { -1 };
        let sy = if ty > y { 1 } else { -1 };
        let mut ix = 0;
        let mut iy = 0;
        if self.near_wall(at) {
            return false;
        }
        while ix < nx || iy < ny {
            let a = (1 + 2 * ix) * ny;
            let b = (1 + 2 * iy) * nx;
            if a == b {
                let xx = (x as i32 + sx) as usize;
                let yy = (y as i32 + sy) as usize;
                if self.blocked[y * WIDTH + xx] || self.blocked[yy * WIDTH + x] {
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
            if self.near_wall(y * WIDTH + x) {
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
