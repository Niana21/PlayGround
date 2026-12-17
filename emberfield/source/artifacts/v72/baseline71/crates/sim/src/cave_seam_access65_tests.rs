use super::*;
use crate::cave::{H, W};
use crate::cave_world::{Province, World, nature, seams};
fn fixture() -> (Field, Seam) {
    let mut f = Field::empty();
    let s = Seam {
        x: 400,
        y: 400,
        width: 16,
        province: Province::Shale,
        detour: 60,
    };
    f.rect(400, 389, 16, 23, Matter::Rock);
    f.rect(360, 409, 36, 4, Matter::Rock);
    f.rect(420, 409, 36, 4, Matter::Rock);
    (f, s)
}
fn get(f: &Field, s: &Seam) -> Option<Access> {
    with_prefix(f, &SolidPrefix::new(f), s)
}
#[test]
fn finds_existing_dry_rock_landings_without_writing_field() {
    let (f, s) = fixture();
    let before = f.cells.clone();
    let a = get(&f, &s).unwrap();
    assert_eq!(a.left, V2::new(392., 400.));
    assert_eq!(a.right, V2::new(424., 400.));
    assert_eq!(f.cells, before);
}
#[test]
fn floating_clear_mouth_is_not_a_landing() {
    let (mut f, s) = fixture();
    f.rect(360, 409, 36, 4, Matter::Air);
    assert!(get(&f, &s).is_none());
}
#[test]
fn both_sides_required_not_just_the_entry() {
    let (mut f, s) = fixture();
    f.rect(420, 409, 36, 4, Matter::Air);
    assert!(get(&f, &s).is_none());
}
#[test]
fn soil_sand_wood_and_resource_do_not_count_as_stable_rock() {
    let (f, s) = fixture();
    for m in [
        Matter::Soil,
        Matter::Sand,
        Matter::Wood,
        Matter::Crystal,
        Matter::Bedrock,
    ] {
        let mut q = f.clone();
        q.rect(360, 409, 36, 4, m);
        assert!(get(&q, &s).is_none(), "{m:?}");
    }
}
#[test]
fn rejects_liquid_anywhere_in_the_landing_body() {
    let (mut f, s) = fixture();
    f.rect(360, 392, 36, 17, Matter::Water);
    assert!(get(&f, &s).is_none());
}
#[test]
fn rejects_solid_overhang_even_with_clear_point_ray() {
    let (mut f, s) = fixture();
    f.rect(360, 392, 36, 1, Matter::Rock);
    assert!(f.line_clear(V2::new(392., 400.), s.left()));
    assert!(get(&f, &s).is_none());
}
#[test]
fn below_maximum_rise_requires_full_empty_rectangle() {
    let (mut f, s) = fixture();
    f.rect(360, 409, 36, 4, Matter::Air);
    f.rect(360, 429, 36, 4, Matter::Rock);
    let a = get(&f, &s).unwrap();
    assert_eq!(a.left.y, 420.);
    f.rect(360, 410, 36, 1, Matter::Water);
    assert!(get(&f, &s).is_none());
}
#[test]
fn distant_floor_is_not_silently_accepted() {
    let (mut f, s) = fixture();
    f.rect(360, 409, 36, 4, Matter::Air);
    f.rect(360, s.y + MAX_RISE + 10, 36, 4, Matter::Rock);
    assert!(get(&f, &s).is_none());
}
#[test]
fn excavation_does_not_remove_the_certified_support() {
    let (mut f, s) = fixture();
    let a = get(&f, &s).unwrap();
    seams::apply(&mut f, std::slice::from_ref(&s));
    assert_eq!(get(&f, &s), Some(a));
    for p in [a.left, a.right] {
        assert_eq!(f.get(p.x as i32, p.y as i32 + 9), Matter::Rock);
    }
}
#[test]
fn generated_staging_certificates_agree_with_independent_cell_scan() {
    for seed in [0, 41, 42, u32::MAX] {
        let w = World::plan(seed);
        let f = nature::rasterize_base(&w);
        let ss = seams::plan(&w, &f);
        assert!(!ss.is_empty());
        for s in ss {
            let a = get(&f, &s).unwrap();
            assert_eq!(get(&f, &s), Some(a));
            for (p, m) in [(a.left, s.left()), (a.right, s.right())] {
                let (x, y) = (p.x as i32, p.y as i32);
                assert!((0..=MAX_RISE).contains(&(y - s.y)));
                assert!((4..=MAX_OFFSET).contains(&((p.x - m.x).abs() as i32)));
                assert!(x >= 3 && x < W as i32 - 3 && y >= 8 && y < H as i32 - 9);
                for yy in s.y - 8..=y + 8 {
                    for xx in (m.x as i32).min(x) - 3..=(m.x as i32).max(x) + 3 {
                        assert_eq!(f.get(xx, yy), Matter::Air);
                    }
                }
                assert!((-2..=1).any(|dx| f.get(x + dx, y + 9) == Matter::Rock
                    && f.get(x + dx + 1, y + 9) == Matter::Rock));
            }
        }
    }
}
