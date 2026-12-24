//! Characters in finer grain for the Playdate. The land is painted in blocks of 3 by 3 dots, which suits grass and hills but not faces. So characters have a picture and
//! depths of their own in blocks of 2 by 2, and are laid over the finished land wherever nothing of it stands in front of them. Their outline is then rounded off dot by dot.
//! (Single dots all through looked finer still, but took 25 ms a frame more: this chip's memory is too slow for that many.)
use crate::gfx::{H, W};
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

/// Words in a row of this layer with a bit to the pixel, and in one with a bit to the dot; pixels in a row of the rings, with four to spare at either end.
const PXW: usize = (FW + 31) / 32; const DOTW: usize = (FW * 2 + 31) / 32; const WIDE: usize = PXW * 32 + 8;
/// The dots of every brightness, for each of four rows in turn.
static mut NIB: [[u8; 128]; 4] = [[0; 128]; 4];
/// Four bytes, or two halves, compared at once.
#[inline(always)] fn less8(a: u32, b: u32) -> u32 {
    #[cfg(target_arch = "arm")] unsafe { let r: u32; core::arch::asm!("uqsub8 {r}, {a}, {b}", r = out(reg) r, a = in(reg) a, b = in(reg) b, options(nomem, nostack, pure)); r }
    #[cfg(not(target_arch = "arm"))] { let (a, b) = (a.to_le_bytes(), b.to_le_bytes()); u32::from_le_bytes(core::array::from_fn(|i| a[i].saturating_sub(b[i]))) }
}
#[inline(always)] fn less16(a: u32, b: u32) -> u32 {
    #[cfg(target_arch = "arm")] unsafe { let r: u32; core::arch::asm!("uqsub16 {r}, {a}, {b}", r = out(reg) r, a = in(reg) a, b = in(reg) b, options(nomem, nostack, pure)); r }
    #[cfg(not(target_arch = "arm"))] { (a & 0xffff).saturating_sub(b & 0xffff) | (a >> 16).saturating_sub(b >> 16) << 16 }
}
/// Lays the characters over the land. The layer lies in slow memory, so each of its rows is fetched once, into a ring of three close by; when a row and both of its
/// neighbours are there, the row is turned into two rows of dots, and those wait until two more are known, for the outline is two dots wide all round.
struct Over { f: [[u32; WIDE / 4]; 3], z: [[u32; WIDE / 2]; 3], own: [[u32; PXW]; 3], some: [bool; 3], big: [[u32; DOTW]; 8], lit: [[u8; DOTW * 4]; 8], any: [bool; 8], deep: [[u16; DOTW]; 4], /** Words of dots with somebody in them, from the first to one past the last. */ busy: [(u8, u8); 4], night: bool, seam: u32 }
/// Every one of 16 bits twice.
#[inline(always)] fn twice(x: u32) -> u32 { let x = (x | x << 8) & 0x00ff_00ff; let x = (x | x << 4) & 0x0f0f_0f0f; let x = (x | x << 2) & 0x3333_3333; (x | x << 1) & 0x5555_5555 }
impl Over {
    /// Fetches row `y`, if there is one, and finds the pixels that can be seen. `zb`: the depths of the land. A little is allowed for its coarse steps, or feet would sink into the ground.
    #[inline(never)] fn fetch(&mut self, y: usize, zb: *const u16) {
        let k = y % 3; self.own[k] = [0; PXW]; self.deep[y & 3] = [0; DOTW]; self.some[k] = false; self.busy[y & 3] = (DOTW as u8, 0); let (tf, tz) = (&mut self.f[k], &mut self.z[k]); let (a, b) = if y < FH { span(y) } else { (0, 0) }; if a >= b { *tf = [0; WIDE / 4]; return; }
        let (f, z) = buffers(); let (f, z, zb) = unsafe { (f.add(y * FW) as *const u32, z.add(y * FW) as *const u32, zb.add((y * 2 + 1) / 3 * W)) }; let mut any = 0; let (a, b) = (a as usize / 4, (b as usize + 3) / 4);
        tf[..1 + a].fill(0); tf[1 + b..].fill(0);
        for j in a..b {
            let w = unsafe { *f.add(j) }; tf[1 + j] = w; if w & 0x0101_0101 == 0 { continue; } let mut own = (w & 0x0101_0101).wrapping_mul(0x0804_0201) >> 24 & 15;
            let q = unsafe { [*z.add(j * 2), *z.add(j * 2 + 1)] }; tz[2 + j * 2] = q[0]; tz[3 + j * 2] = q[1]; let q = [q[0] & 0xffff, q[0] >> 16, q[1] & 0xffff, q[1] >> 16]; let d = &mut self.deep[y & 3][j / 4]; *d = (*d).max(q[0].max(q[1]).max(q[2]).max(q[3]) as u16);
            // Whatever of the land is nearer hides them.
            let c = (j * 8 + 1) / 3; let land = unsafe { (*zb.add(c)).max(*zb.add(c + 1)).max(*zb.add(c + 2)) } as u32; let least = q[0].min(q[1]).min(q[2]).min(q[3]);
            if least < land { for (i, q) in q.iter().enumerate() { if q + (q >> 6) < unsafe { *zb.add(((j * 4 + i) * 2 + 1) / 3) } as u32 { own &= !(8 >> i); } } }
            self.own[k][j / 8] |= own << (28 - j % 8 * 4); any |= own;
        }
        self.some[k] = any != 0; if any != 0 { self.busy[y & 3] = ((a / 4) as u8, (b + 3 >> 2) as u8); }
    }
    /// Turns row `y` into dots, once its neighbours are there.
    #[inline(never)] fn shade(&mut self, y: usize) {
        let (up, me, dn) = ((y + 2) % 3, y % 3, (y + 1) % 3); let r = y * 2 & 7; self.any[r] = false; self.any[r + 1] = false; if !(self.some[up] | self.some[me] | self.some[dn]) { return; }
        // The outline is rounded off: where a corner of a pixel lies between two neighbours that are alike, it goes with them.
        let (above, own, below) = (self.own[up], self.own[me], self.own[dn]);
        for i in 0..PXW { let (p, a, d) = (own[i], above[i], below[i]); let c = p >> 1 | if i > 0 { own[i - 1] << 31 } else { 0 }; let b = p << 1 | if i + 1 < PXW { own[i + 1] >> 31 } else { 0 };
            let pick = |t: u32, with: u32| p & !t | with & t; let e = [pick(!(c ^ a) & (c ^ d) & (a ^ b), a), pick(!(a ^ b) & (a ^ c) & (b ^ d), b), pick(!(d ^ c) & (d ^ b) & (c ^ a), c), pick(!(b ^ d) & (b ^ a) & (d ^ c), d)];
            for h in 0..2 { if i * 2 + h >= DOTW { break; } let half = |x: u32| twice(x >> (16 - 16 * h) & 0xffff); for v in 0..2 { let w = half(e[v * 2]) << 1 | half(e[v * 2 + 1]); self.big[r + v][i * 2 + h] = w; self.any[r + v] |= w != 0; } } }
        self.lit[r] = [0; DOTW * 4]; self.lit[r + 1] = [0; DOTW * 4]; if !self.some[me] { return; }
        let (seam, night) = (self.seam, self.night); let nib = unsafe { &*(&raw const NIB) }; let (n0, n1) = (&nib[y * 2 & 3], &nib[y * 2 + 1 & 3]);
        let (f, z) = (self.f.as_ptr() as *const u8, self.z.as_ptr() as *const u16); let (fu, f, fd) = unsafe { (f.add(up * WIDE + 4), f.add(me * WIDE + 4), f.add(dn * WIDE + 4)) }; let (zu, z, zd) = unsafe { (z.add(up * WIDE + 4), z.add(me * WIDE + 4), z.add(dn * WIDE + 4)) };
        for j in 0..FW / 4 { let left = own[j / 8] << (j % 8 * 4) >> 28; if left == 0 { continue; } let x = j * 4;
            // Safety: the rings have four spare pixels at either end, and depths are read only where someone was painted, whose depth was fetched.
            unsafe { let b4 = |p: *const u8| (p as *const u32).read_unaligned(); let h2 = |p: *const u16| (p as *const u32).read_unaligned(); let (f, z, fu, fd, zu, zd) = (f.add(x), z.add(x), fu.add(x), fd.add(x), zu.add(x), zd.add(x));
                let v = b4(f); let (a, b, e, g) = (b4(f.sub(1)), b4(f.add(1)), b4(fu), b4(fd)); let mut quiet = v & a & b & e & g & 0x0101_0101 == 0x0101_0101 && less8(less8(a, v), seam) | less8(less8(b, v), seam) | less8(less8(e, v), seam) | less8(less8(g, v), seam) == 0;
                if quiet { for h in 0..2 { let z = z.add(h * 2); let q = h2(z); let room = (q >> 5 & 0x07ff_07ff) + 0x003c_003c; quiet &= less16(less16(q, h2(z.sub(1))), room) | less16(less16(q, h2(z.add(1))), room) | less16(less16(q, h2(zu.add(h * 2))), room) | less16(less16(q, h2(zd.add(h * 2))), room) == 0; } }
                let dots = |n: &[u8; 128], v: u32| (n[(v >> 1 & 127) as usize] & 12) << 4 | (n[(v >> 9 & 127) as usize] & 3) << 4 | n[(v >> 17 & 127) as usize] & 12 | n[(v >> 25) as usize] & 3;
                let mut keep = 0xffu8; if !quiet { for x in 0..4 { if left & 8 >> x == 0 { continue; } let (f, z) = (f.add(x), z.add(x)); let v = *f as u32; let q = *z as i32; let (a, b, e, g) = (*f.sub(1) as u32, *f.add(1) as u32, *fu.add(x) as u32, *fd.add(x) as u32); let top = v + (seam & 255); let more = |o: u32| o > top && o & 1 != 0;
                    let dark = night && a & b & e & g & 1 == 0 || more(a) || more(b) || more(e) || more(g) || {
                        // A limb in front of the body is an edge, but not a slope that is steep all the way.
                        let d = |o: u32, z: *const u16| if o & 1 != 0 { *z as i32 } else { q }; let (p, r, t, w) = (d(a, z.sub(1)), d(b, z.add(1)), d(e, zu.add(x)), d(g, zd.add(x))); let m = p.min(r).min(t).min(w);
                        q > m + (m >> 5) + 60 && ((p + r - 2 * q).abs().max((t + w - 2 * q).abs()) << 5) > q };
                    if dark { keep &= !(0xc0 >> (x * 2)); } } }
                self.lit[r][j] = dots(n0, v) & keep; self.lit[r + 1][j] = dots(n1, v) & keep; } }
    }
    /// Lays everyone over dot row `y`. `letters` tells which dots a letter lies on. Safety: `zb` holds the depths of the land.
    #[inline(never)] unsafe fn row(&mut self, y: usize, line: &mut [u8], zb: *const u16, letters: Option<&[u32]>) {
        if !(self.any[(y + 6) & 7] | self.any[(y + 7) & 7] | self.any[y & 7] | self.any[(y + 1) & 7] | self.any[(y + 2) & 7]) { return; } let none = [0u32; DOTW]; let at = |k: usize| if self.any[k & 7] { &self.big[k & 7] } else { &none };
        let (u2, u1, me, d1, d2) = (at(y + 6), at(y + 7), at(y), at(y + 1), at(y + 2)); let wide = |m: &[u32; DOTW], i: usize, n: u32| { let l = if i > 0 { m[i - 1] } else { 0 }; let r = if i + 1 < DOTW { m[i + 1] } else { 0 }; m[i] << n | r >> (32 - n) | m[i] >> n | l << (32 - n) }; let zb = unsafe { zb.add(y / 3 * W) };
        let (mut lo, mut hi) = (DOTW, 0); for b in &self.busy { if b.1 > 0 { lo = lo.min(b.0 as usize); hi = hi.max(b.1 as usize); } }
        for i in lo.max(1) - 1..(hi + 1).min(DOTW) {
            let own = me[i]; let mut ring = (wide(me, i, 1) | wide(me, i, 2) | u1[i] | d1[i] | wide(u1, i, 1) | wide(d1, i, 1) | u2[i] | d2[i]) & !own; if own | ring == 0 { continue; }
            if ring != 0 {
                // Something nearer than they are keeps the line off itself.
                let near = |i: usize| self.deep.iter().map(|d| d[i]).max().unwrap_or(0) as u32; let mut q = near(i); if q == 0 { q = near(i.max(1) - 1).max(near((i + 1).min(DOTW - 1))); } let q = q + (q >> 6);
                let end = (i * 32 + 32).min(FW * 2); let mut x = i * 32; while x < end { let c = x / 3; let e = (c * 3 + 3).min(end); let bits = (0xffff_ffffu32 << (32 - (e - x))) >> (x & 31); if ring & bits != 0 && unsafe { *zb.add(c) } as u32 > q { ring &= !bits; } x = e; }
            }
            let on = (own | ring) & letters.map_or(!0, |l| !u32::from_be(l[i])); let ring = if self.night { ring } else { 0 };
            for (k, b) in line[i * 4..i * 4 + 4].iter_mut().enumerate() { let s = 24 - 8 * k; let on = (on >> s) as u8; *b = *b & !on | (self.lit[y & 7][i * 4 + k] & (own >> s) as u8 | (ring >> s) as u8) & on; }
        }
    }
}
/// Lays the characters over the finished dots of the land, under the letters. A step of its own, for its rows close by take much of the room there is on the Playdate's stack.
#[inline(never)] pub fn lay(out: &mut [u8], zb: &[u16], night: bool, seam: u8, letters: &dyn Fn(usize) -> Option<&'static [u32]>) {
    const LINE: usize = DOTW * 4; assert!(zb.len() >= W * H && out.len() >= LINE * FH * 2); let Some(first) = (0..FH).find(|y| span(*y).1 > 0) else { return }; let last = (0..FH).rfind(|y| span(*y).1 > 0).unwrap_or(first);
    // Zeros are right for every part of it. Putting it together from its parts would take the same room twice.
    let mut o = core::mem::MaybeUninit::<Over>::uninit(); let o = unsafe { o.as_mut_ptr().write_bytes(0, 1); o.assume_init_mut() }; o.night = night; o.seam = seam as u32 * 0x0101_0101; let first = first.max(1) - 1;
    // Row `y` arrives, the one before it is turned into dots, and the two rows of dots before those have all their neighbours. Three rows more than there are bring out the last.
    for y in first..=last + 3 { o.fetch(y, zb.as_ptr()); if y > first { o.shade(y - 1); } if y > first + 1 || y == first + 1 && first > 0 { for r in y * 2 - 4..y * 2 - 2 { if r < FH * 2 { unsafe { o.row(r, &mut out[r * LINE..][..LINE], zb.as_ptr(), letters(r)); } } } } }
}
/// `face` gives the shade for every brightness, `pat` the four dots of a shade on a row.
#[inline(never)] pub fn shades(face: &[u8; 128], pat: impl Fn(usize, usize) -> u8) { let nib = unsafe { &mut *(&raw mut NIB) }; for (r, n) in nib.iter_mut().enumerate() { for (n, s) in n.iter_mut().zip(face) { *n = pat(*s as usize, r); } } }
