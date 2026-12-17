//! Exact67 first-surface rules on a compact render-only solidity snapshot.
//! Pure read-only raster geometry. Never used to change AI/physics sight.
use super::*;
pub(crate) const LIMIT: i32 = 256;

const PAD: i32 = 32;
const GW: usize = WIDTH + PAD as usize * 2;
const GH: usize = HEIGHT + PAD as usize * 2;
/// Exact byte comparison, NOT a probabilistic hash or simulation-tick heuristic.
/// Refresh even at the same tick: excavation may happen between painted frames.
/// Halo covers every <=30px source mask plus its corner/feather neighbours.
pub(crate) struct Geometry {
    cells: Vec<u8>,
    origin: Option<(i32, i32)>,
    pub(crate) stamp: u64,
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
    pub(crate) fn owned_bytes(&self) -> usize {
        self.cells.len()
    }
    pub(crate) fn refresh(&mut self, field: &cave::Field, view_origin: (i32, i32)) -> bool {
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
    pub(crate) fn capture(&self, origin: (i32, i32), out: &mut [u8], side: usize) -> bool {
        assert_eq!(out.len(), side * side);
        let mut changed = false;
        for (i, dst) in out.iter_mut().enumerate() {
            let value =
                u8::from(self.solid(origin.0 + (i % side) as i32, origin.1 + (i / side) as i32));
            changed |= *dst != value;
            *dst = value;
        }
        changed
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
    fn opaque(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_none() || self.field.solid(x, y)
    }
    fn cast(&mut self, row: i32, mut start: f64, end: f64, t: [i32; 4]) {
        if start <= end || row > self.radius {
            return;
        }
        let mut next_start = start;
        let mut blocked = false;
        for distance in row..=self.radius {
            let dy = -distance;
            for dx in -distance..=0 {
                let left = (dx as f64 - 0.5) / (dy as f64 + 0.5);
                let right = (dx as f64 + 0.5) / (dy as f64 - 0.5);
                if start < right {
                    continue;
                }
                if end > left {
                    break;
                }
                let x = self.eye.0 + dx * t[0] + dy * t[1];
                let y = self.eye.1 + dx * t[2] + dy * t[3];
                self.visits += 1;
                let opaque = self.opaque(x, y);
                if dx * dx + dy * dy <= self.radius * self.radius {
                    let sx = (x - self.eye.0).signum();
                    let sy = (y - self.eye.1).signum();
                    let corner = sx != 0
                        && sy != 0
                        && self.field.solid(x - sx, y)
                        && self.field.solid(x, y - sy);
                    if !corner && let Some(i) = self.index(x, y) {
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
pub(crate) fn build(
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
        s.cast(1, 1., 0., t);
    }
    s.visits
}
