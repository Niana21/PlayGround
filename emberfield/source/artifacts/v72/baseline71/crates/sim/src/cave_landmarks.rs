//! Original regional set-pieces and physical ecotones. Not imported tile maps.
//! All stores are finite ordinary cells; final actor reserves still win.
use super::{COLS, Province, World, nature, roll};
use crate::{
    V2,
    cave::{Field, Matter},
};
#[derive(Clone, Debug)]
pub struct Landmark {
    pub room: usize,
    pub province: Province,
    pub center: V2,
    pub variant: u32,
}
impl Landmark {
    pub fn name(&self) -> &'static str {
        match self.province {
            Province::Timber => "двухъярусная крепь",
            Province::Shale => "осыпной бункер",
            Province::Karst => "ступени водосбора",
            Province::Mycelium => "корневой колодец",
            Province::Basalt => "каменный орган",
            Province::Oil => "нефтяная выработка",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Ecotone {
    pub a: usize,
    pub b: usize,
    pub center: V2,
    pub from: Province,
    pub to: Province,
}
/// One destination per province. Prefer a room with an existing cache, but do
/// not add reward stock or move seals/enemies in order to decorate the world.
pub fn plan(w: &World) -> Vec<Landmark> {
    Province::ALL
        .into_iter()
        .map(|p| {
            let (i, r) = w
                .rooms
                .iter()
                .enumerate()
                .filter(|(_, r)| r.province == p && !r.refuge && r.center != w.exit)
                .min_by_key(|(i, _)| {
                    (
                        u8::from(!w.caches.iter().any(|c| c.room == *i)),
                        u8::from((i / COLS).is_multiple_of(4) || (i / COLS) % 4 == 3),
                        u8::from(i % COLS == 0 || i % COLS == COLS - 1),
                        roll(w.seed, 156, *i),
                    )
                })
                .expect("province has rooms");
            Landmark {
                room: i,
                province: p,
                center: r.center,
                variant: roll(w.seed, 157, i),
            }
        })
        .collect()
}
/// Locate real address changes on the existing bent graph embedding, not at
/// the midpoint of arbitrary rooms. Keep transitions away from refuge pads.
pub fn transitions(w: &World) -> Vec<Ecotone> {
    let mut out = Vec::new();
    for e in &w.edges {
        if w.rooms[e.a].refuge || w.rooms[e.b].refuge {
            continue;
        }
        let path = nature::spine(w, e);
        let mut found = None;
        'segments: for pair in path.windows(2) {
            let d = pair[1] - pair[0];
            let n = d.length().ceil().max(1.) as usize;
            let mut last = Province::at(w.seed, pair[0].x as i32, pair[0].y as i32);
            for k in 1..=n {
                let c = pair[0] + d * (k as f32 / n as f32);
                let p = Province::at(w.seed, c.x as i32, c.y as i32);
                if p != last {
                    found = Some((c, last, p));
                    break 'segments;
                }
                last = p;
            }
        }
        if let Some((center, from, to)) = found {
            out.push(Ecotone {
                a: e.a,
                b: e.b,
                center,
                from,
                to,
            });
        }
    }
    out
}
fn ellipse(f: &mut Field, c: V2, rx: i32, ry: i32, m: Matter) {
    for dx in -rx..=rx {
        let h = ((1. - (dx as f32 / rx as f32).powi(2)).max(0.).sqrt() * ry as f32) as i32;
        f.rect(c.x as i32 + dx, c.y as i32 - h, 1, h * 2 + 1, m);
    }
}
/// A stepped open trough: real stone bottom/ends, finite liquid, optional lip.
fn trough(f: &mut Field, x: i32, y: i32, width: i32, depth: i32, m: Matter, lip: i32) {
    f.rect(x, y, width, depth + 3, Matter::Rock);
    f.rect(x + 3, y - 3, width - 6, depth + 3, Matter::Air);
    f.rect(x + 3, y, width - 6, depth, m);
    if lip != 0 {
        let xx = if lip > 0 { x + width - 3 } else { x };
        f.rect(xx, y, 3, 3, Matter::Air);
    }
}
fn carve_site(f: &mut Field, s: &Landmark) {
    let (x, y) = (s.center.x as i32, s.center.y as i32);
    // Each silhouette is a connected multi-space composition, not a prop stamp.
    match s.province {
        Province::Timber => {
            f.rect(x - 60, y - 52, 121, 77, Matter::Air);
            ellipse(f, s.center + V2::new(0., -36.), 60, 25, Matter::Air);
        }
        Province::Shale => {
            ellipse(f, s.center + V2::new(-22., -12.), 40, 47, Matter::Air);
            ellipse(f, s.center + V2::new(28., -32.), 35, 33, Matter::Air);
        }
        Province::Karst => {
            ellipse(f, s.center + V2::new(-32., -30.), 29, 51, Matter::Air);
            ellipse(f, s.center + V2::new(7., -8.), 34, 45, Matter::Air);
            ellipse(f, s.center + V2::new(40., 8.), 27, 35, Matter::Air);
        }
        Province::Mycelium => {
            ellipse(f, s.center + V2::new(0., -23.), 57, 55, Matter::Air);
            ellipse(f, s.center + V2::new(-30., 14.), 32, 30, Matter::Air);
        }
        Province::Basalt => {
            ellipse(f, s.center + V2::new(0., -24.), 63, 62, Matter::Air);
        }
        Province::Oil => {
            ellipse(f, s.center + V2::new(-27., -24.), 36, 35, Matter::Air);
            ellipse(f, s.center + V2::new(28., 4.), 37, 25, Matter::Air);
            f.rect(x - 40, y - 18, 80, 30, Matter::Air);
        }
    }
}
fn furnish_site(f: &mut Field, s: &Landmark) {
    let (x, y) = (s.center.x as i32, s.center.y as i32);
    let side = if s.variant & 1 == 0 { -1 } else { 1 };
    match s.province {
        Province::Timber => {
            for dx in [-51, -24, 27, 51] {
                f.rect(x + dx, y - 56, 3, 83, Matter::Wood);
            }
            f.rect(x - 54, y - 49, 111, 4, Matter::Wood);
            f.rect(x - 54, y - 26, 42, 3, Matter::Wood);
            f.rect(x + 15, y - 26, 42, 3, Matter::Wood);
            for k in 0..18 {
                f.rect(x - 50 + k, y - 47 + k, 3, 2, Matter::Wood);
                f.rect(x + 50 - k, y - 47 + k, 3, 2, Matter::Wood);
            }
        }
        Province::Shale => {
            let bx = x + side * 34;
            // A finite loose load over a real burnable bottom, not glued sand.
            f.rect(bx - 18, y - 63, 37, 32, Matter::Rock);
            f.rect(bx - 14, y - 66, 29, 31, Matter::Air);
            f.rect(bx - 14, y - 60, 29, 25, Matter::Sand);
            f.rect(bx - 14, y - 35, 29, 4, Matter::Wood);
            for dx in -23_i32..=23 {
                let h = (23 - dx.abs()) / 3;
                f.rect(x - side * 24 + dx, y + 27 - h, 1, h + 1, Matter::Sand);
            }
        }
        Province::Karst => {
            trough(f, x - 57, y - 48, 32, 12, Matter::Water, 1);
            trough(f, x - 21, y - 20, 35, 13, Matter::Water, 1);
            trough(f, x + 20, y + 13, 37, 14, Matter::Water, 0);
            // Deliberate small spill channels connect the three finite stores.
            f.rect(x - 25, y - 45, 6, 29, Matter::Air);
            f.rect(x + 14, y - 17, 6, 34, Matter::Air);
        }
        Province::Mycelium => {
            for dx in [-48, 43] {
                f.rect(x + dx, y - 66, 4, 104, Matter::Wood);
                for k in 0..22 {
                    f.rect(
                        x + dx + if dx < 0 { k / 3 } else { -k / 3 },
                        y - 59 + k,
                        3,
                        2,
                        Matter::Wood,
                    );
                }
            }
            for dx in -47_i32..=47 {
                let yy = y + 28 + (dx.abs() / 12);
                f.rect(x + dx, yy, 1, 9, Matter::Soil);
            }
            trough(f, x - 49, y + 26, 34, 8, Matter::Water, 0);
            f.rect(x + 26, y - 32, 19, 5, Matter::Soil);
        }
        Province::Basalt => {
            for (i, dx) in [-53, -39, -24, 25, 40, 53].into_iter().enumerate() {
                let h = 18 + (i as i32 * 11) % 37;
                f.rect(x + dx - 4, y + 34 - h, 9, h + 19, Matter::Rock);
                f.rect(x + dx - 2, y + 32 - h, 5, 3, Matter::Crystal);
            }
        }
        Province::Oil => {
            let bx = x - side * 34;
            super::province::vessel(
                f,
                V2::new(bx as f32, (y - 33) as f32),
                Matter::Oil,
                Matter::Rock,
                side,
            );
            f.rect(bx - 3, y - 70, 7, 28, Matter::Rock);
            trough(f, x + side * 25 - 21, y + 22, 43, 10, Matter::Oil, 0);
            for k in 0..22 {
                f.rect(bx + side * (11 + k), y - 19 + k / 2, 2, 3, Matter::Wood);
            }
        }
    }
}
pub fn build_site(f: &mut Field, s: &Landmark) {
    carve_site(f, s);
    furnish_site(f, s);
}
/// Furnish after broad connection/cache carving, but before exact body cuts.
pub fn furnish(w: &World, f: &mut Field) {
    for s in &w.landmarks {
        furnish_site(f, s);
    }
}
pub fn build(w: &World, f: &mut Field) {
    for e in &w.ecotones {
        ellipse(f, e.center, 23, 26, Matter::Air);
        let (x, y) = (e.center.x as i32, e.center.y as i32);
        // Small physical sediment lenses mark the contact outside its body tube.
        for side in [-1, 1] {
            let p = if side < 0 { e.from } else { e.to };
            let m = match p {
                Province::Mycelium => Matter::Soil,
                Province::Shale => Matter::Sand,
                _ => Matter::Rock,
            };
            for dx in 15_i32..=23 {
                f.rect(x + side * dx, y + 22, 1, (dx - 14) / 2 + 1, m);
            }
        }
    }
    for s in &w.landmarks {
        carve_site(f, s);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_destinations_are_seeded_non_refuge_and_reward_contextual() {
        for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
            let w = World::plan(seed);
            assert_eq!(w.landmarks.len(), 6);
            for s in &w.landmarks {
                assert!(!w.rooms[s.room].refuge);
                assert_eq!(w.rooms[s.room].province, s.province);
                assert!(w.caches.iter().any(|c| c.room == s.room));
            }
            assert!(
                w.landmarks
                    .iter()
                    .map(|s| s.room)
                    .eq(plan(&w).iter().map(|s| s.room))
            );
        }
    }
    #[test]
    fn contacts_lie_on_real_address_boundaries() {
        for seed in [0, 41, 42, 778] {
            let w = World::plan(seed);
            assert!(w.ecotones.len() >= 3);
            for e in &w.ecotones {
                assert_ne!(e.from, e.to);
                assert!(w.edges.iter().any(|v| v.a == e.a && v.b == e.b));
                let p = e.center;
                assert!((-2..=2).any(|dy| (-2..=2).any(|dx| Province::at(
                    seed,
                    p.x as i32 + dx,
                    p.y as i32 + dy
                ) == e.from)));
            }
        }
    }
    #[test]
    fn six_material_compositions_have_different_footprints() {
        let mut maps = std::collections::BTreeSet::new();
        for province in Province::ALL {
            let mut f = Field::empty();
            build_site(
                &mut f,
                &Landmark {
                    room: 0,
                    province,
                    center: V2::new(400., 400.),
                    variant: 41,
                },
            );
            let bytes: Vec<_> = (310..460)
                .flat_map(|y| (320..480).map(move |x| (x, y)))
                .map(|(x, y)| f.get(x, y) as u8)
                .collect();
            maps.insert(bytes);
        }
        assert_eq!(maps.len(), 6);
    }
    #[test]
    fn cascade_uses_conserved_real_water_not_refill() {
        let mut f = Field::empty();
        build_site(
            &mut f,
            &Landmark {
                room: 0,
                province: Province::Karst,
                center: V2::new(400., 400.),
                variant: 41,
            },
        );
        let count = |f: &Field| f.cells.iter().filter(|c| c.mat == Matter::Water).count();
        let n = count(&f);
        assert!(n > 700);
        let initial = f.cells.clone();
        for _ in 0..90 {
            f.tick(V2::new(400., 400.));
        }
        assert_eq!(count(&f), n);
        assert_ne!(initial, f.cells);
    }
    #[test]
    fn hopper_retains_finite_sand_above_burnable_bottom() {
        let mut f = Field::empty();
        build_site(
            &mut f,
            &Landmark {
                room: 0,
                province: Province::Shale,
                center: V2::new(400., 400.),
                variant: 41,
            },
        );
        assert_eq!(f.get(434, 366), Matter::Wood);
        assert_eq!(f.get(434, 360), Matter::Sand);
        let n = f.cells.iter().filter(|c| c.mat == Matter::Sand).count();
        assert!(n > 700);
        for _ in 0..20 {
            f.tick(V2::new(400., 400.));
        }
        assert_eq!(f.get(434, 360), Matter::Sand);
        assert_eq!(n, f.cells.iter().filter(|c| c.mat == Matter::Sand).count());
    }
    #[test]
    fn supported_organ_has_actual_crystal_caps() {
        let mut f = Field::empty();
        build_site(
            &mut f,
            &Landmark {
                room: 0,
                province: Province::Basalt,
                center: V2::new(400., 400.),
                variant: 41,
            },
        );
        for dx in [-53, -39, -24, 25, 40, 53] {
            assert_eq!(f.get(400 + dx, 450), Matter::Rock);
        }
        assert!(f.cells.iter().filter(|c| c.mat == Matter::Crystal).count() >= 90);
    }
    #[test]
    fn ordinary_ember_burns_hopper_bottom_and_releases_real_load() {
        use crate::cave::{Cave, Controls};
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.flora = Default::default();
        c.foes.clear();
        c.world.caches.clear();
        build_site(
            &mut c.field,
            &Landmark {
                room: 0,
                province: Province::Shale,
                center: V2::new(400., 400.),
                variant: 41,
            },
        );
        c.pos = V2::new(434., 406.);
        c.vel = V2::ZERO;
        c.field.rect(420, 415, 29, 4, Matter::Bedrock);
        c.field.rect(390, 460, 100, 4, Matter::Bedrock);
        let original = c
            .field
            .cells
            .iter()
            .filter(|v| v.mat == Matter::Sand)
            .count();
        let mut hot = 0;
        for _ in 0..600 {
            c.step(Controls {
                fire: true,
                wand: 1,
                aim: V2::new(0., -1.),
                ..Controls::default()
            });
            hot = hot.max(
                c.field
                    .cells
                    .iter()
                    .filter(|v| v.mat == Matter::Wood && v.life > 0)
                    .count(),
            );
        }
        assert!(hot > 0);
        assert!(c.field.get(434, 366) != Matter::Wood);
        let below = (375..460)
            .flat_map(|y| (415..455).map(move |x| (x, y)))
            .filter(|&(x, y)| c.field.get(x, y) == Matter::Sand)
            .count();
        assert!(below > 100, "released {below}");
        assert!(
            c.field
                .cells
                .iter()
                .filter(|v| v.mat == Matter::Sand)
                .count()
                <= original
        );
    }
    #[test]
    fn final_landmark_world_preserves_full_body_rooms_and_contacts() {
        let w = World::plan(41);
        let f = w.rasterize();
        for s in &w.landmarks {
            for dy in -8..=8 {
                for dx in -3..=3 {
                    assert!(
                        !f.get(s.center.x as i32 + dx, s.center.y as i32 + dy)
                            .solid(),
                        "{:?}",
                        s.province
                    );
                }
            }
        }
        for e in &w.ecotones {
            assert_eq!(f.get(e.center.x as i32, e.center.y as i32), Matter::Air);
        }
    }
}
