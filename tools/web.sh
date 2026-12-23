#!/bin/sh
# Builds the page's game, drawn exactly as on the Cardputer, and the little server that hands it out.
# "web.sh sharp" also builds the high-resolution versions, shown at /?sharp.
cd "$(dirname "$0")/.."
one() { n=$1; shift; LUMKIN_SCALE=$n cargo build --release -p lumkin-web --target wasm32-unknown-unknown --target-dir target/w$n "$@" && gzip -9 -c target/w$n/wasm32-unknown-unknown/release/lumkin_web.wasm > target/lumkin$n.wasm.gz; }
one 1 & if [ "$1" = sharp ]; then one 2 --features sharp & one 3 --features sharp & fi
cargo build --release -p lumkin-sim & wait
ls -la target/lumkin?.wasm.gz
