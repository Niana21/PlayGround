#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v37
cargo fmt --all -- --check > "$A/fmt.log" 2>&1
cargo clippy --offline --locked --workspace --all-targets -- -D warnings > "$A/clippy.log" 2>&1
cargo test --offline --locked --workspace --all-targets > "$A/tests-all.log" 2>&1
cargo build --offline --locked -p emberfield > "$A/build-desktop.log" 2>&1
cargo run --offline --locked -p emberfield-sim --example world_audit -- /var/tmp/ember-v37-world-audit > "$A/generation-audit.log" 2>&1
cp /var/tmp/ember-v37-world-audit/generation-audit.json "$A/"
cargo run --offline --locked -p emberfield-sim --example cave_route -- 0 1 2 41 42 778 123456 4294967295 > "$A/routes.log" 2>&1
bash scripts/build_apk_v37.sh > "$A/build-android.log" 2>&1
printf 'PASS final source validation / desktop / 66 rasters / 8 routes / Android build\n'
