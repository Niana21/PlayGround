//! Static biome/site populations and finite real material stocks. Not gameplay/FPS.
use emberfield_sim::{
    cave::{H, Matter, W},
    cave_world::{Biome, World},
};
fn main() {
    const MATTER_KIND_COUNT: usize = Matter::Gunpowder as usize + 1;
    let mut rows = vec![];
    let mut all_kinds = std::collections::BTreeSet::new();
    let mut all_scenes = std::collections::BTreeSet::new();
    for seed in [0, 1, 2, 41, 42, 778] {
        let w = World::plan(seed);
        let f = w.rasterize();
        let mut mats = [0usize; MATTER_KIND_COUNT];
        let mut water = [0usize; 3];
        let mut wood = [0usize; 3];
        let mut enemies = [0usize; 5];
        for (y, row) in f.cells.chunks(W).enumerate() {
            let bi = match Biome::at(y as f32) {
                Biome::Mine => 0,
                Biome::Cistern => 1,
                Biome::Cinders => 2,
            };
            for c in row {
                *mats
                    .get_mut(c.mat as usize)
                    .expect("Matter discriminant exceeds the audited material table") += 1;
                water[bi] += usize::from(c.mat == Matter::Water);
                wood[bi] += usize::from(c.mat == Matter::Wood);
            }
        }
        let mut sites = vec![];
        for (i, r) in w.rooms.iter().enumerate() {
            if !r.refuge {
                all_scenes.insert(format!("{:?}", r.scene));
                sites.push(serde_json::json!({"room":i,"scene":format!("{:?}",r.scene),"name":r.scene.name(),"biome":format!("{:?}",r.biome),"position":[r.center.x,r.center.y]}));
            }
        }
        for (_, kind) in &w.enemy_spawns {
            assert!(*kind < 5);
            enemies[*kind as usize] += 1;
            all_kinds.insert(*kind);
        }
        assert!(
            mats[Matter::Water as usize] > 1000
                && mats[Matter::Oil as usize] > 100
                && mats[Matter::Wood as usize] > 100
        );
        assert!(water[1] > water[0]);
        rows.push(serde_json::json!({"seed":seed,"real_material_stocks":mats,"water_cells_by_zone":water,"wood_cells_by_zone":wood,"enemies_by_role":enemies,"planned_details":w.details.len(),"sites":sites}));
    }
    assert_eq!(all_kinds.len(), 5);
    assert_eq!(all_scenes.len(), 9);
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","world_dimensions":[W,H],"scenes":all_scenes,"enemy_roles":all_kinds,"worlds":rows,"finite_waterfall_regression":"unit-test:180actualmaterialticks,upperstockdecreases,globalwatercountunchanged","physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Staticmaterial/plannedsites;plannedpropsmayberemovedbyroutecuts;not allsiteshaveunchangedwaterstocksafterplay;activewindow449x257,notwholeregionhydrology"});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS6worlds/9sitecategories/5enemyroles/realfinitewater-oil-woodstocks");
}
