//! Black and white for the Playdate. The scene is painted at 200 by 120 and turned into dots two across and two down;
//! text, panels and icons go on a layer of their own at the full 400 by 240, always solid.
use crate::{gfx::{H, W}, math::*};
pub const PW: usize = 400; pub const PH: usize = 240; pub const STRIDE: usize = 52;
/// Which dots the top layer covers, and which of those are white.
struct Ink { on: [u8; STRIDE * PH], white: [u8; STRIDE * PH] }
static mut INK: Ink = Ink { on: [0; STRIDE * PH], white: [0; STRIDE * PH] };
static mut MEAN: i32 = 110;
/// How bright the sky was when last seen: outlines are white against a dark one.
static mut SKY: i32 = 200;
// Safety: drawing happens on one thread, one call at a time.
fn ink() -> &'static mut Ink { unsafe { &mut *core::ptr::addr_of_mut!(INK) } }
pub fn clear() { let i = ink(); i.on.fill(0); i.white.fill(0); unsafe { (*core::ptr::addr_of_mut!(WHO)).fill(0) } }
/// Layout is in Cardputer pixels, 240 by 135; five dots here for three there.
fn mx(x: i32) -> i32 { (x * 5).div_euclid(3) }
fn my(y: i32) -> i32 { (y * 5).div_euclid(3) + 8 }
fn light(c: V3) -> bool { c.x * 0.3 + c.y * 0.59 + c.z * 0.11 > 92. }
/// Fills dots x0..x1 by y0..y1.
fn block(x0: i32, y0: i32, x1: i32, y1: i32, white: bool) {
    let (x0, x1) = (x0.clamp(0, PW as i32) as usize, x1.clamp(0, PW as i32) as usize); if x0 >= x1 { return; } let i = ink();
    let (a, b) = (x0 / 8, (x1 - 1) / 8); let (ma, mb) = (0xffu8 >> (x0 & 7), 0xffu8 << (7 - ((x1 - 1) & 7)));
    for y in y0.clamp(0, PH as i32) as usize..y1.clamp(0, PH as i32) as usize { for k in a..=b {
        let mut m = 0xff; if k == a { m &= ma; } if k == b { m &= mb; }
        let at = y * STRIDE + k; i.on[at] |= m; if white { i.white[at] |= m; } else { i.white[at] &= !m; }
    } }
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
    for (d, white) in [(0, false), (1, true), (3, false)] { for (cut, k) in [(4, 0), (2, 1), (1, 2), (0, 4)] { block(x0 + d + cut, y0 + d + k, x1 - d - cut, y1 - d - k, white); } }
}
/// Letters are built from two-by-two dots set a little closer together than two apart, so strokes join up and stay thick.
fn glyphs(s: &str, x: i32, y: i32, sc: i32, white: bool, grow: i32) {
    let s = button(s); let use_b = s.starts_with("E: ");
    let (mut px, py) = (mx(x), my(y) + (sc == 1) as i32); let d = 2 * sc;
    for (k, ch) in s.bytes().enumerate() {
        let ch = if k == 0 && use_b { b'B' } else { ch };
        for (i, col) in shape(ch).iter().enumerate() { for j in 0..8 { if col >> j & 1 == 1 {
            let (a, b) = (px + i as i32 * 7 * sc / 4, py + j * 9 * sc / 5); block(a - grow, b - grow, a + d + grow, b + d + grow, white);
        } } }
        px += 10 * sc;
    }
}
pub fn text_raw(s: &str, x: i32, y: i32, sc: i32, c: V3) { if sc > 1 && light(c) { glyphs(s, x, y, sc, false, 3); } glyphs(s, x, y, sc, light(c), 0); }
/// Codes 1 to 4 are the arrows of the control pad: down, left, up, right.
fn shape(c: u8) -> &'static [u8; 5] {
    const A: [[u8; 5]; 4] = [[0x08, 0x18, 0x3e, 0x18, 0x08], [0x08, 0x1c, 0x3e, 0x08, 0x08], [0x08, 0x0c, 0x3e, 0x0c, 0x08], [0x08, 0x08, 0x3e, 0x1c, 0x08]];
    if (1..=4).contains(&c) { &A[c as usize - 1] } else { crate::font::glyph(c) }
}
/// The direction arrow, white with a black edge: tip, right, notch, left, in dots.
pub fn arrow(p: [(f32, f32); 4]) {
    let side = |a: (f32, f32), b: (f32, f32), x: f32, y: f32| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
    let inside = |x: i32, y: i32| { let (x, y) = (x as f32 + 0.5, y as f32 + 0.5); [(0, 1, 2), (0, 2, 3)].iter().any(|&(a, b, c)| { let (u, v, w) = (side(p[a], p[b], x, y), side(p[b], p[c], x, y), side(p[c], p[a], x, y)); u >= 0. && v >= 0. && w >= 0. || u <= 0. && v <= 0. && w <= 0. }) };
    let (cx, cy) = (p[0].0 as i32, p[0].1 as i32);
    for grow in [2, 0] { for y in cy - 26..cy + 27 { for x in cx - 26..cx + 27 { if inside(x, y) { block(x - grow, y - grow, x + 1 + grow, y + 1 + grow, grow == 0); } } } }
}
/// A small picture seven across, white with a black edge.
pub fn icon(x: i32, y: i32, rows: &[u8; 7]) {
    let (x, y) = (mx(x), my(y)); for grow in [2, 0] { for (j, r) in rows.iter().enumerate() { for i in 0..7 { if r >> i & 1 == 1 {
        let (a, b) = (x + i * 2, y + j as i32 * 2 - 1); block(a - grow, b - grow, a + 2 + grow, b + 2 + grow, grow == 0); } } } }
}
/// Says the same thing with the Playdate's buttons.
fn button(s: &str) -> &str { for (a, b) in WORDS { if *a == s { return b; } } s }
static WORDS: &[(&str, &str)] = &[
    ("press any key", "press A or B"), ("TAB: new egg", ""), ("M: sound on", "MENU: sound, new egg"), ("- = volume  M: off", "MENU: sound, new egg"),
    ("Hold Z to say goodbye. TAB: no", "Hold A to say goodbye. MENU: no"), ("Tap any keys to keep it warm!", "Tap buttons to keep it warm!"),
    ("OK / ENTER when done", "up/down/right, A done"), ("arrows: walk     Z: jump", "D-pad: walk      A: jump"), ("E: use   ASDFG: music", "B: use  hold B: music"),
    ("TAB: map and songs", "MENU: map, songs"), ("watch... (M: hear it)", "watch the notes..."), ("TAB: songs", "MENU: songs"),
    ("magic vine: hold Z to climb it", "magic vine: hold A to climb it"), ("hold Z: climb the vine!", "hold A: climb the vine!"),
    ("Find a humming stone, press E", "Find a humming stone, press B"), ("Lost sparks are hiding. See TAB", "Lost sparks are hiding. See map"),
    ("Hold Z to fly!", "Hold A to fly!"), ("Wings! Press Z twice", "Wings! Press A twice"), ("A treasure map! Press TAB", "A treasure map! See MENU"),
];
/// White letters with a black edge, readable over anything.
pub fn text(s: &str, x: i32, y: i32, sc: i32, c: V3) { glyphs(s, x, y, sc, false, 2); glyphs(s, x, y, sc, light(c), 0); }

/// Depths as they were before the characters, and the depth of every character's dot.
static mut BEFORE: [u16; W * H] = [0; W * H];
static mut WHO: [u16; W * H] = [0; W * H];
pub fn who(zb: &[u16]) { unsafe { (*core::ptr::addr_of_mut!(BEFORE)).copy_from_slice(zb) } }
pub fn who_end(zb: &[u16]) {
    let (old, who) = unsafe { (&*core::ptr::addr_of!(BEFORE), &mut *core::ptr::addr_of_mut!(WHO)) };
    for ((w, z), o) in who.iter_mut().zip(zb).zip(old) { if z != o { *w = *z; } }
}
/// Nine shades, from black to white, as 4 by 4 patterns of dots.
static SHADE: [[u8; 4]; 9] = { const B: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let mut t = [[0u8; 4]; 9]; let mut s = 0; while s < 9 { let mut y = 0; while y < 4 { let mut x = 0; while x < 4 { if (B[y][x] as usize) < s * 2 { t[s][y] |= 0x88 >> x; } x += 1; } y += 1; } s += 1; } t };
/// Turns the painted scene and its depths into dots, with outlines where something stands in front of something else.
pub fn picture(fb: &[u16], zb: &[u16], out: &mut [u8]) {
    let (fb, zb, out) = (&fb[..W * H], &zb[..W * H], &mut out[..STRIDE * PH]); let mean = unsafe { *core::ptr::addr_of!(MEAN) };
    // Bright days sit high, nights low, but never so low that shapes drown.
    let aim = 96 + mean.clamp(20, 120) * 2 / 3; let gain = aim * 256 / mean.max(18); let night = unsafe { *core::ptr::addr_of!(SKY) } < 110; let i = ink();
    let who = unsafe { &*core::ptr::addr_of!(WHO) }; let is = |k: usize| who[k] != 0 && who[k] == zb[k];
    let (mut sum, mut n) = (0i32, 1i32); let (mut up_sum, mut up_n) = (0i32, 0i32);
    for y in 0..H {
        let (mut lo, mut hi) = ([0u8; PW / 8], [0u8; PW / 8]); let (up, dn) = (if y > 0 { y - 1 } else { y }, if y + 1 < H { y + 1 } else { y });
        for x in 0..W {
            let k = y * W + x; let p = fb[k]; let z = zb[k] as i32; let (r, g, b) = ((p >> 11) as i32 * 8, (p >> 5 & 63) as i32 * 4, (p & 31) as i32 * 8);
            let l = (r * 77 + g * 151 + b * 28) >> 8;
            let near = [y * W + if x > 0 { x - 1 } else { x }, y * W + if x + 1 < W { x + 1 } else { x }, up * W + x, dn * W + x];
            let me = is(k); let ring = !me && near.iter().any(|&q| is(q) && zb[q] as i32 >= z); let rim = me && night && near.iter().any(|&q| !is(q));
            let s = if ring { if night { 8 } else { 0 } } else if rim { 0 } else if z == 0 { up_sum += l; up_n += 1; ((l - 90) / 8).clamp(0, 8) } else {
                if (x ^ y) & 3 == 0 { sum += l; n += 1; }
                let mut t = aim + ((l * gain >> 8) - aim) * 3 / 2;
                // Colours that would come out the same grey are pulled apart: water and Gale darker, grass and fur lighter.
                // On characters every colour gets a grey of its own, so that wings, scarves and coats show.
                if me { t = t.min(232); if g > r + 14 && b > r + 10 { t -= 84; } else if r > g + 68 && r > b + 44 { t -= 92; } else if g > r + 8 && g > b + 14 { t -= 46; } else if b > g + 8 { t += 30; } }
                else if b > r + 36 && g > r + 8 { t -= 58; } else if g > r + 6 && g > b + 12 { t += 30; } else if b > g + 8 { t += 34; }
                let (a, c, d, e) = (zb[y * W + if x > 0 { x - 1 } else { x }] as i32, zb[y * W + if x + 1 < W { x + 1 } else { x }] as i32, zb[up * W + x] as i32, zb[dn * W + x] as i32);
                let edge = |p: i32, q: i32| z > p.min(q) + p.min(q) / 6 + 90 && (p + q - 2 * z).abs() > z / 9;
                // Where two colours meet on a character, a thin line on the darker side.
                let seam = |q: usize| { let v = fb[q]; let (r2, g2, b2) = ((v >> 11) as i32 * 8, (v >> 5 & 63) as i32 * 4, (v & 31) as i32 * 8); is(q) && ((r - g) - (r2 - g2)).abs() + ((b - g) - (b2 - g2)).abs() > 92 && l * 256 < (r2 * 77 + g2 * 151 + b2 * 28) };
                if me && (seam(near[1]) || seam(near[3]) || seam(near[0]) || seam(near[2])) { if night { 2 } else { 0 } } else if edge(a, c) || edge(d, e) { if night && !me { 7 } else { 0 } } else if me { [0, 1, 2, 3, 5, 7, 8, 8, 8][(t * 9 >> 8).clamp(0, 8) as usize] } else { (t * 9 >> 8).clamp(0, 8) }
            } as usize;
            let sh = 6 - (x & 3) * 2; let col = x * 2 & 3; let q = |row: usize| (SHADE[s][row] << col >> 6 & 3) << sh;
            lo[x / 4] |= q(y * 2 & 3); hi[x / 4] |= q((y * 2 + 1) & 3);
        }
        for (r, line) in [&lo, &hi].into_iter().enumerate() { let at = (y * 2 + r) * STRIDE; for k in 0..PW / 8 { let on = i.on[at + k]; out[at + k] = line[k] & !on | i.white[at + k] & on; } }
    }
    unsafe { *core::ptr::addr_of_mut!(MEAN) = (mean * 7 + sum / n) / 8; if up_n > 400 { *core::ptr::addr_of_mut!(SKY) = up_sum / up_n; } }
}
