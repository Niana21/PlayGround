//! Run-only, fixed-size surplus for capped ground chests. No new ground entities.
use crate::{
    Game, V2,
    arsenal::{Loot, LootKind},
};
pub const MAX_GROUND_LOOT: usize = 32;
pub const MAX_TREASURES_PER_TICK: usize = 32;
pub(crate) type Surplus = [(u64, u64); MAX_GROUND_LOOT];
impl Game {
    /// Number of logical chests at this physical chest ID; absent/non-chest IDs are0.
    pub fn chest_units(&self, id: u64) -> u64 {
        if !self
            .loot
            .iter()
            .any(|l| l.id == id && l.kind == LootKind::Chest)
        {
            return 0;
        }
        units(&self.chest_surplus, id)
    }
    /// Co-located physical chests share a guide label. Position comes from guide_target.
    pub fn chest_units_at(&self, pos: V2) -> u64 {
        self.loot
            .iter()
            .filter(|l| l.kind == LootKind::Chest && l.pos == pos)
            .fold(0_u64, |sum, l| {
                sum.saturating_add(units(&self.chest_surplus, l.id))
            })
    }
    pub(crate) fn prune_chest_surplus(&mut self) {
        for slot in &mut self.chest_surplus {
            if slot.1 > 0
                && !self
                    .loot
                    .iter()
                    .any(|l| l.id == slot.0 && l.kind == LootKind::Chest)
            {
                *slot = (0, 0);
            }
        }
    }
    pub(crate) fn drop_loot(&mut self, pos: V2, kind: LootKind) {
        self.prune_chest_surplus();
        if kind == LootKind::Chest && self.loot.len() >= MAX_GROUND_LOOT {
            if let Some(i) = self.loot.iter().position(|l| l.kind != LootKind::Chest) {
                self.loot.swap_remove(i);
            } else if let Some(id) = self
                .loot
                .iter()
                .min_by(|a, b| {
                    (a.pos - pos)
                        .length_sq()
                        .total_cmp(&(b.pos - pos).length_sq())
                        .then(a.id.cmp(&b.id))
                })
                .map(|l| l.id)
            {
                // Existing physical IDs and positions remain intact. Tie order is stable by ID.
                let slot =
                    if let Some(i) = self.chest_surplus.iter().position(|s| s.1 > 0 && s.0 == id) {
                        &mut self.chest_surplus[i]
                    } else {
                        self.chest_surplus
                            .iter_mut()
                            .find(|s| s.1 == 0)
                            .expect("at most32live chest IDs require at most32surplus slots")
                    };
                *slot = (id, slot.1.saturating_add(1));
                return;
            }
        }
        if self.loot.len() < MAX_GROUND_LOOT {
            let id = self.id();
            self.loot.push(Loot { id, pos, kind });
        }
    }
}
fn units(surplus: &Surplus, id: u64) -> u64 {
    1_u64.saturating_add(
        surplus
            .iter()
            .find(|s| s.1 > 0 && s.0 == id)
            .map_or(0, |s| s.1),
    )
}
/// Return (logical chests consumed, physical chest remains). Total work is budgeted per tick.
pub(crate) fn take(surplus: &mut Surplus, id: u64, budget: usize) -> (usize, bool) {
    let total = units(surplus, id);
    let count = total.min(budget as u64) as usize;
    let remaining = total - count as u64;
    if let Some(slot) = surplus.iter_mut().find(|s| s.1 > 0 && s.0 == id) {
        *slot = if remaining > 1 {
            (id, remaining - 1)
        } else {
            (0, 0)
        };
    }
    (count, remaining > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Balance, Phase, Upgrade};
    fn game() -> Game {
        let mut b = Balance::bundled().unwrap();
        b.max_enemies = 1;
        b.spawn_interval = 10000.0;
        b.boss_at = 10000.0;
        let mut g = Game::new(42, b);
        g.player.shots = 0;
        g
    }
    fn full(g: &mut Game) {
        for n in 0..32 {
            g.loot.push(Loot {
                id: 100 + n,
                pos: V2::new(300.0 + n as f32 * 20.0, 0.0),
                kind: LootKind::Chest,
            });
        }
    }
    fn remaining(g: &Game) -> u64 {
        g.loot.iter().map(|l| g.chest_units(l.id)).sum()
    }
    #[test]
    fn no_early_merge_when_an_entity_slot_is_available() {
        let mut g = game();
        g.drop_loot(V2::new(300.0, 0.0), LootKind::Chest);
        g.drop_loot(V2::new(301.0, 0.0), LootKind::Chest);
        assert_eq!(g.loot.len(), 2);
        assert_eq!(remaining(&g), 2);
        assert!(g.chest_surplus.iter().all(|s| s.1 == 0));
    }
    #[test]
    fn nearest_chest_gets_surplus_without_moving_any_physical_drop() {
        let mut g = game();
        full(&mut g);
        let original: Vec<_> = g.loot.iter().map(|l| (l.id, l.pos)).collect();
        g.drop_loot(V2::new(445.0, 0.0), LootKind::Chest);
        assert_eq!(g.chest_units(107), 2);
        assert_eq!(
            g.loot.iter().map(|l| (l.id, l.pos)).collect::<Vec<_>>(),
            original
        );
    }
    #[test]
    fn distance_ties_use_stable_id_not_storage_order() {
        for reverse in [false, true] {
            let mut g = game();
            full(&mut g);
            g.loot[0].pos = V2::new(-100.0, 0.0);
            g.loot[1].pos = V2::new(100.0, 0.0);
            if reverse {
                g.loot.reverse();
            }
            g.drop_loot(V2::ZERO, LootKind::Chest);
            assert_eq!(g.chest_units(100), 2);
            assert_eq!(g.chest_units(101), 1);
        }
    }
    #[test]
    fn budget_is_global_across_all_stacks_and_receipt_is_bounded() {
        let mut g = game();
        full(&mut g);
        let positions: Vec<_> = g.loot.iter().map(|l| l.pos).collect();
        for p in positions {
            for _ in 0..40 {
                g.drop_loot(p, LootKind::Chest);
            }
        }
        assert_eq!(remaining(&g), 1312);
        for l in &mut g.loot {
            l.pos = g.player.pos;
        }
        let mut frames = 0;
        while !g.loot.is_empty() {
            let old = remaining(&g);
            let before = g.treasures;
            g.tick(V2::ZERO);
            let taken = g.treasures - before;
            assert!(taken <= 32);
            assert_eq!(old - remaining(&g), u64::from(taken));
            assert!(g.last_treasure.len() <= 160);
            assert!(g.last_treasure_chests <= 32);
            frames += 1;
            assert!(frames <= 41);
        }
        assert_eq!(frames, 41);
        assert_eq!(g.treasures, 1312);
        assert!(g.chest_surplus.iter().all(|s| s.1 == 0));
    }
    #[test]
    fn leaving_the_radius_keeps_the_unopened_remainder() {
        let mut g = game();
        g.loot.push(Loot {
            id: 10,
            pos: g.player.pos,
            kind: LootKind::Chest,
        });
        g.chest_surplus[0] = (10, 96);
        g.tick(V2::ZERO);
        assert_eq!(g.treasures, 32);
        assert_eq!(g.chest_units(10), 65);
        g.loot[0].pos += V2::new(100.0, 0.0);
        for _ in 0..5 {
            g.tick(V2::ZERO);
        }
        assert_eq!(g.treasures, 32);
        assert_eq!(g.chest_units(10), 65);
    }
    #[test]
    fn choosing_and_dead_player_cannot_spend_a_cache() {
        let mut g = game();
        g.loot.push(Loot {
            id: 10,
            pos: g.player.pos,
            kind: LootKind::Chest,
        });
        g.chest_surplus[0] = (10, 50);
        g.phase = Phase::Choosing;
        for _ in 0..10 {
            g.tick(V2::ZERO);
        }
        assert_eq!(g.treasures, 0);
        assert_eq!(g.chest_units(10), 51);
        g.phase = Phase::Running;
        g.player.hp = 0.0;
        g.collect_loot();
        assert_eq!(g.treasures, 0);
        assert_eq!(g.chest_units(10), 51);
    }
    #[test]
    fn consumed_cache_metadata_does_not_leak_to_future_drops() {
        let mut g = game();
        g.loot.push(Loot {
            id: 10,
            pos: g.player.pos,
            kind: LootKind::Chest,
        });
        g.chest_surplus[0] = (10, 33);
        g.tick(V2::ZERO);
        assert_eq!(g.chest_units(10), 2);
        g.tick(V2::ZERO);
        assert_eq!(g.chest_units(10), 0);
        assert!(g.loot.is_empty());
        g.drop_loot(V2::new(300.0, 0.0), LootKind::Chest);
        assert_eq!(g.chest_units(g.loot[0].id), 1);
        assert_eq!(remaining(&g), 1);
    }
    #[test]
    fn stale_ids_are_pruned_when_public_fixture_replaces_ground_loot() {
        let mut g = game();
        full(&mut g);
        g.drop_loot(V2::new(300.0, 0.0), LootKind::Chest);
        g.loot.clear();
        full(&mut g);
        for l in &mut g.loot {
            l.id += 1000;
        }
        g.drop_loot(V2::new(320.0, 0.0), LootKind::Chest);
        assert_eq!(g.chest_units(100), 0);
        assert_eq!(g.chest_units(1101), 2);
        assert_eq!(g.chest_surplus.iter().filter(|s| s.1 > 0).count(), 1);
    }
    #[test]
    fn logical_reward_sequence_matches_opening_each_chest_separately() {
        let mut batch = game();
        let mut separate = game();
        batch.loot.push(Loot {
            id: 10,
            pos: batch.player.pos,
            kind: LootKind::Chest,
        });
        batch.chest_surplus[0] = (10, 511);
        let mut got = Vec::new();
        while !batch.loot.is_empty() {
            batch.tick(V2::ZERO);
            got.extend_from_slice(&batch.last_treasure);
        }
        let mut expected = Vec::new();
        for _ in 0..512 {
            separate.open_treasures(1);
            expected.extend_from_slice(&separate.last_treasure);
        }
        assert_eq!(got, expected);
        assert_eq!(batch.treasures, separate.treasures);
        assert_eq!(batch.run_embers, separate.run_embers);
        for u in Upgrade::ALL {
            assert_eq!(batch.upgrade_rank(u), separate.upgrade_rank(u));
        }
        assert_eq!(batch.evolutions, separate.evolutions);
    }
    #[test]
    fn ordinary_consumables_still_cannot_evict_a_full_chest_pool() {
        let mut g = game();
        full(&mut g);
        for k in [
            LootKind::Heal,
            LootKind::Bomb,
            LootKind::Hourglass,
            LootKind::Magnet,
        ] {
            g.drop_loot(V2::ZERO, k);
        }
        assert_eq!(g.loot.len(), 32);
        assert_eq!(remaining(&g), 32);
    }
    #[test]
    fn physical_pool_and_surplus_storage_stay_fixed_under_many_overflows() {
        let mut g = game();
        full(&mut g);
        for n in 0..4096 {
            g.drop_loot(
                V2::new((n % 997) as f32, ((n * 19) % 47) as f32),
                LootKind::Chest,
            );
        }
        assert_eq!(g.loot.len(), 32);
        assert_eq!(remaining(&g), 4128);
        assert!(g.chest_surplus.iter().filter(|s| s.1 > 0).count() <= 32);
        assert_eq!(std::mem::size_of::<Surplus>(), 512);
    }
    #[test]
    fn guide_count_sums_colocated_chests_but_excludes_other_pickups() {
        let mut g = game();
        g.loot.push(Loot {
            id: 10,
            pos: V2::ZERO,
            kind: LootKind::Chest,
        });
        g.loot.push(Loot {
            id: 11,
            pos: V2::ZERO,
            kind: LootKind::Chest,
        });
        g.loot.push(Loot {
            id: 12,
            pos: V2::ZERO,
            kind: LootKind::Heal,
        });
        g.chest_surplus[0] = (10, 4);
        assert_eq!(g.chest_units_at(V2::ZERO), 6);
        assert_eq!(g.chest_units(12), 0);
        assert_eq!(g.chest_units_at(V2::new(1.0, 0.0)), 0);
    }
    #[test]
    fn mixed_drop_pickup_state_machine_conserves_every_chest() {
        let mut g = game();
        let mut produced = 0_u64;
        for n in 0..4096 {
            let pos = V2::new(
                ((n * 7) % 9) as f32 * 60.0 - 240.0,
                ((n * 13) % 7) as f32 * 60.0 - 180.0,
            );
            if n % 5 == 0 {
                g.player.pos = pos;
                g.player.prev = pos;
                g.tick(V2::ZERO);
            } else {
                let kind = match n % 6 {
                    0 => LootKind::Heal,
                    1 => LootKind::Magnet,
                    2 => LootKind::Hourglass,
                    3 => LootKind::Bomb,
                    _ => LootKind::Chest,
                };
                if kind == LootKind::Chest {
                    produced += 1;
                }
                g.drop_loot(pos, kind);
            }
            assert_eq!(
                remaining(&g) + u64::from(g.treasures),
                produced,
                "operation{n}"
            );
            assert!(g.loot.len() <= 32);
            assert!(g.last_treasure.len() <= 160);
            assert!(g.chest_surplus.iter().all(|s| {
                s.1 == 0
                    || g.loot
                        .iter()
                        .any(|l| l.id == s.0 && l.kind == LootKind::Chest)
            }));
        }
        for _ in 0..100 {
            if remaining(&g) == 0 {
                break;
            }
            for l in &mut g.loot {
                if l.kind == LootKind::Chest {
                    l.pos = g.player.pos;
                }
            }
            g.tick(V2::ZERO);
        }
        assert_eq!(u64::from(g.treasures), produced);
        assert_eq!(remaining(&g), 0);
    }
}
