//! Six contiguous ecological/geological provinces within the three depth bands.
//! Shared address for generation, habitat and rendering, not a room checkerboard.
use super::{Biome, geology::noise};
use crate::{
    V2,
    cave::{Field, Matter},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Province {
    Timber,
    Shale,
    Karst,
    Mycelium,
    Basalt,
    Oil,
}
impl Province {
    pub const ALL: [Self; 6] = [
        Self::Timber,
        Self::Shale,
        Self::Karst,
        Self::Mycelium,
        Self::Basalt,
        Self::Oil,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Timber => "КРЕПЁЖНЫЕ ШТОЛЬНИ",
            Self::Shale => "СЛАНЦЕВЫЕ ОСЫПИ",
            Self::Karst => "КАРСТОВЫЙ ВОДОСБОР",
            Self::Mycelium => "МИЦЕЛИАЛЬНЫЕ СВОДЫ",
            Self::Basalt => "БАЗАЛЬТОВЫЕ КОЛОННЫ",
            Self::Oil => "НЕФТЯНЫЕ КАРМАНЫ",
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::Timber => "КР",
            Self::Shale => "ОС",
            Self::Karst => "ВД",
            Self::Mycelium => "ГР",
            Self::Basalt => "БЗ",
            Self::Oil => "НФ",
        }
    }
    pub fn boundary(seed: u32, y: i32) -> i32 {
        crate::cave::W as i32 / 2 + noise(seed ^ 0x50524f56, 0, y, 1, 137) / 9 - 56
    }
    pub fn at(seed: u32, x: i32, y: i32) -> Self {
        Self::in_band(seed, x, y, Biome::at(y as f32))
    }
    pub fn in_band(seed: u32, x: i32, y: i32, b: Biome) -> Self {
        let right = (x >= Self::boundary(seed, y)) ^ (seed & 1 != 0);
        match (b, right) {
            (Biome::Mine, false) => Self::Timber,
            (Biome::Mine, true) => Self::Shale,
            (Biome::Cistern, false) => Self::Karst,
            (Biome::Cistern, true) => Self::Mycelium,
            (Biome::Cinders, false) => Self::Basalt,
            (Biome::Cinders, true) => Self::Oil,
        }
    }
    pub fn relief(self, t: f32, dx: f32, v: u32) -> (f32, f32) {
        let a = (1. - t * t).max(0.).sqrt();
        let variation = (v % 9) as f32 - 4.;
        match self {
            Self::Timber => (18. + a * (17. + variation), 13. + a * 12.),
            Self::Shale => (
                14. + a * 19.,
                13. + ((1. - t) * 4.).floor() * 3. + variation.abs(),
            ),
            Self::Karst => (9. + a * (56. + variation), 14. + a * 32.),
            Self::Mycelium => (19. + a * 37. + (dx * 0.065).sin() * 5., 17. + a * 26.),
            Self::Basalt => (
                12. + a * 44. + (dx.div_euclid(13.).rem_euclid(3.) - 1.) * 2.,
                15. + a * 28.,
            ),
            Self::Oil => (15. + a * (23. + variation), 14. + a * 19.),
        }
    }
}
/// Authored finite vessel, not an infinite liquid source. The breakable side
/// mouth always faces the room; the returned plug can be hit by normal spells.
pub fn vessel(f: &mut Field, c: V2, liquid: Matter, wall: Matter, side: i32) -> V2 {
    let (x, y) = (c.x as i32, c.y as i32);
    f.rect(x - 12, y - 10, 25, 21, wall);
    f.rect(x - 9, y - 7, 19, 15, Matter::Air);
    f.rect(x - 9, y - 3, 19, 11, liquid);
    let plug = V2::new((x + side * 11) as f32, (y + 4) as f32);
    f.rect(
        x + side * 11 - 1,
        y + 1,
        3,
        7,
        if liquid == Matter::Water {
            Matter::Soil
        } else {
            Matter::Wood
        },
    );
    plug
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_seed_has_all_six_contiguous_regions() {
        for seed in [0, 1, 41, 778, u32::MAX] {
            let mut found = std::collections::BTreeSet::new();
            for y in [400, 900, 1400] {
                let mut changes = 0;
                let mut last = Province::at(seed, 10, y);
                for x in 10..1170 {
                    let p = Province::at(seed, x, y);
                    found.insert(p);
                    changes += usize::from(p != last);
                    last = p;
                }
                assert_eq!(changes, 1);
            }
            assert_eq!(found.len(), 6);
        }
    }
    #[test]
    fn region_boundary_is_seeded_and_moves_gradually() {
        assert_ne!(Province::boundary(41, 900), Province::boundary(42, 900));
        for y in 216..1656 {
            assert!((Province::boundary(41, y) - Province::boundary(41, y + 1)).abs() <= 1);
        }
    }
    #[test]
    fn six_reliefs_are_not_a_palette_swap() {
        let profiles: std::collections::BTreeSet<_> = Province::ALL
            .into_iter()
            .map(|p| {
                (-60..=60)
                    .map(|x| {
                        let (a, b) = p.relief((x as f32 / 70.).abs(), x as f32, 41);
                        (a as i32, b as i32)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(profiles.len(), 6);
    }
    #[test]
    fn sealed_cistern_has_finite_conserved_real_water() {
        let mut f = Field::empty();
        vessel(&mut f, V2::new(300., 300.), Matter::Water, Matter::Rock, 1);
        let count = |f: &Field| f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        let before = count(&f);
        assert_eq!(before, 209);
        for _ in 0..60 {
            f.tick(V2::new(300., 300.));
        }
        assert_eq!(count(&f), before);
        assert_eq!(f.get(300, 304), Matter::Water);
    }
    #[test]
    fn broken_plug_releases_water_without_refill() {
        let mut f = Field::empty();
        let plug = vessel(&mut f, V2::new(300., 300.), Matter::Water, Matter::Rock, 1);
        let count = |f: &Field| f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        let n = count(&f);
        f.rect(plug.x as i32 - 1, 301, 3, 7, Matter::Air);
        for _ in 0..100 {
            f.tick(V2::new(300., 300.));
        }
        assert_eq!(count(&f), n);
        assert!((320..400).any(|y| (315..345).any(|x| f.get(x, y) == Matter::Water)));
        assert!(
            (293..308)
                .flat_map(|y| (291..310).map(move |x| (x, y)))
                .filter(|&(x, y)| f.get(x, y) == Matter::Water)
                .count()
                < n
        );
    }
    #[test]
    fn oil_vessel_has_actual_burnable_fuel_and_wood_plug() {
        let mut f = Field::empty();
        let p = vessel(&mut f, V2::new(300., 300.), Matter::Oil, Matter::Rock, -1);
        assert_eq!(f.get(p.x as i32, p.y as i32), Matter::Wood);
        assert!(f.ignite(300, 304));
        assert!(f.hot(300, 304));
        assert!(f.cells.iter().any(|c| c.mat == Matter::Oil && c.fuel > 0));
    }
    fn interaction(liquid: Matter, wand: usize) -> (usize, usize, usize) {
        use crate::cave::{Cave, Controls};
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.flora = Default::default();
        c.foes.clear();
        c.world.caches.clear();
        c.pos = V2::new(540., 304.);
        c.vel = V2::ZERO;
        c.field.rect(470, 313, 110, 5, Matter::Bedrock);
        vessel(&mut c.field, V2::new(500., 300.), liquid, Matter::Rock, 1);
        let mut fire = 0;
        let mut outside = 0;
        for _ in 0..240 {
            c.step(Controls {
                fire: true,
                wand,
                aim: V2::new(-1., 0.),
                ..Controls::default()
            });
            fire = fire.max(
                c.field
                    .cells
                    .iter()
                    .filter(|c| {
                        c.mat == Matter::Fire
                            || (matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
                    })
                    .count(),
            );
            outside = outside.max(
                (312..360)
                    .flat_map(|y| (470..550).map(move |x| (x, y)))
                    .filter(|&(x, y)| c.field.get(x, y) == liquid)
                    .count(),
            );
        }
        (
            outside,
            fire,
            c.field.cells.iter().filter(|c| c.mat == liquid).count(),
        )
    }
    #[test]
    fn ordinary_spark_shots_open_real_cistern_plug() {
        let (outside, _, n) = interaction(Matter::Water, 0);
        assert!(outside > 10);
        assert_eq!(n, 209);
    }
    #[test]
    fn ordinary_ember_shots_ignite_real_oil_vessel() {
        let (_, fire, n) = interaction(Matter::Oil, 1);
        assert!(fire > 0);
        assert!(n < 209);
    }
}
