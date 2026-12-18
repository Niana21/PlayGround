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
    /// Keep the four established probes as the dense-fire fast path, then
    /// inspect the remaining exact cell rows. A sparse physical flame must not
    /// disappear merely because it moved to another phase of an8pxbucket.
    fn hot_source(g: &Cave, v: &view67::Vision, bx: i32, by: i32) -> Option<V2> {
        let preferred = [(2, 2), (6, 2), (2, 6), (6, 6)]
            .into_iter()
            .find_map(|(dx, dy)| {
                let (x, y) = (bx * 8 + dx, by * 8 + dy);
                g.field
                    .hot(x, y)
                    .then(|| V2::new(x as f32 + 0.5, y as f32 + 0.5))
                    .and_then(|at| Self::exposed_source(g, v, at))
            });
        if preferred.is_some() {
            return preferred;
        }
        let x0 = (bx * 8).max(0);
        let x1 = (bx * 8 + 8).min(cave::W as i32);
        if x0 >= x1 {
            return None;
        }
        for y in (by * 8).max(0)..(by * 8 + 8).min(cave::H as i32) {
            let from = y as usize * cave::W + x0 as usize;
            for (dx, c) in g.field.cells[from..from + (x1 - x0) as usize]
                .iter()
                .enumerate()
            {
                if (c.mat == Matter::Fire
                    || matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
                    && let Some(at) = Self::exposed_source(
                        g,
                        v,
                        V2::new((x0 + dx as i32) as f32 + 0.5, y as f32 + 0.5),
                    )
                {
                    return Some(at);
                }
            }
        }
        None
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
        // World-locked8x8buckets, exact sparse-fire fallback after4fast probes.
        // At most one emitter per bucket; nearest12win, independent of camera scan.
        for by in origin.1.div_euclid(8)..=(origin.1 + HEIGHT as i32 - 1).div_euclid(8) {
            for bx in origin.0.div_euclid(8)..=(origin.0 + WIDTH as i32 - 1).div_euclid(8) {
                let at = Self::hot_source(g, v, bx, by);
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

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> (Cave, view67::Vision, Lighting) {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100.5, 506.5);
        g.shots.clear();
        let mut v = view67::Vision::default();
        v.update_at(&g, g.pos, (0, 400), 0.1);
        (g, v, Lighting::default())
    }
    fn shot(pos: V2, kind: u8, hostile: bool) -> cave::Shot {
        cave::Shot {
            pos,
            vel: V2::new(1., 0.),
            kind,
            hostile,
            life: 1.,
            damage: 9.,
            bounced: 0,
            flight: Default::default(),
            hit_mask: 0,
        }
    }
    fn idx(x: usize, y: usize) -> usize {
        (y - 400) * WIDTH + x
    }
    #[test]
    fn physical_fire_and_projectile_light_stop_at_first_wall_face() {
        let (mut g, mut v, mut l) = scene();
        g.field.rect(130, 490, 8, 8, Matter::Fire);
        g.field.rect(142, 400, 1, 215, Matter::Rock);
        v.update_at(&g, g.pos, (0, 400), 0.1);
        l.prepare(&g, g.pos, (0, 400), &v);
        assert!(l.warm[idx(138, 494)] > 0);
        assert_eq!(l.warm[idx(148, 494)], 0);
        assert!(l.hero[idx(140, 494)] > 0);
        assert_eq!(l.hero[idx(148, 494)], 0);
    }
    #[test]
    fn concealed_fire_and_projectiles_cannot_reveal_their_position() {
        let (mut g, mut v, mut l) = scene();
        g.field.rect(120, 400, 1, 215, Matter::Rock);
        g.field.rect(130, 490, 8, 8, Matter::Fire);
        g.shots.push(shot(V2::new(130.5, 500.5), 1, true));
        v.update_at(&g, g.pos, (0, 400), 0.1);
        l.prepare(&g, g.pos, (0, 400), &v);
        assert_eq!(l.sources, 0);
        assert!(l.warm.iter().chain(&l.cool).all(|x| *x == 0));
    }
    #[test]
    fn moving_light_is_temporary_and_does_not_edit_cells_or_damage() {
        let (mut g, v, mut l) = scene();
        g.shots.push(shot(V2::new(130.5, 500.5), 0, false));
        let before = g.field.cells.clone();
        l.prepare(&g, g.pos, (0, 400), &v);
        assert!(l.cool[idx(135, 500)] > 0);
        g.shots.clear();
        l.prepare(&g, g.pos, (0, 400), &v);
        assert!(l.cool.iter().all(|x| *x == 0));
        assert_eq!(g.field.cells, before);
        assert_eq!(g.hp, 100.);
    }
    #[test]
    fn source_budget_and_buffers_are_fixed_even_with_many_fires_and_shots() {
        let (mut g, mut v, mut l) = scene();
        g.field.rect(50, 450, 250, 100, Matter::Fire);
        for i in 0..80 {
            g.shots.push(shot(V2::new(110. + i as f32, 490.), 0, true));
        }
        v.update_at(&g, g.pos, (0, 400), 0.1);
        let bytes = l.owned_bytes();
        l.prepare(&g, g.pos, (0, 400), &v);
        assert_eq!(l.sources, CAP);
        assert!(l.visits <= CAP * 8 * 61 * 61);
        assert!(bytes < 400 * 1024);
        assert_eq!(bytes, l.owned_bytes());
        assert_eq!(l.emitters[HOT_CAP..].iter().flatten().count(), SHOT_CAP);
    }
    #[test]
    fn light_attenuates_without_additive_blowout_and_camera_does_not_reselect_hotspots() {
        let (mut g, mut v, mut l) = scene();
        g.field.rect(130, 490, 8, 8, Matter::Fire);
        v.update_at(&g, g.pos, (0, 400), 0.1);
        l.prepare(&g, g.pos, (0, 400), &v);
        let a = l.warm[idx(134, 494)];
        let b = l.warm[idx(150, 494)];
        assert!(a > b && b > 0);
        let spots = l.emitters.map(|e| e.map(|e| (e.at.x, e.at.y)));
        v.update_at(&g, g.pos, (1, 400), 0.1);
        l.prepare(&g, g.pos, (1, 400), &v);
        assert_eq!(spots, l.emitters.map(|e| e.map(|e| (e.at.x, e.at.y))));
    }
}

#[cfg(test)]
mod visual_audit {
    use super::*;
    #[test]
    #[ignore = "prepared production raster snapshots, not real-input gameplay"]
    fn lighting67_raster_sequence() {
        let dir = std::path::PathBuf::from(std::env::var("EMBERFIELD_LIGHT67_FRAMES").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.pos = V2::new(100.5, 516.5);
        g.flora = Default::default();
        g.offers.clear();
        g.world.benches.clear();
        g.world.caches.clear();
        g.world.exit = V2::new(1000., 1000.);
        g.relics = [true; 3];
        g.foes.truncate(1);
        g.foes[0].pos = V2::new(188.5, 513.5);
        g.foes[0].origin = g.foes[0].pos;
        g.foes[0].warning = 0.4;
        g.foes[0].locked_aim = V2::new(-1., 0.);
        g.shots.clear();
        g.motes.clear();
        g.feedback.cues.clear();
        g.field.rect(10, 525, 360, 8, Matter::Rock);
        g.field.rect(130, 490, 8, 8, Matter::Fire);
        let origin = (0, 400);
        let cam = V2::new(WIDTH as f32 / 2., 400. + HEIGHT as f32 / 2.);
        let mut v = view67::Vision::default();
        let mut l = Lighting::default();
        let mut cache = DrawCache::default();
        let mut frames = vec![];
        for (stage, name) in ["open-fire", "wall-fire", "opened-gap", "no-fire"]
            .into_iter()
            .enumerate()
        {
            if stage == 1 {
                g.field.rect(160, 450, 3, 75, Matter::Rock);
            }
            if stage == 2 {
                g.field.rect(160, 480, 3, 40, Matter::Air);
            }
            if stage == 3 {
                g.field.rect(130, 490, 8, 8, Matter::Air);
            }
            for _ in 0..30 {
                v.update_at(&g, g.pos, origin, 1. / 60.);
            }
            l.prepare(&g, g.pos, origin, &v);
            let mut bytes = vec![0; WIDTH * HEIGHT * 4];
            draw_terrain_lit(&g, cam, &mut bytes, &mut cache, Some(&l));
            v.shade_terrain(&mut bytes);
            let mut p = Paint::new(&mut bytes);
            p.visibility = Some(&v.alpha);
            art52::emissives(&mut p, &g, origin.0, origin.1);
            view66::draw(&mut p, &g, origin.0, origin.1);
            p.visibility = None;
            p.sprite_tint(
                (
                    g.pos.x.round() as i32 - 8,
                    g.pos.y.round() as i32 - 400 - 14,
                ),
                (16, 24),
                &look57::HERO[..1536],
                false,
                None,
            );
            let file = format!("light-{stage}-{name}.ppm");
            let mut out = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();
            for c in bytes.chunks_exact(4) {
                out.extend_from_slice(&c[..3]);
            }
            std::fs::write(dir.join(&file), out).unwrap();
            let across = l.warm[(500 - 400) * WIDTH + 170];
            if stage == 1 {
                assert_eq!(across, 0);
            }
            if stage == 3 {
                assert_eq!(l.sources, 0);
            }
            frames.push(serde_json::json!({"file":file,"stage":name,"sources":l.sources,"light_visits":l.visits,"warm_across_wall":across}));
        }
        std::fs::write(dir.join("lighting-sequence.json"),serde_json::to_vec_pretty(&serde_json::json!({"scope":"Prepared finite scene, direct production occlusion/lighting/terrain/object raster. Field wall/window/fire assigned between snapshots; NOT gameplay/phone/FPS.","frames":frames})).unwrap()).unwrap();
    }
}

#[cfg(test)]
#[path = "cavern_light71_tests.rs"]
mod tests71;
