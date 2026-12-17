//! Frozen0.41 vs0.42 whole material ticks; requires audit42, never enabled by app.
use emberfield_sim::{
    V2,
    cave::{Cell, Field, H, Matter, W},
    cave_world::World,
};
use std::{hint::black_box, time::Instant};
fn percentile(v: &mut [f64]) -> serde_json::Value {
    v.sort_by(f64::total_cmp);
    serde_json::json!({"p50_ms":v[v.len()/2],"p95_ms":v[v.len()*95/100],"p99_ms":v[v.len()*99/100],"samples":v.len()})
}
fn main() {
    let mut scenes = vec![];
    for name in [
        "cold-rock",
        "sparse-heat",
        "generated-mine",
        "generated-cistern",
        "burning-fuel",
        "dense-heat",
    ] {
        let center = if name == "generated-cistern" {
            V2::new(448., 500.)
        } else {
            V2::new(224., 128.)
        };
        let mut f = if name.starts_with("generated") {
            World::plan(42).rasterize()
        } else {
            Field::empty()
        };
        let (x0, x1, y0, y1) = Field::active_bounds(center);
        if matches!(name, "cold-rock" | "sparse-heat" | "dense-heat") {
            f.rect(x0, y0, x1 - x0 + 1, y1 - y0 + 1, Matter::Rock);
        }
        if name == "sparse-heat" {
            f.add_heat(220, 128, 4095);
        }
        if name == "burning-fuel" {
            f.rect(190, 120, 24, 16, Matter::Wood);
            f.rect(220, 120, 24, 16, Matter::Oil);
            f.rect(190, 136, 54, 3, Matter::Bedrock);
            f.ignite(200, 120);
            f.ignite(230, 120);
            f.rect(210, 110, 4, 8, Matter::Water);
        }
        if name == "dense-heat" {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    f.cells[y as usize * W + x as usize].heat =
                        (((x * 137 + y * 431) as u32) % 4096) as u16;
                }
            }
        }
        let mut old = f.clone();
        let mut optimized = f;
        let (mut a, mut b) = (vec![], vec![]);
        let start_turn = old.turn;
        for i in 0..216 {
            for path in if i % 2 == 0 { [0, 1] } else { [1, 0] } {
                let t = Instant::now();
                if path == 0 {
                    old.tick_reference42(black_box(center));
                } else {
                    optimized.tick(black_box(center));
                }
                let ms = t.elapsed().as_secs_f64() * 1000.;
                black_box((&old, &optimized));
                if i >= 16 {
                    if path == 0 {
                        a.push(ms);
                    } else {
                        b.push(ms);
                    }
                }
            }
            assert_eq!(old.turn, optimized.turn);
            assert_eq!(old.cells, optimized.cells, "{name} tick{i}");
        }
        scenes.push(serde_json::json!({"scene":name,"ticks":216,"exact_cell_and_turn_equality_every_tick":true,"initial_turn":start_turn,"reference41":percentile(&mut a),"optimized42":percentile(&mut b)}));
    }
    let report = serde_json::json!({"status":"PASS","version":env!("CARGO_PKG_VERSION"),"scope":"Current rules: paired pre-optimization41 algorithm vs sparse42 algorithm for the whole material tick; NOT historical balance, same216-step evolving states, alternating order,16warmups+200samples each; equality comparison outside timing. CPU kernel only, no client/GPU/phoneFPS claim.","active_cells":449*257,"cell_bytes":std::mem::size_of::<Cell>(),"world_cells":W*H,"persistent_heat_cache_bytes":0,"scenes":scenes,"physical_android_tested":false,"minimum_120fps_verified":false});
    let path = std::env::args().nth(1).expect("output json");
    std::fs::write(path, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!("PASS6pairedmaterialscenes/216ticks/every-cell-equality/200samples each;notclientFPS");
}
