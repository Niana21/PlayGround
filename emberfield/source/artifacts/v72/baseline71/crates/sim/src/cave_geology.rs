//! Coherent original geological fields, not independent per-pixel confetti.
use super::Biome;
use crate::cave::{Matter, hash};
/// Integer bilinear value field: continuous across lattice boundaries, seeded.
/// Natural-looking correlation only, not a physical erosion/stratigraphy solver.
pub fn noise(seed: u32, x: i32, y: i32, sx: i32, sy: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(sx), y.div_euclid(sy));
    let (fx, fy) = (x.rem_euclid(sx), y.rem_euclid(sy));
    let at = |a: i32, b: i32| {
        (hash(seed ^ (a as u32).wrapping_mul(0x9e3779b9) ^ (b as u32).wrapping_mul(0x85ebca6b))
            & 1023) as i32
    };
    let top = at(gx, gy) * (sx - fx) + at(gx + 1, gy) * fx;
    let bottom = at(gx, gy + 1) * (sx - fx) + at(gx + 1, gy + 1) * fx;
    (top * (sy - fy) + bottom * fy) / (sx * sy)
}
pub fn substrate(seed: u32, x: i32, y: i32) -> Matter {
    let region = noise(seed ^ 0x4c454e53, x, y, 92, 75);
    let fold = noise(seed ^ 0x464f4c44, x, 0, 71, 1) / 24;
    let layer = noise(seed ^ 0x53454449, x, y + fold, 43, 23);
    let b = Biome::at(y as f32);
    let sand_threshold = match b {
        Biome::Mine => 650,
        Biome::Cistern => 720,
        Biome::Cinders => 850,
    };
    // Broad finite depositional lenses. No wood scaffold under every sand patch.
    if region > sand_threshold && layer > 420 {
        return Matter::Sand;
    }
    let soil_threshold = match b {
        Biome::Mine => 380,
        Biome::Cistern => 190,
        Biome::Cinders => 65,
    };
    let province = super::Province::at(seed, x, y);
    let soil_threshold = if province == super::Province::Mycelium {
        soil_threshold + 130
    } else {
        soil_threshold
    };
    if layer < soil_threshold && region > 230 {
        Matter::Soil
    } else {
        Matter::Rock
    }
}
/// Deprecated historical helper retained for old tools, no longer used to cut rooms.
pub fn relief(b: Biome, dx: i32, variant: u32) -> (i32, i32) {
    let phase = (variant % 13) as i32;
    match b {
        Biome::Mine => (0, (dx.div_euclid(18) + phase).rem_euclid(3) - 1),
        Biome::Cistern => (
            -7 + (dx + phase).div_euclid(13).rem_euclid(3),
            4 + (dx + phase).div_euclid(19).rem_euclid(3),
        ),
        Biome::Cinders => {
            let tooth = (dx + phase).rem_euclid(17);
            (
                (8 - (tooth - 8).abs()) / 2,
                (dx - phase).div_euclid(11).rem_euclid(3) - 1,
            )
        }
    }
}
