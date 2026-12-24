#!/bin/sh
# Builds for the Playdate under the shared lock, without running: dev.sh bench (speed test), dev.sh device, dev.sh sim.
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; for i in $(seq 1 600); do mkdir $L 2>/dev/null && break; sleep 1; done; trap 'rmdir $L' EXIT INT TERM
mkdir -p playdate/build; ./tools/playdate.sh $1 > playdate/build/dev.txt 2>&1 && tail -8 playdate/build/dev.txt || { grep -E "^error" -A8 playdate/build/dev.txt | head -60; exit 1; }
