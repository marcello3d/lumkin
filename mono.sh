#!/bin/sh
# Playdate-style pictures: mono.sh "script shot:a" "script shot:b" ... then joins a, b, ... into shots/mono.png
cargo build --profile look -p lumkin-sim --features mono --target-dir target/mono 2>&1 | grep -E '^(error|warning)|-->|^  *\| .*[\^-]' | head -30
N=""; for q in "$@"; do ./target/mono/look/lumkin-sim shots shots "$q" >/dev/null 2>&1 & N="$N ${q##*shot:}"; done; wait
python3 - $N <<'P'
import sys; from PIL import Image
n = sys.argv[1:]; o = Image.new('L', (3 * 410, (len(n) + 2) // 3 * 250), 128)
for i, x in enumerate(n): o.paste(Image.open(f'shots/{x}.pbm').convert('L'), (i % 3 * 410, i // 3 * 250))
o.save('shots/mono.png')
P
