//! Simple solid shapes for the Playdate's scenery: round posts, round lumps, blades of grass.
//!
//! Its memory is so slow that running through a few kilobytes of code, or placing a dozen corners, costs more than the pixels do. So a
//! tower is a stack of posts and a bush is one lump, painted straight into the picture row by row, each at a single depth. How light falls
//! on something round is worked out once a frame, and every shape in it only brings its colour.
use crate::gfx::{Gfx, H, NEAR, W};
use crate::math::*;

/// A colour as one pixel of land: its brightness, with the lowest bit, which marks characters, left out.
#[inline] pub fn pack(c: V3) -> u8 { crate::gfx::pack(c) as u8 & 0xfe }

const STEPS: usize = 16;
/// Light on round things this frame: on a post from its left edge to its right, on a lump from its dark side to its bright one, and on flat tops.
pub struct Lit { post: [V3; STEPS], lump: [V3; STEPS], pub top: V3, axis: (f32, f32), fog_k: f32 }
impl Lit {
    #[inline(never)] pub fn new(g: &Gfx) -> Lit {
        let e = &g.env; let up = v3(0., 1., 0.); let see = g.fw * -1.0; let on = |n: V3| e.gnd_amb.lerp(e.sky_amb, n.y * 0.5 + 0.5) + e.sun * n.dot(e.sun_dir).max(0.);
        let axis = v3(e.sun_dir.dot(g.rt), e.sun_dir.y + 0.5, 0.).norm(); let mut l = Lit { post: [V3::default(); STEPS], lump: [V3::default(); STEPS], top: on(up), axis: (axis.x, axis.y), fog_k: recip(e.fog1 - e.fog0) };
        for i in 0..STEPS { let s = (i as f32 - 7.5) * 0.125; let k = sqrt(1. - s * s); l.post[i] = on(g.rt * s + see * k); l.lump[i] = on((g.rt * axis.x + up * axis.y) * s + see * k) + e.sun * 0.1; }
        l
    }
    /// How much light the pet's own glow adds at a point, and how much haze lies in front of it.
    fn air(&self, g: &Gfx, p: V3, z: f32) -> (V3, f32) { let e = &g.env; let v = e.lamp_pos - p; let q = v.dot(v); (if q < 30. { e.lamp * (recip(1. + q * 0.55) - 0.057).max(0.) } else { V3::default() }, clamp((z - e.fog0) * self.fog_k, 0., crate::gfx::THICK)) }
    /// One flat colour as it looks at a point, lying level.
    pub fn flat(&self, g: &Gfx, p: V3, c: V3) -> V3 { let (l, f) = self.air(g, p, (p - g.eye).dot(g.fw)); c.mulv(self.top + l).lerp(g.env.horizon, f) }
    #[inline(never)] fn ramp(&self, g: &Gfx, on: &[V3; STEPS], p: V3, z: f32, c: V3, glow: f32) -> [u8; STEPS] {
        let (l, f) = self.air(g, p, z); let mut t = [0; STEPS]; for (t, on) in t.iter_mut().zip(on) { *t = pack((c.mulv(*on + l)).lerp(c, glow).lerp(g.env.horizon, f)); } t
    }
}
/// How the surface is broken up: not at all, by leaves, or by weather.
pub const SMOOTH: u8 = 0; pub const LEAFY: u8 = 1; pub const STONY: u8 = 2;
/// Ups and downs of the brightness, eight by eight, in sixteenths of a shade.
static GRAIN: [[i8; 64]; 3] = { let mut t = [[0i8; 64]; 3]; let mut h = 0x1234_5678u32; let mut i = 0; while i < 64 { h ^= h << 13; h ^= h >> 17; h ^= h << 5; t[1][i] = ((h >> 8 & 127) as i32 - 68) as i8; t[2][i] = ((h >> 20 & 63) as i32 - 36) as i8; i += 1; } t };

/// One row of a shape, hidden where something nearer has been painted. `i` picks the shade, in 1/65536 of a shade.
/// Safety: `n` pixels from `x` on lie inside row `y`.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] unsafe fn row(px: (*mut u8, *mut u16), x: i32, y: i32, n: i32, w: u16, ramp: &[u8; STEPS], mut i: i32, di: i32, grain: &[i8; 64]) { unsafe {
    let at = (y * W as i32 + x) as usize; let (f, z) = (px.0.add(at), px.1.add(at)); let g = grain.as_ptr().add((y as usize & 7) * 8);
    for k in 0..n as usize { if w >= *z.add(k) { *z.add(k) = w; let s = i + ((*g.add(x as usize + k & 7) as i32) << 12) >> 16; *f.add(k) = ramp[s.clamp(0, STEPS as i32 - 1) as usize]; } i += di; }
} }
/// What a point looks like from here: place on the screen, pixels to the metre, distance.
#[inline] fn place(g: &Gfx, p: V3) -> Option<(f32, f32, f32, f32)> { let d = p - g.eye; let z = d.dot(g.fw); if z < NEAR { return None; } let k = g.focal * recip(z); Some((W as f32 * 0.5 + d.dot(g.rt) * k, g.cy - d.y * k, k, z)) }
#[inline] fn depth(z: f32) -> u16 { (65000.0 * NEAR * recip(z)) as u16 }

/// A round post from `a` to `b`, `ra` thick at the bottom and `rb` at the top. It may lean. `lid`: draw its flat top when seen from above.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] pub fn post(g: &mut Gfx, l: &Lit, a: V3, b: V3, ra: f32, rb: f32, c: V3, glow: f32, kind: u8, lid: bool) {
    let (Some(p), Some(q)) = (place(g, a), place(g, b)) else { return }; let (r0, r1) = (ra * p.2, rb * q.2); let r = r0.max(r1); if p.0.max(q.0) < -r || p.0.min(q.0) > W as f32 + r || p.1 < -r || q.1 > H as f32 + r || r > 400. { return; }
    let z = (p.3 + q.3) * 0.5; let w = depth(z); let ramp = l.ramp(g, &l.post, a.lerp(b, 0.5), z, c, glow); let px = g.raw();
    let tall = p.1 - q.1; if tall > 0.3 {
        let k = recip(tall); let (y0, y1) = (clamp(q.1 + 0.5, 0., H as f32) as i32, clamp(p.1 + 0.5, 0., H as f32) as i32); let (dx, dr) = ((p.0 - q.0) * k, (r0 - r1) * k); let t = y0 as f32 + 0.5 - q.1; let (mut x, mut r) = (q.0 + dx * t, (r1 + dr * t).max(0.));
        for y in y0..y1 { let h = r.max(0.5); let (x0, x1) = (clamp(x - h + 0.5, 0., W as f32) as i32, clamp(x + h + 0.5, 0., W as f32) as i32); let s = 32768. * STEPS as f32 * recip(h);
            // Safety: clipped to the picture.
            if x0 < x1 { unsafe { row(px, x0, y, x1 - x0, w, &ramp, ((x0 as f32 + 0.5 - x + h) * s) as i32, s as i32, &GRAIN[kind as usize]); } } x += dx; r += dr; }
    }
    if lid && g.eye.y > b.y { let ry = r1 * (g.eye.y - b.y) * recip(q.3); let c = pack(l.flat(g, b, c)); oval(g, q.0, q.1, r1, ry, w, &[c; STEPS], (0., 0.), SMOOTH); }
}
/// A filled oval; `turn` is the direction in which it gets brighter.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] fn oval(g: &mut Gfx, x: f32, y: f32, rx: f32, ry: f32, w: u16, ramp: &[u8; STEPS], turn: (f32, f32), kind: u8) {
    if rx < 0.4 || ry < 0.4 || rx > 400. { return; } let px = g.raw(); let (kx, ky) = (recip(rx), recip(ry)); let (y0, y1) = (clamp(y - ry + 0.5, 0., H as f32) as i32, clamp(y + ry + 0.5, 0., H as f32) as i32); const S: f32 = 65536. * 7.9;
    let di = (turn.0 * kx * S) as i32; let mut v = (y0 as f32 + 0.5 - y) * ky;
    for j in y0..y1 { let mut h = sqrt(1. - v * v) * rx;
        // Leaves and stones have ragged edges.
        if kind > 0 { h -= rx * 0.0014 * (GRAIN[1][(j * 5 & 63) as usize] as i32 + 64) as f32; }
        let (x0, x1) = (clamp(x - h + 0.5, 0., W as f32) as i32, clamp(x + h + 0.5, 0., W as f32) as i32);
        // Safety: clipped to the picture.
        if x0 < x1 { unsafe { row(px, x0, j, x1 - x0, w, ramp, (S * (1. - v * turn.1)) as i32 + ((x0 as f32 + 0.5 - x) * turn.0 * kx * S) as i32, di, &GRAIN[kind as usize]); } } v += ky; }
}
/// A round lump, `rx` wide and `ry` high (from its middle), standing at one depth, `out` metres nearer than its middle.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] pub fn lump(g: &mut Gfx, l: &Lit, p: V3, rx: f32, ry: f32, out: f32, c: V3, glow: f32, kind: u8) {
    let Some((x, y, k, z)) = place(g, p) else { return }; let (a, b) = (rx * k, ry * k); if x < -a || x > W as f32 + a || y < -b || y > H as f32 + b { return; }
    let ramp = l.ramp(g, &l.lump, p, z, c, glow); oval(g, x, y, a.max(0.7), b.max(0.7), depth((z - out).max(NEAR)), &ramp, l.axis, kind);
}
/// A door or window: a lump lying flat on a wall that looks along `d`, so it gets narrow when seen from the side.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] pub fn pane(g: &mut Gfx, l: &Lit, p: V3, d: V3, rx: f32, ry: f32, out: f32, c: V3, glow: f32) { let e = g.eye - p; let k = e.dot(d) * inv_sqrt(e.x * e.x + e.z * e.z + 1e-4); if k > 0.03 { lump(g, l, p, rx * k.min(1.), ry, out * k.min(1.), c, glow, SMOOTH); } }
/// Is the side of `m` that looks along `d` turned towards the eye?
pub fn faces(g: &Gfx, m: V3, d: V3) -> bool { (g.eye - m).dot(d) > 0. }

/// A thin upright stroke from row `y0` down to `y1`, leaning by `lean` pixels at its tip, dark at the root and light at the tip.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] fn blade(px: (*mut u8, *mut u16), x: f32, y0: i32, y1: i32, lean: f32, w: u16, c: (u8, u8)) {
    let n = y1 - y0; if n <= 0 { return; } let dx = (lean * recip(n as f32) * 65536.) as i32; let mut x = (x * 65536.) as i32 + dx * n; let turn = y0 + n / 2;
    // Safety: every pixel is checked.
    for y in y0..y1 { let i = x >> 16; x -= dx; if (i as u32) < W as u32 && (y as u32) < H as u32 { let k = y as usize * W + i as usize; unsafe { if w >= *px.1.add(k) { *px.1.add(k) = w; *px.0.add(k) = if y < turn { c.1 } else { c.0 }; } } } }
}
/// A tuft of grass: one blade, or three when it is near.
pub fn tuft(g: &mut Gfx, p: V3, h: f32, bend: f32, c: (u8, u8)) {
    let Some((x, y, k, z)) = place(g, p) else { return }; let (w, h) = (depth(z), h * k); let px = g.raw(); let foot = y as i32 + 1; let lean = bend * k;
    blade(px, x, foot - h as i32, foot, lean, w, c); if z < 8.5 { blade(px, x - 0.07 * k, foot - (h * 0.75) as i32, foot, lean - 0.12 * k, w, c); blade(px, x + 0.08 * k, foot - (h * 0.68) as i32, foot, lean + 0.14 * k, w, c); }
}
/// A soft-looking oval far away in the sky: one flat colour above, shading into another at the bottom. It has no depth, so it must come before the ground.
#[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] pub fn puff(g: &mut Gfx, x: f32, y: f32, rx: f32, ry: f32, top: V3, low: V3) {
    if !(x > -rx && x < W as f32 + rx && y > -ry && y < H as f32 + ry && rx > 0.5) { return; } let px = (g.sky_raw(), ()); let c = [0.0f32, 0.25, 0.5, 0.75, 1.].map(|k| pack(top.lerp(low, k)) as u16 * 0x101);
    let ky = recip(ry); let (y0, y1) = (clamp(y - ry + 0.5, 0., H as f32) as i32, clamp(y + ry + 0.5, 0., H as f32) as i32); let mut v = (y0 as f32 + 0.5 - y) * ky;
    for j in y0..y1 { let h = sqrt(1. - v * v) * rx; let (x0, x1) = (clamp((x - h) * 0.5 + 0.5, 0., W as f32 * 0.5) as usize, clamp((x + h) * 0.5 + 0.5, 0., W as f32 * 0.5) as usize); let c = c[clamp(v * 5., 0., 4.) as usize];
        // Safety: two pixels at a time, inside the picture; its rows begin on even addresses.
        for i in x0..x1 { unsafe { *(px.0 as *mut u16).add(j as usize * (W / 2) + i) = c; } } v += ky; }
}
/// A single faint pixel of the sky.
pub fn star(g: &mut Gfx, d: V3, c: V3) { let z = d.dot(g.fw); if z < 0.2 { return; } let k = g.focal * recip(z); let (x, y) = (W as f32 * 0.5 + d.dot(g.rt) * k, g.cy - d.y * k); if x >= 0. && y >= 0. && x < W as f32 && y < H as f32 { unsafe { *g.sky_raw().add(y as usize * W + x as usize) = pack(c); } } }
