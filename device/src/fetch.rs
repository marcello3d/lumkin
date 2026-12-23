//! Four wires to the flash instead of two. The game is far larger than the chip's caches, so nearly every frame waits for flash;
//! this makes it wait about half as long. The chip starts in the slower mode and falls back to it at every restart. The flash
//! itself has to allow four wires (its QE bit): this board's does, from the factory, and nothing here changes it.
//! Loading ahead ("autoload") was tried on 2026-12-23 and made things slower: what it guesses gets in the way of what is needed.
use esp_hal::ram;
unsafe extern "C" {
    fn esp_rom_spiflash_config_readmode(mode: u32) -> i32;
    fn Cache_Suspend_ICache() -> u32; fn Cache_Resume_ICache(was: u32); fn Cache_Suspend_DCache() -> u32; fn Cache_Resume_DCache(was: u32);
    fn Cache_Invalidate_ICache_All(); fn Cache_Invalidate_DCache_All();
}
const QIO: u32 = 0; const DIO: u32 = 2;
/// The settings of pins 27 and 28, which are the third and fourth wire. They start out as ordinary pins.
const WIRES: [*mut u32; 2] = [0x6000_9070 as *mut u32, 0x6000_9074 as *mut u32];
/// A sum over 96 KB of the game's constant data, more than the cache holds.
#[ram] #[inline(never)] fn sum() -> u32 { let mut h = 0x811c_9dc5u32; let mut p = 0x3c00_0020 as *const u32; for _ in 0..24576 { h = (h ^ unsafe { p.read_volatile() }).wrapping_mul(0x0100_0193); p = unsafe { p.add(1) }; } h }
#[ram] #[inline(never)] fn switch(mode: u32) { unsafe {
    let (i, d) = (Cache_Suspend_ICache(), Cache_Suspend_DCache());
    if mode == QIO { WIRES[0].write_volatile(0x0700); WIRES[1].write_volatile(0x0700); }
    esp_rom_spiflash_config_readmode(mode);
    if mode != QIO { WIRES[0].write_volatile(0x1700); WIRES[1].write_volatile(0x1700); }
    Cache_Invalidate_ICache_All(); Cache_Invalidate_DCache_All(); Cache_Resume_DCache(d); Cache_Resume_ICache(i);
} }
/// Only before the other core runs. Says whether the quick mode is on; if the flash reads differently that way, it goes back.
#[ram] #[inline(never)] pub fn quick() -> bool {
    esp_hal::xtensa_lx::interrupt::free(|| { let was = sum(); switch(QIO); if sum() == was && sum() == was { true } else { switch(DIO); false } })
}
