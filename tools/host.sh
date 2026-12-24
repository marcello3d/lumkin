#!/bin/sh
# Builds and runs something on this Mac under the shared lock: host.sh same [sound] compares minutes of sound and six whole stories with the start (same keep records them).
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; mkdir -p shots; for i in $(seq 1 600); do mkdir $L 2>/dev/null && break; sleep 2; done; trap 'rmdir $L' EXIT INT TERM
cargo build --release --offline -p lumkin-sim --target-dir target 2>&1 | grep -E "^(error|warning: unused)" -A8
if [ "$1" != same ]; then target/release/lumkin-sim "$@"; exit; fi
if [ "$2" = keep ]; then target/release/lumkin-sim same | tee keep/same-play.txt; else target/release/lumkin-sim "$@" > shots/same-play.txt; if [ "$2" = sound ]; then head -1 keep/same-play.txt | cmp - shots/same-play.txt && echo "sound: identical"; else cmp shots/same-play.txt keep/same-play.txt && echo "sound and six stories: identical"; fi; fi
