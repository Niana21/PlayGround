//! Original material art direction: quiet polygonal masses, broken bevels,
//! non-colliding rear silhouettes, actual-material animation and hero poses.
use super::*;
use emberfield_sim::cave_world::Province;
pub(super) const HERO: &[u8] = include_bytes!("../../../assets/cave/hero57.rgba");
/// Jittered anisotropic plates. Edges are interrupted; never a black crack net.
pub(super) fn stratum(seed: u32, x: i32, y: i32, soil: bool, b: Biome) -> usize {
    let p = regions56::texture_region(seed, x, y, b);
    let grain = hash(
        seed ^ (x.div_euclid(2) as u32).wrapping_mul(173)
            ^ (y.div_euclid(2) as u32).wrapping_mul(7879),
    );
    if soil {
        let n = noise(seed ^ 0x48554d37, x, y, 11, 7);
        return if n < 300 {
            1
        } else if n > 670 && grain.is_multiple_of(7) {
            3
        } else {
            2
        };
    }
    let (w, h, lean) = match p {
        Province::Timber => (31, 13, 13),
        Province::Shale => (33, 8, 9),
        Province::Karst => (17, 35, 71),
        Province::Mycelium => (23, 23, 27),
        Province::Basalt => (13, 39, 89),
        Province::Oil => (29, 17, -9),
    };
    let u = x;
    let v = y + x.div_euclid(lean);
    let (cx, cy) = (u.div_euclid(w), v.div_euclid(h));
    let mut best = i32::MAX;
    let mut next = i32::MAX;
    let mut id = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (qx, qy) = (cx + dx, cy + dy);
            let z = hash(seed ^ (qx as u32).wrapping_mul(5917) ^ (qy as u32).wrapping_mul(29123));
            let px = qx * w + w / 4 + (z % ((w / 2) as u32)) as i32;
            let py = qy * h + h / 4 + ((z >> 10) % ((h / 2) as u32)) as i32;
            let a = (u - px) * 32 / w;
            let b = (v - py) * 32 / h;
            let d = a * a + b * b;
            if d < best {
                next = best;
                best = d;
                id = z;
            } else {
                next = next.min(d);
            }
        }
    }
    // Large quiet cells, sparse lit facets, seams broken into segments.
    if next - best < 45 && !id.is_multiple_of(3) && grain % 11 < 7 || id.is_multiple_of(7) {
        1
    } else if id.is_multiple_of(13) && grain % 9 < 7 {
        3
    } else {
        2
    }
}
fn mix(a: [u8; 3], b: [u8; 3], t: u16, n: u16) -> [u8; 3] {
    std::array::from_fn(|k| ((a[k] as u16 * (n - t) + b[k] as u16 * t) / n) as u8)
}
/// Actual shape bevel. All shading remains INSIDE the material silhouette.
#[cfg(test)]
pub(super) fn stone(g: &Cave, x: i32, y: i32, m: Matter, c: [u8; 3]) -> [u8; 3] {
    if !matches!(m, Matter::Rock | Matter::Soil) {
        return c;
    }
    stone_with_deposit(g, x, y, m, c, cave::habitat::deposit(g.world.seed, x, y))
}
pub(super) fn stone_with_deposit(
    g: &Cave,
    x: i32,
    y: i32,
    m: Matter,
    mut c: [u8; 3],
    deposit: cave::habitat::Deposit,
) -> [u8; 3] {
    if !matches!(m, Matter::Rock | Matter::Soil) {
        return c;
    }
    let get = |dx, dy| g.field.get(x + dx, y + dy);
    let top = get(0, -1) == Matter::Air;
    let bottom = get(0, 1) == Matter::Air;
    let h = hash(
        g.world.seed
            ^ (x.div_euclid(3) as u32).wrapping_mul(197)
            ^ (y.div_euclid(2) as u32).wrapping_mul(7919),
    );
    let rim = match (m, Biome::at(y as f32)) {
        (Matter::Soil, _) => [130, 119, 79],
        (_, Biome::Mine) => [124, 132, 117],
        (_, Biome::Cistern) => [121, 151, 157],
        (_, Biome::Cinders) => [145, 125, 137],
    };
    if top {
        c = mix(c, rim, if h.is_multiple_of(5) { 1 } else { 2 }, 5);
    } else if get(0, -2) == Matter::Air && h % 5 < 2 {
        c = mix(c, rim, 1, 7);
    } else if bottom || get(1, 0) == Matter::Air {
        c = c.map(|v| (v as u16 * 72 / 100) as u8);
    } else if get(-1, 0) == Matter::Air && h % 7 < 4 {
        c = mix(c, rim, 1, 8);
    }
    // Short overhead shelter shadow, not a global black contour or fake cavity.
    if get(0, -1).solid() && get(-1, 0) == Matter::Air && get(-1, -2).solid() {
        c = c.map(|v| (v as u16 * 86 / 100) as u8);
    }
    if [get(0, -1), get(1, 0), get(-1, 0)].contains(&Matter::Water) {
        c = [
            (c[0] as u16 * 79 / 100) as u8,
            (c[1] as u16 * 9 / 10) as u8,
            c[2].saturating_add(5),
        ];
    }
    // Keep geological deposits readable but stop uniformly bright grit.
    use cave::habitat::Deposit;
    let shift = match deposit {
        Deposit::Clay => (6_i16, 0, -2),
        Deposit::Humus => (-7, 1, -3),
        Deposit::Salt => (2, 4, 8),
        Deposit::Sulfur => (7, 6, -5),
        _ => (0, 0, 0),
    };
    c = [
        (c[0] as i16 + shift.0).clamp(0, 255) as u8,
        (c[1] as i16 + shift.1).clamp(0, 255) as u8,
        (c[2] as i16 + shift.2).clamp(0, 255) as u8,
    ];
    c
}
/// Deep silhouettes are distinct large masses, with the quiet rear face inside.
/// Coordinates and contrast are stable; not a camera vignette or physical wall.
pub(super) fn background(seed: u32, x: i32, y: i32, p: Province) -> [u8; 3] {
    let base: [u8; 3] = match p {
        Province::Timber => [14, 19, 23],
        Province::Shale => [17, 23, 27],
        Province::Karst => [15, 27, 33],
        Province::Mycelium => [24, 18, 33],
        Province::Basalt => [23, 20, 30],
        Province::Oil => [25, 19, 25],
    };
    let bend = noise(seed ^ 0x44505437, 0, y, 1, 101) / 42;
    let qx = (x + bend).div_euclid(79);
    let u = (x + bend).rem_euclid(79);
    let z = hash(seed ^ (qx as u32).wrapping_mul(7919));
    let ridge = match p {
        Province::Karst | Province::Basalt => 16 + (z % 17) as i32,
        Province::Mycelium => 23 + (y.div_euclid(29) + qx).rem_euclid(5),
        _ => 12 + (z % 21) as i32,
    };
    let edge = 39 + (noise(seed ^ 57, x, 0, 67, 1) / 70 - 7);
    let silhouette = (u - edge).abs() < ridge;
    let mass = noise(seed ^ 0x46414337, x, y, 43, 59);
    let mut c: [u8; 3] = if silhouette {
        base.map(|v| v.saturating_sub(7))
    } else {
        base.map(|v| v + if mass > 590 { 8 } else { 4 })
    };
    if !silhouette && mass > 420 && mass < 490 {
        c = c.map(|v| v.saturating_sub(3));
    }
    // Very rare structured traces, not an infinite regular cage.
    if p == Province::Timber
        && z % 5 < 2
        && u == edge - ridge
        && (y + (z % 37) as i32).rem_euclid(91) < 56
    {
        c = [27, 29, 29];
    }
    c
}
/// Original two forest distances with irregular crown groups, no physical trees.
pub(super) fn forest(seed: u32, x: i32, y: i32, mut c: [u8; 3]) -> [u8; 3] {
    for (period, ground, base, col) in [(73, 157, 105, [35, 48, 52]), (57, 158, 83, [26, 43, 43])] {
        let q = x.div_euclid(period);
        for k in q - 1..=q + 1 {
            let z = hash(seed ^ (k as u32).wrapping_mul(11587) ^ period as u32);
            if z.is_multiple_of(7) {
                continue;
            }
            let cx = k * period + period / 2 + (z % 17) as i32 - 8;
            let top = base + ((z >> 8) % 26) as i32;
            let dy = y - top;
            let dx = x - cx;
            if dy < 0 || y >= ground {
                continue;
            }
            let trunk = dx.abs() <= 1 + (ground - y) / 43;
            let crown = if z.is_multiple_of(3) {
                // Overlapping offset lobes; interruptions belong to the edge,
                // not to diagonal holes across the entire crown.
                let rag = (hash(
                    z ^ (dx.div_euclid(2) as u32).wrapping_mul(173)
                        ^ (dy.div_euclid(2) as u32).wrapping_mul(919),
                ) % 3) as i32
                    - 1;
                [
                    (0, 12, 10, 12),
                    (-8, 22, 9, 11),
                    (8, 22, 10, 10),
                    (-5, 31, 9, 8),
                    (5, 31, 10, 8),
                ]
                .iter()
                .any(|&(cx, cy, rx, ry)| {
                    let a = dx - cx;
                    let b = dy - cy;
                    a * a * ry * ry + b * b * rx * rx < (rx * rx * ry * ry) + (rag * rx * ry * 5)
                })
            } else {
                let width = ((dy * 2 / 5).min(21) - (dy.rem_euclid(11) / 3)).max(0);
                dx.abs() <= width && dy < ground - top - 8
            };
            if trunk || crown {
                c = col;
            }
        }
    }
    c
}
pub(super) fn liquid_index(g: &Cave, x: i32, y: i32, m: Matter, top: bool) -> usize {
    let tick = (g.tick / 4) as i32;
    if top {
        let q = (x + tick).rem_euclid(if m == Matter::Water { 29 } else { 47 });
        return if q < 3 {
            4
        } else if m == Matter::Oil && q >= 10 {
            2
        } else {
            3
        };
    }
    if m == Matter::Water && g.field.get(x - 2, y) != m && g.field.get(x + 2, y) != m {
        return if (y - tick * 2 + x.rem_euclid(3)).rem_euclid(13) < 3 {
            3
        } else {
            2
        };
    }
    let shallow = (1..=4).any(|d| g.field.get(x, y - d) != m);
    if shallow {
        if (x / 3 + y + tick / 3).rem_euclid(37) < 2 {
            3
        } else {
            2
        }
    } else {
        1
    }
}
pub(super) fn flame_index(x: i32, y: i32, t: u32) -> usize {
    let flow = (y * 2 - x.div_euclid(3) - (t / 2) as i32).rem_euclid(17);
    if flow < 3 {
        4
    } else if flow < 10 {
        3
    } else {
        2
    }
}
/// Cosmetic falling glints start only below actual exposed Water, stop at any
/// non-Air cell and do not emit material, moisture, damage, sound or light.
pub(super) fn wet_glints(p: &mut Paint, g: &Cave, ox: i32, oy: i32) {
    for y in (oy..oy + HEIGHT as i32).step_by(5) {
        for x in (ox..ox + WIDTH as i32).step_by(5) {
            if g.field.get(x, y) != Matter::Water || g.field.get(x, y + 1) != Matter::Air {
                continue;
            }
            let z =
                hash(g.world.seed ^ (x as u32).wrapping_mul(1717) ^ (y as u32).wrapping_mul(611));
            if !z.is_multiple_of(3) {
                continue;
            }
            let age = (g.tick.wrapping_add(z) % 43) as i32;
            if age > 17 {
                continue;
            }
            let dy = age * age / 18 + 1;
            let mut clear = true;
            for yy in y + 1..=y + dy {
                if g.field.get(x, yy) != Matter::Air {
                    clear = false;
                    break;
                }
            }
            if clear {
                p.dot(x - ox, y + dy - oy, [72, 124, 139]);
                if dy > 2 {
                    p.dot(x - ox, y + dy - 1 - oy, [32, 65, 81]);
                }
            }
        }
    }
}
/// Preserve family52 drawings but use individual seeded phases and distinct
/// cadence. A real attack warning holds a readable anticipation pose; this
/// never changes the actual attack timer, hitbox or projectile emission.
pub(super) fn enemy_clock(foe: &cave::Foe, tick: u32, seed: u32) -> u32 {
    let phase = hash(
        seed ^ (foe.origin.x as u32).wrapping_mul(181) ^ (foe.origin.y as u32).wrapping_mul(919),
    ) % 6;
    let period = match foe.kind {
        0 => 3,
        1 => 8,
        2 => 10,
        3 => 2,
        _ => 7,
    };
    let frame = if foe.warning > 0. {
        if foe.warning > 0.28 { 2 } else { 4 }
    } else {
        ((tick / period) + phase) % 6
    };
    frame * 4
}
#[derive(Default)]
pub(super) struct ActorMotion {
    seed: Option<u32>,
    last: Option<(u32, V2)>,
    phase: f32,
}
impl ActorMotion {
    pub(super) fn frame(&mut self, g: &Cave) -> usize {
        if self.seed != Some(g.world.seed) {
            self.seed = Some(g.world.seed);
            self.last = None;
            self.phase = 0.;
        }
        if let Some((tick, at)) = self.last
            && tick != g.tick
        {
            let d = (g.pos.x - at.x).abs();
            if g.grounded && d < 32. {
                self.phase = (self.phase + d / 4.).rem_euclid(6.);
            }
        }
        self.last = Some((g.tick, g.pos));
        if !g.grounded && g.vel.y.abs() > 5. {
            12 + (g.tick as usize / 5) % 6
        } else if g.grounded && g.vel.x.abs() > 3. {
            self.phase as usize % 6
        } else {
            6 + (g.tick as usize / 10) % 6
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hero_has_eighteen_new_distinct_poses_with_binary_alpha() {
        assert_eq!(HERO.len(), 18 * 1536);
        let all = HERO
            .chunks_exact(1536)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(all.len(), 18);
        assert_ne!(
            HERO,
            &include_bytes!("../../../assets/cave/hero52.rgba")[..]
        );
        for f in HERO.chunks_exact(1536) {
            let n = f.chunks_exact(4).filter(|c| c[3] > 0).count();
            assert!((70..210).contains(&n), "{n}");
            assert!(f.chunks_exact(4).all(|c| c[3] == 0 || c[3] == 255));
        }
    }
    #[test]
    fn facet_grammars_are_six_unique_quiet_clustered_patterns() {
        let mut maps = std::collections::BTreeSet::new();
        for (x, y) in [
            (200, 400),
            (900, 400),
            (200, 900),
            (900, 900),
            (200, 1400),
            (900, 1400),
        ] {
            let m: Vec<_> = (0..96)
                .flat_map(|dy| {
                    (0..96).map(move |dx| stratum(0, x + dx, y + dy, false, Biome::at(y as f32)))
                })
                .collect();
            assert!(m.iter().filter(|v| **v == 2).count() > m.len() / 2);
            assert!(m.iter().all(|v| *v > 0 && *v < 4));
            let equal = m
                .chunks_exact(96)
                .map(|r| r.windows(2).filter(|p| p[0] == p[1]).count())
                .sum::<usize>();
            assert!(equal * 100 / (96 * 95) > 65);
            maps.insert(m);
        }
        assert_eq!(maps.len(), 6);
    }
    #[test]
    fn facet_lookup_handles_negative_world_coordinates() {
        for y in -32..16 {
            for x in -32..16 {
                assert!((1..=3).contains(&stratum(41, x, y, false, Biome::Mine)));
            }
        }
    }
    #[test]
    fn rear_faces_are_dark_and_seeded_not_bright_foreground() {
        for p in Province::ALL {
            for y in 300..350 {
                for x in -30..30 {
                    let c = background(41, x, y, p);
                    assert_eq!(c, background(41, x, y, p));
                    assert!(c.iter().all(|v| *v < 50));
                }
            }
        }
    }
    #[test]
    fn real_upper_lip_is_brighter_than_real_underside() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(100, 300, 25, 15, Matter::Rock);
        let old = g.field.cells.clone();
        let a = stone(&g, 110, 300, Matter::Rock, [70; 3]);
        let b = stone(&g, 110, 314, Matter::Rock, [70; 3]);
        assert!(
            a.iter().map(|v| *v as u32).sum::<u32>() > b.iter().map(|v| *v as u32).sum::<u32>()
        );
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn stone_finish_does_not_recolour_unrelated_materials() {
        let g = Cave::new(41);
        for m in [Matter::Air, Matter::Water, Matter::Fire, Matter::Wood] {
            assert_eq!(stone(&g, 100, 300, m, [45; 3]), [45; 3]);
        }
    }
    #[test]
    fn fluid_and_flame_indices_animate_without_editing_field() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(100, 300, 40, 12, Matter::Water);
        let old = g.field.cells.clone();
        let mut frames = std::collections::BTreeSet::new();
        for t in [0, 12, 24, 48] {
            g.tick = t;
            frames.insert(
                (100..140)
                    .map(|x| liquid_index(&g, x, 300, Matter::Water, true))
                    .collect::<Vec<_>>(),
            );
            for x in 100..140 {
                assert!((1..=4).contains(&liquid_index(&g, x, 300, Matter::Water, true)));
                assert!((2..=4).contains(&flame_index(x, 300, t)));
            }
        }
        assert!(frames.len() >= 3);
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn wet_glints_are_air_masked_and_nonmutating() {
        let mut g = Cave::new(41);
        g.field = cave::Field::empty();
        g.field.rect(40, 40, 260, 1, Matter::Water);
        g.field.rect(40, 49, 260, 4, Matter::Rock);
        let old = g.field.cells.clone();
        for tick in [0, 5, 12, 28, u32::MAX] {
            g.tick = tick;
            let mut b = vec![0; WIDTH * HEIGHT * 4];
            wet_glints(&mut Paint::new(&mut b), &g, 0, 0);
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if b[(y * WIDTH + x) * 4 + 3] != 0 {
                        assert_eq!(g.field.get(x as i32, y as i32), Matter::Air);
                    }
                }
            }
        }
        assert_eq!(old, g.field.cells);
    }
    #[test]
    fn enemy_phases_are_individual_and_real_warning_is_readable() {
        let g = Cave::new(41);
        let mut f = g.foes[0];
        f.warning = 0.;
        let phases: std::collections::BTreeSet<_> = (0..24)
            .map(|i| {
                f.origin.x = i as f32 * 11.;
                enemy_clock(&f, 0, 41)
            })
            .collect();
        assert!(phases.len() > 1);
        f.warning = 0.7;
        assert_eq!(enemy_clock(&f, 0, 41), enemy_clock(&f, 10, 41));
        f.warning = 0.1;
        assert_eq!(enemy_clock(&f, 0, 41), 16);
    }
    #[test]
    fn walking_phase_is_distance_driven_and_frozen_at_same_tick() {
        let mut g = Cave::new(41);
        let mut a = ActorMotion::default();
        g.grounded = true;
        g.vel = V2::new(30., 0.);
        let f = a.frame(&g);
        for _ in 0..20 {
            assert_eq!(a.frame(&g), f);
        }
        g.pos.x += 8.;
        g.tick += 1;
        assert_eq!(a.frame(&g), 2);
        g.tick += 1;
        assert_eq!(a.frame(&g), 2);
    }
    #[test]
    fn new_airborne_and_idle_banks_do_not_require_simulation_mutation() {
        let mut g = Cave::new(41);
        let mut a = ActorMotion::default();
        g.grounded = false;
        g.vel.y = 30.;
        assert!((12..18).contains(&a.frame(&g)));
        g.grounded = true;
        g.vel = V2::new(0., 0.);
        assert!((6..12).contains(&a.frame(&g)));
    }
}
