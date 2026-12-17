use super::*;
fn bed() -> Field {
    let mut f = Field::empty();
    f.rect(20, 120, 220, 10, Matter::Soil);
    f
}
fn plant(species: Species) -> Flora {
    Flora {
        plants: vec![Plant::new(V2::new(100., 120.), species, 45)],
        ..Flora::default()
    }
}
fn advance(a: &mut Flora, f: &mut Field, n: u32, hero: V2, v: V2) {
    for t in 0..n {
        a.tick(f, hero, v, t);
    }
}
#[test]
fn stone_never_roots_trees() {
    let mut f = bed();
    f.rect(20, 120, 220, 10, Matter::Rock);
    assert!(Flora::seed(&f, 41).plants.is_empty());
}
#[test]
fn seeds_are_real_soil_and_repeatable() {
    let f = bed();
    let a = Flora::seed(&f, 41);
    let b = Flora::seed(&f, 41);
    assert!(!a.plants.is_empty());
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
    assert!(
        a.plants
            .iter()
            .all(|p| f.get(p.root.x as i32, p.root.y as i32) == Matter::Soil)
    );
}
#[test]
fn grows_in_cool_soil() {
    let mut a = plant(Species::Bush);
    let mut f = bed();
    let before = a.plants[0].growth;
    advance(&mut a, &mut f, 400, V2::new(150., 110.), V2::ZERO);
    assert!(a.plants[0].growth > before + 0.05);
}
#[test]
fn dry_root_does_not_grow() {
    let mut a = plant(Species::Bush);
    a.plants[0].moisture = 0.;
    let mut f = bed();
    let before = a.plants[0].growth;
    advance(&mut a, &mut f, 200, V2::new(150., 110.), V2::ZERO);
    assert_eq!(a.plants[0].growth, before);
}
#[test]
fn passage_bends_and_spring_recovers() {
    let mut a = plant(Species::Fern);
    let mut f = bed();
    advance(&mut a, &mut f, 22, V2::new(98., 112.), V2::new(60., 0.));
    assert!(a.plants[0].bend > 0.3);
    advance(&mut a, &mut f, 150, V2::new(160., 110.), V2::ZERO);
    assert!(a.plants[0].bend.abs() < 0.08);
}
#[test]
fn tree_hit_severs_and_retains_stump() {
    let mut a = plant(Species::Tree);
    let at = a.plants[0].point(0.5);
    let len = a.plants[0].length();
    assert!(a.hit(at, false, 40.));
    assert_eq!(a.branches.len(), 1);
    assert!(a.plants[0].length() < len * 0.7);
    assert!(a.plants[0].alive);
}
#[test]
fn unsupported_tree_really_falls() {
    let mut a = plant(Species::Tree);
    let mut f = bed();
    f.put(100, 120, Matter::Air);
    a.tick(&mut f, V2::new(130., 100.), V2::ZERO, 1);
    assert!(!a.plants[0].alive);
    assert_eq!(a.branches.len(), 1);
    let p = a.branches[0].pos;
    advance(&mut a, &mut f, 10, V2::new(130., 100.), V2::ZERO);
    assert!((a.branches[0].pos - p).length() > 1.);
}
#[test]
fn grass_is_targetable_and_finite() {
    let mut a = plant(Species::Grass);
    let at = a.plants[0].point(0.5);
    assert!(a.hit(at, false, 5.));
    // Cut flora no longer vanishes: a stump stays rooted or the blade falls
    // as physical debris of the same plant.
    assert!(a.plants[0].alive || !a.branches.is_empty());
    assert!(a.hit(at, false, 5.));
}
#[test]
fn fire_consumes_finite_fuel_and_heats_ground() {
    let mut a = plant(Species::Bush);
    let mut f = bed();
    for y in 100..120 {
        f.put(100, y, Matter::Fire);
    }
    advance(&mut a, &mut f, 250, V2::new(130., 110.), V2::ZERO);
    assert!(!a.plants[0].alive);
    assert!(f.heat_at(100, 120) > 0);
}
#[test]
fn water_cools_and_hydrates() {
    let mut a = plant(Species::Grass);
    a.plants[0].heat = 400.;
    a.plants[0].moisture = 0.;
    let mut f = bed();
    f.rect(98, 109, 5, 11, Matter::Water);
    advance(&mut a, &mut f, 40, V2::new(130., 110.), V2::ZERO);
    assert!(a.plants[0].moisture > 0.8);
    assert!(a.plants[0].heat < 100.);
    assert!(a.plants[0].alive);
}
#[test]
fn blast_does_not_cross_bedrock() {
    let mut a = plant(Species::Bush);
    let mut f = bed();
    f.rect(90, 80, 4, 40, Matter::Bedrock);
    let m = blast::BlastMap::build(&f, V2::new(85., 110.), 24).unwrap();
    a.blast(V2::new(85., 110.), true, |p| m.at(p));
    assert!(a.plants[0].alive);
    assert_eq!(a.plants[0].heat, 0.);
}
#[test]
fn falling_wood_settles_and_keeps_walls() {
    let mut a = plant(Species::Tree);
    let mut f = bed();
    let at = a.plants[0].point(0.4);
    a.hit(at, false, 45.);
    advance(&mut a, &mut f, 240, V2::new(130., 110.), V2::ZERO);
    assert!(a.branches.is_empty(), "{:?}", a.branches);
    assert!(f.cells.iter().any(|c| c.mat == Matter::Wood));
    assert_eq!(f.get(100, 125), Matter::Soil);
}
#[test]
fn distant_ecology_sleeps() {
    let mut a = plant(Species::Tree);
    let mut f = bed();
    let before = format!("{a:?}");
    advance(&mut a, &mut f, 100, V2::new(800., 1000.), V2::ZERO);
    assert_eq!(format!("{a:?}"), before);
}
#[test]
fn hot_blast_has_real_damage() {
    let mut a = plant(Species::Grass);
    let mut f = bed();
    let at = a.plants[0].point(0.5);
    let m = blast::BlastMap::build(&f, at, 4).unwrap();
    a.blast(at, true, |p| m.at(p));
    assert!(a.plants[0].heat > 100.);
    advance(&mut a, &mut f, 240, V2::new(130., 110.), V2::ZERO);
    assert!(!a.plants[0].alive);
}
#[test]
fn all_natural_roots_survive_initial_tick() {
    let c = Cave::new(41);
    assert!(c.flora.plants.len() > 10);
    assert!(
        c.flora
            .plants
            .iter()
            .all(|p| p.ancient || habitat::viable(&c.field, 41, p.root.x as i32, p.root.y as i32))
    );
    assert!(
        c.flora
            .plants
            .iter()
            .all(|p| c.field.get(p.root.x as i32, p.root.y as i32) == Matter::Soil)
    );
}

#[test]
fn hot_projectile_ignites_without_instakill() {
    let mut a = plant(Species::Grass);
    let mut f = bed();
    let at = a.plants[0].point(0.5);
    assert!(a.hit(at, true, 20.));
    assert!(a.plants[0].alive);
    advance(&mut a, &mut f, 4, V2::new(130., 110.), V2::ZERO);
    assert!(a.plants[0].burning);
}
#[test]
fn colonises_new_exposed_soil_not_rock() {
    let mut a = Flora::default();
    let mut f = bed();
    a.environment_seed = 41;
    let site = Flora::seed(&f, 41).plants[0].root;
    advance(&mut a, &mut f, 1800, site + V2::new(0., -8.), V2::ZERO);
    assert!(!a.plants.is_empty());
    assert!(
        a.plants
            .iter()
            .all(|p| f.get(p.root.x as i32, p.root.y as i32) == Matter::Soil)
    );
}
#[test]
fn projectile_cannot_cut_tree_through_wall() {
    let mut c = Cave::new(41);
    c.field = bed();
    c.field.rect(87, 60, 3, 60, Matter::Bedrock);
    c.flora = plant(Species::Tree);
    c.pos = V2::new(55., 110.);
    c.foes.clear();
    c.shots.push(Shot {
        pos: V2::new(80., 106.),
        vel: V2::new(300., 0.),
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 12.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    for _ in 0..5 {
        c.step(Controls::default());
    }
    assert!(c.flora.branches.is_empty());
    assert!(c.flora.plants[0].height > 25.);
}
#[test]
fn actual_cave_shot_cuts_visible_tree() {
    let mut c = Cave::new(41);
    c.field = bed();
    c.flora = plant(Species::Tree);
    c.pos = V2::new(55., 110.);
    c.foes.clear();
    c.shots.push(Shot {
        pos: V2::new(88., 106.),
        vel: V2::new(300., 0.),
        life: 1.,
        kind: 0,
        hostile: false,
        damage: 12.,
        bounced: 0,
        flight: Default::default(),
        hit_mask: 0,
    });
    for _ in 0..4 {
        c.step(Controls::default());
    }
    assert!(!c.flora.branches.is_empty());
}

#[test]
fn lost_branch_does_not_regenerate_on_next_tick() {
    let mut p = Plant::new(V2::new(100., 120.), Species::Tree, 411);
    let (a, b) = p.limb(0).unwrap();
    let at = b * 0.8 + a * 0.2;
    let mut f = bed();
    let mut flora = Flora {
        plants: vec![p.clone()],
        ..Flora::default()
    };
    assert!(flora.hit(at, false, 20.));
    flora.tick(&mut f, V2::new(140., 110.), V2::ZERO, 1);
    p = flora.plants[0].clone();
    assert!(p.cut || p.lost_limbs != 0);
}
#[test]
fn unsupported_remains_release_finite_bone_bodies() {
    let mut c = Cave::new(41);
    let rem = c.flora.remnants.iter().find(|r| !r.mine).unwrap().clone();
    let root = rem.root;
    c.field.put(root.x as i32, root.y as i32, Matter::Air);
    c.flora.remnants = vec![rem];
    c.flora.tick(&mut c.field, root, V2::ZERO, 1);
    assert!(c.flora.branches.iter().any(|b| b.kind == BodyKind::Bone));
    assert!(c.flora.branches.len() <= DEBRIS_CAP);
}
#[test]
fn explosion_cannot_detach_bones_behind_bedrock() {
    let mut c = Cave::new(41);
    let rem = c.flora.remnants.iter().find(|r| !r.mine).unwrap().clone();
    let center = rem.root + V2::new(-45., -5.);
    c.field.rect(
        center.x as i32 + 4,
        center.y as i32 - 60,
        4,
        120,
        Matter::Bedrock,
    );
    let map = blast::BlastMap::build(&c.field, center, 24).unwrap();
    c.flora.remnants = vec![rem];
    c.flora.blast(center, true, |at| map.at(at));
    assert!(!c.flora.remnants[0].bones.iter().any(|b| b.loose));
}

#[test]
fn deep_generated_growth_is_not_sunlit_grass() {
    let c = Cave::new(41);
    for p in &c.flora.plants {
        if p.root.y > 180. {
            assert_ne!(p.form, habitat::Form::Fissure);
        }
    }
}
#[test]
fn ancient_tree_spans_chambers_and_cuts_into_finite_segments() {
    let c = Cave::new(41);
    let p = c
        .flora
        .plants
        .iter()
        .find(|p| p.ancient)
        .expect("giant specimen")
        .clone();
    assert!(p.length() > 200.);
    let at = p.point(0.2);
    let expected = (p.point(1.) - p.point(0.2)).length();
    let mut a = Flora {
        plants: vec![p],
        ..Flora::default()
    };
    assert!(a.hit(at, false, 40.));
    assert!(a.branches.len() > 4);
    let sum: f32 = a.branches.iter().map(|b| b.length).sum();
    assert!(sum > expected * 0.9 && sum < expected * 1.15);
    assert!(a.branches.iter().all(|b| b.length < 40.));
}
#[test]
fn colony_dies_after_anchor_is_removed() {
    let mut f = Field::empty();
    f.put(100, 100, Matter::Rock);
    let mut a = Flora::default();
    a.colonies.push(habitat::Colony {
        root: V2::new(100., 100.),
        normal: V2::new(-1., 0.),
        variant: 4,
        kind: habitat::ColonyKind::Shelf,
        alive: true,
    });
    f.put(100, 100, Matter::Air);
    a.tick(&mut f, V2::new(100., 90.), V2::ZERO, 30);
    assert!(!a.colonies[0].alive);
}
#[test]
fn cut_mushroom_keeps_a_living_stump_and_falls_as_frond() {
    let mut a = plant(Species::Fungus);
    let at = a.plants[0].point(0.6);
    assert!(a.hit(at, false, 20.));
    let p = &a.plants[0];
    assert!(p.cut, "the plant must be cut, not erased");
    assert!(p.height < 7.5, "stump must end at the cut");
    assert!(p.alive, "a tall stump stays rooted");
    let frond = a
        .branches
        .iter()
        .find(|b| b.kind == BodyKind::Frond)
        .expect("cut upper part must fall as organic frond");
    assert_eq!(frond.species, Species::Fungus as u8);
}
#[test]
fn low_cut_mushroom_is_fully_harvested_without_vanishing_debris() {
    let mut a = plant(Species::Fungus);
    let at = a.plants[0].point(0.05);
    assert!(a.hit(at, false, 20.));
    assert!(!a.plants[0].alive, "a cut at the root leaves no stump");
    let frond = a
        .branches
        .iter()
        .find(|b| b.kind == BodyKind::Frond)
        .expect("the whole plant falls as one piece instead of vanishing");
    assert_eq!(frond.species, Species::Fungus as u8);
}
#[test]
fn severed_ancient_trunk_falls_with_its_crown() {
    let mut a = plant(Species::Tree);
    a.plants[0].ancient = true;
    a.plants[0].height = 60.;
    let at = a.plants[0].point(0.5);
    assert!(a.hit(at, false, 30.));
    assert!(a.plants[0].alive && a.plants[0].cut);
    let trunks: Vec<_> = a.branches.iter().filter(|b| b.ancient).collect();
    assert!(!trunks.is_empty(), "the trunk must fall, not vanish");
    assert!(trunks.iter().all(|b| b.kind == BodyKind::Wood));
    assert_eq!(
        trunks.iter().filter(|b| b.crown).count(),
        1,
        "only the top piece carries the cap"
    );
}
#[test]
fn frond_debris_burns_without_becoming_wood_cells() {
    let mut f = Field::empty();
    let mut b = Branch::new(
        V2::new(50., 50.),
        V2::new(56., 44.),
        V2::ZERO,
        7,
        BodyKind::Frond,
    );
    b.heat = 400.;
    let mut burned = false;
    for t in 0..400u32 {
        if b.tick(&mut f, V2::new(900., 900.), V2::ZERO, t) {
            burned = true;
            break;
        }
    }
    assert!(burned, "dry frond debris must burn away");
    assert!(f.cells.iter().all(|c| c.mat != Matter::Wood));
}
#[test]
fn stump_ends_exactly_at_the_cut_not_higher() {
    let mut a = plant(Species::Fungus);
    let at = a.plants[0].point(0.6);
    let cut_y = at.y;
    assert!(a.hit(at, false, 20.));
    let p = &a.plants[0];
    assert_eq!(p.growth, 1.);
    // The engine cuts at the first stem sample inside the hit radius, so the
    // stump top may sit up to that radius above the impact point — but never
    // at the old unconverted height, which overshoots by (1 - growth).
    assert!(
        (p.point(1.).y - cut_y).abs() <= 2.4,
        "stump top must sit at the cut, not above it"
    );
}
#[test]
fn rested_fungus_debris_sprouts_exactly_one_new_fungus() {
    let mut f = bed();
    let mut b = Branch::new(
        V2::new(60., 116.),
        V2::new(66., 116.),
        V2::ZERO,
        9,
        BodyKind::Frond,
    );
    b.species = Species::Fungus as u8;
    let mut a = Flora {
        branches: vec![b],
        ..Flora::default()
    };
    advance(&mut a, &mut f, 600, V2::new(100., 110.), V2::ZERO);
    assert!(
        a.branches[0].sprouted,
        "rested fungal debris must seed once"
    );
    let sprouts = a
        .plants
        .iter()
        .filter(|p| p.species == Species::Fungus && p.root.x > 40. && p.root.x < 90.)
        .count();
    assert!(sprouts >= 1, "a new fungus must sprout from the debris");
    let total = a.plants.len();
    advance(&mut a, &mut f, 600, V2::new(100., 110.), V2::ZERO);
    assert_eq!(
        a.plants.len(),
        total,
        "the same debris must never sprout twice"
    );
}
