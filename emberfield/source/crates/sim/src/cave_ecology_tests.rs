use super::*;
use ecology::*;
fn foe() -> Foe {
    Foe {
        stagger: 0.,
        poise_wait: 0.,
        recovery: 0.,
        coating: Default::default(),
        pos: V2::new(100., 100.),
        origin: V2::new(100., 100.),
        hp: 18.,
        cooldown: 1.,
        phase: 0.,
        kind: 0,
        warning: 0.,
        locked_aim: V2::new(1., 0.),
        flash: 0.,
        memory: 0.,
        last_seen: V2::new(100., 100.),
        waypoint: V2::new(100., 100.),
        rethink: 0.,
    }
}
fn scene() -> Cave {
    let mut c = Cave::fixture(41);
    c.field = Field::empty();
    c.pos = V2::new(120., 100.);
    c.foes = vec![foe()];
    c
}
#[test]
fn empty_space_plan_is_direct_and_cheap() {
    let f = Field::empty();
    let p = plan(&f, V2::new(100., 100.), V2::new(150., 100.));
    assert_eq!(p.waypoint, V2::new(102., 100.));
    assert_eq!(p.expanded, 0);
}
#[test]
fn npc_body_cannot_fit_point_sized_hole() {
    let mut f = Field::empty();
    f.rect(105, 90, 1, 20, Matter::Rock);
    f.put(105, 100, Matter::Air);
    assert!(blocked(&f, V2::new(105., 100.)));
    assert!(!f.get(105, 100).solid());
}
#[test]
fn wall_stops_cached_waypoint_without_waiting_for_rethink() {
    let mut f = Field::empty();
    let mut a = foe();
    a.waypoint = V2::new(110., 100.);
    a.rethink = 1.;
    f.rect(103, 95, 1, 11, Matter::Rock);
    let before = a.pos;
    steer(&f, &mut a, V2::new(130., 100.));
    assert_eq!(a.pos, before);
}
#[test]
fn local_planner_finds_short_wall_detour() {
    let mut f = Field::empty();
    f.rect(108, 94, 2, 13, Matter::Rock);
    let mut a = foe();
    let mut max_y = 0f32;
    for _ in 0..600 {
        steer(&f, &mut a, V2::new(120., 100.));
        assert!(!blocked(&f, a.pos));
        max_y = max_y.max((a.pos.y - 100.).abs());
    }
    assert!(a.pos.x > 114., "{:?}", a.pos);
    assert!(max_y > 8.);
}
#[test]
fn diagonal_body_corner_does_not_tunnel() {
    let mut f = Field::empty();
    f.rect(104, 90, 1, 11, Matter::Rock);
    f.rect(90, 105, 14, 1, Matter::Rock);
    let mut a = foe();
    for _ in 0..100 {
        steer(&f, &mut a, V2::new(110., 110.));
        assert!(!blocked(&f, a.pos));
    }
}
#[test]
fn heat_is_a_route_hazard_even_without_fire() {
    let mut f = Field::empty();
    f.add_heat(103, 100, 500);
    let p = plan(&f, V2::new(99., 100.), V2::new(120., 100.));
    assert_ne!(p.waypoint, V2::new(101., 100.));
    assert_eq!(risk(&f, p.waypoint), 0);
}
#[test]
fn steam_threshold_affects_navigation() {
    let mut f = Field::empty();
    f.put(100, 100, Matter::Steam);
    assert_eq!(risk(&f, V2::new(100., 100.)), 4);
    f.cells[100 * W + 100].heat = 90;
    assert_eq!(risk(&f, V2::new(100., 100.)), 1);
}
#[test]
fn oil_and_water_are_not_identical_risks() {
    let mut f = Field::empty();
    f.put(100, 100, Matter::Water);
    assert_eq!(risk(&f, V2::new(100., 100.)), 1);
    f.put(100, 100, Matter::Oil);
    assert_eq!(risk(&f, V2::new(100., 100.)), 2);
}
#[test]
fn clear_enemy_does_not_walk_into_new_hot_waypoint() {
    let mut f = Field::empty();
    let mut a = foe();
    a.pos = V2::new(100.8, 100.);
    a.waypoint = V2::new(110., 100.);
    a.rethink = 1.;
    f.add_heat(104, 100, 500);
    steer(&f, &mut a, V2::new(130., 100.));
    assert_eq!(a.pos, V2::new(100.8, 100.));
}
#[test]
fn trapped_hot_actor_prefers_a_cooler_reachable_cell() {
    let mut f = Field::empty();
    f.put(100, 100, Matter::Fire);
    let p = plan(&f, V2::new(100., 100.), V2::new(100., 100.));
    assert_ne!(p.waypoint, V2::new(100., 100.));
    assert!(risk(&f, p.waypoint) <= risk(&f, V2::new(100., 100.)));
}
#[test]
fn memory_records_only_visible_target() {
    let mut f = foe();
    perceive(&mut f, V2::new(130., 100.), true);
    assert_eq!(f.last_seen, V2::new(130., 100.));
    assert_eq!(f.memory, MEMORY);
    perceive(&mut f, V2::new(300., 200.), false);
    assert_eq!(f.last_seen, V2::new(130., 100.));
    assert!(f.memory < MEMORY);
}
#[test]
fn memory_expires_in_bounded_active_time() {
    let mut f = foe();
    perceive(&mut f, V2::new(130., 100.), true);
    for _ in 0..45 {
        perceive(&mut f, V2::new(300., 200.), false);
    }
    assert_eq!(f.memory, 0.);
}
#[test]
fn no_omniscient_memory_through_wall() {
    let mut c = scene();
    c.field.rect(110, 50, 2, 100, Matter::Bedrock);
    c.step(Controls::default());
    assert_eq!(c.foes[0].memory, 0.);
    assert_eq!(c.foes[0].last_seen, V2::new(100., 100.));
}
#[test]
fn distant_enemies_sleep_without_global_heat_damage() {
    let mut c = scene();
    let p = V2::new(700., 900.);
    c.foes[0].pos = p;
    c.field.put(700, 900, Matter::Fire);
    let before = c.foes[0];
    for _ in 0..10 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes[0].pos, p);
    assert_eq!(c.foes[0].hp, before.hp);
    assert_eq!(c.foes[0].phase, before.phase);
}
#[test]
fn heat_can_damage_enemy_without_chemical_fire() {
    let mut c = scene();
    c.field.add_heat(100, 100, 500);
    c.step(Controls::default());
    assert!(c.foes[0].hp < 18.);
}
#[test]
fn hazard_cancels_shooter_windup() {
    let mut c = scene();
    c.foes[0].kind = 1;
    c.foes[0].warning = 0.5;
    c.field.add_heat(100, 100, 500);
    c.step(Controls::default());
    assert_eq!(c.foes[0].warning, 0.);
    assert!(c.shots.is_empty());
}
#[test]
fn stationary_shooter_keeps_locked_preparation() {
    let mut c = scene();
    c.foes[0].kind = 1;
    c.foes[0].warning = 0.5;
    c.foes[0].locked_aim = V2::new(1., 0.);
    let before = c.foes[0].pos;
    c.step(Controls::default());
    assert_eq!(c.foes[0].pos, before);
    assert_eq!(c.foes[0].locked_aim, V2::new(1., 0.));
}
#[test]
fn sealed_actor_does_not_teleport_to_goal() {
    let mut f = Field::empty();
    f.rect(96, 94, 9, 13, Matter::Bedrock);
    f.rect(97, 95, 7, 11, Matter::Air);
    let mut a = foe();
    for _ in 0..60 {
        steer(&f, &mut a, V2::new(130., 100.));
    }
    assert!(a.pos.x < 102.);
    assert!(!blocked(&f, a.pos));
}
#[test]
fn local_search_expansion_budget_is_enforced() {
    let mut f = Field::empty();
    f.rect(104, 70, 3, 60, Matter::Rock);
    let p = plan(&f, V2::new(100., 100.), V2::new(140., 100.));
    assert!(p.expanded as usize <= EXPANSIONS);
}
#[test]
fn risk_and_body_checks_do_not_mutate_materials() {
    let mut f = Field::empty();
    f.rect(104, 95, 3, 10, Matter::Wood);
    f.ignite(104, 100);
    let before = f.cells.clone();
    for _ in 0..20 {
        plan(&f, V2::new(100., 100.), V2::new(140., 100.));
    }
    assert_eq!(f.cells, before);
}
#[test]
fn ecology_is_deterministic_and_counter_wrap_safe() {
    let mut a = scene();
    a.tick = u32::MAX - 1;
    let mut b = scene();
    b.tick = a.tick;
    for _ in 0..12 {
        a.step(Controls::default());
        b.step(Controls::default());
        assert_eq!(a.foes[0].pos, b.foes[0].pos);
        assert_eq!(a.foes[0].memory, b.foes[0].memory);
    }
}
#[test]
fn substrate_is_coherent_and_biomes_differ_physically() {
    use crate::cave_world::geology;
    let mut counts = [0; 3];
    let mut changes = 0;
    for (b, cy) in (0..3)
        .map(|b| (crate::cave_world::GRID_TOP + b * crate::cave_world::LAYER_HEIGHT) as i32)
        .enumerate()
    {
        //75 compare the entire depth band, not a short window that can miss a
        // coherent sheet entirely; composition still differs physically.
        for y in cy..cy + crate::cave_world::LAYER_HEIGHT as i32 {
            for x in 100..400 {
                let m = geology::substrate(41, x, y);
                if m == Matter::Soil {
                    counts[b] += 1;
                }
                assert!(matches!(m, Matter::Soil | Matter::Rock | Matter::Sand));
                if m != geology::substrate(41, x + 1, y) {
                    changes += 1;
                }
            }
        }
    }
    // 0.55 adds a humus-rich middle subregion; soil is no longer globally
    // monotone with depth. Both upper and humid middle remain unlike basalt.
    assert!(counts[0] > counts[2] && counts[1] > counts[2], "{counts:?}");
    assert!(changes < 5000);
}
#[test]
fn substrate_seed_changes_bands_without_changing_graph() {
    use crate::cave_world::{World, geology};
    let w = World::plan(41);
    let before = w.traversal();
    assert!((40..140).any(|y| geology::substrate(41, 100, y) != geology::substrate(42, 100, y)));
    assert_eq!(before, w.traversal());
}
#[test]
fn geology_relief_is_bounded() {
    use crate::cave_world::{Biome, geology};
    for b in [Biome::Mine, Biome::Cistern, Biome::Cinders] {
        for x in -70..71 {
            let (a, c) = geology::relief(b, x, u32::MAX);
            assert!((-10..=6).contains(&a) && (-2..=7).contains(&c));
        }
    }
}
#[test]
fn generation_has_clear_full_npc_boxes() {
    use crate::cave_world::World;
    for seed in [0, 1, 41, 778, u32::MAX] {
        let w = World::plan(seed);
        let f = w.rasterize();
        for (p, _) in w.enemy_spawns {
            assert!(!blocked(&f, p), "{seed}:{p:?}");
        }
    }
}

#[test]
fn buried_enemy_cannot_attack_or_teleport_and_takes_crush_damage() {
    let mut c = scene();
    c.foes[0].kind = 1;
    c.foes[0].warning = 0.001;
    c.field.rect(97, 96, 7, 9, Matter::Bedrock);
    let before = c.foes[0].pos;
    c.step(Controls::default());
    assert_eq!(c.foes[0].pos, before);
    assert!(c.foes[0].hp < 18.);
    assert_eq!(c.foes[0].warning, 0.);
    assert!(c.shots.is_empty());
}
#[test]
fn persistent_burial_is_lethal_without_mining_or_freeing_terrain() {
    let mut c = scene();
    c.field.rect(97, 96, 7, 9, Matter::Bedrock);
    for _ in 0..50 {
        c.step(Controls::default());
    }
    assert!(c.foes.is_empty());
    assert_eq!(c.field.get(100, 100), Matter::Bedrock);
}
#[test]
fn removing_obstruction_restores_npc_movement() {
    let mut c = scene();
    c.field.rect(97, 96, 7, 9, Matter::Bedrock);
    c.step(Controls::default());
    let hp = c.foes[0].hp;
    c.field.rect(97, 96, 7, 9, Matter::Air);
    for _ in 0..12 {
        c.step(Controls::default());
    }
    assert_eq!(c.foes[0].hp, hp);
    assert!(c.foes[0].pos.x > 100.);
}

#[test]
fn successful_short_detours_do_not_wait_out_the_failed_plan_backoff() {
    let mut f = Field::empty();
    f.rect(108, 94, 2, 13, Matter::Rock);
    let mut a = foe();
    let mut steps = 0;
    for _ in 0..30 {
        let before = a.pos;
        let work = steer(&f, &mut a, V2::new(130., 100.));
        assert!(work as usize <= EXPANSIONS);
        steps += usize::from(a.pos != before);
        assert!(!blocked(&f, a.pos));
    }
    assert!(steps >= 27, "moving ticks={steps}");
}
#[test]
fn changed_wall_blocks_motion_now_and_replans_within_think_interval() {
    let mut f = Field::empty();
    let mut a = foe();
    steer(&f, &mut a, V2::new(130., 100.));
    let before = a.pos;
    f.rect(104, 95, 1, 11, Matter::Rock);
    assert_eq!(steer(&f, &mut a, V2::new(130., 100.)), 0);
    assert_eq!(a.pos, before);
    let mut work = 0;
    for _ in 0..6 {
        work += steer(&f, &mut a, V2::new(130., 100.));
        assert!(!blocked(&f, a.pos));
    }
    assert!(work > 0);
}
#[test]
fn steering_rejects_nonfinite_goals_without_mutation() {
    let f = Field::empty();
    let mut a = foe();
    let before = a.pos;
    assert_eq!(steer(&f, &mut a, V2::new(f32::NAN, 100.)), 0);
    assert_eq!(a.pos, before);
    assert_eq!(a.rethink, 0.);
}
#[test]
fn mobile_specialists_investigate_only_last_seen_then_return_home() {
    let f = Field::empty();
    for kind in [3, 4] {
        let mut a = foe();
        a.kind = kind;
        a.origin = V2::new(80., 100.);
        a.cooldown = 100.;
        perceive(&mut a, V2::new(130., 100.), true);
        for _ in 0..12 {
            perceive(&mut a, V2::new(-800., -800.), false);
            creatures::step(&f, &mut a, V2::new(-800., -800.), false, &mut vec![]);
        }
        assert!(a.pos.x > 103., "kind{kind} at {:?}", a.pos);
        assert_eq!(a.last_seen, V2::new(130., 100.));
        let farthest = a.pos.x;
        for _ in 0..120 {
            perceive(&mut a, V2::new(800., 800.), false);
            creatures::step(&f, &mut a, V2::new(800., 800.), false, &mut vec![]);
        }
        assert_eq!(a.memory, 0.);
        assert!(a.pos.x < farthest, "kind{kind} never returned: {:?}", a.pos);
        assert_eq!(a.warning, 0.);
    }
}
#[test]
fn opening_sightline_starts_full_telegraph_never_an_instant_shot() {
    for kind in [1, 2, 3, 4] {
        let mut c = scene();
        c.pos = V2::new(140., 100.);
        c.foes[0].kind = kind;
        c.foes[0].cooldown = 0.;
        c.field.rect(120, 65, 2, 70, Matter::Bedrock);
        c.step(Controls::default());
        assert_eq!(c.foes[0].memory, 0.);
        assert_eq!(c.foes[0].warning, 0.);
        c.field.rect(120, 65, 2, 70, Matter::Air);
        c.step(Controls::default());
        assert!(c.foes[0].warning >= 0.59, "kind{kind}");
        assert_eq!(c.foes[0].memory, MEMORY);
        assert!(c.shots.is_empty());
    }
}
#[test]
fn enemy_perception_uses_same_corner_sampling_contract_as_renderer() {
    for kind in [1, 2, 3, 4] {
        let mut c = scene();
        c.pos = V2::new(120.5, 120.5);
        c.vel.y = -STEP * tempo::GRAVITY;
        c.foes[0].pos = V2::new(100.5, 100.5);
        c.foes[0].kind = kind;
        c.foes[0].warning = 0.01;
        c.field.put(110, 109, Matter::Bedrock);
        let sees = sight::clear(&c.field, c.foes[0].pos, c.pos);
        c.step(Controls::default());
        assert_eq!(c.foes[0].memory > 0., sees, "kind{kind}");
        if !sees {
            assert_eq!(c.foes[0].warning, 0.);
            assert!(c.shots.is_empty());
        }
    }
}
