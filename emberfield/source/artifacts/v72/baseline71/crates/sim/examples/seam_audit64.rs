//! Paired gen11 base vs gen12 seams; full fields, no screenshot claims.
use emberfield_sim::{
    cave::{Matter, W},
    cave_world::{Province, World, nature, seams},
};
fn fingerprint(f: &emberfield_sim::cave::Field) -> String {
    format!(
        "{:016x}",
        f.cells
            .iter()
            .fold(14695981039346656037_u64, |h, c| (h ^ c.mat as u64)
                .wrapping_mul(1099511628211))
    )
}
fn main() {
    let mut rows = Vec::new();
    let mut total = 0;
    let mut cells = 0;
    let mut timings = Vec::new();
    for seed in (0..64).chain([123456, u32::MAX]) {
        let w = World::plan(seed);
        let mut f = nature::rasterize_base(&w);
        let base = f.cells.clone();
        let base_hash = fingerprint(&f);
        let t = std::time::Instant::now();
        let ss = seams::plan(&w, &f);
        timings.push(t.elapsed().as_secs_f64() * 1000.);
        assert!(ss.len() <= 6);
        for p in Province::ALL {
            assert!(ss.iter().filter(|s| s.province == p).count() <= 1);
        }
        for (i, s) in ss.iter().enumerate() {
            assert!(s.detour >= s.direct() + 24);
            for t in &ss[..i] {
                assert!((s.center() - t.center()).length() >= 64.);
            }
        }
        let changed = seams::apply(&mut f, &ss);
        assert!(changed <= 6 * 32 * 23);
        let mut actual = 0;
        for (i, (a, b)) in base.iter().zip(&f.cells).enumerate() {
            assert_eq!(a.mat.solid(), b.mat.solid(), "collision seed{seed}");
            if a != b {
                actual += 1;
                assert_eq!((a.mat, b.mat), (Matter::Rock, Matter::Soil));
                assert!(
                    ss.iter()
                        .any(|s| s.contains((i % W) as i32, (i / W) as i32))
                );
                assert_eq!(a.heat, b.heat);
                assert_eq!(a.life, b.life);
            }
        }
        assert_eq!(actual, changed);
        for s in &ss {
            let body = |x: i32| {
                (-8..=8).all(|dy| {
                    (-3..=3).all(|dx| {
                        let (xx, yy) = (x + dx, s.y + dy);
                        let m = f.get(xx, yy);
                        !m.solid() || m == Matter::Soil && s.contains(xx, yy)
                    })
                })
            };
            assert!((s.x - 4..=s.x + s.width + 4).all(body));
            assert!(!f.line_clear(s.left(), s.right()));
        }
        total += ss.len();
        cells += changed;
        rows.push(serde_json::json!({"seed":seed,"base_material_fnv64":base_hash,"final_material_fnv64":fingerprint(&f),"seams":ss.iter().map(|s|serde_json::json!({"x":s.x,"y":s.y,"width":s.width,"province":format!("{:?}",s.province),"old_local_body_path":s.detour,"excavated_straight_body_path":s.direct(),"saved_local_cells":s.detour-s.direct()})).collect::<Vec<_>>(),"changed_rock_to_soil_cells":changed,"initial_collision_exact":true,"unmodified_cell_state_exact":true,"after_excavation_swept_body_clear":true,"rooms":w.rooms.len(),"caches":w.caches.len(),"enemies":w.enemy_spawns.len(),"spawn":[w.spawn.x,w.spawn.y],"exit":[w.exit.x,w.exit.y]}));
    }
    assert!(total > 100);
    timings.sort_by(f64::total_cmp);
    let pct = |q: f64| timings[((timings.len() - 1) as f64 * q).round() as usize];
    let output = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","generator_version":12,"base_generator_version":11,"full_worlds":rows.len(),"total_seams":total,"changed_rock_cells":cells,"maximum_per_world":6,"maximum_searches_per_world":144,"prefix_transient_bytes":seams::PREFIX_SCRATCH_BYTES,"no_persistent_runtime_seam_registry":true,"only_rock_to_soil_no_initial_air_or_collision_changes":true,"no_rewards_enemies_or_goals_added":true,"seam_pass_cpu_ms":{"samples":timings.len(),"p50":pct(0.5),"p95":pct(0.95),"p99":pct(0.99)},"worlds":rows,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Local exact7x17integerbody path within fixed box; not global shortest path,jetfuel/AI proof or all2^32 seeds. Timings are generationCPU pass,not phone/frameFPS. Only selected controller routes separately proven."});
    if let Some(p) = std::env::args().nth(1) {
        std::fs::write(p, serde_json::to_string_pretty(&output).unwrap() + "\n").unwrap();
    }
    println!(
        "PASS seam64 worlds66 seams{total} changedcells{cells} transient{}B CPUms p50{:.3} p95{:.3} p99{:.3}",
        seams::PREFIX_SCRATCH_BYTES,
        pct(0.5),
        pct(0.95),
        pct(0.99)
    );
}
