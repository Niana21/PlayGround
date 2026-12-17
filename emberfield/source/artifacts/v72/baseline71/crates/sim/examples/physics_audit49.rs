//! Quantitative fixtures through real fixed-step Cave/Branch. Not Android proof.
use emberfield_sim::{
    V2,
    cave::{
        Cave, Controls, Field, Matter,
        bodies::{BodyKind, Branch},
        flora::{Flora, Plant, Species},
    },
    cave_world::nature::ruins::skeleton,
};
fn arena() -> Cave {
    let mut c = Cave::new(41);
    c.field = Field::empty();
    c.field.rect(15, 140, 400, 15, Matter::Bedrock);
    c.flora = Flora::default();
    c.foes.clear();
    c.pos = V2::new(75., 131.99);
    c.grounded = true;
    c
}
fn main() {
    let mut walking = vec![];
    for material in [
        Matter::Rock,
        Matter::Soil,
        Matter::Wood,
        Matter::Crystal,
        Matter::Bedrock,
    ] {
        for h in [1, 2, 3, 4, 5] {
            let mut c = arena();
            c.field.rect(100, 140 - h, 25, h, material);
            for _ in 0..60 {
                c.step(Controls {
                    axis: 1.,
                    ..Controls::default()
                });
                assert!(!c.blocked(c.pos));
            }
            let crossed = c.pos.x > 145.;
            assert_eq!(crossed, h <= 4);
            assert_eq!(c.fuel, 100.);
            walking.push(serde_json::json!({"material":format!("{material:?}"),"height":h,"crossed_without_jump":crossed,"fuel":c.fuel,"end":[c.pos.x,c.pos.y]}));
        }
    }
    let mut silhouettes = vec![];
    for species in [
        Species::Grass,
        Species::Fern,
        Species::Bush,
        Species::Reed,
        Species::Fungus,
        Species::Tree,
    ] {
        let mut shapes = std::collections::BTreeSet::new();
        for v in 0..128 {
            let p = Plant::new(V2::ZERO, species, v);
            let limbs: Vec<_> = (0..p.limb_count())
                .filter_map(|k| p.limb(k))
                .map(|(a, b)| [a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits()])
                .collect();
            shapes.insert(limbs);
        }
        assert!(shapes.len() > 80);
        silhouettes.push(serde_json::json!({"species":format!("{species:?}"),"sampled_seeds":128,"unique_branch_geometries":shapes.len()}));
    }
    let mut anatomy = std::collections::BTreeSet::new();
    let mut pieces = vec![];
    for seed in 0..128 {
        let b = skeleton(V2::ZERO, seed);
        pieces.push(b.len());
        anatomy.insert(format!("{b:?}"));
    }
    assert_eq!(anatomy.len(), 128);
    let mut f = Field::empty();
    f.rect(30, 100, 220, 110, Matter::Water);
    f.rect(25, 210, 230, 3, Matter::Bedrock);
    let mut wood = Branch::new(
        V2::new(100., 130.),
        V2::new(119., 130.),
        V2::ZERO,
        41,
        BodyKind::Wood,
    );
    let mut bone = Branch::new(
        V2::new(150., 130.),
        V2::new(160., 130.),
        V2::ZERO,
        42,
        BodyKind::Bone,
    );
    let mut water = vec![];
    for t in 0..90 {
        wood.tick(&mut f, V2::ZERO, V2::ZERO, t);
        bone.tick(&mut f, V2::ZERO, V2::ZERO, t);
        if [0, 15, 30, 60, 89].contains(&t) {
            water.push(serde_json::json!({"tick":t,"wood_y":wood.pos.y,"bone_y":bone.pos.y,"wood_vy":wood.vel.y,"bone_vy":bone.vel.y}));
        }
    }
    assert!(wood.pos.y < 115. && bone.pos.y > 150.);
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","walking":walking,"plant_geometries":silhouettes,"skeletons":{"sampled":128,"unique_anatomies":anatomy.len(),"min_parts":pieces.iter().min(),"max_parts":pieces.iter().max()},"liquid_trace":water,"limits":"Explicit fixtures; not natural progression, biological realism, full hydrodynamics or physical Android/FPS. Segment-body contacts with field only; bodies do not collide with one another."});
    std::fs::write(
        std::env::args().nth(1).expect("output path"),
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS25curbfixtures/6x128plantgeometries/128anatomies/woodfloats-bonesinks");
}
