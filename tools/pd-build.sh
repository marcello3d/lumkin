#!/bin/sh
# Builds the speed test for the Playdate without running it, one heavy job at a time: pd-build.sh, then pd-time.sh nobuild
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; mkdir -p playdate/build; for i in $(seq 1 300); do mkdir $L 2>/dev/null && break; sleep 2; done; trap 'rmdir $L' EXIT INT TERM
./tools/playdate.sh bench > playdate/build/bench.txt 2>&1 && cat playdate/build/depth.txt || { grep -E "^error|warning: unus" -A12 playdate/build/bench.txt | head -60; exit 1; }
