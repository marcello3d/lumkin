//! Bring-up check, without the game: colour bars, a heartbeat, an I2C scan and raw key events. Answers "B" and "R".
#![no_std]
#![no_main]
use board::{keys::{self, Keys}, lcd::{self, H, Lcd, PIXELS, W}, remote::Remote};
use core::{fmt::Write, ptr::addr_of_mut};
use esp_hal::{clock::CpuClock, main, time::{Duration, Instant}};

esp_bootloader_esp_idf::esp_app_desc!();

#[repr(align(4))]
struct Frame([u16; PIXELS]);
static mut FRAME: Frame = Frame([0; PIXELS]);

/// Top: red, green, blue, white, black, yellow, cyan, magenta. Then a grey ramp and a fine checkerboard, inside a one-pixel white border.
fn bars(px: &mut [u16; PIXELS]) {
    const BARS: [u16; 8] = [0xF800, 0x07E0, 0x001F, 0xFFFF, 0x0000, 0xFFE0, 0x07FF, 0xF81F];
    for (i, p) in px.iter_mut().enumerate() {
        let (x, y) = (i % W, i / W);
        let g = (x * 32 / W) as u16;
        *p = if x == 0 || y == 0 || x == W - 1 || y == H - 1 { 0xFFFF } else if y < 80 { BARS[x * 8 / W] } else if y < 108 { g << 11 | g << 6 | g } else if (x ^ y) & 1 == 0 { 0xFFFF } else { 0 };
    }
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::_240MHz));
    let mut usb = Remote::new(p.USB_DEVICE, p.GPIO20, p.GPIO19);
    let _ = writeln!(usb, "probe {}", env!("CARGO_PKG_VERSION"));
    usb.poll();

    let px = unsafe { &mut (*addr_of_mut!(FRAME)).0 };
    let mut panel = Lcd::new(p.SPI2, p.DMA_CH0, lcd::Pins { sck: p.GPIO36, mosi: p.GPIO35, dc: p.GPIO34, cs: p.GPIO37, rst: p.GPIO33 });
    bars(px); lcd::swap(px);
    let t = Instant::now();
    panel.frame(px);
    let _ = writeln!(usb, "panel: frame sent in {} us, {} errors", t.elapsed().as_micros(), lcd::errors());
    lcd::backlight(p.LEDC, p.GPIO38, 80);

    let mut bus = board::bus(p.I2C0, p.GPIO8, p.GPIO9);
    let _ = write!(usb, "i2c:");
    for a in 0x08..0x78u8 { if bus.write_read(a, &[0], &mut [0]).is_ok() { let _ = write!(usb, " {a:#04x}"); } }
    let _ = writeln!(usb, " (expect 0x18 codec, 0x34 keyboard, 0x68 or 0x69 imu)");
    let mut kb = Keys::new(&mut bus);
    let _ = writeln!(usb, "keyboard: {}", kb.ok);

    let (mut beat, mut n) = (Instant::now(), 0u32);
    loop {
        usb.poll();
        kb.poll(&mut bus, |e, _| {
            let _ = match keys::index(e) {
                Some(i) => writeln!(usb, "key {:3} {} {:?}", e & 0x7F, if e & 0x80 != 0 { "down" } else { "up" }, keys::plain(i) as char),
                None => writeln!(usb, "key event {e:#04x}, not a key"),
            };
        });
        if beat.elapsed() >= Duration::from_secs(1) {
            beat += Duration::from_secs(1); n += 1;
            let _ = writeln!(usb, "probe alive {n} s, keyboard {}", kb.ok);
        }
    }
}
