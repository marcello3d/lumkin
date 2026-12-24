//! The ground as a height map, drawn one screen column at a time from near to far. Each ground pixel is painted once.
//!
//! The whole land, half a metre to the cell, is made by `build.rs` and lies in flash. The painter only ever reads RAM: a window of
//! 32 by 32 metres that follows the view (`Grid::h`, `Grid::lit`, wrapping round at its edges), and a coarse map of everything at
//! two metres to the cell (`fh`, `flit`). Between `REACH * 0.75` and `REACH` metres ahead one turns into the other, little by little.
use crate::gfx::{count, pack, Env, H, NEAR, SF, W};
use crate::math::*;
use crate::lay::{BLOCKS as SQUARES, MIDDLE, SIDE};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Cells per side of the whole land, and metres between them; cells per side of the window, and of the coarse map (`WIDE` cells each).
pub const N: usize = SIDE; pub const CELL: f32 = 0.5;
pub const R: usize = 64; pub const F: usize = N / 4; pub const WIDE: usize = 4;
/// Heights are stored in steps of `UNIT` metres above `LOW`; the coarse map's steps are two and a half times as big.
pub const LOW: f32 = -2.6; pub const UNIT: f32 = 8.4 / 255.0;
/// Blocks in a row of the table of cells. On the Playdate one of them is empty: 129 spreads neighbours over the whole data cache, 128 would crowd them into a few lines of it.
pub const ROW: usize = N / 4 + crate::gfx::MONO as usize;
/// Squares in a row of the coarse map, for the same reason: 129 on the Playdate.
pub const FR: usize = F + crate::gfx::MONO as usize; pub const FAR_ALL: usize = FR * F;
const FAR: f32 = 128.0; const REACH: f32 = 18.0;
pub(crate) const STEPS: usize = 128;
const BANDS: usize = 16;
#[repr(C, align(32))] struct Lined<T: ?Sized>(T);
static CELLS: &Lined<[u8]> = &Lined(*include_bytes!(concat!(env!("OUT_DIR"), "/cells.bin")));
#[cfg(not(feature = "mono"))] static LIST: &Lined<[u8]> = &Lined(*include_bytes!(concat!(env!("OUT_DIR"), "/list.bin")));
static COARSE: &Lined<[u8]> = &Lined(*include_bytes!(concat!(env!("OUT_DIR"), "/far.bin")));
/// For every 8 m of land: its greatest height nearby, in coarse steps, and how rugged it is, in fiftieths of a metre.
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
static BLOCKS: [u8; SQUARES * SQUARES * 2] = *include_bytes!(concat!(env!("OUT_DIR"), "/blocks.bin"));
/// The coast: 256 directions, in centimetres. Made by `shape.rs`, which reads it in just the same way.
static COAST: [u8; 512] = *include_bytes!(concat!(env!("OUT_DIR"), "/coast.bin"));
/// How far from the middle the land ends in direction `a`.
pub fn coast(a: f32) -> f32 { let t = |k: usize| u16::from_le_bytes([COAST[(k & 255) * 2], COAST[(k & 255) * 2 + 1]]) as f32; let v = a * (256. / TAU); let v = v - 256. * floor(v / 256.); let k = v as usize & 255; lerp(t(k), t(k + 1), v - k as f32) * 0.01 }
/// The greatest height within some ten metres of a place.
pub fn top_near(x: f32, z: f32) -> f32 { let c = |v: f32| clamp((v + MIDDLE) * 0.125, 0., (SQUARES - 1) as f32) as usize; LOW + BLOCKS[(c(z) * SQUARES + c(x)) * 2] as f32 * (UNIT * 2.5) }
static WHALE: [u8; 128] = *include_bytes!(concat!(env!("OUT_DIR"), "/whale.bin"));
/// The sky whale's round at the angle `a`: how far from the middle, and how high the cloud puffs hang there.
pub fn whale_path(a: f32) -> (f32, f32) { let v = a * (64. / TAU); let v = v - 64. * floor(v / 64.); let k = v as usize & 63; let t = |k: usize| (WHALE[(k & 63) * 2] as f32, WHALE[(k & 63) * 2 + 1] as f32); let (p, q) = (t(k), t(k + 1)); let u = v - k as f32; (lerp(p.0, q.0, u) * 0.5, lerp(p.1, q.1, u) * 0.1) }
/// What flash knows about one cell: height (0 is open sky), kind of ground, chance, openness, slopes. See `shape.rs`.
#[derive(Clone, Copy)] pub struct Word(pub u32);
impl Word {
    #[inline(always)] pub fn high(self) -> u32 { self.0 & 1023 }
    /// (On the Playdate, cells under water have a number of their own, for the painter.)
    #[inline(always)] pub fn kind(self) -> usize { let k = (self.0 >> 10 & 15) as usize; if crate::gfx::MONO && k == 13 { crate::lay::SAND as usize } else { k } }
    /// How bright the ground is by itself: some of it chance, some of it shade from what stands on it.
    #[inline(always)] pub fn tone(self) -> f32 { (0.88 + 0.034 * (self.0 >> 14 & 7) as f32) * (0.3 + 0.1 * (self.0 >> 17 & 7) as f32) }
    pub fn y(self) -> f32 { LOW + self.high() as f32 * UNIT }
    #[inline(always)] pub fn lean(self) -> (f32, f32) { lean(self.0) }
}
/// Slopes across and along, in height steps over two cells. Steep ones are stored in steps of four.
#[inline(always)] fn lean(w: u32) -> (f32, f32) { let f = |v: i32| { let a = v.abs(); let a = if a > 16 { a * 4 - 48 } else { a }; (if v < 0 { -a } else { a }) as f32 }; (f((w << 6) as i32 >> 26), f(w as i32 >> 26)) }
#[inline(always)] pub fn word(i: i32, j: i32) -> Word {
    if i as u32 >= N as u32 || j as u32 >= N as u32 { return Word(0); } count::add(count::FLASH, 1);
    // Only squares of 8 m with land in them are in flash; a list says where.
    #[cfg(not(feature = "mono"))] let k = { let l = (j as usize >> 4) * SQUARES + (i as usize >> 4); let at = unsafe { *(LIST.0.as_ptr() as *const u16).add(l) } as usize; if at == 0 { return Word(0); } (at - 1) * 256 + ((j as usize & 15) >> 1) * 32 + ((i as usize & 15) >> 2) * 8 + ((j as usize & 1) << 2 | i as usize & 3) };
    // Blocks four wide and two deep, so that rows and columns alike touch few lines of the cache.
    #[cfg(feature = "mono")] let k = ((j as usize >> 1) * ROW + (i as usize >> 2)) * 8 + ((j as usize & 1) << 2 | i as usize & 3);
    // Safety: i and j are inside the land, and the table is aligned.
    Word(unsafe { *(CELLS.0.as_ptr() as *const u32).add(k) })
}
/// The same for the coarse map: two kinds of ground, the share of the second, brightness, slopes.
#[derive(Clone, Copy)] pub struct Rough(u32);
impl Rough {
    pub fn kinds(self) -> (usize, usize, f32) { ((self.0 & 15) as usize, (self.0 >> 4 & 15) as usize, (self.0 >> 8 & 15) as f32 * (1.0 / 30.0)) }
    pub fn tone(self) -> f32 { (self.0 >> 12 & 255) as f32 * (1.0 / 200.0) }
    pub fn lean(self) -> (f32, f32) { lean(self.0) }
    pub fn none(self) -> bool { self.0 == 0 }
}
#[cfg(feature = "mono")] pub fn cells_ptr() -> *const u32 { CELLS.0.as_ptr() as *const u32 }
/// Heights and looks of the coarse map.
#[cfg(feature = "mono")] pub fn coarse_ptr() -> (*const u8, *const u32) { const { assert!(FAR_ALL % 4 == 0) }; let p = COARSE.0.as_ptr(); (p, p.wrapping_add(FAR_ALL) as *const u32) }
pub fn rough(k: usize) -> Rough { assert!(k < FAR_ALL); count::add(count::FLASH, 1); let p = FAR_ALL + k * 4; let b = &COARSE.0; Rough(u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])) }

/// Takes the heights of the coarse map out of flash. The rest is filled in as it is seen.
pub fn load(g: &mut Grid) { g.far.fh.copy_from_slice(&COARSE.0[..FAR_ALL]); g.far.flit.fill(0); g.full = false; }
/// The coarse map as the painter reads it: heights, and colours with light already worked in.
pub struct Coarse { pub fh: [u8; FAR_ALL], pub flit: [u16; FAR_ALL] }
/// On the Cardputer it lies in memory that only the bootloader used, before the game began: 64 KB that nothing else has a use for. Nobody clears it, so `load` does.
#[cfg(target_arch = "xtensa")] #[unsafe(link_section = ".dram2_uninit")] static mut SPARE: core::mem::MaybeUninit<Coarse> = core::mem::MaybeUninit::uninit();
#[cfg(target_arch = "xtensa")] pub struct Far(());
#[cfg(not(target_arch = "xtensa"))] pub struct Far(Coarse);
// Safety: there is one `Grid` on the device, and any bytes at all make a `Coarse`.
#[cfg(target_arch = "xtensa")] impl core::ops::Deref for Far { type Target = Coarse; #[inline(always)] fn deref(&self) -> &Coarse { unsafe { &*(core::ptr::addr_of!(SPARE) as *const Coarse) } } }
#[cfg(target_arch = "xtensa")] impl core::ops::DerefMut for Far { #[inline(always)] fn deref_mut(&mut self) -> &mut Coarse { unsafe { &mut *(core::ptr::addr_of_mut!(SPARE) as *mut Coarse) } } }
#[cfg(not(target_arch = "xtensa"))] impl core::ops::Deref for Far { type Target = Coarse; fn deref(&self) -> &Coarse { &self.0 } }
#[cfg(not(target_arch = "xtensa"))] impl core::ops::DerefMut for Far { fn deref_mut(&mut self) -> &mut Coarse { &mut self.0 } }
impl Far { #[cfg(target_arch = "xtensa")] const ZERO: Far = Far(()); #[cfg(not(target_arch = "xtensa"))] const ZERO: Far = Far(Coarse { fh: [0; FAR_ALL], flit: [0; FAR_ALL] }); }
/// Heights (0 = open sky) with the kind of ground in their lowest six bits, and colours with light already worked in.
pub struct Grid { pub h: [u16; R * R], pub lit: [u16; R * R], pub far: Far,
    /// The cell at the window's corner, and whether the window holds anything yet.
    pub i0: i32, pub j0: i32, pub full: bool }
/// Where a cell lies in the window.
#[inline(always)] pub fn slot(i: i32, j: i32) -> usize { (j as usize & R - 1) * R | i as usize & R - 1 }
#[inline(always)] fn cells(x: f32, z: f32) -> (f32, f32) { (x * (1.0 / CELL) + (N / 2) as f32, z * (1.0 / CELL) + (N / 2) as f32) }
impl Grid {
    pub const ZERO: Grid = Grid { h: [0; R * R], lit: [0; R * R], far: Far::ZERO, i0: 0, j0: 0, full: false };
    /// Smooth height at a point anywhere on the land, or None over open sky. The window and flash give the very same answer.
    pub fn height(&self, x: f32, z: f32) -> Option<f32> { self.height_from(x, z, true) }
    pub fn height_from(&self, x: f32, z: f32, window: bool) -> Option<f32> {
        let (u, v) = cells(x, z); if !(u >= 0. && v >= 0. && u < (N - 1) as f32 && v < (N - 1) as f32) { return None; }
        let (u, v) = ((u * 65536.0) as i32, (v * 65536.0) as i32); let (i, j) = (u >> 16, v >> 16);
        let q = if window && self.holds(i, j) { [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| self.h[slot(i + a, j + b)] as u32 >> 6) } else { [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| word(i + a, j + b).high()) };
        let h = blend(q, u, v) >> 8; if h == 0 { None } else { Some(LOW + h as f32 * (UNIT / 256.0)) }
    }
    /// Are this cell and its neighbours to the east and north in the window?
    #[inline] pub fn holds(&self, i: i32, j: i32) -> bool { self.full && (i.wrapping_sub(self.i0) as u32) < R as u32 - 1 && (j.wrapping_sub(self.j0) as u32) < R as u32 - 1 }
    /// Kind of ground at a point.
    pub fn kind(&self, x: f32, z: f32) -> usize { let (u, v) = cells(x, z); let (i, j) = ((u + 0.5) as i32, (v + 0.5) as i32); if self.holds(i, j) { self.h[slot(i, j)] as usize & 63 } else { word(i, j).kind() } }
    /// Height of the ground as it is drawn `far` metres ahead: beyond the window that is a little smoother than the ground itself.
    pub fn drawn(&self, x: f32, z: f32, y: f32, far: f32, reach: f32) -> f32 {
        let t = clamp((far * recip(reach) - 0.75) * 4.0, 0., 1.); if t <= 0. { return y; }
        let (u, v) = cells(x, z); let (u, v) = ((u * 16384.0) as i32, (v * 16384.0) as i32); if u < 0 || v < 0 || u >= TOP || v >= TOP { return y; }
        let h = sample_far(&self.far.fh, u, v); if h == 0 { y } else { lerp(y, LOW + h as f32 * (UNIT / 256.0), t) }
    }
}
pub fn spot(i: i32) -> f32 { (i - (N / 2) as i32) as f32 * CELL }
/// First position past the coarse map, in 1/65536 of its cells.
pub(crate) const TOP: i32 = ((F - 1) << 16) as i32;
/// Four corners weighed by where the point lies between them, times 65536; 0 where less than half the neighbourhood is land.
#[inline(always)]
fn blend([a, b, c, d]: [u32; 4], u: i32, v: i32) -> u32 {
    let (fu, fv) = ((u >> 8 & 255) as u32, (v >> 8 & 255) as u32);
    let (wa, wb) = ((256 - fu) * (256 - fv), fu * (256 - fv)); let (wc, wd) = ((256 - fu) * fv, fu * fv);
    if a == 0 || b == 0 || c == 0 || d == 0 {
        let land = (a > 0) as u32 * wa + (b > 0) as u32 * wb + (c > 0) as u32 * wc + (d > 0) as u32 * wd;
        if land < 32768 { return 0; }
        let m = a.max(b).max(c).max(d); let f = |q: u32| if q == 0 { m } else { q };
        return f(a) * wa + f(b) * wb + f(c) * wc + f(d) * wd;
    }
    a * wa + b * wb + c * wc + d * wd
}
/// Height in the window, 256 to the step. (The kind of ground in the low bits adds less than 8 mm.)
#[cfg(not(feature = "mono"))] #[inline(always)]
fn sample(h: &[u16; R * R], u: i32, v: i32) -> u32 {
    let (i, j) = ((u >> 16) as usize & R - 1, (v >> 10) as usize & (R - 1) << 6); let (i1, j1) = (i + 1 & R - 1, j + R & (R - 1) << 6);
    // Safety: rows and columns wrap round inside the window.
    blend(unsafe { let p = h.as_ptr(); [*p.add(j | i) as u32, *p.add(j | i1) as u32, *p.add(j1 | i) as u32, *p.add(j1 | i1) as u32] }, u, v) >> 14
}
/// The same from the coarse map, for u and v in its own cells. Needs 0 <= u, v < TOP.
#[inline(always)]
fn sample_far(h: &[u8; FAR_ALL], u: i32, v: i32) -> u32 {
    let k = (v >> 16) as usize * FR + (u >> 16) as usize; debug_assert!(k + FR + 1 < FAR_ALL);
    // Safety: callers keep u and v below TOP, so all four samples are inside the map.
    blend(unsafe { let p = h.as_ptr(); [*p.add(k) as u32, *p.add(k + 1) as u32, *p.add(k + FR) as u32, *p.add(k + FR + 1) as u32] }, u, v) * 5 >> 9
}
/// The next column to paint. The Playdate has one core, and its outside memory refuses locked steps: they would retry for ever.
#[cfg(not(feature = "mono"))] #[inline(always)] fn take(n: &AtomicU32) -> u32 { if cfg!(target_arch = "arm") { let v = n.load(Relaxed); n.store(v + 1, Relaxed); v } else { n.fetch_add(1, Relaxed) } }

/// `look` is brightness kept out of 32, with the texture's level of detail above it. `far` runs from 0, only the window, to 32, only the coarse map.
/// `best` is the highest row that land at this distance could reach, and `rest` the highest from here on.
#[derive(Clone, Copy)] pub(crate) struct Step { pub z: i32, pub scale: i32, pub fog: u32, pub w: u16, pub best: i16, pub rest: i16, pub look: u8, pub far: u8 }
/// Everything the painter needs for one frame, worked out beforehand.
pub struct View { grid: *const Grid, pub(crate) n: usize, pub(crate) steps: [Step; STEPS], pub(crate) eye: (i32, i32), pub(crate) fw: (f32, f32), pub(crate) rt: (f32, f32), pub(crate) cy: i32, pub(crate) eye_h: i32, pub(crate) lamp: u32, pub(crate) lamp_at: (i32, i32),
    #[cfg(feature = "mono")] pub look: crate::turf::Look,
    /// Next pair of columns nobody has claimed yet.
    next: AtomicU32 }
// Safety: the pointer is only read by `paint`, during the frame whose `plan` set it.
unsafe impl Send for View {}
pub(crate) const SPREAD: u32 = 0x07e0_f81f;
/// On the Playdate a colour is one brightness, which needs no pulling apart.
#[inline(always)] pub(crate) fn wide(c: u16) -> u32 { if crate::gfx::MONO { c as u32 } else { (c as u32 | (c as u32) << 16) & SPREAD } }
/// Texture brightness out of 32, for near, middle and far. All three average the same.
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
pub(crate) static TONE: [[u8; 16]; 3] = [[19, 20, 21, 22, 23, 24, 25, 25, 26, 27, 28, 29, 30, 31, 32, 32], [23, 23, 24, 24, 25, 25, 25, 26, 26, 26, 27, 27, 28, 28, 29, 29], [26; 16]];
/// Baked colours are raised by this much to make up for the texture's average.
pub const BOOST: f32 = 32.0 / 26.0;
/// Tables the painter reads for every pixel live in RAM: flash is slower, and shared by both cores.
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
pub static GRASS: [u8; 4096] = TEXELS;
const TEXELS: [u8; 4096] = crate::tex::texture(0);
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
#[cfg(not(feature = "mono"))] static JIT: [[u16; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
pub(crate) static GLOW: [u8; 128] = { let mut t = [0u8; 128]; let mut i = 0; while i < 128 { let q = i as f32 * 0.25 + 1.4; let a = 1.0 / (1.0 + q * 0.55) - 0.054; t[i] = if a > 0.0 { (a * 50.0) as u8 } else { 0 }; i += 1; } t };

/// How far ahead the window is used, for a given focal length: as far as it can reach to both edges of the picture, whichever way we look.
pub fn reach(focal: f32) -> f32 { (14.6 * 2.0 / W as f32 * focal).min(REACH) }
/// The window's corner that keeps everything in view covered while moving as little as possible.
pub fn corner(grid: &Grid, eye: V3, fw: V3, rt: V3, focal: f32) -> (i32, i32) {
    let z = reach(focal) + 0.3; let w = z * W as f32 * 0.5 * recip(focal); let mut b = [1e9f32, -1e9, 1e9, -1e9];
    for (a, s) in [(0., 0.), (z, -w), (z, w)] { let (x, y) = cells(clamp(eye.x, -200., 200.) + fw.x * a + rt.x * s, clamp(eye.z, -200., 200.) + fw.z * a + rt.z * s); b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)]; }
    let fit = |at: i32, lo: f32, hi: f32| { let (lo, hi) = (floor(lo) as i32 - 1, floor(hi) as i32 + 3 - R as i32); if hi >= lo { lo + hi >> 1 } else { at.clamp(hi, lo) } };
    (fit(grid.i0, b[0], b[1]), fit(grid.j0, b[2], b[3]))
}
impl View {
    pub const fn new() -> View { View { grid: core::ptr::null(), n: 0, steps: [Step { z: 0, scale: 0, fog: 0, w: 0, best: 0, rest: 0, look: 0, far: 0 }; STEPS], eye: (0, 0), fw: (0., 1.), rt: (1., 0.), cy: 0, eye_h: 0, lamp: 0, lamp_at: (0, 0), #[cfg(feature = "mono")] look: crate::turf::Look::new(), next: AtomicU32::new(0) } }
    pub fn plan(&mut self, grid: &Grid, env: &Env, eye: V3, fw: V3, rt: V3, focal: f32, cy: f32, detail: f32) {
        // A slow device looks at the ground up to half as often again.
        let stride = (1.0 + 1.15 * clamp(1.0 - detail, 0., 0.45)) * (1.0 / SF); let k = 65536.0 / CELL; let mid = ((N / 2) as i32) << 16;
        self.next.store(0, Relaxed); self.grid = grid; self.eye = ((clamp(eye.x, -200., 200.) * k) as i32 + mid, (clamp(eye.z, -200., 200.) * k) as i32 + mid);
        self.fw = (fw.x * k, fw.z * k); self.rt = (rt.x * k * recip(focal), rt.z * k * recip(focal));
        self.cy = (cy * 65536.0) as i32; let ey = clamp(eye.y, -14., 34.); self.eye_h = ((ey - LOW) * (256.0 / UNIT)) as i32;
        // For every 8 m ahead: the greatest height in view, and how rugged the land is.
        let mut band = [(LOW, 0.0f32); BANDS]; let half = W as f32 * 0.5 * recip(focal); let mut last = 0;
        for (n, b) in band.iter_mut().enumerate() {
            let z = n as f32 * 8.0 + 4.0; let w = z * half + 2.0; let m = (w * 0.25) as i32 + 1; let gap = 2.0 * w * recip(m as f32); let (mut top, mut wild) = (0u8, 0u8);
            for q in 0..=m { let s = gap * q as f32 - w; let (x, y) = (eye.x + fw.x * z + rt.x * s + MIDDLE, eye.z + fw.z * z + rt.z * s + MIDDLE); if x < 0. || y < 0. || x >= 2. * MIDDLE || y >= 2. * MIDDLE { continue; } let c = &BLOCKS[((y * 0.125) as usize * SQUARES + (x * 0.125) as usize) * 2..][..2]; top = top.max(c[0]); wild = wild.max(c[1]); }
            if top > 0 { last = n + 1; *b = (LOW + top as f32 * (UNIT * 2.5), wild as f32 * 0.02); }
        }
        // Level ground first shows at `seen`; start nearer in case it rises towards the camera, but stride quickly until then.
        let drop = (H as f32 - cy) * recip(focal); let above = clamp(ey - grid.height(eye.x, eye.z).unwrap_or(0.5), 1.2, 40.0);
        let mut seen = if drop > 0.05 { (above * recip(drop)).min(40.0) } else { 0.7 };
        // Where the ground ahead rises into the picture sooner, so does the start.
        let mut was = 0.7; for d in [1.2f32, 1.6, 2.1, 2.8, 3.6, 4.6, 6., 8., 10.5, 13.5] { if d > seen { break; } if [-0.7f32, 0., 0.7].iter().any(|s| { let s = s * d * half; grid.height(eye.x + fw.x * d + rt.x * s, eye.z + fw.z * d + rt.z * s).is_some_and(|y| y > ey - drop * d * 1.10) }) { seen = was; break; } was = d; }
        let mut clear = 0.0; if drop > 0.05 { for (n, b) in band.iter().enumerate() { let z = (ey - b.0) * recip(drop); let end = n as f32 * 8.0 + 8.0; if z < end { clear = z.max(clear); break; } clear = end; } }
        let mut z = clamp((seen * 0.42).max(clear), 0.7, 60.0).max((ey - LOW) * 0.02);
        let fk = recip(env.fog1 - env.fog0); let hz = wide(pack(if crate::gfx::MONO { env.horizon * BOOST } else { env.horizon })); self.n = 0; let reach = reach(focal); let end = (last as f32 * 8.0).min(if crate::gfx::MONO { env.fog1.min(FAR) } else { FAR });
        // Where a small pool close by crosses the picture, distances lie three times as close: its tips would fall between them, and it would look cut off.
        let mut pool = [(9e9f32, 0f32); 2]; if crate::gfx::MONO { let mut n = 0; for (c, rad, ..) in crate::lay::POOLS { let (x, y) = (c.x - eye.x, c.z - eye.z); let (d, s) = (x * fw.x + y * fw.z, x * rt.x + y * rt.z); if rad < 6. && n < 2 && d > -rad && d < 17. && s.abs() < d.max(0.) * half + rad + 1. { pool[n] = (d - rad - 0.3, d + rad + 0.3); n += 1; } } }
        while z < end && self.n < STEPS {
            let iz = recip(z); let fog = (clamp((z - env.fog0) * fk, 0.0, crate::gfx::THICK) * 32.0) as u32; let (top, wild) = band[((z * 0.125) as usize).min(BANDS - 1)];
            let best = if top > LOW { clamp(cy - (top - ey) * focal * iz - 1.5, -99., 9999.) } else { -99. };
            self.steps[self.n] = Step { z: (z * 1024.0) as i32, scale: (UNIT / 256.0 * focal * iz * 524288.0) as i32, fog: hz * fog, w: clamp(iz * (65000.0 * NEAR), 1., 65000.) as u16, best: best as i16, rest: 0, look: (32 - fog) as u8 | if z < 6.5 { 0 } else if z < 15.0 * SF { 64 } else { 128 }, far: (clamp((z * recip(reach) - 0.75) * 4.0, 0., 1.) * 32.0) as u8 };
            self.n += 1;
            // Far off, a step may miss as much of a bump as shows in the picture: rugged land needs short ones.
            let most = if z < reach { 0.45 + z * 0.028 } else { clamp(4.0 * sqrt(0.7 * z * recip(focal * wild + 0.01)), z * 0.08, z * 0.14) };
            z += if z < seen * 0.88 { z * 0.09 } else { { let by = clamp(z * z * 3.4 * recip(focal * above), 0.06, most) * stride; if pool.iter().any(|p| z + by > p.0 && z < p.1) { by * 0.34 } else { by } } };
        }
        let mut rest = i16::MAX; for s in self.steps[..self.n].iter_mut().rev() { rest = rest.min(s.best); s.rest = rest; }
        // Light from the Lumkin's antennae. Only as much as the brightest ground can take without overflowing, for each colour by itself: moonlight is nearly all blue.
        let l = env.sun + env.sky_amb; let cap = |l: f32, c: f32| (c * 45.0).min(200.0 * clamp(1.0 - l * 1.05, 0., 1.)); let c = v3(cap(l.x, env.lamp.x), cap(l.y, env.lamp.y), cap(l.z, env.lamp.z)); let cap = c.x.max(c.y).max(c.z); self.lamp = if cap > 4. { wide(pack(c)) } else { 0 };
        self.lamp_at = ((clamp(env.lamp_pos.x, -200., 200.) * k) as i32 + mid, (clamp(env.lamp_pos.z, -200., 200.) * k) as i32 + mid);
    }
    /// How many distances the ground is looked at this frame.
    pub fn depth(&self) -> usize { self.n }
    /// Paints until no columns are left; both cores may call this at once.
    /// Safety: `plan` must have run, its grid must still be there, and nobody may be painting anything else.
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    pub unsafe fn paint(&self, fb: *mut u16, zb: *mut u16) {
        #[cfg(feature = "mono")] return unsafe { crate::turf::paint(self, fb as *mut u8, zb) };
        #[cfg(not(feature = "mono"))] unsafe { self.paint_columns(fb, zb) }
    }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[cfg(not(feature = "mono"))] #[inline(always)] unsafe fn paint_columns(&self, fb: *mut u16, zb: *mut u16) {
        const HI: i32 = H as i32;
        let grid = unsafe { &*self.grid };
        let (ru, rv) = ((self.rt.0 * 0.0625) as i32, (self.rt.1 * 0.0625) as i32);
        // For each row of the 4x4 pattern: sample nudge across and along, then the two pixels' rounding.
        let mut pats = [[(0u32, 0u32, 0u32); 4]; 4];
        for (h, p) in pats.iter_mut().enumerate() { for (r, q) in p.iter_mut().enumerate() { let n = JIT[r][h] as i32; let c = h * 2 & 3; let (a, b) = (JIT[r][c] as u32, JIT[r][c + 1] as u32); const D: u32 = 2 << 21 | 2 << 11 | 2; *q = (((n ^ 5) as u32) << 21 | (n as u32) << 5, a * D, b * D); } }
        loop {
            let x = take(&self.next) as usize * 2; if x >= W { return; }
            let s = x as f32 + 1.0 - W as f32 * 0.5;
            // Cells per metre along this column, less 4 bits so products stay in range.
            let (dx, dz) = (((self.fw.0 + self.rt.0 * s) * 0.0625) as i32, ((self.fw.1 + self.rt.1 * s) * 0.0625) as i32);
            let mut top = H as i32; let mut open = false; let mut met = false; let (mut pu, mut pv) = self.eye; let mut pw = 0i32; let mut hop = 0u32; let jit = &pats[x >> 1 & 3];
            for (n, st) in self.steps[..self.n].iter().enumerate() {
                if st.rest as i32 >= top { break; }
                // Well behind a rise: the ground cannot climb back into view within a step or two.
                if hop > 0 { hop -= 1; continue; }
                let (u, v) = (self.eye.0 + (dx * st.z >> 6), self.eye.1 + (dz * st.z >> 6));
                // Nothing at this distance can rise above what is in front of it.
                if st.best as i32 >= top { pu = u; pv = v; pw = st.w as i32; continue; }
                count::add(count::SAMPLES, 1); let far = st.far as i32;
                let h = if far == 0 { sample(&grid.h, u, v) } else {
                    let (a, b) = (u >> 2, v >> 2); let c = if (a as u32) < TOP as u32 && (b as u32) < TOP as u32 { met = true; sample_far(&grid.far.fh, a, b) } else if met { break; } else { 0 };
                    if far == 32 { c } else { let f = sample(&grid.h, u, v); if f == 0 || c == 0 { if far < 16 { f } else { c } } else { (f as i32 + ((c as i32 - f as i32) * far >> 5)) as u32 } }
                };
                if h == 0 { open = true; pu = u; pv = v; pw = st.w as i32; continue; }
                let y = (self.cy + ((self.eye_h - h as i32) * (st.scale >> 1) >> 2)) >> 16;
                if y >= top { hop = ((y - top) as u32 / 4).min(2); open = false; pu = u; pv = v; pw = st.w as i32; continue; }
                // Coming in from open sky there is nothing in front to fill.
                if open { open = false; top = y.max(-1); pu = u; pv = v; pw = st.w as i32; if top <= 0 { break; } continue; }
                let (from, to) = (y.max(0), top.min(HI)); let (ou, ov) = (ru * st.z >> 6, rv * st.z >> 6);
                if from < to { count::add(count::GROUND, 2 * (to - from) as u32);
                    let rows = top - y.max(-8); let r = if rows < 16 { RECIP[rows as usize] } else { 256 };
                    let (du, dv) = ((u.wrapping_sub(pu) >> 4) * r >> 8, (v.wrapping_sub(pv) >> 4) * r >> 8);
                    let skip = (top - to).min(15); let (tu, tv) = (pu + du * skip, pv + dv * skip);
                    let mut add = st.fog;
                    if self.lamp != 0 { let (a, b) = ((u - self.lamp_at.0) >> 10, (v - self.lamp_at.1) >> 10); if a.abs() < 700 && b.abs() < 700 { let d = (a * a + b * b) >> 12; if d < 128 { add += self.lamp * GLOW[d as usize] as u32; } } }
                    let keep = st.look as u32 & 63; let z = st.look as usize >> 6; let w = st.w as i32; let fall = (pw - w).max(0) / rows; let near = w.max(pw) - fall * skip; let near = if pw == 0 { w } else { near }; let fall = if pw == 0 { 0 } else { fall };
                    // Both coordinates step together in one word: cell and nine bits of fraction, along on top, across below.
                    let both = |u: i32, v: i32| ((v >> 7) as u32) << 16 | (u >> 7) as u32 & 0xffff;
                    // In between, some patches take their colour from the window and some from the coarse map.
                    let wide = far > JIT[n & 3][x >> 1 & 3] as i32 * 2;
                    let (at, step, lit) = if wide { (both(tu >> 2, tv >> 2), (dv >> 9, du >> 9), grid.far.flit.as_ptr()) } else { (both(tu, tv), (dv >> 7, du >> 7), grid.lit.as_ptr()) };
                    // Safety: from..to are rows of the picture and x is even, so each pair is one aligned word inside both buffers.
                    unsafe {
                        let r = Run { f: fb.add((to - 1) as usize * W + x) as *mut u32, z: zb as isize - fb as isize, n: (to - from) as u32, row: (to - 1) as u32, at, step: (step.0 as u32).wrapping_shl(16).wrapping_add(step.1 as u32),
                            side: both(ou, ov), lit, jit, tone: &TONE[z], keep, add, depth: near as u32 * 0x1_0001, fall: fall as u32 * 0x1_0001 };
                        // By hand where nearly all rows are, and only for pictures 240 wide.
                        #[cfg(target_arch = "xtensa")] { const { assert!(W == 240) }; let p = &raw const r as *const u8; if wide { crate::column::ground_far(p); top = y; pu = u; pv = v; pw = w; if top <= 0 { break; } continue; } if keep == 32 && z < 2 { if z == 0 { crate::column::ground_near(p) } else { crate::column::ground_mid(p) } top = y; pu = u; pv = v; pw = w; if top <= 0 { break; } continue; } }
                        if wide { column::<3, false>(&r) } else { match (z, keep == 32) { (0, true) => column::<0, true>(&r), (0, _) => column::<0, false>(&r), (1, true) => column::<1, true>(&r), (1, _) => column::<1, false>(&r), _ => column::<2, false>(&r) } }
                    }
                }
                top = y; pu = u; pv = v; pw = st.w as i32;
                if top <= 0 { break; }
            }
        }
    }
}
#[cfg(not(feature = "mono"))] static RECIP: [i32; 16] = { let mut t = [4096; 16]; let mut i = 1; while i < 16 { t[i] = 4096 / i as i32; i += 1; } t };

#[cfg(not(feature = "mono"))] #[repr(C)]
struct Run<'a> { f: *mut u32, z: isize, n: u32, row: u32, at: u32, step: u32, side: u32, lit: *const u16, jit: &'a [(u32, u32, u32); 4], tone: &'a [u8; 16], keep: u32, add: u32, depth: u32, fall: u32 }
#[cfg(not(feature = "mono"))]
/// Fills one two-pixel-wide run of ground, bottom to top. One copy per level of detail (3 is the coarse map) keeps every value in a register.
#[inline(never)]
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
unsafe fn column<const DETAIL: u8, const CLEAR: bool>(r: &Run) {
    unsafe {
        let (mut f, mut at, mut row, mut depth) = (r.f, r.at, r.row, r.depth); let (lit, jit) = (r.lit, r.jit.as_ptr()); let flat = 26 * r.keep >> 5; let end = f.wrapping_sub(r.n as usize * (W / 2));
        while f != end {
            let q = &*jit.add(row as usize & 3);
            // Nudging each sample by a dither pattern blends neighbouring colours.
            let c = at.wrapping_add(q.0); let i = if DETAIL == 3 { const { assert!(F == 128 && FR == F) }; (c >> 25) as usize * F + (c >> 9 & 127) as usize } else { (c >> 25 & 63) as usize * 64 + (c >> 9 & 63) as usize };
            let c = wide(*lit.add(i));
            let (a, b) = if DETAIL >= 2 { let c = c * flat + r.add; (c + q.1, c + q.2) } else {
                // Close by there is no haze, and nothing to take off the brightness.
                let texel = |k: u32| { let t = *r.tone.as_ptr().add((*GRASS.as_ptr().add((k >> 22 & 63) as usize * 64 + (k >> 6 & 63) as usize) & 15) as usize) as u32; if CLEAR { t } else { t * r.keep >> 5 } };
                let ka = c * texel(at) + r.add; let kb = if DETAIL == 1 { ka } else { c * texel(at.wrapping_add(r.side)) + r.add };
                (ka + q.1, kb + q.2)
            };
            let (a, b) = (a >> 5 & SPREAD, b >> 5 & SPREAD);
            *f = (a | a >> 16) & 0xffff | (b | b >> 16) << 16; *((f as isize + r.z) as *mut u32) = depth; depth = depth.wrapping_sub(r.fall);
            at = at.wrapping_add(r.step); row = row.wrapping_sub(1); f = f.wrapping_sub(W / 2);
        }
    }
}
