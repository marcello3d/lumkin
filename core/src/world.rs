//! The floating land: ground, water, scenery, seasons and light. Its plan is in `lay.rs`.
use crate::gfx::*;
use crate::math::*;
use crate::models::*;
use crate::land::{self, Grid, View, CELL, FAR_ALL, FR, N, R, UNIT};
pub use crate::lay::*;
use crate::tex;
use crate::trees::{Card, VIEWS};
#[cfg(feature = "mono")] #[path = "yard.rs"] mod yard;

/// How far a change of season has to spread before it is done, and where `wave` rests afterwards.
const WAVE_DONE: f32 = 260.; pub const WAVE_MAX: f32 = 315.;
/// Seconds a ripple on the water lasts.
pub const RIPPLE: f32 = 1.5;
/// Hidden moonseeds: in the pond, on the lake, above the tower, over the hilltop, deep in the grove, out over the gap, and in the air by the start.
pub const SEEDS: [V3; 7] = [v3(5.8, -0.5, 2.4), v3(-11.0, -0.4, -12.4), v3(-4.2, 8.1, -6.2), v3(14.6, 6.6, -5.0), v3(-17.6, 0.9, 10.6), v3(21.3, 3.1, -12.0), v3(0.4, 3.4, 0.6)];

include!(concat!(env!("OUT_DIR"), "/sizes.rs"));
/// What grows, sorted by blocks of 8 m, and where each block starts. Eight bytes each: see `shape.rs`.
static GROWTH: [u8; THINGS * 8] = *include_bytes!(concat!(env!("OUT_DIR"), "/things.bin"));
static START: [u8; (BLOCKS * BLOCKS + 1) * 2] = *include_bytes!(concat!(env!("OUT_DIR"), "/start.bin"));
/// The edge of the land, then that of the Sky Well, then the inner and the outer lip of the gap round Glassmere. Where there is no wall, the height is far below.
static RIM: [u8; (RIMS + WELLS + 2 * GAPS) * 12] = *include_bytes!(concat!(env!("OUT_DIR"), "/rim.bin"));
fn rim(k: usize) -> V3 { let f = |n: usize| { let b = &RIM[k * 12 + n * 4..][..4]; f32::from_le_bytes([b[0], b[1], b[2], b[3]]) }; v3(f(0), f(1), f(2)) }
/// A tree (`what` 0), bush (1), boulder (2) or dry scrub (3). `look` decides how it looks.
#[derive(Clone, Copy)] pub struct Thing { pub p: V3, pub s: f32, pub what: u8, look: u8 }
fn thing(n: usize) -> Thing {
    count::add(count::FLASH, 2); let b = &GROWTH[n * 8..][..8]; let at = |k: usize| i16::from_le_bytes([b[k], b[k + 1]]) as f32 * 0.01;
    Thing { p: v3(at(0), land::LOW + u16::from_le_bytes([b[4], b[5]]) as f32 * (UNIT / 64.0), at(2)), s: b[6] as f32 * 0.02, what: b[7] & 3, look: b[7] >> 2 }
}
fn block(k: usize) -> core::ops::Range<usize> { let b = &START[k * 2..][..4]; u16::from_le_bytes([b[0], b[1]]) as usize..u16::from_le_bytes([b[2], b[3]]) as usize }
/// Things looked at closely in one frame, and trees whose showing side is remembered.
const MOST: usize = 64; const SIDES: usize = 64;

pub struct World { grid: &'static mut Grid, view: View, row: usize, far: usize, fresh: bool, baked: f32, pub season: u8, pub prev: u8, pub wave: f32, pub origin: V3,
    /// How far the fountain keeps walkers out: 0 until it is begun.
    pub basin: f32,
    /// The drawbridge of Glassmere lies over the gap and carries whoever steps on it.
    pub bridge: bool,
    /// How far away things still grow, so that there are never too many at once; what is in view; and which tree each side is about.
    reach: f32, grown: f32, crowd: usize, list: [u16; MOST], sides: [Side; SIDES] }
/// Which side of a tree is showing, which one it is taking over from, the stored size in use, when the side changed, and when the tree was last drawn.
#[derive(Clone, Copy, Default)]
struct Side { who: u16, now: u8, was: u8, level: u8, since: f32, seen: f32 }

/// Ground colours per season: grass, high grass, sand, path; then snow (left to burn out in full sun, as snow does), rock, dune, moss, barley, mud, gems, blossom, cobble.
const GROUND: [[V3; KINDS]; 4] = [
    [rgb(0x7a9450), rgb(0x94a066), rgb(0xbfad86), rgb(0xa08766), v3(222., 232., 246.), rgb(0x8a8580), rgb(0xe8c48a), rgb(0x55703e), rgb(0x9aa650), rgb(0x67704a), rgb(0x7a76a0), rgb(0x86a055), rgb(0xa8a090)],
    [rgb(0x647f3e), rgb(0x86924e), rgb(0xc6b080), rgb(0xa2835c), v3(220., 230., 245.), rgb(0x8c867e), rgb(0xecc27c), rgb(0x425e34), rgb(0xcaa648), rgb(0x5a6440), rgb(0x766f9c), rgb(0x739048), rgb(0xaaa08c)],
    [rgb(0x9a8548), rgb(0xa98d50), rgb(0xad987a), rgb(0x8b6d52), v3(220., 228., 240.), rgb(0x867d76), rgb(0xe2b678), rgb(0x74603a), rgb(0xb08a4a), rgb(0x6c6240), rgb(0x78709a), rgb(0xa08c4c), rgb(0xa09484)],
    [rgb(0xd2dbe6), rgb(0xe4eaf2), rgb(0xb0bac6), rgb(0xa0a5b4), v3(228., 236., 248.), rgb(0x9298a4), rgb(0xd6cdc0), rgb(0xb4c0c8), rgb(0xd8d8d4), rgb(0xa8b2b8), rgb(0xa6a8cc), rgb(0xd6dee8), rgb(0xb4b8c2)],
];
/// Light as it falls on the ground, ready to be worked into many cells.
struct Light { mid: V3, up: V3, sun: V3, dir: V3 }
impl Light {
    fn new(e: &Env) -> Light { Light { mid: (e.sky_amb + e.gnd_amb) * (0.5 * land::BOOST), up: (e.sky_amb - e.gnd_amb) * (0.5 * land::BOOST), sun: e.sun * land::BOOST, dir: e.sun_dir } }
    /// Colour `c` on a slope. The palest kinds of ground would burn out and lose their hue in full sun, so the new ones are eased, all but the snow.
    #[inline(always)] fn on(&self, c: V3, (a, b): (f32, f32), new: bool) -> u16 {
        const E: f32 = 2.0 * CELL; let (x, z) = (a * UNIT, b * UNIT); let k = inv_sqrt(x * x + z * z + E * E); let d = ((x * self.dir.x + E * self.dir.y + z * self.dir.z) * k).max(0.0);
        let c = c.mulv(self.mid + self.up * (E * k) + self.sun * d); pack(if new { ease(c) } else { c })
    }
}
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
        land::load(grid);
        World { grid, view: View::new(), row: 0, far: 0, fresh: true, baked: -1.0, season: 0, prev: 0, wave: WAVE_MAX, origin: V3::default(), basin: 0., bridge: false, reach: 60., grown: -1., crowd: 0, list: [0; MOST], sides: [const { Side { who: 0, now: 0, was: 0, level: 0, since: -9., seen: -9. } }; SIDES] }
    }
    /// Height of the walkable surface, or None over open sky. Works anywhere on the land.
    pub fn ground(&self, x: f32, z: f32) -> Option<f32> {
        let (dx, dz) = (x - ISLET.x, z - ISLET.z);
        if dx * dx + dz * dz < ISLET_R * ISLET_R { return Some(ISLET.y); }
        let h = self.grid.height(x, z); if self.bridge { if let Some(y) = self.deck(x, z) { return Some(h.map_or(y, |h| h.max(y))); } } h
    }
    /// Height of the lowered drawbridge above a point it covers. It bends up a little in the middle.
    pub fn deck(&self, x: f32, z: f32) -> Option<f32> {
        let (dx, dz) = (x - BRIDGE.x, z - BRIDGE.z); if dx * dx + dz * dz > 100. { return None; }
        let (a, s) = (dx * OUT.x + dz * OUT.z, dx * OUT.z - dz * OUT.x); if a < -0.7 || a > MOAT + 1.1 || abs(s) > WIDE_B { return None; }
        Some(self.deck_at(a))
    }
    /// The same by distance from the inner lip.
    pub fn deck_at(&self, a: f32) -> f32 { let end = |a: f32| self.grid.height(BRIDGE.x + OUT.x * a, BRIDGE.z + OUT.z * a).unwrap_or(0.9); let k = (a + 0.7) * (1.0 / (MOAT + 1.8)); lerp(end(-0.8), end(MOAT + 1.2), k) + 0.1 + 0.9 * k * (1.0 - k) }
    pub fn floor(&self, x: f32, z: f32) -> f32 { self.ground(x, z).unwrap_or(0.0) }
    /// Which kind of ground is at a point.
    pub fn kind(&self, x: f32, z: f32) -> u32 { self.grid.kind(x, z) as u32 }
    /// How steep the ground is along a direction: metres up for each metre forward.
    pub fn climb(&self, p: V3, d: V3) -> f32 { let d = d.norm(); match (self.grid.height(p.x, p.z), self.grid.height(p.x + d.x * 0.7, p.z + d.z * 0.7)) { (Some(a), Some(b)) => (b - a) * (1.0 / 0.7), _ => 0. } }
    /// Points away from the nearest open sky, or zero when there is solid ground all around within `r`.
    pub fn inward(&self, p: V3, r: f32) -> V3 {
        // Hardly anywhere is near an edge: only the rim, the Sky Well and the holes in between need a closer look.
        let q = p.x * p.x + p.z * p.z; let (dx, dz) = (p.x - ISLET.x, p.z - ISLET.z); let g = p - REGIONS[GLASS].at; let g = g.x * g.x + g.z * g.z; let (a, b) = (GAP_IN - 0.5 - r, GAP_IN + MOAT + 0.6 + r);
        if q < (COAST_MIN - 7.) * (COAST_MIN - 7.) && dx * dx + dz * dz > (8.5 + r) * (8.5 + r) && r < 6. && (g < a * a || g > b * b) { return V3::default(); }
        let none = |x: f32, z: f32| self.grid.height(x, z).is_none() && !(self.bridge && self.deck(x, z).is_some());
        let mut o = V3::default(); for k in 0..12 { let a = k as f32 * TAU / 12.; let d = v3(cos(a), 0., sin(a)); if none(p.x + d.x * r, p.z + d.z * r) { o = o - d; } }
        if o.dot(o) > 0.01 { o.norm() } else if none(p.x, p.z) { v3(-p.x, 0., -p.z).norm() } else { V3::default() }
    }
    /// For the simulator: does the window hold the same as flash?
    pub fn window_true(&self, x: f32, z: f32) -> bool { self.grid.height_from(x, z, true) == self.grid.height_from(x, z, false) }
    /// Ground colour at a point, before any light falls on it. `ring` is how wide the glowing front of a new season is.
    #[inline(always)] fn hue(&self, x: f32, z: f32, ring: f32, of: impl Fn(&[V3; KINDS]) -> V3) -> V3 {
        let new = of(&GROUND[self.season as usize]); if self.wave > WAVE_DONE { return new; }
        let d = v3(x - self.origin.x, 0., z - self.origin.z).len(); let c = of(&GROUND[self.prev as usize]).lerp(new, clamp((self.wave - d) * 0.6, 0., 1.));
        let off = abs(self.wave - d); if off < ring { c.lerp(v3(255., 250., 210.), 0.7 * (ring - off) * recip(ring)) } else { c }
    }
    /// Fills one cell of the window from flash and lights it.
    #[inline(always)] fn cell(&mut self, l: &Light, i: i32, j: i32) {
        let w = land::word(i, j); let k = land::slot(i, j); if w.0 == 0 { self.grid.h[k] = 0; self.grid.lit[k] = 0; return; }
        let c = self.hue(land::spot(i), land::spot(j), 1.3, |g| g[w.kind()]) * w.tone();
        self.grid.h[k] = if w.high() > 0 { (w.high() << 6) as u16 | w.kind() as u16 } else { 0 }; self.grid.lit[k] = l.on(c, w.lean(), w.kind() > PATH as usize && w.kind() != SNOW as usize);
    }
    /// Lights one cell of the coarse map.
    fn far_cell(&mut self, l: &Light, k: usize) -> bool {
        let w = land::rough(k); if w.none() { return false; } let (a, b, m) = w.kinds(); let at = |k: usize| land::spot((k * land::WIDE) as i32);
        let c = self.hue(at(k % FR), at(k / FR), 2.4, |g| g[a].lerp(g[b], m)) * w.tone(); self.grid.far.flit[k] = l.on(c, w.lean(), a > PATH as usize && a != SNOW as usize); true
    }
    fn cells(&mut self, l: &Light, i: core::ops::Range<i32>, j: core::ops::Range<i32>) { count::add(count::BAKED, i.len() as u32 * j.len() as u32); for j in j { for i in i.clone() { self.cell(l, i, j); } } }
    /// Moves the window along with the view, and works light into the ground colours, a little at a time: daylight moves slowly.
    fn bake(&mut self, g: &Gfx, t: f32) {
        const S: i32 = R as i32; let l = Light::new(&g.env); let (i0, j0) = land::corner(self.grid, g.eye, g.fw, g.rt, g.focal); let (di, dj) = (i0 - self.grid.i0, j0 - self.grid.j0);
        self.grid.i0 = i0; self.grid.j0 = j0;
        // After a jump, or at the very start, all of it is new.
        if self.fresh || !self.grid.full || di.abs() + dj.abs() > S * 3 / 4 { self.cells(&l, i0..i0 + S, j0..j0 + S); self.grid.full = true; }
        else {
            if di != 0 { let i = if di > 0 { i0 + S - di..i0 + S } else { i0..i0 - di }; self.cells(&l, i, j0..j0 + S); }
            if dj != 0 { let j = if dj > 0 { j0 + S - dj..j0 + S } else { j0..j0 - dj }; self.cells(&l, i0..i0 + S, j); }
        }
        if t == self.baked { return; } self.baked = t; let busy = self.wave < WAVE_MAX;
        for _ in 0..if busy { 14 } else { 1 } { self.row += 1; let j = j0 + (self.row as i32 - j0 & S - 1); self.cells(&l, i0..i0 + S, j..j + 1); }
        let many = if core::mem::take(&mut self.fresh) { FAR_ALL } else if busy { 900 } else { 44 }; count::add(count::BAKED, many as u32);
        // Open sky costs next to nothing, so it is passed over.
        let mut left = many; for _ in 0..(many * 6).min(FAR_ALL) { self.far = if self.far + 1 < FAR_ALL { self.far + 1 } else { 0 }; if self.far_cell(&l, self.far) { left -= 1; if left == 0 { break; } } }
    }
    /// Lights everything anew at the next frame, after a leap in time.
    pub fn refresh(&mut self) { self.fresh = true; }
    /// Push a walker out of solid scenery.
    pub fn collide(&self, p: &mut V3) {
        let push = |p: &mut V3, c: V3, r: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
        let cell = |v: f32| clamp((v + MIDDLE) * 0.125, 0., (BLOCKS - 1) as f32) as usize;
        for q in cell(p.z - 1.2)..=cell(p.z + 1.2) { for k in cell(p.x - 1.2)..=cell(p.x + 1.2) { for n in block(q * BLOCKS + k) {
            // Nothing is as much as 4 m wide, so most are passed over after a look at one number.
            let b = &GROWTH[n * 8..][..2]; if abs(p.x - i16::from_le_bytes([b[0], b[1]]) as f32 * 0.01) > 4. { continue; }
            let t = thing(n); let (r, tall) = match t.what { 0 => (if t.look < 22 { 0.45 } else { 0.38 * t.s }, 5.0 * t.s), 1 => (0.62 * t.s, 0.9 * t.s), 2 => (0.72 * t.s, 0.9 * t.s), _ => (0.4 * t.s, 0.6 * t.s) };
            if p.y < t.p.y + tall { push(p, t.p, r); }
        } } }
        crate::wide::collide(self, p);
        // The rest stands on the old isle.
        if p.x * p.x + p.z * p.z > 27. * 27. { crate::game::between::collide(p); for b in &BUSHES[7..] { push(p, *b, 0.75); } return; }
        let mut push = |c: V3, r: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
        if p.y < 5.4 { push(TOWER, 1.45); }
        for s in STONES { push(s, 0.6); }
        for b in &BUSHES[..7] { push(*b, 0.75); }
        for k in 0..PILLARS { push(pillar(k), 0.55); }
        push(HILL, 0.3);
        push(crate::finds::FOLK[1], 0.5);
        if self.basin > 0. { push(crate::game::shop::SITES[0].at, self.basin); }
        // No wall is further than 2.7 m from the middle of its house.
        for h in &crate::homes::HOUSES { let (x, z) = (p.x - h.at.x, p.z - h.at.z); if x * x + z * z < 7.3 { h.collide(p, self.floor(h.at.x, h.at.z)); } }
    }
    pub fn set_season(&mut self, s: u8, from: V3) { self.prev = self.season; self.season = s & 3; self.wave = 0.0; self.origin = from; }
    #[inline] fn mix(&self, x: f32, z: f32) -> f32 {
        if self.wave > WAVE_DONE { return 1.0; }
        let d = v3(x - self.origin.x, 0., z - self.origin.z).len();
        clamp((self.wave - d) * 0.6, 0., 1.)
    }
    pub fn tint(&self, t: &[[V3; 2]; 4], k: usize, x: f32, z: f32) -> V3 { t[self.prev as usize][k].lerp(t[self.season as usize][k], self.mix(x, z)) }

    /// The Playdate's painter lights the ground as it goes. It only needs the colours of each kind of ground, brought up to date a few at a time.
    #[cfg(feature = "mono")]
    fn hues(&mut self, e: &Env, t: f32) {
        let l = &mut self.view.look; l.light(e); l.t = t; l.ice = self.season == 3; let busy = self.wave <= WAVE_DONE; l.wave = if busy { self.wave.max(0.01) * (1. / CELL) } else { -1. }; l.from = (self.origin.x * (1. / CELL) + (N / 2) as f32, self.origin.z * (1. / CELL) + (N / 2) as f32);
        l.deep = if l.ice { rgb(0xb8dcf0) } else { rgb(0x35687a) }.mulv(e.sky_amb + e.sun * 0.35); l.sky = e.zenith.lerp(e.horizon, 0.4);
        let full = ((e.sky_amb + e.gnd_amb) * 0.5 + (e.sky_amb - e.gnd_amb) * 0.5 + e.sun * e.sun_dir.y) * (land::BOOST / crate::turf::LEVEL);
        for _ in 0..if core::mem::take(&mut self.fresh) || busy { 2 * KINDS } else { 1 } { l.row = (l.row + 1) % (2 * KINDS); let (old, k) = (l.row / KINDS, l.row % KINDS); let c = GROUND[if old > 0 { self.prev } else { self.season } as usize][k].mulv(full);
            for (i, v) in l.tint[old][k].iter_mut().enumerate() { let c = c * i as f32; *v = pack(if k > PATH as usize && k != SNOW as usize { ease(c) } else { c }); } }
    }
    pub fn terrain(&mut self, g: &mut Gfx, t: f32) {
        #[cfg(feature = "mono")] self.hues(&g.env, t);
        if !MONO { self.bake(g, t); } g.land(&mut self.view, self.grid); self.cliffs(g); 
    }
    /// The rocky underside of the land, seen from beyond the rim, and the wall inside the Sky Well.
    fn cliffs(&self, g: &mut Gfx) {
        #[cfg(feature = "mono")] { self.walls(g); if MONO { return; } }
        const ROCK: [V3; 6] = [rgb(0x6f6a48), rgb(0x86705a), rgb(0x7a685a), rgb(0x64585a), rgb(0x4e4852), rgb(0x3a3646)];
        // How far in towards the middle, and how deep, each layer lies.
        const UNDER: [(f32, f32); 4] = [(0.98, -2.2), (0.92, -7.0), (0.72, -15.0), (0.30, -25.0)];
        if g.eye.x * g.eye.x + g.eye.z * g.eye.z > (COAST_MIN - 7.) * (COAST_MIN - 7.) || g.eye.y < -1.5 {
            let mut j = 0; while j < RIMS {
                // Two pieces at a time when they are far away.
                let p = rim(j); let d = g.eye - p; let step = if j & 1 == 0 && d.x * d.x + d.z * d.z > 40. * 40. { 2 } else { 1 }; let (here, k) = (j, (j + step) % RIMS); j += step;
                if d.x * p.x + d.z * p.z < 0. && d.y > -3. || !g.sees(p + v3(0., -9., 0.), 13.) { continue; } let q = rim(k); if p.y < -50. || q.y < -50. { continue; }
                let point = |g: &Gfx, q: V3, j: usize, r: usize| { if r == 0 { return g.vert(q + v3(0., 0.02, 0.), v3(q.x, 14.0, q.z).norm(), ROCK[0]); }
                    let (s, y) = UNDER[r - 1]; let n = hash((r * 211 + j) as u32) - 0.5; let s = s + n * (0.02 + 0.03 * r as f32); let p = v3(q.x * s, y + n * (1.0 + 1.4 * r as f32), q.z * s); g.vert(p, v3(p.x, -12.0 + n * 40.0, p.z).norm(), ROCK[r]) };
                let mut last = (point(g, p, here, 0), point(g, q, k, 0));
                for r in 1..=UNDER.len() { let next = (point(g, p, here, r), point(g, q, k, r)); g.quad(last.0, next.0, next.1, last.1); last = next; }
            }
        }
        self.gap(g); let far = ISLET - g.eye; if far.x * far.x + far.z * far.z > 60. * 60. || !g.sees(ISLET - v3(0., 5., 0.), 12.) { return; }
        // The well flares out below, where the land is at its thinnest.
        const WALL: [(f32, f32); 3] = [(0.15, -1.6), (-0.2, -4.6), (2.2, -11.0)];
        for j in 0..WELLS {
            let k = (j + 1) % WELLS; let (a, b) = (rim(RIMS + j), rim(RIMS + k)); if a.y < -50. || b.y < -50. { continue; } let o = a - ISLET; if (g.eye.x - a.x) * o.x + (g.eye.z - a.z) * o.z > 0.5 { continue; }
            let point = |g: &Gfx, q: V3, j: usize, r: usize| { let (ox, oz) = (q.x - ISLET.x, q.z - ISLET.z); if r == 0 { return g.vert(q + v3(0., 0.02, 0.), v3(-ox, 5., -oz).norm(), ROCK[0]); }
                let (s, y) = WALL[r - 1]; let n = hash((r * 97 + j) as u32) - 0.5; let s = 1.0 + (s + n * 0.9) * inv_sqrt(ox * ox + oz * oz); let p = v3(ISLET.x + ox * s, y + n * 0.9, ISLET.z + oz * s); g.vert(p, v3(-ox, 1.5 + n * 9.0, -oz).norm(), ROCK[r]) };
            let mut last = (point(g, a, j, 0), point(g, b, k, 0));
            for r in 1..=WALL.len() { let next = (point(g, a, j, r), point(g, b, k, r)); g.quad(last.1, next.1, next.0, last.0); last = next; }
        }
    }
    /// The rock faces of the gap round Glassmere, in ledges, darker and bluer towards the clouds.
    #[inline(never)] fn gap(&self, g: &mut Gfx) {
        const ROCK: [V3; 6] = [rgb(0x7d7a52), rgb(0x96806a), rgb(0x84736a), rgb(0x6f6a72), rgb(0x5c5f74), rgb(0x4c5470)];
        // How far each layer stands out into the gap, how deep it lies, and how much it wavers.
        const WALL: [(f32, f32, f32); 5] = [(0.06, -0.3, 0.16), (0.42, -1.5, 0.5), (-0.1, -3.4, 0.7), (0.3, -6.2, 1.0), (-1.6, -11.5, 1.4)];
        let c = REGIONS[GLASS].at; let (ex, ez) = (g.eye.x - c.x, g.eye.z - c.z); let e = ex * ex + ez * ez; if e > 72. * 72. || g.eye.y < -3. { return; }
        for side in 0..2 { let s = if side == 0 { 1.0f32 } else { -1.0 }; let r0 = GAP_IN + MOAT * side as f32;
            // From inside one never sees the inner face, and from outside never the outer one that is near.
            if side == 0 && e < r0 * r0 { continue; }
            let dusk = 1.0 + 0.7 * (1.0 - g.env.sun.x.min(1.0)); let mut last: Option<(usize, [Sv; 6])> = None; let col = |g: &Gfx, j: usize, p: V3, n: usize, back: f32| { let (ox, oz) = (p.x - c.x, p.z - c.z); let l = inv_sqrt(ox * ox + oz * oz) * s; let (ox, oz) = (ox * l, oz * l); let mut out = [Sv::default(); 6];
                // The top reaches back under the turf, so that no sky shows between them.
                let (x, z) = (p.x - ox * back, p.z - oz * back); out[0] = g.vert(v3(x, self.grid.height(x, z).unwrap_or(p.y) - 0.07, z), v3(ox * 0.5, 1.6, oz * 0.5).norm(), self.grass(p) * 0.9);
                for r in 0..n { let (o, y, w) = WALL[r]; let (h, h2) = (hash((side * 3000 + r * 131 + j) as u32) - 0.5, hash((side * 3000 + r * 171 + j + 900) as u32) - 0.5); let o = o + h * w; let n = v3(ox + h2 * 1.1 * oz, 0.6 + h * 1.3, oz - h2 * 1.1 * ox).norm();
                    // Faces that never see the sun still catch the open sky and the pale clouds below.
                    let shade = lerp(1.0 + 0.75 * g.env.sun.x.min(1.0), 1.0, smooth(-0.15, 0.4, n.dot(g.env.sun_dir))); out[r + 1] = g.vert(v3(p.x + ox * o, p.y + y + h2 * w * 0.8, p.z + oz * o), n, ROCK[r + 1] * ((0.92 + 0.6 * h2 + 0.3 * h) * dusk * shade)); }
                out };
            let mut j = 0; while j < GAPS { let i = j; let a = rim(RIMS + WELLS + side * GAPS + i); let d = g.eye - a; let step = if i & 1 == 0 && d.x * d.x + d.z * d.z > 27. * 27. && rim(RIMS + WELLS + side * GAPS + i + 1).y > -50. { 2 } else { 1 }; j += step; let k = (i + step) % GAPS; let (a, b) = (rim(RIMS + WELLS + side * GAPS + i), rim(RIMS + WELLS + side * GAPS + k)); if a.y < -50. || b.y < -50. { continue; }
                let d = g.eye - a; if (d.x * (a.x - c.x) + d.z * (a.z - c.z)) * s < 0. { continue; } let m = (a + b) * 0.5; let far = d.x * d.x + d.z * d.z; if far > 60. * 60. || !g.sees(m - v3(0., 3., 0.), 5.4) { continue; }
                let (n, back) = if far > 34. * 34. { (3, 2.2) } else if far > 20. * 20. { (4, 1.2) } else { (5, 0.8) }; let p = match last { Some((j, p)) if j == i => p, _ => col(g, i, a, n, back) }; let q = col(g, k, b, n, back);
                for r in 0..n { if side == 1 { g.quad(p[r], q[r], q[r + 1], p[r + 1]); } else { g.quad(q[r], p[r], p[r + 1], q[r + 1]); } }
                last = Some((k, q)); }
        }
    }
    /// Is this pool frozen over?
    fn icy(&self, c: V3) -> bool { (if self.mix(c.x, c.z) >= 1.0 { self.season } else { self.prev }) == 3 }
    /// The big lake: a sheet of water whose few squares follow the view, small close by and large far off. Its edge lies under the shore.
    fn mere(&self, g: &mut Gfx, t: f32, ice: bool, deep: V3) {
        let (c, rad, ..) = POOLS[MERE]; let (ex, ez) = (c.x - g.eye.x, c.z - g.eye.z); let far = sqrt(ex * ex + ez * ez); if g.eye.y < WATER + 0.02 { return; }
        let half = W as f32 * 0.5 * recip(g.focal); let (lo, hi) = if far > rad + 0.05 { let z = v3(ex, 0., ez).dot(g.fw); let x = v3(ex, 0., ez).dot(g.rt); let s = rad * recip((z - rad).max(0.5)); let m = x * recip(z.max(0.5)); ((m - s).max(-half), (m + s).min(half)) } else { (-half, half) }; if hi - lo < 1e-3 { return; }
        let drop = (H as f32 - g.cy) * recip(g.focal); let first = if drop > 0.05 { (g.eye.y - WATER) * recip(drop) * 0.96 } else { 0. }.max(NEAR * 1.05);
        const ROWS: usize = 6; let rows = if far > 34. { 3 } else { ROWS }; let cols = 2 + ((hi - lo) * recip(half) * if far > 34. { 3. } else { 4.4 }) as usize;
        let at = |g: &Gfx, x: f32, z: f32| {
            let v = v3(x - g.eye.x, WATER - g.eye.y, z - g.eye.z); let d = v.dot(v); let calm = clamp(1.25 - d * (1.0 / 900.), 0., 1.);
            let tilt = if ice || calm == 0. { 0. } else { calm * (0.07 * sin(x * 2.3 + t * 1.4) + 0.06 * sin(z * 3.1 - t * 1.9 + x * 0.8)) };
            let (ox, oz) = (x - c.x, z - c.z); let o = sqrt(ox * ox + oz * oz); let shore = smooth(rad - 3.2, rad - 0.4, o);
            let e = v * (-inv_sqrt(d)); let f = 1.0 - clamp(e.y + tilt, 0., 1.); let f = f * f; let p = v3(x, WATER, z); let e = &g.env;
            let c = deep.lerp(rgb(0x7fa89c), 0.45 * shore).mulv(e.sky_amb + e.sun * 0.35).lerp(e.zenith.lerp(e.horizon, 0.4), 0.1 + 0.62 * f);
            g.project(p, g.fog(p, c))
        };
        let mut last = [Sv::default(); ROWS + 1]; let mut some = false;
        for i in 0..=cols {
            // Straight lines on the ground, from where the picture starts to the far shore.
            let d = g.fw + g.rt * (lo + (hi - lo) * i as f32 * recip(cols as f32)); let q = d.dot(d); let b = (ex * d.x + ez * d.z) * recip(q); let s = sqrt(((rad * rad - far * far) * recip(q) + b * b).max(0.));
            let (t0, t1) = ((b - s).max(first), b + s); let mut line = [Sv::default(); ROWS + 1]; let ok = t1 > t0 && s > 0.;
            if ok { let (p, q) = (recip(t0), recip(t1)); for (n, v) in line[..=rows].iter_mut().enumerate() { let z = recip(lerp(p, q, n as f32 * recip(rows as f32))); *v = at(g, g.eye.x + d.x * z, g.eye.z + d.z * z); }
                if some { for n in 0..rows { if far > 34. { g.tri::<OPAQUE>(last[n], line[n], line[n + 1], false); g.tri::<OPAQUE>(last[n], line[n + 1], last[n + 1], false); } else { g.tri::<HALF>(last[n], line[n], line[n + 1], false); g.tri::<HALF>(last[n], line[n + 1], last[n + 1], false); } } } }
            some = ok; last = line;
        }
    }
    /// Pools: gently rippling, partly see-through; frozen in winter. Drawn after anyone who is in them, so that what is under water looks it.
    pub fn pools(&self, g: &mut Gfx, t: f32, rings: &[(V3, f32)]) {
        const SIDES: usize = 16; const OUT: [f32; 2] = [0.6, 1.0];
        for (n, (c, rad, _, _)) in POOLS.into_iter().enumerate() {
            let d = c - g.eye; let d = d.x * d.x + d.z * d.z; if d > (95. + rad) * (95. + rad) || !g.sees(c, rad) { continue; }
            let ice = self.icy(c); if MONO { if ice || d > 400. || n == MERE { continue; } self.lilies(g, t, c, rad); continue; } let deep = if ice { rgb(0xb8dcf0) } else if n > MERE { rgb(0x3f6a5c) } else { rgb(0x35687a) };
            if n == MERE { self.mere(g, t, ice, deep); } else {
            // Water mirrors more sky at a shallow angle, and each ripple tilts it a little. The shallows are paler.
            let at = |g: &Gfx, x: f32, z: f32, shore: f32| {
                let tilt = if ice { 0. } else { 0.07 * sin(x * 2.3 + t * 1.4) + 0.06 * sin(z * 3.1 - t * 1.9 + x * 0.8) + if S > 1 { 0.045 * sin(x * 5.3 + z * 4.1 + t * 2.7) } else { 0. } };
                let p = v3(x, WATER + 0.12 * tilt, z); let e = (g.eye - p).norm(); let f = 1.0 - clamp(e.y + tilt, 0., 1.); let f = f * f; let e = &g.env;
                let c = deep.lerp(rgb(0x7fa89c), 0.45 * shore).mulv(e.sky_amb + e.sun * 0.35).lerp(e.zenith.lerp(e.horizon, 0.4), 0.1 + 0.62 * f);
                g.project(p, g.fog(p, c))
            };
            let mid = at(g, c.x, c.z, 0.); let mut last = [mid; SIDES];
            // The small ones, and those far away, do without the paler ring.
            for (n, r) in OUT[if n > MERE || d > 900. { 1 } else { 0 }..].iter().enumerate() {
                let mut ring = [mid; SIDES]; let shore = smooth(0.55, 1.0, *r);
                for (j, q) in ring.iter_mut().enumerate() { let a = j as f32 * TAU / SIDES as f32; *q = at(g, c.x + rad * r * cos(a), c.z + rad * r * sin(a), shore); }
                for j in 0..SIDES { let k = (j + 1) % SIDES; if n > 0 { g.tri::<HALF>(last[j], ring[j], ring[k], true); g.tri::<HALF>(last[j], ring[k], last[k], true); } else { g.tri::<HALF>(mid, ring[j], ring[k], true); } }
                last = ring;
            } }
            if ice || d > 1600. { continue; }
            for i in 0..3 {
                let a = i as f32 * 2.1 + 0.4 * sin(t * 0.3 + i as f32);
                let (r, a) = if n == MERE { (rad * 0.86, a * 0.35 + 2.4) } else { (rad * 0.6, a) }; let q = v3(c.x + r * cos(a), WATER + 0.04, c.z + r * sin(a)); if !g.sees(q, 0.6) { continue; }
                fan(g, q, 0.36, if S > 1 { 14 } else { 7 }, rgb(0x5d7f45), 0.8 + a);
                if i == 0 { ell(g, &M::trans(q + v3(0., 0.12, 0.)), v3(0.14, 0.1, 0.14), rgb(0xe0b4c4), 6, 3, 0.1); }
            }
            // Sun on the ripples.
            let shine = g.env.sun.x.max(g.env.sun.y); if shine > 0.25 { for i in 0..if S > 1 { 18 } else { 8 } { let k = t * 0.55 + hash(i + 700); let n = floor(k); let f = k - n; let (a, r) = (hash(i * 31 + n as u32 * 7) * TAU, sqrt(hash(i * 17 + n as u32 * 13)) * 0.9 * rad); if f < 0.35 { g.dot(v3(c.x + r * cos(a), WATER + 0.03, c.z + r * sin(a)), 1, v3(255., 250., 235.)); } } }
        }
        // Rings spreading from a paddling paw, a splash or a fish.
        let pale = g.env.horizon * 0.5;
        for &(c, age) in rings { if age >= RIPPLE { continue; }
            let k = 1.0 - age / RIPPLE; let r = 0.22 + 0.85 * age; let col = pale * (k * k * 0.9); let n = if S > 1 { 20 } else { 10 }; let edge = |g: &Gfx, j: usize, r: f32, c2: V3| { let a = j as f32 * TAU / n as f32; let p = v3(c.x + r * cos(a), WATER + if MONO { 0.1 } else { 0.05 }, c.z + r * sin(a)); g.project(p, if wet(p.x, p.z, 0.) { c2 } else { V3::default() }) };
            for j in 0..n { let (a, b) = (edge(g, j, r, col), edge(g, j + 1, r, col)); let (x, y) = (edge(g, j, r - 0.1 - 0.1 * age, V3::default()), edge(g, j + 1, r - 0.1 - 0.1 * age, V3::default())); g.tri::<ADD>(x, a, b, false); g.tri::<ADD>(x, b, y, false); }
        }
    }
    /// What floats on a pool. The Playdate's ground already has the water in it, with depths that are a little rough: hence a hand's breadth above it, or leaves would flicker.
    fn lilies(&self, g: &mut Gfx, t: f32, c: V3, rad: f32) { for i in 0..3 { let a = i as f32 * 2.1 + 0.4 * sin(t * 0.3 + i as f32); let q = v3(c.x + rad * 0.6 * cos(a), WATER + 0.1, c.z + rad * 0.6 * sin(a)); if g.sees(q, 0.6) { fan(g, q, 0.36, 6, rgb(0x5d7f45), 0.8 + a); } } }
    /// The land from above, north up, `sc` pixels to the metre, with the point `mx, mz` at `cx, cy`. Stays inside the left `most` pixels.
    pub fn map(&mut self, g: &mut Gfx, cx: f32, cy: f32, sc: f32, mx: f32, mz: f32, most: i32) {
        let (cx, cy, sc) = (cx * SF, cy * SF + crate::gfx::TOP, sc * SF); let isc = recip(sc); let most = if MONO { (most as f32 * SF) as i32 } else { most * S as i32 }.min(W as i32); let near = sc > 1.6 * SF; let fb = g.px();
        for py in 0..H as i32 { for px in 0..most {
            let (x, z) = ((px as f32 + 0.5 - cx) * isc + mx, (cy - py as f32 - 0.5) * isc + mz); let cell = |v: f32| floor(v * (1.0 / CELL) + (N / 2) as f32 + 0.5) as i32;
            let (i, j) = (cell(x), cell(z)); let w = land::word(i, j); if w.high() == 0 { continue; }
            let y = w.y(); let (a, b) = w.lean(); let slope = (a * 0.5 + b * 0.3) * (UNIT * if near { 1.0 } else { 0.8 }); let step = if near { 1 } else { 2 };
            let rim = [(-step, 0), (step, 0), (0, -step), (0, step)].iter().any(|d| land::word(i + d.0, j + d.1).high() == 0);
            let c = if y < WATER && wet(x, z, 0.) { if self.icy(v3(x, 0., z)) { rgb(0xc4dcec) } else { rgb(0x4f86a0) * (1.0 - 0.12 * clamp(WATER - y, 0., 2.)) } } else { self.hue(x, z, 1.3, |g| g[w.kind()]) * (w.tone() * if rim { 0.55 } else { clamp(0.88 + 0.05 * y.min(5.) + 0.6 * slope, 0.5, 1.3) }) };
            put(fb, py as usize * W + px as usize, c);
        } }
        let on = |x: f32, z: f32| (cx + (x - mx) * sc, cy - (z - mz) * sc); let inside = |x: f32, r: f32| x + r < most as f32;
        let grass = self.grass(ISLET); let (x, y) = on(ISLET.x, ISLET.z); if inside(x, ISLET_R * sc) { g.disc(x, y, ISLET_R * sc, grass, 0, 65000); }
        // On the map of everything the roads would be lost, being less than a pixel wide.
        if !near { for p in PATHS { for q in p.windows(2) { let ((ax, ay), (bx, by)) = (on(q[0].0, q[0].1), on(q[1].0, q[1].1)); let n = (abs(bx - ax).max(abs(by - ay)) * recip(SF)) as i32 + 1; for k in 0..n { let u = k as f32 * recip(n as f32); let (x, y) = (lerp(ax, bx, u), lerp(ay, by, u)); if !inside(x, SF) || x < 0. || y < 0. || y > H as f32 - SF { continue; } let c = self.tint_path(); g.rect((x * recip(SF)) as i32, ((y - crate::gfx::TOP) * recip(SF)) as i32, 1, 1, c); } } } }
        for n in 0..THINGS {
            let k = thing(n); if k.what != 0 && !(near && k.what == 1) || !near && (n % 3 != 0 || k.p.x * k.p.x + k.p.z * k.p.z < 484.) { continue; } let r = if k.what == 1 { 0.5 } else { 0.9 } * k.s * sc; let (x, y) = on(k.p.x, k.p.z); if !inside(x, r + SF) || x < -r || y < -r || y > H as f32 + r { continue; }
            let c = self.tint(&LEAF, 0, k.p.x, k.p.z) * if self.kind(k.p.x, k.p.z) == MOSS { 0.8 } else { 1.0 };
            if near { let o = SF.min(0.4 * r); g.disc(x + o, y + o, r, c * 0.45, 0, 65000); g.disc(x, y, r, c * 0.85, 0, 65000); }
            else { let (x, y) = (x as usize, y as usize); let fb = g.px(); for (dx, dy, k) in [(0, 0, 0.9), (1, 0, 0.7), (0, 1, 0.62), (1, 1, 0.45)] { if x + dx < most as usize && y + dy < H { put(fb, (y + dy) * W + x + dx, c * k); } } }
        }
        for k in 0..PILLARS { let p = pillar(k); let (x, y) = on(p.x, p.z); let r = (0.5 * sc).max(0.7); if inside(x, r) { g.disc(x, y, r, rgb(0xb5b0a6), 0, 65000); } }
    }
    /// The colour of a road on the map.
    fn tint_path(&self) -> V3 { GROUND[self.season as usize][PATH as usize].lerp(v3(255., 235., 190.), 0.3) }
    /// The colour of grass at a place.
    pub fn grass(&self, p: V3) -> V3 { GROUND[self.prev as usize][0].lerp(GROUND[self.season as usize][0], self.mix(p.x, p.z)) }
    /// One tree: works out size, side and colours, then hands a single picture to the painter.
    /// `i` decides how it looks, and `who` tells it from every other tree in view.
    pub fn tree(&mut self, g: &mut Gfx, i: usize, who: u16, p: V3, s: f32, t: f32, pet: V3) {
        #[cfg(feature = "mono")] { self.one_tree(g, i, p, s, t, pet); if MONO { return; } }
        let q = g.project(p, V3::default()); let k = g.focal * q.w * (1.0 / (65000.0 * NEAR)); if q.w == 0.0 || k > g.focal { return; }
        let h = |n: u32| hash(i as u32 * 16 + n + 500);
        let (wide, tall) = (3.7 * s * k * (0.92 + 0.16 * h(0)), 3.6 * s * k * (0.90 + 0.2 * h(1)));
        // Pick the stored size closest to one texel per pixel. Less detail leans towards the smaller ones.
        let at = { let (mut best, mut age) = (0, 1e9f32); for k in 0..6 { let k = (who as usize + k * 7) % SIDES; let s = &self.sides[k]; if s.who == who { best = k; break; } if s.seen < age { best = k; age = s.seen; } } best };
        let mut side = self.sides[at]; if side.who != who { side = Side { who, since: -9., seen: -9., ..Side::default() }; } let fresh = (0.0..0.3).contains(&(t - side.seen));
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
        // When every place it could use is taken by another tree in this same picture, this one goes without.
        side.seen = t; if self.sides[at].who == who || self.sides[at].seen != t { self.sides[at] = side; } let kind = (hash(i as u32 + 77) * 1.99) as usize * VIEWS;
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
    /// Trees, bushes and boulders in view, found block by block, as many as there is time to draw.
    fn growth(&mut self, g: &mut Gfx, t: f32, pet: V3) {
        // In a thick wood the far trees stay small and unseen; out in the open they show from far away. This changes little by little,
        // once for each moment, so that drawing the same moment twice gives the same picture.
        if t != self.grown { self.grown = t; let n = self.crowd; let crowd = (CROWD as f32 * (1. - 1.1 * (1. - g.detail))) as usize; if n > crowd { self.reach = (self.reach - 0.4 - 0.1 * (n - crowd) as f32).max(26.); } else if n + 6 < crowd { self.reach = (self.reach + 0.35).min(72.); } }
        let reach = self.reach; let half = W as f32 * 0.5 * recip(g.focal); let w = reach * half; let mut b = [g.eye.x, g.eye.x, g.eye.z, g.eye.z];
        for s in [-w, w] { let p = g.eye + g.fw * reach + g.rt * s; b = [b[0].min(p.x), b[1].max(p.x), b[2].min(p.z), b[3].max(p.z)]; }
        let cell = |v: f32| clamp((v + MIDDLE) * 0.125, 0., (BLOCKS - 1) as f32) as usize; let mut n = 0; let r2 = reach * reach;
        for q in cell(b[2] - 2.)..=cell(b[3] + 2.) { for k in cell(b[0] - 2.)..=cell(b[1] + 2.) {
            let d = v3(k as f32 * 8. - (MIDDLE - 4.) - g.eye.x, 0., q as f32 * 8. - (MIDDLE - 4.) - g.eye.z); let z = d.dot(g.fw); if z < -9. || z > reach + 6. || abs(d.dot(g.rt)) > z.max(0.) * half + 11. { continue; }
            for i in block(q * BLOCKS + k) {
                let k = thing(i); let (x, z) = (k.p.x - g.eye.x, k.p.z - g.eye.z); let d = x * x + z * z; if d > r2 || k.what > 0 && d > 45. * 45. || !g.sees(k.p + v3(0., if k.what == 0 { 1.6 * k.s } else { 0. }, 0.), if k.what == 0 { 2.6 } else { 1.2 } * k.s) { continue; }
                // Trees right in front of the lens are hidden so they never block the view.
                if k.what == 0 && d < 9.0 * k.s && g.eye.y < k.p.y + 5.5 * k.s { continue; }
                if n < MOST { self.list[n] = i as u16; } n += 1;
            }
        } }
        self.crowd = n; 
        for q in 0..n.min(MOST) {
            let i = self.list[q] as usize; let k = thing(i); let d = v3(k.p.x - g.eye.x, 0., k.p.z - g.eye.z); let far = d.len(); let y = self.seat(g, k.p); let p = v3(k.p.x, y, k.p.z);
            let most = if k.what == 0 { reach } else { 45f32.min(reach) }; let s = k.s * smooth(most, most - 9., far); if s < 0.1 { continue; } let look = k.look as u32;
            match k.what {
                0 => self.tree(g, look as usize, i as u16, p - v3(0., 0.1, 0.), s, t, pet),
                // A bush is a small round tree that has sunk into the ground up to its leaves.
                1 => self.tree(g, look as usize, i as u16, p - v3(0., 0.62 * s, 0.), s * 0.46, t, pet),
                2 => { let c = rgb(0x8c867e).lerp(rgb(0x9b8f86), hash(look + 40)).lerp(rgb(0xdfe6ee), if p.y > 9. || self.icy(p) { 0.45 } else { 0. }); let (a, b) = if far < 14. { (7, 4) } else { (5, 3) }; rough(g, &M::trans(p + v3(0., 0.2 * s, 0.)).ry(look as f32 * 2.), v3(0.8, 0.62, 0.7) * s, c, a, b, 0.16, look + 300, tex::STONE); }
                _ => { let (a, b) = if far < 14. { (6, 4) } else { (5, 3) }; foliage(g, &M::trans(p + v3(0., 0.15 * s, 0.)).ry(look as f32 * 2.), v3(0.42, 0.36, 0.42) * s, rgb(0x9a8a4e), a, b, look + 90); }
            } 
        }
    }
    /// Where something that stands at `p` meets the ground as it is drawn this frame.
    pub fn seat(&self, g: &Gfx, p: V3) -> f32 { self.grid.drawn(p.x, p.z, p.y, (p - g.eye).dot(g.fw), land::reach(g.focal)) }
    pub fn scenery(&mut self, g: &mut Gfx, t: f32, lamp: f32, night: f32, fruit: &[f32; BUSHES.len()], learned: u8, near: usize, pet: V3) {
        #[cfg(feature = "mono")] { self.yard(g, t, lamp, night, fruit, learned, near, pet); if MONO { return; } }
        let bark = rgb(0x7a6552); self.growth(g, t, pet); 
        // Everything from here to the islet stands on the old isle, and only shows from fairly near. The tower can be seen from anywhere.
        let away = g.eye.x * g.eye.x + g.eye.z * g.eye.z; let here = |g: &Gfx, p: V3, r: f32, far: f32| { let d = p - g.eye; d.x * d.x + d.z * d.z < far * far && g.sees(p, r) };
        if away < 84. * 84. { for (i, b) in BUSHES.iter().enumerate() {
            if !here(g, *b, 1.2, 42.) { continue; }
            let p = v3(b.x, self.floor(b.x, b.z), b.z); let k = crate::bush::far_size(g, (p - g.eye).dot(g.fw));
            foliage(g, &M::trans(p + v3(0., 0.28 * k, 0.)).ry(i as f32 * 2.0), v3(0.84, 0.62, 0.78) * k, crate::bush::leaf(fruit[i] >= 1., self.tint(&BUSH, 0, b.x, b.z)), 9, 5, i as u32 + 90);
            crate::bush::stalks(g, i, p, fruit[i], t);
        } }
        if here(g, TOWER + v3(0., 4., 0.), 4., 95.) {
        // Lamp tower.
        let ty = self.floor(TOWER.x, TOWER.z) - 0.2; let full = here(g, TOWER + v3(0., 4., 0.), 4., 34.); let n = if full { 9 } else { 5 };
        let m = M::trans(v3(TOWER.x, ty, TOWER.z));
        for k in 0..3 { let f = k as f32; prism(g, &m.at(v3(0., f * 1.1, 0.)), 1.2 - f * 0.14, 1.06 - f * 0.14, 1.1, n, if k & 1 == 0 { rgb(0xc9bda6) } else { rgb(0x5f7f85) }, 0.0, tex::STONE); }
        cone(g, &m.at(v3(0., 3.3, 0.)), 1.05, 1.05, 0.16, n, rgb(0x75604f), 0.0);
        cone(g, &m.at(v3(0., 3.46, 0.)), 0.5, 0.5, 0.6, if full { 7 } else { 4 }, rgb(0x8c8674).lerp(rgb(0xffdf8a), clamp(lamp * 3., 0., 1.)), lamp);
        cone(g, &m.at(v3(0., 4.06, 0.)), 0.95, 0.03, 0.85, n, rgb(0x94503f), 0.0);
        if full { let door = m.ry(-0.6);
        ell(g, &door.at(v3(0., 0.5, 1.08)), v3(0.34, 0.62, 0.1), rgb(0x5a3b34), 7, 4, 0.0);
        ell(g, &door.at(v3(0., 1.95, 0.94)), v3(0.17, 0.22, 0.08), rgb(0xffd070), 6, 3, 0.15 + 0.85 * night); } }
        // Nest: a woven dome with a warm doorway.
        if here(g, NEST + v3(0., 0.8, 0.), 1.6, 50.) {
        let m = M::trans(v3(NEST.x, self.floor(NEST.x, NEST.z), NEST.z)).ry(2.2);
        rough(g, &m, v3(1.15, 1.05, 1.15), rgb(0x8f7450), 9, 5, 0.06, 200, tex::STONE);
        foliage(g, &m.at(v3(0., 0.95, 0.)), v3(0.55, 0.3, 0.55), self.tint(&BUSH, 0, NEST.x, NEST.z), 6, 4, 210);
        ell(g, &m.at(v3(0., 0.3, 0.86)), v3(0.46, 0.48, 0.36), rgb(0x4a2f3a).lerp(rgb(0xffb35c), 0.25 + 0.6 * night), 7, 4, 0.5);
        }
        // Humming stones.
        for (i, s) in STONES.iter().enumerate() {
            if !here(g, *s + v3(0., 1., 0.), 1.4, 46.) { continue; } let y = self.floor(s.x, s.z) - 0.1;
            let m = M::trans(v3(s.x, y, s.z)).ry(i as f32 * 1.3).rz(0.08 * sin(i as f32 * 2.0));
            prism(g, &m, 0.42, 0.26, 1.35, 6, rgb(0x8c8d8e), 0.0, tex::STONE);
            let on = learned >> i & 1 == 1;
            let pulse = 0.5 + 0.5 * sin(t * 3.0 + i as f32);
            let c = SONG_COL[i];
            for k in 0..5 { let a = k as f32 * 1.2566 + 0.63; ell(g, &m.at(v3(0.36 * cos(a), 0.78, 0.36 * sin(a))), v3(0.08, 0.17, 0.08), c, 4, 3, if on { 1.0 } else { 0.35 + 0.4 * pulse }); }
            if on || near == i { ell(g, &m.at(v3(0., 1.65 + 0.06 * sin(t * 2.), 0.)).ry(t), v3(0.13, 0.17, 0.13), c, 4, 2, 1.0); }
        }
        // The old ring: leaning pillars, some still joined by a lintel.
        if here(g, RING + v3(0., 1., 0.), 5.5, 60.) { for k in 0..PILLARS {
            let p = pillar(k); let y = self.floor(p.x, p.z) - 0.15; let tall = 1.9 + 0.5 * hash(k as u32 + 60) - if k == 4 { 1.1 } else { 0.0 };
            let m = M::trans(v3(p.x, y, p.z)).ry(k as f32 * 1.9).rz(0.07 * sin(k as f32 * 3.1));
            prism(g, &m, 0.44, 0.36, tall, 5, rgb(0x858078), 0.0, tex::STONE);
            if k == 0 || k == 2 { let q = pillar(k + 1); let c = (p + q) * 0.5; rough(g, &M::trans(v3(c.x, y + 2.35, c.z)).ry(-atan2(q.z - p.z, q.x - p.x)), v3(2.0, 0.24, 0.42), rgb(0x8d877d), 8, 4, 0.05, 230 + k as u32, tex::STONE); }
        } }
        // The windy hill: a post, a long string, and a giant kite with a ribbon tail.
        if here(g, HILL + v3(2.5, 7.5, -1.2), 6.5, 75.) {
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
        if here(g, ISLET - v3(0., 1.5, 0.), 3.2, 80.) { let m = M::trans(ISLET);
        cone(g, &M { y: v3(0., -1., 0.), x: v3(-1., 0., 0.), ..m }, ISLET_R, 0.2, 3.4, 9, rgb(0x74645a), 0.0);
        fan(g, ISLET, ISLET_R + 0.05, 12, self.grass(ISLET), 0.0); }
        crate::wide::landmarks(self, g, t, night, pet); 
        // Grass, reeds, barley and flowers bend with the wind. For each kind of ground: how many spots have a tuft, how tall it is, and its colours.
        struct T { much: f32, tall: f32, c: [u32; 4] } const G: [u32; 4] = [0x748f48, 0x5c7a38, 0x9c8244, 0xc4ced8]; const fn k(much: f32, tall: f32, c: [u32; 4]) -> T { T { much, tall, c } }
        static KIND: [T; KINDS] = [k(0.75, 1.0, G), k(0.85, 1.35, G), k(0.75, 1.0, G), k(0.12, 0.7, G), k(0., 0., G), k(0.10, 0.8, G), k(0.06, 1.0, [0xb09a58; 4]), k(0.7, 1.15, [0x4c6e38, 0x3c5c2e, 0x86683a, 0xa8b8bc]), k(1.0, 2.3, [0xa8b04e, 0xdcb850, 0xbe9450, 0xd8dce0]), k(0.7, 2.1, [0x62784a, 0x566e40, 0x7c6e44, 0xa8b4b4]), k(0.15, 0.8, [0x7a88a0; 4]), k(1.0, 1.1, G), k(0., 0., G)];
        // Tufts grow on a grid that follows the camera, so the meadow is equally thick everywhere.
        let (cx, cz) = (floor((g.eye.x + g.fw.x * 7.5) * (1.0 / 1.5)) as i32, floor((g.eye.z + g.fw.z * 7.5) * (1.0 / 1.5)) as i32);
        for k in 0..121i32 {
            let (gx, gz) = (cx + k % 11 - 5, cz + k / 11 - 5); let i = ((gx + 64) * 131 + gz + 64) as u32;
            let (x, z) = ((gx as f32 + hash(i + 7)) * 1.5, (gz as f32 + hash(i + 13)) * 1.5);
            let (dx, dz) = (x - g.eye.x, z - g.eye.z); if dx * dx + dz * dz > 190. || abs(dx * g.rt.x + dz * g.rt.z) > (dx * g.fw.x + dz * g.fw.z).max(0.) * (W as f32 * 0.5) * recip(g.focal) + 1.0 { continue; }
            let kind = &KIND[if x * x + z * z < 400.0 { 0 } else { self.kind(x, z) as usize }]; if hash(i) < 1.0 - kind.much { continue; }
            let Some(y) = self.grid.height(x, z) else { continue }; let p = v3(x, self.seat(g, v3(x, y, z)), z); if !g.sees(p + v3(0., 0.4, 0.), 0.8) || wet(x, z, 0.3) { continue; }
            let b = 0.10 * sin(t * 2.2 + x) * kind.tall.min(1.6);
            let c = rgb(kind.c[self.prev as usize]).lerp(rgb(kind.c[self.season as usize]), self.mix(x, z));
            let far = { let d = p - g.eye; clamp((190.0 - d.dot(d)) * 0.02, 0., 1.) }; if far <= 0.05 { continue; }
            let h = (0.26 + 0.2 * hash(i + 90)) * far * kind.tall;
            let up = v3(0., 1., 0.);
            // Three thin blades, dark at the root and light at the tip.
            let (lo, hi) = (g.shade(p, up, c * 0.62), g.shade(p, up, c * 1.2)); let near = { let d = p - g.eye; d.dot(d) < 150.0 };
            for (o, l, k) in [(0.0f32, 0.0f32, 1.0f32), (-0.07, -0.13, 0.78), (0.08, 0.15, 0.7)] {
                if !near && o != 0.0 { break; } let wd = if near { 0.035 } else { 0.07 }; let q = p + g.rt * o;
                let (l0, r0, tip) = (g.project(q - g.rt * wd, lo), g.project(q + g.rt * wd, lo), g.project(q + g.rt * l + v3(b, h * k, 0.), hi)); g.tri::<OPAQUE>(l0, tip, r0, false);
            }
            if i % 3 == 0 && self.season < 2 && kind.tall < 1.4 && kind.much > 0.5 { g.dot(p + v3(b, h + 0.03, 0.), 2, SONG_COL[(i % 5) as usize]); }
        }
        
    }
}
/// Trees and small things that are drawn at once before the far ones make room.
const CROWD: usize = 30;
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
    let mut e = Env { sun_dir: sd, sun: c(p.sun, q.sun) * (k * lerp(p.s, q.s, f)), sky_amb: c(p.amb, q.amb) * k, gnd_amb: c(p.gnd, q.gnd) * k, zenith: c(p.z, q.z), horizon: c(p.h, q.h), abyss: c(p.a, q.a), fog0: 12., fog1: 104., lamp_pos: V3::default(), lamp: V3::default() };
    if season == 3 { let gray = rgb(0xc4d2e6) * lerp(1.0, 0.3, night); e.zenith = e.zenith.lerp(gray, 0.35); e.horizon = e.horizon.lerp(gray, 0.4); }
    (e, night)
}
pub fn sky_things(g: &mut Gfx, t: f32, day: f32, night: f32) {
    #[cfg(feature = "mono")] { yard::heavens(g, t, day, night); if MONO { return; } }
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
    // A slow sea of clouds around the land and below its rim, some high in the sky, and a few drifting under the Sky Well.
    for i in 0..20u32 {
        let under = i >= 18; let a = i as f32 * TAU / 18.0 + t * 0.004 + hash(i) * 0.3; let r = 138.0 + 26.0 * hash(i + 40);
        let y = -12.0 + 6.0 * hash(i + 80) + if under { -8.0 } else if i % 3 == 0 { 34.0 + 10.0 * hash(i + 90) } else { 0.0 };
        let m = if under { M::trans(ISLET + v3(9.0 * sin(t * 0.03 + i as f32 * 1.7), y, 9.0 * cos(t * 0.023 + i as f32 * 2.3))) } else { M::trans(v3(r * cos(a), y, r * sin(a))) }.ry(-a);
        if !g.sees(m.t, 16.) { continue; }
        // Most of the low ones are hidden behind the rim or, under the well, below the land: see how high the view towards the cloud's top passes over it.
        if under { let d = ISLET - g.eye; if d.x * d.x + d.z * d.z > 30. * 30. { continue; } }
        else { let (d, e) = (m.t - g.eye, g.eye); let flat = sqrt(d.x * d.x + d.z * d.z).max(1.); let (dx, dz) = (d.x * recip(flat), d.z * recip(flat)); let b = e.x * dx + e.z * dz; let q = b * b + COAST_MIN * COAST_MIN - e.x * e.x - e.z * e.z; if q > 0. && { let t = sqrt(q) - b; t > 1. && t < flat && e.y + (y + 6.5 - e.y) * t * recip(flat) < -0.2 } { continue; } }
        // Each cloud is a handful of soft puffs, bright above and shaded below.
        let s = (3.0 + 2.8 * hash(i + 20)) * if under { 1.0 } else { 2.6 };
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
