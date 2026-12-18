//! Landscape contracts, not claims of native Noita generation identity.
use super::*;
use crate::cave_world::{World, geology};
#[test]
fn intact_host_rock_does_not_contain_mobile_sand_everywhere() {
    for seed in [0, 1, 41, 778, u32::MAX] {
        for y in (216..1660).step_by(13) {
            for x in (20..1160).step_by(11) {
                assert_ne!(
                    geology::substrate(seed, x, y),
                    Matter::Sand,
                    "host powder seed{seed} {x},{y}"
                );
            }
        }
    }
}
#[test]
fn competent_host_is_the_majority_in_each_province() {
    for seed in [0, 41, 42] {
        for (x0, y0) in [
            (50, 250),
            (760, 250),
            (50, 760),
            (760, 760),
            (50, 1250),
            (760, 1250),
        ] {
            let mut rock = 0;
            let mut total = 0;
            for y in (y0..y0 + 250).step_by(3) {
                for x in (x0..x0 + 250).step_by(3) {
                    rock += usize::from(geology::substrate(seed, x, y) == Matter::Rock);
                    total += 1;
                }
            }
            assert!(
                rock * 100 >= total * 70,
                "seed{seed} {x0},{y0}: rock{rock}/{total}"
            );
        }
    }
}
#[test]
fn forest_topsoil_has_real_rock_subsoil_not_a_bedrock_slab() {
    for seed in [0, 41, 42] {
        let c = Cave::new(seed);
        let x = c.world.spawn.x as i32 - 30;
        assert_eq!(c.field.get(x, surface::GROUND), Matter::Soil);
        assert_eq!(c.field.get(x, surface::GROUND + 12), Matter::Rock);
    }
    // The eastern massif cannot be a hard rectangle ending at HEIGHT.
    let c = Cave::new(41);
    let cx = c.world.rooms[c.world.start_room].center.x as i32;
    assert_eq!(c.field.get(cx + 140, surface::HEIGHT - 2), Matter::Rock);
}
#[test]
fn intact_sand_still_exists_in_finite_authored_pockets() {
    let w = World::plan(41);
    let f = w.rasterize();
    let count = f.cells.iter().filter(|c| c.mat == Matter::Sand).count();
    assert!(
        count > 200,
        "No sand was allowed to disappear entirely: {count}"
    );
    assert!(
        count < W * H / 20,
        "powder exceeds bounded scene scale {count}"
    );
}
#[test]
fn mountain_profile_is_not_one_straight_diagonal_cut() {
    let c = Cave::new(41);
    let cx = c.world.rooms[c.world.start_room].center.x as i32;
    let fronts: Vec<_> = [20, 45, 70, 95]
        .into_iter()
        .map(|y| {
            (cx - 50..cx + 108)
                .find(|&x| c.field.get(x, y) == Matter::Bedrock)
                .unwrap()
        })
        .collect();
    let ds: Vec<_> = fronts.windows(2).map(|p| p[0] - p[1]).collect();
    assert!(
        ds.iter().max().unwrap() - ds.iter().min().unwrap() >= 6,
        "single slope {fronts:?}"
    );
}
#[test]
fn landscape_keeps_existing_actor_route_and_finite_physics_contracts() {
    for seed in [0, 41, u32::MAX] {
        let c = Cave::new(seed);
        assert!(!c.blocked(c.pos));
        for p in surface::route(&c.world).windows(2) {
            let d = p[1] - p[0];
            let n = d.length().ceil().max(1.) as usize;
            for j in 0..=n {
                assert!(
                    !c.blocked(p[0] + d * (j as f32 / n as f32)),
                    "seed{seed} entry{j}/{n}"
                );
            }
        }
    }
}

#[test]
fn underground_shallow_soil_does_not_grow_sunlit_forms_through_a_roof() {
    let mut f = Field::empty();
    f.rect(100, 140, 40, 6, Matter::Soil);
    assert_eq!(habitat::form_at(&f, 41, 120, 140), habitat::Form::Fissure);
    f.rect(100, 90, 40, 8, Matter::Rock);
    assert_eq!(habitat::form_at(&f, 41, 120, 140), habitat::Form::Pale);
    f.rect(118, 90, 5, 8, Matter::Air);
    assert_eq!(habitat::form_at(&f, 41, 120, 140), habitat::Form::Fissure);
}
#[test]
fn floor_cover_does_not_paint_air_roofs_or_real_liquids() {
    let mut f = Field::empty();
    f.rect(20, 300, 300, 6, Matter::Rock);
    f.rect(20, 250, 300, 6, Matter::Rock);
    f.rect(100, 290, 20, 10, Matter::Water);
    let before = f.cells.clone();
    geology::coat_floors(41, &mut f);
    for y in 240..308 {
        for x in 20..320 {
            let i = y * W + x;
            if f.cells[i] != before[i] {
                assert_eq!(before[i].mat, Matter::Rock);
                assert_eq!(f.cells[i].mat, Matter::Soil);
                assert!(y == 250 || y == 300 || before[(y - 1) * W + x].mat == Matter::Rock);
            }
            if before[i].mat == Matter::Air || before[i].mat == Matter::Water {
                assert_eq!(f.cells[i], before[i]);
            }
        }
    }
    assert!(f.cells.iter().any(|c| c.mat == Matter::Soil));
}
