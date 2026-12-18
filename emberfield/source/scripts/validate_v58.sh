#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v58
mkdir -p "$A"
cargo fmt --all -- --check > "$A/fmt.log" 2>&1
cargo clippy --offline --locked --workspace --all-targets -- -D warnings > "$A/clippy.log" 2>&1
cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings > "$A/clippy-audit42.log" 2>&1
cargo test --offline --locked --workspace --all-targets > "$A/tests-all.log" 2>&1
cargo build --offline --locked -p emberfield > "$A/build-desktop.log" 2>&1
printf "PASS freshdesktop58\n"
cargo run --offline --locked --release -p emberfield-sim --example world_audit -- /var/tmp/ember-v58-world-audit > "$A/generation-audit.log" 2>&1
cp /var/tmp/ember-v58-world-audit/generation-audit.json "$A/"
cargo run --offline --locked --release -p emberfield-sim --example biome_audit46 -- "$A/biome-audit.json" > "$A/biome-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 0 1 2 41 778 4294967295 > "$A/routes.log" 2>&1
EMBERFIELD_ROUTE_SAFE=1 cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 42 123456 >> "$A/routes.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example reach_route58 -- "$A/reach-routes.json" > "$A/reach-routes.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example depth_route46 -- "$A/depth-routes.json" > "$A/depth-routes.log" 2>&1
for spec in 'thermal_audit40 material' 'blast_audit40 blast' 'ecology_audit41 ecology' 'tempo_audit43 tempo' 'wand_audit44 wand'; do
 set -- $spec
 cargo run --offline --locked --release -p emberfield-sim --example "$1" -- "$A/$2-audit.json" > "$A/$2-audit.log" 2>&1
done
cargo run --offline --locked --release -p emberfield-sim --features audit42 --example flow_audit42 -- "$A/flow-audit.json" > "$A/flow-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example flora_audit49 -- "$A/flora-audit.json" > "$A/flora-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example physics_audit49 -- "$A/physics-audit.json" > "$A/physics-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example habitat_audit49 -- "$A/habitat-audit.json" > "$A/habitat-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example sediment_audit50 -- "$A/sediment-audit.json" > "$A/sediment-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example surface_audit54 -- "$A/surface-audit.json" > "$A/surface-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example province_audit55 -- "$A/province-audit.json" > "$A/province-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example landmark_audit56 -- "$A/landmark-audit.json" > "$A/landmark-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example reach_audit58 -- "$A/reach-audit.json" > "$A/reach-audit.log" 2>&1
python scripts/world_audit_v58.py > "$A/world-audit.log" 2>&1
python scripts/record_inputs_v58.py
bash scripts/build_apk_v58.sh > "$A/build-android.log" 2>&1
printf 'PASS source/Linux/66rasters/8routes/twofloorsx2runs/finitebiomes/Androidcompile;NOTphysicaldeviceor120FPS\n'
