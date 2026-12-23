#!/bin/sh
# Puts back the game that was on the Cardputer before the big update (see deploy.sh). The pet's save is not touched: go-back.sh [port]
set -e; cd "$(dirname "$0")/.."; F=$(ls backup/game-before-*.bin | head -1); echo "putting back $F"
tools/py/env/bin/esptool --chip esp32s3 --port "${1:-/dev/cu.usbmodem101}" --after hard-reset write-flash 0x10000 "$F" | tail -2
