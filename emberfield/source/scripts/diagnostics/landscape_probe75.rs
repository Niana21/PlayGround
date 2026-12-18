//! Read-only release diagnostic: classify historical seam geometry under gen14.
use emberfield_sim::{
    cave::{Cave, Matter},
    cave_world::{nature, seams},
};
fn main() {
    let old: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string("artifacts/v74/release-seam-roundtrips.json").unwrap(),
    )
    .unwrap();
    for a in old["attempts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["passed"] == true)
    {
        let seed = a["seed"].as_u64().unwrap() as u32;
        let g = Cave::new(seed);
        let f = nature::rasterize_base(&g.world);
        let v = a["seam"].as_array().unwrap();
        let (x, y, w) = (
            v[0].as_i64().unwrap() as i32,
            v[1].as_i64().unwrap() as i32,
            v[2].as_i64().unwrap() as i32,
        );
        let s = seams::Seam {
            x,
            y,
            width: w,
            province: emberfield_sim::cave_world::Province::at(seed, x, y),
            detour: 0,
        };
        let mut count = [0; 4];
        for yy in y - 14..=y + 12 {
            for xx in x - 2..x + w + 2 {
                count[match f.get(xx, yy) {
                    Matter::Air => 0,
                    Matter::Rock => 1,
                    Matter::Soil => 2,
                    _ => 3,
                }] += 1;
            }
        }
        println!(
            "{seed} {x}/{y}/{w} access{:?} mat{count:?} planned{:?}",
            seams::access::inspect(&f, &s),
            seams::plan(&g.world, &f)
                .iter()
                .map(|s| (s.x, s.y, s.width))
                .collect::<Vec<_>>()
        );
    }
}
