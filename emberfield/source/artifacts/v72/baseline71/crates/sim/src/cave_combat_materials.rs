//! Persistent enemy surface states. Not new material mass, pressure or fire spread.
//! Contact samples are read-only and never allocate or change the particle field.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coating {
    pub wet: f32,
    pub oil: f32,
    pub burning: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contact {
    pub buried: bool,
    pub risk: u8,
    pub water: bool,
    pub oil: bool,
    pub ignites: bool,
}
impl Contact {
    pub fn sample(field: &Field, pos: V2) -> Self {
        // Replaces the previous two full body probes with one probe plus one local
        // liquid scan. No radius/aura: exactly the existing 7x9 body footprint.
        let (buried, risk) = ecology::sweep(field, pos, pos);
        let mut out = Self {
            buried,
            risk,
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
                out.ignites |= c.mat == Matter::Fire
                    || matches!(c.mat, Matter::Oil | Matter::Wood) && c.life > 0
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
        } else if self.wet > 0.2 {
            "МОКРЫЙ"
        } else if self.oil > 0.1 {
            "В МАСЛЕ"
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
        if kind != 4 && self.wet <= 0.2 {
            self.burning = if self.oil > 0.1 {
                tempo::OILY_BURN
            } else {
                tempo::DRY_BURN
            };
        }
    }
    /// One fixed30Hz active tick. Returns final environmental damage, NOT an
    /// extra damage layer to add to the old contact damage. Max avoids doublehit.
    pub fn tick(&mut self, c: Contact, kind: u8) -> f32 {
        let clean = |v: f32, max: f32| if v.is_finite() { v.clamp(0., max) } else { 0. };
        self.wet = (clean(self.wet, 1.) - STEP * 0.16).max(0.);
        self.oil = (clean(self.oil, 1.) - STEP * 0.10).max(0.);
        self.burning = clean(self.burning, tempo::OILY_BURN);
        if c.water {
            self.wet = 1.;
            self.oil = (self.oil - STEP * 3.).max(0.);
            self.burning = 0.;
        } else {
            if c.oil {
                self.oil = 1.;
                self.wet = (self.wet - STEP).max(0.);
            }
            if c.ignites {
                self.wet = (self.wet - STEP * 1.25).max(0.);
            }
            // Mineral guard retains old direct thermal damage but no fuel-bearing skin.
            if kind == 4 {
                self.burning = 0.;
            } else if c.ignites && self.wet <= 0.2 {
                self.burning = if self.oil > 0.1 {
                    tempo::OILY_BURN
                } else {
                    tempo::DRY_BURN
                };
            }
            if self.wet > 0.2 {
                self.burning = 0.;
            }
        }
        let contact: f32 = if c.buried {
            12.
        } else if c.risk >= 6 {
            8.
        } else if c.risk >= 4 {
            4.
        } else {
            0.
        };
        let afterburn = if self.on_fire() {
            if self.oil > 0.1 { 5. } else { 3. }
        } else {
            0.
        };
        if self.on_fire() {
            self.oil = (self.oil - STEP * 0.15).max(0.);
            self.burning = (self.burning - STEP).max(0.);
        }
        contact.max(afterburn) * STEP
    }
}
#[cfg(test)]
#[path = "cave_combat_material_tests.rs"]
mod tests;
