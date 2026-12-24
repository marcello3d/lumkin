#!/bin/sh
# Builds what the website gives out, into site/: the browser game and the Cardputer game. "site.sh web" or "site.sh device" does one of them.
# These builds go to strangers, so they carry no path or name from this Mac; the last lines check that.
set -e; cd "$(dirname "$0")/.."; HERE=$PWD; MAP="--remap-path-prefix=$HERE=lumkin --remap-path-prefix=$HOME=home"
GCC=$(ls -d "$HOME"/.rustup/toolchains/esp/xtensa-esp-elf/*/xtensa-esp-elf/bin | tail -1)
if [ "$1" != device ]; then
  LUMKIN_SCALE=1 RUSTFLAGS="$MAP" cargo build --release --offline -p lumkin-web --target wasm32-unknown-unknown --target-dir target/public
  cp target/public/wasm32-unknown-unknown/release/lumkin_web.wasm site/files/lumkin.wasm
fi
if [ "$1" != web ]; then
  (cd device && PATH="$GCC:$PATH" cargo build --release --offline --bin lumkin --target-dir target/public --config "target.xtensa-esp32s3-none-elf.rustflags=['--remap-path-prefix=$HERE=lumkin','--remap-path-prefix=$HOME=home']")
  tools/py/env/bin/esptool --chip esp32s3 elf2image --flash-mode dio --flash-freq 80m --flash-size 8MB -o site/files/lumkin-cardputer-adv.bin device/target/public/xtensa-esp32s3-none-elf/release/lumkin > /dev/null
fi
BAD=0; for f in $(find site -type f); do if strings "$f" | grep -qiE "$(id -un)|/Users/|cellosoft$(sed 's/^/|/' private-words.txt 2>/dev/null | tr -d '\n')"; then echo "PRIVATE WORDS IN $f"; BAD=1; fi; done; ls -la site/files; [ $BAD = 0 ] && echo "nothing private found"
