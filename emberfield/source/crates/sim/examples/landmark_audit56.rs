//! Natural material set-pieces + isolated finite cascade/hopper mechanisms.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Field, Matter},
    cave_world::{
        GENERATOR_VERSION, Province, World,
        landmarks::{Landmark, build_site},
    },
};
fn main() {
    let mut worlds = Vec::new();
    for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
        let w = World::plan(seed);
        let f = w.rasterize();
        let mut sites = Vec::new();
        for s in &w.landmarks {
            let mut counts = [0_usize; 12];
            let (x, y) = (s.center.x as i32, s.center.y as i32);
            for yy in y - 85..=y + 55 {
                for xx in x - 65..=x + 65 {
                    counts[f.get(xx, yy) as usize] += 1;
                }
            }
            assert!(counts[Matter::Air as usize] > 1500);
            let signature_ok = match s.province {
                Province::Timber => counts[Matter::Wood as usize] > 300,
                Province::Shale => {
                    counts[Matter::Sand as usize] > 100 && counts[Matter::Wood as usize] > 10
                }
                Province::Karst => counts[Matter::Water as usize] > 300,
                Province::Mycelium => {
                    counts[Matter::Wood as usize] > 200 && counts[Matter::Soil as usize] > 100
                }
                Province::Basalt => counts[Matter::Crystal as usize] > 10,
                Province::Oil => {
                    counts[Matter::Oil as usize] > 100 && counts[Matter::Wood as usize] > 10
                }
            };
            assert!(
                signature_ok,
                "seed{seed} {:?} lost functional material",
                s.province
            );
            assert!(w.caches.iter().any(|c| c.room == s.room));
            sites.push(serde_json::json!({"room":s.room,"name":s.name(),"province":format!("{:?}",s.province),"position":[x,y],"materials_after_full_generation":counts,"functional_material_signature_survives":signature_ok,"existing_cache_in_room":true}));
        }
        worlds.push(serde_json::json!({"seed":seed,"sites":sites,"ecotones":w.ecotones.iter().map(|e|serde_json::json!({"rooms":[e.a,e.b],"position":[e.center.x,e.center.y],"from":format!("{:?}",e.from),"to":format!("{:?}",e.to)})).collect::<Vec<_>>()}));
    }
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
    let initial = count(&f);
    let upper = |f: &Field| {
        (348..368)
            .flat_map(|y| (343..375).map(move |x| (x, y)))
            .filter(|&(x, y)| f.get(x, y) == Matter::Water)
            .count()
    };
    let before_upper = upper(&f);
    for _ in 0..180 {
        f.tick(V2::new(400., 400.));
    }
    let after = count(&f);
    let after_upper = upper(&f);
    assert_eq!(initial, after);
    assert!(after_upper < before_upper);
    let mut c = Cave::new(41);
    c.field = Field::empty();
    c.foes.clear();
    c.flora = Default::default();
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
    let sand_before = c
        .field
        .cells
        .iter()
        .filter(|v| v.mat == Matter::Sand)
        .count();
    let wood_before = c
        .field
        .cells
        .iter()
        .filter(|v| v.mat == Matter::Wood)
        .count();
    let mut burning = 0;
    for _ in 0..600 {
        c.step(Controls {
            fire: true,
            wand: 1,
            aim: V2::new(0., -1.),
            ..Controls::default()
        });
        burning = burning.max(
            c.field
                .cells
                .iter()
                .filter(|v| v.mat == Matter::Wood && v.life > 0)
                .count(),
        );
    }
    let fallen = (375..460)
        .flat_map(|y| (415..455).map(move |x| (x, y)))
        .filter(|&(x, y)| c.field.get(x, y) == Matter::Sand)
        .count();
    let wood_after = c
        .field
        .cells
        .iter()
        .filter(|v| v.mat == Matter::Wood)
        .count();
    assert!(burning > 0 && fallen > 100 && wood_after < wood_before);
    let j = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"generator_version":GENERATOR_VERSION,"material_order":["Air","Rock","Soil","Sand","Water","Oil","Wood","Fire","Steam","Smoke","Crystal","Bedrock"],"status":"PASS","worlds":worlds,"cascade":{"initial_real_water":initial,"after180ticks":after,"upper_before":before_upper,"upper_after":after_upper,"finite_no_refill":true,"isolated_fixture":true},"hopper":{"initial_sand":sand_before,"initial_wood":wood_before,"remaining_wood":wood_after,"max_burning_wood":burning,"sand_below_opened_bottom":fallen,"ticks":600,"isolated_fixture":true,"after_preparation_controls_only":true,"ordinary_wand":1,"no_teleport_or_runtime_field_edits":true},"limits":["Six set-pieces per world, not six new complete biomes","Natural route cuts can intersect vessels/structural parts; isolated fixtures prove mechanism not every natural scene is sealed","Existing caches/rewards/enemy counts unchanged","Transitions follow bent graph address crossings; no full erosion or climate model","Physical Android not tested"]});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&j).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS7worldsx6landmarks/realgraphcontacts/finitecascade/ordinaryEmberhopper");
}
