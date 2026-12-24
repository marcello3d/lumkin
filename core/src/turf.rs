//! The ground for the Playdate, water and all. The same land as in `land.rs`, but painted one distance at a time across the whole picture, near to far.
//!
//! There, fetching 32 bytes from memory takes as long as 250 instructions, and a stored word as long as 32. So everything the loops
//! need again lies on the stack, neighbours in the picture are neighbours in memory, nothing is baked beforehand, and each pixel is stored once.
use crate::gfx::{Env, H, W};
use crate::land::{View, CELL, F, FR, GLOW, GRASS, LOW, N, TONE, TOP, UNIT, wide};
use crate::lay::{KINDS, WATER};
use crate::math::*;

/// Colours of every kind of ground from dark to light, for this season and the last, and the light they were made for.
pub struct Look { pub tint: [[[u16; SHADES]; KINDS]; 2], pub row: usize, pub mid: f32, pub up: f32, pub sun: f32, pub dir: V3,
    /// Water in shade and at its lightest, whether it is frozen, and the time.
    pub deep: V3, pub sky: V3, pub ice: bool, pub t: f32,
    /// Where a change of season has got to, in cells, and where it began. Far below zero when all is changed.
    pub wave: f32, pub from: (f32, f32) }
pub const SHADES: usize = 32;
/// The shade of level ground in full light.
pub const LEVEL: f32 = 20.;
impl Look { pub const fn new() -> Look { Look { tint: [[[0; SHADES]; KINDS]; 2], row: 0, mid: 0., up: 0., sun: 0., dir: v3(0., 1., 0.), deep: v3(0., 0., 0.), sky: v3(0., 0., 0.), ice: false, t: 0., wave: -1., from: (0., 0.) } }
    /// Splits the light into what comes from everywhere, from above and from the sun, so that level ground gets 1.
    pub fn light(&mut self, e: &Env) { let l = |c: V3| c.x * 0.3 + c.y * 0.59 + c.z * 0.11; let (m, u, s) = (l(e.sky_amb + e.gnd_amb) * 0.5, l(e.sky_amb - e.gnd_amb) * 0.5, l(e.sun)); let k = recip(m + u + s * e.sun_dir.y); self.mid = m * k; self.up = u * k; self.sun = s * k; self.dir = e.sun_dir; }
}
/// Slopes as `shape.rs` stores them: six bits, steep ones in steps of four.
static LEAN: [i8; 64] = { let mut t = [0i8; 64]; let mut i = 0; while i < 64 { let v = if i > 31 { i as i32 - 64 } else { i as i32 }; let a = v.abs(); let a = if a > 16 { a * 4 - 48 } else { a }; t[i] = (if v < 0 { -a } else { a }) as i8; i += 1; } t };
/// Kind number of cells that lie under water.
pub const WET: u32 = 13;
/// What the tables on the stack hold for one frame.
struct Lamps { a: [i16; 64], b: [i16; 64], q: [u8; 64], k: [u8; 64], tone: [u8; 64], c: i32, mid: i32, up: i32 }
impl Lamps {
    #[inline(never)] fn new(l: &Look) -> Lamps {
        const E: f32 = 2.0 * CELL; let mut t = Lamps { a: [0; 64], b: [0; 64], q: [0; 64], k: [0; 64], tone: [0; 64], c: (l.sun * E * l.dir.y * 256.) as i32, mid: (l.mid * 256.) as i32, up: (l.up * E * 256.) as i32 };
        for i in 0..64 { let s = LEAN[i] as f32 * UNIT; t.a[i] = (s * l.dir.x * l.sun * 256.) as i16; t.b[i] = (s * l.dir.z * l.sun * 256.) as i16; t.q[i] = (s * s * 4.) as u8; t.k[i] = (255. * inv_sqrt(E * E + i as f32 * 0.25)) as u8;
            t.tone[i] = ((0.88 + 0.034 * (i & 7) as f32) * (0.3 + 0.1 * (i >> 3) as f32) * 100.) as u8; }
        t
    }
    /// The shade of ground that is `tone` hundredths bright by itself and leans as the top twelve bits of `w` say.
    #[inline(always)] fn shade(&self, w: u32, tone: u32) -> usize {
        let (a, b) = ((w >> 20 & 63) as usize, (w >> 26) as usize); let s = (self.a[a] as i32 + self.b[b] as i32 + self.c).max(0); let k = self.k[((self.q[a] as usize + self.q[b] as usize)).min(63)] as i32;
        let l = self.mid + ((self.up + s) * k >> 8); ((l as u32 * tone * (LEVEL as u32 * 655)) >> 24).min(SHADES as u32 - 1) as usize
    }
}
/// Four corners weighed by where the point lies between them, 256 to the step; 0 where less than half the neighbourhood is land.
#[inline(always)] fn blend([a, b, c, d]: [u32; 4], fu: u32, fv: u32) -> u32 {
    if a == 0 || b == 0 || c == 0 || d == 0 { return torn([a, b, c, d], fu, fv); }
    ((a * (256 - fu) + b * fu) * (256 - fv) + (c * (256 - fu) + d * fu) * fv) >> 8
}
#[inline(never)] fn torn([a, b, c, d]: [u32; 4], fu: u32, fv: u32) -> u32 {
    let (wa, wb, wc, wd) = ((256 - fu) * (256 - fv), fu * (256 - fv), (256 - fu) * fv, fu * fv);
    let land = (a > 0) as u32 * wa + (b > 0) as u32 * wb + (c > 0) as u32 * wc + (d > 0) as u32 * wd; if land < 32768 { return 0; }
    let m = a.max(b).max(c).max(d); let f = |q: u32| if q == 0 { m } else { q }; (f(a) * wa + f(b) * wb + f(c) * wc + f(d) * wd) >> 8
}
/// The ground is looked at in the middle of every pair of pixels. Every four pixels was too seldom at three dots to the pixel: shores and the land's edge jumped about in blocks (seen 2026-12-23).
const PAIRS: usize = W / 2; const COLS: usize = PAIRS; const _: () = assert!(COLS % 2 == 0);
/// Row on the screen (`SKY` over open sky), height above the water, and colour, at one such place.
#[derive(Clone, Copy)] struct Node { y: i16, d: i16, c: u32 }
const SKY: i16 = i16::MAX;
/// The same for a pair of pixels at the distance before: where its open part ends, and what the ground was like there.
#[derive(Clone, Copy)] struct Pair { top: i16, d: i16, c: u32 }

/// Safety: `plan` must have run, and both buffers hold W * H pixels that nobody else is painting.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.turf"))] #[inline(never)]
pub unsafe fn paint(v: &View, fb: *mut u8, zb: *mut u16) {
    let look = &v.look; let lamps = Lamps::new(look); let tint = &look.tint;
    // Blades of grass: sixteen by sixteen texels, two cells wide. The first is plain, for ground too far away to show any.
    let mut grain = [0u8; 256]; for (i, g) in grain.iter_mut().enumerate() { *g = TONE[0][GRASS[(i >> 4) * 64 + (i & 15)] as usize & 15]; } grain[0] = 26;
    let mut pairs = [Pair { top: H as i16, d: 0, c: 0 }; PAIRS]; let mut nodes = [Node { y: 0, d: 0, c: 0 }; COLS]; let mut open = [false; PAIRS];
    let level = ((WATER - LOW) * (256.0 / UNIT)) as i32; let time = (look.t * 40.) as i32; let mut low = H as i32; let mut last = 0; let (mut pu, mut pv, mut pdu, mut pdv, mut pw) = (0i32, 0i32, 0i32, 0i32, 0i32);
    // Everything below fits the chip's code cache, as long as nothing else is called from it: so the water comes first, for all distances.
    let mut water = [[0u8; 2]; crate::land::STEPS]; pools(look, v, &mut water);
    let mut jobs = Jobs { n: 0 };
    for (at_step, (st, water)) in v.steps[..v.n].iter().zip(&water).enumerate() { let ring = at_step as u8;
        if st.rest as i32 >= low { break; } let w = st.w as i32;
        // Along this line, cells and 1/65536 of cells, and the step from one place to the next.
        let z = st.z as f32 * (1.0 / 1024.0); let s = W as f32 * 0.5; let (u0, v0) = (v.eye.0 + ((v.fw.0 - v.rt.0 * s) * z) as i32, v.eye.1 + ((v.fw.1 - v.rt.1 * s) * z) as i32); let (du, dv) = ((v.rt.0 * 4.0 * z) as i32, (v.rt.1 * 4.0 * z) as i32);
        if st.best as i32 >= low { pw = w; (pu, pv, pdu, pdv) = (u0, v0, du, dv); continue; }
        let water = [water[0] as u32, water[1] as u32]; let calm = if pw == 0 { water[0] } else { last }; last = water[0];
        measure(v, st, &lamps, tint, &pairs, &mut nodes, (u0 + (du >> 2), v0 + (dv >> 2), du >> 1, dv >> 1), level);
        // Grain shows only close by; it is stepped along with the ground, nine bits of fraction to the cell.
        let fine = st.look < 64; let coarse = st.look < 128; let (qu, qv, qdu, qdv) = if pw == 0 { (u0, v0, du, dv) } else { (pu, pv, pdu, pdv) }; low = 0;
        for p in 0..PAIRS {
            let t = pairs[p].top as i32; if t <= 0 { continue; } let a = nodes[p];
                        if a.y == SKY { let was = pairs[p]; if !core::mem::replace(&mut open[p], true) && pw != 0 && was.c != 0 { jobs.add(Job { kind: 0, p: p as u8, ring, t: t as i16, to: 0, k: 0, a: if was.d < 0 { calm } else { was.c } as u8, b: 0, w: pw as u16, fall: 0 }); } low = low.max(t); continue; }
            let (y, d, c) = (a.y as i32, a.d as i32, a.c);
            let was = pairs[p]; pairs[p].d = d as i16; pairs[p].c = c;
            // Coming in from open sky there is nothing in front to fill.
            if core::mem::take(&mut open[p]) { let y = y.clamp(0, t); unsafe { crate::grey::gap(p, y, t); }
                if pw != 0 && y < t { jobs.add(Job { kind: 1, p: p as u8, ring, t: t as i16, to: y as i16, k: 0, a: if d < 0 { water[0] } else { c } as u8, b: 0, w: w as u16, fall: 0 }); }
                pairs[p].top = y as i16; low = low.max(y); continue; }
            if y >= t { low = low.max(t); continue; }
            let to = y.max(0); pairs[p].top = to as i16; low = low.max(to); let rows = t - to; let was = if pw == 0 { Pair { c, d: d as i16, ..was } } else { was };
            let fall = if pw == 0 { 0 } else { (pw - w).max(0) / rows }; let near = w + fall * rows;
            let (mut at, mut by, mut side) = (0u32, 0u32, 0u32);
            if coarse { let k = p as i32 * 2 + 1; let (u, v) = (u0 + (du * k >> 2), v0 + (dv * k >> 2)); let (a, b) = (qu + (qdu * k >> 2), qv + (qdv * k >> 2)); let r = t - y; let both = |u: i32, v: i32| ((v >> 7) as u32) << 16 | (u >> 7) as u32 & 0xffff; at = both(a, b); by = both((u - a) / r, (v - b) / r); if fine { side = both(du >> 2, dv >> 2); } }
            let mut run = Run { f: unsafe { fb.add((t - 1) as usize * W + p * 2) as *mut u16 }, z: unsafe { zb.add((t - 1) as usize * W + p * 2) as *mut u32 }, depth: near as u32 * 0x1_0001, fall: fall as u32 * 0x1_0001, at, by, side, grain: grain.as_ptr() };
            // The shore lies where the ground passes through the surface.
            // Close by, where a step is many rows tall, a glint would be a large square, so there are none.
            let shiny = || { let k = p as i32 * 2 + 1; let (u, v) = (u0 + (du * k >> 2), v0 + (dv * k >> 2)); water[(rows < 4 && ((((u * 3 + v) >> 11) + time & 127) < 14 || (((v * 3 - u) >> 11) - time & 255) < 14)) as usize] };
            unsafe { match (was.d < 0, d < 0) {
                (false, false) => run.fill(rows, was.c, c),
                (true, true) => { run.at = 0; run.by = 0; run.side = 0; let c = shiny(); run.fill(rows, if rows < 4 { c } else { calm }, c) }
                (wet, _) => { let k = (rows * (was.d as i32).abs() / ((was.d as i32).abs() + d.abs()).max(1)).clamp(0, rows); let s = shiny(); let (a, b) = if wet { (s, c) } else { (was.c, s) }; if pw != 0 && rows > 1 { jobs.add(Job { kind: 2 + wet as u8, p: p as u8, ring, t: t as i16, to: to as i16, k: k as i16, a: a as u8, b: b as u8, w: near as u16, fall: fall as u16 }); } let grain = (run.at, run.by, run.side); if wet { (run.at, run.by, run.side) = (0, 0, 0); } if k > 0 { run.fill(k, a, a); }
                    if wet { (run.at, run.by, run.side) = (grain.0.wrapping_add(grain.1.wrapping_mul(k as u32)), grain.1, grain.2); } else { (run.at, run.by, run.side) = (0, 0, 0); } if k < rows { run.fill(rows - k, b, b); } }
            } }
        }
        pw = w; (pu, pv, pdu, pdv) = (u0, v0, du, dv);
    }
    // Wherever no ground came at all, sky shows down to there.
    for (p, q) in pairs.iter().enumerate() { unsafe { crate::grey::gap(p, 0, q.top as i32); } }
    unsafe { neat(v, &jobs, level, fb, zb); }
}
/// The colour of open water at one distance, plain and where a ripple catches the light. It mirrors more sky at a shallow angle, and a little of the sandy bed shows through.
#[inline(always)] fn pool(l: &Look, v: &View, fog: u32, keep: u32, z: f32) -> [u32; 2] {
    let h = v.eye_h as f32 * (UNIT / 256.0) + LOW - WATER; let f = 1.0 - clamp(h * inv_sqrt(h * h + z * z), 0., 1.); let c = l.deep.lerp(l.sky, 0.1 + 0.62 * f * f);
    let bed = wide(l.tint[0][crate::lay::SAND as usize][LEVEL as usize]); let on = |c: V3| {
        // Whatever is clearly blue comes out much darker on the Playdate. By night water lies just at that border, and would be cut into bright and black bands.
        let mut c = c * crate::land::BOOST; if c.x + c.y + c.z < 330. { c.z = c.z.min(c.x + 30.); } ((wide(crate::gfx::pack(c)) * 3 + bed) >> 2) * keep + fog >> 5 }; [on(c), on(if l.ice { c } else { c.lerp(l.sky, 0.45) })]
}
#[inline(never)] fn pools(l: &Look, v: &View, out: &mut [[u8; 2]]) { for (st, o) in v.steps[..v.n].iter().zip(out) { *o = pool(l, v, st.fog, st.look as u32 & 63, st.z as f32 * (1.0 / 1024.0)).map(|c| c as u8); } }
/// Height of the ground at a place, 0 over open sky, as `measure` finds it.
#[inline(never)] fn high(a: i32, b: i32, far: i32) -> i32 {
    let at = |a: i32, b: i32, n: i32, get: &dyn Fn(usize, usize) -> u32| { let (i, j) = (a >> 16, b >> 16); if i < 0 || j < 0 || i >= n || j >= n { return 0; } let (i, j) = (i as usize, j as usize); blend([get(i, j), get(i + 1, j), get(i, j + 1), get(i + 1, j + 1)], (a >> 8 & 255) as u32, (b >> 8 & 255) as u32) };
    let h = if far < 32 { at(a, b, N as i32 - 1, &|i, j| crate::land::word(i as i32, j as i32).high()) } else { 0 }; if far == 0 { return h as i32; }
    // Safety: below TOP all four are inside the map.
    let c = at(a >> 2, b >> 2, (TOP as i32 + 0xffff) >> 16, &|i, j| if i < F && j < F { unsafe { *crate::land::coarse_ptr().0.add(j * FR + i) as u32 } } else { 0 }) * 5 >> 1;
    (if far == 32 { c } else if h == 0 || c == 0 { if far < 16 { h } else { c } } else { (h as i32 + ((c as i32 - h as i32) * far >> 5)) as u32 }) as i32
}
/// Whether a place lies under water, as `measure` finds it.
fn under(a: i32, b: i32, far: i32, level: i32) -> bool {
    let h = high(a, b, far); if h == 0 || h >= level { return false; }
    if far > 15 { let (i, j) = ((a >> 17) + 1 >> 1, (b >> 17) + 1 >> 1); return i >= 0 && j >= 0 && (i as usize) < F && (j as usize) < F && unsafe { *crate::land::coarse_ptr().1.add(j as usize * FR + i as usize) } & 15 == WET; }
    let (i, j) = (a >> 16, b >> 16); [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].iter().any(|&(i, j)| crate::land::word(i, j).0 >> 10 & 15 == WET)
}
/// Where the land ends (0: beyond the nearer distance, 1: before the further one) or a shore lies (2: the nearer place is dry, 3: it is wet), between distance `ring`
/// and the one before, in pair `p`: what `paint` guessed there, rows `t` up to `to`, from row `k` on in colour `b` instead of `a`, and the depth it began with.
/// The distances are many rows apart, so guesses alone made flights of stairs that moved with every step (seen 2026-12-23).
#[derive(Clone, Copy)] struct Job { kind: u8, p: u8, ring: u8, a: u8, b: u8, t: i16, to: i16, k: i16, w: u16, fall: u16 }
const MOST: usize = 320; static mut LIST: [Job; MOST] = [Job { kind: 0, p: 0, ring: 0, a: 0, b: 0, t: 0, to: 0, k: 0, w: 0, fall: 0 }; MOST];
/// They are looked into after everything else: a call in between would push the painter's loop out of the code cache, which cost 5 ms a frame.
struct Jobs { n: usize }
impl Jobs { #[inline(always)] fn add(&mut self, j: Job) { if self.n < MOST { unsafe { *(core::ptr::addr_of_mut!(LIST) as *mut Job).add(self.n) = j; } self.n += 1; } } }
/// Safety: as for `paint`.
#[inline(never)] unsafe fn neat(v: &View, jobs: &Jobs, level: i32, fb: *mut u8, zb: *mut u16) {
    let plain = [26u8; 1]; let s = W as f32 * 0.5;
    // From far to near, as what is nearer hides the rest.
    for i in (0..jobs.n).rev() {
        let j = unsafe { *(core::ptr::addr_of!(LIST) as *const Job).add(i) }; let (p, t, to) = (j.p as usize, j.t as i32, j.to as i32);
        let (st, was) = (&v.steps[j.ring as usize], &v.steps[(j.ring as usize).saturating_sub(1)]); let x = (p * 2 + 1) as f32 - s;
        let on = |z: i32| { let z = z as f32 * (1.0 / 1024.0); (v.eye.0 + ((v.fw.0 + v.rt.0 * x) * z) as i32, v.eye.1 + ((v.fw.1 + v.rt.1 * x) * z) as i32) }; let (a, b) = (on(was.z), on(st.z));
        let mix = |k: i32| (a.0 + ((b.0 - a.0) >> 6) * k, a.1 + ((b.1 - a.1) >> 6) * k); let far = st.far as i32;
        // The nearer side of what is looked for is the one with ground, or with water.
        let first = j.kind & 1 == (j.kind >> 1); let (mut lo, mut hi, mut found) = (0i32, 64i32, None);
        for _ in 0..5 { let k = (lo + hi) >> 1; let (a, b) = mix(k); let yes = if j.kind < 2 { let h = high(a, b, far); if h > 0 { found = Some((k, h)); } h > 0 } else { under(a, b, far, level) }; if yes == first { lo = k; } else { hi = k; } }
        let (k, h) = if j.kind < 2 { match found { Some(f) => f, None => continue } } else { ((lo + hi) >> 1, level) };
        let near = st.z as f32 / (was.z + ((st.z - was.z) >> 6) * k).max(1) as f32; let y = (v.cy + ((v.eye_h - h) * ((st.scale as f32 * near) as i32 >> 1) >> 2)) >> 16; let w = (st.w as f32 * near).min(65000.) as i32;
        // From row `lower` up to row `upper`, in one colour.
        let bar = |lower: i32, upper: i32, w: i32, fall: i32, c: u8| { let at = (lower - 1) as usize * W + p * 2; let mut run = Run { f: unsafe { fb.add(at) as *mut u16 }, z: unsafe { zb.add(at) as *mut u32 }, depth: w as u32 * 0x1_0001, fall: fall as u32 * 0x1_0001, at: 0, by: 0, side: 0, grain: plain.as_ptr() }; unsafe { run.fill(lower - upper, c as u32, c as u32); } };
        match j.kind {
            0 => { let y = y.clamp(0, t); if y < t { bar(t, y, j.w as i32, (j.w as i32 - w).max(0) / (t - y), j.a); } }
            1 => { let y = y.clamp(to, t); if y > to { bar(y, to, w.min(65000), (w - j.w as i32).max(0) / (y - to), j.a); } }
            _ => { let (k, new) = (j.k as i32, (t - y).clamp(0, t - to)); let at = |k: i32| j.w as i32 - j.fall as i32 * k; if new > k { bar(t - k, t - new, at(k), j.fall as i32, j.a); } else if new < k { bar(t - new, t - k, at(new), j.fall as i32, j.b); } }
        }
    }
}
/// Looks at the ground in the middle of every pair along one line.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.turf"))] #[inline(never)] fn measure(v: &View, st: &crate::land::Step, lamps: &Lamps, tint: &[[[u16; SHADES]; KINDS]; 2], pairs: &[Pair; PAIRS], nodes: &mut [Node; COLS], (mut u, mut z, du, dv): (i32, i32, i32, i32), level: i32) {
    let look = &v.look; let keep = st.look as u32 & 63; let far = st.far as i32; let best = st.best; let cells = crate::land::cells_ptr(); let (heights, looks) = crate::land::coarse_ptr();
    let waves = look.wave > 0.; let lamp = v.lamp != 0;
    // First every other pair; those between take the mean, unless their neighbours differ: at a shore, at the land's edge, on a crest.
    let (u0, z0) = (u, z); (u, z) = (u0 - 2 * du, z0 - 2 * dv); let mut i = 0usize.wrapping_sub(2);
    for _ in 0..COLS {
        i = i.wrapping_add(2); u += 2 * du; z += 2 * dv; if i == COLS { i = 1; (u, z) = (u0 + du, z0 + dv); }
        if i & 1 != 0 && i + 1 < COLS { let (a, b) = (nodes[i - 1], nodes[i + 1]);
            if a.y != SKY && b.y != SKY && a.c != 0 && b.c != 0 && (a.d ^ b.d) >= 0 && (a.y - b.y).unsigned_abs() < 5 { nodes[i] = Node { y: (a.y + b.y) >> 1, d: ((a.d as i32 + b.d as i32) >> 1) as i16, c: (a.c + b.c) >> 1 }; continue; } }
        let (a, b) = (u, z);
        // Nothing at this distance can rise above what is in front of it.
        if pairs[i].top <= best { nodes[i] = Node { y: best, d: 0, c: 0 }; continue; }
        let mut h = 0; let mut word = 0; let mut tone = 0; let mut wet = false;
        if far < 32 { let (i, j) = (a >> 16, b >> 16); if (i as u32) < N as u32 - 1 && (j as u32) < N as u32 - 1 {
            let (i, j, fu, fv) = (i as usize, j as usize, (a >> 8 & 255) as u32, (b >> 8 & 255) as u32); let across = |i: usize| (i >> 2) * 8 + (i & 3); let along = |j: usize| (j >> 1) * (crate::land::ROW * 8) + (j & 1) * 4;
            // Safety: both are inside the land.
            let q = unsafe { let (i, i1, j, j1) = (across(i), across(i + 1), along(j), along(j + 1)); [*cells.add(j + i), *cells.add(j + i1), *cells.add(j1 + i), *cells.add(j1 + i1)] };
            wet = q.iter().any(|w| w >> 10 & 15 == WET); h = blend(q.map(|w| w & 1023), fu, fv); word = q[(fu >> 7 | fv >> 7 << 1) as usize]; tone = lamps.tone[(word >> 14 & 63) as usize] as u32; word = word & !0x3ff | word >> 10 & 15;
        } }
        if far > 0 { let (a, b) = (a >> 2, b >> 2); let mut c = 0; if (a as u32) < TOP as u32 && (b as u32) < TOP as u32 {
            let (k, fu, fv) = ((b >> 16) as usize * FR + (a >> 16) as usize, (a >> 8 & 255) as u32, (b >> 8 & 255) as u32);
            // Safety: below TOP all four are inside the map.
            unsafe { c = blend([*heights.add(k) as u32, *heights.add(k + 1) as u32, *heights.add(k + FR) as u32, *heights.add(k + FR + 1) as u32], fu, fv) * 5 >> 1;
                if far > 15 { word = *looks.add(k + (fu >> 7) as usize + FR * (fv >> 7) as usize); tone = (word >> 12 & 255) >> 1; } }
        } h = if far == 32 { c } else if h == 0 || c == 0 { if far < 16 { h } else { c } } else { (h as i32 + ((c as i32 - h as i32) * far >> 5)) as u32 }; }
        if h == 0 { nodes[i] = Node { y: SKY, d: 0, c: 0 }; continue; }
        let mut h = h as i32; let kind = word & 15; let mut d = (h - level).min(30000); if wet || kind == WET { d = d.max(-30000); h = h.max(level); } else { d = d.max(1); }
        let y = (v.cy + ((v.eye_h - h) * (st.scale >> 1) >> 2)) >> 16;
        let set = waves && { let (x, z) = ((a >> 8) as f32 * (1. / 256.) - look.from.0, (b >> 8) as f32 * (1. / 256.) - look.from.1); x * x + z * z > look.wave * look.wave };
        let mut c = wide(tint[set as usize][if kind < KINDS as u32 { kind as usize } else { crate::lay::SAND as usize }][lamps.shade(word, tone)]);
        if keep < 32 { c = c * keep + st.fog >> 5; }
        if lamp { let (p, q) = ((a - v.lamp_at.0) >> 10, (b - v.lamp_at.1) >> 10); if p.abs() < 700 && q.abs() < 700 { let d = (p * p + q * q) >> 12; if d < 128 { c = (c * 32 + v.lamp * GLOW[d as usize] as u32 >> 5).min(253); } } }
        nodes[i] = Node { y: y.clamp(-9999, 9999) as i16, d: d as i16, c };
    }
}
struct Run { f: *mut u16, z: *mut u32, depth: u32, fall: u32, at: u32, by: u32, side: u32, grain: *const u8 }
impl Run {
    /// Fills `n` rows of two pixels, upwards, from one brightness to the other. Every stored pixel of the ground passes through here.
    #[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.turf"))] #[inline(never)] unsafe fn fill(&mut self, n: i32, from: u32, to: u32) { unsafe {
        let (mut f, mut z, mut depth, fall, mut at, by, side, grain) = (self.f, self.z, self.depth, self.fall, self.at, self.by, self.side, self.grain);
        let step = ((to as i32 - from as i32) << 16) / n.max(1); let mut c = (from << 16) + 0x8000;
        let end = f.wrapping_sub(n as usize * (W / 2));
        while f != end {
            let q = c >> 16; let texel = |k: u32| *grain.add((k >> 18 & 0xf0 | k >> 6 & 15) as usize) as u32;
            // The lowest bit of a pixel means "character", which land never is.
            let (a, b) = (q * texel(at) >> 5 & 0xfe, q * texel(at.wrapping_add(side)) >> 5 & 0xfe);
            *f = (a | b << 8) as u16; *z = depth;
            depth = depth.wrapping_sub(fall); at = at.wrapping_add(by); c = c.wrapping_add(step as u32); f = f.wrapping_sub(W / 2); z = z.wrapping_sub(W / 2);
        }
        self.f = f; self.z = z; self.depth = depth; self.at = at;
    } }
}
