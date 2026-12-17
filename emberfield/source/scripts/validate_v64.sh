#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v64
cargo fmt --all -- --check > "$A/fmt.log" 2>&1
cargo clippy --offline --locked --workspace --all-targets -- -D warnings > "$A/clippy.log" 2>&1
cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings > "$A/clippy-audit42.log" 2>&1
cargo test --offline --locked --workspace --all-targets > "$A/tests-all.log" 2>&1
cargo build --offline --locked -p emberfield > "$A/build-desktop.log" 2>&1
python scripts/record_inputs_v64.py
cargo run --offline --locked --release -p emberfield-sim --example wand_audit62 -- "$A/wand-audit.json" > "$A/wand-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example combat_material_audit60 -- "$A/combat-material-audit.json" > "$A/combat-material-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example flask_audit59 -- "$A/flask-audit.json" > "$A/flask-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example world_audit -- /var/tmp/ember-v64-world-audit > "$A/generation-audit.log" 2>&1
cp /var/tmp/ember-v64-world-audit/generation-audit.json "$A/"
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
cargo run --offline --locked --release -p emberfield-sim --example seam_audit64 -- "$A/seam-audit.json" > "$A/seam-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example seam_route64 -- "$A/seam-routes.json" > "$A/seam-routes.log" 2>&1
bash scripts/build_apk_v64.sh > "$A/build-android.log" 2>&1
printf 'VALIDATION64_PASS source/tests/Linux/66rasters/8routes/6selectedbypasses/4floortransitions/thermal/blast/flow/Androidcompile;NOTphysicalAndroidorFPS\n'
