#!/bin/sh
# The speed test's five scenes as the Playdate would show them, drawn on this Mac: pd-pics.sh NAME makes shots/NAME.png (and how much differs from the start).
cd "$(dirname "$0")/.."; R=$HOME/github/cardputer/wip/pdfast; L=$R/mac.lock; mkdir -p shots; for i in $(seq 1 300); do mkdir $L 2>/dev/null && break; sleep 2; done; trap 'rmdir $L' EXIT INT TERM
(cd playdate && cargo build --release --offline --features bench --target-dir build/rust 2>&1 | grep -E "^error" -A8; clang -O2 benchpics.c build/rust/release/liblumkin.a -o build/benchpics) && playdate/build/benchpics shots/$1- && python3 - "$1" <<'P'
import sys, os
from PIL import Image, ImageChops
n=sys.argv[1]; base=__import__("os").path.expanduser("~")+'/github/cardputer/wip/pdfast/base/shots/base-'; o=Image.new('L',(1212,484),128)
for k in range(5):
    a=Image.open(f'shots/{n}-{k}.pbm').convert('L'); o.paste(a,(k%3*404,k//3*244))
    if os.path.exists(f'{base}{k}.pbm'): d=ImageChops.difference(a,Image.open(f'{base}{k}.pbm').convert('L')).histogram()[255]; print(f'scene {k}: {d/960:.1f}% of dots differ from the start')
o.save(f'shots/{n}.png'); print('shots/'+n+'.png')
P
