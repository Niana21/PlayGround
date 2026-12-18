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
                let above = self.geometry.view_row(y as i32 - 1);
                let row = self.geometry.view_row(y as i32);
                let below = self.geometry.view_row(y as i32 + 1);
                for x in (0..WIDTH).rev() {
                    let i = y * WIDTH + x;
                    if x + 1 < WIDTH {
                        self.edge[i] = self.edge[i].min(self.edge[i + 1].saturating_add(1));
                    }
                    if y + 1 < HEIGHT {
                        self.edge[i] = self.edge[i].min(self.edge[i + WIDTH].saturating_add(1));
                    }
                    // Opaque bulk is material, not an open cave space. Preserve its
                    // already-painted pigment instead of multiplying by LOS fog.
                    // All four neighbours must be solid: exposed rims/thin walls
                    // keep the previous shading, as do air/liquid/gas. Independent
                    // from raw/alpha: no new entity pixels or light transmission.
                    let interior = row[x + 1] != 0
                        && row[x] != 0
                        && row[x + 2] != 0
                        && above[x + 1] != 0
                        && below[x + 1] != 0;
                    self.ambient[i] = if interior {
                        255
                    } else if Self::memory_index(origin.0 + x as i32, origin.1 + y as i32)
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
    /// Terrain memory never stores actors/rewards/effects. Open spaces and
    /// exposed rims retain exploration ambience; enclosed solid bulk preserves
    /// its already-painted material colour, without this extra fog multiply.
    /// Sky stays daylit. This is art-directed shadow, not a full lighting solver.
    pub(super) fn shade_terrain(&self, bytes: &mut [u8]) {
        let Some((_, oy)) = self.origin else { return };
        let start = (cave::surface::GROUND - oy).clamp(0, HEIGHT as i32) as usize * WIDTH;
        for (pixel, &strength) in bytes[start * 4..]
            .chunks_exact_mut(4)
            .zip(&self.terrain_factor[start..])
        {
            let strength = strength as u16;
            for c in &mut pixel[..3] {
                *c = ((*c as u16 * strength + 127) / 255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Cave {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100.5, 106.5);
        g.world.seals = [V2::new(20., 20.); 3];
        g.relics = [true; 3];
        g.world.exit = V2::new(20., 20.);
        g.world.benches.clear();
        g.offers.clear();
        g.world.caches.clear();
        g.shots.clear();
        g.motes.clear();
        g.feedback.cues.clear();
        g.foes.truncate(1);
        g.foes[0].pos = V2::new(150.5, 100.5);
        g.foes[0].origin = g.foes[0].pos;
        g.foes[0].warning = 0.;
        g.foes[0].flash = 0.;
        g.foes[0].coating = Default::default();
        g
    }
    fn settled(v: &mut Vision, g: &Cave, origin: (i32, i32)) {
        for _ in 0..30 {
            v.update(g, origin, 1. / 60.);
        }
    }
    fn at(v: &Vision, x: i32, y: i32) -> u8 {
        v.alpha[v.index(x, y).unwrap()]
    }
    fn object_frame(v: &Vision, g: &Cave) -> Vec<u8> {
        let mut bytes = vec![19; N * 4];
        let mut p = Paint::new(&mut bytes);
        p.visibility = Some(&v.alpha);
        let (ox, oy) = v.origin.unwrap();
        art52::emissives(&mut p, g, ox, oy);
        view66::draw(&mut p, g, ox, oy);
        assert!(p.terrain_clip.is_none());
        bytes
    }
    #[test]
    fn full_one_pixel_wall_hides_all_dynamic_pixels_and_their_glows() {
        let mut g = scene();
        g.field.rect(125, 3, 1, 210, Matter::Bedrock);
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        for y in 3..210 {
            for x in 126..200 {
                assert_eq!(at(&v, x, y), 0, "{x},{y}");
            }
        }
        let frame = object_frame(&v, &g);
        for y in 40..160 {
            for x in 130..200 {
                assert_eq!(
                    &frame[(y * WIDTH + x) * 4..(y * WIDTH + x) * 4 + 4],
                    &[19; 4]
                );
            }
        }
    }
    #[test]
    fn corner_reveals_only_visible_sprite_part_before_anchor_clears() {
        let mut g = scene();
        g.field.rect(125, 100, 1, 110, Matter::Rock);
        assert!(!view66::visible(&g, g.foes[0].pos, (0, 0)));
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        assert!(at(&v, 150, 90) > 0);
        assert_eq!(at(&v, 150, 110), 0);
        let f = object_frame(&v, &g);
        assert!(
            (87..100).any(|y| (140..162).any(|x| f[(y * WIDTH + x) * 4] != 19)),
            "visible head/body fragment should draw without centre gate"
        );
        for y in 101..114 {
            for x in 140..162 {
                assert_eq!(f[(y * WIDTH + x) * 4], 19);
            }
        }
    }
    #[test]
    fn smoothing_never_creates_alpha_in_shadow_or_solid() {
        let mut g = scene();
        g.field.rect(125, 100, 4, 100, Matter::Rock);
        let mut v = Vision::default();
        for n in 0..20 {
            g.pos.y = 85.5 + n as f32;
            v.update(&g, (0, 0), 1. / 60.);
            for (i, a) in v.alpha.iter().enumerate() {
                if v.raw[i] == 0 || g.field.get((i % WIDTH) as i32, (i / WIDTH) as i32).solid() {
                    assert_eq!(*a, 0);
                }
            }
        }
    }
    #[test]
    fn reveal_is_monotonic_and_pause_does_not_advance_it() {
        let g = scene();
        let mut v = Vision::default();
        v.update(&g, (0, 0), 1. / 120.);
        let first = at(&v, 150, 90);
        assert!(first > 0 && first < 255);
        let frozen = v.alpha.clone();
        v.update(&g, (0, 0), 0.);
        assert_eq!(frozen, v.alpha);
        let mut prior = first;
        for _ in 0..30 {
            v.update(&g, (0, 0), 1. / 120.);
            let a = at(&v, 150, 90);
            assert!(a >= prior);
            prior = a;
        }
        assert!(prior >= 250);
    }
    #[test]
    fn temporal_reveal_matches_at_30_60_120hz() {
        let g = scene();
        let values = [30, 60, 120].map(|hz| {
            let mut v = Vision::default();
            for _ in 0..hz / 5 {
                v.update(&g, (0, 0), 1. / hz as f32);
            }
            at(&v, 150, 90)
        });
        assert!(
            values.iter().max().unwrap() - values.iter().min().unwrap() <= 1,
            "{values:?}"
        );
    }
    #[test]
    fn close_and_open_terrain_in_same_tick_cannot_reuse_stale_sight() {
        let mut g = scene();
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        assert!(at(&v, 150, 90) > 250);
        g.field.rect(125, 3, 1, 210, Matter::Rock);
        v.update(&g, (0, 0), 1. / 60.);
        assert_eq!(at(&v, 150, 90), 0);
        g.field.rect(125, 3, 1, 210, Matter::Air);
        v.update(&g, (0, 0), 1. / 60.);
        assert!(at(&v, 150, 90) > 0 && at(&v, 150, 90) < 100);
    }
    #[test]
    fn history_follows_world_not_camera_and_entering_pixels_start_fresh() {
        let g = scene();
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        let a = at(&v, 150, 90);
        v.update(&g, (1, 0), 0.);
        assert_eq!(at(&v, 150, 90), a);
        v.update(&g, (0, 0), 0.);
        assert_eq!(at(&v, 150, 90), a);
    }
    #[test]
    fn remembered_terrain_does_not_remember_enemy_positions() {
        let mut g = scene();
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        let m = Vision::memory_index(150, 100).unwrap();
        assert_eq!(v.explored[m], 1);
        g.field.rect(125, 3, 1, 210, Matter::Rock);
        settled(&mut v, &g, (0, 0));
        assert_eq!(v.explored[m], 1);
        assert_eq!(at(&v, 150, 100), 0);
        let f = object_frame(&v, &g);
        assert_eq!(f[(100 * WIDTH + 150) * 4], 19);
    }
    #[test]
    fn seed_change_and_tick_rollback_reset_exploration() {
        let mut g = scene();
        let mut v = Vision::default();
        g.tick = 10;
        settled(&mut v, &g, (0, 0));
        g.field.rect(125, 3, 1, 210, Matter::Rock);
        g.tick = 0;
        v.update(&g, (0, 0), 1. / 60.);
        assert_eq!(v.explored[Vision::memory_index(150, 100).unwrap()], 0);
        g.field.rect(125, 3, 1, 210, Matter::Air);
        settled(&mut v, &g, (0, 0));
        g.field.rect(125, 3, 1, 210, Matter::Rock);
        g.world.seed += 1;
        v.update(&g, (0, 0), 1. / 60.);
        assert_eq!(v.explored[Vision::memory_index(150, 100).unwrap()], 0);
    }
    #[test]
    fn eyes_do_not_teleport_through_low_ceiling() {
        let mut g = scene();
        g.field.put(100, 100, Matter::Rock);
        assert_eq!(Vision::eye(&g), g.pos);
    }
    #[test]
    fn liquids_and_gases_do_not_cast_opaque_solid_shadows() {
        let mut g = scene();
        for m in [Matter::Water, Matter::Oil, Matter::Smoke, Matter::Steam] {
            g.field.rect(125, 3, 1, 210, m);
            let mut v = Vision::default();
            settled(&mut v, &g, (0, 0));
            assert!(at(&v, 150, 90) > 250, "{m:?}");
        }
    }
    #[test]
    fn finite_buffers_and_work_bound_and_read_only_simulation() {
        let g = scene();
        let mut v = Vision::default();
        let cells = g.field.cells.clone();
        let before = (g.tick, g.pos, g.hp, g.gold, g.field.turn);
        v.update(&g, (0, 0), 1. / 60.);
        assert!(v.visits <= 8 * 257 * 257, "{}", v.visits);
        assert!(v.owned_bytes() < 2 * 1024 * 1024);
        assert_eq!(g.field.cells, cells);
        assert_eq!(before, (g.tick, g.pos, g.hp, g.gold, g.field.turn));
        let lengths = (
            v.alpha.capacity(),
            v.raw.capacity(),
            v.explored.capacity(),
            v.history.capacity(),
        );
        for x in 0..5 {
            v.update(&g, (x, 0), 1. / 60.);
        }
        assert_eq!(
            lengths,
            (
                v.alpha.capacity(),
                v.raw.capacity(),
                v.explored.capacity(),
                v.history.capacity()
            )
        );
    }
    #[test]
    fn concealed_halo_does_not_reveal_its_position_through_shadow() {
        let mut g = scene();
        g.foes.clear();
        g.relics = [false; 3];
        g.world.seals = [V2::new(150.5, 100.5); 3];
        g.world.exit = V2::new(150.5, 100.5);
        g.field.rect(125, 3, 1, 210, Matter::Rock);
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        assert!(
            object_frame(&v, &g).iter().all(|b| *b == 19),
            "concealed source wrote a pixel"
        );
    }
    #[test]
    fn floating_status_and_warning_do_not_precede_body_visibility() {
        let mut g = scene();
        g.field.rect(125, 100, 1, 110, Matter::Rock);
        g.foes[0].coating.wet = 2.;
        g.foes[0].warning = 0.5;
        g.foes[0].flash = 0.1;
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        assert_eq!(at(&v, 151, 101), 0);
        let bytes = object_frame(&v, &g);
        // These rows are above the body sprite but would contain HP/status bars.
        for y in 87..90 {
            for x in 144..157 {
                assert_eq!(bytes[(y * WIDTH + x) * 4], 19);
            }
        }
    }
    #[test]
    fn observer_interpolation_updates_shadow_without_changing_simulation() {
        let mut g = scene();
        g.field.rect(125, 100, 1, 110, Matter::Rock);
        let mut v = Vision::default();
        v.update_at(&g, g.pos, (0, 0), 0.1);
        let before = v.raw.clone();
        v.update_at(&g, g.pos + V2::new(0., -3.), (0, 0), 1. / 120.);
        assert_ne!(v.raw, before);
        assert_eq!(g.pos, V2::new(100.5, 106.5));
        assert_eq!(g.tick, 0);
    }
    #[test]
    fn opaque_diagonal_pair_does_not_reveal_beyond_touching_corner() {
        let mut g = scene();
        g.pos = V2::new(100.5, 106.5);
        // Force body-eye fallback with a low ceiling; arms close the exact
        // south-east corner at eye100,106, without cutting body->head by accident.
        g.field.put(100, 100, Matter::Rock);
        g.field.rect(101, 3, 1, 104, Matter::Rock);
        g.field.rect(3, 107, 98, 1, Matter::Rock);
        assert_eq!(Vision::eye(&g), g.pos);
        let mut v = Vision::default();
        settled(&mut v, &g, (0, 0));
        assert_eq!(at(&v, 102, 108), 0);
    }
}

#[cfg(test)]
mod audit {
    use super::*;
    use std::{hint::black_box, time::Instant};
    fn scene(mode: usize) -> (Cave, (i32, i32)) {
        let mut g = Cave::new([0, 42, 778, 123456][mode % 4]);
        if mode < 4 {
            g.pos = g.world.rooms[[8, 26, 48, 78][mode]].center;
        } else {
            g.field = cave::Field::empty();
            g.pos = V2::new(600.5, 600.5);
            if mode == 5 {
                g.field.rect(620, 490, 1, 220, Matter::Bedrock);
            }
            let f = g.foes[0];
            g.foes = (0..64)
                .map(|i| {
                    let mut a = f;
                    a.pos = g.pos + V2::new(30. + (i % 8) as f32 * 14., (i / 8) as f32 * 12. - 40.);
                    a.warning = 0.4;
                    a.flash = 0.1;
                    a
                })
                .collect();
        }
        let cam = camera_at(g.pos);
        (
            g,
            (
                cam.x.round() as i32 - WIDTH as i32 / 2,
                cam.y.round() as i32 - HEIGHT as i32 / 2,
            ),
        )
    }
    #[test]
    #[ignore = "paired CPU audit, not Android/GPU/frame FPS"]
    fn paired_visibility67_cpu() {
        let mut rows = vec![];
        for mode in 0..6 {
            let (g, origin) = scene(mode);
            let mut v = Vision::default();
            let mut bytes = vec![19; N * 4];
            let mut run = |new: bool| {
                let t = Instant::now();
                for _ in 0..12 {
                    if new {
                        v.update(black_box(&g), origin, 1. / 60.);
                        v.shade_terrain(black_box(&mut bytes));
                        let mut p = Paint::new(&mut bytes);
                        p.visibility = Some(&v.alpha);
                        art52::emissives(&mut p, &g, origin.0, origin.1);
                        view66::draw(&mut p, &g, origin.0, origin.1);
                    } else {
                        let mut p = Paint::new(&mut bytes);
                        art52::emissives(&mut p, &g, origin.0, origin.1);
                        view66::draw(&mut p, &g, origin.0, origin.1);
                    }
                    black_box(&bytes);
                }
                t.elapsed().as_secs_f64() * 1000. / 12.
            };
            run(false);
            run(true);
            let (mut old, mut new) = (vec![], vec![]);
            for k in 0..11 {
                if k % 2 == 0 {
                    old.push(run(false));
                    new.push(run(true));
                } else {
                    new.push(run(true));
                    old.push(run(false));
                }
            }
            let pct = |a: &[f64], p: usize| {
                let mut a = a.to_vec();
                a.sort_by(f64::total_cmp);
                a[(a.len() - 1) * p / 100]
            };
            rows.push(serde_json::json!({"mode":mode,"seed":g.world.seed,"actors":g.foes.len(),
                "baseline66_ms":old,"candidate67_ms":new,"baseline_p50":pct(&old,50),"candidate_p50":pct(&new,50),
                "baseline_p95":pct(&old,95),"candidate_p95":pct(&new,95),"shadow_visits":v.visits,"buffer_bytes":v.owned_bytes()}));
        }
        let result = serde_json::json!({"status":"PASS","scope":"visibility update + terrain multiply + meaningful-object/emissive drawing. Baseline uses unmasked66 anchor path; new costs include NEW full-screen shadows. Not full frame/GPU/phone/FPS. Same current Paint implementation both sides, not frozen entire66renderer.","frames_per_sample":12,"paired_samples":11,"rows":rows});
        std::fs::write(
            std::env::var("EMBERFIELD_VIEW67_CPU").unwrap(),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
    }
    fn ppm(path: &std::path::Path, bytes: &[u8]) {
        let mut out = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
        for c in bytes.chunks_exact(4) {
            out.extend_from_slice(&c[..3]);
        }
        std::fs::write(path, out).unwrap();
    }
    #[test]
    #[ignore = "deterministic real raster function captures, NOT window/physical gameplay"]
    fn visibility67_raster_sequence() {
        let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_VIEW67_FRAMES").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(420.5, 512.5);
        g.world.seals = [V2::new(20., 20.); 3];
        g.world.exit = V2::new(20., 20.);
        g.world.benches.clear();
        g.offers.clear();
        g.world.caches.truncate(1);
        g.world.caches[0].pos = V2::new(500.5, 500.5);
        g.world.caches[0].taken = false;
        g.foes.truncate(1);
        g.foes[0].pos = V2::new(482.5, 500.5);
        g.foes[0].origin = g.foes[0].pos;
        g.foes[0].warning = 0.4;
        g.foes[0].locked_aim = V2::new(-1., 0.);
        g.foes[0].coating.wet = 2.;
        g.field.rect(280, 529, 410, 8, Matter::Rock);
        g.field.rect(450, 498, 4, 31, Matter::Rock);
        let origin = (300, 398);
        let cam = V2::new(
            (origin.0 + WIDTH as i32 / 2) as f32,
            (origin.1 + HEIGHT as i32 / 2) as f32,
        );
        let mut v = Vision::default();
        let mut cache = DrawCache::default();
        let mut records = vec![];
        // Lift the observer past a finite corner. Same real renderer functions;
        // fixture positions are assigned for deterministic visual sampling only.
        let stages = [
            (520.5, 0.5, "covered"),
            (506.5, 0.016667, "first-peek"),
            (506.5, 0.033333, "peek-50ms"),
            (506.5, 0.05, "peek-100ms"),
            (498.5, 0.016667, "higher-peek"),
            (480.5, 0.12, "clear"),
            (520.5, 0.016667, "return-to-cover"),
        ];
        for (i, (y, seconds, name)) in stages.into_iter().enumerate() {
            g.pos.y = y;
            let before = g.field.cells.clone();
            let steps = (seconds * 120_f32).round().max(1.) as usize;
            for _ in 0..steps {
                v.update(&g, origin, seconds / steps as f32);
            }
            let mut bytes = vec![0; N * 4];
            let mut lighting = lighting67::Lighting::default();
            lighting.prepare(&g, g.pos, origin, &v);
            draw_terrain_lit(&g, cam, &mut bytes, &mut cache, Some(&lighting));
            v.shade_terrain(&mut bytes);
            let mut p = Paint::new(&mut bytes);
            p.visibility = Some(&v.alpha);
            art52::emissives(&mut p, &g, origin.0, origin.1);
            view66::draw(&mut p, &g, origin.0, origin.1);
            p.visibility = None;
            let (hx, hy) = (
                g.pos.x.round() as i32 - origin.0,
                g.pos.y.round() as i32 - origin.1,
            );
            p.sprite_tint(
                (hx - 8, hy - 14),
                (16, 24),
                &look57::HERO[..1536],
                false,
                None,
            );
            let file = format!("{i:02}-{name}.ppm");
            ppm(&dir.join(&file), &bytes);
            assert_eq!(g.field.cells, before);
            records.push(serde_json::json!({"file":file,"stage":name,"hero":[g.pos.x,g.pos.y],"seconds_advanced":seconds,
                "foe_center_alpha":v.alpha[v.index(483,501).unwrap()],"visits":v.visits}));
        }
        let result = serde_json::json!({"scope":"deterministic prepared renderer sequence, directly calls production terrain/mask/sprites. Assigned observer positions; NOT real-input client/Android/gameplay proof.","frames":records});
        std::fs::write(
            dir.join("sequence.json"),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
    }
}
