#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "OPT078 fmt"
cargo fmt --all -- --check

echo "OPT078 clippy"
cargo clippy --offline --locked --workspace --all-targets -- -D warnings

echo "OPT078 tests"
cargo test --offline --locked --workspace --all-targets

echo "OPT078 terrain paired CPU benchmark"
cargo test --offline --locked -p emberfield --lib terrain_cpu_benchmark -- --ignored --nocapture --test-threads=1

echo "OPT078_VALIDATION_PASS"
