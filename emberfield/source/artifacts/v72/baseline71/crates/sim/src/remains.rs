//! Bounded, one-way corpse debris. Actors push pieces, never the reverse.
//! No random gameplay draws: adding gore must not change drops/spawn rolls.
use crate::{DT, Game, V2};

pub const MAX_REMAINS: usize = 768;
pub const PIECE_RADIUS: f32 = 4.0;
#[derive(Clone, Debug, PartialEq)]
pub struct Remain {
    pub id: u64,
    pub pos: V2,
    pub prev: V2,
    pub velocity: V2,
    pub age: f32,
    pub variant: usize,
    pub turn: u8,
    pub settled: bool,
}
fn limit(v: V2, max: f32) -> V2 {
    if v.length_sq() > max * max {
        v.normalized() * max
    } else {
        v
    }
}
/// Swept circle/point contact catches a dash even when it crosses a piece.
fn shove(piece: &mut Remain, from: V2, to: V2, radius: f32) {
    let motion = to - from;
    let t = if motion.length_sq() > 0.0001 {
        let d = piece.pos - from;
        ((d.x * motion.x + d.y * motion.y) / motion.length_sq()).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let closest = from + motion * t;
    let reach = radius + PIECE_RADIUS;
    if (piece.pos - closest).length_sq() >= reach * reach {
        return;
    }
    let delta = piece.pos - to;
    let passed = motion.length_sq() > 0.001 && delta.x * motion.x + delta.y * motion.y < 0.0;
    let normal = if passed {
        motion.normalized()
    } else if delta.length_sq() > 0.001 {
        delta.normalized()
    } else if motion.length_sq() > 0.001 {
        motion.normalized()
    } else {
        // Stable direction for coincident centres, including a stationary actor.
        let a = (piece.id % 8) as f32 * std::f32::consts::FRAC_PI_4;
        V2::new(a.cos(), a.sin())
    };
    if delta.length_sq() < reach * reach {
        piece.pos = to + normal * (reach + 0.15);
    } else {
        // An actor swept over it but has already moved away.
        piece.pos += motion.normalized() * (motion.length().min(12.0));
    }
    piece.velocity = limit(piece.velocity + normal * 38.0 + motion * (0.55 / DT), 260.0);
}
impl Game {
    pub(crate) fn scatter_remains(&mut self, pos: V2, kind: usize) {
        // Separate hash; do not consume the combat RNG or global entity IDs.
        let hash = self
            .seed
            .wrapping_add(self.kills as u64 * 0x9e3779b9)
            .wrapping_add(kind as u64 * 0x85ebca6b);
        let count = 3 + (hash & 1) as usize;
        let excess = (self.remains.len() + count).saturating_sub(MAX_REMAINS);
        if excess > 0 {
            self.remains.drain(..excess);
        }
        for n in 0..count {
            let a = (hash % 628) as f32 * 0.01 + n as f32 * std::f32::consts::TAU / count as f32;
            let dir = V2::new(a.cos(), a.sin());
            let p = self.geometry.move_actor(
                self.seed,
                self.biome,
                pos,
                dir * 120.0,
                V2::ZERO,
                PIECE_RADIUS,
                false,
            );
            self.remains.push(Remain {
                id: self.kills as u64 * 4 + n as u64,
                pos: p,
                prev: p,
                velocity: dir * (75.0 + ((hash >> (n * 3)) % 65) as f32),
                age: 0.0,
                variant: ((hash >> 4) as usize + n) % 4,
                turn: ((hash >> (n + 8)) % 4) as u8,
                settled: false,
            });
        }
    }
    pub(crate) fn remains_tick(&mut self) {
        if self.remains.is_empty() {
            return;
        }
        let reach = self
            .enemies
            .iter()
            .filter(|e| e.hp > 0.0)
            .map(|e| e.radius + (e.pos - e.prev).length())
            .fold(16.0_f32, f32::max)
            + PIECE_RADIUS
            + 3.0;
        let extent = V2::new(reach, reach);
        for piece in &mut self.remains {
            piece.prev = piece.pos;
            // Age only controls the short visual bounce, not despawning.
            piece.age = (piece.age + DT).min(3600.0);
            piece.pos += piece.velocity * DT;
            shove(piece, self.player.prev, self.player.pos, 10.0);
            self.grid
                .query(piece.pos - extent, piece.pos + extent, &mut self.scratch);
            for &i in &self.scratch {
                let e = &self.enemies[i];
                if e.hp > 0.0 {
                    shove(piece, e.prev, e.pos, e.radius);
                }
            }
            let desired = piece.pos;
            piece.pos = if (desired - piece.prev).length_sq() > 0.0001 {
                self.geometry.move_actor(
                    self.seed,
                    self.biome,
                    piece.prev,
                    (desired - piece.prev) * (1.0 / DT),
                    V2::ZERO,
                    PIECE_RADIUS,
                    false,
                )
            } else if piece.settled {
                desired
            } else {
                crate::stage::resolve(self.seed, self.biome, desired, PIECE_RADIUS)
            };
            if (piece.pos - desired).length_sq() > 0.1 {
                piece.velocity = piece.velocity * -0.2;
            }
            piece.settled = true;
            piece.velocity = piece.velocity * 0.84;
            if piece.velocity.length_sq() < 1.0 {
                piece.velocity = V2::ZERO;
            }
        }
    }
}
