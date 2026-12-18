//! Seeded chunk geometry shared by simulation and presentation.
use crate::V2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Biome {
    #[default]
    Forest,
    Desert,
    Frost,
    Mire,
    Crypt,
    Abyss,
    Volcano,
    Storm,
}
impl Biome {
    pub const ALL: [Self; 8] = [
        Self::Forest,
        Self::Desert,
        Self::Frost,
        Self::Mire,
        Self::Crypt,
        Self::Abyss,
        Self::Volcano,
        Self::Storm,
    ];
    pub fn index(self) -> usize {
        match self {
            Self::Forest => 0,
            Self::Desert => 1,
            Self::Frost => 2,
            Self::Mire => 3,
            Self::Crypt => 4,
            Self::Abyss => 5,
            Self::Volcano => 6,
            Self::Storm => 7,
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Forest => "forest",
            Self::Desert => "desert",
            Self::Frost => "frost",
            Self::Mire => "mire",
            Self::Crypt => "crypt",
            Self::Abyss => "abyss",
            Self::Volcano => "volcano",
            Self::Storm => "storm",
        }
    }
    pub fn boss(self) -> usize {
        crate::stage::boss(self)
    }
    pub fn enemy(self, roll: f32, time: f32) -> usize {
        crate::stage::enemy(self, roll, time)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub id: u64,
    pub pos: V2,
    pub radius: f32,
    pub variant: usize,
}
fn hash(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58476d1ce4e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
/// Wall exclusion margin for prop centres. Reduces wall/prop pinches; this
/// is not a guarantee that every wall-facing side admits every actor size.
pub const PROP_WALL_CLEARANCE: f32 = 60.0;
pub fn chunk_props(seed: u64, biome: Biome, cx: i32, cy: i32) -> impl Iterator<Item = Prop> {
    let base = hash(
        seed ^ (cx as u32 as u64).wrapping_mul(0x9e3779b9)
            ^ (cy as u32 as u64).wrapping_mul(0x85ebca6b)
            ^ (biome.index() as u64 * 7919),
    );
    let count = match biome {
        Biome::Forest => 3,
        Biome::Desert => 1,
        Biome::Frost
        | Biome::Mire
        | Biome::Crypt
        | Biome::Abyss
        | Biome::Volcano
        | Biome::Storm => 2,
    };
    (0..count).filter_map(move |i| {
        let h = hash(base.wrapping_add(i as u64 * 104729));
        // Fixed separated lanes prevent overlapping props inside a chunk.
        let x = 44.0 + i as f32 * 75.0 + ((h >> 16) % 25) as f32;
        let y = 45.0 + ((h >> 32) % 165) as f32;
        let pos = V2::new(cx as f32 * 256.0 + x, cy as f32 * 256.0 + y);
        if (pos - crate::supplies::nearest_center(pos)).length_sq() < 72.0_f32.powi(2)
            || pos.length_sq() < 160.0_f32.powi(2)
            || crate::stage::at(seed, biome, pos) != crate::stage::Region::Floor
            || matches!(
                crate::stage::surface(
                    seed,
                    biome,
                    (pos.x / crate::stage::CELL).floor() as i32,
                    (pos.y / crate::stage::CELL).floor() as i32
                ),
                1 | 2
            )
            || crate::stage::resolve(seed, biome, pos, PROP_WALL_CLEARANCE) != pos
        {
            return None;
        }
        Some(Prop {
            id: hash(base ^ i as u64),
            pos,
            radius: match biome {
                Biome::Forest => 15.0,
                Biome::Desert => 23.0,
                Biome::Frost => 18.0,
                Biome::Mire => 16.0,
                Biome::Crypt => 20.0,
                Biome::Abyss => 18.0,
                Biome::Volcano => 21.0,
                Biome::Storm => 19.0,
            },
            variant: (h % 4) as usize,
        })
    })
}
pub fn props_in(seed: u64, biome: Biome, min: V2, max: V2) -> Vec<Prop> {
    let mut out = Vec::new();
    for y in (min.y / 256.0).floor() as i32..=(max.y / 256.0).floor() as i32 {
        for x in (min.x / 256.0).floor() as i32..=(max.x / 256.0).floor() as i32 {
            out.extend(chunk_props(seed, biome, x, y));
        }
    }
    out
}
/// Circle sliding. Geometry has enough clearance for all current actor sizes.
pub fn resolve(seed: u64, biome: Biome, pos: V2, radius: f32) -> V2 {
    let mut p = pos;
    for _ in 0..2 {
        let cx = (p.x / 256.0).floor() as i32;
        let cy = (p.y / 256.0).floor() as i32;
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                for prop in chunk_props(seed, biome, x, y) {
                    let delta = p - prop.pos;
                    let r = radius + prop.radius;
                    let d = delta.length_sq();
                    if d < r * r {
                        p = prop.pos
                            + if d < 0.0001 {
                                V2::new(r, 0.0)
                            } else {
                                delta * (r / d.sqrt())
                            };
                    }
                }
            }
        }
    }
    crate::stage::resolve(seed, biome, p, radius)
}

/// Local tangent steering around the nearest blocking obstacle. Dashes deliberately do not steer.
pub fn steer(seed: u64, biome: Biome, pos: V2, velocity: V2, radius: f32) -> V2 {
    if let Some(v) = crate::stage::steer(seed, biome, pos, velocity) {
        return v;
    }
    let speed = velocity.length();
    if speed < 0.01 {
        return velocity;
    }
    let direction = velocity * (1.0 / speed);
    let target = pos + direction * 45.0;
    let cx = (pos.x / 256.0).floor() as i32;
    let cy = (pos.y / 256.0).floor() as i32;
    let mut nearest = None;
    let mut best = f32::INFINITY;
    for y in cy - 1..=cy + 1 {
        for x in cx - 1..=cx + 1 {
            for p in chunk_props(seed, biome, x, y) {
                let delta = p.pos - pos;
                let distance = delta.length_sq();
                if delta.x * direction.x + delta.y * direction.y > 0.0
                    && crate::math::segment_distance_sq(p.pos, pos, target)
                        < (radius + p.radius + 6.0).powi(2)
                    && distance < best
                {
                    best = distance;
                    nearest = Some(p);
                }
            }
        }
    }
    if let Some(prop) = nearest {
        let radial = (pos - prop.pos).normalized();
        let mut tangent = V2::new(-radial.y, radial.x);
        if tangent.x * direction.x + tangent.y * direction.y < 0.0 {
            tangent = tangent * (-1.0);
        }
        return (direction * 0.25 + tangent).normalized() * speed;
    }
    velocity
}

/// Per-run collision geometry cache. Bounded even during very long exploration.
/// Chunk contents are immutable, so cached and uncached physics are identical.
#[derive(Default)]
pub struct Geometry {
    key: Option<(u64, Biome)>,
    chunks: std::collections::HashMap<(i32, i32), Vec<Prop>>,
    nearby: Vec<Prop>,
    nearby_key: Option<(i32, i32)>,
}
impl Geometry {
    pub fn allocated_chunks(&self) -> usize {
        self.chunks.len()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn move_actor(
        &mut self,
        seed: u64,
        biome: Biome,
        pos: V2,
        velocity: V2,
        push: V2,
        radius: f32,
        steering: bool,
    ) -> V2 {
        self.move_inner(seed, biome, pos, velocity, push, radius, steering, 0)
    }
    /// Radius-aware shared navigation already selects wall/prop clearance.
    /// Retain physical collision, but never overwrite the selected route with
    /// the legacy local tangent (which can reverse the turn at a doorway).
    #[allow(clippy::too_many_arguments)]
    pub fn move_routed_actor(
        &mut self,
        seed: u64,
        biome: Biome,
        pos: V2,
        velocity: V2,
        push: V2,
        radius: f32,
    ) -> V2 {
        self.move_inner(seed, biome, pos, velocity, push, radius, true, 1)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn move_legacy_routed_actor(
        &mut self,
        seed: u64,
        biome: Biome,
        pos: V2,
        velocity: V2,
        push: V2,
        radius: f32,
    ) -> V2 {
        self.move_inner(seed, biome, pos, velocity, push, radius, true, 2)
    }
    #[allow(clippy::too_many_arguments)]
    fn move_inner(
        &mut self,
        seed: u64,
        biome: Biome,
        pos: V2,
        velocity: V2,
        push: V2,
        radius: f32,
        steering: bool,
        routed: u8,
    ) -> V2 {
        if self.key != Some((seed, biome)) {
            self.chunks.clear();
            self.nearby_key = None;
            self.key = Some((seed, biome));
        }
        let cx = (pos.x / 256.0).floor() as i32;
        let cy = (pos.y / 256.0).floor() as i32;
        if self.nearby_key != Some((cx, cy)) {
            self.nearby.clear();
            for y in cy - 1..=cy + 1 {
                for x in cx - 1..=cx + 1 {
                    if self.chunks.len() >= 512 && !self.chunks.contains_key(&(x, y)) {
                        self.chunks.clear();
                    }
                    let props = self
                        .chunks
                        .entry((x, y))
                        .or_insert_with(|| chunk_props(seed, biome, x, y).collect());
                    self.nearby.extend_from_slice(props);
                }
            }
            self.nearby_key = Some((cx, cy));
        }
        let mut v = velocity;
        let wall_steer = if steering && routed == 0 {
            crate::stage::steer(seed, biome, pos, velocity)
        } else {
            None
        };
        if let Some(w) = wall_steer {
            v = w;
        }
        if steering && routed != 1 && wall_steer.is_none() && velocity.length_sq() > 0.0001 {
            let speed = velocity.length();
            let direction = velocity * (1.0 / speed);
            let target = pos + direction * 45.0;
            let mut nearest = None;
            let mut best = f32::INFINITY;
            for p in &self.nearby {
                let delta = p.pos - pos;
                let distance = delta.length_sq();
                if delta.x * direction.x + delta.y * direction.y > 0.0
                    && crate::math::segment_distance_sq(p.pos, pos, target)
                        < (radius + p.radius + 6.0).powi(2)
                    && distance < best
                {
                    best = distance;
                    nearest = Some(p);
                }
            }
            if let Some(p) = nearest {
                let radial = (pos - p.pos).normalized();
                let mut tangent = V2::new(-radial.y, radial.x);
                if tangent.x * direction.x + tangent.y * direction.y < 0.0 {
                    tangent = tangent * (-1.0);
                }
                v = (direction * 0.25 + tangent).normalized() * speed;
            }
        }
        let mut p = pos + (v + push) * crate::DT;
        for _ in 0..2 {
            for prop in &self.nearby {
                let delta = p - prop.pos;
                let r = radius + prop.radius;
                let d = delta.length_sq();
                if d < r * r {
                    p = prop.pos
                        + if d < 0.0001 {
                            V2::new(r, 0.0)
                        } else {
                            delta * (r / d.sqrt())
                        };
                }
            }
        }
        crate::stage::resolve(seed, biome, p, radius)
    }
}
