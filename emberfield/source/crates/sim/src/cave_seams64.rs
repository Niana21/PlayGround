//! Generation-only optional soft seams: same initial collision topology, new
//! player-made shortcuts. Ordinary Soil and ordinary projectile destruction.
//! No runtime seam scan, doors, loot roll, emitter or auto-opening state.
use super::{GRID_TOP, Province, World};
use crate::{
    V2,
    cave::{Field, H, Matter, W, hash},
};
use std::collections::VecDeque;
#[path = "cave_seam_access65.rs"]
pub mod access;
pub const HALF_HEIGHT: i32 = 11;
pub const MAX_PER_PROVINCE: usize = 1;
pub const MAX_TRIALS_PER_PROVINCE: usize = 24;
#[derive(Clone, Debug, PartialEq)]
pub struct Seam {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub province: Province,
    /// Shortest local swept-body path length before opening; not a fuel/AI proof.
    pub detour: u16,
}
impl Seam {
    pub fn left(&self) -> V2 {
        V2::new((self.x - 4) as f32, self.y as f32)
    }
    pub fn right(&self) -> V2 {
        V2::new((self.x + self.width + 4) as f32, self.y as f32)
    }
    pub fn center(&self) -> V2 {
        V2::new(self.x as f32 + self.width as f32 * 0.5, self.y as f32)
    }
    pub fn direct(&self) -> u16 {
        (self.width + 8) as u16
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.width).contains(&x)
            && (self.y - HALF_HEIGHT..=self.y + HALF_HEIGHT).contains(&y)
    }
}
/// One transient summed-area table; O(1) swept actor collision queries.
/// This memory is dropped before gameplay, never retained in Cave/Field.
struct SolidPrefix {
    data: Vec<u32>,
}
impl SolidPrefix {
    fn new(f: &Field) -> Self {
        let mut data = vec![0; (W + 1) * (H + 1)];
        for y in 0..H {
            let mut row = 0;
            for x in 0..W {
                row += u32::from(f.cells[y * W + x].mat.solid());
                data[(y + 1) * (W + 1) + x + 1] = data[y * (W + 1) + x + 1] + row;
            }
        }
        Self { data }
    }
    fn count(&self, x: i32, y: i32, w: i32, h: i32) -> u32 {
        if x < 0 || y < 0 || w < 0 || h < 0 || x + w > W as i32 || y + h > H as i32 {
            return u32::MAX;
        }
        let at = |x: i32, y: i32| self.data[y as usize * (W + 1) + x as usize];
        at(x + w, y + h) + at(x, y) - at(x, y + h) - at(x + w, y)
    }
    fn body(&self, x: i32, y: i32) -> bool {
        self.count(x - 3, y - 8, 7, 17) == 0
    }
}
fn protected(w: &World, s: &Seam) -> bool {
    let p = s.center();
    let extent = s.width as f32 * 0.5;
    if w.rooms
        .iter()
        .any(|r| r.refuge && (r.center - p).length() < 80. + extent)
        || (w.exit - p).length() < 70. + extent
        || w.landmarks
            .iter()
            .any(|l| (l.center - p).length() < 55. + extent)
    {
        return true;
    }
    let t = crate::cave::ancient::specimen(w);
    (p.x - t.root.x).abs() < 55. + extent && p.y > t.root.y - t.height - 30. && p.y < t.root.y + 40.
}
#[derive(Default)]
struct SearchScratch {
    distances: Vec<u16>,
    queue: VecDeque<usize>,
}
#[cfg(test)]
fn local_detour(prefix: &SolidPrefix, s: &Seam) -> Option<u16> {
    local_detour_reusing(prefix, s, &mut SearchScratch::default())
}
fn local_detour_reusing(
    prefix: &SolidPrefix,
    s: &Seam,
    scratch: &mut SearchScratch,
) -> Option<u16> {
    // Exact integer-cell configuration space, full 7x17 swept actor body.
    let x0 = s.x - 64;
    let y0 = s.y - 96;
    let nx = (s.width + 129) as usize;
    let ny = 193;
    let start = 96 * nx + 60;
    let end = 96 * nx + (s.width + 68) as usize;
    let distances = &mut scratch.distances;
    distances.resize(nx * ny, u16::MAX);
    distances.fill(u16::MAX);
    let q = &mut scratch.queue;
    q.clear();
    // Queue retains only the frontier, not nx*ny preallocated actor states.
    // Reuse capacity across trials but keep no storage in the generated Field.
    distances[start] = 0;
    q.push_back(start);
    while let Some(i) = q.pop_front() {
        if i == end {
            return Some(distances[i]);
        }
        let (x, y) = (i % nx, i / nx);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (xx, yy) = (x as i32 + dx, y as i32 + dy);
            if xx < 0 || xx >= nx as i32 || yy < 0 || yy >= ny as i32 {
                continue;
            }
            let j = yy as usize * nx + xx as usize;
            if distances[j] != u16::MAX {
                continue;
            }
            if prefix.body(x0 + xx, y0 + yy) {
                distances[j] = distances[i] + 1;
                q.push_back(j);
            }
        }
    }
    None
}
fn candidate(
    w: &World,
    f: &Field,
    prefix: &SolidPrefix,
    x: i32,
    y: i32,
    width: i32,
) -> Option<Seam> {
    if prefix.count(x - 8, y - HALF_HEIGHT, 8, 23) != 0
        || prefix.count(x + width, y - HALF_HEIGHT, 8, 23) != 0
    {
        return None;
    }
    if prefix.count(x, y - HALF_HEIGHT, width, 23) < 32 {
        return None;
    }
    let province = Province::at(w.seed, x, y);
    if Province::at(w.seed, x + width, y) != province {
        return None;
    }
    let s = Seam {
        x,
        y,
        width,
        province,
        detour: 0,
    };
    if protected(w, &s) {
        return None;
    }
    let mut rocks = 0;
    // Existing interbedded Soil is already diggable: preserve it. Reject resources,
    // powders, liquids and timber; apply still changes only actual Rock.
    for yy in y - HALF_HEIGHT..=y + HALF_HEIGHT {
        for xx in x..x + width {
            match f.get(xx, yy) {
                Matter::Rock | Matter::Soil => rocks += 1,
                Matter::Air => {}
                _ => return None,
            }
        }
    }
    if rocks < 32 || (x..x + width).all(|xx| !f.get(xx, y).solid()) {
        return None;
    }
    for yy in y - HALF_HEIGHT..=y + HALF_HEIGHT {
        for xx in (x - 8..x).chain(x + width..x + width + 8) {
            if f.get(xx, yy) != Matter::Air {
                return None;
            }
        }
    }
    // No powder/resource load immediately above a new soft face. Existing Soil
    // interbeds are preserved, not excavated/replaced; ordinary roof failure remains.
    for xx in x - 2..x + width + 2 {
        for yy in [
            y - HALF_HEIGHT - 3,
            y - HALF_HEIGHT - 2,
            y - HALF_HEIGHT - 1,
            y + HALF_HEIGHT + 1,
        ] {
            if !matches!(f.get(xx, yy), Matter::Air | Matter::Rock | Matter::Soil) {
                return None;
            }
        }
    }
    Some(s)
}
/// At most 6 accepted seams, at most 24 local path searches per province.
/// Seeded ranking has a separate domain and never consumes topology/loot RNG.
pub fn plan(w: &World, f: &Field) -> Vec<Seam> {
    let prefix = SolidPrefix::new(f);
    let mut candidates = Vec::new();
    for y in ((GRID_TOP + 32) as i32..H as i32 - 40).step_by(4) {
        for x in (30..W as i32 - 48).step_by(4) {
            if prefix.count(x - 8, y - HALF_HEIGHT, 8, 23) != 0 {
                continue;
            }
            for width in (8..=32).step_by(4) {
                if let Some(s) = candidate(w, f, &prefix, x, y, width) {
                    candidates.push(s);
                    break;
                }
            }
        }
    }
    candidates.sort_by_key(|s| hash(w.seed ^ 0x5345414d ^ (s.y as u32 * W as u32 + s.x as u32)));
    let mut out = Vec::new();
    let mut scratch = SearchScratch::default();
    for p in Province::ALL {
        let mut trials = 0;
        let mut centers: Vec<V2> = Vec::new();
        let mut accepted = 0;
        for s in candidates.iter().filter(|s| s.province == p) {
            if trials >= MAX_TRIALS_PER_PROVINCE || accepted >= MAX_PER_PROVINCE {
                break;
            }
            if out
                .iter()
                .any(|old: &Seam| (old.center() - s.center()).length() < 64.)
            {
                continue;
            }
            if access::with_prefix(f, &prefix, s).is_none() {
                continue;
            }
            if centers.iter().any(|c| (*c - s.center()).length() < 20.) {
                continue;
            }
            centers.push(s.center());
            trials += 1;
            if let Some(detour) = local_detour_reusing(&prefix, s, &mut scratch)
                && detour >= s.direct() + 24
            {
                let mut s = s.clone();
                s.detour = detour;
                out.push(s);
                accepted += 1;
            }
        }
    }
    out
}
/// Only Rock->Soil: no excavation, free gold, pickup movement or magic door.
pub fn apply(f: &mut Field, seams: &[Seam]) -> usize {
    let mut changed = 0;
    for s in seams {
        for y in s.y - HALF_HEIGHT..=s.y + HALF_HEIGHT {
            for x in s.x..s.x + s.width {
                if f.get(x, y) == Matter::Rock {
                    f.cells[y as usize * W + x as usize].mat = Matter::Soil;
                    changed += 1;
                }
            }
        }
    }
    changed
}
pub const PREFIX_SCRATCH_BYTES: usize = (W + 1) * (H + 1) * size_of::<u32>();
#[cfg(test)]
#[path = "cave_seams64_tests.rs"]
mod tests;
