//! One bounded first-surface shadowcaster for player sight and local light.
//! Pure read-only raster geometry. Never used to change AI/physics sight.
use super::*;
pub(crate) const LIMIT: i32 = 256;
struct Scan<'a> {
    field: &'a cave::Field,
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
        self.index(x, y).is_none() || self.field.get(x, y).solid()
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
                        && self.field.get(x - sx, y).solid()
                        && self.field.get(x, y - sy).solid();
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
    f: &cave::Field,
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
    if f.get(at.0, at.1).solid() {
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
