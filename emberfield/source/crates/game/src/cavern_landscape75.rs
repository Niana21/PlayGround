//! Original landscape art. Texture follows a material family, never substitutes
//! sand art for collision rock. All domains world-locked, no time/RNG mutation.
use super::*;
use emberfield_sim::cave_world::Province;
pub(super) fn stratum(seed: u32, x: i32, y: i32, soil: bool, b: Biome) -> usize {
    let p = regions56::texture_region(seed, x, y, b);
    let bend = noise(seed ^ 0x42454444, x, 0, 113, 1) / 90;
    let mass = noise(seed ^ 0x46414345, x, y, 71, 53);
    if soil {
        // Packed earth: quiet body, a few rounded clods, no stone joints/net.
        let clod = noise(seed ^ 0x434c4f44, x, y, 9, 6);
        let seam = (y + bend).rem_euclid(19);
        return if clod < 250 && mass < 500 {
            1
        } else if seam == 0 && clod > 670 {
            3
        } else {
            2
        };
    }
    let (joint, facet) = match p {
        Province::Timber => {
            let bed = (y + bend + x.div_euclid(19)).rem_euclid(29);
            (bed == 0 && mass > 420, bed == 1 && mass > 680)
        }
        Province::Shale => {
            let bed = (y + bend + x.div_euclid(8)).rem_euclid(11);
            (bed == 0 && mass > 470, bed == 1 && mass > 720)
        }
        Province::Karst => {
            let v = (x + noise(seed ^ 0x4b415253, 0, y, 1, 101) / 110).rem_euclid(31);
            (v == 0 && mass > 400, v == 1 && mass > 650)
        }
        Province::Mycelium => {
            let bed = (y + bend + x.div_euclid(31)).rem_euclid(43);
            (bed == 0 && mass > 460, mass > 800)
        }
        Province::Basalt => {
            let v = (x + bend / 3).rem_euclid(19);
            let block = (y + (x.div_euclid(19).rem_euclid(2) * 21)).rem_euclid(47);
            ((v == 0 || block == 0) && mass > 430, v == 1 && mass > 700)
        }
        Province::Oil => {
            let bed = (y + bend - x.div_euclid(27)).rem_euclid(23);
            (bed == 0 && mass > 380, bed == 1 && mass > 680)
        }
    };
    if joint || mass < 180 {
        1
    } else if facet {
        3
    } else {
        2
    }
}
/// Non-colliding rear grammar. Colours stay much darker than foreground;
/// no item/entity silhouettes, UI markers, or repeated bright cage.
pub(super) fn background(seed: u32, x: i32, y: i32, p: Province) -> [u8; 3] {
    let base: [u8; 3] = match p {
        Province::Timber => [19, 23, 25],
        Province::Shale => [21, 25, 28],
        Province::Karst => [17, 29, 34],
        Province::Mycelium => [26, 22, 33],
        Province::Basalt => [23, 24, 32],
        Province::Oil => [28, 23, 27],
    };
    let n = noise(seed ^ 0x4241434b, x, y, 103, 89);
    let fold = noise(seed ^ 0x44455054, 0, y, 1, 149) / 45;
    let q = (x + fold).div_euclid(113);
    let u = (x + fold).rem_euclid(113);
    let z = hash(seed ^ (q as u32).wrapping_mul(7919));
    let (silhouette, trace) = match p {
        Province::Timber => {
            let yy = (y + (z % 67) as i32).rem_euclid(131);
            let edge = 19 + (z % 21) as i32;
            (
                u < edge,
                z.is_multiple_of(3) && ((u == edge && yy < 91) || (yy == 18 && u < 74)),
            )
        }
        Province::Shale => {
            let bed = (y + x.div_euclid(5) + fold).rem_euclid(67);
            (bed < 16 + n / 90, bed == 18 && n > 670)
        }
        Province::Karst => {
            let taper = (y + (z % 47) as i32).rem_euclid(163);
            let width = (43 - taper / 4).max(9);
            ((u - 51).abs() < width, false)
        }
        Province::Mycelium => {
            let meander = noise(seed ^ 0x524f4f54, 0, y, 1, 53) / 55;
            ((u - 49 - meander).abs() < 14 + n / 115, false)
        }
        Province::Basalt => {
            let facet = (x + fold / 4).rem_euclid(47);
            (facet < 17, facet == 19 && n > 620)
        }
        Province::Oil => {
            let bed = (y + fold / 2 + x.div_euclid(21)).rem_euclid(79);
            (bed < 24 + n / 90, bed == 28 && n > 640)
        }
    };
    if trace {
        base.map(|v| v + 7)
    } else if silhouette {
        base.map(|v| v.saturating_sub(7))
    } else {
        base.map(|v| v + if n > 640 { 5 } else { 2 })
    }
}
/// Title illustration uses the same ORIGINAL mountain profile as play, but
/// no world instance/visited state is sampled. It does not reveal a seed's map.
#[cfg(test)]
pub(super) fn title(bytes: &mut [u8], seed: u32) {
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let mut c = [
                42 + (y / 11) as u8,
                47 + (y / 13) as u8,
                65 + (y / 15) as u8,
            ];
            let far = 101 + noise(seed ^ 0x534b5931, x, 0, 89, 1) / 31;
            if y > far {
                c = [40, 48, 61];
            }
            c = look57::forest(seed, x, y - 27, c);
            let ridge = cave::surface::ridge_y(170, x) + 27;
            if y >= ridge {
                let body = noise(seed ^ 0x4d415353, x, y, 67, 51);
                c = if (y + x / 9).rem_euclid(29) == 0 && body > 500 {
                    [44, 49, 48]
                } else {
                    [55, 61, 59]
                };
                let dx = x - 170;
                if (-31..=62).contains(&dx)
                    && y > 146 + dx * dx / 150
                    && y < 184 + (dx - 25).max(0) * 4 / 5
                {
                    c = [12, 24, 29];
                }
            }
            if y >= 185 && x < 167 {
                c = if y < 188 { [69, 61, 42] } else { [29, 38, 38] };
            }
            let i = (y as usize * WIDTH + x as usize) * 4;
            bytes[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
}
/// Animated flora may bend, but it may not repaint a surviving rock wall.
/// The physical body solver/plant growth are unchanged; this is a draw clip.
pub(super) fn flora<'a>(p: &mut Paint<'a>, g: &'a Cave, ox: i32, oy: i32) {
    let clip = p.terrain_clip;
    p.terrain_clip = Some((&g.field, ox, oy));
    biomes::colonies(p, g, ox, oy);
    biomes::living_flora(p, g, ox, oy);
    province55::life(p, g, ox, oy);
    biomes::remnants(p, g, ox, oy);
    p.terrain_clip = clip;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flora_layer_cannot_overpaint_solids_or_change_the_world() {
        let g = Cave::new(41);
        let cells = g.field.cells.clone();
        for (ox, oy) in [(200, 80), (400, 260), (180, 800)] {
            let mut data = vec![119; WIDTH * HEIGHT * 4];
            flora(&mut Paint::new(&mut data), &g, ox, oy);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if g.field.get(ox + x as i32, oy + y as i32).solid() {
                        let i = (y * WIDTH + x) * 4;
                        assert_eq!(&data[i..i + 4], &[119; 4]);
                    }
                }
            }
        }
        assert_eq!(g.field.cells, cells);
    }
    #[test]
    fn material_families_have_quiet_bodies_without_one_pixel_confetti() {
        for seed in [0, 41, u32::MAX] {
            for (x, y, b) in [
                (200, 400, Biome::Mine),
                (900, 400, Biome::Mine),
                (200, 900, Biome::Cistern),
                (900, 900, Biome::Cistern),
                (200, 1400, Biome::Cinders),
                (900, 1400, Biome::Cinders),
            ] {
                for soil in [false, true] {
                    let mut body = 0;
                    let mut equal = 0;
                    for dy in 0..80 {
                        for dx in 0..96 {
                            let a = stratum(seed, x + dx, y + dy, soil, b);
                            body += usize::from(a == 2);
                            equal += usize::from(a == stratum(seed, x + dx + 1, y + dy, soil, b));
                            assert!((1..=3).contains(&a));
                        }
                    }
                    assert!(body * 100 > 80 * 96 * 70, "body{body} seed{seed} x{x} y{y}");
                    assert!(equal * 100 > 80 * 96 * 80, "continuity{equal}");
                }
            }
        }
    }
    #[test]
    fn region_contact_is_one_boundary_not_a_salt_and_pepper_zone() {
        for y in 300..420 {
            let x = Province::boundary(41, y);
            let mut changes = 0;
            let mut last = regions56::texture_region(41, x - 24, y, Biome::Mine);
            for xx in x - 23..=x + 24 {
                let next = regions56::texture_region(41, xx, y, Biome::Mine);
                changes += usize::from(last != next);
                last = next;
            }
            assert_eq!(changes, 1);
        }
    }
    #[test]
    fn sky_uses_the_same_ridge_as_physical_generation() {
        let g = Cave::new(41);
        let cx = g.world.rooms[g.world.start_room].center.x as i32;
        for y in 10..115 {
            for x in cx - 80..cx + 106 {
                assert_eq!(
                    surface54::sky(&g, x, y).is_some(),
                    cave::surface::exterior(&g.world, x, y)
                );
            }
        }
    }
    #[test]
    fn clay_or_humus_does_not_paint_competent_rock_like_soil() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(90, 90, 30, 30, Matter::Rock);
        use cave::habitat::Deposit;
        let c = [65, 65, 65];
        let plain = look57::stone_with_deposit(&g, 100, 100, Matter::Rock, c, Deposit::Stone);
        for d in [Deposit::Clay, Deposit::Humus] {
            assert_eq!(
                look57::stone_with_deposit(&g, 100, 100, Matter::Rock, c, d),
                plain
            );
        }
    }
}
