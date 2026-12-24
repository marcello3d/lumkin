//! Houses on the island, and the rooms inside them. A room is its own small space seen through its missing front
//! wall: x runs -4.4..4.4, z runs from -2.6 (back wall) to 2.6 (the door), and the floor is at 0.
use crate::finds::{COINS, CURIOS, FOODS};
use crate::gfx::*;
use crate::math::*;
use crate::models::*;

pub struct House { pub at: V3, pub yaw: f32, pub wall: V3, pub roof: V3 }
pub const HOUSES: [House; 3] = [
    House { at: v3(-9.2, 0., -0.5), yaw: 1.25, wall: rgb(0xcfc3a8), roof: rgb(0x4f5f74) },
    House { at: v3(1.5, 0., -7.7), yaw: -0.15, wall: rgb(0xd9c6a0), roof: rgb(0x96503a) },
    House { at: v3(0., 0., 0.), yaw: -0.785, wall: rgb(0xc4b494), roof: rgb(0x8a7646) },
];
const HX: f32 = 1.6; const HZ: f32 = 1.3;
impl House {
    pub fn dir(&self) -> V3 { v3(sin(self.yaw), 0., cos(self.yaw)) }
    /// Where to stand to go in.
    pub fn door(&self) -> V3 { self.at + self.dir() * (HZ + 0.9) }
    /// Height of the roof over a spot, above the ground at the middle of the house.
    pub fn roof_at(&self, p: V3) -> Option<f32> {
        let f = self.dir(); let d = v3(p.x - self.at.x, 0., p.z - self.at.z); let (x, z) = (abs(d.dot(v3(f.z, 0., -f.x))), abs(d.dot(f)));
        if x < HX + 0.26 && z < HZ + 0.36 { Some(1.62 + 1.42 * (1. - z * recip(HZ + 0.36))) } else { None }
    }
    /// Keeps `p` outside the walls. `y` is the ground at the middle of the house.
    pub fn collide(&self, p: &mut V3, y: f32) {
        if p.y > y + 2.2 { return; }
        let f = self.dir(); let s = v3(f.z, 0., -f.x); let d = v3(p.x - self.at.x, 0., p.z - self.at.z); let (x, z) = (d.dot(s), d.dot(f));
        let (ox, oz) = (HX + 0.4 - abs(x), HZ + 0.4 - abs(z)); if ox <= 0. || oz <= 0. { return; }
        let push = if ox < oz { s * if x < 0. { -ox } else { ox } } else { f * if z < 0. { -oz } else { oz } }; p.x += push.x; p.z += push.z;
    }
}
const GRAIN: u8 = TEXTURED + crate::tex::STONE;
/// Draws a flat four-cornered panel, trimmed where it passes behind the camera, so big walls and roofs never drop out.
fn poly(g: &mut Gfx, mode: u8, p: [V3; 4], c: [V3; 4], uv: [(f32, f32); 4]) {
    #[cfg(feature = "mono")] if g.film { let v = [0, 1, 2, 3].map(|i| g.project(p[i], c[i])); g.tri_mode(OPAQUE, &v[0], &v[1], &v[2], false); g.tri_mode(OPAQUE, &v[0], &v[2], &v[3], false); return; }
    let z = p.map(|p| (p - g.eye).dot(g.fw) - NEAR * 1.02); let sv = |g: &Gfx, p: V3, c: V3, u: f32, v: f32| g.project(p, c).uv(u as i16, v as i16);
    let mut q = [Sv::default(); 6]; let mut n = 0;
    for i in 0..4 {
        let k = (i + 1) & 3;
        if z[i] >= 0. { q[n] = sv(g, p[i], c[i], uv[i].0, uv[i].1); n += 1; }
        if (z[i] >= 0.) != (z[k] >= 0.) { let f = z[i] / (z[i] - z[k]); q[n] = sv(g, p[i].lerp(p[k], f), c[i].lerp(c[k], f), lerp(uv[i].0, uv[k].0, f), lerp(uv[i].1, uv[k].1, f)); n += 1; }
    }
    for i in 2..n { g.tri_mode(mode, &q[0], &q[i - 1], &q[i], false); }
}
/// While filming: the panel with its corners in the order that shows it only from the side `n`.
#[cfg(feature = "mono")] #[inline(never)]
pub(crate) fn sheet(g: &mut Gfx, p: [V3; 4], n: V3, c: [V3; 4], mode: u8, (u, w): (f32, f32)) {
    let v = [(0., 0.), (u, 0.), (u, w), (0., w)]; let v = [0, 1, 2, 3].map(|i| g.project(p[i], c[i]).uv(v[i].0 as i16, v[i].1 as i16)); let front = (p[1] - p[0]).cross(p[2] - p[0]).dot(n) + (p[2] - p[0]).cross(p[3] - p[0]).dot(n) < 0.; let (b, d) = if front { (1, 3) } else { (3, 1) };
    g.tri_mode(mode, &v[0], &v[b], &v[2], true); g.tri_mode(mode, &v[0], &v[2], &v[d], true);
}
/// A flat four-cornered panel facing `n`.
fn pane(g: &mut Gfx, m: &M, mode: u8, c: [V3; 4], n: V3, col: V3) {
    let n = (m.x * n.x + m.y * n.y + m.z * n.z).norm(); let p = c.map(|c| m.pt(c)); if g.away(p[0], n) { return; } let (u, v) = ((c[1] - c[0]).len() * 260., (c[3] - c[0]).len() * 260.);
    #[cfg(feature = "mono")] if g.film { return sheet(g, p, n, p.map(|p| g.shade(p, n, col)), mode, (u, v)); }
    let l = p.map(|p| g.shade(p, n, col)); poly(g, mode, p, l, [(0., 0.), (u, 0.), (u, v), (0., v)]);
}
/// Upright panel facing +z, from its lower left corner.
fn front(g: &mut Gfx, m: &M, x: f32, y: f32, z: f32, w: f32, h: f32, col: V3) {
    // Small and flat, so one light value serves all four corners.
    let c = m.pt(v3(x + w * 0.5, y + h * 0.5, z)); let n = m.z; if g.away(c, n) { return; } let col = g.shade(c, n, col);
    let p = [v3(x, y, z), v3(x + w, y, z), v3(x + w, y + h, z), v3(x, y + h, z)].map(|p| m.pt(p));
    #[cfg(feature = "mono")] if g.film { return sheet(g, p, n, [col; 4], OPAQUE, (0., 0.)); }
    poly(g, OPAQUE, p, [col; 4], [(0., 0.); 4]);
}
/// The same, shining by itself.
fn bright(g: &mut Gfx, m: &M, x: f32, y: f32, z: f32, w: f32, h: f32, col: V3) { let p = [v3(x, y, z), v3(x + w, y, z), v3(x + w, y + h, z), v3(x, y + h, z)].map(|p| m.pt(p)); let c = p.map(|p| g.fog(p, col)); poly(g, OPAQUE, p, c, [(0., 0.); 4]); }
fn block(g: &mut Gfx, m: &M, x: f32, y: f32, z: f32, half: (f32, f32), h: f32, col: V3) { cone(g, &square(&m.at(v3(x, y, z)), half.0, half.1), 1., 1., h, 4, col, 0.0); }

fn smoke(g: &mut Gfx, m: &M, t: f32) { for i in 0..3 { let q = (t * 0.22 + i as f32 * 0.333) % 1.; g.dot(m.pt(v3(0.95 + 0.5 * q, 3.25 + 1.3 * q, -0.5)), 2, rgb(0xa8a8ac).lerp(g.env.horizon, q)); } }
/// The Playdate's way of drawing a house: from its film. Close by, where one soon looks round a corner, it is filmed from all sides. The smoke is always fresh.
#[cfg(feature = "mono")]
pub fn stand(g: &mut Gfx, k: usize, y: f32, t: f32, night: f32) {
    let h = &HOUSES[k]; let m = M::trans(v3(h.at.x, y, h.at.z)).ry(h.yaw); let d = m.t - g.eye; let q = d.dot(d); if d.dot(g.fw) < 3.9 {
        if abs(d.dot(m.x)) < HX && abs(d.dot(m.z)) < HZ && d.y > -2.6 { return; } let faces = -d.dot(h.dir()) > HZ; use crate::reel::*;
        play(g, k as u32, (night * 12.) as u32 | (faces as u32) << 8, &Way { pose: 1, every: if k == 0 { 5 } else { 90 }, all: true, ..STILL }, &m, &mut |g| house(g, k, y, t, night)); }
    else { let bell = k == 0 && q < 380. * g.detail * g.detail; crate::reel::show(g, k as u32, (night * 12.) as u32, if bell { 5 } else if night > 0.2 && q < 100. { 16 } else { 90 }, &m, &mut |g| house(g, k, y, t, night)); }
    if q < 380. { smoke(g, &m, t); }
}
/// A house from outside: stone footing, plastered walls with timber corners, shingled gable roof.
#[inline(never)]
pub fn house(g: &mut Gfx, k: usize, y: f32, t: f32, night: f32) {
    let h = &HOUSES[k]; let m = M::trans(v3(h.at.x, y, h.at.z)).ry(h.yaw);
    let d = m.t - g.eye; let inside = abs(d.dot(m.x)) < HX && abs(d.dot(m.z)) < HZ && d.y > -2.6; if inside || !g.sees(m.t + v3(0., 1.4, 0.), 3.0) { return; }
    let dd = d.dot(d) * recip(g.detail * g.detail); let far = dd > 380.; let mid = dd > 130.; let (wood, stone) = (rgb(0x5e4632), rgb(0x857c70));
    // Four walls on a stone footing: x and z turn with each side.
    for (i, (w, z)) in [(HX, HZ), (HZ, HX), (HX, HZ), (HZ, HX)].iter().enumerate() {
        let m = m.ry(i as f32 * PI * 0.5); let (f, out) = (0.08, z + 0.08); let n = v3(0., 0., 1.);
        let up = |a: f32, b: f32, w: f32, z: f32| [v3(-w, a, z), v3(w, a, z), v3(w, b, z), v3(-w, b, z)];
        pane(g, &m, GRAIN, up(-0.8, 0.12, w + f, out), n, stone); pane(g, &m, GRAIN, up(0.16, 1.9, *w, *z), n, h.wall);
        if !mid { pane(g, &m, OPAQUE, [v3(-w - f, 0.12, out), v3(w + f, 0.12, out), v3(*w, 0.2, *z), v3(-w, 0.2, *z)], v3(0., 0.7, 0.7), stone * 1.1); }
    }
    for s in [-1.0f32, 1.0] {
        // Gable end, then the roof slope in overlapping courses, its underside and its edges.
        pane(g, &m, GRAIN, [v3(HX * s, 1.88, -HZ), v3(HX * s, 1.88, HZ), v3(HX * s, 2.99, 0.), v3(HX * s, 2.99, 0.)], v3(s, 0., 0.), h.wall * 0.94);
        let n = if far { 1 } else if mid { 2 } else { 4 }; let w = HX + 0.26; let at = |q: f32, up: f32| (1.62 + 1.42 * q + up, s * (HZ + 0.36) * (1. - q));
        for i in 0..n { let (a, b) = (i as f32 * recip(n as f32), (i + 1) as f32 * recip(n as f32));
            let ((y0, z0), (y1, z1)) = (at(a - 0.05, 0.05), at(b, 0.0)); pane(g, &m, GRAIN, [v3(-w, y0, z0), v3(w, y0, z0), v3(w, y1, z1), v3(-w, y1, z1)], v3(0., abs(z0 - z1), (y1 - y0) * s), h.roof * if i & 1 == 0 { 1.0 } else { 0.86 }); }
        if !far {
            let ((y0, z0), (y1, z1)) = (at(-0.05, 0.05), at(1., 0.)); let (lo, hi) = (y0 - 0.08, y1 - 0.08);
            pane(g, &m, OPAQUE, [v3(-w, lo, z0), v3(w, lo, z0), v3(w, hi, z1), v3(-w, hi, z1)], v3(0., -0.76, -0.65 * s), wood * 0.8);
            pane(g, &m, OPAQUE, [v3(-w, lo, z0), v3(w, lo, z0), v3(w, y0, z0), v3(-w, y0, z0)], v3(0., 0., s), wood);
            for x in [-1.0f32, 1.0] { pane(g, &m, OPAQUE, [v3(w * x, lo, z0), v3(w * x, y0, z0), v3(w * x, y1, z1), v3(w * x, hi, z1)], v3(x, 0., 0.), wood); }
        }
    }
    if far { return; }
    let faces = -d.dot(h.dir()) > HZ;
    if !mid { for (x, z) in [(-HX, HZ), (HX, HZ), (-HX, -HZ), (HX, -HZ)] { block(g, &m, x, 0.18, z, (0.07, 0.07), 1.6, wood); } }
    if faces {
    front(g, &m, -HX, 1.62, HZ + 0.03, HX * 2., 0.13, wood);
    // Door with a frame, a knob and a step.
    front(g, &m, -0.4, 0.1, HZ + 0.02, 0.8, 1.32, wood); front(g, &m, -0.31, 0.1, HZ + 0.04, 0.62, 1.22, h.roof * 0.9); block(g, &m, 0., -0.1, HZ + 0.26, (0.5, 0.24), 0.2, stone);
    bright(g, &m, 0.16, 0.62, HZ + 0.06, 0.07, 0.07, rgb(0xd8b050) * (0.5 + 0.3 * (1. - night)));
    let pane_c = rgb(0x52687c).lerp(rgb(0xffc468), night);
    for x in [-1.0f32, 1.0] {
        front(g, &m, x - 0.29, 0.7, HZ + 0.02, 0.58, 0.66, wood); bright(g, &m, x - 0.23, 0.76, HZ + 0.04, 0.46, 0.54, pane_c);
        if !mid { front(g, &m, x - 0.02, 0.76, HZ + 0.055, 0.04, 0.54, wood); front(g, &m, x - 0.23, 1.01, HZ + 0.055, 0.46, 0.04, wood); }
        if night > 0.3 { g.glow(m.pt(v3(x, 1., HZ + 0.1)), 0.8, rgb(0xffb050) * (0.3 * night)); }
    }
    }
    block(g, &m, 0.95, 2.1, -0.5, (0.2, 0.2), 1.1, stone);
    if !MONO { smoke(g, &m, t); }
    match k {
        // School: a little bell tower on the ridge.
        0 => { block(g, &m, 0., 2.75, 0., (0.26, 0.26), 0.3, h.wall); for x in [-0.2f32, 0.2] { block(g, &m, x, 3.05, 0., (0.04, 0.2), 0.42, wood); } cone(g, &square(&m.at(v3(0., 3.45, 0.)), 0.36, 0.36), 1., 0.02, 0.4, 4, h.roof, 0.0); cone(g, &m.at(v3(0., 3.08, 0.)).rz(0.1 * sin(t * 1.7)), 0.13, 0.05, 0.24, 6, rgb(0xd0a040), 0.1); }
        // Shop: a striped awning and crates of food.
        1 => { for i in 0..6 { let x = -1.5 + i as f32 * 0.5; pane(g, &m, OPAQUE, [v3(x, 1.38, HZ + 0.62), v3(x + 0.5, 1.38, HZ + 0.62), v3(x + 0.5, 1.68, HZ + 0.03), v3(x, 1.68, HZ + 0.03)], v3(0., 0.88, 0.45), if i & 1 == 0 { rgb(0xa8463a) } else { rgb(0xded2b6) }); }
            if faces && !mid { for (i, f) in [1usize, 2].iter().enumerate() { let x = if i == 0 { -1.15 } else { 1.15 }; block(g, &m, x, -0.1, HZ + 0.42, (0.3, 0.22), 0.42, wood * 1.3); for j in 0..3 { ell(g, &m.at(v3(x - 0.17 + 0.17 * j as f32, 0.36, HZ + 0.42)), v3(0.11, 0.1, 0.11), FOODS[*f].2, 5, 3, 0.0); } } } }
        // Home: window boxes in bloom.
        _ => if faces && !mid { for x in [-1.0f32, 1.0] { block(g, &m, x, 0.54, HZ + 0.13, (0.32, 0.1), 0.14, wood * 1.2); for j in 0..4 { ell(g, &m.at(v3(x - 0.24 + 0.16 * j as f32, 0.74, HZ + 0.14)), v3(0.08, 0.08, 0.08), [rgb(0xd87a8a), rgb(0xe8c060), rgb(0xb890d8), rgb(0xe0dcd0)][j], 5, 3, 0.0); } } }
    }
}

/// Lamplight for a room, with some daylight from the window.
pub fn light(t: f32, night: f32) -> Env {
    let warm = rgb(0xffbe78) * ((1.5 + 0.05 * sin(t * 7.)) / 255.0); let dark = rgb(0x17111c);
    Env { sun_dir: v3(-0.25, 0.72, 0.65), sun: rgb(0xe8dcc4) * ((0.42 - 0.27 * night) / 255.0), sky_amb: rgb(0x8c7c74) * ((1.0 - 0.3 * night) / 255.0), gnd_amb: rgb(0x6a5648) * (0.9 / 255.0), zenith: dark, horizon: dark, abyss: dark, fog0: 60., fog1: 120., lamp_pos: v3(0., 2.3, 0.4), lamp: warm }
}
/// Round obstacles in each room: x, z, radius.
pub fn furniture(room: u8) -> &'static [(f32, f32, f32)] {
    match room { 1 => &[(-2.3, 0.2, 0.7), (2.3, 0.2, 0.7), (-0.5, -1.7, 0.45), (3.5, -1.7, 0.55), (-3.7, -2.0, 0.7)], 2 => &[(0.4, -0.9, 0.62), (1.3, -0.9, 0.62), (2.2, -0.9, 0.62), (3.1, -0.9, 0.62), (4.0, -0.9, 0.62), (-3.5, -1.7, 0.75), (-3.4, 0.9, 0.6)], _ => &[(0., -2.3, 0.95), (2.3, 0.7, 0.65), (3.4, -2.2, 0.7)] }
}
pub const FERN: V3 = v3(-0.5, 0., -1.7); pub const PIP: V3 = v3(1.7, 0., -1.8); pub const BED: V3 = v3(-3.4, 0., -1.5); pub const CASE: V3 = v3(3.4, 0., -2.2);
pub fn floor_at(room: u8, p: V3) -> f32 { if room == 3 && abs(p.x - BED.x) < 0.95 && abs(p.z - BED.z) < 0.95 { 0.5 } else { 0. } }

/// Something in a room that stands still. The Playdate films it once, from all sides, and shows the film from then on, see `reel.rs`: a room drawn anew for every
/// picture took twice as long as the land outside. `at` is about its middle, and a new `state` makes a new film.
#[cfg(feature = "mono")] fn set(g: &mut Gfx, id: u32, at: V3, state: u32, draw: &mut dyn FnMut(&mut Gfx)) { spin(g, id, &M::trans(at), state, draw) }
#[cfg(feature = "mono")] fn spin(g: &mut Gfx, id: u32, m: &M, state: u32, draw: &mut dyn FnMut(&mut Gfx)) { use crate::reel::*; play(g, id, state, &Way { every: 9000, all: true, ..STILL }, m, draw) }
#[cfg(not(feature = "mono"))] #[inline] fn set(g: &mut Gfx, _: u32, _: V3, _: u32, draw: &mut dyn FnMut(&mut Gfx)) { draw(g) }
#[cfg(not(feature = "mono"))] #[inline] fn spin(g: &mut Gfx, _: u32, _: &M, _: u32, draw: &mut dyn FnMut(&mut Gfx)) { draw(g) }
/// Someone at home in a room, `small` as pupils are. `hat` says who, as in `person`.
fn dweller(g: &mut Gfx, id: u32, m: M, small: f32, t: f32, [coat, hair, skin]: [V3; 3], hat: u8) {
    g.who(); let one = v3(small, small, small);
    #[cfg(feature = "mono")] crate::game::folk(g, id, false, 0, crate::people::blinks(hat), t, &m, &mut |g, t| person(g, m.scale(one), t, 0., coat, hair, skin, hat));
    #[cfg(not(feature = "mono"))] { let _ = id; person(g, if small == 1. { m } else { m.scale(one) }, t, 0., coat, hair, skin, hat); }
    g.who_end();
}
/// Everything in a room but the Lumkin. `sky` is the colour outside the window.
#[inline(never)]
pub fn room(g: &mut Gfx, room: u8, t: f32, night: f32, sky: V3, curios: u8, coins: u8, to: V3) {
    let m = M::ID; let (wood, dark) = (rgb(0x8c6844), rgb(0x553c2a)); let wall = [rgb(0xb8b498), rgb(0xc4aa80), rgb(0xb49a80)][room as usize - 1]; let lower = [rgb(0x6c7c74), rgb(0x8a5c44), rgb(0x7a5a48)][room as usize - 1];
    let lit = (night * 12.) as u32 | (((sky.x + sky.y + sky.z) * (1. / 40.)) as u32) << 4 | (room as u32) << 12;
    set(g, 220, v3(0., 1., 0.), lit, &mut |g| {
    // Floorboards, cut across so lamplight can fall off along them.
    for i in 0..11 { let x = -4.4 + i as f32 * 0.8; let c = wood * (0.86 + 0.07 * (i * 5 % 4) as f32); for j in 0..2 { let z = -2.6 + j as f32 * 2.6; pane(g, &m, GRAIN, [v3(x, 0., z), v3(x, 0., z + 2.6), v3(x + 0.8, 0., z + 2.6), v3(x + 0.8, 0., z)], v3(0., 1., 0.), c); } }
    for i in 0..6 { let x = -4.4 + i as f32 * 1.4667; let w = 1.4667;
        pane(g, &m, GRAIN, [v3(x, 1., -2.6), v3(x + w, 1., -2.6), v3(x + w, 3.3, -2.6), v3(x, 3.3, -2.6)], v3(0., 0., 1.), wall); pane(g, &m, GRAIN, [v3(x, 0., -2.6), v3(x + w, 0., -2.6), v3(x + w, 1., -2.6), v3(x, 1., -2.6)], v3(0., 0., 1.), lower); }
    for s in [-1.0f32, 1.0] { for j in 0..3 { let z = -2.6 + j as f32 * 1.7333; let x = 4.4 * s; let n = v3(-s, 0., 0.);
        pane(g, &m, GRAIN, [v3(x, 1., z), v3(x, 1., z + 1.7333), v3(x, 3.3, z + 1.7333), v3(x, 3.3, z)], n, wall * 0.9); pane(g, &m, GRAIN, [v3(x, 0., z), v3(x, 0., z + 1.7333), v3(x, 1., z + 1.7333), v3(x, 1., z)], n, lower * 0.9); } }
    front(g, &m, -4.4, 0.97, -2.57, 8.8, 0.08, dark); front(g, &m, -4.4, 0., -2.57, 8.8, 0.1, dark);
    for x in [-2.93f32, 0., 2.93] { block(g, &m, x, 3.0, 0., (0.09, 2.6), 0.2, dark); }
    // Hanging lamp and the door mat.
    block(g, &m, 0., 2.5, 0.4, (0.015, 0.015), 0.6, dark); ell(g, &m.at(v3(0., 2.4, 0.4)), v3(0.13, 0.16, 0.13), rgb(0xffdc98), 6, 4, 0.9); /* On the Playdate lights come last and lie over all that is behind them, so they are small there: a wide one would wipe out the blackboard. */ g.glow(v3(0., 2.4, 0.4), if MONO { 0.4 } else { 0.9 }, rgb(0xffb050) * 0.45);
    pane(g, &m, OPAQUE, [v3(-0.7, 0.02, 1.8), v3(-0.7, 0.02, 2.55), v3(0.7, 0.02, 2.55), v3(0.7, 0.02, 1.8)], v3(0., 1., 0.), rgb(0x7a5a3a));
    });
    let window = |g: &mut Gfx, x: f32| { front(g, &m, x - 0.56, 1.3, -2.56, 1.12, 1.12, dark); bright(g, &m, x - 0.48, 1.38, -2.54, 0.96, 0.96, sky); front(g, &m, x - 0.03, 1.38, -2.52, 0.06, 0.96, dark); front(g, &m, x - 0.48, 1.83, -2.52, 0.96, 0.06, dark); };
    let turn = |p: V3| M::trans(p).ry({ let d = to - p; if d.dot(d) < 9. { atan2(d.x, d.z) } else { 0. } });
    match room {
        1 => {
            // Classroom: a blackboard with the five notes on it, desks, two pupils, books and a globe.
            set(g, 221, v3(0., 1.9, -2.5), lit, &mut |g| {
            front(g, &m, -1.75, 1.2, -2.55, 3.5, 1.4, wood); front(g, &m, -1.67, 1.28, -2.53, 3.34, 1.24, rgb(0x2c4038));
            for l in 0..5 { bright(g, &m, -1.4, 1.5 + 0.16 * l as f32, -2.51, 2.8, 0.02, rgb(0x8fa49a)); }
            for (i, s) in [2, 3, 4, 6, 7].iter().enumerate() { bright(g, &m, 1.0 - 0.5 * i as f32, 1.45 + 0.08 * *s as f32, -2.50, 0.13, 0.11, [rgb(0xe89090), rgb(0xe8b480), rgb(0xe8d888), rgb(0xa8d898), rgb(0x90d0c8)][i]); }
            window(g, 2.9); });
            set(g, 222, v3(0., 0.4, 0.2), lit, &mut |g| for x in [-2.3f32, 2.3] { block(g, &m, x, 0.62, 0.2, (0.55, 0.32), 0.07, wood * 1.1); for q in [-0.45f32, 0.45] { block(g, &m, x + q, 0., 0.2, (0.05, 0.26), 0.62, dark); } bright(g, &m, x - 0.14, 0.7, 0.12, 0.28, 0.02, rgb(0xd8d0b8)); });
            for (i, x) in [-2.3f32, 2.3].iter().enumerate() { dweller(g, 226 + i as u32, M::trans(v3(*x, 0., 0.95)).ry(PI + 0.15 * sin(t * 0.7 + i as f32)), 0.62, t + i as f32 * 2., [[rgb(0x8a5a4a), rgb(0x4a6a8a)][i], [rgb(0x2c221e), rgb(0xa8743c)][i], [rgb(0xb88460), rgb(0x7a5238)][i]], 3 + i as u8); }
            set(g, 223, v3(-3.7, 1., -2.3), lit, &mut |g| case(g, &m, -3.7, |g, m, x, y, i| { let h = 0.26 + 0.03 * (i * 7 % 4) as f32; block(g, m, x, y, -2.3, (0.055, 0.12), h, [rgb(0x8a3c34), rgb(0x3c5a7a), rgb(0x5a7a48), rgb(0xa8843c), rgb(0x6a4a7a)][i % 5]); }));
            set(g, 224, v3(3.5, 0.3, -1.7), lit, &mut |g| block(g, &m, 3.5, 0., -1.7, (0.24, 0.24), 0.7, dark));
            let globe = m.at(v3(3.5, 0.98, -1.7)).rz(0.4).ry(t * 0.3); spin(g, 225, &globe, lit, &mut |g| { ell(g, &globe, v3(0.27, 0.27, 0.27), rgb(0x4a7a9a), 9, 6, 0.0); ell(g, &globe.at(v3(0.1, 0.05, 0.12)), v3(0.15, 0.16, 0.14), rgb(0x6a8a4a), 6, 4, 0.0); });
            dweller(g, 228, turn(FERN), 1., t, [rgb(0x5a8a6a), rgb(0x3a2a24), rgb(0x9a6a48)], 0);
        }
        2 => {
            // Grocery: a long counter, shelves of jars, sacks and barrels.
            dweller(g, 229, turn(PIP), 1., t, [rgb(0xb06a3c), rgb(0x7a3a20), rgb(0xb88058)], 2);
            set(g, 230, v3(2.3, 0.6, -0.9), lit, &mut |g| { window(g, -1.2);
            block(g, &m, 2.3, 0., -0.9, (2.05, 0.36), 0.78, wood * 0.9); block(g, &m, 2.3, 0.78, -0.9, (2.12, 0.42), 0.07, wood * 1.2);
            for (i, f) in FOODS.iter().enumerate() { for j in 0..2 { ell(g, &m.at(v3(0.65 + i as f32 * 0.78 + 0.2 * j as f32, 0.94, -0.85 - 0.14 * j as f32)), v3(0.13, 0.11, 0.12), f.2, 6, 4, 0.0); } } });
            set(g, 231, v3(2.3, 1.7, -2.3), lit, &mut |g| {
            for y in [1.35f32, 1.95] { block(g, &m, 2.3, y, -2.4, (1.9, 0.17), 0.05, dark); for i in 0..9 { let c = FOODS[(i * 3 + (y * 2.) as usize) % 5].2; cone(g, &m.at(v3(0.65 + i as f32 * 0.41, y + 0.05, -2.38)), 0.11, 0.1, 0.24, 6, c.lerp(rgb(0x6a6058), 0.35), 0.0); } }
            });
            set(g, 232, v3(-3.4, 0.4, -0.6), lit, &mut |g| {
            for (x, z) in [(-3.8f32, -1.9f32), (-3.0, -2.0)] { cone(g, &m.at(v3(x, 0., z)), 0.3, 0.34, 0.45, 8, wood * 0.8, 0.0); cone(g, &m.at(v3(x, 0.45, z)), 0.34, 0.29, 0.42, 8, wood * 0.8, 0.0); }
            ell(g, &m.at(v3(-3.5, 0.3, 0.8)), v3(0.42, 0.42, 0.36), rgb(0xb09a70), 8, 5, 0.0); ell(g, &m.at(v3(-3.0, 0.24, 1.15)), v3(0.34, 0.32, 0.3), rgb(0xa08a62), 7, 5, 0.0); });
        }
        _ => {
            // Home: a fire, a soft bed, and everything you have found on show.
            set(g, 233, v3(0., 1., -2.3), lit, &mut |g| {
            block(g, &m, 0., 0., -2.35, (0.95, 0.3), 1.35, rgb(0x7c746c)); block(g, &m, 0., 1.35, -2.3, (1.08, 0.38), 0.1, dark); block(g, &m, 0., 1.45, -2.45, (0.6, 0.2), 1.85, rgb(0x7c746c));
            front(g, &m, -0.55, 0.05, -2.03, 1.1, 0.85, rgb(0x1a1210)); block(g, &m, 0., 0.05, -1.95, (0.42, 0.08), 0.1, dark); });
            for i in 0..5 { let x = -0.32 + 0.16 * i as f32; let h = 0.34 + 0.16 * sin(t * (7. + i as f32) + i as f32 * 2.); let q = [v3(x - 0.11, 0.12, -1.98), v3(x + 0.11, 0.12, -1.98), v3(x + 0.03 * sin(t * 9. + i as f32), 0.12 + h, -1.98)]; let (a, b, c) = (g.project(q[0], rgb(0xf08030)), g.project(q[1], rgb(0xf08030)), g.project(q[2], rgb(0xffe080))); g.tri::<OPAQUE>(a, b, c, false); }
            g.glow(v3(0., 0.4, -1.8), if MONO { 0.6 } else { 1.7 }, rgb(0xff8030) * (0.42 + 0.06 * sin(t * 8.)));
            set(g, 234, v3(0., 0.4, 0.), lit, &mut |g| {
            pane(g, &m, OPAQUE, [v3(-1.3, 0.015, -1.3), v3(-1.3, 0.015, 0.9), v3(1.3, 0.015, 0.9), v3(1.3, 0.015, -1.3)], v3(0., 1., 0.), rgb(0x8a4a44)); pane(g, &m, OPAQUE, [v3(-1.1, 0.025, -1.1), v3(-1.1, 0.025, 0.7), v3(1.1, 0.025, 0.7), v3(1.1, 0.025, -1.1)], v3(0., 1., 0.), rgb(0xb09060));
            block(g, &m, BED.x, 0., BED.z, (0.92, 0.92), 0.32, dark); block(g, &m, BED.x, 0.32, BED.z, (0.86, 0.88), 0.16, rgb(0xd8d0bc)); block(g, &m, BED.x, 0.36, BED.z + 0.3, (0.9, 0.62), 0.15, rgb(0x5a7a94)); ell(g, &m.at(v3(BED.x, 0.55, BED.z - 0.66)), v3(0.5, 0.13, 0.22), rgb(0xe8e2d2), 8, 5, 0.0); block(g, &m, BED.x, 0., BED.z - 1.0, (0.95, 0.06), 0.95, dark);
            window(g, -3.4);
            block(g, &m, 2.3, 0.6, 0.7, (0.55, 0.42), 0.07, wood); block(g, &m, 2.3, 0., 0.7, (0.1, 0.1), 0.6, dark); ell(g, &m.at(v3(2.3, 0.76, 0.7)), v3(0.2, 0.09, 0.2), rgb(0xd0c8b8), 7, 4, 0.0); for (x, c) in [(2.22f32, FOODS[1].2), (2.38, FOODS[2].2)] { ell(g, &m.at(v3(x, 0.84, 0.7)), v3(0.09, 0.09, 0.09), c, 5, 3, 0.0); } });
            // Special coins hang over the fire.
            set(g, 235, v3(0., 1.8, -2.2), lit | (coins as u32) << 16, &mut |g| for (i, c) in COINS.iter().enumerate() { let q = m.at(v3(-0.95 + 0.38 * i as f32, 1.78, -2.2)); if (i as u8) < coins { ell(g, &q, v3(0.15, 0.15, 0.04), rgb(0xe0b048), 8, 5, 0.25); ell(g, &q.at(v3(0., 0., 0.035)), v3(0.07, 0.07, 0.03), c.2, 6, 4, 0.5); } else { ell(g, &q, v3(0.13, 0.13, 0.02), dark, 7, 3, 0.0); } });
            set(g, 236, v3(CASE.x, 1., -2.3), lit, &mut |g| case(g, &m, CASE.x, |_, _, _, _, _| {}));
            for (i, c) in CURIOS.iter().enumerate() { if (i as u8) < curios { let q = m.at(v3(CASE.x - 0.42 + 0.28 * (i % 4) as f32, 0.98 + 0.62 * (i / 4) as f32, -2.2)).ry(t * 0.6 + i as f32); spin(g, 240 + i as u32, &q, lit, &mut |g| { ell(g, &q, v3(0.12, 0.14, 0.12), c.2, 7, 5, 0.1); ell(g, &q.at(v3(0., 0.05, 0.07)), v3(0.07, 0.07, 0.07), c.3, 5, 4, 0.2); }); } }
        }
    }
    if night > 0.5 && !MONO { g.glow(v3(0., 2.4, 0.4), 1.6, rgb(0xff9040) * 0.14); }
}
/// Things to buy for the house: name, price, what the hint says before and after, where it is, where to stand to use it, how far it
/// keeps a walker out, and a colour for its picture.
pub struct Piece { pub name: &'static str, pub price: u8, pub ask: &'static str, pub play: &'static str, pub at: V3, pub near: V3, pub r: f32, pub c: V3 }
pub const PIECES: [Piece; 6] = [
    Piece { name: "a cloud rug", price: 15, ask: "E: buy a cloud rug, 15 bells", play: "E: bounce on the cloud", at: v3(-2.1, 0., 1.0), near: v3(-2.1, 0., 1.0), r: 0., c: rgb(0xb8d4f0) },
    Piece { name: "a fish bowl", price: 25, ask: "E: buy a fish bowl, 25 bells", play: "E: tap the fish bowl", at: v3(1.85, 0., -2.1), near: v3(1.85, 0., -1.5), r: 0.36, c: rgb(0xff8a3c) },
    Piece { name: "a music box", price: 35, ask: "E: buy a music box, 35 bells", play: "E: wind up the music box", at: v3(-3.95, 0., 0.45), near: v3(-3.4, 0., 0.45), r: 0.36, c: rgb(0x48b0a8) },
    Piece { name: "a star lamp", price: 20, ask: "E: buy a star lamp, 20 bells", play: "E: change the light", at: v3(-3.95, 0., 1.75), near: v3(-3.5, 0., 1.65), r: 0.25, c: rgb(0xffd070) },
    Piece { name: "a potted sprout", price: 18, ask: "E: buy a potted sprout, 18 bells", play: "E: water the plant", at: v3(3.95, 0., 1.75), near: v3(3.5, 0., 1.65), r: 0.32, c: rgb(0x6cc060) },
    Piece { name: "a wall kite", price: 30, ask: "E: buy a wall kite, 30 bells", play: "E: blow on the kite", at: v3(4.1, 0., -0.45), near: v3(3.8, 0., -0.45), r: 0., c: rgb(0xe86a8a) },
];
/// Where to stand for the mirror between the bed and the fire.
pub const MIRROR: V3 = v3(-1.75, 0., -1.75);
/// What the house has: a bit for each of `PIECES`, how big the plant is (1 to 7), the lamp's colour, and which piece was touched last and for how much longer it moves.
#[derive(Clone, Copy)] pub struct Cosy { pub own: u8, pub plant: u8, pub lamp: u8, pub at: u8, pub t: f32 }
/// The mirror, and each piece or the little price board that stands in for it.
#[inline(never)]
pub fn pieces(g: &mut Gfx, c: &Cosy, t: f32) {
    let m = M::ID; let (wood, dark) = (rgb(0x8c6844), rgb(0x553c2a)); let x = MIRROR.x;
    if g.sees(v3(x, 1.1, -2.5), 1.) { 
    // A frame of four strips rather than a plate behind the glass: nothing is painted twice.
    let gold = rgb(0x8a6830); bright(g, &m, x - 0.45, 0.22, -2.55, 0.08, 1.72, gold); bright(g, &m, x + 0.37, 0.22, -2.55, 0.08, 1.72, gold); bright(g, &m, x - 0.37, 1.86, -2.55, 0.74, 0.16, gold); bright(g, &m, x - 0.37, 0.3, -2.53, 0.74, 1.56, rgb(0x8cacc0));
    for (o, w) in [(0.0f32, 0.1f32), (0.18, 0.04)] { let p = [v3(x - 0.3 + o, 0.9, -2.5), v3(x - 0.3 + o + w, 0.9, -2.5), v3(x + 0.02 + o + w, 1.75, -2.5), v3(x + 0.02 + o, 1.75, -2.5)]; poly(g, OPAQUE, p, [rgb(0xd8ecf4); 4], [(0., 0.); 4]); } }
    for (k, p) in PIECES.iter().enumerate() {
        let q = m.at(p.at); if c.own >> k & 1 == 1 && !g.sees(p.at + v3(0., 0.9, 0.), 1.4) { continue; } if c.own >> k & 1 == 0 {
            if !g.sees(p.at + v3(0., 0.5, 0.), 0.5) { continue; } { let c = g.fog(q.t, dark * 0.7); let v = [v3(-0.05, 0.36, 0.02), v3(0.05, 0.36, 0.02), v3(0., 0., 0.02)].map(|v| g.project(q.pt(v), c)); g.tri::<OPAQUE>(v[0], v[1], v[2], false); } bright(g, &q, -0.21, 0.34, 0.03, 0.42, 0.42, rgb(0xb8a478)); round(g, q.t + v3(0., 0.55, 0.07), 0.11, p.c); round(g, q.t + v3(0., 0.9 + 0.04 * sin(t * 2.5 + k as f32), 0.05), 0.075, rgb(0xf0b838)); continue;
        }
        let on = if c.at as usize == k { c.t } else { 0. };
        match k {
            0 => { let sq = 1. + 0.18 * on * sin(on * 22.); for i in 0..9 { let a = i as f32 * 0.698; ell(g, &q.at(v3(0.62 * sq * cos(a), 0.03, 0.46 * sq * sin(a))), v3(0.26, 0.05, 0.24), rgb(0xb8d4f0), 7, 3, 0.05); } ell(g, &q.at(v3(0., 0.05, 0.)), v3(0.72, 0.045, 0.52), rgb(0xe4f0fc), 11, 4, 0.08); for i in 0..5 { let a = i as f32 * 1.2566 + 0.94; ell(g, &q.at(v3(0.13 * cos(a), 0.09, 0.11 * sin(a))), v3(0.08, 0.02, 0.07), rgb(0xffd060), 5, 3, 0.2); } }
            1 => {
                block(g, &q, 0., 0., 0., (0.3, 0.26), 0.62, wood); block(g, &q, 0., 0.62, 0., (0.35, 0.3), 0.05, dark); let b = q.at(v3(0., 0.95, 0.));
                // Glass writes no depth: bowl first, so that the fish stays bright.
                glass(g, &b, v3(0.36, 0.32, 0.33), rgb(0x8cccf0), 11, 7);
                ell(g, &b.at(v3(0., -0.22, 0.)), v3(0.17, 0.05, 0.17), rgb(0xd8c088), 7, 3, 0.1); let a = t * 1.1; let u = 1. - on * (1. / 1.6); let up = if on > 0. { 1.9 * u * (1. - u) * 1.6 } else { 0.02 * sin(t * 2.) }; let (px, pz) = (0.13 * cos(a), 0.1 * sin(a));
                let f = b.at(v3(px, up - 0.02, pz)).ry(-a).rx(if on > 0. { (u - 0.5) * 3. } else { 0. }); ell(g, &f, v3(0.09, 0.1, 0.15), rgb(0xff7a28), 7, 4, 0.8); ell(g, &f.at(v3(0., 0., -0.17)), v3(0.025, 0.105, 0.075), rgb(0xffc060), 5, 3, 0.8); g.dot(f.pt(v3(0.085, 0.025, 0.075)), 1, rgb(0x1c1722)); g.dot(f.pt(v3(-0.085, 0.025, 0.075)), 1, rgb(0x1c1722));
                cone(g, &b.at(v3(0.09, -0.2, -0.08)).rz(0.1 * sin(t * 1.4)), 0.03, 0.01, 0.26, 4, rgb(0x5cb060), 0.2); front(g, &b, -0.2, 0.2, 0.19, 0.4, 0.025, rgb(0xe8f8ff));
            }
            2 => {
                block(g, &q, 0., 0., 0., (0.3, 0.3), 0.6, wood); block(g, &q, 0., 0.6, 0., (0.24, 0.19), 0.2, rgb(0x48b0a8)); block(g, &q, 0., 0.76, 0., (0.26, 0.21), 0.05, rgb(0xe0b850));
                let open = clamp(on * 2., 0., 1.) * 1.5; let l = q.at(v3(0., 0.81, -0.2)).rx(-open); block(g, &l, 0., 0., 0.2, (0.25, 0.2), 0.05, rgb(0x3a9088)); let d = q.at(v3(0., 0.84, 0.)).ry(t * 4.); let s = clamp(on * 2., 0., 1.); if s > 0. { cone(g, &d, 0.1 * s, 0.03, 0.17 * s, 6, rgb(0xff9ac0), 0.2); ell(g, &d.at(v3(0., 0.2 * s, 0.)), v3(0.05, 0.055, 0.05) * s, rgb(0xfff0d8), 6, 4, 0.2); for x in [-1.0f32, 1.0] { ell(g, &d.at(v3(0.09 * x, 0.15 * s, 0.)).rz(0.6 * x), v3(0.07, 0.014, 0.03) * s, rgb(0xfff0a0), 5, 3, 0.3); } }
            }
            3 => {
                let l = crate::game::shop::LAMPS[c.lamp as usize & 3]; cone(g, &q, 0.2, 0.16, 0.07, 8, dark, 0.); cone(g, &q.at(v3(0., 0.07, 0.)), 0.03, 0.025, 1.35, 5, rgb(0xb08a48), 0.); let s = q.at(v3(0., 1.6, 0.)).ry(0.5 * sin(t * 0.7)); let k = 1. + 0.25 * on; ell(g, &s, v3(0.13, 0.13, 0.1) * k, l, 8, 5, 0.85);
                for i in 0..5 { let a = i as f32 * 1.2566; let p = |a: f32, r: f32| s.pt(v3(r * sin(a), r * cos(a), 0.)); let v = [p(a - 0.6, 0.12 * k), p(a, 0.32 * k), p(a + 0.6, 0.12 * k)].map(|q| g.project(q, l.lerp(rgb(0xffffff), 0.25))); g.tri::<OPAQUE>(v[0], v[1], v[2], false); } g.glow(s.t, 1.2, l * (0.34 + 0.3 * on));
            }
            4 => {
                let n = c.plant.clamp(1, 7); let tall = 0.12 + 0.15 * n as f32; let bend = 0.05 * sin(t * 1.3) + 0.3 * on * sin(on * 14.); cone(g, &q, 0.2, 0.28, 0.4, 8, rgb(0xb8603c), 0.); cone(g, &q.at(v3(0., 0.36, 0.)), 0.3, 0.3, 0.07, 8, rgb(0xc87048), 0.); ell(g, &q.at(v3(0., 0.43, 0.)), v3(0.25, 0.03, 0.25), rgb(0x4a3226), 7, 3, 0.);
                let s = q.at(v3(0., 0.42, 0.)).rz(bend); cone(g, &s, 0.035, 0.022, tall, 5, rgb(0x5a9a48), 0.); for i in 0..n { let y = tall * (0.3 + 0.7 * i as f32 * recip(n as f32)); let a = i as f32 * 2.4; ell(g, &s.at(v3(0.15 * cos(a), y + 0.05, 0.15 * sin(a))).ry(-a).rz(0.5), v3(0.17, 0.025, 0.08), rgb(0x6cc060), 6, 3, 0.05); }
                if n == 7 { let f = s.at(v3(0., tall + 0.08, 0.05)).rx(0.9); for i in 0..6 { let a = i as f32 * 1.047; ell(g, &f.at(v3(0.13 * cos(a), 0., 0.13 * sin(a))), v3(0.09, 0.03, 0.09), rgb(0xc89aff), 6, 3, 0.2); } ell(g, &f.at(v3(0., 0.03, 0.)), v3(0.08, 0.05, 0.08), rgb(0xffe070), 6, 4, 0.3); } else { ell(g, &s.at(v3(0., tall + 0.03, 0.)), v3(0.045, 0.08, 0.045), rgb(0x9fe07a), 5, 3, 0.1); }
            }
            _ => {
                // Flat against the side wall; it lifts off and loops when blown on.
                let u = on * (1. / 2.4); let out = 0.1 + 1.0 * sin(u * PI); let c = v3(4.36 - out, 1.95 + 0.25 * sin(u * TAU), -0.45 + 0.5 * sin(u * TAU * 2.)); let r = 0.1 * sin(t * 1.5) + 5. * u * (1. - u) * sin(t * 6.); let (cs, sn) = (cos(r), sin(r)); let at = |a: f32, b: f32| c + v3(0.05 * sin(t * 5. + a * 3.) * u * 4., b * cs + a * sn, a * cs - b * sn);
                let v = |g: &Gfx, p: V3, c: V3| { let s = g.shade(p, v3(-0.8, 0.3, 0.5), c).lerp(c, 0.25); g.project(p, s) }; let (red, gold) = (rgb(0xe86a8a), rgb(0xffd070)); let (o, n, e, s, w) = (at(0., 0.1), at(0., 0.62), at(0.46, 0.1), at(0., -0.7), at(-0.46, 0.1));
                for (a, b, k) in [(n, e, red), (e, s, gold), (s, w, red), (w, n, gold)] { let (a, b, o) = (v(g, a, k), v(g, b, k), v(g, o, k)); g.tri::<OPAQUE>(o, a, b, false); } let mut a = s;
                for i in 0..5 { let b = a + v3(-0.03, -0.16, 0.08 * sin(t * 3. + i as f32)); let (p, q, w) = (v(g, a, LAMPC[i % 3]), v(g, b + v3(0., 0., 0.09), LAMPC[i % 3]), v(g, b - v3(0., 0., 0.09), LAMPC[i % 3])); g.tri::<OPAQUE>(p, q, w, false); a = b; }
            }
        }
    }
}
/// A plain disc that faces the camera, the cheapest round thing there is.
fn round(g: &mut Gfx, p: V3, r: f32, c: V3) { let s = g.project(p, c); if s.w > 0. { g.speck(p, r * g.focal * s.w * (1.0 / (65000.0 * NEAR)), c); } }
const LAMPC: [V3; 3] = [rgb(0x7fd0f0), rgb(0xffb0c8), rgb(0xa8e090)];
/// Open shelves against the back wall, filled by `put`.
fn case(g: &mut Gfx, m: &M, x: f32, put: impl Fn(&mut Gfx, &M, f32, f32, usize)) {
    let wood = rgb(0x64482f); for s in [-0.62f32, 0.62] { block(g, m, x + s, 0., -2.36, (0.04, 0.22), 2.1, wood); }
    for k in 0..4 { let y = 0.12 + 0.62 * k as f32; block(g, m, x, y, -2.36, (0.62, 0.22), 0.05, wood); if k < 3 { for i in 0..8 { put(g, m, x - 0.5 + 0.14 * i as f32, y + 0.05, k * 8 + i); } } }
}
