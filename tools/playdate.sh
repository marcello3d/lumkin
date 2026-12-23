#!/bin/sh
# Builds Lumkin for the Playdate: playdate.sh [sim] [device]. With no words, both. Makes playdate/Lumkin.pdx.
set -e
cd "$(dirname "$0")/../playdate"
SDK=${PLAYDATE_SDK_PATH:-$HOME/Developer/PlaydateSDK}
WHAT=${*:-sim device}
mkdir -p build
for w in $WHAT; do case $w in
sim)
  cargo build --release --offline --target-dir build/rust
  clang -O2 -dynamiclib -undefined dynamic_lookup -DTARGET_SIMULATOR=1 -DTARGET_EXTENSION=1 -I "$SDK/C_API" -Wno-everything \
    main.c "$SDK/C_API/buildsupport/setup.c" build/rust/release/liblumkin.a -o Source/pdex.dylib ;;
device)
  # The Playdate loads a game at any address, so every address must be a whole word it can adjust: no-movt.
  CARGO_TARGET_THUMBV7EM_NONE_EABIHF_RUSTFLAGS="-C target-cpu=cortex-m7 -C target-feature=+no-movt,-fp64 -C relocation-model=static" \
    cargo +esp build --release --offline --target-dir build/rust -Z build-std=core --target thumbv7em-none-eabihf
  # The kit's recipe drops unwinding tables only under their plain name; Rust's have longer ones.
  sed "s/\*(\.ARM\.exidx)/*(.ARM.exidx .ARM.exidx.* .ARM.extab .ARM.extab.*)/" "$SDK/C_API/buildsupport/link_map.ld" > build/link_map.ld
  M="-mthumb -mcpu=cortex-m7 -mfloat-abi=hard -mfpu=fpv5-sp-d16 -D__FPU_USED=1"
  arm-none-eabi-gcc $M -O2 -mword-relocations -fno-common -ffunction-sections -fdata-sections -DTARGET_PLAYDATE=1 -DTARGET_EXTENSION=1 -I "$SDK/C_API" -w \
    -nostartfiles -Tbuild/link_map.ld -Wl,--gc-sections,--no-warn-mismatch,--emit-relocs,-Map=build/pdex.map \
    main.c "$SDK/C_API/buildsupport/setup.c" build/rust/thumbv7em-none-eabihf/release/liblumkin.a -o Source/pdex.elf
  # Any other kind of address would crash on the real thing but not in the simulator.
  if arm-none-eabi-readelf -r Source/pdex.elf | grep -E 'MOVW|MOVT' >/dev/null; then echo "error: addresses the Playdate cannot adjust"; exit 1; fi ;;
esac; done
"$SDK/bin/pdc" Source Lumkin.pdx && ls -la Lumkin.pdx
