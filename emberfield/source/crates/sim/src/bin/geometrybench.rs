//! Repeated identical geometry workload. Not an Android frame-time benchmark.
use emberfield_sim::{V2, stage, world::Biome};
use std::{hint::black_box, time::Instant};
fn main() {
    println!("version,repeat,queries,milliseconds,checksum");
    for repeat in 0..7 {
        let start = Instant::now();
        let mut sum = 0.0_f64;
        for i in 0..240000u64 {
            let b = Biome::ALL[(i % 8) as usize];
            let x = ((i * 7919) % 8192) as f32 - 4096.0;
            let y = ((i * 104729) % 8192) as f32 - 4096.0;
            let p = stage::resolve(
                black_box(42),
                black_box(b),
                black_box(V2::new(x, y)),
                black_box([4.0, 10.0, 30.0][i as usize % 3]),
            );
            sum += p.x as f64 * 0.125 + p.y as f64;
        }
        println!(
            "{},{repeat},240000,{:.4},{sum:.5}",
            env!("CARGO_PKG_VERSION"),
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}
