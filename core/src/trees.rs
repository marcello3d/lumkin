//! Trees as small pictures, grown and painted by `build.rs`, drawn upright and facing the camera.
//! Kept in flash. A picture never carries colour: seasons, light and fog arrive as a few colours per tree.
use crate::gfx::{H, W};

static ART: [u8; KINDS * VIEWS * SIDE] = *include_bytes!(concat!(env!("OUT_DIR"), "/trees.bin"));
pub const KINDS: usize = 2;
/// Every tree is painted from this many sides.
pub const VIEWS: usize = 12;
/// Each side comes in four sizes, 128 texels square and down by halves. After the texels of each size come the first and last used column of every row.
const SIDE: usize = 128 * 130 + 64 * 66 + 32 * 34 + 16 * 18;
const START: [usize; 4] = [0, 128 * 130, 128 * 130 + 64 * 66, 128 * 130 + 64 * 66 + 32 * 34];

/// One tree, in screen space.
#[derive(Clone, Copy)]
pub struct Card {
    /// Left and top edge, pixels per texel, and texels per pixel, all 16.16; across, then down.
    pub at: (i32, i32), pub big: (i32, i32), pub step: (i32, i32),
    /// Sideways lean of the very top, in pixels, 24.8.
    pub sway: i32,
    /// Two pictures, and how many pixels in 16 show the second.
    pub art: [u8; 2], pub turn: u8,
    /// Size of the texels: 128 >> level.
    pub level: u8, pub flip: bool,
    /// How many pixels in 16 may show leaves.
    pub cover: u8,
    /// How many pixels in 16 to leave out, to see what is behind.
    pub fade: u8,
    /// Sunlight: brightness added at the left edge, and the change from there to the right edge, in 1/256 levels. Never more than 7 levels.
    pub glow: i32, pub slope: i32,
    pub w: u16,
    /// Leaves in shade, half light and sun; bark in shade and light; wood that can carry snow, likewise. 0xRRGGBB.
    pub ink: [u32; 7],
}
/// Order in which leaf-sized patches change over when one picture, or one season, gives way to another.
static TURN: [[u8; 8]; 8] = [[3, 12, 7, 0, 9, 14, 5, 10], [15, 6, 1, 11, 4, 2, 13, 8], [9, 2, 13, 5, 15, 7, 0, 11], [4, 10, 8, 14, 1, 12, 6, 3], [12, 0, 5, 3, 10, 8, 15, 1], [7, 14, 11, 9, 6, 13, 2, 4], [1, 5, 15, 2, 0, 11, 9, 14], [8, 13, 4, 10, 12, 3, 7, 6]];
static DITHER: [[i32; 4]; 4] = [[0, 128, 32, 160], [192, 64, 224, 96], [48, 176, 16, 144], [240, 112, 208, 80]];

#[inline(always)] fn blend(a: u32, b: u32, k: u32) -> u16 {
    // k out of 16. Channels stay apart: red and blue in one word, green in another.
    let rb = ((a & 0xff00ff) * (16 - k) + (b & 0xff00ff) * k) >> 4; let g = ((a & 0xff00) * (16 - k) + (b & 0xff00) * k) >> 4;
    // The Playdate's pictures hold brightness only, and `paint` has made it out of the colours already.
    if crate::gfx::MONO { return (rb & 0xfe) as u16; }
    ((rb >> 8 & 0xf800) | (g >> 5 & 0x7e0) | (rb >> 3 & 31)) as u16
}
impl Card {
    /// Paints rows `lo..hi`. Every row is worked out from its own number, so any split gives the same picture.
    /// Safety: both buffers hold W * H pixels and nobody else is painting these rows.
    /// Setting up happens a few times a frame and may run from flash; only the loops over pixels are kept in fast memory.
    #[inline(never)]
    pub unsafe fn paint(&self, fb: *mut u16, zb: *mut u16, lo: i32, hi: i32) {
        let size = 128i32 >> self.level; let tall = ((size as i64 * self.big.1 as i64) >> 16) as i32;
        let (y0, y1) = ((self.at.1 >> 16).max(lo), ((self.at.1 >> 16) + tall + 2).min(hi).min(H as i32));
        if y0 >= y1 { return; }
        // Leaves: 32 steps, of which 8..=23 are the picture's own; the rest leave room for sunlight. Then ten of bark, and five of snow.
        let mut ink = [0u16; 48]; let mut c = self.ink; if crate::gfx::MONO { for c in &mut c { *c = crate::gfx::pack(crate::gfx::rgb(*c)) as u32; } }
        for i in 0..32u32 { ink[i as usize] = if i < 5 { blend(c[0], c[0], 0) } else if i < 15 { blend(c[0], c[1], (i - 5) * 16 / 10) } else if i < 26 { blend(c[1], c[2], (i - 15) * 16 / 11) } else { blend(c[2], c[2], 0) }; }
        for i in 1..16u32 { ink[32 + i as usize] = if i < 11 { blend(c[3], c[4], (i - 1) * 16 / 9) } else { blend(c[5], c[6], [4, 8, 12, 8, 16][i as usize - 11]) }; }
        let base = |v: u8| v as usize * SIDE + START[self.level as usize];
        let (a, b) = (base(self.art[0]), base(self.art[1])); let texels = (size * size) as usize;
        debug_assert!(a.max(b) + texels + 2 * size as usize <= ART.len());
        let plain = self.fade == 0 && self.turn == 0 && (self.cover == 0 || self.cover >= 16);
        for y in y0..y1 {
            let v = (((((y << 16) + 0x8000 - self.at.1) as i64) * self.step.1 as i64) >> 32) as i32;
            if v < 0 || v >= size { continue; }
            // Safety: v < size, and every picture is `texels` bytes followed by two bytes for each row.
            let (ra, rb, l, r) = unsafe {
                let p = ART.as_ptr(); let (ra, rb) = (p.add(a + (v * size) as usize), p.add(b + (v * size) as usize)); let (ea, eb) = (p.add(a + texels + 2 * v as usize), p.add(b + texels + 2 * v as usize));
                let (mut l, mut r) = (*ea as i32, *ea.add(1) as i32); if self.turn > 0 { let (l2, r2) = (*eb as i32, *eb.add(1) as i32); if r == 0 { l = l2; } else if r2 > 0 { l = l.min(l2); } r = r.max(r2); }
                (ra, rb, l, r)
            };
            if l >= r { continue; }
            let (l, r) = if self.flip { (size - r, size - l) } else { (l, r) };
            // The wind bends the top more than the trunk.
            let up = ((size - v) << 8) / size; let left = self.at.0 + (self.sway * (up * up >> 8));
            let x0 = ((left + l * self.big.0 + 0x7fff) >> 16).max(0); let x1 = ((left + r * self.big.0 + 0x7fff) >> 16).min(W as i32);
            if x0 >= x1 { continue; } crate::gfx::count::add(crate::gfx::count::CARDS, (x1 - x0) as u32);
            // Rounding may put the first or last pixel a hair outside; keep every step inside the row.
            let first = ((((x0 << 16) + 0x8000 - left) as i64 * self.step.0 as i64) >> 16) as i32;
            let n = x1 - x0; let end = (size << 16) - 1; let u = first.clamp(0, end); let n = if self.step.0 > 0 && u + (n - 1) * self.step.0 > end { (end - u) / self.step.0 + 1 } else { n };
            let fine = 15 - self.level as i32; let glow = (self.glow + (7 << 8) << 8) + ((u as i64 * self.slope as i64) >> fine) as i32; let slope = (self.step.0 as i64 * self.slope as i64 >> fine) as i32;
            let (u, du) = if self.flip { (end - u, -self.step.0) } else { (u, self.step.0) };
            // Safety: 0 <= y < H, 0 <= x0 < x1 <= W, and u stays inside the row.
            unsafe {
                let at = y as usize * W + x0 as usize; let s = Span { fb: if crate::gfx::MONO { (fb as *mut u8).add(at) as *mut u16 } else { fb.add(at) }, zb: zb.add(at), x: x0 as usize, n: n as usize, u, du, w: self.w, glow, slope, a: ra, b: rb, ink: &ink, dith: DITHER[y as usize & 3], fade: self.fade as i32 * 16 };
                if !plain { let big = (self.level == 0) as u32; s.mixed(&TURN[v as usize >> big & 7], big, self.turn, self.cover); } else if self.cover == 0 { s.bare(); } else { s.leafy(); }
            }
        }
    }
}
struct Span<'a> { fb: *mut u16, zb: *mut u16, x: usize, n: usize, u: i32, du: i32, w: u16, glow: i32, slope: i32, a: *const u8, b: *const u8, ink: &'a [u16; 48], dith: [i32; 4], fade: i32 }
impl Span<'_> {
    #[inline(always)] unsafe fn each<const LEAFY: bool, const THIN: bool>(&self, pick: impl Fn(usize) -> u8) { unsafe {
        let (mut u, mut g, du, slope, w, x, fb, zb) = (self.u, self.glow, self.du, self.slope, self.w, self.x, self.fb, self.zb); let (ink, dith) = (self.ink, &self.dith);
        for i in 0..self.n {
            let k = x + i & 3;
            if w >= *zb.add(i) && !(THIN && *dith.get_unchecked(k) < self.fade) {
                let t = pick((u >> 16) as usize) as usize;
                // In leaf, snow that has nothing behind it is not there.
                if t > 15 || t.wrapping_sub(1) < if LEAFY { 13 } else { 15 } {
                    let j = if t > 15 { ((((t >> 4) << 8) as i32 + (g >> 8) + *dith.get_unchecked(k)) >> 8) as usize & 31 } else { 32 + t };
                    *zb.add(i) = w; let c = *ink.get_unchecked(j); if crate::gfx::MONO { *(fb as *mut u8).add(i) = c as u8; } else { *fb.add(i) = c; }
                }
            }
            u += du; g += slope;
        }
    } }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    unsafe fn leafy(&self) { let a = self.a; unsafe { self.each::<true, false>(|u| *a.add(u)) } }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    unsafe fn bare(&self) { let a = self.a; unsafe { self.each::<false, false>(|u| *a.add(u) & 15) } }
    /// While the seasons or the point of view are changing.
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    unsafe fn mixed(&self, order: &[u8; 8], big: u32, turn: u8, cover: u8) { unsafe { self.each::<false, true>(|u| {
        let o = order[u >> big & 7]; let t = *if o < turn { self.b } else { self.a }.add(u); if o >= cover { t & 15 } else if t & 0xfe == 14 { 0 } else { t }
    }) } }
}
