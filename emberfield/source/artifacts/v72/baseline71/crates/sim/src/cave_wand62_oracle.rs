//! Allocating recursive reference for tests/audit example ONLY, not production.
use super::{Cast, MAX_READS, Projectile, Rune, Wand};
use std::collections::VecDeque;
struct Eval<'a> {
    w: &'a Wand,
    deck: VecDeque<usize>,
    discard: Vec<usize>,
    budget: f32,
    out: Cast,
    focus: i32,
    power: i32,
    delay: f32,
}
impl Eval<'_> {
    fn draw(&mut self, spell_draw: bool) {
        if self.deck.is_empty() {
            self.out.ends_cycle = true;
            if spell_draw && !self.discard.is_empty() {
                self.discard.sort_unstable();
                self.deck = self.discard.drain(..).collect();
                self.out.wrapped = true;
            } else {
                return;
            }
        }
        let Some(i) = self.deck.pop_front() else {
            return;
        };
        if self.deck.is_empty() {
            self.out.ends_cycle = true;
        }
        let r = self.w.deck[i];
        let cost = match r {
            Rune::Spark => 3.,
            Rune::Ember => 8.,
            Rune::Bomb => 24.,
            Rune::Twin => 4.,
            Rune::Focus => 2.,
            Rune::Power => 7.,
            Rune::Haste => 5.,
        };
        let j = self.out.reads;
        assert!(j < MAX_READS);
        self.out.slots[j] = i;
        self.out.reads += 1;
        if self.budget < cost {
            self.out.skipped[j] = true;
            self.discard.push(i);
            self.draw(false);
            return;
        }
        self.budget -= cost;
        self.out.cost += cost;
        assert_eq!(self.out.accepted_mask & (1 << i), 0);
        self.out.accepted_mask |= 1 << i;
        match r {
            Rune::Twin => {
                self.delay += 0.03;
                self.draw(true);
                self.draw(true);
            }
            Rune::Focus => {
                self.focus += 1;
                self.delay += 0.02;
                self.draw(true);
            }
            Rune::Power => {
                self.power += 1;
                self.delay += 0.06;
                self.out.cycle_delta += 0.08;
                self.draw(true);
            }
            Rune::Haste => {
                self.delay -= 0.09;
                self.out.cycle_delta -= 0.16;
                self.draw(true);
            }
            _ => {
                let (kind, speed, damage, delay, reload) = match r {
                    Rune::Ember => (1, 105., 7., 0.02, 0.03),
                    Rune::Bomb => (2, 70., 32., 0.12, 0.20),
                    _ => (0, 165., 9., 0., 0.),
                };
                self.out.projectiles[self.out.count] = Projectile {
                    kind,
                    speed,
                    damage,
                };
                self.out.count += 1;
                self.delay += delay;
                self.out.cycle_delta += reload;
            }
        }
    }
}
pub(super) fn evaluate(w: &Wand) -> Cast {
    let start = w.cursor.min(3);
    let mut e = Eval {
        w,
        deck: (start..3).collect(),
        discard: (0..start).collect(),
        budget: w.mana.max(0.),
        focus: 0,
        power: 0,
        delay: 0.,
        out: Cast {
            projectiles: [Projectile::default(); 3],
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
        },
    };
    e.draw(false);
    if e.out.accepted_mask != 0 {
        e.out.cast_delay = (w.delay + e.delay).max(1. / 30.);
    }
    if e.out.ends_cycle {
        e.out.recharge_time = (w.recharge + w.cycle_recharge + e.out.cycle_delta).max(1. / 30.);
    } else {
        e.out.next_cursor = *e.deck.front().unwrap();
    }
    for p in &mut e.out.projectiles[..e.out.count] {
        p.speed *= 1.35_f32.powi(e.focus) * 0.8_f32.powi(e.power);
        p.damage += 6. * e.power as f32;
    }
    if e.focus > 0 {
        e.out.spread = 0.035;
    }
    e.out
}
