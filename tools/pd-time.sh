#!/bin/sh
[ -f $HOME/github/cardputer/wip/QUIET ] && { echo "NO TIMING: quiet hours. Leave the Playdate alone, do not try again or work around this; finish without it and say what was not timed."; exit 2; }
# Builds the speed test from the project copy it is in, runs it on the Playdate and prints the timings: pd-time.sh [nobuild]
# One at a time across all copies. The Playdate must be plugged in and awake and the Mac unlocked.
cd "$(dirname "$0")/.."; ROOT=$HOME/github/cardputer; LOCK=$ROOT/wip/playdate.lock
for i in $(seq 1 400); do mkdir $LOCK 2>/dev/null && break; sleep 3; [ $i = 400 ] && { echo "still busy: $LOCK"; exit 1; }; done
trap 'rmdir $LOCK' EXIT INT TERM
[ "$1" = nobuild ] || { ./tools/playdate.sh bench > playdate/build/bench.txt 2>&1 || { grep -E "^error" -A8 playdate/build/bench.txt | head -40; exit 1; }; }
port() { find /dev -maxdepth 1 -name 'cu.usbmodemPDU*' | head -1; }
disk() { V=$(find /Volumes -maxdepth 1 -name 'PLAYDATE*' | head -1); [ -n "$V" ] && [ -d "$V/Games" ]; }
ioreg -n Root -d1 | grep -q '"IOConsoleLocked" = Yes' && { echo "NO TIMING: the Mac's screen is locked"; exit 2; }
disk || { for i in $(seq 1 20); do [ -n "$(port)" ] && break; sleep 1; done; [ -n "$(port)" ] || { echo "NO TIMING: no Playdate, or it is asleep"; exit 2; }; python3 tools/playdate-ask.py datadisk 1 >/dev/null; }
for i in $(seq 1 30); do disk && break; sleep 1; done; disk || { echo "NO TIMING: its disk did not appear"; exit 2; }
rsync -r --delete --exclude .DS_Store playdate/LumkinTest.pdx/ "$V/Games/LumkinTest.pdx/" && cmp playdate/LumkinTest.pdx/pdex.bin "$V/Games/LumkinTest.pdx/pdex.bin" || exit 1
sync; diskutil eject "$V" >/dev/null || exit 1; for i in $(seq 1 30); do [ -n "$(port)" ] && break; sleep 1; done; sleep 2
python3 tools/playdate-ask.py "run /Games/LumkinTest.pdx" ${SECS:-35} "all done" | tr -d '\r' | grep -E "scene|all done|stopped|error|begin"
