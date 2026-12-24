//! Board support for the M5Stack Cardputer ADV (ESP32-S3FN8, no PSRAM).
#![no_std]
use esp_backtrace as _;
use esp_hal::{Blocking, delay::Delay, i2c::master::{Config, Error, I2c, SoftwareTimeout}, peripherals::{GPIO8, GPIO9, I2C0}, time::{Duration, Rate}};

pub mod battery;
pub mod fetch;
pub mod imu;
pub mod keys;
pub mod lcd;
pub mod remote;
pub mod sound;
pub mod store;

/// The internal I2C bus: keyboard 0x34, codec 0x18, IMU 0x68 or 0x69.
pub type Bus = I2c<'static, Blocking>;

/// Every transaction gives up after 20 ms, so a missing or stuck chip cannot hang the game.
pub fn bus(i2c: I2C0<'static>, sda: GPIO8<'static>, scl: GPIO9<'static>) -> Bus {
    let c = Config::default().with_frequency(Rate::from_khz(400)).with_software_timeout(SoftwareTimeout::Transaction(Duration::from_millis(20)));
    I2c::new(i2c, c).unwrap().with_sda(sda).with_scl(scl)
}
pub(crate) fn put(b: &mut Bus, dev: u8, reg: u8, val: u8) -> Result<(), Error> { b.write(dev, &[reg, val]) }
pub(crate) fn get(b: &mut Bus, dev: u8, reg: u8) -> Result<u8, Error> { let mut r = [0]; b.write_read(dev, &[reg], &mut r)?; Ok(r[0]) }

/// Runs after esp-backtrace has printed a panic: leave time to read it, then start again.
#[unsafe(no_mangle)]
fn custom_halt() -> ! {
    Delay::new().delay_millis(3000);
    esp_hal::system::software_reset()
}

/// CRC-32 (IEEE), the same as Python's zlib.crc32. Start with 0 and feed the result back in.
pub fn crc32(crc: u32, data: &[u8]) -> u32 {
    const T: [u32; 16] = { let mut t = [0u32; 16]; let mut i = 0; while i < 16 { let mut c = i as u32; let mut k = 0; while k < 4 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; k += 1; } t[i] = c; i += 1; } t };
    let mut c = !crc;
    for b in data { c ^= *b as u32; c = c >> 4 ^ T[c as usize & 15]; c = c >> 4 ^ T[c as usize & 15]; }
    !c
}

unsafe extern "C" { static mut _stack_end_cpu0: u32; }
const PAINT: u32 = 0x5AFE_57AC;
fn stack_floor() -> *mut u32 { (&raw mut _stack_end_cpu0).wrapping_add(32) } // stays clear of the HAL's guard word
/// Fills the unused part of the main stack with a pattern, so [`stack_free`] can find the high-water mark.
#[inline(never)]
pub fn paint_stack() {
    let here = 0u32;
    let top = (&raw const here as usize - 1024) as *mut u32;
    let mut p = stack_floor();
    while p < top { unsafe { p.write_volatile(PAINT); p = p.add(1); } }
}
/// Bytes of main stack that have never been used since [`paint_stack`].
pub fn stack_free() -> usize {
    let mut p = stack_floor() as *const u32; let mut n = 0;
    while unsafe { p.read_volatile() } == PAINT { p = p.wrapping_add(1); n += 4; }
    n
}
