//! Filming things for the Playdate. Working out a house, a villager or the pet from its description runs through many kilobytes of code, and on that chip
//! fetching code is what takes the time: a film of the pet costs 8 ms, one of a villager 12. So each thing is drawn once into a short list of corners and
//! triangles in its own space, and that list is shown from then on by three tiny loops, until the thing is seen from another side. The loops wait until all things of a frame are known,
//! see `flush`, or each would have to be fetched again for every thing. Things that move have a film
//! for each of a few poses, and those are kept too: a walk is the same dozen poses over and over. Colours are kept as they were lit.
use crate::{gfx::*, grey::Tone, math::*, sculpt::Eyes};
use core::ptr::{addr_of, addr_of_mut};
const SLOTS: usize = 128; const NV: usize = 1024; const NT: usize = 1400; const NS: usize = 28;
/// Corners lie on a grid of 1/900 of a metre, up to 36 metres from the middle.
const GRID: f32 = 900.0; const NONE: u32 = u32::MAX; const DEEP: f32 = 65000.0 * NEAR;
/// A corner: place, and brightness as in the picture. Four fit in one line of the cache.
#[derive(Clone, Copy)] struct Corner { p: [i16; 3], g: u16 }
/// A corner on the screen: `at` its place in 1/16 pixels, x below and y above, in one word, for every store costs the Playdate the same;
/// `w` its nearness above, 0 behind the lens, and its brightness below.
#[derive(Clone, Copy)] struct Seen { at: u32, w: u32 }
/// A triangle on its way to the painter, and one that is not plain with the film it comes from.
#[derive(Clone, Copy)] struct Face([Seen; 3]); #[derive(Clone, Copy)] struct Odd { f: Face, t: u32, shot: u32 }
/// Something that waits to be shown: a film and where it stands, or a light.
#[derive(Clone, Copy)] struct Shot { m: M, film: u16, shut: bool } #[derive(Clone, Copy)] struct Light { p: V3, r: f32, c: V3, dot: bool }
impl Seen { #[inline(always)] fn xy(&self) -> (i32, i32) { (self.at as i16 as i32, self.at as i32 >> 16) } }
/// Something round: 0 a speck (`r` is its size at one metre), 1 a glow, 2 a dot.
#[derive(Clone, Copy)] struct Spot { p: V3, c: V3, r: f32, kind: u8 }
struct Film { m: M, eye: V3, far: f32, sun: V3, light: f32, size: f32, made: f32, state: u32, detail: f32, nv: usize, nt: usize, ns: usize, full: bool, who: bool, tone: Tone, eyes: Option<(M, Eyes, V3)>, v: [Corner; NV], c: [u16; NV], uv: [[i16; 2]; NV], t: [u32; NT], s: [Spot; NS] }
static mut FILM: core::mem::MaybeUninit<[Film; SLOTS]> = core::mem::MaybeUninit::zeroed();
/// Things have numbers below this: 0 to 111 around home, 120 to 184 the folk and things of the places, 300 on the ferns and 380 on the pools of the rims.
const IDS: usize = 1024;
/// Which thing each film shows and when it was last wanted; kept apart from the films, so that looking one up is quick. `hint` says where a film was last found,
/// `last` which film of a thing was shown last, and `sun` where the light comes from for things whose light turns with them, since when `lit` was the last time.
struct Shelf { id: [u32; SLOTS], used: [u32; SLOTS], hint: [u8; 256], last: [u8; IDS], sun: [V3; 256], lit: [f32; 256], now: u32, t: f32, fresh: u32, toned: u32, at: usize, all: bool }
static mut SHELF: Shelf = Shelf { id: [NONE; SLOTS], used: [0; SLOTS], hint: [0; 256], last: [0; IDS], sun: [V3 { x: 0., y: 0., z: 0. }; 256], lit: [-99.; 256], now: 0, t: 0., fresh: 0, toned: 0, at: 0, all: false };
static mut SEEN: [Seen; NV] = [Seen { at: 0, w: 0 }; NV]; const NONE_SEEN: Seen = Seen { at: 0, w: 0 };
static mut SHOW: [Face; NT] = [Face([NONE_SEEN; 3]); NT]; const NO: usize = 600; static mut ODD: [Odd; NO] = [Odd { f: Face([NONE_SEEN; 3]), t: 0, shot: 0 }; NO];
const SHOTS: usize = 48; struct Wait { shot: [Shot; SHOTS], ns: usize, light: [Light; SHOTS], nl: usize }
static mut WAIT: Wait = Wait { shot: [Shot { m: M { x: O, y: O, z: O, t: O }, film: 0, shut: false }; SHOTS], ns: 0, light: [Light { p: O, r: 0., c: O, dot: false }; SHOTS], nl: 0 }; const O: V3 = V3 { x: 0., y: 0., z: 0. };
fn wait() -> &'static mut Wait { unsafe { &mut *addr_of_mut!(WAIT) } }
fn shelf() -> &'static mut Shelf { unsafe { &mut *addr_of_mut!(SHELF) } }
fn film(k: usize) -> &'static mut Film { unsafe { &mut (*addr_of_mut!(FILM).cast::<[Film; SLOTS]>())[k] } }

/// Once a frame, before anything is shown. `t` is the game's clock.
pub fn frame(t: f32) { let s = shelf(); s.now = s.now.wrapping_add(1); s.t = t; s.fresh = 0; s.toned = 0; }
/// Whether the film being made will be seen from every side, so that nothing may be left out.
pub fn whole() -> bool { shelf().all }
/// Whether the eyes of thing `id` were last drawn as beads, which can be shut without filming.
pub fn beady(id: u32) -> bool { let s = shelf(); let k = s.last[id as usize % IDS] as usize; s.id[k] % IDS as u32 == id && film(k).eyes.is_some() }

/// How a film may be used. `pose` numbers the poses of a thing, `every` is after how many tenths of a second it is made anew, `all` films it from all sides at once and
/// lets it turn freely, `own` keeps the light where it was when the thing began to move, so that all poses of a walk are lit alike, `now` never waits for a
/// quieter frame, `shut` hides the eyes: a blink; and `size` is anything from 0 to 1 that changes little by little and need not be followed at once.
#[derive(Clone, Copy)] pub struct Way { pub pose: u32, pub every: u32, pub all: bool, pub own: bool, pub now: bool, pub shut: bool, pub size: f32 }
pub const STILL: Way = Way { pose: 0, every: 200, all: false, own: false, now: false, shut: false, size: 1. };

/// The pose of a walk, one of twelve at one of four speeds: its number, and the step and speed to film it with.
pub fn stride(walk: f32, speed: f32) -> (u32, f32, f32) { let k = (walk * (12. / TAU) + 0.5) as u32 % 12; let v = ((speed * 4. + 0.5) as u32).clamp(1, 4); (1 + k + (v - 1) * 12, k as f32 * (TAU / 12.), v as f32 * 0.25) }
/// The same for the colt, who mostly goes at a third of her speed: the last twelve are for that alone.
pub fn trot(walk: f32, speed: f32) -> (u32, f32, f32) { let (k, w, v) = stride(walk, speed); if speed > 0.3 && speed < 0.4 { (k - (v * 4. - 1.) as u32 * 12 + 48, w, 0.35) } else { (k, w, v) } }
/// Back and forth through `n` poses in `len` seconds, so that there is never a jump: the number of the pose and its time, which lies around 0.
pub fn to_and_fro(t: f32, len: f32, n: u32) -> (u32, f32) { let u = t * (1. / len); let u = 1. - abs((u - floor(u)) * 2. - 1.); let k = ((u * n as f32) as u32).min(n - 1); (k + 1, ((k as f32 + 0.5) * (1. / n as f32) - 0.5) * 0.5 * len) }

/// `p` as seen from inside `m`, whose axes must be square to each other and one long.
#[inline] fn inside(m: &M, d: V3) -> V3 { v3(d.dot(m.x), d.dot(m.y), d.dot(m.z)) }
/// Shows thing `id`, which stands at `m`, filming it first with `draw` when that is needed: never shown before, `state` has changed, `every` tenths of a second have passed,
/// or the eye has gone round it by more than some ten degrees. `m` moves it without filming. What a film cannot hold is simply drawn.
pub fn show(g: &mut Gfx, id: u32, state: u32, every: u32, m: &M, draw: &mut dyn FnMut(&mut Gfx)) { play(g, id, state, &Way { every, now: every < 2, ..STILL }, m, draw) }
/// How badly film `k` has to be made anew: 0 not at all, 1 when there is time, 2 soon, 3 before it is shown.
fn need(f: &Film, state: u32, w: &Way, t: f32, detail: f32, eye: V3, sun: V3, light: f32) -> u32 {
    let dim = abs(f.light - light) * (1.0 / (light + 1.)); if f.state != state || abs(f.detail - detail) > 0.08 || dim > 0.25 || abs(f.size - w.size) > 0.3 { return 3; } let far = eye.len(); let step = if w.all { 1. } else { far * (1.0 / f.far) }; let shine = sun.dot(f.sun); let age = abs(t - f.made);
    let turn = if w.all { 1. } else { eye.dot(f.eye) * (1.0 / (far * f.far + 1e-6)) }; let old = age >= if w.every < 2 { 0.05 } else { w.every as f32 * 0.1 - 0.01 };
    // A walk has so many poses that each may be seen from a little further round.
    let (far_round, round) = if w.own { (0.86, 0.92) } else { (0.9, 0.95) };
    if turn < far_round || w.own && shine < 0.9 || old && w.now { 3 } else if turn < round || step < 0.75 || step > 1.35 || old || dim > 0.06 || abs(f.size - w.size) > 0.1 || shine < 0.88 && !w.all { 2 } else if turn < 0.985 || step < 0.88 || step > 1.14 || shine < 0.97 && !w.all { 1 } else { 0 }
}
#[inline(never)]
pub fn play(g: &mut Gfx, id: u32, state: u32, w: &Way, m: &M, draw: &mut dyn FnMut(&mut Gfx)) {
    let s = shelf(); let (one, own) = (id as usize % IDS, (id & 255) as usize); let key = id | w.pose << 10; let hint = (id ^ w.pose * 37) as usize & 255; let mut k = s.hint[hint] as usize; let mut hit = s.id[k] == key;
    if !hit { if let Some(j) = s.id.iter().position(|i| *i == key) { k = j; hit = true; s.hint[hint] = j as u8; } }
    let light = { let e = &g.env; let q = e.sky_amb + e.sun; q.x + q.y + q.z }; let eye = inside(m, g.eye - m.t); let mut sun = inside(m, g.env.sun_dir);
    if w.own { if s.t - s.lit[own] > 1. || s.t < s.lit[own] { s.sun[own] = sun; } s.lit[own] = s.t; sun = s.sun[own]; }
    let n = if hit { need(film(k), state, w, s.t, g.detail, eye, sun, light) } else { 3 }; let mut stale = n == 3 || n == 2 && s.fresh == 0 || n == 1 && s.fresh == 0 && s.now & 15 == 0;
    // One film a frame is enough: a pose that is not there yet may be stood in for by the last one shown. Someone who only stands about has even more time.
    if n == 3 && w.pose > 0 && (s.fresh > 0 || !w.own && s.now & 3 != 0) { let j = s.last[one] as usize; if s.id[j] % IDS as u32 == id && s.id[j] >> 10 != 0 && need(film(j), state, w, s.t, g.detail, eye, sun, light) < 3 { k = j; stale = false; } else if hit { stale = true; } }
    // Figures of the places that come into view together are not all filmed at once, see `wide.rs`.
    if stale && crate::wide::just_draw(hit && w.now, hit && { let f = film(k); f.full && f.state == state && eye.len() < f.far * 1.35 }) { draw(g); return; }
    // A film that waits to be shown must not change under it.
    if stale && hit && g.wait && s.used[k] == s.now { flush(g); }
    if stale { k = make(g, if hit { k } else { SLOTS }, key, state, w, m, [eye, sun], light, draw); s.hint[hint] = k as u8; }
    s.used[k] = s.now; s.last[one] = k as u8; let f = film(k); if f.full { draw(g); return; }
    let q = wait(); if q.ns == SHOTS { flush(g); } q.shot[q.ns] = Shot { m: *m, film: k as u16, shut: w.shut }; q.ns += 1; g.wait = true;
}
/// Makes film `k`, or a new one in place of the one that has not been wanted for the longest time, and says which.
#[inline(never)]
fn make(g: &mut Gfx, mut k: usize, key: u32, state: u32, w: &Way, m: &M, [eye, sun]: [V3; 2], light: f32, draw: &mut dyn FnMut(&mut Gfx)) -> usize {
    let s = shelf(); if k == SLOTS { let mut old = u32::MAX; for i in 0..SLOTS { let u = if s.id[i] == NONE { 0 } else { s.used[i] }; if u < old { old = u; k = i; } } s.id[k] = key; }
    let f = film(k); let (who, tone) = g.whom();
    s.fresh += 1; s.at = k; f.m = *m; f.eye = eye; f.far = eye.len().max(1e-3); f.sun = sun; f.light = light; f.size = w.size; f.made = s.t; f.state = state; f.detail = g.detail; f.nv = 0; f.nt = 0; f.ns = 0; f.full = false; f.who = who; f.tone = tone; f.eyes = None;
    let lit = g.env.sun_dir; g.env.sun_dir = m.dir(sun); s.all = w.all; g.film = true; draw(g); g.film = false; s.all = false; g.env.sun_dir = lit; tint(f); k
}
/// Lights shine through everything, so they wait, too.
pub fn light(g: &mut Gfx, p: V3, r: f32, c: V3, dot: bool) { let q = wait(); if q.nl == SHOTS { flush(g); } q.light[q.nl] = Light { p, r, c, dot }; q.nl += 1; g.wait = true; }
/// Shows all that waits: first the corners and triangles of every film, then all plain triangles, then the others, and last eyes and lights. Each step is so short that its
/// code is fetched once. Whoever wants to draw something see-through over what is there has to call this first.
#[inline(never)]
pub fn flush(g: &mut Gfx) {
    g.wait = false; let q = wait(); let (ns, nl) = (q.ns, q.nl); (q.ns, q.nl) = (0, 0);
    let (fb, zb) = g.raw(); let (mut n, mut odd) = (0, 0); let tone = g.whom().1; let s = shelf();
    // First the land's things, then the characters, who have a sharper picture of their own.
    for sharp in [false, true] { if sharp { paint::<false>(fb, zb, n); n = 0; } let (k, wide, high) = if sharp { (crate::crisp::K, crate::crisp::FW, crate::crisp::FH) } else { (1., W, H) };
    for (i, shot) in q.shot[..ns].iter().enumerate() {
        let f = film(shot.film as usize); if f.who != sharp { continue; } if s.toned == 0 && s.now & 1 == 0 && far(&f.tone, &tone) { s.toned = 1; f.tone = tone; tint(f); }
        if n + f.nt > NT { if sharp { let (fb, zb) = crate::crisp::buffers(); paint::<true>(fb, zb, n); } else { paint::<false>(fb, zb, n); } n = 0; }
        project(g, f, &shot.m, k); let was = n; (n, odd) = pick(f, i as u32, n, odd, wide, high); g.tris += (n - was) as u32;
    } }
    { let (fb, zb) = crate::crisp::buffers(); paint::<true>(fb, zb, n); } if odd > 0 { others(g, &q.shot, odd); } let who = g.whom().0;
    for shot in &q.shot[..ns] { let f = film(shot.film as usize); if f.ns > 0 || f.eyes.is_some() { if f.who { g.who(); } else { g.who_end(); } rest(g, f, &shot.m, shot.shut); } }
    if who { g.who(); } else { g.who_end(); }
    for l in &q.light[..nl] { if l.dot { g.dot(l.p, l.r as i32, l.c); } else { g.glow(l.p, l.r, l.c); } }
}
/// Whether the light has changed so much that the greys of a film want working out again: by more than one of its 128 steps.
fn far(a: &Tone, b: &Tone) -> bool { let d = |a: i32, b: i32| (a - b).abs() > 2 << 16; d(a.cap, b.cap) || d(a.land[0], b.land[0]) || d(a.who[1], b.who[1]) }
/// The greys of all corners. That is the painter's work, but done here it is done once and not for every frame.
#[inline(never)] fn tint(f: &mut Film) { let mut was = (f.c[0], 0); was.1 = grey(&f.tone, was.0, f.who); for (v, c) in f.v[..f.nv].iter_mut().zip(&f.c) { if *c != was.0 { was = (*c, grey(&f.tone, *c, f.who)); } v.g = was.1 as u16; } }
fn rgb5(c: u16) -> V3 { let c = c as u32; v3((c >> 11 << 3) as f32 + 4., (c >> 3 & 0xfc) as f32 + 2., (c << 3 & 0xf8) as f32 + 4.) }
/// The brightness, and in the lowest bit whether it belongs to a character.
fn grey(t: &Tone, c: u16, who: bool) -> u8 { (t.of(&rgb5(c), who) >> 16) as u8 & 0xfe | who as u8 }
/// What fog does to the greys of film `f` that stands at `p`: how much is left of them, of 256, and what is added, times 256.
fn veiled(g: &Gfx, f: &Film, p: V3) -> (u32, u32) { let k = (g.veil(p) * 256.) as u32; if k == 0 { return (256, 0); } (256 - k, (grey(&f.tone, colour(g.env.horizon), f.who) as u32 & 254) * k) }
/// All corners onto the screen.
#[inline(never)]
fn project(g: &Gfx, f: &Film, m: &M, k: f32) {
    const K: f32 = 1.0 / GRID; let row = |a: V3, s: f32| v3(m.x.dot(a), m.y.dot(a), m.z.dot(a)) * (s * K); let d = m.t - g.eye;
    let (rx, ry, rz) = (row(g.rt, g.focal * 16. * k), row(v3(0., 1., 0.), g.focal * -16. * k), row(g.fw, 1.)); let (tx, ty, tz) = (d.dot(g.rt) * g.focal * 16. * k, d.y * g.focal * -16. * k, d.dot(g.fw)); let (cx, cy) = (W as f32 * 8. * k, g.cy * 16. * k);
    let out = unsafe { &mut *addr_of_mut!(SEEN) }; let (keep, fog) = veiled(g, f, m.t);
    for (o, v) in out[..f.nv].iter_mut().zip(&f.v[..f.nv]) {
        let (x, y, z) = (v.p[0] as f32, v.p[1] as f32, v.p[2] as f32); let e = x * rz.x + y * rz.y + z * rz.z + tz;
        if e < NEAR { o.w = 0; continue; } let i = 1.0 / e;
        // Far outside the picture the exact place does not matter.
        let (sx, sy) = (((x * rx.x + y * rx.y + z * rx.z + tx) * i + cx) as i16, ((x * ry.x + y * ry.y + z * ry.z + ty) * i + cy) as i16);
        o.at = sx as u16 as u32 | (sy as u16 as u32) << 16; o.w = ((i * DEEP) as u32) << 16 | (v.g as u32 & 254) * keep + fog >> 8 & 254 | v.g as u32 & 1;
    }
}
/// Picks the triangles that face us, lie in the picture and cover the middle of at least one pixel, as far as their box can tell. Those that are not plain go to a list of their own.
#[inline(never)]
fn pick(f: &Film, shot: u32, mut n: usize, mut odd: usize, wide: usize, high: usize) -> (usize, usize) {
    let seen = unsafe { &*addr_of!(SEEN) }; let out = unsafe { &mut *addr_of_mut!(SHOW) };
    for t in f.t[..f.nt].iter() { let t = *t;
        let (a, b, c) = unsafe { (seen.get_unchecked((t & 1023) as usize), seen.get_unchecked((t >> 10 & 1023) as usize), seen.get_unchecked((t >> 20 & 1023) as usize)) };
        let face = Face([*a, *b, *c]); let mut put = || if odd < NO { unsafe { (*addr_of_mut!(ODD))[odd] = Odd { f: face, t, shot }; } odd += 1; };
        // Partly behind the lens: to be trimmed.
        if a.w == 0 || b.w == 0 || c.w == 0 { if a.w | b.w | c.w != 0 { put(); } continue; }
        let ((ax, ay), (bx, by), (cx, cy)) = (a.xy(), b.xy(), c.xy());
        let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay); if area == 0 || area > 0 && t >> 30 != 0 { continue; }
        let span = |p: i32, q: i32, r: i32, end: i32| (p.min(q).min(r) + 8 >> 4).max(0) < (p.max(q).max(r) + 8 >> 4).min(end);
        if !span(ax, bx, cx, wide as i32) || !span(ay, by, cy, high as i32) { continue; }
        if t >> 31 != 0 && (t >> 30 == 2 || a.w >> 16 > CLOSE) { put(); continue; }
        if n < NT { out[n] = face; n += 1; }
    }
    (n, odd)
}
/// The kinds of triangle a film knows, by the two bits kept with each: seen from both sides, then from the front only: plain, half see-through, stone.
/// Fur and leaves are left plain, for on so few dots their pattern hardly shows; so is stone more than about a dozen metres off.
const ROCK: u8 = TEXTURED + crate::tex::STONE; const BARE: i16 = i16::MIN; const CLOSE: u32 = 2600;
/// The plain triangles, all in whole numbers but for the slopes of depth and brightness of the larger ones. This runs a few hundred times a frame, so all of it together
/// with its rows must stay well below the 4 KB of code that the chip holds close by.
#[inline(never)]
fn paint<const SHARP: bool>(fb: *mut u8, zb: *mut u16, n: usize) {
    let (wide, high) = if SHARP { (crate::crisp::FW, crate::crisp::FH) } else { (W, H) };
    let show = unsafe { &*addr_of!(SHOW) };
    for face in &show[..n] {
        let Face([a, b, c]) = *face; let who = a.w & 1;
        // From top to bottom. Whole words compare by y first.
        let (mut p, mut q, mut r) = (a.at as i32, b.at as i32, c.at as i32); if p > q { core::mem::swap(&mut p, &mut q); } if q > r { core::mem::swap(&mut q, &mut r); } if p > q { core::mem::swap(&mut p, &mut q); }
        let x = |p: i32| p as i16 as i32; let row = |p: i32| ((p >> 16) + 8) >> 4; let mut y = row(p).max(0); let y1 = row(r).min(high as i32); if y >= y1 { continue; }
        // Where a side crosses the middle of row `y` and its step from row to row, in 1/65536 pixels, half a pixel on: the whole part names the first pixel whose middle lies past it.
        let edge = |s: i32, t: i32, y: i32| { let m = ((x(t) - x(s)) << 12) / ((t >> 16) - (s >> 16)); ((x(s) << 12) + 32768 + m * (y * 16 + 8 - (s >> 16)), m << 4) };
        let ym = row(q).clamp(y, y1); let (mut lx, ld) = edge(p, r, y); let (mut sx, mut sd) = (0, 0); let mut turn = y; if y < ym { (sx, sd) = edge(p, q, y); turn = ym; }
        let ((ax, ay), (bx, by), (cx, cy)) = (a.xy(), b.xy(), c.xy()); let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
        let grey = |s: &Seen| (s.w & 254) as i32; let near = |s: &Seen| (s.w >> 16) as i32; let mut f = unsafe { fb.add(y as usize * wide) }; let mut z = unsafe { zb.add(y as usize * wide) };
        if area.abs() < 14 * 256 {
            // Small ones get one brightness and one depth.
            let w = (near(&a) + near(&b) + near(&c)) as u32 * 21845 >> 16; let v = ((grey(&a) + grey(&b) + grey(&c)) as u32 * 21846 >> 16 & 0xfe) | who;
            loop {
                if y == turn { (sx, sd) = edge(q, r, y); turn = -1; }
                let (l, e) = if lx < sx { (lx >> 16, sx >> 16) } else { (sx >> 16, lx >> 16) }; lx = lx.wrapping_add(ld); sx = sx.wrapping_add(sd); let mut l = l.max(0) as usize; let e = e.min(wide as i32); if SHARP && (l as i32) < e { crate::crisp::touch(y as usize, l, e as usize); }
                while (l as i32) < e { unsafe { if *z.add(l) as u32 <= w { *z.add(l) = w as u16; *f.add(l) = v as u8; } } l += 1; }
                y += 1; if y >= y1 { break; } unsafe { f = f.add(wide); z = z.add(wide); }
            }
            continue;
        }
        let ia = 256.0 / area as f32; let k = ia * (1. / 16.); let (e1x, e1y, e2x, e2y) = ((bx - ax) as f32 * k, (by - ay) as f32 * k, (cx - ax) as f32 * k, (cy - ay) as f32 * k);
        // From the first pixel of the first row on. Sums may wrap; what counts comes out right.
        let (ix, iy) = (ax >> 4, ay >> 4); let (fx, fy) = ((ix * 16 + 8 - ax) as f32 * (1. / 16.), (iy * 16 + 8 - ay) as f32 * (1. / 16.));
        let plan = |a: i32, b: i32, c: i32, s: f32| { let (p, q) = ((b - a) as f32 * s, (c - a) as f32 * s); let (gx, gy) = (p * e2y - q * e1y, q * e1x - p * e2x); let (dx, dy) = (gx as i32, gy as i32); (((a as f32 * s + fx * gx + fy * gy) as i32).wrapping_sub(dx.wrapping_mul(ix)).wrapping_add(dy.wrapping_mul(y - iy)), dx, dy) };
        let ((mut w, wx, wy), (mut v, vx, vy)) = (plan(near(&a), near(&b), near(&c), 16384.), plan(grey(&a), grey(&b), grey(&c), 65536.));
        loop {
            if y == turn { (sx, sd) = edge(q, r, y); turn = -1; }
            let (l, e) = if lx < sx { (lx >> 16, sx >> 16) } else { (sx >> 16, lx >> 16) }; lx = lx.wrapping_add(ld); sx = sx.wrapping_add(sd); let x0 = l.max(0); let n = e.min(wide as i32) - x0;
            if n > 0 { if SHARP { crate::crisp::touch(y as usize, x0 as usize, (x0 + n) as usize); }
                let (mut w0, mut v0, mut dw, mut dv) = (w.wrapping_add(wx.wrapping_mul(x0)), v.wrapping_add(vx.wrapping_mul(x0)), wx, vx); let (we, ve) = (w0.wrapping_add(wx.wrapping_mul(n - 1)), v0.wrapping_add(vx.wrapping_mul(n - 1)));
                if (v0 | ve) as u32 >> 24 != 0 || (w0 | we) < 0 { (w0, dw, v0, dv) = mend(n, w0, we, v0, ve); }
                unsafe { span(f.add(x0 as usize), z.add(x0 as usize), n as usize, w0 as u32, dw as u32, v0 as u32, dv as u32, who); }
            }
            w = w.wrapping_add(wy); v = v.wrapping_add(vy); y += 1; if y >= y1 { break; } unsafe { f = f.add(wide); z = z.add(wide); }
        }
    }
}
/// Rounding on thin triangles can overshoot; this pulls both ends of a row back into range.
#[cold] #[inline(never)] fn mend(n: i32, w: i32, we: i32, v: i32, ve: i32) -> (i32, i32, i32, i32) { let m = (n - 1).max(1); let (v, w) = (v.clamp(0, 0xffffff), w.max(0)); (w, (we.max(0) - w) / m, v, (ve.clamp(0, 0xffffff) - v) / m) }
/// One row: depth `w` in 18.14, brightness `v` in 8.16, as in `grey.rs`. Safety: `n` pixels, at least one, from `f` and `z` on are ours.
#[inline(always)] unsafe fn span(f: *mut u8, z: *mut u16, n: usize, w: u32, dw: u32, v: u32, dv: u32, who: u32) {
    #[cfg(target_arch = "arm")] unsafe { core::arch::asm!(
        "2:", "ldrh {o}, [{z}], #2", "lsr {t}, {w}, #14", "add {w}, {dw}", "cmp {t}, {o}", "ubfx {o}, {v}, #17, #7", "add {v}, {dv}",
        "itt hs", "strhhs {t}, [{z}, #-2]", "orrhs {o}, {who}, {o}, lsl #1", "it hs", "strbhs {o}, [{f}]", "add {f}, #1", "subs {n}, #1", "bne 2b",
        f = inout(reg) f => _, z = inout(reg) z => _, n = inout(reg) n => _, w = inout(reg) w => _, v = inout(reg) v => _, dw = in(reg) dw, dv = in(reg) dv, who = in(reg) who, t = out(reg) _, o = out(reg) _, options(nostack)); }
    #[cfg(not(target_arch = "arm"))] { let (mut w, mut v) = (w, v); for i in 0..n { unsafe { let t = (w >> 14) as u16; if t >= *z.add(i) { *z.add(i) = t; *f.add(i) = (v >> 16 & 0xfe | who) as u8; } } w = w.wrapping_add(dw); v = v.wrapping_add(dv); } }
}
/// Glass, stone close by with its pattern, and what has to be trimmed at the lens go to the painter that all else uses.
#[inline(never)]
fn others(g: &mut Gfx, shots: &[Shot], n: usize) {
    let odd = unsafe { &*addr_of!(ODD) }; let who = g.whom().0;
    for glass in [false, true] { for o in &odd[..n] {
        let (kind, shot) = (o.t >> 30, &shots[o.shot as usize]); if (kind == 2) != glass { continue; } let rock = kind == 3; let f = film(shot.film as usize); let (veil, far) = (g.veil(shot.m.t), g.env.horizon); let hue = |c: u16| { let c = rgb5(c); if veil > 0. { c.lerp(far, veil) } else { c } }; if f.who { g.who(); } else { g.who_end(); }
        let at = |k: usize| { let i = (o.t >> (k * 10) & 1023) as usize; let s = &o.f.0[k]; let (x, y) = s.xy(); let [u, v] = if rock && f.uv[i][0] != BARE { f.uv[i] } else { [0; 2] }; if s.w == 0 { return Sv { x: 0., y: 0., w: 0., c: hue(f.c[i]), u, v }; } let k = if f.who { 1. / (16. * crate::crisp::K) } else { 1. / 16. }; Sv { x: x as f32 * k, y: y as f32 * k, w: (s.w >> 16) as f32, c: hue(f.c[i]), u, v } };
        let v = [at(0), at(1), at(2)]; let mode = [OPAQUE, OPAQUE, HALF, ROCK][kind as usize]; if v.iter().all(|v| v.w > 0.) { g.tri_mode(mode, &v[0], &v[1], &v[2], false); continue; }
        let p = [0, 1, 2].map(|k| { let p = f.v[(o.t >> (k * 10) & 1023) as usize].p; shot.m.pt(v3(p[0] as f32, p[1] as f32, p[2] as f32) * (1. / GRID)) }); let z = p.map(|p| (p - g.eye).dot(g.fw) - NEAR * 1.02); let mut q = [Sv::default(); 4]; let mut m = 0;
        for i in 0..3 { let k = (i + 1) % 3; if z[i] >= 0. { q[m] = g.project(p[i], v[i].c).uv(v[i].u, v[i].v); m += 1; }
            if (z[i] >= 0.) != (z[k] >= 0.) { let t = z[i] / (z[i] - z[k]); let mix = |a: i16, b: i16| lerp(a as f32, b as f32, t) as i16; q[m] = g.project(p[i].lerp(p[k], t), v[i].c.lerp(v[k].c, t)).uv(mix(v[i].u, v[k].u), mix(v[i].v, v[k].v)); m += 1; } }
        for i in 2..m { g.tri_mode(mode, &q[0], &q[i - 1], &q[i], kind != 0); }
    } }
    if who { g.who(); } else { g.who_end(); }
}
/// Lights and eyes, which come after the triangles.
#[inline(never)]
fn rest(g: &mut Gfx, f: &Film, m: &M, shut: bool) {
    for s in &f.s[..f.ns] { let p = m.pt(s.p); match s.kind { 0 => { let z = (p - g.eye).dot(g.fw); if z > NEAR { g.speck(p, s.r / z, s.c); } } 1 => g.glow(p, s.r, s.c), _ => g.dot(p, s.r as i32, s.c) } }
    if shut { return; }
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
    let from = f.nv.saturating_sub(10); let k = match f.v[from..f.nv].iter().zip(&f.c[from..f.nv]).position(|(v, c)| v.p == q && *c == c5) { Some(k) => from + k, None => { if f.nv == NV - 1 { f.full = true; return Sv { x: 0., y: 0., w: 1., c, u: 0, v: 0 }; } f.v[f.nv] = Corner { p: q, g: 0 }; f.c[f.nv] = c5; f.uv[f.nv] = [BARE; 2]; f.nv += 1; f.nv - 1 } };
    Sv { x: k as f32, y: 0., w: 1000., c, u: 0, v: 0 }
}
#[inline(never)]
pub fn tri(mode: u8, a: &Sv, b: &Sv, c: &Sv, cull: bool) {
    let f = film(shelf().at); if f.nt == NT { f.full = true; return; } let kind = if mode == HALF { 2 } else if mode == ROCK && cull { 3 } else { cull as u32 };
    let i = [a, b, c].map(|s| { let mut k = (s.x as usize).min(NV - 2); f.c[k] = colour(s.c);
        // Two faces may meet in a corner with a different part of the pattern each.
        if kind == 3 { let q = [s.u, s.v]; if f.uv[k][0] == BARE { f.uv[k] = q; } else if f.uv[k] != q && f.nv < NV - 1 { f.v[f.nv] = f.v[k]; f.c[f.nv] = f.c[k]; k = f.nv; f.uv[k] = q; f.nv += 1; } } k as u32 }); if i[0] == i[1] || i[1] == i[2] || i[0] == i[2] { return; }
    f.t[f.nt] = i[0] | i[1] << 10 | i[2] << 20 | kind << 30; f.nt += 1;
}
/// A speck, glow or dot. A speck comes with its size in pixels as seen now.
#[inline(never)]
pub fn spot(g: &Gfx, p: V3, r: f32, c: V3, kind: u8) {
    let f = film(shelf().at); if f.ns == NS { f.full = true; return; } let r = if kind == 0 { r * (p - g.eye).dot(g.fw).max(NEAR) } else { r }; f.s[f.ns] = Spot { p: put(f, p), c, r, kind }; f.ns += 1;
}
/// Small eyes are laid on whole dots, so they are drawn fresh each time.
pub fn eyes(g: &Gfx, h: &M, e: &Eyes) { let f = film(shelf().at); let i = |v: V3| inside(&f.m, v); f.eyes = Some((M { x: i(h.x), y: i(h.y), z: i(h.z), t: put(f, h.t) }, *e, g.env.lamp)); }
