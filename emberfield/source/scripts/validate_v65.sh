#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v65
cargo fmt --all -- --check > "$A/fmt.log" 2>&1
cargo clippy --offline --locked --workspace --all-targets -- -D warnings > "$A/clippy.log" 2>&1
cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings > "$A/clippy-audit42.log" 2>&1
cargo test --offline --locked --workspace --all-targets > "$A/tests-all.log" 2>&1
cargo build --offline --locked -p emberfield > "$A/build-desktop.log" 2>&1
python scripts/record_inputs_v65.py
cargo run --offline --locked --release -p emberfield-sim --example wand_audit62 -- "$A/wand-audit.json" > "$A/wand-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example combat_material_audit60 -- "$A/combat-material-audit.json" > "$A/combat-material-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example flask_audit59 -- "$A/flask-audit.json" > "$A/flask-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example world_audit -- /var/tmp/ember-v65-world-audit > "$A/generation-audit.log" 2>&1
cp /var/tmp/ember-v65-world-audit/generation-audit.json "$A/"
cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 0 1 2 41 778 4294967295 > "$A/routes.log" 2>&1
EMBERFIELD_ROUTE_SAFE=1 cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 42 123456 >> "$A/routes.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example reach_route58 -- "$A/reach-routes.json" > "$A/reach-routes.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example depth_route46 -- "$A/depth-routes.json" > "$A/depth-routes.log" 2>&1
for spec in 'thermal_audit40 material' 'blast_audit40 blast'; do
 set -- $spec
 cargo run --offline --locked --release -p emberfield-sim --example "$1" -- "$A/$2-audit.json" > "$A/$2-audit.log" 2>&1
done
cargo run --offline --locked --release -p emberfield-sim --features audit42 --example flow_audit42 -- "$A/flow-audit.json" > "$A/flow-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example reach_audit58 -- "$A/reach-audit.json" > "$A/reach-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example seam_audit65 -- "$A/seam-access-audit.json" > "$A/seam-access-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example seam_route65 -- "$A/seam-roundtrips.json" > "$A/seam-roundtrips.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example seam_explore65 -- "$A/natural-exploration.json" > "$A/natural-exploration.log" 2>&1
bash scripts/build_apk_v65.sh > "$A/build-android.log" 2>&1
printf 'VALIDATION65_PASS source/tests/Linux/66rasters/8routes/6selectedbypasses/4floortransitions/thermal/blast/flow/Androidcompile;NOTphysicalAndroidorFPS\n'
