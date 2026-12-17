//! Smooth ecological contacts and original landmark rear silhouettes.
//! No terrain mutation, physical fluid sprite or unearned map reveal.
use super::*;
use emberfield_sim::cave_world::{GRID_TOP, LAYER_HEIGHT, Province};
fn blend(a: [u8; 3], b: [u8; 3], t: u16, n: u16) -> [u8; 3] {
    std::array::from_fn(|k| ((a[k] as u16 * (n - t) + b[k] as u16 * t) / n) as u8)
}
/// Stable world-locked 2x2 clusters interleave two actual texture grammars.
/// This is not animated noise and never changes the physical material.
pub(super) fn texture_region(seed: u32, x: i32, y: i32, b: Biome) -> Province {
    let edge = Province::boundary(seed, y);
    let d = x - edge;
    if !(-18..18).contains(&d) {
        return Province::in_band(seed, x, y, b);
    }
    let h = hash(
        seed ^ (x.div_euclid(2) as u32).wrapping_mul(5371)
            ^ (y.div_euclid(2) as u32).wrapping_mul(9277),
    );
    let xx = if h % 36 < (d + 18) as u32 {
        edge + 20
    } else {
        edge - 20
    };
    Province::in_band(seed, xx, y, b)
}
fn horizontal(seed: u32, x: i32, y: i32, b: Biome) -> [u8; 3] {
    let edge = Province::boundary(seed, y);
    let d = x - edge;
    let raw = |xx| province55::background_in(seed, x, y, Province::in_band(seed, xx, y, b));
    if !(-24..24).contains(&d) {
        return raw(x);
    }
    blend(raw(edge - 26), raw(edge + 26), (d + 24) as u16, 48)
}
pub(super) fn background(seed: u32, x: i32, y: i32) -> [u8; 3] {
    for (edge, a, b) in [
        (GRID_TOP + LAYER_HEIGHT, Biome::Mine, Biome::Cistern),
        (GRID_TOP + 2 * LAYER_HEIGHT, Biome::Cistern, Biome::Cinders),
    ] {
        let d = y - edge as i32;
        if (-24..24).contains(&d) {
            return blend(
                horizontal(seed, x, y, a),
                horizontal(seed, x, y, b),
                (d + 24) as u16,
                48,
            );
        }
    }
    horizontal(seed, x, y, Biome::at(y as f32))
}
/// Every rear pixel is clipped to real Air, never painted over Water or walls.
/// Low values and broken linework separate the rear from physical structures.
pub(super) fn rear(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for s in &g.world.landmarks {
        let (x, y) = (s.center.x as i32, s.center.y as i32);
        if x - ox < -90 || x - ox > WIDTH as i32 + 90 || y - oy < -90 || y - oy > HEIGHT as i32 + 90
        {
            continue;
        }
        let col = match s.province {
            Province::Timber => [35, 31, 29],
            Province::Shale => [31, 33, 34],
            Province::Karst => [27, 40, 44],
            Province::Mycelium => [35, 28, 43],
            Province::Basalt => [32, 30, 39],
            Province::Oil => [37, 29, 29],
        };
        let mut line = |a: (i32, i32), b: (i32, i32)| {
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            let n = dx.abs().max(dy.abs()).max(1);
            for k in 0..=n {
                let xx = x + a.0 + dx * k / n;
                let yy = y + a.1 + dy * k / n;
                if g.field.get(xx, yy) == Matter::Air {
                    p.dot(xx - ox, yy - oy, col);
                }
            }
        };
        match s.province {
            Province::Timber => {
                for dx in [-45, -17, 17, 45] {
                    line((dx, -50), (dx, 25));
                }
                line((-50, -43), (50, -43));
                line((-50, -15), (50, -15));
                line((-45, -43), (-17, -15));
                line((17, -15), (45, -43));
            }
            Province::Shale => {
                for k in 0..5 {
                    line((-57, -48 + k * 13), (54, -24 + k * 13));
                }
            }
            Province::Karst => {
                for k in 0..3 {
                    let dx = -43 + k * 34;
                    line((dx, -67), (dx + 8, -48));
                    line((dx + 8, -48), (dx + 2, 21));
                }
            }
            Province::Mycelium => {
                for side in [-1, 1] {
                    line((side * 40, -63), (side * 28, -32));
                    line((side * 28, -32), (side * 38, 7));
                    line((side * 38, 7), (side * 18, 32));
                    line((side * 28, -32), (side * 12, -20));
                }
            }
            Province::Basalt => {
                for dx in [-51, -34, -17, 0, 17, 34, 51] {
                    line((dx, -66), (dx, 33));
                    line((dx, -66), (dx + 8, -72));
                }
            }
            Province::Oil => {
                line((-52, -46), (48, -46));
                line((-52, -46), (-52, 22));
                line((48, -46), (48, 22));
                line((-52, -46), (-33, -27));
                line((48, -46), (29, -27));
                line((-33, -27), (29, -27));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_grammars_overlap_only_in_bounded_contact() {
        let seed = 41;
        let y = 450;
        let x = Province::boundary(seed, y);
        let mut seen = std::collections::BTreeSet::new();
        for dx in -16..16 {
            for dy in 0..12 {
                seen.insert(texture_region(seed, x + dx, y + dy, Biome::Mine));
            }
        }
        assert_eq!(seen.len(), 2);
        for dx in [-80, 80] {
            assert_eq!(
                texture_region(seed, x + dx, y, Biome::Mine),
                Province::at(seed, x + dx, y)
            );
        }
    }
    #[test]
    fn background_contact_has_no_large_single_cell_palette_step() {
        for y in [400, 695, 696, 900, 1175, 1176, 1400] {
            let x = Province::boundary(41, y);
            let a = background(41, x - 1, y);
            let b = background(41, x, y);
            assert!((0..3).all(|k| a[k].abs_diff(b[k]) < 9));
        }
        for x in [200, 600, 900] {
            for y in [696, 1176] {
                let a = background(41, x, y - 1);
                let b = background(41, x, y);
                assert!((0..3).all(|k| a[k].abs_diff(b[k]) < 9));
            }
        }
    }
    #[test]
    fn landmark_rear_is_air_masked_quiet_and_nonmutating() {
        let g = Cave::new(41);
        let old = g.field.cells.clone();
        let s = &g.world.landmarks[0];
        let (ox, oy) = (s.center.x as i32 - 192, s.center.y as i32 - 108);
        let mut b = vec![0; WIDTH * HEIGHT * 4];
        rear(&mut Paint::new(&mut b), &g, ox, oy);
        assert_eq!(g.field.cells, old);
        assert!(b.chunks_exact(4).any(|c| c[3] > 0));
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let c = &b[(y * WIDTH + x) * 4..][..4];
                if c[3] > 0 {
                    assert_eq!(g.field.get(ox + x as i32, oy + y as i32), Matter::Air);
                    assert!(c[..3].iter().all(|v| *v < 50));
                }
            }
        }
    }
}
