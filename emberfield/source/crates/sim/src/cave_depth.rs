//! Explicit gated floor transition. No disk save, no hidden per-tick respawn.
use super::*;
/// Top of the deepest chamber row. From here down the bottom gate reads the
/// carried seals: the way onward is "down", not a climb back to the surface.
pub const DEEP_GATE_Y: f32 =
    (crate::cave_world::GRID_TOP + (crate::cave_world::ROWS - 1) * 120) as f32;
impl Cave {
    /// True while standing in the bottom gate zone with every seal carried.
    pub fn deep_gate_open(&self) -> bool {
        self.outcome == Outcome::Playing
            && self.pos.y >= DEEP_GATE_Y
            && self.relics.iter().all(|v| *v)
    }
    /// Called only after actual three-seal gate completion. Build replacement
    /// before swapping; exact wand mana/cursors/timers and HP/gold carry over.
    pub fn descend(&mut self) -> bool {
        let gate = self.outcome == Outcome::Escaped || self.deep_gate_open();
        if !gate || !self.relics.iter().all(|v| *v) || !self.hp.is_finite() || self.hp <= 0. {
            return false;
        }
        let Some(depth) = self.depth.checked_add(1) else {
            return false;
        };
        let seed = self
            .run_seed
            .wrapping_add((depth - 1).wrapping_mul(0x9e3779b9));
        let mut next = Self::new(seed);
        // Only the initial run begins outdoors. Later gates lead directly to
        // the new map's underground entry refuge, retaining actual positions.
        next.pos = next.world.rooms[next.world.start_room].center;
        next.world.spawn = next.pos;
        next.world.benches[0] = next.pos;
        next.depth = depth;
        next.run_seed = self.run_seed;
        next.fieldwork = self
            .fieldwork
            .carried(depth, self.journey.ticks, self.journey.rests);
        next.journey = self.journey.clone();
        next.journey.deepest = depth;
        next.wands = self.wands.clone();
        next.flask = self.flask.clone();
        next.wand = self.wand.min(2);
        next.hp = self.hp.min(100.);
        next.gold = self.gold;
        next.mana = next.wands[next.wand].mana;
        next.cooldown = next.wands[next.wand].wait();
        next.wetness = self.wetness;
        next.oil_coat = self.oil_coat;
        next.burning = self.burning;
        next.burn_tick = self.burn_tick;
        // Dry entry ledge restores flight/breath only, never HP/mana. Statuses
        // and pending spell timers persist; in-flight objects belong to old floor.
        let tier = (depth - 1).min(6) as f32;
        for foe in &mut next.foes {
            foe.hp += tier * 2.;
        }
        *self = next;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_gate_is_transactional() {
        let mut c = Cave::new(41);
        c.gold = 81;
        let p = c.pos;
        assert!(!c.descend());
        assert_eq!(c.pos, p);
        assert_eq!(c.gold, 81);
        assert_eq!(c.depth, 1);
    }
    #[test]
    fn death_cannot_be_used_as_descent() {
        let mut c = Cave::new(41);
        c.outcome = Outcome::Dead;
        c.relics = [true; 3];
        assert!(!c.descend());
        c.outcome = Outcome::Escaped;
        c.hp = 0.;
        assert!(!c.descend());
    }
    #[test]
    fn all_seals_are_still_required() {
        let mut c = Cave::new(41);
        c.outcome = Outcome::Escaped;
        assert!(!c.descend());
    }
    #[test]
    fn deep_gate_opens_the_next_floor_without_climbing_back() {
        let mut c = Cave::new(41);
        c.relics = [true, true, true];
        c.pos.y = DEEP_GATE_Y + 12.;
        assert!(c.descend());
        assert_eq!(c.depth, 2);
        assert_eq!(c.outcome, Outcome::Playing);
    }
    #[test]
    fn deep_gate_still_requires_every_seal_and_the_bottom_zone() {
        let mut c = Cave::new(41);
        c.pos.y = DEEP_GATE_Y + 12.;
        assert!(!c.descend());
        c.relics = [true, true, true];
        c.pos.y = DEEP_GATE_Y - 12.;
        assert!(!c.descend());
    }
    #[test]
    fn transition_carries_exact_loadout_resources_and_status() {
        let mut c = Cave::new(41);
        c.relics = [true; 3];
        c.outcome = Outcome::Escaped;
        c.hp = 37.;
        c.gold = 97;
        c.wand = 2;
        c.wands[2].mana = 17.;
        c.wands[2].cast();
        c.wetness = 0.7;
        c.burning = 0.4;
        c.burn_tick = 0.2;
        let before = format!("{:?}", c.wands);
        assert!(c.descend());
        assert_eq!(before, format!("{:?}", c.wands));
        assert_eq!(c.hp, 37.);
        assert_eq!(c.gold, 97);
        assert_eq!(c.wand, 2);
        assert_eq!(c.burning, 0.4);
        assert_eq!(c.wetness, 0.7);
        assert_eq!(c.relics, [false; 3]);
        assert_eq!(c.outcome, Outcome::Playing);
        assert_eq!(c.depth, 2);
        assert_eq!(c.pos, c.world.spawn);
        assert_eq!(c.tick, 0);
        assert!(c.shots.is_empty());
    }
    #[test]
    fn floors_are_repeatable_and_distinct() {
        let mut a = Cave::new(u32::MAX);
        let mut seeds = std::collections::BTreeSet::new();
        for depth in 1..=6 {
            assert_eq!(a.depth, depth);
            assert!(seeds.insert(a.world.seed));
            let b = Cave::new(a.world.seed);
            assert_eq!(
                a.field.cells.iter().map(|c| c.mat as u64).sum::<u64>(),
                b.field.cells.iter().map(|c| c.mat as u64).sum::<u64>()
            );
            a.relics = [true; 3];
            a.outcome = Outcome::Escaped;
            assert!(a.descend());
        }
    }
    #[test]
    fn depth_overflow_is_a_noop() {
        let mut c = Cave::new(0);
        c.depth = u32::MAX;
        c.relics = [true; 3];
        c.outcome = Outcome::Escaped;
        assert!(!c.descend());
        assert_eq!(c.depth, u32::MAX);
    }
}
