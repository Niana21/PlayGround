//! Original run-changing vows. No permanent power, free respec or profile migration.
use crate::{DT, Flash, Game, Phase, V2};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vow {
    Blood,
    Stillwater,
    Pilgrim,
    Conductor,
    Cinders,
    Rime,
    Vanguard,
    Fusillade,
}
impl Vow {
    pub const ALL: [Self; 8] = [
        Self::Blood,
        Self::Stillwater,
        Self::Pilgrim,
        Self::Conductor,
        Self::Cinders,
        Self::Rime,
        Self::Vanguard,
        Self::Fusillade,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn key(self) -> &'static str {
        [
            "blood",
            "stillwater",
            "pilgrim",
            "conductor",
            "cinders",
            "rime",
            "vanguard",
            "fusillade",
        ][self.index()]
    }
    pub fn compatible(self, other: Self) -> bool {
        self != other
            && !matches!(
                (self, other),
                (Self::Stillwater, Self::Pilgrim)
                    | (Self::Pilgrim, Self::Stillwater)
                    | (Self::Cinders, Self::Rime)
                    | (Self::Rime, Self::Cinders)
            )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadoutError {
    Full,
    Conflict,
    Locked,
}
/// Atomic selection. Removing a first slot compacts the remaining selection.
pub fn toggle(slots: &mut [Option<Vow>; 2], vow: Vow) -> Result<(), LoadoutError> {
    if let Some(i) = slots.iter().position(|v| *v == Some(vow)) {
        slots[i] = None;
        if slots[0].is_none() {
            slots.swap(0, 1);
        }
        return Ok(());
    }
    if slots.iter().flatten().any(|v| !v.compatible(vow)) {
        return Err(LoadoutError::Conflict);
    }
    let Some(i) = slots.iter().position(Option::is_none) else {
        return Err(LoadoutError::Full);
    };
    slots[i] = Some(vow);
    Ok(())
}
impl Game {
    pub fn vows(&self) -> [Option<Vow>; 2] {
        self.vows
    }
    pub fn has_vow(&self, v: Vow) -> bool {
        self.vows.contains(&Some(v))
    }
    /// Validate first, then commit. A rejected loadout does not consume the one application.
    pub fn apply_vows(&mut self, slots: [Option<Vow>; 2]) -> Result<(), LoadoutError> {
        if self.ticks != 0 || self.vows_locked || self.phase != Phase::Running {
            return Err(LoadoutError::Locked);
        }
        if (slots[0].is_none() && slots[1].is_some())
            || matches!(slots,[Some(a),Some(b)] if !a.compatible(b))
        {
            return Err(LoadoutError::Conflict);
        }
        self.vows = slots;
        self.vows_locked = true;
        Ok(())
    }
    pub fn vow_damage_factor(&self) -> f32 {
        if self.has_vow(Vow::Stillwater) {
            1.0 + 0.4 * self.still_charge / 2.0
        } else if self.has_vow(Vow::Pilgrim) {
            1.0 + 0.25 * self.travel_charge
        } else {
            1.0
        }
    }
    pub fn incoming_factor(&self) -> f32 {
        (if self.has_vow(Vow::Blood) { 1.25 } else { 1.0 })
            * (if self.has_vow(Vow::Vanguard) {
                1.15
            } else {
                1.0
            })
            * (if self.has_vow(Vow::Pilgrim) && self.travel_charge <= 0.0 {
                1.2
            } else {
                1.0
            })
    }
    pub fn dash_recharge(&self) -> f32 {
        (if self.has_vow(Vow::Vanguard) {
            3.2
        } else {
            5.0
        }) * (if self.has_vow(Vow::Stillwater) {
            1.4
        } else {
            1.0
        })
    }
    pub fn volley_size(&self) -> u32 {
        (self.player.shots + if self.has_vow(Vow::Fusillade) { 2 } else { 0 }).min(7)
    }
    pub fn bolt_factor(&self) -> f32 {
        (if self.has_vow(Vow::Conductor) {
            0.75
        } else {
            1.0
        }) * (if self.has_vow(Vow::Fusillade) {
            0.65
        } else {
            1.0
        })
    }
    pub fn lightning_targets(&self) -> usize {
        if self.player.lightning == 0 {
            return 0;
        }
        let base = (self.player.lightning + 1).min(6) as usize;
        (base
            + if self.lightning_evolved() { 2 } else { 0 }
            + if self.has_vow(Vow::Conductor) { 2 } else { 0 })
        .min(10)
    }
    pub fn frost_radius(&self) -> f32 {
        self.pulse_profile(crate::Upgrade::Frost, self.player.frost)
            .unwrap()
            .radius
    }
    pub fn frost_slow_duration(&self) -> f32 {
        if self.has_vow(Vow::Cinders) {
            1.0
        } else if self.frost_evolved() {
            3.0
        } else {
            2.5
        }
    }
    pub(crate) fn vow_movement(&mut self) {
        let moving = (self.player.pos - self.player.prev).length_sq() > 0.25;
        self.still_charge = if moving {
            0.0
        } else {
            (self.still_charge + DT).min(2.0)
        };
        self.travel_charge = if moving {
            (self.travel_charge + DT).min(1.0)
        } else {
            0.0
        };
    }
    pub(crate) fn vow_kill(&mut self) {
        if self.has_vow(Vow::Blood) && self.kills.is_multiple_of(8) && self.player.hp > 0.0 {
            let before = self.player.hp;
            self.player.hp = (self.player.hp + 2.0).min(self.player.max_hp);
            self.metrics.vow_healing += self.player.hp - before;
        }
    }
    pub(crate) fn vow_pulse(&mut self) {
        if !self.pending_vanguard {
            return;
        }
        self.pending_vanguard = false;
        let p = self.player.pos;
        let r = 150.0;
        self.grid.query(
            p - V2::new(r + 64.0, r + 64.0),
            p + V2::new(r + 64.0, r + 64.0),
            &mut self.scratch,
        );
        for n in 0..self.scratch.len() {
            let i = self.scratch[n];
            if (self.enemies[i].pos - p).length_sq() < (r + self.enemies[i].radius).powi(2) {
                self.hit(
                    i,
                    50.0 * self.player.damage,
                    crate::combat_stats::DamageSource::Vanguard,
                );
            }
        }
        if self.flashes.len() < 96 {
            self.flashes.push(Flash {
                pos: p,
                age: 0.0,
                radius: r,
                nova: true,
            });
        }
        self.metrics.vow_bursts += 1;
    }
}
