//! Generated habitat distributions and controls-only rough-floor stress fixtures.
use emberfield_sim::{
    V2,
    cave::{
        Cave, Controls, Field, Matter,
        flora::Flora,
        habitat::{self, Form},
    },
};
fn main() {
    let mut worlds = vec![];
    for seed in [0, 1, 2, 41, 42, 778] {
        let c = Cave::new(seed);
        let mut forms = [0_usize; 4];
        for p in &c.flora.plants {
            forms[p.form as usize] += 1;
            assert_eq!(c.field.get(p.root.x as i32, p.root.y as i32), Matter::Soil);
            if p.root.y > 180. {
                assert_ne!(p.form, Form::Fissure);
            }
            if !p.ancient {
                assert!(habitat::viable(
                    &c.field,
                    seed,
                    p.root.x as i32,
                    p.root.y as i32
                ));
            }
        }
        let empty = c
            .world
            .rooms
            .iter()
            .filter(|r| {
                c.flora
                    .plants
                    .iter()
                    .all(|p| (p.root - r.center).length() > 65.)
            })
            .count();
        assert!(empty >= 8, "seed{seed} empty{empty}");
        let mut kinds = [0_usize; 6];
        for co in &c.flora.colonies {
            assert!(co.supported(&c.field));
            kinds[co.kind as usize] += 1;
        }
        assert!(kinds.iter().filter(|v| **v > 0).count() >= 4);
        assert!(c.flora.colonies.len() <= 900);
        let a = c
            .flora
            .plants
            .iter()
            .find(|p| p.ancient)
            .expect("supported giant");
        assert!(a.length() > 200.);
        worlds.push(serde_json::json!({"seed":seed,"plants":c.flora.plants.len(),"forms_fissure_pale_blue_amber":forms,"bare_rooms":empty,"wall_objects_shelf_threads_calcite_salt_sulfur_roots":kinds,"giant_root":[a.root.x,a.root.y],"giant_top":[a.point(1.).x,a.point(1.).y],"giant_current_height":a.length(),"giant_growth":a.growth}));
    }
    let mut runs = 0;
    for seed in 0..16_u32 {
        for dir in [-1., 1.] {
            let mut c = Cave::new(41);
            c.field = Field::empty();
            c.field.rect(5, 160, 850, 8, Matter::Bedrock);
            c.flora = Flora::default();
            c.foes.clear();
            c.world.caches.clear();
            c.pos = V2::new(if dir > 0. { 50. } else { 405. }, 151.99);
            c.grounded = true;
            for j in 0..24 {
                let v = emberfield_sim::cave::hash(seed ^ (j * 7919));
                let h = 1 + (v % 4) as i32;
                let x = 80 + j as i32 * 12;
                c.field.rect(
                    x,
                    160 - h,
                    1 + ((v >> 5) % 5) as i32,
                    h,
                    if v & 1 == 0 {
                        Matter::Wood
                    } else {
                        Matter::Rock
                    },
                );
            }
            for _ in 0..170 {
                c.step(Controls {
                    axis: dir,
                    ..Controls::default()
                });
                assert!(!c.blocked(c.pos), "{seed} {dir}");
            }
            assert!(
                if dir > 0. {
                    c.pos.x > 420.
                } else {
                    c.pos.x < 35.
                },
                "seed{seed} dir{dir}: {:?}",
                c.pos
            );
            assert_eq!(c.fuel, 100.);
            runs += 1;
        }
    }
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","worlds":worlds,"controls_only_junk_floor_runs":runs,"max_walkable_curb_cells":4,"limits":"6generated worlds/32prepared controls-only rough floors; not all possible geometry or physical Android. Clay is a Soil deposit/tint, not a separate particle material. Giant spans chambers of one map, not generated floors; no full physiological model."});
    std::fs::write(
        std::env::args().nth(1).unwrap(),
        serde_json::to_string_pretty(&out).unwrap(),
    )
    .unwrap();
    println!("PASS6worlds/sparseHabitat/finiteWallObjects/6giants/32junkWalks");
}
