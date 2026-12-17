//! Finite run builds, explicit chest evolutions and deterministic treasure rewards.
use crate::{Game, Phase, Upgrade, V2, arsenal::LootKind, stage};
pub const PASSIVE_SLOTS: usize = 6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evolution {
    Eclipse,
    Supernova,
    Winter,
    Inferno,
    Crossfire,
    Tempest,
}
/// Progress uses actual run stats, including hero/meta/vows, not just passive ranks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvolutionStatus {
    Active,
    Banished,
    SupportBlocked,
    NeedWeapon,
    NeedSupport,
    Ready,
}
impl Evolution {
    pub const ALL: [Self; 6] = [
        Self::Eclipse,
        Self::Supernova,
        Self::Winter,
        Self::Inferno,
        Self::Crossfire,
        Self::Tempest,
    ];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Eclipse => "eclipse",
            Self::Supernova => "supernova",
            Self::Winter => "winter",
            Self::Inferno => "inferno",
            Self::Crossfire => "crossfire",
            Self::Tempest => "tempest",
        }
    }
    pub fn weapon(self) -> Upgrade {
        match self {
            Self::Eclipse => Upgrade::Orbit,
            Self::Supernova => Upgrade::Nova,
            Self::Winter => Upgrade::Frost,
            Self::Inferno => Upgrade::Flame,
            Self::Crossfire => Upgrade::Multishot,
            Self::Tempest => Upgrade::Lightning,
        }
    }
    pub fn support(self) -> Upgrade {
        match self {
            Self::Eclipse => Upgrade::Magnet,
            Self::Supernova => Upgrade::Damage,
            Self::Winter => Upgrade::Regen,
            Self::Inferno => Upgrade::Critical,
            Self::Crossfire => Upgrade::Speed,
            Self::Tempest => Upgrade::Haste,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChestReward {
    Upgrade(Upgrade),
    Evolution(Evolution),
    Embers(u32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideKind {
    Chest,
    Altar,
    Supply,
    Heal,
}
#[derive(Clone, Copy, Debug)]
pub struct GuideTarget {
    pub kind: GuideKind,
    pub pos: V2,
}
impl Upgrade {
    pub fn index(self) -> Option<usize> {
        Self::ALL.iter().position(|&u| u == self)
    }
    pub fn is_weapon(self) -> bool {
        matches!(
            self,
            Self::Multishot
                | Self::Orbit
                | Self::Nova
                | Self::Lightning
                | Self::Flame
                | Self::Frost
        )
    }
    pub fn is_reward(self) -> bool {
        matches!(self, Self::Mend | Self::Salvage)
    }
}
impl Game {
    pub fn upgrade_rank(&self, u: Upgrade) -> u8 {
        match u {
            Upgrade::Multishot => self.player.shots.min(5) as u8,
            Upgrade::Orbit => self.player.orbit.min(5) as u8,
            Upgrade::Nova => self.player.nova.min(5) as u8,
            Upgrade::Lightning => self.player.lightning.min(5) as u8,
            Upgrade::Flame => self.player.flame.min(5) as u8,
            Upgrade::Frost => self.player.frost.min(5) as u8,
            _ => u.index().map_or(0, |i| self.passive_ranks[i]),
        }
    }
    pub fn passive_slots(&self) -> usize {
        Upgrade::ALL
            .into_iter()
            .filter(|&u| !u.is_weapon() && self.upgrade_rank(u) > 0)
            .count()
    }
    pub fn upgrade_available(&self, u: Upgrade) -> bool {
        if u.is_reward() {
            return true;
        }
        if self.banned.contains(&u) || self.upgrade_rank(u) >= 5 {
            return false;
        }
        if !u.is_weapon() && self.upgrade_rank(u) == 0 && self.passive_slots() >= PASSIVE_SLOTS {
            return false;
        }
        match u {
            Upgrade::Haste => self.player.haste < 4.999,
            Upgrade::Speed => self.player.speed < 339.99,
            Upgrade::Magnet => self.player.magnet < 499.99,
            Upgrade::Armor => self.player.armor < 11.999,
            Upgrade::Regen => self.player.regen < 2.499,
            Upgrade::Critical => self.player.critical < 0.299,
            _ => true,
        }
    }
    /// Applies a validated reward without opening/closing a level-up screen.
    pub fn grant_upgrade(&mut self, u: Upgrade) -> bool {
        if !self.upgrade_available(u) {
            return false;
        }
        if !u.is_weapon()
            && let Some(i) = u.index()
        {
            self.passive_ranks[i] += 1;
        }
        match u {
            Upgrade::Damage => self.player.damage += 0.2,
            Upgrade::Haste => self.player.haste = (self.player.haste * 1.15).min(5.0),
            Upgrade::Vitality => {
                self.player.max_hp += 25.0;
                self.player.hp = (self.player.hp + 40.0).min(self.player.max_hp);
            }
            Upgrade::Speed => self.player.speed = (self.player.speed * 1.12).min(340.0),
            Upgrade::Magnet => self.player.magnet = (self.player.magnet + 35.0).min(500.0),
            Upgrade::Orbit => self.player.orbit = (self.player.orbit + 1).min(5),
            Upgrade::Nova => self.player.nova = (self.player.nova + 1).min(5),
            Upgrade::Multishot => self.player.shots = (self.player.shots + 1).min(5),
            Upgrade::Lightning => self.player.lightning = (self.player.lightning + 1).min(5),
            Upgrade::Flame => self.player.flame = (self.player.flame + 1).min(5),
            Upgrade::Armor => self.player.armor = (self.player.armor + 2.0).min(12.0),
            Upgrade::Regen => self.player.regen = (self.player.regen + 0.5).min(2.5),
            Upgrade::Frost => self.player.frost = (self.player.frost + 1).min(5),
            Upgrade::Critical => self.player.critical = (self.player.critical + 0.05).min(0.3),
            Upgrade::Mend => self.player.hp = (self.player.hp + 30.0).min(self.player.max_hp),
            Upgrade::Salvage => self.run_embers = self.run_embers.saturating_add(3),
        }
        true
    }
    pub fn evolution_support(&self, e: Evolution) -> (f32, f32) {
        match e {
            Evolution::Eclipse => (self.player.magnet, 118.0),
            Evolution::Supernova => (self.player.damage, 1.59),
            Evolution::Winter => (self.player.regen, 0.49),
            Evolution::Inferno => (self.player.critical, 0.149),
            Evolution::Crossfire => (self.player.speed, 204.99),
            Evolution::Tempest => (self.player.haste, 1.499),
        }
    }
    pub fn evolution_status(&self, e: Evolution) -> EvolutionStatus {
        let (support, required) = self.evolution_support(e);
        if self.evolutions[e.index()] {
            EvolutionStatus::Active
        } else if self.banned.contains(&e.weapon()) {
            EvolutionStatus::Banished
        } else if support < required && !self.upgrade_available(e.support()) {
            EvolutionStatus::SupportBlocked
        } else if self.upgrade_rank(e.weapon()) < 5 {
            EvolutionStatus::NeedWeapon
        } else {
            let (value, required) = self.evolution_support(e);
            if value >= required {
                EvolutionStatus::Ready
            } else {
                EvolutionStatus::NeedSupport
            }
        }
    }
    /// Missing useful components only. Does not alter choice RNG or force rewards.
    pub fn advances_plan(&self, u: Upgrade) -> bool {
        self.planned_evolution.is_some_and(|e| {
            !matches!(
                self.evolution_status(e),
                EvolutionStatus::Active
                    | EvolutionStatus::Banished
                    | EvolutionStatus::SupportBlocked
            ) && self.upgrade_available(u)
                && ((u == e.weapon() && self.upgrade_rank(u) < 5)
                    || (u == e.support() && {
                        let (value, required) = self.evolution_support(e);
                        value < required
                    }))
        })
    }
    pub fn evolution_ready(&self, e: Evolution) -> bool {
        self.evolution_status(e) == EvolutionStatus::Ready
    }
    pub fn ready_evolution(&self) -> Option<Evolution> {
        self.planned_evolution
            .filter(|&e| self.evolution_ready(e))
            .or_else(|| {
                Evolution::ALL
                    .into_iter()
                    .find(|&e| self.evolution_ready(e))
            })
    }
    /// Reset the receipt once per pickup batch, never once per chest.
    pub(crate) fn open_treasures(&mut self, count: usize) {
        if count == 0 {
            return;
        }
        self.last_treasure.clear();
        self.last_treasure_chests = count as u32;
        for _ in 0..count {
            self.open_treasure();
        }
    }
    /// One evolution per chest; only requirements fulfilled BEFORE opening count.
    fn open_treasure(&mut self) {
        self.treasures = self.treasures.saturating_add(1);
        self.treasure_pulse = 3.5;
        let mut h = self
            .seed
            .wrapping_add(u64::from(self.treasures).wrapping_mul(0x9e3779b97f4a7c15));
        let mut next = || {
            h ^= h >> 12;
            h ^= h << 25;
            h ^= h >> 27;
            h.wrapping_mul(0x2545f4914f6cdd1d)
        };
        let count = match next() % 100 {
            0..=4 => 5,
            5..=24 => 3,
            _ => 1,
        };
        let ready = self.ready_evolution();
        for n in 0..count {
            if n == 0
                && let Some(e) = ready
            {
                self.evolutions[e.index()] = true;
                self.last_treasure.push(ChestReward::Evolution(e));
                continue;
            }
            // Stack storage preserves candidate order and RNG calls without a heapVec per reward.
            let mut pool = [Upgrade::Damage; Upgrade::ALL.len()];
            let mut len = 0;
            for u in Upgrade::ALL {
                if self.upgrade_rank(u) > 0 && self.upgrade_available(u) {
                    pool[len] = u;
                    len += 1;
                }
            }
            if len == 0 {
                self.run_embers = self.run_embers.saturating_add(3);
                self.last_treasure.push(ChestReward::Embers(3));
            } else {
                let u = pool[next() as usize % len];
                self.grant_upgrade(u);
                self.last_treasure.push(ChestReward::Upgrade(u));
            }
        }
        self.player.hp = (self.player.hp + 15.0).min(self.player.max_hp);
    }
    pub fn skip_level(&mut self) -> bool {
        if self.phase != Phase::Choosing
            || self.skips == 0
            || self.choices.iter().all(|u| u.is_reward())
        {
            return false;
        }
        self.skips -= 1;
        self.xp = self.xp.saturating_add(self.xp_needed() / 5);
        self.finish_choice();
        true
    }
    pub(crate) fn finish_choice(&mut self) {
        self.choices.clear();
        self.phase = Phase::Running;
        self.player.invuln = self.player.invuln.max(0.5);
        self.check_level();
    }
    /// Bounded search, prioritizing an existing chest over unexplored periodic altars.
    pub fn guide_target(&self) -> Option<GuideTarget> {
        if self.player.hp < self.player.max_hp * 0.5
            && let Some(l) = self
                .loot
                .iter()
                .filter(|l| l.kind == LootKind::Heal)
                .min_by(|a, b| {
                    (a.pos - self.player.pos)
                        .length_sq()
                        .total_cmp(&(b.pos - self.player.pos).length_sq())
                })
        {
            return Some(GuideTarget {
                kind: GuideKind::Heal,
                pos: l.pos,
            });
        }

        if let Some(l) = self
            .loot
            .iter()
            .filter(|l| l.kind == LootKind::Chest)
            .min_by(|a, b| {
                (a.pos - self.player.pos)
                    .length_sq()
                    .total_cmp(&(b.pos - self.player.pos).length_sq())
            })
        {
            return Some(GuideTarget {
                kind: GuideKind::Chest,
                pos: l.pos,
            });
        }
        let cx = (self.player.pos.x / stage::CELL).floor() as i32;
        let cy = (self.player.pos.y / stage::CELL).floor() as i32;
        let mut best = None;
        let mut distance = f32::INFINITY;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let x = 3 + 12 * ((cx - 3).div_euclid(12) + dx);
                let y = 3 + 12 * ((cy - 3).div_euclid(12) + dy);
                let altar = crate::supplies::center(x, y);
                let sx = x + 6;
                let supply = crate::supplies::center(sx, y);
                let candidates = [
                    (
                        GuideKind::Altar,
                        altar,
                        self.shrines.len() < 16
                            && !self.shrines.contains(&(x, y))
                            && stage::region(self.seed, self.biome, x, y) == stage::Region::Shrine,
                    ),
                    (
                        GuideKind::Supply,
                        supply,
                        self.player.hp < self.player.max_hp * 0.5
                            && self.loot.len() < 32
                            && crate::supplies::reward(self.seed, sx, y) == LootKind::Heal
                            && self.supplies.len() < crate::supplies::MAX_SUPPLIES
                            && !self.supplies.contains(&(sx, y)),
                    ),
                ];
                for (kind, pos, valid) in candidates {
                    let d = (pos - self.player.pos).length_sq();
                    if valid && d < distance {
                        distance = d;
                        best = Some(GuideTarget { kind, pos });
                    }
                }
            }
        }
        best
    }
}
