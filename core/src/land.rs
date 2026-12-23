//! The ground as a height map, drawn one screen column at a time from near to far. Each ground pixel is painted once.
use crate::gfx::{pack, Env, H, NEAR, S, SF, W};
use crate::math::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Samples per side, and metres between them.
pub const N: usize = 96;
pub const CELL: f32 = 0.5;
const LOW: f32 = -2.6;
const UNIT: f32 = 8.4 / 255.0;
const FAR: f32 = 64.0;
const STEPS: usize = if S > 1 { 210 * S } else { 150 };
/// Heights (0 = open sky), materials, and colours with light already worked in.
pub struct Grid { pub h: [[u8; N]; N], pub mat: [[u8; N]; N], pub lit: [[u16; N]; N] }
impl Grid {
    pub const ZERO: Grid = Grid { h: [[0; N]; N], mat: [[0; N]; N], lit: [[0; N]; N] };
    pub fn set(&mut self, i: usize, j: usize, y: f32) { self.h[j][i] = clamp((y - LOW) * (1.0 / UNIT) + 0.5, 1., 255.) as u8; }
    pub fn at(&self, i: usize, j: usize) -> f32 { LOW + self.h[j][i] as f32 * UNIT }
    /// Smooth height at a point, or None over open sky.
    pub fn height(&self, x: f32, z: f32) -> Option<f32> {
        let (u, v) = (x * (1.0 / CELL) + (N / 2) as f32, z * (1.0 / CELL) + (N / 2) as f32);
        if !(u >= 0. && v >= 0. && u < (N - 1) as f32 && v < (N - 1) as f32) { return None; }
        let h = sample(&self.h, (u * 65536.0) as i32, (v * 65536.0) as i32);
        if h == 0 { None } else { Some(LOW + h as f32 * (UNIT / 256.0)) }
    }
}
pub fn spot(i: usize) -> f32 { (i as f32 - (N / 2) as f32) * CELL }
/// Blended height in 8.8; 0 where less than half the neighbourhood is land. Needs 0 <= u, v < (N - 1) << 16.
#[inline(always)]
fn sample(h: &[[u8; N]; N], u: i32, v: i32) -> u32 {
    let (i, j) = ((u >> 16) as usize, (v >> 16) as usize); let (fu, fv) = ((u >> 8 & 255) as u32, (v >> 8 & 255) as u32);
    let k = j * N + i; debug_assert!(k + N + 1 < N * N);
    // Safety: both callers keep u and v below (N - 1) << 16, so all four samples are inside the grid.
    let (a, b, c, d) = unsafe { let p = h.as_ptr() as *const u8; (*p.add(k) as u32, *p.add(k + 1) as u32, *p.add(k + N) as u32, *p.add(k + N + 1) as u32) };
    let (wa, wb) = ((256 - fu) * (256 - fv), fu * (256 - fv)); let (wc, wd) = ((256 - fu) * fv, fu * fv);
    if a == 0 || b == 0 || c == 0 || d == 0 {
        let land = (a > 0) as u32 * wa + (b > 0) as u32 * wb + (c > 0) as u32 * wc + (d > 0) as u32 * wd;
        if land < 32768 { return 0; }
        let m = a.max(b).max(c).max(d); let f = |q: u32| if q == 0 { m } else { q };
        return (f(a) * wa + f(b) * wb + f(c) * wc + f(d) * wd) >> 8;
    }
    (a * wa + b * wb + c * wc + d * wd) >> 8
}

#[derive(Clone, Copy)] struct Step { z: i32, scale: i32, fog: u32, w: u16, keep: u8, tex: u8 }
/// Everything the painter needs for one frame, worked out beforehand.
pub struct View { grid: *const Grid, n: usize, steps: [Step; STEPS], eye: (i32, i32), fw: (f32, f32), rt: (f32, f32), cy: i32, eye_h: i32, lamp: u32, lamp_at: (i32, i32),
    /// Next pair of columns nobody has claimed yet.
    next: AtomicU32 }
// Safety: the pointer is only read by `paint`, during the frame whose `plan` set it.
unsafe impl Send for View {}
const SPREAD: u32 = 0x07e0_f81f;
#[inline(always)] fn wide(c: u16) -> u32 { (c as u32 | (c as u32) << 16) & SPREAD }
/// Texture brightness out of 32, for near, middle and far. All three average the same.
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
static TONE: [[u8; 16]; 3] = [[19, 20, 21, 22, 23, 24, 25, 25, 26, 27, 28, 29, 30, 31, 32, 32], [23, 23, 24, 24, 25, 25, 25, 26, 26, 26, 27, 27, 28, 28, 29, 29], [26; 16]];
/// Baked colours are raised by this much to make up for the texture's average.
pub const BOOST: f32 = 32.0 / 26.0;
/// Tables the painter reads for every pixel live in RAM: flash is slower, and shared by both cores.
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
static GRASS: [u8; 4096] = TEXELS;
const TEXELS: [u8; 4096] = crate::tex::texture(0);
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".data"))]
static JIT: [[u16; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
static GLOW: [u8; 32] = { let mut t = [0u8; 32]; let mut i = 0; while i < 32 { let q = i as f32; let a = 1.0 / (1.0 + q * 0.55) - 0.057; t[i] = if a > 0.0 { (a * 34.0) as u8 } else { 0 }; i += 1; } t };

/// The next column to paint. The Playdate has one core, and its outside memory refuses locked steps: they would retry for ever.
#[inline(always)] fn take(n: &AtomicU32) -> u32 { if cfg!(target_arch = "arm") { let v = n.load(Relaxed); n.store(v + 1, Relaxed); v } else { n.fetch_add(1, Relaxed) } }
impl View {
    pub const fn new() -> View { View { grid: core::ptr::null(), n: 0, steps: [Step { z: 0, scale: 0, fog: 0, w: 0, keep: 32, tex: 2 }; STEPS], eye: (0, 0), fw: (0., 1.), rt: (1., 0.), cy: 0, eye_h: 0, lamp: 0, lamp_at: (0, 0), next: AtomicU32::new(0) } }
    pub fn plan(&mut self, grid: &Grid, env: &Env, eye: V3, fw: V3, rt: V3, focal: f32, cy: f32) {
        let k = 65536.0 / CELL; let mid = ((N / 2) as i32) << 16;
        self.next.store(0, Relaxed); self.grid = grid; self.eye = ((clamp(eye.x, -200., 200.) * k) as i32 + mid, (clamp(eye.z, -200., 200.) * k) as i32 + mid);
        self.fw = (fw.x * k, fw.z * k); self.rt = (rt.x * k * recip(focal), rt.z * k * recip(focal));
        self.cy = (cy * 65536.0) as i32; let ey = clamp(eye.y, -14., 26.); self.eye_h = ((ey - LOW) * (256.0 / UNIT)) as i32;
        // Level ground first shows at `seen`; start nearer in case it rises towards the camera, but stride quickly until then.
        let drop = (H as f32 - cy) * recip(focal); let above = clamp(ey - grid.height(eye.x, eye.z).unwrap_or(0.5), 1.2, 30.0);
        let seen = if drop > 0.05 { (above * recip(drop)).min(30.0) } else { 0.7 }; let clear = if ey > 5.4 && drop > 0.05 { (ey - 5.4) * recip(drop) } else { 0.0 };
        let mut z = clamp((seen * 0.42).max(clear), 0.7, 40.0);
        let fk = recip(env.fog1 - env.fog0); let hz = wide(pack(env.horizon)); self.n = 0;
        while z < FAR && self.n < STEPS {
            let iz = recip(z); let fog = (clamp((z - env.fog0) * fk, 0.0, 0.85) * 32.0) as u32;
            self.steps[self.n] = Step { z: (z * 1024.0) as i32, scale: (UNIT / 256.0 * focal * iz * 524288.0) as i32, fog: hz * fog, w: clamp(iz * (65000.0 * NEAR), 1., 65000.) as u16, keep: (32 - fog) as u8, tex: if z < 6.5 { 0 } else if z < 15.0 * SF { 1 } else { 2 } };
            self.n += 1;
            z += if z < seen * 0.88 { z * 0.09 } else { clamp(z * z * 2.0 * recip(focal * above), 0.06 / SF, (0.45 + z * 0.028) / SF) };
        }
        // Light from the Lumkin's antennae. Only as much as the brightest ground can take without overflowing.
        let l = env.sun + env.sky_amb; let room = 1.0 - clamp(l.x.max(l.y).max(l.z) * 1.05, 0., 1.);
        let c = env.lamp * (120.0 * clamp(room * 1.6, 0., 1.)); self.lamp = if room > 0.1 { wide(pack(v3(c.x.min(room * 200.), c.y.min(room * 200.), c.z.min(room * 200.)))) } else { 0 };
        self.lamp_at = ((clamp(env.lamp_pos.x, -200., 200.) * k) as i32 + mid, (clamp(env.lamp_pos.z, -200., 200.) * k) as i32 + mid);
    }
    /// Paints until no columns are left; both cores may call this at once.
    /// Safety: `plan` must have run, its grid must still be there, and nobody may be painting anything else.
    #[cfg(not(feature = "sharp"))]
    #[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
    #[inline(never)]
    pub unsafe fn paint(&self, fb: *mut u16, zb: *mut u16) {
        const HI: i32 = H as i32;
        let grid = unsafe { &*self.grid }; const EDGE: u32 = ((N - 1) << 16) as u32;
        let (ru, rv) = ((self.rt.0 * 0.0625) as i32, (self.rt.1 * 0.0625) as i32);
        // For each row of the 4x4 pattern: sample nudge across and along, then the two pixels' rounding.
        let mut pats = [[(0u32, 0u32, 0u32); 4]; 4];
        for (h, p) in pats.iter_mut().enumerate() { for (r, q) in p.iter_mut().enumerate() { let n = JIT[r][h] as i32; let c = h * 2 & 3; let (a, b) = (JIT[r][c] as u32, JIT[r][c + 1] as u32); const D: u32 = 2 << 21 | 2 << 11 | 2; *q = (((n ^ 5) as u32) << 21 | (n as u32) << 5, a * D, b * D); } }
        loop {
            let x = take(&self.next) as usize * 2; if x >= W { return; }
            let s = x as f32 + 1.0 - W as f32 * 0.5;
            // Cells per metre along this column, less 4 bits so products stay in range.
            let (dx, dz) = (((self.fw.0 + self.rt.0 * s) * 0.0625) as i32, ((self.fw.1 + self.rt.1 * s) * 0.0625) as i32);
            let mut top = H as i32; let mut open = false; let mut met = false; let (mut pu, mut pv) = self.eye; let mut pw = 0i32; let jit = &pats[x >> 1 & 3];
            for st in &self.steps[..self.n] {
                let (u, v) = (self.eye.0 + (dx * st.z >> 6), self.eye.1 + (dz * st.z >> 6));
                let h = if (u as u32) < EDGE && (v as u32) < EDGE { met = true; sample(&grid.h, u, v) } else if met { break; } else { 0 };
                if h == 0 { open = true; pu = u; pv = v; pw = st.w as i32; continue; }
                let y = (self.cy + ((self.eye_h - h as i32) * (st.scale >> 1) >> 2)) >> 16;
                if y >= top { open = false; pu = u; pv = v; pw = st.w as i32; continue; }
                // Coming in from open sky there is nothing in front to fill.
                if open { open = false; top = y.max(-1); pu = u; pv = v; pw = st.w as i32; if top <= 0 { break; } continue; }
                let (from, to) = (y.max(0), top.min(HI)); let (ou, ov) = (ru * st.z >> 6, rv * st.z >> 6);
                if from < to {
                    let n = top - y.max(-8); let r = if n < 16 { RECIP[n as usize] } else { 256 };
                    let (du, dv) = ((u.wrapping_sub(pu) >> 4) * r >> 8, (v.wrapping_sub(pv) >> 4) * r >> 8);
                    let skip = (top - to).min(15); let (tu, tv) = (pu + du * skip, pv + dv * skip);
                    let mut add = st.fog;
                    if self.lamp != 0 { let (a, b) = ((u - self.lamp_at.0) >> 10, (v - self.lamp_at.1) >> 10); if a.abs() < 700 && b.abs() < 700 { let d = (a * a + b * b) >> 14; if d < 32 { add += self.lamp * GLOW[d as usize] as u32; } } }
                    let keep = st.keep as u32; let z = st.tex as usize & 3; let w = st.w as i32; let fall = (pw - w).max(0) / n; let near = w.max(pw) - fall * skip; let near = if pw == 0 { w } else { near }; let fall = if pw == 0 { 0 } else { fall };
                    // Both coordinates step together in one word: cell and nine bits of fraction, along on top, across below.
                    let both = |u: i32, v: i32| ((v >> 7) as u32) << 16 | (u >> 7) as u32 & 0xffff;
                    // Safety: from..to are rows of the picture and x is even, so each pair is one aligned word inside both buffers.
                    unsafe {
                        let r = Run { f: fb.add((to - 1) as usize * W + x) as *mut u32, z: zb as isize - fb as isize, n: (to - from) as u32, row: (to - 1) as u32, at: both(tu, tv), step: ((dv >> 7) as u32).wrapping_shl(16).wrapping_add((du >> 7) as u32),
                            side: both(ou, ov), lit: grid.lit.as_ptr() as *const u16, jit, tone: &TONE[z], keep, add, depth: near as u32 * 0x1_0001, fall: fall as u32 * 0x1_0001 };
                        match z { 0 => column::<0>(&r), 1 => column::<1>(&r), _ => column::<2>(&r) }
                    }
                }
                top = y; pu = u; pv = v; pw = st.w as i32;
                if top <= 0 { break; }
            }
        }
    }
}
#[cfg(feature = "sharp")]
impl View {
    /// Where there is power to spare: one pixel at a time, with colours and texture blended smoothly between samples.
    /// Safety: as above; one caller at a time.
    pub unsafe fn paint(&self, fb: *mut u16, zb: *mut u16) {
        // Safety: `plan` set the grid; both buffers hold W * H pixels.
        let (grid, fb, zb) = unsafe { (&*self.grid, core::slice::from_raw_parts_mut(fb, W * H), core::slice::from_raw_parts_mut(zb, W * H)) }; const EDGE: u32 = ((N - 1) << 16) as u32;
        for x in 0..W {
            let s = x as f32 + 0.5 - W as f32 * 0.5;
            let (dx, dz) = (((self.fw.0 + self.rt.0 * s) * 0.0625) as i32, ((self.fw.1 + self.rt.1 * s) * 0.0625) as i32);
            let mut top = H as i32; let mut open = false; let mut met = false; let (mut pu, mut pv) = self.eye; let mut pw = 0i32;
            for st in &self.steps[..self.n] {
                let (u, v) = (self.eye.0 + (dx * st.z >> 6), self.eye.1 + (dz * st.z >> 6));
                let h = if (u as u32) < EDGE && (v as u32) < EDGE { met = true; sample(&grid.h, u, v) } else if met { break; } else { 0 };
                if h == 0 { open = true; pu = u; pv = v; pw = st.w as i32; continue; }
                let y = (self.cy + ((self.eye_h - h as i32) * (st.scale >> 1) >> 2)) >> 16;
                if y >= top { open = false; pu = u; pv = v; pw = st.w as i32; continue; }
                if open { open = false; top = y.max(-1); pu = u; pv = v; pw = st.w as i32; if top <= 0 { break; } continue; }
                let n = (top - y).max(1); let (du, dv) = ((u - pu) / n, (v - pv) / n); let (mut a, mut b) = (pu + du / 2, pv + dv / 2);
                let mut add = st.fog;
                if self.lamp != 0 { let (a, b) = ((u - self.lamp_at.0) >> 10, (v - self.lamp_at.1) >> 10); if a.abs() < 700 && b.abs() < 700 { let d = (a * a + b * b) >> 14; if d < 32 { add += self.lamp * GLOW[d as usize] as u32; } } }
                let add = [add >> 11 & 0x3ff, add >> 21, add & 0x7ff];
                let w = st.w as i32; let near = if pw == 0 { w } else { pw.max(w) }; let fall = (near - w) / n; let mut near = near - fall / 2;
                for row in (y.max(0)..top).rev() {
                    let at = row as usize * W + x; fb[at] = smooth_ground(grid, a, b, st.tex, st.keep as u32, add, JIT[row as usize & 3][x & 3] as u32 * 2 + 1); zb[at] = near as u16; near -= fall;
                    a += du; b += dv;
                }
                top = y; pu = u; pv = v; pw = st.w as i32;
                if top <= 0 { break; }
            }
        }
    }
}
#[cfg(feature = "sharp")]
#[inline(always)]
fn smooth_ground(g: &Grid, u: i32, v: i32, far: u8, keep: u32, add: [u32; 3], dither: u32) -> u16 {
    const TOP: i32 = ((N - 1) << 16) as i32 - 1; let (u, v) = (u.clamp(0, TOP), v.clamp(0, TOP));
    let (i, j) = ((u >> 16) as usize, (v >> 16) as usize); let (fu, fv) = ((u >> 11 & 31) as u32, (v >> 11 & 31) as u32);
    // Four samples whose shares add up to 32. Cells of open sky borrow a neighbour's colour.
    let wd = fu * fv >> 5; let (wb, wc) = (fu - wd, fv - wd); let wa = 32 - fu - fv + wd;
    let at = [(j, i), (j, i + 1), (j + 1, i), (j + 1, i + 1)]; let land = at.iter().position(|q| g.h[q.0][q.1] > 0).unwrap_or(0);
    let get = |k: usize| { let q = if g.h[at[k].0][at[k].1] > 0 { at[k] } else { at[land] }; wide(g.lit[q.0][q.1]) };
    let c = get(0) * wa + get(1) * wb + get(2) * wc + get(3) * wd;
    // Broad tufts, and close up a finer layer across them.
    let tone = if far == 2 { 26 << 8 } else { let a = blades(u >> 1, v >> 1, far); if far == 0 { (a * 5 + blades(u.wrapping_mul(2) - v, v.wrapping_mul(2) + u, 0) * 3) >> 3 } else { a } };
    // Blending softens the blades, so bring their contrast back around the average.
    let tone = if far == 2 { tone } else { (tone as i32 + (tone as i32 - (26 << 8)) * 3 / 4).clamp(12 << 8, 38 << 8) as u32 } * keep >> 5;
    let ch = |c: u32, add: u32, most: u32| (((c * tone >> 13) + add + dither) >> 5).min(most);
    (ch(c >> 11 & 0x3ff, add[0], 31) << 11 | ch(c >> 21, add[1], 63) << 5 | ch(c & 0x7ff, add[2], 31)) as u16
}
/// Grass texture blended between texels, as brightness out of 32 with 8 bits of fraction. 4096 to the texel.
#[cfg(feature = "sharp")]
#[inline(always)]
fn blades(u: i32, v: i32, far: u8) -> u32 {
    let (i, j) = ((u >> 12) as usize & 63, (v >> 12) as usize & 63); let (fu, fv) = ((u >> 8 & 15) as u32, (v >> 8 & 15) as u32);
    let t = |i: usize, j: usize| TONE[far as usize][GRASS[(j & 63) * 64 + (i & 63)] as usize & 15] as u32;
    (t(i, j) * (16 - fu) + t(i + 1, j) * fu) * (16 - fv) + (t(i, j + 1) * (16 - fu) + t(i + 1, j + 1) * fu) * fv
}
#[cfg(not(feature = "sharp"))]
static RECIP: [i32; 16] = { let mut t = [4096; 16]; let mut i = 1; while i < 16 { t[i] = 4096 / i as i32; i += 1; } t };

#[cfg(not(feature = "sharp"))]
struct Run<'a> { f: *mut u32, z: isize, n: u32, row: u32, at: u32, step: u32, side: u32, lit: *const u16, jit: &'a [(u32, u32, u32); 4], tone: &'a [u8; 16], keep: u32, add: u32, depth: u32, fall: u32 }
#[cfg(not(feature = "sharp"))]
/// Fills one two-pixel-wide run of ground, bottom to top. One copy per level of detail keeps every value in a register.
#[inline(never)]
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
unsafe fn column<const DETAIL: u8>(r: &Run) {
    unsafe {
        let (mut f, mut at, mut row) = (r.f, r.at, r.row); let (z, step, lit, jit, tone, add, fall) = (r.z, r.step, r.lit, r.jit.as_ptr(), r.tone.as_ptr(), r.add, r.fall); let mut depth = r.depth;
        let flat = 26 * r.keep >> 5;
        for _ in 0..r.n {
            let q = &*jit.add(row as usize & 3);
            // Nudging each sample by a dither pattern blends neighbouring colours.
            let c = at.wrapping_add(q.0); let i = (c >> 25) as usize * N + (c >> 9 & 127) as usize; let i = if i < N * N { i } else { 0 };
            let c = wide(*lit.add(i));
            let (a, b) = if DETAIL == 2 { let c = c * flat + add; (c + q.1, c + q.2) } else {
                let texel = |k: u32| *tone.add((*GRASS.as_ptr().add((k >> 16 & 0xfc0 | k >> 6 & 63) as usize) & 15) as usize) as u32 * r.keep >> 5;
                let ka = c * texel(at) + add; let kb = if DETAIL == 1 { ka } else { c * texel(at.wrapping_add(r.side)) + add };
                (ka + q.1, kb + q.2)
            };
            let (a, b) = (a >> 5 & SPREAD, b >> 5 & SPREAD);
            *f = (a | a >> 16) & 0xffff | (b | b >> 16) << 16; *((f as isize + z) as *mut u32) = depth; depth = depth.wrapping_sub(fall);
            at = at.wrapping_add(step); row = row.wrapping_sub(1); f = f.wrapping_sub(W / 2);
        }
    }
}
