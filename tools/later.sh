#!/bin/sh
# Builds the speed test as it is now, puts that build aside and times it as soon as the Playdate and the Mac are awake: later.sh NAME writes keep/NAME.txt.
cd "$(dirname "$0")/.."; ./tools/dev.sh bench >/dev/null || exit 1; R=keep/run-$1; rm -rf $R; mkdir -p $R/playdate $R/tools; cp -R playdate/LumkinTest.pdx $R/playdate/; cp tools/pd-time.sh tools/playdate-ask.py $R/tools/
for i in $(seq 1 200); do $R/tools/pd-time.sh nobuild > keep/$1.txt 2>&1; grep -q "all done" keep/$1.txt && break; sleep 45; done; rm -rf $R; cat keep/$1.txt
