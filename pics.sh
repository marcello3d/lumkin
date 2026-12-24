#!/bin/zsh
# Several picture scripts at once, four at a time, joined into one sheet: ./pics.sh sheet.png "script with shot:a" "script with shot:b"
cd "$(dirname "$0")"; o=$1; shift; mkdir -p shots; print -rl -- "$@" | tr '\n' '\0' | xargs -0 -P 4 -I{} ./target/plain/look/lumkin-sim shots shots {} | grep -v "triangles$"
python3 sheet.py $o $(print -r -- "$@" | grep -oE 'shot:[A-Za-z0-9_-]+' | cut -d: -f2)
