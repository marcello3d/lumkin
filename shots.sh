#!/bin/sh
# Renders a tour of the game to shots/. Each scene is an independent run, so they go in parallel.
cd "$(dirname "$0")" && cargo build --release -p lumkin-sim 2>&1 | grep -E '^error|-->|Finished'
S=./target/release/lumkin-sim; O=shots; rm -rf $O
HATCH=""
$S shots $O "wait:2 shot:01title j:0.1 wait:1 shot:02egg say:asdfgasdfgasdfg wait:0.3 shot:03warm say:asdf wait:1.5 shot:04name say:Momo wait:0.3 say:! wait:1 shot:05play u:1.0 shot:06walk wait:4 shot:07idle" &
for x in "$@"; do $S shots $O "$HATCH $x" & done
wait
