#!/bin/sh
[ -f $HOME/github/cardputer/wip/QUIET ] && { echo "NO TIMING: quiet hours. Leave the Playdate alone, do not try again or work around this; finish without it and say what was not timed."; exit 2; }
# Copies playdate/Lumkin.pdx onto a plugged-in, unlocked Playdate and starts it. Touches nothing else on it.
cd "$(dirname "$0")/.."
U=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}/bin/pdutil
port() { ls /dev/cu.usbmodemPDU* 2>/dev/null | head -1; }
disk() { V=$(find /Volumes -maxdepth 1 -name 'PLAYDATE*' | head -1); [ -n "$V" ] && [ -d "$V/Games" ]; }
# A locked Mac ejects every new disk at once (seen 2026-12-23), so this waits for someone to unlock it.
locked() { ioreg -n Root -d1 | grep -q '"IOConsoleLocked" = Yes'; }
if [ "$WAIT" = 1 ]; then for i in $(seq 1 3600); do ! locked && [ -n "$(port)" ] && break; sleep 3; done; sleep 2; fi
locked && { echo "The Mac's screen is locked: unlock it first"; exit 1; }
disk || { [ -n "$(port)" ] || { echo "No Playdate found. Is it unlocked?"; exit 1; }; python3 tools/playdate-ask.py datadisk 4 | tail -1; }
for i in $(seq 1 40); do disk && break; sleep 1; done
[ -d "$V/Games" ] || { echo "The Playdate did not show up as a disk"; exit 1; }
mkdir -p wip/playdate-crash; for f in "$V"/crashlog.txt "$V"/errorlog.txt; do [ -f "$f" ] && cp "$f" wip/playdate-crash/; done
for f in "$V"/Data/*umkin*/steps.txt; do [ -f "$f" ] && { echo "last start:"; cat "$f"; }; done
rsync -r --delete --exclude pdex.dylib --exclude .DS_Store playdate/Lumkin.pdx/ "$V/Games/Lumkin.pdx/" && cmp playdate/Lumkin.pdx/pdex.bin "$V/Games/Lumkin.pdx/pdex.bin" && echo "copied and checked"
sync; diskutil eject "$V" || exit 1
for i in $(seq 1 30); do [ -n "$(port)" ] && break; sleep 1; done
[ -n "$(port)" ] || { echo "Copied, but the Playdate has not come back over USB yet"; exit 1; }
sleep 2; P=$(port); python3 tools/playdate-log.py ${1:-14} & sleep 1; "$U" "$P" run /Games/Lumkin.pdx && echo started; wait
