//! Final-generation regional bypass evidence, not retouched concept maps.
use emberfield_sim::{
    V2,
    cave::{Field, Matter},
    cave_world::{GENERATOR_VERSION, Province, World, nature, reaches},
};
fn blocked(f: &Field, p: V2) -> bool {
    (-8..=8).any(|dy| {
        (-3..=3).any(|dx| {
            f.get(p.x.floor() as i32 + dx, p.y.floor() as i32 + dy)
                .solid()
        })
    })
}
fn main() {
    let mut worlds = Vec::new();
    let mut total = 0;
    let mut signatures = 0;
    let mut ribbed = 0;
    for seed in [0, 1, 2, 41, 42, 778, u32::MAX] {
        let w = World::plan(seed);
        let f = w.rasterize();
        let reserve = nature::actor_reserve(&w);
        let mut sites = Vec::new();
        for s in &w.reaches {
            let mut samples = 0;
            for pair in s.path.windows(2) {
                let d = pair[1] - pair[0];
                let n = d.length().ceil().max(1.) as usize;
                for k in 0..=n {
                    let p = pair[0] + d * (k as f32 / n as f32);
                    assert!(!blocked(&f, p), "seed{seed} {:?} {p:?}", s.province);
                    samples += 1;
                }
            }
            let niche = reaches::material_site(&w, s, &reserve).unwrap_or_else(|| {
                panic!(
                    "seed{seed} {:?} {}-{} content niche must fit actual reserve",
                    s.province, s.a, s.b
                )
            });
            let mut counts = [0_usize; 12];
            for dy in 11..=34 {
                for dx in -24..=24 {
                    counts[f.get(niche.x as i32 + dx, niche.y as i32 + dy) as usize] += 1;
                }
            }
            let signature = match s.province {
                Province::Timber => counts[Matter::Wood as usize] > 30,
                Province::Shale => counts[Matter::Sand as usize] > 50,
                Province::Karst => counts[Matter::Water as usize] > 50,
                Province::Mycelium => {
                    counts[Matter::Soil as usize] > 30 && counts[Matter::Wood as usize] > 10
                }
                Province::Basalt => counts[Matter::Crystal as usize] > 4,
                Province::Oil => counts[Matter::Oil as usize] > 20,
            };
            let e = w.edges.iter().find(|e| e.a == s.a && e.b == s.b).unwrap();
            let spine = nature::spine(&w, e);
            let p = s.center();
            let q = *spine
                .iter()
                .min_by(|a, b| (**a - p).length_sq().total_cmp(&(**b - p).length_sq()))
                .unwrap();
            let delta = q - p;
            let steps = delta.length().ceil() as usize;
            let solid = (0..=steps)
                .filter(|&i| {
                    let a = p + delta * (i as f32 / steps.max(1) as f32);
                    f.get(a.x as i32, a.y as i32).solid()
                })
                .count();
            total += 1;
            signatures += usize::from(signature);
            ribbed += usize::from(solid >= 5);
            if let Some(i) = s.cache {
                assert_eq!(w.caches[i].pos, p);
                assert!(!blocked(&f, p));
            }
            sites.push(serde_json::json!({"rooms":[s.a,s.b],"province":format!("{:?}",s.province),"name":s.name(),"center":[p.x,p.y],"path":s.path.iter().map(|p|[p.x,p.y]).collect::<Vec<_>>(),"reused_cache":s.cache,"reused_cache_owner_room":s.cache.map(|i|w.caches[i].room),"actor_clear_samples":samples,"material_niche":[niche.x,niche.y],"materials_inside_mask_safe_niche_after_final_cuts":counts,"material_signature_survives":signature,"solid_cells_on_cross_section_to_main_path":solid,"separation_from_main_centerline":reaches::distance(&spine,p)}));
        }
        println!(
            "seed{seed}:{}bypasses/{}moved_existing_caches",
            sites.len(),
            w.reaches.iter().filter(|s| s.cache.is_some()).count()
        );
        worlds.push(serde_json::json!({"seed":seed,"sites":sites,"total_existing_caches":w.caches.len(),"total_enemy_spawns":w.enemy_spawns.len(),"spawn":[w.spawn.x,w.spawn.y],"seals":w.seals.map(|p|[p.x,p.y]),"exit":[w.exit.x,w.exit.y]}));
    }
    let mut plan_min = usize::MAX;
    let mut plan_max = 0;
    for seed in 0..256 {
        let w = World::plan(seed);
        plan_min = plan_min.min(w.reaches.len());
        plan_max = plan_max.max(w.reaches.len());
    }
    let j = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":if signatures==total{"PASS"}else{"FAIL"},"generator_version":GENERATOR_VERSION,"worlds":worlds,"natural_bypasses":total,"surviving_material_signatures":signatures,"bypasses_with_at_least_five_cell_separating_rib":ribbed,"plan_sweep_seeds":256,"plan_min_bypasses":plan_min,"plan_max_bypasses":plan_max,"new_cache_stock":0,"new_mandatory_goals":0,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Physical alternate paths on existing graph links, not new logical rooms; merging with nearby caves can open separating ribs; stock reused, no extra rewards; 256metadata plans are not256full raster simulations"});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&j).unwrap() + "\n",
    )
    .unwrap();
    assert_eq!(
        total, signatures,
        "some natural bypasses lost material signature"
    );
}
