//! Integer contact heat, conservative pair exchange + explicit sources/sinks.
//! Heat units are game units, NOT degrees/Joules. Equal sensible capacity per cell.
use super::*;
pub const MAX_HEAT: u16 = 4095;
pub const LATENT: u16 = 64;
pub const BOIL: u16 = 192;
pub const CONDENSE: u16 = 72;
pub const SCALD: u16 = 112;
pub const CONTACT: u16 = 240;
/// Lava is an explicit always-hot liquid source, never a heat-diffusion ghost.
pub const LAVA_HEAT: u16 = 900;
/// Gunpowder detonates on this contact heat instead of burning like fuel.
pub const GUNPOWDER_HEAT: u16 = 60;
/// Alcohol autoignition is far below oil: spirits catch fire from embers.
pub const ALCOHOL_HEAT: u16 = 80;
impl Cell {
    pub fn enthalpy(self) -> u32 {
        self.heat as u32
            + if self.mat == Matter::Steam {
                LATENT as u32
            } else {
                0
            }
    }
}
impl Matter {
    pub fn conductivity(self) -> u16 {
        match self {
            Self::Bedrock => 0,
            Self::Air | Self::Steam | Self::Smoke => 1,
            Self::Wood => 3,
            Self::Oil | Self::Soil | Self::Sand => 4,
            Self::Rock | Self::Crystal => 8,
            Self::Water => 12,
            Self::Fire => 2,
            Self::Lava => 6,
            Self::Acid => 6,
            Self::Sludge => 7,
            Self::Blood => 9,
            Self::Alcohol => 7,
            Self::Gunpowder => 4,
        }
    }
    pub fn ignition_heat(self) -> Option<u16> {
        match self {
            Self::Wood => Some(240),
            Self::Oil => Some(180),
            Self::Alcohol => Some(ALCOHOL_HEAT),
            Self::Sludge => Some(300),
            _ => None,
        }
    }
}
impl Field {
    pub fn heat_at(&self, x: i32, y: i32) -> u16 {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
            return 0;
        }
        self.cells[y as usize * W + x as usize].heat
    }
    /// External spell/source energy; returns admitted sensible heat after capping.
    pub fn add_heat(&mut self, x: i32, y: i32, amount: u16) -> u16 {
        if x <= 2 || y <= 2 || x >= (W - 3) as i32 || y >= (H - 3) as i32 {
            return 0;
        }
        let c = &mut self.cells[y as usize * W + x as usize];
        let old = c.heat;
        c.heat = old.saturating_add(amount).min(MAX_HEAT);
        c.heat.saturating_sub(old)
    }
    /// Each local pair has exactly opposite increments: integer conservation.
    pub(super) fn exchange_pair(&mut self, a: usize, b: usize) {
        let ca = self.cells[a];
        let cb = self.cells[b];
        if ca.heat == cb.heat {
            return;
        }
        let wetted = |x: Matter, y: Matter| {
            x == Matter::Water
                && matches!(
                    y,
                    Matter::Fire | Matter::Wood | Matter::Oil | Matter::Sludge
                )
        };
        let k = if wetted(ca.mat, cb.mat) || wetted(cb.mat, ca.mat) {
            16
        } else {
            ca.mat.conductivity().min(cb.mat.conductivity())
        };
        let difference = ca.heat as i32 - cb.heat as i32;
        let flux = difference * k as i32 / 64;
        self.cells[a].heat = (ca.heat as i32 - flux) as u16;
        self.cells[b].heat = (cb.heat as i32 + flux) as u16;
    }
    /// Four disjoint edge sets, every internal cardinal edge exactly once.
    /// No transport across active-window boundary; single-threaded, not Noita chunks.
    pub(crate) fn conduct(&mut self, bounds: (i32, i32, i32, i32)) -> bool {
        let (x0, _, y0, _) = bounds;
        let Some((sx0, sx1, sy0, sy1)) = self.heat_support(bounds) else {
            return true;
        };
        if (sx0, sx1, sy0, sy1) == bounds {
            self.conduct_full(bounds);
            return false;
        }
        for stage in 0..4 {
            let phase = (stage + ((self.turn & 1) as usize) * 2) % 4;
            if phase < 2 {
                let begin = sx0 + (sx0 - x0 - phase as i32).rem_euclid(2);
                for y in sy0..=sy1 {
                    for x in (begin..sx1).step_by(2) {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + 1);
                    }
                }
            } else {
                let begin = sy0 + (sy0 - y0 - (phase - 2) as i32).rem_euclid(2);
                for y in (begin..sy1).step_by(2) {
                    for x in sx0..=sx1 {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + W);
                    }
                }
            }
        }
        true
    }
    // Dense fallback keeps the original full traversal and code shape.
    fn conduct_full(&mut self, bounds: (i32, i32, i32, i32)) {
        let (x0, x1, y0, y1) = bounds;
        for stage in 0..4 {
            let phase = (stage + ((self.turn & 1) as usize) * 2) % 4;
            if phase < 2 {
                for y in y0..=y1 {
                    for x in ((x0 + phase as i32)..x1).step_by(2) {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + 1);
                    }
                }
            } else {
                for y in ((y0 + (phase - 2) as i32)..y1).step_by(2) {
                    for x in x0..=x1 {
                        let a = y as usize * W + x as usize;
                        self.exchange_pair(a, a + W);
                    }
                }
            }
        }
    }
    /// Freshly rebuilt support: public cell edits cannot leave a stale dirty map.
    /// Four parity stages propagate at most four cardinal edges. Halo4 is
    /// conservative; original stage order/parity and window boundaries remain.
    pub(crate) fn heat_support(
        &self,
        bounds: (i32, i32, i32, i32),
    ) -> Option<(i32, i32, i32, i32)> {
        let (x0, x1, y0, y1) = bounds;
        // Dense/full-span heat: opposite hot corners already prove that the
        // bounding rectangle is the entire window. Avoid an unnecessary scan.
        let hot = |x: i32, y: i32| self.cells[y as usize * W + x as usize].heat != 0;
        if (hot(x0, y0) && hot(x1, y1)) || (hot(x1, y0) && hot(x0, y1)) {
            return Some(bounds);
        }
        let (mut left, mut right, mut top, mut bottom) = (x1, x0, y1, y0);
        let mut found = false;
        for y in y0..=y1 {
            let row = &self.cells[y as usize * W + x0 as usize..=y as usize * W + x1 as usize];
            if let Some(a) = row.iter().position(|c| c.heat != 0) {
                let b = row.iter().rposition(|c| c.heat != 0).unwrap_or(a);
                left = left.min(x0 + a as i32);
                right = right.max(x0 + b as i32);
                top = top.min(y);
                bottom = bottom.max(y);
                found = true;
            }
        }
        found.then(|| {
            (
                (left - 4).max(x0),
                (right + 4).min(x1),
                (top - 4).max(y0),
                (bottom + 4).min(y1),
            )
        })
    }
    /// Ambient heat loss is an explicit non-conservative sink, never phase mass.
    pub(crate) fn cool_cell(&mut self, i: usize) {
        let c = &mut self.cells[i];
        let loss = match c.mat {
            Matter::Air => {
                if c.heat > 0 {
                    1
                } else {
                    0
                }
            }
            Matter::Steam | Matter::Smoke => (c.heat / 96).max(u16::from(c.heat > 0)),
            Matter::Bedrock | Matter::Lava => 0,
            _ => u16::from(self.turn.is_multiple_of(8) && c.heat > 0),
        };
        c.heat = c.heat.saturating_sub(loss);
    }
    /// Phase conversion alone preserves heat + latent exactly and keeps one cell.
    pub(crate) fn phase_cell(&mut self, i: usize) -> bool {
        let c = &mut self.cells[i];
        if c.mat == Matter::Water && c.heat >= BOIL {
            c.mat = Matter::Steam;
            c.heat -= LATENT;
            c.life = 0;
            true
        } else if c.mat == Matter::Steam && c.heat <= CONDENSE {
            c.mat = Matter::Water;
            c.heat += LATENT;
            c.life = 0;
            true
        } else {
            false
        }
    }
}
