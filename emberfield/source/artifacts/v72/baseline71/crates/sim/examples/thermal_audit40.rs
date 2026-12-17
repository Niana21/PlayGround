//! Quantitative isolated material scenes. No fixtures in production game.
use emberfield_sim::{
    V2,
    cave::{Field, H, Matter, W},
};
use std::time::Instant;
fn counts(f: &Field) -> [usize; 12] {
    let mut n = [0; 12];
    for c in &f.cells {
        n[c.mat as usize] += 1;
    }
    n
}
fn main() {
    let mut rows = vec![];
    for scene in 0..5 {
        let mut f = Field::empty();
        f.rect(80, 50, 140, 150, Matter::Bedrock);
        f.rect(82, 52, 136, 146, Matter::Air);
        match scene {
            0 => {
                f.rect(90, 100, 110, 25, Matter::Water);
                f.rect(90, 125, 110, 25, Matter::Oil);
                f.rect(100, 70, 50, 12, Matter::Sand);
            }
            1 => {
                f.rect(90, 130, 110, 30, Matter::Water);
                f.rect(90, 129, 110, 1, Matter::Fire);
            }
            2 => {
                f.rect(90, 100, 110, 2, Matter::Wood);
                for x in (90..200).step_by(7) {
                    f.ignite(x, 100);
                }
            }
            3 => {
                f.rect(90, 100, 110, 25, Matter::Steam);
            }
            _ => {
                f.rect(90, 130, 110, 25, Matter::Oil);
                for x in (90..200).step_by(7) {
                    f.ignite(x, 130);
                }
            }
        }
        let before = counts(&f);
        let mut times = vec![];
        let mut snapshots = vec![];
        for tick in 1..=360 {
            let start = Instant::now();
            f.tick(V2::new(150., 120.));
            times.push(start.elapsed().as_secs_f64() * 1000.);
            if [1, 30, 120, 240, 360].contains(&tick) {
                snapshots.push(serde_json::json!({"tick":tick,"counts":counts(&f)}));
            }
            let now = counts(&f);
            if scene == 0 {
                for m in [Matter::Water, Matter::Oil, Matter::Sand] {
                    assert_eq!(now[m as usize], before[m as usize]);
                }
            }
            if scene == 1 || scene == 3 {
                assert_eq!(
                    now[Matter::Water as usize] + now[Matter::Steam as usize],
                    before[Matter::Water as usize] + before[Matter::Steam as usize]
                );
            }
        }
        let after = counts(&f);
        assert!(f.cells.iter().all(|c| c.heat <= 4095));
        let sensible: u64 = f.cells.iter().map(|c| c.heat as u64).sum();
        let latent: u64 = f.cells.iter().filter(|c| c.mat == Matter::Steam).count() as u64 * 64;
        let remaining_fuel: u64 = f.cells.iter().map(|c| c.fuel as u64).sum();
        if scene == 2 {
            assert!(after[Matter::Wood as usize] < before[Matter::Wood as usize]);
        }
        if scene == 3 {
            assert_eq!(after[Matter::Steam as usize], 0);
            assert_eq!(
                after[Matter::Water as usize],
                before[Matter::Steam as usize]
            );
        }
        times.sort_by(f64::total_cmp);
        rows.push(serde_json::json!({"scene":(["sealed_density_and_sand","quench_water_equivalent","solid_fuel_burnout","steam_condensation","mobile_burning_oil"][scene]),"ticks":360,"before":before,"after":after,"snapshots":snapshots,"remaining_fuel":remaining_fuel,"sensible_heat":sensible,"latent_heat":latent,"kernel_p50_ms":times[179],"kernel_p95_ms":times[341],"kernel_p99_ms":times[355]}));
    }
    let result = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","scenes":rows,"world_dimensions":[W,H],"simulation_hz":30,"scratch_bytes":258048,"cell_bytes":std::mem::size_of::<emberfield_sim::cave::Cell>(),"scope":"Isolated deterministic CPU simulation scenes; NOT Android/fullframe FPS; not39vs40benchmark","limits":["No pressure/rigid bodies, equal cell heat capacities", "Bounded game heat/latent units, not physical degrees; ambient cooling explicit", "Only449x257nearplayerwindow"]});
    let path = std::env::args().nth(1).expect("output JSON path");
    std::fs::write(path, serde_json::to_string_pretty(&result).unwrap()).unwrap();
    println!(
        "PASS5materialscenes x360ticks; conservation/burnout/condensation; timing CPUkernelonly"
    );
}
