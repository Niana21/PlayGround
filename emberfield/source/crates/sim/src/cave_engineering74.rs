//! Deck-only undo. Never restores resource/timer/ownership snapshots.
use super::*;
use crate::cave_wand::Rune;
#[derive(Clone, Copy, Debug)]
pub struct Edit {
    pub wand: usize,
    pub deck: [Rune; 3],
}
#[derive(Default, Debug)]
pub struct Engineering {
    pub undo: Vec<Edit>,
}
impl Engineering {
    pub fn remember(&mut self, wand: usize, deck: [Rune; 3]) {
        if self.undo.len() == 8 {
            self.undo.remove(0);
        }
        self.undo.push(Edit { wand, deck });
    }
    pub fn clear(&mut self) {
        self.undo.clear();
    }
}
impl Cave {
    pub(super) fn sync_wand(&mut self) {
        self.mana = self.wands[self.wand].mana;
        self.cooldown = self.wands[self.wand].wait();
    }
    pub fn set_rune(&mut self, wand: usize, slot: usize, rune: Rune) -> bool {
        if !self.can_edit() || wand >= 3 || slot >= 3 || self.wands[wand].deck[slot] == rune {
            return false;
        }
        let old = self.wands[wand].deck;
        self.wands[wand].edit(slot, rune);
        self.engineering.remember(wand, old);
        self.fieldwork.tasks |= 32;
        self.sync_wand();
        true
    }
    pub fn undo_runes(&mut self) -> bool {
        if !self.can_edit() {
            return false;
        }
        let Some(e) = self.engineering.undo.pop() else {
            return false;
        };
        self.wands[e.wand].deck = e.deck;
        self.wands[e.wand].reset_cycle();
        self.sync_wand();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn bench() -> Cave {
        let mut g = Cave::new(41);
        g.field = Field::empty();
        g.world.benches = vec![g.pos];
        g
    }
    #[test]
    fn explicit_choice_and_undo_do_not_refill_or_shorten_wait() {
        let mut g = bench();
        let old = g.wands[0].deck;
        g.wands[0].mana = 11.;
        g.wands[0].edit(0, Rune::Bomb);
        let wait = g.wands[0].wait();
        assert!(g.set_rune(0, 1, Rune::Homing));
        assert!(g.undo_runes());
        assert_eq!(g.wands[0].mana, 11.);
        assert!(g.wands[0].wait() >= wait);
        assert_eq!(g.wands[0].deck[1], old[1]);
        assert_eq!(g.mana, 11.);
    }
    #[test]
    fn undo_requires_access_and_is_bounded() {
        let mut g = bench();
        for _ in 0..30 {
            g.edit_rune(0, 0);
        }
        assert_eq!(g.engineering.undo.len(), 8);
        g.pos.x += 100.;
        assert!(!g.undo_runes());
        assert_eq!(g.engineering.undo.len(), 8);
    }
    #[test]
    fn no_op_cannot_add_history() {
        let mut g = bench();
        let r = g.wands[0].deck[0];
        assert!(!g.set_rune(0, 0, r));
        assert!(g.engineering.undo.is_empty());
    }
}
