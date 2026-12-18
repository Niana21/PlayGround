#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
for suite in surface landmarks provinces biomes flora physics depth sediment motion reaches; do
 python scripts/capture_${suite}_v58.py > artifacts/v58/capture-${suite}.log 2>&1
 echo "PASS capture $suite"
done
