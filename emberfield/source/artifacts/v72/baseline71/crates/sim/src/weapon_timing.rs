//! One source of recast periods for combat and build inspection.
use crate::{DT, Game, Upgrade};
/// Carry only the fractional part of this tick, never an idle/back-pressure debt.
/// At most one cast per tick. No catch-up burst after unlock, pause or full pools.
pub(crate) fn rearm(remaining: f32, period: f32) -> f32 {
    let overshoot = if remaining >= -DT - 1e-6 {
        remaining.clamp(-DT, 0.0)
    } else {
        0.0
    };
    (period + overshoot).max(DT)
}
impl Game {
    /// Nominal recast seconds; actual casts are quantized to30Hz and need targets/
    /// capacity. Orbit has a per-target hit gate, not a cast period: return None.
    /// A locked weapon still has a prospective period, useful in the build planner.
    pub fn weapon_period(&self, weapon: Upgrade) -> Option<f32> {
        let haste = self.player.haste.max(0.01);
        Some(match weapon {
            Upgrade::Multishot => (if self.shots_evolved() { 0.5 } else { 0.65 }) / haste,
            Upgrade::Nova => (if self.nova_evolved() { 1.7 } else { 3.5 }) / haste.sqrt(),
            Upgrade::Lightning => 2.1 / haste.sqrt(),
            Upgrade::Flame => (if self.flame_evolved() { 2.1 } else { 2.8 }) / haste.sqrt(),
            Upgrade::Frost => (if self.frost_evolved() { 2.2 } else { 3.2 }) / haste.sqrt(),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseProfile {
    /// Base damage before critical hits, vow/status/target resistance modifiers.
    pub damage: f32,
    pub radius: f32,
    pub period: f32,
}
impl Game {
    /// Prospective rank may be inspected without mutating RNG, clocks or equipment.
    /// Flame's damage is per0.35s pulse, its period is the placement recast.
    pub fn pulse_profile(&self, weapon: Upgrade, rank: u32) -> Option<PulseProfile> {
        let rank = rank.min(5) as f32;
        let (damage, radius) = match weapon {
            Upgrade::Nova => (28.0 + rank * 12.0, 115.0 + rank * 12.0),
            Upgrade::Frost => (
                12.0 + rank * 7.0,
                130.0
                    + rank * 8.0
                    + if self.frost_evolved() { 40.0 } else { 0.0 }
                    + if self.has_vow(crate::vows::Vow::Rime) {
                        40.0
                    } else {
                        0.0
                    },
            ),
            Upgrade::Flame => (
                (7.0 + rank * 3.0) * if self.flame_evolved() { 1.35 } else { 1.0 },
                58.0 + rank * 8.0 + if self.flame_evolved() { 24.0 } else { 0.0 },
            ),
            _ => return None,
        };
        Some(PulseProfile {
            damage: damage * self.player.damage,
            radius,
            period: self.weapon_period(weapon)?,
        })
    }
}
