//! Finite biome-specific sites. All water/oil starts as ordinary material cells.
//! No emitters, hidden refill or decorative water substituted for simulation.
use super::*;
fn basin(f: &mut Field, c: V2, rx: i32, depth: i32, mat: Matter) {
    for dx in -rx..=rx {
        let shape = (1. - (dx as f32 / rx as f32).powi(2)).max(0.);
        let h = (shape.sqrt() * depth as f32) as i32;
        for dy in -3..=h {
            f.put(
                c.x as i32 + dx,
                c.y as i32 + dy,
                if dy >= 0 { mat } else { Matter::Air },
            );
        }
        for dy in h + 1..=h + 4 {
            f.put(c.x as i32 + dx, c.y as i32 + dy, Matter::Rock);
        }
    }
    for side in [-1, 1] {
        f.rect(c.x as i32 + side * rx, c.y as i32 - 1, 2, 5, Matter::Rock);
    }
}
pub(super) fn feature(r: &Room, f: &mut Field) {
    let c = r.center;
    let side = if r.variant & 1 == 0 { -1. } else { 1. };
    match r.scene {
        Scene::Waterfall => {
            // A perched finite cistern leaks through a2cell lip into its lower lake.
            let head = c + V2::new(side * 48., -40.);
            basin(f, head + V2::new(0., -5.), 21, 16, Matter::Water);
            let lip = head.x as i32 + (side * 18.) as i32;
            f.rect(lip - 1, head.y as i32 + 4, 3, 49, Matter::Air);
            f.rect(lip, head.y as i32 + 5, 1, 45, Matter::Water);
            basin(f, c + V2::new(side * 40., 31.), 43, 15, Matter::Water);
        }
        Scene::Grove => {
            for j in 0..5 {
                let x = c.x as i32 - 58 + j * 25;
                if let Some((roof, floor)) = outline(r, x) {
                    for dy in 0..(8 + (r.variant as i32 & 7)) {
                        let xx = x + dy / 5;
                        if f.get(xx, roof - 1 + dy) == Matter::Air {
                            f.put(xx, roof - 1 + dy, Matter::Wood);
                        }
                    }
                    for dx in -7_i32..=7 {
                        let y = floor + 1 - dx.abs() / 3;
                        if f.get(x + dx, y) == Matter::Air {
                            f.put(x + dx, y, Matter::Wood);
                        }
                    }
                }
            }
            if r.variant.is_multiple_of(2) {
                basin(f, c + V2::new(side * 40., 28.), 24, 9, Matter::Water);
            }
        }
        Scene::Geode => {
            let chamber = c + V2::new(side * 48., -24.);
            ellipse(f, chamber, 23, 29, Matter::Air);
            for j in 0..7 {
                let a = j as f32 * std::f32::consts::TAU / 7.;
                let p = chamber + V2::new(a.cos() * 21., a.sin() * 26.);
                ellipse(f, p, 2, 4, Matter::Crystal);
            }
            // A second branch rejoins the main chamber at a different height.
            // Both branches are optional; the mandatory graph route stays separate.
            carve_path(
                f,
                &[
                    c + V2::new(-side * 22., -6.),
                    chamber + V2::new(0., -12.),
                    chamber,
                    c + V2::new(side * 27., 17.),
                ],
                r.variant ^ 0x47454f44,
            );
            // Sealed flammable pockets in the local basalt, discoverable by digging.
            ellipse(f, c + V2::new(-side * 48., 30.), 17, 9, Matter::Oil);
        }
        _ => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basin_contains_large_finite_liquid_volume() {
        let mut f = Field::empty();
        basin(&mut f, V2::new(100., 100.), 40, 15, Matter::Water);
        let n = f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        assert!(n > 800 && n < 1600);
        assert_eq!(f.get(100, 120), Matter::Air);
        assert!(f.get(100, 116).solid());
    }
    #[test]
    fn oil_basin_uses_real_burnable_material() {
        let mut f = Field::empty();
        basin(&mut f, V2::new(100., 100.), 30, 12, Matter::Oil);
        assert_eq!(f.get(100, 101), Matter::Oil);
        assert_eq!(f.cells[101 * W + 100].fuel, crate::cave::tempo::OIL_FUEL);
    }
    #[test]
    fn waterfall_has_stored_water_and_open_lip() {
        let mut f = Field::empty();
        let mut r = World::plan(41).rooms[20].clone();
        r.scene = Scene::Waterfall;
        r.variant = 3;
        r.center = V2::new(200., 200.);
        feature(&r, &mut f);
        assert!(f.cells.iter().filter(|c| c.mat == Matter::Water).count() > 1200);
        assert_eq!(f.get(266, 175), Matter::Water);
        assert_eq!(f.turn, 0);
    }
    #[test]
    fn finite_waterfall_really_drains_without_creating_water() {
        let mut f = Field::empty();
        let mut r = World::plan(41).rooms[20].clone();
        r.scene = Scene::Waterfall;
        r.variant = 3;
        r.center = V2::new(300., 300.);
        feature(&r, &mut f);
        let count = |f: &Field| f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        let upper = |f: &Field| {
            (258..278)
                .flat_map(|y| (330..369).map(move |x| (x, y)))
                .filter(|(x, y)| f.get(*x, *y) == Matter::Water)
                .count()
        };
        let before = count(&f);
        let stored = upper(&f);
        for _ in 0..180 {
            f.tick(r.center);
        }
        assert_eq!(count(&f), before);
        assert!(upper(&f) < stored);
        assert_eq!(f.turn, 180);
    }
}
