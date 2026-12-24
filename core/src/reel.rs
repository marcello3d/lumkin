//! Filming things for the Playdate. Working out a house, a villager or the pet from its description runs through many kilobytes of code, and on that chip
//! fetching code is what takes the time. So each thing is drawn once into a short list of corners and triangles in its own space, and that list is
//! shown from then on by one tiny loop, until the thing has moved its limbs or is seen from another side. Colours are kept as they were lit.
use crate::{gfx::*, math::*, sculpt::Eyes};
use core::ptr::{addr_of, addr_of_mut};
const SLOTS: usize = 40; const NV: usize = 1023; const NT: usize = 1400; const NS: usize = 28;
/// Corners lie on a grid of 1/900 of a metre, up to 36 metres from the middle.
const GRID: f32 = 900.0; const NONE: u32 = u32::MAX; const DEEP: f32 = 65000.0 * NEAR;
/// A corner: place and colour, as in the picture. Four fit in one line of the cache.
#[derive(Clone, Copy)] struct Corner { p: [i16; 3], c: u16 }
/// A corner on the screen, in 1/16 pixels: x below, y above, in one word, for every store costs the Playdate the same. `w` is 0 behind the lens.
#[derive(Clone, Copy)] struct Seen { at: u32, w: f32 }
impl Seen { #[inline(always)] fn xy(&self) -> (i32, i32) { (self.at as i16 as i32, self.at as i32 >> 16) } }
/// Something round: 0 a speck (`r` is its size at one metre), 1 a glow, 2 a dot.
#[derive(Clone, Copy)] struct Spot { p: V3, c: V3, r: f32, kind: u8 }
struct Film { m: M, eye: V3, far: f32, made: u32, state: u32, detail: f32, nv: usize, nt: usize, ns: usize, full: bool, eyes: Option<(M, Eyes, V3)>, v: [Corner; NV], uv: [[i16; 2]; NV], t: [u32; NT], s: [Spot; NS] }
static mut FILM: core::mem::MaybeUninit<[Film; SLOTS]> = core::mem::MaybeUninit::zeroed();
/// Which thing each film shows and when it was last wanted; kept apart from the films, so that looking one up is quick.
struct Shelf { id: [u32; SLOTS], used: [u32; SLOTS], now: u32, fresh: u32, at: usize }
static mut SHELF: Shelf = Shelf { id: [NONE; SLOTS], used: [0; SLOTS], now: 0, fresh: 0, at: 0 };
static mut SEEN: [Seen; NV] = [Seen { at: 0, w: 0. }; NV];
static mut SHOW: [u16; NT] = [0; NT];
// Safety, here and below: drawing happens on one thread, one call at a time.
fn shelf() -> &'static mut Shelf { unsafe { &mut *addr_of_mut!(SHELF) } }
fn film(k: usize) -> &'static mut Film { unsafe { &mut (*addr_of_mut!(FILM).cast::<[Film; SLOTS]>())[k] } }

/// Once a frame, before anything is shown.
pub fn frame() { let s = shelf(); s.now = s.now.wrapping_add(1); s.fresh = 0; }

/// `p` as seen from inside `m`, whose axes must be square to each other and one long.
#[inline] fn inside(m: &M, d: V3) -> V3 { v3(d.dot(m.x), d.dot(m.y), d.dot(m.z)) }
/// Shows thing `id`, which stands at `m`, filming it first with `draw` when that is needed: never shown before, `state` has changed, `every` frames have passed,
/// or the eye has gone round it by more than some ten degrees. `m` moves it without filming. What a film cannot hold is simply drawn.
#[inline(never)]
pub fn show(g: &mut Gfx, id: u32, state: u32, every: u32, m: &M, draw: &mut dyn FnMut(&mut Gfx)) {
    let s = shelf(); let now = s.now; let mut k = 0; let mut old = u32::MAX; let mut hit = false;
    for i in 0..SLOTS { if s.id[i] == id { k = i; hit = true; break; } let u = if s.id[i] == NONE { 0 } else { s.used[i] }; if u < old { old = u; k = i; } }
    s.used[k] = now; s.id[k] = id; let f = film(k); let eye = inside(m, g.eye - m.t); let far = eye.len();
    let stale = !hit || f.state != state || abs(f.detail - g.detail) > 0.08 || {
        let age = now.wrapping_sub(f.made); let turn = eye.dot(f.eye) * (1.0 / (far * f.far + 1e-6)); let step = far * (1.0 / f.far);
        age >= every || turn < 0.94 || step < 0.75 || step > 1.35 || s.fresh == 0 && (turn < 0.985 || step < 0.88 || step > 1.14)
    };
    if stale {
        s.fresh += 1; s.at = k; f.m = *m; f.eye = eye; f.far = far.max(1e-3); f.made = now; f.state = state; f.detail = g.detail; f.nv = 0; f.nt = 0; f.ns = 0; f.full = false; f.eyes = None;
        g.film = true; draw(g); g.film = false;
    }
    if f.full { draw(g); return; }
    project(g, f, m); let n = pick(f); g.tris += n as u32; paint(g, f, n);
    if f.ns > 0 || f.eyes.is_some() { rest(g, f, m); }
}
/// All corners onto the screen.
#[inline(never)]
fn project(g: &Gfx, f: &Film, m: &M) {
    const K: f32 = 1.0 / GRID; let row = |a: V3, s: f32| v3(m.x.dot(a), m.y.dot(a), m.z.dot(a)) * (s * K); let d = m.t - g.eye;
    let (rx, ry, rz) = (row(g.rt, g.focal * 16.), row(v3(0., 1., 0.), g.focal * -16.), row(g.fw, 1.)); let (tx, ty, tz) = (d.dot(g.rt) * g.focal * 16., d.y * g.focal * -16., d.dot(g.fw)); let (cx, cy) = (W as f32 * 8., g.cy * 16.);
    let out = unsafe { &mut *addr_of_mut!(SEEN) };
    for (o, v) in out[..f.nv].iter_mut().zip(&f.v[..f.nv]) {
        let (x, y, z) = (v.p[0] as f32, v.p[1] as f32, v.p[2] as f32); let e = x * rz.x + y * rz.y + z * rz.z + tz;
        if e < NEAR { o.w = 0.; continue; } let i = 1.0 / e;
        // Far outside the picture the exact place does not matter.
let (sx, sy) = (((x * rx.x + y * rx.y + z * rx.z + tx) * i + cx) as i16, ((x * ry.x + y * ry.y + z * ry.z + ty) * i + cy) as i16);
        o.at = sx as u16 as u32 | (sy as u16 as u32) << 16; o.w = i * DEEP;
    }
}
/// Picks the triangles that face us, lie in the picture and cover the middle of at least one pixel, as far as their box can tell.
#[inline(never)]
fn pick(f: &Film) -> usize {
    let seen = unsafe { &*addr_of!(SEEN) }; let out = unsafe { &mut *addr_of_mut!(SHOW) }; let mut n = 0;
    for (k, t) in f.t[..f.nt].iter().enumerate() {
        let (a, b, c) = unsafe { (seen.get_unchecked((*t & 1023) as usize), seen.get_unchecked((*t >> 10 & 1023) as usize), seen.get_unchecked((*t >> 20 & 1023) as usize)) };
        let ((ax, ay), (bx, by), (cx, cy)) = (a.xy(), b.xy(), c.xy());
        let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay); if area == 0 || area > 0 && *t >> 30 != 0 { continue; }
        let span = |p: i32, q: i32, r: i32, end: i32| (p.min(q).min(r) + 8 >> 4).max(0) < (p.max(q).max(r) + 8 >> 4).min(end);
        if !span(ax, bx, cx, W as i32) || !span(ay, by, cy, H as i32) || a.w == 0. || b.w == 0. || c.w == 0. { continue; }
        out[n] = k as u16; n += 1;
    }
    n
}
/// The kinds of triangle a film knows, by the two bits kept with each: seen from both sides, then from the front only: plain, half see-through, stone.
/// Fur and leaves are left plain, for on so few dots their pattern hardly shows; so is stone more than about a dozen metres off.
const KIND: [u8; 4] = [OPAQUE, OPAQUE, HALF, OPAQUE]; const ROCK: u8 = TEXTURED + crate::tex::STONE; const BARE: i16 = i16::MIN;
#[inline(never)]
fn paint(g: &mut Gfx, f: &Film, n: usize) {
    let (seen, show) = unsafe { (&*addr_of!(SEEN), &*addr_of!(SHOW)) };
    for k in &show[..n] {
        let t = f.t[*k as usize]; let at = |i: u32| { let i = (i & 1023) as usize; let (s, c) = (&seen[i], f.v[i].c as u32); let (x, y) = s.xy(); Sv { x: x as f32 * (1. / 16.), y: y as f32 * (1. / 16.), w: s.w, c: v3((c >> 11 << 3) as f32 + 4., (c >> 3 & 0xfc) as f32 + 2., (c << 3 & 0xf8) as f32 + 4.), u: 0, v: 0 } };
        let mut v = [at(t), at(t >> 10), at(t >> 20)]; let mut mode = KIND[(t >> 30) as usize];
        if t >> 30 == 3 && v[0].w > 1900. { mode = ROCK; for (n, v) in v.iter_mut().enumerate() { let [a, b] = f.uv[(t >> (n * 10) & 1023) as usize]; v.u = a; v.v = b; } }
        g.tri_mode(mode, &v[0], &v[1], &v[2], false); g.tris -= 1;
    }
}
/// Lights and eyes, which come after the triangles.
#[inline(never)]
fn rest(g: &mut Gfx, f: &Film, m: &M) {
    for s in &f.s[..f.ns] { let p = m.pt(s.p); match s.kind { 0 => { let z = (p - g.eye).dot(g.fw); if z > NEAR { g.speck(p, s.r / z, s.c); } } 1 => g.glow(p, s.r, s.c), _ => g.dot(p, s.r as i32, s.c) } }
    if let Some((h, e, lamp)) = &f.eyes { let own = g.env.lamp; g.env.lamp = *lamp; let h = M { x: m.dir(h.x), y: m.dir(h.y), z: m.dir(h.z), t: m.pt(h.t) }; crate::models::beads(g, &h, e); g.env.lamp = own; }
}
// ---- while filming ----
/// Five or six bits of each colour. Not a brightness yet, for that depends on the light and on who is drawn.
fn colour(c: V3) -> u16 { let f = |v: f32| clamp(v, 0., 255.) as u16; (f(c.x) >> 3) << 11 | (f(c.y) >> 2) << 5 | f(c.z) >> 3 }
fn put(f: &Film, p: V3) -> V3 { inside(&f.m, p - f.m.t) }
/// `Gfx::project` while filming: the corner goes into the film, and its number travels in place of `x`.
#[inline(never)]
pub fn corner(p: V3, c: V3) -> Sv {
    let f = film(shelf().at); let q = put(f, p) * GRID; let q = [q.x, q.y, q.z].map(|v| (v + if v < 0. { -0.5 } else { 0.5 }) as i16); let c5 = colour(c);
    // Many shapes ask for the same corner again and again.
    let from = f.nv.saturating_sub(10); let k = match f.v[from..f.nv].iter().position(|v| v.p == q && v.c == c5) { Some(k) => from + k, None => { if f.nv == NV { f.full = true; return Sv { x: 0., y: 0., w: 1., c, u: 0, v: 0 }; } f.v[f.nv] = Corner { p: q, c: c5 }; f.uv[f.nv] = [BARE; 2]; f.nv += 1; f.nv - 1 } };
    Sv { x: k as f32, y: 0., w: 1000., c, u: 0, v: 0 }
}
#[inline(never)]
pub fn tri(mode: u8, a: &Sv, b: &Sv, c: &Sv, cull: bool) {
    let f = film(shelf().at); if f.nt == NT { f.full = true; return; } let kind = if mode == HALF { 2 } else if mode == ROCK && cull { 3 } else { cull as u32 };
    let i = [a, b, c].map(|s| { let mut k = (s.x as usize).min(NV - 1); f.v[k].c = colour(s.c);
        // Two faces may meet in a corner with a different part of the pattern each.
        if kind == 3 { let q = [s.u, s.v]; if f.uv[k][0] == BARE { f.uv[k] = q; } else if f.uv[k] != q && f.nv < NV { f.v[f.nv] = f.v[k]; k = f.nv; f.uv[k] = q; f.nv += 1; } } k as u32 }); if i[0] == i[1] || i[1] == i[2] || i[0] == i[2] { return; }
    f.t[f.nt] = i[0] | i[1] << 10 | i[2] << 20 | kind << 30; f.nt += 1;
}
/// A speck, glow or dot. A speck comes with its size in pixels as seen now.
#[inline(never)]
pub fn spot(g: &Gfx, p: V3, r: f32, c: V3, kind: u8) {
    let f = film(shelf().at); if f.ns == NS { f.full = true; return; } let r = if kind == 0 { r * (p - g.eye).dot(g.fw).max(NEAR) } else { r }; f.s[f.ns] = Spot { p: put(f, p), c, r, kind }; f.ns += 1;
}
/// Small eyes are laid on whole dots, so they are drawn fresh each time.
pub fn eyes(g: &Gfx, h: &M, e: &Eyes) { let f = film(shelf().at); let i = |v: V3| inside(&f.m, v); f.eyes = Some((M { x: i(h.x), y: i(h.y), z: i(h.z), t: put(f, h.t) }, *e, g.env.lamp)); }
