//! Offline generation evidence. PPM files are diagnostic maps, NOT game frames.
use emberfield_sim::{
    V2,
    cave::{H, Matter, W},
    cave_world::{COUNT, GENERATOR_VERSION, World},
};
use std::{collections::BTreeSet, io::Write};
fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/var/tmp/ember-world-audit".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut hashes = BTreeSet::new();
    let mut rows = vec![];
    for seed in (0..64).chain([123456, u32::MAX]) {
        let w = World::plan(seed);
        let f = w.rasterize();
        let fingerprint = f.cells.iter().fold(14695981039346656037_u64, |h, c| {
            (h ^ (c.mat as u64)).wrapping_mul(1099511628211)
        });
        assert!(hashes.insert(fingerprint));
        let mut actor_samples = 0;
        for pair in w.traversal().windows(2) {
            let delta = pair[1] - pair[0];
            let n = delta.length().ceil().max(1.) as usize;
            for j in 0..=n {
                let p = pair[0] + delta * (j as f32 / n as f32);
                for y in (p.y - 8.).floor() as i32..=(p.y + 8.).floor() as i32 {
                    for x in (p.x - 3.).floor() as i32..=(p.x + 3.).floor() as i32 {
                        assert!(!f.get(x, y).solid(), "seed{seed} {p:?}");
                    }
                }
                actor_samples += 1;
            }
        }
        assert!((0..COUNT).all(|i| !w.route(w.start_room, i).is_empty()));
        rows.push(serde_json::json!({"seed":seed,"material_fnv64":format!("{fingerprint:016x}"),"edges":w.edges.len(),"cycles":w.edges.len()+1-COUNT,"caches":w.caches.len(),"enemies":w.enemy_spawns.len(),"actor_samples":actor_samples,"spawn":[w.spawn.x,w.spawn.y],"seals":w.seals.map(|p|[p.x,p.y]),"exit":[w.exit.x,w.exit.y]}));
        if [0, 41, 42].contains(&seed) {
            let path = format!("{out}/seed-{seed}.ppm");
            let mut im = std::fs::File::create(path).unwrap();
            write!(im, "P6\n{W} {H}\n255\n").unwrap();
            let mut rgb = Vec::with_capacity(W * H * 3);
            for y in 0..H {
                for x in 0..W {
                    let c = match f.get(x as i32, y as i32) {
                        Matter::Air => [13, 24, 32],
                        Matter::Rock => [65, 66, 61],
                        Matter::Soil => [86, 66, 44],
                        Matter::Sand => [157, 131, 77],
                        Matter::Water => [44, 104, 132],
                        Matter::Oil => [77, 41, 62],
                        Matter::Wood => [113, 83, 48],
                        Matter::Crystal => [84, 151, 140],
                        Matter::Bedrock => [40, 44, 49],
                        Matter::Fire => [228, 139, 49],
                        _ => [100, 119, 120],
                    };
                    rgb.extend_from_slice(&c);
                }
            }
            for (p, c) in std::iter::once((w.spawn, [140, 218, 178]))
                .chain(w.seals.map(|p| (p, [240, 201, 101])))
                .chain([(w.exit, [199, 160, 228])])
            {
                for dy in -5..=5 {
                    for dx in -5..=5 {
                        let q = p + V2::new(dx as f32, dy as f32);
                        if q.x >= 0. && q.x < W as f32 && q.y >= 0. && q.y < H as f32 {
                            let i = (q.y as usize * W + q.x as usize) * 3;
                            rgb[i..i + 3].copy_from_slice(&c);
                        }
                    }
                }
            }
            im.write_all(&rgb).unwrap();
        }
    }
    let result = serde_json::json!({"generator_version":GENERATOR_VERSION,"dimensions":[W,H],"unique_material_maps":hashes.len(),"all_actor_samples_clear":true,"maps":rows,"limits":"Static raster/known graph verification, not full gameplay or all 2^32 seeds. PPMs are diagnostic maps, not actual game screenshots."});
    std::fs::write(
        format!("{out}/generation-audit.json"),
        serde_json::to_string_pretty(&result).unwrap() + "\n",
    )
    .unwrap();
    println!(
        "PASS {} distinct raster maps with full actor-route clearance; output{out}",
        hashes.len()
    );
}
