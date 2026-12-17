//! Stage identity: shared terrain, exclusive ecology, telegraphed hazards and pacing.
use crate::{V2, world::Biome};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Floor,
    Wall,
    Water,
    Ember,
    Shrine,
    Bridge,
}
pub const CELL: f32 = 128.0;
/// Authored district grammars, shared byte-for-byte with the art generator.
/// Fixed axial escape roads survive seeded district reflection; shrines and
/// supply coordinates remain compatible with the existing guide/profile.
fn layouts() -> &'static Vec<Vec<String>> {
    static DATA: std::sync::OnceLock<Vec<Vec<String>>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/data/stage-layouts.json"))
            .expect("validated stage layouts")
    })
}
fn district(seed: u64, x: i32, y: i32) -> u64 {
    let mut h = seed
        ^ ((x + 3).div_euclid(12) as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ ((y + 3).div_euclid(12) as u64).wrapping_mul(0xbf58476d1ce4e5b9);
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58476d1ce4e5b9);
    h ^ (h >> 27)
}
pub fn region(seed: u64, b: Biome, x: i32, y: i32) -> Region {
    if (-1..=1).contains(&x) && (-1..=1).contains(&y) {
        return Region::Floor;
    }
    let mut u = (x + 3).rem_euclid(12);
    let mut v = (y + 3).rem_euclid(12);
    // The main nave/gallery never rotates. Organic districts may reflect,
    // but their 0/6 axial sites and connected roads stay in the same places.
    if !matches!(b, Biome::Crypt | Biome::Storm | Biome::Abyss) {
        let h = district(seed, x, y);
        if h & 1 != 0 {
            u = (12 - u) % 12;
        }
        if h & 2 != 0 {
            v = (12 - v) % 12;
        }
    }
    match layouts()[b.index()][v as usize].as_bytes()[u as usize] {
        b'#' => Region::Wall,
        b'~' => Region::Water,
        b'!' => Region::Ember,
        b'S' => Region::Shrine,
        b'=' => Region::Bridge,
        _ => Region::Floor,
    }
}
/// Neighbour connection bits: left,right,bottom,top in world coordinates.
/// The art generator uses exactly this convention; it draws only EXPOSED lips.
pub fn connections(seed: u64, b: Biome, x: i32, y: i32) -> usize {
    let r = region(seed, b, x, y);
    [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .into_iter()
        .enumerate()
        .fold(0, |mask, (i, (dx, dy))| {
            let other = region(seed, b, x + dx, y + dy);
            let joins = if r == Region::Water {
                matches!(other, Region::Water | Region::Bridge)
            } else {
                r == other
            };
            mask | (usize::from(joins) << i)
        })
}
/// Decorative walkable surface: natural=0, trail=1, constructed=2, worn=3.
/// This never introduces invisible collision or an unadvertised movement stat.
pub fn surface(seed: u64, b: Biome, x: i32, y: i32) -> usize {
    let u = (x + 3).rem_euclid(12);
    let v = (y + 3).rem_euclid(12);
    match b {
        Biome::Forest if u == 3 || (v == 3 && u < 9) || (u == 7 && v > 3) => 1,
        Biome::Desert if (2..=9).contains(&u) && (2..=9).contains(&v) => {
            if (u + v) % 5 == 0 {
                3
            } else {
                2
            }
        }
        Biome::Frost if (u + v) % 7 <= 1 => 3,
        Biome::Mire if u == 0 || v == 0 || u == 6 => 1,
        Biome::Crypt if (2..=4).contains(&v) => {
            if v == 3 {
                1
            } else {
                2
            }
        }
        Biome::Crypt => 3,
        Biome::Abyss if u == 0 || v == 0 || u == 3 || u == 8 => 2,
        Biome::Volcano if u == 6 || v == 6 => 1,
        Biome::Storm if (2..=5).contains(&u) => {
            if u == 3 {
                1
            } else {
                2
            }
        }
        Biome::Storm if v == 0 || v == 6 => 3,
        _ if district(seed, x, y).is_multiple_of(13) => 3,
        _ => 0,
    }
}
/// Ground-level landmark, not an invisible tall obstacle.
pub fn landmark(seed: u64, b: Biome, x: i32, y: i32) -> bool {
    x.rem_euclid(12) == 0 && y.rem_euclid(12) == 0 && region(seed, b, x, y) == Region::Floor
}
pub fn at(seed: u64, b: Biome, p: V2) -> Region {
    region(
        seed,
        b,
        (p.x / CELL).floor() as i32,
        (p.y / CELL).floor() as i32,
    )
}
pub fn travel(seed: u64, b: Biome, p: V2) -> f32 {
    if at(seed, b, p) == Region::Water {
        0.68
    } else {
        1.0
    }
}
/// 0 quiet, 1 visible warning (2s), 2 active (2s). Pausing the sim pauses this clock.
pub fn hazard_phase(time: f32) -> u8 {
    let t = time.rem_euclid(10.0);
    if t >= 8.0 {
        2
    } else if t >= 6.0 {
        1
    } else {
        0
    }
}
pub(crate) fn blocked(seed: u64, b: Biome, p: V2, r: f32) -> bool {
    let cx = (p.x / CELL).floor() as i32;
    let cy = (p.y / CELL).floor() as i32;
    for y in cy - 1..=cy + 1 {
        for x in cx - 1..=cx + 1 {
            if p.x > x as f32 * CELL - r
                && p.x < (x + 1) as f32 * CELL + r
                && p.y > y as f32 * CELL - r
                && p.y < (y + 1) as f32 * CELL + r
                && region(seed, b, x, y) == Region::Wall
            {
                return true;
            }
        }
    }
    false
}
pub fn resolve(seed: u64, b: Biome, pos: V2, r: f32) -> V2 {
    if !blocked(seed, b, pos, r) {
        return pos;
    }
    let cx = (pos.x / CELL).floor() as i32;
    let cy = (pos.y / CELL).floor() as i32;
    // Resolve the UNION, not each adjoining tile independently: sequential
    // projections can oscillate forever inside a two-cell-thick wall.
    for ring in 1i32..=7 {
        let mut best = None;
        let mut distance = f32::INFINITY;
        for y in cy - ring..=cy + ring {
            for x in cx - ring..=cx + ring {
                if region(seed, b, x, y) == Region::Wall {
                    continue;
                }
                let p = V2::new(
                    pos.x.clamp(x as f32 * CELL + r, (x + 1) as f32 * CELL - r),
                    pos.y.clamp(y as f32 * CELL + r, (y + 1) as f32 * CELL - r),
                );
                let d = (p - pos).length_sq();
                if d < distance && !blocked(seed, b, p, r) {
                    distance = d;
                    best = Some(p);
                }
            }
        }
        if let Some(p) = best {
            return p;
        }
    }
    pos // unreachable with the guaranteed 12-cell road network and current radii
}
/// A real eight-stage ecology. Each map owns two species; no shared opening husk/bat.
pub fn species(b: Biome) -> [usize; 2] {
    let n = 18 + b.index() * 2;
    [n, n + 1]
}
pub fn behavior(kind: usize) -> usize {
    match kind {
        18 => 0,
        19 => 13,
        20 => 6,
        21 => 5,
        22 => 7,
        23 => 11,
        24 => 8,
        25 => 12,
        26 => 10,
        27 => 9,
        28 => 4,
        29 => 14,
        30 => 6,
        31 => 13,
        32 => 7,
        33 => 15,
        _ => kind,
    }
}
pub fn enemy(b: Biome, roll: f32, time: f32) -> usize {
    let pair = species(b);
    // Five continuous one-minute acts, not shop/wave breaks.
    let specialist = match (time / 60.0) as u32 {
        0 => 0.15,
        1 => 0.32,
        2 => 0.48,
        3 => 0.58,
        _ => 0.66,
    };
    if roll < specialist { pair[1] } else { pair[0] }
}
pub fn boss(b: Biome) -> usize {
    [3, 34, 16, 35, 36, 37, 17, 38][b.index()]
}
/// Directional pressure differs from open stages but remains outside the viewport.
pub fn offset(b: Biome, side: u32, n: f32) -> V2 {
    let side = match b {
        Biome::Crypt => side % 2,
        Biome::Storm => 2 + side % 2,
        _ => side % 4,
    };
    match side {
        0 => V2::new(-690.0, n * 410.0),
        1 => V2::new(690.0, n * 410.0),
        2 => V2::new(n * 690.0, -410.0),
        _ => V2::new(n * 690.0, 410.0),
    }
}
/// Expand the original directional grammar to the actual screen rectangle.
pub fn offset_for_view(b: Biome, side: u32, n: f32, half: V2) -> V2 {
    let old = offset(b, side, n);
    let extent = V2::new(half.x.max(320.0) + 112.0, half.y.max(180.0) + 112.0);
    V2::new(old.x / 690.0 * extent.x, old.y / 410.0 * extent.y)
}
impl crate::Game {
    pub(crate) fn stage_tick(&mut self) {
        if at(self.seed, self.biome, self.player.pos) == Region::Ember
            && hazard_phase(self.elapsed) == 2
            && self.time_stop <= 0.0
        {
            self.hurt_player(12.0);
        }
        if self.shrines.len() >= 16 || self.loot.len() >= 32 {
            return;
        }
        let x = (self.player.pos.x / CELL).floor() as i32;
        let y = (self.player.pos.y / CELL).floor() as i32;
        let center = V2::new((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
        if region(self.seed, self.biome, x, y) == Region::Shrine
            && (self.player.pos - center).length_sq() < 32.0_f32.powi(2)
            && !self.shrines.contains(&(x, y))
        {
            self.shrines.push((x, y));
            self.drop_loot(self.player.pos, crate::arsenal::LootKind::Chest);
        }
    }
}
pub fn steer(seed: u64, b: Biome, pos: V2, velocity: V2) -> Option<V2> {
    if velocity.length_sq() < 0.0001
        || at(seed, b, pos + velocity.normalized() * 80.0) != Region::Wall
    {
        return None;
    }
    let d = velocity.normalized();
    let tangent = V2::new(-d.y, d.x);
    for side in [tangent, tangent * (-1.0)] {
        if at(seed, b, pos + side * 100.0) != Region::Wall {
            return Some(side * velocity.length());
        }
    }
    Some(V2::ZERO)
}
