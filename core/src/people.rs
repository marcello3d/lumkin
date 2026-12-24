//! The people of the old isle: the Keeper, Miss Fern, Mr Moss, Pip and the pupils.
use crate::gfx::*;
use crate::math::*;
use crate::sculpt::*;
/// Which way someone is dressed.
#[derive(Clone, Copy, PartialEq)] enum Wear { Keeper, Fern, Moss, Pip, Boy, Girl }
/// Chin to crown: height, shift forward, half-width, half-depth. The middle of the head is at 0.
static HEAD: [[f32; 4]; 9] = [[-0.198, 0.045, 0.02, 0.02], [-0.186, 0.038, 0.082, 0.08], [-0.135, 0.026, 0.13, 0.128], [-0.07, 0.018, 0.157, 0.152], [0.0, 0.01, 0.164, 0.16], [0.07, 0.0, 0.163, 0.165], [0.13, -0.008, 0.138, 0.145], [0.178, -0.012, 0.085, 0.09], [0.192, -0.012, 0.02, 0.02]];
/// A face with nose, ears, brows, eyes and mouth. `glad` lifts the corners of the mouth.
#[inline(never)]
fn face(g: &mut Gfx, h: &M, skin_c: V3, hair: V3, near: usize, k: Wear, t: f32, glad: f32) {
    skin(g, h, SOFT, 10, 3, near, &HEAD, &|i| (skin_c * 0.94, if i == 3 || i == 4 { skin_c.lerp(rgb(0xd87860), 0.12) } else { skin_c }));
    if near < 3 { for s in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.162 * s, -0.025, -0.005)), v3(0.022, 0.042, 0.032), skin_c * 0.9, 5, 3, 0.0); } }
    if near < 2 { tube(g, h, SOFT, 5, 3, near, &[v3(0., 0.03, 0.155), v3(0., -0.02, 0.178), v3(0., -0.05, 0.186), v3(0., -0.068, 0.158)], &[0.004, 0.017, 0.026, 0.005], 0.8, &|_| skin_c * 1.02); }
    let young = matches!(k, Wear::Keeper | Wear::Boy | Wear::Girl); let old = k == Wear::Moss; let big = if young { 1.2 } else { 1.0 };
    eyes(g, h, &Eyes { at: v3(0.07, 0.008, 0.156), n: v3(0.34, 0., 1.), r: (0.031 * big, 0.033 * big), white: rgb(0xf0e8dc), iris: match k { Wear::Fern => rgb(0x5a3c22), Wear::Moss => rgb(0x5a7488), Wear::Pip => rgb(0x4a6a3a), _ => rgb(0x5a4030) }, pupil: 0.55, lid: skin_c, open: blink(t, k as u8 as f32) * if old { 0.72 } else { 0.8 }, slant: if old { 0.25 } else { 0.08 } });
    if near == 0 { for s in [-1.0f32, 1.0] { stroke(g, h, &[v3(0.036 * s, 0.066, 0.167), v3(0.056 * s, 0.074 + 0.006 * glad, 0.163), v3(0.078 * s, 0.077 + 0.008 * glad, 0.155), v3(0.098 * s, 0.072 + 0.005 * glad, 0.144), v3(0.115 * s, 0.062, 0.13)], if old { 0.012 } else { 0.0065 }, v3(0.3 * s, 0., 1.), hair.lerp(skin_c, 0.18) * 0.9); } }
    if !old { let u = 0.008 + 0.012 * glad; stroke(g, h, &[v3(-0.042, -0.108 + u, 0.147), v3(-0.015, -0.116 - 0.3 * u, 0.157), v3(0.015, -0.116 - 0.3 * u, 0.157), v3(0.042, -0.108 + u, 0.147)], 0.007, v3(0., 0., 1.), skin_c.lerp(rgb(0x7a2c28), 0.65)); }
}
/// One arm from the shoulder over the elbow to a mitten of a hand.
#[inline(never)]
fn arm(g: &mut Gfx, m: &M, p: [V3; 3], r: f32, cloth: V3, cuff: V3, skin_c: V3, near: usize) {
    let d = (p[2] - p[1]).norm(); let q = p[2] + d * 0.05;
    let top = p[0] + (p[0] - p[1]).norm() * (r * 0.8) - v3(p[0].x * 0.12, 0., 0.); tube(g, m, SOFT, 7, 1, near, &[top, p[0] + (top - p[0]) * 0.45, p[0], p[0].lerp(p[1], 0.55), p[1], p[1].lerp(p[2], 0.6), p[2]], &[0.01, r * 0.72, r * 0.98, r * 0.9, r * 0.8, r * 0.74, r * 0.9], 1.0, &|i| if i == 6 { cuff } else { cloth });
    tube(g, m, SOFT, 6, 3, near, &[p[2] - d * 0.02, p[2] + d * 0.012, q, q + d * 0.04], &[0.01, r * 0.66, r * 0.8, 0.014], 0.75, &|_| skin_c);
}
/// Everyone who walks on two feet here. `wave` raises the left hand, on the picture's right.
#[inline(never)]
fn human(g: &mut Gfx, m: M, t: f32, wave: f32, night: f32, k: Wear, coat: V3, hair: V3, skin_c: V3) {
    if !g.sees(m.t + v3(0., 0.7, 0.), 1.1) { return; }
    let (_, near) = detail(g, &m); let br = sin(t * 2.0); let m = m.at(v3(0.008 * sin(t * 0.7), 0., 0.)); let child = k == Wear::Keeper;
    // Far away a coat, a head and a hat are all there is to see.
    let hip = if child { 0.36 } else { 0.44 }; let neck = if child { 0.78 } else { 0.88 } + 0.004 * br;
    // Legs and shoes.
    let (leg, boot) = match k { Wear::Keeper => (rgb(0x4a5670), rgb(0x9a4038)), Wear::Moss => (rgb(0x5c5348), rgb(0x4a382c)), Wear::Pip | Wear::Boy => (rgb(0x5a5a64), rgb(0x4a3428)), _ => (rgb(0x6a5040), rgb(0x5a3a2c)) };
    if near < 3 { for s in [-1.0f32, 1.0] {
        let x = 0.078 * s; if !matches!(k, Wear::Fern | Wear::Girl) || near < 2 { tube(g, &m, SOFT, 6, 0, near, &[v3(x * 0.9, hip, 0.), v3(x, hip * 0.55, 0.02), v3(x, 0.13, -0.005), v3(x, 0.05, -0.005)], &[0.085, 0.066, if child { 0.068 } else { 0.05 }, 0.052], 1.0, &|i| if child && i > 1 { boot } else { leg }); }
        foot(g, &m.at(v3(x, 0., 0.0)).ry(0.22 * s), v3(0., 0., 0.02), 0.06, 0.1, 0.17, boot, near);
    } }
    // The coat, dress or shirt: hem, waist, chest, shoulders.
    let dark = coat * 0.78; let sway = 0.006 * sin(t * 0.9);
    match k {
        Wear::Keeper => skin(g, &m, SOFT, 12, 0, near, &[[0.215, 0.005, 0.258, 0.232], [0.235, 0.005, 0.262, 0.236], [0.42, 0.0, 0.205, 0.185], [0.60, 0.0, 0.168, 0.15], [0.70, 0.0, 0.158, 0.13], [0.775, 0.0, 0.105, 0.09], [0.82, 0.01, 0.075, 0.07]], &|i| if i == 0 { (dark, dark) } else { (coat * 0.95, coat) }),
        Wear::Fern | Wear::Girl => skin(g, &m, SOFT, 12, 0, near, &[[0.10, 0.0, 0.232 + sway, 0.205], [0.135, 0.0, 0.232 + sway, 0.206], [0.33, 0.0, 0.178, 0.16], [0.55, 0.005, 0.118, 0.103], [0.70, 0.018, 0.142, 0.122], [0.79, 0.005, 0.14, 0.098], [0.86, 0.0, 0.075, 0.066]], &|i| if i == 0 { (dark, dark) } else if i == 3 { (dark, dark) } else { (coat, coat * 1.04) }),
        Wear::Moss => skin(g, &m, SOFT, 12, 0, near, &[[0.17, -0.01, 0.205, 0.195], [0.20, -0.01, 0.206, 0.196], [0.42, 0.01, 0.182, 0.185], [0.58, 0.02, 0.172, 0.178], [0.72, 0.01, 0.168, 0.145], [0.80, 0.0, 0.155, 0.115], [0.87, 0.02, 0.08, 0.075]], &|i| if i == 0 { (dark, dark) } else { (coat, coat) }),
        _ => skin(g, &m, SOFT, 12, 0, near, &[[0.36, 0.0, 0.178, 0.158], [0.39, 0.0, 0.18, 0.16], [0.50, 0.012, 0.162, 0.155], [0.62, 0.012, 0.165, 0.148], [0.74, 0.0, 0.17, 0.125], [0.81, 0.0, 0.14, 0.10], [0.87, 0.0, 0.075, 0.066]], &|i| if i == 0 { (dark, dark) } else { (coat, coat) }),
    }
    // Neck, or a scarf round it.
    let nk = m.at(v3(0., neck, 0.005)); tube(g, &nk, SOFT, 7, 0, near, &[v3(0., -0.06, -0.005), v3(0., 0.09, 0.012)], &[0.066, 0.055], 1.0, &|_| skin_c * 0.86);
    let open = v3(0., 0.67, 0.13);
    // What each one wears over it.
    match k {
        Wear::Pip | Wear::Boy => { let ap = if k == Wear::Pip { rgb(0xd9cfb8) } else { coat * 0.7 };
            if k == Wear::Pip && near < 3 { let f = |g: &Gfx, x: f32, y: f32, z: f32, c: V3| g.vert(m.pt(v3(x, y, z)), m.dir(v3(x * 3., 0.1, 1.)).norm(), c); let rows = [(0.735f32, 0.075f32, 0.152f32), (0.55, 0.11, 0.188), (0.30, 0.135, 0.196)]; for i in 0..2 { let ((y0, x0, z0), (y1, x1, z1)) = (rows[i], rows[i + 1]); for (a, b) in [(-1.0f32, 0.0f32), (0.0, 1.0)] { let z = |z: f32, a: f32| z - 0.03 * a * a; let (p, q, r, s) = (f(g, x0 * a, y0, z(z0, a), ap), f(g, x0 * b, y0, z(z0, b), ap), f(g, x1 * a, y1, z(z1, a), ap * 0.95), f(g, x1 * b, y1, z(z1, b), ap * 0.95)); g.tri_mode(OPAQUE, &p, &r, &s, false); g.tri_mode(OPAQUE, &p, &s, &q, false); } } stroke(g, &m, &[v3(-0.1, 0.47, 0.175), v3(0., 0.465, 0.2), v3(0.1, 0.47, 0.175)], 0.01, v3(0., 0., 1.), ap * 0.62); } }
        Wear::Keeper => if near < 2 { for y in [0.62f32, 0.5, 0.38] { ell(g, &m.at(v3(0., y, 0.158 + (0.62 - y) * 0.17)), v3(0.018, 0.018, 0.012), rgb(0x6a4a2a), 5, 3, 0.0); } },
        Wear::Fern => { drape(g, &m.at(v3(0., 0.60, 0.)), SOFT, v3(0.198, 0.285, 0.165), 12, 3, near, &|x, z| if z > 0.0 { 0.18 + 0.30 * z - 0.25 * abs(x) } else { -0.02 + 0.22 * z }, rgb(0xc8934a), rgb(0xe2bf80)); }
        Wear::Moss => if near < 2 { stroke(g, &m, &[open + v3(0., 0.06, 0.0), open + v3(0., -0.12, 0.066), open + v3(0., -0.26, 0.055), open + v3(0., -0.42, 0.05)], 0.008, v3(0., 0., 1.), dark * 0.7); },
        _ => {}
    }
    // Arms. The left one waves; the right one has something to hold.
    let sh = if child { 0.70 } else { 0.785 }; let w = wave; let (sx, r) = if child { (0.135, 0.066) } else { (0.142, 0.056) }; let sw = 0.012 * sin(t * 1.3);
    let sleeve = if k == Wear::Fern { coat } else { coat * 0.97 }; let l = if child { 0.9 } else { 1.0 };
    let rest = [v3(sx, sh, 0.), v3(sx + 0.062, sh - 0.18 * l, -0.015 + sw), v3(sx + 0.045, sh - 0.33 * l, 0.055 + sw)]; let up = [v3(sx, sh, 0.), v3(sx + 0.15, sh + 0.0, 0.03), v3(sx + 0.16 + 0.06 * sin(t * 8.0), sh + 0.17, 0.07)];
    let q = [rest[0], rest[1].lerp(up[1], w), rest[2].lerp(up[2], w)]; arm(g, &m, q, r, sleeve, if child { dark } else { sleeve * 0.85 }, skin_c, near);
    let hold = match k { Wear::Fern => [v3(-sx, sh, 0.), v3(-sx - 0.055, sh - 0.18, 0.0), v3(-0.10, sh - 0.21, 0.13)], Wear::Moss => [v3(-sx - 0.01, sh - 0.01, 0.), v3(-sx - 0.09, sh - 0.16, 0.05), v3(-sx - 0.075, sh - 0.2, 0.2)], Wear::Keeper => [v3(-sx, sh, 0.), v3(-sx - 0.09, sh - 0.13, 0.04), v3(-sx - 0.10, sh - 0.19, 0.18)], _ => [v3(-sx, sh, 0.), v3(-sx - 0.062, sh - 0.18, -0.015 - sw), v3(-sx - 0.045, sh - 0.33, 0.055 - sw)] };
    arm(g, &m, hold, r, sleeve, if child { dark } else { sleeve * 0.85 }, skin_c, near);
    match k {
        Wear::Fern if near < 3 => { let b = m.at(v3(-0.015, sh - 0.17, 0.165)).rx(-0.3).rz(0.12); for (o, h, c) in [(0.0f32, 0.0f32, rgb(0x8a3c34)), (0.012, 0.012, rgb(0xeee4cc))] { crate::models::cone(g, &crate::models::square(&b.at(v3(0., -0.075 + h, o * 0.4)), 0.072 - o, 0.022 - o * 0.5), 1., 1., 0.17 - 0.012, 4, c, 0.0); } }
        Wear::Moss => { let p = hold[2] + v3(0., 0., 0.05); tube(g, &m, SOFT, 5, 3, near, &[v3(p.x - 0.01, 0.0, p.z + 0.02), v3(p.x - 0.01, 0.02, p.z + 0.02), v3(p.x + 0.008, 0.35, p.z), v3(p.x, 0.72, p.z), v3(p.x + 0.01, 0.80, p.z - 0.01), v3(p.x + 0.01, 0.83, p.z - 0.01)], &[0.005, 0.016, 0.018, 0.02, 0.032, 0.008], 1.0, &|_| rgb(0x7a5838)); }
        Wear::Keeper => { // The lantern. A night below zero says that it is out.
            let p = hold[2] + v3(-0.005, -0.06 + 0.004 * br, 0.055); let o = m.at(p).rz(0.08 * sin(t * 1.6)); let brass = rgb(0x8a6636);
            if near < 2 { stroke(g, &o, &[v3(-0.045, -0.035, 0.), v3(-0.03, 0.035, 0.), v3(0., 0.05, 0.), v3(0.03, 0.035, 0.), v3(0.045, -0.035, 0.)], 0.006, v3(0., 0.2, 1.), brass); }
            skin(g, &o, SOFT, 6, 3, near, &[[-0.205, 0., 0.01, 0.01], [-0.2, 0., 0.06, 0.06], [-0.175, 0., 0.058, 0.058]], &|_| (brass, brass)); ell(g, &o.at(v3(0., -0.115, 0.)), v3(0.05, 0.068, 0.05), if night < 0. { rgb(0x6a6672) } else { rgb(0xffe09a) }, 6, 4, if night < 0. { 0. } else { 0.75 + 0.25 * night }); skin(g, &o, SOFT, 6, 3, near, &[[-0.055, 0., 0.03, 0.03], [-0.05, 0., 0.068, 0.068], [-0.01, 0., 0.01, 0.01]], &|_| (brass, brass));
            if night >= 0. { g.glow(o.pt(v3(0., -0.115, 0.)), 0.5, rgb(0xffc060) * (0.22 + 0.5 * night)); } }
        _ => {}
    }
    // The head, a little to one side and never quite still.
    let h = nk.at(v3(0., if child { 0.232 } else { 0.215 }, 0.02)).rz(0.05 * sin(t * 0.83)).ry(0.10 * sin(t * 0.47)).rx(if k == Wear::Moss { 0.06 } else { -0.02 - 0.06 * wave }); let h = if child { h.scale(v3(1.2, 1.16, 1.18)) } else if matches!(k, Wear::Boy | Wear::Girl) { h.scale(v3(1.3, 1.26, 1.28)) } else { h.scale(v3(1.1, 1.08, 1.1)) };
    face(g, &h, skin_c, if k == Wear::Moss { hair * 0.95 } else { hair }, near, k, t, wave);
    let lo = hair * 0.8; let cap = |g: &mut Gfx, edge: &dyn Fn(f32, f32) -> f32, r: V3| drape(g, &h.at(v3(0., 0.012, 0.0)), FURRY, r + v3(0.008, 0.012, 0.01), 12, 5, near, edge, hair, lo);
    match k {
        Wear::Keeper => {
            // Hood: a soft shell with a peak, and the fringe that escapes from it.
            cap(g, &|x, z| if z > 0.55 { 0.42 + 0.14 * x } else if z > 0. { 0.0 } else { -0.4 }, v3(0.176, 0.2, 0.184));
            drape(g, &h.at(v3(0., 0.0, -0.035)), SOFT, v3(0.212, 0.248, 0.205), 12, 5, near, &|_, z| if z > 0.9 { 0.74 } else if z > 0.8 { 0.66 } else if z > 0.3 { 0.22 } else if z > -0.1 { -0.4 } else if z > -0.6 { -0.7 } else { -0.8 }, coat, coat * 0.8);
        }
        Wear::Fern => { cap(g, &|x, z| if z > 0.8 { 0.52 } else if z > 0.3 { 0.34 } else if z > -0.2 { 0.0 } else if z > -0.6 { -0.3 } else { -0.46 + 0.1 * abs(x) }, v3(0.178, 0.202, 0.182)); ell(g, &h.at(v3(0., 0.17, -0.15)), v3(0.085, 0.08, 0.08), hair, 7, 5, 0.0); }
        Wear::Girl => { cap(g, &|_, z| if z > 0.8 { 0.36 } else if z > 0.3 { 0.3 } else if z > -0.2 { -0.1 } else { -0.55 }, v3(0.18, 0.204, 0.184)); if near < 3 { for s in [-1.0f32, 1.0] { tube(g, &h, SOFT, 6, 2, near, &[v3(0.15 * s, -0.01, -0.06), v3(0.215 * s, -0.05, -0.05), v3(0.22 * s, -0.15, -0.035), v3(0.20 * s, -0.24, -0.02)], &[0.03, 0.045, 0.042, 0.008], 1.0, &|_| hair); } } }
        Wear::Boy => { cap(g, &|x, z| if z > 0.8 { 0.44 } else if z > 0.3 { 0.3 + 0.2 * x } else if z > -0.2 { 0.0 } else { -0.4 }, v3(0.182, 0.212, 0.188)); }
        Wear::Pip => {
            cap(g, &|_, z| if z > 0.3 { 0.42 } else if z > -0.2 { 0.0 } else if z > -0.6 { -0.3 } else { -0.45 }, v3(0.178, 0.19, 0.182)); let felt = rgb(0x5c6654); let c = h.at(v3(0., 0.125, -0.015)).rx(0.1).rz(-0.08);
            skin(g, &c, SOFT, 10, 2, near, &[[-0.02, 0.0, 0.176, 0.178], [0.03, 0.0, 0.206, 0.208], [0.075, 0.0, 0.18, 0.185], [0.105, 0.0, 0.09, 0.1], [0.112, 0., 0.01, 0.01]], &|i| if i == 0 { (felt * 0.7, felt * 0.7) } else { (felt, felt) });
            tube(g, &c, SOFT, 7, 3, near, &[v3(-0.13, 0.005, 0.13), v3(-0.08, 0.0, 0.18), v3(0., -0.004, 0.2), v3(0.08, 0.0, 0.18), v3(0.13, 0.005, 0.13)], &[0.01, 0.05, 0.062, 0.05, 0.01], 0.25, &|_| felt * 0.8);
        }
        Wear::Moss => {
            cap(g, &|_, z| if z > 0.3 { 0.5 } else if z > -0.2 { 0.0 } else if z > -0.6 { -0.3 } else { -0.45 }, v3(0.178, 0.19, 0.182));
            // Beard and moustache.
            skin(g, &h.at(v3(0., 0., 0.)), FURRY, 9, 1, near, &[[-0.36, 0.115, 0.01, 0.01], [-0.29, 0.098, 0.062, 0.05], [-0.2, 0.072, 0.115, 0.085], [-0.115, 0.05, 0.138, 0.112], [-0.07, 0.03, 0.142, 0.108]], &|_| (hair * 0.9, hair));
            if near < 2 { for s in [-1.0f32, 1.0] { tube(g, &h, SOFT, 5, 3, near, &[v3(0.0, -0.075, 0.17), v3(0.04 * s, -0.085, 0.176), v3(0.09 * s, -0.11, 0.155), v3(0.12 * s, -0.115, 0.13)], &[0.02, 0.026, 0.018, 0.004], 0.8, &|_| hair * 1.05); } }
            let straw = rgb(0xcfae68); let c = h.at(v3(0., 0.10, -0.015)).rx(-0.05); drape(g, &c.at(v3(0., -0.055, 0.)), SOFT, v3(0.375, 0.115, 0.36), 12, 2, near, &|_, z| 0.30 - 0.12 * z * z, straw, straw * 0.86); skin(g, &c, SOFT, 10, 2, near, &[[0.0, 0., 0.186, 0.186], [0.055, 0., 0.180, 0.180], [0.058, 0., 0.170, 0.172], [0.14, 0., 0.145, 0.15], [0.17, 0., 0.09, 0.095], [0.174, 0., 0.01, 0.01]], &|i| if i < 2 { (rgb(0x7a4a48), rgb(0x7a4a48)) } else { (straw, straw) });
        }
    }
}
/// The Keeper: a kid in a yellow raincoat who minds the lamp tower.
pub fn keeper(g: &mut Gfx, m: M, t: f32, wave: f32, night: f32) { human(g, m.scale(v3(1.08, 1.08, 1.08)), t, wave, night, Wear::Keeper, rgb(0xc9a03c), rgb(0x4a2c22), rgb(0xc98d62)) }
/// Whose blinks `person` number `hat` has, see `blink`.
#[cfg(feature = "mono")] pub fn blinks(hat: u8) -> f32 { [1., 2., 3., 5., 4.][hat.min(4) as usize] }
/// Someone who lives on the island. `hat`: 0 Miss Fern, 1 Mr Moss, 2 Pip, 3 and 4 the pupils.
pub fn person(g: &mut Gfx, m: M, t: f32, wave: f32, coat: V3, hair: V3, skin: V3, hat: u8) {
    human(g, m.scale(v3(1.12, 1.12, 1.12)), t, wave, 0., match hat { 0 => Wear::Fern, 1 => Wear::Moss, 2 => Wear::Pip, 3 => Wear::Girl, _ => Wear::Boy }, coat, hair, skin)
}
