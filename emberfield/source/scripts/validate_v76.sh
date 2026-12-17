#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v76
T=/var/tmp/ember76-validation
mkdir -p "$T"
run() { local name="$1"; shift; echo "BEGIN76 $name"; if "$@" >"$T/$name.log" 2>&1; then cp "$T/$name.log" "$A/release-$name.log"; echo "PASS76 $name"; else code=$?; cp "$T/$name.log" "$A/release-$name.log"; tail -35 "$T/$name.log"; return "$code"; fi; }
run fmt cargo fmt --all -- --check
run clippy cargo clippy --offline --locked --workspace --all-targets -- -D warnings
run clippy-audit42 cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings
run tests-all cargo test --offline --locked --workspace --all-targets
export EMBERFIELD_LIGHT71_CPU="$PWD/$A/release-light-cpu.json"
run light-cpu cargo test --offline --locked -p emberfield --lib paired_light71_cpu -- --ignored --nocapture
export EMBERFIELD_LIGHT71_FRAMES=/var/tmp/ember76-release-frames
run light-sequence cargo test --offline --locked -p emberfield --lib light71_raster_sequence -- --ignored --nocapture
run build-desktop cargo build --offline --locked -p emberfield
run generation-audit cargo run --offline --locked --release -p emberfield-sim --example world_audit -- /var/tmp/ember76-world-audit
cp /var/tmp/ember76-world-audit/generation-audit.json "$A/release-generation-audit.json"
run routes cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 0 1 2 41 778 4294967295
EMBERFIELD_ROUTE_SAFE=1 run routes-safe cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 42 123456
run natural-exploration cargo run --offline --locked --release -p emberfield-sim --example seam_explore65 -- "$A/release-natural-exploration.json"
run seam-roundtrips cargo run --offline --locked --release -p emberfield-sim --example seam_route65 -- "$A/release-seam-roundtrips.json"
python - <<'GATE'
import json
from pathlib import Path
for name in ['generation-audit','natural-exploration','seam-roundtrips']:
 a=json.loads(Path(f'artifacts/v75/release-{name}.json').read_text());b=json.loads(Path(f'artifacts/v76/release-{name}.json').read_text());a.pop('version',None);b.pop('version',None);assert a==b,name
print('PASS76 exact simulation audit equality with frozen75')
GATE
run reach-routes cargo run --offline --locked --release -p emberfield-sim --example reach_route58 -- "$A/release-reach-routes.json"
run depth-routes cargo run --offline --locked --release -p emberfield-sim --example depth_route46 -- "$A/release-depth-routes.json"
run wand-audit cargo run --offline --locked --release -p emberfield-sim --example wand_audit62 -- "$A/release-wand-audit.json"
run combat-material-audit cargo run --offline --locked --release -p emberfield-sim --example combat_material_audit60 -- "$A/release-combat-material-audit.json"
run flask-audit cargo run --offline --locked --release -p emberfield-sim --example flask_audit59 -- "$A/release-flask-audit.json"
run build-android bash scripts/build_apk_v76.sh
echo VALIDATION76_ALL_PASS_NOT_PHYSICAL_ANDROID_OR_FPS
