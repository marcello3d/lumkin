#!/bin/sh
# Does the Playdate's sound ever run dry, click or lag? Plays 90 seconds at several frame times on this Mac: see playdate/soundtest.c.
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; mkdir -p shots/sound; for i in $(seq 1 600); do mkdir $L 2>/dev/null && break; sleep 1; done; trap 'rmdir $L' EXIT INT TERM
(cd playdate && cargo build --release --offline --target-dir build/play 2>&1 | grep -E "^error" -A8; clang -O2 -w soundtest.c build/play/release/liblumkin.a -o build/soundtest) || exit 1
for f in ${*:-33.3 50 100 300 500 mixed spikes once stall}; do playdate/build/soundtest $f 0 shots/sound/$f.raw; playdate/build/soundtest $f 1 shots/sound/$f-note.raw | grep pressed > shots/sound/$f.txt; done
python3 - ${*:-33.3 50 100 300 500 mixed spikes once stall} <<'P'
import sys, array
for f in sys.argv[1:]:
    a, b = (array.array('h', open(f'shots/sound/{f}{x}.raw', 'rb').read()) for x in ('', '-note')); at = int(open(f'shots/sound/{f}.txt').read().split()[-1])
    on = next((i for i in range(at, min(len(a), len(b))) if abs(a[i] - b[i]) > 60), None); step = max((abs(a[i] - a[i - 1]), i) for i in range(44100 * 2, len(a)))
    print(f'{f:7} a note is heard {"never" if on is None else f"{(on - at) / 44.1:.0f} ms"} after the frame that sees the button begins; greatest step between samples {step[0]} at {step[1] / 44100:.2f} s; loudest {max(map(abs, a))}')
P
