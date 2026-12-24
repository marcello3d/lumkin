#!/bin/sh
# Photographs characters: cast.sh folder [numbers]. Close-ups at double resolution; the play-distance photo as the Cardputer draws it.
# Only one of these runs at a time on this Mac.
cd "$(dirname "$0")" || exit 1
L=$HOME/github/cardputer/wip/land/out/cast.lock; n=0; until mkdir $L 2>/dev/null; do sleep 2; n=$((n+1)); [ $n -gt 200 ] && break; done; trap 'rmdir $L 2>/dev/null' EXIT
rm -f target/sharp/look/lumkin-sim target/plain/look/lumkin-sim
cargo build --profile look -p lumkin-sim --features sharp --target-dir target/sharp 2>&1 | grep -E '^(error|warning)|-->|^  *\| .*[\^-]' | head -40
[ -x target/sharp/look/lumkin-sim ] || exit 1
cargo build --profile look -p lumkin-sim --target-dir target/plain 2>&1 | grep -E '^error' | head
./target/sharp/look/lumkin-sim cast ../out/$1 $2 >/dev/null; ./target/plain/look/lumkin-sim cast ../out/$1-plain $2
