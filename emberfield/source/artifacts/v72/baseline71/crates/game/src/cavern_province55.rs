//! Original province-specific material grammar, not six palette-swapped caves.
use super::*;
use emberfield_sim::cave_world::{GRID_TOP, LAYER_HEIGHT, Province};
pub(super) fn strata(seed: u32, x: i32, y: i32, soil: bool, b: Biome) -> usize {
    look57::stratum(seed, x, y, soil, b)
}

fn shift(p: Province, c: [u8; 3]) -> [u8; 3] {
    let (scale, add): ([u16; 3], [i16; 3]) = match p {
        Province::Timber => ([94, 91, 76], [7, 5, 0]),
        Province::Shale => ([88, 93, 88], [5, 4, 2]),
        Province::Karst => ([90, 92, 85], [12, 13, 9]),
        Province::Mycelium => ([88, 85, 92], [8, 2, 9]),
        Province::Basalt => ([87, 91, 78], [5, 5, 3]),
        Province::Oil => ([83, 78, 69], [9, 6, 2]),
    };
    std::array::from_fn(|k| (c[k] as i16 * scale[k] as i16 / 100 + add[k]).clamp(0, 255) as u8)
}
/// Immutable row context only. No materials, neighbours, heat or light cached.
#[derive(Clone, Copy, Debug)]
pub(super) struct RowStyle {
    boundary: i32,
    left: Province,
    right: Province,
}
impl Default for RowStyle {
    fn default() -> Self {
        Self {
            boundary: 0,
            left: Province::Timber,
            right: Province::Timber,
        }
    }
}
impl RowStyle {
    pub(super) fn new(seed: u32, y: i32) -> Self {
        let boundary = Province::boundary(seed, y);
        Self {
            boundary,
            left: Province::at(seed, boundary - 24, y),
            right: Province::at(seed, boundary + 24, y),
        }
    }
    pub(super) fn apply(self, x: i32, c: [u8; 3]) -> [u8; 3] {
        let t = (x - self.boundary + 22).clamp(0, 44) as u16;
        let a = shift(self.left, c);
        let b = shift(self.right, c);
        std::array::from_fn(|k| ((a[k] as u16 * (44 - t) + b[k] as u16 * t) / 44) as u8)
    }
}
#[cfg(test)]
pub(super) fn skin(seed: u32, x: i32, y: i32, m: Matter, c: [u8; 3]) -> [u8; 3] {
    if y < GRID_TOP as i32 || !matches!(m, Matter::Rock | Matter::Soil | Matter::Sand) {
        return c;
    }
    let bound = Province::boundary(seed, y);
    let t = (x - bound + 22).clamp(0, 44) as u16;
    let a = shift(Province::at(seed, bound - 24, y), c);
    let b = shift(Province::at(seed, bound + 24, y), c);
    std::array::from_fn(|k| ((a[k] as u16 * (44 - t) + b[k] as u16 * t) / 44) as u8)
}
/// Crossfade only the static depth ramp. Real material heat/fire is applied
/// later and never interpolated away. No new lights, pressure or cold physics.
pub(super) fn depth_color(y: i32, m: Matter, i: usize, level: usize, c: [u8; 3]) -> [u8; 3] {
    for (boundary, a, b) in [
        (GRID_TOP + LAYER_HEIGHT, Biome::Mine, Biome::Cistern),
        (GRID_TOP + 2 * LAYER_HEIGHT, Biome::Cistern, Biome::Cinders),
    ] {
        let d = y - boundary as i32;
        if (-20..20).contains(&d) {
            let t = (d + 20) as u16;
            let aa = shade(m, i, a, level);
            let bb = shade(m, i, b, level);
            return std::array::from_fn(|k| {
                ((aa[k] as u16 * (40 - t) + bb[k] as u16 * t) / 40) as u8
            });
        }
    }
    c
}
pub(super) fn background_in(seed: u32, x: i32, y: i32, p: Province) -> [u8; 3] {
    look57::background(seed, x, y, p)
}

/// Tiny subdued motes tied to living fungal plants. Air-mask every dot: this is
/// visual ambient animation, not damaging spores or hidden material emitters.
pub(super) fn life(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for a in g.flora.plants.iter().filter(|a| {
        a.alive
            && a.root.y >= GRID_TOP as f32
            && Province::at(g.world.seed, a.root.x as i32, a.root.y as i32) == Province::Mycelium
    }) {
        let (x, y) = (a.root.x as i32, a.root.y as i32);
        if x - ox < -20 || x - ox > WIDTH as i32 + 20 || y - oy < -10 || y - oy > HEIGHT as i32 + 45
        {
            continue;
        }
        for k in 0..2 {
            let age = (((g.tick / 6).wrapping_add(a.variant).wrapping_add(k * 43)) % 49) as i32;
            let xx = x + ((age / 5 + k as i32 * 7) % 13) - 6;
            let yy = y - 4 - age;
            if g.field.get(xx, yy) == Matter::Air {
                p.dot(
                    xx - ox,
                    yy - oy,
                    if age < 30 { [62, 78, 89] } else { [35, 45, 55] },
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_native_textures_have_distinct_geometry_and_quiet_bodies() {
        let mut all = std::collections::BTreeSet::new();
        for (seed, x, y, b) in [
            (0, 200, 400, Biome::Mine),
            (0, 900, 400, Biome::Mine),
            (0, 200, 900, Biome::Cistern),
            (0, 900, 900, Biome::Cistern),
            (0, 200, 1400, Biome::Cinders),
            (0, 900, 1400, Biome::Cinders),
        ] {
            let map: Vec<_> = (0..64)
                .flat_map(|dy| (0..64).map(move |dx| strata(seed, x + dx, y + dy, false, b)))
                .collect();
            assert!(map.iter().filter(|v| **v == 2).count() > map.len() / 2);
            all.insert(map);
        }
        assert_eq!(all.len(), 6);
    }
    #[test]
    fn tint_does_not_recolour_air_fire_or_surface() {
        for m in [Matter::Air, Matter::Fire, Matter::Bedrock] {
            assert_eq!(skin(41, 100, 900, m, [80; 3]), [80; 3]);
        }
        assert_eq!(skin(41, 100, 100, Matter::Rock, [80; 3]), [80; 3]);
    }
    #[test]
    fn province_motes_never_modify_simulation() {
        let g = Cave::new(41);
        let old = g.field.cells.clone();
        let mut b = vec![0; WIDTH * HEIGHT * 4];
        life(&mut Paint::new(&mut b), &g, 200, 800);
        assert_eq!(g.field.cells, old);
    }
}
