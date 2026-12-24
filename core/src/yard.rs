//! What stands on the land, for the Playdate: the same trees, bushes, stones and towers as in `world.rs` and in the same places, made of the simple
//! shapes of `props.rs`. Work of one sort is done for everything in a row, so that its code is fetched once and not once for each tree.
use super::*;
use crate::props::{*, pack};

static ART: [u8; crate::trees::KINDS * VIEWS * SIDE] = *include_bytes!(concat!(env!("OUT_DIR"), "/trees4.bin"));
/// One side of a tree in its four sizes: see `small` in `build.rs`.
const SIDE: usize = 128 * 130 + 64 * 66 + 32 * 34 + 16 * 18; const FROM: [usize; 4] = [0, 128 * 130, 128 * 130 + 64 * 66, 128 * 130 + 64 * 66 + 32 * 34];
/// One tree, ready to be painted: middle and foot on the screen, size in pixels, lean of its top, which picture, how many pixels in 16 to leave out, haze.
#[derive(Clone, Copy)] struct Pic { x: f32, y: f32, wide: f32, tall: f32, sway: f32, w: u16, art: u8, level: u8, flip: bool, old: bool, fade: u8, hue: f32, fog: f32, lamp: V3 }
/// How many trees are painted in one go.
const GROVE: usize = 32;
/// Leaves in shade, half light and sun at both ends of the range trees differ over; bark in shade and light; the same where snow may lie; all under this frame's light.
struct Inks { leaf: [[V3; 3]; 2], bark: [V3; 4], bare: bool }
impl Inks {
    #[inline(never)] fn new(g: &Gfx, season: u8) -> Inks {
        let e = &g.env; let sun = e.sun_dir; let up = v3(0., 1., 0.); let see = g.fw * -1.0; let on = |n: V3| e.gnd_amb.lerp(e.sky_amb, n.y * 0.5 + 0.5) + e.sun * n.dot(sun).max(0.);
        let (under, side_on) = (on((see - up * 0.6).norm()), on((see + up).norm())); let facing = clamp(sun.dot(see), 0., 1.); let l = [under.lerp(side_on, 0.3), side_on * (1.0 - 0.45 * facing), on(sun)];
        let c = &LEAVES[season as usize & 3]; let of = |k: usize| [c[k][0].mulv(l[0]), c[k][1].mulv(l[1]), c[k][2].mulv(l[2])]; let bark = rgb(0x93755e); let snow = season == 3;
        Inks { leaf: [of(0), of(1)], bark: [bark.mulv(on(see)) * 0.5, bark.mulv(side_on) * 1.3, if snow { rgb(0xaebccc) } else { bark * 0.5 }.mulv(side_on), if snow { rgb(0xf2f5fa) } else { bark * 1.3 }.mulv(on(up))], bare: snow }
    }
}
static DITHER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
#[inline(never)] fn paint(g: &mut Gfx, t: &Pic, inks: &Inks, (across, front): (f32, f32)) {
    let size = 128i32 >> t.level; let (fb, zb) = g.raw(); let mut ink = [0u8; 36]; let far = g.env.horizon; let mix = |c: V3| pack(ease(c + t.lamp.mulv(c)).lerp(far, t.fog));
    let c = [0, 1, 2].map(|k| inks.leaf[0][k].lerp(inks.leaf[1][k], t.hue)); let b = &inks.bark;
    // Bare: the wood is numbered 1 to 15. In leaf: nineteen shades of leaves, then four of wood.
    let (cut, shift) = if inks.bare { for (i, v) in ink[1..16].iter_mut().enumerate() { *v = mix(if i < 10 { b[0].lerp(b[1], i as f32 * 0.11) } else { b[2].lerp(b[3], [0.2, 0.5, 0.8, 0.5, 1.][i - 10]) }); } (0, 0) }
        else { for (i, v) in ink[..19].iter_mut().enumerate() { let k = (i as f32 - 2.) * (1. / 7.); *v = mix(if k < 0. { c[0] } else if k < 1. { c[0].lerp(c[1], k) } else { c[1].lerp(c[2], (k - 1.).min(1.)) }); } for (i, v) in ink[20..24].iter_mut().enumerate() { *v = mix(b[0].lerp(b[1], i as f32 * 0.3)); } (11, 9) };
    let at = t.art as usize * SIDE + FROM[t.level as usize]; let (ends, tex) = (at, at + 2 * size as usize + if inks.bare { (size * size / 2) as usize } else { 0 });
    let (px, py) = (t.wide * recip(size as f32), size as f32 * recip(t.tall)); let top = t.y - t.tall; let (y0, y1) = (clamp(top + 0.5, 0., H as f32) as i32, clamp(t.y + 0.5, 0., H as f32) as i32); let du = (65536. * recip(px)) as i32; let left = t.x - t.wide * 0.5;
    // Sun from the left or right brightens that half; sun behind us brightens it all. Four steps either way at most.
    let slope = (across * 2. * recip(t.wide) * (0.6 / 256.) * 65536.) as i32;
    for y in y0..y1 {
        let v = (y as f32 + 0.5 - top) * py; let row = (v as i32).min(size - 1) as usize; let (l, r) = (ART[ends + 2 * row] as i32, ART[ends + 2 * row + 1] as i32); if l >= r { continue; }
        let (l, r) = if t.flip { (size - r, size - l) } else { (l, r) }; let up = 1. - v * recip(size as f32); let left = left + t.sway * up * up;
        let (x0, x1) = (clamp(left + l as f32 * px + 0.5, 0., W as f32) as i32, clamp(left + r as f32 * px + 0.5, 0., W as f32) as i32); if x0 >= x1 { continue; }
        let end = (size << 16) - 1; let mut u = (((x0 as f32 + 0.5 - left) * du as f32) as i32).clamp(0, end); let n = (x1 - x0).min((end - u) / du.max(1) + 1); let mut shade = (((front - across) * (0.6 / 256.) + 1.) * 65536.) as i32 + ((x0 as f32 - left) * slope as f32) as i32; let mut du = du; if t.flip { u = end - u; du = -du; }
        // Safety: the row and `n` pixels from `x0` on are inside the picture, and `u` stays inside the row of texels.
        unsafe { leaves(fb.add((y * W as i32 + x0) as usize), zb.add((y * W as i32 + x0) as usize), n as usize, ART.as_ptr().add(tex + row * size as usize / 2), u, du, t.w, &ink, &mut shade, slope, (cut, shift), (t.fade, x0 as usize, &DITHER[y as usize & 3])); }
    }
}
/// One row of a tree.
#[inline(never)] unsafe fn leaves(fb: *mut u8, zb: *mut u16, n: usize, tex: *const u8, mut u: i32, du: i32, w: u16, ink: &[u8; 36], shade: &mut i32, slope: i32, (cut, shift): (i32, i32), (fade, x, dither): (u8, usize, &[u8; 4])) { unsafe {
    let mut g = *shade;
    for i in 0..n {
        let k = (u >> 16) as usize; let t = (*tex.add(k >> 1) >> ((k & 1) * 4) & 15) as i32;
        if t > 0 && w >= *zb.add(i) && !(fade > 0 && dither[x + i & 3] < fade) { *zb.add(i) = w; *fb.add(i) = ink[if t < cut { t + (g >> 16).clamp(0, 8) } else { t + shift } as usize]; }
        u += du; g += slope;
    }
} }

impl World {
    /// Works out where and how large a tree is, and which of its sides we see.
    #[inline(never)] fn pic(&self, g: &Gfx, i: usize, p: V3, s: f32, t: f32, pet: V3) -> Option<Pic> {
        let e = p - g.eye; let d = e.dot(g.fw); if d < 1. { return None; } let k = g.focal * recip(d); let h = |n: u32| hash(i as u32 * 16 + n + 500);
        let (wide, tall) = (3.7 * s * k * (0.92 + 0.16 * h(0)), 3.6 * s * k * (0.90 + 0.2 * h(1))); let side = e.dot(g.rt); let (x, y) = (W as f32 * 0.5 + side * k, g.cy - e.y * k); if x + wide * 0.5 < 0. || x - wide * 0.5 > W as f32 || y < 0. || y - tall > H as f32 || wide < 1.5 || wide > 2000. { return None; }
        // The stored size closest to one texel per pixel, or a little coarser.
        let mut level = 0; let mut per = 128. * recip(wide); while per > 0.95 && level < 3 { per *= 0.5; level += 1; }
        let flip = h(2) > 0.5; let a = atan2(-e.x, -e.z); let a = (if flip { -a } else { a }) * (1. / TAU) + h(3) + 2.; let a = (a - floor(a)) * VIEWS as f32; let art = ((hash(i as u32 + 77) * 1.99) as usize * VIEWS + (a + 0.5) as usize % VIEWS) as u8;
        // A tree standing between us and the pet turns see-through.
        let o = pet - g.eye; let dp = o.dot(g.fw); let aside = abs(side - o.dot(g.rt) * d * recip(dp.max(0.5))); let fade = (11. * clamp((dp - d) * 1.6, 0., 1.) * clamp((2.1 * s - aside) * 1.6, 0., 1.)) as u8;
        let v = g.env.lamp_pos - p; let q = v.dot(v); let lamp = if q < 30. { g.env.lamp * (recip(1. + q * 0.55) - 0.057).max(0.) } else { V3::default() };
        Some(Pic { x, y, wide, tall, sway: 0.05 * sin(t * 1.1 + i as f32) * tall, w: (65000. * NEAR * recip(d)) as u16, art, level, flip, old: self.mix(p.x, p.z) < 0.5, fade, hue: h(4), fog: clamp((d - g.env.fog0) * recip(g.env.fog1 - g.env.fog0), 0., THICK), lamp })
    }
    #[inline(never)] fn grove(&self, g: &mut Gfx, pics: &[Pic]) {
        let inks = [Inks::new(g, self.season), Inks::new(g, self.prev)]; let see = g.fw * -1.; let sun = g.env.sun_dir; let light = (sun.dot(g.rt) * 1100., sun.dot(see) * 300. + 90. - 220. * clamp(sun.dot(see), 0., 1.));
        for p in pics { paint(g, p, &inks[p.old as usize], light); }
    }
    /// One tree by itself.
    pub(super) fn one_tree(&mut self, g: &mut Gfx, i: usize, p: V3, s: f32, t: f32, pet: V3) { if let Some(q) = self.pic(g, i, p, s, t, pet) { self.grove(g, &[q]); } }
    /// Trees, bushes and boulders in view, near ones first, so that what they hide costs little.
    #[inline(never)] fn growing(&mut self, g: &mut Gfx, l: &Lit, t: f32, pet: V3) {
        if t != self.grown { self.grown = t; let n = self.crowd; let crowd = (CROWD as f32 * (1. - 1.1 * (1. - g.detail))) as usize; if n > crowd { self.reach = (self.reach - 0.4 - 0.1 * (n - crowd) as f32).max(26.); } else if n + 6 < crowd { self.reach = (self.reach + 0.35).min(72.); } }
        let mut list = [0u32; MOST]; let n = self.find(g, &mut list); self.crowd = n; let list = &mut list[..n.min(MOST)]; 
        for i in 1..list.len() { let v = list[i]; let mut k = i; while k > 0 && list[k - 1] > v { list[k] = list[k - 1]; k -= 1; } list[k] = v; }
        const NONE: Pic = Pic { x: 0., y: 0., wide: 0., tall: 0., sway: 0., w: 0, art: 0, level: 0, flip: false, old: false, fade: 0, hue: 0., fog: 0., lamp: v3(0., 0., 0.) };
        let mut pics = [NONE; GROVE]; let mut many = 0;
        for &q in list.iter() {
            let i = (q & 0xffff) as usize; let k = thing(i); let far = (q >> 16) as f32 * (1. / 512.); let p = v3(k.p.x, self.seat(g, k.p), k.p.z); let most = if k.what == 0 { self.reach } else { 45f32.min(self.reach) }.min(g.end + 5.); let s = k.s * smooth(most, most - 9., far); if s < 0.1 { continue; } let look = k.look as u32;
            match k.what {
                // A bush is a small round tree that has sunk into the ground up to its leaves.
                0 | 1 => { let (p, s) = if k.what == 0 { (p - v3(0., 0.1, 0.), s) } else { (p - v3(0., 0.62 * s, 0.), s * 0.46) }; if many < GROVE { if let Some(q) = self.pic(g, look as usize, p, s, t, pet) { pics[many] = q; many += 1; } } }
                2 => lump(g, l, p + v3(0., 0.16 * s, 0.), 0.76 * s, 0.6 * s, 0.2, if p.y > 9. || self.season == 3 { rgb(0xb0b6bc) } else { rgb(0x938b83) }, 0., STONY),
                _ => lump(g, l, p + v3(0., 0.15 * s, 0.), 0.42 * s, 0.36 * s, 0.1, rgb(0x9a8a4e), 0., LEAFY),
            }
        }
        self.grove(g, &pics[..many]); 
    }
    /// Finds them block by block: distance in 1/512 m above the number. Returns how many there were, even if there was no room for all.
    #[inline(never)] fn find(&self, g: &Gfx, list: &mut [u32; MOST]) -> usize {
        let reach = self.reach.min(g.end); let half = W as f32 * 0.5 * recip(g.focal); let w = reach * half; let mut b = [g.eye.x, g.eye.x, g.eye.z, g.eye.z]; let slant = sqrt(1. + half * half);
        for s in [-w, w] { let p = g.eye + g.fw * reach + g.rt * s; b = [b[0].min(p.x), b[1].max(p.x), b[2].min(p.z), b[3].max(p.z)]; }
        let cell = |v: f32| clamp((v + MIDDLE) * 0.125, 0., (BLOCKS - 1) as f32) as usize; let mut n = 0; let r2 = reach * reach;
        for q in cell(b[2] - 2.)..=cell(b[3] + 2.) { for k in cell(b[0] - 2.)..=cell(b[1] + 2.) {
            let d = v3(k as f32 * 8. - (MIDDLE - 4.) - g.eye.x, 0., q as f32 * 8. - (MIDDLE - 4.) - g.eye.z); let z = d.dot(g.fw); if z < -9. || z > reach + 6. || abs(d.dot(g.rt)) > z.max(0.) * half + 11. { continue; }
            for i in block(q * BLOCKS + k) {
                let k = thing(i); let (x, z) = (k.p.x - g.eye.x, k.p.z - g.eye.z); let d = x * x + z * z; if d > r2 || k.what > 0 && d > 45. * 45. { continue; }
                let e = k.p - g.eye; let ahead = e.dot(g.fw); let r = if k.what == 0 { 2.2 } else { 1.0 } * k.s; if ahead < 1. || abs(e.dot(g.rt)) > ahead * half + r * slant { continue; }
                // Trees right in front of the lens are hidden so they never block the view.
                if k.what == 0 && d < 9.0 * k.s && g.eye.y < k.p.y + 5.5 * k.s { continue; }
                if n < MOST { list[n] = ((sqrt(d) * 512.) as u32) << 16 | i as u32; } n += 1;
            }
        } }
        n
    }
    #[inline(never)] pub(super) fn yard(&mut self, g: &mut Gfx, t: f32, lamp: f32, night: f32, fruit: &[f32; BUSHES.len()], learned: u8, near: usize, pet: V3) {
        let l = Lit::new(g); self.growing(g, &l, t, pet); 
        self.old_isle(g, &l, t, lamp, night, fruit, learned, near); self.ring_and_hill(g, &l, t); 
        crate::wide::marks(self, g, &l, t, night, pet); self.tufts(g, &l, t); 
    }
    /// The berry bushes, the lamp tower, the nest and the humming stones.
    #[inline(never)] fn old_isle(&self, g: &mut Gfx, l: &Lit, t: f32, lamp: f32, night: f32, fruit: &[f32; BUSHES.len()], learned: u8, near: usize) {
        let away = g.eye.x * g.eye.x + g.eye.z * g.eye.z; if away > 100. * 100. { return; } let here = |g: &Gfx, p: V3, r: f32, far: f32| { let d = p - g.eye; d.x * d.x + d.z * d.z < far * far && g.sees(p, r) }; let up = v3(0., 1., 0.);
        for (i, b) in BUSHES.iter().enumerate() { if !here(g, *b, 1.2, 42.) { continue; }
            let p = v3(b.x, self.floor(b.x, b.z), b.z); let k = crate::bush::far_size(g, (p - g.eye).dot(g.fw)); let ripe = fruit[i] >= 1.;
            let (y, tall) = crate::bush::mound(g, p, ripe); lump(g, l, p + up * (y * k), 0.86 * k, tall * k, 0.3, crate::bush::leaf(ripe, self.tint(&BUSH, 0, b.x, b.z)), 0., LEAFY); crate::bush::stalks(g, i, p, fruit[i], t);
        }
        if here(g, TOWER + up * 4., 4., 95.) {
            let b = v3(TOWER.x, self.floor(TOWER.x, TOWER.z) - 0.2, TOWER.z); let (cream, blue) = (rgb(0xc9bda6), rgb(0x5f7f85)); let glass = rgb(0x8c8674).lerp(rgb(0xffdf8a), clamp(lamp * 3., 0., 1.));
            for (y, h, r0, r1, c, shine) in [(0., 1.1, 1.2, 1.06, cream, 0.), (1.1, 1.1, 1.06, 0.92, blue, 0.), (2.2, 1.1, 0.92, 0.78, cream, 0.), (3.46, 0.6, 0.5, 0.5, glass, lamp), (3.3, 0.16, 1.05, 1.05, rgb(0x75604f), 0.), (4.06, 0.85, 0.95, 0.03, rgb(0x94503f), 0.)] { post(g, l, b + up * y, b + up * (y + h), r0, r1, c, shine, if shine > 0. { SMOOTH } else { STONY }, false); }
            let door = v3(sin(-0.6), 0., cos(-0.6)); if faces(g, b + door, door) { pane(g, l, b + door * 1.1 + up * 0.5, door, 0.34, 0.62, 0.2, rgb(0x5a3b34), 0.); pane(g, l, b + door * 0.96 + up * 1.95, door, 0.17, 0.22, 0.2, rgb(0xffd070), 0.15 + 0.85 * night); }
        }
        // Nest: a woven dome with a warm doorway.
        if here(g, NEST + up * 0.8, 1.6, 50.) { let b = v3(NEST.x, self.floor(NEST.x, NEST.z), NEST.z); let door = v3(sin(2.2), 0., cos(2.2));
            lump(g, l, b, 1.15, 1.05, 0.5, rgb(0x8f7450), 0., STONY); lump(g, l, b + up * 0.95, 0.55, 0.3, 0.6, self.tint(&BUSH, 0, NEST.x, NEST.z), 0., LEAFY); if faces(g, b + door, door) { pane(g, l, b + door * 0.9 + up * 0.3, door, 0.44, 0.46, 0.5, rgb(0x4a2f3a).lerp(rgb(0xffb35c), 0.25 + 0.6 * night), 0.5); } }
        for (i, s) in STONES.iter().enumerate() {
            if !here(g, *s + up, 1.4, 46.) { continue; } let b = v3(s.x, self.floor(s.x, s.z) - 0.1, s.z); let a = i as f32 * 1.3; let lean = -0.08 * sin(i as f32 * 2.) * 1.35; let top = b + v3(lean * cos(a), 1.35, -lean * sin(a)); post(g, l, b, top, 0.42, 0.27, rgb(0x8c8d8e), 0., STONY, true);
            let on = learned >> i & 1 == 1; let c = SONG_COL[i]; let shine = if on { 1. } else { 0.55 + 0.2 * sin(t * 3. + i as f32) }; let mid = b.lerp(top, 0.58);
            for k in 0..5 { let a = a + k as f32 * 1.2566 + 0.63; let d = v3(cos(a), 0., sin(a)); if faces(g, mid + d * 0.36, d) { lump(g, l, mid + d * 0.36, 0.085, 0.17, 0.2, c, shine, SMOOTH); } }
            if on || near == i { lump(g, l, b + up * (1.65 + 0.06 * sin(t * 2.)), 0.13, 0.17, 0., c, 1., SMOOTH); }
        }
    }
    /// The old ring of leaning pillars, the windy hill with its giant kite, and the islet in the Sky Well.
    #[inline(never)] fn ring_and_hill(&self, g: &mut Gfx, l: &Lit, t: f32) {
        let here = |g: &Gfx, p: V3, r: f32, far: f32| { let d = p - g.eye; d.x * d.x + d.z * d.z < far * far && g.sees(p, r) }; let up = v3(0., 1., 0.);
        let quad = |g: &mut Gfx, p: [V3; 4], c: V3| { let v = p.map(|p| g.project(p, c)); g.tri::<OPAQUE>(v[0], v[1], v[2], false); g.tri::<OPAQUE>(v[0], v[2], v[3], false); };
        if here(g, RING + up, 5.5, 60.) { for k in 0..PILLARS {
            let p = pillar(k); let b = v3(p.x, self.floor(p.x, p.z) - 0.15, p.z); let tall = 1.9 + 0.5 * hash(k as u32 + 60) - if k == 4 { 1.1 } else { 0. }; let (a, lean) = (k as f32 * 1.9, -0.07 * sin(k as f32 * 3.1) * tall);
            post(g, l, b, b + v3(lean * cos(a), tall, -lean * sin(a)), 0.44, 0.36, rgb(0x858078), 0., STONY, true);
            // Some are still joined by a lintel.
            if k == 0 || k == 2 { let q = pillar(k + 1); let (a, e) = (v3(p.x, b.y + 2.35, p.z), v3(q.x, b.y + 2.35, q.z)); let o = (e - a) * 0.08; let c = l.flat(g, a, rgb(0x8d877d)); let (a, e) = (a - o, e + o); let (h, s) = (up * 0.22, v3(o.z, 0., -o.x).norm() * 0.36);
                // A block with sides and a top, for one rides past its ends as well; in two halves, for what reaches behind the lens is not drawn at all.
                let r = (e - a) * 0.25; for (m, u, v, d, k) in [(a + r + s, r, h, s, 0.7f32), (e - r + s, r, h, s, 0.7), (a + r - s, r, h, s * -1., 0.7), (e - r - s, r, h, s * -1., 0.7), (a, s, h, o * -1., 0.85), (e, s, h, o, 0.85), (a + r + h, r, s, up, 1.), (e - r + h, r, s, up, 1.)] { if faces(g, m, d) { quad(g, [m - u - v, m - u + v, m + u + v, m + u - v], c * k); } } }
        } }
        if here(g, HILL + v3(2.5, 7.5, -1.2), 6.5, 75.) {
            let base = v3(HILL.x, self.floor(HILL.x, HILL.z), HILL.z); post(g, l, base, base + up * 1.3, 0.12, 0.08, rgb(0x7a6552), 0., SMOOTH, false);
            let k = base + v3(4.4 + 0.9 * sin(t * 0.5), 6.6 + 0.6 * sin(t * 0.83), -2.4 + 1.1 * sin(t * 0.37)); let side = v3(cos(t * 0.31), 0.25 * sin(t * 1.3), sin(t * 0.31)).norm();
            let (red, sand) = (l.flat(g, k, rgb(0xa8483a)), l.flat(g, k, rgb(0xd8c08a))); let p = [k, k + v3(-0.35, 1.25, 0.2), k + side * 1.1, k + v3(0.35, -1.7, -0.2), k - side * 1.1].map(|p| g.project(p, red));
            for i in 0..4 { let c = if i & 1 == 0 { sand } else { red }; let f = |s: Sv| Sv { c, ..s }; g.tri::<OPAQUE>(f(p[0]), f(p[i + 1]), f(p[1 + (i + 1) % 4]), false); }
            let line = base + up * 1.25; for i in 1..9 { let f = i as f32 / 9.; g.dot(line.lerp(k, f) - up * (1.1 * f * (1. - f)), 1, rgb(0xcfc6b0)); }
            let mut a = k + v3(0.35, -1.7, -0.2); for i in 0..4 { let b = a + v3(0.36 + 0.16 * sin(t * 2. + i as f32), -0.4, 0.2 * sin(t * 2.6 + i as f32 * 1.1)); let c = if i & 1 == 0 { red } else { sand }; let (p, q, w) = (g.project(a, c), g.project(b + side * 0.16, c), g.project(b - side * 0.16, c)); g.tri::<OPAQUE>(p, q, w, false); a = b; }
        }
        if here(g, ISLET - up * 1.5, 3.2, 80.) { post(g, l, ISLET - up * 3.4, ISLET, 0.2, ISLET_R, rgb(0x74645a), 0., STONY, false); post(g, l, ISLET - up * 0.02, ISLET, ISLET_R, ISLET_R + 0.05, self.grass(ISLET), 0., SMOOTH, true); }
    }
    /// Grass, reeds, barley and flowers bend with the wind. They grow on a grid that follows the camera, so the meadow is equally thick everywhere.
    #[cfg_attr(target_arch = "arm", unsafe(link_section = ".text.yard"))] #[inline(never)] fn tufts(&self, g: &mut Gfx, l: &Lit, t: f32) {
        // For each kind of ground: how many spots in 16 have a tuft, how tall it is in sixteenths, and which colours it has.
        static KIND: [(u8, u8, u8); KINDS] = [(12, 16, 0), (14, 22, 0), (12, 16, 0), (2, 11, 0), (0, 0, 0), (2, 13, 0), (1, 16, 1), (11, 18, 2), (16, 37, 3), (11, 34, 4), (2, 13, 5), (16, 18, 0), (0, 0, 0)];
        static INK: [[u32; 4]; 6] = [[0x748f48, 0x5c7a38, 0x9c8244, 0xc4ced8], [0xb09a58; 4], [0x4c6e38, 0x3c5c2e, 0x86683a, 0xa8b8bc], [0xa8b04e, 0xdcb850, 0xbe9450, 0xd8dce0], [0x62784a, 0x566e40, 0x7c6e44, 0xa8b4b4], [0x7a88a0; 4]];
        let half = W as f32 * 0.5 * recip(g.focal); let (cx, cz) = (floor((g.eye.x + g.fw.x * 7.5) * (1.0 / 1.5)) as i32, floor((g.eye.z + g.fw.z * 7.5) * (1.0 / 1.5)) as i32);
        for k in 0..121i32 {
            let (gx, gz) = (cx + k % 11 - 5, cz + k / 11 - 5); let i = ((gx + 64) * 131 + gz + 64) as u32; let (x, z) = ((gx as f32 + hash(i + 7)) * 1.5, (gz as f32 + hash(i + 13)) * 1.5);
            let (dx, dz) = (x - g.eye.x, z - g.eye.z); let d = dx * dx + dz * dz; let ahead = dx * g.fw.x + dz * g.fw.z; if d > 185. || ahead < 0.8 || abs(dx * g.rt.x + dz * g.rt.z) > ahead * half + 0.1 { continue; }
            let kind = KIND[if x * x + z * z < 400. { 0 } else { self.kind(x, z) as usize }]; if hash(i) * 16. < 16. - kind.0 as f32 || wet(x, z, 0.3) { continue; } let Some(y) = self.grid.height(x, z) else { continue };
            let c = rgb(INK[kind.2 as usize][if self.mix(x, z) < 0.5 { self.prev } else { self.season } as usize & 3]); let p = v3(x, y, z); let c = l.flat(g, p, c); let tall = kind.1 as f32 * (1. / 16.);
            tuft(g, p, (0.26 + 0.2 * hash(i + 90)) * clamp((190. - d) * 0.02, 0., 1.) * tall, 0.10 * sin(t * 2.2 + x) * tall.min(1.6), (pack(c * 0.62), pack(c * 1.2)));
            if i % 3 == 0 && self.season < 2 && kind.1 < 23 && kind.0 > 8 { g.dot(p + v3(0., 0.4 * tall, 0.), 2, SONG_COL[(i % 5) as usize]); }
        }
    }
    /// The rock faces of the gap round Glassmere, of the Sky Well and of the rim, as plain walls that get darker towards the clouds.
    #[inline(never)] pub(super) fn walls(&self, g: &mut Gfx) {
        let l = Lit::new(g); let glass = REGIONS[GLASS].at; let lift = 1.0 + 0.7 * (1.0 - g.env.sun.x.min(1.0));
        // First number and how many, the middle, from how far one sees it, how deep it goes, how far in its foot lies, and whether it faces the middle.
        for (from, many, c, far, deep, foot, inward) in [(RIMS + WELLS, GAPS, glass, 60f32, 9f32, 0.6f32, false), (RIMS + WELLS + GAPS, GAPS, glass, 60., 9., 0.6, true), (RIMS, WELLS, ISLET, 60., 7., -0.6, true), (0, RIMS, V3::default(), 60., 16., -9., false)] {
            let far = far.min(g.end); let (ex, ez) = (g.eye.x - c.x, g.eye.z - c.z); let r = sqrt(ex * ex + ez * ez); let q = rim(from); let size = if from == 0 { 124. } else { sqrt((q.x - c.x) * (q.x - c.x) + (q.z - c.z) * (q.z - c.z)).min(27.) }; if r > size + far || from == 0 && r < COAST_MIN - 7. && g.eye.y > -1.5 || !inward && from > 0 && r < size { continue; }
            let mut j = 0; let mut last: Option<(usize, [Sv; 2])> = None; while j < many {
                let i = j; let a = rim(from + i); let d = g.eye - a; let dd = d.x * d.x + d.z * d.z; let step = if i & 1 == 0 && dd > 14. * 14. && rim(from + i + 1).y > -50. { 2 } else { 1 }; j += step; let k = (i + step) % many;
                let s = (d.x * (a.x - c.x) + d.z * (a.z - c.z)) * if inward { -1. } else { 1. }; if s < 0. || dd > far * far || a.y < -50. { continue; } let b = rim(from + k); if b.y < -50. || !g.sees((a + b) * 0.5 - v3(0., 3., 0.), 5.4) { continue; }
                let col = |g: &Gfx, k: usize, p: V3| { let o = (p - c).norm(); let n = hash((from + k) as u32 * 131) - 0.5; let q = v3(p.x + o.x * (foot + n), p.y - deep, p.z + o.z * (foot + n)); let rock = rgb(0x86766a) * (lift * (0.85 + 0.5 * n)); [g.project(p - v3(0., 0.05, 0.), l.flat(g, p, rock)), g.project(q, l.flat(g, q, rock * 0.55))] };
                let p = match last { Some((n, p)) if n == i => p, _ => col(g, i, a) }; let q = col(g, k, b); g.tri::<OPAQUE>(p[0], q[0], q[1], false); g.tri::<OPAQUE>(p[0], q[1], p[1], false); last = Some((k, q));
            }
        }
    }
}
/// Stars, sun, moon and clouds. On a white sky nothing white shows, so there the glow is left out and clouds are mostly their shaded bellies.
#[inline(never)] pub(super) fn heavens(g: &mut Gfx, t: f32, day: f32, night: f32) {
    let c = g.env.zenith.lerp(v3(255., 250., 225.), night); if night > 0.05 { for i in 0..50u32 { let (a, e) = (hash(i + 7) * TAU, 0.05 + 1.1 * hash(i + 900)); let f = cos(e); star(g, v3(cos(a) * f, sin(e), sin(a) * f), c); } }
    let a = day * TAU; for (a, r, c) in [(a, 8., rgb(0xfff3c4)), (a + PI, 9., rgb(0xeef0ff))] { if r > 8.5 && night <= 0.2 { continue; }
        let d = v3(cos(a) * 60.0, sin(a) * 34.0 + 8.0, 52.0); let s = g.project(g.eye + d, c); if s.w == 0. { continue; } let r = r * SF; if r > 7.2 { puff(g, s.x, s.y, r * 1.7, r * 1.7, g.env.zenith.lerp(c, 0.3), g.env.zenith.lerp(c, 0.3)); } puff(g, s.x, s.y, r, r, c, c); }
    // A slow sea of clouds around the land and below its rim, some high in the sky, and a few drifting under the Sky Well.
    let light = g.env.sun + g.env.sky_amb; let lit = v3(212., 210., 206.).mulv(light).lerp(g.env.horizon, 0.35); let dim = lit.lerp(g.env.abyss, 0.75);
    for i in 0..20u32 {
        let under = i >= 18; let a = i as f32 * TAU / 18.0 + t * 0.004 + hash(i) * 0.3; let (cs, sn) = (cos(a), sin(a)); let r = 138.0 + 26.0 * hash(i + 40);
        let p = if under { ISLET + v3(9.0 * sin(t * 0.03 + i as f32 * 1.7), 0., 9.0 * cos(t * 0.023 + i as f32 * 2.3)) } else { v3(r * cs, 0., r * sn) }; let d = p - g.eye; let z = d.dot(g.fw); if z < 4. || abs(d.dot(g.rt)) > z * (W as f32 * 0.5) * recip(g.focal) + 14. { continue; }
        let y = -12.0 + 6.0 * hash(i + 80) + if under { -8.0 } else if i % 3 == 0 { 34.0 + 10.0 * hash(i + 90) } else { 0.0 };
        // Most of the low ones are hidden behind the rim or, under the well, below the land: see how high the view towards the cloud's top passes over it.
        if under { let d = ISLET - g.eye; if d.x * d.x + d.z * d.z > 30. * 30. { continue; } }
        else { let e = g.eye; let flat = sqrt(d.x * d.x + d.z * d.z).max(1.); let k = recip(flat); let b = (e.x * d.x + e.z * d.z) * k; let q = b * b + COAST_MIN * COAST_MIN - e.x * e.x - e.z * e.z; if q > 0. && { let t = sqrt(q) - b; t > 1. && t < flat && e.y + (y + 6.5 - e.y) * t * k < -0.2 } { continue; } }
        let s = (3.0 + 2.8 * hash(i + 20)) * if under { 1.0 } else { 2.6 }; let k = g.focal * recip(z); let (x, y) = (W as f32 * 0.5 + d.dot(g.rt) * k, g.cy - (y - g.eye.y) * k); let s = s * k;
        for (u, v, r) in [(-0.75f32, 0.05f32, 0.5f32), (0.7, 0.02, 0.55), (0.05, -0.12, 0.85)] { let h = hash(i * 9 + (r * 20.) as u32) * 0.3; puff(g, x + u * s * 1.4, y + v * s, s * (r + h) * 1.1, s * (r + h) * 0.62, lit, dim); }
    }
}
