#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo test --locked -p emberfield-sim
cargo test --locked -p emberfield --lib
cargo clippy --locked -p emberfield-sim --all-targets -- -D warnings
cargo check --locked -p emberfield
cargo clippy --locked -p emberfield --all-targets -- -D warnings
cargo run --locked --release -p emberfield-sim --bin simcheck -- --stress
