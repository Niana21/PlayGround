//! Render-only pixel visibility. AI/terrain physics deliberately unchanged.
//! Current sight, smoothed reveal and remembered TERRAIN are separate buffers.
//! Shadowcasting is our approximation, not Noita engine code or exact parity.
use super::*;
const RADIUS: i32 = 256;
const MEMORY_STEP: usize = 4;
const MW: usize = cave::W.div_ceil(MEMORY_STEP);
const MH: usize = cave::H.div_ceil(MEMORY_STEP);
const N: usize = WIDTH * HEIGHT;

pub(crate) struct Vision {
    pub(crate) alpha: Vec<u8>,
    pub(crate) geometry: occlusion68::Geometry,
    pub(crate) geometry_reused: bool,
    raw: Vec<u8>,
    edge: Vec<u8>,
    history: Vec<u16>,
    previous: Vec<u16>,
    terrain: Vec<u16>,
    old_terrain: Vec<u16>,
    explored: Vec<u8>,
    terrain_factor: Vec<u8>,
    origin: Option<(i32, i32)>,
    seed: Option<u32>,
    tick: u32,
    eye: V2,
    pub(crate) visits: usize,
}
impl Default for Vision {
    fn default() -> Self {
        Self {
            alpha: vec![0; N],
            geometry: Default::default(),
            geometry_reused: false,
            raw: vec![0; N],
            edge: vec![0; N],
            history: vec![0; N],
            previous: vec![0; N],
            terrain: vec![0; N],
            old_terrain: vec![0; N],
            explored: vec![0; MW * MH],
            terrain_factor: vec![0; N],
            origin: None,
            seed: None,
            tick: 0,
            eye: V2::ZERO,
            visits: 0,
        }
    }
}
impl Vision {
    pub(crate) fn reset(&mut self) {
        self.seed = None;
        self.origin = None;
        self.explored.fill(0);
        self.history.fill(0);
        self.terrain.fill(0);
    }
    pub(crate) fn owned_bytes(&self) -> usize {
        self.geometry.owned_bytes()
            + (self.alpha.len()
                + self.raw.len()
                + self.edge.len()
                + self.explored.len()
                + self.terrain_factor.len())
            + (self.history.len()
                + self.previous.len()
                + self.terrain.len()
                + self.old_terrain.len())
                * std::mem::size_of::<u16>()
    }
    /// Eyes, not feet. If the nominal head is inside a low ceiling, use body
    /// instead; never search for a free point across an obstacle.
    pub(crate) fn eye(g: &Cave) -> V2 {
        Self::eye_at(g, g.pos)
    }
    fn eye_at(g: &Cave, observer: V2) -> V2 {
        let head = observer + V2::new(0., -6.);
        if !g.field.get(head.x as i32, head.y as i32).solid()
            && cave::sight::clear(&g.field, observer, head)
        {
            head
        } else {
            observer
        }
    }
    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (ox, oy) = self.origin?;
        let (x, y) = (x - ox, y - oy);
        (x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32)
            .then_some(y.max(0) as usize * WIDTH + x.max(0) as usize)
    }
    fn memory_index(x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < cave::W as i32 && y < cave::H as i32)
            .then_some(y.max(0) as usize / MEMORY_STEP * MW + x.max(0) as usize / MEMORY_STEP)
    }
    /// Refresh geometry every actually painted frame (including same-tick
    /// excavations); interpolation uses render delta, not simulation tick.
    /// Freeze passes dt=0. Loss of sight cancels entity pixels immediately.
    #[cfg(test)]
    fn update(&mut self, g: &Cave, origin: (i32, i32), dt: f32) {
        self.update_at(g, g.pos, origin, dt);
    }
    pub(crate) fn update_at(&mut self, g: &Cave, observer: V2, origin: (i32, i32), dt: f32) {
        let eye = Self::eye_at(g, observer);
        if self.seed != Some(g.world.seed) || g.tick < self.tick {
            self.reset();
        } else if (eye - self.eye).length_sq() > 64_f32.powi(2) {
            // Camera/teleport must not import unrelated temporal pixels.
            self.origin = None;
        }
        let dirty = self.geometry.refresh(&g.field, origin);
        let reuse = !dirty
            && self.origin == Some(origin)
            && self.seed == Some(g.world.seed)
            && (eye.x.floor() as i32, eye.y.floor() as i32)
                == (self.eye.x.floor() as i32, self.eye.y.floor() as i32);
        self.geometry_reused = reuse;
        let old_origin = self.origin;
        std::mem::swap(&mut self.previous, &mut self.history);
        std::mem::swap(&mut self.old_terrain, &mut self.terrain);
        self.origin = Some(origin);
        self.seed = Some(g.world.seed);
        self.tick = g.tick;
        self.eye = eye;
        self.visits = 0;
        if !reuse {
            self.visits = occlusion68::build(
                &self.geometry,
                eye,
                origin,
                (WIDTH, HEIGHT),
                RADIUS,
                &mut self.raw,
            );
            // Inward-only 1..3px penumbra: no blur is allowed to dilate sight.
            // Distance to shadow, NOT to a solid surface: wall-facing pixels stay legible.
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    let i = y * WIDTH + x;
                    self.edge[i] = if self.raw[i] == 0 { 0 } else { 4 };
                    if self.edge[i] > 0 {
                        if x > 0 {
                            self.edge[i] = self.edge[i].min(self.edge[i - 1].saturating_add(1));
                        }
                        if y > 0 {
                            self.edge[i] = self.edge[i].min(self.edge[i - WIDTH].saturating_add(1));
                        }
                    }
                }
            }
            for y in (0..HEIGHT).rev() {
                for x in (0..WIDTH).rev() {
                    let i = y * WIDTH + x;
                    if x + 1 < WIDTH {
                        self.edge[i] = self.edge[i].min(self.edge[i + 1].saturating_add(1));
                    }
                    if y + 1 < HEIGHT {
                        self.edge[i] = self.edge[i].min(self.edge[i + WIDTH].saturating_add(1));
                    }
                }
            }
        }
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        let rise = ((1. - (-dt / 0.055).exp()) * 65536.).round() as u32;
        let fall = ((1. - (-dt / 0.11).exp()) * 65536.).round() as u32;
        let shift = old_origin.map(|o| (origin.0 - o.0, origin.1 - o.1));
        for y in 0..HEIGHT {
            let row_shift = shift.and_then(|(dx, dy)| {
                let py = y as i32 + dy;
                (py >= 0 && py < HEIGHT as i32).then_some((dx, py.max(0) as usize * WIDTH))
            });
            let wy = origin.1 + y as i32;
            for x in 0..WIDTH {
                let i = y * WIDTH + x;
                let wx = origin.0 + x as i32;
                let old = row_shift.and_then(|(dx, row)| {
                    let px = x as i32 + dx;
                    (px >= 0 && px < WIDTH as i32).then_some(row + px.max(0) as usize)
                });
                let target = [0, 16320, 32640, 52224, 65280][self.edge[i] as usize];
                let blend = |was: u16, rate: u32| -> u16 {
                    if target >= was {
                        was + ((((target - was) as u32 * rate) + 32768) >> 16) as u16
                    } else {
                        was - ((((was - target) as u32 * rate) + 32768) >> 16) as u16
                    }
                };
                let was = old.map_or(0, |o| self.previous[o]);
                self.history[i] = if self.raw[i] == 0 {
                    0
                } else {
                    blend(was, rise)
                };
                self.alpha[i] = if self.raw[i] != 1 {
                    0
                } else {
                    ((self.history[i].min(target) as u32 + 128) / 256) as u8
                };
                let memory = Self::memory_index(wx, wy);
                if !reuse
                    && self.raw[i] != 0
                    && let Some(m) = memory
                {
                    self.explored[m] = 1;
                }
                let was_terrain = old.map_or(0, |o| self.old_terrain[o]);
                self.terrain[i] =
                    blend(was_terrain, if target > was_terrain { rise } else { fall });
                let ambient = if memory.is_some_and(|m| self.explored[m] != 0) {
                    153_u32
                } else {
                    77_u32
                };
                self.terrain_factor[i] =
                    (ambient + (255 - ambient) * self.terrain[i] as u32 / 65280) as u8;
            }
        }
    }
    /// Current geometry only: memory/fade are deliberately not consulted by a light.
    pub(crate) fn current(&self, world: V2) -> u8 {
        if !world.finite() {
            return 0;
        }
        self.index(world.x.floor() as i32, world.y.floor() as i32)
            .map_or(0, |i| self.raw[i])
    }
    pub(crate) fn current_mask(&self) -> &[u8] {
        &self.raw
    }
    /// Terrain memory never stores actors/rewards/effects. Unexplored stone is
    /// a faint navigational silhouette, explored terrain retains more ambience.
    /// Sky stays daylit. This is art-directed shadow, not a full lighting solver.
    pub(crate) fn shade_terrain(&self, bytes: &mut [u8]) {
        let Some((_, oy)) = self.origin else { return };
        let start = (cave::surface::GROUND - oy).clamp(0, HEIGHT as i32) as usize * WIDTH;
        for (i, pixel) in bytes.chunks_exact_mut(4).enumerate().skip(start) {
            let strength = self.terrain_factor[i] as u16;
            for c in &mut pixel[..3] {
                *c = ((*c as u16 * strength + 127) / 255) as u8;
            }
        }
    }
}
