//! Isolated wave build + real bounded terrain blast audits; not physical Android.
use emberfield_sim::{
    V2,
    cave::{
        Cave, Field, Matter,
        blast::{BlastMap, CELLS, MAX_RADIUS},
    },
};
use std::time::Instant;
fn scene(kind: usize) -> Field {
    let mut f = Field::empty();
    match kind {
        0 => {}
        1 => f.rect(90, 40, 40, 40, Matter::Rock),
        2 => f.rect(104, 30, 3, 60, Matter::Bedrock),
        3 => f.rect(95, 45, 35, 35, Matter::Water),
        4 => f.rect(104, 30, 3, 60, Matter::Wood),
        _ => f.put(100, 50, Matter::Bedrock),
    }
    f
}
fn main() {
    let mut rows = vec![];
    for kind in 0..6 {
        let f = scene(kind);
        let p = V2::new(100., 50.);
        for radius in [3, 4, 14, 24] {
            let before = f.cells.clone();
            let mut times = vec![];
            let mut digest = 0u64;
            for _ in 0..300 {
                let start = Instant::now();
                let m = std::hint::black_box(
                    BlastMap::build(std::hint::black_box(&f), p, radius).unwrap(),
                );
                times.push(start.elapsed().as_secs_f64() * 1000.);
                digest += m.at_offset(7, 0) as u64;
            }
            assert_eq!(f.cells, before);
            times.sort_by(f64::total_cmp);
            let map = BlastMap::build(&f, p, radius).unwrap();
            rows.push(serde_json::json!({"scene":kind,"radius":radius,"samples":300,"digest":digest,"p50_ms":times[149],"p95_ms":times[284],"p99_ms":times[296],"spokes":map.spokes()}));
        }
    }
    let f = scene(0);
    let start = Instant::now();
    for _ in 0..160 {
        std::hint::black_box(BlastMap::build(&f, V2::new(100., 50.), 14));
    }
    let burst_ms = start.elapsed().as_secs_f64() * 1000.;
    let mut material = vec![];
    for mat in [
        Matter::Soil,
        Matter::Rock,
        Matter::Crystal,
        Matter::Water,
        Matter::Oil,
    ] {
        let mut c = Cave::new(41);
        c.field = Field::empty();
        // Isolated laboratory: do not retain plants from the generated surface.
        c.flora = Default::default();
        c.foes.clear();
        c.pos = V2::new(200., 100.);
        c.field.rect(103, 30, 6, 40, mat);
        let before = c.field.cells.iter().filter(|x| x.mat == mat).count();
        let gold = c.gold;
        let water = c
            .field
            .cells
            .iter()
            .filter(|x| matches!(x.mat, Matter::Water | Matter::Steam))
            .count();
        let start = Instant::now();
        c.blast(V2::new(100., 50.), 14, true);
        let ms = start.elapsed().as_secs_f64() * 1000.;
        let after = c.field.cells.iter().filter(|x| x.mat == mat).count();
        if mat == Matter::Water {
            assert_eq!(
                water,
                c.field
                    .cells
                    .iter()
                    .filter(|x| matches!(x.mat, Matter::Water | Matter::Steam))
                    .count()
            );
        }
        if mat == Matter::Crystal {
            assert_eq!(c.gold - gold, (before - after) as u32);
        }
        assert!(c.field.cells.iter().all(|x| x.heat <= 4095));
        material.push(serde_json::json!({"material":format!("{mat:?}"),"before":before,"after":after,"gold_delta":c.gold-gold,"single_blast_ms":ms,"heat":c.field.cells.iter().map(|x|x.enthalpy()as u64).sum::<u64>()}));
    }
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","wave_scenes":rows,"actual_blast_scenes":material,"worst_open_wave_burst_160_builds_ms":burst_ms,"map_payload_bytes":CELLS*2,"max_radius":MAX_RADIUS,"physical_android_tested":false,"minimum_120fps_verified":false,"scope":"Current40 release profile on virtual Linux;wave build CPU only, burst NOT full frame or measured maximum;no pressure or fluid momentum. Source snapshot before terrain writes."});
    std::fs::write(
        std::env::args().nth(1).expect("output JSON"),
        serde_json::to_string_pretty(&out).unwrap(),
    )
    .unwrap();
    println!(
        "PASS24wavecases x300samples +5realblastfixtures;160openwavebuilds={burst_ms:.3}ms;notAndroid"
    );
}
