//! Bounded original non-shuffle casting interpreter. Three physical cards,
//! Deck/hand/discard draws with per-card mana; no recursion/heap allocation.
pub const SLOTS: usize = 3;
/// At most SLOTS successful actions; each draw chain skips <= SLOTS cards.
pub const MAX_READS: usize = SLOTS * (SLOTS + 1);
const MIN_WAIT: f32 = 1. / 30.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rune {
    Spark,
    Ember,
    Bomb,
    Twin,
    Focus,
    Power,
    Haste,
    Dig,
    Bounce,
    Lifetime,
    Gravity,
    Homing,
    Damper,
    Mana,
    Pierce,
    Empty,
}
impl Rune {
    pub const ALL: [Self; 16] = [
        Self::Spark,
        Self::Ember,
        Self::Bomb,
        Self::Twin,
        Self::Focus,
        Self::Power,
        Self::Haste,
        Self::Dig,
        Self::Bounce,
        Self::Lifetime,
        Self::Gravity,
        Self::Homing,
        Self::Damper,
        Self::Mana,
        Self::Pierce,
        Self::Empty,
    ];
    pub fn mana_cost(self) -> f32 {
        match self {
            Self::Spark => 3.,
            Self::Ember => 8.,
            Self::Bomb => 24.,
            Self::Twin => 4.,
            Self::Focus => 2.,
            Self::Power => 7.,
            Self::Haste => 5.,
            Self::Dig => 2.,
            Self::Bounce => 6.,
            Self::Lifetime => 16.,
            Self::Gravity => 3.,
            Self::Homing => 18.,
            Self::Damper => 5.,
            Self::Mana => -30.,
            Self::Pierce => 14.,
            Self::Empty => 0.,
        }
    }
    pub fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|r| *r == self).unwrap() + 1) % Self::ALL.len()]
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Spark => "ИСКРА",
            Self::Ember => "УГОЛЬ",
            Self::Bomb => "БОМБА",
            Self::Twin => "ЗАЛП-2",
            Self::Focus => "ФОКУС",
            Self::Power => "НАТИСК",
            Self::Haste => "РИТМ",
            Self::Dig => "БУР",
            Self::Bounce => "ОТСКОК",
            Self::Lifetime => "ДОЛГОЛЕТИЕ",
            Self::Gravity => "ТЯЖЕСТЬ",
            Self::Homing => "НАВЕДЕНИЕ",
            Self::Damper => "ГАСИТЕЛЬ",
            Self::Mana => "ПРИТОК",
            Self::Pierce => "ПРОБОЙ РЯДА",
            Self::Empty => "ПУСТО",
        }
    }
    pub fn projectile(self) -> bool {
        matches!(self, Self::Spark | Self::Ember | Self::Bomb | Self::Dig)
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::Dig => "БУР: 2маны, 4урона, короткое копание мягкой породы; без взрыва.",
            Self::Bounce => "ОТСКОК: 6маны, до 3 отражений от стен; не от врагов.",
            Self::Lifetime => "ДОЛГОЛЕТИЕ: 16маны, +1с жизни/фитиля; +0,08с каст.",
            Self::Gravity => "ТЯЖЕСТЬ: 3маны, ускорение вниз +120; дуга без роста урона.",
            Self::Homing => "НАВЕДЕНИЕ: 18маны, сила к видимой снаряду цели в радиусе 56.",
            Self::Damper => "ГАСИТЕЛЬ: 5маны, -24 отдачи группы; не тормозит снаряд.",
            Self::Mana => "ПРИТОК: +30маны при чтении, +0,17с каст; не скидка назад.",
            Self::Pierce => "ПРОБОЙ РЯДА: 14маны, до 3 разных целей, x0,65урона; стены держат.",
            Self::Empty => "ПУСТО: физический пустой слот, не расходует ману/чтение.",
            Self::Spark => "ИСКРА: 3маны, 9урона, скорость165.",
            Self::Ember => "УГОЛЬ: 8маны, 7урона, поджог; +0,02с каст/+0,03с цикл.",
            Self::Bomb => "БОМБА: 24маны, взрыв; +0,12с каст/+0,20с цикл.",
            Self::Twin => "ЗАЛП-2: 4маны, читает две ветви; НЕ копирует снаряд.",
            Self::Focus => "ФОКУС: 2маны, скорость x1,35/уже веер всей группы.",
            Self::Power => "НАТИСК: 7маны, +6урона, скорость x0,8; медленнее каст/цикл.",
            Self::Haste => "РИТМ: 5маны, -0,09с каст/-0,16с цикл; дороже каждый залп.",
        }
    }
}
/// Bounded flight modifiers; no per-projectile allocation or target lists.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    pub bounces: u8,
    pub gravity: f32,
    pub homing: bool,
    pub pierce: u8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Projectile {
    pub life: f32,
    pub flight: Flight,
    pub kind: u8,
    pub speed: f32,
    pub damage: f32,
}
/// Pure plan, also the committed cast receipt. Trailing unused array entries
/// are zeroed; all timings and costs are production values, not UI estimates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub recoil: f32,
    pub projectiles: [Projectile; SLOTS],
    pub count: usize,
    pub spread: f32,
    pub cost: f32,
    pub cast_delay: f32,
    pub recharge_time: f32,
    pub cycle_delta: f32,
    pub ends_cycle: bool,
    pub wrapped: bool,
    pub slots: [usize; MAX_READS],
    pub skipped: [bool; MAX_READS],
    pub accepted_mask: u8,
    pub reads: usize,
    pub next_cursor: usize,
}
impl Cast {
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles[..self.count]
    }
    pub fn wait_after(&self) -> f32 {
        self.cast_delay.max(self.recharge_time)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Wand {
    pub deck: [Rune; SLOTS],
    pub cursor: usize,
    pub mana: f32,
    pub maximum: f32,
    pub regen: f32,
    pub cast_wait: f32,
    pub recharge_wait: f32,
    pub cycle_recharge: f32,
    pub delay: f32,
    pub recharge: f32,
}
impl Wand {
    pub fn starter(i: usize) -> Self {
        let (deck, maximum, regen, delay, recharge) = match i {
            1 => (
                [Rune::Focus, Rune::Ember, Rune::Ember],
                120.,
                20.,
                0.20,
                0.55,
            ),
            2 => ([Rune::Bomb, Rune::Spark, Rune::Bomb], 140., 24., 0.32, 1.1),
            _ => ([Rune::Spark; SLOTS], 100., 24., 0.13, 0.30),
        };
        Self {
            deck,
            cursor: 0,
            mana: maximum,
            maximum,
            regen,
            cast_wait: 0.,
            recharge_wait: 0.,
            cycle_recharge: 0.,
            delay,
            recharge,
        }
    }
    pub fn wait(&self) -> f32 {
        self.cast_wait.max(self.recharge_wait)
    }
    pub fn recharging(&self) -> bool {
        self.recharge_wait > 0.
    }
    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.mana = (self.mana + self.regen * dt).min(self.maximum);
        self.cast_wait = (self.cast_wait - dt).max(0.);
        self.recharge_wait = (self.recharge_wait - dt).max(0.);
    }
    pub fn editable_projectile(&self) -> bool {
        self.deck.iter().any(|r| r.projectile())
    }
    /// Reset deck state without refilling mana or shortening a pending timer.
    pub fn reset_cycle(&mut self) {
        self.cursor = 0;
        self.cycle_recharge = 0.;
        self.recharge_wait = self.recharge_wait.max(self.recharge.max(MIN_WAIT));
    }
    pub fn edit(&mut self, slot: usize, rune: Rune) -> bool {
        if slot >= SLOTS {
            return false;
        }
        self.deck[slot] = rune;
        self.reset_cycle();
        true
    }
    /// A true permutation, never a free refill or a timer reset exploit.
    pub fn swap_slots(&mut self, a: usize, b: usize) -> bool {
        if a >= SLOTS || b >= SLOTS || a == b {
            return false;
        }
        self.deck.swap(a, b);
        self.reset_cycle();
        true
    }
    /// Ideal fully funded plan; use preview_available for the current mana.
    /// Successful actions enter Hand; unaffordable cards enter Discard early.
    pub fn preview(&self) -> Cast {
        self.compile(f32::INFINITY)
    }
    /// Pure current-mana plan; waiting timers do not change the prediction.
    pub fn preview_available(&self) -> Cast {
        self.compile(if self.mana.is_finite() {
            self.mana.max(0.).min(self.maximum)
        } else {
            0.
        })
    }
    fn compile(&self, mut budget: f32) -> Cast {
        let start = self.cursor.min(SLOTS);
        let occupied = self.deck.iter().enumerate().fold(0u8, |mask, (i, r)| {
            mask | if *r == Rune::Empty { 0 } else { 1 << i }
        });
        let mut deck = occupied & !((1u8 << start) - 1);
        let mut discard = occupied & !deck;
        // LIFO draw continuations model nested spell draw vs wand-only retry.
        // Every successful Twin adds at most one outstanding continuation.
        let mut tasks = [false; SLOTS + 2];
        let mut pending = 1;
        let mut focus = 0;
        let mut power = 0;
        let mut cast_delta = 0.;
        let mut flight = Flight::default();
        let mut lifetime = 0.;
        let mut damper = 0.;
        let mut out = Cast {
            recoil: 0.,
            projectiles: [Projectile::default(); SLOTS],
            count: 0,
            spread: 0.13,
            cost: 0.,
            cast_delay: 0.,
            recharge_time: 0.,
            cycle_delta: 0.,
            ends_cycle: false,
            wrapped: false,
            slots: [0; MAX_READS],
            skipped: [false; MAX_READS],
            accepted_mask: 0,
            reads: 0,
            next_cursor: 0,
        };
        while pending > 0 {
            pending -= 1;
            let can_wrap = tasks[pending];
            if deck == 0 {
                out.ends_cycle = true;
                if can_wrap && discard != 0 {
                    deck = discard;
                    discard = 0;
                    out.wrapped = true;
                } else {
                    continue;
                }
            }
            let index = deck.trailing_zeros() as usize;
            deck &= !(1 << index);
            if deck == 0 {
                out.ends_cycle = true;
            }
            debug_assert!(out.reads < MAX_READS);
            let rune = self.deck[index];
            let cost = rune.mana_cost();
            out.slots[out.reads] = index;
            if budget < cost {
                out.skipped[out.reads] = true;
                out.reads += 1;
                discard |= 1 << index;
                tasks[pending] = false;
                pending += 1;
                continue;
            }
            out.reads += 1;
            out.accepted_mask |= 1 << index;
            budget -= cost;
            out.cost += cost;
            let children = match rune {
                Rune::Twin => 2,
                r if !r.projectile() => 1,
                _ => 0,
            };
            for _ in 0..children {
                tasks[pending] = true;
                pending += 1;
            }
            match rune {
                Rune::Bounce => {
                    flight.bounces = (flight.bounces + 3).min(6);
                }
                Rune::Lifetime => {
                    lifetime += 1.;
                    cast_delta += 0.08;
                }
                Rune::Gravity => {
                    flight.gravity += 120.;
                }
                Rune::Homing => {
                    flight.homing = true;
                    cast_delta += 0.04;
                }
                Rune::Damper => {
                    damper += 24.;
                }
                Rune::Mana => {
                    cast_delta += 0.17;
                }
                Rune::Pierce => {
                    flight.pierce = 2;
                    cast_delta += 0.05;
                }
                Rune::Empty => unreachable!("empty slots never enter Deck"),
                Rune::Twin => {
                    cast_delta += 0.03;
                }
                Rune::Focus => {
                    focus += 1;
                    cast_delta += 0.02;
                }
                Rune::Power => {
                    power += 1;
                    cast_delta += 0.06;
                    out.cycle_delta += 0.08;
                }
                Rune::Haste => {
                    cast_delta -= 0.09;
                    out.cycle_delta -= 0.16;
                }
                _ => {
                    let (kind, speed, damage, delay, recharge) = match rune {
                        Rune::Ember => (1, 105., 7., 0.02, 0.03),
                        Rune::Bomb => (2, 70., 32., 0.12, 0.20),
                        Rune::Dig => (5, 65., 4., 0.02, -0.05),
                        _ => (0, 165., 9., 0., 0.),
                    };
                    out.projectiles[out.count] = Projectile {
                        life: match kind {
                            2 => 1.45,
                            5 => 0.16,
                            _ => 1.6,
                        },
                        flight: Flight::default(),
                        kind,
                        speed,
                        damage,
                    };
                    out.count += 1;
                    out.recoil += match kind {
                        2 => 16.,
                        5 => 1.,
                        _ => 0.,
                    };
                    cast_delta += delay;
                    out.cycle_delta += recharge;
                }
            }
        }
        out.next_cursor = if out.ends_cycle {
            0
        } else {
            deck.trailing_zeros() as usize
        };
        if out.accepted_mask != 0 {
            out.cast_delay = (self.delay + cast_delta).max(MIN_WAIT);
            for p in &mut out.projectiles[..out.count] {
                p.speed *= 1.35_f32.powi(focus) * 0.8_f32.powi(power);
                p.damage += 6. * power as f32;
                p.life = (p.life + lifetime).min(4.);
                p.flight = flight;
                if flight.pierce > 0 && p.kind != 2 {
                    p.damage *= 0.65;
                }
            }
            out.recoil = (out.recoil + 6. * power as f32 - damper).clamp(0., 48.);
            if focus > 0 {
                out.spread = 0.035;
            }
        }
        if out.ends_cycle {
            out.recharge_time =
                (self.recharge + self.cycle_recharge + out.cycle_delta).max(MIN_WAIT);
        }
        out
    }
    pub fn next_cost(&self) -> Option<f32> {
        let p = self.preview();
        (p.count > 0).then_some(p.cost)
    }
    pub fn cast(&mut self) -> Option<Cast> {
        self.cast_with_capacity(SLOTS)
    }
    /// A full projectile pool rolls back the entire attempt. Mana is paid
    /// per accepted card; skips advance the draw without charging that card.
    pub fn cast_with_capacity(&mut self, capacity: usize) -> Option<Cast> {
        if self.wait() > 0. || !self.mana.is_finite() || self.mana < 0. {
            return None;
        }
        let plan = self.preview_available();
        if plan.count > capacity {
            return None;
        }
        self.mana = self.mana.min(self.maximum) - plan.cost;
        self.cursor = plan.next_cursor;
        self.cast_wait = plan.cast_delay;
        self.recharge_wait = plan.recharge_time;
        self.cycle_recharge = if plan.ends_cycle {
            0.
        } else {
            self.cycle_recharge + plan.cycle_delta
        };
        (plan.count > 0).then_some(plan)
    }
}
#[cfg(test)]
#[path = "cave_wand_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cave_wand62_tests.rs"]
mod tests62;
