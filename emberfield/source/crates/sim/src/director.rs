//! Continuous pressure, not discrete waves or shop breaks.
//! All values are our five-minute tuning, not Vampire Survivors' spawn tables.
use crate::{Game, V2, is_boss, stage, world::Biome};

pub const CLEANUP_TICKS: u64 = 15;
pub const MAX_REFILL: usize = 6;
pub const EVENT_COUNT: usize = 5;
pub const EVENT_WARNING: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pressure {
    pub act: usize,
    pub floor: usize,
    pub ceiling: usize,
    pub batch: usize,
    pub interval: f32,
    pub easing: bool,
}
/// Explicit ordinary-population budget leaves headroom for events/elites/bosses.
/// A low kill rate never causes an unbounded attempt to 'fill the minimum'.
pub fn pressure(elapsed: f32, base_interval: f32, hard_cap: usize) -> Pressure {
    let time = if elapsed.is_finite() {
        elapsed.max(0.0)
    } else {
        0.0
    };
    let act = ((time / 60.0) as usize).min(4);
    let easing = time.rem_euclid(20.0) >= 14.0;
    let ceiling = [50, 80, 115, 150, 190][act].min(hard_cap.saturating_sub(2));
    let floor = ([8, 18, 30, 44, 60][act] / if easing { 2 } else { 1 }).min(ceiling);
    Pressure {
        act,
        floor,
        ceiling,
        batch: act + 1,
        interval: base_interval / [1.0, 1.25, 1.6, 1.9, 2.2][act] * if easing { 2.0 } else { 1.0 },
        easing,
    }
}
impl Pressure {
    pub fn request(self, ordinary: usize, all: usize, hard_cap: usize) -> usize {
        self.batch
            .max(self.floor.saturating_sub(ordinary))
            .min(MAX_REFILL)
            .min(self.ceiling.saturating_sub(ordinary))
            .min(hard_cap.saturating_sub(2).saturating_sub(all))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formation {
    Flank,
    Pincer,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Incursion {
    pub index: usize,
    pub starts_at: f32,
    pub formation: Formation,
    pub side: u32,
    pub total: usize,
}
impl Incursion {
    pub fn at(biome: Biome, index: usize) -> Option<Self> {
        if index >= EVENT_COUNT {
            return None;
        }
        let rotation = (index + biome.index()) as u32;
        let side = match biome {
            Biome::Crypt => rotation % 2,
            Biome::Storm => 2 + rotation % 2,
            _ => rotation % 4,
        };
        Some(Self {
            index,
            starts_at: 45.0 + index as f32 * 60.0,
            formation: if rotation.is_multiple_of(2) {
                Formation::Flank
            } else {
                Formation::Pincer
            },
            side,
            total: 8 + index * 4,
        })
    }
    /// The early incursion remains gentle; later acts introduce more of this
    /// biome's existing specialist, without increasing totals, burst size or caps.
    pub fn enemy_kind(self, biome: Biome, n: usize) -> usize {
        let stride = [4, 4, 3, 2, 2][self.index.min(EVENT_COUNT - 1)];
        stage::species(biome)[usize::from(n % stride == stride - 1)]
    }
    pub fn side_for(self, n: usize) -> u32 {
        if self.formation == Formation::Pincer && n % 2 == 1 {
            self.side ^ 1
        } else {
            self.side
        }
    }
    /// Formation avoids the very corners. All spawns still go through world collision resolution.
    pub fn lane(self, n: usize) -> f32 {
        -0.75 + 1.5 * (n as f32 + 0.5) / self.total as f32
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub clock: f32,
    pub event_index: usize,
    pub burst: usize,
}

impl Game {
    pub fn pressure(&self) -> Pressure {
        pressure(
            self.elapsed,
            self.balance.spawn_interval,
            self.balance.max_enemies,
        )
    }
    /// Warning/active feedback uses game time, so pauses/level-up do not eat the warning.
    pub fn incursion(&self) -> Option<(Incursion, f32)> {
        let i = (self.elapsed.max(0.0) / 60.0) as usize;
        let event = Incursion::at(self.biome, i)?;
        let left = event.starts_at - self.elapsed;
        if (-3.0..=EVENT_WARNING).contains(&left) {
            Some((event, left.max(0.0)))
        } else {
            None
        }
    }
    pub(crate) fn director_tick(&mut self) {
        if self.ticks.is_multiple_of(CLEANUP_TICKS) {
            self.recycle_distant();
        }
        let p = self.pressure();
        self.director.clock -= crate::DT;
        if self.director.clock <= 0.0 {
            self.director.clock = p.interval;
            let ordinary = self
                .enemies
                .iter()
                .filter(|e| e.hp > 0.0 && !e.elite && !is_boss(e.kind))
                .count();
            let count = p.request(ordinary, self.enemies.len(), self.balance.max_enemies);
            for _ in 0..count {
                let roll = self.rng.unit();
                let kind = self.biome.enemy(roll, self.elapsed);
                self.spawn_edge(kind);
            }
        }
        // A full pool cannot mark a boss as spawned forever without actually creating it.
        if !self.boss_spawned && self.elapsed >= self.balance.boss_at {
            let before = self.enemies.len();
            self.spawn_edge(self.biome.boss());
            self.boss_spawned = self.enemies.len() > before;
        }
        if self.elapsed >= self.elite_clock {
            let before = self.enemies.len();
            self.spawn_edge_scaled(stage::species(self.biome)[0], 1.2);
            if self.enemies.len() > before {
                let e = self.enemies.last_mut().unwrap();
                e.elite = true;
                e.hp *= 3.0;
                e.max_hp = e.hp;
                e.xp *= 3;
                self.elite_clock = self.elapsed + 60.0;
            } else {
                self.elite_clock = self.elapsed + 1.0;
            }
        }
        self.incursion_tick();
    }
    fn incursion_tick(&mut self) {
        let index = (self.elapsed / 60.0) as usize;
        if self.director.event_index != index {
            self.director.event_index = index;
            self.director.burst = 0;
        }
        let Some(event) = Incursion::at(self.biome, index) else {
            return;
        };
        let age = self.elapsed - event.starts_at;
        if !(0.0..2.4).contains(&age) {
            return;
        }
        let burst = ((age / 0.6) as usize).min(3);
        if burst < self.director.burst {
            return;
        }
        // No delayed backlog or frame-time spike after jumping a debug clock.
        self.director.burst = burst + 1;
        let per_burst = event.total / 4;
        for n in burst * per_burst..(burst + 1) * per_burst {
            if self.enemies.len() >= self.balance.max_enemies.saturating_sub(1) {
                break;
            }
            let kind = event.enemy_kind(self.biome, n);
            let before = self.enemies.len();
            self.spawn_from_edge(kind, event.side_for(n), event.lane(n));
            if self.enemies.len() > before {
                self.metrics.event_spawns += 1;
            }
        }
    }
    fn recycle_distant(&mut self) {
        let outer = V2::new(
            self.view_half.x * 2.5 + 256.0,
            self.view_half.y * 2.5 + 256.0,
        );
        let player = self.player.pos;
        let before = self.enemies.len();
        self.enemies.retain(|e| {
            let d = e.pos - player;
            e.hp <= 0.0
                || e.elite
                || is_boss(e.kind)
                || (d.x.abs() <= outer.x && d.y.abs() <= outer.y)
        });
        // A cull is not a kill: no XP, loot, remains, progression or death-triggered splits.
        self.metrics.distant_culls += (before - self.enemies.len()) as u64;
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let d = e.pos - player;
            if e.hp <= 0.0 || (d.x.abs() <= outer.x && d.y.abs() <= outer.y) {
                continue;
            }
            let side = if d.x.abs() / outer.x >= d.y.abs() / outer.y {
                u32::from(d.x > 0.0)
            } else {
                2 + u32::from(d.y > 0.0)
            };
            let Some(pos) = self.edge_position(e.kind, side, 0.0) else {
                continue;
            };
            let e = &mut self.enemies[i];
            e.pos = pos;
            e.prev = pos;
            e.target = pos;
            e.windup = 0.0;
            e.action_left = 0.0;
            e.dash_left = 0.0;
            e.dash_dir = V2::ZERO;
            e.attack_clock = e.attack_clock.max(1.2);
            self.metrics.priority_returns += 1;
        }
    }
}

#[cfg(test)]
mod footprint_regressions {
    use super::*;
    #[test]
    fn elite_spawn_uses_final_footprint_before_placement() {
        let mut checked = 0;
        for biome in crate::world::Biome::ALL {
            for seed in [1, 42, 77, 999, 65537] {
                let mut g = Game::in_biome(seed, crate::Balance::bundled().unwrap(), biome);
                for n in 0..96 {
                    g.enemies.clear();
                    g.player.pos = crate::world::resolve(
                        seed,
                        biome,
                        V2::new((n as f32 * 283.0) - 9000.0, (n as f32 * 197.0) - 7000.0),
                        10.0,
                    );
                    g.elite_clock = 0.0;
                    g.director_tick();
                    let e = g
                        .enemies
                        .iter()
                        .find(|e| e.elite)
                        .expect("elite must spawn");
                    assert_eq!(
                        crate::world::resolve(seed, biome, e.pos, e.radius),
                        e.pos,
                        "enlarged body overlaps geometry: {biome:?} seed{seed} sample{n}"
                    );
                    assert_eq!(e.prev, e.pos);
                    let d = e.pos - g.player.pos;
                    assert!(
                        d.x.abs() > g.view_half.x + e.radius + 8.0
                            || d.y.abs() > g.view_half.y + e.radius + 8.0,
                        "elite appeared inside camera: {biome:?} seed{seed} sample{n}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 3840);
    }
}
