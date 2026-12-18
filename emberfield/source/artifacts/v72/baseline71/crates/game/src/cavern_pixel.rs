//! Original world-locked cluster art. No simulation edits, blur or screen noise.
use super::*;
use emberfield_sim::cave_world::geology::noise;
/// Three scales: quiet geological mass, correlated grit, isolated mineral grains.
/// Native1px inclusions are intentional here, unlike0.51's all-flat2px planes.
pub(super) fn stratum(seed: u32, x: i32, y: i32, soil: bool, b: Biome) -> usize {
    if y >= emberfield_sim::cave_world::GRID_TOP as i32 {
        return province55::strata(seed, x, y, soil, b);
    }
    let mass = noise(seed ^ 0x504c4154, x, y, 57, 37);
    let grit = noise(
        seed ^ 0x47524954,
        x,
        y,
        if soil { 7 } else { 5 },
        if soil { 5 } else { 4 },
    );
    let grain = hash(seed ^ (x as u32).wrapping_mul(131) ^ (y as u32).wrapping_mul(7879)) % 100;
    let band = match b {
        Biome::Mine => (y + noise(seed ^ 712, x, 0, 89, 1) / 110).rem_euclid(31),
        Biome::Cistern => (y + x / 7 + noise(seed ^ 812, x, 0, 61, 1) / 80).rem_euclid(43),
        Biome::Cinders => (x + y / 3 + noise(seed ^ 912, 0, y, 1, 73) / 70).rem_euclid(37),
    };
    if soil {
        if grit < 350 || grain < 13 {
            1
        } else if grain > 87 && grit > 470 {
            3
        } else {
            2
        }
    } else if (band == 0 && mass > 560) || grit < 300 || mass < 280 || grain < 7 {
        1
    } else if (grit > 580 && grain > 76) || (grit > 720 && grain > 41) {
        3
    } else {
        2
    }
}
/// Directional broken rim reads terrain geometry without outlining every pixel.
pub(super) fn rim(seed: u32, x: i32, y: i32, edges: [bool; 4], body: usize) -> usize {
    let [top, left, right, bottom] = edges;
    let chip = hash(
        seed ^ (x.div_euclid(3) as u32).wrapping_mul(131)
            ^ (y.div_euclid(2) as u32).wrapping_mul(619),
    );
    if top {
        if chip.is_multiple_of(7) { 4 } else { 3 }
    } else if bottom {
        1
    } else if left {
        if chip.is_multiple_of(5) { 3 } else { 2 }
    } else if right {
        1
    } else {
        body
    }
}
pub(super) fn background(seed: u32, x: i32, y: i32, b: Biome) -> [u8; 3] {
    if y >= emberfield_sim::cave_world::GRID_TOP as i32 {
        return regions56::background(seed, x, y);
    }
    let (qx, qy) = (x.div_euclid(3) * 3, y.div_euclid(3) * 3);
    let mass = noise(seed ^ 0x46415231, qx, qy, 151, 113);
    let near = noise(seed ^ 0x46415232, qx, qy, 73, 159);
    let mut c: [u8; 3] = match b {
        Biome::Mine => [9, 14, 23],
        Biome::Cistern => [16, 13, 23],
        Biome::Cinders => [21, 12, 27],
    };
    let plane = if mass < 340 {
        0
    } else if mass < 600 {
        1
    } else {
        2
    };
    let lift = if near > 630 { 3 } else { 0 };
    c[0] += plane * 2 + lift;
    c[1] += plane * 3 + lift;
    c[2] += plane * 4 + lift;
    // Broad distant silhouettes. Quiet, disconnected bedding, never a cage of
    // bright grid lines behind the player; these have no collision meaning.
    let fold = noise(seed ^ 0x46415246, qx, 0, 173, 1) / 28;
    if (y + fold).rem_euclid(83) < 2 && near > 670 {
        c = c.map(|v| v.saturating_sub(3));
    }
    if b == Biome::Mine && mass > 540 {
        let xx = (x + (seed % 43) as i32).rem_euclid(173);
        let yy = (y + fold / 2).rem_euclid(139);
        if xx < 2 || (yy < 2 && xx < 67) {
            c = [22, 29, 39];
        }
    }
    let seam = noise(seed ^ 0x44495354, x, y, 43, 29);
    if seam < 280 {
        c = c.map(|v| v.saturating_sub(4));
    }
    if (y + fold + x.div_euclid(11)).rem_euclid(29) == 0 && near > 560 {
        c = c.map(|v| v.saturating_sub(4));
    }
    c
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strata_are_seeded_clustered_and_have_no_black_crack_mesh() {
        for b in [Biome::Mine, Biome::Cistern, Biome::Cinders] {
            let (mut equal, mut n) = (0, 0);
            let mut counts = [0; 5];
            for y in 100..228 {
                for x in 100..228 {
                    let v = stratum(41, x, y, false, b);
                    assert_eq!(v, stratum(41, x, y, false, b));
                    counts[v] += 1;
                    equal += usize::from(v == stratum(41, x + 1, y, false, b));
                    n += 1;
                }
            }
            assert_eq!(counts[0], 0);
            assert!(counts[2] > n / 3);
            assert!(equal * 100 / n > 52, "cluster continuity {equal}/{n}");
        }
    }
    #[test]
    fn styles_differ_by_seed_biome_and_soil_without_mutating_a_world() {
        let sample = |seed, b, soil| {
            (0..128)
                .flat_map(|y| (0..128).map(move |x| stratum(seed, x, y, soil, b)))
                .collect::<Vec<_>>()
        };
        let a = sample(41, Biome::Mine, false);
        assert_ne!(a, sample(42, Biome::Mine, false));
        assert_ne!(a, sample(41, Biome::Cistern, false));
        assert_ne!(a, sample(41, Biome::Cinders, false));
        assert_ne!(a, sample(41, Biome::Mine, true));
    }
    #[test]
    fn background_stays_dark_and_world_locked_even_for_negative_coordinates() {
        for b in [Biome::Mine, Biome::Cistern, Biome::Cinders] {
            for y in -20..80 {
                for x in -20..80 {
                    let c = background(41, x, y, b);
                    assert_eq!(c, background(41, x, y, b));
                    assert!(c.into_iter().all(|v| v < 60));
                    assert!(stratum(41, x, y, false, b) < 5);
                }
            }
        }
    }
    #[test]
    fn rims_use_real_direction_not_tile_boundaries() {
        for x in -40..100 {
            assert!(rim(41, x, 100, [true, false, false, false], 2) >= 3);
            assert_eq!(rim(41, x, 100, [false, false, false, true], 2), 1);
            assert_eq!(rim(41, x, 100, [false, false, false, false], 2), 2);
        }
    }
}
