#!/bin/sh
# Pictures of the pond and swimming, in both versions, side by side: shots/pond.png
cd "$(dirname "$0")"; mkdir -p shots
cargo build --profile look -p lumkin-sim 2>&1 | grep -E '^(error|warning)|-->|Finished' & cargo build --profile look -p lumkin-sim --features sharp --target-dir target/sharp 2>&1 | grep -E '^(error|warning)|Finished' & wait
for d in "d ./target/look" "x ./target/sharp/look"; do set -- $d
$2/lumkin-sim shots shots "set:1,3,0,0.3,5.8,-1.4 wait:0.5 shot:p1$1 u:0.75 shot:p2$1 u:0.3 wait:1.2 shot:p3$1" >/dev/null &
$2/lumkin-sim shots shots "set:3,3,0,0.3,5.8,1.4 u:0.4 ]:0.9 shot:p4$1 ]:0.9 r:0.4 shot:p5$1" >/dev/null &
$2/lumkin-sim shots shots "set:3,3,3,0.62,5.8,1.2 u:0.4 shot:p6$1" >/dev/null & done; wait
python3 sheet.py shots/pond.png p1d p2d p3d p1x p2x p3x p4d p5d p6d p4x p5x p6x
