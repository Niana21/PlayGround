use super::*;
use blast::*;
fn empty() -> Cave {
    let mut c = Cave::fixture(41);
    c.field = Field::empty();
    c.pos = V2::new(200., 100.);
    c.foes.clear();
    c
}
fn foe(c: &mut Cave, p: V2) {
    let template = Cave::fixture(41).foes[0];
    c.foes.push(Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: p,
        hp: 100.,
        ..template
    });
}
fn energy(f: &Field) -> u64 {
    f.cells.iter().map(|c| c.enthalpy() as u64).sum()
}
#[test]
fn centre_has_full_power_and_edges_fall_off() {
    let f = Field::empty();
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    assert_eq!(m.at_offset(0, 0), 224);
    for x in 1..19 {
        assert!(m.at_offset(x, 0) < m.at_offset(x - 1, 0));
    }
    assert_eq!(m.at_offset(19, 0), 0);
}
#[test]
fn empty_wave_has_reflection_symmetry() {
    let f = Field::empty();
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    for x in -18..19 {
        for y in -18..19 {
            assert_eq!(m.at_offset(x, y), m.at_offset(-x, y));
            assert_eq!(m.at_offset(x, y), m.at_offset(y, x));
        }
    }
}
#[test]
fn one_bedrock_cell_fully_shields_ray() {
    let mut f = Field::empty();
    f.put(102, 50, Matter::Bedrock);
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    assert!(m.at_offset(2, 0) > 0);
    assert_eq!(m.at_offset(3, 0), 0);
    assert_eq!(m.at_offset(8, 0), 0);
    assert!(m.at_offset(-8, 0) > 0);
}
#[test]
fn diagonal_corner_does_not_leak() {
    let mut f = Field::empty();
    f.put(101, 50, Matter::Bedrock);
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    assert_eq!(m.at_offset(1, 1), 0);
    assert_eq!(m.at_offset(2, 2), 0);
}
#[test]
fn two_touching_corners_block_a_diagonal_gap() {
    let mut f = Field::empty();
    f.put(101, 50, Matter::Rock);
    f.put(100, 51, Matter::Rock);
    let m = BlastMap::build(&f, V2::new(100., 50.), 3).unwrap();
    assert_eq!(m.at_offset(1, 1), 0);
}
#[test]
fn rock_thickness_consumes_additional_energy() {
    let mut f = Field::empty();
    f.put(102, 50, Matter::Rock);
    let one = BlastMap::build(&f, V2::new(100., 50.), 14)
        .unwrap()
        .at_offset(7, 0);
    f.put(103, 50, Matter::Rock);
    let two = BlastMap::build(&f, V2::new(100., 50.), 14)
        .unwrap()
        .at_offset(7, 0);
    assert_eq!(one - two, 48);
}
#[test]
fn durability_and_hardness_are_distinct() {
    let mut f = Field::empty();
    f.put(101, 50, Matter::Rock);
    let weak = BlastMap::build(&f, V2::new(100., 50.), 7).unwrap();
    let strong = BlastMap::build(&f, V2::new(100., 50.), 8).unwrap();
    assert_eq!(weak.at_offset(2, 0), 0);
    assert!(strong.at_offset(2, 0) > 0);
    assert!(Matter::Rock.blast_hardness() > Matter::Soil.blast_hardness());
}
#[test]
fn water_attenuates_but_does_not_act_like_bedrock() {
    let mut f = Field::empty();
    f.put(102, 50, Matter::Water);
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    let bare = BlastMap::build(&Field::empty(), V2::new(100., 50.), 14).unwrap();
    assert_eq!(bare.at_offset(7, 0) - m.at_offset(7, 0), 4);
    assert!(m.at_offset(7, 0) > 0);
}
#[test]
fn weak_crystal_impacts_do_not_mint_gold() {
    let mut c = empty();
    c.field.put(100, 50, Matter::Crystal);
    let before = c.gold;
    for _ in 0..100 {
        c.blast(V2::new(100., 50.), 3, false);
    }
    assert_eq!(c.gold, before);
    assert_eq!(c.field.get(100, 50), Matter::Crystal);
}
#[test]
fn gold_requires_actual_one_time_destruction() {
    let mut c = empty();
    c.field.put(100, 50, Matter::Crystal);
    let before = c.gold;
    c.blast(V2::new(100., 50.), 14, false);
    assert_eq!(c.gold, before + 1);
    c.blast(V2::new(100., 50.), 14, false);
    assert_eq!(c.gold, before + 1);
}
#[test]
fn near_foes_take_more_damage_than_far_foes() {
    let mut c = empty();
    foe(&mut c, V2::new(101., 50.));
    foe(&mut c, V2::new(110., 50.));
    c.blast(V2::new(100., 50.), 14, false);
    assert!(c.foes[0].hp < c.foes[1].hp && c.foes[1].hp < 100.);
}
#[test]
fn full_wall_shields_foe_damage() {
    let mut c = empty();
    foe(&mut c, V2::new(108., 50.));
    c.field.rect(104, 30, 1, 40, Matter::Bedrock);
    c.blast(V2::new(100., 50.), 14, true);
    assert_eq!(c.foes[0].hp, 100.);
}
#[test]
fn full_wall_shields_player_damage_and_impulse() {
    let mut c = empty();
    c.pos = V2::new(108., 50.);
    c.field.rect(104, 30, 1, 40, Matter::Bedrock);
    c.blast(V2::new(100., 50.), 14, true);
    assert_eq!(c.hp, 100.);
    assert_eq!(c.vel, V2::ZERO);
}
#[test]
fn cold_mechanical_blast_is_not_harmless_to_player() {
    let mut c = empty();
    c.pos = V2::new(103., 50.);
    c.blast(V2::new(100., 50.), 14, false);
    assert!(c.hp < 100.);
    assert_eq!(c.last_damage, "ВЗРЫВ");
    assert!(c.vel.x > 0.);
}
#[test]
fn non_explosive_spark_does_not_double_damage_actors() {
    let mut c = empty();
    c.pos = V2::new(100., 50.);
    foe(&mut c, V2::new(100., 50.));
    c.blast(V2::new(100., 50.), 3, false);
    assert_eq!(c.hp, 100.);
    assert_eq!(c.foes[0].hp, 100.);
    assert_eq!(c.vel, V2::ZERO);
}
#[test]
fn invulnerability_still_gates_damage_but_impulse_is_bounded() {
    let mut c = empty();
    c.pos = V2::new(101., 50.);
    c.invuln = 0.5;
    for _ in 0..100 {
        c.blast(V2::new(100., 50.), 14, true);
    }
    assert_eq!(c.hp, 100.);
    assert!(c.vel.x <= 90. && c.vel.y >= -100. && c.vel.y <= 95.);
}
#[test]
fn centre_impulse_has_deterministic_upward_fallback() {
    let mut c = empty();
    c.pos = V2::new(100., 50.);
    c.blast(c.pos, 14, false);
    assert_eq!(c.vel, V2::new(0., -70.));
}
#[test]
fn terrain_map_uses_original_geometry_not_sweep_mutation() {
    let mut c = empty();
    c.field.rect(103, 30, 6, 40, Matter::Rock);
    let p = V2::new(100., 50.);
    let m = BlastMap::build(&c.field, p, 14).unwrap();
    let mut expected = c.field.cells.clone();
    for dy in -14..=14 {
        for dx in -14..=14 {
            if dx * dx + dy * dy > 196 {
                continue;
            }
            let i = (50 + dy) as usize * W + (100 + dx) as usize;
            let mat = expected[i].mat;
            if mat.solid()
                && 14 >= mat.blast_resistance()
                && m.at_offset(dx, dy) >= mat.blast_hardness()
            {
                expected[i] = Cell::default();
            }
        }
    }
    c.blast(p, 14, false);
    assert_eq!(c.field.cells, expected);
    assert_eq!(c.field.get(108, 50), Matter::Rock);
}
#[test]
fn mirrored_craters_are_identical() {
    let mut a = empty();
    let mut b = empty();
    a.field.rect(102, 40, 6, 21, Matter::Rock);
    b.field.rect(93, 40, 6, 21, Matter::Rock);
    a.blast(V2::new(100., 50.), 14, true);
    b.blast(V2::new(100., 50.), 14, true);
    for dy in -14..=14 {
        for dx in -14..=14 {
            assert_eq!(
                a.field.cells[(50 + dy) as usize * W + (100 + dx) as usize],
                b.field.cells[(50 + dy) as usize * W + (100 - dx) as usize]
            );
        }
    }
}
#[test]
fn shadowed_fuel_neither_heats_nor_ignites() {
    let mut c = empty();
    c.field.rect(102, 30, 1, 40, Matter::Bedrock);
    c.field.put(103, 50, Matter::Oil);
    c.blast(V2::new(100., 50.), 14, true);
    assert_eq!(c.field.heat_at(103, 50), 0);
    assert!(!c.field.hot(103, 50));
}
#[test]
fn hot_blast_heats_water_and_pays_latent_heat() {
    let mut c = empty();
    c.field.put(100, 50, Matter::Water);
    let map = BlastMap::build(&c.field, V2::new(100., 50.), 4).unwrap();
    c.blast(V2::new(100., 50.), 4, true);
    let water = c.field.cells[50 * W + 100];
    assert_eq!(water.mat, Matter::Steam);
    assert_eq!(water.enthalpy(), map.power as u32 * 5);
}
#[test]
fn cold_blast_keeps_water_equivalent_and_heat() {
    let mut c = empty();
    c.field.rect(95, 45, 10, 10, Matter::Water);
    c.field.add_heat(100, 50, 80);
    let before = c.field.cells.clone();
    c.blast(V2::new(100., 50.), 14, false);
    assert_eq!(c.field.cells, before);
}
#[test]
fn blast_heat_never_exceeds_admitted_external_budget() {
    let mut c = empty();
    c.field.rect(95, 45, 10, 10, Matter::Water);
    let p = V2::new(100., 50.);
    let m = BlastMap::build(&c.field, p, 14).unwrap();
    let mut budget = 0u64;
    for y in -14..=14 {
        for x in -14..=14 {
            if x * x + y * y <= 196 {
                budget += m.at_offset(x, y) as u64 * 5;
            }
        }
    }
    let before = energy(&c.field);
    c.blast(p, 14, true);
    assert!(energy(&c.field) <= before + budget);
    assert_eq!(
        c.field
            .cells
            .iter()
            .filter(|c| matches!(c.mat, Matter::Water | Matter::Steam))
            .count(),
        100
    );
    assert!(!c.field.cells.iter().any(|c| c.mat == Matter::Fire));
}
#[test]
fn heat_caps_remain_valid_under_repeated_impacts() {
    let mut c = empty();
    for _ in 0..100 {
        c.blast(V2::new(100., 50.), 24, true);
    }
    assert!(c.field.cells.iter().all(|c| c.heat <= thermal::MAX_HEAT));
}
#[test]
fn invalid_radii_and_positions_are_noops() {
    let mut c = empty();
    let before = c.field.cells.clone();
    for (p, r) in [
        (V2::new(f32::NAN, 0.), 14),
        (V2::new(f32::INFINITY, 0.), 14),
        (V2::new(-1., 10.), 14),
        (V2::new(W as f32, 0.), 14),
        (V2::new(100., 50.), 0),
        (V2::new(100., 50.), i32::MIN),
    ] {
        c.blast(p, r, true);
    }
    assert_eq!(c.field.cells, before);
    assert!(c.feedback.cues.is_empty());
}
#[test]
fn huge_radius_clamps_without_integer_overflow() {
    let f = Field::empty();
    let a = BlastMap::build(&f, V2::new(100., 50.), i32::MAX).unwrap();
    let b = BlastMap::build(&f, V2::new(100., 50.), MAX_RADIUS).unwrap();
    for x in -REACH..=REACH {
        for y in -REACH..=REACH {
            assert_eq!(a.at_offset(x, y), b.at_offset(x, y));
        }
    }
    assert_eq!(a.at_offset(i32::MIN, i32::MAX), 0);
}
#[test]
fn edges_of_world_are_safe_and_immutable() {
    let mut c = empty();
    c.field.rect(0, 0, 8, 8, Matter::Bedrock);
    let before = c.field.get(3, 3);
    c.blast(V2::ZERO, 24, true);
    assert_eq!(c.field.get(3, 3), before);
    assert_eq!(c.field.get(-1, 0), Matter::Bedrock);
}
#[test]
fn dead_and_escaped_worlds_ignore_new_blasts() {
    let mut c = empty();
    for state in [Outcome::Dead, Outcome::Escaped] {
        c.outcome = state;
        c.blast(V2::new(100., 50.), 14, true);
    }
    assert!(c.feedback.cues.is_empty());
    assert_eq!(energy(&c.field), 0);
}
#[test]
fn visual_spokes_stop_in_bedrock_shadow() {
    let mut f = Field::empty();
    f.rect(104, 30, 1, 40, Matter::Bedrock);
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    let s = m.spokes();
    assert!(s[0] <= 4);
    assert!(s[8] > s[0]);
    assert!(s.iter().all(|&x| x <= 19));
}
#[test]
fn cue_copies_radius_and_snapshot_spokes() {
    let mut c = empty();
    c.field.rect(104, 30, 1, 40, Matter::Bedrock);
    let map = BlastMap::build(&c.field, V2::new(100., 50.), 14).unwrap();
    c.blast(V2::new(100., 50.), 14, true);
    let cue = c
        .feedback
        .cues
        .iter()
        .find(|c| c.kind == CueKind::Blast)
        .unwrap();
    assert_eq!(cue.blast_radius, 14);
    assert_eq!(cue.blast_spokes, map.spokes());
}
#[test]
fn solid_origin_consumes_energy_before_neighbors() {
    let mut f = Field::empty();
    f.put(100, 50, Matter::Bedrock);
    let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
    assert_eq!(m.at_offset(1, 0), 0);
    assert_eq!(m.at_offset(-1, -1), 0);
}
// Independent f64 segment/AABB oracle for hard opaque cells, inclusive corner hits.
fn crosses(a: (f64, f64), b: (f64, f64), x: i32, y: i32) -> bool {
    let mut lo = 0f64;
    let mut hi = 1f64;
    for (s, e, v) in [(a.0, b.0, x), (a.1, b.1, y)] {
        let d = e - s;
        if d == 0. {
            if s < v as f64 || s > v as f64 + 1. {
                return false;
            }
        } else {
            let p = (v as f64 - s) / d;
            let q = (v as f64 + 1. - s) / d;
            lo = lo.max(p.min(q));
            hi = hi.min(p.max(q));
        }
    }
    lo <= hi + 1e-12
}
#[test]
fn opaque_occlusion_matches_independent_segment_box_oracle() {
    let mut f = Field::empty();
    for seed in 0..12 {
        f.rect(94, 44, 13, 13, Matter::Air);
        for y in 44..57 {
            for x in 94..107 {
                if hash((y * W as i32 + x) as u32 ^ seed).is_multiple_of(11) {
                    f.put(x, y, Matter::Bedrock);
                }
            }
        }
        f.put(100, 50, Matter::Air);
        let m = BlastMap::build(&f, V2::new(100., 50.), 14).unwrap();
        for ty in 44..57 {
            for tx in 94..107 {
                if f.get(tx, ty) == Matter::Bedrock {
                    continue;
                }
                let hidden = (44..57).any(|y| {
                    (94..107).any(|x| {
                        f.get(x, y) == Matter::Bedrock
                            && crosses((100.5, 50.5), (tx as f64 + 0.5, ty as f64 + 0.5), x, y)
                    })
                });
                assert_eq!(
                    m.at_offset(tx - 100, ty - 50) == 0,
                    hidden,
                    "seed{seed}, ({tx},{ty})"
                );
            }
        }
    }
}
#[test]
fn opening_a_wall_helps_next_blast_not_the_current_one() {
    let mut c = empty();
    c.field.rect(102, 40, 4, 21, Matter::Rock);
    foe(&mut c, V2::new(107., 50.));
    c.blast(V2::new(100., 50.), 14, false);
    assert_eq!(c.foes[0].hp, 100.);
    assert_eq!(c.field.get(104, 50), Matter::Air);
    assert_eq!(c.field.get(105, 50), Matter::Rock);
    c.blast(V2::new(100., 50.), 14, false);
    assert!(c.foes[0].hp < 100.);
}
#[test]
fn map_memory_and_local_scope_are_bounded() {
    assert!(std::mem::size_of::<BlastMap>() <= 7100);
    let f = Field::empty();
    let m = BlastMap::build(&f, V2::new(100., 50.), 24).unwrap();
    assert_eq!(m.at(V2::new(130., 50.)), 0);
    assert_eq!(m.at(V2::new(f32::NAN, 50.)), 0);
    assert_eq!(m.at_offset(30, 0), 0);
}

#[test]
fn blast_does_not_leave_invisible_hot_air() {
    let mut c = empty();
    c.blast(V2::new(100., 50.), 14, true);
    assert_eq!(energy(&c.field), 0);
    assert!(c.field.cells.iter().all(|c| c.mat == Matter::Air));
}
#[test]
fn fresh_crater_does_not_gain_persistent_air_heat() {
    let mut c = empty();
    c.field.rect(99, 49, 3, 3, Matter::Soil);
    c.blast(V2::new(100., 50.), 14, true);
    assert_eq!(c.field.get(100, 50), Matter::Air);
    assert_eq!(c.field.heat_at(100, 50), 0);
}
#[test]
fn surviving_surface_receives_readable_contact_heat() {
    let mut c = empty();
    c.field.put(100, 50, Matter::Rock);
    c.blast(V2::new(100., 50.), 4, true);
    assert_eq!(c.field.get(100, 50), Matter::Rock);
    assert_eq!(c.field.heat_at(100, 50), 320);
}
#[test]
fn power_scales_actor_and_self_damage_not_heat_terrain_or_shielding() {
    let mut a = empty();
    a.pos = V2::new(100., 100.);
    foe(&mut a, V2::new(103., 100.));
    a.field.rect(107, 90, 2, 22, Matter::Bedrock);
    foe(&mut a, V2::new(110., 100.));
    a.field.rect(94, 95, 2, 3, Matter::Soil);
    let mut b = empty();
    b.pos = a.pos;
    b.foes = a.foes.clone();
    b.field = a.field.clone();
    a.blast_with_damage(V2::new(100., 100.), 14, true, 1.);
    b.blast_with_damage(V2::new(100., 100.), 14, true, 38. / 32.);
    assert!(b.hp < a.hp);
    assert!(b.foes[0].hp < a.foes[0].hp);
    assert_eq!(b.foes[1].hp, 100.);
    assert_eq!(a.field.cells, b.field.cells);
    assert_eq!(a.gold, b.gold);
}
