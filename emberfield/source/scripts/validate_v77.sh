#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
A=artifacts/v77
T=/var/tmp/ember77-validation
mkdir -p "$T"
run() { local name="$1"; shift; echo "BEGIN77 $name"; if "$@" >"$T/$name.log" 2>&1; then cp "$T/$name.log" "$A/release-$name.log"; echo "PASS77 $name"; else code=$?; cp "$T/$name.log" "$A/release-$name.log"; tail -35 "$T/$name.log"; return "$code"; fi; }
run fmt cargo fmt --all -- --check
run clippy cargo clippy --offline --locked --workspace --all-targets -- -D warnings
run clippy-audit42 cargo clippy --offline --locked -p emberfield-sim --all-targets --features audit42 -- -D warnings
run tests-all cargo test --offline --locked --workspace --all-targets
export EMBERFIELD_LIGHT71_CPU="$PWD/$A/release-light-cpu.json"
run light-cpu cargo test --offline --locked -p emberfield --lib paired_light71_cpu -- --ignored --nocapture
export EMBERFIELD_LIGHT71_FRAMES=/var/tmp/ember77-release-frames
run light-sequence cargo test --offline --locked -p emberfield --lib light71_raster_sequence -- --ignored --nocapture
run build-desktop cargo build --offline --locked -p emberfield
run generation-audit cargo run --offline --locked --release -p emberfield-sim --example world_audit -- /var/tmp/ember77-world-audit
cp /var/tmp/ember77-world-audit/generation-audit.json "$A/release-generation-audit.json"
run routes cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 0 1 2 41 778 4294967295
EMBERFIELD_ROUTE_SAFE=1 run routes-safe cargo run --offline --locked --release -p emberfield-sim --example cave_route -- 42 123456
run natural-exploration cargo run --offline --locked --release -p emberfield-sim --example seam_explore65 -- "$A/release-natural-exploration.json"
run seam-roundtrips cargo run --offline --locked --release -p emberfield-sim --example seam_route65 -- "$A/release-seam-roundtrips.json"
python - <<'GATE'
import json
from pathlib import Path
load=lambda v,n:json.loads(Path(f'artifacts/v{v}/release-{n}.json').read_text())
# 0.77 intentionally changed generation (material pockets, then Mine gold/coal
# vein reclassification is render-only but the pockets commit already shifted
# material_fnv64). The frozen reference for THIS release is generation-baseline.
assert load(77,'generation-audit')==json.loads(Path('artifacts/v77/generation-baseline.json').read_text())
for name in ['natural-exploration','seam-roundtrips']:
 a=load(76,name);b=load(77,name)
 key=lambda x:(x['seed'],tuple(x['seam']),x['start_right']) if name=='seam-roundtrips' else x['seed']
 field='attempts' if name=='seam-roundtrips' else 'all_attempts'
 assert {key(x)for x in a[field]if x['passed']}<={key(x)for x in b[field]if x['passed']},name
print('PASS77 frozen 0.77 generation baseline and no loss of previously successful natural/seam cases')
GATE
run reach-routes cargo run --offline --locked --release -p emberfield-sim --example reach_route58 -- "$A/release-reach-routes.json"
run depth-routes cargo run --offline --locked --release -p emberfield-sim --example depth_route46 -- "$A/release-depth-routes.json"
run wand-audit cargo run --offline --locked --release -p emberfield-sim --example wand_audit62 -- "$A/release-wand-audit.json"
run combat-material-audit cargo run --offline --locked --release -p emberfield-sim --example combat_material_audit60 -- "$A/release-combat-material-audit.json"
run flask-audit cargo run --offline --locked --release -p emberfield-sim --example flask_audit59 -- "$A/release-flask-audit.json"
run build-android bash scripts/build_apk_v77.sh
echo VALIDATION77_ALL_PASS_NOT_PHYSICAL_ANDROID_OR_FPS
