//! Persistent enemy surface states. Not new material mass, pressure or fire spread.
//! Contact samples are read-only and never allocate or change the particle field.
use super::*;
pub const ACTIVE: f32 = 0.01;
/// At least 70% of the body AND head must be in liquid. Surface oil is not enough.
pub fn submerged(f: &Field, p: V2, half_height: i32) -> bool {
    if !p.finite()
        || !f
            .get(
                p.x.floor() as i32,
                (p.y - half_height as f32).floor() as i32,
            )
            .liquid()
    {
        return false;
    }
    let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
    let mut liquid = 0;
    let total = 7 * (half_height * 2 + 1);
    for yy in y - half_height..=y + half_height {
        for xx in x - 3..=x + 3 {
            liquid += i32::from(f.get(xx, yy).liquid());
        }
    }
    liquid * 10 >= total * 7
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coating {
    pub wet: f32,
    pub oil: f32,
    pub blood: f32,
    pub burning: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contact {
    pub submerged: bool,
    pub buried: bool,
    pub risk: u8,
    pub water: bool,
    pub oil: bool,
    pub ignites: bool,
    pub lava: bool,
    pub acid: bool,
    pub sludge: bool,
    pub alcohol: bool,
    pub blood: bool,
}
impl Contact {
    /// Exact actor footprint. A solid burial cannot be used as permission to wash through a wall.
    pub fn body(field: &Field, pos: V2, half_height: i32) -> Self {
        if !pos.finite() || !(1..=12).contains(&half_height) {
            return Self {
                buried: true,
                ..Default::default()
            };
        }
        let (x, y) = (pos.x.floor() as i32, pos.y.floor() as i32);
        let mut out = Self {
            submerged: submerged(field, pos, half_height),
            ..Default::default()
        };
        for yy in y - half_height..=y + half_height {
            for xx in x - 3..=x + 3 {
                match field.get(xx, yy) {
                    Matter::Water => out.water = true,
                    Matter::Oil => out.oil = true,
                    Matter::Lava => {
                        out.lava = true;
                        out.ignites = true;
                    }
                    Matter::Acid => out.acid = true,
                    Matter::Sludge => out.sludge = true,
                    Matter::Alcohol => out.alcohol = true,
                    Matter::Blood => out.blood = true,
                    m if m.solid() => {
                        return Self {
                            buried: true,
                            ..Default::default()
                        };
                    }
                    _ => {}
                }
            }
        }
        out
    }
    pub fn sample(field: &Field, pos: V2) -> Self {
        if !pos.finite() {
            return Self {
                buried: true,
                ..Default::default()
            };
        }
        // Replaces the previous two full body probes with one probe plus one local
        // liquid scan. No radius/aura: exactly the existing 7x9 body footprint.
        let (buried, risk) = ecology::sweep(field, pos, pos);
        let mut out = Self {
            buried,
            risk,
            submerged: submerged(field, pos, 4),
            ..Default::default()
        };
        // A solid intersecting the body is burial, not permission to stain through it.
        if buried {
            return out;
        }
        for y in (pos.y - 4.).floor() as i32..=(pos.y + 4.).floor() as i32 {
            for x in (pos.x - 3.).floor() as i32..=(pos.x + 3.).floor() as i32 {
                let c = field.cells[y as usize * W + x as usize];
                out.water |= c.mat == Matter::Water;
                out.oil |= c.mat == Matter::Oil;
                out.lava |= c.mat == Matter::Lava;
                out.acid |= c.mat == Matter::Acid;
                out.sludge |= c.mat == Matter::Sludge;
                out.alcohol |= c.mat == Matter::Alcohol;
                out.blood |= c.mat == Matter::Blood;
                out.ignites |= c.mat == Matter::Fire
                    || c.mat == Matter::Lava
                    || matches!(c.mat, Matter::Oil | Matter::Wood | Matter::Sludge) && c.life > 0
                    || c.heat >= thermal::CONTACT
                        && !matches!(c.mat, Matter::Water | Matter::Steam);
            }
        }
        out
    }
}
impl Coating {
    pub fn on_fire(self) -> bool {
        self.burning > 0.
    }
    pub fn name(self) -> &'static str {
        if self.on_fire() {
            "ГОРИТ · АТАКА СОРВАНА"
        } else if self.wet >= ACTIVE {
            "МОКРЫЙ"
        } else if self.oil >= ACTIVE {
            "В МАСЛЕ"
        } else if self.blood >= ACTIVE {
            "В КРОВИ"
        } else {
            ""
        }
    }
    /// External heat carried by a confirmed projectile/blast hit. No damage or
    /// timer advancement here: the normal active tick remains the sole clock.
    pub fn heat_hit(&mut self, kind: u8, strength: f32) {
        if !strength.is_finite() || strength <= 0. {
            return;
        }
        self.wet = (self.wet - strength.min(1.) * 0.25).max(0.);
        if kind != 4 && self.wet < ACTIVE {
            self.burning = if self.oil >= ACTIVE {
                tempo::OILY_BURN
            } else {
                tempo::DRY_BURN
            };
        }
    }
    /// Only surface transitions, shared by player and enemies. One active tick.
    pub fn surface_tick(&mut self, c: Contact, kind: u8) {
        let clean = |v: f32, max: f32| if v.is_finite() { v.clamp(0., max) } else { 0. };
        self.wet = (clean(self.wet, 1.) - STEP * 0.16).max(0.);
        self.oil = (clean(self.oil, 1.) - STEP * 0.10).max(0.);
        self.blood = (clean(self.blood, 1.) - STEP * 0.08).max(0.);
        self.burning = clean(self.burning, tempo::OILY_BURN);
        if c.water {
            self.wet = 1.;
            self.oil = (self.oil - STEP * 3.).max(0.);
            self.blood = (self.blood - STEP * 3.).max(0.);
            self.burning = 0.;
        } else {
            if c.blood {
                // Noita liquid_stains: blood coats the body and dries slowly.
                self.blood = 1.;
            }
            if c.oil {
                self.oil = 1.;
                self.wet = (self.wet - STEP).max(0.);
            }
            if c.alcohol && self.oil < ACTIVE {
                self.oil = 0.6;
            }
            if c.lava {
                // Noita lava always ignites the damage model, wet or not.
                self.wet = 0.;
                self.burning = self.burning.max(tempo::OILY_BURN);
            }
            if c.ignites {
                self.wet = (self.wet - STEP * 1.25).max(0.);
            }
            // Mineral guard retains old direct thermal damage but no fuel-bearing skin.
            if kind == 4 {
                self.burning = 0.;
            } else if c.ignites && (self.wet < ACTIVE || self.oil >= ACTIVE) {
                self.burning = if self.oil >= ACTIVE {
                    tempo::OILY_BURN
                } else {
                    tempo::DRY_BURN
                };
            }
            if self.wet >= ACTIVE && !(c.ignites && self.oil >= ACTIVE) {
                self.burning = 0.;
            }
        }
        if c.submerged {
            self.burning = 0.;
        }
    }
    /// One fixed30Hz active tick. Returns final environmental damage, NOT an
    /// extra damage layer to add to the old contact damage. Max avoids doublehit.
    pub fn tick(&mut self, c: Contact, kind: u8) -> f32 {
        let protected = self.wet >= ACTIVE || c.water || c.submerged;
        self.surface_tick(c, kind);
        let contact: f32 = if c.buried {
            12.
        } else if c.risk >= 6 && !(protected && c.ignites && kind != 4) {
            8.
        } else if c.risk >= 4 && !(protected && c.ignites && kind != 4) {
            4.
        } else {
            0.
        };
        let afterburn = if self.on_fire() {
            if self.oil >= ACTIVE { 5. } else { 3. }
        } else {
            0.
        };
        let chemical: f32 = if c.lava {
            4.5
        } else if c.acid {
            1.2
        } else if c.sludge {
            0.45
        } else {
            0.
        };
        if self.on_fire() {
            self.oil = (self.oil - STEP * 0.15).max(0.);
            self.burning = (self.burning - STEP).max(0.);
        }
        contact.max(afterburn).max(chemical) * STEP
    }
}
#[cfg(test)]
#[path = "cave_combat_material_tests.rs"]
mod tests;
