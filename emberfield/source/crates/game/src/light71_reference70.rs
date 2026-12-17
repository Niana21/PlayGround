//! Bounded two-tint raster lighting, not a physical/global illumination solver.
//! Sources AND receivers must have current player sight: no hidden-source hints.
//! One reusable small shadow mask per source, no allocation in prepare().
use super::*;
const HOT_CAP: usize = 12;
const SHOT_CAP: usize = 4;
const CAP: usize = HOT_CAP + SHOT_CAP;
const R: i32 = 30;
const SIDE: usize = (R * 2 + 1) as usize;
#[derive(Clone, Copy)]
struct Emitter {
    at: V2,
    radius: i32,
    power: u8,
    warm: bool,
    rank: u32,
}
pub(super) struct Lighting {
    pub(super) hero: Vec<u8>,
    pub(super) warm: Vec<u8>,
    pub(super) cool: Vec<u8>,
    scratch: Vec<u8>,
    emitters: [Option<Emitter>; CAP],
    masks: Vec<u8>,
    blockers: Vec<u8>,
    kernels: Vec<u8>,
    keys: [Option<(i32, i32, i32)>; CAP],
    stamps: [u64; CAP],
    pub(super) masks_reused: usize,
    pub(super) sources: usize,
    pub(super) visits: usize,
}
impl Default for Lighting {
    fn default() -> Self {
        let mut kernels = vec![0; 4 * SIDE * SIDE];
        for (k, (radius, power)) in [(30, 255), (22, 190), (8, 90), (14, 130)]
            .into_iter()
            .enumerate()
        {
            let rr = radius * radius;
            for ly in 0..SIDE as i32 {
                for lx in 0..SIDE as i32 {
                    let d2 = (lx - R) * (lx - R) + (ly - R) * (ly - R);
                    if d2 < rr {
                        let fall = ((rr - d2) * 255 / rr) as u32;
                        kernels[k * SIDE * SIDE + ly as usize * SIDE + lx as usize] =
                            (fall * fall * power / (255 * 255)) as u8;
                    }
                }
            }
        }
        Self {
            masks: vec![0; CAP * SIDE * SIDE],
            blockers: vec![0; CAP * SIDE * SIDE],
            kernels,
            keys: [None; CAP],
            stamps: [0; CAP],
            masks_reused: 0,
            hero: vec![0; WIDTH * HEIGHT],
            warm: vec![0; WIDTH * HEIGHT],
            cool: vec![0; WIDTH * HEIGHT],
            scratch: vec![0; SIDE * SIDE],
            emitters: [None; CAP],
            sources: 0,
            visits: 0,
        }
    }
}
impl Lighting {
    pub(super) fn owned_bytes(&self) -> usize {
        self.masks.len()
            + self.blockers.len()
            + self.kernels.len()
            + std::mem::size_of_val(&self.keys)
            + std::mem::size_of_val(&self.stamps)
            + self.hero.len()
            + self.warm.len()
            + self.cool.len()
            + self.scratch.len()
            + std::mem::size_of_val(&self.emitters)
    }
    fn insert_hot(&mut self, e: Emitter) {
        let Some(i) = (0..HOT_CAP).find(|&i| self.emitters[i].is_none_or(|old| e.rank < old.rank))
        else {
            return;
        };
        for j in (i + 1..HOT_CAP).rev() {
            self.emitters[j] = self.emitters[j - 1];
        }
        self.emitters[i] = Some(e);
    }
    /// A burning solid face emits from a visible adjacent open cell only.
    /// Never search across a wall or place an emitter inside its hidden volume.
    fn exposed_source(g: &Cave, v: &view67::Vision, at: V2) -> Option<V2> {
        match v.current(at) {
            1 => Some(at),
            2 => [
                V2::new(-1., 0.),
                V2::new(1., 0.),
                V2::new(0., -1.),
                V2::new(0., 1.),
            ]
            .into_iter()
            .map(|d| at + d)
            .filter(|p| v.current(*p) == 1 && !g.field.get(p.x as i32, p.y as i32).solid())
            .min_by(|a, b| {
                (*a - g.pos)
                    .length_sq()
                    .total_cmp(&(*b - g.pos).length_sq())
            }),
            _ => None,
        }
    }
    pub(super) fn prepare(
        &mut self,
        g: &Cave,
        observer: V2,
        origin: (i32, i32),
        v: &view67::Vision,
    ) {
        self.masks_reused = 0;
        self.warm.fill(0);
        self.cool.fill(0);
        self.emitters.fill(None);
        self.sources = 0;
        self.visits = 0;
        // Retain the old radial attenuation only where the observer has current
        // geometry sight. A nearby sealed wall is no longer lit through its back.
        let dx2: [f32; WIDTH] = std::array::from_fn(|x| {
            let dx = (origin.0 + x as i32) as f32 - observer.x;
            dx * dx
        });
        for y in 0..HEIGHT {
            let dy = (origin.1 + y as i32) as f32 - observer.y;
            for (x, dx2) in dx2.iter().enumerate() {
                let i = y * WIDTH + x;
                self.hero[i] = if v.current_mask()[i] == 0 {
                    0
                } else {
                    ((1. - ((*dx2 + dy * dy) / 18000.).min(1.)) * 31.) as u8
                };
            }
        }
        // World-locked8x8buckets with4fixed hot probes. At most one emitter per
        // bucket; nearest12win, not the first12in the camera's scan order.
        for by in origin.1.div_euclid(8)..=(origin.1 + HEIGHT as i32 - 1).div_euclid(8) {
            for bx in origin.0.div_euclid(8)..=(origin.0 + WIDTH as i32 - 1).div_euclid(8) {
                let at = [(2, 2), (6, 2), (2, 6), (6, 6)]
                    .into_iter()
                    .find_map(|(dx, dy)| {
                        let (x, y) = (bx * 8 + dx, by * 8 + dy);
                        if !g.field.hot(x, y) {
                            return None;
                        }
                        Self::exposed_source(g, v, V2::new(x as f32 + 0.5, y as f32 + 0.5))
                    });
                if let Some(at) = at {
                    self.insert_hot(Emitter {
                        at,
                        radius: R,
                        power: 255,
                        warm: true,
                        rank: (at - observer).length_sq() as u32,
                    });
                }
            }
        }
        // Reserve4slots for visible projectiles even in a busy fire scene.
        // Hostile shots are not hidden by emitter saturation; their sprite uses
        // the independent player mask, and this light never changes gameplay.
        for (slot, s) in g
            .shots
            .iter()
            .filter(|s| v.current(s.pos) == 1)
            .take(SHOT_CAP)
            .enumerate()
        {
            let (radius, power) = match s.kind {
                1 => (22, 190),
                2 => (8, 90),
                _ => (14, 130),
            };
            self.emitters[HOT_CAP + slot] = Some(Emitter {
                at: s.pos,
                radius,
                power,
                warm: s.kind != 0,
                rank: 0,
            });
        }
        // Match by world identity before allocating any new entry. Ranking changes
        // must not evict a later emitter's already-valid mask. Duplicate positions share.
        let mut mapping = [CAP; CAP];
        let mut used = 0_u16;
        for (slot, e) in self.emitters.iter().enumerate() {
            if let Some(e) = e {
                let key = (e.at.x.floor() as i32, e.at.y.floor() as i32, e.radius);
                if let Some(c) = self.keys.iter().position(|old| *old == Some(key)) {
                    mapping[slot] = c;
                    used |= 1 << c;
                }
            }
        }
        for (slot, e) in self.emitters.iter().enumerate() {
            if e.is_some() && mapping[slot] == CAP {
                let c = (0..CAP)
                    .find(|c| used & (1 << c) == 0)
                    .expect("bounded light cache");
                mapping[slot] = c;
                used |= 1 << c;
            }
        }
        for (source_slot, emitter) in self
            .emitters
            .into_iter()
            .enumerate()
            .filter_map(|(i, e)| e.map(|e| (i, e)))
        {
            self.sources += 1;
            let slot = mapping[source_slot];
            let at = (emitter.at.x.floor() as i32, emitter.at.y.floor() as i32);
            let local_origin = (at.0 - R, at.1 - R);
            let key = (at.0, at.1, emitter.radius);
            let range = slot * SIDE * SIDE..(slot + 1) * SIDE * SIDE;
            let changed = if self.stamps[slot] != v.geometry.stamp || self.keys[slot] != Some(key) {
                v.geometry
                    .capture(local_origin, &mut self.blockers[range.clone()], SIDE)
            } else {
                false
            };
            if changed || self.keys[slot] != Some(key) {
                self.visits += occlusion68::build(
                    &v.geometry,
                    emitter.at,
                    local_origin,
                    (SIDE, SIDE),
                    emitter.radius,
                    &mut self.scratch,
                );
                // Inward-only 2px filter. It never creates a nonzero pixel where
                // the exact first-surface mask is zero. Cached, not a new full-view blur.
                for y in 0..SIDE {
                    for x in 0..SIDE {
                        let i = y * SIDE + x;
                        let mut coverage = if self.scratch[i] == 0 { 0 } else { 255 };
                        if coverage != 0 {
                            for (dx, dy) in [
                                (-1, 0),
                                (1, 0),
                                (0, -1),
                                (0, 1),
                                (-2, 0),
                                (2, 0),
                                (0, -2),
                                (0, 2),
                            ] {
                                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                                if nx >= 0
                                    && ny >= 0
                                    && nx < SIDE as i32
                                    && ny < SIDE as i32
                                    && self.scratch[ny as usize * SIDE + nx as usize] == 0
                                {
                                    coverage = coverage.min(if dx * dx + dy * dy == 1 {
                                        160
                                    } else {
                                        224
                                    });
                                }
                            }
                        }
                        self.masks[range.start + i] = coverage;
                    }
                }
            } else {
                self.masks_reused += 1;
            }
            self.stamps[slot] = v.geometry.stamp;
            self.keys[slot] = Some(key);
            let kernel = match (emitter.radius, emitter.power) {
                (30, 255) => 0,
                (22, 190) => 1,
                (8, 90) => 2,
                _ => 3,
            };
            for ly in R - emitter.radius..=R + emitter.radius {
                for lx in R - emitter.radius..=R + emitter.radius {
                    let local = ly as usize * SIDE + lx as usize;
                    let coverage = self.masks[range.start + local];
                    let falloff = self.kernels[kernel * SIDE * SIDE + local];
                    if coverage == 0 || falloff == 0 {
                        continue;
                    }
                    let (x, y) = (
                        local_origin.0 + lx - origin.0,
                        local_origin.1 + ly - origin.1,
                    );
                    if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
                        continue;
                    }
                    let i = y as usize * WIDTH + x as usize;
                    if v.current_mask()[i] == 0 {
                        continue;
                    }
                    // Smooth quadratic falloff, max-union instead of additive washout.
                    let strength = (falloff as u16 * coverage as u16 / 255) as u8;
                    let buffer = if emitter.warm {
                        &mut self.warm
                    } else {
                        &mut self.cool
                    };
                    buffer[i] = buffer[i].max(strength);
                }
            }
        }
    }
    pub(super) fn air_color(&self, i: usize, mut color: [u8; 3]) -> [u8; 3] {
        color[0] = color[0].saturating_add(self.warm[i] / 20);
        color[1] = color[1]
            .saturating_add(self.warm[i] / 48)
            .saturating_add(self.cool[i] / 44);
        color[2] = color[2].saturating_add(self.cool[i] / 26);
        color
    }
}
