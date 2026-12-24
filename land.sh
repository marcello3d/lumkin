#!/bin/sh
# Shapes the land alone, colour and Playdate, into landtool/new: takes a second.
cd "$(dirname "$0")"; rustc --edition 2024 -O core/landtool.rs -o landtool/now 2>&1 | grep -E "^error" -A9; for v in c m; do mkdir -p landtool/new/$v; if [ $v = m ]; then CARGO_FEATURE_MONO=1 landtool/now landtool/new/m; else landtool/now landtool/new/c; fi; done
