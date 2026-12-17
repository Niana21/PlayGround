//! Soil-rooted finite flora. Fixed-step springs, thermal metabolism and swept
//! falling segments, not Box2D or per-pixel arbitrary rigid bodies.
use super::*;
pub const PLANT_CAP: usize = 1100;
pub const DEBRIS_CAP: usize = 192;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Grass,
    Fern,
    Bush,
    Reed,
    Fungus,
    Tree,
}
#[derive(Clone, Debug)]
pub struct Plant {
    pub form: habitat::Form,
    pub ancient: bool,
    pub root: V2,
    pub species: Species,
    pub variant: u32,
    pub height: f32,
    pub growth: f32,
    pub bend: f32,
    pub speed: f32,
    pub heat: f32,
    pub moisture: f32,
    pub fuel: f32,
    pub alive: bool,
    pub burning: bool,
    pub cut: bool,
    pub lost_limbs: u32,
}
impl Plant {
    pub fn new(root: V2, species: Species, variant: u32) -> Self {
        let height = match species {
            Species::Grass => 6.,
            Species::Fern => 11.,
            Species::Bush => 15.,
            Species::Reed => 19.,
            Species::Fungus => 10.,
            Species::Tree => 30.,
        } + (variant % 9) as f32;
        Self {
            form: habitat::Form::Fissure,
            ancient: false,
            root,
            species,
            variant,
            height,
            growth: 0.35 + (variant % 65) as f32 / 100.,
            bend: 0.,
            speed: 0.,
            heat: 0.,
            moisture: 0.45,
            fuel: 1.,
            alive: true,
            burning: false,
            cut: false,
            lost_limbs: 0,
        }
    }
    pub fn length(&self) -> f32 {
        self.height * self.growth
    }
    pub fn point(&self, t: f32) -> V2 {
        self.root
            + V2::new(
                (self.bend
                    + ((self.variant >> 9) % 101) as f32 / if self.ancient { 1300. } else { 210. }
                    - if self.ancient { 0.038 } else { 0.238 })
                    * self.length()
                    * t
                    * t
                    + ((self.variant >> 18) % 7) as f32 * 0.14 * (t * 6.).sin() * t,
                -self.length() * t * (1. - self.bend.abs() * 0.18),
            )
    }
    pub fn limb_count(&self) -> u32 {
        match self.species {
            Species::Grass => 4 + (self.variant >> 7) % 5,
            Species::Fern => 6 + (self.variant >> 12) % 7,
            Species::Bush => 5 + (self.variant >> 10) % 7,
            Species::Reed => 3 + (self.variant >> 7) % 3,
            Species::Fungus => 1 + (self.variant >> 14) % 3,
            Species::Tree => 5 + (self.variant >> 12) % 8,
        }
    }
    /// Stable individual architecture, shared by collision and drawing.
    pub fn limb(&self, k: u32) -> Option<(V2, V2)> {
        if self.cut || k >= self.limb_count() || self.lost_limbs & (1 << k) != 0 {
            return None;
        }
        let v = hash(self.variant ^ k.wrapping_mul(7919));
        let u = k as f32 / self.limb_count().max(1) as f32;
        let side = if v & 1 == 0 { -1. } else { 1. };
        let width = (0.6 + (v % 101) as f32 / 100.) * self.growth;
        let (t, span, rise) = match self.species {
            Species::Grass => (
                0.05 + u * 0.15,
                side * (2. + (v % 5) as f32) * width,
                -self.length() * (0.35 + (v % 55) as f32 / 100.),
            ),
            Species::Reed => (
                0.12 + u * 0.65,
                side * (4. + (v % 4) as f32) * width,
                -3. - u * 2.,
            ),
            Species::Fern => (0.2 + u * 0.7, side * (1. - u * 0.7) * 8. * width, -2. - u),
            Species::Fungus => (
                0.05,
                side * (k as f32) * 4. * self.growth,
                -self.length() * (0.55 + (v % 44) as f32 / 100.),
            ),
            Species::Bush => (
                0.15 + u * 0.5,
                side * (3. + (v % 9) as f32) * width,
                -(3. + (v % 6) as f32) * self.growth,
            ),
            Species::Tree => {
                let form = (self.variant >> 4) % 4;
                let span = match form {
                    0 => (1. - u * 0.65) * 12.,
                    1 => (u * std::f32::consts::PI).sin() * 13. + 2.,
                    2 => 5. + (v % 7) as f32,
                    _ => 4. + u * 8.,
                };
                (
                    0.28 + u * 0.65,
                    side * span * width,
                    if form == 2 {
                        2. + u * 2.
                    } else {
                        -3. - (v % 5) as f32
                    },
                )
            }
        };
        let (span, rise) = if self.ancient {
            (span * 1.4, rise * 2.)
        } else {
            (span, rise)
        };
        let start = self.point(t);
        Some((start, start + V2::new(span, rise)))
    }
}
pub use super::bodies::{BodyKind, Branch};
#[derive(Clone, Debug, Default)]
pub struct Flora {
    pub environment_seed: u32,
    pub colonies: Vec<habitat::Colony>,
    pub plants: Vec<Plant>,
    pub branches: Vec<Branch>,
    pub remnants: Vec<crate::cave_world::nature::ruins::Remnant>,
}
impl Flora {
    pub fn seed(f: &Field, seed: u32) -> Self {
        let mut a = Self {
            environment_seed: seed,
            colonies: habitat::colonies(f, seed),
            ..Self::default()
        };
        // Enumerate actual post-carve soil surfaces, not ideal room outlines.
        // Coherent fertility patches avoid a repeated sprite at every tile.
        for y in 12..H as i32 - 12 {
            for x in (12..W as i32 - 12).step_by(4) {
                if a.plants.len() == PLANT_CAP {
                    return a;
                }
                if f.get(x, y) != Matter::Soil || f.get(x, y - 1) != Matter::Air {
                    continue;
                }
                let v = hash(seed ^ (x as u32).wrapping_mul(317) ^ (y as u32).wrapping_mul(1267));
                if !habitat::viable(f, seed, x, y) || v % 100 > 43 {
                    continue;
                }
                let form = habitat::form_at(f, seed, x, y);
                let wet = habitat::damp(f, x, y);
                let species = if form == habitat::Form::Fissure {
                    match (v >> 8) % 12 {
                        0..=2 => Species::Grass,
                        3..=4 => Species::Fern,
                        5 => Species::Bush,
                        6 => Species::Reed,
                        7..=9 => Species::Fungus,
                        _ => Species::Tree,
                    }
                } else {
                    match (v >> 8) % 16 {
                        0..=1 => Species::Grass,
                        2..=3 => Species::Fern,
                        4..=5 => Species::Bush,
                        6 if wet => Species::Reed,
                        7..=12 => Species::Fungus,
                        13 if wet => Species::Tree,
                        _ => Species::Fungus,
                    }
                };
                let mut p = Plant::new(V2::new(x as f32, y as f32), species, v);
                p.form = form;
                p.moisture = if wet { 0.8 } else { 0.4 };
                if form != habitat::Form::Fissure {
                    p.height *= match species {
                        Species::Grass => 0.45,
                        Species::Bush => 0.75,
                        Species::Tree => 1.6,
                        _ => 0.85,
                    };
                }
                let tall = p.height as i32;
                let growth = p.growth;
                p.growth = 1.;
                let obstructed = (1..=p.height.ceil() as i32 * 2).any(|k| {
                    let at = p.point(k as f32 / (p.height.ceil() * 2.));
                    f.get(at.x.floor() as i32, at.y.floor() as i32).solid()
                });
                p.growth = growth;
                if obstructed || (1..=tall).any(|dy| f.get(x, y - dy).solid()) {
                    continue;
                }
                if species == Species::Tree
                    && a.plants.iter().any(|q| {
                        q.species == Species::Tree && (q.root - p.root).length_sq() < 25_f32.powi(2)
                    })
                {
                    continue;
                }
                a.plants.push(p);
            }
        }
        a
    }
    fn sever(&mut self, i: usize, t: f32, impulse: f32) {
        let p = &mut self.plants[i];
        if !p.alive {
            return;
        }
        // Every species is cut at the impact point: the upper part falls as
        // physical bodies of the SAME plant (frond flesh for soft flora, wood
        // only for trunks), and a living stump stays rooted below the cut.
        let piece_len = p.length() * (1. - t);
        if self.branches.len() < DEBRIS_CAP && p.fuel > 0. && piece_len > 3. {
            let ancient = p.ancient;
            let kind = if p.species == Species::Tree {
                BodyKind::Wood
            } else {
                BodyKind::Frond
            };
            let span = if ancient {
                36.
            } else if p.species == Species::Tree {
                24.
            } else {
                9.
            };
            let pieces = ((piece_len / span).ceil() as usize).max(1);
            if self.branches.len() + pieces <= DEBRIS_CAP {
                for j in 0..pieces {
                    let a = t + (1. - t) * j as f32 / pieces as f32;
                    let b = t + (1. - t) * (j + 1) as f32 / pieces as f32;
                    let mut body = Branch::new(
                        p.point(a),
                        p.point(b),
                        V2::new(impulse.clamp(-90., 90.), -12.),
                        p.variant ^ (j as u32),
                        kind,
                    );
                    body.heat = p.heat;
                    body.fuel = p.fuel;
                    body.species = p.species as u8;
                    body.ancient = ancient;
                    body.crown = ancient && j + 1 == pieces;
                    self.branches.push(body);
                }
                p.cut = true;
                p.lost_limbs = u32::MAX;
                // The stump must end exactly at the cut: length was
                // height*growth, so height alone cannot carry the fraction.
                p.height = p.length() * t;
                p.growth = 1.;
                p.bend = 0.;
                p.speed = 0.;
                let stump = if p.species == Species::Tree { 3. } else { 1.5 };
                if p.height < stump {
                    p.alive = false;
                }
                return;
            }
        }
        p.alive = false;
    }
    /// Called for each <=0.4-cell projectile substep AFTER terrain occlusion.
    pub fn hit(&mut self, at: V2, hot: bool, impulse: f32) -> bool {
        if self.hit_remnants(at, impulse) {
            return true;
        }
        if let Some(b) = self
            .branches
            .iter_mut()
            .find(|b| (0..=12).any(|k| (b.point(k as f32 / 12.) - at).length_sq() < 4.))
        {
            b.impulse(at, V2::new(impulse * 3., -8.));
            if hot {
                b.heat += 360.;
            }
            return true;
        }
        let found = self.plants.iter().enumerate().find_map(|(i, p)| {
            if !p.alive || (p.root - at).length_sq() > (p.length() + 8.).powi(2) {
                return None;
            }
            let steps = (p.length() * 1.5).ceil().clamp(12., 512.) as u32;
            (1..=steps)
                .find(|k| (p.point(*k as f32 / steps as f32) - at).length_sq() < 5.)
                .map(|k| (i, k as f32 / steps as f32))
        });
        if let Some((i, t)) = found {
            if hot {
                self.plants[i].heat += 360.;
            }
            if !hot || self.plants[i].species == Species::Tree {
                self.sever(i, t, impulse);
            }
            true
        } else {
            for i in 0..self.plants.len() {
                let p = &self.plants[i];
                if !p.alive || (p.root - at).length_sq() > (p.length() + 24.).powi(2) {
                    continue;
                }
                for k in 0..p.limb_count() {
                    if let Some((a, b)) = p.limb(k)
                        && (0..=8).any(|j| (a + (b - a) * (j as f32 / 8.) - at).length_sq() < 2.)
                    {
                        self.plants[i].lost_limbs |= 1 << k;
                        if hot {
                            self.plants[i].heat += 300.;
                        }
                        if self.plants[i].species == Species::Tree
                            && self.branches.len() < DEBRIS_CAP
                        {
                            self.branches.push(Branch::new(
                                a,
                                b,
                                V2::new(impulse * 0.5, -7.),
                                self.plants[i].variant ^ k,
                                BodyKind::Wood,
                            ));
                        }
                        return true;
                    }
                }
            }
            false
        }
    }
    /// Immutable pre-impact exposure supplied by the same blast map as actors.
    pub fn blast(&mut self, center: V2, hot: bool, exposure: impl Fn(V2) -> u16) {
        self.blast_remnants(center, &exposure);
        for b in &mut self.branches {
            let energy = exposure(b.pos);
            if energy > 0 {
                let direction = (b.pos - center).normalized();
                b.impulse(b.pos, direction * (energy as f32 * 2.));
                if hot {
                    b.heat += energy as f32 * 4.;
                }
            }
        }
        for i in 0..self.plants.len() {
            if !self.plants[i].alive {
                continue;
            }
            let mut cut = None;
            for k in 1..=12 {
                let t = k as f32 / 12.;
                let at = self.plants[i].point(t);
                let energy = exposure(at);
                if energy > 0 {
                    if hot {
                        self.plants[i].heat += energy as f32 * 5.;
                    }
                    if energy >= 4
                        && (!hot || self.plants[i].species == Species::Tree || energy >= 128)
                    {
                        cut = Some(t);
                        break;
                    }
                }
            }
            if let Some(t) = cut {
                let impulse = (self.plants[i].root.x - center.x).signum() * 32.;
                self.sever(i, t, impulse);
            }
        }
    }
    fn loose_bone(&mut self, r: usize, k: usize, velocity: V2) -> bool {
        if self.branches.len() >= DEBRIS_CAP || self.remnants[r].bones[k].loose {
            return false;
        }
        let rem = &mut self.remnants[r];
        let bone = &mut rem.bones[k];
        bone.loose = true;
        self.branches.push(Branch::new(
            bone.a,
            bone.b,
            velocity,
            rem.variant ^ k as u32,
            BodyKind::Bone,
        ));
        true
    }
    fn hit_remnants(&mut self, at: V2, impulse: f32) -> bool {
        for r in 0..self.remnants.len() {
            if (self.remnants[r].root - at).length_sq() > 70_f32.powi(2) {
                continue;
            }
            for k in 0..self.remnants[r].bones.len() {
                let b = &self.remnants[r].bones[k];
                if !b.loose
                    && (0..=8).any(|j| (b.a + (b.b - b.a) * (j as f32 / 8.) - at).length_sq() < 3.)
                {
                    return self.loose_bone(r, k, V2::new(impulse * 0.5, -16.));
                }
            }
        }
        false
    }
    fn blast_remnants(&mut self, center: V2, exposure: &impl Fn(V2) -> u16) {
        for r in 0..self.remnants.len() {
            for k in 0..self.remnants[r].bones.len() {
                let b = &self.remnants[r].bones[k];
                let at = (b.a + b.b) * 0.5;
                let e = exposure(at);
                if e > 0 && !b.loose {
                    let v = (at - center).normalized() * (e as f32 * 0.35).min(75.);
                    self.loose_bone(r, k, v);
                }
            }
        }
    }
    fn release_remnants(&mut self, f: &Field, hero: V2) {
        for r in 0..self.remnants.len() {
            let rem = &self.remnants[r];
            if rem.mine
                || (rem.root - hero).length_sq() > 250_f32.powi(2)
                || f.get(rem.root.x as i32, rem.root.y as i32).solid()
            {
                continue;
            }
            for k in 0..self.remnants[r].bones.len() {
                self.loose_bone(r, k, V2::new(((k % 7) as f32 - 3.) * 2., 0.));
            }
        }
    }
    pub fn tick(&mut self, f: &mut Field, hero: V2, velocity: V2, tick: u32) {
        for i in 0..self.plants.len() {
            let p = &mut self.plants[i];
            if !p.alive || (p.root - hero).length_sq() > 245_f32.powi(2) {
                continue;
            }
            let x = p.root.x as i32;
            let y = p.root.y as i32;
            if f.get(x, y) != Matter::Soil {
                self.sever(i, 0., velocity.x * 0.3 + 8.);
                continue;
            }
            let middle = p.point(0.5);
            let top = p.point(1.);
            let mut wet = false;
            let mut heat = 0;
            for at in [p.root + V2::new(0., -1.), middle, top] {
                let (xx, yy) = (at.x as i32, at.y as i32);
                wet |=
                    (-1..=1).any(|dx| (-1..=1).any(|dy| f.get(xx + dx, yy + dy) == Matter::Water));
                heat = heat.max(f.heat_at(xx, yy));
                if f.get(xx, yy) == Matter::Fire {
                    heat = heat.max(550);
                }
            }
            p.moisture = (p.moisture + if wet { 0.025 } else { -0.00006 }).clamp(0., 1.);
            p.heat += (heat as f32 - p.heat) * 0.08;
            if wet {
                p.heat = (p.heat - 25.).max(0.);
            }
            // Moist, unburied and cool roots develop; dead plants never respawn.
            if p.heat < 100. && !f.get(x, y - 1).solid() && p.moisture > 0.1 {
                let rate = if p.species == Species::Tree {
                    0.00010
                } else {
                    0.00045
                };
                let next = (p.growth + rate * (0.3 + p.moisture)).min(1.);
                let old = p.growth;
                p.growth = next;
                if f.get(p.point(1.).x as i32, p.point(1.).y as i32).solid() {
                    p.growth = old;
                }
            }
            let nearby = (hero.x - p.root.x).abs() < 10.
                && hero.y > p.root.y - p.length() - 7.
                && hero.y < p.root.y + 6.;
            let push = if nearby {
                (velocity.x / 60. + (p.root.x - hero.x) * 0.06).clamp(-1., 1.)
            } else {
                0.
            };
            let wind = ((tick as f32 * 0.035) + (p.variant % 111) as f32).sin() * 0.035;
            p.speed += ((push + wind - p.bend) * 26. - p.speed * 6.) * STEP;
            let limit = if p.ancient { 0.018 } else { 0.85 };
            p.bend = (p.bend + p.speed * STEP).clamp(-limit, limit);
            let ignition = 190. + p.moisture * 170.;
            if wet {
                p.burning = false;
            }
            if p.heat > ignition && !wet {
                p.burning = true;
            }
            if p.burning {
                p.heat = p.heat.max(520.);
                p.fuel = (p.fuel - 0.012).max(0.);
                p.moisture = (p.moisture - 0.016).max(0.);
                // Finite fuel transfers heat/fire/smoke into the cell simulation.
                let at = p.point(0.65);
                let (xx, yy) = (at.x as i32, at.y as i32);
                f.add_heat(x, y, 20);
                if tick.is_multiple_of(6) && f.get(xx, yy) == Matter::Air {
                    f.put(xx, yy, Matter::Fire);
                }
                if p.fuel == 0. {
                    self.sever(i, 0., 6.);
                }
            }
        }
        // Slow deterministic colonisation of NEW exposed soil. Dead root records
        // prevent repeated farming; bounded candidate budget, not a world scan.
        if tick.is_multiple_of(30) && self.plants.len() < PLANT_CAP {
            for k in 0..6 {
                let v = hash(tick.wrapping_mul(931) ^ k ^ hero.x.to_bits());
                let x = hero.x as i32 + (v % 129) as i32 - 64;
                let y0 = hero.y as i32 + ((v >> 9) % 65) as i32 - 32;
                if let Some(y) = (y0..y0 + 8).find(|y| {
                    habitat::viable(f, self.environment_seed, x, *y) && f.heat_at(x, *y) < 90
                }) {
                    let root = V2::new(x as f32, y as f32);
                    if self
                        .plants
                        .iter()
                        .all(|p| (p.root - root).length_sq() > 36.)
                        && (1..10).all(|dy| !f.get(x, y - dy).solid())
                    {
                        let form = habitat::form(self.environment_seed, x, y);
                        let species = if form == habitat::Form::Fissure {
                            Species::Grass
                        } else {
                            Species::Fungus
                        };
                        let mut p = Plant::new(root, species, v);
                        p.form = form;
                        p.growth = 0.10;
                        self.plants.push(p);
                        if self.plants.len() == PLANT_CAP {
                            break;
                        }
                    }
                }
            }
        }
        if tick.is_multiple_of(30) {
            for c in &mut self.colonies {
                if c.alive
                    && (c.root - hero).length_sq() < 280_f32.powi(2)
                    && (!c.supported(f) || f.heat_at(c.root.x as i32, c.root.y as i32) > 450)
                {
                    c.alive = false;
                }
            }
        }
        self.release_remnants(f, hero);
        self.branches.retain_mut(|b| {
            if (b.pos - hero).length_sq() > 280_f32.powi(2) {
                return true;
            }
            !b.tick(f, hero, velocity, tick)
        });
        self.sprout_spores(f, tick);
    }

    /// One living cycle: a resting fungal frond drops spores that sprout one
    /// new small fungus on viable soil. Once per body, never through solids,
    /// and bounded by the global plant cap.
    fn sprout_spores(&mut self, f: &Field, tick: u32) {
        if self.plants.len() >= PLANT_CAP {
            return;
        }
        for b in &mut self.branches {
            if b.sprouted
                || b.kind != BodyKind::Frond
                || b.species != Species::Fungus as u8
                || b.rest < 45
            {
                continue;
            }
            b.sprouted = true;
            let v = hash(b.variant ^ tick.wrapping_mul(6151));
            let x = b.pos.x as i32;
            let Some(y) = (b.pos.y as i32..b.pos.y as i32 + 16)
                .find(|&y| f.get(x, y) == Matter::Soil && f.get(x, y - 1) == Matter::Air)
            else {
                continue;
            };
            let root = V2::new(x as f32, y as f32);
            if self
                .plants
                .iter()
                .any(|p| (p.root - root).length_sq() < 36.)
            {
                continue;
            }
            if (1..10).any(|dy| f.get(x, y - dy).solid()) {
                continue;
            }
            let mut p = Plant::new(root, Species::Fungus, v ^ 0x53504f52);
            p.growth = 0.10;
            p.moisture = 0.8;
            self.plants.push(p);
            if self.plants.len() == PLANT_CAP {
                break;
            }
        }
    }
}
#[cfg(test)]
#[path = "cave_flora_tests.rs"]
mod tests;
