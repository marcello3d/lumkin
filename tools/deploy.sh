#!/bin/sh
# Puts the game on the Cardputer: deploy.sh [port]. Everything it needs is in tools/py; nothing is kept outside the project.
# First it copies the save area to backup/, and, once, the game that is on the device now. It only ever writes the game itself:
# NOBACKUP=1 skips the copies, for trying things out right after a copy was made.
# the boot loader, the partition table and the saves are left alone. "deploy.sh build" stops before touching the device.
set -e; cd "$(dirname "$0")/.."; PORT=${1:-/dev/cu.usbmodem101}; ESP="$PWD/tools/py/env/bin/esptool --chip esp32s3"; ELF=device/target/xtensa-esp32s3-none-elf/release/lumkin
GCC=$(ls -d "$HOME"/.rustup/toolchains/esp/xtensa-esp-elf/*/xtensa-esp-elf/bin | tail -1); export PATH="$GCC:$PATH"
(cd device && cargo build --release --offline --bin lumkin) > device/build.log 2>&1 || { grep -E -A6 '^error' device/build.log; echo "BUILD FAILED, nothing installed"; exit 1; }
# Play uses up to 12.6 KB (19296 with 6724 left, 2026-12-23); 16500 leaves about 4 KB in hand.
FREE=$(xtensa-esp32s3-elf-size -A $ELF | awk '$1==".stack"{print $2}'); echo "stack: $FREE bytes"; [ "$FREE" -ge 16500 ] || { echo "Too little stack: it would not start. Nothing installed."; exit 1; }
# No single step may take most of it: on 2026-12-23 a version whose setup used 30 KB at once restarted for ever.
BIG=$(xtensa-esp32s3-elf-objdump -d --no-show-raw-insn $ELF | awk '/^[0-9a-f]+ <.*>:$/{f=$2; next} f!="" && /entry\ta1, /{split($0,a,"a1, "); n=a[2]+0; if(n>m){m=n;w=f}} {f=""} END{print m, w}'); echo "largest step: $BIG"
[ "${BIG%% *}" -le 8000 ] || { echo "A step uses too much stack: it would not start. Nothing installed."; exit 1; }
$ESP elf2image --flash-mode dio --flash-freq 80m --flash-size 8MB -o device/app.bin $ELF > /dev/null; $ESP image-info device/app.bin | grep -E "Checksum|Validation"
SIZE=$(stat -f %z device/app.bin); echo "game: $SIZE bytes of 3145728"; [ "$SIZE" -le 3145728 ] || { echo "Too big for its place. Nothing installed."; exit 1; }
[ "$PORT" = build ] && exit 0
ready() { for i in 1 2 3 4 5 6 7 8 9 10; do [ -e "$PORT" ] && sleep 1 && return 0; sleep 1; done; echo "The Cardputer is not there ($PORT)."; exit 1; }
ready; NOW=$(date +%Y-%m-%d-%H%M%S); SAVE=backup/save-area-$NOW.bin
[ -n "$NOBACKUP" ] || $ESP --port "$PORT" --before default-reset --after hard-reset read-flash 0x3f0000 0x2000 "$SAVE" | tail -1; [ -n "$NOBACKUP" ] || [ "$(stat -f %z "$SAVE")" = 8192 ] || { echo "Could not copy the save. Nothing installed."; exit 1; }
[ -n "$NOBACKUP" ] || python3 tools/saveinfo.py "$SAVE"
ready; ls backup/game-before-*.bin >/dev/null 2>&1 || $ESP --port "$PORT" --before default-reset --after hard-reset read-flash 0x10000 0x300000 "backup/game-before-$NOW.bin" | tail -1
ready; $ESP --port "$PORT" --before default-reset --after hard-reset write-flash 0x10000 device/app.bin | tail -3
