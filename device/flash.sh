#!/bin/sh
# Flashes a built ELF and starts it: ./flash.sh <elf> [port]. This is also the cargo runner.
# espflash only makes the images. esptool (v5) writes them, because it clears the flag that the "B" command sets;
# espflash 4.7.0 does not, and the board would come back to the ROM loader. Saves and NVS are left alone.
# 80 MHz matches the board's original firmware; espflash's default of 40 MHz makes code fetches twice as slow.
# Set ESPFLASH and ESPTOOL if the tools are not on PATH.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
elf=${1:?usage: flash.sh <elf> [port]}
port=${2:-${ESPTOOL_PORT:-}}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
image() { "${ESPFLASH:-espflash}" save-image -S --chip esp32s3 --flash-size 8mb --flash-mode dio --flash-freq 80mhz --partition-table "$here/partitions.csv" "$@"; }
image "$elf" "$tmp/app.bin"
image --merge --skip-padding "$elf" "$tmp/all.bin"
head -c 36864 "$tmp/all.bin" > "$tmp/boot.bin" # 0x9000 bytes: bootloader and partition table
"${ESPTOOL:-esptool}" --chip esp32s3 ${port:+--port "$port"} --before default-reset --after hard-reset \
    write-flash 0x0 "$tmp/boot.bin" 0x10000 "$tmp/app.bin"
