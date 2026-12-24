//! Characters in finer grain for the Playdate. The land is painted in blocks of 3 by 3 dots, which suits grass and hills but not faces. So characters have a picture and
//! depths of their own in blocks of 2 by 2, and are laid over the finished land wherever nothing of it stands in front of them. Their outline is then rounded off dot by dot.
//! (Single dots all through looked finer still, but took 25 ms a frame more: this chip's memory is too slow for that many.)
use crate::gfx::{H, W}; use crate::mono::STRIDE;
/// Pixels of this layer to one of the land, and its size.
pub const K: f32 = 1.5; pub const FW: usize = W * 3 / 2; pub const FH: usize = H * 3 / 2;
#[repr(C, align(32))] struct Lined<T>(T);
static mut F: Lined<[u8; FW * FH]> = Lined([0; FW * FH]); static mut Z: Lined<[u16; FW * FH]> = Lined([0; FW * FH]);
/// For every row the first dot painted on, and one past the last.
static mut SPAN: [(i16, i16); FH] = [NONE; FH]; const NONE: (i16, i16) = (FW as i16, 0);
pub fn buffers() -> (*mut u8, *mut u16) { (&raw mut F as *mut u8, &raw mut Z as *mut u16) }
#[inline(always)] pub fn touch(y: usize, x0: usize, x1: usize) { unsafe { let s = &mut *(&raw mut SPAN as *mut (i16, i16)).add(y); s.0 = s.0.min(x0 as i16); s.1 = s.1.max(x1 as i16); } }
#[inline(always)] pub fn span(y: usize) -> (i32, i32) { let s = unsafe { *(&raw const SPAN as *const (i16, i16)).add(y) }; (s.0 as i32, s.1 as i32) }
/// Whether any character was painted in these rows, given in pixels of the land.
pub fn near(y0: f32, y1: f32) -> bool { let f = |y: f32| ((y * K) as i32).clamp(0, FH as i32) as usize; (f(y0)..(f(y1) + 1).min(FH)).step_by(2).any(|y| span(y).1 > 0) }
/// Wipes what the last frame left. Safety: nobody is painting.
#[inline(never)] pub fn begin() { let (f, z) = buffers(); for y in 0..FH { let (a, b) = span(y); if a < b { unsafe { let at = y * FW + a as usize; core::ptr::write_bytes(f.add(at), 0, (b - a) as usize); core::ptr::write_bytes(z.add(at), 0, (b - a) as usize); (*(&raw mut SPAN))[y] = NONE; } } } }
/// Mixes `k` parts of 32 of brightness `l` over everyone.
#[inline(never)] pub fn fade(l: i32, k: i32) { let f = buffers().0; for y in 0..FH { let (a, b) = span(y); for x in a..b { unsafe { let p = f.add(y * FW + x as usize); let o = *p as i32; let u = o & 0xfe; *p = (u + ((l - u) * k >> 5) & 0xfe | o & 1) as u8; } } } }

/// Words in a row of this layer with a bit to the pixel, and in one with a bit to the dot. Both have an empty word at either end, so that nobody has to look where a row ends.
const PXW: usize = (FW + 31) / 32; const DOTW: usize = (FW * 2 + 31) / 32; const OWN: usize = PXW + 2; const BIG: usize = PXW * 2 + 2;
/// Four bytes, or two halves, taken away at once; what would fall below nothing is nothing.
#[inline(always)] fn less8(a: u32, b: u32) -> u32 {
    #[cfg(target_arch = "arm")] unsafe { let r: u32; core::arch::asm!("uqsub8 {r}, {a}, {b}", r = out(reg) r, a = in(reg) a, b = in(reg) b, options(nomem, nostack, pure, preserves_flags)); r }
    #[cfg(not(target_arch = "arm"))] { let (a, b) = (a.to_le_bytes(), b.to_le_bytes()); u32::from_le_bytes(core::array::from_fn(|i| a[i].saturating_sub(b[i]))) }
}
#[inline(always)] fn less16(a: u32, b: u32) -> u32 {
    #[cfg(target_arch = "arm")] unsafe { let r: u32; core::arch::asm!("uqsub16 {r}, {a}, {b}", r = out(reg) r, a = in(reg) a, b = in(reg) b, options(nomem, nostack, pure, preserves_flags)); r }
    #[cfg(not(target_arch = "arm"))] { (a & 0xffff).saturating_sub(b & 0xffff) | (a >> 16).saturating_sub(b >> 16) << 16 }
}
/// The larger and the smaller of two pairs of halves.
#[inline(always)] fn sort16(a: u32, b: u32) -> (u32, u32) {
    #[cfg(target_arch = "arm")] unsafe { let (x, y): (u32, u32); core::arch::asm!("usub16 {x}, {a}, {b}", "sel {x}, {a}, {b}", "sel {y}, {b}, {a}", x = out(reg) x, y = lateout(reg) y, a = in(reg) a, b = in(reg) b, options(nomem, nostack, pure)); (x, y) }
    #[cfg(not(target_arch = "arm"))] { let (al, bl, ah, bh) = (a & 0xffff, b & 0xffff, a >> 16, b >> 16); (al.max(bl) | ah.max(bh) << 16, al.min(bl) | ah.min(bh) << 16) }
}
/// The bits of the upper half and of the lower half in turn, the upper one's first.
#[inline(always)] fn shuffle(x: u32) -> u32 {
    let t = (x ^ x >> 8) & 0x0000_ff00; let x = x ^ t ^ t << 8; let t = (x ^ x >> 4) & 0x00f0_00f0; let x = x ^ t ^ t << 4;
    let t = (x ^ x >> 2) & 0x0c0c_0c0c; let x = x ^ t ^ t << 2; let t = (x ^ x >> 1) & 0x2222_2222; x ^ t ^ t << 1
}
/// Lays the characters over the land, two rows of dots at a time. Those need a row of the layer more above and below, and the outline, two dots wide all round, one more again.
/// All it remembers lies on the stack, which is quick, and rows are read from the slow layer only as far as somebody was painted there. Rows of pixels are kept by their number & 3, rows of dots by & 7.
pub struct Over {
    /** Which pixels can be seen. */ own: [[u32; OWN]; 4], some: [bool; 4], /** The greatest depth in every sixteen pixels. */ deep: [[u16; BIG]; 4], /** First word of `own` with somebody in it, and one past the last. */ busy: [(u8, u8); 4],
    /** Which dots are theirs, corners rounded off, and which of those are white. */ big: [[u32; BIG]; 8], lit: [[u32; BIG]; 8], any: [bool; 8],
    /** The dots of every brightness: of an even row in the lower byte and an odd one in the upper, for rows of dots 0 and 1 of four, then 2 and 3. */ nib: [[u16; 128]; 2], night: bool, seam: u32, last: usize, /** The next row to be fetched. */ next: usize }
impl Over {
    /// `face` gives the shade for every brightness, `pat` the four dots of a shade on a row. Zeros are right for all the rest; putting it together from its parts would take the room twice.
    #[inline(never)] pub fn start<'a>(o: &'a mut core::mem::MaybeUninit<Over>, night: bool, seam: u8, face: &[u8; 128], pat: impl Fn(usize, usize) -> u8) -> &'a mut Over {
        let o = unsafe { o.as_mut_ptr().write_bytes(0, 1); o.assume_init_mut() }; o.night = night; o.seam = seam as u32 * 0x0101_0101; o.last = (0..FH).rfind(|y| span(*y).1 > 0).map_or(0, |y| y + 1);
        for (r, n) in o.nib.iter_mut().enumerate() { for (n, s) in n.iter_mut().zip(face) { *n = pat(*s as usize, r * 2) as u16 | (pat(*s as usize, r * 2 + 1) as u16) << 8; } } o
    }
    /// Lays them over the rows of dots `rows`, an even number, the first of which begins at `to`; the next call goes on from there. Safety: `zb` holds the depths of the land and `to` leads to that many rows.
    #[inline(never)] pub unsafe fn rows(&mut self, rows: core::ops::Range<usize>, to: *mut u8, zb: *const u16) { unsafe {
        // An outline reaches two dots out and corners lie on another pixel: past that nobody is left to draw.
        for p in rows.start / 2..(rows.end / 2).min(self.last + 2) { while self.next < p + 3 { let y = self.next; self.next += 1; self.fetch(y, zb); if y > 0 { self.shade(y - 1); } }
            for r in p * 2..p * 2 + 2 { self.row(r, to.add((r - rows.start) * STRIDE) as *mut u32, zb.add(r / 3 * W)); } }
    } }
    /// Fetches row `y`, if there is one, and finds the pixels that can be seen. `zb`: the depths of the land. A little is allowed for its coarse steps, or feet would sink into the ground.
    #[inline(always)] unsafe fn fetch(&mut self, y: usize, zb: *const u16) { unsafe {
        let k = y & 3; self.busy[k] = (OWN as u8, 0); self.some[k] = false; let own = &mut self.own[k]; let deep = &mut self.deep[k]; for w in own.iter_mut() { *w = 0; } for d in deep.iter_mut() { *d = 0; }
        let (a, b) = if y < FH { span(y) } else { (0, 0) }; if a >= b { return; }
        let (f, z) = buffers(); let (f, z, zb) = (f.add(y * FW) as *const u32, z.add(y * FW) as *const u32, zb.add((y * 2 + 1) / 3 * W)); let mut any = 0; let (a, b) = (a as usize / 4, (b as usize + 3) / 4);
        for j in a..b {
            let w = *f.add(j) & 0x0101_0101; if w == 0 { continue; } let mut o = w.wrapping_mul(0x0804_0201) >> 24 & 15;
            let q = [*z.add(j * 2), *z.add(j * 2 + 1)]; let (hi, lo) = sort16(q[0], q[1]); let d = deep.get_unchecked_mut(j / 4 + 1); *d = (*d).max(hi as u16).max((hi >> 16) as u16);
            // Whatever of the land is nearer hides them.
            let c = zb.add((j * 8 + 1) / 3); let land = (*c).max(*c.add(1)).max(*c.add(2)) as u32;
            if (lo & 0xffff).min(lo >> 16) < land { let q = q.as_ptr() as *const u16; let mut x = 0; while x < 4 { let q = *q.add(x) as u32; if q + (q >> 6) < *zb.add(((j * 4 + x) * 2 + 1) / 3) as u32 { o &= !(8 >> x); } x += 1; } }
            *own.get_unchecked_mut(j / 8 + 1) |= o << (28 - j % 8 * 4); any |= o;
        }
        if any != 0 { self.some[k] = true; self.busy[k] = ((a / 8 + 1) as u8, ((b + 7) / 8 + 1) as u8); }
    } }
    /// Turns row `y` into dots, once its neighbours are there.
    #[inline(always)] unsafe fn shade(&mut self, y: usize) { unsafe {
        let (up, me, dn) = (y + 3 & 3, y & 3, y + 1 & 3); let r = y * 2 & 7; self.any[r] = false; self.any[r + 1] = false; if !(self.some[up] | self.some[me] | self.some[dn]) { return; } let was = self as *mut Over;
        // The outline is rounded off: where a corner of a pixel lies between two neighbours that are alike, it goes with them.
        let (above, own, below) = (&(*was).own[up], &(*was).own[me], &(*was).own[dn]); let (b0, b1) = ((&raw mut (*was).big[r]) as *mut u32, (&raw mut (*was).big[r + 1]) as *mut u32); let (l0, l1) = ((&raw mut (*was).lit[r]) as *mut u32, (&raw mut (*was).lit[r + 1]) as *mut u32);
        for i in 0..BIG { *b0.add(i) = 0; *b1.add(i) = 0; *l0.add(i) = 0; *l1.add(i) = 0; } let (mut lo, mut hi) = (OWN, 0); for k in [up, me, dn] { let b = self.busy[k]; lo = lo.min(b.0 as usize); hi = hi.max(b.1 as usize); } let (mut any0, mut any1) = (0, 0);
        for i in lo..hi { let at = |m: &[u32; OWN], i: usize| *m.get_unchecked(i); let (p, a, d) = (at(own, i), at(above, i), at(below, i)); if p | a | d == 0 { continue; } let c = p >> 1 | at(own, i - 1) << 31; let b = p << 1 | at(own, i + 1) >> 31;
            let (ca, cd, ab, bd) = (c ^ a, c ^ d, a ^ b, b ^ d); let pick = |t: u32, with: u32| p ^ (p ^ with) & t; let (e0, e1, e2, e3) = (pick(!ca & cd & ab, a), pick(!ab & ca & bd, b), pick(!cd & bd & ca, c), pick(!bd & ab & cd, d));
            // Safety: `i` is 1 to PXW, so the words written are 1 to PXW * 2.
            let w = shuffle(e0 & 0xffff_0000 | e1 >> 16); any0 |= w; *b0.add(i * 2 - 1) = w; let w = shuffle(e0 << 16 | e1 & 0xffff); any0 |= w; *b0.add(i * 2) = w;
            let w = shuffle(e2 & 0xffff_0000 | e3 >> 16); any1 |= w; *b1.add(i * 2 - 1) = w; let w = shuffle(e2 << 16 | e3 & 0xffff); any1 |= w; *b1.add(i * 2) = w; }
        self.any[r] = any0 != 0; self.any[r + 1] = any1 != 0; if !self.some[me] { return; }
        let (seam, night) = (self.seam, self.night); let nib = &(*was).nib[y & 1]; let (l0, l1) = (l0.add(1) as *mut u8, l1.add(1) as *mut u8);
        // Safety: rows above and below are read only where there are some, and depths only count where someone was painted.
        let (f, z) = buffers(); let (f, z) = (f.add(y * FW), z.add(y * FW)); let (mu, md) = (if y > 0 { !0u32 } else { 0 }, if y + 1 < FH { !0u32 } else { 0 }); let (du, dd) = (if y > 0 { -(FW as isize) } else { 0 }, if y + 1 < FH { FW as isize } else { 0 });
        let (lo, hi) = self.busy[me]; for i in lo as usize..hi as usize { let mut left = own[i]; while left != 0 { let n = left.leading_zeros() / 4; let mine = left << (n * 4) >> 28; left &= !(0xf000_0000 >> (n * 4)); let j = (i - 1) * 8 + n as usize; let x = j * 4; let (f, z) = (f.add(x), z.add(x));
            let word = |p: *const u8| (p as *const u32).read(); let v = word(f); let a = v << 8 | if j > 0 { *f.sub(1) as u32 } else { 0 }; let b = v >> 8 | if j + 1 < FW / 4 { (*f.add(4) as u32) << 24 } else { 0 }; let (e, g) = (word(f.offset(du)) & mu, word(f.offset(dd)) & md);
            const ONES: u32 = 0x0101_0101; let round = a & b & e & g & ONES; let over = |o: u32| { let m = o & ONES; less8(less8(o, v), seam) & (m << 8).wrapping_sub(m) }; let mut dark = over(a) | over(b) | over(e) | over(g); if night { dark |= round ^ ONES; }
            let mut keep = 0xffu32; let mut quiet = dark == 0 && round & v == ONES;
            if quiet { let two = |p: *const u16| (p as *const u32).read(); let (q0, q1) = (two(z), two(z.add(2))); let near = |q: u32, l: u32, r: u32, z: *const u16| { let (_, m) = sort16(l, r); let (_, m) = sort16(m, two(z.offset(du))); let (_, m) = sort16(m, two(z.offset(dd))); less16(less16(q, m), (q >> 5 & 0x07ff_07ff) + 0x003c_003c) };
                quiet = near(q0, q0 << 16 | *z.sub(1) as u32, q0 >> 16 | q1 << 16, z) | near(q1, q1 << 16 | q0 >> 16, q1 >> 16 | (*z.add(4) as u32) << 16, z.add(2)) == 0; }
            if !quiet { let mut x = 0; while x < 4 { let s = x as u32 * 8; if mine & 8 >> x != 0 && (dark >> s & 255 != 0 || {
                // A limb in front of the body is an edge, but not a slope that is steep all the way.
                let z = z.add(x); let q = *z as i32; let d = |o: u32, to: isize| if o >> s & 1 != 0 { *z.offset(to) as i32 } else { q }; let (p, r, t, w) = (d(a, -1), d(b, 1), d(e, du), d(g, dd)); let m = p.min(r).min(t).min(w);
                q > m + (m >> 5) + 60 && ((p + r - 2 * q).abs().max((t + w - 2 * q).abs()) << 5) > q }) { keep &= !(0xc0 >> (x * 2)); } x += 1; } }
            let n = |s: u32| *nib.get_unchecked((v >> s & 127) as usize) as u32; let dots = (n(1) & 0x0c0c | n(9) & 0x0303) << 4 | n(17) & 0x0c0c | n(25) & 0x0303; *l0.add(j) = (dots & keep) as u8; *l1.add(j) = (dots >> 8 & keep) as u8;
        } }
    } }
    /// Lays everyone over dot row `y` in `to`. Safety: `zb` holds the depths of the land there.
    #[inline(always)] unsafe fn row(&mut self, y: usize, to: *mut u32, zb: *const u16) { unsafe {
        let any = |k: usize| self.any[k & 7]; if !(any(y + 6) | any(y + 7) | any(y) | any(y + 1) | any(y + 2)) { return; } let none = [0u32; BIG]; let at = |k: usize| if any(k) { self.big.as_ptr().add(k & 7) as *const u32 } else { none.as_ptr() };
        let (u2, u1, me, d1, d2, lit) = (at(y + 6), at(y + 7), at(y), at(y + 1), at(y + 2), self.lit.as_ptr().add(y & 7) as *const u32);
        let (mut lo, mut hi) = (OWN, 0); for b in &self.busy { lo = lo.min(b.0 as usize); hi = hi.max(b.1 as usize); } let night = if self.night { !0 } else { 0 };
        for i in (lo * 2).max(3) - 2..(hi * 2).min(DOTW + 1) {
            // What lies straight above and below reaches as far to the sides as this row does by itself, but for the second dot.
            let own = *me.add(i); let beside = *u1.add(i) | *d1.add(i); let s = own | beside; let (l, r) = (*me.add(i - 1), *me.add(i + 1)); let (sl, sr) = (l | *u1.add(i - 1) | *d1.add(i - 1), r | *u1.add(i + 1) | *d1.add(i + 1));
            let mut ring = (s << 1 | sr >> 31 | s >> 1 | sl << 31 | own << 2 | r >> 30 | own >> 2 | l << 30 | beside | *u2.add(i) | *d2.add(i)) & !own; if own | ring == 0 { continue; }
            if ring != 0 {
                // Something nearer than they are keeps the line off itself.
                let near = |i: usize| self.deep.iter().fold(0, |m, d| m.max(*d.get_unchecked(i))) as u32; let mut q = near(i); if q == 0 { q = near((i - 1).max(1)).max(near((i + 1).min(DOTW))); } let q = q + (q >> 6);
                let x0 = i * 32 - 32; let mut left = ring; if i == DOTW { left &= !(!0 >> (FW * 2 & 31)); }
                while left != 0 { let c = (x0 + left.leading_zeros() as usize) / 3; let e = c * 3 + 3 - x0; let past = if e < 32 { !0u32 >> e } else { 0 }; if *zb.add(c) as u32 > q { ring &= !(left & !past); } left &= past; }
            }
            let on = own | ring; let p = to.add(i - 1); p.write_unaligned(p.read_unaligned() & !on.to_be() | *lit.add(i) & own.to_be() | (ring & night).to_be());
        }
    } }
}
