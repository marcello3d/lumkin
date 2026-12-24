//! Black and white for the Playdate. The scene is painted at 200 by 120 and turned into dots two across and two down;
//! text, panels and icons go on a layer of their own at the full 400 by 240, always solid.
use crate::{gfx::{H, W}, grey::Tone, math::*};
pub const PW: usize = 400; pub const PH: usize = 240; pub const STRIDE: usize = 52;
use crate::icons::{Icon, Pic, BARE, COIN, FAINT, GAP, PICS};
const LINE: usize = STRIDE / 4;
/// Which dots the top layer covers, which of those are white, and which rows have any: only those cost time. The leftmost dot is the
/// highest bit of the first byte, so a word read from here is turned round before use.
struct Ink { on: [[u32; LINE]; PH], white: [[u32; LINE]; PH], used: [bool; PH], /** Rows being drawn anew just now. */ open: [bool; PH] }
static mut INK: Ink = Ink { on: [[0; LINE]; PH], white: [[0; LINE]; PH], used: [false; PH], open: [false; PH] };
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
    let l = log(); if l.done { l.done = false; l.at ^= 1; } clear(); let l = light_now(); let step = |d: i32| (d << 17) / 3 / l.1.max(1) << 8;
    unsafe { *core::ptr::addr_of_mut!(TONE) = Tone { land: LAND.map(step), who: WHO.map(step), cap: ((232 - l.0) * 2 / 3 + l.0) * 256 / l.1 << 16 }; }
}
pub fn clear() { let l = log(); l.n[l.at] = 0; l.stale |= l.full; l.full = false; }
/// What is asked of the top layer is only written down, as words: from one frame to the next hardly any of it changes, and just the rows where it does are drawn again.
/// Each entry starts with its kind, its length in words and the rows it may touch.
struct Log { w: [[u32; ROOM]; 2], n: [usize; 2], /** Which of the two is this frame's. */ at: usize, /** Too much for the list: the rest is drawn at once. */ full: bool, /** What the layer shows is not what last frame's list says. */ stale: bool, done: bool }
const ROOM: usize = 1200;
static mut LOG: Log = Log { w: [[0; ROOM]; 2], n: [0; 2], at: 0, full: false, stale: true, done: false };
fn log() -> &'static mut Log { unsafe { &mut *core::ptr::addr_of_mut!(LOG) } }
const RECT: u32 = 0; const PANEL: u32 = 1; const TEXT: u32 = 2; const ARROW: u32 = 3; const ICON: u32 = 4;
fn pair(a: i32, b: i32) -> u32 { a as i16 as u16 as u32 | (b as u32) << 16 }
fn both(w: u32) -> (i32, i32) { (w as i16 as i32, w as i32 >> 16) }
/// Writes one entry down; it touches rows `y0` to `y1` at most.
#[inline(never)] fn note(kind: u32, y0: i32, y1: i32, args: &[u32]) {
    let l = log(); let (y0, y1) = (y0.clamp(0, PH as i32) as u32, y1.clamp(0, PH as i32) as u32); if y0 >= y1 { return; } let head = kind << 28 | (args.len() as u32 + 1) << 20 | y0 << 10 | y1;
    let n = l.n[l.at]; if !l.full && n + args.len() < ROOM { let w = &mut l.w[l.at][n..]; w[0] = head; for (w, a) in w[1..].iter_mut().zip(args) { *w = *a; } l.n[l.at] = n + args.len() + 1; return; }
    if !l.full { l.full = true; l.stale = true; let i = ink(); i.open = [true; PH]; wipe(); replay(); }
    draw(kind, args);
}
/// Empties the rows that are open.
fn wipe() { let i = ink(); for y in 0..PH { if i.open[y] && i.used[y] { i.used[y] = false; i.on[y] = [0; LINE]; i.white[y] = [0; LINE]; } } }
fn size(head: u32) -> usize { (head >> 20 & 255) as usize }
fn rows(head: u32) -> core::ops::Range<usize> { (head >> 10 & 1023) as usize..(head & 1023) as usize }
/// Draws all entries that touch an open row.
fn replay() { let l = log(); let i = ink(); let w = &l.w[l.at][..l.n[l.at]]; let mut k = 0; while k < w.len() { let n = size(w[k]).max(1); if i.open[rows(w[k])].contains(&true) { draw(w[k] >> 28, &w[k + 1..k + n]); } k += n; } }
/// Brings the top layer up to date.
#[inline(never)] fn settle() {
    let l = log(); if l.done { return; } l.done = true; if l.full { return; } let i = ink();
    if core::mem::take(&mut l.stale) { i.open = [true; PH]; wipe(); replay(); return; }
    let (now, was) = (&l.w[l.at][..l.n[l.at]], &l.w[l.at ^ 1][..l.n[l.at ^ 1]]); let (mut a, mut b) = (0, 0); let mut any = false;
    while a < now.len() || b < was.len() {
        let (n, m) = (if a < now.len() { size(now[a]).max(1) } else { 0 }, if b < was.len() { size(was[b]).max(1) } else { 0 });
        if now[a.min(now.len())..][..n] != was[b.min(was.len())..][..m] { if !any { any = true; i.open = [false; PH]; } if n > 0 { i.open[rows(now[a])].fill(true); } if m > 0 { i.open[rows(was[b])].fill(true); } }
        a += n; b += m;
    }
    if any { wipe(); replay(); }
}
fn draw(kind: u32, a: &[u32]) { match (kind, a) {
    (RECT, &[p, q, white]) => { let ((x0, y0), (x1, y1)) = (both(p), both(q)); let white = white != 0;
        // The dark slot of a bar gets a white rim, or it would vanish on a dark panel.
        if a[2] == 2 { block(x0 - 2, y0 - 2, x1 + 2, y1 + 2, false); block(x0 - 1, y0 - 1, x1 + 1, y1 + 1, true); }
        block(x0, y0, x1, y1, white && a[2] == 1); }
    (PANEL, &[p, q]) => { let ((x0, y0), (x1, y1)) = (both(p), both(q));
        for (d, white) in [(0, false), (1, true), (3, false)] { let (x0, y0, x1, y1) = (x0 + d, y0 + d, x1 - d, y1 - d); for k in 0..4 { let cut = [4, 2, 1, 1][k as usize]; block(x0 + cut, y0 + k, x1 - cut, y0 + k + 1, white); block(x0 + cut, y1 - k - 1, x1 - cut, y1 - k, white); } block(x0, y0 + 4, x1, y1 - 4, white); } }
    (TEXT, &[p, how, ref s @ ..]) => { let (x, y) = both(p); let mut b = [0u8; LONG]; for (b, w) in b.chunks_exact_mut(4).zip(s) { b.copy_from_slice(&w.to_le_bytes()); }
        let mut room = [0; 64]; let s = button(&b[..((how & 255) as usize).min(LONG)], &mut room); let (sc, grow, white) = ((how >> 8 & 255) as i32, (how >> 16 & 255) as i32, how >> 24 != 0); if grow > 0 { glyphs(s, x, y, sc, false, grow); } glyphs(s, x, y, sc, white, 0); }
    (ARROW, &[a, b, c, d, e, f, g, h]) => { let v = |x, y| (f32::from_bits(x), f32::from_bits(y)); needle([v(a, b), v(c, d), v(e, f), v(g, h)]) }
    (ICON, &[p, what]) => { let (x, y) = both(p); badge(x, y, &PICS[(what & 255) as usize % PICS.len()], what >> 8) }
    _ => {} } }
/// Layout is in Cardputer pixels, 240 by 135; five dots here for three there.
fn mx(x: i32) -> i32 { (x * 5).div_euclid(3) }
fn my(y: i32) -> i32 { (y * 5).div_euclid(3) + 8 }
fn light(c: V3) -> bool { c.x * 0.3 + c.y * 0.59 + c.z * 0.11 > 92. }
/// Fills dots x0..x1 by y0..y1.
fn block(x0: i32, y0: i32, x1: i32, y1: i32, white: bool) {
    let (x0, x1) = (x0.clamp(0, PW as i32) as usize, x1.clamp(0, PW as i32) as usize); if x0 >= x1 { return; } let i = ink();
    let (a, b) = (x0 / 32, (x1 - 1) / 32); let (ma, mb) = ((!0u32 >> (x0 & 31)).swap_bytes(), (!0u32 << (31 - ((x1 - 1) & 31))).swap_bytes());
    for y in y0.clamp(0, PH as i32) as usize..y1.clamp(0, PH as i32) as usize { if !i.open[y] { continue; } i.used[y] = true; let (on, w) = (&mut i.on[y], &mut i.white[y]); for k in a..=b {
        let mut m = !0; if k == a { m = ma; } if k == b { m &= mb; }
        on[k] |= m; if white { w[k] |= m; } else { w[k] &= !m; }
    } }
}
/// Puts a row of up to 64 dots, the leftmost in the highest bit, at x, y.
fn bits(x: i32, y: i32, m: u64, white: bool) {
    if m == 0 || y < 0 || y >= PH as i32 || x <= -64 || x >= PW as i32 { return; } let (x, m) = if x < 0 { (0, m << -x) } else { (x as usize, m) }; let (k, s) = (x / 32, x as u32 & 31); let i = ink(); let y = y as usize; if !i.open[y] { return; } i.used[y] = true;
    let part = [(m >> 32) as u32 >> s, (m >> s) as u32, if s == 0 { 0 } else { (m as u32) << (32 - s) }];
    for (n, p) in part.into_iter().enumerate() { if p != 0 && k + n < LINE { let p = p.swap_bytes(); i.on[y][k + n] |= p; if white { i.white[y][k + n] |= p; } else { i.white[y][k + n] &= !p; } } }
}
pub fn rect(x: i32, y: i32, w: i32, h: i32, c: V3) {
    let (x0, y0, x1, y1) = (mx(x), my(y), mx(x + w), my(y + h)); note(RECT, y0 - 2, y1 + 2, &[pair(x0, y0), pair(x1, y1), if light(c) { 1 } else if w >= 16 && h <= 6 { 2 } else { 0 }]);
}
/// Solid black with a white rim and cut corners.
pub fn panel(x: i32, y: i32, w: i32, h: i32) { let (x0, y0, x1, y1) = (mx(x), my(y), mx(x + w), my(y + h)); note(PANEL, y0.min(y1 - 8), y1.max(y0 + 8), &[pair(x0, y0), pair(x1, y1)]); }
/// Longest line of text, in letters: more than twice what fits across the screen.
const LONG: usize = 96;
/// `grow`: how thick the black edge is that comes first, if any.
fn words(s: &str, x: i32, y: i32, sc: i32, white: bool, grow: i32) {
    let (x, y) = (mx(x), my(y)); let mut a = [0u32; 2 + LONG / 4]; let s = &s.as_bytes()[..s.len().min(LONG)]; a[0] = pair(x, y); a[1] = s.len() as u32 | (sc as u32) << 8 | (grow as u32) << 16 | (white as u32) << 24;
    for (a, b) in a[2..].iter_mut().zip(s.chunks(4)) { let mut w = [0; 4]; w[..b.len()].copy_from_slice(b); *a = u32::from_le_bytes(w); }
    note(TEXT, y - 3, y + 13 * sc + 2 * sc + 5, &a[..2 + s.len().div_ceil(4)]);
}
/// Letters are built from two-by-two dots set a little closer together than two apart, so strokes join up and stay thick.
fn glyphs(s: &[u8], x: i32, y: i32, sc: i32, white: bool, grow: i32) {
    let (mut px, py) = (x, y + (sc == 1) as i32); let d = 2 * sc; let dab = !0u64 << (64 - d - 2 * grow);
    for &ch in s {
        if (1..=4).contains(&ch) { point(ch, px + (9 * sc - ARROW_W * sc) / 2, py, ARROW_W * sc, white, grow); px += 10 * sc; continue; }
        let g = shape(ch); let mut row = 0; let mut done = 0;
        // Letter rows overlap: each row of dots is put down once, with all that falls on it.
        let mut m = [0u64; 8]; for (i, col) in g.iter().enumerate() { let q = dab >> (i as i32 * 7 * sc / 4); for (j, m) in m.iter_mut().enumerate() { if col >> j & 1 == 1 { *m |= q; } } }
        for y in 0..7 * 9 * sc / 5 + d + 2 * grow { while row < 7 && (done + 1) * 9 * sc / 5 <= y { done += 1; row += 1; } let mut o = 0; let mut j = row; while j >= 0 && y < j * 9 * sc / 5 + d + 2 * grow { o |= m[j as usize]; j -= 1; } bits(px - grow, py - grow + y, o, white); }
        px += 10 * sc;
    }
}
pub fn text_raw(s: &str, x: i32, y: i32, sc: i32, c: V3) { let white = light(c); words(s, x, y, sc, white, if sc > 1 && white { 3 } else { 0 }); }
/// How wide and high an arrow of the control pad is among small letters, in dots.
const ARROW_W: i32 = 13;
/// An arrow of the control pad drawn dot by dot, `n` dots wide and high: a head as wide as it can be, half as long, on a thick stem.
fn point(c: u8, x: i32, y: i32, n: i32, white: bool, grow: i32) {
    let (mid, head, stem) = (n / 2, n / 2 + 1, n / 5);
    // From where to where it reaches in one row, both ends included.
    let row = |j: i32| -> Option<(i32, i32)> { if j < 0 || j >= n { return None; } let off = (j - mid).abs(); Some(match c {
        1 | 3 => { let j = if c == 1 { n - 1 - j } else { j }; let w = if j < head { j } else { stem }; (mid - w, mid + w) }
        _ => { let end = if off <= stem { n - 1 } else { head - 1 }; if c == 2 { (off, end) } else { (n - 1 - end, n - 1 - off) } }
    }) };
    for j in -grow..n + grow {
        let (mut a, mut b) = (n, -1); for k in j - grow..=j + grow { if let Some((l, r)) = row(k) { a = a.min(l); b = b.max(r); } } if a > b { continue; }
        bits(x + a - grow, y + j, !0u64 << (64 - (b - a + 1 + 2 * grow)).max(0), white);
    }
}
/// Codes 1 to 4 are the arrows of the control pad: down, left, up, right. Seven columns of seven, for signs out in the land.
pub fn shape(c: u8) -> &'static [u8] {
    const A: [[u8; 7]; 4] = [[0x08, 0x18, 0x3f, 0x7f, 0x3f, 0x18, 0x08], [0x08, 0x1c, 0x3e, 0x7f, 0x1c, 0x1c, 0x1c], [0x08, 0x0c, 0x7e, 0x7f, 0x7e, 0x0c, 0x08], [0x1c, 0x1c, 0x1c, 0x7f, 0x3e, 0x1c, 0x08]];
    if (1..=4).contains(&c) { &A[c as usize - 1] } else { crate::font::glyph(c) }
}
/// The direction arrow, white with a black edge: tip, right, notch, left, in dots.
pub fn arrow(p: [(f32, f32); 4]) {
    let (top, low) = p.iter().fold((1e9f32, -1e9f32), |(a, b), q| (a.min(q.1), b.max(q.1))); let b = f32::to_bits;
    note(ARROW, floor(top) as i32 - 3, floor(low) as i32 + 4, &[b(p[0].0), b(p[0].1), b(p[1].0), b(p[1].1), b(p[2].0), b(p[2].1), b(p[3].0), b(p[3].1)]);
}
fn needle(p: [(f32, f32); 4]) {
    for grow in [2, 0] { for t in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
        let (top, low) = (t[0].1.min(t[1].1).min(t[2].1), t[0].1.max(t[1].1).max(t[2].1));
        for y in floor(top) as i32..floor(low) as i32 + 1 { let at = y as f32 + 0.5; let (mut l, mut r) = (1e9f32, -1e9f32);
            for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); if (a.1 <= at) != (b.1 <= at) { let x = a.0 + (b.0 - a.0) * (at - a.1) / (b.1 - a.1); l = l.min(x); r = r.max(x); } }
            if l < r { let (a, b) = (floor(l + 0.5) as i32, floor(r + 0.5) as i32); if a < b { block(a - grow, y - grow, b + grow, y + 1 + grow, grow == 0); } } }
    } }
}
/// A small picture with its middle at x, y, see `icons.rs`.
pub fn stamp(x: i32, y: i32, i: u32, how: u32) { stamp_at(mx(x), my(y), i, how) }
fn stamp_at(x: i32, y: i32, i: u32, how: u32) { let h = if how == COIN || how == GAP { 21 } else { PICS[i as usize % PICS.len()].rows.len() as i32 / 2 + 4 }; note(ICON, y - h, y + h, &[pair(x, y), i & 255 | how << 8]); }
/// Dots from x0, y0 up to x1, y1.
fn plain_bar(x0: i32, y0: i32, x1: i32, y1: i32) { note(RECT, y0, y1, &[pair(x0, y0), pair(x1, y1), 1]); }
/// Half the width of a disc of radius `r`, in halves of a dot, at `y` dots from its middle.
fn half(r: i32, y: i32) -> i32 { let q = r * r - 4 * y * y; if q <= 0 { return -1; } let mut k = 0; while (2 * k + 2) * (2 * k + 2) <= q { k += 1; } k }
fn badge(x: i32, y: i32, p: &Pic, how: u32) {
    // A coin is a white disc with a groove, and its emblem is pressed into it; one still to be found is only a ring.
    if how == COIN || how == GAP { let row = |k: i32, y0: i32, white: bool| if k >= 0 { bits(x - k, y0, !0u64 << (63 - 2 * k), white); };
        for v in -19..20 { row(half(38, v), y + v, false); row(half(34, v), y + v, true); row(half(28, v), y + v, false); if how == COIN { row(half(26, v), y + v, true); } } if how == GAP { return; } }
    let (w, h) = (p.w as i32, p.rows.len() as i32); let (x, y) = (x - w / 2, y - h / 2);
    // First its black edge, two dots thick with the corners cut, then the white dots.
    if how != BARE && how != COIN { for v in -2..h + 2 { let mut m = 0u64; for d in -2i32..3 { let Some(r) = p.rows.get((v + d) as usize) else { continue }; let q = ((r[0] | r[1]) as u64) << 30; let wide = if d.abs() == 2 { 1 } else { 2 }; for k in -wide..=wide { m |= if k < 0 { q << -k } else { q >> k }; } } bits(x - 2, y + v, m, false); } }
    for (v, r) in p.rows.iter().enumerate() { let v = y + v as i32; let thin = if how == FAINT { if v & 1 == 0 { 0xaaaa_aaaa } else { 0x5555_5555 } } else { !0 }; bits(x, v, ((r[0] & thin) as u64) << 32, true); bits(x, v, (r[1] as u64) << 32, false); }
}
/// The five lines and the clef: large, or small for the songbook. Its lines lie on whole dots, eight or four apart.
pub fn staff(x: i32, y: i32, w: i32, large: bool) {
    let (x0, y0, x1, gap) = (mx(x), my(y), mx(x + w), if large { 8 } else { 4 }); for k in 0..5 { plain_bar(x0, y0 + k * gap, x1, y0 + k * gap + 1); }
    if large { stamp_at(x0 + 17, y0 + 18, Icon::CLEF as u32, BARE); } else { stamp_at(x0 + 9, y0 + 9, Icon::CLEFLET as u32, BARE); }
}
/// A note `step` half spaces above the lowest line: a full head when it is `lit`, a hollow one when its turn is still to come.
pub fn head(x: i32, y: i32, step: i32, large: bool, lit: bool) {
    let (cx, y0) = (mx(x), my(y)); if !large { let (cx, cy) = (cx + 4, y0 + 16 - step * 2); stamp_at(cx, cy, Icon::SMALL as u32, BARE); if step < 4 { plain_bar(cx + 2, cy - 12, cx + 3, cy); } else { plain_bar(cx - 3, cy, cx - 2, cy + 12); } return; }
    // Stems point down once a note reaches the middle line.
    let (cx, cy, t) = (cx + 8, y0 + 32 - step * 4, 1 + lit as i32); stamp_at(cx, cy, if lit { Icon::HEAD } else { Icon::HOLLOW } as u32, BARE); if step < 4 { plain_bar(cx + 6 - t, cy - 25, cx + 6, cy - 1); } else { plain_bar(cx - 5, cy + 1, cx - 5 + t, cy + 25); }
}
/// Says the same thing with the Playdate's buttons.
/// Some lines have words of their own; in all others only the names of keys change. A name that is just a letter is left alone.
pub fn button<'a>(s: &'a [u8], room: &'a mut [u8; 64]) -> &'a [u8] {
    for (a, b) in WORDS { if a.as_bytes() == s { return b.as_bytes(); } } if s.len() < 4 || s.len() > 56 { return s; }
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
    ("TAB: map and songs", "MENU: map, songs"), ("TAB: songs", "MENU: songs"), ("TAB: close up", "MENU: close up"), ("A favor for the Keeper: see TAB", "A favor for the Keeper: see map"), ("Help me look? Here is a map: TAB", "Help me look? Here is a map: MENU"),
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
    ("And YOU kept it warm, key by key,", "And YOU kept it warm, tap by tap,"),
    ("arrows: next page", "D-pad: next page"),
    ("E: turn the crank", "turn the crank, or B"),
    ("Turn the crank: bridge down!", "Turn your crank: bridge down!"),
    ("One more. Hold any note you like", "One more. Hold B and any note"),
];
/// White letters with a black edge, readable over anything.
pub fn text(s: &str, x: i32, y: i32, sc: i32, c: V3) { words(s, x, y, sc, light(c), 2); }

/// Nine shades, from black to white, as 4 by 4 patterns of dots.
static SHADE: [[u8; 4]; 9] = { const B: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let mut t = [[0u8; 4]; 9]; let mut s = 0; while s < 9 { let mut y = 0; while y < 4 { let mut x = 0; while x < 4 { if (B[y][x] as usize) < s * 2 { t[s][y] |= 0x88 >> x; } x += 1; } y += 1; } s += 1; } t };
/// Shades on characters stay clear of the middle ones, which are noisy.
static FACE: [u8; 9] = [0, 1, 2, 3, 5, 7, 8, 8, 8];
/// What to look up for one line of pixels: the shade of land, sky and characters for every brightness, and the 3 by 3 dots of every shade for
/// each of four pixels in a row: the upper line in the lowest bits, the middle one 16 bits up, the lower one in a word of its own.
struct Look { land: [[u8; 128]; 2], sky: [[u8; 128]; 2], pats: [Pat; 4], night: bool, /** Brightness and number of the pixels of land and sky that were looked at. */ sum: [(i32, i32); 2] }
type Pat = [[(u32, u32); 9]; 4];
/// Whether four pixels are plain: 0 they need a closer look, 1 land, 2 sky. A jump is a depth well in front of the least of its four neighbours.
/// Safety: `z` points into a row that is neither the first nor the last.
#[inline(always)] unsafe fn plain(z: *const u16) -> u32 {
    #[cfg(target_arch = "arm")] unsafe { let r: u32; core::arch::asm!(
        // Asking for the next row early lets memory work while this does.
        "pld [{z}, #{w4}+32]", "mov {r}, #0",
        "ldr {a}, [{z}, #{w2}]", "ldr {b}, [{z}, #{w2}+4]", "orrs {c}, {a}, {b}", "itt eq", "moveq {r}, #2", "beq 5f",
        "ldr {c}, [{z}, #{w2}-2]", "ldr {d}, [{z}, #{w2}+2]", "ldr {e}, [{z}]", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}", "ldr {d}, [{z}, #{w4}]", "usub16 {f}, {c}, {e}", "sel {c}, {e}, {c}", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}",
        "lsr {f}, {c}, #3", "bic {f}, {f}, #0xe000e000", "add {f}, {f}, #0x005a005a", "uqadd16 {c}, {c}, {f}", "uqsub16 {a}, {a}, {c}",
        "ldr {c}, [{z}, #{w2}+2]", "ldr {d}, [{z}, #{w2}+6]", "ldr {e}, [{z}, #4]", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}", "ldr {d}, [{z}, #{w4}+4]", "usub16 {f}, {c}, {e}", "sel {c}, {e}, {c}", "usub16 {f}, {c}, {d}", "sel {c}, {d}, {c}",
        "lsr {f}, {c}, #3", "bic {f}, {f}, #0xe000e000", "add {f}, {f}, #0x005a005a", "uqadd16 {c}, {c}, {f}", "uqsub16 {b}, {b}, {c}", "orrs {a}, {b}", "it eq", "moveq {r}, #1", "5:",
        z = in(reg) z.wrapping_sub(W), w2 = const W * 2, w4 = const W * 4, r = out(reg) r,
        a = out(reg) _, b = out(reg) _, c = out(reg) _, d = out(reg) _, e = out(reg) _, f = out(reg) _, options(nostack, readonly)); r }
    #[cfg(not(target_arch = "arm"))] unsafe {
        let mut sky = true; for x in 0..4 { sky &= *z.add(x) == 0; }
        for x in 0..4 { let z = z.add(x); let m = (*z.sub(1)).min(*z.add(1)).min(*z.sub(W)).min(*z.add(W)); if !sky && *z > (m >> 3).saturating_add(90).saturating_add(m) { return 0; } }
        if sky { 2 } else { 1 }
    }
}
/// A jump in depth from `q` to the least of its neighbours is an edge only if it is one, and not a slope that is steep all the way.
#[inline(always)] fn edge(q: u32, (l, r, u, d): (u32, u32, u32, u32)) -> bool {
    let m = l.min(r).min(u).min(d); q > m + (m >> 3) + 90 && { let step = |p: u32, r: u32| { let m = p.min(r); q * 5 > m * 6 + 540 && ((p + r) as i32 - 2 * q as i32).unsigned_abs() * 6 > q }; step(l, r) || step(u, d) }
}
/// The pixels that need a closer look: wherever the depth jumps. Four of them from `x` on, of the row that `g` and `z` point to. Characters are not among them, see `crisp.rs`.
/// Safety: `up` and `dn` lead to rows of the same picture.
#[inline(never)] unsafe fn fine(g: *const u8, z: *const u16, up: isize, dn: isize, x: usize, look: &Look, pat: &Pat) -> (u32, u32) { unsafe {
    // At the top and bottom of the picture one neighbour is missing, and ground that slopes away would pass for an edge: there only the sides count.
    let (above, below) = if up != 0 && dn != 0 { (up, dn) } else { (0, 0) }; let (mut g, mut z) = (g.add(x), z.add(x)); let (mut za, mut q) = (*z.offset(-((x > 0) as isize)) as u32, *z as u32); let mut d = (0, 0); let line = if look.night { 7 } else { 0 };
    for x in x..x + 4 { let v = *g as usize >> 1; let zb = *z.offset((x + 1 < W) as isize) as u32; let c = x & 1;
        let s = if q == 0 { look.sky[c][v] } else if edge(q, (za, zb, *z.offset(above) as u32, *z.offset(below) as u32)) { line } else { look.land[c][v] };
        let p = pat[x & 3][s as usize]; d = (d.0 << 3 | p.0, d.1 << 3 | p.1); za = q; q = zb; g = g.add(1); z = z.add(1); }
    d
} }
/// Rows of the land made into dots at a time. They wait on the stack, which is quick, until the characters are laid over them, and go into slow memory once, finished; more at a time means fetching the code of each step less often.
const LOT: usize = 16; type Dots = [[u32; LINE]; LOT * 3];
// They are written by address, so the last lot must end where the picture does.
const _: () = assert!(H % LOT == 0 && LOT % 4 == 0 && W % 8 == 0 && W * 3 / 8 <= STRIDE);
/// The scene itself must not be painted in the Playdate's own picture, though that is quick memory and has the room: while one frame begins, the last is still on
/// its way to the glass, and half painted ground shone through (seen 2026-12-23). Only finished dots go there.
pub fn picture(fb: &[u16], zb: &[u16], out: &mut [u8]) { settle(); develop(fb, zb, out); }
#[inline(never)] fn develop(fb: &[u16], zb: &[u16], out: &mut [u8]) {
    assert!(fb.len() >= W * H / 2 && zb.len() >= W * H && out.len() >= STRIDE * PH); let (f, z) = (fb.as_ptr() as *const u8, zb.as_ptr()); let i = ink();
    let now = light_now(); let night = unsafe { *core::ptr::addr_of!(SKY) } < 110; let seam = ((80 << 9) / 3 / now.1) as u8;
    let mut look = Look { land: [[0; 128]; 2], sky: [[0; 128]; 2], pats: [[[(0, 0); 9]; 4]; 4], night, sum: [(0, 0); 2] }; let mut face = [0; 128];
    for (y, p) in look.pats.iter_mut().enumerate() { for (k, p) in p.iter_mut().enumerate() { for (s, p) in p.iter_mut().enumerate() { let row = |r: usize| { let n = SHADE[s][y * 3 + r & 3] as u32 >> 4; (n << 8 | n << 4 | n) >> (9 - 3 * k) & 7 }; *p = (row(0) | row(1) << 16, row(2)); } } }
    for g in 0..128 { let l = g as i32 * 2 + 1; let at = |t: i32| (t >> 8).clamp(0, 8) as u8; let t = shade(now, l); face[g] = FACE[at(t) as usize]; for x in 0..2 { look.land[x][g] = at(t + [-32, 32][x]); look.sky[x][g] = at((l - 90) * 32); } }
    let mut o = core::mem::MaybeUninit::uninit(); let o = crate::crisp::Over::start(&mut o, night, seam, &face, |s, r| SHADE[s][r] >> 4); let mut dots: Dots = [[0; LINE]; LOT * 3];
    // Safety: the lengths were looked at above.
    for y in (0..H).step_by(LOT) { unsafe { land(&mut look, f, z, y, &mut dots); o.rows(y * 3..(y + LOT) * 3, dots.as_mut_ptr() as *mut u8, z); put(&dots, y * 3, out.as_mut_ptr(), i); } }
    // What is seen holds the nudges for hue as well; on the whole they brighten the land by this much.
    let [(sum, n), (up_sum, up_n)] = look.sum;
    unsafe { if n > 0 { let mean = *core::ptr::addr_of!(MEAN); *core::ptr::addr_of_mut!(MEAN) = (mean * 7 + (sum / n - EXTRA * 171 / now.1).max(0)) / 8; } if up_n > 25 { *core::ptr::addr_of_mut!(SKY) = up_sum / up_n; } }
}
/// Writes finished rows of dots from row `y` on, and the letters over them. Safety: `out` holds `STRIDE * PH` bytes.
#[inline(never)] unsafe fn put(dots: &Dots, y: usize, out: *mut u8, i: &Ink) { unsafe {
    for (r, line) in dots.iter().enumerate() { let row = y + r; let to = out.add(row * STRIDE) as *mut u32;
        if !i.used[row] { for (k, w) in line.iter().enumerate() { to.add(k).write_unaligned(*w); } } else { for (k, ((on, white), w)) in i.on[row].iter().zip(&i.white[row]).zip(line).enumerate() { to.add(k).write_unaligned(w & !on | white & on); } } }
} }
/// Turns `LOT` rows of the painted scene from `y0` on, and their depths, into dots, with outlines where something stands in front of something else.
/// Four pixels at a time: nearly all of them are plain land or sky, and only need looking up. Safety: `f` and `z` lead to whole pictures.
#[inline(never)] unsafe fn land(look: &mut Look, f: *const u8, z: *const u16, y0: usize, dots: &mut Dots) { unsafe {
    for y in y0..y0 + LOT {
        let at = y * W; let (g, z) = (f.add(at), z.add(at)); let pat = &look.pats[y & 3]; let (up, dn) = (if y > 0 { -(W as isize) } else { 0 }, if y + 1 < H { W as isize } else { 0 }); let inner = up != 0 && dn != 0; let line = dots.as_mut_ptr().add((y - y0) * 3) as *mut u8;
        let four = |k: usize| -> (u32, u32) { let what = if inner { plain(z.add(k)) } else { 0 }; if what == 0 { return fine(g, z, up, dn, k, look, pat); }
            let t = if what == 2 { &look.sky } else { &look.land }; let h = (g.add(k) as *const u32).read(); let s = |x: u32| *pat[x as usize].get_unchecked(t[(x as usize + y) & 1][(h >> (x * 8 + 1) & 127) as usize] as usize); let ((a, i), (b, j), (c, k), (d, l)) = (s(0), s(1), s(2), s(3)); (((a << 3 | b) << 3 | c) << 3 | d, ((i << 3 | j) << 3 | k) << 3 | l) };
        for k in 0..W / 8 { let (a, b) = (four(k * 8), four(k * 8 + 4)); let at = line.add(k * 3); let put = |r: usize, w: u32| { let to = at.add(r * STRIDE); *to = (w >> 16) as u8; *to.add(1) = (w >> 8) as u8; *to.add(2) = w as u8; }; put(0, (a.0 & 0xfff) << 12 | b.0 & 0xfff); put(1, a.0 >> 16 << 12 | b.0 >> 16); put(2, a.1 << 12 | b.1); }
        if y & 3 == 0 { for x in 0..W / 4 { let l = (*g.add(x * 4 + 1) & 0xfe) as i32; let s = &mut look.sum[(*z.add(x * 4 + 1) == 0) as usize]; s.0 += l; s.1 += 1; } }
    }
} }
const EXTRA: i32 = 18;
