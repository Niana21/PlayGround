#!/usr/bin/env bash
# Optional Linux GUI smoke test. Needs Xvfb, xdotool, ImageMagick and Vulkan.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p emberfield
BIN="${CARGO_TARGET_DIR:-target}/debug/emberfield"
export EMBERFIELD_SMOKE_BIN="$(realpath "$BIN")"
export EMBERFIELD_SMOKE_REPORTS="$(pwd)/reports/v0.6"
export EMBERFIELD_SMOKE_LOG="$(pwd)/artifacts/runtime-smoke-v6.log"
mkdir -p reports/v0.6 artifacts
xvfb-run -a -s '-screen 0 1280x720x24' bash -eu -c '
  profile=$(mktemp -d)
  export XDG_DATA_HOME="$profile" EMBERFIELD_SMOKE_LEVEL=1 EMBERFIELD_SMOKE_SHORT_RUN=1
  "$EMBERFIELD_SMOKE_BIN" > "$EMBERFIELD_SMOKE_LOG" 2>&1 & pid=$!
  trap '\''kill "$pid" 2>/dev/null || true; rm -rf "$profile"'\'' EXIT
  sleep 8
  wid=$(xdotool search --name EMBERFIELD | head -1)
  xdotool windowfocus --sync "$wid"
  xdotool key Return
  sleep 0.4
  xdotool key Return
  sleep 2
  import -window root "$EMBERFIELD_SMOKE_REPORTS/04-level-up.png"
  xdotool key 1
  sleep 5
  import -window root "$EMBERFIELD_SMOKE_REPORTS/05-victory.png"
  test -s "$profile/emberfield/profile.json"
  cp "$profile/emberfield/profile.json" "$EMBERFIELD_SMOKE_REPORTS/smoke-profile.json"
'
echo 'Smoke completed; inspect screenshots and profile. Not an Android hardware test.'
