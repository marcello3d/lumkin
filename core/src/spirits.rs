//! The Mopes, the tiny friend from the mystery egg, and the sky whale.
use crate::gfx::*;
use crate::math::*;
use crate::sculpt::*;
/// Lets what is drawn next shine by itself, from 0 (daylight only) to 1. Answers the light as it was, to be put back into `g.env` afterwards.
pub(crate) fn shine(g: &mut Gfx, k: f32) -> [V3; 4] {
    let e = &mut g.env; let old = [e.sun, e.sky_amb, e.gnd_amb, e.lamp]; let own = v3(k, k, k);
    e.sun = e.sun * (1. - k); e.sky_amb = e.sky_amb * (1. - k) + own; e.gnd_amb = e.gnd_amb * (1. - k) + own; e.lamp = e.lamp * (1. - k); old
}
pub(crate) fn restore(g: &mut Gfx, l: [V3; 4]) { [g.env.sun, g.env.sky_amb, g.env.gnd_amb, g.env.lamp] = l; }

// ---- the sky whale ----
/// Snout to tail: distance along the body, height of the middle, half-width, half-height. The pet sits at the fifth row.
static HULL: [[f32; 4]; 12] = [[3.2, -0.2, 0.05, 0.05], [3.08, -0.2, 0.52, 0.36], [2.6, -0.17, 0.98, 0.72], [1.7, -0.08, 1.34, 1.08], [0.5, 0.0, 1.45, 1.23], [-0.6, 0.05, 1.24, 1.09], [-1.6, 0.05, 0.87, 0.82], [-2.5, -0.03, 0.53, 0.57], [-3.3, -0.15, 0.3, 0.37], [-3.95, -0.27, 0.17, 0.21], [-4.4, -0.36, 0.12, 0.1], [-4.5, -0.38, 0.03, 0.03]];
/// A flat fin growing along ±x: rows of distance out, height, shift forward, half its width, half its thickness.
#[inline(never)]
fn fin(g: &mut Gfx, m: &M, s: f32, near: usize, rows: &[[f32; 5]], top: V3, low: V3) {
    static ALL: [u8; 5] = [0, 1, 2, 3, 4];
    loft(g, SOFT, &ALL[..rows.len()], if near == 0 { 8 } else { 4 }, 2, &mut |i| { let [x, y, z, w, h] = rows[i]; Ring { c: m.pt(v3(x * s, y, z)), x: m.z * (-s * w), y: m.y * h, top, low } });
}
/// The sky whale. Faces +z; roughly eight units long.
#[inline(never)]
pub fn whale(g: &mut Gfx, m: M, t: f32) {
    let top = rgb(0x3e4b69); let pale = rgb(0xd4d2c6); let dark = rgb(0x323d56); let low = pale * 1.5 - top * 0.5; let (_, near) = detail(g, &m.scale(v3(3.2, 3.2, 3.2)));
    // The beat runs down the body and grows towards the tail.
    let beat = |z: f32| { let u = clamp((-0.4 - z) * 0.25, 0., 1.); sin(t * 1.6 + 0.4 - u * 1.3) * 0.75 * u * u }; let w = sin(t * 1.6) * 0.2;
    static ROWS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]; static FEW: [u8; 8] = [0, 2, 3, 4, 6, 8, 10, 11];
    loft(g, SOFT, if near < 2 { &ROWS } else { &FEW }, [12, 10, 7, 5][near], 3, &mut |i| { let [z, y, rx, ry] = HULL[i]; Ring { c: m.pt(v3(0., y + beat(z), z)), x: m.x * -rx, y: m.y * ry, top: if i > 7 { dark } else { top }, low: if i < 5 { low } else if i < 8 { low.lerp(top, (i - 4) as f32 * 0.25) } else { top } } });
    // Pleats from the chin to the chest, each along an edge of the skin so that none hangs in the air. A point of the skin: row, and angle from the keel.
    let on = |i: usize, a: f32| { let [z, y, rx, ry] = HULL[i]; v3(rx * 1.004 * sin(a), y - ry * 1.004 * cos(a), z) };
    if near < 2 { for k in -2i32..=2 { let a = k as f32 * TAU * if near == 0 { 1. / 12. } else { 0.1 }; let (q, n) = (on(3, a), v3(sin(a), -cos(a), 0.)); if m.dir(n).dot((g.eye - m.pt(q)).norm()) < 0.55 { continue; } stroke(g, &m, &[on(1, a), on(2, a), q, on(4, a), on(5, a)], 0.024, v3(n.x, n.y * 0.4, 0.3), pale * 0.5); } }
    // A long calm mouth, and a small wise eye above its corner.
    for s in [-1.0f32, 1.] { stroke(g, &m, &[v3(0., -0.25, 3.2), on(1, 1.3 * s), on(2, 1.3 * s), v3(1.22 * s, -0.42, 2.1), v3(1.29 * s, -0.42, 1.75)], 0.02, v3(s, 0., 0.5), dark * 0.8); }
    eyes(g, &m, &Eyes { at: v3(1.23, -0.12, 1.92), n: v3(1., 0.05, 0.24), r: (0.12, 0.105), white: v3(0., 0., 0.), iris: rgb(0x5a6a8a), pupil: 0.6, lid: top, open: blink(t * 0.6, 0.3) * 0.72, slant: 0.18 });
    let tail = m.at(v3(0., -0.32 + beat(-4.3), -4.2)).rx(-0.2 - 0.75 * sin(t * 1.6 - 1.2) * 0.45);
    for s in [-1.0f32, 1.0] {
        fin(g, &tail, s, near, &[[0., 0., 0.08, 0.24, 0.1], [0.42, 0.03, -0.1, 0.42, 0.08], [0.95, 0.09, -0.38, 0.32, 0.05], [1.5, 0.16, -0.82, 0.04, 0.02]], dark, top);
        let a = m.at(v3(1.12 * s, -0.55, 1.05)).rz(s * (-0.3 + w)); fin(g, &a, s, near, &[[-0.1, 0., 0., 0.34, 0.16], [0.6, 0., -0.12, 0.42, 0.11], [1.35, 0.05, -0.45, 0.32, 0.07], [2.05, 0.16, -0.95, 0.05, 0.02]], dark, top.lerp(low, 0.5));
    }
    if near < 3 { skin(g, &m.at(v3(0., beat(-2.1) - 0.09, -2.1)), SOFT, 6, 2, near, &[[0.6, 0.15, 0.1, 0.42], [0.8, 0.02, 0.06, 0.26], [1.0, -0.2, 0.01, 0.04]], &|_| (dark, dark)); }
    // Starlight along its back, in two winding rows.
    for i in 0..10 { let f = i as f32; let r = &HULL[3 + i / 2]; let n = &HULL[4 + i / 2]; let u = 0.5 * (i & 1) as f32; let [z, y, rx, ry] = [0, 1, 2, 3].map(|k| lerp(r[k], n[k], u)); let a = 0.5 * sin(f * 2.4); let q = m.pt(v3(rx * a, y + ry * (1.02 - 0.5 * a * a) + beat(z), z)); let tw = 0.55 + 0.35 * sin(t * 1.7 + f * 1.9);
        g.glow(q, 0.2, rgb(0x9cc8e8) * (0.36 * tw)); if near < 2 { g.speck(q, (0.045 * g.focal * recip((q - g.eye).dot(g.fw).max(0.5))).max(0.6 * SF), rgb(0xf0f6ff) * (0.75 + 0.25 * tw)); } }
}

// ---- the tiny friend ----
/// The round little friend from the mystery egg: a hatchling, all head and tummy, that glows.
#[inline(never)]
pub fn pal(g: &mut Gfx, m: M, t: f32) {
    let c = rgb(0x64a096); let pale = rgb(0xe4e0c4); let down = rgb(0xcfe2cc); let beat = sin(t * 16.); let (_, near) = detail(g, &m.scale(v3(0.42, 0.42, 0.42)));
    let h = m.at(v3(0., 0.012 * sin(t * 16. + 2.), 0.)).rx(0.08).rz(0.06 * sin(t * 1.9)).scale(v3(0.2, 0.2, 0.2)); let old = shine(g, 0.22);
    skin(g, &h, FURRY, 12, 3, near, &[[-0.92, -0.08, 0.05, 0.05], [-0.85, -0.07, 0.4, 0.38], [-0.64, -0.04, 0.67, 0.64], [-0.36, 0.0, 0.79, 0.76], [-0.06, 0.04, 0.82, 0.79], [0.24, 0.06, 0.78, 0.76], [0.54, 0.05, 0.62, 0.62], [0.78, 0.02, 0.36, 0.37], [0.89, -0.01, 0.05, 0.05]], &|i| if i < 4 { (c * 0.86, pale) } else if i < 6 { (c, pale.lerp(c, 0.12)) } else { (c, c) });
    for s in [-1.0f32, 1.0] {
        // A short round wing, beating.
        let w = h.at(v3(0.66 * s, -0.05, -0.12)).rz(s * (0.35 + 0.6 * beat)).ry(0.45 * s); fin(g, &w, s, near, &[[-0.1, 0., 0., 0.2, 0.1], [0.32, 0.03, -0.02, 0.36, 0.08], [0.72, 0.03, -0.1, 0.3, 0.05], [1.0, 0., -0.2, 0.04, 0.02]], c.lerp(down, 0.55), c);
        if near < 2 { ell(g, &h.at(v3(0.25 * s, -0.86, 0.2)).rx(0.35), v3(0.13, 0.09, 0.22), rgb(0xd09a5c), 5, 3, 0.); }
    }
    // A ruffled tuft, and a stub of a tail.
    if near < 3 { leaf(g, h.pt(v3(0., 0.84, 0.1)), h.pt(v3(0.12, 1.32, -0.3)), h.x, 0.15, h.z * 0.12, down, down * 0.8); }
    if near < 2 { for (x, y) in [(-0.22f32, 1.16f32), (0.4, 1.1)] { leaf(g, h.pt(v3(x * 0.3, 0.84, 0.04)), h.pt(v3(x, y, -0.3)), h.x, 0.1, h.z * 0.1, down, down * 0.8); } tube(g, &h, SOFT, 5, 2, near, &[v3(0., -0.5, -0.4), v3(0., -0.48, -0.72), v3(0., -0.34, -1.0)], &[0.36, 0.27, 0.05], 0.45, &|i| c.lerp(down, i as f32 * 0.12)); }
    eyes(g, &h, &Eyes { at: v3(0.34, 0.2, 0.755), n: v3(0.46, 0.06, 1.), r: (0.115, 0.145), white: v3(0., 0., 0.), iris: rgb(0x2e2a34), pupil: 0.6, lid: c, open: blink(t, 0.5), slant: 0. });
    if near < 3 { tube(g, &h, SOFT, 5, 3, near, &[v3(0., 0.03, 0.8), v3(0., 0.02, 0.88), v3(0., -0.05, 1.05)], &[0.05, 0.125, 0.01], 0.75, &|_| rgb(0xd89a50)); }
    restore(g, old); g.glow(m.t, 0.48, rgb(0x80d8cc) * 0.2);
}

// ---- the Mopes ----
/// The middle line of a Mope and its thickness, from the tip of the tail of mist through the body to the tip of the curl on its head: moping, sunk down and drooping, ...
static MOPING: [[f32; 4]; 18] = [[1.16, -0.66, -0.5, 0.008], [1.04, -0.64, -0.44, 0.05], [0.88, -0.7, -0.35, 0.092], [0.65, -0.81, -0.22, 0.15], [0.38, -0.83, -0.1, 0.25], [0.15, -0.65, -0.03, 0.44], [0.03, -0.36, 0.02, 0.7], [0., -0.03, 0.04, 0.83], [0., 0.28, 0.05, 0.75], [-0.01, 0.52, 0.05, 0.56], [-0.04, 0.71, 0.04, 0.36], [-0.1, 0.87, 0.03, 0.215], [-0.21, 0.985, 0.05, 0.14], [-0.35, 1.0, 0.08, 0.105], [-0.465, 0.92, 0.11, 0.08], [-0.5, 0.8, 0.13, 0.055], [-0.45, 0.715, 0.14, 0.032], [-0.375, 0.725, 0.14, 0.008]];
/// ... and cheered up, taller, with the curl sprung up.
static MERRY: [[f32; 4]; 18] = [[1.0, -0.4, -0.42, 0.008], [0.9, -0.41, -0.37, 0.05], [0.77, -0.5, -0.28, 0.088], [0.57, -0.63, -0.17, 0.14], [0.32, -0.68, -0.08, 0.24], [0.13, -0.53, -0.02, 0.43], [0.02, -0.24, 0.01, 0.68], [0., 0.07, 0.02, 0.79], [0., 0.35, 0.02, 0.73], [0., 0.57, 0.02, 0.56], [0.01, 0.74, 0.01, 0.36], [0.035, 0.88, 0.0, 0.21], [0.05, 1.0, 0.0, 0.135], [0.02, 1.09, 0.01, 0.1], [-0.06, 1.135, 0.02, 0.078], [-0.145, 1.11, 0.03, 0.058], [-0.165, 1.035, 0.035, 0.034], [-0.115, 1.0, 0.035, 0.008]];
/// A thinner wisp that parts from the tail and trails the same way.
static WISP: [[f32; 4]; 5] = [[0.02, -0.36, -0.06, 0.34], [0.32, -0.62, -0.2, 0.15], [0.55, -0.6, -0.41, 0.085], [0.74, -0.48, -0.57, 0.044], [0.9, -0.47, -0.64, 0.008]];
/// A mope: a sulky puff of evening fog with a drooping curl on top. `glad` brightens it from 0 to 1.
#[inline(never)]
pub fn mope(g: &mut Gfx, m: M, s: f32, col: V3, glad: f32, lit: f32, t: f32) {
    let k = clamp(glad, 0., 1.); let puff = 1. + 0.03 * sin(t * 3.); let m = m.scale(v3(s * puff, s * (2. - puff), s * puff)); if !g.sees(m.t, s * 1.6) { return; }
    let (_, near) = detail(g, &m.scale(v3(1.6, 1.6, 1.6)));
    let mix = |fog: u32, warm: u32, tint: f32| rgb(fog).lerp(col, tint).lerp(rgb(warm), k); let fog = mix(0x5f5d82, 0xdcae72, 0.05); let deep = mix(0x4b4a70, 0xc89468, 0.04); let pale = mix(0x8885a8, 0xf0d4a0, 0.06); let thin = mix(0xa09dba, 0xf6e4bc, 0.05);
    let old = shine(g, clamp(0.08 + lit + 0.5 * k, 0., 0.9));
    // The haze round it.
    g.glow(m.pt(v3(0., -0.1, 0.)), 1.3 * s, (rgb(0x6c6a94) * 0.22).lerp(rgb(0xffc060) * 0.34, k));
    // One skin from the tail to the curl; both ends sway.
    static ALL: [u8; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]; static FEW: [u8; 9] = [1, 3, 5, 7, 8, 10, 12, 14, 16];
    let at = |i: usize| { let (a, b) = (&MOPING[i], &MERRY[i]); let far = if i < 5 { 5 - i } else if i > 10 { i - 10 } else { 0 } as f32; v3(lerp(a[0], b[0], k) + 0.016 * far * sin(t * 1.6 - far * 0.5 + i as f32 * 0.2), lerp(a[1], b[1], k), lerp(a[2], b[2], k)) };
    loft(g, SOFT, if near < 2 { &ALL } else { &FEW }, [12, 9, 6, 5][near], 3, &mut |i| {
        let d = (at((i + 1).min(17)) - at(i.max(1) - 1)).norm(); let r = lerp(MOPING[i][3], MERRY[i][3], k); let u = i as f32;
        let (top, low) = if i < 5 { let c = fog.lerp(pale, 0.35 - 0.05 * u); (c, c) } else if i < 10 { (fog.lerp(deep, 0.35), pale) } else { let c = fog.lerp(thin.lerp(col, 0.12), (u - 9.) * 0.12); (c, c) };
        Ring { c: m.pt(at(i)), x: m.dir(v3(0., 0., -1.).cross(d)) * r, y: m.z * (-0.93 * r), top, low } });
    if near < 3 { let p = WISP.map(|q| v3(q[0] - 0.06 * k, q[1] + 0.1 * k + 0.03 * sin(t * 1.5 + q[0] * 4.) * q[0], q[2])); tube(g, &m, SOFT, 7, 2, near, &p, &WISP.map(|q| q[3]), 0.9, &|j| fog.lerp(deep, 0.3 - 0.075 * j as f32)); }
    // Mist that comes off the tail and thins out.
    for i in 0..3 { let u = t * 0.22 + i as f32 / 3.; let u = u - floor(u); g.glow(m.pt(v3(0.55 + 0.75 * u, -0.72 + 0.35 * u + 0.1 * k, -0.2 - 0.45 * u)), (0.2 + 0.25 * u) * s, fog * (0.5 * u * (1. - u))); }
    // The face. Heavy lids that slope down at the outside; wide awake once it is glad.
    let (y, z) = (lerp(0.1, 0.23, k), lerp(0.77, 0.74, k)); let happy = k > 0.5; let ink = if happy { rgb(0x8a4a3c) } else { rgb(0x35304e) };
    eyes(g, &m, &Eyes { at: v3(0.27, y, z - 0.035), n: v3(0.42, 0.14, 1.), r: (lerp(0.12, 0.115, k), lerp(0.155, 0.148, k)), white: v3(0., 0., 0.), iris: if happy { rgb(0x5a3c2c) } else { rgb(0x443c5c) }, pupil: 0.62, lid: if happy { rgb(0xa87a50) } else { fog }, open: blink(t, 0.2) * lerp(0.68, 0.86, k), slant: 0.36 * (1. - k) });
    if happy {
        stroke(g, &m, &[v3(-0.15, y - 0.2, z + 0.02), v3(-0.085, y - 0.255, z + 0.045), v3(0., y - 0.275, z + 0.055), v3(0.085, y - 0.255, z + 0.045), v3(0.15, y - 0.2, z + 0.02)], if near == 0 { 0.021 } else { 0.03 }, v3(0., 0., 1.), ink);
        if near < 2 { for x in [-1.0f32, 1.] { ell(g, &m.at(v3(0.42 * x, y - 0.17, z - 0.115)).ry(0.55 * x), v3(0.095, 0.06, 0.02), rgb(0xf0ba88), 7, 4, 0.2); } }
    } else {
        stroke(g, &m, &[v3(-0.1, y - 0.35, z + 0.02), v3(-0.055, y - 0.325, z + 0.04), v3(0., y - 0.317, z + 0.05), v3(0.055, y - 0.325, z + 0.04), v3(0.1, y - 0.35, z + 0.02)], if near == 0 { 0.016 } else { 0.024 }, v3(0., 0., 1.), ink);
        if near < 2 { for x in [-1.0f32, 1.] { stroke(g, &m, &[v3(0.14 * x, y + 0.29, z - 0.1), v3(0.26 * x, y + 0.265, z - 0.13), v3(0.37 * x, y + 0.195, z - 0.18)], 0.018, v3(0.3 * x, 0.2, 1.), deep * 0.75); } }
    }
    restore(g, old);
}
