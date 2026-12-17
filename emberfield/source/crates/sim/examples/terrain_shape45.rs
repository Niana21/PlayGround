//! Same quantitative geometry fixture compiles against pinned0.44 and current0.45.
//! Static materials/shape only, not geological realism, playthrough or FPS.
use emberfield_sim::{
    cave::{H, Matter, W},
    cave_world::World,
};
use serde_json::json;
fn main() {
    let mut rows = vec![];
    for seed in [0, 1, 2, 41, 42, 778] {
        let w = World::plan(seed);
        let f = w.rasterize();
        let mut long64 = 0;
        let mut max_run = 0;
        let mut exposed = 0;
        let mut histogram = [0usize; 12];
        for y in 5..H - 5 {
            let mut run = 0;
            for x in 5..=W - 5 {
                let solid = x < W - 5
                    && f.get(x as i32, y as i32).solid()
                    && f.get(x as i32, y as i32 - 1) == Matter::Air;
                if solid {
                    run += 1;
                    exposed += 1;
                } else {
                    max_run = max_run.max(run);
                    if run >= 64 {
                        long64 += run;
                    }
                    run = 0;
                }
            }
        }
        for cell in &f.cells {
            histogram[cell.mat as usize] += 1;
        }
        let mut sand_rich = 0;
        let mut rock_rich = 0;
        let mut soil_rich = 0;
        let mut max_sand = 0_f64;
        let mut patch_samples = 0;
        for y in (8..H - 40).step_by(32) {
            for x in (8..W - 40).step_by(32) {
                let mut counts = [0usize; 3];
                for yy in y..y + 32 {
                    for xx in x..x + 32 {
                        match f.get(xx as i32, yy as i32) {
                            Matter::Rock => counts[0] += 1,
                            Matter::Soil => counts[1] += 1,
                            Matter::Sand => counts[2] += 1,
                            _ => {}
                        }
                    }
                }
                let total: usize = counts.iter().sum();
                if total < 512 {
                    continue;
                }
                patch_samples += 1;
                let share = counts.map(|n| n as f64 / total as f64);
                max_sand = max_sand.max(share[2]);
                rock_rich += usize::from(share[0] >= 0.9);
                soil_rich += usize::from(share[1] >= 0.9);
                sand_rich += usize::from(share[2] >= 0.9);
            }
        }
        rows.push(json!({"seed":seed,"longest_horizontal_exposed_solid_run":max_run,"exposed_solid_cells_in_runs_at_least64":long64,"all_exposed_solid_cells":exposed,"material_cells":histogram,"patches32x32_with_at_least512_substrate_cells":patch_samples,"sand_rich_patches90percent":sand_rich,"rock_rich_patches90percent":rock_rich,"soil_rich_patches90percent":soil_rich,"maximum_local_sand_fraction":max_sand,"distinct_center_y_per_row":w.rooms.chunks(6).map(|r|r.iter().map(|r|r.center.y as i32).collect::<std::collections::BTreeSet<_>>().len()).collect::<Vec<_>>()}));
    }
    let result = json!({"version":env!("CARGO_PKG_VERSION"),"scope":"Same static raw-material fixture,6seeds; exposed solid includes ledges/teeth,patch shares exclude air/liquids/wood/crystal. Not realism/fullrun/FPS proof.","worlds":rows,"physical_android_tested":false,"minimum_120fps_verified":false});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&result).unwrap() + "\n",
    )
    .unwrap();
    println!("PASS6staticshapeandcompositionfixtures");
}
