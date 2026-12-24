//! Tools for shaping characters. One smooth skin per body instead of balls and cones stuck together: skins share their corners,
//! so they look rounder and cost less. Eyes, mouths and brows lie flush on the face.
use crate::gfx::*;
use crate::math::*;
pub use crate::models::{ell, loft, shadow, Ring, FURRY};
pub const UP: V3 = v3(0., 1., 0.);
pub const SOFT: u8 = OPAQUE;

/// Pixels per unit of `m` where it stands, and the matching level of detail: 0 close by, 1 at play distance, 2 far off, 3 a mere speck.
pub fn detail(g: &Gfx, m: &M) -> (f32, usize) {
    let z = (m.t - g.eye).dot(g.fw); let px = g.focal * g.detail * m.y.len() * recip(if z < 0.5 { 0.5 } else { z });
    (px, if px > 44.0 { 0 } else if px > 19.0 { 1 } else if px > 8.0 { 2 } else { 3 })
}
/// An upright skin: rows of height, shift forward, half-width, half-depth, from the bottom up. `col` gives each row a colour for the back and one for the front,
/// which blend softly round the sides (this is how to make a pale belly). `ends`: 1 closes the first row to a point, 2 the last, 3 both; an open end must be hidden.
/// Far off, every other row is left out, so put the rows that matter at even places.
#[inline(never)]
pub fn skin(g: &mut Gfx, m: &M, mode: u8, seg: usize, ends: u8, near: usize, rows: &[[f32; 4]], col: &dyn Fn(usize) -> (V3, V3)) {
    let n = rows.len(); let mut at = [0u8; 16]; let mut k = 0;
    for i in 0..n.min(16) { if near < 2 || i & 1 == 0 || i + 1 == n { at[k] = i as u8; k += 1; } }
    loft(g, mode, &at[..k], seg.min([12, 8, 5, 4][near.min(3)]), ends, &mut |i| { let [y, z, rx, rz] = rows[i]; let (b, f) = col(i); Ring { c: m.pt(v3(0., y, z)), x: m.x * rx, y: m.z * -rz, top: b, low: f } });
}
/// A tube through the points `p` (arms, legs, tails, necks, moustaches), with a thickness and colour at each. `flat` squashes it (1 is round).
#[inline(never)]
pub fn tube(g: &mut Gfx, m: &M, mode: u8, seg: usize, ends: u8, near: usize, p: &[V3], r: &[f32], flat: f32, col: &dyn Fn(usize) -> V3) {
    static ALL: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]; let n = p.len(); let way = (p[n - 1] - p[0]).norm(); let side = if abs(way.z) < 0.75 { v3(0., 0., 1.) } else { UP };
    loft(g, mode, &ALL[..n], seg.min([8, 5, 4, 3][near.min(3)]), ends, &mut |i| {
        let d = (p[(i + 1).min(n - 1)] - p[i.max(1) - 1]).norm(); let x = d.cross(side).norm(); let c = col(i);
        Ring { c: m.pt(p[i]), x: m.dir(x) * r[i], y: m.dir(d.cross(x)) * (r[i] * flat), top: c, low: c }
    });
}
/// Part of a round shell, open below the line `edge`: hair, hoods, moss, shawls, shells, petals of a cap. `edge` gets the direction (right, forward) and
/// answers how high the rim is there, from -1 (bottom) to 1 (top). `turn` colours the rim differently by mixing towards `rim`.
#[inline(never)]
pub fn drape(g: &mut Gfx, m: &M, mode: u8, r: V3, seg: usize, rows: usize, near: usize, edge: &dyn Fn(f32, f32) -> f32, c: V3, rim: V3) {
    let seg = seg.min([12, 9, 6, 5][near.min(3)]); let rows = rows.min([5, 3, 2, 1][near.min(3)]).max(1); let circ = &CIRCLE[seg];
    let inv = v3(recip(r.x), recip(r.y), recip(r.z)); let top = m.pt(v3(0., r.y, 0.)); let crown = g.vert(top, m.y.norm(), c).uv(512, 0);
    let mut line = [0.0f32; 12]; for j in 0..seg { line[j] = edge(circ[j].0, circ[j].1); }
    let mut old = [crown; 13]; let mut row = [crown; 13];
    for i in 1..=rows {
        let f = i as f32 * recip(rows as f32);
        for j in 0..seg {
            let y = 1.0 - (1.0 - line[j]) * f * f; let q = sqrt(1.0 - y * y); let (x, z) = (circ[j].0 * q, circ[j].1 * q);
            let n = m.dir(v3(x * inv.x, y * inv.y, z * inv.z)).norm(); let base = c.lerp(rim, if i == rows { 1.0 } else { f * 0.35 });
            row[j] = g.vert(m.pt(v3(x * r.x, y * r.y, z * r.z)), n, base).uv((j * 1024 / seg) as i16, (f * 400.0) as i16);
        }
        row[seg] = row[0].uv(1024, row[0].v);
        for j in 0..seg { if i > 1 { g.tri_mode(mode, &old[j], &row[j], &row[j + 1], true); g.tri_mode(mode, &old[j], &row[j + 1], &old[j + 1], true); } else { g.tri_mode(mode, &crown, &row[j], &row[j + 1], true); } }
        old = row;
    }
}
/// A flat leaf, petal, ear or feather: from `root` to `tip`, `wide` across at a third of the way, bent towards `up` in the middle. Seen from both sides; `back` colours the far one.
pub fn leaf(g: &mut Gfx, root: V3, tip: V3, side: V3, wide: f32, up: V3, c: V3, back: V3) {
    let mid = root.lerp(tip, 0.42) + up; let n = (tip - root).cross(side).norm(); let see = n.dot(g.eye - mid) > 0.0; let (n, c) = if see { (n, c) } else { (n * -1.0, back) };
    let (a, b) = (g.vert(mid - side * wide, (n - side * 0.5).norm(), c), g.vert(mid + side * wide, (n + side * 0.5).norm(), c * 0.94)); let (r, t, k) = (g.vert(root, n, c * 0.8), g.vert(tip, n, c * 1.05), g.vert(mid - up * 0.35, n, c * 0.86));
    g.tri_mode(OPAQUE, &r, &a, &k, false); g.tri_mode(OPAQUE, &r, &k, &b, false); g.tri_mode(OPAQUE, &a, &t, &k, false); g.tri_mode(OPAQUE, &k, &t, &b, false);
}
/// A pair of eyes, given by the one on the right-hand side of the picture's owner's +x. `at` must lie on the skin and `n` point straight out of it.
/// `r` is half-width and half-height. No white by default: set `white` for people only. `open` 1 is wide, 0 shut. `slant` tips the upper lid: above 0 kind and droopy outside.
#[derive(Clone, Copy)] pub struct Eyes { pub at: V3, pub n: V3, pub r: (f32, f32), pub white: V3, pub iris: V3, pub pupil: f32, pub lid: V3, pub open: f32, pub slant: f32 }
#[inline(never)]
pub fn eyes(g: &mut Gfx, h: &M, e: &Eyes) {
    let (px, _) = detail(g, h);
    for s in [-1.0f32, 1.0] {
        let p = h.pt(v3(e.at.x * s, e.at.y, e.at.z)); let n = h.dir(v3(e.n.x * s, e.n.y, e.n.z)).norm(); let away = g.eye - p; let v = away.norm(); let turn = n.dot(v);
        if turn < 0.2 { continue; }
        // Lifted a little towards the viewer, which moves nothing on the screen but keeps the eye clear of the skin.
        let size = h.y.len(); let x = h.y.cross(n).norm() * (e.r.0 * size); let y = n.cross(x).norm() * (e.r.1 * size); let p = p + v * (0.35 * e.r.0 * size); let big = e.r.1 * px;
        let dark = e.iris * 0.32; let lit = |g: &Gfx, c: V3| g.shade(p, n, c);
        if big < 2.6 * SF {
            // Small on the screen: a dark dot with a point of light reads best. Shut, it is a short line.
            let r = (big * 1.02).max(0.85 * SF) * clamp(0.35 + 0.9 * turn, 0., 1.); if e.open < 0.35 { let c = lit(g, e.lid * 0.45); let (a, b) = (g.project(p - x, c), g.project(p + x, c)); let k = g.project(p - y * 0.35, c); g.tri_mode(OPAQUE, &a, &b, &k, false); continue; }
            let c = lit(g, if e.white.x > 0. { dark } else { dark.lerp(e.iris, 0.25) }); g.speck(p, if e.white.x > 0. { r * 0.85 } else { r }, c);
            if big > 1.55 * SF && turn > 0.45 { g.speck(p + y * 0.4 + g.rt * (-0.18 * e.r.0 * size) + v * (0.06 * size), (0.3 * r).max(0.55 * SF), rgb(0xf6f4ee)); }
            continue;
        }
        // The upper lid cuts the eye off along a slanted line; `s` keeps the slant even on both sides.
        let cut = |a: f32| (e.open * 2.0 - 1.0) * 1.02 - e.slant * a * s; const N: usize = 10;
        let oval = |g: &mut Gfx, k: f32, dy: f32, c: V3, lift: f32| {
            let q = p + v * (lift * size); let c = lit(g, c); let at = |g: &Gfx, j: usize| { let (a, b) = CIRCLE[N][j]; let (a, b) = (a * k, b * k * 0.98 + dy); let b = b.min(cut(a)); g.project(q + x * a + y * b, c) };
            let o = at(g, 0); let mut a = at(g, 1); for j in 2..N { let b = at(g, j); g.tri_mode(OPAQUE, &o, &a, &b, false); a = b; }
        };
        if e.open > 0.12 {
            if e.white.x > 0. { oval(g, 1.0, 0.0, e.white, 0.0); oval(g, 0.84, 0.0, e.iris, 0.004); oval(g, 0.84 * e.pupil, 0.02, dark * 0.5, 0.008); }
            else { oval(g, 1.0, 0.0, dark, 0.0); oval(g, 0.84, -0.04, e.iris, 0.004); oval(g, 0.84 * e.pupil, 0.0, dark * 0.5, 0.008); }
            let q = p + y * (0.36 * e.open) + g.rt * (-0.26 * e.r.0 * size) + v * (0.02 * size); g.speck(q, (0.2 * big).max(0.7 * SF), rgb(0xf8f6f0)); if big > 6.0 * SF { g.speck(p - y * 0.38 + g.rt * (0.25 * e.r.0 * size) + v * (0.02 * size), 0.1 * big, rgb(0xb8b4b0)); }
        }
        // The lid's edge: a dark line along the cut, a little past both corners.
        let c = lit(g, e.lid * 0.38); let q = p + v * (0.012 * size); let (l, m, r) = (cut(-1.0).min(0.35), cut(0.0).min(0.98), cut(1.0).min(0.35)); let w = 0.2;
        let at = |g: &Gfx, a: f32, b: f32| g.project(q + x * a + y * b, c); let half = |a: f32, b: f32| lerp(a, b, 0.5) + 0.2 * (m - lerp(l, r, 0.5)).max(0.);
        let pts = [(-1.08, l), (-0.6, half(l, m)), (0.0, m), (0.6, half(r, m)), (1.08, r)]; for k in 0..4 { let ((a, b), (c, d)) = (pts[k], pts[k + 1]); let (w0, w1) = ([0.02, w, w, w, 0.02][k], [0.02, w, w, w, 0.02][k + 1]); let (i, j, o, u) = (at(g, a, b + w0), at(g, c, d + w1), at(g, a, b - 0.03), at(g, c, d - 0.03)); g.tri_mode(OPAQUE, &i, &j, &u, false); g.tri_mode(OPAQUE, &i, &u, &o, false); }
    }
}
/// A line drawn on the skin (mouth, brow, stitch), `w` thick in the middle and thin at both ends. `n` points out of the skin; from behind it is left out.
#[inline(never)]
pub fn stroke(g: &mut Gfx, h: &M, p: &[V3], w: f32, n: V3, c: V3) {
    let (px, _) = detail(g, h); if w * px < 0.22 * SF { return; } let size = h.y.len(); let mid = h.pt(p[p.len() / 2]); let v = (g.eye - mid).norm(); if h.dir(n).norm().dot(v) < 0.1 { return; }
    let w = (w * size).max(0.5 * SF * size * recip(px)); let c = g.shade(mid, h.dir(n).norm(), c); let last = p.len() - 1; let mut old = [Sv::default(); 2];
    for i in 0..=last { let q = h.pt(p[i]) + v * (0.02 * size); let d = h.pt(p[(i + 1).min(last)]) - h.pt(p[i.max(1) - 1]); let o = d.cross(v).norm() * (w * if i == 0 || i == last { 0.35 } else { 1.0 }); let new = [g.project(q + o, c), g.project(q - o, c)];
        if i > 0 { g.tri_mode(OPAQUE, &old[0], &old[1], &new[1], false); g.tri_mode(OPAQUE, &old[0], &new[1], &new[0], false); } old = new; }
}
/// A shoe or paw: heel at `p`, pointing along +z of `m`.
pub fn foot(g: &mut Gfx, m: &M, p: V3, wide: f32, high: f32, long: f32, c: V3, near: usize) {
    tube(g, m, OPAQUE, 6, 3, near, &[p + v3(0., high * 0.55, -long * 0.32), p + v3(0., high * 0.6, -long * 0.2), p + v3(0., high * 0.5, long * 0.25), p + v3(0., high * 0.42, long * 0.58), p + v3(0., high * 0.3, long * 0.7)], &[0.01, wide * 0.8, wide, wide * 0.72, 0.01], high * 0.55 * recip(wide), &|_| c);
}
/// 1 with the eyes open, 0 at the bottom of a blink. `k` keeps characters from blinking together.
pub fn blink(t: f32, k: f32) -> f32 { let u = t * 0.27 + k * 0.37; let u = u - floor(u); if u < 0.035 { 0.0 } else { 1.0 } }
