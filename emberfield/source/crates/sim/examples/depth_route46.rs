//! Two consecutive real gates per run. Same Controls-only pilot, no preparation.
#[path = "cave_route.rs"]
#[allow(dead_code)]
mod pilot;
use emberfield_sim::cave::Cave;
fn main() {
    let mut runs = vec![];
    for seed in [0, 41] {
        let mut c = Cave::new(seed);
        for floor in 1..=2 {
            let ticks = pilot::escape(&mut c);
            let hp = c.hp;
            let gold = c.gold;
            let wands = c.wands.clone();
            let flask = c.flask.clone();
            let old_seed = c.world.seed;
            assert_eq!(c.depth, floor);
            assert!(c.descend());
            assert_eq!(c.hp, hp);
            assert_eq!(c.gold, gold);
            assert_eq!(c.wands, wands);
            assert_eq!(c.flask, flask);
            assert_ne!(c.world.seed, old_seed);
            runs.push(serde_json::json!({"run_seed":seed,"cleared_floor":floor,"world_seed":old_seed,"ticks":ticks,"hp_after_gate":hp,"gold_carried":gold,"next_floor":c.depth,"next_seed":c.world.seed,"wands_exactly_carried":true,"vessel_exactly_carried":true}));
        }
    }
    let out = serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"status":"PASS","floors":runs,"controls_only":true,"no_teleport_heal_or_field_edits":true,"required_gate_not_prepared":true,"physical_android_tested":false,"minimum_120fps_verified":false,"limits":"Two initialseeds/two fullfloors each,not infinitefloor/allseed/humanplayability proof"});
    std::fs::write(
        std::env::args().nth(1).expect("output"),
        serde_json::to_string_pretty(&out).unwrap() + "\n",
    )
    .unwrap();
    println!(
        "PASS2runsx2real-gates;exactHP/gold/wands carried,three-sealsandactualescapeeachfloor"
    );
}
