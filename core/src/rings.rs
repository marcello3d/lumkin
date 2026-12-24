//! What five of the seven ways in look like: thistle fluff, sleeping ferns, canyon walls with a rockfall, yawning pools, and crystals with a
//! singing gate; closed, opening, and at rest once the land's story is told. Also boom-nuts, and the glow of a Little Sunrise.
//! The rules are in `path.rs`. A rim is over a hundred metres round, so it is made of pieces: well shaped near the eye, a few triangles far off,
//! none where there is no ground. Solid things are drawn before the pet (`draw_rings`), see-through ones after it (`draw_haze`).
use super::*;
use crate::tex::STONE;

const UP: V3 = v3(0., 1., 0.);
/// For the simulator: what a frame costs without any of this.
#[cfg(feature = "count")] pub static OFF: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
fn off() -> bool { #[cfg(feature = "count")] { OFF.load(core::sync::atomic::Ordering::Relaxed) } #[cfg(not(feature = "count"))] { false } }

/// A spot on the rim: the ground there, the ways out and along (to the left, seen from the middle), how far the eye is, and how high things may stand:
/// 1, or less where they would hide the pet from the eye, and at the far end of sight.
#[derive(Clone, Copy)] struct Spot { p: V3, o: V3, s: V3, d: f32, h: f32 }
/// One rim as this picture sees it.
struct Rim { c: V3, r: f32, gate: f32, see: f32, hide: f32, /** 0 when the pet is in the gate, where the posts may stay, 1 beside an unbroken wall. */ solid: f32, half: f32, pet: V3, dp: f32, /** A shut wall hides the far side of its own ring from anyone low down outside. */ shut: bool }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// Where a path runs into the rim away from the gate, as angles.
const ENDS: [[f32; 2]; LANDS] = [[9.; 2], [9.; 2], [9.; 2], [1.302, -1.449], [3.084, 0.133], [-0.113, -1.979], [1.83, -0.331], [-2.569, 1.333]];
/// Slow pulse from 0 to 1 and back, `at` in turns.
fn pulse(at: f32) -> f32 { 0.5 - 0.5 * cos(at * TAU) }
/// How big a metre is on the screen at this distance along the view.
fn scale(g: &Gfx, p: V3) -> f32 { g.focal * recip((p - g.eye).dot(g.fw).max(NEAR)) }
/// A soft ball of dust or fluff, `r` metres wide.
fn puff(g: &mut Gfx, p: V3, r: f32, c: V3) { let q = g.project(p, c); if q.w <= 0. || r <= 0. { return; } let r = r * scale(g, p); if r < 0.8 || q.x < -r || q.x > W as f32 + r || q.y < -r || q.y > H as f32 + r { return; } let c = g.fog(p, c); g.disc(q.x, q.y, r.min(34. * SF), c, 2, q.w as u16); }
/// Something pale and soft in the light of the hour.
fn pale(g: &Gfx, c: V3) -> V3 { let l = g.env.sky_amb + g.env.gnd_amb * 0.3 + g.env.sun * 0.62; c.mulv(l) }

impl Game {
    /// None when the whole rim is out of sight.
    fn rim(&self, g: &Gfx, k: usize, see: f32) -> Option<Rim> {
        let c = REGIONS[k].at; let r = REGIONS[k].r + path::RIM; let e = flat(g.eye, c) - r; if e > see || !g.sees(v3(c.x, 1.5, c.z), r + 3.) { return None; }
        // The rim stands between the eye and the pet when one is inside and the other is not, or when both are outside and it bulges in between them.
        let least = { let (a, b) = (self.pos - c, g.eye - self.pos); let (a, b) = (v3(a.x, 0., a.z), v3(b.x, 0., b.z)); let t = clamp(-a.dot(b) * recip(b.dot(b).max(0.01)), 0.1, 1.); let q = a + b * t; sqrt(q.dot(q)) - r };
        let p = flat(self.pos, c) - r; let near = flat(self.pos, g.eye) < 11.; let hide = if !near { 0. } else if p < 0. { smooth(-2., -0.6, e) * smooth(0., -0.8, p) } else { smooth(0.9, 0.2, least) * smooth(0., 0.5, p) };
        let o = self.pos - g.eye; let gate = atan2(GATE[k].z - c.z, GATE[k].x - c.x); let solid = smooth(1.7, 2.8, abs(wrap_angle(atan2(self.pos.z - c.z, self.pos.x - c.x) - gate)) * r); Some(Rim { c, r, gate, see, hide, solid, half: W as f32 * 0.5 * recip(g.focal), pet: self.pos, dp: o.dot(g.fw), shut: self.closed(k) && e > 0.8 && k != THISTLE && k != FEN && hide < 0.01 })
    }
    /// The spot at angle `a`, or None when it is out of sight or there is no ground. `wide` is how far a piece reaches to either side.
    fn spot(&self, g: &Gfx, m: &Rim, a: f32, wide: f32) -> Option<Spot> {
        let o = v3(cos(a), 0., sin(a)); let p = m.c + o * m.r; let e = v3(p.x - g.eye.x, 0., p.z - g.eye.z); let d2 = e.dot(e); if d2 > m.see * m.see { return None; }
        #[cfg(feature = "mono")] let wide = if g.film { 1e3 } else { wide };
        let z = e.dot(g.fw); let x = e.dot(g.rt); if z < -wide || abs(x) > z.max(0.) * m.half + wide * 1.3 { return None; }
        if m.shut && e.dot(o) > 4. && g.eye.y < 5. { return None; } let y = self.world.ground(p.x, p.z)?; let p = v3(p.x, self.world.seat(g, v3(p.x, y, p.z)), p.z); let d = sqrt(d2);
        let mut h = smooth(m.see, m.see * 0.86, d);
        if m.hide > 0. { let q = m.pet - g.eye; let aside = abs(x - q.dot(g.rt) * z * recip(m.dp.max(0.5))); h *= 1. - 0.9 * m.hide * clamp((m.dp - z + lerp(0.3, 2.6, m.solid)) * 0.8, 0., 1.) * clamp((lerp(2., 4.4, m.solid) - aside) * 0.8, 0., 1.); }
        Some(Spot { p, o, s: v3(-o.z, 0., o.x), d, h })
    }
    /// How far round the rim a place is from where the pet stood when the way in opened.
    fn spread(&self, a: f32, m: &Rim) -> f32 { abs(wrap_angle(a - self.path.thru_a)) * m.r }
    /// How far this way in has opened, `along` metres from there: the change runs round the ring at `speed`.
    fn opened(&self, k: usize, along: f32, speed: f32, secs: f32) -> f32 { if self.closed(k) { 0. } else if self.path.thru as usize == k { smooth(0., secs, self.path.thru_t - along * recip(speed)) } else { 1. } }

    pub(super) fn draw_rings(&self, g: &mut Gfx, night: f32) {
        if self.room > 0 || self.scene != Scene::Play || off() { return; }
        if let Some(m) = self.rim(g, THISTLE, 30.) { self.fluff(g, &m); }
        if let Some(m) = self.rim(g, WOOD, 36.) { self.ferns(g, &m); }
        if let Some(m) = self.rim(g, DUNES, 56.) { self.canyon(g, &m); self.rockfall(g, &m); }
        if let Some(m) = self.rim(g, FEN, 30.) { self.pools_of_sleep(g, &m, night); }
        if let Some(m) = self.rim(g, SHARD, 46.) { self.crystals(g, &m, night); self.crystal_gate(g, &m, night); }
        self.nuts(g);
    }
    /// Everything soft and see-through, over the pet and the water.
    pub(super) fn draw_haze(&self, g: &mut Gfx, night: f32) {
        if self.room > 0 || self.scene != Scene::Play || off() { return; }
        if let Some(m) = self.rim(g, THISTLE, 24.) { self.fluff_flies(g, &m); }
        if let Some(m) = self.rim(g, FEN, 24.) { self.sleepy_bubbles(g, &m); }
        self.boom_looks(g); self.sunrise(g, night);
    }

    // ---- Thistledown: fluff that cannot settle ----
    /// How high the fluff lies at an angle: chest-high, then low, then a soft hem along the meadow. No two heaps are alike.
    fn drift(&self, m: &Rim, a: f32, i: usize) -> f32 { let u = self.opened(THISTLE, self.spread(a, m), 14., 1.6); let k = hash(i as u32 + 1200); lerp(0.36 + 0.62 * k, if self.done(THISTLE) { 0.1 + 0.12 * k } else { 0.2 + 0.24 * k }, u) }
    /// Someone running has just stirred it all up: 0 to 1, close to the pet.
    fn stirred(&self, p: V3) -> f32 { if self.path.back as usize == THISTLE && self.path.back_t < 2.4 { smooth(2.4, 1., self.path.back_t) * smooth(0., 0.25, self.path.back_t) * smooth(4.5, 1., flat(p, self.pos)) } else { 0. } }
    #[inline(never)]
    fn fluff(&self, g: &mut Gfx, m: &Rim) {
        let t = self.t; let rest = self.done(THISTLE); const FUZZ: u8 = TEXTURED + crate::tex::FUR;
        const ACROSS: [(f32, f32); 5] = [(-1.35, -0.1), (-0.8, 0.66), (0., 1.), (0.8, 0.66), (1.35, -0.1)]; const WHITE: V3 = rgb(0xe0d6d8); const SHADE: V3 = rgb(0x9c8aa6);
        let mut old: Option<([Sv; 5], f32)> = None;
        for i in 0..=HEAPS {
            let j = (i % HEAPS) as u32; let a = heap_at(m, i); let Some(q) = self.spot(g, m, a, 2.) else { old = None; continue; }; let fine = q.d < 11.;
            let mut row = [Sv::default(); 5]; let h = self.drift(m, a, j as usize) * q.h * (1. + 0.05 * sin(t * 0.9 + j as f32 * 1.3)); let bend = 0.7 * (hash(j + 1230) - 0.5);
            // Where the land ends, the last heap runs out thin and low.
            let last = q.d < 24. && [1.7f32, -1.7].into_iter().any(|e| { let p = q.p + q.s * e; self.world.ground(p.x, p.z).is_none() }); let (h, wide) = if last { (h * 0.2, 0.4) } else { (h, 1.) };
            for (n, (x, y)) in ACROSS.into_iter().enumerate() {
                if !fine && n & 1 == 1 { continue; }
                let reach = x * wide * (0.8 + 0.3 * hash(j * 5 + n as u32 + 1300)) + bend * wide; let mut p = q.p + q.o * reach; if q.d < 30. { for k in [0.5, 0.2, 0.] { if self.world.ground(p.x, p.z).is_some() { break; } p = q.p + q.o * (reach * k); } } let y0 = if n == 2 || !fine { q.p.y - 0.12 * (n != 2) as u8 as f32 } else { self.world.floor(p.x, p.z) };
                // It parts around whoever wades in it, and heaps up when it is stirred.
                let e = flat(p, self.pos); let y = if y > 0. { y * h * (1. - 0.55 * smooth(1.8, 0.4, e)) * (1. + 0.4 * self.stirred(p)) } else { y };
                let p = v3(p.x, y0 + y, p.z); let nn = (q.o * (x * 0.9) + UP + q.s * (0.9 * (hash(j * 3 + n as u32) - 0.5))).norm(); let c = SHADE.lerp(WHITE, clamp(0.12 + 1.3 * y, 0., 1.)); row[n] = g.vert(p, nn, c).uv((i * 620) as i32 as i16, (n * 300) as i16);
            }
            // A column with only every other point still needs them all beside a finer one.
            if !fine { for n in [1usize, 3] { let (a, b) = (row[n - 1], row[n + 1]); if a.w > 0. && b.w > 0. { row[n] = Sv { x: (a.x + b.x) * 0.5, y: (a.y + b.y) * 0.5, w: (a.w + b.w) * 0.5, c: (a.c + b.c) * 0.5, u: a.u, v: (a.v + b.v) / 2 }; } } }
            if let Some((o, d)) = old { let step = if fine || d < 11. { 1 } else { 2 }; let mode = if q.d < 16. { FUZZ } else { OPAQUE }; let mut n = 0; while n < 4 { g.tri_mode(mode, &o[n], &row[n], &row[n + step], false); g.tri_mode(mode, &o[n], &row[n + step], &o[n + step], false); n += step; } }
            old = Some((row, q.d));
        }
        const T: usize = 42; for i in 0..T {
            let j = i as u32; let a = m.gate + (i as f32 + 0.25 + 0.5 * hash(j + 1400)) * (TAU / T as f32); let Some(q) = self.spot(g, m, a, 1.2) else { continue }; if q.d < 1.6 || q.d > 20. && i & 1 == 0 { continue; }
            let p = q.p + q.o * (1.9 * (hash(j + 1460) - 0.5)); let h = (1.35 + 0.95 * hash(j + 1500)) * q.h; if h < 0.45 { continue; } let sway = v3(0.07 * sin(t * 1.3 + j as f32), 0., 0.05 * cos(t * 1.1 + j as f32 * 2.)); thistle(g, v3(p.x, self.world.floor(p.x, p.z), p.z), h, sway, j, q.d, rest);
        }
    }
    #[inline(never)]
    fn fluff_flies(&self, g: &mut Gfx, m: &Rim) {
        let k = THISTLE; let t = self.t; let rest = self.done(k); let white = pale(g, rgb(0xece4ee)); let shut = self.closed(k);
        // Soft tops on the nearest heaps, so that they look like down and not like snow.
        for i in 0..HEAPS * 2 { let j = i as u32; let k = i / 2; let f = 0.25 + 0.5 * (i & 1) as f32; let a = heap_at(m, k) + f * (TAU / HEAPS as f32); let Some(q) = self.spot(g, m, a, 0.8) else { continue }; if q.d > 13. || q.d < 1.4 { continue; }
            let h = lerp(self.drift(m, a, k), self.drift(m, a, (k + 1) % HEAPS), f) * q.h; let p = q.p + q.o * (1.1 * (hash(j + 1700) - 0.5)); let e = flat(p, self.pos); if e < 0.8 { continue; } let up = 1. + self.stirred(p); puff(g, p + UP * (h * 0.86 * up), h * (0.5 + 0.3 * hash(j + 1720)) * smooth(13., 10., q.d) * up, white); }
        // Seeds on their little parachutes: many while the fluff is restless, a few afterwards.
        for i in 0..if shut { 16u32 } else if rest { 5 } else { 9 } { let f = t * (0.07 + 0.05 * hash(i + 1800)) + hash(i + 1820); let n = floor(f); let f = f - n; let a = (hash(i * 31 + n as u32 * 17 + 5) - 0.5) * 1.1; let e = atan2(g.eye.z + g.fw.z * 7. - m.c.z, g.eye.x + g.fw.x * 7. - m.c.x);
            let Some(q) = self.spot(g, m, e + a, 1.) else { continue }; if q.d > 17. { continue; } let p = q.p + q.o * (2.6 * (hash(i + 1840) - 0.5) + 0.6 * sin(t * 0.7 + i as f32)) + q.s * (1.5 * f) + UP * (0.5 + 2.2 * f); let z = scale(g, p); g.speck(p, (0.05 * z).max(0.8) * smooth(0., 0.1, f) * smooth(1., 0.85, f), white); g.dot(p - UP * 0.09, 1, rgb(0x8a7460)); }
        // Achoo: a great soft cloud of it.
        if self.path.back as usize == k && self.path.back_t < 2.2 { let f = self.path.back_t; let o = v3(self.pos.x - m.c.x, 0., self.pos.z - m.c.z).norm(); let s = v3(-o.z, 0., o.x);
            for i in 0..9u32 { let (a, b) = (hash(i + 1900) - 0.5, hash(i + 1920)); let go = 1. - (1. - f / 2.2) * (1. - f / 2.2); let p = self.pos - o * (0.9 + 0.7 * b) + s * (a * (2.2 + 2.4 * go)) + UP * (0.25 + (0.7 + 1.5 * b) * go); puff(g, p, (0.3 + 0.5 * go) * smooth(2.2, 1.2, f) * (0.7 + 0.5 * b), white); } }
    }

    // ---- Deepwood: ferns that think it is night ----
    #[inline(never)]
    fn ferns(&self, g: &mut Gfx, m: &Rim) {
        const N: usize = 66; let k = WOOD; let t = self.t; const LEAFY: [[V3; 2]; 4] = [[rgb(0x6aa450), rgb(0xc8dc78)], [rgb(0x4e8e42), rgb(0xb4d066)], [rgb(0xa8743a), rgb(0xe8b45c)], [rgb(0x7ca298), rgb(0xdcecec)]];
        let mut last: Option<(Spot, f32, V3, V3)> = None;
        // Once round and one more, so that the hedge closes across the gate, too.
        for turn in 0..=N {
            let i = turn % N; let a = m.gate + (i as f32 + 0.5) * (TAU / N as f32); let Some(q) = self.spot(g, m, a, 2.6) else { last = None; continue; }; let j = i as u32; let along = self.spread(a, m);
            let u = self.opened(k, along, 15., 1.5); let wave = if self.path.thru as usize == k && self.path.thru_t < 8. { let f = self.path.thru_t - along * (1. / 15.); smooth(-0.1, 0.4, f) * smooth(2.2, 0.8, f) } else { 0. };
            let (x, z) = (q.p.x, q.p.z); let (c, tip) = (self.world.tint(&LEAFY, 0, x, z), self.world.tint(&LEAFY, 1, x, z)); let n = (v3(g.eye.x - x, 0., g.eye.z - z).norm() * lerp(1., 0.3, u) + UP).norm(); let gold = rgb(0xd8ff90);
            let lit = |g: &Gfx, c: V3| { let s = g.shade(q.p + UP, n, c); s.lerp(g.fog(q.p, gold), wave * 0.55) }; let (root, mid, hi) = (lit(g, c * 0.62), lit(g, c * (0.95 + 0.3 * hash(j + 2000))), lit(g, tip));
            // The dark thicket at their feet, while they are shut.
            let (low, high) = (lit(g, c * 0.38), lit(g, c * 0.95));
            if let Some((o, w, lo, hi)) = last { let hh = 1.9 * (1. - u.max(w)); if hh > 0.1 && q.d > 1. {
                const BUSH: u8 = TEXTURED + crate::tex::LEAF; let mode = if q.d < 22. { BUSH } else { OPAQUE }; let u0 = (i as i16).wrapping_mul(700);
                let foot = |g: &Gfx, p: V3, c: V3, u: i16| g.project(p - UP * 0.25, c).uv(u, 700); let top = |g: &Gfx, f: f32, y: f32, n: u32| { let p = o.p.lerp(q.p, f) + q.o * (0.5 * (hash(j * 4 + n + 2060) - 0.5)); g.project(p + UP * (hh * q.h * (y + 0.24 * hash(j * 4 + n + 2050))), hi.lerp(high, f) * (0.8 + 0.4 * hash(j * 4 + n + 2070))).uv(u0.wrapping_add((f * 700.) as i16), 0) };
                // Both ends are shared with the neighbours, so that it is one long hedge.
                let end = |g: &Gfx, s: &Spot, c: V3, j: u32, u: i16| g.project(s.p + UP * (hh * s.h * (0.6 + 0.3 * hash(j + 2055))), c * 0.85).uv(u, 0);
                let (a, b, l, r) = (foot(g, o.p, lo, u0), foot(g, q.p, low, u0.wrapping_add(700)), end(g, &o, hi, (j + N as u32 - 1) % N as u32, u0), end(g, &q, high, j, u0.wrapping_add(700)));
                if q.d < 15. { let (m1, m2) = (top(g, 0.3, 0.86, 1), top(g, 0.7, 0.8, 2)); g.tri_mode(mode, &a, &l, &m1, false); g.tri_mode(mode, &a, &m1, &m2, false); g.tri_mode(mode, &a, &m2, &b, false); g.tri_mode(mode, &b, &m2, &r, false); }
                else { let m = top(g, 0.5, 0.85, 1); g.tri_mode(mode, &a, &l, &m, false); g.tri_mode(mode, &a, &m, &b, false); g.tri_mode(mode, &b, &m, &r, false); }
            } }
            last = Some((q, u, low, high)); if q.d < 1.3 || turn == N { continue; }
            // Far off, every other one is small, and further off it is gone.
            let q = Spot { h: q.h * if i & 1 == 1 { smooth(22., 16., q.d) } else { 1. }, ..q }; if q.h < 0.05 { continue; }
            // Beside a path they lean over it from both sides, like a gate of leaves.
            let mut side = if i & 1 == 0 { 1.0f32 } else { -1. }; let mut arch = 0.; for e in [m.gate, ENDS[k][0], ENDS[k][1]] { let o = wrap_angle(a - e) * m.r; if abs(o) < 3. { arch = smooth(3., 1.8, abs(o)); side = if o > 0. { -1. } else { 1. }; } }
            let way = (q.s * (side * (0.55 + arch)) + q.o * ((hash(j + 2100) - 0.5) * 1.6 * (1. - arch * 0.8))).norm(); let long = (4. + 1. * hash(j + 2150)) * q.h * (1. + 0.25 * arch * u); let breeze = 0.03 * sin(t * 0.8 + j as f32 * 1.7) + wave * 0.1 * sin(t * 9. + j as f32);
            // In front of the feet of the path itself they stand aside.
            let root_at = q.p - way * (0.35 * u + 0.9 * arch * u) - UP * 0.1; let level = if q.d < 7. { 0 } else if q.d < 12.5 { 1 } else { 2 };
            #[cfg(feature = "mono")] { let two = q.d < 6. && u < 0.5; piece(g, 300 + i as u32, (u * 10.) as u32 | (two as u32) << 4, if wave > 0. { 1 } else { 12 }, &q, &mut |g| { frond(g, root_at, way, u, long, breeze, level, [root, mid, hi]);
                if two { let w2 = (q.o * if j & 2 == 0 { 0.8 } else { -0.8 } - way * 0.5).norm(); frond(g, q.p + q.s * 0.55 - UP * 0.1, w2, u, long * 0.68, -breeze, 1, [root, mid * 0.92, hi * 0.9]); } }); }
            #[cfg(not(feature = "mono"))] frond(g, root_at, way, u, long, breeze, level, [root, mid, hi]);
            if !MONO && q.d < 6. && u < 0.5 { let w2 = (q.o * if j & 2 == 0 { 0.8 } else { -0.8 } - way * 0.5).norm(); frond(g, q.p + q.s * 0.55 - UP * 0.1, w2, u, long * 0.68, -breeze, 1, [root, mid * 0.92, hi * 0.9]); }
        }
    }

    // ---- Amber Dunes: a canyon that the wind has carved ----
    /// The wall at step `i`, on the side the eye is on: its points from the foot to the lip.
    fn strata(&self, g: &Gfx, i: usize, n: usize, q: &Spot, side: f32, lone: bool) -> [Sv; 6] {
        // How thick, how high, which way it faces, and the colour of each layer.
        const ROW: [(f32, f32, f32, V3); 6] = [(0.72, -0.5, 0.5, rgb(0xd8a870)), (0.42, 0.55, 0.3, rgb(0xb4663c)), (0.38, 1.5, -0.15, rgb(0xdc9c60)), (0.58, 2.6, -0.4, rgb(0xb86c42)), (0.86, 3.75, -0.1, rgb(0xe4ac6c)), (0.5, 4.6, 0.9, rgb(0xeec48c))];
        let f = i as f32; let end = if i == 0 { -1. } else if i == n { 1. } else { 0f32 }; let tall = q.h * (1. + 0.13 * sin(f * 0.83 + 1.) + 0.08 * sin(f * 2.1)) * if lone { 0.55 } else { 1. }; let mut v = [Sv::default(); 6];
        for (k, (w, y, up, c)) in ROW.into_iter().enumerate() { let r = k as f32; let flute = sin(f * 2.4 + r * 0.6); let y = if k == 0 { y } else { (y + 0.16 * sin(f * 1.3 + r * 0.8)) * tall }; let w = w + 0.13 * flute;
            // Beside the gate the lips lean towards each other.
            let p = q.p + q.o * (side * w) + q.s * (end * 0.028 * y * y) + UP * y; let nn = (q.o * side + UP * up + q.s * (0.45 * cos(f * 2.4 + r * 0.6))).norm(); let s = g.shade(p, nn, c); v[k] = g.project(p, s).uv((f * 700.) as i32 as i16, (y * 260.) as i16); }
        // Layers that are left out further off have slid into line with their neighbours before that, so nothing jumps and no crack shows.
        let near = smooth(13., 10., q.d); if near < 1. { for k in [1usize, 3] { let (a, b, c) = (v[k - 1], v[k + 1], v[k]); if a.w > 0. && b.w > 0. { let f = |a: f32, b: f32, c: f32| lerp((a + b) * 0.5, c, near); v[k] = Sv { x: f(a.x, b.x, c.x), y: f(a.y, b.y, c.y), w: f(a.w, b.w, c.w), c: ((a.c + b.c) * 0.5).lerp(c.c, near), ..c }; } } }
        v
    }
    #[inline(never)]
    fn canyon(&self, g: &mut Gfx, m: &Rim) {
        const N: usize = 54; const OPEN: f32 = 0.113; let k = DUNES; let at = |i: usize| m.gate + OPEN + (TAU - 2. * OPEN) * i as f32 * (1. / N as f32);
        let ground = |i: isize| i < 0 || i > N as isize || { let a = at(i as usize); self.world.ground(m.c.x + m.r * cos(a), m.c.z + m.r * sin(a)).is_some() };
        let mut old: Option<(Spot, f32, [Sv; 6], bool)> = None;
        for i in 0..=N {
            let Some(q) = self.spot(g, m, at(i), 3.4) else { old = None; continue; }; let lone = !ground(i as isize - 1) || !ground(i as isize + 1); let side = |q: &Spot| if (g.eye - q.p).dot(q.o) > 0. { 1.0f32 } else { -1. }; let s = side(&q); let v = self.strata(g, i, N, &q, s, lone);
            if let Some((o, os, ov, olone)) = old { let ov = if os == s { ov } else { self.strata(g, i - 1, N, &o, s, olone) }; let d = q.d.min(o.d); self.sheet(g, &ov, &v, d);
                // The top, for whoever looks down on it.
                if g.eye.y > q.p.y + 4.4 * q.h { let (a, b) = (self.strata(g, i - 1, N, &o, -s, olone), self.strata(g, i, N, &q, -s, lone)); g.tri::<OPAQUE>(ov[5], v[5], b[5], false); g.tri::<OPAQUE>(ov[5], b[5], a[5], false); } }
            // The two cheeks of the gate, and the broken ends where the land stops.
            if q.d < 40. && (i == 0 || i == N || lone) { let w = self.strata(g, i, N, &q, -s, lone); self.sheet(g, &w, &v, q.d); }
            old = Some((q, s, v, lone));
        }
        // Where a path runs into the wall: stones that fell long ago, half under the sand.
        for (n, e) in ENDS[k].into_iter().enumerate() { let Some(q) = self.spot(g, m, e, 2.6) else { continue }; if q.d > 34. { continue; } for (j, (x, r, s)) in [(-0.9f32, 0.55f32, 0.5f32), (0.1, 0.7, 0.62), (0.95, 0.5, 0.42), (-0.3, -0.62, 0.56), (0.8, -0.55, 0.46)].into_iter().enumerate() { if r * (g.eye - q.p).dot(q.o) < 0. { continue; } let p = q.p + q.s * x + q.o * r; rock(g, v3(p.x, self.world.floor(p.x, p.z) + s * 0.3, p.z), s, (n * 8 + j) as u32, q.d, 0.); } }
    }
    /// A strip of wall between two of its steps; layers are left out with distance.
    fn sheet(&self, g: &mut Gfx, a: &[Sv; 6], b: &[Sv; 6], d: f32) {
        let rows: &[usize] = if d < 13. { &[0, 1, 2, 3, 4, 5] } else { &[0, 2, 4, 5] }; let mode = if d < 14. { TEXTURED + STONE } else { OPAQUE };
        for w in rows.windows(2) { let (l, h) = (w[0], w[1]); g.tri_mode(mode, &a[l], &b[l], &b[h], false); g.tri_mode(mode, &a[l], &b[h], &a[h], false); }
    }
    /// Boulders in the gate: along, up, out and size; where each of them comes to rest when it has been blown aside.
    #[inline(never)]
    fn rockfall(&self, g: &mut Gfx, m: &Rim) {
        const FALL: [([f32; 4], [f32; 4]); 9] = [([-1.15, 0.62, -0.55, 1.32], [-2.6, 0.18, 0.66, 0.62]), ([0.85, 0.5, -0.45, 1.12], [-3.6, 0.2, 0.6, 0.55]), ([1.95, 0.36, -0.1, 0.74], [2.55, 0.2, 0.65, 0.6]), ([0.05, 0.24, 0.3, 0.46], [3.5, 0.16, 0.6, 0.5]), ([-0.1, 1.55, -0.35, 0.9], [-2.7, 0.18, -0.64, 0.54]), ([1.4, 1.5, -0.2, 0.74], [2.7, 0.2, -0.64, 0.6]),
            ([-1.05, 1.95, -0.25, 0.62], [3.2, 0.7, 0.45, 0.36]), ([0.55, 2.4, -0.25, 0.6], [-3.1, 0.78, 0.4, 0.4]), ([-0.35, 0.3, -1.3, 0.6], [-3.8, 0.12, -0.6, 0.4])];
        let Some(q) = self.spot(g, m, m.gate, 4.) else { return }; if q.d > 46. { return; } let shut = self.closed(DUNES); let t = if shut { 0. } else if self.path.thru as usize == DUNES { self.path.thru_t } else { 99. };
        for (i, (a, b)) in FALL.into_iter().enumerate() {
            let f = clamp((t - 0.04 * i as f32) * (1. / 1.15), 0., 1.); if !shut && q.d > 28. && f >= 1. { break; } let e = 1. - (1. - f) * (1. - f); let l = |n: usize| lerp(a[n], b[n], e);
            let p = q.p + q.s * l(0) + q.o * (l(2) + 2.2 * f * (1. - f) * if i & 3 != 2 { 1. } else { -1. }); let y = self.world.floor(p.x, p.z).max(q.p.y - 0.6); rock(g, v3(p.x, y + l(1) * if shut { q.h } else { 1. } + (5. + 2.5 * hash(i as u32 + 2300)) * f * (1. - f), p.z), l(3), i as u32 + 40, if f < 1. { q.d } else { q.d * 1.7 }, 7. * f * (1. - f) + f * 2.);
        }
    }
    /// The bush of boom-nuts, and the nut the pet carries or has rolled.
    #[inline(never)]
    fn nuts(&self, g: &mut Gfx) {
        let t = self.t; let c = path::NUTS; let d = flat(c, g.eye);
        if d < 40. { let p = v3(c.x, self.world.floor(c.x, c.z), c.z); let p = v3(c.x, self.world.seat(g, p), c.z); if g.sees(p + UP * 0.6, 1.4) {
            for (i, (x, y, z, r)) in [(-0.25f32, 0.3f32, 0.1f32, 0.62f32), (0.35, 0.42, -0.12, 0.55)].into_iter().enumerate() { foliage(g, &M::trans(p + v3(x, y, z)), v3(r, r * 0.85, r), self.world.tint(&NUTTY, i, c.x, c.z), if d < 12. { 7 } else { 5 }, if d < 12. { 4 } else { 3 }, 2400 + i as u32); }
            const HANG: [(f32, f32, f32); 5] = [(0.5, 0.72, 0.45), (-0.62, 0.62, 0.34), (0.1, 1.0, -0.1), (-0.2, 0.3, 0.95), (0.72, 0.27, -0.55)]; for (i, (x, y, z)) in HANG.into_iter().enumerate() { if d > 22. && i > 2 { break; } let hop = 0.05 * smooth(0.9, 1., sin(t * 2.3 + i as f32 * 1.9)); boom_nut(g, &M::trans(p + v3(x, y + hop, z)).ry(i as f32 * 1.3).rz(0.3 * sin(i as f32 * 2.) + hop), 0.29, 0.25 + 0.75 * smooth(0.6, 1., sin(t * 2.3 + i as f32 * 1.9)), t + i as f32, d); }
        } }
        match self.path.nut {
            1 => { let k = stage_scale(self.stage); let q = self.pos + UP * ((1.62 + 0.03 * sin(self.walk * 2.)) * k + 0.24) + v3(sin(self.yaw), 0., cos(self.yaw)) * (0.4 * k); boom_nut(g, &M::trans(q).ry(self.yaw).rz(0.08 * sin(self.walk)), 0.34, 0.6, t, 0.); }
            2 => { let q = self.path.nut_at; let v = self.path.nut_v; let way = atan2(v.x, v.z); let hot = 1. - self.path.fuse * (1. / path::FUSE); let y = self.world.floor(q.x, q.z); shadow(g, v3(q.x, y + 0.04, q.z), 0.36, 0.9);
                let swell = 1. + 0.16 * hot * hot * (0.5 + 0.5 * sin(t * (14. + 22. * hot))); boom_nut(g, &M::trans(q + UP * 0.08).ry(way).rx(self.path.fuse * -5.5), 0.34 * swell, 1. + hot, t, 0.); }
            _ => {}
        }
    }
    /// The boom itself: a flash, a ball of fire that turns to dust, and chips of stone.
    #[inline(never)]
    fn boom_looks(&self, g: &mut Gfx) {
        let f = self.path.boom_t; if f > 3. { return; } let at = self.path.nut_at; if flat(at, g.eye) > 50. { return; } let grow = 1. - expn(f * 3.2);
        let hot = clamp(1. - f * 2.6, 0., 1.); let dust = pale(g, rgb(0xeeb67e)); let fire = rgb(0xffb040);
        for i in 0..11u32 { let a = i as f32 * 2.4; let b = hash(i + 2500); let r = (0.5 + 2.1 * b) * grow; let p = at + v3(cos(a) * r, (0.25 + 1.9 * hash(i + 2520)) * grow + 0.25 * f, sin(a) * r); puff(g, p, (0.5 + 1.1 * grow) * (0.7 + 0.5 * b) * smooth(3., 1.1 + b, f), dust.lerp(fire, hot * hot)); }
        if f < 0.6 { g.glow(at + UP * 0.4, 5. * (1. - f * 1.6), rgb(0xffd080) * (1. - f * 1.6)); }
        if f < 1.5 { for i in 0..16u32 { let a = hash(i + 2540) * TAU; let v = 2.2 + 4.5 * hash(i + 2560); let p = at + v3(cos(a) * v * f, (3.5 + 4.5 * hash(i + 2580)) * f - 6.5 * f * f, sin(a) * v * f); if p.y < self.world.floor(p.x, p.z) { continue; } let c = g.shade(p, UP, rgb(0xb87848)); g.speck(p, (0.09 * scale(g, p)).max(0.8), c); } }
        if f < 0.16 { g.fade((0.16 - f) * 5., rgb(0xfff4d8)); }
    }
    /// How far a boom shakes the picture.
    pub(super) fn shake(&self) -> V3 { let f = self.path.boom_t; if f > 0.6 || flat(self.path.nut_at, self.cam) > 40. { return V3::default(); } let k = (0.6 - f) * (0.6 - f) * 0.42; v3(k * sin(f * 71.), k * sin(f * 93. + 1.), k * sin(f * 63. + 2.)) }

    // ---- Croak Fen: pools that cannot stop yawning ----
    /// How wide pool `i` is yawning: one after the other, all the way round. The one that has just caught the pet yawns widest.
    fn yawn(&self, i: usize, a: f32, m: &Rim) -> f32 {
        let u = self.opened(FEN, self.spread(a, m), 14., 1.2); let f = self.t * 0.13 + i as f32 * 0.29; let f = f - floor(f); let y = smooth(0., 0.22, f) * smooth(0.5, 0.36, f);
        let met = self.path.back as usize == FEN && abs(wrap_angle(a - atan2(self.pos.z - m.c.z, self.pos.x - m.c.x))) * m.r < 4.5; let b = self.path.back_t; let y = if met { y.max(smooth(0., 0.7, b) * smooth(3., 2., b)) } else { y }; y * (1. - u)
    }
    /// Whoever is turned back at the fen has caught the yawns: eyes shut, chin up, a long stretch. 0 to 1.
    pub(super) fn pet_yawn(&self) -> f32 { let b = self.path.back_t; if self.path.back as usize != FEN || b > 2.4 || self.act != Act::Free { 0. } else { smooth(0.1, 0.7, b) * smooth(2.4, 1.7, b) } }
    #[inline(never)]
    fn pools_of_sleep(&self, g: &mut Gfx, m: &Rim, _night: f32) {
        const N: usize = POOL_N; let k = FEN; let t = self.t; let rest = self.done(k); let ice = self.world.season == 3;
        // On the Playdate each pool is filmed together with the rushes around it.
        #[cfg(feature = "mono")] if !g.film { for i in 0..N { let a = pool_at(m, i); let Some(q) = self.spot(g, m, a, 3.4) else { continue }; let y = self.yawn(i, a, m); piece(g, 380 + i as u32, (y * 5. + 0.5) as u32, if q.d < 12. { 5 } else { 15 }, &q, &mut |g| self.pool(g, m, i)); } return; }
        for i in 0..N { let a = pool_at(m, i); let Some(q) = self.spot(g, m, a, 2.2) else { continue }; let y = self.yawn(i, a, m); let (rx, rz) = (1.45 + 0.3 * hash(i as u32 + 2600), 1.0 + 0.15 * hash(i as u32 + 2620));
            sleepy_pool(g, &self.world, &q, rx * q.h, rz * q.h, y, t + i as f32, i as u32, rest, ice); }
        // Bulrushes in between.
        for i in 0..R { self.rush(g, m, i); }
    }
    /// One pool and the rushes nearest to it.
    #[cfg(feature = "mono")]
    fn pool(&self, g: &mut Gfx, m: &Rim, i: usize) {
        let a = pool_at(m, i); if let Some(q) = self.spot(g, m, a, 2.2) { let (rx, rz) = (1.45 + 0.3 * hash(i as u32 + 2600), 1.0 + 0.15 * hash(i as u32 + 2620)); sleepy_pool(g, &self.world, &q, rx * q.h, rz * q.h, self.yawn(i, a, m), self.t + i as f32, i as u32, self.done(FEN), self.world.season == 3); }
        for k in 0..R { if (2 * k + 1) * POOL_N / (2 * R) == i { self.rush(g, m, k); } }
    }
    fn rush(&self, g: &mut Gfx, m: &Rim, i: usize) {
        let t = self.t; { let j = i as u32; let a = m.gate + (i as f32 + 0.5) * (TAU / R as f32); let Some(q) = self.spot(g, m, a, 1.4) else { return }; if q.d < 1.6 || abs(wrap_angle(a - m.gate)) * m.r < 1.2 { return; }
            let p = q.p + q.o * (if j & 1 == 0 { 1. } else { -1. } * (0.9 + 0.5 * hash(j + 2700))); rushes(g, v3(p.x, self.world.floor(p.x, p.z), p.z), (1.5 + 0.8 * hash(j + 2720)) * q.h, j, q.d, t, self.world.tint(&REED, 0, p.x, p.z)); }
    }
    #[inline(never)]
    fn sleepy_bubbles(&self, g: &mut Gfx, m: &Rim) {
        for i in 0..POOL_N { let a = pool_at(m, i); let Some(q) = self.spot(g, m, a, 1.5) else { continue }; if q.d > 20. { continue; } let u = self.opened(FEN, self.spread(a, m), 14., 1.2); if u >= 1. { continue; }
            for n in 0..2u32 { let j = i as u32 * 2 + n; let f = self.t * (0.11 + 0.03 * hash(j + 2800)) + hash(j + 2820); let f = f - floor(f); let r = (0.1 + 0.1 * hash(j + 2840)) * smooth(0., 0.12, f) * smooth(1., 0.94, f) * (1. - u); let p = q.p + q.s * (0.5 * (hash(j + 2860) - 0.5) + 0.22 * sin(self.t * 0.9 + j as f32)) + q.o * (0.2 * cos(self.t * 0.7 + j as f32)) + UP * (0.25 + 2.3 * f); bubble(g, p, r); } }
        // One from the pet itself, when it has had to yawn.
        let b = self.path.back_t; if self.path.back as usize == FEN && b < 3.2 && b > 0.5 { let k = stage_scale(self.stage); let p = self.pos + v3(sin(self.yaw), 0., cos(self.yaw)) * (0.75 * k) + UP * (1.05 * k + 0.35 * (b - 0.5)); bubble(g, p, 0.17 * smooth(0.5, 1.4, b) * smooth(3.2, 3., b)); }
    }

    // ---- Shard Hollow: crystals that cannot quiet down ----
    #[inline(never)]
    fn crystals(&self, g: &mut Gfx, m: &Rim, night: f32) {
        const N: usize = 58; const OPEN: f32 = 0.16; let k = SHARD; let t = self.t; let shut = self.closed(k); let rest = self.done(k); let note = NOTE_COL[TONE[self.shard_note() as usize]];
        for i in 0..=N {
            let a = m.gate + OPEN + (TAU - 2. * OPEN) * i as f32 * (1. / N as f32); let Some(q) = self.spot(g, m, a, 1.8) else { continue }; let j = i as u32; let along = abs(wrap_angle(a - m.gate)) * m.r; let post = i == 0 || i == N;
            // While the gate sings, its note runs round the ring; when it opens, one great chime does.
            let ring = if shut { 0.22 * pulse(t * 0.55 - along * 0.05) } else if self.path.thru as usize == k && self.path.thru_t < 5. { let f = self.path.thru_t - along * (1. / 16.); 0.7 * smooth(0., 0.25, f) * smooth(1.6, 0.4, f) } else if rest { 0.05 + 0.06 * pulse(t * 0.12 + i as f32 * 0.37) } else { 0. };
            let c = GLASSY[(hash(j + 2900) * 2.99) as usize]; let c = if post { rgb(0x8a68ec) } else { c.lerp(note, ring) }; let shine = 0.16 + 0.26 * night + ring; let h = (3.3 + 1.7 * hash(j + 2920) + post as u8 as f32 * 1.1) * q.h; let r = if post { 0.62 } else { 0.46 + 0.16 * hash(j + 2940) };
            let lean = if post { 0.06 * if i == 0 { 1. } else { -1. } } else { (if j & 1 == 0 { 0.2 } else { -0.2 }) + 0.22 * (hash(j + 2960) - 0.5) }; let out = 0.2 * (hash(j + 2980) - 0.5); let axis = (UP + q.s * lean + q.o * out).norm(); let level = if q.d < 7. { 0 } else if q.d < 14. { 1 } else { 2 };
            gem(g, q.p - axis * 0.25, axis, q.s, r, h, c, shine, level);
            // Little ones at their feet.
            if q.d < 9. { let e = if (g.eye - q.p).dot(q.o) > 0. { 1. } else { -1. }; let (x, y) = (hash(j + 3000) - 0.5, hash(j + 3020)); let p = q.p + q.o * (e * 0.42) + q.s * (0.75 + 0.4 * x); gem(g, v3(p.x, self.world.floor(p.x, p.z) - 0.1, p.z), (UP + q.o * (e * 0.35) + q.s * x).norm(), q.s, 0.17 + 0.08 * y, (0.7 + 0.6 * y) * q.h, GLASSY[(j as usize + 1) % 3], shine + 0.05, 1); }
        }
        // Where a path runs into the ring, crystals have grown right across it.
        for (n, e) in ENDS[k].into_iter().enumerate() { let Some(q) = self.spot(g, m, e, 2.4) else { continue }; if q.d > 26. { continue; } for i in 0..6u32 { let j = n as u32 * 8 + i; let e = if i & 1 == 0 { 0.5 } else { -0.5 }; if e * (g.eye - q.p).dot(q.o) < 0. { continue; } let p = q.p + q.s * (0.72 * (i as f32 - 2.5)) + q.o * (e * (1. + 0.3 * hash(j + 3100))); gem(g, v3(p.x, self.world.floor(p.x, p.z) - 0.12, p.z), (UP + q.o * e + q.s * (hash(j + 3110) - 0.5)).norm(), q.s, 0.2 + 0.1 * hash(j + 3120), (0.8 + 1. * hash(j + 3130)) * q.h, GLASSY[(j % 3) as usize], 0.2 + 0.26 * night, if q.d < 14. { 0 } else { 1 }); } }
    }
    /// Two wings of crystal, tall in the middle, and the note they sing.
    #[inline(never)]
    fn crystal_gate(&self, g: &mut Gfx, m: &Rim, night: f32) {
        let k = SHARD; let Some(q) = self.spot(g, m, m.gate, 3.) else { return }; if q.d > 44. { return; } let t = self.t; let n = self.shard_note() as usize; let note = NOTE_COL[TONE[n]]; let shut = self.closed(k); let since = if self.path.thru as usize == k { self.path.thru_t } else { 99. };
        // It swings slowly at first, then rings against its stops.
        let u = if shut { 0. } else { smooth(0.15, 1.9, since) }; let ring = if since < 6. { 0.05 * expn((since - 1.8).max(0.) * 1.6) * sin((since - 1.8).max(0.) * 9.) } else { 0. }; let sing = if shut { pulse(t * 0.55) } else { 0. }; let hum = if shut && self.path.hum > 0. && self.path.hum_n as usize == n && self.can(HUM) { smooth(0., 0.2, self.path.hum) } else { 0. };
        let glow = 0.14 + 0.2 * night + 0.22 * sing + 0.4 * hum + 0.5 * smooth(2.5, 0.2, since) * (!shut) as u8 as f32;
        for s in [-1.0f32, 1.] {
            let hinge = q.p + q.s * (s * 2.05); let a = u * 1.75 + ring; let along = q.s * (-s * cos(a)) - q.o * sin(a); let face = along.cross(UP); let face = if face.dot(g.eye - hinge) > 0. { face } else { face * -1. };
            for i in 0..3 { let w = 0.67; let x = i as f32 * w; let h = [2.5, 3.1, 3.7][i] * q.h; let c = rgb(0xc4e4f6).lerp(note, [0.08, 0.2, 0.5][i]); pane(g, hinge + along * x - UP * 0.15, along, face, w * 0.97, h, c, glow + 0.05 * i as f32); }
            // Two bands hold the panes together.
            for y in [0.75f32, 2.05] { let at = |x: f32, y: f32, k: f32| { let p = hinge + along * x + face * 0.23 + UP * (y * q.h); let c = note * k; let s = g.shade(p, face, c).lerp(g.fog(p, c), 0.35 + 0.5 * sing.max(hum)); g.project(p, s) }; let (a, b, c, d) = (at(0.05, y, 0.6), at(1.98, y, 0.75), at(1.98, y + 0.2, 1.), at(0.05, y + 0.2, 0.85)); g.tri::<OPAQUE>(a, b, c, false); g.tri::<OPAQUE>(a, c, d, false); }
            if q.d < 26. { let e = hinge + along * 1.86 + face * 0.2 + UP * (1.35 * q.h); let c = note.lerp(rgb(0xffffff), 0.35); let m = M::trans(e); ell(g, &m, v3(0.16, 0.2, 0.16), c, 6, 4, 0.6 + 0.4 * sing); if shut { g.glow(e, 0.7 + 0.5 * hum, note * (0.16 + 0.24 * sing + 0.3 * hum)); } }
        }
        // The letter hangs before it, on the side of whoever looks.
        let gone = if shut { 0. } else { smooth(0., 0.7, since) }; if q.d < 21. && gone < 1. { let e = if (g.eye - q.p).dot(q.o) > 0. { 1. } else { -1. }; let p = q.p + q.o * (e * 1.1) + UP * (2.3 + 0.1 * sin(t * 2.4) + 1.2 * gone); note_tile(g, p, n, 1. - gone, sing.max(hum), if self.msg_t > 0. { 36. } else { 3. }); }
    }

    // ---- Little Sunrise ----
    /// How strongly the pet shines, from 0 to 1.
    pub(super) fn sunshine(&self) -> f32 { let s = self.path.shine; if s <= 0. { 0. } else { smooth(0., 3., s) * smooth(path::SHINE, path::SHINE - 0.5, s) } }
    /// The pet's own light: the colour of its wings, by night, and by day too while it shines.
    pub(super) fn own_light(&self, night: f32) -> V3 { self.wing() * ((night * 1.1 + self.sunshine() * (0.5 + 0.9 * night)) * (1. / 255.)) }
    /// A point of a halo that would be under the ground is moved along the line of sight until it lies on top of it.
    fn lie(&self, g: &Gfx, p: V3) -> V3 { let y = self.world.floor(p.x, p.z).max(self.world.floor(self.pos.x, self.pos.z)) + 0.06; if p.y >= y || g.eye.y < y + 0.3 { return p; } g.eye + (p - g.eye) * ((g.eye.y - y) * recip(g.eye.y - p.y)) }
    /// A round soft light that spills over the ground at its foot, where a plain glow would be cut off.
    fn halo(&self, g: &mut Gfx, p: V3, r: f32, c: V3) {
        const N: usize = 12; if r < 0.05 { return; } let o = g.project(p, c); let mut old = [Sv::default(); 3];
        for j in 0..=N { let (a, b) = CIRCLE[N][j % N]; let at = |g: &Gfx, f: f32, k: f32| { let q = self.lie(g, p + (g.rt * a + UP * b) * (r * f)); g.project(q, c * k) }; let row = [at(g, 0.3, 0.8), at(g, 0.62, 0.35), at(g, 1., 0.)];
            if j > 0 { g.tri::<ADD>(o, old[0], row[0], false); for i in 0..2 { g.tri::<ADD>(old[i], old[i + 1], row[i + 1], false); g.tri::<ADD>(old[i], row[i + 1], row[i], false); } } old = row; }
    }
    #[inline(never)]
    fn sunrise(&self, g: &mut Gfx, night: f32) {
        let k = self.sunshine(); let c = self.wing(); let size = stage_scale(self.stage); let mid = self.pos + UP * (0.62 * size + if self.mount { 1.1 } else { 0. });
        // Gathering light, while E is held.
        if self.path.shine <= 0. { let h = self.path.hold; if h > 0.3 && h < CHARGE && (self.can(SUN) || self.path.lesson == 2) && self.act == Act::Free && self.speed < 0.2 && !self.mount { self.halo(g, mid, 0.6 + 0.9 * h, c * (0.4 * h)); } return; }
        if k <= 0. { return; } let t = self.t; let warm = c.lerp(rgb(0xffe0a0), 0.35); let breath = 1. + 0.05 * sin(t * 2.2); let b = 0.55 + 0.45 * night;
        // The ground is lit by its lamp (see `own_light`); this is the halo. It hangs behind the pet, which stays easy to see in front of it.
        // Rays, turning slowly, like the sun coming up behind it.
        let p0 = mid + v3(g.fw.x, 0., g.fw.z).norm() * (0.75 * size); for i in 0..9 { let a = i as f32 * (TAU / 9.) + t * 0.22; let l = (1.55 + 0.4 * sin(t * 1.3 + i as f32 * 2.1)) * k * (0.6 + 0.4 * size); let d = |g: &Gfx, a: f32| self.lie(g, p0 + (g.rt * cos(a) + UP * sin(a)) * l); let (p, q, e) = (g.project(p0, warm * (0.34 * k * b)), g.project(d(g, a - 0.13), V3::default()), g.project(d(g, a + 0.13), V3::default())); g.tri::<ADD>(p, q, e, false); }
        self.halo(g, p0, 1.25 * breath * k, warm * (0.5 * b)); self.halo(g, p0, 2.5 * breath * k, c * (0.3 * b)); g.glow(mid - (p0 - mid), 1.1 * k, c * (0.1 * b));
        for i in 0..6u32 { let f = t * 0.35 + i as f32 / 6.; let n = floor(f); let f = f - n; let a = i as f32 * 1.05 + t * 0.5; let p = self.pos + v3(cos(a) * (0.75 + 0.3 * f), 0.1 + 1.7 * f, sin(a) * (0.75 + 0.3 * f)); g.speck(p, (0.045 * scale(g, p)).max(0.7) * smooth(1., 0.7, f) * k, c.lerp(rgb(0xffffff), 0.5)); }
    }
    /// For pictures: the last way in opened from here; a boom has gone off at the rockfall.
    pub fn setup_thru(&mut self) { let c = REGIONS[self.path.thru as usize].at; self.path.thru_a = atan2(self.pos.z - c.z, self.pos.x - c.x); }
    pub fn setup_boom(&mut self, t: f32) { let g = path::GATE[DUNES]; self.path.boom_t = t; self.path.nut_at = v3(g.x, self.world.floor(g.x, g.z) + 0.3, g.z); }
    /// For pictures: look this way.
    pub fn setup_turn(&mut self, a: f32) { self.cam_yaw = a; self.yaw = a; self.cut = true; }
}

// ---- the pieces ----
const GLASSY: [V3; 3] = [rgb(0x9a7cf0), rgb(0x62c8dc), rgb(0xe08ccc)];
const NUTTY: [[V3; 2]; 4] = [[rgb(0x6f8e42), rgb(0x86a450)], [rgb(0x587a34), rgb(0x739444)], [rgb(0x96703a), rgb(0xb08a44)], [rgb(0xa4b2b4), rgb(0xc8d2d6)]];
const REED: [[V3; 2]; 4] = [[rgb(0x86a452); 2], [rgb(0x6c8c46); 2], [rgb(0xa88a4a); 2], [rgb(0xb4c0b8); 2]];
/// Pools round the fen: an odd number, so that the gate lies between two of them.
const POOL_N: usize = 17;
/// Clumps of bulrushes between them.
const R: usize = 38;
/// A part of a rim, from its film: how far it is let up out of the ground counts, too.
#[cfg(feature = "mono")]
fn piece(g: &mut Gfx, id: u32, state: u32, every: u32, q: &Spot, draw: &mut dyn FnMut(&mut Gfx)) { use crate::reel::*; play(g, id, state, &Way { every, now: every < 2, size: q.h, ..STILL }, &M::trans(q.p), draw); }
/// Heaps of fluff round Thistledown.
const HEAPS: usize = 64;
fn heap_at(m: &Rim, i: usize) -> f32 { m.gate + (i % HEAPS) as f32 * (TAU / HEAPS as f32) }
fn pool_at(m: &Rim, i: usize) -> f32 { m.gate + (i as f32 + 0.5) * (TAU / POOL_N as f32) }

/// A tall thistle: a stem, jagged leaves, and a purple brush in a green cup; once all is well, some have gone to silver seed.
fn thistle(g: &mut Gfx, p: V3, h: f32, sway: V3, j: u32, d: f32, rest: bool) {
    let top = p + UP * h + sway; let green = rgb(0x6f9078); let lit = |g: &Gfx, p: V3, c: V3| { let s = g.shade(p, (UP + (g.eye - p).norm()).norm(), c); g.project(p, s) }; let w = 0.04f32.max(0.55 * recip(scale(g, p)));
    let (a, b, c) = (lit(g, p - g.rt * w, green * 0.6), lit(g, p + g.rt * w, green * 0.7), lit(g, top, green)); g.tri::<OPAQUE>(a, c, b, false);
    let hue = rgb(0xb060c8).lerp(rgb(0xd878b8), hash(j + 1550)); let r = (0.17 + 0.05 * hash(j + 1560)) * (h * 1.1).min(1.);
    if d > 10. { let r = r * 1.25; let (a, b, e, f) = (lit(g, top - g.rt * r + UP * (r * 0.9), hue * 1.05), lit(g, top + g.rt * r + UP * (r * 0.9), hue * 0.95), lit(g, top + UP * (r * 1.5), hue * 1.3), lit(g, top - UP * (r * 0.9), green * 0.9)); let (k, l) = (lit(g, top - g.rt * (r * 0.7), green), lit(g, top + g.rt * (r * 0.7), green * 0.8)); g.tri::<OPAQUE>(a, e, b, false); g.tri::<OPAQUE>(a, b, f, false); if d < 17. { g.tri::<OPAQUE>(k, f, l, false); g.tri::<OPAQUE>(k, l, e, false); } return; }
    // Leaves like little saws.
    for i in 0..if d < 6. { 4 } else { 2 } { let f = 0.16 + 0.17 * i as f32; let s = if (i + j as usize) & 1 == 0 { 1.0f32 } else { -1. }; let q = p.lerp(top, f); let l = h * (0.34 - 0.05 * i as f32); let way = g.rt * (s * l) + UP * (0.3 * l); let (a, b, tip, e) = (lit(g, q, green * 0.6), lit(g, q + way * 0.45 + UP * (0.2 * l), green * 1.15), lit(g, q + way, green * 1.3), lit(g, q + way * 0.5 - UP * (0.12 * l), green * 0.7)); g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(b, tip, e, false); }
    let (cup, hue) = (rgb(0x5f7d58), if rest && j % 3 == 0 { rgb(0xe8e0ea) } else { hue }); let m = M::trans(top); ell(g, &m, v3(r, r * 0.95, r), cup, if d < 6. { 6 } else { 5 }, 3, 0.);
    // The brush opens upwards and frays at the rim.
    let e = top + UP * (r * 0.45); let rt = g.rt; let n = 4; let base = lit(g, e - UP * (0.2 * r), hue * 0.62); let at = |i: usize| { let f = i as f32 * (2. / n as f32) - 1.; e + rt * (f * r * 1.35) + UP * (r * (1.75 - 0.75 * f * f)) }; let low = |i: usize| { let f = i as f32 * (2. / n as f32) - 1.; e + rt * (f * r * 0.85) };
    for i in 0..n { let (a, b) = (lit(g, low(i), hue * 0.75), lit(g, low(i + 1), hue * 0.75)); let mid = (at(i) + at(i + 1)) * 0.5; let t = lit(g, mid + UP * (0.25 * r), hue * 1.25); g.tri::<OPAQUE>(a, t, b, false); if i == 0 { let s = lit(g, at(0), hue * 1.1); g.tri::<OPAQUE>(base, s, a, false); } if i == n - 1 { let s = lit(g, at(n), hue * 1.1); g.tri::<OPAQUE>(base, b, s, false); } }
}
/// A fern leaf from `root`, bending towards `way`: `u` 0 is curled up tight, 1 an open arch of leaflets. `c`: colours of the root, the middle and the tip.
fn frond(g: &mut Gfx, root: V3, way: V3, u: f32, long: f32, breeze: f32, level: usize, c: [V3; 3]) {
    const FINE: [f32; 13] = [0., 0.25, 0.45, 0.55, 0.62, 0.68, 0.74, 0.8, 0.85, 0.9, 0.94, 0.97, 1.]; const SOME: [f32; 8] = [0., 0.4, 0.56, 0.66, 0.76, 0.85, 0.93, 1.]; const FEW: [f32; 5] = [0., 0.52, 0.66, 0.8, 0.95]; let at: &[f32] = [&FINE[..], &SOME[..], &FEW[..]][level]; let n = at.len() - 1;
    let v = (g.eye - root).norm(); let mut p = root; let mut old = [Sv::default(); 2]; let mut last = 0f32; let leafy = u > 0.45; let mut spine = g.project(p, c[0]); let n = if leafy { [12, 9, 5][level] } else { n };
    let ink = |s: f32| if s < 0.5 { c[0].lerp(c[1], s * 2.) } else { c[1].lerp(c[2], s * 2. - 1.) };
    // Which way it grows, measured from straight up.
    let bend = |s: f32| { let q = ((s - 0.5) * 2.).max(0.); lerp(0.08 + 7.4 * q * (0.5 + 0.5 * q), 0.05 + 2.25 * s * (0.35 + 0.65 * s), u) + breeze * s };
    for i in 0..=n {
        // Open, its steps are even; shut, most of them go into the curl.
        let s = if leafy { i as f32 / n as f32 } else { at[i] }; let a = bend((last + s) * 0.5); let d = UP * cos(a) + way * sin(a); p = p + d * ((s - last) * long); last = s; let side = d.cross(v); let side = side * inv_sqrt(side.dot(side) + 0.04);
        if leafy {
            // Leaflets on both sides, broad where they grow and pointed at the end, longest in the lower half.
            if i == 0 { continue; } let now = g.project(p, ink(s) * 0.8); let w = (0.06 + smooth(0.06, 0.3, s) * (1.06 - s)) * (u * 1.6 - 0.6) * long * 0.2;
            for (k, shade) in [(1.0f32, 1.25f32), (-1., 0.8)] { let e = p + d * (0.35 * w) + side * (k * w) - UP * (0.34 * w); let tip = g.project(e, ink(s) * shade); g.tri::<OPAQUE>(spine, tip, now, false); }
            spine = now;
        } else {
            // A thick stem, its coil like a snail's shell, light along the back.
            let w = lerp(0.16, 0.105, smooth(0.1, 0.8, s)) * if level == 2 { 1.5 } else { 1. }; let now = [g.project(p + side * w, ink(s) * 1.15), g.project(p - side * w, ink(s) * 0.55)]; if i > 0 { g.tri::<OPAQUE>(old[0], now[0], now[1], false); g.tri::<OPAQUE>(old[0], now[1], old[1], false); } old = now;
        }
    }
}
fn rock(g: &mut Gfx, p: V3, s: f32, j: u32, d: f32, roll: f32) { let (a, b) = if d < 7. { (7, 4) } else if d < 16. { (6, 3) } else { (5, 3) }; let c = rgb(0xc0794a).lerp(rgb(0xdca468), hash(j + 2350)); rough(g, &M::trans(p).ry(j as f32 * 1.7).rx(roll), v3(1., 0.78, 0.9) * s, c, a, b, 0.24, 2360 + j, STONE); }
/// A round nut with a pale belt and a leafy cap. `fizz` is how much its stem sparkles.
fn boom_nut(g: &mut Gfx, m: &M, r: f32, fizz: f32, t: f32, d: f32) {
    let (a, b) = if d < 8. { (8, 5) } else { (5, 3) }; ell(g, m, v3(r, r, r), rgb(0x7e4c2e), a, b, 0.05); if d > 26. { return; } ell(g, m, v3(r * 1.035, r * 0.26, r * 1.035), rgb(0xffa038), a, 3, 0.25 + 0.4 * fizz.min(1.)); ell(g, &m.at(UP * (r * 0.62)), v3(r * 0.66, r * 0.46, r * 0.66), rgb(0x4c3626), 6, 3, 0.);
    let tip = m.pt(v3(0.05, r * 1.42, 0.)); if d < 16. { cone(g, &m.at(UP * (r * 0.95)).rz(-0.2), 0.045, 0.03, r * 0.45, 4, rgb(0x6a4a30), 0.); }
    if fizz > 0.3 { g.glow(tip, 0.3 + 0.35 * fizz, rgb(0xffb040) * (0.5 * fizz).min(0.9)); g.speck(tip, (0.055 * scale(g, tip)).max(0.8), rgb(0xfff2b0)); let n = (3. * fizz) as u32 + 1; for i in 0..n { let f = t * 2.7 + i as f32 * 0.31; let k = floor(f); let f = f - k; let a = hash(k as u32 * 7 + i) * TAU; g.dot(tip + v3(cos(a), 0.9 + 0.4 * sin(a * 3.), sin(a)) * (0.36 * f), if f < 0.5 { 2 } else { 1 }, rgb(0xffe070).lerp(rgb(0xff7030), f)); } }
}
/// A small pool in a mossy lip, level even on a slope. `y` is how wide it yawns: the water draws back from a dark round mouth, and two leaves over it are its eyelids.
fn sleepy_pool(g: &mut Gfx, w: &World, q: &Spot, rx: f32, rz: f32, y: f32, t: f32, j: u32, rest: bool, ice: bool) {
    if rx < 0.2 { return; } let near = q.d < 11.; let n = if near { 9 } else { 6 }; let circ = &CIRCLE[n]; let level = q.p.y + 0.12; let moss = w.grass(q.p) * 0.92; let e = &g.env; let sky = e.zenith.lerp(e.horizon, 0.5); let deep = if ice { rgb(0xb4d4e4) } else { rgb(0x3f7068) }.mulv(e.sky_amb + e.sun * 0.4);
    let at = |a: usize, k: f32, y: f32| { let (c, s) = circ[a % n]; let b = 1. + 0.07 * sin(a as f32 * 2.3 + j as f32); let p = q.p + q.s * (rx * k * b * c) + q.o * (rz * k * b * s); v3(p.x, y, p.z) };
    // Seen from the eye, the back of the mouth lifts like an upper lip.
    let from = v3(g.eye.x - q.p.x, 0., g.eye.z - q.p.z).norm(); let gape = 0.1 + 0.56 * y; let dark = rgb(0x3a2440).mulv(e.sky_amb + e.sun * 0.3); let tongue = rgb(0xf08ca0).mulv(e.sky_amb + e.sun * 0.35);
    let mouth = |a: usize| { let p = at(a, gape, level); let b = (p - q.p).dot(from); p + UP * (0.05 * y + 0.34 * y * clamp(-b * 1.6, 0., 1.)) };
    let mut last: Option<[Sv; 4]> = None; let hole = q.p + UP * 0.02; let bottom = { let p = v3(hole.x, level - 0.04, hole.z) + from * (0.42 * gape * rz); g.project(p, g.fog(p, dark.lerp(tongue, smooth(0.1, 0.6, y)))) };
    for a in 0..=n {
        let (lip, rim) = (at(a, 1.06, level + 0.06), at(a, 1.36, 0.)); let rim = v3(rim.x, if near { w.floor(rim.x, rim.z) } else { q.p.y } - 0.1, rim.z); let o = (rim - q.p).norm(); let water = at(a, 1.04, level); let wet = |g: &Gfx, p: V3, f: f32| { let s = deep.lerp(sky, f + 0.08 * sin(p.x * 3. + t * 1.2)); g.project(p, g.fog(p, s)) };
        let l = mouth(a); let row = [g.vert(rim, (o * 0.5 + UP).norm(), moss * 0.85).uv((a * 420) as i16, 0), g.vert(lip, (o * 0.3 + UP).norm(), moss * 1.08).uv((a * 420) as i16, 300), wet(g, water, 0.34), wet(g, l, 0.5 + 0.5 * y)];
        if let Some(o) = last { if q.d < 20. { let turf = TEXTURED + crate::tex::GRASS; g.tri_mode(turf, &o[0], &row[0], &row[1], false); g.tri_mode(turf, &o[0], &row[1], &o[1], false); } g.tri::<OPAQUE>(o[2], row[2], row[3], false); g.tri::<OPAQUE>(o[2], row[3], o[3], false); let ink = |s: Sv| Sv { c: g.fog(q.p, dark), ..s }; let (x, z) = (ink(o[3]), ink(row[3])); g.tri::<OPAQUE>(x, z, bottom, false); }
        last = Some(row);
    }
    if q.d > 22. { return; } let rt = v3(from.z, 0., -from.x); let leaf = if ice { rgb(0x9ab4a4) } else { rgb(0x6f9a4c) };
    // Eyelids: they sink as it dozes off again, and lie flat for good once it sleeps well, with a flower beside them.
    for s in [-1.0f32, 1.] { let lift = 0.05 + 0.16 * y; let c = v3(q.p.x, level + 0.3 * y, q.p.z) + rt * (s * 0.36 * rx) - from * ((0.3 + 0.42 * y) * rz); let v = |g: &Gfx, x: f32, z: f32, h: f32, k: f32| { let p = c + rt * (x * 0.27) + from * (z * 0.2) + UP * h; g.vert(p, (UP + from * 0.4).norm(), leaf * k) }; let (a, b, d, e, o) = (v(g, -1., 0.1, 0.02, 0.8), v(g, -0.5, -0.8, lift * 0.7, 1.), v(g, 0.5, -0.8, lift * 0.7, 1.), v(g, 1., 0.1, 0.02, 0.8), v(g, 0., 0.75, 0.03, 0.55)); let mid = v(g, 0., -0.1, lift + 0.06, 1.25); for (p, q) in [(a, b), (b, d), (d, e), (e, o), (o, a)] { g.tri::<OPAQUE>(mid, p, q, false); } if q.d < 14. { let k = |s: Sv| Sv { c: g.fog(c, leaf * 0.22), w: s.w * 1.003, ..s }; let (l, m, r) = (k(v(g, -0.9, 0.35, 0.03, 1.)), k(v(g, 0., 0.95, 0.02, 1.)), k(v(g, 0.9, 0.35, 0.03, 1.))); g.tri::<OPAQUE>(l, m, r, false); } }
    if rest && !ice && j % 2 == 0 { let c = v3(q.p.x, level + 0.06, q.p.z) + rt * (0.15 * rx) + from * (0.42 * rz); ell(g, &M::trans(c), v3(0.2, 0.09, 0.2), rgb(0xf2c4d8), 6, 3, 0.12); ell(g, &M::trans(c + UP * 0.07), v3(0.08, 0.07, 0.08), rgb(0xffe08a), 5, 3, 0.2); }
}
/// A clump of bulrushes.
fn rushes(g: &mut Gfx, p: V3, h: f32, j: u32, d: f32, t: f32, green: V3) {
    let near = d < 10.; for i in 0..if near { 3u32 } else if d < 17. { 2 } else { 1 } { let k = j * 3 + i; let h = h * (1. - 0.2 * i as f32); let q = p + v3(0.5 * (hash(k + 2740) - 0.5), 0., 0.5 * (hash(k + 2750) - 0.5)); let top = q + v3(0.09 * sin(t * 0.8 + k as f32) + 0.4 * (hash(k + 2760) - 0.5), h, 0.07 * cos(t * 0.7 + k as f32)); let ink = |g: &Gfx, p: V3, c: V3| { let s = g.shade(p, (UP + (g.eye - p).norm()).norm(), c); g.project(p, s) };
        let w = 0.035f32.max(0.55 * recip(scale(g, q))); let (a, b, c) = (ink(g, q - g.rt * w, green * 0.6), ink(g, q + g.rt * w, green * 0.7), ink(g, top, green * 1.1)); g.tri::<OPAQUE>(a, c, b, false); let brown = rgb(0x6a4630); let (lo, hi) = (q.lerp(top, 0.72), q.lerp(top, 0.95)); let r = if near { 0.085 } else { 0.11 };
        let (a, b, c, e) = (ink(g, lo, brown * 0.7), ink(g, lo.lerp(hi, 0.5) - g.rt * r, brown * 1.2), ink(g, hi, brown), ink(g, lo.lerp(hi, 0.5) + g.rt * r, brown * 0.7)); g.tri::<OPAQUE>(a, b, c, false); g.tri::<OPAQUE>(a, c, e, false);
        if near { let s = if k & 1 == 0 { 1. } else { -1. }; let l = q + g.rt * (s * 0.42 * h * 0.6) + UP * (h * 0.66); let (a, b, c) = (ink(g, q, green * 0.5), ink(g, q + g.rt * (s * 0.09), green * 0.65), ink(g, l, green * 1.25)); g.tri::<OPAQUE>(a, c, b, false); } }
}
fn bubble(g: &mut Gfx, p: V3, r: f32) {
    let z = scale(g, p); if r * z < 1. { return; } let c = g.env.horizon.lerp(rgb(0xd8f4ff), 0.5); let o = g.project(p, c * 0.86); if o.w == 0. { return; } let n = if r * z > 5. { 10 } else { 6 }; let edge = |j: usize| { let (a, b) = CIRCLE[n][j % n]; Sv { x: o.x + a * r * z, y: o.y + b * r * z, c, ..o } }; let e = g.env.zenith.lerp(rgb(0x9ad0e0), 0.5); let o = Sv { c: e, ..o };
    for j in 0..n { let (a, b) = (edge(j), edge(j + 1)); g.tri::<HALF>(o, a, b, false); } g.dot(p + UP * (r * 0.45) - g.rt * (r * 0.4), if r * z > 5. { 2 } else { 1 }, rgb(0xffffff));
}
/// A pointed crystal from `p` along `axis`. `level` 0 has five sides, 1 four, and 2 is two facets that face the eye.
fn gem(g: &mut Gfx, p: V3, axis: V3, side: V3, r: f32, h: f32, c: V3, shine: f32, level: usize) {
    if h < 0.2 { return; } if !g.sees(p + axis * (h * 0.5), h * 0.6) { return; } let r = r.min(h * 0.34); let white = rgb(0xffffff);
    let ink = |g: &Gfx, p: V3, n: V3, c: V3, k: f32| { let s = g.shade(p, n, c); let s = s.lerp(g.fog(p, c), clamp(shine * k, 0., 0.95)); g.project(p, s) }; let tip = p + axis * h;
    if level == 2 { let r = r * 1.1; let v = (g.eye - p).norm(); let q = p + axis * (h * 0.66); let (n1, n2) = ((v - g.rt * 0.8).norm(), (v + g.rt * 0.8).norm()); let (a, b, l, m) = (ink(g, p - g.rt * r * 0.8, n1, c * 0.75, 1.), ink(g, p + g.rt * r * 0.8, n2, c * 0.6, 1.), ink(g, q - g.rt * r, n1, c, 1.), ink(g, q + g.rt * r, n2, c * 0.78, 1.)); let t = ink(g, tip, v, c.lerp(white, 0.3), 1.3); g.tri::<OPAQUE>(a, l, m, false); g.tri::<OPAQUE>(a, m, b, false); g.tri::<OPAQUE>(l, t, m, false); return; }
    let n = 5 - level; let circ = &CIRCLE[n]; let x = (side - axis * side.dot(axis)).norm(); let z = x.cross(axis); let neck = p + axis * (h * 0.68); let turn = |j: usize| x * circ[j % n].0 + z * circ[j % n].1;
    for j in 0..n { let (a, b) = (turn(j), turn(j + 1)); let out = (a + b).norm(); if (p + a * r - g.eye).dot(out) > 0. { continue; } let k = [1., 0.84, 1.08, 0.92, 0.78][j]; let c = c * k; let pale = c.lerp(white, 0.24);
        let (p0, p1) = (ink(g, p + a * (r * 0.78), out, c * 0.62, 0.7), ink(g, p + b * (r * 0.78), out, c * 0.62, 0.7)); let (q0, q1) = (ink(g, neck + a * r, out, c, 1.), ink(g, neck + b * r, out, pale, 1.)); g.tri::<OPAQUE>(p0, p1, q1, false); g.tri::<OPAQUE>(p0, q1, q0, false);
        let up = (out + axis * 0.7).norm(); let (q0, q1, t) = (ink(g, neck + a * r, up, pale, 1.), ink(g, neck + b * r, up, pale * 0.94, 1.), ink(g, tip, up, c.lerp(white, 0.5), 1.4)); g.tri::<OPAQUE>(q0, q1, t, false); }
}
/// One pane of the gate, standing at `p` and `w` wide `along`: two facets that meet in a ridge towards `face`, and a slanting top.
fn pane(g: &mut Gfx, p: V3, along: V3, face: V3, w: f32, h: f32, c: V3, shine: f32) {
    if h < 0.2 { return; } let ink = |g: &Gfx, p: V3, n: V3, c: V3| { let s = g.shade(p, n, c); let s = s.lerp(g.fog(p, c), shine.min(0.95)); g.project(p, s) }; let (n1, n2) = ((face - along * 0.7).norm(), (face + along * 0.7).norm()); let mid = p + along * (w * 0.42) + face * 0.2; let (l, r) = (p, p + along * w); let light = c.lerp(rgb(0xffffff), 0.35); let hh = h * 0.82;
    let (a, b, m1, m2) = (ink(g, l, n1, c * 0.6), ink(g, r, n2, c * 0.55), ink(g, mid, n1, c * 0.7), ink(g, mid, n2, c * 0.6)); let (at, bt, t1, t2) = (ink(g, l + UP * hh, n1, c), ink(g, r + UP * hh, n2, c * 0.9), ink(g, mid + UP * hh, n1, light), ink(g, mid + UP * hh, n2, c)); let top = ink(g, p + along * (w * 0.6) + UP * h, UP, light);
    g.tri::<OPAQUE>(a, m1, t1, false); g.tri::<OPAQUE>(a, t1, at, false); g.tri::<OPAQUE>(m2, b, bt, false); g.tri::<OPAQUE>(m2, bt, t2, false); g.tri::<OPAQUE>(at, t1, top, false); g.tri::<OPAQUE>(t2, bt, top, false);
}
/// The key of a note on a coloured tile, always the right way round and sharp, and never higher on the screen than `top`, where a line of words may be.
fn note_tile(g: &mut Gfx, p: V3, n: usize, k: f32, bright: f32, top: f32) {
    let o = g.project(p, V3::default()); if o.w == 0. || k <= 0.05 { return; } let z = (p - g.eye).dot(g.fw); let size = clamp(floor(0.1 * scale(g, p) * k * (1. / SF) + 0.5), 1., 3.) * SF; let c = NOTE_COL[TONE[n]].lerp(rgb(0xffffff), 0.25 * bright); let ink = rgb(0x181230); let (x0, y0) = (floor(o.x) - 2.5 * size, (floor(o.y) - 3.5 * size).max(top * SF + 2.6 * size));
    let mut panel = |m: f32, c: V3, near: f32| { let v = |x: f32, y: f32| Sv { x, y, w: o.w * near, c, u: 0, v: 0 }; let (l, t, r, b) = (x0 - m, y0 - m, x0 + 5. * size + m, y0 + 7. * size + m); g.tri::<OPAQUE>(v(l, t), v(r, t), v(r, b), false); g.tri::<OPAQUE>(v(l, t), v(r, b), v(l, b), false); }; panel(2.6 * size, ink, 1.); panel(1.6 * size, c, 1.004);
    // Pixels of the letter, a hair nearer than the tile.
    let z = z * 0.99; let i = z * recip(g.focal); let spot = |g: &Gfx, x: f32, y: f32| g.eye + g.fw * z + g.rt * ((x + 0.3 - W as f32 * 0.5) * i) + UP * ((g.cy - y - 0.3) * i);
    let s = sign(n); let x0 = x0 + (5. - s.len() as f32) * 0.5 * size; for (a, col) in s.iter().enumerate() { for b in 0..7 { if col >> b & 1 == 1 { let q = spot(g, x0 + a as f32 * size, y0 + b as f32 * size); g.dot(q, (size * (1. / SF)) as i32, ink); } } }
}
