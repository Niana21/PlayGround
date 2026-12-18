//! Bounded weapons, archetypes and run rewards; independent of the renderer.
use crate::{DT, Flash, Game, Phase, Upgrade, V2, combat_stats::DamageSource};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hero {
    #[default]
    Warden,
    Seer,
    Reaver,
}
impl Hero {
    pub const ALL: [Self; 3] = [Self::Warden, Self::Seer, Self::Reaver];
    pub fn index(self) -> usize {
        match self {
            Self::Warden => 0,
            Self::Seer => 1,
            Self::Reaver => 2,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Warden => "warden",
            Self::Seer => "seer",
            Self::Reaver => "reaver",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Zone {
    pub id: u64,
    pub pos: V2,
    pub age: f32,
    pub pulse: f32,
    pub radius: f32,
    pub damage: f32,
}
#[derive(Clone, Debug)]
pub struct ArcFlash {
    pub id: u64,
    pub from: V2,
    pub to: V2,
    pub age: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LootKind {
    Heal,
    Magnet,
    Chest,
    Hourglass,
    Bomb,
}
#[derive(Clone, Debug)]
pub struct Loot {
    pub id: u64,
    pub pos: V2,
    pub kind: LootKind,
}
impl Game {
    /// Call once immediately after construction, before the first tick.
    pub fn select_hero(&mut self, hero: Hero) -> bool {
        if self.ticks != 0 || self.hero_selected || self.meta_applied {
            return false;
        }
        self.hero_selected = true;
        self.hero = hero;
        match hero {
            Hero::Warden => {
                self.player.max_hp += 20.0;
                self.player.hp = self.player.max_hp;
                self.player.armor = 2.0;
            }
            Hero::Seer => {
                self.player.lightning = 1;
                self.player.max_hp = 80.0;
                self.player.hp = 80.0;
                self.player.magnet += 20.0;
            }
            Hero::Reaver => {
                self.player.orbit = 1;
                self.player.speed *= 1.08;
                self.player.max_hp = 90.0;
                self.player.hp = 90.0;
            }
        }
        true
    }
    pub fn orbit_evolved(&self) -> bool {
        self.evolutions[0]
    }
    pub fn nova_evolved(&self) -> bool {
        self.evolutions[1]
    }
    pub fn frost_evolved(&self) -> bool {
        self.evolutions[2]
    }
    pub fn flame_evolved(&self) -> bool {
        self.evolutions[3]
    }
    pub fn shots_evolved(&self) -> bool {
        self.evolutions[4]
    }
    pub fn lightning_evolved(&self) -> bool {
        self.evolutions[5]
    }
    pub fn flame_duration(&self) -> f32 {
        (if self.flame_evolved() { 4.0 } else { 2.6 })
            * if self.has_vow(crate::vows::Vow::Cinders) {
                1.6
            } else if self.has_vow(crate::vows::Vow::Rime) {
                0.6
            } else {
                1.0
            }
    }
    pub fn can_reroll(&self) -> bool {
        self.phase == Phase::Choosing
            && self.rerolls > 0
            && !self.choices.iter().all(|u| u.is_reward())
            && Upgrade::ALL
                .into_iter()
                .any(|u| self.upgrade_available(u) && !self.choices.contains(&u))
    }
    pub fn reroll(&mut self) -> bool {
        if !self.can_reroll() {
            return false;
        }
        let previous = self.choices.clone();
        self.rerolls -= 1;
        self.roll_choices();
        if self.choices.len() == previous.len() && self.choices.iter().all(|u| previous.contains(u))
        {
            // Keep the even-level owned first card; replace the final repeated option.
            let mut pool = [Upgrade::Damage; Upgrade::ALL.len()];
            let mut len = 0;
            for u in Upgrade::ALL {
                if self.upgrade_available(u) && !previous.contains(&u) {
                    pool[len] = u;
                    len += 1;
                }
            }
            let last = self.choices.len().saturating_sub(1);
            self.choices[last] = pool[self.rng.next() as usize % len];
        }
        true
    }
    pub fn banish(&mut self, index: usize) -> bool {
        if self.phase != Phase::Choosing
            || self.banishes == 0
            || index >= self.choices.len()
            || self.choices[index].is_reward()
        {
            return false;
        }
        self.banishes -= 1;
        self.banned.push(self.choices[index]);
        // A banish is local, unlike a reroll: keep the player's other options.
        let mut pool = [Upgrade::Damage; Upgrade::ALL.len()];
        let mut len = 0;
        for u in Upgrade::ALL {
            if self.upgrade_available(u) && !self.choices.contains(&u) {
                pool[len] = u;
                len += 1;
            }
        }
        if len > 0 {
            self.choices[index] = pool[self.rng.next() as usize % len];
        } else {
            self.choices.remove(index);
            if self.choices.is_empty() {
                self.choices.extend([Upgrade::Mend, Upgrade::Salvage]);
            }
        }
        true
    }
    pub(crate) fn roll_choices(&mut self) {
        self.choices.clear();
        let mut pool: Vec<_> = Upgrade::ALL
            .into_iter()
            .filter(|&u| self.upgrade_available(u))
            .collect();
        // Focus the build without forcing it: even levels guarantee one owned option.
        if self.level.is_multiple_of(2) {
            let owned: Vec<_> = pool
                .iter()
                .copied()
                .filter(|&u| self.upgrade_rank(u) > 0)
                .collect();
            if !owned.is_empty() {
                let u = owned[self.rng.next() as usize % owned.len()];
                self.choices.push(u);
                pool.retain(|&p| p != u);
            }
        }
        while self.choices.len() < 3 && !pool.is_empty() {
            let i = self.rng.next() as usize % pool.len();
            self.choices.push(pool.swap_remove(i));
        }
        if self.choices.is_empty() {
            self.choices.extend([Upgrade::Mend, Upgrade::Salvage]);
        }
    }
    pub(crate) fn arsenal_tick(&mut self) {
        self.treasure_pulse = (self.treasure_pulse - DT).max(0.0);
        self.player.attack_flash = (self.player.attack_flash - DT).max(0.0);
        if self.player.hp > 0.0 && self.player.regen > 0.0 {
            self.player.hp = (self.player.hp + self.player.regen * DT).min(self.player.max_hp);
        }
        for a in &mut self.arcs {
            a.age += DT;
        }
        self.arcs.retain(|a| a.age < 0.22);
        self.lightning_clock -= DT;
        self.flame_clock -= DT;
        if self.player.lightning > 0 && self.lightning_clock <= 0.0 {
            let mut origin = self.player.pos;
            let mut visited = [usize::MAX; 10];
            for n in 0..self.lightning_targets() {
                let range = if n == 0 {
                    460.0_f32
                } else if self.lightning_evolved() {
                    260.0
                } else {
                    190.0
                };
                self.grid.query(
                    origin - V2::new(range, range),
                    origin + V2::new(range, range),
                    &mut self.scratch,
                );
                let mut target = None;
                let mut best = range * range;
                for &i in &self.scratch {
                    let e = &self.enemies[i];
                    let d = (e.pos - origin).length_sq();
                    if e.hp > 0.0 && !visited.contains(&i) && d < best {
                        best = d;
                        target = Some(i);
                    }
                }
                if let Some(i) = target {
                    if n == 0 {
                        self.lightning_clock = crate::weapon_timing::rearm(
                            self.lightning_clock,
                            self.weapon_period(Upgrade::Lightning).unwrap(),
                        );
                    }
                    visited[n] = i;
                    let to = self.enemies[i].pos;
                    if self.lightning_evolved() {
                        self.enemies[i].chill = self.enemies[i].chill.max(1.0);
                    }
                    self.hit(
                        i,
                        (21.0 + self.player.lightning as f32 * 7.0) * self.player.damage,
                        DamageSource::Lightning,
                    );
                    if self.arcs.len() < 32 {
                        let id = self.id();
                        self.arcs.push(ArcFlash {
                            id,
                            from: origin,
                            to,
                            age: 0.0,
                        });
                    }
                    origin = to;
                    self.player.trigger_attack_pose();
                } else {
                    break;
                }
            }
        }
        if self.player.flame > 0 && self.flame_clock <= 0.0 && self.zones.len() < 12 {
            let target = self.nearest_flame_target();
            if let Some(pos) = target {
                self.flame_clock = crate::weapon_timing::rearm(
                    self.flame_clock,
                    self.weapon_period(Upgrade::Flame).unwrap(),
                );
                self.player.trigger_attack_pose();
                let id = self.id();
                let profile = self
                    .pulse_profile(Upgrade::Flame, self.player.flame)
                    .unwrap();
                self.zones.push(Zone {
                    id,
                    pos,
                    age: 0.0,
                    pulse: 0.0,
                    radius: profile.radius,
                    damage: profile.damage,
                });
            }
        }
        let duration = self.flame_duration();
        for z in 0..self.zones.len() {
            let zone = &mut self.zones[z];
            let remaining = duration - zone.age;
            if remaining <= 0.0 {
                continue;
            }
            let live_dt = DT.min(remaining);
            // The lifetime is half-open: [birth, expiry). No pulse beyond it,
            // including an event exactly at expiry. Tolerance is <1/3000 tick.
            let due = zone.pulse <= live_dt + 1e-5 && zone.pulse < remaining - 1e-5;
            zone.age += live_dt;
            zone.pulse -= live_dt;
            if !due {
                continue;
            }
            // Carry the fractional overshoot: reset-to-period drifts at30Hz
            // because0.35s is10.5 fixed ticks, not an integer number of ticks.
            zone.pulse += 0.35;
            let p = self.zones[z].pos;
            let r = self.zones[z].radius;
            let dmg = self.zones[z].damage;
            self.grid.query(
                p - V2::new(r + 64.0, r + 64.0),
                p + V2::new(r + 64.0, r + 64.0),
                &mut self.scratch,
            );
            for n in 0..self.scratch.len() {
                let i = self.scratch[n];
                if (self.enemies[i].pos - p).length_sq() < (r + self.enemies[i].radius).powi(2) {
                    self.hit(i, dmg, DamageSource::Flame);
                }
            }
        }
        self.zones.retain(|z| z.age < duration);
    }
    // One distance evaluation per live enemy; keep the old scan's strict
    // circular range and first-vector-index tie break without a temporary list.
    fn nearest_flame_target(&self) -> Option<V2> {
        let p = self.player.pos;
        let mut best = 420.0_f32.powi(2);
        let mut target = None;
        for e in &self.enemies {
            if e.hp > 0.0 {
                let d = (e.pos - p).length_sq();
                if d < best {
                    best = d;
                    target = Some(e.pos);
                }
            }
        }
        target
    }
    pub(crate) fn collect_loot(&mut self) {
        if self.player.hp <= 0.0 {
            return;
        }
        self.prune_chest_surplus();
        let surplus = &mut self.chest_surplus;
        let mut chest_budget = crate::treasure_cache::MAX_TREASURES_PER_TICK;
        let mut magnet = false;
        let mut chests = 0;
        let mut hourglass = false;
        let mut bomb = false;
        let p = self.player.pos;
        self.loot.retain(|l| {
            if (l.pos - p).length_sq() > 26.0_f32.powi(2) {
                return true;
            }
            match l.kind {
                // Resolve free chest healing first, then spend only needed reserves.
                LootKind::Heal => return true,
                LootKind::Magnet => magnet = true,
                LootKind::Chest => {
                    let (count, remains) = crate::treasure_cache::take(surplus, l.id, chest_budget);
                    chests += count;
                    chest_budget -= count;
                    return remains;
                }
                LootKind::Hourglass => hourglass = true,
                LootKind::Bomb => bomb = true,
            }
            false
        });
        if hourglass {
            self.time_stop = self.time_stop.max(4.0);
        }
        if bomb {
            self.bomb_pulse = 0.45;
            for i in 0..self.enemies.len() {
                if (self.enemies[i].pos - p).length_sq() < 520.0_f32.powi(2) {
                    self.hit(i, 180.0, DamageSource::Bomb);
                }
            }
            self.hazards
                .retain(|h| (h.pos - p).length_sq() >= 520.0_f32.powi(2));
            self.collect_deaths();
        }
        if magnet {
            for g in &mut self.gems {
                g.attracted = true;
            }
        }
        if chests > 0 {
            // Treasure never interrupts the continuous run with a shop.
            self.open_treasures(chests);
            if self.flashes.len() < 96 {
                self.flashes.push(Flash {
                    pos: p,
                    age: 0.0,
                    radius: 100.0,
                    nova: true,
                });
            }
        }
        self.loot.retain(|l| {
            if l.kind != LootKind::Heal
                || (l.pos - p).length_sq() > 26.0_f32.powi(2)
                || self.player.hp >= self.player.max_hp
            {
                return true;
            }
            self.player.hp = (self.player.hp + 30.0).min(self.player.max_hp);
            false
        });
    }
}

#[cfg(test)]
mod flame_search_tests {
    use super::*;
    fn reference(g: &Game) -> Option<V2> {
        let p = g.player.pos;
        g.enemies
            .iter()
            .filter(|e| e.hp > 0.0 && (e.pos - p).length_sq() < 420.0_f32.powi(2))
            .min_by(|a, b| (a.pos - p).length_sq().total_cmp(&(b.pos - p).length_sq()))
            .map(|e| e.pos)
    }
    fn scene(count: usize, spread: f32) -> Game {
        let mut balance = crate::Balance::bundled().unwrap();
        balance.max_enemies = 1100;
        let mut g = Game::new(42, balance);
        for n in 0..count {
            g.spawn_enemy(0, g.player.pos);
            // Explicit query fixture, intentionally bypasses terrain placement.
            g.enemies[n].pos = g.player.pos
                + V2::new(
                    ((n * 997) % 2003) as f32 / 1001.0 * spread - spread,
                    ((n * 613) % 2011) as f32 / 1005.0 * spread - spread,
                );
            if n % 7 == 0 {
                g.enemies[n].hp = 0.0;
            }
        }
        g.rebuild_grid();
        g
    }
    #[test]
    fn fused_search_matches_linear_on_dense_sparse_and_negative_cells() {
        for count in [0, 1, 255, 256, 512, 1024] {
            for spread in [200.0, 900.0, 2500.0] {
                let mut g = scene(count, spread);
                for n in 0..32 {
                    g.player.pos = V2::new(-1000.0 + n as f32 * 67.0, 500.0 - n as f32 * 41.0);
                    assert_eq!(g.nearest_flame_target(), reference(&g));
                }
            }
        }
    }
    #[test]
    fn fused_search_keeps_first_tie_and_excludes_exact_boundary() {
        let mut g = scene(256, 2500.0);
        for e in &mut g.enemies {
            e.hp = 0.0;
        }
        let p = g.player.pos;
        g.enemies[3].hp = 10.0;
        g.enemies[3].pos = p + V2::new(420.0, 0.0);
        g.rebuild_grid();
        assert_eq!(g.nearest_flame_target(), None);
        g.enemies[3].pos = p + V2::new(80.0, 0.0);
        g.enemies[220].hp = 10.0;
        g.enemies[220].pos = p + V2::new(-80.0, 0.0);
        g.rebuild_grid();
        assert_eq!(g.nearest_flame_target(), Some(g.enemies[3].pos));
    }
    #[test]
    #[ignore = "CPU microbenchmark, explicit invocation, not a device FPS test"]
    fn search_microbenchmark() {
        use std::{hint::black_box, time::Instant};
        for count in [64, 256, 512, 1024] {
            for spread in [200.0, 900.0, 2500.0] {
                let g = scene(count, spread);
                assert_eq!(g.nearest_flame_target(), reference(&g));
                let start = Instant::now();
                for _ in 0..20000 {
                    black_box(reference(black_box(&g)));
                }
                let linear = start.elapsed().as_micros();
                let start = Instant::now();
                for _ in 0..20000 {
                    black_box(g.nearest_flame_target());
                }
                let fused = start.elapsed().as_micros();
                println!("count={count} spread={spread} linear_us={linear} fused_us={fused}");
            }
        }
    }
}
