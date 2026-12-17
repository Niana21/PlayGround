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
    // A competent host comes first. Mobile powders belong to finite authored
    // pockets, NOT a thresholded field extending through every intact wall.
    // These are our original strata, not a port of Noita's native field solver.
    let fold = noise(seed ^ 0x464f4c44, x, 0, 211, 1) / 28;
    let fold2 = noise(seed ^ 0x4c415945, x, 0, 97, 1) / 95;
    let band = (y + fold + fold2 + (seed % 79) as i32).rem_euclid(113);
    let province = super::Province::at(seed, x, y);
    let width = match province {
        super::Province::Timber => 17,
        super::Province::Shale => 11,
        super::Province::Karst => 7,
        super::Province::Mycelium => 23,
        super::Province::Basalt => 2,
        super::Province::Oil => 5,
    };
    // A long depositional sheet with a second, rarer seam. Layer amplitude is
    // coherent along x; no per-pixel material dithering and no floating sand.
    let lens = noise(seed ^ 0x4c454e53, x, y, 191, 137);
    if band < width || (52..55).contains(&band) && lens > 680 {
        Matter::Soil
    } else {
        Matter::Rock
    }
}
/// Finite weathered cover on actual UPWARD rock faces only. Never paints Air,
/// liquids, an overhang underside, props or an unsupported material veneer.
/// Done before scene furniture/actor reservation; final pass settles weak caps.
pub fn coat_floors(seed: u32, f: &mut crate::cave::Field) {
    use super::Province;
    for x in 6..crate::cave::W as i32 - 6 {
        for y in super::GRID_TOP as i32..crate::cave::H as i32 - 8 {
            if f.get(x, y) != Matter::Rock
                || f.get(x, y - 1) != Matter::Air
                || f.get(x, y + 1) != Matter::Rock
                || f.get(x, y + 2) != Matter::Rock
            {
                continue;
            }
            let patch = noise(seed ^ 0x57454154, x, y, 83, 71);
            let threshold = match Province::at(seed, x, y) {
                Province::Timber => 300,
                Province::Shale => 670,
                Province::Karst => 620,
                Province::Mycelium => 240,
                Province::Basalt | Province::Oil => 900,
            };
            if patch < threshold {
                continue;
            }
            let depth = 2 + (noise(seed ^ 0x43415053, x, y, 47, 41) / 256);
            for dy in 0..depth {
                if f.get(x, y + dy) != Matter::Rock {
                    break;
                }
                f.put(x, y + dy, Matter::Soil);
            }
        }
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
