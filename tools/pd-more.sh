#!/bin/sh
# Pictures of more places, the way the start (keep/base) and this copy draw them for the Playdate, side by side: pd-more.sh makes shots/more-*.png
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; mkdir -p shots/a shots/b; for i in $(seq 1 300); do mkdir $L 2>/dev/null && break; sleep 2; done; trap 'rmdir $L' EXIT INT TERM
[ -x keep/base/target/release/lumkin-sim ] || (cd keep/base && cargo build --release --offline -p lumkin-sim --features mono --target-dir target 2>&1 | grep -E "^error" -A8)
cargo build --release --offline -p lumkin-sim --features mono --target-dir target/mono 2>&1 | grep -E "^error" -A8
cp keep/base/target/release/lumkin-sim shots/a/sim; cp target/mono/release/lumkin-sim shots/b/sim
one() { for s in a b; do shots/$s/sim shots shots/$s "$1" >/dev/null 2>&1; done; }
one "wait:2 shot:0 u:1 wait:2 shot:1"
one "set:3,31,127,0.8,5.8,2.4 wait:1 shot:2 u:2 shot:3"
one "set:3,31,127,0.3,-30,-30 wait:1 shot:4 u:2 shot:5"
one "set:3,31,127,0.3,30,-30 wait:1 shot:6 u:2 shot:7"
one "set:3,31,127,0.55,0,45 wait:1 shot:8 u:2 shot:9"
one "set:3,31,127,0.3,-45,0 wait:1 shot:10 season:3 u:2 shot:11"
one "set:2,3,0,0.3,5.8,5.6 u:1 shot:12 $(printf 'm:0.1') shot:13"
one "set:3,31,127,0.3,5,5 wait:1 t:0.1 wait:1 shot:14 t:0.1 wait:1 shot:15"
one "set:3,31,127,0.3,5,5 end:0,5 shot:16 wait:3 shot:17"
one "set:3,31,127,0.3,5,5 visit:1 wait:1 shot:18 visit:2 wait:1 shot:19"
python3 - <<'P'
import os
from PIL import Image
for s in range(0,20,4):
    o=Image.new('L',(1616,484),128)
    for i in range(4):
        for j,d in enumerate('ab'):
            p=f'shots/{d}/{s+i}.pbm'
            if os.path.exists(p): o.paste(Image.open(p).convert('L'),(i*404,j*244))
    o.save(f'shots/more-{s}.png')
P
