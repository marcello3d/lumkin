//! What makes a berry bush a berry bush, from any distance: long stalks that arch over it with a fat berry at every tip, and more berries on its
//! leaves. No tree, rock or shrub has either. Discs and thin strips do all of it, in colour and in black and white, so it costs next to nothing.
use crate::gfx::*;
use crate::math::*;

/// Metres from which on a bush is painted in its simpler shape.
const FAR: f32 = if MONO { 11. } else { 15. };

/// A strip from `a` to `b`, so many metres wide but never thinner than `least` pixels, in one flat colour.
pub fn strand(g: &mut Gfx, a: V3, b: V3, wide: f32, least: f32, c: V3) {
    let (p, q) = (g.project(a, c), g.project(b, c)); if p.w <= 0. || q.w <= 0. { return; } let (dx, dy) = (q.x - p.x, q.y - p.y); let k = inv_sqrt(dx * dx + dy * dy + 1e-3);
    let half = |w: f32| (wide * 0.5 * px(g, w)).max(least * 0.5); let (n, m) = (half(p.w), half(q.w)); let at = |v: Sv, r: f32| Sv { x: v.x - dy * k * r, y: v.y + dx * k * r, ..v };
    let (a, b, d, e) = (at(p, n), at(p, -n), at(q, m), at(q, -m)); g.tri::<OPAQUE>(a, b, d, false); g.tri::<OPAQUE>(b, e, d, false);
}
/// Pixels to the metre at depth `w`.
#[inline] pub fn px(g: &Gfx, w: f32) -> f32 { g.focal * w * (1. / (65000. * NEAR)) }
/// Whole pixels, so that something two pixels wide does not shimmer between one and three.
fn snap(v: f32) -> f32 { floor(v + 0.5) }

/// Colours under this frame's light. Berries keep some light of their own, a little more in the dark, and let less haze in front of them than all else does.
struct Ink { berry: V3, shine: V3, cane: V3, edge: V3 }
fn ink(g: &Gfx, z: f32, ripe: bool) -> Ink {
    if MONO { return Ink { berry: rgb(if ripe { 0xffffff } else { 0x606060 }), shine: rgb(0xffffff), cane: rgb(0), edge: rgb(0) }; }
    let e = &g.env; let lit = e.sky_amb * 0.7 + e.gnd_amb * 0.3 + e.sun * 0.6; let haze = 0.4 * clamp((z - e.fog0) * recip(e.fog1 - e.fog0), 0., 1.);
    let on = |c: u32, own: f32| { let c = rgb(c); c.mulv(lit).lerp(c, own).lerp(e.horizon, haze) };
    if ripe { Ink { berry: on(0xe8263c, 0.42), shine: on(0xffc4b8, 0.4), cane: on(0x33502c, 0.1), edge: on(0x7c1230, 0.25) } } else { Ink { berry: on(0x9cb050, 0.1), shine: on(0xc8d488, 0.1), cane: on(0x4c6a38, 0.05), edge: on(0x55682c, 0.05) } }
}
/// One berry: dark all round, bright within, and a glint. Close to, it is truly round.
fn berry(g: &mut Gfx, p: V3, r: f32, least: f32, c: &Ink) {
    let s = g.project(p, c.berry); if s.w <= 0. { return; } let k = px(g, s.w); let w = (s.w * (1. + 0.4 * r * k * recip(g.focal))).min(65000.) as u16;
    let small = r * k < 2. * SF; let r = (r * k).max(least); let (x, y) = if small { (snap(s.x), snap(s.y)) } else { (s.x, s.y) };
    g.disc(x, y, r + if MONO { 1. } else { SF.max(r * 0.16) }, c.edge, 3, w); g.disc(x, y, r, c.berry, 3, w);
    if !MONO && r > 1.6 { g.disc(x - r * 0.3, y - r * 0.35, (r * 0.34).max(0.7), c.shine, 3, w); }
}
/// Stalks and berries of bush number `i`, whose foot is at `p`. `grown` goes from 0, just picked, to 1, ripe.
/// `body` paints the leaves: it is told the size to paint them in, as bushes far away are made a little larger than they are.
#[inline(never)] pub fn stalks(g: &mut Gfx, i: usize, p: V3, grown: f32, t: f32) {
    let up = v3(0., 1., 0.); let z = (p - g.eye).dot(g.fw); if z < 0.8 { return; } let ripe = grown >= 1.; let c = ink(g, z, ripe); let size = far_size(g, z); let far = z > FAR; let sway = 0.05 * sin(t * 1.3 + i as f32 * 2.);
    // Picked bare the stalks stand up straight; the heavier the berries, the lower they hang.
    let bend = if ripe { 1. } else { 0.45 + 0.3 * grown }; let r = if ripe { 0.19 } else { 0.05 + 0.06 * grown }; let least = if ripe { if MONO { 1.0 } else { 1.15 } } else { 0.6 };
    // In black and white a bush far away is a plain black mound with white dots all over it, just in front of its leaves, as any step in depth would be drawn as a line: nothing else in the land is both, and stalks would only blur it.
    if MONO && far && ripe { let s = g.project(p + up * (0.42 * size) - g.fw * 0.34, c.berry); if s.w > 0. { let (k, x, y) = ((0.86 * size * px(g, s.w)).max(4.) * (1. / 5.6), snap(s.x), snap(s.y)); for (dx, dy) in [(0f32, -3f32), (-3., -1.), (3., -1.), (0., 1.)] { g.disc(x + snap(dx * k), y + snap(dy * k), k.max(1.), c.berry, 3, s.w as u16); } } return; }
    let n = if far { 2 } else { 3 };
    for k in 0..n {
        // From far away the two stalks always lean left and right, so the shape is the same from everywhere.
        let d = if far { g.rt * if k == 0 { -1. } else { 1. } } else { let a = i as f32 * 2. + k as f32 * (TAU / 3.); v3(cos(a), 0., sin(a)) }; let at = |x: f32, y: f32| p + (d * (x * bend + sway * y) + up * y) * size;
        let (root, top, over, tip) = (at(0.1, 0.55), at(0.38, 1.26), at(0.78, 1.36 - 0.1 * bend), at(1.08, 1.36 - 0.42 * bend));
        let thin = if MONO { 0.9 } else { 1.2 }; strand(g, root, top, 0.07, thin, c.cane); strand(g, top, over, 0.06, thin, c.cane); strand(g, over, tip, 0.05, thin, c.cane);
        if ripe || !far && grown > 0.1 { berry(g, tip - up * (r * size), r * size, least, &c); }
    }
    if grown < 0.3 { return; }
    if far { if ripe { let near = g.fw * (-0.8 * size); for (x, y) in [(-0.42f32, 0.42f32), (0.4, 0.3), (0.02, 0.78)] { berry(g, p + near + (g.rt * x + up * y) * size, r * size, least, &c); } } return; }
    for k in 0..8 { if MONO && k & 1 == 1 { continue; } let (a, y) = (i as f32 + k as f32 * 2.4, 0.2 + 0.075 * k as f32); let q = 0.86 * sqrt(1. - (y - 0.28) * (y - 0.28) * 2.6); let d = v3(cos(a), 0., sin(a)); let q = p + d * q + up * y; if (g.eye - q).dot(d + up * 0.4) > 0. { berry(g, q, r * if MONO { 0.8 } else { 0.92 }, least, &c); } }
}
/// How much larger than life a bush is painted, `z` metres ahead: from some twenty metres on it shrinks no further.
pub fn far_size(g: &Gfx, z: f32) -> f32 { clamp(z * (if MONO { 5.6 } else { 5.2 }) * recip(0.86 * g.focal), 1., if MONO { 2.3 } else { 1.7 }) }
/// How high the middle of the leaves stands, and how tall they are: far away in black and white the mound is a rounder one, with room for the dots.
pub fn mound(g: &Gfx, p: V3, ripe: bool) -> (f32, f32) { if MONO && ripe && (p - g.eye).dot(g.fw) > FAR { (0.42, 0.78) } else { (0.28, 0.62) } }
/// The leaves of a bush with berries on it, dark all year, so that berries and grass both stand out from them; bare ones look like any other.
pub fn leaf(ripe: bool, plain: V3) -> V3 { if !ripe { plain } else if MONO { rgb(0x040804) } else { rgb(0x2c5636) } }
