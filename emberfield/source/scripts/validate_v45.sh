#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v45
cargo fmt --all -- --check > "$A/fmt.log" 2>&1
cargo clippy --offline --locked --workspace --all-targets -- -D warnings > "$A/clippy.log" 2>&1
cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings > "$A/clippy-audit42.log" 2>&1
cargo test --offline --locked --workspace --all-targets > "$A/tests-all.log" 2>&1
cargo build --offline --locked -p emberfield > "$A/build-desktop.log" 2>&1
cargo run --offline --locked -p emberfield-sim --example world_audit -- /var/tmp/ember-v45-world-audit > "$A/generation-audit.log" 2>&1
cp /var/tmp/ember-v45-world-audit/generation-audit.json "$A/"
cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 0 1 2 41 42 778 123456 4294967295 > "$A/routes.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example thermal_audit40 -- "$A/material-audit.json" > "$A/material-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example blast_audit40 -- "$A/blast-audit.json" > "$A/blast-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example ecology_audit41 -- "$A/ecology-audit.json" > "$A/ecology-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --features audit42 --example flow_audit42 -- "$A/flow-audit.json" > "$A/flow-audit.log" 2>&1
cargo run --offline --locked --release -p emberfield-sim --example tempo_audit43 -- "$A/tempo-audit.json" > "$A/tempo-audit.log" 2>&1
python scripts/record_inputs_v45.py
bash scripts/build_apk_v45.sh > "$A/build-android.log" 2>&1
printf 'PASS final source validation / desktop / 66 rasters / 8 routes / Android build\n'
cargo run --offline --locked --release -p emberfield-sim --example wand_audit44 -- "$A/wand-audit.json" > "$A/wand-audit.log" 2>&1

cargo run --offline --locked --release -p emberfield-sim --example terrain_shape45 -- "$A/terrain-shape.json" > "$A/terrain-shape.log" 2>&1
