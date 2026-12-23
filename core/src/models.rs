//! Primitive builders and the two animated characters: the Lumkin and the sky whale.
use crate::gfx::*;
use crate::math::*;

/// Ellipsoid. `glow` mixes from lit (0) to fully self-lit (1).
pub fn ell(g: &mut Gfx, m: &M, r: V3, c: V3, seg: usize, rings: usize, glow: f32) { ball(OPAQUE, g, m, r, c, seg, rings, glow, 0.0, 0) }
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
#[cfg_attr(target_arch = "xtensa", unsafe(link_section = ".rwtext"))]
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
        if (p0 - g.eye).dot(n) < 0.0 {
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
pub struct Pose { pub stage: u8, pub walk: f32, pub speed: f32, pub flap: f32, pub squash: f32, pub blink: f32, pub sleep: f32, pub happy: f32, pub chew: f32, pub look: f32, pub night: f32, pub t: f32, pub wing: V3, pub crown: bool, pub scarf: u8, pub ride: f32, pub air: f32, pub swim: f32 }

/// How far below the surface the feet hang while swimming: the back stays just clear of the water.
pub fn swim_depth(stage: u8) -> f32 { stage_scale(stage) * 1.14 * (BUILD[(stage.max(1) as usize - 1).min(2)].high + 0.06) }
pub fn stage_scale(stage: u8) -> f32 { match stage { 0 | 1 => 0.62, 2 => 0.8, _ => 0.95 } }

/// One cross-section of a lofted shape: centre, half-width and half-height vectors, colour on the back and on the belly.
#[derive(Clone, Copy)]
struct Ring { c: V3, x: V3, y: V3, top: V3, low: V3 }
/// Smooth furry skin over the cross-sections listed in `at`, asked for in order. Corners are shared, and normals follow bends and tapers.
/// `ends`: 1 closes the first ring to a point, 2 the last; an open end must be hidden inside another part.
#[inline(never)]
fn loft(g: &mut Gfx, mode: u8, at: &[u8], seg: usize, ends: u8, ring: &mut dyn FnMut(usize) -> Ring) {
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
const COAT: V3 = rgb(0x8b839e); const DUSK: V3 = rgb(0x5b546c); const PALE: V3 = rgb(0xe8decd); const INK: V3 = rgb(0x1c1722); const IRIS: V3 = rgb(0x2a1d1a);
const HAIR: u8 = TEXTURED + crate::tex::FUR;
/// How the build changes with age: body height, length and girth, head, neck, ear and tail size.
struct Build { high: f32, long: f32, girth: f32, head: f32, neck: f32, ear: f32, tail: f32 }
static BUILD: [Build; 3] = [
    Build { high: 0.42, long: 0.76, girth: 1.02, head: 1.56, neck: 0.75, ear: 0.68, tail: 0.7 },
    Build { high: 0.52, long: 0.9, girth: 0.96, head: 1.36, neck: 1.0, ear: 0.95, tail: 0.9 },
    Build { high: 0.53, long: 1.0, girth: 1.12, head: 1.3, neck: 1.1, ear: 1.05, tail: 1.05 },
];
/// Trunk from rump to nape: place along the back, rise, half-width, half-height, coat on top, paleness below.
static TRUNK: [[f32; 6]; 7] = [[-0.47, 0.03, 0.03, 0.03, 0.3, 0.3], [-0.43, 0.015, 0.115, 0.12, 0.3, 0.4], [-0.34, 0.0, 0.18, 0.19, 0.4, 0.45], [-0.19, 0.0, 0.205, 0.21, 0.5, 0.5], [-0.01, 0.02, 0.17, 0.18, 0.55, 0.7], [0.15, 0.005, 0.188, 0.212, 0.65, 0.9], [0.29, 0.025, 0.18, 0.22, 0.65, 1.0]];
/// Which cross-sections to draw close by, at play distance and far away.
static TRUNK_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10], &[0, 2, 3, 4, 6, 8, 10], &[0, 3, 6, 9]];
/// Skull from nape to nose: place, rise, half-width, half-height, paleness on top.
static SKULL: [[f32; 5]; 7] = [[-0.17, 0.0, 0.02, 0.02, 0.], [-0.12, 0.02, 0.125, 0.125, 0.], [-0.01, 0.04, 0.172, 0.155, 0.], [0.09, 0.005, 0.16, 0.14, 0.06], [0.175, -0.032, 0.095, 0.085, 0.48], [0.25, -0.05, 0.058, 0.052, 0.75], [0.283, -0.05, 0.012, 0.01, 0.75]];
static SKULL_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5, 6], &[0, 1, 2, 3, 4, 6], &[0, 2, 4, 6]];
static LIMB_AT: [&[u8]; 6] = [&[0, 2, 3, 4, 5, 6], &[0, 2, 3, 5, 6], &[0, 3, 6], &[0, 1, 2, 3, 4, 5, 6], &[0, 1, 2, 3, 5, 6], &[0, 3, 6]];
static TAIL_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4, 5], &[0, 1, 3, 4, 5], &[0, 3, 5]];
static EAR_AT: [&[u8]; 3] = [&[0, 1, 2, 3, 4], &[0, 1, 3, 4], &[0, 2, 4]];
/// Where a knee or elbow sits between two points in the side plane (up, forward). `way` picks the side it bends to.
fn knee(a: V3, b: V3, l: f32, way: f32) -> V3 {
    let d = b - a; let q = d.dot(d); let h = sqrt((l * l - q * 0.25).max(0.0)) * way; let k = h * inv_sqrt(q + 1e-6);
    (a + b) * 0.5 + v3(0., -d.z * k, d.y * k)
}
/// One jointed leg from hip or shoulder to toe. `lift` is 1 at the top of a step, `fold` tucks it under for sleep.
#[inline(never)]
fn limb(g: &mut Gfx, m: &M, hip: V3, foot: V3, lift: f32, fold: f32, hind: bool, reach: f32, thick: f32, near: usize) {
    // Paws hang and trail while they swing forward.
    let toe = v3(0., -0.75 * lift, 1.0 - 0.3 * lift); let heel = foot + v3(0., 0.05, -0.02) - toe * 0.03;
    let ank = if hind { heel + v3(0., 0.15 - 0.05 * lift - 0.1 * fold, -0.1 - 0.04 * lift + 0.03 * fold) } else { heel + v3(0., 0.07, 0.015 * lift) };
    let mid = knee(hip, ank, reach, if hind { -1.0 } else { 1.0 });
    // The haunch swells outside the flank, then narrows to the knee.
    let ham = hip.lerp(mid, 0.5) + v3(if hip.x < 0. { -0.012 } else { 0.012 }, 0.015, -0.03);
    let len = if hind { 0.07 } else { 0.045 }; let p = [hip, ham, mid, ank, heel, foot + toe * len, foot + toe * (len + 0.05) - v3(0., 0.008, 0.)];
    let r: &[(f32, f32); 7] = if hind { &HOCK } else { &ELBOW };
    loft(g, OPAQUE, LIMB_AT[near + if hind { 3 } else { 0 }], [5, 4, 3][near], 2, &mut |i| {
        let d = (p[(i + 1).min(6)] - p[i.max(1) - 1]).norm();
        let c = if i < 3 { COAT } else { DUSK.lerp(COAT, 0.35) };
        Ring { c: m.pt(p[i]), x: m.x * (r[i].0 * thick), y: m.dir(v3(0., d.z, -d.y)) * (r[i].1 * thick), top: c, low: if i < 4 { COAT.lerp(PALE, 0.25) } else { DUSK } }
    });
}
/// Half-width and half-depth of a leg from hip to toe.
static HOCK: [(f32, f32); 7] = [(0.06, 0.12), (0.092, 0.14), (0.062, 0.068), (0.04, 0.048), (0.044, 0.042), (0.06, 0.04), (0.025, 0.012)];
static ELBOW: [(f32, f32); 7] = [(0.085, 0.1), (0.08, 0.1), (0.062, 0.075), (0.044, 0.048), (0.046, 0.042), (0.06, 0.04), (0.025, 0.012)];
/// Fore or hind wing of a moth: a dusty root, a coloured band and a dark scalloped border, with veins fanning out.
/// `out` runs from root to tip, `lead` towards the leading edge; `tuck` narrows the trailing half when folded.
/// It arches away from `up`, so it never thins to a line when seen edge-on.
#[inline(never)]
fn moth(g: &mut Gfx, at: V3, out: V3, lead: V3, up: V3, shape: &[(f32, f32); 7], tuck: f32, c: V3, glow: f32, fine: bool) {
    let n = if up.dot(g.eye - at) < 0.0 { up * -1.0 } else { up };
    // Flat and thin: one light for the whole wing, some of it shining through from behind.
    let p = at + out * 0.5; let fog = g.shade(p, n, V3::default());
    let l = (g.shade(p, n, v3(1., 1., 1.)) - fog) * 0.75 + (g.shade(p, n * -1.0, v3(1., 1., 1.)) - fog) * 0.4;
    let put = |g: &Gfx, k: usize, r: f32, base: V3| { let (s, w) = shape[k]; let w = if w < 0. { w * tuck } else { w }; g.project(at + out * (s * r) + lead * (w * r) - up * (r * r * (0.16 * s * s + 0.6 * w * w)), base.mulv(l * (1.0 - 0.5 * w)).lerp(base, glow) + fog) };
    let dust = PALE.lerp(COAT, 0.8); let rim = if fine { c.lerp(DUSK, 0.75) * 0.75 } else { c.lerp(DUSK, 0.3) };
    let root = put(g, 0, 0., dust); let mut a = root; let mut b = root;
    for k in 0..7 {
        let vein = if k & 1 == 0 { 0.6 } else { 1.0 };
        let (e, f) = (put(g, k, 1.0, rim * if k & 1 == 0 { 0.8 } else { 1.0 }), if fine { put(g, k, 0.7, c.lerp(PALE, 0.3) * vein) } else { root });
        if k > 0 { if fine { g.tri::<OPAQUE>(root, a, f, false); g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(a, e, f, false); } else { g.tri::<OPAQUE>(root, b, e, false); } }
        a = f; b = e;
    }
}
static FORE: [(f32, f32); 7] = [(0.45, 0.13), (0.82, 0.16), (1.0, 0.06), (0.94, -0.16), (0.8, -0.36), (0.55, -0.42), (0.2, -0.3)];
static HIND: [(f32, f32); 7] = [(0.4, 0.2), (0.78, 0.2), (0.96, -0.02), (0.9, -0.28), (0.66, -0.46), (0.36, -0.46), (0.1, -0.24)];

/// The Lumkin: a slim, soft-furred woodland animal with long moth-feathered ears. Faces +z in its own space.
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
        let z = if hind { -0.29 } else { 0.27 } * b.long; let bend = nap * (0.08 - 1.2 * z * z); let hip = v3(0.1 * s * b.girth * (1. - 0.25 * nap) + bend, back(z) - if hind { 0.02 } else { 0.05 }, z);
        let foot = v3(0.115 * s * b.girth + bend, 0.036 + 0.15 * up, z + st + if hind { 0.03 + 0.2 * nap } else { 0.03 + 0.16 * nap });
        // In the saddle the hind legs hang either side and the front paws rest on the mane. In the air they tuck and trail.
        let seat = if hind { v3(0.27 * s, back(z) - 0.24, z + 0.1) } else { v3(0.1 * s, back(z) - 0.1, z + 0.2) };
        let leap = if hind { v3(0.11 * s, back(z) - 0.27, z - 0.24) } else { v3(0.1 * s, back(z) - 0.2, z + 0.24) };
        // Afloat, the front paws paddle in circles and the hind legs kick out behind.
        let dip = if hind { v3(0.13 * s, back(z) - 0.2 + 0.09 * sin(a), z - 0.22 + 0.1 * cos(a)) } else { v3(0.14 * s, back(z) - 0.24 + 0.1 * sin(a), z + 0.14 + 0.15 * cos(a)) };
        let foot = foot.lerp(leap, p.air).lerp(dip, sw * (1. - p.air)).lerp(seat, p.ride);
        limb(g, &m, hip, foot, up, nap, hind, b.high * if hind { 0.31 } else { 0.345 }, 0.5 + 0.5 * b.girth, near);
    }
    // Trunk and neck are one skin. The neck leads to the head; asleep, the chin sinks to the paws.
    let chest = v3(0., back(0.29) + 0.05, 0.3 * b.long);
    let nod = p.chew * (0.16 + 0.07 * sin(p.t * 16.0));
    let top = chest + v3(0., 0.2 * b.neck + 0.02 * v * sin(w - 1.6), 0.12 + 0.05 * v).lerp(v3(-0.1, -0.02, 0.2), nap) + v3(0., -0.4, 0.25) * nod;
    let dir = (top - chest).norm(); let scarf = p.scarf > 0;
    loft(g, HAIR, TRUNK_AT[near], seg, if near < 2 { 3 } else { 1 }, &mut |i| {
        if i < 7 {
            let [z, rise, rx, ry, coat, pale] = TRUNK[i]; let up = if i == 6 { (v3(0., 1., 0.) + v3(0., dir.z, -dir.y) * 0.9).norm() } else { v3(0., 1., 0.) };
            let bend = nap * (0.08 - 1.2 * z * z);
            Ring { c: m.pt(v3(bend, back(z) + rise, z * b.long)), x: m.x * (rx * fat), y: m.dir(up) * (ry * fat), top: DUSK.lerp(COAT, coat), low: COAT.lerp(PALE, pale) }
        } else {
            let t = (i - 6) as f32 * (1.0 / 3.0); let r = [0.185, 0.162, 0.145, 0.0][i - 7] * lerp(fat, 1.0, 0.3);
            let c = chest.lerp(top, t) + v3(0., -0.02, 0.05) * (t * (1. - t) * 4.0);
            Ring { c: m.pt(c), x: m.x * r, y: m.dir(v3(0., dir.z, -dir.y)) * (r * 1.12), top: DUSK.lerp(COAT, 0.7), low: PALE }
        }
    });
    if scarf { neckcloth(g, &m, chest.lerp(top, 0.55) + v3(0., -0.02, 0.045), dir, SCARF[(p.scarf as usize - 1) % 6], near, 0.3 * v + 0.08 * sin(p.t * 3.0)); }
    // Tail: each joint repeats the one before it a little later.
    let wag = 0.3 * p.happy * sin(p.t * 11.0); let mut c = v3(-0.16 * nap, back(-0.42) + 0.05, -0.4 * b.long); let mut yaw = 0.0; let mut done = 0;
    loft(g, HAIR, TAIL_AT[near], [8, 6, 4][near], 2, &mut |i| {
        let mut d = v3(0., -0.5, -1.0);
        while done <= i {
            let f = done as f32; let lag = v * 0.3 * sin(w - 0.6 - f * 0.7) + 0.05 * sin(p.t * 1.3 - f * 0.6);
            let a = [-0.4, -0.9, -0.9, -0.4, 0.1, 0.4][done] * (1. - 0.7 * v) * (1. - nap) * (1. - 0.8 * sw) + lag; yaw += wag * 0.5 + 0.06 * sin(p.t * 1.1 - f * 0.7) + nap * [1.0, 0.5, 0.5, 0.6, 0.4, 0.3][done];
            d = v3(-sin(yaw), a, -cos(yaw)).norm(); if done > 0 { c = c + d * (0.12 * b.tail); } done += 1;
        }
        let r = [0.06, 0.095, 0.125, 0.128, 0.095, 0.01][i] * (0.35 + 0.65 * b.tail); let q = v3(c.x, c.y.max(r + 0.01), c.z); let x = v3(d.z, 0., -d.x).norm();
        Ring { c: m.pt(q), x: m.dir(x) * r, y: m.dir(d.cross(x)) * r, top: DUSK.lerp(COAT, [0.5, 0.8, 1.0, 0.8, 0.2, 0.0][i]), low: COAT.lerp(PALE, [0.3, 0.4, 0.5, 0.4, 0.1, 0.0][i]) }
    });
    let h = m.at(top + dir * 0.085).ry(p.look - 0.6 * nap).rx(0.12 + pitch * -0.5 + nod * 2.2 + 0.2 * nap).scale(v3(b.head, b.head, b.head));
    skull(g, &h, near, seg); eyes(g, &h, p, near);
    for s in [-1.0f32, 1.0] { ear(g, &h, s, p, near, b.ear); if near < 2 && seg > 6 { plume(g, &h, s, p, near == 0); } }
    if p.stage >= 2 {
        let sz = if p.stage == 2 { 0.66 } else { 1.0 }; let tint = p.wing.lerp(PALE, 0.14); let gl = 0.05 + 0.35 * p.night;
        // Folded like a resting moth's, sloping over the back; they swing out to beat.
        let o = clamp(p.flap * 2.2, 0., 1.); let o = o * o * (3. - 2. * o); let idle = 0.02 + 0.03 * sin(p.t * 1.6) + 0.12 * v + 0.05 * v * sin(w * 2.0);
        let beat = 0.25 + 0.85 * sin(p.t * 26.0);
        for s in [-1.0f32, 1.0] {
            let root = m.pt(v3(0.05 * s, back(0.2) + 0.225 * fat + 0.05 * nap, 0.17 * b.long));
            let (co, si) = (cos(beat * o), sin(beat * o));
            for (i, (len, wid)) in [(0.7, 0.8), (0.95, 1.05)].iter().enumerate() {
                if i == 0 && px < 11.0 { continue; }
                let f = i as f32; let open = (v3(s * co, si, -0.55 + 0.6 * f), v3(0.2 * s, 0., 1.0));
                let shut = (v3(s * (0.32 + idle + 0.12 * f + 0.1 * nap), -0.28 + idle + 0.13 * nap, -0.9), v3(s * 0.74, -0.36, 0.33));
                let (out, lead) = (shut.0.lerp(open.0, o).norm() * (len * sz), shut.1.lerp(open.1, o).norm() * (wid * sz * (0.85 + 0.15 * o)));
                moth(g, root + m.dir(v3(0., 0.012 * f, -0.06 * (1. - f))), m.dir(out), m.dir(lead), m.dir(out.cross(lead)).norm() * -s, if i == 0 { &HIND } else { &FORE }, 0.6 + 0.4 * o, if i == 0 { tint * 0.85 } else { tint }, gl, near == 0 || near == 1 && i == 1 && seg > 6);
            }
        }
    }
    g.env.lamp = lamp;
    if p.crown { for i in 0..5 { let a = i as f32 * 1.2566 + p.t; let q = h.pt(v3(0.3 * cos(a), 0.36, 0.3 * sin(a) - 0.05)); g.glow(q, 0.12, rgb(0xffd860) * 0.7); g.dot(q, 2, rgb(0xfff3b0)); } }
}
/// Scarf: a soft roll around the neck with one end blowing back.
#[inline(never)]
fn neckcloth(g: &mut Gfx, m: &M, at: V3, dir: V3, c: V3, near: usize, blow: f32) {
    let up = v3(0., dir.z, -dir.y); let c = c.lerp(COAT, 0.2) * 0.85;
    loft(g, OPAQUE, if near < 2 { &[0, 1, 2] } else { &[1, 2] }, [8, 8, 5][near], 0, &mut |i| { let r = [0.16, 0.23, 0.155][i]; Ring { c: m.pt(at + dir * (0.075 * i as f32 - 0.075)), x: m.x * r, y: m.dir(up) * (r * 1.1), top: c, low: c * 0.85 } });
    if near < 2 { loft(g, OPAQUE, &[0, 1, 2], 4, 2, &mut |i| { let f = i as f32; Ring { c: m.pt(at + v3(0.1 + 0.03 * f, 0.02 - 0.13 * f + 0.1 * blow * f * f, 0.15 + 0.03 * f - 0.12 * blow * f)), x: m.x * (0.045 + 0.02 * f), y: m.z * 0.02, top: c, low: c } }); }
}
/// Skull and muzzle in one skin. Faces +z.
#[inline(never)]
fn skull(g: &mut Gfx, h: &M, near: usize, seg: usize) {
    loft(g, HAIR, SKULL_AT[near], seg, 3, &mut |i| { let [z, y, rx, ry, pale] = SKULL[i]; Ring { c: h.pt(v3(0., y, z)), x: h.x * rx, y: h.y * ry, top: DUSK.lerp(COAT, [0.8, 0.8, 0.6, 0.45, 0.6, 0.8, 0.8][i]).lerp(PALE, pale), low: PALE } });
}
/// Nose and eyes. Kept apart from the skins so that neither adds to the other's stack.
#[inline(never)]
fn eyes(g: &mut Gfx, h: &M, p: &Pose, near: usize) {
    ell(g, &h.at(v3(0., -0.031, 0.277)), v3(0.024, 0.019, 0.018), INK, 5, 3, 0.0);
    // The young have bigger eyes for their size.
    let shut = clamp(p.blink + p.sleep, 0., 1.); let big = [1.0, 1.32, 1.24, 1.18][p.stage.min(3) as usize];
    let disc = 0.034 * big * g.focal * h.y.len() < 4.0 * (h.t - g.eye).dot(g.fw);
    for s in [-1.0f32, 1.0] {
        let e = h.at(v3(0.114 * s, 0.035, 0.128)).ry(0.85 * s);
        if !disc || shut > 0.5 { ell(g, &e, v3(0.033 * big, 0.04 * big * (1. - shut * 0.85) * (1. - 0.3 * clamp(p.happy, 0., 1.)), 0.018), IRIS.lerp(DUSK, shut * 0.6), 7, 5, 0.0); }
        if shut <= 0.5 { gaze(g, &e, big, near, disc); }
    }
}
/// The light in an open eye, and at play distance the eye itself: there a plain dark disc reads better than a tiny shape.
#[inline(never)]
fn gaze(g: &mut Gfx, e: &M, big: f32, near: usize, disc: bool) {
    let away = g.eye - e.t; let v = away.norm(); let turn = e.z.norm().dot(v); if turn < 0.05 { return; }
    let size = e.y.len(); let px = g.focal * size * recip((-away.dot(g.fw)).max(0.5)); let r = (0.034 * big * px).max(1.4);
    // It narrows as it turns out of sight.
    if disc { let c = g.shade(e.t, v, IRIS); g.speck(e.t + v * (0.05 * size), r * clamp(0.4 + 0.9 * turn, 0., 1.), c); }
    // One small highlight, always on the side you look from.
    if near < 2 && turn > 0.35 {
        let q = e.t + e.y * (0.35 * r * recip(px)) + v * (0.055 * size); let r = 0.0085 * px;
        if r > 0.75 { g.speck(q, r, rgb(0xe6e8ee)); } else { g.dot(q, 1, rgb(0xe6e8ee)); }
    }
}
/// One long ear (`s` is its side): dark fur behind, pale and barred like a moth's feeler inside.
#[inline(never)]
fn ear(g: &mut Gfx, h: &M, s: f32, p: &Pose, near: usize, size: f32) {
    // Ears trail behind each bound and droop in sleep.
    let trail = p.speed * (0.3 + 0.22 * sin(p.walk - 1.4)) + 0.04 * sin(p.t * 1.7 + s) + 0.35 * p.flap + 1.5 * p.sleep;
    let side = 0.38 + 0.3 * p.sleep + 0.04 * sin(p.t * 2.3 - s);
    let mut c = v3(0.08 * s, 0.12, -0.05); let mut done = 0;
    loft(g, HAIR, EAR_AT[near], [5, 4, 3][near], 2, &mut |i| {
        let mut d = v3(0., 1., 0.);
        while done <= i { let f = done as f32; d = v3(s * (side + 0.06 * f * f), 1.0 - 0.8 * p.sleep, -trail - 0.1 * f).norm(); if done > 0 { c = c + d * (0.108 * size); } done += 1; }
        let r = [0.045, 0.078, 0.085, 0.056, 0.01][i] * (0.55 + 0.45 * size); let x = v3(d.y, -d.x, 0.).norm(); let b = d.cross(x);
        Ring { c: h.pt(c), x: h.dir(x) * r, y: h.dir(b) * (0.028 - 0.004 * i as f32), top: DUSK.lerp(COAT, [0.9, 0.8, 0.7, 0.4, 0.1][i]), low: if i & 1 == 0 { rgb(0xa88890) } else { rgb(0xc4a8a4) } }
    });
}
/// A moth's feathered antenna: a thin curved quill with a toothed edge, faintly alight after dark.
#[inline(never)]
fn plume(g: &mut Gfx, h: &M, s: f32, p: &Pose, fine: bool) {
    let sway = 0.05 * sin(p.t * 2.1 + s) - 0.25 * p.speed - 0.3 * p.sleep; let c = DUSK.lerp(PALE, 0.08); let at = h.pt(v3(0.035 * s, 0.17, 0.05));
    let l = g.shade(at, h.y.norm(), c).lerp(p.wing, 0.4 * p.night); let n = if fine { 7 } else { 2 };
    let mut a = g.project(at, l); let mut b = a;
    for i in 1..=n {
        let f = i as f32 * recip(n as f32); let q = v3(s * (0.035 + 0.02 * f + 0.16 * f * f), 0.16 + 0.27 * f - 0.08 * f * f, 0.05 + (0.12 + sway) * f);
        let wide = if i == n { 0.0 } else if i & 1 == 1 { 0.02 } else { 0.007 } * (1.1 - 0.5 * f);
        let e = g.project(h.pt(q + v3(-0.9 * wide, 0.4 * wide * s, 0.)), l * 0.85); let d = g.project(h.pt(q + v3(0.9 * wide, -0.4 * wide * s, 0.)), l);
        g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(b, e, d, false); a = e; b = d;
        if i == n && p.night > 0.05 { g.glow(h.pt(q), 0.1, p.wing * (0.35 * p.night)); }
    }
}
pub fn egg(g: &mut Gfx, p: V3, warm: f32, t: f32) {
    let w = sin(t * 14.0) * 0.12 * warm * if sin(t * 2.0) > 0.2 { 1.0 } else { 0.2 };
    let m = M::trans(p).rz(w);
    ell(g, &m.at(v3(0., 0.52, 0.)), v3(0.42, 0.55, 0.42), rgb(0xe9ddff).lerp(rgb(0xffe6b0), warm), 11, 8, 0.1 + 0.4 * warm);
    for i in 0..7 { let a = i as f32 * 0.9; let y = 0.28 + 0.09 * i as f32; let r = 0.42 * sqrt(1.0 - ((y - 0.52) / 0.55) * ((y - 0.52) / 0.55)); ell(g, &m.at(v3(r * cos(a), y, r * sin(a))), v3(0.07, 0.07, 0.07), rgb(0x8f7bd8), 5, 3, 0.2); }
    g.glow(p + v3(0., 0.5, 0.), 1.5, rgb(0xffc070) * (0.55 * warm));
}
/// The sky whale. Faces +z; roughly eight units long.
pub fn whale(g: &mut Gfx, m: M, t: f32) {
    let top = rgb(0x4c6680); let belly = rgb(0xc4cdd4); let fin = rgb(0x42596f);
    ell(g, &m, v3(1.5, 1.25, 3.0), top, 12, 8, 0.05);
    ell(g, &m.at(v3(0., -0.3, 0.35)), v3(1.32, 1.05, 2.7), belly, 11, 7, 0.08);
    let w = sin(t * 1.6) * 0.28;
    let a = m.at(v3(0., 0.1, -2.4)).rx(-w * 0.5);
    ell(g, &a.at(v3(0., 0., -0.9)), v3(0.75, 0.6, 1.5), top, 9, 5, 0.05);
    let b = a.at(v3(0., 0., -2.1)).rx(-w);
    for s in [-1.0f32, 1.0] {
        ell(g, &b.at(v3(0.65 * s, 0., -0.35)).ry(0.5 * s), v3(0.85, 0.12, 0.42), fin, 7, 4, 0.05);
        ell(g, &m.at(v3(1.35 * s, -0.45, 0.8)).rz(s * (-0.35 + w)).at(v3(0.9 * s, 0., -0.3)).ry(0.4 * s), v3(1.2, 0.14, 0.5), fin, 7, 4, 0.05);
        ell(g, &m.at(v3(1.18 * s, 0.05, 1.9)), v3(0.12, 0.15, 0.15), rgb(0x1a1c38), 6, 4, 0.5);
    }
    for i in 0..9 { let f = i as f32; let q = m.pt(v3(0.5 * sin(f * 2.4), 1.16 - 0.05 * f, 1.4 - f * 0.45)); g.glow(q, 0.35, rgb(0xaee6ff) * (0.4 + 0.3 * sin(t * 2. + f))); }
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
    [0.95, 0.050, 0.255, 0.27, 0.29, 0.00, 0.0], [0.95, 0.280, 0.240, 0.33, 0.32, 0.05, 0.0], [0.98, 0.440, 0.205, 0.33, 0.28, 0.25, 0.0], [1.11, 0.545, 0.160, 0.22, 0.23, 0.70, 0.2],
    [1.265, 0.655, 0.122, 0.19, 0.19, 0.92, 0.6], [1.435, 0.770, 0.094, 0.165, 0.135, 0.92, 0.9], [1.565, 0.855, 0.080, 0.11, 0.10, 0.75, 1.0]];
/// The head from poll to lips: distance along the face, height, half width, reach up, reach down.
static HEAD: [[f32; 5]; 7] = [
    [-0.045, -0.02, 0.055, 0.05, 0.06], [0.03, -0.02, 0.092, 0.085, 0.15], [0.14, -0.015, 0.100, 0.085, 0.155], [0.27, -0.02, 0.068, 0.066, 0.095],
    [0.38, -0.03, 0.055, 0.052, 0.066], [0.455, -0.035, 0.062, 0.055, 0.068], [0.51, -0.045, 0.044, 0.036, 0.045]];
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
    let (a, b, p, q, tip) = (g.project(a, c0), g.project(b, c0), g.project(p, c1 * 0.9), g.project(q, c1 * 1.05), g.project(tip, c2));
    g.tri_mode(OPAQUE, &a, &b, &q, false); g.tri_mode(OPAQUE, &a, &q, &p, false); g.tri_mode(OPAQUE, &p, &q, &tip, false);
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
const CLOUD: V3 = rgb(0xafbac7); const ROOTS: V3 = rgb(0x8090a5); const HOOF: V3 = rgb(0x2b2c31);
/// How Gale stands or moves this frame. `rest` is 1 when standing; `trot` and `run` rise with speed.
struct Colt { m: M, b: M, walk: f32, speed: f32, t: f32, air: bool, rest: f32, trot: f32, run: f32, graze: f32, side: f32, px: f32, lod: usize, tiny: bool, fur: u8 }
impl Colt {
    /// The eye, nostril and ear on side `s` of the head `h`.
    #[inline(never)]
    fn face(&self, g: &mut Gfx, h: &M, s: f32) {
        let (t, px, lod) = (self.t, self.px, self.lod); let lid = if sin(t * 1.1) + sin(t * 2.7) > 1.93 { BACK } else { rgb(0x17131a) };
        let e = h.at(v3(0.090 * s, 0.018, 0.135));
        if (g.eye - e.t).dot(h.x * s + h.z * 0.35) > 0. {
            if lod == 0 {
                let v = |g: &Gfx, j: usize| { let (c, d) = CIRCLE[6][j]; g.project(e.pt(v3(0.016 * s, 0.025 * d, 0.034 * c)), lid) }; let a = v(g, 0); let mut p = v(g, 1);
                for j in 2..6 { let q = v(g, j); g.tri_mode(OPAQUE, &a, &p, &q, false); p = q; }
                if lid.x < 30. { g.speck(e.pt(v3(0.02 * s, 0.01, 0.010)), 0.005 * px, rgb(0xf4f6fa)); }
            } else { g.speck(e.t, (0.026 * px).max(0.75), if self.tiny { lid.lerp(SLATE, 0.5) } else { lid }); }
        }
        if lod == 0 { let q = h.pt(v3(0.054 * s, -0.012, 0.475)); if (g.eye - q).dot(h.x * s + h.z) > 0. { g.speck(q, 0.014 * px, rgb(0x15161b)); } }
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
        let (m, t, speed) = (&self.m, self.t, self.speed); let wind = speed * speed; let n = [6, 4, 3, if self.tiny { 1 } else { 2 }][self.lod]; let step = 3.0 * recip(n as f32);
        let at = |f: f32| { let f = clamp(f, 0., 2.99); let k = f as usize; let f = f - k as f32; let (a, b) = (&crest[k], &crest[k + 1]); (a.0.lerp(b.0, f), a.1.lerp(b.1, f), lerp(a.2, b.2, f)) };
        for i in 0..n * 2 {
            let s = if i & 1 == 0 { 1.0 } else { -1.0 }; if self.side * s < -0.55 { continue; }
            let f = (i / 2) as f32 * step + if s > 0. { 0.0 } else { step * 0.4 }; let ((p, up, wide), w) = (at(f - step * 0.35), sin(t * 2.1 - i as f32 * 0.7) * 0.03); let q = at(f + step * 1.15).0;
            let long = (0.33 + 0.10 * hash(i as u32 + 3)) * (0.6 + 0.35 * f).min(1.0); let fall = m.z * (-0.10 - 0.90 * wind) + m.y * (-1.0 + 0.77 * wind + w * 3.);
            let c = p.lerp(q, 0.5) + up * 0.05 + m.x * (s * (wide * 0.9 + 0.06) + w * 0.5) + fall * (long * 0.5); let half = (q - p) * 0.46;
            let tip = c + fall * (long * 0.65) + m.x * (s * (wide * 0.3 + 0.03) * (1.0 - 1.7 * self.graze) + w); let lift = up * 0.015 + m.x * (s * 0.02);
            lock(g, p + lift, q + lift, c - half, c + half, tip, m.x * s + m.y * 0.5, ROOTS, CLOUD * (0.84 + 0.2 * hash(i as u32 * 5 + 1)));
        }
        if self.lod > 1 { return; }
        // Forelock, falling between the ears.
        let c = h.pt(v3(0.01, 0.105 + 0.03 * speed, 0.06 - 0.08 * speed)); let k = h.x * 0.04;
        lock(g, h.pt(v3(-0.045, 0.05, -0.04)), h.pt(v3(0.045, 0.05, -0.04)), c - k, c + k, h.pt(v3(0.02 + 0.01 * sin(t * 2.), 0.085 + 0.05 * speed, 0.20 - 0.24 * speed)), h.y, ROOTS, CLOUD);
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
                lock(g, p + up * 0.07, p - up * 0.07, o + up * 0.05, o - up * 0.05, p + d * (0.40 + 0.05 * s) + m.x * (0.07 * s) + m.z * -0.05, m.x * s + m.y * 0.3, c * 0.8, CLOUD * 0.84);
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
    let h = tipped(&neck, v3(0., 0.538, 0.42), 0.86 - 0.12 * run - c.graze * 0.95 + 0.04 * sin(t * 0.9));
    l.start([6, 5, 4, 4][lod], c.fur, 0.0, false);
    for (i, r) in HEAD.iter().enumerate() {
        if HEAD_LOD[lod] >> i & 1 == 0 { continue; }
        // The muzzle is dark.
        let k = smooth(2.5, 5.0, i as f32);
        l.ring(g, h.pt(v3(0., r[1], r[0])), h.x * r[2], h.y * r[3], r[4] * recip(r[3]), (SLATE.lerp(POINTS, k), SLATE.lerp(POINTS, k * 0.8), BELLY.lerp(POINTS, k)));
    }
    l.cap(g);
    c.face(g, &h, -1.0); c.face(g, &h, 1.0);
    for i in 0..4 { c.leg(g, &mut l, i); }
    c.mane(g, &h, &crest); c.tail(g, &mut l, pitch);
}
/// The Keeper: a kid in a yellow raincoat who minds the lamp tower.
pub fn keeper(g: &mut Gfx, m: M, t: f32, wave: f32, night: f32) {
    let coat = rgb(0xc9a03c); let boot = rgb(0x39425a); let skin = rgb(0xc98d62); let hair = rgb(0x4a2c22);
    for s in [-1.0f32, 1.0] { ell(g, &m.at(v3(0.13 * s, 0.1, 0.03)), v3(0.11, 0.12, 0.16), boot, 6, 4, 0.0); }
    let b = m.at(v3(0., 0.2 + 0.012 * sin(t * 2.), 0.));
    cone(g, &b, 0.34, 0.17, 0.62, 8, coat, 0.0);
    for s in [-1.0f32, 1.0] {
        let up = if s > 0. { wave * (2.3 + 0.35 * sin(t * 9.)) } else { 0. };
        let a = b.at(v3(0.2 * s, 0.52, 0.)).rz(s * (0.5 + up));
        ell(g, &a.at(v3(0., -0.2, 0.)), v3(0.08, 0.22, 0.09), coat, 6, 4, 0.0);
        ell(g, &a.at(v3(0., -0.42, 0.)), v3(0.07, 0.07, 0.07), skin, 5, 3, 0.0);
    }
    let h = b.at(v3(0., 0.84, 0.));
    ell(g, &h.at(v3(0., 0.03, -0.06)), v3(0.31, 0.31, 0.28), coat, 9, 6, 0.0);
    ell(g, &h.at(v3(0., -0.01, 0.07)), v3(0.25, 0.25, 0.22), skin, 9, 6, 0.0);
    for x in [-0.12f32, 0., 0.12] { ell(g, &h.at(v3(x, 0.17, 0.2)), v3(0.09, 0.07, 0.07), hair, 5, 3, 0.0); }
    for s in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.095 * s, 0., 0.27)), v3(0.032, 0.05, 0.025), rgb(0x231a3a), 5, 4, 0.5); }
    let p = b.at(v3(0., 0.42, -0.32));
    ell(g, &p, v3(0.15, 0.19, 0.12), rgb(0xffdf8a), 6, 4, 0.4 + 0.6 * night);
    g.glow(p.t, 0.6, rgb(0xffc060) * (0.2 + 0.5 * night));
}
pub fn bell(g: &mut Gfx, p: V3, t: f32) {
    let m = M::trans(p).rz(0.25 * sin(t * 4.)).ry(t);
    cone(g, &m.at(v3(0., -0.12, 0.)), 0.16, 0.07, 0.22, 6, rgb(0xffcb45), 0.35);
    ell(g, &m.at(v3(0., -0.14, 0.)), v3(0.05, 0.05, 0.05), rgb(0xb5772a), 4, 3, 0.2);
}

/// Someone who lives on the island. `hat`: 0 a bun, 1 a wide straw hat, 2 a flat cap.
pub fn person(g: &mut Gfx, m: M, t: f32, wave: f32, coat: V3, hair: V3, skin: V3, hat: u8) {
    if !g.sees(m.t + v3(0., 0.7, 0.), 1.1) { return; }
    let b = m.at(v3(0., 0.05 + 0.012 * sin(t * 2.), 0.)); cone(g, &b, 0.32, 0.15, 0.86, 7, coat, 0.0);
    for s in [-1.0f32, 1.0] {
        let up = if s > 0. { wave * (2.3 + 0.35 * sin(t * 8.)) } else { 0. }; let a = b.at(v3(0.18 * s, 0.76, 0.)).rz(s * (0.45 + up));
        ell(g, &a.at(v3(0., -0.2, 0.)), v3(0.07, 0.22, 0.08), coat * 0.9, 5, 3, 0.0); ell(g, &a.at(v3(0., -0.42, 0.)), v3(0.06, 0.06, 0.06), skin, 5, 3, 0.0);
    }
    let h = b.at(v3(0., 1.06, 0.)); ell(g, &h, v3(0.23, 0.25, 0.22), skin, 8, 5, 0.0); ell(g, &h.at(v3(0., 0.08, -0.06)), v3(0.26, 0.24, 0.23), hair, 8, 5, 0.0);
    for s in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.085 * s, 0., 0.2)), v3(0.03, 0.045, 0.025), rgb(0x231a3a), 5, 3, 0.4); }
    match hat { 0 => ell(g, &h.at(v3(0., 0.32, -0.08)), v3(0.12, 0.11, 0.12), hair, 6, 4, 0.0), 1 => { cone(g, &h.at(v3(0., 0.16, 0.)), 0.44, 0.2, 0.08, 9, rgb(0xd8b868), 0.0); cone(g, &h.at(v3(0., 0.22, 0.)), 0.21, 0.16, 0.16, 7, rgb(0xc8a452), 0.0); } _ => ell(g, &h.at(v3(0., 0.2, 0.05)), v3(0.27, 0.08, 0.3), coat * 0.7, 7, 4, 0.0) }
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
/// The round little friend from the mystery egg.
pub fn pal(g: &mut Gfx, m: M, t: f32) {
    let c = rgb(0x8fd8c8); ell(g, &m, v3(0.2, 0.18, 0.2), c, 7, 5, 0.15);
    for s in [-1.0f32, 1.0] { ell(g, &m.at(v3(0.2 * s, 0.08, -0.04)).rz(s * (0.5 + 0.6 * sin(t * 16.))), v3(0.16, 0.03, 0.09), rgb(0xf4fff8), 5, 3, 0.3); ell(g, &m.at(v3(0.07 * s, 0.03, 0.18)), v3(0.025, 0.04, 0.02), rgb(0x231a3a), 4, 3, 0.4); }
    g.glow(m.t, 0.5, c * 0.3);
}
pub fn hole(g: &mut Gfx, m: M) {
    if !g.sees(m.t, 1.) { return; }
    ell(g, &m.at(v3(0., 0.07, 0.)), v3(0.62, 0.05, 0.62), rgb(0x120c0a), 9, 3, 0.9);
    for k in 0..7 { let a = k as f32 * 0.8976; ell(g, &m.at(v3(0.68 * cos(a), 0.06, 0.68 * sin(a))), v3(0.19, 0.12, 0.19), rgb(0x86705a), 5, 3, 0.0); }
}

/// A mope: a sulky puff of fog with a drooping curl on top. `glad` brightens it from 0 to 1.
pub fn mope(g: &mut Gfx, m: M, s: f32, col: V3, glad: f32, lit: f32, t: f32) {
    let k = clamp(glad, 0., 1.); let body = rgb(0x5c5674).lerp(col, 0.38).lerp(rgb(0xffe6a8), k * 0.85); let puff = 1. + 0.05 * sin(t * 3.); let m = m.scale(v3(s * puff, s * (2. - puff), s * puff));
    ell(g, &m, v3(0.92, 0.8, 0.82), body, 10, 7, 0.12 + lit + 0.4 * k);
    for i in 0..5 { let a = i as f32 * 1.2566 + 0.4; let b = 0.08 * sin(t * 2.6 + i as f32 * 1.9); ell(g, &m.at(v3(0.62 * cos(a), -0.5 + b, 0.55 * sin(a))), v3(0.42, 0.34, 0.4), body * 0.86, 7, 5, 0.1 + lit + 0.4 * k); }
    // The curl hangs over its brow, and springs up when it cheers up.
    let lift = 0.25 + 0.5 * k; for i in 0..3 { let u = i as f32; ell(g, &m.at(v3(0.1 * sin(t * 2. + u), 0.78 + (0.2 + 0.1 * lift) * u - 0.12 * u * u * (1. - k), 0.16 + 0.24 * u)), v3(0.2, 0.17, 0.2) * (1. - 0.2 * u), body.lerp(col, 0.5), 6, 4, 0.25 + lit); }
    for x in [-0.33f32, 0.33] {
        ell(g, &m.at(v3(x, 0.14, 0.72)), v3(0.17, 0.21, 0.12), rgb(0xfff6e0), 7, 5, 0.7); ell(g, &m.at(v3(x * 0.92, 0.1 + 0.06 * k, 0.83)), v3(0.08, 0.12, 0.05), rgb(0x241a38), 6, 4, 0.);
        // Heavy eyelids, sloping down at the outside.
        if k < 0.5 { ell(g, &m.at(v3(x, 0.32, 0.76)).rz(-x * 1.5), v3(0.23, 0.09, 0.13), body * 0.7, 6, 4, lit); }
    }
    ell(g, &m.at(v3(0., -0.22 - 0.02 * k, 0.79)), v3(0.1 + 0.1 * k, 0.045 + 0.05 * k, 0.05), rgb(0x3a2440), 6, 4, 0.);
}
