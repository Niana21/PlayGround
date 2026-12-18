//! Natural six-province populations + explicitly isolated real-spell vessels.
use emberfield_sim::{
    V2,
    cave::{Cave, Controls, Field, H, Matter, W},
    cave_world::{GENERATOR_VERSION, Province},
};
fn main() {
    let mut worlds = Vec::new();
    for seed in [0, 1, 2, 41, 42, 778] {
        let c = Cave::new(seed);
        const MATTER_KIND_COUNT: usize = Matter::Gunpowder as usize + 1;
        let mut cells = [[0usize; MATTER_KIND_COUNT]; 6];
        for y in 216..H - 5 {
            for x in 5..W - 5 {
                let p = Province::at(seed, x as i32, y as i32) as usize;
                let material = c.field.get(x as i32, y as i32) as usize;
                *cells[p]
                    .get_mut(material)
                    .expect("unexpected Matter discriminant in province audit") += 1;
            }
        }
        let regions:Vec<_>=Province::ALL.into_iter().map(|p| {
   let rooms:Vec<_>=c.world.rooms.iter().enumerate().filter(|(_,r)|r.province==p&&!r.refuge).map(|(i,r)|serde_json::json!({"room":i,"position":[r.center.x,r.center.y],"scene":format!("{:?}",r.scene)})).collect();assert!(rooms.len()>=8);
   let plants=c.flora.plants.iter().filter(|a|Province::at(seed,a.root.x as i32,a.root.y as i32)==p).count();
   serde_json::json!({"province":format!("{p:?}"),"name":p.name(),"rooms":rooms,"materials":cells[p as usize],"plants":plants})
  }).collect();
        worlds.push(serde_json::json!({"seed":seed,"regions":regions}));
    }
    let mut interactions = Vec::new();
    for (fluid, wand) in [(Matter::Water, 0), (Matter::Oil, 1)] {
        let mut c = Cave::new(41);
        c.field = Field::empty();
        c.flora = Default::default();
        c.foes.clear();
        c.world.caches.clear();
        c.pos = V2::new(540., 304.);
        c.vel = V2::ZERO;
        c.field.rect(470, 313, 110, 5, Matter::Bedrock);
        emberfield_sim::cave_world::province::vessel(
            &mut c.field,
            V2::new(500., 300.),
            fluid,
            Matter::Rock,
            1,
        );
        let mut hot = 0;
        let mut outside = 0;
        for _ in 0..240 {
            c.step(Controls {
                fire: true,
                wand,
                aim: V2::new(-1., 0.),
                ..Controls::default()
            });
            hot = hot.max(
                c.field
                    .cells
                    .iter()
                    .filter(|c| {
                        c.mat == Matter::Fire
                            || (matches!(c.mat, Matter::Wood | Matter::Oil) && c.life > 0)
                    })
                    .count(),
            );
            outside = outside.max(
                (312..360)
                    .flat_map(|y| (470..550).map(move |x| (x, y)))
                    .filter(|&(x, y)| c.field.get(x, y) == fluid)
                    .count(),
            );
        }
        let remaining = c.field.cells.iter().filter(|c| c.mat == fluid).count();
        if fluid == Matter::Water {
            assert!(outside > 10);
            assert_eq!(remaining, 209);
        } else {
            assert!(hot > 0);
            assert!(remaining < 209);
        }
        interactions.push(serde_json::json!({"fluid":format!("{fluid:?}"),"wand":wand,"initial_cells":209,"remaining_cells":remaining,"max_liquid_outside_vessel":outside,"max_real_burning_cells":hot,"ticks":240,"prepared_fixture":true,"after_preparation_controls_only":true,"no_refill_or_teleport":true}));
    }
    let j = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","generator_version":GENERATOR_VERSION,"dimensions":[W,H],"province_count":6,"worlds":worlds,"vessel_interactions":interactions,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Six contiguous subregions within three main bands, not six new independent full-depth worlds; prepared vessel tests use ordinary Controls, not natural progression; no new poison/ice/gas-pressure/electricity/alchemy materials"});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&j).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS6worldsx6provinces/finite209cellvessels/actualSparkandEmbers");
}
