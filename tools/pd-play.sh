#!/bin/sh
# Tries saving, an old muted save, the menu items and the frame counter of the Playdate build on this Mac: pictures go to shots/t-*.png.
cd "$(dirname "$0")/.."; L=$HOME/github/cardputer/wip/pdfast/mac.lock; mkdir -p shots; for i in $(seq 1 600); do mkdir $L 2>/dev/null && break; sleep 1; done; trap 'rmdir $L' EXIT INT TERM
(cd playdate && cargo build --release --offline --target-dir build/play 2>&1 | grep -E "^(error|warning)" -A8; clang -O2 -w playtest.c build/play/release/liblumkin.a -o build/playtest && clang -O2 -w check.c build/play/release/liblumkin.a -o build/check && build/check) || exit 1
rm -f shots/muted.sav; playdate/build/playtest >/dev/null; python3 - <<'P'
# The same pet, as if it had been saved with the sound off.
b = bytearray(open('shots/pet.sav', 'rb').read()); b[19] = 2; h = 0x811c9dc5
for x in b[:60]: h = (h ^ x) * 0x01000193 & 0xffffffff
b[60:64] = h.to_bytes(4, 'little'); open('shots/muted.sav', 'wb').write(b)
P
playdate/build/playtest; for f in title map play 3fps egg; do sips -s format png shots/t-$f.pbm --out shots/t-$f.png >/dev/null 2>&1; done
