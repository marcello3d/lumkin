//! The three ground loops that fill nearly every row, by hand for the ESP32-S3. `land::column` is the same thing in Rust, and what
//! every other machine uses; `tools/asmcheck.py` runs both machine codes on random runs and compares every byte.
//! a2 run, a3 picture, a4 place in the ground, a5 row, a6 colours, a7 tones, a8 grass, a9 spread mask, a10 bytes per row. SAR stays 16,
//! so `src x, y, y` swaps the halves of y. The first instruction inside each `loop` must not cross a 4-byte line: hence the odd `nop`. The fields of `land::Run` are read by their offsets.
use core::arch::global_asm;
unsafe extern "C" { pub fn ground_near(r: *const u8); pub fn ground_mid(r: *const u8); pub fn ground_far(r: *const u8); }
global_asm!(
    ".section .rwtext,\"ax\",@progbits",
    ".p2align 2",
    ".Lspread: .long 0x07e0f81f",
    ".Lgrass: .long {grass}",
    ".Lcells: .long {cells}",
    // Start: load what all three need.
    ".macro GSTART",
    "l32i a3, a2, 0", "l32i a4, a2, 16", "l32i a5, a2, 12", "l32i a6, a2, 28", "l32r a9, .Lspread", "movi a10, 480", "l32i a15, a2, 8", "ssai 16",
    ".endm",
    // The dither for this row in a11, and the nudged place in a12.
    ".macro GPLACE",
    "l32i a11, a2, 32", "extui a12, a5, 0, 2", "addx2 a12, a12, a12", "addx4 a11, a12, a11", "l32i a12, a11, 0", "addi a5, a5, -1", "add a12, a4, a12",
    ".endm",
    // Two pixels from a13 and a14, already rounded, into the picture; then one row up.
    ".macro GSTORE",
    "srli a13, a13, 5", "srli a14, a14, 5", "and a13, a13, a9", "and a14, a14, a9",
    "src a11, a14, a13", "src a12, a13, a14", "l32i a15, a2, 20", "src a12, a12, a12", "or a11, a11, a12",
    "s32i a11, a3, 0", "sub a3, a3, a10", "add a4, a4, a15",
    ".endm",
    // The depths, in a loop of their own.
    ".macro GDEPTH pad:vararg",
    "l32i a11, a2, 0", "l32i a12, a2, 4", "l32i a13, a2, 48", "l32i a14, a2, 52", "l32i a15, a2, 8", "add a11, a11, a12",
    "\\pad",
    "loop a15, 9f", "s32i a13, a11, 0", "sub a13, a13, a14", "sub a11, a11, a10", "9:",
    "retw",
    ".endm",

    ".p2align 2", ".global ground_near", ".type ground_near,@function", "ground_near:", "entry a1, 32",
    "GSTART", "l32i a7, a2, 36", "l32r a8, .Lgrass",
    "loop a15, 8f",
    "GPLACE",
    "l32i a15, a2, 24", "extui a13, a12, 25, 6", "extui a12, a12, 9, 6", "slli a13, a13, 6", "add a13, a13, a12", "addx2 a13, a13, a6", "l16ui a12, a13, 0",
    "add a15, a4, a15", "extui a13, a4, 22, 6", "src a14, a12, a12", "or a12, a12, a14", "extui a14, a4, 6, 6", "and a12, a12, a9",
    "slli a13, a13, 6", "add a13, a13, a14", "add a13, a13, a8", "l8ui a13, a13, 0",
    "extui a14, a15, 22, 6", "extui a15, a15, 6, 6", "slli a14, a14, 6", "add a14, a14, a15", "add a14, a14, a8", "l8ui a14, a14, 0",
    "extui a13, a13, 0, 4", "add a13, a13, a7", "l8ui a13, a13, 0", "extui a14, a14, 0, 4", "add a14, a14, a7", "l8ui a14, a14, 0",
    "l32i a15, a2, 44", "mull a13, a12, a13", "mull a14, a12, a14", "l32i a12, a11, 4", "l32i a11, a11, 8",
    "add a13, a13, a15", "add a14, a14, a15", "add a13, a13, a12", "add a14, a14, a11",
    "GSTORE", "8:",
    "GDEPTH",

    ".p2align 2", ".global ground_mid", ".type ground_mid,@function", "ground_mid:", "entry a1, 32",
    "GSTART", "l32i a7, a2, 36", "l32r a8, .Lgrass",
    "loop a15, 8f",
    "GPLACE",
    "extui a13, a12, 25, 6", "extui a12, a12, 9, 6", "slli a13, a13, 6", "add a13, a13, a12", "addx2 a13, a13, a6", "l16ui a12, a13, 0",
    "extui a13, a4, 22, 6", "extui a14, a4, 6, 6", "src a15, a12, a12", "slli a13, a13, 6", "or a12, a12, a15", "add a13, a13, a14", "add a13, a13, a8", "l8ui a13, a13, 0",
    "and a12, a12, a9", "l32i a15, a2, 44", "extui a13, a13, 0, 4", "add a13, a13, a7", "l8ui a13, a13, 0",
    "l32i a14, a11, 8", "l32i a11, a11, 4", "mull a13, a12, a13", "add a14, a14, a15", "add a11, a11, a15", "add a14, a14, a13", "add a13, a13, a11",
    "GSTORE", "8:",
    "GDEPTH",

    // The coarse map: 72 cells a side, and anything outside it reads cell 0. a7 brightness, a8 how many cells.
    ".p2align 2", ".global ground_far", ".type ground_far,@function", "ground_far:", "entry a1, 32",
    "GSTART", "l32i a7, a2, 40", "movi a8, 26", "mull a7, a7, a8", "l32r a8, .Lcells", "srli a7, a7, 5",
    "nop", "loop a15, 8f",
    "GPLACE",
    "movi a15, 0", "extui a13, a12, 25, 7", "extui a12, a12, 9, 7", "addx8 a13, a13, a13", "addx8 a13, a13, a12", "sub a14, a13, a8", "movgez a13, a15, a14", "addx2 a13, a13, a6", "l16ui a12, a13, 0",
    "l32i a15, a2, 44", "l32i a14, a11, 8", "src a13, a12, a12", "or a12, a12, a13", "l32i a11, a11, 4", "and a12, a12, a9", "mull a13, a12, a7",
    "add a14, a14, a15", "add a11, a11, a15", "add a14, a14, a13", "add a13, a13, a11",
    "GSTORE", "8:",
    "GDEPTH nop.n",
    ".purgem GSTART", ".purgem GPLACE", ".purgem GSTORE", ".purgem GDEPTH",
    ".text",
    grass = sym crate::land::GRASS, cells = const crate::land::F * crate::land::F,
);
