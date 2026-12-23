//! The floating isle: terrain mesh, scenery, seasons and light.
use crate::gfx::*;
use crate::math::*;
use crate::models::*;
use crate::land::{self, Grid, View, CELL, N};
use crate::tex;
use crate::trees::{Card, VIEWS};
use core::cell::Cell;

pub const SEGS: usize = 48;
/// Typical distance from the middle of the isle to its edge.
const RADIUS: f32 = 21.6;
pub const WATER: f32 = -0.32;
/// Seconds a ripple on the water lasts.
pub const RIPPLE: f32 = 1.5;
pub const POND: V3 = v3(5.8, 0., 2.4);
pub const LAKE: V3 = v3(-11.0, 0., -12.4);
/// Open water: centre, radius of the surface, and size of the hollow that holds it.
const POOLS: [(V3, f32, f32, f32); 2] = [(POND, 2.9, 2.5, 1.65), (LAKE, 4.5, 3.9, 2.0)];
/// True within `edge` of open water.
pub fn wet(x: f32, z: f32, edge: f32) -> bool { POOLS.iter().any(|p| { let (dx, dz, r) = (x - p.0.x, z - p.0.z, p.1 - 0.07 + edge); dx * dx + dz * dz < r * r }) }
pub const TOWER: V3 = v3(-4.2, 0., -6.2);
pub const NEST: V3 = v3(-6.6, 0., 3.6);
/// The old stone ring, and the windy hill where the giant kite is tied.
pub const RING: V3 = v3(10.6, 0., 12.6);
pub const HILL: V3 = v3(14.6, 0., -6.4);
const GROVE: V3 = v3(-14.4, 0., 8.4);
pub const ISLET: V3 = v3(23.8, 1.6, -13.4);
pub const ISLET_R: f32 = 2.5;
pub const STONES: [V3; 5] = [v3(8.9, 0., 5.6), v3(0.8, 0., 9.4), v3(-15.2, 0., 8.8), v3(10.6, 0., 12.6), v3(24.4, 0., -14.1)];
pub const BUSHES: [V3; 7] = [v3(2.2, 0., 4.8), v3(-3.6, 0., 7.8), v3(8.6, 0., -2.8), v3(-9.6, 0., -3.6), v3(6.0, 0., 15.4), v3(3.4, 0., -14.6), v3(-18.4, 0., -3.0)];
/// Hidden moonseeds: in the pond, on the lake, above the tower, over the hilltop, deep in the grove, out over the gap, and in the air by the start.
pub const SEEDS: [V3; 7] = [v3(5.8, -0.5, 2.4), v3(-11.0, -0.4, -12.4), v3(-4.2, 6.9, -6.2), v3(14.6, 6.6, -5.0), v3(-17.6, 0.9, 10.6), v3(21.3, 3.1, -12.0), v3(0.4, 3.4, 0.6)];
const TREES: [(f32, f32, f32); 22] = [(-1.8, 5.4, 1.0), (5.0, 7.6, 1.2), (-6.2, 8.6, 1.1), (11.4, 0.6, 0.9), (4.2, -5.4, 1.3), (7.4, -9.2, 1.0), (1.2, -10.4, 1.1), (-11.6, 2.6, 0.9), (-15.8, -6.6, 1.2), (3.0, -1.6, 0.8),
    // The grove.
    (-12.6, 6.4, 1.3), (-16.4, 6.0, 1.5), (-12.8, 10.6, 1.4), (-17.8, 8.4, 1.2), (-15.0, 12.4, 1.5), (-10.4, 13.4, 1.1), (-19.2, 4.2, 1.0),
    (0.6, 17.4, 1.2), (16.6, 6.2, 1.1), (18.0, 1.4, 1.3), (-3.6, -18.0, 1.3), (9.4, -16.0, 1.2)];

pub struct World { grid: &'static mut Grid, view: View, rim: [(f32, f32, f32); SEGS], row: usize, left: usize, baked: f32, pub season: u8, pub prev: u8, pub wave: f32, pub origin: V3,
    sides: [Cell<Side>; TREES.len()] }
/// Which side of a tree is showing, which one it is taking over from, the stored size in use, when the side changed, and when the tree was last drawn.
#[derive(Clone, Copy, Default)]
struct Side { now: u8, was: u8, level: u8, since: f32, seen: f32 }

/// Within `w` of the line from `a` to `b`.
fn near_line(x: f32, z: f32, a: V3, b: V3, w: f32) -> bool { let (ex, ez) = (b.x - a.x, b.z - a.z); let k = clamp(((x - a.x) * ex + (z - a.z) * ez) / (ex * ex + ez * ez), 0., 1.); let (dx, dz) = (x - a.x - ex * k, z - a.z - ez * k); dx * dx + dz * dz < w * w }
fn gauss(x: f32, z: f32, c: V3, r: f32) -> f32 { let (dx, dz) = (x - c.x, z - c.z); if dx * dx + dz * dz > 9.0 * r * r { return 0.0; } expn((dx * dx + dz * dz) / (r * r)) }
fn height(x: f32, z: f32) -> f32 {
    let mut h = 0.22 * sin(x * 0.7 + 1.0) * cos(z * 0.6) + 0.12 * sin(x * 1.3 - z * 1.1) + 0.25;
    h += 2.7 * gauss(x, z, TOWER, 3.4) + 4.2 * gauss(x, z, HILL, 4.6);
    h += 0.5 * gauss(x, z, v3(-9.5, 0., 4.0), 2.2) + 0.9 * gauss(x, z, GROVE, 6.0) + 0.7 * gauss(x, z, v3(2.0, 0., -17.0), 3.5);
    // The ring stands on ground that was levelled long ago.
    h = lerp(h, 0.75, 0.9 * gauss(x, z, RING, 4.2));
    for (c, _, r, d) in POOLS { h -= d * gauss(x, z, c, r); }
    h
}
/// Ground colours per season: grass, high grass, sand, path.
const GROUND: [[V3; 4]; 4] = [
    [rgb(0x7a9450), rgb(0x94a066), rgb(0xbfad86), rgb(0xa08766)],
    [rgb(0x647f3e), rgb(0x86924e), rgb(0xc6b080), rgb(0xa2835c)],
    [rgb(0x9a8548), rgb(0xa98d50), rgb(0xad987a), rgb(0x8b6d52)],
    [rgb(0xd2dbe6), rgb(0xe4eaf2), rgb(0xb0bac6), rgb(0xa0a5b4)],
];
const LEAF: [[V3; 2]; 4] = [[rgb(0xc994a2), rgb(0xe2bcc2)], [rgb(0x466f38), rgb(0x678c48)], [rgb(0xa85c2c), rgb(0xc48a3a)], [rgb(0xbcc8d4), rgb(0xdce4ec)]];
const BUSH: [[V3; 2]; 4] = [[rgb(0x57783f); 2], [rgb(0x456a34); 2], [rgb(0x8e6334); 2], [rgb(0xb8c6d2); 2]];
/// Leaves in deep shade, half light and full sun, at both ends of the range that trees differ over.
const LEAVES: [[[V3; 3]; 2]; 4] = [
    [[rgb(0x9a5c74), rgb(0xe09cb2), rgb(0xffd6de)], [rgb(0xa07480), rgb(0xecc0c4), rgb(0xffece6)]],
    [[rgb(0x2c4a2c), rgb(0x4e7a3a), rgb(0x8cb054)], [rgb(0x3a5228), rgb(0x68873c), rgb(0xa8b85a)]],
    [[rgb(0x5c2c20), rgb(0xa4502a), rgb(0xcc7c36)], [rgb(0x70421e), rgb(0xb8782e), rgb(0xdcae4c)]],
    [[rgb(0x8896a8), rgb(0xbcc8d4), rgb(0xe6edf4)]; 2],
];
/// Very bright colours are eased towards white's brightness but keep their hue, so sunlit leaves never burn out into one flat patch.
fn ease(c: V3) -> V3 { let m = c.x.max(c.y).max(c.z); if m > 180.0 { let e = m - 180.0; c * ((180.0 + 75.0 * e * recip(e + 60.0)) * recip(m)) } else { c } }
fn pack24(c: V3) -> u32 { let f = |v: f32| clamp(v, 0., 255.) as u32; f(c.x) << 16 | f(c.y) << 8 | f(c.z) }

impl World {
    pub fn new(grid: &'static mut Grid) -> Self {
        let mut w = World { grid, view: View::new(), rim: [(0., 0., 0.); SEGS], row: 0, left: N, baked: -1.0, season: 0, prev: 0, wave: 99., origin: V3::default(), sides: [const { Cell::new(Side { now: 0, was: 0, level: 0, since: -9., seen: -9. }) }; TREES.len()] };
        let edge = |a: f32| RADIUS + 1.0 * sin(a * 3.0 + 1.0) + 0.7 * sin(a * 5.0) + 0.35 * sin(a * 11.0);
        for j in 0..SEGS { let a = j as f32 * TAU / SEGS as f32; let r = edge(a); let (x, z) = (r * cos(a), r * sin(a)); w.rim[j] = (x, z, height(x, z)); }
        for j in 0..N { for i in 0..N {
            let (x, z) = (land::spot(i), land::spot(j)); let rr = x * x + z * z; w.grid.h[j][i] = 0; w.grid.mat[j][i] = 7 << 5;
            if rr > 26. * 26. { continue; }
            let y = height(x, z);
            if i > 0 && j > 0 && i < N - 1 && j < N - 1 && (rr < 300. || { let r = edge(atan2(z, x)); rr < r * r }) { w.grid.set(i, j, y); }
            let mut pd = 0.0f32; for (c, _, r, _) in POOLS { pd = pd.max(gauss(x, z, c, r)); }
            // Paths run between the nest, the ring and the windy hill.
            let path = (abs(z - 0.9 * sin(x * 0.45) - 1.2) < 0.7 && x > -7.5 && x < 3.2) || near_line(x, z, v3(3.0, 0., 2.0), v3(2.0, 0., 8.6), 0.7) || near_line(x, z, v3(2.0, 0., 8.6), RING, 0.75) || near_line(x, z, v3(3.0, 0., 2.0), v3(11.0, 0., -3.6), 0.7);
            // Contact shade under anything that stands on the ground.
            let mut ao = 1.0; let mut under = |c: V3, r: f32, k: f32| ao *= 1.0 - k * gauss(x, z, c, r);
            for t in TREES { under(v3(t.0, 0., t.1), 1.3 * t.2, 0.5); } for s in STONES { under(s, 0.8, 0.45); } for h in &crate::homes::HOUSES { under(h.at, 2.5, 0.5); } for b in BUSHES { under(b, 1.0, 0.45); } for k in 0..PILLARS { under(pillar(k), 0.8, 0.45); }
            under(TOWER, 1.9, 0.5); under(NEST, 1.6, 0.5); under(GROVE, 5.5, 0.30);
            let kind = if pd > 0.24 { 2 } else if path { 3 } else if y > 1.5 { 1 } else { 0u8 };
            w.grid.mat[j][i] = kind | ((hash((i * 128 + j) as u32) * 7.99) as u8) << 2 | (clamp((ao - 0.3) * 11.4, 0., 7.) as u8) << 5;
        } }
        w
    }
    /// Height of the walkable surface, or None over open sky.
    pub fn ground(&self, x: f32, z: f32) -> Option<f32> {
        let (dx, dz) = (x - ISLET.x, z - ISLET.z);
        if dx * dx + dz * dz < ISLET_R * ISLET_R { return Some(ISLET.y); }
        self.grid.height(x, z)
    }
    pub fn floor(&self, x: f32, z: f32) -> f32 { self.ground(x, z).unwrap_or(0.0) }
    /// Ground colour of one sample, before any light falls on it.
    fn base(&self, i: usize, j: usize) -> V3 {
        let m = self.grid.mat[j][i]; let k = (m & 3) as usize; let (x, z) = (land::spot(i), land::spot(j));
        let mut c = if self.wave > 40.0 { GROUND[self.season as usize][k] } else { GROUND[self.prev as usize][k].lerp(GROUND[self.season as usize][k], self.mix(x, z)) };
        if self.wave < 40.0 { let wv = abs(self.wave - v3(x - self.origin.x, 0., z - self.origin.z).len()); if wv < 1.3 { c = c.lerp(v3(255., 250., 210.), 0.7 * (1.3 - wv) / 1.3); } }
        c * ((0.88 + 0.034 * (m >> 2 & 7) as f32) * (0.3 + 0.1 * (m >> 5) as f32))
    }
    /// Works light into the ground colours, a few rows at a time: daylight moves slowly.
    fn bake(&mut self, e: &Env) {
        let rows = if self.left > 0 { N } else if self.wave < 41.0 { 16 } else { 1 }; self.left = 0;
        for _ in 0..rows {
            let j = self.row; self.row = (self.row + 1) % N;
            for i in 0..N {
                let c = self.base(i, j); let h = &self.grid.h; let (x, z) = (land::spot(i), land::spot(j)); if x * x + z * z > 25. * 25. { continue; }
                let n = if i > 0 && j > 0 && i < N - 1 && j < N - 1 && h[j][i - 1] > 0 && h[j][i + 1] > 0 && h[j - 1][i] > 0 && h[j + 1][i] > 0 {
                    let k = 8.4 / 255.0; v3((h[j][i - 1] as f32 - h[j][i + 1] as f32) * k, 2.0 * CELL, (h[j - 1][i] as f32 - h[j + 1][i] as f32) * k).norm() } else { v3(0., 1., 0.) };
                let d = n.dot(e.sun_dir).max(0.0); let l = e.gnd_amb.lerp(e.sky_amb, n.y * 0.5 + 0.5) + e.sun * d;
                self.grid.lit[j][i] = pack(c.mulv(l) * land::BOOST);
            }
        }
    }
    /// Push a walker out of solid scenery.
    pub fn collide(&self, p: &mut V3) {
        let mut push = |c: V3, r: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
        if p.y < 5.4 { push(TOWER, 1.45); }
        for t in TREES { push(v3(t.0, 0., t.1), 0.45); }
        for s in STONES { push(s, 0.6); }
        for b in BUSHES { push(b, 0.75); }
        for k in 0..PILLARS { push(pillar(k), 0.55); }
        push(HILL, 0.3);
        push(crate::finds::FOLK[1], 0.5);
        
        for h in &crate::homes::HOUSES { h.collide(p, self.floor(h.at.x, h.at.z)); }
    }
    pub fn set_season(&mut self, s: u8, from: V3) { self.prev = self.season; self.season = s & 3; self.wave = 0.0; self.origin = from; }
    #[inline] fn mix(&self, x: f32, z: f32) -> f32 {
        if self.wave > 40.0 { return 1.0; }
        let d = v3(x - self.origin.x, 0., z - self.origin.z).len();
        clamp((self.wave - d) * 0.6, 0., 1.)
    }
    fn tint(&self, t: &[[V3; 2]; 4], k: usize, x: f32, z: f32) -> V3 { t[self.prev as usize][k].lerp(t[self.season as usize][k], self.mix(x, z)) }

    pub fn terrain(&mut self, g: &mut Gfx, t: f32) {
        if t != self.baked { self.baked = t; self.bake(&g.env); }
        g.land(&mut self.view, self.grid);
        // Rocky underside, tapering to a point. Only visible from outside or below.
        if g.eye.x * g.eye.x + g.eye.z * g.eye.z > 360.0 {
        const ROCK: [V3; 4] = [rgb(0x86705a), rgb(0x74645a), rgb(0x5a5054), rgb(0x423e4a)];
        const DROP: [(f32, f32); 4] = [(0.96, -1.4), (0.80, -4.4), (0.48, -8.6), (0.12, -13.0)];
        let mut prev = [Sv::default(); SEGS];
        for (q, r) in prev.iter_mut().zip(&self.rim) { *q = g.vert(v3(r.0, r.2 + 0.02, r.1), v3(r.0, 2.0, r.1).norm(), rgb(0x6f6a48)); }
        for (r, (s, y)) in DROP.iter().enumerate() {
            let mut row = [Sv::default(); SEGS];
            for j in 0..SEGS {
                let n = hash((r * 100 + j) as u32) - 0.5; let s = s + n * 0.12;
                let p = v3(self.rim[j].0 * s, y + n * 1.2, self.rim[j].1 * s);
                row[j] = g.vert(p, v3(p.x, -4.0 + n * 9.0, p.z).norm(), ROCK[r]);
            }
            for j in 0..SEGS { let k = (j + 1) % SEGS; g.quad(prev[j], row[j], row[k], prev[k]); }
            prev = row;
        } }
    }
    /// Pools: gently rippling, partly see-through; frozen in winter. Drawn after anyone who is in them, so that what is under water looks it.
    pub fn pools(&self, g: &mut Gfx, t: f32, rings: &[(V3, f32)]) {
        const SIDES: usize = if S > 1 { 32 } else { 16 }; const OUT: &[f32] = if S > 1 { &[0.22, 0.42, 0.6, 0.76, 0.9, 1.0] } else { &[0.6, 1.0] };
        let ice = self.season == 3 && self.wave > 14.0; let deep = if ice { rgb(0xb8dcf0) } else { rgb(0x35687a) };
        for (c, rad, _, _) in POOLS {
            if !g.sees(c, rad) { continue; }
            // Water mirrors more sky at a shallow angle, and each ripple tilts it a little. The shallows are paler.
            let at = |g: &Gfx, x: f32, z: f32, shore: f32| {
                let tilt = if ice { 0. } else { 0.07 * sin(x * 2.3 + t * 1.4) + 0.06 * sin(z * 3.1 - t * 1.9 + x * 0.8) + if S > 1 { 0.045 * sin(x * 5.3 + z * 4.1 + t * 2.7) } else { 0. } };
                let p = v3(x, WATER + 0.12 * tilt, z); let e = (g.eye - p).norm(); let f = 1.0 - clamp(e.y + tilt, 0., 1.); let f = f * f; let e = &g.env;
                let c = deep.lerp(rgb(0x7fa89c), 0.45 * shore).mulv(e.sky_amb + e.sun * 0.35).lerp(e.zenith.lerp(e.horizon, 0.4), 0.1 + 0.62 * f);
                g.project(p, g.fog(p, c))
            };
            let mid = at(g, c.x, c.z, 0.); let mut last = [mid; SIDES];
            for (n, r) in OUT.iter().enumerate() {
                let mut ring = [mid; SIDES]; let shore = smooth(0.55, 1.0, *r);
                for (j, q) in ring.iter_mut().enumerate() { let a = j as f32 * TAU / SIDES as f32; *q = at(g, c.x + rad * r * cos(a), c.z + rad * r * sin(a), shore); }
                for j in 0..SIDES { let k = (j + 1) % SIDES; if n > 0 { g.tri::<HALF>(last[j], ring[j], ring[k], true); g.tri::<HALF>(last[j], ring[k], last[k], true); } else { g.tri::<HALF>(mid, ring[j], ring[k], true); } }
                last = ring;
            }
            if ice { continue; }
            for i in 0..3 {
                let a = i as f32 * 2.1 + 0.4 * sin(t * 0.3 + i as f32);
                let q = v3(c.x + rad * 0.6 * cos(a), WATER + 0.04, c.z + rad * 0.6 * sin(a));
                fan(g, q, 0.36, if S > 1 { 14 } else { 7 }, rgb(0x5d7f45), 0.8 + a);
                if i == 0 { ell(g, &M::trans(q + v3(0., 0.12, 0.)), v3(0.14, 0.1, 0.14), rgb(0xe0b4c4), 6, 3, 0.1); }
            }
            // Sun on the ripples.
            let shine = g.env.sun.x.max(g.env.sun.y); if shine > 0.25 { for i in 0..if S > 1 { 18 } else { 8 } { let k = t * 0.55 + hash(i + 700); let n = floor(k); let f = k - n; let (a, r) = (hash(i * 31 + n as u32 * 7) * TAU, sqrt(hash(i * 17 + n as u32 * 13)) * 0.9 * rad); if f < 0.35 { g.dot(v3(c.x + r * cos(a), WATER + 0.03, c.z + r * sin(a)), 1, v3(255., 250., 235.)); } } }
        }
        // Rings spreading from a paddling paw, a splash or a fish.
        let pale = g.env.horizon * 0.5;
        for &(c, age) in rings { if age >= RIPPLE { continue; }
            let k = 1.0 - age / RIPPLE; let r = 0.22 + 0.85 * age; let col = pale * (k * k * 0.9); let n = if S > 1 { 20 } else { 10 }; let edge = |g: &Gfx, j: usize, r: f32, c2: V3| { let a = j as f32 * TAU / n as f32; let p = v3(c.x + r * cos(a), WATER + 0.05, c.z + r * sin(a)); g.project(p, if wet(p.x, p.z, 0.) { c2 } else { V3::default() }) };
            for j in 0..n { let (a, b) = (edge(g, j, r, col), edge(g, j + 1, r, col)); let (x, y) = (edge(g, j, r - 0.1 - 0.1 * age, V3::default()), edge(g, j + 1, r - 0.1 - 0.1 * age, V3::default())); g.tri::<ADD>(x, a, b, false); g.tri::<ADD>(x, b, y, false); }
        }
    }
    /// The isle from above, north up, `sc` pixels to the metre, middle at `cx, cy`.
    pub fn map(&mut self, g: &mut Gfx, cx: f32, cy: f32, sc: f32) {
        let (cx, cy, sc) = (cx * SF, cy * SF, sc * SF);
        let (x0, y0, isc) = ((cx - 24. * sc) as i32, (cy - 24. * sc) as i32, recip(sc)); let size = (48. * sc) as i32;
        let fb = g.px();
        for py in y0.max(0)..(y0 + size).min(H as i32) { for px in x0.max(0)..(x0 + size).min(W as i32) {
            let (x, z) = ((px as f32 + 0.5 - cx) * isc, (cy - py as f32 - 0.5) * isc);
            let (i, j) = ((x * (1.0 / CELL) + (N / 2) as f32 + 0.5) as usize, (z * (1.0 / CELL) + (N / 2) as f32 + 0.5) as usize);
            if i < 1 || j < 1 || i >= N - 1 || j >= N - 1 || self.grid.h[j][i] == 0 { continue; }
            let slope = self.grid.at(i - 1, j) - self.grid.at(i + 1, j); let rim = self.grid.h[j][i - 1] == 0 || self.grid.h[j][i + 1] == 0 || self.grid.h[j - 1][i] == 0 || self.grid.h[j + 1][i] == 0;
            fb[py as usize * W + px as usize] = pack(self.base(i, j) * if rim { 0.55 } else { clamp(0.86 + 0.08 * self.grid.at(i, j) + 0.35 * slope, 0.5, 1.3) });
        } }
        let grass = self.tint(&[[GROUND[0][0]; 2], [GROUND[1][0]; 2], [GROUND[2][0]; 2], [GROUND[3][0]; 2]], 0, ISLET.x, ISLET.z);
        g.disc(cx + ISLET.x * sc, cy - ISLET.z * sc, ISLET_R * sc, grass, 0, 65000);
        let water = if self.season == 3 { rgb(0xc4dcec) } else { rgb(0x4f86a0) };
        for (c, rad, _, _) in POOLS { g.disc(cx + c.x * sc, cy - c.z * sc, rad * sc, water, 0, 65000); }
        for (x, z, s) in TREES { let c = self.tint(&LEAF, 0, x, z); let (px, py) = (cx + x * sc, cy - z * sc); g.disc(px + SF, py + SF, 1.5 * s * sc * 0.62, c * 0.45, 0, 65000); g.disc(px, py, 1.5 * s * sc * 0.6, c * 0.85, 0, 65000); }
        for k in 0..PILLARS { let p = pillar(k); g.disc(cx + p.x * sc, cy - p.z * sc, 1.2 * SF, rgb(0xb5b0a6), 0, 65000); }
    }
    /// One tree: works out size, side and colours, then hands a single picture to the painter.
    fn tree(&self, g: &mut Gfx, i: usize, p: V3, s: f32, t: f32, pet: V3) {
        let q = g.project(p, V3::default()); let k = g.focal * q.w * (1.0 / (65000.0 * NEAR)); if q.w == 0.0 || k > g.focal { return; }
        let h = |n: u32| hash(i as u32 * 16 + n + 500);
        let (wide, tall) = (3.7 * s * k * (0.92 + 0.16 * h(0)), 3.6 * s * k * (0.90 + 0.2 * h(1)));
        // Pick the stored size closest to one texel per pixel. Less detail leans towards the smaller ones.
        let mut side = self.sides[i].get(); let fresh = (0.0..0.3).contains(&(t - side.seen));
        let (mut level, mut per) = (0u8, 128.0 * recip(wide)); let most = 0.55 + 0.65 * g.detail; let kept = per * [1.0, 0.5, 0.25, 0.125][side.level as usize];
        while per > most && level < 3 { per *= 0.5; level += 1; }
        // Some slack, so that a tree near the limit does not flicker between two sizes.
        if fresh && (kept < most * 1.12 || side.level == 3) && (kept > most * 0.44 || side.level == 0) { level = side.level; }
        side.level = level;
        // The side that faces us. When another side comes round, it dissolves in over a third of a second.
        let flip = h(2) > 0.5; let a = atan2(g.eye.x - p.x, g.eye.z - p.z); let a = (if flip { -a } else { a }) * (1.0 / TAU) + h(3) + 2.0; let a = (a - floor(a)) * VIEWS as f32;
        let near = (floor(a + 0.5) as usize % VIEWS) as u8; let off = { let d = abs(a - side.now as f32); d.min(VIEWS as f32 - d) };
        if !fresh || off > 1.6 { side = Side { now: near, was: near, since: t - 1.0, ..side }; }
        else if off > 0.62 && t - side.since > 0.35 { side = Side { now: near, was: side.now, since: t, ..side }; }
        side.seen = t; self.sides[i].set(side); let kind = (hash(i as u32 + 77) * 1.99) as usize * VIEWS;
        let turn = clamp((t - side.since) * 46.0, 0., 16.) as u8; let (one, two, turn) = if turn >= 16 { (side.now, side.now, 0) } else { (side.was, side.now, turn) };
        let (x, z) = (p.x, p.z); let m = self.mix(x, z); let (old, new) = (self.prev as usize, self.season as usize); let hue = h(4);
        let leaf = |n: usize| { let f = |s: usize| LEAVES[s][0][n].lerp(LEAVES[s][1][n], hue); f(old).lerp(f(new), m) };
        let snow = lerp((old == 3) as u32 as f32, (new == 3) as u32 as f32, m); let cover = (1.0 - snow) * 16.0 + 0.5;
        // Deep shade, half light and full sun.
        let see = v3(-g.fw.x, 0.0, -g.fw.z); let sun = g.env.sun_dir; let up = v3(0., 1., 0.); let mid = p + up * (2.2 * s) + see * s;
        let (under, side_on) = ((see - up * 0.6).norm(), (see + up).norm());
        let bark = rgb(0x9a7a5c).lerp(rgb(0x8c8070), h(5)); let low = p + up * s + see * 0.2; let lit = |g: &Gfx, p: V3, n: V3, c: V3| pack24(ease(g.shade(p, n, c)));
        let (bd, bl) = (bark * 0.5, bark * 1.3); let (wd, wl) = (rgb(0xaebccc), rgb(0xf2f5fa));
        // With the sun behind us everything we see is lit, so half light has to stay darker to keep the clumps apart.
        let facing = clamp(sun.dot(see), 0., 1.);
        let ink = [lit(g, mid, under, leaf(0)), lit(g, mid, side_on, leaf(1) * (1.0 - 0.45 * facing)), lit(g, mid, sun, leaf(2)), lit(g, low, see, bd), lit(g, low, side_on, bl), pack24(g.shade(low, side_on, bd.lerp(wd, snow))), pack24(g.shade(low, up, bl.lerp(wl, snow)))];
        // Sun from the left or right brightens that half; sun behind us brightens it all.
        let (across, front) = (sun.dot(g.rt) * 1100.0, sun.dot(see) * 300.0 + 90.0 - 220.0 * facing);
        let fix = |v: f32| (v * 65536.0) as i32; let texels = (128 >> level) as f32; let n = recip(texels);
        if abs(q.x) + wide > 8000. || abs(q.y) + tall > 8000. { return; }
        let sway = 0.05 * sin(t * 1.1 + i as f32) * tall * 256.0;
        // A tree standing between us and the pet turns see-through.
        let (e, o) = (p - g.eye, pet - g.eye); let (d, dp) = (e.dot(g.fw), o.dot(g.fw)); let aside = abs(e.dot(g.rt) - o.dot(g.rt) * d * recip(dp.max(0.5)));
        let fade = (11.0 * clamp((dp - d) * 1.6, 0., 1.) * clamp((2.1 * s - aside) * 1.6, 0., 1.)) as u8;
        g.card(Card { at: (fix(q.x - wide * 0.5), fix(q.y - tall)), big: (fix(wide * n), fix(tall * n)), step: (fix(texels * recip(wide)), fix(texels * recip(tall))), sway: sway as i32,
            art: [kind as u8 + one, kind as u8 + two], turn, level, flip, cover: cover as u8, fade, glow: (front - across) as i32, slope: (across * 2.0) as i32, w: q.w as u16, ink });
    }
    pub fn scenery(&self, g: &mut Gfx, t: f32, lamp: f32, night: f32, fruit: &[f32; BUSHES.len()], learned: u8, near: usize, pet: V3) {
        let bark = rgb(0x7a6552);
        for (i, &(x, z, s)) in TREES.iter().enumerate() {
            // Trees right in front of the lens are hidden so they never block the view.
            let (ex, ez) = (x - g.eye.x, z - g.eye.z); if ex * ex + ez * ez < 9.0 * s && g.eye.y < 5.5 { continue; }
            if !g.sees(v3(x, 1.6 * s, z), 2.6 * s) { continue; }
            self.tree(g, i, v3(x, self.floor(x, z) - 0.1, z), s, t, pet);
        }
        for (i, b) in BUSHES.iter().enumerate() {
            if !g.sees(*b, 1.2) { continue; }
            let m = M::trans(v3(b.x, self.floor(b.x, b.z) + 0.25, b.z)).ry(i as f32 * 2.0);
            foliage(g, &m, v3(0.72, 0.56, 0.64), self.tint(&BUSH, 0, b.x, b.z), 8, 5, i as u32 + 90);
            let s = clamp(fruit[i], 0., 1.);
            if s > 0.15 { for k in 0..5 { let a = k as f32 * 1.256; ell(g, &m.at(v3(0.6 * cos(a), 0.18 + 0.1 * sin(a * 2.), 0.54 * sin(a))), v3(0.13, 0.14, 0.13) * s, rgb(0xc23a2c), 5, 3, 0.12); } }
        }
        // Lamp tower.
        let ty = self.floor(TOWER.x, TOWER.z) - 0.2;
        let m = M::trans(v3(TOWER.x, ty, TOWER.z));
        for k in 0..3 { let f = k as f32; prism(g, &m.at(v3(0., f * 1.1, 0.)), 1.2 - f * 0.14, 1.06 - f * 0.14, 1.1, 9, if k & 1 == 0 { rgb(0xc9bda6) } else { rgb(0x5f7f85) }, 0.0, tex::STONE); }
        cone(g, &m.at(v3(0., 3.3, 0.)), 1.05, 1.05, 0.16, 9, rgb(0x75604f), 0.0);
        cone(g, &m.at(v3(0., 3.46, 0.)), 0.5, 0.5, 0.6, 7, rgb(0x8c8674).lerp(rgb(0xffdf8a), clamp(lamp * 3., 0., 1.)), lamp);
        cone(g, &m.at(v3(0., 4.06, 0.)), 0.95, 0.03, 0.85, 9, rgb(0x94503f), 0.0);
        let door = m.ry(-0.6);
        ell(g, &door.at(v3(0., 0.5, 1.08)), v3(0.34, 0.62, 0.1), rgb(0x5a3b34), 7, 4, 0.0);
        ell(g, &door.at(v3(0., 1.95, 0.94)), v3(0.17, 0.22, 0.08), rgb(0xffd070), 6, 3, 0.15 + 0.85 * night);
        // Nest: a woven dome with a warm doorway.
        let m = M::trans(v3(NEST.x, self.floor(NEST.x, NEST.z), NEST.z)).ry(2.2);
        rough(g, &m, v3(1.15, 1.05, 1.15), rgb(0x8f7450), 9, 5, 0.06, 200, tex::STONE);
        foliage(g, &m.at(v3(0., 0.95, 0.)), v3(0.55, 0.3, 0.55), self.tint(&BUSH, 0, NEST.x, NEST.z), 6, 4, 210);
        ell(g, &m.at(v3(0., 0.3, 0.86)), v3(0.46, 0.48, 0.36), rgb(0x4a2f3a).lerp(rgb(0xffb35c), 0.25 + 0.6 * night), 7, 4, 0.5);
        // Humming stones.
        for (i, s) in STONES.iter().enumerate() {
            let y = self.floor(s.x, s.z) - 0.1;
            let m = M::trans(v3(s.x, y, s.z)).ry(i as f32 * 1.3).rz(0.08 * sin(i as f32 * 2.0));
            prism(g, &m, 0.42, 0.26, 1.35, 6, rgb(0x8c8d8e), 0.0, tex::STONE);
            let on = learned >> i & 1 == 1;
            let pulse = 0.5 + 0.5 * sin(t * 3.0 + i as f32);
            let c = SONG_COL[i];
            for k in 0..5 { let a = k as f32 * 1.2566 + 0.63; ell(g, &m.at(v3(0.36 * cos(a), 0.78, 0.36 * sin(a))), v3(0.08, 0.17, 0.08), c, 4, 3, if on { 1.0 } else { 0.35 + 0.4 * pulse }); }
            if on || near == i { ell(g, &m.at(v3(0., 1.65 + 0.06 * sin(t * 2.), 0.)).ry(t), v3(0.13, 0.17, 0.13), c, 4, 2, 1.0); }
        }
        // The old ring: leaning pillars, some still joined by a lintel.
        if g.sees(RING + v3(0., 1., 0.), 5.5) { for k in 0..PILLARS {
            let p = pillar(k); let y = self.floor(p.x, p.z) - 0.15; let tall = 1.9 + 0.5 * hash(k as u32 + 60) - if k == 4 { 1.1 } else { 0.0 };
            let m = M::trans(v3(p.x, y, p.z)).ry(k as f32 * 1.9).rz(0.07 * sin(k as f32 * 3.1));
            prism(g, &m, 0.44, 0.36, tall, 5, rgb(0x858078), 0.0, tex::STONE);
            if k == 0 || k == 2 { let q = pillar(k + 1); let c = (p + q) * 0.5; rough(g, &M::trans(v3(c.x, y + 2.35, c.z)).ry(-atan2(q.z - p.z, q.x - p.x)), v3(2.0, 0.24, 0.42), rgb(0x8d877d), 8, 4, 0.05, 230 + k as u32, tex::STONE); }
        } }
        // The windy hill: a post, a long string, and a giant kite with a ribbon tail.
        if g.sees(HILL + v3(2.5, 7.5, -1.2), 6.5) {
            let base = v3(HILL.x, self.floor(HILL.x, HILL.z), HILL.z);
            prism(g, &M::trans(base), 0.12, 0.08, 1.3, 5, bark, 0.0, tex::STONE);
            let k = base + v3(4.4 + 0.9 * sin(t * 0.5), 6.6 + 0.6 * sin(t * 0.83), -2.4 + 1.1 * sin(t * 0.37)); let up = v3(0., 1., 0.);
            let side = v3(cos(t * 0.31), 0.25 * sin(t * 1.3), sin(t * 0.31)).norm(); let (l, r) = (k - side * 1.1, k + side * 1.1); let top = k + v3(-0.35, 1.25, 0.2); let bot = k + v3(0.35, -1.7, -0.2);
            let v = |g: &Gfx, p: V3, c: V3| { let s = g.shade(p, up, c); g.project(p, s) };
            let (red, sand) = (rgb(0xa8483a), rgb(0xd8c08a)); let (kr, ks) = (v(g, k, red), v(g, k, sand));
            let (tr, ts) = (v(g, top, red), v(g, top, sand)); let (br, bs) = (v(g, bot, red), v(g, bot, sand)); let (lr, ls) = (v(g, l, red), v(g, l, sand)); let (rr, rs) = (v(g, r, red), v(g, r, sand));
            g.tri::<OPAQUE>(kr, tr, lr, false); g.tri::<OPAQUE>(ks, ts, rs, false); g.tri::<OPAQUE>(ks, bs, ls, false); g.tri::<OPAQUE>(kr, br, rr, false);
            let post = base + v3(0., 1.25, 0.); for i in 1..14 { let f = i as f32 / 14.0; g.dot(post.lerp(k, f) - v3(0., 1.1 * f * (1.0 - f), 0.), 1, rgb(0xcfc6b0)); }
            let mut a = bot; for i in 0..5 { let b = a + v3(0.32 + 0.14 * sin(t * 2.0 + i as f32), -0.34, 0.2 * sin(t * 2.6 + i as f32 * 1.1)); let c = if i & 1 == 0 { red } else { sand }; let (p, q, w) = (v(g, a, c), v(g, b + side * 0.16, c), v(g, b - side * 0.16, c)); g.tri::<OPAQUE>(p, q, w, false); a = b; }
        }
        // Outlying islet.
        let m = M::trans(ISLET);
        cone(g, &M { y: v3(0., -1., 0.), x: v3(-1., 0., 0.), ..m }, ISLET_R, 0.2, 3.4, 9, rgb(0x74645a), 0.0);
        fan(g, ISLET, ISLET_R + 0.05, 12, self.tint(&[[GROUND[0][0]; 2], [GROUND[1][0]; 2], [GROUND[2][0]; 2], [GROUND[3][0]; 2]], 0, ISLET.x, ISLET.z), 0.0);
        // Grass tufts and flowers bend with the wind.
        let tuft = [[rgb(0x748f48); 2], [rgb(0x5c7a38); 2], [rgb(0x9c8244); 2], [rgb(0xc4ced8); 2]];
        // Tufts grow on a grid that follows the camera, so the meadow is equally thick everywhere.
        let (cx, cz) = (floor((g.eye.x + g.fw.x * 7.5) * (1.0 / 1.5)) as i32, floor((g.eye.z + g.fw.z * 7.5) * (1.0 / 1.5)) as i32);
        for k in 0..121i32 {
            let (gx, gz) = (cx + k % 11 - 5, cz + k / 11 - 5); let i = (gx + 64) as u32 * 131 + (gz + 64) as u32;
            if hash(i) < 0.25 { continue; }
            let (x, z) = ((gx as f32 + hash(i + 7)) * 1.5, (gz as f32 + hash(i + 13)) * 1.5);
            if x * x + z * z > 400.0 || wet(x, z, 0.3) || !g.sees(v3(x, 0.8, z), 1.6 + 2.0 * abs(x) * 0.1) { continue; }
            let p = v3(x, self.floor(x, z), z);
            let b = 0.10 * sin(t * 2.2 + x);
            let c = self.tint(&tuft, 0, x, z);
            let far = { let d = p - g.eye; clamp((190.0 - d.dot(d)) * 0.02, 0., 1.) }; if far <= 0.05 { continue; }
            let h = (0.26 + 0.2 * hash(i + 90)) * far;
            let up = v3(0., 1., 0.);
            // Three thin blades, dark at the root and light at the tip.
            let (lo, hi) = (g.shade(p, up, c * 0.62), g.shade(p, up, c * 1.2)); let near = { let d = p - g.eye; d.dot(d) < 150.0 };
            for (o, l, k) in [(0.0f32, 0.0f32, 1.0f32), (-0.07, -0.13, 0.78), (0.08, 0.15, 0.7)] {
                if !near && o != 0.0 { break; } let wd = if near { 0.035 } else { 0.07 }; let q = p + g.rt * o;
                let (l0, r0, tip) = (g.project(q - g.rt * wd, lo), g.project(q + g.rt * wd, lo), g.project(q + g.rt * l + v3(b, h * k, 0.), hi)); g.tri::<OPAQUE>(l0, tip, r0, false);
            }
            if i % 3 == 0 && self.season < 2 { g.dot(p + v3(b, h + 0.03, 0.), 2, SONG_COL[(i % 5) as usize]); }
        }
    }
}
const PILLARS: usize = 7;
fn pillar(k: usize) -> V3 { let a = k as f32 * TAU / PILLARS as f32 + 0.35; v3(RING.x + 4.0 * cos(a), 0., RING.z + 4.0 * sin(a)) }
pub const SONG_COL: [V3; 5] = [rgb(0x7fe07a), rgb(0xff9fc4), rgb(0x8fa2ff), rgb(0x7fe9ee), rgb(0xffcf5c)];

/// Light and sky for a time of day in 0..1 (0 = dawn, .25 = noon, .5 = dusk, .75 = midnight).
pub fn daylight(t: f32, season: u8) -> (Env, f32) {
    struct K { z: u32, h: u32, a: u32, sun: u32, amb: u32, gnd: u32, s: f32 }
    const KS: [K; 5] = [
        K { z: 0x5c7ba6, h: 0xe2bfa0, a: 0xa8949c, sun: 0xffc994, amb: 0x8288a4, gnd: 0x605448, s: 1.0 },
        K { z: 0x3f74b0, h: 0xc2d3da, a: 0x93acbd, sun: 0xfff0d0, amb: 0x8496b4, gnd: 0x5a5444, s: 1.05 },
        K { z: 0x46507e, h: 0xd99468, a: 0x7d5a6c, sun: 0xffa262, amb: 0x74708e, gnd: 0x54443c, s: 1.0 },
        K { z: 0x0b1228, h: 0x2c3a58, a: 0x141c34, sun: 0x8fa6d8, amb: 0x3e4a70, gnd: 0x20263a, s: 0.5 },
        K { z: 0x0b1228, h: 0x2c3a58, a: 0x141c34, sun: 0x8fa6d8, amb: 0x3e4a70, gnd: 0x20263a, s: 0.5 },
    ];
    let t = t - floor(t);
    let (a, b, f) = if t < 0.08 { (0, 1, smooth(0.0, 0.08, t)) } else if t < 0.42 { (1, 1, 0.) } else if t < 0.5 { (1, 2, smooth(0.42, 0.5, t)) }
        else if t < 0.58 { (2, 3, smooth(0.5, 0.58, t)) } else if t < 0.92 { (3, 4, 0.) } else { (4, 0, smooth(0.92, 1.0, t)) };
    let (p, q) = (&KS[a], &KS[b]);
    let c = |x: u32, y: u32| rgb(x).lerp(rgb(y), f);
    let night = if t < 0.5 { 0. } else if t < 0.58 { f } else if t < 0.92 { 1. } else { 1. - f };
    let az = t * TAU * 0.9 + 0.5;
    let sd = v3(cos(az) * 0.65, 0.75, sin(az) * 0.65).norm();
    let k = 1.0 / 255.0;
    let mut e = Env { sun_dir: sd, sun: c(p.sun, q.sun) * (k * lerp(p.s, q.s, f)), sky_amb: c(p.amb, q.amb) * k, gnd_amb: c(p.gnd, q.gnd) * k, zenith: c(p.z, q.z), horizon: c(p.h, q.h), abyss: c(p.a, q.a), fog0: 11., fog1: 66., lamp_pos: V3::default(), lamp: V3::default() };
    if season == 3 { let gray = rgb(0xc4d2e6) * lerp(1.0, 0.3, night); e.zenith = e.zenith.lerp(gray, 0.35); e.horizon = e.horizon.lerp(gray, 0.4); }
    (e, night)
}
pub fn sky_things(g: &mut Gfx, t: f32, day: f32, night: f32) {
    if night > 0.05 { for i in 0..70u32 {
        let (a, e) = (hash(i + 7) * TAU, 0.05 + 1.1 * hash(i + 900));
        let d = v3(cos(a) * cos(e), sin(e), sin(a) * cos(e));
        let tw = 0.6 + 0.4 * sin(t * 2.0 + i as f32 * 3.0);
        g.dot(g.eye + d * 90.0, if i % 9 == 0 { 2 } else { 1 }, v3(255., 250., 225.) * (night * tw) + g.env.zenith * (1.0 - night * tw));
    } }
    let a = day * TAU;
    let place = |a: f32| g.eye + v3(cos(a) * 60.0, sin(a) * 34.0 + 8.0, 52.0);
    let (sun, moon) = (place(a), place(a + PI));
    g.glow(sun, 20.0, v3(120., 90., 50.));
    let s = g.project(sun, V3::default()); if s.w > 0.0 { g.disc(s.x, s.y, 8.0 * SF, rgb(0xfff3c4), 0, s.w as u16); }
    if night > 0.2 {
        g.glow(moon, 14.0, v3(50., 60., 90.));
        let s = g.project(moon, V3::default());
        if s.w > 0.0 { g.disc(s.x, s.y, 9.0 * SF, rgb(0xeef0ff), 0, s.w as u16); g.disc(s.x - 3. * SF, s.y - 2. * SF, 2.2 * SF, rgb(0xccd2ee), 0, s.w as u16); g.disc(s.x + 3. * SF, s.y + 3. * SF, 1.6 * SF, rgb(0xccd2ee), 0, s.w as u16); }
    }
    // A slow sea of clouds around and below the isle.
    for i in 0..16u32 {
        let r = 37.0 + 18.0 * hash(i + 40);
        let a = i as f32 * TAU / 16.0 + t * 0.008 + hash(i) * 0.3;
        let y = -12.0 + 6.0 * hash(i + 80) + if i % 4 == 0 { 18.0 } else { 0.0 };
        let m = M::trans(v3(r * cos(a), y, r * sin(a))).ry(-a);
        // Each cloud is a handful of soft puffs, bright above and shaded below.
        let s = 3.0 + 2.8 * hash(i + 20);
        let day = g.env.sun + g.env.sky_amb; let lit = v3(212., 210., 206.).mulv(day).lerp(g.env.horizon, 0.35); let dim = lit.lerp(g.env.abyss, 0.55);
        for k in 0..7u32 {
            let u = k as f32 / 6.0 * 2.0 - 1.0; let h = hash(i * 9 + k); let low = k & 1 == 0;
            let p = m.pt(v3(0., s * (if low { -0.14 } else { 0.26 * (1.2 - abs(u)) } + 0.12 * h), u * s * 1.5));
            let q = g.project(p, V3::default()); if q.w == 0.0 { continue; }
            let r = s * (0.86 - 0.42 * abs(u) + 0.2 * h) * g.focal * q.w * (1.0 / (65000.0 * NEAR));
            if q.x > -r && q.x < W as f32 + r && q.y > -r && q.y < H as f32 + r { g.disc(q.x, q.y, r.min(46.0 * SF), if low { dim } else { lit }, 2, q.w as u16); }
        }
    }
}
