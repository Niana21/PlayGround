#!/bin/sh
# Emberfield 0.77.0 — загрузчик для Termux (докачка, слабый интернет)
# Использование в Termux на телефоне:
#   curl -L -o get_emberfield.sh "https://raw.githubusercontent.com/Niana21/PlayGround/arena/133f0f40-playground/dist/get_emberfield.sh"
#   sh get_emberfield.sh
set -e

BASE="https://raw.githubusercontent.com/Niana21/PlayGround/arena/133f0f40-playground/dist"
APK="emberfield-0.77.0-arm64-debug.apk.7z"
SRC="emberfield-source-0.77.0.7z"
APK_SHA="c6b6eb41a855e45ddd98ae95cd0292f5009fb4274d759787bebe3ef7245430b2"
SRC_SHA="9d90b2ead08eb2461f24840d2e9e2ceb21dd4714f2c4e5b620ddeced5d3e2322"

command -v curl >/dev/null 2>&1 || { echo "Нужен curl:  pkg install curl"; exit 1; }
mkdir -p emberfield && cd emberfield

# Докачка с повторами (слабый/нестабильный канал)
get() {
  url="$1"; out="$2"
  n=0
  while [ $n -lt 12 ]; do
    if curl -L -C - -f -o "$out" "$url"; then return 0; fi
    n=$((n+1)); echo "  повтор $n..."; sleep 3
  done
  return 1
}

echo "== APK (8 частей по ~3 МБ) =="
for c in 00 01 02 03 04 05 06 07; do get "$BASE/chunks/apk_part_$c" "apk_part_$c"; done
cat apk_part_* > "$APK"
A=$(sha256sum "$APK" | cut -d' ' -f1)
echo "APK archive sha256: $A"
[ "$A" = "$APK_SHA" ] && echo "  OK" || echo "  ОШИБКА КОНТРОЛЬНОЙ СУММЫ!"

echo "== ИСХОДНИКИ (2 части) =="
for c in 00 01; do get "$BASE/chunks/src_part_$c" "src_part_$c"; done
cat src_part_* > "$SRC"
S=$(sha256sum "$SRC" | cut -d' ' -f1)
echo "SOURCE archive sha256: $S"
[ "$S" = "$SRC_SHA" ] && echo "  OK" || echo "  ОШИБКА КОНТРОЛЬНОЙ СУММЫ!"

echo
echo "Готово. Распаковка (нужен p7zip):"
echo "  pkg install p7zip"
echo "  7z x $APK      # -> emberfield-0.77.0-release/emberfield-0.77.0-arm64-debug.apk"
echo "  7z x $SRC      # -> emberfield-source-0.77.0/"
