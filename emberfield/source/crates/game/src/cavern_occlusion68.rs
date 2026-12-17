//! Exact67 first-surface rules on a compact render-only solidity snapshot.
//! Pure read-only raster geometry. Never used to change AI/physics sight.
use super::*;
pub(super) const LIMIT: i32 = 256;

const PAD: i32 = 32;
const GW: usize = WIDTH + PAD as usize * 2;
const GH: usize = HEIGHT + PAD as usize * 2;
/// Exact byte comparison, NOT a probabilistic hash or simulation-tick heuristic.
/// Refresh even at the same tick: excavation may happen between painted frames.
/// Halo covers every <=30px source mask plus its corner/feather neighbours.
pub(super) struct Geometry {
    cells: Vec<u8>,
    origin: Option<(i32, i32)>,
    pub(super) stamp: u64,
}
impl Default for Geometry {
    fn default() -> Self {
        Self {
            cells: vec![1; GW * GH],
            origin: None,
            stamp: 0,
        }
    }
}
impl Geometry {
    pub(super) fn owned_bytes(&self) -> usize {
        self.cells.len()
    }
    pub(super) fn refresh(&mut self, field: &cave::Field, view_origin: (i32, i32)) -> bool {
        let origin = (view_origin.0 - PAD, view_origin.1 - PAD);
        let mut changed = self.origin != Some(origin);
        for y in 0..GH {
            let wy = origin.1 + y as i32;
            let row = &mut self.cells[y * GW..(y + 1) * GW];
            if wy >= 0
                && wy < cave::H as i32
                && origin.0 >= 0
                && origin.0 + GW as i32 <= cave::W as i32
            {
                let from = wy as usize * cave::W + origin.0 as usize;
                for (dst, src) in row.iter_mut().zip(&field.cells[from..from + GW]) {
                    let value = u8::from(src.mat.solid());
                    changed |= *dst != value;
                    *dst = value;
                }
            } else {
                for (x, dst) in row.iter_mut().enumerate() {
                    let value = u8::from(field.get(origin.0 + x as i32, wy).solid());
                    changed |= *dst != value;
                    *dst = value;
                }
            }
        }
        self.origin = Some(origin);
        if changed {
            self.stamp = self.stamp.checked_add(1).expect("geometry stamp exhausted");
        }
        changed
    }
    /// Capture an exact local dependency rectangle and report whether it changed.
    /// Used only after the world snapshot changed; no hash collisions or tick assumptions.
    pub(super) fn capture(&self, origin: (i32, i32), out: &mut [u8], side: usize) -> bool {
        assert_eq!(out.len(), side * side);
        let mut changed = false;
        let local = self.origin.map(|o| (origin.0 - o.0, origin.1 - o.1));
        if let Some((x, y)) = local
            && x >= 0
            && y >= 0
            && x + side as i32 <= GW as i32
            && y + side as i32 <= GH as i32
        {
            for row in 0..side {
                let from = (y as usize + row) * GW + x as usize;
                let src = &self.cells[from..from + side];
                let dst = &mut out[row * side..(row + 1) * side];
                changed |= dst != src;
                dst.copy_from_slice(src);
            }
        } else {
            for (i, dst) in out.iter_mut().enumerate() {
                let value = u8::from(
                    self.solid(origin.0 + (i % side) as i32, origin.1 + (i / side) as i32),
                );
                changed |= *dst != value;
                *dst = value;
            }
        }
        changed
    }
    /// Exact snapshot row including one left/right neighbour of the viewport.
    /// y=-1..HEIGHT is covered by the existing32px halo. No field rescan/allocation.
    pub(super) fn view_row(&self, y: i32) -> &[u8] {
        debug_assert!(y >= -1 && y <= HEIGHT as i32);
        let from = (y + PAD) as usize * GW + PAD as usize - 1;
        &self.cells[from..from + WIDTH + 2]
    }
    fn solid(&self, x: i32, y: i32) -> bool {
        let Some(origin) = self.origin else {
            return true;
        };
        let (x, y) = (x - origin.0, y - origin.1);
        x < 0
            || y < 0
            || x >= GW as i32
            || y >= GH as i32
            || self.cells[y as usize * GW + x as usize] != 0
    }
}

/// Bounded exact rational slopes. Cross-products <=513*513 at radius256.
/// Same sectors as68, no per-visited-pixel floating-point division.
#[derive(Clone, Copy)]
struct Slope {
    n: i32,
    d: i32,
}
impl Slope {
    fn less(self, other: Self) -> bool {
        self.n * other.d < other.n * self.d
    }
}
struct Scan<'a> {
    field: &'a Geometry,
    origin: (i32, i32),
    size: (usize, usize),
    eye: (i32, i32),
    radius: i32,
    out: &'a mut [u8],
    visits: usize,
}
impl Scan<'_> {
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.origin.0, y - self.origin.1);
        (x >= 0 && y >= 0 && x < self.size.0 as i32 && y < self.size.1 as i32)
            .then_some(y.max(0) as usize * self.size.0 + x.max(0) as usize)
    }
    fn cast(&mut self, row: i32, mut start: Slope, end: Slope, t: [i32; 4]) {
        if !end.less(start) || row > self.radius {
            return;
        }
        let mut next_start = start;
        let mut blocked = false;
        for distance in row..=self.radius {
            let dy = -distance;
            for dx in -distance..=0 {
                let left = Slope {
                    n: 1 - 2 * dx,
                    d: 2 * distance - 1,
                };
                let right = Slope {
                    n: -2 * dx - 1,
                    d: 2 * distance + 1,
                };
                if start.less(right) {
                    continue;
                }
                if left.less(end) {
                    break;
                }
                let x = self.eye.0 + dx * t[0] + dy * t[1];
                let y = self.eye.1 + dx * t[2] + dy * t[3];
                self.visits += 1;
                let index = self.index(x, y);
                let opaque = index.is_none() || self.field.solid(x, y);
                if dx * dx + dy * dy <= self.radius * self.radius {
                    let sx = (x - self.eye.0).signum();
                    let sy = (y - self.eye.1).signum();
                    let corner = sx != 0
                        && sy != 0
                        && self.field.solid(x - sx, y)
                        && self.field.solid(x, y - sy);
                    if !corner && let Some(i) = index {
                        self.out[i] = if opaque { 2 } else { 1 };
                    }
                }
                if blocked {
                    if opaque {
                        next_start = right;
                    } else {
                        blocked = false;
                        start = next_start;
                    }
                } else if opaque && distance < self.radius {
                    blocked = true;
                    self.cast(distance + 1, start, left, t);
                    next_start = right;
                }
            }
            if blocked {
                break;
            }
        }
    }
}
/// 0=hidden,1=open visible cell,2=first solid face. No allocations; output size
/// must match the explicit rectangle. Closed zero-width angular sectors do not
/// transmit sight through a diagonal touching corner.
pub(super) fn build(
    f: &Geometry,
    eye: V2,
    origin: (i32, i32),
    size: (usize, usize),
    radius: i32,
    out: &mut [u8],
) -> usize {
    assert_eq!(out.len(), size.0 * size.1);
    out.fill(0);
    if !eye.finite()
        || eye.x < 3.
        || eye.y < 3.
        || eye.x >= (cave::W - 3) as f32
        || eye.y >= (cave::H - 3) as f32
    {
        return 0;
    }
    let at = (eye.x.floor() as i32, eye.y.floor() as i32);
    if f.solid(at.0, at.1) {
        return 0;
    }
    let mut s = Scan {
        field: f,
        origin,
        size,
        eye: at,
        radius: radius.clamp(0, LIMIT),
        out,
        visits: 0,
    };
    let Some(i) = s.index(at.0, at.1) else {
        return 0;
    };
    s.out[i] = 1;
    for t in [
        [1, 0, 0, 1],
        [0, 1, 1, 0],
        [0, -1, 1, 0],
        [-1, 0, 0, 1],
        [-1, 0, 0, -1],
        [0, -1, -1, 0],
        [0, 1, -1, 0],
        [1, 0, 0, -1],
    ] {
        s.cast(1, Slope { n: 1, d: 1 }, Slope { n: 0, d: 1 }, t);
    }
    s.visits
}
