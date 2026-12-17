//! Visible, dash-breakable supply vessels on guaranteed walkable district roads.
use crate::{Game, V2, arsenal::LootKind, math::segment_distance_sq, stage::CELL};
pub const MAX_SUPPLIES: usize = 64;
pub fn is_supply(x: i32, y: i32) -> bool {
    (x + 3).rem_euclid(12) == 0 && (y + 3).rem_euclid(12) == 6
}
pub fn center(x: i32, y: i32) -> V2 {
    V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL)
}
pub fn nearest_center(pos: V2) -> V2 {
    V2::new(
        ((pos.x + 320.0) / 1536.0).round() * 1536.0 - 320.0,
        ((pos.y - 448.0) / 1536.0).round() * 1536.0 + 448.0,
    )
}
pub fn reward(seed: u64, x: i32, y: i32) -> LootKind {
    let h = seed
        .wrapping_add((x as u64).wrapping_mul(0x9e3779b9))
        .wrapping_add((y as u64).wrapping_mul(0x85ebca6b));
    match h % 8 {
        0 => LootKind::Bomb,
        1 => LootKind::Hourglass,
        2 | 3 => LootKind::Magnet,
        _ => LootKind::Heal,
    }
}
impl Game {
    pub(crate) fn supplies_tick(&mut self, dashing: bool) {
        self.supply_pulse = (self.supply_pulse - crate::DT).max(0.0);
        if !dashing || self.supplies.len() >= MAX_SUPPLIES || self.player.hp <= 0.0 {
            return;
        }
        let cx = (self.player.pos.x / CELL).floor() as i32;
        let cy = (self.player.pos.y / CELL).floor() as i32;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                if !is_supply(x, y) || self.supplies.contains(&(x, y)) {
                    continue;
                }
                let p = center(x, y);
                if segment_distance_sq(p, self.player.prev, self.player.pos) > 34.0_f32.powi(2) {
                    continue;
                }
                // Do not consume a vessel when the capped loot pool has no space.
                if self.loot.len() >= 32 {
                    return;
                }
                self.supplies.push((x, y));
                self.supply_pulse = 1.6;
                self.drop_loot(p, reward(self.seed, x, y));
            }
        }
    }
}
