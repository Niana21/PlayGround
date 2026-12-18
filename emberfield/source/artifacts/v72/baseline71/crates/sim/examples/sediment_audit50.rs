//! Deterministic finite-material regression evidence, not physical Android proof.
use emberfield_sim::{
    V2,
    cave::{Cave, Cell, Field, H, Matter, W},
    cave_world::World,
};
fn count(f: &Field, m: Matter) -> usize {
    f.cells.iter().filter(|c| c.mat == m).count()
}
fn main() {
    let mut worlds = vec![];
    for seed in [0, 1, 2, 41, 42, 778, 123456, u32::MAX] {
        let w = World::plan(seed);
        let mut f = w.rasterize();
        let sand = count(&f, Matter::Sand);
        assert!(sand > 10000);
        let soil = count(&f, Matter::Soil);
        assert_eq!(
            f.relax_sediment_roofs((5, W as i32 - 6, 5, H as i32 - 6)),
            0
        );
        let exposed = f
            .cells
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                c.mat == Matter::Sand
                    && *i / W < H - 1
                    && f.get((*i % W) as i32, (*i / W) as i32 + 1) == Matter::Air
            })
            .count();
        assert_eq!(
            exposed, 0,
            "no initially unsupported Sand after generation excavation"
        );
        worlds.push(serde_json::json!({"seed":seed,"sand_cells":sand,"soil_cells":soil,"exposed_sand_undersides_not_cemented":exposed,"second_relaxation_changes":0,"material_turn":f.turn}));
    }
    let mut membranes = vec![];
    for width in [5, 15, 35, 60] {
        for depth in [1, 2, 3, 4] {
            let mut f = Field::empty();
            f.rect(100, 70, width, 18, Matter::Sand);
            f.rect(100, 88, width, depth, Matter::Soil);
            f.rect(98, 70, 2, 60, Matter::Rock);
            f.rect(100 + width, 70, 2, 60, Matter::Rock);
            f.rect(90, 140, 90, 6, Matter::Rock);
            let initial = count(&f, Matter::Sand) + count(&f, Matter::Soil);
            let changed = f.relax_sediment_roofs((80, 200, 50, 150));
            assert_eq!(changed > 0, width > 5 && depth <= 3);
            let at_start = count(&f, Matter::Soil);
            for _ in 0..100 {
                f.tick(V2::new(130., 100.));
            }
            assert_eq!(count(&f, Matter::Sand) + count(&f, Matter::Soil), initial);
            membranes.push(serde_json::json!({"width":width,"soil_thickness":depth,"converted_to_loose":changed,"remaining_soil":count(&f,Matter::Soil),"soil_after_first_relaxation":at_start,"grains_and_soil_mass":initial}));
        }
    }
    // A real Cave blast removes support; subsequent REAL material ticks avalanche.
    let mut c = Cave::new(41);
    c.field = Field::empty();
    c.flora = Default::default();
    c.foes.clear();
    c.pos = V2::new(40., 170.);
    c.field.rect(80, 80, 75, 26, Matter::Sand);
    c.field.rect(77, 75, 3, 96, Matter::Rock);
    c.field.rect(155, 75, 3, 96, Matter::Rock);
    c.field.rect(80, 106, 75, 3, Matter::Rock);
    c.field.rect(65, 170, 110, 5, Matter::Rock);
    let before = c.field.cells.clone();
    c.blast(V2::new(115., 110.), 20, false);
    let after_blast = count(&c.field, Matter::Sand);
    let top = |f: &Field| {
        (80..106)
            .flat_map(|y| (80..155).map(move |x| (x, y)))
            .filter(|(x, y)| f.get(*x, *y) == Matter::Sand)
            .count()
    };
    let initial_upper = top(&c.field);
    let mut trace = vec![];
    for t in 0..120 {
        c.field.tick(V2::new(115., 125.));
        assert_eq!(count(&c.field, Matter::Sand), after_blast);
        if [0, 14, 29, 59, 119].contains(&t) {
            trace.push(serde_json::json!({"tick":t+1,"upper_sand":top(&c.field),"sand_after_blast":count(&c.field,Matter::Sand)}));
        }
    }
    assert!(top(&c.field) < initial_upper);
    let destroyed = before
        .iter()
        .zip(&c.field.cells)
        .filter(|(a, b)| a.mat == Matter::Rock && b.mat != Matter::Rock)
        .count();
    assert!(destroyed > 0);
    // Stored scalar Cell payload travels with a sinking grain; phase/cooling off.
    let mut f = Field::empty();
    f.rect(100, 100, 3, 5, Matter::Water);
    f.cells[99 * W + 101] = Cell {
        mat: Matter::Sand,
        life: 77,
        ..Cell::default()
    };
    f.tick(V2::new(101., 100.));
    assert_eq!(f.cells[100 * W + 101].life, 77);
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","worlds":worlds,"loaded_membranes":membranes,"blast_release_trace":trace,"blast_removed_rock_cells":destroyed,"sinking_payload_preserved":true,"limits":"Own cohesion approximation:loaded Soil caps1-3cells, finite span threshold; not Noita source, FEM, hydrology or whole-world physical simulation. Generation pre-settles sand and removes only loose spoil arriving in the already excavated actor reserve; runtime never deletes sand for navigation. Later water/support changes can release grains. Static Rock remains static until destroyed."});
    std::fs::write(
        std::env::args().nth(1).unwrap(),
        serde_json::to_string_pretty(&out).unwrap(),
    )
    .unwrap();
    println!(
        "PASS8worlds/16loaded-roofs/no-cemented-sand/real-blast-release/conserved-postblast-grains/sinking-payload"
    );
}
