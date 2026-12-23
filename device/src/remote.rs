//! Remote control over the built-in USB-Serial-JTAG port. One line per command:
//!   K <hex> <ms>  hold buttons (bits in keys.rs) for a time; "K 0 0" lets go
//!   C <text>      type characters, one a frame. "C \r" is enter, "C \x08" is delete
//!   S             screenshot: "SHOT 64800\n", RGB565 little-endian rows, then crc32 (little-endian) of those bytes
//!   T             statistics
//!   B             restart into the ROM download mode, then flash with flash.sh
//!   R             restart
//! S and T are answered one a frame, in order. A screenshot that fails part-way is followed by "shot aborted", so check the crc.
//! Output waits in a queue and is dropped when that is full, so nothing here waits for a host.
use core::fmt::{self, Write};
use esp_hal::{Blocking, peripherals::*, system::software_reset, time::{Duration, Instant}};
use esp_hal::usb::usb_serial_jtag::{Config, TxConfig, UsbSerialJtag, UsbSerialJtagRx, UsbSerialJtagTx};

const Q: usize = 2048;
#[derive(PartialEq, Clone, Copy)]
pub enum Cmd { None, Shot, Stats, Log }

pub struct Remote {
    rx: UsbSerialJtagRx<'static, Blocking>, tx: UsbSerialJtagTx<'static, Blocking>,
    q: [u8; Q], head: usize, len: usize,
    input: [u8; 64], at: usize, end: usize,
    line: [u8; 48], n: usize,
    held: u32, until: Instant, pressed: u32,
    chars: [u8; 48], typed: usize, count: usize, gap: bool,
}
/// Appends to the queue. Text that does not fit is lost.
impl Write for Remote {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() { if self.len < Q { self.q[(self.head + self.len) % Q] = b; self.len += 1; } }
        Ok(())
    }
}
impl Remote {
    pub fn new(usb: USB_DEVICE<'static>, dp: GPIO20<'static>, dm: GPIO19<'static>) -> Remote {
        // Zero timeout: a write with no room returns at once. It still nudges a packet the boot ROM left behind.
        let c = Config::default().with_tx(TxConfig::default().with_timeout(Duration::from_micros(0)));
        let (rx, tx) = UsbSerialJtag::new(usb, dp, dm, c).unwrap().split();
        Remote { rx, tx, q: [0; Q], head: 0, len: 0, input: [0; 64], at: 0, end: 0, line: [0; 48], n: 0, held: 0, until: Instant::now(), pressed: 0, chars: [0; 48], typed: 0, count: 0, gap: false }
    }
    fn pump(&mut self) {
        while self.len > 0 {
            let end = (self.head + self.len).min(Q);
            let Ok(n) = self.tx.write(&self.q[self.head..end]) else { return };
            self.head = (self.head + n) % Q; self.len -= n;
        }
        self.tx.try_flush();
    }
    /// Call once a frame. Moves queued output and reads commands, up to the first that needs an answer from the main loop.
    /// The rest waits for the next call.
    pub fn poll(&mut self) -> Cmd {
        self.pump();
        for _ in 0..256 {
            if self.at == self.end {
                self.at = 0; self.end = self.rx.read_buffered(&mut self.input).unwrap_or(0);
                if self.end == 0 { break; }
            }
            let c = self.input[self.at];
            self.at += 1;
            if c != b'\n' { if self.n < self.line.len() { self.line[self.n] = c; self.n += 1; } continue; }
            let (l, mut n) = (self.line, self.n);
            self.n = 0;
            if n > 1 && l[n - 1] == b'\r' && n != 3 { n -= 1; }
            let c = self.command(&l[..n]);
            if c != Cmd::None { return c; }
        }
        Cmd::None
    }
    fn command(&mut self, l: &[u8]) -> Cmd {
        match l {
            b"S" => return Cmd::Shot,
            b"T" => return Cmd::Stats,
            b"L" => return Cmd::Log,
            b"R" => { let _ = writeln!(self, "restarting"); self.drain(200); software_reset() }
            b"B" => { let _ = writeln!(self, "restarting into download mode"); self.drain(200); download_mode() }
            [b'C', b' ', text @ ..] => for &c in text {
                if self.count < self.chars.len() { let i = (self.typed + self.count) % self.chars.len(); self.chars[i] = c; self.count += 1; }
            },
            [b'K', b' ', rest @ ..] => {
                let mut w = rest.split(|c| *c == b' ').filter(|w| !w.is_empty()).map(|w| core::str::from_utf8(w).unwrap_or(""));
                match (w.next().map(|w| u32::from_str_radix(w, 16)), w.next().map(|w| w.parse::<u32>())) {
                    (Some(Ok(m)), Some(Ok(ms))) => { self.held = m; self.until = Instant::now() + Duration::from_millis(ms.min(60_000) as u64); self.pressed |= m; }
                    _ => { let _ = writeln!(self, "? K <hex> <ms>"); }
                }
            }
            b"" => {}
            _ => { let _ = writeln!(self, "? commands: K C S T L B R"); }
        }
        Cmd::None
    }
    /// Buttons held by "K". Even the shortest press lasts one frame, also when its release came in the same frame.
    pub fn held(&mut self) -> u32 {
        if Instant::now() >= self.until { self.held = 0; }
        self.held | core::mem::take(&mut self.pressed)
    }
    /// Queues a character, from "C" or from the keyboard.
    pub fn push_char(&mut self, c: u8) { self.command(&[b'C', b' ', c]); }
    /// The next typed character, or 0. A blank frame follows each one, so doubled letters count twice.
    pub fn next_char(&mut self) -> u8 {
        self.gap = !self.gap && self.count > 0;
        if !self.gap { return 0; }
        let c = self.chars[self.typed];
        self.typed = (self.typed + 1) % self.chars.len(); self.count -= 1;
        c
    }
    fn drain(&mut self, ms: u64) -> bool {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) { self.pump(); if self.len == 0 && self.tx.try_flush() { return true; } }
        false
    }
    fn send(&mut self, mut b: &[u8]) -> bool {
        let mut t = Instant::now();
        while !b.is_empty() {
            match self.tx.write(b) { Ok(n) => { b = &b[n..]; t = Instant::now(); } Err(_) => if t.elapsed() > Duration::from_millis(100) { return false; } }
        }
        true
    }
    /// Streams a byte-swapped framebuffer. `tick` runs every few packets, to keep the sound going. Gives up, and returns false, if the host stops reading for 100 ms.
    pub fn shot(&mut self, px: &[u16], mut tick: impl FnMut()) -> bool {
        if !self.drain(200) { return false; }
        let _ = writeln!(self, "SHOT {}", px.len() * 2);
        if !self.drain(200) { self.len = 0; return false; } // a header must not go out later with no pixels behind it
        let mut crc = 0;
        for (i, c) in px.chunks(32).enumerate() {
            let mut b = [0u8; 64];
            for (o, p) in b.chunks_exact_mut(2).zip(c) { o.copy_from_slice(&p.to_be_bytes()); } // undoes the swap
            let b = &b[..c.len() * 2];
            crc = crate::crc32(crc, b);
            if !self.send(b) { return false; }
            if i % 64 == 0 { tick(); }
        }
        let ok = self.send(&crc.to_le_bytes());
        self.drain(200);
        ok
    }
}
/// Restarts into the ROM loader with USB-Serial-JTAG still up. The flag survives a plain reset, and espflash 4.7.0 does not
/// clear it, so after `espflash` the board comes back to the loader. `esptool` clears it before its hard reset: flash with
/// flash.sh, or get a stuck board out with any esptool command, such as `esptool --chip esp32s3 flash-id`. Cutting the power works too.
fn download_mode() -> ! {
    LPWR::regs().option1().modify(|_, w| w.force_download_boot().set_bit());
    software_reset()
}
