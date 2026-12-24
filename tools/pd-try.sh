#!/bin/sh
# Waits for the Mac to be unlocked, then runs the speed test that is already built: pd-try.sh NAME [minutes] writes shots/time-NAME.txt
cd "$(dirname "$0")/.."; for i in $(seq 1 $((${2:-60} * 4))); do ioreg -n Root -d1 | grep -q '"IOConsoleLocked" = Yes' || { ./tools/pd-time.sh nobuild > shots/time-$1.txt 2>&1; grep -q "all done" shots/time-$1.txt && break; }; sleep 15; done; cat shots/time-$1.txt
