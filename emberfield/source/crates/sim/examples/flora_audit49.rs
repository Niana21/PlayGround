//! Actual generated population + isolated copies of actual flora/field.
//! This is deterministic simulation evidence, not interactive/Android proof.
use emberfield_sim::{
    V2,
    cave::{
        Cave, Matter, STEP,
        flora::{Flora, Plant, Species},
    },
    cave_world::nature::ruins,
};
fn main() {
    let mut rows = Vec::new();
    for seed in [0, 1, 2, 41, 42, 778] {
        let c = Cave::new(seed);
        let mut counts = [0_usize; 6];
        let mut zones = [[0_usize; 6]; 3];
        for p in &c.flora.plants {
            assert_eq!(c.field.get(p.root.x as i32, p.root.y as i32), Matter::Soil);
            counts[p.species as usize] += 1;
            zones[if p.root.y
                < (emberfield_sim::cave_world::GRID_TOP + emberfield_sim::cave_world::LAYER_HEIGHT)
                    as f32
            {
                0
            } else if p.root.y
                < (emberfield_sim::cave_world::GRID_TOP
                    + 2 * emberfield_sim::cave_world::LAYER_HEIGHT) as f32
            {
                1
            } else {
                2
            }][p.species as usize] += 1;
        }
        println!("seed{seed} species_counts{counts:?}");
        assert!(counts.iter().filter(|n| **n > 0).count() >= 4);
        assert!(c.flora.plants.len() <= 1100);
        let sites = ruins::remnants(&c.world, &c.field);
        println!(
            "seed{seed} mines{} skeletons{}",
            sites.iter().filter(|s| s.mine).count(),
            sites.iter().filter(|s| !s.mine).count()
        );
        assert!(!sites.is_empty());
        let rooms:Vec<_>=c.world.rooms.iter().enumerate().filter(|(_,r)|!r.refuge).map(|(i,r)|serde_json::json!({"room":i,"profile":r.variant%7,"scene":format!("{:?}",r.scene),"trees":c.flora.plants.iter().filter(|p|p.species==Species::Tree&&(p.root-r.center).length()<65.).count(),"remnants":sites.iter().filter(|p|(p.root-r.center).length()<65.).map(|p|if p.mine{"mine"}else{"skeleton"}).collect::<Vec<_>>()})).collect();
        let tree = c
            .flora
            .plants
            .iter()
            .find(|p| p.species == Species::Tree && !p.ancient && p.length() < 40.)
            .unwrap()
            .clone();
        let mut field = c.field.clone();
        let mut a = Flora {
            plants: vec![tree.clone()],
            ..Flora::default()
        };
        let at = tree.point(0.5);
        assert!(a.hit(at, false, 45.));
        assert_eq!(a.branches.len(), 1);
        let initial = a.branches[0].pos;
        let mut travelled = 0_f32;
        let mut max_angle = 0_f32;
        for t in 0..300 {
            field.tick(tree.root);
            a.tick(&mut field, tree.root + V2::new(-20., -10.), V2::ZERO, t);
            if let Some(b) = a.branches.first() {
                travelled = travelled.max((b.pos - initial).length());
                max_angle = max_angle.max(b.angle.abs());
            }
        }
        assert!(travelled > 1.);
        rows.push(serde_json::json!({"seed":seed,"population":c.flora.plants.len(),"species":["Grass","Fern","Bush","Reed","Fungus","Tree"],"counts":counts,"zone_counts":zones,"all_roots_real_soil":true,"landmarks":sites.iter().map(|s|serde_json::json!({"root":[s.root.x,s.root.y],"mine":s.mine})).collect::<Vec<_>>(),"rooms":rooms,"natural_tree_cut_test":{"root":[tree.root.x,tree.root.y],"upper_segment_created":true,"max_center_displacement":travelled,"max_angle_radians":max_angle,"remaining_branches":a.branches.len(),"simulated_seconds":300.*STEP}}));
    }
    // Reproducible quantitative spring / growth / heat traces, isolated soil bed.
    let mut f = emberfield_sim::cave::Field::empty();
    f.rect(20, 120, 230, 10, Matter::Soil);
    let mut a = Flora {
        plants: vec![Plant::new(V2::new(100., 120.), Species::Fern, 45)],
        ..Flora::default()
    };
    let start = a.plants[0].growth;
    let mut spring = Vec::new();
    for t in 0..210 {
        let (hero, v) = if t < 24 {
            (V2::new(98., 112.), V2::new(60., 0.))
        } else {
            (V2::new(150., 110.), V2::ZERO)
        };
        a.tick(&mut f, hero, v, t);
        if [0, 12, 23, 45, 90, 149, 209].contains(&t) {
            spring.push(
                serde_json::json!({"tick":t,"bend":a.plants[0].bend,"growth":a.plants[0].growth}),
            );
        }
    }
    assert!(a.plants[0].growth > start);
    assert!(a.plants[0].bend.abs() < 0.08);
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","worlds":rows,"spring_trace":spring,"limits":"Generated snapshots and locally simulated natural tree copies; not natural progression/physical Android/FPS. Bounded local springs and segment bodies, not arbitrary pixel rigid bodies."});
    std::fs::write(
        std::env::args().nth(1).expect("output path"),
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    )
    .unwrap();
    println!(
        "PASS 6 seeded populations / soil-only roots / six species / mines+bones / six natural-tree cuts / spring+growth"
    );
}
