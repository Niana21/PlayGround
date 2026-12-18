//! Bounded straight-ray blast exposure. Not a pressure/flow solver.
//! Every ray reads the PRE-impact field. Mutation happens only after the map exists.
use super::*;
pub const MAX_RADIUS: i32 = 24;
pub const REACH: i32 = MAX_RADIUS + 5;
pub const SIDE: usize = (REACH * 2 + 1) as usize;
pub const CELLS: usize = SIDE * SIDE;
/// Fixed point directions, shared with authored visual wave fragments.
pub const DIRECTIONS: [(i32, i32); 16] = [
    (1024, 0),
    (946, 392),
    (724, 724),
    (392, 946),
    (0, 1024),
    (-392, 946),
    (-724, 724),
    (-946, 392),
    (-1024, 0),
    (-946, -392),
    (-724, -724),
    (-392, -946),
    (0, -1024),
    (392, -946),
    (724, -724),
    (946, -392),
];
impl Matter {
    /// Original game units. Distinct from the maximum destroyable durability tier.
    pub fn blast_hardness(self) -> u16 {
        match self {
            Self::Bedrock => u16::MAX,
            Self::Rock => 48,
            Self::Crystal => 24,
            Self::Wood => 12,
            Self::Soil => 8,
            Self::Sand => 3,
            Self::Gunpowder => 3,
            Self::Water => 4,
            Self::Acid | Self::Sludge | Self::Blood => 2,
            Self::Lava => 4,
            Self::Alcohol => 1,
            Self::Oil => 2,
            Self::Steam | Self::Smoke => 1,
            Self::Air | Self::Fire => 0,
        }
    }
    fn ray_absorption(self, r: i32) -> i32 {
        if self.solid() && r < self.blast_resistance() {
            i32::MAX / 4
        } else {
            self.blast_hardness() as i32
        }
    }
}
pub struct BlastMap {
    pub origin: (i32, i32),
    pub radius: i32,
    pub power: u16,
    values: [u16; CELLS],
}
impl BlastMap {
    pub fn build(field: &Field, p: V2, r: i32) -> Option<Self> {
        if !p.finite() || r <= 0 || p.x < 0. || p.y < 0. || p.x >= W as f32 || p.y >= H as f32 {
            return None;
        }
        let radius = r.min(MAX_RADIUS);
        let origin = (p.x.floor() as i32, p.y.floor() as i32);
        let mut m = Self {
            origin,
            radius,
            power: (radius * 16) as u16,
            values: [0; CELLS],
        };
        let outer = radius + 5;
        for y in -outer..=outer {
            for x in -outer..=outer {
                let d2 = x * x + y * y;
                if d2 >= outer * outer {
                    continue;
                }
                let radial = m.power as i32
                    - (d2 as u32 * 256).isqrt() as i32 * m.power as i32 / (outer * 16);
                let loss = ray_loss(field, origin, (origin.0 + x, origin.1 + y), radius, radial);
                m.values[Self::index(x, y)] = (radial - loss).max(0) as u16;
            }
        }
        Some(m)
    }
    fn index(x: i32, y: i32) -> usize {
        (y + REACH) as usize * SIDE + (x + REACH) as usize
    }
    pub fn at_offset(&self, x: i32, y: i32) -> u16 {
        if !(-REACH..=REACH).contains(&x) || !(-REACH..=REACH).contains(&y) {
            0
        } else {
            self.values[Self::index(x, y)]
        }
    }
    pub fn at(&self, p: V2) -> u16 {
        if !p.finite() || p.x < 0. || p.y < 0. || p.x >= W as f32 || p.y >= H as f32 {
            return 0;
        }
        self.at_offset(
            p.x.floor() as i32 - self.origin.0,
            p.y.floor() as i32 - self.origin.1,
        )
    }
    pub fn spokes(&self) -> [u8; 16] {
        std::array::from_fn(|i| {
            let (dx, dy) = DIRECTIONS[i];
            let mut reach = 0;
            for distance in 1..=self.radius + 5 {
                let x = (dx * distance + 512 * dx.signum()) / 1024;
                let y = (dy * distance + 512 * dy.signum()) / 1024;
                // The display front stops at the first blocked sample of the original map.
                if self.at_offset(x, y) == 0 {
                    break;
                }
                reach = distance as u8;
            }
            reach
        })
    }
}
/// Integer supercover from cell centre to cell centre. Destination is not absorbed:
/// values describe energy ARRIVING at its face; destruction pays target hardness.
/// At a corner both touching side cells matter (max loss), preventing diagonal leaks.
fn ray_loss(field: &Field, a: (i32, i32), b: (i32, i32), radius: i32, budget: i32) -> i32 {
    let nx = (b.0 - a.0).abs();
    let ny = (b.1 - a.1).abs();
    if nx == 0 && ny == 0 {
        return 0;
    }
    let sx = (b.0 - a.0).signum();
    let sy = (b.1 - a.1).signum();
    let (mut x, mut y) = a;
    let (mut ix, mut iy) = (0, 0);
    let mut loss = field.get(x, y).ray_absorption(radius);
    while ix < nx || iy < ny {
        if loss >= budget {
            return budget;
        }
        let d = (1 + 2 * ix) * ny - (1 + 2 * iy) * nx;
        if d == 0 {
            loss += field
                .get(x + sx, y)
                .ray_absorption(radius)
                .max(field.get(x, y + sy).ray_absorption(radius));
            x += sx;
            y += sy;
            ix += 1;
            iy += 1;
        } else if d < 0 {
            x += sx;
            ix += 1;
        } else {
            y += sy;
            iy += 1;
        }
        if (x, y) == b {
            return loss.min(budget);
        }
        loss += field.get(x, y).ray_absorption(radius);
    }
    loss.min(budget)
}
impl Cave {
    /// Gunpowder cells that reached contact heat detonate as small hot blasts.
    /// Chain reactions propagate over later ticks through freshly added heat.
    pub(crate) fn detonate_gunpowder(&mut self) {
        let points = std::mem::take(&mut self.field.blasts);
        if points.is_empty() || self.outcome != Outcome::Playing {
            return;
        }
        for (x, y) in points {
            if self.outcome != Outcome::Playing {
                break;
            }
            self.blast_with_damage(V2::new(x as f32 + 0.5, y as f32 + 0.5), 6, true, 0.7);
        }
    }
    pub fn blast(&mut self, p: V2, r: i32, hot: bool) {
        self.blast_with_damage(p, r, hot, 1.);
    }
    /// Projectile modifiers scale actor damage, including self-damage, NOT the
    /// terrain/thermal budget or shielding. Same immutable exposure map.
    pub(crate) fn blast_with_damage(&mut self, p: V2, r: i32, hot: bool, scale: f32) {
        let scale = if scale.is_finite() {
            scale.clamp(0., 2.)
        } else {
            1.
        };
        if self.outcome != Outcome::Playing {
            return;
        }
        let Some(map) = BlastMap::build(&self.field, p, r) else {
            return;
        };
        self.flora.blast(p, hot, |at| map.at(at));
        let r = map.radius;
        let (cx, cy) = map.origin;
        // Actor exposure uses the same immutable pre-destruction map as terrain/heat.
        if r >= 8 {
            for foe in &mut self.foes {
                let exposure = map.at(foe.pos) as f32 / map.power as f32;
                if foe.hp > 0. && exposure > 0. {
                    creatures::impact(foe, 32. * exposure * scale);
                    foe.hp -= 32. * exposure * scale;
                    if hot && scale > 0. {
                        foe.coating.heat_hit(foe.kind, exposure * scale);
                    }
                    foe.flash = 0.14;
                }
            }
            let exposure = map.at(self.pos) as f32 / map.power as f32;
            if exposure > 0. {
                self.hurt_as(22. * exposure * scale, "ВЗРЫВ");
                let d = self.pos - V2::new(cx as f32, cy as f32);
                let direction = if d.length_sq() < 0.01 {
                    V2::new(0., -1.)
                } else {
                    d.normalized()
                };
                self.vel += direction * (70. * exposure);
                self.vel.x = self.vel.x.clamp(-90., 90.);
                self.vel.y = self.vel.y.clamp(-100., 95.);
            }
        }
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let energy = map.at_offset(dx, dy);
                if energy == 0 {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                let mat = self.field.get(x, y);
                if mat == Matter::Bedrock {
                    continue;
                }
                let can_break =
                    mat.solid() && r >= mat.blast_resistance() && energy >= mat.blast_hardness();
                if can_break && !(hot && mat == Matter::Wood && r < 8) {
                    let old_heat = self.field.heat_at(x, y);
                    self.field.put(x, y, Matter::Air);
                    self.field.add_heat(x, y, old_heat);
                    if mat == Matter::Crystal {
                        self.gold = self.gold.saturating_add(1);
                    }
                }
                if hot {
                    // Persistent heat belongs to remaining matter. No long-lived invisible
                    // hot-Air field after an instantaneous flash (no gas-pressure solver here).
                    let now = self.field.get(x, y);
                    if now != Matter::Air {
                        self.field.add_heat(x, y, energy.saturating_mul(5));
                    }
                    if now
                        .ignition_heat()
                        .is_some_and(|t| self.field.heat_at(x, y) >= t)
                    {
                        self.field.ignite(x, y);
                    }
                    if x >= 3 && y >= 3 && x < (W - 3) as i32 && y < (H - 3) as i32 {
                        self.field.phase_cell(y as usize * W + x as usize);
                    }
                }
            }
        }
        if r >= 8 {
            self.shake = 1.;
            self.feedback.push_blast(p, r as u8, map.spokes());
        }
        self.spark(p, if hot { 1 } else { 0 }, 20);
    }
}
