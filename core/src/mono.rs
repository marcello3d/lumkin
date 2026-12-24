//! Black and white for the Playdate. The scene is painted at 200 by 120 and turned into dots two across and two down;
//! text, panels and icons go on a layer of their own at the full 400 by 240, always solid.
use crate::{gfx::{H, W}, grey::Tone, math::*};
pub const PW: usize = 400; pub const PH: usize = 240; pub const STRIDE: usize = 52;
const LINE: usize = STRIDE / 4;
/// Which dots the top layer covers, which of those are white, and which rows have any: only those cost time. The leftmost dot is the
/// highest bit of the first byte, so a word read from here is turned round before use.
struct Ink { on: [[u32; LINE]; PH], white: [[u32; LINE]; PH], used: [bool; PH] }
static mut INK: Ink = Ink { on: [[0; LINE]; PH], white: [[0; LINE]; PH], used: [false; PH] };
/// How bright the land was when last seen. Bright days sit high, nights low, but never so low that shapes drown.
static mut MEAN: i32 = 110;
/// How bright the sky was when last seen: outlines are white against a dark one.
static mut SKY: i32 = 200;
/// How this frame's colours turn into brightness.
static mut TONE: Tone = Tone::NONE;
// Safety: drawing happens on one thread, one call at a time.
fn ink() -> &'static mut Ink { unsafe { &mut *core::ptr::addr_of_mut!(INK) } }
pub fn tone() -> Tone { unsafe { *core::ptr::addr_of!(TONE) } }
/// The brightness everything is pulled towards, and how strongly, times 256.
fn light_now() -> (i32, i32) { let mean = unsafe { *core::ptr::addr_of!(MEAN) }; let aim = 96 + mean.clamp(20, 120) * 2 / 3; (aim, aim * 256 / mean.max(18)) }
/// Nine shades from brightness `l`, 256 to the shade.
fn shade((aim, gain): (i32, i32), l: i32) -> i32 { (aim + ((l * gain >> 8) - aim) * 3 / 2) * 9 }
/// How far the hues that need it are moved, in 256ths of all the shades there are: water and Gale, grass, blue; and on characters green-blue, red, green, blue.
const LAND: [i32; 3] = [-58, 30, 34]; const WHO: [i32; 4] = [-84, -92, -46, 30];
/// Starts a frame: a clean top layer, and what brightness colours are painted with.
pub fn begin() {
    clear(); let l = light_now(); let step = |d: i32| (d << 17) / 3 / l.1.max(1) << 8;
    unsafe { *core::ptr::addr_of_mut!(TONE) = Tone { land: LAND.map(step), who: WHO.map(step), cap: ((232 - l.0) * 2 / 3 + l.0) * 256 / l.1 << 16 }; }
}
pub fn clear() { let i = ink(); for y in 0..PH { if i.used[y] { i.used[y] = false; i.on[y] = [0; LINE]; i.white[y] = [0; LINE]; } } }
/// Layout is in Cardputer pixels, 240 by 135; five dots here for three there.
fn mx(x: i32) -> i32 { (x * 5).div_euclid(3) }
fn my(y: i32) -> i32 { (y * 5).div_euclid(3) + 8 }
fn light(c: V3) -> bool { c.x * 0.3 + c.y * 0.59 + c.z * 0.11 > 92. }
/// Fills dots x0..x1 by y0..y1.
fn block(x0: i32, y0: i32, x1: i32, y1: i32, white: bool) {
    let (x0, x1) = (x0.clamp(0, PW as i32) as usize, x1.clamp(0, PW as i32) as usize); if x0 >= x1 { return; } let i = ink();
    let (a, b) = (x0 / 32, (x1 - 1) / 32); let (ma, mb) = ((!0u32 >> (x0 & 31)).swap_bytes(), (!0u32 << (31 - ((x1 - 1) & 31))).swap_bytes());
    for y in y0.clamp(0, PH as i32) as usize..y1.clamp(0, PH as i32) as usize { i.used[y] = true; let (on, w) = (&mut i.on[y], &mut i.white[y]); for k in a..=b {
        let mut m = !0; if k == a { m = ma; } if k == b { m &= mb; }
        on[k] |= m; if white { w[k] |= m; } else { w[k] &= !m; }
    } }
}
/// Puts a row of up to 64 dots, the leftmost in the highest bit, at x, y.
fn bits(x: i32, y: i32, m: u64, white: bool) {
    if m == 0 || y < 0 || y >= PH as i32 || x <= -64 || x >= PW as i32 { return; } let (x, m) = if x < 0 { (0, m << -x) } else { (x as usize, m) }; let (k, s) = (x / 32, x as u32 & 31); let i = ink(); let y = y as usize; i.used[y] = true;
    let part = [(m >> 32) as u32 >> s, (m >> s) as u32, if s == 0 { 0 } else { (m as u32) << (32 - s) }];
    for (n, p) in part.into_iter().enumerate() { if p != 0 && k + n < LINE { let p = p.swap_bytes(); i.on[y][k + n] |= p; if white { i.white[y][k + n] |= p; } else { i.white[y][k + n] &= !p; } } }
}
pub fn rect(x: i32, y: i32, w: i32, h: i32, c: V3) {
    let (x0, y0, x1, y1) = (mx(x), my(y), mx(x + w), my(y + h));
    // The dark slot of a bar gets a white rim, or it would vanish on a dark panel.
    if !light(c) && w >= 16 && h <= 6 { block(x0 - 2, y0 - 2, x1 + 2, y1 + 2, false); block(x0 - 1, y0 - 1, x1 + 1, y1 + 1, true); }
    block(x0, y0, x1, y1, light(c));
}
/// Solid black with a white rim and cut corners.
pub fn panel(x: i32, y: i32, w: i32, h: i32) {
    let (x0, y0, x1, y1) = (mx(x), my(y), mx(x + w), my(y + h));
    for (d, white) in [(0, false), (1, true), (3, false)] { let (x0, y0, x1, y1) = (x0 + d, y0 + d, x1 - d, y1 - d); for k in 0..4 { let cut = [4, 2, 1, 1][k as usize]; block(x0 + cut, y0 + k, x1 - cut, y0 + k + 1, white); block(x0 + cut, y1 - k - 1, x1 - cut, y1 - k, white); } block(x0, y0 + 4, x1, y1 - 4, white); }
}
/// Letters are built from two-by-two dots set a little closer together than two apart, so strokes join up and stay thick.
fn glyphs(s: &str, x: i32, y: i32, sc: i32, white: bool, grow: i32) {
    let mut room = [0; 64]; let s = button(s, &mut room);
    let (mut px, py) = (mx(x), my(y) + (sc == 1) as i32); let d = 2 * sc; let dab = !0u64 << (64 - d - 2 * grow);
    for &ch in s {
        let g = shape(ch); let mut row = 0; let mut done = 0;
        // Letter rows overlap: each row of dots is put down once, with all that falls on it.
        let mut m = [0u64; 8]; for (i, col) in g.iter().enumerate() { let q = dab >> (i as i32 * 7 * sc / 4); for (j, m) in m.iter_mut().enumerate() { if col >> j & 1 == 1 { *m |= q; } } }
        for y in 0..7 * 9 * sc / 5 + d + 2 * grow { while row < 7 && (done + 1) * 9 * sc / 5 <= y { done += 1; row += 1; } let mut o = 0; let mut j = row; while j >= 0 && y < j * 9 * sc / 5 + d + 2 * grow { o |= m[j as usize]; j -= 1; } bits(px - grow, py - grow + y, o, white); }
        px += 10 * sc;
    }
}
pub fn text_raw(s: &str, x: i32, y: i32, sc: i32, c: V3) { if sc > 1 && light(c) { glyphs(s, x, y, sc, false, 3); } glyphs(s, x, y, sc, light(c), 0); }
/// Codes 1 to 4 are the arrows of the control pad: down, left, up, right.
pub fn shape(c: u8) -> &'static [u8; 5] {
    const A: [[u8; 5]; 4] = [[0x08, 0x18, 0x3e, 0x18, 0x08], [0x08, 0x1c, 0x3e, 0x08, 0x08], [0x08, 0x0c, 0x3e, 0x0c, 0x08], [0x08, 0x08, 0x3e, 0x1c, 0x08]];
    if (1..=4).contains(&c) { &A[c as usize - 1] } else { crate::font::glyph(c) }
}
/// The direction arrow, white with a black edge: tip, right, notch, left, in dots.
pub fn arrow(p: [(f32, f32); 4]) {
    for grow in [2, 0] { for t in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
        let (top, low) = (t[0].1.min(t[1].1).min(t[2].1), t[0].1.max(t[1].1).max(t[2].1));
        for y in floor(top) as i32..floor(low) as i32 + 1 { let at = y as f32 + 0.5; let (mut l, mut r) = (1e9f32, -1e9f32);
            for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); if (a.1 <= at) != (b.1 <= at) { let x = a.0 + (b.0 - a.0) * (at - a.1) / (b.1 - a.1); l = l.min(x); r = r.max(x); } }
            if l < r { let (a, b) = (floor(l + 0.5) as i32, floor(r + 0.5) as i32); if a < b { block(a - grow, y - grow, b + grow, y + 1 + grow, grow == 0); } } }
    } }
}
/// A small picture seven across, white with a black edge.
pub fn icon(x: i32, y: i32, rows: &[u8; 7]) {
    let (x, y) = (mx(x), my(y)); for grow in [2, 0] { for (j, r) in rows.iter().enumerate() { let mut m = 0; for i in 0..7 { if r >> i & 1 == 1 { m |= !0u64 << (62 - 2 * grow) >> (i * 2); } }
        for k in 0..2 + 2 * grow { bits(x - grow, y + j as i32 * 2 - 1 - grow + k, m, grow == 0); } } }
}
/// Says the same thing with the Playdate's buttons.
/// Some lines have words of their own; in all others only the names of keys change. A name that is just a letter is left alone.
fn button<'a>(s: &'a str, room: &'a mut [u8; 64]) -> &'a [u8] {
    for (a, b) in WORDS { if *a == s { return b.as_bytes(); } } let s = s.as_bytes(); if s.len() < 4 || s.len() > 56 { return s; }
    let word = |c: u8| c.is_ascii_alphanumeric(); let (mut i, mut n) = (0, 0);
    while i < s.len() && n < 58 {
        if i == 0 || !word(s[i - 1]) { let mut j = i; while j < s.len() && word(s[j]) { j += 1; }
            let to: &[u8] = match &s[i..j] { b"E" => b"B", b"Z" => b"A", b"TAB" => b"MENU", _ => b"" }; if !to.is_empty() { room[n..n + to.len()].copy_from_slice(to); n += to.len(); i = j; continue; } }
        room[n] = s[i]; n += 1; i += 1;
    }
    &room[..n]
}
static WORDS: &[(&str, &str)] = &[
    ("press any key", "press A or B"),
    ("Hold Z to say goodbye. TAB: no", "Hold A to say goodbye. MENU: no"), ("Tap any keys to keep it warm!", "Tap buttons to keep it warm!"),
    ("OK / ENTER when done", "up/down/right, A done"), ("arrows: walk     Z: jump", "D-pad: walk      A: jump"), ("E: use   ASDFG: music", "B: use  hold B: music"),
    ("TAB: map and songs", "MENU: map, songs"), ("TAB: songs", "MENU: songs"), ("TAB: close up", "MENU: close up"), ("A favour for the Keeper: see TAB", "A favour for the Keeper: see map"), ("Help me look? Here is a map: TAB", "Help me look? Here is a map: MENU"),
    ("magic vine: hold Z to climb it", "magic vine: hold A to climb it"), ("hold Z: climb the vine!", "hold A: climb the vine!"),
    ("Find a humming stone, press E", "Find a humming stone, press B"), ("Lost sparks are hiding. See TAB", "Lost sparks are hiding. See map"),
    ("Hold Z to fly!", "Hold A to fly!"), ("Wings! Press Z twice", "Wings! Press A twice"), ("A treasure map! Press TAB", "A treasure map! See MENU"),
    ("Any key keeps it warm, like the egg!", "Buttons keep it warm, like the egg!"),
    // Notes are B with an arrow or A: 1 to 4 are down, left, up and right.
    ("The gate sings A. Hold A too!", "The gate sings \x01. Hold B + \x01"),
    ("The gate sings S. Hold S too!", "The gate sings \x02. Hold B + \x02"),
    ("The gate sings D. Hold D too!", "The gate sings \x03. Hold B + \x03"),
    ("The gate sings F. Hold F too!", "The gate sings \x04. Hold B + \x04"),
    ("The gate sings G. Hold G too!", "The gate sings A. Hold B + A"),
    ("hold A to hum, and walk in", "hold B + \x01 to hum a bit"),
    ("Play it back: keys S F", "Play it back: B + \x02 \x04"),
    ("Play it back: keys F S D", "Play it back: B + \x04 \x02 \x03"),
    ("Play it back: keys D G F A", "Play it back: B + \x03 A \x04 \x01"),
    ("Your turn, says Nib! Play S F", "Your turn, says Nib! B + \x02 \x04"),
    ("Now you, says Dumple! Play F S D", "You, says Dumple! B + \x04 \x02 \x03"),
    ("Your turn, hums Loo! Play D G F A", "Your turn, hums Loo! B + \x03 A \x04 \x01"),
    ("Hold one key and hum with me", "Hold B + \x01 and hum with me"),
    ("hold one key", "hold B + \x01"),
    ("And YOU kept it warm, key by key", "And YOU kept it warm, tap by tap"),
    ("arrows: next page", "D-pad: next page"),
    ("E: turn the crank", "turn the crank, or B"),
    ("Turn the crank: bridge down!", "Turn your crank: bridge down!"),
    ("One more. Hold any note you like", "One more. Hold B and any note"),
];
/// White letters with a black edge, readable over anything.
pub fn text(s: &str, x: i32, y: i32, sc: i32, c: V3) { glyphs(s, x, y, sc, false, 2); glyphs(s, x, y, sc, light(c), 0); }

/// Nine shades, from black to white, as 4 by 4 patterns of dots.
static SHADE: [[u8; 4]; 9] = { const B: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let mut t = [[0u8; 4]; 9]; let mut s = 0; while s < 9 { let mut y = 0; while y < 4 { let mut x = 0; while x < 4 { if (B[y][x] as usize) < s * 2 { t[s][y] |= 0x88 >> x; } x += 1; } y += 1; } s += 1; } t };
/// Shades on characters stay clear of the middle ones, which are noisy.
static FACE: [u8; 9] = [0, 1, 2, 3, 5, 7, 8, 8, 8];
/// Two dots of the upper line in the lowest bits and two of the lower in bits 8 and 9, for every brightness, for pixels in even and odd columns.
type Dots = [[u16; 128]; 2];
/// What to look up for one line of pixels: land and sky, for even and odd columns, in this order (`run` counts on it), then characters.
#[repr(C)] struct Look { land: Dots, sky: Dots, face: Dots, pat: [[u16; 9]; 2] }
/// Turns pixels into dots, four at a time, as long as they are plain land or sky: no character near and no jump in depth. Returns how many
/// fours it did, `n` at most. A jump is a depth well in front of the least of its four neighbours; two pixels are compared at once.
/// Safety: `g` and `z` point into a row that is neither the first nor the last, and `to` to two lines of `STRIDE`. Beyond the ends of the row
/// it sees the rows next to it; at worst that sends it back for a closer look.
#[inline(always)] unsafe fn run(g: *const u8, z: *const u16, to: *mut u8, n: usize, look: &Look) -> usize {
    #[cfg(target_arch = "arm")] unsafe { let left: usize; core::arch::asm!("2:",
        // Characters mark the lowest bit of every byte.
        "ldr {h}, [{g}]", "ldr {a}, [{g}, #-200]", "ldr {b}, [{g}, #200]", "ldr {c}, [{g}, #-1]", "orr {a}, {b}", "ldr {b}, [{g}, #1]", "orr {a}, {c}", "orr {b}, {h}", "orr {a}, {b}", "tst {a}, #0x01010101", "bne 5f",
        "ldr {a}, [{z}, #400]", "ldr {b}, [{z}, #404]", "orrs {c}, {a}, {b}", "beq 4f",
        "ldr {c}, [{z}, #398]", "ldr {d}, [{z}, #402]", "ldr {e}, [{z}]", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}", "ldr {d}, [{z}, #800]", "usub16 {f}, {c}, {e}", "sel {c}, {e}, {c}", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}",
        "lsr {f}, {c}, #3", "bic {f}, {f}, #0xe000e000", "add {f}, {f}, #0x005a005a", "uqadd16 {c}, {c}, {f}", "uqsub16 {a}, {a}, {c}",
        "ldr {c}, [{z}, #402]", "ldr {d}, [{z}, #406]", "ldr {e}, [{z}, #4]", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}", "ldr {d}, [{z}, #804]", "usub16 {f}, {c}, {e}", "sel {c}, {e}, {c}", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}",
        "lsr {f}, {c}, #3", "bic {f}, {f}, #0xe000e000", "add {f}, {f}, #0x005a005a", "uqadd16 {c}, {c}, {f}", "uqsub16 {b}, {b}, {c}", "orrs {a}, {b}", "bne 5f",
        // Each byte of brightness is even, just right as an offset into a table of half words.
        "mov {e}, {t}", "3:", "add {f}, {e}, #256", "uxtb {a}, {h}", "ubfx {b}, {h}, #8, #8", "ldrh {a}, [{e}, {a}]", "ubfx {c}, {h}, #16, #8", "ldrh {b}, [{f}, {b}]", "lsr {d}, {h}, #24", "ldrh {c}, [{e}, {c}]", "orr {a}, {b}, {a}, lsl #2", "ldrh {d}, [{f}, {d}]",
        "orr {c}, {d}, {c}, lsl #2", "add {g}, #4", "orr {a}, {c}, {a}, lsl #4", "add {z}, #8", "strb {a}, [{to}]", "lsr {a}, {a}, #8", "strb {a}, [{to}, #52]", "add {to}, #1", "subs {n}, #1", "bne 2b", "b 5f",
        "4:", "add {e}, {t}, #512", "b 3b", "5:",
        g = inout(reg) g => _, z = inout(reg) z.wrapping_sub(W) => _, to = inout(reg) to => _, n = inout(reg) n => left, t = in(reg) look,
        h = out(reg) _, a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _, e = out(reg) _, f = out(reg) _, options(nostack)); return n - left; }
    #[cfg(not(target_arch = "arm"))] unsafe {
        for i in 0..n {
            let (g, z) = (g.add(i * 4), z.add(i * 4)); let mut sky = true; for x in 0..4 { sky &= *z.add(x) == 0; }
            for x in 0..4 { let g = g.add(x); if (*g | *g.sub(W) | *g.add(W) | *g.sub(1) | *g.add(1)) & 1 != 0 { return i; }
                let z = z.add(x); let m = (*z.sub(1)).min(*z.add(1)).min(*z.sub(W)).min(*z.add(W)); if !sky && *z > (m >> 3).saturating_add(90).saturating_add(m) { return i; } }
            let t = if sky { &look.sky } else { &look.land }; let mut d = 0; for x in 0..4 { d = d << 2 | t[x & 1][*g.add(x) as usize >> 1]; } *to.add(i) = d as u8; *to.add(i + STRIDE) = (d >> 8) as u8;
        } n
    }
}
/// The pixels that need a closer look: characters, what is next to them, and wherever the depth jumps.
struct Fine { night: bool, seam: u32 }
impl Fine {
    /// Four pixels from `x` on, of the row that `g` and `z` point to. Safety: `up` and `dn` lead to rows of the same picture.
    #[inline(never)] unsafe fn four(&self, g: *const u8, z: *const u16, up: isize, dn: isize, x: usize, look: &Look) -> u32 { unsafe {
        let Look { land, sky, face, pat } = look; let mut d = 0; let (mut g, mut z) = (g.add(x), z.add(x)); let lt = -((x > 0) as isize); let (mut za, mut q, mut a, mut v) = (*z.offset(lt) as u32, *z as u32, *g.offset(lt) as u32, *g as u32);
        for x in x..x + 4 {
            let rt = (x + 1 < W) as isize; let (zb, b, ze, zf, e, f) = (*z.offset(rt) as u32, *g.offset(rt) as u32, *z.offset(up) as u32, *z.offset(dn) as u32, *g.offset(up) as u32, *g.offset(dn) as u32); let c = x & 1; let v7 = v as usize >> 1; let night = self.night;
            // A jump in depth is an edge only if it is one, and not a slope that is steep all the way.
            let m = za.min(zb).min(ze).min(zf); let jump = q > m + (m >> 3) + 90 && { let step = |p: u32, r: u32| { let m = p.min(r); q * 6 > m * 7 + 540 && ((p + r) as i32 - 2 * q as i32).unsigned_abs() * 9 > q }; step(za, zb) || step(ze, zf) };
            let s = if v & 1 == 0 {
                // Beside a character: its outline, unless this stands in front of it.
                if (a | b | e | f) & 1 != 0 && (a & 1 != 0 && za >= q || b & 1 != 0 && zb >= q || e & 1 != 0 && ze >= q || f & 1 != 0 && zf >= q) { pat[c][if night { 8 } else { 0 }] }
                else if jump { pat[c][if night { 7 } else { 0 }] } else if q == 0 { sky[c][v7] } else { land[c][v7] }
            } else {
                // Where two shades meet on a character, a thin line on the darker side.
                let top = v + self.seam; let over = |o: u32| o > top && o & 1 != 0;
                if night && a & b & e & f & 1 == 0 { pat[c][0] } else if over(a) || over(b) || over(e) || over(f) { pat[c][if night { 2 } else { 0 }] } else if jump { pat[c][0] } else { face[c][v7] }
            };
            d = d << 2 | s as u32; za = q; q = zb; a = v; v = b; g = g.add(1); z = z.add(1);
        } d
    } }
}
/// Turns the painted scene and its depths into dots, with outlines where something stands in front of something else.
/// Four pixels at a time: nearly all of them are plain land or sky, and only need looking up.
#[inline(never)] pub fn picture(fb: &[u16], zb: &[u16], out: &mut [u8]) {
    assert!(fb.len() >= W * H / 2 && zb.len() >= W * H && out.len() >= STRIDE * PH); let (f, z) = (fb.as_ptr() as *const u8, zb.as_ptr()); let i = ink();
    let now = light_now(); let night = unsafe { *core::ptr::addr_of!(SKY) } < 110; let seam = ((80 << 9) / 3 / now.1) as u8;
    // Tables on the stack, which is quick memory, even lines first. Between two shades they take turns in a pattern of two by two pixels.
    let mut look = [const { Look { land: [[0; 128]; 2], sky: [[0; 128]; 2], face: [[0; 128]; 2], pat: [[0; 9]; 2] } }; 2];
    for (y, k) in look.iter_mut().enumerate() { for x in 0..2 { for s in 0..9 { let q = |row: usize| (SHADE[s][row] << (x * 2) >> 6 & 3) as u16; k.pat[x][s] = q(y * 2) | q(y * 2 + 1) << 8; } } }
    for g in 0..128 { let l = g as i32 * 2 + 1; let at = |t: i32| (t >> 8).clamp(0, 8) as usize; let t = shade(now, l); let (s, f) = (at((l - 90) * 32), FACE[at(t)] as usize);
        for (y, k) in look.iter_mut().enumerate() { for x in 0..2 { let p = k.pat[x]; k.land[x][g] = p[at(t + [[-48, 16], [48, -16]][y][x])]; k.face[x][g] = p[f]; k.sky[x][g] = p[s]; } } }
    let fine = Fine { night, seam: seam as u32 }; let (mut sum, mut n, mut up_sum, mut up_n) = (0i32, 0i32, 0i32, 0i32);
    for y in 0..H { unsafe {
        let mut line = [0u8; 2 * STRIDE]; let at = y * W; let (g, z) = (f.add(at), z.add(at)); let look = &look[y & 1]; let (up, dn) = (if y > 0 { -(W as isize) } else { 0 }, if y + 1 < H { W as isize } else { 0 });
        let mut k = 0; loop {
            if up != 0 && dn != 0 { k += run(g.add(k * 4), z.add(k * 4), line.as_mut_ptr().add(k), W / 4 - k, look); if k == W / 4 { break; } }
            let d = fine.four(g, z, up, dn, k * 4, look); line[k] = d as u8; line[k + STRIDE] = (d >> 8) as u8; k += 1; if k == W / 4 { break; }
        }
        // How bright it all is, by a look here and there.
        if y & 3 == 0 { for x in 0..W / 4 { let l = (*g.add(x * 4 + 1) & 0xfe) as i32; if *z.add(x * 4 + 1) == 0 { up_sum += l; up_n += 1; } else { sum += l; n += 1; } } }
        for (r, line) in line.chunks_exact(STRIDE).enumerate() { let row = y * 2 + r; let to = out.as_mut_ptr().add(row * STRIDE); let from = line.as_ptr();
            if !i.used[row] { core::ptr::copy_nonoverlapping(from, to, PW / 8); } else { let (on, white) = (i.on[row].as_ptr() as *const u8, i.white[row].as_ptr() as *const u8); for k in 0..PW / 8 { let o = *on.add(k); *to.add(k) = *from.add(k) & !o | *white.add(k) & o; } } }
    } }
    // What is seen holds the nudges for hue as well; on the whole they brighten the land by this much.
    unsafe { if n > 0 { let mean = *core::ptr::addr_of!(MEAN); *core::ptr::addr_of_mut!(MEAN) = (mean * 7 + (sum / n - EXTRA * 171 / now.1).max(0)) / 8; } if up_n > 25 { *core::ptr::addr_of_mut!(SKY) = up_sum / up_n; } }
}
const EXTRA: i32 = 18;
