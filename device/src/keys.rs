//! TCA8418 keyboard controller (0x34): 7 rows x 8 columns, with a 10-event queue.
use crate::{Bus, get, put};
use esp_hal::{i2c::master::Error, time::{Duration, Instant}};

const DEV: u8 = 0x34;
// Buttons, shared with the remote "K" command.
pub const UP: u32 = 1; pub const DOWN: u32 = 2; pub const LEFT: u32 = 4; pub const RIGHT: u32 = 8;
pub const JUMP: u32 = 0x10; pub const ACTION: u32 = 0x20; pub const MENU: u32 = 0x40; pub const BACK: u32 = 0x80;
pub const CAM_L: u32 = 0x100; pub const CAM_R: u32 = 0x200; pub const SHAKE: u32 = 0x400;
/// Notes a s d f g are bits 16 to 20.
pub const NOTE: u32 = 16;

// Characters by controller row and column. 0 = no character. 1 = shift.
const PLAIN: &[u8; 56] = b"`\t\0\x001q\x01\x002wa\x003esz4rdx5tfc6ygv7uhb8ijn9okm0pl,-[;.=]'/\x08\\\r ";
const SHIFT: &[u8; 56] = b"~\t\0\x00!Q\x01\x00@WA\x00#ESZ$RDX%TFC^YGV&UHB*IJN(OKM)PL<_{:>+}\"?\x08|\r ";

/// Index into the tables above for a controller event byte, if it is one of the 56 keys.
pub fn index(ev: u8) -> Option<usize> {
    let n = (ev & 0x7F).checked_sub(1)? as usize;
    (n / 10 < 7 && n % 10 < 8).then_some(n / 10 * 8 + n % 10)
}
pub fn plain(i: usize) -> u8 { PLAIN[i] }

/// `down` is what is held now, `pressed` what went down since the last [`Keys::held`].
pub struct Keys { down: u64, pressed: u64, pub ok: bool, fails: u8, retry: Instant }

impl Keys {
    pub fn new(b: &mut Bus) -> Keys {
        let mut k = Keys { down: 0, pressed: 0, ok: false, fails: 0, retry: Instant::now() };
        k.ok = init(b).is_ok();
        k
    }
    /// Drains the event queue. `event` sees each raw byte (bit 7 set = pressed) and the character it types, if any.
    pub fn poll(&mut self, b: &mut Bus, mut event: impl FnMut(u8, Option<u8>)) {
        if !self.ok {
            if self.retry.elapsed() < Duration::from_secs(2) { return; }
            self.retry = Instant::now(); self.ok = init(b).is_ok(); self.fails = 0; self.down = 0;
            return;
        }
        match self.drain(b, &mut event) {
            Ok(()) => self.fails = 0,
            Err(_) => { self.fails += 1; if self.fails > 3 { self.ok = false; self.down = 0; self.retry = Instant::now(); } }
        }
    }
    fn drain(&mut self, b: &mut Bus, event: &mut impl FnMut(u8, Option<u8>)) -> Result<(), Error> {
        if get(b, DEV, 0x03)? & 15 == 0 { return Ok(()); }
        for _ in 0..16 {
            let ev = get(b, DEV, 0x04)?;
            if ev == 0 { break; }
            if let Some(i) = index(ev) { if ev & 0x80 != 0 { self.down |= 1 << i; self.pressed |= 1 << i } else { self.down &= !(1 << i) } }
            event(ev, self.typed(ev)); // now, while `down` has shift as it was at this press
        }
        // Overflow: a release may be lost, so forget what is held rather than leave a key stuck.
        if get(b, DEV, 0x02)? & 8 != 0 { self.down = 0; }
        put(b, DEV, 0x02, 0x1F)
    }
    /// The character a press types, with shift applied: printable, 8 or 13.
    fn typed(&self, ev: u8) -> Option<u8> {
        let i = index(ev).filter(|_| ev & 0x80 != 0)?;
        let c = if self.down & 1 << 6 != 0 { SHIFT[i] } else { PLAIN[i] };
        (c == 8 || c == 13 || c >= 32).then_some(c)
    }
    /// Buttons held now, plus any pressed and let go since the last call. Call once a frame.
    pub fn held(&mut self) -> u32 {
        let on = self.down | core::mem::take(&mut self.pressed);
        let mut m = 0;
        for i in (0..56).filter(|i| on >> i & 1 == 1) {
            // Left hand, so the right can stay on the arrows: the bottom row (ctrl to V) jumps, Q W E R act.
            if i % 4 == 3 && i <= 27 { m |= JUMP; }
            m |= match PLAIN[i] {
                b'q' | b'w' | b'e' | b'r' => ACTION,
                b';' => UP, b'.' => DOWN, b',' => LEFT, b'/' => RIGHT, b' ' => JUMP, 13 => ACTION, b'\t' => MENU, b'`' => BACK, b'[' => CAM_L, b']' => CAM_R,
                c => b"asdfg".iter().position(|n| *n == c).map_or(0, |n| 1 << (NOTE + n as u32)),
            };
        }
        m
    }
}

/// M5Stack's own start-up sequence, plus the overflow interrupt.
fn init(b: &mut Bus) -> Result<(), Error> {
    for (r, v) in [(0x23, 0), (0x24, 0), (0x25, 0), (0x20, 0xFF), (0x21, 0xFF), (0x22, 0xFF), (0x26, 0), (0x27, 0), (0x28, 0), (0x1A, 0xFF), (0x1B, 0xFF), (0x1C, 0xFF), (0x1D, 0x7F), (0x1E, 0xFF)] { put(b, DEV, r, v)?; }
    for _ in 0..16 { if get(b, DEV, 0x04)? == 0 { break; } }
    for r in 0x11..=0x13 { get(b, DEV, r)?; }
    put(b, DEV, 0x02, 0x1F)?;
    put(b, DEV, 0x01, 0x2B)
}
