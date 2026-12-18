//! Render-only pixel visibility. AI/terrain physics deliberately unchanged.
//! Current sight, smoothed reveal and remembered TERRAIN are separate buffers.
//! Shadowcasting is our approximation, not Noita engine code or exact parity.
use super::*;
const RADIUS: i32 = 256;
const MEMORY_STEP: usize = 4;
const MW: usize = cave::W.div_ceil(MEMORY_STEP);
const MH: usize = cave::H.div_ceil(MEMORY_STEP);
const N: usize = WIDTH * HEIGHT;
// Terrain, unlike dynamic actors, benefits from a broader quiet transition.
// Compile-time profiles: no per-pixel division or additional fullscreen pass.
const fn terrain_curves() -> [[u16; 13]; 11] {
    let ease = [0_u16, 5, 19, 40, 66, 96, 128, 159, 189, 215, 236, 250, 255];
    let mut out = [[0; 13]; 11];
    let mut w = 4;
    while w <= 10 {
        let mut d = 0;
        while d <= 12 {
            let t = if d >= w { 12 } else { d * 12 / w };
            out[w][d] = ease[t] * 256;
            d += 1;
        }
        w += 1;
    }
    out
}
const TERRAIN_CURVES: [[u16; 13]; 11] = terrain_curves();

pub(super) struct Vision {
    pub(super) alpha: Vec<u8>,
    pub(super) geometry: occlusion68::Geometry,
    pub(super) geometry_reused: bool,
    raw: Vec<u8>,
    edge: Vec<u8>,
    terrain_goal: Vec<u8>,
    ambient: Vec<u8>,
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
    pub(super) visits: usize,
}
impl Default for Vision {
    fn default() -> Self {
        Self {
            alpha: vec![0; N],
            geometry: Default::default(),
            geometry_reused: false,
            raw: vec![0; N],
            edge: vec![0; N],
            terrain_goal: vec![0; N],
            ambient: vec![77; N],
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
    pub(super) fn reset(&mut self) {
        self.seed = None;
        self.origin = None;
        self.explored.fill(0);
        self.history.fill(0);
        self.terrain.fill(0);
    }
    pub(super) fn owned_bytes(&self) -> usize {
        self.geometry.owned_bytes()
            + (self.alpha.len()
                + self.raw.len()
                + self.edge.len()
                + self.terrain_goal.len()
                + self.ambient.len()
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
    pub(super) fn eye(g: &Cave) -> V2 {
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
    pub(super) fn update_at(&mut self, g: &Cave, observer: V2, origin: (i32, i32), dt: f32) {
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
                    self.edge[i] = if self.raw[i] == 0 { 0 } else { 12 };
                    if self.raw[i] != 0
                        && let Some(m) =
                            Self::memory_index(origin.0 + x as i32, origin.1 + y as i32)
                    {
                        self.explored[m] = 1;
                    }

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
                    self.ambient[i] =
                        if Self::memory_index(origin.0 + x as i32, origin.1 + y as i32)
                            .is_some_and(|m| self.explored[m] != 0)
                        {
                            176
                        } else {
                            77
                        };
                    self.terrain_goal[i] = match self.raw[i] {
                        0 => 0,
                        2 => 255,
                        _ => {
                            let distance = (origin.0 + x as i32 - eye.x.floor() as i32)
                                .abs()
                                .max((origin.1 + y as i32 - eye.y.floor() as i32).abs());
                            let width = ((distance >> 5) + 3).clamp(4, 10) as usize;
                            (TERRAIN_CURVES[width][self.edge[i] as usize] / 256) as u8
                        }
                    };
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
            for x in 0..WIDTH {
                let i = y * WIDTH + x;
                let old = row_shift.and_then(|(dx, row)| {
                    let px = x as i32 + dx;
                    (px >= 0 && px < WIDTH as i32).then_some(row + px.max(0) as usize)
                });
                let target = [0, 16320, 32640, 52224, 65280][self.edge[i].min(4) as usize];
                let blend = |was: u16, target: u16, rate: u32| -> u16 {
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
                    blend(was, target, rise)
                };
                self.alpha[i] = if self.raw[i] != 1 {
                    0
                } else {
                    ((self.history[i].min(target) as u32 + 128) / 256) as u8
                };
                let was_terrain = old.map_or(0, |o| self.old_terrain[o]);
                let terrain_target = self.terrain_goal[i] as u16 * 256;
                self.terrain[i] = blend(
                    was_terrain,
                    terrain_target,
                    if terrain_target > was_terrain {
                        rise
                    } else {
                        fall
                    },
                );
                let ambient = self.ambient[i] as u32;
                self.terrain_factor[i] =
                    (ambient + (255 - ambient) * self.terrain[i] as u32 / 65280) as u8;
            }
        }
    }
    /// Current geometry only: memory/fade are deliberately not consulted by a light.
    pub(super) fn current(&self, world: V2) -> u8 {
        if !world.finite() {
            return 0;
        }
        self.index(world.x.floor() as i32, world.y.floor() as i32)
            .map_or(0, |i| self.raw[i])
    }
    pub(super) fn current_mask(&self) -> &[u8] {
        &self.raw
    }
    /// Terrain memory never stores actors/rewards/effects. Unexplored stone is
    /// a faint navigational silhouette, explored terrain retains more ambience.
    /// Sky stays daylit. This is art-directed shadow, not a full lighting solver.
    pub(super) fn shade_terrain(&self, bytes: &mut [u8]) {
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
