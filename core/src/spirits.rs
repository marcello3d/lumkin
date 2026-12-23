//! The Mopes, the tiny friend from the mystery egg, and the sky whale.
use crate::gfx::*;
use crate::math::*;
use crate::models::*;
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
/// The round little friend from the mystery egg.
pub fn pal(g: &mut Gfx, m: M, t: f32) {
    let c = rgb(0x8fd8c8); ell(g, &m, v3(0.2, 0.18, 0.2), c, 7, 5, 0.15);
    for s in [-1.0f32, 1.0] { ell(g, &m.at(v3(0.2 * s, 0.08, -0.04)).rz(s * (0.5 + 0.6 * sin(t * 16.))), v3(0.16, 0.03, 0.09), rgb(0xf4fff8), 5, 3, 0.3); ell(g, &m.at(v3(0.07 * s, 0.03, 0.18)), v3(0.025, 0.04, 0.02), rgb(0x231a3a), 4, 3, 0.4); }
    g.glow(m.t, 0.5, c * 0.3);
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
