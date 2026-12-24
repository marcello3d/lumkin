#!/bin/sh
# Builds Lumkin for the Playdate: playdate.sh [sim] [device] or playdate.sh bench. With no words, sim and device. Makes playdate/Lumkin.pdx,
# or for bench the speed test, playdate/LumkinTest.pdx, which has a name and a save folder of its own.
set -e
cd "$(dirname "$0")/../playdate"
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
WHAT=${*:-sim device}
mkdir -p build
OUT=Source; PDX=Lumkin.pdx; F=; D=
[ "$WHAT" = bench ] && { WHAT=device; OUT=build/bench; PDX=LumkinTest.pdx; F="--features bench"; D=-DBENCH=1; mkdir -p $OUT; sed "s/^name=.*/name=Lumkin Test/; s/^bundleID=.*/&.test/" Source/pdxinfo > $OUT/pdxinfo; }
# PUBLIC=1 makes a copy for strangers, playdate/build/public/Lumkin.pdx: no names or paths from this Mac.
MAP=; [ -n "$PUBLIC" ] && { WHAT=device; OUT=build/public/src; PDX=build/public/Lumkin.pdx; rm -rf build/public; mkdir -p $OUT; grep -v "^author=" Source/pdxinfo > $OUT/pdxinfo; MAP="--remap-path-prefix=$(cd .. && pwd)=lumkin --remap-path-prefix=$HOME=home"; }
for w in $WHAT; do case $w in
sim)
  cargo build --release --offline --target-dir build/rust
  clang -O2 -dynamiclib -undefined dynamic_lookup -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I "$SDK/C_API" -Wno-everything \
    main.c "$SDK/C_API/buildsupport/setup.c" build/rust/release/liblumkin.a -o Source/pdex.dylib ;;
device)
  # The Playdate loads a game at any address, so every address must be a whole word it can adjust: no-movt.
  CARGO_TARGET_THUMBV7EM_NONE_EABIHF_RUSTFLAGS="-C target-cpu=cortex-m7 -C target-feature=+no-movt,-fp64 -C relocation-model=static $MAP" \
    cargo +esp build --release --offline --target-dir build/rust -Z build-std=core --target thumbv7em-none-eabihf $F
  # The kit's recipe drops unwinding tables only under their plain name; Rust's have longer ones.
  # The gap that alignment leaves between .data and .bss would shift the part that is cleared at start, and its last bytes would hold rubbish: no gap.
  sed "s/\*(\.ARM\.exidx)/*(.ARM.exidx .ARM.exidx.* .ARM.extab .ARM.extab.*)/" "$SDK/C_API/buildsupport/link_map.ld" | sed -E 's/^([[:space:]]*)\.data :/\1.data : ALIGN(32)/; /All data end/s/$/ . = ALIGN(32);/' | awk '/^[[:space:]]*\*\(\.text\)/ { while ((getline l < "order.ld") > 0) print l } { print }' > build/link_map.ld
  M="-mthumb -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -D__FPU_USED=1"
  arm-none-eabi-gcc $M -O2 -mword-relocations -fno-common -ffunction-sections -fdata-sections -DTARGET_PLAYDATE=1 -DTARGET_EXTENSION=1 $D -I "$SDK/C_API" -w \
    -nostartfiles -Tbuild/link_map.ld -Wl,--gc-sections,--no-warn-mismatch,--emit-relocs,-Map=build/pdex.map \
    main.c "$SDK/C_API/buildsupport/setup.c" build/rust/thumbv7em-none-eabihf/release/liblumkin.a -o $OUT/pdex.elf
  # Any other kind of address would crash on the real thing but not in the simulator.
  if arm-none-eabi-readelf -r $OUT/pdex.elf | grep -E 'MOVW|MOVT' >/dev/null; then echo "error: addresses the Playdate cannot adjust"; exit 1; fi
  # The Playdate gives a game about 10 KB of stack and freezes without a word when it runs out.
  python3 ../tools/playdate-depth.py $OUT/pdex.elf | cut -c1-60 | tee build/depth.txt
  [ -s build/depth.txt ] || { echo "error: the stack could not be measured"; exit 1; }
  if awk '$2 > 8000 {exit 1}' build/depth.txt; then :; else echo "error: needs too much stack"; exit 1; fi ;;
esac; done
"$SDK/bin/pdc" $OUT $PDX && ls -la $PDX
