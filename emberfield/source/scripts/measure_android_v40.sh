#!/usr/bin/env bash
# Run locally with adb after manually opening a run. Does not install/erase data.
# ANDROID_SERIAL may select the device. Output contains only game PID logcat.
set -euo pipefail
SECONDS_TO_RECORD="${1:-600}"
[[ "$SECONDS_TO_RECORD" =~ ^[0-9]+$ ]] && ((SECONDS_TO_RECORD>=10 && SECONDS_TO_RECORD<=3600)) || { echo 'Use a duration of 10..3600 seconds'; exit 2; }
D="${2:-android-120fps-$(date +%Y%m%d-%H%M%S)}"
mkdir -p "$D"
adb wait-for-device
PID="$(adb shell pidof org.emberfield.prototype.remains:engine | tr -d '\r')"
[[ "$PID" =~ ^[0-9]+$ ]] || { echo 'Open the game and START a run first.'; exit 2; }
for P in ro.product.manufacturer ro.product.model ro.soc.model ro.build.version.release ro.build.version.sdk ro.build.fingerprint; do printf '%s=' "$P"; adb shell getprop "$P"; done > "$D/device.txt"
adb shell dumpsys display > "$D/display-before.txt"
adb shell dumpsys thermalservice > "$D/thermal-before.txt"
adb shell dumpsys battery > "$D/battery-before.txt"
LOG_PID=''
cleanup() {
  adb shell dumpsys SurfaceFlinger --timestats -disable >/dev/null 2>&1 || true
  if [[ -n "$LOG_PID" ]]; then kill "$LOG_PID" 2>/dev/null || true; wait "$LOG_PID" 2>/dev/null || true; fi
}
trap cleanup EXIT INT TERM
adb shell dumpsys SurfaceFlinger --timestats -clear -enable
adb logcat -v threadtime -T 1 --pid="$PID" > "$D/game-logcat.txt" & LOG_PID=$!
printf 'Play actively for %s seconds. Do not include menus/loading. No FPS result is assumed.\n' "$SECONDS_TO_RECORD"
sleep "$SECONDS_TO_RECORD"
adb shell dumpsys SurfaceFlinger --timestats -dump > "$D/present-timestats.txt"
adb shell dumpsys display > "$D/display-after.txt"
adb shell dumpsys thermalservice > "$D/thermal-after.txt"
adb shell dumpsys meminfo org.emberfield.prototype.remains:engine > "$D/game-memory.txt"
echo 'Collection finished. Select the GAME surface, not launcher. Timestats bins are approximate; use Perfetto FrameTimeline for exact 8.333ms acceptance. App LOOP is not present FPS.' | tee "$D/READ_ME.txt"
