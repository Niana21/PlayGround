//! Permanent progression is separate from the current run and never opens an in-run shop.
use crate::{Game, Phase, save::Profile};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Talent {
    Vitality,
    Might,
    Haste,
    Magnet,
    Armor,
    Recovery,
}
impl Talent {
    pub const ALL: [Self; 6] = [
        Self::Vitality,
        Self::Might,
        Self::Haste,
        Self::Magnet,
        Self::Armor,
        Self::Recovery,
    ];
    pub fn index(self) -> usize {
        match self {
            Self::Vitality => 0,
            Self::Might => 1,
            Self::Haste => 2,
            Self::Magnet => 3,
            Self::Armor => 4,
            Self::Recovery => 5,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Vitality => "vitality",
            Self::Might => "might",
            Self::Haste => "haste",
            Self::Magnet => "magnet",
            Self::Armor => "armor",
            Self::Recovery => "recovery",
        }
    }
}
impl Profile {
    pub fn talent_cost(&self, t: Talent) -> Option<u64> {
        let n = self.talents[t.index()];
        if n >= 5 {
            None
        } else {
            Some(20 + n as u64 * 15)
        }
    }
    pub fn purchase(&mut self, t: Talent) -> bool {
        let Some(price) = self.talent_cost(t) else {
            return false;
        };
        if self.embers < price {
            return false;
        }
        self.embers -= price;
        self.talents[t.index()] += 1;
        true
    }
    /// Idempotent even if the frontend attempts to settle the same run twice.
    pub fn claim_result(&mut self, g: &mut Game) -> bool {
        if !matches!(g.phase, Phase::Won | Phase::Lost) || g.result_claimed {
            return false;
        }
        g.result_claimed = true;
        self.runs = self.runs.saturating_add(1);
        self.total_kills = self.total_kills.saturating_add(g.kills as u64);
        self.best_seconds = self.best_seconds.max(g.elapsed as u32);
        self.embers = self.embers.saturating_add(g.ember_reward());
        true
    }
}
impl Game {
    pub fn ember_reward(&self) -> u64 {
        if !matches!(self.phase, Phase::Won | Phase::Lost) {
            return 0;
        }
        (self.elapsed.max(0.0) as u64 / 12)
            + (self.kills as u64 / 25)
            + self.treasures as u64 * 5
            + self.run_embers
            + if self.phase == Phase::Won { 20 } else { 0 }
    }
    pub fn apply_progression(&mut self, p: &Profile) -> bool {
        if self.ticks != 0 || self.meta_applied || p.talents.iter().any(|n| *n > 5) {
            return false;
        }
        self.meta_applied = true;
        let r = p.talents;
        let player = &mut self.player;
        player.max_hp += r[0] as f32 * 10.0;
        player.hp = player.max_hp;
        player.damage += r[1] as f32 * 0.04;
        player.haste += r[2] as f32 * 0.03;
        player.magnet += r[3] as f32 * 8.0;
        player.armor += r[4] as f32;
        player.regen += r[5] as f32 * 0.1;
        true
    }
    pub fn dash(&mut self) -> bool {
        if self.phase != Phase::Running || self.player.dash_cd > 0.0 {
            return false;
        }
        self.player.dash_cd = self.dash_recharge();
        self.pending_vanguard = self.has_vow(crate::vows::Vow::Vanguard);
        self.player.dash_left = 0.18;
        self.player.invuln = self.player.invuln.max(0.25);
        true
    }
    pub(crate) fn frost_tick(&mut self) {
        self.frost_clock -= crate::DT;
        self.frost_pulse = (self.frost_pulse - crate::DT).max(0.0);
        if self.player.frost == 0 || self.frost_clock > 0.0 {
            return;
        }
        let evolved = self.frost_evolved();
        self.frost_clock = crate::weapon_timing::rearm(
            self.frost_clock,
            self.weapon_period(crate::Upgrade::Frost).unwrap(),
        );
        self.frost_pulse = 0.6;
        let p = self.player.pos;
        let r = self.frost_radius();
        self.grid.query(
            p - crate::V2::new(r + 64.0, r + 64.0),
            p + crate::V2::new(r + 64.0, r + 64.0),
            &mut self.scratch,
        );
        let mut touched = false;
        for n in 0..self.scratch.len() {
            let i = self.scratch[n];
            if self.enemies[i].hp > 0.0
                && (self.enemies[i].pos - p).length_sq() < (r + self.enemies[i].radius).powi(2)
            {
                touched = true;
                self.enemies[i].chill = self.enemies[i].chill.max(self.frost_slow_duration());
                self.hit(
                    i,
                    self.pulse_profile(crate::Upgrade::Frost, self.player.frost)
                        .unwrap()
                        .damage,
                    crate::combat_stats::DamageSource::Frost,
                );
            }
        }
        if evolved && touched {
            self.player.hp = (self.player.hp + 2.0).min(self.player.max_hp);
        }
    }
}
