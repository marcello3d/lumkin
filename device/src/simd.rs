//! 128-bit block operations with the ESP32-S3's vector instructions (PIE, "ee.*").
//!
//! The vector registers q0..q7 belong to coprocessor 3. The compiler never uses them, and interrupts do not save them. That is
//! safe here: the interrupt entry in xtensa-lx-rt clears CPENABLE and restores it on the way out, so a handler that touched
//! them would stop with an exception and could not spoil them silently.
//! 128-bit loads and stores ignore the low four address bits, so every pointer is checked before it gets that far.
use board::lcd::{self, PIXELS};
use core::arch::asm;

/// Lets this core use floats (coprocessor 0) and vectors (coprocessor 3). Each core has its own switch.
#[inline(always)]
pub fn enable() {
    unsafe { asm!("rsr.cpenable {t}", "or {t}, {t}, {m}", "wsr.cpenable {t}", "rsync", t = out(reg) _, m = in(reg) 0b1001u32, options(nostack)) }
}

/// Swaps the two bytes of every pixel, like [`lcd::swap`]: 16 pixels at a time.
#[esp_hal::ram]
pub fn swap(px: &mut [u16; PIXELS]) {
    const STEP: usize = 160; // bytes per turn: five blocks of 32
    const { assert!(PIXELS * 2 % STEP == 0) };
    let p = px.as_mut_ptr();
    if p as usize % 16 != 0 { return lcd::swap(px); }
    enable();
    // vunzip sorts 32 bytes into low halves (q0) and high halves (q1); vzip puts them back together with the high half first.
    unsafe {
        asm!(
            "1:",
            ".rept 5",
            "ee.vld.128.ip q0, {r}, 16", "ee.vld.128.ip q1, {r}, 16",
            "ee.vunzip.8 q0, q1", "ee.vzip.8 q1, q0",
            "ee.vst.128.ip q1, {w}, 16", "ee.vst.128.ip q0, {w}, 16",
            ".endr",
            "addi {n}, {n}, -1", "bnez {n}, 1b",
            "memw", // the DMA reads this next
            r = inout(reg) p => _, w = inout(reg) p => _, n = inout(reg) PIXELS * 2 / STEP => _, options(nostack)
        )
    }
}

/// Fills `len` bytes with copies of `v`.
/// # Safety
/// `p` must be valid for `len` bytes of writes. Both must be multiples of 4.
#[allow(dead_code)] // for the core crate's clears, once it takes a fill routine
#[esp_hal::ram]
pub unsafe fn fill(p: *mut u32, len: usize, v: u32) {
    debug_assert!(p as usize % 4 == 0 && len % 4 == 0);
    unsafe {
        let (mut p, end) = (p, p.byte_add(len));
        while p < end && p as usize % 16 != 0 { p.write(v); p = p.add(1); }
        let n = (end as usize - p as usize) / 32;
        if n > 0 {
            enable();
            asm!(
                "ee.movi.32.q q0, {v}, 0", "ee.movi.32.q q0, {v}, 1", "ee.movi.32.q q0, {v}, 2", "ee.movi.32.q q0, {v}, 3",
                "1:", "ee.vst.128.ip q0, {p}, 16", "ee.vst.128.ip q0, {p}, 16", "addi {n}, {n}, -1", "bnez {n}, 1b",
                p = inout(reg) p, n = inout(reg) n => _, v = in(reg) v, options(nostack)
            );
        }
        while p < end { p.write(v); p = p.add(1); }
    }
}
