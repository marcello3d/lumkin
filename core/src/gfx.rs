//! Software 3D: gouraud triangles, 16-bit depth, ordered dithering to RGB565.
use crate::math::*;
use core::{cell::UnsafeCell, marker::PhantomData, sync::atomic::{AtomicU32, Ordering::*}};
/// Pixels per Cardputer pixel. Text, panels and icons are laid out for 240 by 135 and scaled up by this.
pub const S: usize = if cfg!(feature = "sharp") { match option_env!("LUMKIN_SCALE") { Some(s) => (s.as_bytes()[0] - b'0') as usize, None => 2 } } else { 1 };
/// The same, for sizes in pixels.
pub const SF: f32 = if MONO { 136. / 240. } else { S as f32 };
pub const MONO: bool = cfg!(feature = "mono");
pub const W: usize = if MONO { 136 } else { 240 * S };
pub const H: usize = if MONO { 80 } else { 135 * S };
/// How far down the picture the layout's first line sits.
pub const TOP: f32 = if MONO { 4. } else { 0. };
pub const NEAR: f32 = 0.35;
/// What a frame costs, counted only for the simulator's `tour`. On the Cardputer these calls are nothing at all.
pub mod count {
    pub const CMDS: usize = 0; pub const SAMPLES: usize = 1; pub const FLASH: usize = 2; pub const BAKED: usize = 3; pub const GROUND: usize = 4; pub const CARDS: usize = 5; pub const TRIS: usize = 6; pub const DISCS: usize = 7;
    #[cfg(feature = "count")] pub static N: [core::sync::atomic::AtomicU32; 8] = [const { core::sync::atomic::AtomicU32::new(0) }; 8];
    #[inline(always)] pub fn add(_k: usize, _n: u32) { #[cfg(feature = "count")] N[_k].fetch_add(_n, core::sync::atomic::Ordering::Relaxed); }
}

pub const OPAQUE: u8 = 0;
pub const ADD: u8 = 1;
pub const DARK: u8 = 2;
pub const HALF: u8 = 3;
/// Add a texture number from `tex` to draw a textured triangle.
pub const TEXTURED: u8 = 8;

static BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Offsets for the packed colour used by opaque spans: green 6.5 | red 5.6 | blue 5.5 bits, whole.fraction.
static SPREAD: [[u32; 4]; 4] = {
    let mut t = [[0; 4]; 4]; let mut i = 0;
    while i < 16 { let d = BAYER[i / 4][i % 4] as u32; t[i / 4][i % 4] = d << 22 | d << 12 | d << 1; i += 1; }
    t
};
/// Draws one opaque span. All three colours step in one register, refreshed every 16 pixels to stay exact.
/// Safety: `fb` and `zb` must be valid for `n` pixels. `x` only aligns the dither pattern.
#[inline(always)]
unsafe fn span(mut fb: *mut u16, mut zb: *mut u16, x: usize, n: usize, row: &[u32; 4], mut w: u32, dw: u32, mut c: [i32; 3], dc: [i32; 3]) {
    // Channels arrive as 8.16. Green keeps 6.5 bits, red 5.6, blue 5.5.
    let join = |c: &[i32; 3]| ((c[1] >> 13) << 21).wrapping_add((c[0] >> 13) << 10).wrapping_add(c[2] >> 14) as u32;
    let step = join(&dc);
    let mut left = n; let mut k = x & 3;
    while left > 0 {
        let mut m = if left < 16 { left } else { 16 }; left -= m;
        let mut v = join(&c);
        for i in 0..3 { c[i] = c[i].wrapping_add(dc[i] << 4); }
        macro_rules! dot { ($i:expr, $k:expr) => { {
            let z = w >> 14;
            if z >= *zb.add($i) as u32 { *zb.add($i) = z as u16; let t = v.wrapping_add(*row.get_unchecked($k)) >> 5; *fb.add($i) = (t & 0xf81f | t >> 16 & 0x7e0) as u16; }
            w = w.wrapping_add(dw); v = v.wrapping_add(step);
        } } }
        unsafe {
            while m > 0 && k != 0 { dot!(0, k); fb = fb.add(1); zb = zb.add(1); k = (k + 1) & 3; m -= 1; }
            while m >= 4 { dot!(0, 0); dot!(1, 1); dot!(2, 2); dot!(3, 3); fb = fb.add(4); zb = zb.add(4); m -= 4; }
            while m > 0 { dot!(0, k); fb = fb.add(1); zb = zb.add(1); k += 1; m -= 1; }
        }
        k &= 3;
    }
}
/// Like `span`, plus a texture stepped in straight lines (16.16 texels).
#[inline(always)]
unsafe fn span_flat(fb: *mut u16, zb: *mut u16, x: usize, n: usize, row: &[u32; 4], mut w: u32, dw: u32, mut c: [i32; 3], dc: [i32; 3], tex: &[u8; 4096], ramp: &[u32; 16], (mut u, mut v): (i32, i32), (du, dv): (i32, i32)) {
    let join = |c: &[i32; 3]| ((c[1] >> 13) << 21).wrapping_add((c[0] >> 13) << 10).wrapping_add(c[2] >> 14) as u32;
    let step = join(&dc); let mut i = 0;
    while i < n {
        let m = if n - i < 16 { n - i } else { 16 }; let mut p = join(&c);
        for k in 0..3 { c[k] = c[k].wrapping_add(dc[k] << 4); }
        for j in i..i + m { unsafe {
            let z = w >> 14;
            if z >= *zb.add(j) as u32 {
                *zb.add(j) = z as u16;
                let t = *tex.get_unchecked((v >> 10 & 0xfc0 | u >> 16 & 63) as usize);
                let t = p.wrapping_add(*row.get_unchecked(x + j & 3)).wrapping_add(*ramp.get_unchecked(t as usize & 15)) >> 5;
                *fb.add(j) = (t & 0xf81f | t >> 16 & 0x7e0) as u16;
            }
            w = w.wrapping_add(dw); p = p.wrapping_add(step); u = u.wrapping_add(du); v = v.wrapping_add(dv);
        } }
        i += m;
    }
}
/// Like `span`, plus a texture. `uvw` gives u*w, v*w and w at the first pixel, `d` their steps; perspective is corrected every 16 pixels.
#[inline(always)]
unsafe fn span_tex(fb: *mut u16, zb: *mut u16, x: usize, n: usize, row: &[u32; 4], mut w: u32, dw: u32, mut c: [i32; 3], dc: [i32; 3], tex: &[u8; 4096], ramp: &[u32; 16], mut uvw: V3, d: V3) {
    let join = |c: &[i32; 3]| ((c[1] >> 13) << 21).wrapping_add((c[0] >> 13) << 10).wrapping_add(c[2] >> 14) as u32;
    let step = join(&dc);
    let q = recip(uvw.z); let (mut u, mut v) = ((uvw.x * q * 4096.0) as i32, (uvw.y * q * 4096.0) as i32);
    let mut i = 0;
    while i < n {
        let m = if n - i < 16 { n - i } else { 16 };
        let mut p = join(&c);
        for k in 0..3 { c[k] = c[k].wrapping_add(dc[k] << 4); }
        uvw = uvw + d * m as f32;
        let q = recip(if uvw.z > 60.0 { uvw.z } else { 60.0 }); let (nu, nv) = ((uvw.x * q * 4096.0) as i32, (uvw.y * q * 4096.0) as i32);
        let (du, dv) = if m == 16 { (nu.wrapping_sub(u) >> 4, nv.wrapping_sub(v) >> 4) } else { let r = recip(m as f32); ((nu.wrapping_sub(u) as f32 * r) as i32, (nv.wrapping_sub(v) as f32 * r) as i32) };
        for j in i..i + m { unsafe {
            let z = w >> 14;
            if z >= *zb.add(j) as u32 {
                *zb.add(j) = z as u16;
                let t = *tex.get_unchecked((v >> 10 & 0xfc0 | u >> 16 & 63) as usize);
                let t = p.wrapping_add(*row.get_unchecked(x + j & 3)).wrapping_add(*ramp.get_unchecked(t as usize & 15)) >> 5;
                *fb.add(j) = (t & 0xf81f | t >> 16 & 0x7e0) as u16;
            }
            w = w.wrapping_add(dw); p = p.wrapping_add(step); u = u.wrapping_add(du); v = v.wrapping_add(dv);
        } }
        u = nu; v = nv; i += m;
    }
}
/// Screen vertex. `w` is scaled 1/z (0 means behind the near plane).
#[derive(Clone, Copy, Default)]
pub struct Sv { pub x: f32, pub y: f32, pub w: f32, pub c: V3, pub u: i16, pub v: i16 }
impl Sv { /// Texture position in 1/16 texels.
    #[inline] pub fn uv(self, u: i16, v: i16) -> Sv { Sv { u, v, ..self } } }

/// The most that haze may hide of anything.
pub const THICK: f32 = if MONO { 1.0 } else { 0.85 };
pub struct Env {
    pub sun_dir: V3, pub sun: V3, pub sky_amb: V3, pub gnd_amb: V3,
    pub zenith: V3, pub horizon: V3, pub abyss: V3,
    pub fog0: f32, pub fog1: f32,
    pub lamp_pos: V3, pub lamp: V3,
}
/// One finished piece of drawing work, in screen space.
#[derive(Clone, Copy)]
enum Cmd { Tri(u8, Sv, Sv, Sv), Disc { x: f32, y: f32, r: f32, c: V3, soft: u8, w: u16 }, Dot { x: i16, y: i16, size: i16, w: u16, c: u16 }, Land(*const crate::land::View), Card(crate::trees::Card), Sky { fy: f32, uy: f32, z: V3, h: V3, a: V3 } }
/// The pixels being drawn. Raw pointers, because on the device another core fills them while this one plans.
#[derive(Clone, Copy)]
struct Target { fb: *mut u16, zb: *mut u16 }
const QLEN: usize = 128;
/// Shares drawing between two cores. The planning core fills the ring; both cores then run every
/// command, each only on its own rows, so order is kept and no pixel is ever touched by both.
/// Rows above `split` belong to the planner (`tail[0]`), the rest to the helper (`tail[1]`).
pub struct Queue { cmds: UnsafeCell<[Cmd; QLEN]>, target: UnsafeCell<Target>, head: AtomicU32, tail: [AtomicU32; 2], split: AtomicU32,
    /// Cycles the planner spent painting its rows, and waiting for the helper, since `begin`.
    pub own: AtomicU32, pub wait: AtomicU32, base: AtomicU32, late: AtomicU32, clock: fn() -> u32 }
// Safety: a slot is written only after both tails have passed it, and the indices are published with Release.
unsafe impl Sync for Queue {}
impl Queue {
    pub const fn new(clock: fn() -> u32) -> Queue {
        Queue { cmds: UnsafeCell::new([Cmd::Dot { x: 0, y: 0, size: 0, w: 0, c: 0 }; QLEN]), target: UnsafeCell::new(Target { fb: core::ptr::null_mut(), zb: core::ptr::null_mut() }), head: AtomicU32::new(0), tail: [AtomicU32::new(0), AtomicU32::new(0)], split: AtomicU32::new(H as u32 / 3), own: AtomicU32::new(0), wait: AtomicU32::new(0), base: AtomicU32::new(0), late: AtomicU32::new(H as u32 / 2), clock }
    }
    /// Rows the planner takes once the sky and ground are done.
    pub fn rows(&self) -> u32 { self.late.load(Relaxed) }
    fn timed(&self, c: &AtomicU32, t: u32) { c.store(c.load(Relaxed).wrapping_add((self.clock)().wrapping_sub(t)), Relaxed); }
    /// The helper core's part of one command. Returns false if there was nothing to do. Call from one core only.
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    pub fn work(&self) -> bool { self.step(1) }
    #[inline(always)] fn step(&self, who: usize) -> bool {
        let t = self.tail[who].load(Relaxed);
        if t == self.head.load(Acquire) { return false; }
        // The split only moves while the ring is empty.
        let m = self.split.load(Relaxed) as i32; let (lo, hi) = if who == 0 { (0, m) } else { (m, H as i32) };
        unsafe { (*self.target.get()).run(&(*self.cmds.get().cast::<Cmd>().add(t as usize % QLEN)), lo, hi); }
        self.tail[who].store(t.wrapping_add(1), Release); true
    }
    #[inline] fn push(&self, c: Cmd) {
        let h = self.head.load(Relaxed); let full = |t: &AtomicU32| h.wrapping_sub(t.load(Acquire)) >= QLEN as u32;
        while full(&self.tail[0]) || full(&self.tail[1]) { let t = (self.clock)(); if self.step(0) { self.timed(&self.own, t); } else { core::hint::spin_loop(); self.timed(&self.wait, t); } }
        unsafe { *self.cmds.get().cast::<Cmd>().add(h as usize % QLEN) = c; }
        self.head.store(h.wrapping_add(1), Release);
    }
    /// Paints the planner's rows, then waits for the helper.
    fn finish(&self) {
        let h = self.head.load(Relaxed); let t = (self.clock)();
        while self.step(0) {}
        self.timed(&self.own, t); let t = (self.clock)();
        while self.tail[1].load(Acquire) != h { core::hint::spin_loop(); }
        self.timed(&self.wait, t);
    }
    /// Once a frame, with the ring empty. Waits up to the end of the ground are the same whatever the split, so only later ones count:
    /// long ones mean the helper has too many rows, none at all means it could take more.
    fn balance(&self) {
        let (m, w) = (self.late.load(Relaxed), self.wait.load(Relaxed).wrapping_sub(self.base.load(Relaxed)));
        self.late.store(if w > 260_000 { (m + 2).min(H as u32 - 8) } else if w < 120_000 { m.saturating_sub(1).max(4) } else { m }, Relaxed);
    }
}
pub struct Gfx<'a> {
    fb: *mut u16, t: Target, q: Option<&'a Queue>, _own: PhantomData<&'a mut [u16]>, pub env: Env,
    pub eye: V3, pub rt: V3, pub fw: V3, pub cy: f32, pub focal: f32, pub tris: u32,
    /// 1 is full detail. Lower values simplify small and distant things.
    pub detail: f32, fog_k: f32,
    /// Drawing goes into a film (see `reel.rs`), not into the picture.
    #[cfg(feature = "mono")] pub film: bool,
    /// Nothing farther ahead than this is drawn: fog hides it.
    #[cfg(feature = "mono")] pub end: f32,
    /// Films or lights wait to be shown, see `reel::flush`.
    #[cfg(feature = "mono")] pub wait: bool,
    #[cfg(feature = "mono")] ink: crate::grey::Paint, #[cfg(feature = "mono")] fine: crate::grey::Paint,
}
/// Writes one pixel of a picture as it is laid out: 16 bits of colour, or on the Playdate a byte of brightness.
#[inline] pub fn put(fb: &mut [u16], k: usize, c: V3) { if MONO { let p = &mut fb[k / 2]; let l = (((c.x * 77. + c.y * 151. + c.z * 28.) as i32 >> 8).clamp(0, 255) & 0xfe) as u16; *p = if k & 1 == 0 { *p & 0xff00 | l } else { *p & 0xff | l << 8 }; } else { fb[k] = pack(c); } }
/// A colour as the picture holds it. On the Playdate that is its brightness, 0 to 255, moved a little for its hue.
#[inline] pub fn pack(c: V3) -> u16 {
    #[cfg(feature = "mono")] return (crate::mono::tone().soft(&c) >> 16) as u16;
    #[cfg(not(feature = "mono"))] {
    let r = clamp(c.x, 0., 255.) as u16; let g = clamp(c.y, 0., 255.) as u16; let b = clamp(c.z, 0., 255.) as u16;
    (r >> 3) << 11 | (g >> 2) << 5 | b >> 3
    }
}
#[inline] fn unpack(p: u16) -> (i32, i32, i32) { ((p >> 11) as i32, (p >> 5 & 63) as i32, (p & 31) as i32) }
pub const fn rgb(h: u32) -> V3 { v3((h >> 16 & 255) as f32, (h >> 8 & 255) as f32, (h & 255) as f32) }

impl Target {
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    unsafe fn run(&self, c: &Cmd, lo: i32, hi: i32) { unsafe { match c {
        Cmd::Tri(OPAQUE, a, b, c) => self.tri::<OPAQUE>(a, b, c, 0, lo, hi), Cmd::Tri(ADD, a, b, c) => self.tri::<ADD>(a, b, c, 0, lo, hi),
        Cmd::Tri(DARK, a, b, c) => self.tri::<DARK>(a, b, c, 0, lo, hi), Cmd::Tri(HALF, a, b, c) => self.tri::<HALF>(a, b, c, 0, lo, hi),
        // Texture detail fades with distance, then stops: it would only shimmer.
        Cmd::Tri(m, a, b, c) => { let n = a.w.max(b.w).max(c.w); let size = abs((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)); if n < 950.0 || size < 14.0 { self.tri::<OPAQUE>(a, b, c, 0, lo, hi) } else { self.tri::<TEXTURED>(a, b, c, (m & 3) | if n > 2600.0 { 0 } else if n > 1500.0 { 4 } else { 8 }, lo, hi) } }
        &Cmd::Disc { x, y, r, c, soft, w } => self.disc(x, y, r, c, soft, w, lo, hi),
        &Cmd::Dot { x, y, size, w, c } => for j in (y as i32).max(lo)..(y as i32 + size as i32).min(hi) { for i in x..x + size {
            if i >= 0 && (i as usize) < W { let k = j as usize * W + i as usize; if *self.zb.add(k) <= w { *self.fb.add(k) = c; } }
        } },
        Cmd::Card(t) => t.paint(self.fb, self.zb, lo, hi),
        &Cmd::Land(v) => if !MONO { (*v).paint(self.fb, self.zb) },
        &Cmd::Sky { fy, uy, z, h, a } => self.sky(fy, uy, z, h, a, lo, hi),
    } } }
    /// Vertical sky gradient that follows camera pitch; clears depth.
    unsafe fn sky(&self, fwy: f32, uy: f32, zenith: V3, horizon: V3, abyss: V3, lo: i32, hi: i32) {
        let (lo, hi) = (lo as usize, hi as usize);
        // Safety: rows lo..hi belong to this core alone.
        let (fb, zb) = unsafe { (core::slice::from_raw_parts_mut(self.fb.add(lo * W), (hi - lo) * W), core::slice::from_raw_parts_mut(self.zb.add(lo * W), (hi - lo) * W)) }; zb.fill(0);
        for y in lo..hi {
            let e = fwy + uy * (H as f32 * 0.5 - y as f32);
            let c = if e > 0.0 { let t = clamp(e * 1.9, 0., 1.); horizon.lerp(zenith, t * (2.0 - t)) }
                else { horizon.lerp(abyss, clamp(-e * 2.2, 0., 1.)) };
            let row = &mut fb[(y - lo) * W..(y - lo + 1) * W];
            let (r, g, b) = (c.x as i32, c.y as i32, c.z as i32);
            let mut pat = [0u16; 4];
            for (x, p) in pat.iter_mut().enumerate() {
                let d = BAYER[y & 3][x];
                *p = (((r + d / 2) >> 3).min(31) << 11 | ((g + d / 4) >> 2).min(63) << 5 | ((b + d / 2) >> 3).min(31)) as u16;
            }
            for q in row.chunks_exact_mut(4) { q.copy_from_slice(&pat); }
        }
    }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    unsafe fn tri<const MODE: u8>(&self, a: &Sv, b: &Sv, c: &Sv, kind: u8, lo: i32, hi: i32) {
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        let (mut p, mut q, mut r) = (a, b, c);
        if p.y > q.y { core::mem::swap(&mut p, &mut q); }
        if q.y > r.y { core::mem::swap(&mut q, &mut r); }
        if p.y > q.y { core::mem::swap(&mut p, &mut q); }
        let y0 = (clamp(p.y + 0.5, 0.0, H as f32)) as i32;
        let y1 = (clamp(r.y + 0.5, 0.0, H as f32)) as i32;
        let wf = W as f32;
        if y0 >= y1 || y0 >= hi || y1 <= lo || (a.x < 0. && b.x < 0. && c.x < 0.) || (a.x > wf && b.x > wf && c.x > wf) { return; }
        const FAR: f32 = 8000.0;
        for v in [a, b, c] { if abs(v.x) > FAR || abs(v.y) > FAR { return; } }
        // Everything below is planned once per triangle in floats, then stepped in integers:
        // depth as 18.14 and colours as 8.16. Intermediate sums may wrap; results in range do not.
        let mut gr = [(0i32, 0i32); 4];
        let at = [a.w, a.c.x, a.c.y, a.c.z];
        const K: [f32; 4] = [16384.0, 65536.0, 65536.0, 65536.0];
        if abs(area) >= 3.0 {
            let ia = recip(area);
            let (e1y, e2y, e1x, e2x) = ((b.y - a.y) * ia, (c.y - a.y) * ia, (b.x - a.x) * ia, (c.x - a.x) * ia);
            let du = [b.w - a.w, b.c.x - a.c.x, b.c.y - a.c.y, b.c.z - a.c.z]; let dv = [c.w - a.w, c.c.x - a.c.x, c.c.y - a.c.y, c.c.z - a.c.z];
            for n in 0..4 { gr[n] = (((du[n] * e2y - dv[n] * e1y) * K[n]) as i32, ((dv[n] * e1x - du[n] * e2x) * K[n]) as i32); }
        }
        let mut tw = [V3::default(); 3];
        let far = kind >> 2; let amp = if MODE == TEXTURED { crate::tex::AMP[kind as usize & 3] >> far } else { 0 };
        if MODE == TEXTURED && !{ let hi = a.w.max(b.w).max(c.w); hi - a.w.min(b.w).min(c.w) < hi * 0.14 } {
            // u*w, v*w and w are flat across the screen, so they can be stepped.
            let f = |s: &Sv| v3(s.u as f32 * s.w, s.v as f32 * s.w, s.w); let (fa, fb, fc) = (f(a), f(b), f(c));
            let ia = recip(area); let (e, g) = (fb - fa, fc - fa);
            tw[1] = (e * (c.y - a.y) - g * (b.y - a.y)) * ia; tw[2] = (g * (b.x - a.x) - e * (c.x - a.x)) * ia; tw[0] = fa;
            if abs(area) < 3.0 { tw[1] = V3::default(); tw[2] = V3::default(); }
        }
        // When depth hardly changes across the triangle, straight-line texture steps look the same and cost far less.
        let flat = MODE == TEXTURED && { let hi = a.w.max(b.w).max(c.w); hi - a.w.min(b.w).min(c.w) < hi * 0.14 };
        let (mut ug, mut vg) = ((0i32, 0i32), (0i32, 0i32));
        if flat {
            let ia = recip(area) * 4096.0; let (e2y, e1y, e1x, e2x) = ((c.y - a.y) * ia, (b.y - a.y) * ia, (b.x - a.x) * ia, (c.x - a.x) * ia);
            let (u1, u2, v1, v2) = ((b.u as i32 - a.u as i32) as f32, (c.u as i32 - a.u as i32) as f32, (b.v as i32 - a.v as i32) as f32, (c.v as i32 - a.v as i32) as f32);
            ug = ((u1 * e2y - u2 * e1y) as i32, (u2 * e1x - u1 * e2x) as i32); vg = ((v1 * e2y - v2 * e1y) as i32, (v2 * e1x - v1 * e2x) as i32);
        }
        // Attribute values at pixel (0, y0), found by stepping back from the nearest pixel to `a`.
        let (ax, ay) = (floor(a.x), floor(a.y));
        let (fx, fy, ix, iy) = (ax + 0.5 - a.x, ay + 0.5 - a.y, ax as i32, ay as i32);
        let mut start = [0i32; 4];
        for n in 0..4 {
            let at = if n > 0 { at[n] - (amp / 2) as f32 } else { at[n] };
            let near = (at * K[n]) as i32 + (fx * gr[n].0 as f32 + fy * gr[n].1 as f32) as i32;
            start[n] = near.wrapping_sub(gr[n].0.wrapping_mul(ix)).wrapping_add(gr[n].1.wrapping_mul(y0 - iy));
        }
        // Edges as 16.16, offset by half a pixel so truncation picks covered pixel centres.
        let edge = |s: &Sv, t: &Sv, y: i32| {
            let d = t.y - s.y; let m = if d > 1e-3 { clamp((t.x - s.x) * recip(d), -FAR, FAR) } else { 0.0 };
            ((clamp(s.x + (y as f32 + 0.5 - s.y) * m, -FAR, FAR) * 65536.0) as i32 + 0x8000, (m * 65536.0) as i32)
        };
        let ym = (clamp(q.y + 0.5, 0.0, H as f32)) as i32;
        let (mut lx, ld) = edge(p, r, y0);
        let top: i32 = 243 - amp << 16; let low: i32 = if MODE == OPAQUE || MODE == TEXTURED { 3 << 16 } else { 0 };
        for (from, to, s0, s1) in [(y0, ym, p, q), (ym, y1, q, r)] {
            if from >= to { continue; }
            let (mut sx, sd) = edge(s0, s1, from);
            // Skip the other core's rows by the same integer steps it takes, so both halves meet exactly.
            let skip = (lo.min(to) - from).max(0);
            if skip > 0 { lx = lx.wrapping_add(ld.wrapping_mul(skip)); sx = sx.wrapping_add(sd.wrapping_mul(skip)); for n in 0..4 { start[n] = start[n].wrapping_add(gr[n].1.wrapping_mul(skip)); } }
            for y in from + skip..to.min(hi) {
                let (l, e) = if lx < sx { (lx >> 16, sx >> 16) } else { (sx >> 16, lx >> 16) };
                lx = lx.wrapping_add(ld); sx = sx.wrapping_add(sd);
                let (x0, x1) = (if l < 0 { 0 } else { l }, if e > W as i32 { W as i32 } else { e });
                let v = start;
                for n in 0..4 { start[n] = v[n].wrapping_add(gr[n].1); }
                if x0 >= x1 { continue; }
                let m = x1 - x0 - 1;
                let w = v[0].wrapping_add(gr[0].0.wrapping_mul(x0)).max(0);
                let mut c0 = [0i32; 3]; let mut dc = [gr[1].0, gr[2].0, gr[3].0];
                for n in 0..3 {
                    let s = v[n + 1].wrapping_add(dc[n].wrapping_mul(x0)); let e = s.wrapping_add(dc[n].wrapping_mul(m));
                    // Rounding on thin triangles can overshoot; pull both ends back into range.
                    if s < low || s > top || e < low || e > top { let t = s.clamp(low, top); dc[n] = if m > 0 { ((e.clamp(low, top) - t) as f32 * recip(m as f32)) as i32 } else { 0 }; c0[n] = t; } else { c0[n] = s; }
                }
                let at = y as usize * W + x0 as usize; let len = (m + 1) as usize; count::add(count::TRIS, len as u32);
                debug_assert!(at + len <= W * H);
                // Safety: 0 <= y < H and 0 <= x0 < x1 <= W, and `new` checked that both buffers hold W * H pixels.
                let (fb, zb) = unsafe { (self.fb.add(at), self.zb.add(at)) };
                if MODE == OPAQUE { unsafe { span(fb, zb, x0 as usize, len, &SPREAD[y as usize & 3], w as u32, gr[0].0 as u32, c0, dc) }; continue; }
                if flat {
                    let k = kind as usize & 3; let (dx, dy) = (x0 - ix, y - iy);
                    let u = (a.u as i32 * 4096).wrapping_add(ug.0.wrapping_mul(dx)).wrapping_add(ug.1.wrapping_mul(dy)); let v = (a.v as i32 * 4096).wrapping_add(vg.0.wrapping_mul(dx)).wrapping_add(vg.1.wrapping_mul(dy));
                    unsafe { span_flat(fb, zb, x0 as usize, len, &SPREAD[y as usize & 3], w as u32, gr[0].0 as u32, c0, dc, &crate::tex::TEX[k], &crate::tex::RAMP[k][far as usize], (u, v), (ug.0, vg.0)) }; continue;
                }
                if MODE == TEXTURED {
                    let k = kind as usize & 3; let uvw = tw[0] + tw[1] * (x0 as f32 + 0.5 - a.x) + tw[2] * (y as f32 + 0.5 - a.y);
                    unsafe { span_tex(fb, zb, x0 as usize, len, &SPREAD[y as usize & 3], w as u32, gr[0].0 as u32, c0, dc, &crate::tex::TEX[k], &crate::tex::RAMP[k][far as usize], uvw, tw[1]) }; continue;
                }
                let (mut w, row) = (w, &BAYER[y as usize & 3]);
                for i in 0..len {
                    let (px, z) = unsafe { (&mut *fb.add(i), *zb.add(i)) };
                    if (w as u32 >> 14) as u16 >= z {
                        let d = row[(x0 as usize + i) & 3];
                        let (sr, sg, sb) = ((c0[0] + (d << 15) >> 19).min(31), (c0[1] + (d << 14) >> 18).min(63), (c0[2] + (d << 15) >> 19).min(31));
                        let (r, gg, b) = unpack(*px);
                        let (r, gg, b) = match MODE {
                            ADD => ((r + sr).min(31), (gg + sg).min(63), (b + sb).min(31)),
                            DARK => { let k = 32 - sr; (r * k >> 5, gg * k >> 5, b * k >> 5) }
                            _ => { let mix = |under: i32, c: i32| under + 3 * (c >> 16) >> 2; (mix(r << 3 | r >> 2, c0[0]) + (d >> 1) >> 3, mix(gg << 2 | gg >> 4, c0[1]) + (d >> 2) >> 2, mix(b << 3 | b >> 2, c0[2]) + (d >> 1) >> 3) }
                        }; let (r, gg, b) = match MODE { HALF => (r.min(31), gg.min(63), b.min(31)), _ => (r, gg, b)
                        };
                        *px = (r << 11 | gg << 5 | b) as u16;
                    }
                    w = w.wrapping_add(gr[0].0); for n in 0..3 { c0[n] = c0[n].wrapping_add(dc[n]); }
                }
            }
        }
    }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    unsafe fn disc(&self, cx: f32, cy: f32, r: f32, c: V3, soft: u8, w: u16, lo: i32, hi: i32) {
        let (y0, y1) = (clamp(cy - r, lo as f32, hi as f32) as usize, clamp(cy + r + 1., lo as f32, hi as f32) as usize);
        let (ir, solid) = (recip(r * r), pack(c));
        let (mr, mg, mb) = (clamp(c.x, 0., 255.) as i32, clamp(c.y, 0., 255.) as i32, clamp(c.z, 0., 255.) as i32);
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - cy;
            let half = sqrt(r * r - dy * dy);
            let (x0, x1) = (clamp(cx - half + 0.5, 0., W as f32) as usize, clamp(cx + half + 0.5, 0., W as f32) as usize);
            if x0 >= x1 { continue; } count::add(count::DISCS, (x1 - x0) as u32);
            // Safety: this row belongs to this core alone.
            let (fb, zb) = unsafe { (core::slice::from_raw_parts_mut(self.fb.add(y * W), W), core::slice::from_raw_parts_mut(self.zb.add(y * W), W)) };
            // Brightness falls with squared distance; step it with two additions per pixel (16.16).
            let dx = x0 as f32 + 0.5 - cx;
            let mut k = ((1.0 - (dx * dx + dy * dy) * ir) * 65536.0) as i32;
            let mut dk = (-(2.0 * dx + 1.0) * ir * 65536.0) as i32; let ddk = (-2.0 * ir * 65536.0) as i32;
            let by4 = BAYER[y & 3];
            for (x, (px, z)) in (x0..x1).zip(fb[x0..x1].iter_mut().zip(zb[x0..x1].iter_mut())) {
                if *z <= w {
                    if soft == 0 { *px = solid; } else if soft == 3 { *px = solid; *z = w; } else if soft == 2 { if k > 0 {
                        let q = ((k >> 8) * (k >> 8) >> 8) * 3 >> 2; let q = (q + by4[x & 3] / 2 >> 3).min(32); let (r, g, b) = unpack(*px); let (tr, tg, tb) = unpack(solid);
                        *px = (r + ((tr - r) * q >> 5) << 11 | g + ((tg - g) * q >> 5) << 5 | b + ((tb - b) * q >> 5)) as u16;
                    } } else if k > 0 {
                        let q = (k >> 8) * (k >> 8) >> 8; let d = by4[x & 3];
                        let (r, g, b) = unpack(*px);
                        *px = ((r + ((mr * q >> 8) + d / 2 >> 3)).min(31) << 11 | (g + ((mg * q >> 8) + d / 4 >> 2)).min(63) << 5 | (b + ((mb * q >> 8) + d / 2 >> 3)).min(31)) as u16;
                    }
                }
                k += dk; dk += ddk;
            }
        }
    }
}

/// How much room the picture needs: on the Playdate a pixel is one byte.
pub const FB: usize = if MONO { W * H / 2 } else { W * H };
impl<'a> Gfx<'a> {
    pub fn new(fb: &'a mut [u16], zb: &'a mut [u16], env: Env, q: Option<&'a Queue>) -> Self {
        assert!(fb.len() >= FB && zb.len() >= W * H);
        #[cfg(feature = "mono")] crate::mono::begin();
        let fog_k = 1.0 / (env.fog1 - env.fog0);
        let t = Target { fb: fb.as_mut_ptr(), zb: zb.as_mut_ptr() };
        if let Some(q) = q { q.finish(); unsafe { *q.target.get() = t; } q.own.store(0, Relaxed); q.wait.store(0, Relaxed); q.split.store(H as u32 / 2, Relaxed); }
        Gfx { fog_k, fb: t.fb, t, q, _own: PhantomData, env, eye: V3::default(), rt: v3(1., 0., 0.), fw: v3(0., 0., 1.), cy: H as f32 * 0.5, focal: 150.0 * SF, tris: 0, detail: 1.0, #[cfg(feature = "mono")] film: false, #[cfg(feature = "mono")] end: 1e9, #[cfg(feature = "mono")] wait: false,
            #[cfg(feature = "mono")] ink: crate::grey::Paint { fb: t.fb as *mut u8, zb: t.zb, who: 0, tone: crate::mono::tone(), bare: false, w: W, h: H, fine: false },
            #[cfg(feature = "mono")] fine: { crate::crisp::begin(); let (fb, zb) = crate::crisp::buffers(); crate::grey::Paint { fb, zb, who: 1, tone: crate::mono::tone(), bare: false, w: crate::crisp::FW, h: crate::crisp::FH, fine: true } } }
    }
    /// The Playdate has one core, so nothing is queued: things are painted as they come.
    #[cfg(feature = "mono")] fn emit(&mut self, c: Cmd) { match c { Cmd::Sky { .. } => self.ink.bare = true, Cmd::Disc { soft: 0..=2, .. } => {} _ => self.ink.bare = false } let p = &self.ink; unsafe { match c {
        Cmd::Tri(m, a, b, c) => p.tri(m, &a, &b, &c, (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)), Cmd::Disc { x, y, r, c, soft, w } => { if soft < 3 || p.who == 0 { p.disc(x, y, r, c, soft, w); } if if soft == 3 { p.who != 0 } else { crate::crisp::near(y - r, y + r) } { const K: f32 = crate::crisp::K; self.fine.disc(x * K, y * K, r * K, c, soft, w); } } Cmd::Dot { .. } => {}
        Cmd::Land(_) => {} Cmd::Card(t) => t.paint(self.t.fb, self.t.zb, 0, H as i32), Cmd::Sky { fy, uy, z, h, a } => p.sky(fy, uy, z, h, a, false),
    } } }
    #[cfg(not(feature = "mono"))] #[inline] fn emit(&mut self, c: Cmd) { count::add(count::CMDS, 1); match self.q { Some(q) => q.push(c), None => unsafe { self.t.run(&c, 0, H as i32) } } }
    /// Waits for queued work, then allows drawing straight into the picture (text, panels, fades).
    pub(crate) fn px(&mut self) -> &mut [u16] {
        if let Some(q) = self.q { q.finish(); }
        // Safety: `new` checked the length and holds the borrow; the painter is idle now.
        unsafe { core::slice::from_raw_parts_mut(self.fb, FB) }
    }
    /// The picture and its depths, for shapes that paint themselves. Only where one core does it all.
    #[cfg(feature = "mono")] pub(crate) fn raw(&mut self) -> (*mut u8, *mut u16) { self.ink.bare = false; (self.ink.fb, self.t.zb) }
    /// Whether a character is being drawn, and what brightness colours get now.
    #[cfg(feature = "mono")] pub(crate) fn whom(&self) -> (bool, crate::grey::Tone) { (self.ink.who != 0, self.ink.tone) }
    /// The same for what is painted onto the empty sky and leaves no depth.
    #[cfg(feature = "mono")] pub(crate) fn sky_raw(&mut self) -> *mut u8 { self.ink.fb }
    pub fn planned(&self) -> u32 { self.q.map_or(0, |q| (q.clock)().wrapping_sub(q.own.load(Relaxed)).wrapping_sub(q.wait.load(Relaxed))) }
    /// A speck of something solid: a filled circle that hides what is behind it.
    pub fn speck(&mut self, p: V3, r: f32, c: V3) { #[cfg(feature = "mono")] if self.film { return crate::reel::spot(self, p, r, c, 0); } let q = self.project(p, c); if q.w > 0.0 { self.tris += 1; self.disc(q.x, q.y, r, c, 3, q.w as u16); } }
    /// A tree, drawn as a picture that faces the camera.
    pub fn card(&mut self, c: crate::trees::Card) { self.tris += 1; self.emit(Cmd::Card(c)); }
    /// Ends the frame: every pixel is done when this returns.
    /// Between these two calls everything drawn is a character, and gets an outline in black and white.
    pub fn who(&mut self) {
        #[cfg(feature = "mono")] { self.ink.who = 1; }
    }
    pub fn who_end(&mut self) {
        #[cfg(feature = "mono")] { self.ink.who = 0; }
    }
    pub fn finish(&mut self) { #[cfg(feature = "mono")] if self.wait { crate::reel::flush(self); } self.px(); if let Some(q) = self.q { q.balance(); } }
    /// Paints the ground. `view` and its grid must stay untouched until the frame is finished.
    pub fn land(&mut self, view: &mut crate::land::View, grid: &crate::land::Grid) { view.plan(grid, &self.env, self.eye, self.fw, self.rt, self.focal, self.cy, self.detail); #[cfg(feature = "mono")] { let (_, zb) = self.raw(); unsafe { view.paint(self.t.fb, zb); } }
        #[cfg(not(feature = "mono"))] { self.px(); self.emit(Cmd::Land(view)); self.share(); } }
    /// Sky and ground cost both cores the same, so they are split evenly. From here on the planner is busy planning and takes fewer rows.
    pub fn share(&mut self) { self.px(); if let Some(q) = self.q { q.base.store(q.wait.load(Relaxed), Relaxed); q.split.store(q.late.load(Relaxed), Relaxed); } }
    pub fn look(&mut self, eye: V3, target: V3) {
        self.eye = eye;
        // Pitch is a vertical slide of the picture, as with a shift lens: upright things stay upright and columns stay columns.
        let d = target - eye; let flat = sqrt(d.x * d.x + d.z * d.z).max(0.05);
        self.fw = v3(d.x, 0., d.z).norm(); self.rt = v3(self.fw.z, 0., -self.fw.x);
        self.cy = H as f32 * 0.5 + clamp(d.y * recip(flat), -1.1, 1.1) * self.focal;
    }
    #[cfg_attr(not(feature = "mono"), inline)] #[cfg_attr(feature = "mono", inline(never))] pub fn project(&self, p: V3, c: V3) -> Sv {
        #[cfg(feature = "mono")] if self.film { return crate::reel::corner(p, c); }
        let d = p - self.eye;
        let z = d.dot(self.fw);
        if z < NEAR { return Sv::default(); }
        let iz = recip(z);
        Sv { x: W as f32 * 0.5 + d.dot(self.rt) * self.focal * iz, y: self.cy - d.y * self.focal * iz, w: iz * (65000.0 * NEAR), c, u: 0, v: 0 }
    }
    #[inline] pub fn fog(&self, p: V3, c: V3) -> V3 {
        let e = &self.env;
        let f = clamp(((p - self.eye).dot(self.fw) - e.fog0) * self.fog_k, 0.0, THICK);
        #[cfg(feature = "mono")] if self.film { return c; }
        c.lerp(e.horizon, f)
    }
    pub fn shade(&self, p: V3, n: V3, base: V3) -> V3 {
        let e = &self.env;
        let d = n.dot(e.sun_dir);
        let d = if d < 0.0 { 0.0 } else { d };
        let h = n.y * 0.5 + 0.5;
        let mut l = e.gnd_amb.lerp(e.sky_amb, h) + e.sun * d;
        let v = e.lamp_pos - p;
        let q = v.dot(v);
        if q < 30.0 { let a = recip(1.0 + q * 0.55) - 0.057; if a > 0.0 { l = l + e.lamp * a; } }
        self.fog(p, base.mulv(l))
    }
    /// `shade` for skin and fur: adds a soft rim of sky light around the outline.
    pub fn shade_rim(&self, p: V3, n: V3, base: V3) -> V3 {
        let v = (self.eye - p).norm(); let f = 1.0 - clamp(n.dot(v), 0.0, 1.0); let f = f * f * f * 0.55;
        self.shade(p, n, base) + self.env.horizon.mulv(self.env.sky_amb) * f
    }
    #[inline] pub fn vert(&self, p: V3, n: V3, base: V3) -> Sv { self.project(p, self.shade(p, n, base)) }
    pub fn sky(&mut self) { let e = &self.env; let c = Cmd::Sky { fy: (self.cy - H as f32 * 0.5) * recip(self.focal), uy: recip(self.focal), z: e.zenith, h: e.horizon, a: e.abyss }; self.emit(c); }
    /// The sky when `land` comes next, with nothing but clouds and lights of the sky in between.
    pub fn sky_open(&mut self) {
        #[cfg(feature = "mono")] { let e = &self.env; let k = recip(self.focal); let (z, h, a) = (e.zenith, e.horizon, e.abyss); self.ink.bare = true; unsafe { self.ink.sky((self.cy - H as f32 * 0.5) * k, k, z, h, a, true); } }
        #[cfg(not(feature = "mono"))] self.sky();
    }
    #[inline] pub fn quad(&mut self, a: Sv, b: Sv, c: Sv, d: Sv) { self.tri::<OPAQUE>(a, b, c, true); self.tri::<OPAQUE>(a, c, d, true); }
    #[inline(always)] pub fn tri<const MODE: u8>(&mut self, a: Sv, b: Sv, c: Sv, cull: bool) { self.tri_mode(MODE, &a, &b, &c, cull) }
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    pub fn tri_mode(&mut self, mode: u8, a: &Sv, b: &Sv, c: &Sv, cull: bool) {
        #[cfg(feature = "mono")] if self.film { return crate::reel::tri(mode, a, b, c, cull); }
        if a.w == 0.0 || b.w == 0.0 || c.w == 0.0 { return; }
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if (cull && area > 0.0) || abs(area) < 0.01 { return; }
        #[cfg(feature = "mono")] if self.wait && matches!(mode, HALF | ADD | DARK) { crate::reel::flush(self); }
        // What lies beside the picture is turned away by the painter.
        #[cfg(feature = "mono")] { self.tris += 1; unsafe {
            // Characters are painted in their own sharp layer. What is see-through may lie over both.
            let thin = matches!(mode, HALF | ADD | DARK); let who = self.ink.who != 0; if thin || !who { self.ink.bare = false; self.ink.tri(mode, a, b, c, area); }
            if if thin { crate::crisp::near(a.y.min(b.y).min(c.y), a.y.max(b.y).max(c.y)) } else { who } { const K: f32 = crate::crisp::K; let s = |v: &Sv| Sv { x: v.x * K, y: v.y * K, ..*v }; self.fine.tri(mode, &s(a), &s(b), &s(c), area * (K * K)); }
        } }
        #[cfg(not(feature = "mono"))] {
        let (wf, hf) = (W as f32, H as f32);
        if (a.x < 0. && b.x < 0. && c.x < 0.) || (a.x > wf && b.x > wf && c.x > wf) || (a.y < 0. && b.y < 0. && c.y < 0.) || (a.y > hf && b.y > hf && c.y > hf) { return; }
        self.tris += 1;
        self.emit(Cmd::Tri(mode, *a, *b, *c));
        }
    }
    /// Soft additive glow, depth tested at its centre distance.
    pub fn glow(&mut self, p: V3, radius: f32, c: V3) {
        #[cfg(feature = "mono")] { if self.film { return crate::reel::spot(self, p, radius, c, 1); } if self.wait { return crate::reel::light(self, p, radius, c, false); } }
        let s = self.project(p, c);
        if s.w == 0.0 { return; }
        if c.x + c.y + c.z < 12.0 { return; }
        let r = radius * self.focal * s.w * (1.0 / (65000.0 * NEAR));
        self.disc(s.x, s.y, clamp(r, SF, 70.0 * SF), c, 1, (s.w * 1.03).min(65500.) as u16);
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: V3, soft: u8, w: u16) { #[cfg(feature = "mono")] if self.wait && soft < 3 { crate::reel::flush(self); } self.emit(Cmd::Disc { x, y, r, c, soft, w }); }
    /// True when a face at `p` with outward side `n` (one long) is turned away. A film also keeps faces that are only just turned away.
    #[inline] pub fn away(&self, p: V3, n: V3) -> bool {
        let d = p - self.eye; let q = d.dot(n);
        #[cfg(feature = "mono")] if self.film { return !crate::reel::whole() && q > 0.0 && q * q > 0.09 * d.dot(d); }
        q > 0.0
    }
    /// Thick fog for the Playdate, which cannot draw the whole land: all of it is gone at `end` metres ahead. Call it after `look`.
    #[cfg(feature = "mono")] pub fn thick(&mut self, end: f32) { self.env.fog0 = end * 0.4; self.env.fog1 = end; self.fog_k = 1.0 / (end * 0.6); self.end = end; }
    /// How much of a thing at `p` the fog hides.
    #[cfg(feature = "mono")] pub fn veil(&self, p: V3) -> f32 { clamp(((p - self.eye).dot(self.fw) - self.env.fog0) * self.fog_k, 0.0, THICK) }
    /// False when a ball at `p` cannot touch the screen.
    #[inline] pub fn sees(&self, p: V3, r: f32) -> bool {
        // A film keeps what is out of the picture now: the view may turn.
        #[cfg(feature = "mono")] if self.film { return true; }
        let d = p - self.eye; let z = d.dot(self.fw);
        if z < NEAR - r { return false; }
        #[cfg(feature = "mono")] if z > self.end + r { return false; }
        let z = if z < 0.0 { 0.0 } else { z }; let k = recip(self.focal);
        // 1.3 allows for the slant of the view edges.
        abs(d.dot(self.rt)) < z * (W as f32 * 0.5) * k + r * 1.3 && abs(d.y - (self.cy - H as f32 * 0.5) * k * z) < z * (H as f32 * 0.5) * k + r * (1.0 + abs(self.cy - H as f32 * 0.5) * k)
    }
    /// Small depth-tested square used for particles and stars.
    pub fn dot(&mut self, p: V3, size: i32, c: V3) {
        #[cfg(feature = "mono")] { if self.film { return crate::reel::spot(self, p, size as f32, c, 2); } if self.wait { return crate::reel::light(self, p, size as f32, c, true); } }
        let s = self.project(p, c);
        if s.w == 0.0 { return; }
        if s.x < -4. || s.y < -4. || s.x > W as f32 || s.y > H as f32 { return; }
        #[cfg(feature = "mono")] return unsafe { self.ink.dot(s.x as i32, s.y as i32, size, s.w as u16, c); if crate::crisp::near(s.y, s.y + size as f32) { const K: f32 = crate::crisp::K; let at = |v: f32| (floor(v) * K) as i32; self.fine.dot(at(s.x), at(s.y), (size as f32 * K + 0.5) as i32, s.w as u16, c); } };
        #[cfg(not(feature = "mono"))] self.emit(Cmd::Dot { x: s.x as i16, y: s.y as i16, size: (size * S as i32) as i16, w: s.w as u16, c: pack(c) });
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: V3) {
        #[cfg(feature = "mono")] return crate::mono::rect(x, y, w, h, c);
        #[cfg(not(feature = "mono"))] {
        let c = pack(c); let fb = self.px(); let k = S as i32; let (x, y, w, h) = (x * k, y * k, w * k, h * k);
        for j in y.max(0)..(y + h).min(H as i32) { for i in x.max(0)..(x + w).min(W as i32) { fb[j as usize * W + i as usize] = c; } }
        }
    }
    /// Translucent rounded panel.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        #[cfg(feature = "mono")] return crate::mono::panel(x, y, w, h);
        #[cfg(not(feature = "mono"))] {
        let fb = self.px(); let q = S as i32; let (x, y, w, h) = (x * q, y * q, w * q, h * q);
        for j in 0..h { let ey = j.min(h - 1 - j); let cut = (3 * q - ey).max(0); let ey = ey / q; let py = y + j; if py < 0 || py >= H as i32 { continue; }
            let (a, b) = ((x + cut).max(0), (x + w - cut).min(W as i32)); if a >= b { continue; }
            let row = &mut fb[py as usize * W + a as usize..py as usize * W + b as usize];
            // Halving or quartering every channel at once, then adding the tint.
            if ey == 0 { for p in row { *p = (*p >> 1 & 0x7bef) + (15 << 11 | 27 << 5 | 11); } continue; }
            let n = row.len(); if n < 2 * S { continue; } let mut ends = [[0u16; 2]; S]; for (i, e) in ends.iter_mut().enumerate() { *e = [row[i], row[n - 1 - i]]; }
            for p in row.iter_mut() { *p = (*p >> 2 & 0x39e7) + (1 << 11 | 2 << 5 | 4); }
            for (i, e) in ends.iter().enumerate() { for (k, e) in [(i, e[0]), (n - 1 - i, e[1])] { row[k] = (e >> 1 & 0x7bef) + (15 << 11 | 27 << 5 | 11); } }
        }
        }
    }
    pub fn fade(&mut self, k: f32, to: V3) {
        if k <= 0.004 { return; }
        #[cfg(feature = "mono")] if self.wait { crate::reel::flush(self); }
        #[cfg(feature = "mono")] if k > 0.6 { crate::mono::clear(); }
        let k = (clamp(k, 0., 1.) * 32.) as i32;
        #[cfg(feature = "mono")] { crate::crisp::fade(crate::grey::plain(to) >> 16, k); return unsafe { self.ink.fade(to, k) }; }
        #[cfg(not(feature = "mono"))] {
        let (tr, tg, tb) = unpack(pack(to));
        for p in self.px().iter_mut() { let (r, g, b) = unpack(*p); *p = ((r + ((tr - r) * k >> 5)) << 11 | (g + ((tg - g) * k >> 5)) << 5 | (b + ((tb - b) * k >> 5))) as u16; }
        }
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, sc: i32, c: V3) -> i32 {
        #[cfg(feature = "mono")] { crate::mono::text(s, x, y, sc, c); return x + s.len() as i32 * 6 * sc; }
        #[cfg(not(feature = "mono"))] {
        self.text_raw(s, x + sc.min(2) - sc / 3, y + sc, sc, rgb(0x120e28));
        self.text_raw(s, x, y, sc, c)
        }
    }
    pub fn text_raw(&mut self, s: &str, x: i32, y: i32, sc: i32, c: V3) -> i32 {
        #[cfg(feature = "mono")] { crate::mono::text_raw(s, x, y, sc, c); return x + s.len() as i32 * 6 * sc; }
        #[cfg(not(feature = "mono"))] {
        let c = pack(c); let fb = self.px(); let q = S as i32; let (mut x, y, sc) = (x * q, y * q, sc * q);
        for ch in s.bytes() {
            for (i, col) in crate::font::glyph(ch).iter().enumerate() { let mut col = *col; let mut j = 0; while col != 0 {
                if col & 1 == 1 { for b in 0..sc { for a in 0..sc { let (px, py) = (x + i as i32 * sc + a, y + j * sc + b); if (px as u32) < W as u32 && (py as u32) < H as u32 { fb[py as usize * W + px as usize] = c; } } } }
                col >>= 1; j += 1;
            } }
            x += 6 * sc;
        }
        x / q
        }
    }
    /// Text and bars that let the picture through: `k` from 0, unseen, to 1, solid.
    pub fn text_soft(&mut self, s: &str, x: i32, y: i32, sc: i32, c: V3, k: f32) {
        // Dots are there or not: the words come once they are half there, with an edge of their own instead of the shadow that is asked for first.
        #[cfg(feature = "mono")] { if k > 0.45 { if c.y > 90. { crate::mono::text(s, x, y, sc, c); } else { crate::mono::text_raw(s, x, y, sc, c); } } }
        #[cfg(not(feature = "mono"))]
        { let mut x = x; for ch in s.bytes() { for (i, col) in crate::font::glyph(ch).iter().enumerate() { let mut j = 0; while j < 8 { let mut n = 0; while j + n < 8 && col >> (j + n) & 1 == 1 { n += 1; } if n > 0 { self.rect_soft(x + i as i32 * sc, y + j * sc, sc, n * sc, c, k); } j += n + 1; } } x += 6 * sc; } }
    }
    pub fn rect_soft(&mut self, x: i32, y: i32, w: i32, h: i32, c: V3, k: f32) {
        let q = (clamp(k, 0., 1.) * 32.) as i32; if q == 0 { return; }
        #[cfg(feature = "mono")] return unsafe { let f = |v: i32, t: f32| (v as f32 * SF + t) as i32; let (x0, y0) = (f(x, 0.), f(y, TOP)); self.ink.wash(x0, y0, f(x + w, 0.).max(x0 + 1), f(y + h, TOP).max(y0 + 1), c, q) };
        #[cfg(not(feature = "mono"))] {
        let (tr, tg, tb) = unpack(pack(c)); let fb = self.px(); let m = S as i32;
        for j in (y * m).max(0)..((y + h) * m).min(H as i32) { for i in (x * m).max(0)..((x + w) * m).min(W as i32) { let p = &mut fb[j as usize * W + i as usize]; let (r, g, b) = unpack(*p); *p = ((r + ((tr - r) * q >> 5)) << 11 | (g + ((tg - g) * q >> 5)) << 5 | (b + ((tb - b) * q >> 5))) as u16; } }
        }
    }
    pub fn text_c(&mut self, s: &str, y: i32, sc: i32, c: V3) { let x = (240 - s.len() as i32 * 6 * sc + sc) / 2; self.text(s, x, y, sc, c); }
}
