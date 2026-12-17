use super::*;
fn fixture() -> (World, Field, Seam) {
    let w = World::plan(41);
    let mut f = Field::empty();
    f.rect(300, 300, 100, 100, Matter::Rock);
    f.rect(310, 310, 80, 80, Matter::Air);
    f.rect(345, 310, 8, 60, Matter::Rock);
    let s = Seam {
        x: 342,
        y: 340,
        width: 16,
        province: Province::at(41, 342, 340),
        detour: 0,
    };
    (w, f, s)
}
#[test]
fn prefix_matches_bruteforce_for_all_small_rectangles() {
    let (_, f, _) = fixture();
    let p = SolidPrefix::new(&f);
    for x in (299..402).step_by(3) {
        for y in (299..402).step_by(3) {
            for (w, h) in [(1, 1), (7, 17), (9, 23), (16, 23)] {
                let n = (y..y + h)
                    .flat_map(|yy| (x..x + w).map(move |xx| (xx, yy)))
                    .filter(|&(xx, yy)| f.get(xx, yy).solid())
                    .count() as u32;
                assert_eq!(p.count(x, y, w, h), n);
            }
        }
    }
    assert!(!p.body(-1, 400));
    assert_eq!(p.count(-1, 0, 4, 4), u32::MAX);
}
#[test]
fn local_path_is_a_body_path_not_a_point_ray() {
    let (_, mut f, s) = fixture();
    let d = local_detour(&SolidPrefix::new(&f), &s).unwrap();
    assert!(d >= s.direct() + 24);
    f.rect(345, 340, 8, 1, Matter::Air);
    assert!(f.line_clear(s.left(), s.right()));
    assert!(local_detour(&SolidPrefix::new(&f), &s).unwrap() >= s.direct() + 24);
    f.rect(345, 329, 8, 23, Matter::Air);
    assert_eq!(local_detour(&SolidPrefix::new(&f), &s), Some(s.direct()));
}
#[test]
fn no_route_means_not_an_optional_shortcut() {
    let (_, mut f, s) = fixture();
    f.rect(345, 300, 8, 100, Matter::Rock);
    assert_eq!(local_detour(&SolidPrefix::new(&f), &s), None);
}
#[test]
fn apply_changes_only_rock_and_is_idempotent() {
    let (_, mut f, s) = fixture();
    f.put(s.x, s.y, Matter::Crystal);
    let before = f.cells.clone();
    let n = apply(&mut f, std::slice::from_ref(&s));
    assert!(n > 0);
    for (i, (a, b)) in before.iter().zip(&f.cells).enumerate() {
        if a != b {
            assert_eq!(a.mat, Matter::Rock);
            assert_eq!(b.mat, Matter::Soil);
            assert!(s.contains((i % W) as i32, (i / W) as i32));
        }
        assert_eq!(a.mat.solid(), b.mat.solid());
    }
    assert_eq!(apply(&mut f, &[s]), 0);
}
#[test]
fn candidate_rejects_liquids_resources_and_unclosed_middle() {
    let (w, original, mut s) = fixture();
    let mut f = Field::empty();
    for y in 300..400 {
        for x in 300..400 {
            f.put(x - 64, y + 24, original.get(x, y));
        }
    }
    s.x -= 64;
    s.y += 24;
    s.width = 16;
    // Use a non-protected coordinate from the generated seed; content still synthetic.
    s.province = Province::at(41, s.x, s.y);
    let p = SolidPrefix::new(&f);
    let valid = candidate(&w, &f, &p, s.x, s.y, s.width);
    assert!(valid.is_some());
    for m in [
        Matter::Oil,
        Matter::Water,
        Matter::Crystal,
        Matter::Wood,
        Matter::Bedrock,
        Matter::Sand,
    ] {
        let old = f.get(284, 364);
        f.put(284, 364, m);
        assert!(
            candidate(&w, &f, &SolidPrefix::new(&f), s.x, s.y, s.width).is_none(),
            "{m:?}"
        );
        f.put(284, 364, old);
    }
    // A static coherent soil interbed must not erase an otherwise certified
    // shortcut. Soil is preserved, never re-hardened or turned into powder.
    f.put(284, 364, Matter::Soil);
    assert!(candidate(&w, &f, &SolidPrefix::new(&f), s.x, s.y, s.width).is_some());
    let before = f.get(284, 364);
    apply(&mut f, std::slice::from_ref(&s));
    assert_eq!(f.get(284, 364), before);
    f.rect(s.x, s.y, s.width, 1, Matter::Air);
    assert!(candidate(&w, &f, &SolidPrefix::new(&f), s.x, s.y, s.width).is_none());
}
#[test]
fn refuges_exit_landmarks_and_tree_are_protected() {
    let w = World::plan(41);
    let mut s = Seam {
        x: w.spawn.x as i32,
        y: w.spawn.y as i32,
        width: 16,
        province: Province::Timber,
        detour: 0,
    };
    for p in w
        .rooms
        .iter()
        .filter(|r| r.refuge)
        .map(|r| r.center)
        .chain([w.exit])
        .chain(w.landmarks.iter().map(|l| l.center))
        .chain([crate::cave::ancient::specimen(&w).root])
    {
        s.x = p.x as i32;
        s.y = p.y as i32;
        assert!(protected(&w, &s));
    }
}
#[test]
fn paired_generated_fields_keep_collision_and_stock_exact() {
    for seed in [0, 41, 42, u32::MAX] {
        let w = World::plan(seed);
        let mut f = super::super::nature::rasterize_base(&w);
        let before = f.cells.clone();
        let ss = plan(&w, &f);
        assert!(!ss.is_empty() && ss.len() <= 6);
        assert_eq!(ss, plan(&w, &f));
        for p in Province::ALL {
            assert!(ss.iter().filter(|s| s.province == p).count() <= MAX_PER_PROVINCE);
        }
        let count = apply(&mut f, &ss);
        assert!(count > 0 && count <= 6 * 32 * 23);
        for (i, (a, b)) in before.iter().zip(&f.cells).enumerate() {
            assert_eq!(a.mat.solid(), b.mat.solid());
            if a != b {
                assert_eq!((a.mat, b.mat), (Matter::Rock, Matter::Soil));
                assert!(
                    ss.iter()
                        .any(|s| s.contains((i % W) as i32, (i / W) as i32))
                );
            }
        }
        for s in &ss {
            assert!(s.detour >= s.direct() + 24);
            assert!(!protected(&w, s));
        }
    }
}
#[test]
fn generation_pass_does_not_change_turn_heat_or_fuel() {
    let (_, mut f, s) = fixture();
    f.add_heat(345, 340, 500);
    f.turn = 17;
    let old = f.cells[340 * W + 345];
    apply(&mut f, &[s]);
    let c = f.cells[340 * W + 345];
    assert_eq!(c.heat, old.heat);
    assert_eq!(c.life, old.life);
    assert_eq!(f.turn, 17);
}
#[test]
fn independent_naive_body_bfs_agrees_with_prefix_search() {
    use std::collections::{HashMap, VecDeque};
    fn reference(f: &Field, s: &Seam) -> Option<u16> {
        let start = (s.left().x as i32, s.y);
        let goal = (s.right().x as i32, s.y);
        let mut q = VecDeque::from([start]);
        let mut d = HashMap::from([(start, 0_u16)]);
        while let Some((x, y)) = q.pop_front() {
            let n = d[&(x, y)];
            if (x, y) == goal {
                return Some(n);
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (xx, yy) = (x + dx, y + dy);
                if xx < s.x - 64
                    || xx > s.x + s.width + 64
                    || yy < s.y - 96
                    || yy > s.y + 96
                    || d.contains_key(&(xx, yy))
                {
                    continue;
                }
                if (yy - 8..=yy + 8).all(|y| (xx - 3..=xx + 3).all(|x| !f.get(x, y).solid())) {
                    d.insert((xx, yy), n + 1);
                    q.push_back((xx, yy));
                }
            }
        }
        None
    }
    let (_, mut f, s) = fixture();
    for hole in [0, 1, 9, 17, 23] {
        if hole > 0 {
            f.rect(345, 340 - hole / 2, 8, hole, Matter::Air);
        }
        assert_eq!(local_detour(&SolidPrefix::new(&f), &s), reference(&f, &s));
    }
}
#[test]
fn ordinary_small_blast_opens_soil_but_not_control_rock() {
    use crate::cave::Cave;
    let mut a = Cave::new(41);
    a.foes.clear();
    a.flora = Default::default();
    a.pos = V2::new(100., 100.);
    a.field = Field::empty();
    let s = Seam {
        x: 110,
        y: 100,
        width: 8,
        province: Province::Timber,
        detour: 0,
    };
    a.field.rect(110, 89, 8, 23, Matter::Rock);
    a.blast(V2::new(110., 100.), 3, false);
    assert_eq!(a.field.get(110, 100), Matter::Rock);
    apply(&mut a.field, &[s]);
    a.blast(V2::new(110., 100.), 3, false);
    assert_eq!(a.field.get(110, 100), Matter::Air);
}
#[test]
fn reused_search_scratch_clears_early_exit_queue_and_changed_dimensions() {
    let (_, mut f, s) = fixture();
    let mut scratch = SearchScratch::default();
    for width in [16, 32, 8, 24, 16] {
        let mut q = s.clone();
        q.width = width;
        let p = SolidPrefix::new(&f);
        assert_eq!(
            local_detour_reusing(&p, &q, &mut scratch),
            local_detour(&p, &q)
        );
    }
    f.rect(345, 300, 8, 100, Matter::Rock);
    let p = SolidPrefix::new(&f);
    assert_eq!(local_detour_reusing(&p, &s, &mut scratch), None);
    f.rect(345, 329, 8, 23, Matter::Air);
    let p = SolidPrefix::new(&f);
    assert_eq!(local_detour_reusing(&p, &s, &mut scratch), Some(s.direct()));
}
