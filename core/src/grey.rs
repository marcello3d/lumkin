//! Painting for the Playdate. A pixel is one byte: brightness in the upper seven bits, and in the lowest one whether it belongs to a
//! character, for the outlines. The bytes lie at the start of the 16-bit picture that is handed in; depths are the same as in colour.
use crate::{gfx::{Sv, ADD, DARK, H, W}, math::*};

/// Colours that would come out the same grey are pulled apart: water and Gale darker, grass and fur lighter. On characters every
/// colour gets a grey of its own, so that wings, scarves and coats show. How much that is depends on the light, see `mono::begin`.
#[derive(Clone, Copy)] pub struct Tone { pub land: [i32; 3], pub who: [i32; 4], pub cap: i32 }
/// Brightness of a colour as it is, times 65536.
#[inline] pub fn plain(c: V3) -> i32 { let f = |v: f32| (v as i32).clamp(0, 255); (f(c.x) * 77 + f(c.y) * 151 + f(c.z) * 28) << 8 }
impl Tone {
    pub const NONE: Tone = Tone { land: [0; 3], who: [0; 4], cap: 255 << 16 };
    /// The brightness a colour is painted with, times 65536; never quite 0 or 255, so that stepping along a triangle has room for rounding.
    #[inline(never)] pub fn of(&self, c: &V3, who: bool) -> i32 {
        let f = |v: f32| (v as i32).clamp(0, 255); let (r, g, b) = (f(c.x), f(c.y), f(c.z)); let l = (r * 77 + g * 151 + b * 28) << 8;
        let l = if who { l.min(self.cap) + if g > r + 14 && b > r + 10 { self.who[0] } else if r > g + 68 && r > b + 44 { self.who[1] } else if g > r + 8 && g > b + 14 { self.who[2] } else if b > g + 8 { self.who[3] } else { 0 } }
            else { l + if b > r + 36 && g > r + 8 { self.land[0] } else if g > r + 6 && g > b + 12 { self.land[1] } else if b > g + 8 { self.land[2] } else { 0 } };
        l.clamp(1 << 16, 253 << 16)
    }
    /// The same for the ground, whose colours are worked out one cell at a time: here each nudge comes in little by little, or cells of nearly
    /// the same hue would fall on either side of the line and show as patches, worst at night, when hues lie close together.
    pub fn soft(&self, c: &V3) -> i32 {
        let f = |v: f32| (v as i32).clamp(0, 255); let (r, g, b) = (f(c.x), f(c.y), f(c.z)); let by = |d: i32| (d + 8).clamp(0, 16); let part = |k: i32, n: i32| (k >> 4) * n;
        let wet = by(b - r - 36).min(by(g - r - 8)); let rest = part(self.land[1], by(g - r - 6).min(by(g - b - 12))) + part(self.land[2], by(b - g - 8));
        ((r * 77 + g * 151 + b * 28 << 8) + part(self.land[0], wet) + part(rest, 16 - wet)).clamp(1 << 16, 253 << 16)
    }
}
/// Where to paint. `who` is 1 between `who()` and `who_end()`.
pub struct Paint { pub fb: *mut u8, pub zb: *mut u16, pub who: u32, pub tone: Tone,
    /// Nothing but sky so far, so depths need not be asked for.
    pub bare: bool,
    /// The size of the picture, and whether it is the sharp layer of the characters, see `crisp.rs`.
    pub w: usize, pub h: usize, pub fine: bool }
/// The sky of this frame, for the few places where it shows further down than last time, see `Paint::sky`; and the rows down to which it was painted, and seen.
struct Sky { fb: *mut u8, zb: *mut u16, up: f32, step: f32, z: i32, h: i32, a: i32, to: i32, low: i32, deep: i32 }
static mut SKY: Sky = Sky { fb: core::ptr::null_mut(), zb: core::ptr::null_mut(), up: 0., step: 0., z: 0, h: 0, a: 0, to: H as i32, low: H as i32, deep: H as i32 };
impl Sky {
    /// Two rows of four pixels: shades are eight apart, and a pattern of four pixels leads from one to the next.
    fn row(&self, y: i32) -> u32 {
        let mix = |a: i32, b: i32, t: f32| a + ((b - a) as f32 * t) as i32; let e = self.up + self.step * (H as f32 * 0.5 - y as f32);
        let l = if e > 0.0 { let t = clamp(e * 1.9, 0., 1.); mix(self.h, self.z, t * (2.0 - t)) } else { mix(self.h, self.a, clamp(-e * 2.2, 0., 1.)) } >> 16;
        let d = [[0, 4], [6, 2]][y as usize & 1]; let p = ((l + d[0]).min(254) & 0xfe | ((l + d[1]).min(254) & 0xfe) << 8) as u32; p | p << 16
    }
}
/// The painter of the ground says that sky shows in pixels 2p and 2p + 1 of rows `y0` to `y1`. Nearly always it is there already, and nothing is left to do.
/// Safety: drawing happens on one thread, one call at a time, and `sky` has set the pointers; until then there is no row to paint.
#[inline(always)] pub unsafe fn gap(p: usize, y0: i32, y1: i32) { unsafe { let s = core::ptr::addr_of_mut!(SKY); if y1 > (*s).low { deeper(&mut *s, p, y0, y1); } } }
/// Remembers how far down the sky was seen, and paints what is missing. `low` stops at `to`, so whatever reaches further comes by here each time.
#[cold] #[inline(never)] unsafe fn deeper(s: &mut Sky, p: usize, y0: i32, y1: i32) {
    s.low = y1.min(s.to); s.deep = s.deep.max(y1);
    for y in y0.max(s.to)..y1.min(H as i32) { let c = s.row(y); let k = y as usize * W + p.min(W / 2 - 1) * 2; unsafe { *(s.fb.add(k) as *mut u16) = c as u16; *(s.zb.add(k) as *mut u32) = 0; } }
}
/// Whether sky showed further down than it was painted. `gap` knows nothing of clouds, stars and the moon, which would blink there, so sky and ground are then to be
/// painted once more; the next `sky` paints every row, and this cannot be true twice in a row. Safety: as for `gap`.
pub unsafe fn missed() -> bool { let s = unsafe { &mut *core::ptr::addr_of_mut!(SKY) }; let m = s.deep > s.to; if m { s.deep = H as i32; } m }
/// One row of an opaque triangle: depth `w` in 18.14, brightness `v` in 8.16. Safety: `n` pixels, at least one, from `f` and `z` on are ours.
#[inline(always)] unsafe fn span(f: *mut u8, z: *mut u16, n: usize, w: u32, dw: u32, v: u32, dv: u32, who: u32) {
    #[cfg(target_arch = "arm")] unsafe { core::arch::asm!(
        "2:", "ldrh {o}, [{z}], #2", "lsr {t}, {w}, #14", "add {w}, {dw}", "cmp {t}, {o}", "ubfx {o}, {v}, #17, #7", "add {v}, {dv}",
        "itt hs", "strhhs {t}, [{z}, #-2]", "orrhs {o}, {who}, {o}, lsl #1", "it hs", "strbhs {o}, [{f}]", "add {f}, #1", "subs {n}, #1", "bne 2b",
        f = inout(reg) f => _, z = inout(reg) z => _, n = inout(reg) n => _, w = inout(reg) w => _, v = inout(reg) v => _, dw = in(reg) dw, dv = in(reg) dv, who = in(reg) who, t = out(reg) _, o = out(reg) _, options(nostack)); }
    #[cfg(not(target_arch = "arm"))] { let (mut w, mut v) = (w, v); for i in 0..n { unsafe { let t = (w >> 14) as u16; if t >= *z.add(i) { *z.add(i) = t; *f.add(i) = (v >> 16 & 0xfe | who) as u8; } } w = w.wrapping_add(dw); v = v.wrapping_add(dv); } }
}
/// The Playdate divides well, so there is no need for `recip` here.
#[inline(always)] fn div(a: f32, b: f32) -> f32 { a / b }
/// What one row of a triangle needs.
struct Row { x: usize, n: usize, w: u32, dw: u32, v: i32, dv: i32 }
impl Row {
    /// Rounding on thin triangles can overshoot; this pulls both ends back into range.
    #[cold] #[inline(never)] fn mend(&mut self, we: i32, ve: i32) {
        let m = (self.n as i32 - 1).max(1); let v = self.v.clamp(0, 0xffffff); self.dv = (ve.clamp(0, 0xffffff) - v) / m; self.v = v;
        let w = (self.w as i32).max(0); self.dw = ((we.max(0) - w) / m) as u32; self.w = w as u32;
    }
}
impl Paint {
    /// Brightness of the corners of a see-through triangle: what it adds or, from its red alone, how much it takes away.
    #[inline(never)] fn thin(&self, kind: u8, c: &V3) -> i32 { if kind == DARK { (c.x.min(255.0) * 65536.0) as i32 } else if kind == ADD { plain(*c) } else { self.tone.of(c, self.who != 0) } }
    /// One triangle; `area` is twice its size, below zero when it faces us. Everything is planned in floats and stepped in whole numbers.
    /// Kept short: with its caller it should fit the 4 KB of code that the chip holds close by.
    /// Safety, for this and all others here: both buffers hold W * H pixels.
    #[inline(never)] pub unsafe fn tri(&self, mode: u8, a: &Sv, b: &Sv, c: &Sv, area: f32) {
        // Corners in 1/65536 pixels, half a pixel on: their whole parts name the first pixel whose middle lies past them.
        let f = |v: f32| (v * 65536.0 + 32768.0) as i32; let (xa, xb, xc) = (f(a.x), f(b.x), f(c.x)); let (x0, x1) = (xa.min(xb).min(xc), xa.max(xb).max(xc));
        // Very many are so small, or so thin, that no pixel's middle lies in them.
        let (l, r) = ((x0 >> 16).max(0), (x1 >> 16).min(self.w as i32)); if l >= r { return; }
        let (mut p, mut q, mut r) = (a, b, c); if p.y > q.y { core::mem::swap(&mut p, &mut q); } if q.y > r.y { core::mem::swap(&mut q, &mut r); } if p.y > q.y { core::mem::swap(&mut p, &mut q); }
        let (yp, yr) = (f(p.y), f(r.y)); let mut y = (yp >> 16).max(0); let y1 = (yr >> 16).min(self.h as i32); if y >= y1 { return; }
        const FAR: i32 = 8000 << 16; if x0 < -FAR || yp < -FAR || x1 > FAR || yr > FAR { return; }
        let kind = if mode & 8 == 0 { mode } else { 0 };
        let hue = |s: &Sv| if kind == 0 { self.tone.of(&s.c, self.who != 0) } else { self.thin(kind, &s.c) }; let (ga, gb, gc) = (hue(a), hue(b), hue(c));
        // Small ones get one brightness and one depth.
        let mut n = [[(a.w + b.w + c.w) * 5461.0, 0.0, 0.0], [(ga + gb + gc) as f32 * 0.333, 0.0, 0.0]]; let mut grain = None; let (ix, iy) = (xa >> 16, f(a.y) >> 16);
        if abs(area) >= 14.0 {
            let ia = div(1.0, area); let (e1y, e2y, e1x, e2x) = ((b.y - a.y) * ia, (c.y - a.y) * ia, (b.x - a.x) * ia, (c.x - a.x) * ia); let (fx, fy) = (ix as f32 + 0.5 - a.x, iy as f32 + 0.5 - a.y);
            for (n, (a, b, c)) in n.iter_mut().zip([(a.w * 16384.0, b.w * 16384.0, c.w * 16384.0), (ga as f32, gb as f32, gc as f32)]) { let (p, q) = (b - a, c - a); let (gx, gy) = (p * e2y - q * e1y, q * e1x - p * e2x); *n = [a + fx * gx + fy * gy, gx, gy]; }
            if mode & 8 != 0 && r.w.max(p.w).max(q.w) >= 950.0 { grain = Grain::new(mode, a, b, c, area); }
        }
        // From the middle of the pixel nearest to `a`, back to the start of the first row. Sums may wrap; what counts comes out right.
        let start = |n: &[f32; 3]| { let (gx, gy) = (n[1] as i32, n[2] as i32); ((n[0] as i32).wrapping_sub(gx.wrapping_mul(ix)).wrapping_add(gy.wrapping_mul(y - iy)), gx, gy) };
        let ((mut w, wx, wy), (mut v, vx, vy)) = (start(&n[0]), start(&n[1]));
        // Where a side crosses the middle of row `y`, and its step from row to row; only asked for sides that cross one.
        let edge = |s: &Sv, t: &Sv, y: i32| { let m = div(t.x - s.x, t.y - s.y); (f(s.x + (y as f32 + 0.5 - s.y) * m), (m * 65536.0) as i32) };
        let ym = (f(q.y) >> 16).clamp(y, y1); let (mut lx, ld) = edge(p, r, y); let mut sx = 0; let mut sd = 0; let mut turn = if y < ym { (sx, sd) = edge(p, q, y); ym } else { y };
        loop {
            if y == turn { (sx, sd) = edge(q, r, y); turn = -1; }
            let (l, e) = if lx < sx { (lx >> 16, sx >> 16) } else { (sx >> 16, lx >> 16) }; lx = lx.wrapping_add(ld); sx = sx.wrapping_add(sd);
            let (mut x0, mut x1) = (l.max(0), e.min(self.w as i32)); if self.fine { if kind == 0 { if x0 < x1 { crate::crisp::touch(y as usize, x0 as usize, x1 as usize); } } else { let s = crate::crisp::span(y as usize); x0 = x0.max(s.0); x1 = x1.min(s.1); } } let n = x1 - x0;
            if n > 0 {
                let mut row = Row { x: x0 as usize, n: n as usize, w: w.wrapping_add(wx.wrapping_mul(x0)) as u32, dw: wx as u32, v: v.wrapping_add(vx.wrapping_mul(x0)), dv: vx };
                let (we, ve) = ((row.w as i32).wrapping_add(wx.wrapping_mul(n - 1)), row.v.wrapping_add(vx.wrapping_mul(n - 1)));
                if (row.v | ve) as u32 >> 24 != 0 || (row.w as i32 | we) < 0 { row.mend(we, ve); }
                let at = y as usize * self.w + row.x; debug_assert!(at + row.n <= self.w * self.h);
                unsafe { if kind == 0 && grain.is_none() { span(self.fb.add(at), self.zb.add(at), row.n, row.w, row.dw, row.v as u32, row.dv as u32, self.who); } else if let Some(g) = &grain { g.row(self, &row, y as usize); } else { self.glaze(kind, &row, y as usize); } }
            }
            w = w.wrapping_add(wy); v = v.wrapping_add(vy); y += 1; if y >= y1 { return; }
        }
    }
    /// A see-through row: light added, light taken away, or three parts new to one part old. What is under it stays who it was.
    #[inline(never)] unsafe fn glaze(&self, kind: u8, r: &Row, y: usize) { unsafe {
        let at = y * self.w + r.x; let (f, z) = (self.fb.add(at), self.zb.add(at)); let (mut w, mut v) = (r.w, r.v);
        for i in 0..r.n {
            if w >> 14 >= *z.add(i) as u32 { let o = *f.add(i) as i32; let s = v >> 16; let l = o & 0xfe; let odd = (r.x + i ^ y) as i32 & 1;
                let l = if kind == ADD { l + s + odd } else if kind == DARK { l * (256 - s) >> 8 } else { l + 3 * s >> 2 }; *f.add(i) = (l.clamp(0, 255) & 0xfe | o & 1) as u8; }
            w = w.wrapping_add(r.dw); v = v.wrapping_add(r.dv);
        }
    } }
    /// Discs: `soft` 0 is solid, 1 adds light that fades to the rim, 2 is a puff of mist, 3 is solid and hides what lies behind.
    #[inline(never)] pub unsafe fn disc(&self, cx: f32, cy: f32, r: f32, c: V3, soft: u8, w: u16) {
        let (y0, y1) = (clamp(cy - r, 0., self.h as f32) as usize, clamp(cy + r + 1., 0., self.h as f32) as usize); if y0 >= y1 || cx + r < 0. || cx - r > self.w as f32 { return; }
        let ir = div(1.0, r * r); let l = if soft == 3 { self.tone.of(&c, self.who != 0) } else { plain(c) } >> 16; let new = (l & 0xfe | self.who as i32) as u8;
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - cy; let half = sqrt(r * r - dy * dy); let (mut x0, mut x1) = (clamp(cx - half + 0.5, 0., self.w as f32) as usize, clamp(cx + half + 0.5, 0., self.w as f32) as usize); if self.fine && soft < 3 { let s = crate::crisp::span(y); x0 = x0.max(s.0 as usize); x1 = x1.min(s.1 as usize); } if x0 >= x1 { continue; } if self.fine && soft == 3 { crate::crisp::touch(y, x0, x1); }
            let n = x1 - x0; let (f, z) = unsafe { (self.fb.add(y * self.w + x0), self.zb.add(y * self.w + x0)) };
            if soft == 3 { for i in 0..n { unsafe { if *z.add(i) <= w { *z.add(i) = w; *f.add(i) = new; } } } continue; }
            if soft == 0 { for i in 0..n { unsafe { if self.bare || *z.add(i) <= w { let p = f.add(i); *p = *p & 1 | new & 0xfe; } } } continue; }
            unsafe { self.haze(x0 & !1, x1 + 1 & !1, y, dy, cx, ir, l, soft == 2, w); }
        }
    }
    /// One row of a glow or a puff of mist, two pixels at a time. Strength falls with squared distance; it is stepped with two additions.
    #[inline(never)] unsafe fn haze(&self, x0: usize, x1: usize, y: usize, dy: f32, cx: f32, ir: f32, l: i32, mist: bool, w: u16) { unsafe {
        let dx = x0 as f32 + 1.0 - cx; let ir = ir * 65536.0; let mut k = (65536.0 - (dx * dx + dy * dy) * ir) as i32; let mut dk = (-(4.0 * dx + 4.0) * ir) as i32; let ddk = (-8.0 * ir) as i32;
        // The two pixels are kept 16 bits apart in one word, and so are the pattern that hides the steps and the brightness.
        let two = (l as u32 & 0xfe) * 0x1_0001; let nudge = [0x100 << 16 | 0, 0x80 << 16 | 0x180][y & 1]; let mut p = self.fb.add(y * self.w + x0) as *mut u16; let end = self.fb.add(y * self.w + x1) as *mut u16; let mut z = self.zb.add(y * self.w + x0); let bare = self.bare;
        while p != end {
            if k > 0 { let q = ((k >> 8) * (k >> 8) >> 8) as u32; let o = *p as u32; let u = o & 0xfe | (o & 0xfe00) << 8;
                let v = if mist { let q = q * 3 >> 2; u * (256 - q) + two * q + nudge >> 8 & 0x00fe_00fe } else { let v = u + ((two * q + nudge) >> 8 & 0x00fe_00fe); let over = v & 0x0100_0100; (v | over - (over >> 8)) & 0x00fe_00fe };
                let new = v & 0xfe | v >> 8 & 0xfe00 | o & 0x0101; let mut show = 0xffff; if !bare { if *z > w { show = 0xff00; } if *z.add(1) > w { show &= 0x00ff; } }
                *p = (o ^ (o ^ new) & show) as u16; }
            k += dk; dk += ddk; p = p.add(1); z = z.add(2);
        }
    } }
    pub unsafe fn dot(&self, x: i32, y: i32, size: i32, w: u16, c: V3) {
        let l = (plain(c) >> 16) as u8 & 0xfe; for j in y.max(0)..(y + size).min(self.h as i32) { for i in x.max(0)..(x + size).min(self.w as i32) { let k = j as usize * self.w + i as usize; unsafe { if *self.zb.add(k) <= w { let p = self.fb.add(k); *p = *p & 1 | l; } } } }
    }
    /// The sky's shades from top to bottom, and depths cleared. `land`: the ground comes next, and covers the lower part of all this for good. Then only as many
    /// rows are painted as showed any sky last time, and a few more; should that not do, `gap` fills in what is missing.
    #[inline(never)] pub unsafe fn sky(&self, up: f32, step: f32, zenith: V3, horizon: V3, abyss: V3, land: bool) {
        let s = unsafe { &mut *core::ptr::addr_of_mut!(SKY) }; let to = if land { (s.deep + 8).min(H as i32) } else { H as i32 };
        *s = Sky { fb: self.fb, zb: self.zb, up, step, z: plain(zenith), h: plain(horizon), a: plain(abyss), to, low: if land { 0 } else { H as i32 }, deep: if land { 0 } else { H as i32 } };
        unsafe { for y in 0..to { fill(self.fb.add(y as usize * W) as *mut u32, W / 4, s.row(y)); } fill(self.zb as *mut u32, to as usize * W / 2, 0); }
    }
    /// Mixes `k` parts of 32 of one brightness over rows of pixels.
    pub unsafe fn wash(&self, x0: i32, y0: i32, x1: i32, y1: i32, c: V3, k: i32) {
        let (x0, x1) = (x0.max(0), x1.min(W as i32)); let l = plain(c) >> 16; for y in y0.max(0)..y1.min(H as i32) { for x in x0..x1 { unsafe { let p = self.fb.add(y as usize * W + x as usize); let o = *p as i32; let u = o & 0xfe; *p = (u + ((l - u) * k >> 5) & 0xfe | o & 1) as u8; } } }
    }
    /// The same over the whole picture, four pixels at a time.
    #[inline(never)] pub unsafe fn fade(&self, c: V3, k: i32) {
        let (k, l) = (k as u32, (plain(c) >> 16) as u32 * k as u32); let l = l | l << 16; let p = self.fb as *mut u32;
        for i in 0..W * H / 4 { unsafe { let o = *p.add(i); let a = ((o & 0x00fe_00fe) * (32 - k) + l) >> 5 & 0x00fe_00fe; let b = ((o >> 8 & 0x00fe_00fe) * (32 - k) + l) >> 5 & 0x00fe_00fe; *p.add(i) = a | b << 8 | o & 0x0101_0101; } }
    }
}
/// Fills `n` words. Several words at a time is the quickest way into the Playdate's outside memory.
#[inline(always)] unsafe fn fill(p: *mut u32, n: usize, v: u32) {
    #[cfg(target_arch = "arm")] unsafe { let end = p.add(n); core::arch::asm!(
        "mov r3, r2", "mov r4, r2", "mov r5, r2", "2:", "subs {n}, #4", "it hs", "stmhs {p}!, {{r2, r3, r4, r5}}", "bhi 2b",
        n = inout(reg) n => _, p = inout(reg) p => _, in("r2") v, out("r3") _, out("r4") _, out("r5") _, options(nostack)); let mut q = end.sub(n & 3); while q < end { *q = v; q = q.add(1); } }
    #[cfg(not(target_arch = "arm"))] for i in 0..n { unsafe { *p.add(i) = v; } }
}
/// The fine pattern on near things, fur or stone or leaves, as steps in brightness.
struct Grain { k: usize, half: bool, step: i32, low: i32, u: V3, dx: V3, dy: V3, ax: f32, ay: f32 }
impl Grain {
    #[inline(never)] fn new(mode: u8, a: &Sv, b: &Sv, c: &Sv, area: f32) -> Option<Grain> {
        let near = a.w.max(b.w).max(c.w); let k = mode as usize & 3; let amp = crate::tex::AMP[k] >> if near > 2600.0 { 0 } else if near > 1500.0 { 1 } else { 2 };
        // Too faint to be seen in nine shades.
        if abs(area) < 14.0 || amp < 20 { return None; }
        let f = |s: &Sv| v3(s.u as f32 * s.w, s.v as f32 * s.w, s.w); let (fa, fb, fc) = (f(a), f(b), f(c)); let ia = div(1.0, area); let (e, g) = (fb - fa, fc - fa);
        Some(Grain { k, half: near <= 2600.0, step: (amp << 16) / 15, low: amp << 15, u: fa, dx: (e * (c.y - a.y) - g * (b.y - a.y)) * ia, dy: (g * (b.x - a.x) - e * (c.x - a.x)) * ia, ax: a.x, ay: a.y })
    }
    /// Safety: as for `span`.
    #[inline(never)] unsafe fn row(&self, p: &Paint, r: &Row, y: usize) { unsafe {
        let at = y * p.w + r.x; let (mut f, mut z) = (p.fb.add(at), p.zb.add(at)); let (mut w, mut v, mut n) = (r.w, r.v - self.low, r.n);
        let mut t = self.u + self.dx * (r.x as f32 + 0.5 - self.ax) + self.dy * (y as f32 + 0.5 - self.ay);
        let at = |t: V3| { let q = div(4096.0, t.z.max(60.0)); ((t.x * q) as i32, (t.y * q) as i32) }; let (mut u0, mut v0) = at(t);
        while n > 0 {
            // Perspective is put right every sixteen pixels.
            let m = n.min(16); n -= m; t = t + self.dx * m as f32; let (u1, v1) = at(t); let (du, dv) = (u1.wrapping_sub(u0) / m as i32, v1.wrapping_sub(v0) / m as i32);
            let end = f.add(m); let (dw, d, step, who, half) = (r.dw, r.dv, self.step, p.who, self.half); let tex = if half { HALVES[self.k].as_ptr() } else { crate::tex::TEX[self.k].as_ptr() };
            while f != end {
                let q = w >> 14; if q >= *z as u32 { *z = q as u16; let g = *tex.add(if half { v0 >> 12 & 0x3e0 | u0 >> 17 & 31 } else { v0 >> 10 & 0xfc0 | u0 >> 16 & 63 } as usize) as i32; *f = ((v + g * step >> 16).clamp(0, 255) as u32 & 0xfe | who) as u8; }
                w = w.wrapping_add(dw); v = v.wrapping_add(d); u0 = u0.wrapping_add(du); v0 = v0.wrapping_add(dv); f = f.add(1); z = z.add(1);
            }
            u0 = u1; v0 = v1;
        }
    } }
}
/// The patterns at half their size, for things further off: they shimmer less, and take a quarter of the memory traffic.
static HALVES: [[u8; 1024]; 4] = {
    let mut t = [[0; 1024]; 4]; let mut k = 0; while k < 4 { let mut i = 0; while i < 1024 { let j = i / 32 * 128 + i % 32 * 2; let s = &crate::tex::TEX[k]; t[k][i] = (s[j] + s[j + 1] + s[j + 64] + s[j + 65] + 2) / 4; i += 1; } k += 1; } t
};
