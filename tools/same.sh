#!/bin/sh
# The colour version (Cardputer, web) must not change by a single pixel: same.sh compares 8 scenes with the start. same.sh keep records them.
cd "$(dirname "$0")/.."; R=$HOME/github/cardputer/wip/pdfast; L=$R/mac.lock; mkdir -p shots; for i in $(seq 1 300); do mkdir $L 2>/dev/null && break; sleep 2; done; trap 'rmdir $L' EXIT INT TERM
cargo build --release --offline -p lumkin-sim --target-dir target 2>&1 | grep -E "^(error|warning: unused)" -A8; T=target/release/lumkin-sim; rm -f shots/same*
$T shots shots "wait:2 shot:same0" >/dev/null & $T shots shots "set:3,31,0,0.3,5.8,2.4 wait:1 shot:same1 u:1 shot:same2" >/dev/null & $T shots shots "set:3,31,5,0.3,10,8 wait:1 shot:same3" >/dev/null & $T shots shots "set:3,31,0,0.8,-5.5,0.8 wait:1 shot:same4" >/dev/null & wait
$T shots shots "set:3,31,127,0.3,2.6,9.6 wait:1 shot:same5" >/dev/null & $T shots shots "set:3,31,127,0.05,-30,-30 wait:1 shot:same6" >/dev/null & $T shots shots "set:2,3,0,0.3,5.8,5.6 u:1 shot:same7" >/dev/null & wait
(cd shots && shasum same*.p*) > shots/same.txt; [ "$1" = keep ] && { cp shots/same.txt $R/same.txt; wc -l < $R/same.txt; exit; }; if cmp -s shots/same.txt $R/same.txt; then echo "colour version: identical"; else echo "COLOUR VERSION CHANGED:"; diff shots/same.txt $R/same.txt; exit 1; fi
