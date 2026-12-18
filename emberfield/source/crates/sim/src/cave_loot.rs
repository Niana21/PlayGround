//! Original seeded wand sidegrades. No reroll on opening UI or replacing a wand.
use crate::{
    V2,
    cave::{Cave, Outcome, hash},
    cave_wand::{Rune, Wand},
    cave_world::{Biome, World},
};
#[derive(Clone, Debug)]
pub struct Offer {
    pub pos: V2,
    pub wand: Wand,
    pub price: u32,
    pub taken: bool,
    pub name: &'static str,
}
/// Separate hash domain: adding loot never changes terrain, routes or enemies.
pub fn generate(world: &World) -> Vec<Offer> {
    let mut sites: Vec<(V2, u32, u32)> = world
        .caches
        .iter()
        .enumerate()
        .filter(|(i, _)| i % 3 == 0)
        .map(|(i, c)| (c.pos, 0, i as u32))
        .collect();
    for (i, p) in world.seals.iter().enumerate() {
        for choice in 0..2 {
            sites.push((
                *p,
                18 + i as u32 * 12 + choice * 6,
                100 + i as u32 * 2 + choice,
            ));
        }
    }
    sites
        .into_iter()
        .map(|(pos, price, id)| {
            let h = hash(world.seed ^ 0x57414e44 ^ id.wrapping_mul(0x9e3779b9));
            let depth = match Biome::at(pos.y) {
                Biome::Mine => 0.,
                Biome::Cistern => 1.,
                Biome::Cinders => 2.,
            };
            let mut w = Wand::starter(0);
            let archetype = if id >= 100 {
                (hash(world.seed ^ 0x53484f50 ^ ((id - 100) / 2)) % 3 + (id - 100) % 2) % 3
            } else {
                h % 3
            };
            let jitter = ((h >> 8) % 13) as f32;
            let name = match archetype {
                0 => {
                    w.maximum = 60. + depth * 12. + jitter;
                    w.regen = 31. + depth * 5.;
                    w.delay = 0.11;
                    w.recharge = 0.38;
                    "РОДНИК"
                }
                1 => {
                    w.maximum = 175. + depth * 22. + jitter;
                    w.regen = 12. + depth * 3.;
                    w.delay = 0.22;
                    w.recharge = 0.65;
                    "СОСУД"
                }
                _ => {
                    w.maximum = 88. + depth * 14. + jitter;
                    w.regen = 19. + depth * 3.;
                    w.delay = 0.07;
                    w.recharge = 0.24;
                    "СТРИЖ"
                }
            };
            w.mana = w.maximum;
            w.deck = match (h >> 16) % 8 {
                0 => [Rune::Focus, Rune::Spark, Rune::Spark],
                1 => [Rune::Twin, Rune::Spark, Rune::Ember],
                2 => [Rune::Bomb, Rune::Focus, Rune::Ember],
                3 => [Rune::Focus, Rune::Ember, Rune::Bomb],
                4 => [Rune::Twin, Rune::Ember, Rune::Spark],
                5 => [Rune::Haste, Rune::Spark, Rune::Ember],
                6 => [Rune::Power, Rune::Twin, Rune::Spark],
                _ => [Rune::Spark, Rune::Twin, Rune::Ember],
            };
            Offer {
                pos,
                wand: w,
                price,
                taken: false,
                name,
            }
        })
        .collect()
}
impl Cave {
    pub fn exchange_in_reach(&self) -> bool {
        self.outcome == Outcome::Playing
            && self.exchange.as_ref().is_some_and(|(p, _)| {
                (self.pos - *p).length_sq() < 28_f32.powi(2)
                    && crate::cave::flask::visible(&self.field, self.pos, *p)
            })
    }
    pub fn reclaim_wand(&mut self, slot: usize) -> bool {
        if slot >= self.wands.len() || !self.exchange_in_reach() {
            return false;
        }
        let (_, old) = self.exchange.as_mut().unwrap();
        std::mem::swap(old, &mut self.wands[slot]);
        old.reset_cycle();
        self.wands[slot].reset_cycle();
        self.mana = self.wands[self.wand].mana;
        self.cooldown = self.wands[self.wand].wait();
        self.engineering.clear();
        true
    }
    pub fn offer_in_reach(&self, index: usize) -> bool {
        self.outcome == Outcome::Playing
            && self.offers.get(index).is_some_and(|o| {
                !o.taken
                    && (o.pos - self.pos).length_sq() < 28_f32.powi(2)
                    && crate::cave::flask::visible(&self.field, self.pos, o.pos)
            })
    }
    /// Validate everything before mutating. One previous wand stays at the exchange; no refund.
    pub fn take_offer(&mut self, index: usize, slot: usize) -> bool {
        if slot >= self.wands.len() || !self.offer_in_reach(index) {
            return false;
        }
        let offer = &mut self.offers[index];
        if self.gold < offer.price {
            return false;
        }
        self.gold -= offer.price;
        let mut wand = offer.wand.clone();
        // Taking a new wand isn't a way to bypass its first recharge.
        wand.reset_cycle();
        let old = std::mem::replace(&mut self.wands[slot], wand);
        self.exchange = Some((offer.pos, old));
        if slot == self.wand {
            self.mana = self.wands[slot].mana;
            self.cooldown = self.wands[slot].wait();
        }
        self.engineering.clear();
        self.fieldwork.spent = self.fieldwork.spent.saturating_add(offer.price as u64);
        self.fieldwork.purchases = self.fieldwork.purchases.saturating_add(1);
        self.fieldwork.log(
            self.depth,
            self.journey.ticks,
            crate::cave::fieldwork74::Event::Trade(offer.price),
        );
        offer.taken = true;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn signature(offers: &[Offer]) -> String {
        format!("{offers:?}")
    }
    #[test]
    fn same_seed_same_stock_and_different_seeds_vary() {
        let a = World::plan(41);
        assert_eq!(signature(&generate(&a)), signature(&generate(&a)));
        let unique: std::collections::BTreeSet<_> = (0..100)
            .map(|seed| signature(&generate(&World::plan(seed))))
            .collect();
        assert_eq!(unique.len(), 100);
    }
    #[test]
    fn every_generated_wand_casts_and_stats_bounded() {
        for seed in 0..100 {
            for o in generate(&World::plan(seed)) {
                let mut w = o.wand;
                assert!((60.0..=240.).contains(&w.maximum));
                assert!(w.regen >= 12. && w.delay >= 0.07 && w.recharge >= 0.24);
                assert!(w.editable_projectile());
                assert!(w.cast().is_some());
            }
        }
    }
    #[test]
    fn shops_have_two_distinct_tradeoffs_and_find_spawns_are_clear() {
        for seed in 0..32 {
            let c = Cave::new(seed);
            let paid: Vec<_> = c.offers.iter().filter(|o| o.price > 0).collect();
            assert_eq!(paid.len(), 6);
            for pair in paid.chunks(2) {
                assert_ne!(pair[0].name, pair[1].name);
            }
            for o in &c.offers {
                assert!(!c.blocked(o.pos), "seed {seed} {:?}", o.pos);
            }
        }
    }
    #[test]
    fn purchase_is_atomic_single_use_and_not_free() {
        let mut c = Cave::new(41);
        let i = c.offers.iter().position(|o| o.price > 0).unwrap();
        c.pos = c.offers[i].pos;
        c.field
            .disk(c.pos.x as i32, c.pos.y as i32, 2, crate::cave::Matter::Air);
        let old = format!("{:?}", c.wands);
        let price = c.offers[i].price;
        c.gold = price - 1;
        assert!(!c.take_offer(i, 0));
        assert_eq!(c.gold, price - 1);
        assert_eq!(format!("{:?}", c.wands), old);
        assert!(!c.offers[i].taken);
        c.gold = price + 7;
        assert!(c.take_offer(i, 0));
        assert_eq!(c.gold, 7);
        assert!(c.wands[0].recharging());
        assert!(!c.take_offer(i, 1));
        assert_eq!(c.gold, 7);
    }
    #[test]
    fn free_find_requires_range_los_and_living_player() {
        let mut c = Cave::new(41);
        let i = c.offers.iter().position(|o| o.price == 0).unwrap();
        let p = c.offers[i].pos;
        c.pos = p + V2::new(100., 0.);
        assert!(!c.take_offer(i, 0));
        c.pos = p + V2::new(20., 0.);
        c.field.rect(
            p.x as i32 - 2,
            p.y as i32 - 10,
            25,
            20,
            crate::cave::Matter::Air,
        );
        c.field.rect(
            p.x as i32 + 10,
            p.y as i32 - 10,
            2,
            20,
            crate::cave::Matter::Bedrock,
        );
        assert!(!c.take_offer(i, 0));
        c.pos = p;
        c.outcome = Outcome::Dead;
        assert!(!c.take_offer(i, 0));
        c.outcome = Outcome::Playing;
        assert!(!c.take_offer(usize::MAX, 0));
        assert!(!c.take_offer(i, 3));
        assert!(c.take_offer(i, 2));
        assert_eq!(c.gold, 0);
    }
    #[test]
    fn taking_does_not_modify_other_slots_or_terrain() {
        let mut c = Cave::new(778);
        let i = c.offers.iter().position(|o| o.price == 0).unwrap();
        c.pos = c.offers[i].pos;
        let old = format!("{:?}{:?}", c.wands[0], c.wands[2]);
        let cells = c.field.cells.clone();
        assert!(c.take_offer(i, 1));
        assert_eq!(format!("{:?}{:?}", c.wands[0], c.wands[2]), old);
        assert_eq!(c.field.cells, cells);
    }
}
