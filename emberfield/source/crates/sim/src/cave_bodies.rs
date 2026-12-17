//! Bounded line-segment rigid bodies. Finite mass/inertia, Coulomb-like contact
//! friction, restitution, liquid buoyancy/drag and sleep. Not body-body physics.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Wood,
    Bone,
    Frond,
}
#[derive(Clone, Debug)]
pub struct Branch {
    pub pos: V2,
    pub vel: V2,
    pub angle: f32,
    pub spin: f32,
    pub length: f32,
    pub heat: f32,
    pub life: u16,
    pub variant: u32,
    pub kind: BodyKind,
    pub rest: u16,
    pub fuel: f32,
    /// Source flora species for organic falling pieces, so the cut-off part
    /// stays the same plant it was severed from.
    pub species: u8,
    pub ancient: bool,
    pub crown: bool,
    pub sprouted: bool,
}
impl Branch {
    pub fn new(a: V2, b: V2, velocity: V2, variant: u32, kind: BodyKind) -> Self {
        let d = b - a;
        Self {
            pos: (a + b) * 0.5,
            vel: velocity,
            angle: d.x.atan2(-d.y),
            spin: velocity.x.signum() * 1.2,
            length: d.length().clamp(1., 80.),
            heat: 0.,
            life: 0,
            variant,
            kind,
            rest: 0,
            fuel: 1.,
            species: 0,
            ancient: false,
            crown: false,
            sprouted: false,
        }
    }
    pub fn point(&self, t: f32) -> V2 {
        self.pos + V2::new(self.angle.sin(), -self.angle.cos()) * (self.length * (t - 0.5))
    }
    pub fn density(&self) -> f32 {
        match self.kind {
            BodyKind::Wood => 0.55,
            BodyKind::Frond => 0.38,
            BodyKind::Bone => 1.65,
        }
    }
    pub fn mass(&self) -> f32 {
        self.density() * self.length.max(1.)
    }
    pub fn blocked(&self, f: &Field) -> Option<(V2, f32)> {
        let n = (self.length * 2.).ceil() as usize;
        for k in 0..=n {
            let t = k as f32 / n.max(1) as f32;
            let at = self.point(t);
            if f.get(at.x.floor() as i32, at.y.floor() as i32).solid() {
                return Some((at, t));
            }
        }
        None
    }
    pub fn supported(&self, f: &Field) -> bool {
        (0..=8).any(|k| {
            let at = self.point(k as f32 / 8.);
            f.get(at.x.floor() as i32, (at.y + 1.).floor() as i32)
                .solid()
        })
    }
    pub fn impulse(&mut self, at: V2, force: V2) {
        let m = self.mass();
        let r = at - self.pos;
        let inertia = (m * self.length * self.length / 12.).max(0.2);
        self.vel += force * (1. / m);
        self.spin += (r.x * force.y - r.y * force.x) / inertia;
        self.vel.x = self.vel.x.clamp(-100., 100.);
        self.vel.y = self.vel.y.clamp(-130., 130.);
        self.spin = self.spin.clamp(-8., 8.);
        self.rest = 0;
    }
    /// true when consumed/settled as field Wood, false for persistent sleeping Bone.
    pub fn tick(&mut self, f: &mut Field, hero: V2, hero_velocity: V2, tick: u32) -> bool {
        let prior_rest = self.rest;
        let support = self.supported(f);
        if self.rest >= 45 && support {
            if self.kind == BodyKind::Bone
                && (hero - self.pos).length_sq() < 12_f32.powi(2)
                && hero_velocity.x.abs() > 15.
            {
                self.impulse(hero, V2::new(hero_velocity.x * 0.4, -12.));
            } else {
                return false;
            }
        }
        if !support {
            self.rest = 0;
        }
        self.life = self.life.saturating_add(1);
        let mut submerged = 0.;
        let mut thermal = 0.;
        let mut center = V2::ZERO;
        for k in 0..=8 {
            let at = self.point(k as f32 / 8.);
            let (x, y) = (at.x as i32, at.y as i32);
            if f.get(x, y).liquid() {
                submerged += 1.;
                center += at;
            }
            thermal += f.heat_at(x, y) as f32 / 9.;
        }
        let fraction = submerged / 9.;
        self.vel.y += (145. * (1. - fraction / self.density())) * STEP;
        let drag = 1. - fraction * 0.11;
        self.vel = self.vel * drag;
        self.spin *= 1. - fraction * 0.08;
        if submerged > 0. {
            let arm = center * (1. / submerged) - self.pos;
            self.spin += (-arm.x * fraction * 5.) * STEP;
        }
        self.heat += (thermal - self.heat) * 0.07;
        if fraction > 0.2 {
            self.heat = (self.heat - 35. * fraction).max(0.);
        }
        if matches!(self.kind, BodyKind::Wood | BodyKind::Frond)
            && self.heat > 310.
            && fraction < 0.2
        {
            self.heat = self.heat.max(500.);
            self.fuel = (self.fuel - 0.009).max(0.);
            let at = self.point(0.6);
            if tick.is_multiple_of(9) && f.get(at.x as i32, at.y as i32) == Matter::Air {
                f.put(at.x as i32, at.y as i32, Matter::Fire);
            }
            if self.fuel == 0. {
                return true;
            }
        }
        self.vel.x = self.vel.x.clamp(-100., 100.);
        self.vel.y = self.vel.y.clamp(-130., 130.);
        self.spin = self.spin.clamp(-8., 8.);
        let steps = ((self.vel.length() + self.spin.abs() * self.length * 0.5) * STEP / 0.32)
            .ceil()
            .clamp(1., 128.) as usize;
        let dt = STEP / steps as f32;
        let mut contact_this_tick = false;
        for _ in 0..steps {
            let prev = self.clone();
            self.pos += self.vel * dt;
            self.angle += self.spin * dt;
            if let Some((_, t)) = self.blocked(f) {
                let pivot = prev.point(t);
                self.pos = prev.pos;
                self.angle = prev.angle;
                // Derive a conservative axis normal from separate translation probes.
                self.pos.x += prev.vel.x * dt;
                let hit_x = self.blocked(f).is_some();
                self.pos = prev.pos;
                let normal = if hit_x {
                    V2::new(-prev.vel.x.signum(), 0.)
                } else {
                    V2::new(0., if prev.vel.y >= 0. { -1. } else { 1. })
                };
                let arm = pivot - self.pos;
                let relative = self.vel + V2::new(-self.spin * arm.y, self.spin * arm.x);
                let vn = relative.x * normal.x + relative.y * normal.y;
                if vn < 0. {
                    let m = self.mass();
                    let inertia = (m * self.length * self.length / 12.).max(0.2);
                    let cross = arm.x * normal.y - arm.y * normal.x;
                    let e = if fraction > 0.1 {
                        0.04
                    } else if self.kind == BodyKind::Bone {
                        0.22
                    } else {
                        0.12
                    };
                    let j = -(1. + e) * vn / (1. / m + cross * cross / inertia);
                    self.impulse(pivot, normal * j);
                    let tangent = V2::new(-normal.y, normal.x);
                    let vt = relative.x * tangent.x + relative.y * tangent.y;
                    let ct = arm.x * tangent.y - arm.y * tangent.x;
                    let friction = if matches!(self.kind, BodyKind::Wood | BodyKind::Frond) {
                        0.65
                    } else {
                        0.42
                    };
                    let jt =
                        (-vt / (1. / m + ct * ct / inertia)).clamp(-j * friction, j * friction);
                    self.impulse(pivot, tangent * jt);
                }
                // Small valid contact-pivot rotation permits toppling, not centre clipping.
                let da = self.spin * dt;
                let arm = self.pos - pivot;
                self.pos = pivot
                    + V2::new(
                        arm.x * da.cos() - arm.y * da.sin(),
                        arm.x * da.sin() + arm.y * da.cos(),
                    );
                self.angle += da;
                if self.blocked(f).is_some() {
                    self.pos = prev.pos;
                    self.angle = prev.angle;
                    self.spin *= 0.6;
                }
                self.spin *= 0.98;
                contact_this_tick = true;
            }
        }
        // Resolve the support manifold, not only the first colliding endpoint.
        // Otherwise a nearly horizontal rod can keep hidden downward velocity
        // while its proposed position is rolled back every frame forever.
        if contact_this_tick {
            for _ in 0..6 {
                for k in 0..=8 {
                    let at = self.point(k as f32 / 8.);
                    if !f
                        .get(at.x.floor() as i32, (at.y + 0.35).floor() as i32)
                        .solid()
                    {
                        continue;
                    }
                    let arm = at - self.pos;
                    let down = self.vel.y + self.spin * arm.x;
                    if down > 0. {
                        let m = self.mass();
                        let inertia = (m * self.length * self.length / 12.).max(0.2);
                        let impulse = down / (1. / m + arm.x * arm.x / inertia);
                        self.impulse(at, V2::new(0., -impulse));
                    }
                }
            }
        }
        if contact_this_tick
            && self.vel.length_sq() + self.spin * self.spin * self.length * self.length / 12. < 9.
        {
            self.rest = prior_rest.saturating_add(1);
        } else {
            self.rest = 0;
        }
        // No timeout-based mid-air solidification. The body must actually sleep.
        if self.rest >= 45 {
            self.vel = V2::ZERO;
            self.spin = 0.;
            if self.kind == BodyKind::Wood {
                // Frond pieces keep lying as loose organic bodies; only wood
                // bedded into the field becomes permanent Matter::Wood.
                for k in 0..=self.length.ceil() as usize {
                    let at = self.point(k as f32 / self.length.ceil().max(1.));
                    let (x, y) = (at.x.floor() as i32, at.y.floor() as i32);
                    if f.get(x, y) == Matter::Air {
                        f.put(x, y, Matter::Wood);
                        f.add_heat(x, y, self.heat.min(900.) as u16);
                    }
                }
                return true;
            }
        }
        false
    }
}
#[cfg(test)]
#[path = "cave_bodies_tests.rs"]
mod tests;
