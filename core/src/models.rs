//! Primitive builders and the two animated characters: the Lumkin and the sky whale.
use crate::gfx::*;
use crate::math::*;
pub use crate::people::{keeper, person};
pub use crate::spirits::{mope, pal, whale};

/// Draws one thing. On the Playdate it is filmed and shown from the film, see `reel.rs`: `id` names it, a new `state` or `every` frames make a new film, `m` is where it stands.
#[inline(always)]
pub fn show(g: &mut Gfx, id: u32, state: u32, every: u32, m: &M, draw: &mut dyn FnMut(&mut Gfx)) {
    #[cfg(feature = "mono")] crate::reel::show(g, id, state, every, m, draw);
    #[cfg(not(feature = "mono"))] { let _ = (id, state, every, m); draw(g); }
}
/// The same for something that has a few numbered poses, `k` being the one it is in: each is filmed once and kept.
#[inline(always)]
pub fn pose(g: &mut Gfx, id: u32, state: u32, k: u32, m: &M, draw: &mut dyn FnMut(&mut Gfx)) {
    #[cfg(feature = "mono")] crate::reel::play(g, id, state, &crate::reel::Way { pose: k, ..crate::reel::STILL }, m, draw);
    #[cfg(not(feature = "mono"))] { let _ = (id, state, k, m); draw(g); }
}
/// Ellipsoid. `glow` mixes from lit (0) to fully self-lit (1).
pub fn ell(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, glow: f32) { ball(OPAQUE, g, m, r, c, seg, rings, glow, 0.0, 0) }
/// See-through ellipsoid.
pub fn glass(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize) { ball(HALF, g, m, r, c, seg, rings, 0.0, 0.0, 0) }
/// Furry ellipsoid with a soft rim of light.
pub fn fur(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, glow: f32) { ball(TEXTURED + crate::tex::FUR, g, m, r, c, seg, rings, glow, 0.0, 0) }
/// Leafy lump with an uneven outline.
pub fn foliage(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, seed: u32) { ball(TEXTURED + crate::tex::LEAF, g, m, r, c, seg, rings, 0.0, 0.2, seed) }
pub fn rough(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, bump: f32, seed: u32, _tex: u8) { ball(TEXTURED + crate::tex::STONE, g, m, r, c, seg, rings, 0.0, bump, seed) }
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
#[inline(never)]
fn ball(mode: u8, g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, glow: f32, bump: f32, seed: u32) {
    let big = r.x.max(r.y).max(r.z);
    if !g.sees(m.t, big * (1.0 + bump)) { return; }
    let z = (m.t - g.eye).dot(g.fw);
    let px = big * g.focal * recip(if z < 0.5 { 0.5 } else { z });
    if px < 0.6 { return; }
    let px = px * g.detail;
    if px < 3.2 {
        // Too small to show a shape: one lit speck, seen from the camera's side.
        let v = (g.eye - m.t).norm(); let n = (v + v3(0., 0.6, 0.)).norm(); let mean = (r.x + r.y + r.z) * (1.0 / 3.0);
        let s = g.shade(m.t, n, c); let s = if glow > 0.0 { s.lerp(g.fog(m.t, c), glow) } else { s };
        g.speck(m.t + v * mean, (px * mean * recip(big * g.detail)).max(0.71), s); return;
    }
    let (seg, rings) = if px < 7.0 { (seg.min(5), rings.min(3)) } else if px < 16.0 { (seg.min(6), rings.min(4)) } else if px < 26.0 { (seg.min(8), rings.min(5)) } else { (seg.min(12), rings.min(8)) };
    let (px3, py3, pz3) = (m.x * r.x, m.y * r.y, m.z * r.z);
    let (nx, ny, nz) = (m.x * recip(r.x), m.y * recip(r.y), m.z * recip(r.z));
    let leafy = mode == TEXTURED + crate::tex::LEAF; let hairy = mode == TEXTURED + crate::tex::FUR;
    // Texture repeats a whole number of times around, so it has no seam.
    let turn = if big > 0.55 { 2.0 } else { 1.0 } * 1024.0; let (us, vs) = (turn * recip(seg as f32), turn * 0.5 * recip(rings as f32));
    let vert = |g: &Gfx, x: f32, y: f32, z: f32, i: usize, j: usize| {
        let k = if bump > 0.0 { 1.0 + bump * (hash(seed * 131 + (i * 16 + j) as u32) - 0.4) } else { 1.0 };
        let p = m.t + (px3 * x + py3 * y + pz3 * z) * k;
        let n = (nx * x + ny * y + nz * z).norm();
        // Leaves lower down sit in the shade of those above.
        // The far side is never seen, so do not spend time lighting it. Its outermost points still blend into the outline.
        let v = g.eye - p; let q = n.dot(v);
        #[cfg(feature = "mono")] let v = if g.film && crate::reel::whole() { v * 1e3 } else { v };
        if glow == 0.0 && q < 0.0 && q * q > 0.22 * v.dot(v) { return g.project(p, c.mulv(g.env.sky_amb) * 0.6).uv((j as f32 * us) as i16, (i as f32 * vs) as i16); }
        let base = if leafy { c * (0.62 + 0.42 * (y * 0.5 + 0.5)) } else { c };
        let s = if hairy { g.shade_rim(p, n, base) } else { g.shade(p, n, base) };
        g.project(p, if glow > 0.0 { s.lerp(g.fog(p, c), glow) } else { s }).uv((j as f32 * us) as i16, (i as f32 * vs) as i16)
    };
    let (circ, arc) = (&CIRCLE[seg], &ARC[rings]);
    let top = vert(g, 0., 1., 0., 0, 0);
    let bot = vert(g, 0., -1., 0., rings, 0);
    let mut rows = [[top; 13]; 2]; let half = (us * 0.5) as i16;
    for i in 1..rings {
        let (y, q) = arc[i];
        let (a, b) = rows.split_at_mut(1); let (prev, row) = if i & 1 == 1 { (&b[0], &mut a[0]) } else { (&a[0], &mut b[0]) };
        for j in 0..seg { row[j] = vert(g, circ[j].0 * q, y, circ[j].1 * q, i, j); }
        row[seg] = row[0].uv(turn as i16, row[0].v);
        for j in 0..seg { if i == 1 { g.tri_mode(mode, &top.uv(row[j].u + half, top.v), &row[j], &row[j + 1], true); } else { g.tri_mode(mode, &prev[j], &row[j], &row[j + 1], true); g.tri_mode(mode, &prev[j], &row[j + 1], &prev[j + 1], true); } }
    }
    let prev = rows[(rings - 1 & 1) ^ 1];
    for j in 0..seg { g.tri_mode(mode, &prev[j], &bot.uv(prev[j].u + half, bot.v), &prev[j + 1], true); }
}
/// Flat-shaded tapered prism from y=0 (radius a) to y=h (radius b), with a top cap.
pub fn cone(g: &mut Gfx, m: &M, a: f32, b: f32, h: f32, seg: usize, c: V3, glow: f32) { solid(OPAQUE, g, m, a, b, h, seg, c, glow) }
/// Textured prism (stone, plaster or bark).
pub fn prism(g: &mut Gfx, m: &M, a: f32, b: f32, h: f32, seg: usize, c: V3, glow: f32, _tex: u8) { solid(TEXTURED + crate::tex::STONE, g, m, a, b, h, seg, c, glow) }
// Runs from flash: its 4 KB of fast memory are worth more to the stack.
#[inline(never)]
fn solid(mode: u8, g: &mut Gfx, m: &M, a: f32, b: f32, h: f32, seg: usize, c: V3, glow: f32) {
    let mid = m.pt(v3(0., h * 0.5, 0.));
    if !g.sees(mid, h * 0.5 + a.max(b)) { return; }
    let circ = &CIRCLE[seg];
    let (lo, hi) = (m.t, m.pt(v3(0., h, 0.)));
    let pt = |o: V3, r: f32, j: usize| o + m.x * (circ[j].0 * r) + m.z * (circ[j].1 * r);
    let lit = |g: &Gfx, p: V3, n: V3| { let s = g.shade(p, n, c); s.lerp(g.fog(p, c), glow) };
    let up = m.y.norm(); let cap = lit(g, hi, up); let centre = g.project(hi, cap);
    for j in 0..seg {
        let k = if j + 1 == seg { 0 } else { j + 1 };
        let n = (m.x * ((circ[j].0 + circ[k].0) * 0.5 * h) + m.z * ((circ[j].1 + circ[k].1) * 0.5 * h) + m.y * (a - b)).norm();
        let (p0, q0, p1, q1) = (pt(lo, a, j), pt(lo, a, k), pt(hi, b, j), pt(hi, b, k));
        // Faces turned away from the eye need no lighting at all.
        if !g.away(p0, n) {
            let (cl, ch) = (lit(g, p0, n), lit(g, p1, n));
            let (a0, b0, a1, b1) = (g.project(p0, cl), g.project(q0, cl), g.project(p1, ch), g.project(q1, ch));
            let (u0, u1) = ((j * 340) as i16, (j * 340 + 340) as i16); let v = (h * 300.0) as i16;
            let (a0, b0, a1, b1) = (a0.uv(u0, v), b0.uv(u1, v), a1.uv(u0, 0), b1.uv(u1, 0));
            g.tri_mode(mode, &a1, &a0, &b0, true); g.tri_mode(mode, &a1, &b0, &b1, true);
        }
        if b > 0.05 { let (u, w) = (g.project(p1, cap), g.project(q1, cap)); g.tri::<OPAQUE>(centre, u, w, true); }
    }
}
pub fn fan(g: &mut Gfx, c: V3, r: f32, n: usize, col: V3, rot: f32) {
    let up = v3(0., 1., 0.);
    let m = g.vert(c, up, col);
    for j in 0..n {
        let (a, b) = (rot + j as f32 * TAU / n as f32, rot + (j + 1) as f32 * TAU / n as f32);
        let (p, q) = (g.vert(c + v3(r * cos(a), 0., r * sin(a)), up, col), g.vert(c + v3(r * cos(b), 0., r * sin(b)), up, col));
        g.tri::<OPAQUE>(m, p, q, true);
    }
}
pub fn shadow(g: &mut Gfx, c: V3, r: f32, k: f32) {
    let mid = g.project(c, v3(130.0 * k, 0., 0.));
    for j in 0..10 {
        let (a, b) = (j as f32 * TAU / 10.0, (j + 1) as f32 * TAU / 10.0);
        let (p, q) = (g.project(c + v3(r * cos(a), 0., r * sin(a)), V3::default()), g.project(c + v3(r * cos(b), 0., r * sin(b)), V3::default()));
        g.tri::<DARK>(mid, p, q, true);
    }
}
pub const SCARF: [V3; 6] = [rgb(0xe8484f), rgb(0x35b8a6), rgb(0xffb62e), rgb(0x4f86f0), rgb(0xf472b6), rgb(0x7ccf4a)];
#[derive(Clone, Copy)]
pub struct Pose { pub stage: u8, pub walk: f32, pub speed: f32, pub flap: f32, pub squash: f32, pub blink: f32, pub sleep: f32, pub happy: f32, pub chew: f32, pub look: f32, pub night: f32, pub t: f32, pub wing: V3, pub crown: bool, pub scarf: u8, pub hat: u8, pub ride: f32, pub air: f32, pub swim: f32 }

/// How far below the surface the feet hang while swimming: the back stays just clear of the water.
pub fn swim_depth(stage: u8) -> f32 { stage_scale(stage) * 1.14 * (BUILD[(stage.max(1) as usize - 1).min(2)].high + 0.06) }
pub fn stage_scale(stage: u8) -> f32 { match stage { 0 | 1 => 0.62, 2 => 0.8, _ => 0.95 } }

/// One cross-section of a lofted shape: centre, half-width and half-height vectors, colour on the back and on the belly.
#[derive(Clone, Copy)]
pub struct Ring { pub c: V3, pub x: V3, pub y: V3, pub top: V3, pub low: V3 }
/// Smooth furry skin over the cross-sections listed in `at`, asked for in order. Corners are shared, and normals follow bends and tapers.
/// `ends`: 1 closes the first ring to a point, 2 the last; an open end must be hidden inside another part.
#[inline(never)]
pub fn loft(g: &mut Gfx, mode: u8, at: &[u8], seg: usize, ends: u8, ring: &mut dyn FnMut(usize) -> Ring) {
    let n = at.len();
    let circ = &CIRCLE[seg]; let us = (1024.0 * recip(seg as f32)) as i16;
    let mut rows = [[Sv::default(); 13]; 2]; let mut cur = ring(at[0] as usize); let mut prev = cur; let mut was_tip = false;
    for i in 0..n {
        let next = if i + 1 < n { ring(at[i + 1] as usize) } else { cur };
        let (dc, dx, dy) = (next.c - prev.c, next.x - prev.x, next.y - prev.y);
        let tip = i == 0 && ends & 1 > 0 || i + 1 == n && ends & 2 > 0; let v = at[i] as i16 * 200;
        let lit = |g: &Gfx, p: V3, nn: V3, base: V3| {
            // The far side is never seen, so it is placed but not lit; corners near the outline still are.
            let e = g.eye - p; let q = nn.dot(e);
            if q < 0.0 && q * q > 0.12 * nn.dot(nn) * e.dot(e) { return g.project(p, base.mulv(g.env.sky_amb) * 0.85); }
            g.project(p, g.shade_rim(p, nn.norm(), base))
        };
        let (a, b) = rows.split_at_mut(1); let (old, row) = if i & 1 == 1 { (&a[0], &mut b[0]) } else { (&b[0], &mut a[0]) };
        if tip { let s = lit(g, cur.c, if i == 0 { dc * -1.0 } else { dc }, cur.top.lerp(cur.low, 0.4)); for (j, r) in row[..=seg].iter_mut().enumerate() { *r = s.uv(j as i16 * us, v); } }
        else {
            for j in 0..seg {
                let (cs, sn) = circ[j];
                let along = dc + dx * sn + dy * cs; let round = cur.x * cs - cur.y * sn;
                // Countershading: the coat reaches well down the flanks, then turns pale underneath.
                row[j] = lit(g, cur.c + cur.x * sn + cur.y * cs, along.cross(round), cur.low.lerp(cur.top, clamp(cs * 0.75 + 0.72, 0., 1.))).uv(j as i16 * us, v);
            }
            row[seg] = row[0].uv(seg as i16 * us, v);
        }
        if i > 0 { for j in 0..seg {
            if !was_tip { g.tri_mode(mode, &old[j], &old[j + 1], &row[j + 1], true); }
            if !tip { g.tri_mode(mode, &old[j], &row[j + 1], &row[j], true); }
        } }
        was_tip = tip; prev = cur; cur = next;
    }
}
const COAT: V3 = rgb(0x8f869f); const DUSK: V3 = rgb(0x5d556d); const PALE: V3 = rgb(0xeadfcc); const INK: V3 = rgb(0x2a2028);
const HAIR: u8 = TEXTURED + crate::tex::FUR; pub const FURRY: u8 = HAIR;
/// How the build changes with age: body height, length and girth, head, neck, ear and tail size, thickness of the legs, and how big the eyes are for the head.
struct Build { high: f32, long: f32, girth: f32, head: f32, neck: f32, ear: f32, tail: f32, leg: f32, eye: f32 }
static BUILD: [Build; 3] = [
    Build { high: 0.40, long: 0.72, girth: 1.06, head: 1.58, neck: 0.72, ear: 0.70, tail: 0.74, leg: 1.12, eye: 1.16 },
    Build { high: 0.50, long: 0.88, girth: 0.98, head: 1.36, neck: 1.0, ear: 0.95, tail: 0.95, leg: 0.98, eye: 1.06 },
    Build { high: 0.53, long: 1.0, girth: 1.12, head: 1.28, neck: 1.12, ear: 1.05, tail: 1.1, leg: 1.04, eye: 1.0 },
];
/// Trunk from rump to nape: place along the back, rise, half-width, half-height, coat on top, paleness below.
static TRUNK: [[f32; 6]; 7] = [[-0.47, 0.04, 0.03, 0.03, 0.6, 0.0], [-0.43, 0.025, 0.12, 0.12, 0.6, 0.0], [-0.33, 0.005, 0.18, 0.185, 0.55, 0.1], [-0.18, 0.005, 0.195, 0.2, 0.55, 0.45], [-0.01, 0.02, 0.176, 0.18, 0.6, 0.75], [0.15, 0.005, 0.192, 0.215, 0.7, 0.95], [0.29, 0.02, 0.185, 0.225, 0.75, 1.0]];
/// Which cross-sections to draw close by, at play distance and far away.
static TRUNK_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[0, 2, 3, 4, 6, 8, 10], &[0, 3, 6, 9]];
/// Skull from nape to nose: place, rise, half-width, half-height, paleness on top. The brow drops steeply to a short, soft muzzle.
static SKULL: [[f32; 5]; 9] = [[-0.165, 0.02, 0.02, 0.02, 0.], [-0.135, 0.025, 0.115, 0.11, 0.], [-0.055, 0.035, 0.172, 0.162, 0.], [0.03, 0.025, 0.182, 0.16, 0.], [0.1, 0.0, 0.146, 0.126, 0.08], [0.16, -0.042, 0.084, 0.072, 0.5], [0.215, -0.056, 0.062, 0.05, 0.8], [0.247, -0.056, 0.038, 0.032, 0.85], [0.256, -0.056, 0.01, 0.01, 0.85]];
static SKULL_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5, 6, 7, 8], &[0, 2, 3, 4, 5, 6, 8], &[0, 3, 5, 8]];
static LIMB_AT: [&[u8]; 6] = [&[0, 1, 2, 3, 4, 5, 6], &[0, 1, 2, 3, 5, 6], &[0, 3, 6], &[0, 1, 2, 3, 4, 5, 6], &[0, 1, 2, 3, 5, 6], &[0, 1, 3, 6]];
static TAIL_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5, 6], &[0, 2, 3, 4, 5, 6], &[0, 3, 5, 6]];
/// Where a knee or elbow sits between two points in the side plane (up, forward). `way` picks the side it bends to.
fn knee(a: V3, b: V3, l: f32, way: f32) -> V3 {
    let d = b - a; let q = d.dot(d); let h = sqrt((l * l - q * 0.25).max(0.0)) * way; let k = h * inv_sqrt(q + 1e-6);
    (a + b) * 0.5 + v3(0., -d.z * k, d.y * k)
}
/// One jointed leg from hip or shoulder to toe. `lift` is 1 at the top of a step, `fold` tucks it under for sleep.
#[inline(never)]
fn limb(g: &mut Gfx, m: &M, hip: V3, foot: V3, lift: f32, fold: f32, hind: bool, reach: f32, thick: f32, near: usize) {
    // Paws hang and trail while they swing forward.
    let toe = v3(0., -0.75 * lift, 1.0 - 0.3 * lift); let heel = foot + v3(0., 0.035, -0.015) - toe * 0.03;
    let low = reach * 5.9;  // Short legs have a low hock.
    let ank = if hind { heel + v3(0., (0.15 - 0.05 * lift - 0.1 * fold) * low, (-0.075 - 0.06 * lift + 0.01 * fold) * low) } else { heel + v3(0., 0.08, 0.015 * lift) };
    let mid = knee(hip, ank, reach, if hind { -1.0 } else { 1.0 }); let side = if hip.x < 0. { -1.0 } else { 1.0 };
    // The haunch and the shoulder grow out of the flank: a skin closed at the top, deep inside the body, and widest where the muscle is.
    let top = hip + if hind { v3(0., 0.125, 0.01) } else { v3(-0.03 * side, 0.12, -0.01) };
    let ham = if hind { hip.lerp(mid, 0.14) + v3(0.032 * side, 0.03, 0.) } else { hip.lerp(mid, 0.2) + v3(0., 0.01, 0.) };
    let len = 0.045; let p = [top, ham, mid, ank, heel, foot + toe * len, foot + toe * (len + 0.04) - v3(0., 0.008, 0.)];
    let r: &[(f32, f32); 7] = if hind { &HOCK } else { &ELBOW };
    loft(g, if near == 0 { HAIR } else { OPAQUE }, LIMB_AT[near + if hind { 3 } else { 0 }], [7, 4, 3][near], 3, &mut |i| {
        let d = (p[(i + 1).min(6)] - p[i.max(1) - 1]).norm();
        let c = COAT.lerp(DUSK, [0.3, 0.22, 0.2, 0.55, 0.85, 1.0, 1.0][i]); let deep = if hind && i < 3 { thick * (0.2 + 4.7 * reach) } else { thick };
        Ring { c: m.pt(p[i]), x: m.x * (r[i].0 * thick), y: m.dir(v3(0., d.z, -d.y)) * (r[i].1 * deep), top: c, low: c }
    });
}
/// Half-width and half-depth of a leg from hip to toe.
static HOCK: [(f32, f32); 7] = [(0.02, 0.02), (0.1, 0.13), (0.07, 0.078), (0.038, 0.044), (0.044, 0.042), (0.055, 0.042), (0.03, 0.02)];
static ELBOW: [(f32, f32); 7] = [(0.02, 0.02), (0.082, 0.1), (0.06, 0.068), (0.042, 0.046), (0.046, 0.042), (0.055, 0.042), (0.03, 0.02)];
/// A strip of fluff along the skin with a ragged hem. `at` gives for each place its root on the skin, its hem, which way the skin faces there and its colour;
/// every other hem point should reach further. Lit like the skin where it faces you, a little brighter at the outline, so it seems to grow from it.
#[inline(never)]
fn fringe(g: &mut Gfx, n: usize, at: &dyn Fn(usize) -> (V3, V3, V3, V3)) {
    let mut old = [Sv::default(); 2];
    for i in 0..=n {
        let (root, hem, up, c) = at(i); let v = (g.eye - root).norm(); let up = up.norm(); let q = up.dot(v); let up = if q < 0. { (up - v * (1.8 * q)).norm() } else { up }; let u = i as i16 * 90;
        let new = [g.project(root, g.shade_rim(root, up, c)).uv(u, 0), g.project(hem, g.shade_rim(hem, up, c.lerp(PALE, 0.15))).uv(u, 90)]; if i > 0 { g.tri_mode(HAIR, &old[0], &old[1], &new[1], false); g.tri_mode(HAIR, &old[0], &new[1], &new[0], false); } old = new;
    }
}
/// Fore or hind wing of a moth: a dusty root, a soft field, a pale band and a dark scalloped border, with an eyespot on the fore wing.
/// `out` runs from root to tip, `lead` towards the leading edge; `tuck` narrows the trailing half when folded.
/// It arches away from `up`, so it never thins to a line when seen edge-on.
#[inline(never)]
fn moth(g: &mut Gfx, at: V3, out: V3, lead: V3, up: V3, shape: &[(f32, f32); 7], tuck: f32, c: V3, glow: f32, fine: bool, spot: u8) {
    let n = if up.dot(g.eye - at) < 0.0 { up * -1.0 } else { up };
    // Flat and thin: one light for the whole wing, some of it shining through from behind.
    let p = at + out * 0.5; let fog = g.shade(p, n, V3::default());
    let l = (g.shade(p, n, v3(1., 1., 1.)) - fog) * 0.75 + (g.shade(p, n * -1.0, v3(1., 1., 1.)) - fog) * 0.4;
    let (bow, roll) = (0.175 * out.len(), 0.67 * lead.len());
    let spread = |s: f32, w: f32, base: V3, g: &Gfx| { let w = if w < 0. { w * tuck } else { w }; g.project(at + out * s + lead * w - up * (bow * s * s + roll * w * w), base.mulv(l * (1.0 - 0.5 * w)).lerp(base, glow) + fog) };
    let put = |g: &Gfx, k: usize, r: f32, base: V3| { let (s, w) = shape[k]; spread(s * r, w * r, base, g) };
    let dust = COAT.lerp(PALE, 0.35); let rim = if spot > 1 { c.lerp(DUSK, 0.8) * 0.8 } else { c.lerp(DUSK, if fine { 0.5 } else { 0.3 }) };
    // From the edge a spot would only be a smudge.
    let spot = if abs(up.dot((g.eye - p).norm())) < if spot > 1 { 0.15 } else { 0.4 } { 0 } else { spot };
    let root = put(g, 0, 0., dust); let mut a = root; let mut b = root; let mut deep = root;
    for k in 0..7 {
        // Up close the veins between the scallops show.
        let vein = if spot > 1 && k & 1 == 0 { 0.88 } else { 1.0 };
        let (e, f) = (put(g, k, 1.0, rim), if fine { put(g, k, 0.76, c.lerp(PALE, 0.45) * vein) } else { root });
        let d = if spot > 1 { put(g, k, 0.4, c.lerp(DUSK, 0.25) * vein) } else { root };
        if k > 0 { if fine { if spot > 1 { g.tri::<OPAQUE>(root, deep, d, false); g.tri::<OPAQUE>(deep, a, f, false); g.tri::<OPAQUE>(deep, f, d, false); } else { g.tri::<OPAQUE>(root, a, f, false); } g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(a, e, f, false); } else { g.tri::<OPAQUE>(root, b, e, false); } }
        a = f; b = e; deep = d;
    }
    // The eyespot: a dark spot, up close with a pale ring and a heart, painted on the wing.
    let sides = if spot > 1 { 8 } else { 5 }; if spot > 0 { let mut toward = V3::default(); let lift = (g.eye - p).norm() * 0.014; for (r, c) in [(if spot > 1 { 0.12f32 } else { 0.1 }, c.lerp(DUSK, 0.75) * 0.8), (0.085, c.lerp(PALE, 0.7)), (0.055, INK.lerp(DUSK, 0.4))][..spot as usize * 2 - 1].iter().copied() {
        toward = toward + lift;
        let v = |g: &Gfx, j: usize| { let (x, y) = CIRCLE[sides][j]; let (s, w) = (0.60 + r * x, -0.13 + r * y); let w = if w < 0. { w * tuck } else { w }; let q = at + toward + out * s + lead * w - up * (bow * s * s + roll * w * w); g.project(q, c.mulv(l).lerp(c, glow) + fog) };
        let o = v(g, 0); let mut a = v(g, 1); for j in 2..sides { let b = v(g, j); g.tri::<OPAQUE>(o, a, b, false); a = b; }
    } }
}
static FORE: [(f32, f32); 7] = [(0.42, 0.17), (0.78, 0.19), (1.0, 0.08), (1.0, -0.12), (0.88, -0.32), (0.6, -0.42), (0.2, -0.3)];
static HIND: [(f32, f32); 7] = [(0.4, 0.2), (0.78, 0.2), (0.96, -0.02), (0.9, -0.28), (0.66, -0.46), (0.36, -0.46), (0.1, -0.24)];

/// The Lumkin: a slim, soft-furred woodland animal with long ears, feathered feelers and, when it is older, the wings of a moth. Faces +z in its own space.
pub fn lumkin(g: &mut Gfx, base: M, p: &Pose) {
    let k = stage_scale(p.stage) * 1.14; let b = &BUILD[(p.stage.max(1) as usize - 1).min(2)];
    if !g.sees(base.t + v3(0., 0.7 * k, 0.), 1.3 * k) { return; }
    // Its own light is soft: the lamp hangs right beside its head and would wash the coat out.
    let lamp = g.env.lamp; let grey = (lamp.x + lamp.y + lamp.z) * 0.33; g.env.lamp = lamp.lerp(v3(grey, grey, grey), 0.55) * 0.5;
    let px = g.focal * g.detail * recip((base.t - g.eye).dot(g.fw).max(0.5));
    let near = if px > 46.0 { 0 } else if px > 20.5 { 1 } else { 2 }; let seg = [12, if px > 34.0 { 10 } else if px > 24.0 { 8 } else { 6 }, if px > 11.0 { 5 } else { 4 }][near];
    let sw = p.swim; let breath = sin(p.t * 2.4); let w = p.walk + sw * p.t * 5.0; let v = lerp(p.speed, 0.22 + 0.2 * p.speed, sw); let nap = p.sleep; let sq = p.squash;
    let m = base.scale(v3(k * (1. + sq * 0.2), k * (1. - sq * 0.3), k * (1. + sq * 0.2)));
    // Faster steps turn from a walk into a bounding run, which rocks the body.
    let pitch = 0.08 * (1. - nap) + 0.1 * sw + 0.14 * v * v * sin(w + 0.4);
    let y = b.high + v * (0.022 * sin(2.0 * w) + 0.035 * v * sin(w - 0.9)) + 0.006 * breath - 0.3 * sq.max(-0.25) * b.high;
    let y = lerp(lerp(y, 0.215 * b.girth, nap), 0.2 * b.girth, p.ride); let fat = b.girth * (1. + 0.02 * breath + 0.08 * nap);
    let back = |z: f32| y + z * pitch;
    // Legs first: hind left and right, then front.
    for i in 0..4 {
        let s = if i & 1 == 0 { -1.0f32 } else { 1.0 }; let hind = i < 2;
        let a = w + [lerp(0., 0.3, v), lerp(PI, -0.4, v), lerp(PI, PI + 0.5, v), lerp(0., PI - 0.3, v)][i];
        let (st, up) = (0.25 * v * cos(a), (-sin(a)).max(0.) * v);
        let z = if hind { -0.29 } else { 0.27 } * b.long; let bend = nap * (0.08 - 1.2 * z * z); let hip = v3(0.108 * s * b.girth * (1. - 0.25 * nap) + bend, back(z) - if hind { 0.02 } else { 0.05 }, z);
        let foot = v3(0.115 * s * b.girth + bend, 0.036 + 0.15 * up, z + st + if hind { 0.03 + 0.2 * nap } else { 0.03 + 0.16 * nap });
        // On Gale's back it lies on its belly, hind legs folded under and front paws reaching along her crest. In the air they tuck and trail.
        let seat = if hind { v3(0.15 * s, back(z) - 0.1, z + 0.2) } else { v3(0.11 * s, back(z) - 0.03 + 0.05 * p.speed, z + 0.27) };
        let leap = if hind { v3(0.11 * s, back(z) - 0.27, z - 0.24) } else { v3(0.1 * s, back(z) - 0.2, z + 0.24) };
        // Afloat, the front paws paddle in circles and the hind legs kick out behind.
        let dip = if hind { v3(0.13 * s, back(z) - 0.2 + 0.09 * sin(a), z - 0.22 + 0.1 * cos(a)) } else { v3(0.14 * s, back(z) - 0.24 + 0.1 * sin(a), z + 0.14 + 0.15 * cos(a)) };
        let foot = foot.lerp(leap, p.air).lerp(dip, sw * (1. - p.air)).lerp(seat, p.ride);
        limb(g, &m, hip, foot, up, nap, hind, b.high * if hind { 0.32 } else { 0.33 }, (0.5 + 0.5 * b.girth) * b.leg, near);
    }
    // Trunk and neck are one skin. The neck leads to the head; asleep, the chin sinks to the paws.
    let chest = v3(0., back(0.29) + 0.05, 0.3 * b.long);
    let nod = p.chew * (0.16 + 0.07 * sin(p.t * 16.0));
    let top = chest + v3(0., 0.2 * b.neck + 0.02 * v * sin(w - 1.6), 0.12 + 0.05 * v).lerp(v3(-0.1, -0.02, 0.2), nap).lerp(v3(0., 0.17 - 0.1 * p.speed, 0.17 + 0.05 * p.speed), p.ride) + v3(0., -0.4, 0.25) * nod;
    let dir = (top - chest).norm(); let scarf = p.scarf > 0;
    loft(g, HAIR, TRUNK_AT[near], seg, if near < 2 { 3 } else { 1 }, &mut |i| {
        if i < 7 {
            let [z, rise, rx, ry, coat, pale] = TRUNK[i]; let up = if i == 6 { (v3(0., 1., 0.) + v3(0., dir.z, -dir.y) * 0.9).norm() } else { v3(0., 1., 0.) };
            let bend = nap * (0.08 - 1.2 * z * z);
            Ring { c: m.pt(v3(bend, back(z) + rise, z * b.long)), x: m.x * (rx * fat), y: m.dir(up) * (ry * fat), top: DUSK.lerp(COAT, coat), low: COAT.lerp(PALE, pale) }
        } else {
            let t = (i - 6) as f32 * (1.0 / 3.0); let r = [0.185, 0.162, 0.145, 0.0][i - 7] * lerp(fat, 1.0, 0.3);
            let c = chest.lerp(top, t) + v3(0., -0.02, 0.05) * (t * (1. - t) * 4.0);
            Ring { c: m.pt(c), x: m.x * r, y: m.dir(v3(0., dir.z, -dir.y)) * (r * 1.12), top: DUSK.lerp(COAT, 0.75), low: PALE }
        }
    });
    if near < 2 { ruff(g, &m, chest, dir, fat, near); }
    if scarf { neckcloth(g, &m, chest.lerp(top, 0.55) + v3(0., -0.02, 0.045), dir, SCARF[(p.scarf as usize - 1) % 6], near, 0.3 * v + 0.08 * sin(p.t * 3.0)); }
    // Tail: a fox's brush with a pale tip. Each joint repeats the one before it a little later.
    let wag = 0.3 * p.happy * sin(p.t * 11.0); let mut c = v3(-0.16 * nap, back(-0.42) + 0.06, -0.4 * b.long); let mut yaw = 0.0; let mut done = 0;
    loft(g, HAIR, TAIL_AT[near], [9, 6, 4][near], 2, &mut |i| {
        let mut d = v3(0., -0.5, -1.0);
        while done <= i {
            let f = done as f32 * 0.85; let lag = v * 0.3 * sin(w - 0.6 - f * 0.7) + 0.05 * sin(p.t * 1.3 - f * 0.6);
            let a = [-0.1, -0.6, -0.8, -0.5, 0.0, 0.35, 0.4][done] * (1. - 0.7 * v) * (1. - nap) * (1. - 0.8 * sw) + lag; yaw += wag * 0.45 + 0.05 * sin(p.t * 1.1 - f * 0.7) + nap * [1.0, 0.45, 0.4, 0.45, 0.4, 0.3, 0.3][done];
            d = v3(-sin(yaw), a, -cos(yaw)).norm(); if done > 0 { c = c + d * ([0., 0.1, 0.1, 0.1, 0.11, 0.12, 0.17][done] * b.tail); } done += 1;
        }
        let r = [0.05, 0.064, 0.096, 0.13, 0.134, 0.09, 0.006][i] * (0.35 + 0.65 * b.tail); let q = v3(c.x, c.y.max(r + 0.01), c.z); let x = v3(d.z, 0., -d.x).norm(); let tip = [0., 0., 0., 0., 0.12, 0.95, 1.0][i];
        Ring { c: m.pt(q), x: m.dir(x) * r, y: m.dir(d.cross(x)) * r, top: DUSK.lerp(COAT, [0.6, 0.7, 0.8, 0.6, 0.35, 0.8, 1.0][i]).lerp(PALE, tip), low: COAT.lerp(PALE, [0.0, 0.1, 0.25, 0.3, 0.4, 0.95, 1.0][i]) }
    });
    let h = m.at(top + dir * 0.085).ry(p.look - 0.6 * nap).rx(0.12 + pitch * -0.5 + nod * 2.2 + 0.2 * nap - 0.1 * p.ride).scale(v3(b.head, b.head, b.head));
    skull(g, &h, near, seg, b.eye); face(g, &h, p, near, b.eye);
    for s in [-1.0f32, 1.0] { ear(g, &h, s, p, near, b.ear); if near < 2 && seg > 6 && !matches!(p.hat, 1 | 3) { plume(g, &h, s, p, near == 0); } }
    if p.stage >= 2 {
        let sz = if p.stage == 2 { 0.66 } else { 1.0 }; let tint = p.wing * 0.92; let gl = 0.05 + 0.35 * p.night;
        // Folded like a resting moth's, a low roof over the back; they swing out to beat.
        let o = clamp(p.flap * 2.2, 0., 1.); let o = o * o * (3. - 2. * o); let idle = 0.02 + 0.03 * sin(p.t * 1.6) + 0.12 * v + 0.05 * v * sin(w * 2.0);
        let beat = 0.25 + 0.85 * sin(p.t * 26.0);
        for s in [-1.0f32, 1.0] {
            let root = m.pt(v3(0.05 * s, back(0.2) + 0.225 * fat + 0.05 * nap, 0.17 * b.long));
            let (co, si) = (cos(beat * o), sin(beat * o));
            for (i, (len, wid)) in [(0.7, 0.8), (0.92, 1.05)].iter().enumerate() {
                if i == 0 && (px < 11.0 || o < 0.02) { continue; }
                let f = i as f32; let open = (v3(s * co, si, -0.55 + 0.6 * f), v3(0.2 * s, 0., 1.0));
                let shut = (v3(s * (0.24 + idle + 0.08 * f + 0.1 * nap), -0.24 + idle + 0.12 * nap, -0.9), v3(s * 0.76, -0.52, 0.25));
                let (out, lead) = (shut.0.lerp(open.0, o).norm() * (len * sz), shut.1.lerp(open.1, o).norm() * (wid * sz * (0.85 + 0.15 * o)));
                moth(g, root + m.dir(v3(0., -0.035 * (1. - f), -0.06 * (1. - f))), m.dir(out), m.dir(lead), m.dir(out.cross(lead)).norm() * -s, if i == 0 { &HIND } else { &FORE }, 0.64 + 0.36 * o, if i == 0 { tint * 0.85 } else { tint }, gl, near == 0 || near == 1 && i == 1 && seg > 6, if i == 1 { [2, 1, 0][near] } else { 0 });
            }
        }
    }
    if p.hat > 0 { hat(g, &h, p, near); }
    g.env.lamp = lamp;
    if p.crown && p.hat < 4 { for i in 0..5 { let a = i as f32 * 1.2566 + p.t; let q = h.pt(v3(0.3 * cos(a), 0.36, 0.3 * sin(a) - 0.05)); g.glow(q, 0.12, rgb(0xffd860) * 0.7); g.dot(q, 2, rgb(0xfff3b0)); } }
}
/// The ruff: pale locks hanging from the front of the neck over the chest.
#[inline(never)]
fn ruff(g: &mut Gfx, m: &M, chest: V3, dir: V3, fat: f32, near: usize) {
    let fwd = v3(0., -dir.z, dir.y); let n = if near == 0 { 8 } else { 4 }; let r = 0.19 * fat; let at = |a: f32, r: f32, up: f32| chest + v3(sin(a) * r, 0., 0.) + fwd * (cos(a) * r * 1.12) + dir * up;
    fringe(g, n, &|i| {
        // Longest in front, running out to nothing at the sides, in the colour of the skin beneath.
        let f = i as f32 * recip(n as f32); let a = (f - 0.5) * 2.9; let long = if i & 1 == 1 { 0.17 } else { 0.1 } * sin(PI * (0.08 + 0.84 * f));
        (m.pt(at(a, r * 0.97, 0.06)), m.pt(at(a, r * (1.03 + 0.5 * long), 0.03 - long)), m.dir(at(a, 1.0, 0.1) - chest), PALE.lerp(DUSK.lerp(COAT, 0.75), clamp(0.72 - 0.75 * cos(a), 0., 1.)))
    });
}
/// Pip's hats, worn between the ears: an acorn cap, petal spectacles, a sleepy snail, a little rain cloud, and twigs with fireflies.
#[inline(never)]
fn hat(g: &mut Gfx, h: &M, p: &Pose, near: usize) {
    let t = p.t; let (hi, mid) = ([9, 7, 5][near.min(2)], [5, 4, 3][near.min(2)]); let fine = near < 2;
    match p.hat {
        1 => {
            // A knobbly cap with a rolled rim, a crooked stalk and one leaf; the plumes are tucked in under it.
            let m = h.at(v3(0., 0.155, 0.0)).rx(-0.12); rough(g, &m.at(v3(0., 0.05, 0.)), v3(0.17, 0.165, 0.17), rgb(0xb87434), hi + 1, mid, 0.13, 7, 0); ell(g, &m.at(v3(0., 0.02, 0.)), v3(0.2, 0.05, 0.2), rgb(0xe8b468), hi + 1, mid.min(4), 0.08);
            let s = m.at(v3(0., 0.2, 0.)).rz(0.2); cone(g, &s, 0.032, 0.022, 0.11, mid, rgb(0x6e4422), 0.0); if fine { ell(g, &s.at(v3(0.1, 0.07, 0.)).rz(0.3), v3(0.11, 0.022, 0.06), rgb(0x86c850), 6, 3, 0.15); }
        }
        2 => petals(g, h, p.stage, near),
        3 => {
            // It holds on tight, and peeps out only when nobody is running.
            let m = h.at(v3(0., 0.2, 0.01)).scale(v3(1.25, 1.25, 1.25)); let peep = 1. - 0.55 * p.speed; ell(g, &m, v3(0.075, 0.04, 0.16), rgb(0xe8d0a0), hi - 1, 3, 0.05); let s = m.at(v3(0., 0.12, -0.05)); ell(g, &s, v3(0.085, 0.13, 0.13), rgb(0xc07848), hi, mid, 0.05);
            // The coil on its shell, on the side one sees: a pale round, a brown one in it, and a pale heart.
            let x = if h.x.dot(g.eye - h.t) > 0. { 1f32 } else { -1. }; for (o, r, c) in [(0.05f32, 0.095f32, rgb(0xf4d498)), (0.066, 0.064, rgb(0x9a5830)), (0.08, 0.034, rgb(0xf4d498))].iter().take([3, 2, 1][near.min(2)]) { ell(g, &s.at(v3(o * x, 0.1 * (0.095 - r), 0.2 * (0.095 - r))), v3(0.034, *r, *r), *c, hi - 1, 3, 0.1); }
            let n = m.at(v3(0., 0.04, 0.15)); ell(g, &n, v3(0.05, 0.06, 0.05), rgb(0xe8d0a0), hi - 2, 3, 0.05); for x in [-1.0f32, 1.0] { let e = n.at(v3(0.025 * x, 0.04, 0.02)).rz(-0.3 * x + 0.08 * sin(t * 1.9 + x)); cone(g, &e, 0.012, 0.009, 0.08 * peep, 3, rgb(0xe8d0a0), 0.1); ell(g, &e.at(v3(0., 0.09 * peep, 0.)), v3(0.02, 0.02, 0.02), INK, 4, 3, 0.0); }
        }
        4 => {
            // Always straight above, however the head is held, so that it still rains downwards on someone asleep.
            let k = h.y.len(); let m = M::trans(h.t + v3(0., (0.6 + 0.02 * sin(t * 1.8)) * k, 0.)).ry(atan2(h.z.x, h.z.z)).scale(v3(k, k, k)); let c = rgb(0xdce6f8);
            for (x, y, r) in [(-0.17f32, 0.0f32, 0.11f32), (0., 0.05, 0.155), (0.17, 0.005, 0.12), (0.07, -0.03, 0.11), (-0.08, -0.03, 0.105)].iter().take([5, 4, 3][near.min(2)]) { ell(g, &m.at(v3(*x, *y, 0.)), v3(*r, *r * 0.8, *r), c, hi - 1, mid, 0.5); }
            for k in 0..5 { let f = (t * 1.1 + k as f32 * 0.37) % 1.; g.dot(m.pt(v3(-0.16 + 0.08 * k as f32, -0.1 - 0.3 * f, 0.05 * sin(k as f32 * 2.))), if k & 1 == 0 { 2 } else { 1 }, rgb(0x78c8ff)); }
        }
        _ => {
            let w = rgb(0x7a5634); for s in [-1.0f32, 1.0] { let b = h.at(v3(0.04 * s, 0.16, 0.0)).rz(-0.2 * s).rx(0.05); cone(g, &b, 0.022, 0.014, 0.32, 4, w, 0.0); if fine { cone(g, &b.at(v3(0., 0.12, 0.)).rz(-0.9 * s), 0.015, 0.009, 0.17, 3, w, 0.0); cone(g, &b.at(v3(0., 0.2, 0.)).rz(0.8 * s), 0.013, 0.009, 0.12, 3, w, 0.0); }
                for (k, q) in [v3(0., 0.35, 0.), v3(0.15 * s, 0.23, 0.), v3(-0.1 * s, 0.31, 0.02)].iter().enumerate() { let a = t * 1.3 + k as f32 * 2.1 + s; let q = b.pt(*q + v3(0.02 * sin(a), 0.02 * cos(a * 1.3), 0.)); let on = 0.65 + 0.35 * sin(a * 1.7); g.glow(q, 0.13, rgb(0xd8ff60) * (0.38 * on)); g.dot(q, 2, rgb(0xf4ffb0)); } }
        }
    }
}
/// Two flowers with a window each to look through: the petals stand around the eye and never on it.
#[inline(never)]
fn petals(g: &mut Gfx, h: &M, stage: u8, near: usize) {
    let e = BUILD[(stage.max(1) as usize - 1).min(2)].eye; let gold = rgb(0xf0c048);
    for s in [-1.0f32, 1.0] {
        let m = h.at(v3(0.104 * s, 0.036, 0.15)).ry(0.72 * s); let n = 6;
        let ring = |g: &Gfx, a: f32, r: f32, z: f32, c: V3| { let p = m.pt(v3(r * e * cos(a), r * e * sin(a), z)); g.project(p, g.shade(p, m.z, c).lerp(c, 0.45)) };
        for k in 0..n {
            let a = k as f32 * TAU / n as f32 + 0.52; let w = TAU / n as f32 * 0.5; let c = if k & 1 == 0 { rgb(0xff6fa4) } else { rgb(0xffb8d4) };
            // A rounded petal out of three triangles around the window, and a thin golden rim inside it.
            let (i, j) = (ring(g, a - w, 0.068, 0., c * 0.8), ring(g, a + w, 0.068, 0., c * 0.8)); let (x, y) = (ring(g, a - w * 0.8, 0.118, 0.012, c), ring(g, a + w * 0.8, 0.118, 0.012, c)); let top = ring(g, a, 0.136, 0.012, c);
            g.tri::<OPAQUE>(i, j, y, false); g.tri::<OPAQUE>(i, y, x, false); g.tri::<OPAQUE>(x, y, top, false);
            if near == 0 { let (o, q) = (ring(g, a - w, 0.056, 0.006, gold), ring(g, a + w, 0.056, 0.006, gold)); let (i, j) = (ring(g, a - w, 0.07, 0.006, gold), ring(g, a + w, 0.07, 0.006, gold)); g.tri::<OPAQUE>(o, q, j, false); g.tri::<OPAQUE>(o, j, i, false); }
        }
        if near < 2 { cone(g, &h.at(v3(0.185 * s, 0.05, 0.1)).rx(-PI * 0.5), 0.012, 0.012, 0.14, 3, gold, 0.1); }
    }
    ell(g, &h.at(v3(0., 0.05, 0.186)), v3(0.045, 0.013, 0.013), gold, 5, 3, 0.2);
    // One more flower ties them at the back of the head, for whoever walks behind: that is how the pet is mostly seen.
    let m = h.at(v3(0., 0.085, -0.175)).rx(0.3); if m.z.dot(g.eye - m.t) > 0. { return; }
    let put = |g: &Gfx, a: f32, r: f32, z: f32, c: V3| { let p = m.pt(v3(r * cos(a), r * sin(a), z)); g.project(p, g.shade(p, m.z * -1., c).lerp(c, 0.5)) };
    for k in 0..5 { let a = k as f32 * (TAU / 5.) + PI * 0.5; let c = if k & 1 == 0 { rgb(0xff6fa4) } else { rgb(0xffa0c4) }; let (o, l, t, r) = (put(g, a, 0., -0.02, c * 0.8), put(g, a - 0.5, 0.085, 0., c), put(g, a, 0.125, 0.01, c), put(g, a + 0.5, 0.085, 0., c)); g.tri::<OPAQUE>(o, l, t, false); g.tri::<OPAQUE>(o, t, r, false); }
    ell(g, &m.at(v3(0., 0., -0.02)), v3(0.034, 0.034, 0.02), gold, 5, 3, 0.4);
}
/// Scarf: a soft roll around the neck with one end blowing back.
#[inline(never)]
fn neckcloth(g: &mut Gfx, m: &M, at: V3, dir: V3, c: V3, near: usize, blow: f32) {
    let up = v3(0., dir.z, -dir.y); let c = c.lerp(COAT, 0.2) * 0.85;
    loft(g, OPAQUE, if near < 2 { &[0, 1, 2] } else { &[1, 2] }, [10, 8, 5][near], 0, &mut |i| { let r = [0.16, 0.225, 0.155][i]; Ring { c: m.pt(at + dir * (0.075 * i as f32 - 0.075)), x: m.x * r, y: m.dir(up) * (r * 1.1), top: c, low: c * 0.85 } });
    if near < 2 { loft(g, OPAQUE, &[0, 1, 2], 4, 2, &mut |i| { let f = i as f32; Ring { c: m.pt(at + v3(0.1 + 0.03 * f, 0.02 - 0.13 * f + 0.1 * blow * f * f, 0.15 + 0.03 * f - 0.12 * blow * f)), x: m.x * (0.045 + 0.02 * f), y: m.z * 0.02, top: c, low: c } }); }
}
/// The young have a shorter muzzle: `z` along the head, moved back in front of the cheeks.
fn snout(z: f32, big: f32) -> f32 { if z > 0.1 { 0.1 + (z - 0.1) * (2.4 - 1.4 * big) } else { z } }
/// Skull and muzzle in one skin. Faces +z.
#[inline(never)]
fn skull(g: &mut Gfx, h: &M, near: usize, seg: usize, big: f32) {
    loft(g, HAIR, SKULL_AT[near], seg, 3, &mut |i| { let [z, y, rx, ry, pale] = SKULL[i]; Ring { c: h.pt(v3(0., y, snout(z, big))), x: h.x * rx, y: h.y * ry, top: DUSK.lerp(COAT, [0.8, 0.8, 0.75, 0.7, 0.7, 0.8, 0.9, 0.9, 0.9][i]).lerp(PALE, pale), low: PALE.lerp(COAT, [0.8, 0.7, 0., 0., 0., 0., 0., 0., 0.][i]) } });
    // Close by, three soft locks on each cheek, sweeping back. The tips are pale; the roots take the colour of the skin just there.
    if near == 0 { for s in [-1.0f32, 1.0] { for i in 0..3 {
        let a = [1.62, 2.0, 2.36][i]; let (x, y) = (sin(a) * s, cos(a)); let on = |a: f32, k: f32, z: f32| h.pt(v3(0.18 * k * sin(a) * s, 0.027 + 0.161 * k * cos(a), z));
        let n = h.dir(v3(x, y, 0.2)).norm(); let v = (g.eye - on(a, 1., 0.)).norm(); let q = n.dot(v); let n = (if q < 0. { n - v * (1.8 * q) } else { n } + v * 0.2 + h.y.norm() * 0.2).norm();
        let c = PALE.lerp(DUSK.lerp(COAT, 0.7), clamp(y * 0.75 + 0.72, 0., 1.)); let put = |g: &Gfx, p: V3, c: V3| g.project(p, g.shade_rim(p, n, c));
        let (r, t) = (put(g, on(a, 0.97, 0.05), c), put(g, on(a + 0.06, 1.1, -0.105 + 0.015 * i as f32), c.lerp(PALE, 0.35)));
        for w in [-0.24f32, 0.24] { let k = put(g, on(a + w, 1.02, -0.03), c); g.tri::<OPAQUE>(r, k, t, false); }
    } } }
}
/// Nose, mouth and eyes. Kept apart from the skins so that neither adds to the other's stack.
#[inline(never)]
fn face(g: &mut Gfx, h: &M, p: &Pose, near: usize, big: f32) {
    use crate::sculpt::{eyes, stroke, Eyes};
    let at = |x: f32, y: f32, z: f32| v3(x, y, snout(z, big));
    ell(g, &h.at(at(0., -0.038, 0.248)), v3(0.024, 0.017, 0.016), INK, [7, 5, 4][near], 3, 0.0);
    let open = 1.0 - clamp(p.blink + p.sleep, 0., 1.);
    // Shut, they are two soft curves.
    if open < 0.3 { if near < 2 { for s in [-1.0f32, 1.0] { stroke(g, h, &[at(0.12 * s, 0.046, 0.112), at(0.114 * s, 0.021, 0.124), at(0.1 * s, 0.013, 0.137), at(0.077 * s, 0.024, 0.146)], 0.0075, v3(0.6 * s, 0.6, 0.53), DUSK * 0.5); } } }
    else {
        let e = Eyes { at: at(0.092, 0.034, 0.134), n: v3(0.7, 0.2, 0.75), r: (0.037 * big, 0.041 * big), white: V3::default(), iris: rgb(0x55331f), pupil: 0.84, lid: DUSK, open: open * (0.86 - 0.22 * clamp(p.happy, 0., 1.)), slant: 0.12 };
        if e.r.1 * crate::sculpt::detail(g, h).0 > 3.7 * SF { eyes(g, h, &e); } else { beads(g, h, &e); }
    }
    // A small closed smile, wider when it is glad. In the distance a line so fine would only smudge the muzzle.
    if near == 0 { let u = 0.014 * clamp(p.happy, 0., 1.); let c = DUSK * 0.72; for s in [-1.0f32, 1.0] { stroke(g, h, &[at(0., -0.076, 0.248), at(0.018 * s, -0.086, 0.24), at(0.04 * s, -0.081 + u * 0.5, 0.222), at((0.053 + u) * s, -0.068 + u, 0.206)], 0.0042, v3(0.6 * s, -0.25, 0.75), c); } }
}
/// Eyes a few dots wide. Lids and rings would only turn into a squint, so each is a round dark bead, laid on whole dots so that both keep the same shape.
/// The catch of light always has dark all round it: on the rim it would bite a corner out of the eye and make it frown.
#[inline(never)]
pub(crate) fn beads(g: &mut Gfx, h: &M, e: &crate::sculpt::Eyes) {
    #[cfg(feature = "mono")] if g.film { return crate::reel::eyes(g, h, e); }
    let size = h.y.len(); let big = e.r.1 * crate::sculpt::detail(g, h).0 * recip(SF);
    for s in [-1.0f32, 1.0] {
        let p = h.pt(v3(e.at.x * s, e.at.y, e.at.z)); let n = h.dir(v3(e.n.x * s, e.n.y, e.n.z)).norm(); let v = (g.eye - p).norm(); let turn = n.dot(v); if turn < 0.3 { continue; }
        let r = (big * clamp(0.3 + 0.8 * turn, 0., 1.)).max(0.75); let q = g.project(p + v * (0.7 * e.r.0 * size), V3::default()); if q.w <= 0. { continue; }
        let (x, y) = (floor(q.x * recip(SF)) + 0.5, floor(q.y * recip(SF)) + 0.5);
        let put = |g: &mut Gfx, dx: f32, dy: f32, r: f32, c: V3| { g.tris += 1; g.disc((x + dx) * SF, (y + dy) * SF, r * SF, c, 3, q.w as u16); };
        let (c, warm) = (g.shade(p, n, e.iris * 0.42), g.shade(p, n, e.iris * 0.95)); let rim = c.lerp(g.shade(p, n, e.lid), 0.6);
        // Turned away or far off: two dots wide, leaning in towards the face.
        if turn < 0.5 { put(g, 0., 0., 0.75, c); put(g, 0., 1., 0.75, c); continue; }
        if r < 1.4 { let k = if (h.t - p).dot(g.rt) > 0. { 0.5 } else { -0.5 }; if r < 1. { put(g, k, 0.5, 0.9, c); } else { put(g, k, 0., 1.2, c); } continue; }
        let large = r > 2.2; let r = if large { r.max(2.35) } else { 1.6 }; put(g, 0., 0., r, rim); put(g, 0., 1., r, rim); let r = if large { r - 0.3 } else { 1.1 }; put(g, 0., 0., r, c); put(g, 0., 1., r, c);
        if large { put(g, 0., 2., 1.2, warm); put(g, -1., -1., 0.55, rgb(0xf6f4ee)); } else { put(g, 0., 1., 0.55, warm); put(g, 0., 0., 0.55, rgb(0xf6f4ee)); }
    }
}
/// One long ear (`s` is its side): a cupped leaf of fur, dusky behind, pale and rosy inside, with a soft fold towards the tip.
#[inline(never)]
fn ear(g: &mut Gfx, h: &M, s: f32, p: &Pose, near: usize, size: f32) {
    static WIDE: [(f32, f32); 5] = [(0.05, 0.05), (0.08, 0.045), (0.09, 0.035), (0.066, 0.02), (0.0, 0.0)];
    // Ears trail behind each bound and droop in sleep.
    let trail = p.speed * (0.3 + 0.22 * sin(p.walk - 1.4)) + 0.04 * sin(p.t * 1.7 + s) + 0.35 * p.flap + 1.5 * p.sleep;
    let side = 0.42 + 0.3 * p.sleep + 0.04 * sin(p.t * 2.3 - s); let k = 0.55 + 0.45 * size; let up = v3(0., 0.7, 0.);
    let mut c = v3(0.095 * s, 0.125, -0.04); let mut old = [Sv::default(); 4]; let mut inner = [true; 2];
    for i in 0..5 {
        let f = i as f32; let d = v3(s * (side + 0.075 * f * f), 1.0 - 0.8 * p.sleep, 0.05 * f - trail).norm(); if i > 0 { c = c + d * (0.11 * size); }
        if near == 2 && i & 1 == 1 { continue; }
        // `x` runs across the ear and `n` points out of its hollow, forward and a little to the side.
        let x = d.cross(v3(0.45 * s, 0.1, 0.85)).norm(); let n = x.cross(d); let (w, cup) = (WIDE[i].0 * k, WIDE[i].1 * k);
        let pts = [h.pt(c - x * w + n * cup), h.pt(c - n * (cup * 0.4)), h.pt(c + x * w + n * cup)];
        if i == 0 { for e in 0..2 { let y = if e == 0 { -1.0 } else { 1.0 }; inner[e] = h.dir(n * w - x * (y * cup * 1.4)).dot(g.eye - pts[1]) > 0.; } }
        // Each half shows its fur or its hollow; the ridge between them has a colour for either.
        let v = (g.eye - pts[1]).norm(); let lit = |g: &Gfx, j: usize, e: usize| { let y = if e == 0 { -1.0 } else { 1.0 }; if inner[e] { let q = if j == 1 { rgb(0xb08a8c).lerp(DUSK, [0.5, 0.15, 0.1, 0.2, 0.3][i]) } else { PALE.lerp(COAT, [0.65, 0.5, 0.5, 0.6, 0.8][i]) }; g.vert(pts[j], (h.dir(n - x * if j == 1 { 0. } else { y * 0.4 }).norm() + up + v * 0.6).norm(), q) } else { let q = DUSK.lerp(COAT, [0.9, 0.85, 0.75, 0.45, 0.2][i]); let n = (h.dir(x * if j == 1 { 0. } else { y } - n).norm() + up * 0.7).norm(); g.project(pts[j], g.shade_rim(pts[j], n, q)) } };
        let new = [lit(g, 0, 0), lit(g, 1, 0), lit(g, 1, 1), lit(g, 2, 1)];
        if i > 0 { let o = &old; for e in 0..2 { let (a, b) = (e * 2, e * 2 + 1); g.tri_mode(OPAQUE, &o[a], &o[b], &new[b], false); if i < 4 { g.tri_mode(OPAQUE, &o[a], &new[b], &new[a], false); } } }
        old = new;
    }
}
/// A moth's feathered antenna: a thin arched quill with a comb of soft barbs on either side, faintly alight after dark. Its flat side always faces you.
#[inline(never)]
fn plume(g: &mut Gfx, h: &M, s: f32, p: &Pose, fine: bool) {
    let sway = 0.05 * sin(p.t * 2.1 + s) - 0.25 * p.speed - 0.3 * p.sleep; let c = DUSK * 0.8; let root = v3(0.036 * s, 0.168, 0.06); let at = h.pt(root); let up = h.y.norm();
    let l = g.shade(at, up, c).lerp(p.wing, 0.4 * p.night); let soft = g.shade(at, up, COAT.lerp(PALE, 0.3)).lerp(p.wing, 0.5 * p.night); let n = if fine { 9 } else { 3 }; let size = h.y.len();
    let path = |f: f32| h.pt(root + v3(s * (0.01 * f + 0.075 * f * f), 0.27 * f - 0.05 * f * f, (0.10 + sway) * f + 0.05 * f * f));
    let mut old = path(0.);
    // At play distance the barbs would look like twigs, so each feeler is one soft plume.
    if !fine {
        let thin = 0.6 * recip(crate::sculpt::detail(g, h).0) * SF; let mut wide = size * thin; let mut c0 = l;
        for i in 1..=n { let q = path(i as f32 * recip(n as f32)); let x = (q - old).cross(g.eye - q).norm(); let w = size * [0.034f32, 0.036, 0.0][i - 1].max(thin); let c = l.lerp(soft, [0.25, 0.45, 0.7][i - 1]);
            let (a, b, d, e) = (g.project(old - x * wide, c0), g.project(old + x * wide, c0), g.project(q + x * w, c), g.project(q - x * w, c)); g.tri::<OPAQUE>(a, b, d, false); g.tri::<OPAQUE>(a, d, e, false); old = q; wide = w; c0 = c; }
    }
    else { for i in 1..=n {
        let f = i as f32 * recip(n as f32); let q = path(f); let d = (q - old).norm(); let x = d.cross(g.eye - q).norm(); let w = size * 0.0055 * (1.3 - f); let (a, b, e) = (g.project(old - x * w, l), g.project(old + x * w, l), g.project(q, l));
        g.tri::<OPAQUE>(a, b, e, false);
        // Barbs: longest a third of the way up, each a soft leaf leaning towards the tip.
        let long = size * 0.05 * (1.0 - (f - 0.45) * (f - 0.45) * 2.6) * if i == 1 { 0.6 } else { 1.0 }; let z = d * (size * 0.032);
        for y in [-1.0f32, 1.0] { let (a, b, t, k) = (g.project(old, l), g.project(old + z, l), g.project(q + x * (y * long) + z * 0.6, soft), g.project(old + x * (y * long * 0.75), soft)); g.tri::<OPAQUE>(a, b, t, false); g.tri::<OPAQUE>(a, t, k, false); }
        old = q;
    } }
    if p.night > 0.05 { g.glow(old, 0.1, p.wing * (0.35 * p.night)); }
}
pub fn egg(g: &mut Gfx, p: V3, warm: f32, t: f32) {
    let w = sin(t * 14.0) * 0.12 * warm * if sin(t * 2.0) > 0.2 { 1.0 } else { 0.2 };
    let m = M::trans(p).rz(w);
    ell(g, &m.at(v3(0., 0.52, 0.)), v3(0.42, 0.55, 0.42), rgb(0xe9ddff).lerp(rgb(0xffe6b0), warm), 11, 8, 0.1 + 0.4 * warm);
    for i in 0..7 { let a = i as f32 * 0.9; let y = 0.28 + 0.09 * i as f32; let r = 0.42 * sqrt(1.0 - ((y - 0.52) / 0.55) * ((y - 0.52) / 0.55)); ell(g, &m.at(v3(r * cos(a), y, r * sin(a))), v3(0.07, 0.07, 0.07), if crate::gfx::MONO { rgb(0x4a3c86) } else { rgb(0x8f7bd8) }, 5, 3, 0.2); }
    g.glow(p + v3(0., 0.5, 0.), 1.5, rgb(0xffc070) * (0.55 * warm));
}
/// A smooth tube built ring by ring. Each ring is lit once its neighbours are known, so bends shade correctly.
/// `rooted` tubes start inside something else: their first ring borrows the light of the second, in its own colour.
/// A ring has a centre, a side axis `x` and an upper axis `y`; the tube must run towards `x` cross `y`.
struct Loft { p: [[V3; 8]; 3], s: [[Sv; 9]; 2], col: (V3, V3, V3), seg: usize, n: usize, v: f32, mode: u8, glow: f32, rooted: bool }
impl Loft {
    fn new() -> Loft { Loft { p: [[V3::default(); 8]; 3], s: [[Sv::default(); 9]; 2], col: (V3::default(), V3::default(), V3::default()), seg: 3, n: 0, v: 0.0, mode: OPAQUE, glow: 0.0, rooted: false } }
    /// Begins another tube in the same workspace, which keeps the stack small.
    fn start(&mut self, seg: usize, mode: u8, glow: f32, rooted: bool) { self.seg = seg; self.mode = mode; self.glow = glow; self.rooted = rooted; self.n = 0; self.v = 0.0; }
    /// Adds a ring. The lower half reaches `dn` times as far as the upper; colour runs from `top` over `mid` to `low`.
    #[inline(never)]
    fn ring(&mut self, g: &mut Gfx, c: V3, x: V3, y: V3, dn: f32, (top, mid, low): (V3, V3, V3)) {
        let k = self.n % 3;
        for j in 0..self.seg { let (u, s) = CIRCLE[self.seg][j]; self.p[k][j] = c + x * s + y * (if u < 0.0 { u * dn } else { u }); }
        if self.n > 0 { self.light(g, k); }
        self.col = (top, mid, low); self.n += 1;
    }
    /// Lights the newest finished ring, whose next neighbour sits in row `next`, and joins it to the one before.
    #[inline(never)]
    fn light(&mut self, g: &mut Gfx, next: usize) {
        let (seg, i) = (self.seg.min(8), self.n - 1); let (here, prev) = (i % 3, if i > 0 { (i + 2) % 3 } else { 0 });
        let (pp, ph, pn) = (&self.p[prev], &self.p[here], &self.p[next % 3]); let circ = &CIRCLE[seg]; let (top, mid, low) = self.col; let plain = self.mode == OPAQUE;
        let turn = if self.rooted { 512.0 } else { 1024.0 }; let us = turn * recip(seg as f32); if i > 0 && !plain { let d = ph[0] - pp[0]; self.v += 620.0 * (abs(d.x) + abs(d.y) + abs(d.z)); }
        let (a, b) = self.s.split_at_mut(1); let (old, row) = if i & 1 == 1 { (&mut a[0], &mut b[0]) } else { (&mut b[0], &mut a[0]) };
        let tv = self.v as i16; let hidden = g.env.sky_amb * 0.6; let faint = g.env.horizon.mulv(g.env.sky_amb) * 0.16; let mut before = ph[seg - 1];
        for j in 0..seg {
            let p = ph[j];
            if self.rooted && i == 0 { row[j] = g.project(p, mid); continue; }
            let n = (pn[j] - pp[j]).cross(ph[if j + 1 == seg { 0 } else { j + 1 }] - before); before = p;
            let u = circ[j].0; let base = mid.lerp(if u > 0.0 { top } else { low }, u * u);
            let v = g.eye - p; let q = n.dot(v); let nn = n.dot(n);
            // The far side is never seen: place it, but do not light it.
            let c = if q < 0.0 && q * q > 0.22 * v.dot(v) * nn { base.mulv(hidden) } else {
                // Small, plain tubes get an even share of the rim of light, which costs less and looks the same.
                let n = n * inv_sqrt(nn + 1e-12); let s = if plain { g.shade(p, n, base) + faint } else { g.shade_rim(p, n, base) }; if self.glow > 0.0 { s.lerp(g.fog(p, base), self.glow) } else { s } };
            row[j] = g.project(p, c).uv((j as f32 * us) as i16, tv);
        }
        row[seg] = row[0].uv(turn as i16, row[0].v);
        if self.rooted && i == 1 { let c = v3(recip(mid.x), recip(mid.y), recip(mid.z)); for j in 0..=seg { old[j].c = old[j].c.mulv(c).mulv(row[j].c); } }
        if i == 0 && !self.rooted { for j in 1..seg - 1 { g.tri_mode(self.mode, &row[0], &row[j + 1], &row[j], true); } }
        if i > 0 { for j in 0..seg { g.tri_mode(self.mode, &old[j], &row[j + 1], &row[j], true); g.tri_mode(self.mode, &old[j], &old[j + 1], &row[j + 1], true); } }
    }
    /// Closes the tube in a point.
    fn tip(&mut self, g: &mut Gfx, t: V3) {
        let k = self.n % 3; let mut mid = V3::default(); for j in 0..self.seg { mid = mid + self.p[(self.n + 2) % 3][j]; }
        self.p[k] = [t; 8]; self.light(g, k);
        let n = (t - mid * recip(self.seg as f32)).norm(); let base = self.col.1;
        let s = g.shade_rim(t, n, base); let s = g.project(t, if self.glow > 0.0 { s.lerp(g.fog(t, base), self.glow) } else { s }).uv(512, self.v as i16);
        let row = &self.s[self.n - 1 & 1]; for j in 0..self.seg { g.tri_mode(self.mode, &row[j], &row[j + 1], &s, true); }
    }
    /// Closes the tube with a flat end.
    fn cap(&mut self, g: &mut Gfx) {
        let k = (self.n - 1) % 3; self.light(g, k);
        let row = &self.s[self.n - 1 & 1]; for j in 1..self.seg - 1 { g.tri_mode(OPAQUE, &row[0], &row[j], &row[j + 1], true); }
    }
}
/// Gale's body from rump to poll: height, distance forward, half width, reach up, reach down, slope of the spine, how far it follows the neck.
static BODY: [[f32; 7]; 11] = [
    [1.05, -0.700, 0.075, 0.09, 0.12, 0.00, 0.0], [1.01, -0.640, 0.165, 0.20, 0.19, 0.00, 0.0], [0.98, -0.470, 0.230, 0.28, 0.24, 0.00, 0.0], [0.99, -0.220, 0.225, 0.24, 0.24, 0.00, 0.0],
    [0.95, 0.050, 0.245, 0.27, 0.262, 0.00, 0.0], [0.95, 0.280, 0.235, 0.33, 0.30, 0.05, 0.0], [0.98, 0.440, 0.205, 0.33, 0.28, 0.25, 0.0], [1.11, 0.545, 0.160, 0.22, 0.23, 0.70, 0.2],
    [1.265, 0.655, 0.122, 0.19, 0.19, 0.92, 0.6], [1.435, 0.770, 0.094, 0.165, 0.135, 0.92, 0.9], [1.565, 0.855, 0.080, 0.11, 0.10, 0.75, 1.0]];
/// The head from poll to lips: distance along the face, height, half width, reach up, reach down.
static HEAD: [[f32; 5]; 7] = [
    [-0.045, -0.02, 0.058, 0.055, 0.06], [0.03, -0.015, 0.096, 0.090, 0.15], [0.125, -0.01, 0.112, 0.092, 0.152], [0.235, -0.027, 0.076, 0.066, 0.10],
    [0.335, -0.042, 0.061, 0.052, 0.068], [0.415, -0.046, 0.071, 0.060, 0.074], [0.47, -0.055, 0.050, 0.040, 0.050]];
/// Leg rings: which joint, how far to the next one, half width, half depth. Fore legs, then hind legs.
static LEGS: [[[f32; 4]; 9]; 2] = [
    [[0., 0.0, 0.088, 0.180], [0., 0.75, 0.090, 0.150], [1., 0.25, 0.066, 0.086], [1., 0.75, 0.045, 0.050], [2., 0.0, 0.047, 0.052], [2., 0.45, 0.034, 0.038], [3., 0.0, 0.046, 0.050], [4., 0.0, 0.050, 0.056], [5., 0.0, 0.060, 0.076]],
    [[0., 0.0, 0.086, 0.165], [0., 0.72, 0.108, 0.235], [1., 0.30, 0.078, 0.130], [1., 0.68, 0.048, 0.066], [2., 0.0, 0.045, 0.062], [2., 0.45, 0.036, 0.042], [3., 0.0, 0.046, 0.050], [4., 0.0, 0.050, 0.056], [5., 0.0, 0.058, 0.074]]];
/// Which rings each level of detail uses, nearest first, one bit a ring.
static BODY_LOD: [u16; 5] = [0x7ff, 0b110_1111_0111, 0b101_0101_0110, 0b101_0101_0110, 0b101_0101_0010];
static HEAD_LOD: [u16; 4] = [0x7f, 0b111_0110, 0b101_0010, 0b100_0010];
static LEG_LOD: [u16; 5] = [0b1_1101_0111, 0b1_0101_0111, 0b1_0101_0011, 0b1_0101_0001, 0b1_0001_0001];
/// A flat lock of hair from the root edge `a`-`b` over `p`-`q` to a point, lit from the side `n`.
#[inline(never)]
fn lock(g: &mut Gfx, a: V3, b: V3, p: V3, q: V3, tip: V3, n: V3, root: V3, end: V3) {
    let n = n.norm(); let mid = root.lerp(end, 0.7); let lit = |g: &Gfx, at: V3, c: V3| g.shade(at, n, c).lerp(g.fog(at, c), 0.38);
    let (c0, c1) = (lit(g, a, root), lit(g, p, mid)); let c2 = c1 * 1.08;
    // It ends softly, not in a spike.
    let w = (q - p) * 0.24; let (a, b, p, q, t, u) = (g.project(a, c0), g.project(b, c0), g.project(p, c1 * 0.9), g.project(q, c1 * 1.05), g.project(tip - w, c2), g.project(tip + w, c2));
    g.tri_mode(OPAQUE, &a, &b, &q, false); g.tri_mode(OPAQUE, &a, &q, &p, false); g.tri_mode(OPAQUE, &p, &q, &u, false); g.tri_mode(OPAQUE, &p, &u, &t, false);
}
/// One stride of one foot: `p` 0..1 from landing, `duty` the part spent on the ground. Gives reach (1 forward, -1 back), lift and fold.
fn stride(p: f32, duty: f32) -> (f32, f32, f32) {
    let p = p - floor(p);
    if p < duty { return (1.0 - 2.0 * p * recip(duty), 0.0, 0.0); }
    let u = (p - duty) * recip(1.0 - duty); let s = u * u * (3.0 - 2.0 * u); let e = u * (2.0 - u);
    (2.0 * s - 1.0, sin(PI * e), sin(PI * sqrt(u)))
}
/// `m` moved to `p` and tipped forward by `a`. Kept out of line: it is used all over Gale.
#[inline(never)]
fn tipped(m: &M, p: V3, a: f32) -> M { m.at(p).rx(a) }
const SLATE: V3 = rgb(0x596d84); const BACK: V3 = rgb(0x3f5066); const BELLY: V3 = rgb(0x828f9b); const POINTS: V3 = rgb(0x333c47);
const CLOUD: V3 = rgb(0xafbac7); const ROOTS: V3 = rgb(0x8090a5); const HOOF: V3 = rgb(0x2b2c31); const MUZZLE: V3 = rgb(0x787a88);
/// How Gale stands or moves this frame. `rest` is 1 when standing; `trot` and `run` rise with speed.
struct Colt { m: M, b: M, walk: f32, speed: f32, t: f32, air: bool, rest: f32, trot: f32, run: f32, graze: f32, side: f32, px: f32, lod: usize, tiny: bool, fur: u8 }
impl Colt {
    /// The nostril, mouth and ear on side `s` of the head `h`.
    #[inline(never)]
    fn face(&self, g: &mut Gfx, h: &M, s: f32) {
        let (t, px, lod) = (self.t, self.px, self.lod);
        if lod == 0 {
            let q = h.pt(v3(0.047 * s, -0.014, 0.446)); if (g.eye - q).dot(h.x * s + h.z) > 0. { let c = g.shade(q, h.z, MUZZLE * 0.42); g.speck(q, 0.0115 * px, c); }
            // A soft upper lid.
            crate::sculpt::stroke(g, h, &[v3(0.094 * s, 0.026, 0.112), v3(0.086 * s, 0.046, 0.136), v3(0.080 * s, 0.054, 0.166), v3(0.076 * s, 0.036, 0.208)], 0.011, v3(0.86 * s, 0.34, 0.38), BACK * 0.75);
            crate::sculpt::stroke(g, h, &[v3(0.02 * s, -0.09, 0.468), v3(0.05 * s, -0.093, 0.435), v3(0.062 * s, -0.082, 0.395)], 0.005, v3(s, -0.3, 0.2), POINTS);
        }
        if px < 5. { return; }
        // Ears prick up, flick now and then, and lie back at speed.
        let flick = 0.35 * smooth(0.93, 1.0, sin(t * 1.9 + s * 1.3)); let a = tipped(&h.at(v3(0.052 * s, 0.045, -0.01)).rz(-s * (0.2 + flick)), V3::default(), -0.42 - 0.55 * self.speed - 0.3 * self.graze);
        let (c, dark) = (g.shade_rim(a.t, (a.x * s + a.z + self.m.y).norm(), SLATE), g.shade(a.t, a.z, POINTS.lerp(SLATE, 0.45)));
        // Outside of the ear, then its dark inside.
        for (i, o) in [[-0.042, 0.055, 0.02, 0.0, 0.20, 0.01], [-0.03, 0.055, 0.024, 0.0, 0.165, 0.017]].iter().enumerate() {
            let v = |x: f32, y: f32, z: f32, k: f32| g.project(a.pt(v3(x, y, z)), if i == 0 { c * k } else { dark });
            let (p, q, r, tip) = (v(o[0], o[1], o[2], 0.9), v(-o[0], o[1], o[2], 1.0), v(0., 0., -0.045, 0.75), v(-0.012 * s, o[4], o[5], 0.8));
            if i == 0 { g.tri_mode(OPAQUE, &r, &q, &tip, false); g.tri_mode(OPAQUE, &r, &p, &tip, false); if lod == 3 { return; } } else { g.tri_mode(OPAQUE, &p, &q, &tip, false); g.tri_mode(OPAQUE, &p, &r, &q, false); }
        }
    }
    /// One leg: 0 and 1 in front, 2 and 3 behind. The foot is placed on the ground first; the joints then follow.
    #[inline(never)]
    fn leg(&self, g: &mut Gfx, l: &mut Loft, i: usize) {
        let (m, b, trot, run) = (&self.m, &self.b, self.trot, self.run); let duty = lerp(lerp(0.62, 0.46, trot), 0.36, run);
        let (hind, s) = (i > 1, if i & 1 == 0 { -1.0f32 } else { 1.0 }); let pick = |a: f32, b: f32| if hind { b } else { a };
        // When this foot lands, as a part of the stride. At a walk: a hind foot, the fore on that side, then the other two.
        let off = match i { 0 => lerp(lerp(0.75, 1.0, trot), 1.5, run), 1 => lerp(lerp(0.25, 0.5, trot), 0.28, run), 2 => lerp(0.5, 0.28, run), _ => 0.0 };
        let (z, y, fold) = stride(self.walk * (1.0 / TAU) - off, duty); let go = 1.0 - self.rest;
        let (z, y, mut fold) = (z * go * lerp(0.27, 0.40, trot), y * go * lerp(0.09, 0.24, trot), fold * go * lerp(0.7, 1.25, trot));
        // Standing, one hind leg is eased, and now and then it swaps.
        let ease = if hind { self.rest * smooth(0.15, 0.5, s * sin(self.t * 0.21 + 0.6)) } else { 0. };
        let x = s * pick(0.125, 0.13); let (elbow, foot);
        if self.air {
            elbow = b.pt(v3(x, -0.15, pick(0.44, -0.33))); fold = pick(1.5, 1.2);
            foot = b.pt(v3(x, pick(-0.42 + 0.05 * s, -0.48 - 0.04 * s), pick(0.50, -0.82)));
        } else {
            elbow = b.pt(v3(x, -0.15, pick(0.38, -0.33) + z * 0.42)); fold += ease * 0.75;
            foot = m.pt(v3(x * 0.96, 0.15 + y + 0.03 * ease, pick(0.38, lerp(-0.54, -0.63, self.rest) - 0.04 * go * (1.0 - trot) + 0.10 * run) + z + 0.10 * ease));
        }
        let (l1, l2) = (pick(0.345, 0.42), pick(0.285, 0.33));
        let d = foot - elbow; let len = sqrt(d.dot(d)); let il = recip(len); let d = d * il; let a = (l1 * l1 - l2 * l2 + len * len) * 0.5 * il;
        // Knees bend forward, hocks bend back.
        let fw = m.z * pick(1.0, -1.0); let knee = elbow + d * a + (fw - d * fw.dot(d)).norm() * sqrt(l1 * l1 - a * a);
        // Pastern and hoof tip back as the foot folds.
        let (fs, fc) = (sin(fold), cos(fold)); let (dn, toe) = (m.y * -fc - m.z * fs, m.z * fc - m.y * fs);
        let j = [b.pt(v3(x * 0.95, 0.06, pick(0.40, -0.48))), elbow, knee, foot, foot + dn * 0.075 + toe * 0.035, foot + dn * 0.15 + toe * 0.06];
        // Legs on the far side fall into shade, which keeps the four apart at a glance.
        let dim = 1.0 - 0.28 * clamp(-s * self.side * 1.6, 0., 1.);
        l.start([5, 4, 3, 3][self.lod], if self.lod < 2 { self.fur } else { OPAQUE }, 0.0, true); let mask = LEG_LOD[self.lod + self.tiny as usize];
        for (n, r) in LEGS[hind as usize].iter().enumerate() {
            if mask >> n & 1 == 0 { continue; }
            let k = r[0] as usize; let (o, next) = (j[k], if k < 5 { j[k + 1] } else { j[5] + dn });
            // Rings at a joint, and the one round the thigh, lean halfway into the bend.
            let ax = next - if k > 0 && k < 5 && r[1] == 0. { j[k - 1] } else { o } + if n == 1 { (knee - elbow) * if self.air { 0.12 } else { 0.36 } } else { V3::default() };
            let c = match k { 0 => SLATE, 1 => SLATE.lerp(POINTS, r[1]), 2 => POINTS, 3 => CLOUD, _ => if self.tiny { ROOTS } else { HOOF } } * dim;
            let w = if self.lod > 0 && k > 1 { 1.2 } else { 1.0 };
            l.ring(g, o.lerp(next, r[1]), m.x * (r[2] * w), ax.cross(m.x).norm() * (r[3] * w), 1.0, (c, c, c));
        }
        l.cap(g);
    }
    /// Tapered locks rooted along the crest, falling to both sides and blown back by the wind. `crest` holds points, directions and neck widths.
    #[inline(never)]
    fn mane(&self, g: &mut Gfx, h: &M, crest: &[(V3, V3, f32); 4]) {
        let (m, t, speed) = (&self.m, self.t, self.speed); let turn = clamp((g.eye - m.t).norm().dot(m.z) * 2., -1., 1.); let wind = speed * speed; let n = [6, 4, 3, if self.tiny { 1 } else { 2 }][self.lod]; let step = 3.0 * recip(n as f32);
        let at = |f: f32| { let f = clamp(f, 0., 2.99); let k = f as usize; let f = f - k as f32; let (a, b) = (&crest[k], &crest[k + 1]); (a.0.lerp(b.0, f), a.1.lerp(b.1, f), lerp(a.2, b.2, f)) };
        for i in 0..n * 2 {
            let s = if i & 1 == 0 { 1.0 } else { -1.0 }; if self.side * s < -0.55 { continue; }
            let f = (i / 2) as f32 * step + if s > 0. { 0.0 } else { step * 0.4 }; let ((p, up, wide), w) = (at(f - step * 0.35), sin(t * 2.1 - i as f32 * 0.7) * 0.03); let q = at(f + step * 1.15).0;
            let long = (0.37 + 0.12 * hash(i as u32 + 3)) * (0.62 + 0.35 * f).min(1.0); let fall = m.z * (-0.10 - 0.90 * wind) + m.y * (-1.0 + 0.77 * wind + w * 3.);
            let c = p.lerp(q, 0.5) + up * 0.05 + m.x * (s * (wide * 0.9 + 0.083) + w * 0.5) + fall * (long * 0.5);
            // Each lock is turned a little towards you, like a shingle, so the mane stays full from the front and from behind.
            let half = (q - p) * 0.56 - m.x * (s * 0.044 * turn);
            let tip = c + fall * (long * 0.65) + m.x * (s * (wide * 0.3 + 0.03) * (1.0 - 1.7 * self.graze) + w); let lift = up * 0.015 + m.x * (s * 0.02);
            lock(g, p + lift, q + lift, c - half, c + half, tip, m.x * s + m.y * 0.5, ROOTS, CLOUD * (0.84 + 0.2 * hash(i as u32 * 5 + 1)));
        }
        if self.lod > 1 { return; }
        // Forelock, falling between the ears.
        for i in 0..3 - self.lod {
            let o = [-0.024, 0.026, 0.0][i]; let c = h.pt(v3(o * 1.3 + 0.004, 0.106 + 0.03 * speed, 0.05 - 0.07 * speed)); let k = h.x * 0.036;
            lock(g, h.pt(v3(o - 0.03, 0.05, -0.05)), h.pt(v3(o + 0.03, 0.05, -0.05)), c - k, c + k, h.pt(v3(o * 1.1 + 0.014 + 0.008 * sin(t * 2. + o * 40.), 0.092 + 0.05 * speed, [0.15, 0.185, 0.225][i] - 0.24 * speed)), h.y + h.x * (o * 8.), ROOTS, CLOUD * [0.94, 1.0, 1.05][i]);
        }
    }
    /// Hangs at rest, streams out at speed, and ends in a few loose locks.
    #[inline(never)]
    fn tail(&self, g: &mut Gfx, l: &mut Loft, pitch: f32) {
        // For each ring: angle below level at rest and at speed, radius, distance to the next.
        static TAIL: [[f32; 4]; 4] = [[0.35, -0.15, 0.05, 0.13], [1.05, 0.25, 0.100, 0.19], [1.4, 0.55, 0.115, 0.22], [1.45, 0.6, 0.085, 0.24]];
        let (m, t) = (&self.m, self.t); let left = m.x * -1.; let mut p = self.b.pt(v3(0., 0.23, -0.655)); l.start([5, 4, 3, 3][self.lod], self.fur, 0.22, true);
        for (i, q) in TAIL.iter().enumerate() {
            let f = i as f32; let a = lerp(q[0], q[1], if self.air { 0.8 } else { self.speed }) + 0.08 * sin(t * 2.3 - f) + pitch;
            let sway = sin(t * 1.5 - f * 0.8) * 0.10 * f + 0.12 * sin(self.walk - f * 0.7) * self.speed;
            let d = m.z * -cos(a) - m.y * sin(a) + m.x * sway; let up = d.cross(left).norm(); let c = ROOTS.lerp(CLOUD, f * 0.33);
            if self.lod < 3 || i != 1 { l.ring(g, p, left * q[2], up * q[2], 1.0, (c, c * 0.95, c * 0.85)); }
            if self.lod < 2 && i == 2 { for s in [-1.0f32, 1.0] {
                let o = p + d * 0.15 + m.x * (0.07 * s) - up * 0.02;
                let k = up * 0.05 + m.x * (0.025 * s); lock(g, p + up * 0.07, p - up * 0.07, o + k, o - k, p + d * (0.40 + 0.05 * s) + m.x * (0.07 * s) + m.z * -0.05, m.x * s + m.y * 0.3, c * 0.8, CLOUD * 0.84);
            } }
            p = p + d * q[3];
        }
        l.tip(g, p);
    }
}
/// Gale, a storm-blue sky colt with a mane of cloud. Faces +z.
pub fn steed(g: &mut Gfx, m: M, walk: f32, speed: f32, air: bool, ridden: bool, t: f32) {
    if !g.sees(m.t + v3(0., 0.95, 0.), 1.35) { return; }
    let z = (m.t - g.eye).dot(g.fw); let px = g.focal * g.detail * recip(if z < 0.5 { 0.5 } else { z });
    let lod = if px > 52. { 0 } else if px > 25.5 { 1 } else if px > 18. { 2 } else { 3 };
    let rest = if air { 0. } else { clamp(1.0 - speed * 8.0, 0., 1.) }; let (trot, run) = (smooth(0.42, 0.55, speed), smooth(0.6, 0.8, speed));
    let pitch = if air { -0.2 } else { (0.012 + 0.075 * run) * sin(walk + 0.6) * (1.0 - rest) };
    let c = Colt { b: tipped(&m, v3(0., 0.92 + 0.07 * abs(sin(walk)) * speed, 0.), pitch), side: (g.eye - m.t).norm().dot(m.x), m, walk, speed, t, air, rest, trot, run,
        // Now and then the head goes down to graze.
        graze: if ridden { 0. } else { rest } * smooth(0.55, 0.8, sin(t * 0.37)), px, lod, tiny: px < 12.5, fur: if px >= 14. { TEXTURED + crate::tex::FUR } else { OPAQUE } };
    // The head nods twice a stride at a walk and once at a canter.
    let nod = if air { 0.1 } else { 0.03 * sin(t * 1.3) + (1.0 - rest) * (0.07 * sin(walk * 2.0 + 0.5) * (1.0 - run) - 0.10 * sin(walk + 0.2) * run + 0.16 * speed) } + c.graze * 1.86;
    let turn = rest * (1.0 - c.graze) * 0.35 * smooth(0.2, 0.8, sin(t * 0.61)) * sin(t * 0.23);

    // Body and neck, one skin.
    let root = v3(0., 0.14, 0.46); let bend = |w: f32| tipped(&c.b.at(root).ry(turn * w), V3::default(), nod * w); let mut neck = c.b;
    let mut l = Loft::new(); let mut crest = [(V3::default(), V3::default(), 0.0f32); 4];
    l.start([8, 7, 6, 5][lod], c.fur, 0.0, false);
    for (i, r) in BODY.iter().enumerate() {
        let used = BODY_LOD[lod + (px < 14.) as usize] >> i & 1 == 1; if !used && i < 7 { continue; }
        let o = v3(0., r[0] - 0.92, r[1]); if i >= 7 { neck = bend(r[6]); }
        let f = tipped(&neck, if i < 7 { o } else { o - root }, -r[5]);
        if i >= 7 { crest[i - 7] = (f.t + f.y * (r[3] - if i == 7 { 0.03 } else { 0. }), f.y, r[2]); if !used { continue; } }
        let k = if i < 3 { 1.0 } else { clamp((i as f32 - 6.0) * 0.25, 0., 1.) };
        l.ring(g, f.t, f.x * r[2], f.y * r[3], r[4] * recip(r[3]), (BACK, SLATE, BELLY.lerp(SLATE, k)));
    }
    l.cap(g);
    let h = tipped(&neck, v3(0., 0.538, 0.42), 0.80 - 0.10 * run - c.graze * 0.95 + 0.04 * sin(t * 0.9)); let h = h.scale(v3(1.17, 1.17, 1.16));
    l.start([6, 5, 4, 4][lod], c.fur, 0.0, false);
    for (i, r) in HEAD.iter().enumerate() {
        if HEAD_LOD[lod] >> i & 1 == 0 { continue; }
        // The muzzle is soft and pale.
        let k = smooth(2.5, 5.0, i as f32);
        l.ring(g, h.pt(v3(0., r[1], r[0])), h.x * r[2], h.y * r[3], r[4] * recip(r[3]), (SLATE.lerp(MUZZLE, k * 0.8), SLATE.lerp(MUZZLE, k), BELLY.lerp(MUZZLE, k)));
    }
    l.cap(g);
    let shut = sin(t * 1.1) + sin(t * 2.7) > 1.93;
    let e = crate::sculpt::Eyes { at: v3(0.086, 0.024, 0.162), n: v3(0.86, 0.34, 0.38), r: (0.037, 0.033), white: V3::default(), iris: rgb(0x382a26), pupil: 0.84, lid: BACK, open: if shut { 0. } else { 0.86 }, slant: 0.14 };
    if shut || e.r.1 * crate::sculpt::detail(g, &h).0 > 3.2 * SF { crate::sculpt::eyes(g, &h, &e); } else { beads(g, &h, &e); }
    c.face(g, &h, -1.0); c.face(g, &h, 1.0);
    for i in 0..4 { c.leg(g, &mut l, i); }
    c.mane(g, &h, &crest); c.tail(g, &mut l, pitch);
}
pub fn bell(g: &mut Gfx, p: V3, t: f32) { bell_at(g, M::trans(p).rz(0.25 * sin(t * 4.)).ry(t)) }
/// All bells share one film, which turns and swings as a whole.
#[cfg(feature = "mono")] pub fn bell_film(g: &mut Gfx, p: V3, t: f32) { let m = M::trans(p).rz(0.25 * sin(t * 4.)).ry(t); let z = (p - g.eye).dot(g.fw); let far = if z < 5. { 1 } else if z < 9. { 2 } else if z < 16. { 3 } else { 4 }; if g.sees(p, 0.3) { crate::reel::play(g, 30, 0, &crate::reel::Way { pose: far, all: true, ..crate::reel::STILL }, &m, &mut |g| bell_at(g, m)); } }
fn bell_at(g: &mut Gfx, m: M) {
    cone(g, &m.at(v3(0., -0.12, 0.)), 0.16, 0.07, 0.22, 6, rgb(0xffcb45), 0.35);
    ell(g, &m.at(v3(0., -0.14, 0.)), v3(0.05, 0.05, 0.05), rgb(0xb5772a), 4, 3, 0.2);
}

pub fn square(m: &M, x: f32, z: f32) -> M { m.scale(v3(x * 1.414, 1., z * 1.414)).ry(PI * 0.25) }
pub fn chest(g: &mut Gfx, m: M, open: bool, gem: V3, t: f32) {
    if !g.sees(m.t + v3(0., 0.4, 0.), 0.9) { return; }
    let (wood, gold) = (rgb(0x7a4c2a), rgb(0xd8a840));
    cone(g, &square(&m, 0.46, 0.3), 1., 1., 0.36, 4, wood, 0.0); cone(g, &square(&m.at(v3(0., 0.3, 0.)), 0.48, 0.32), 1., 1., 0.07, 4, gold, 0.0);
    let lid = if open { m.at(v3(0., 0.36, -0.3)).rx(-1.25).at(v3(0., 0., 0.3)) } else { m.at(v3(0., 0.36, 0.)) };
    cone(g, &square(&lid, 0.46, 0.3), 1., 0.72, 0.2, 4, wood * 1.15, 0.0);
    if open { ell(g, &m.at(v3(0., 0.37, 0.)), v3(0.36, 0.03, 0.2), rgb(0x1c1410), 6, 3, 0.0); } else { ell(g, &m.at(v3(0., 0.34, 0.32)), v3(0.08, 0.1, 0.05), gem, 5, 3, 0.4); g.glow(m.t + v3(0., 0.5, 0.), 0.7, gold * (0.16 + 0.08 * sin(t * 3.))); }
}
/// A vine as thick as a leg, `h` metres tall so far.
pub fn vine(g: &mut Gfx, m: M, h: f32, t: f32) {
    let green = rgb(0x4a8a3c); let mut k = 0;
    while (k as f32) < h { let y = k as f32; let q = m.at(v3(0.16 * sin(y * 1.3), y, 0.16 * cos(y * 1.3))).ry(y * 2.1);
        ell(g, &q.at(v3(0., 0.5, 0.)), v3(0.17, 0.66, 0.17), green, 6, 4, 0.0); ell(g, &q.at(v3(0.36, 0.55, 0.)).rz(0.4 + 0.08 * sin(t * 2. + y)), v3(0.32, 0.05, 0.18), green * 1.3, 6, 3, 0.0); k += 1; }
    ell(g, &m.at(v3(0., h + 0.2, 0.)), v3(0.3, 0.24, 0.3), rgb(0xf0a8c8), 7, 4, 0.3);
}
pub fn hole(g: &mut Gfx, m: M) {
    if !g.sees(m.t, 1.) { return; }
    ell(g, &m.at(v3(0., 0.07, 0.)), v3(0.62, 0.05, 0.62), rgb(0x120c0a), 9, 3, 0.9);
    for k in 0..7 { let a = k as f32 * 0.8976; ell(g, &m.at(v3(0.68 * cos(a), 0.06, 0.68 * sin(a))), v3(0.19, 0.12, 0.19), rgb(0x86705a), 5, 3, 0.0); }
}
/// The Lumkin on Gale: snuggled into her mane, belly down, chin on her crest. `puff` 0 to 1 is the Cloud Mane.
pub fn rider(g: &mut Gfx, m: M, p: &Pose, walk: f32, speed: f32, puff: f32) -> M {
    let bob = 0.07 * abs(sin(walk)) * speed; let at = saddle(m, p, walk, speed); lumkin(g, at, p); nest(g, &m, bob, speed, puff, p.t); at
}
/// Where the rider lies: along the slope from her back up to her neck.
pub fn saddle(m: M, p: &Pose, walk: f32, speed: f32) -> M {
    let bob = 0.07 * abs(sin(walk)) * speed; let small = [0.0, 0.05, 0.03, 0.0][p.stage.min(3) as usize];
    m.at(v3(0., 1.06 + bob + small, 0.10 + small)).rx(-0.30 + 0.10 * speed + 0.05 * sin(walk + 0.6) * speed).scale(v3(0.9, 0.9, 0.9))
}
/// Thick locks of mane on her shoulders, tucked round the rider like a blanket. They swell into a cloud when she floats.
#[inline(never)]
fn nest(g: &mut Gfx, m: &M, bob: f32, speed: f32, puff: f32, t: f32) {
    let px = g.focal * g.detail * recip((m.t - g.eye).dot(g.fw).max(0.5)); let n = if px > 40. { 5 } else { 3 }; let side = (g.eye - m.t).norm().dot(m.x);
    // Locks fall from the rider's flanks over her shoulders and stream back at speed.
    for i in 0..n * 2 { let s = if i & 1 == 0 { 1.0f32 } else { -1.0 }; if side * s < -0.6 { continue; }
        let f = (i / 2) as f32 * recip(n as f32 - 1.); let h = hash(i as u32 * 7 + 5); let z = 0.50 - 0.40 * f; let long = (0.40 - 0.27 * f) * (0.8 + 0.4 * h); let w = 0.02 * sin(t * 2.1 - f * 4. + s); let half = 0.34 / n as f32;
        let top = v3(s * 0.13, 1.20 + bob - 0.10 * f, z); let mid = v3(s * (0.25 + 0.14 * puff + w), 1.20 + bob - 0.09 * f - 0.45 * long * (1. - 0.5 * speed) + 0.07 * puff, z - 0.08 - 0.16 * speed); let tip = v3(s * (0.235 + 0.16 * puff + w), 1.18 + bob - 0.09 * f - long * (1. - 0.6 * speed) + 0.10 * puff, z - 0.20 - 0.34 * speed - 0.10 * h);
        let zz = v3(0., 0., 1.); lock(g, m.pt(top + zz * half), m.pt(top - zz * half), m.pt(mid + zz * half), m.pt(mid - zz * half), m.pt(tip), m.x * s + m.y * 0.6, ROOTS, CLOUD * (0.84 + 0.2 * h)); }
    // Only the Cloud Mane is a cloud.
    if puff > 0.02 { for (i, (x, y, z, r)) in [(0.27f32, 1.06f32, 0.44f32, 0.24f32), (0.31, 1.03, 0.10, 0.27), (0.24, 1.06, -0.24, 0.22)].into_iter().enumerate() { for s in [-1.0f32, 1.0] { if side * s < -0.5 { continue; } let q = v3(s * x, y + bob + 0.015 * sin(t * 3. + i as f32), z); fur(g, &m.at(q), v3(r, r * 0.85, r * 1.1) * puff, CLOUD * (0.93 + 0.03 * i as f32), if px > 40. { 9 } else { 6 }, if px > 40. { 6 } else { 4 }, 0.14); } } }
    if puff > 0.02 { g.glow(m.pt(v3(0., 1.2, 0.2)), 1.3 * puff, rgb(0xcfe4f4) * 0.35); }
}
