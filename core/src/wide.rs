//! The wide land around the old isle: the landmark of each region, the soft name on arrival, and where each region's own things plug in.
//! The ground itself is planned in `lay.rs`.
use crate::gfx::*;
use crate::math::*;
use crate::models::*;
use crate::tex;
use crate::world::*;
use crate::Game;
use crate::game::{crag, dunes, fen, glass, ground, shard, thistle, wood};

/// What a region's own file adds to the world. Every hook is optional: write `Place { draw, ..NOTHING }`.
/// To add one: make `core/src/yours.rs`, declare it in `game.rs` next to `fun` (`#[path = "yours.rs"] pub mod yours;`, with
/// `use super::*;` at its top, so that it can see the fields of `Game`), and add its `Place` to `PLACES`.
#[derive(Clone, Copy)]
pub struct Place {
    /// Which region (a number like `CRAG`), and how far from its middle its things reach. Farther away, `collide`, `stand`, `hint` and `act` are not asked.
    pub region: usize, pub r: f32,
    /// Push a walker (the pet, Gale, a mope) out of solid things.
    pub collide: fn(&World, &mut V3),
    /// Something to stand on at this point other than the ground: the height of its top, if the feet at `p.y` are above or barely below it.
    pub stand: fn(&World, V3) -> Option<f32>,
    /// Each frame outdoors, within `see` metres of the middle. `night` runs 0 to 1. Check distance and `Gfx::sees` before drawing anything.
    pub draw: fn(&Game, &mut Gfx, f32), pub see: f32,
    /// Each step of play outdoors, wherever the pet is.
    pub update: fn(&mut Game, f32),
    /// The words at the bottom of the screen when the pet can use something here ("E: ..."), and what E then does.
    pub hint: fn(&Game) -> Option<&'static str>, pub act: fn(&mut Game),
    /// Marks on the map. The function given turns land x, z into map pixels; the flag says whether it is the whole land (use tiny marks) or the close-up.
    pub mark: fn(&Game, &mut Gfx, &dyn Fn(f32, f32) -> (i32, i32), bool),
    /// The pet has played one of the five notes within `r`. Say true to keep it from being heard as part of a song.
    pub note: fn(&mut Game, usize) -> bool,
    /// Where the arrow should point while this story is not over, and what to do there (32 letters at most).
    pub goal: fn(&Game) -> Option<(V3, &'static str)>,
}
pub const NOTHING: Place = Place { region: 0, r: 0., collide: |_, _| {}, stand: |_, _| None, draw: |_, _, _| {}, see: 60., update: |_, _| {}, hint: |_| None, act: |_| {}, mark: |_, _, _, _| {}, note: |_, _| false, goal: |_| None };
/// Everyone who has something to add.
pub static PLACES: &[Place] = &[crag::PLACE, glass::PLACE, wood::PLACE, dunes::PLACE, thistle::PLACE, fen::PLACE, shard::PLACE, ground::BRIDGE_P, ground::CLIFF_P];
/// Whose turn it is to be filmed anew: one a frame, whoever has waited longest, so that no frame has to make several films. `made` is when each was last filmed, by its number from 120 on.
#[cfg(feature = "mono")] struct Turns { inside: bool, busy: bool, now: u32, pick: u32, next: u32, most: u32, made: [u32; 64] }
#[cfg(feature = "mono")] static mut TURNS: Turns = Turns { inside: false, busy: false, now: 0, pick: 0, next: 0, most: 0, made: [0; 64] };
/// Is it number `id`'s turn, which would like a new film every `due` frames? Then 1, or else hardly ever: the `every` of `show`.
#[cfg(feature = "mono")] pub fn turn(id: u32, due: u32) -> u32 {
    // Safety: drawing happens on one thread, one call at a time.
    let s = unsafe { &mut *core::ptr::addr_of_mut!(TURNS) }; let k = (id as usize - 120) & 63; let age = s.now.wrapping_sub(s.made[k]); if s.pick == id { s.made[k] = s.now; return 1; }
    let wish = age * 12 / due; if age + 1 >= due && wish > s.most { s.most = wish; s.next = id; } 100_000
}
#[cfg(not(feature = "mono"))] pub fn turn(_: u32, due: u32) -> u32 { due }
/// Once a frame.
#[cfg(feature = "mono")] fn next_turn() { let s = unsafe { &mut *core::ptr::addr_of_mut!(TURNS) }; s.now = s.now.wrapping_add(1); s.pick = s.next; s.next = 0; s.most = 0; s.busy = false; }
/// Making a film takes about three times as long as drawing. So when several figures come into view at once only one a frame is filmed, and this says true for the others: just draw them.
/// `must`: this one is filmed whatever happens. `full`: its last film was too long to be of use, so there is no point in trying again from here.
#[cfg(feature = "mono")] pub fn just_draw(must: bool, full: bool) -> bool { let s = unsafe { &mut *core::ptr::addr_of_mut!(TURNS) }; if !s.inside { return false; } if full || s.busy && !must { return true; } s.busy = true; false }
/// Shows somebody of a place who stands at `m`, `d` metres away. On the Playdate that is from a film (see `reel.rs`), made anew every few frames, less often far away, and with the
/// round `shade` below: spot, radius, strength. (In colour `draw` brings its own shade.) Numbers `id` from 120 on belong to the places.
pub fn figure(g: &mut Gfx, id: u32, state: u32, m: &M, d: f32, _shade: Option<(V3, f32, f32)>, draw: &mut dyn FnMut(&mut Gfx)) {
    #[cfg(feature = "mono")] { if let Some((c, r, k)) = _shade { shadow(g, c, r, k); } g.who(); let inside = |on: bool| unsafe { (*core::ptr::addr_of_mut!(TURNS)).inside = on; }; inside(true); show(g, id, state, turn(id, if d < 12. { 4 } else if d < 25. { 7 } else { 14 }), m, &mut |g| { draw(g); g.who(); }); inside(false); g.who_end(); }
    #[cfg(not(feature = "mono"))] { let _ = (id, state, m, d); draw(g); }
}
/// How bright the day is, as part of the `state` of a thing `id` that is filmed only now and then: or after a quick dusk or dawn (asleep, or with the golden stone) it would keep
/// the old light for seconds. Each thing takes the next step at a moment of its own. The sun also jumps once, at the end of the day.
pub fn dusk(g: &Gfx) -> impl Fn(usize) -> u32 + Copy { let (s, east) = (g.env.sun, (g.env.sun_dir.z > 0.) as u32); let l = (s.x + s.y + s.z) * 8.; move |id| ((l + (id & 7) as f32 * 0.12) as u32 * 2 + east) << 8 }
/// True while a figure is drawn or a film is being made: what a film cannot hold, shade and steam, is then left out and drawn beside it.
pub fn filming(_g: &Gfx) -> bool { #[cfg(feature = "mono")] return _g.film || unsafe { (*core::ptr::addr_of!(TURNS)).inside }; #[cfg(not(feature = "mono"))] false }
impl Place { pub fn near(&self, p: V3, more: f32) -> bool { let c = REGIONS[self.region].at; let (dx, dz, r) = (p.x - c.x, p.z - c.z, self.r + more); dx * dx + dz * dz < r * r } }

/// Keeps track of where the pet is, and shows a region's name as it arrives.
pub struct Wide {
    /// The region we are in (99 for none), how long its name has been up, and how long ago we were last in each.
    pub here: u8, pub shown: f32, away: [f32; REGIONS.len()], name: u8,
}
/// Seconds a name stays up, and seconds away before it is worth showing again.
const SHOW: f32 = 4.2; const AGAIN: f32 = 60.;
impl Wide {
    pub const fn new() -> Wide { Wide { here: 0, shown: 99., away: [999.; REGIONS.len()], name: 0 } }
    pub fn step(&mut self, dt: f32, p: V3) {
        self.shown = (self.shown + dt).min(99.); for a in self.away.iter_mut() { *a = (*a + dt).min(999.); }
        // A little slack, so that walking along a border does not count as coming and going.
        let k = match region_at(p.x, p.z) { Some(k) => k, None => match REGIONS.get(self.here as usize) { Some(r) if { let d = v3(p.x - r.at.x, 0., p.z - r.at.z); d.dot(d) < (r.r + 2.) * (r.r + 2.) } => self.here as usize, _ => 99 } };
        if k < 99 { if k as u8 != self.here && self.away[k] > AGAIN && self.shown > 1. { self.name = k as u8; self.shown = 0.; } self.away[k] = 0.; }
        self.here = k as u8;
    }
    /// Starting to play counts as having been here already.
    pub fn settle(&mut self, p: V3) { self.shown = 99.; if let Some(k) = region_at(p.x, p.z) { self.here = k as u8; self.away[k] = 0.; } }
    pub fn draw(&self, g: &mut Gfx) {
        if self.shown > SHOW { return; } let r = &REGIONS[self.name as usize]; let ink = rgb(r.ink);
        let k = smooth(0., 0.8, self.shown) * smooth(SHOW, SHOW - 1.2, self.shown); let n = r.name.len() as i32; let x = (240 - n * 12 + 2) / 2; let y = 40 - (smooth(0., 1., self.shown) * 4.) as i32;
        g.text_soft(r.name, x + 1, y + 2, 2, rgb(0x120e28), k * 0.6); g.text_soft(r.name, x, y, 2, ink, k * 0.92);
        // A thin line either side draws the eye without covering anything.
        let w = (18. * k) as i32; g.rect_soft(x - 8 - w, y + 7, w, 1, ink, k * 0.6); g.rect_soft(x + n * 12 + 5, y + 7, w, 1, ink, k * 0.6);
    }
}

// ---- landmarks ----
/// The windmill's knoll; the great crystal, a little aside so that the middle of the dell stays free.
pub const MILL: V3 = go(THISTLE, -27., 0., 48.); pub const GEM: V3 = go(SHARD, 45.6, 0., -39.6);
/// Crystals of the dell: place on the old plan, height, thickness, lean, hue.
const GEMS: [(f32, f32, f32, f32, f32, u8); 7] = [(45.6, -39.6, 7.4, 0.95, 0.10, 0), (47.2, -38.2, 4.4, 0.62, -0.34, 1), (44.2, -41.0, 3.8, 0.55, 0.38, 2), (36.6, -39.4, 3.4, 0.5, 0.22, 1), (37.4, -40.6, 2.2, 0.4, -0.3, 0), (46.4, -31.4, 2.9, 0.46, 0.26, 2), (39.4, -29.8, 2.3, 0.4, -0.2, 0)];
/// The Sunsteps: a ring of tall stones, each higher than the last, open where the path comes in.
const STEPS: usize = 8; fn step(k: usize) -> (V3, f32) { let c = REGIONS[DUNES].at; let a = 1.9 + k as f32 * 0.68; (v3(c.x + 5.6 * cos(a), 0., c.z + 5.6 * sin(a)), 1.0 + 0.62 * k as f32) }
/// Giant bulrushes between the pools of the fen. (Places on the old plan.)
const RUSH: [(f32, f32, f32); 8] = [(-33.6, -39.4, 5.2), (-32.9, -40.3, 4.1), (-34.4, -40.4, 4.6), (-42.6, -31.0, 4.8), (-41.8, -30.2, 3.7), (-43.2, -36.6, 5.0), (-44.0, -37.3, 3.9), (-39.6, -42.6, 4.4)];
/// Push a walker out of the landmarks.
pub fn collide(w: &World, p: &mut V3) {
    for q in PLACES { if q.near(*p, 2.) { (q.collide)(w, p); } }
    let Some(k) = region_at(p.x, p.z) else { return };
    let mut push = |x: f32, z: f32, r: f32, top: f32| { let (dx, dz) = (p.x - x, p.z - z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 && p.y < w.floor(x, z) + top { let k = r * inv_sqrt(d); p.x = x + dx * k; p.z = z + dz * k; } };
    match k {
        CRAG => push(REGIONS[CRAG].at.x, REGIONS[CRAG].at.z, 0.62, 1.7),
        WOOD => {
            // The hollow tree is a thick ring of wood with one way in, on the east side, where the path comes from.
            let c = REGIONS[WOOD].at; let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d > 9. || d < 1e-6 || p.y > w.floor(c.x, c.z) + 9. { return; }
            let door = dx > 0. && abs(dz) < 0.85; let r = sqrt(d); let to = if door { r } else if r > 1.9 { r.max(2.75) } else { r.min(1.25) };
            if door { p.z = c.z + clamp(dz, -0.62, 0.62); } else { p.x = c.x + dx * to * recip(r); p.z = c.z + dz * to * recip(r); }
        }
        DUNES => for k in 0..STEPS { let (c, h) = step(k); push(c.x, c.z, 0.85, h); },
        THISTLE => push(MILL.x, MILL.z, 1.75, 6.),
        FEN => for (x, z, h) in RUSH { let V3 { x, z, .. } = go(FEN, x, 0., z); push(x, z, 0.3, h); },
        SHARD => for (x, z, h, r, ..) in GEMS { let V3 { x, z, .. } = go(SHARD, x, 0., z); push(x, z, r + 0.3, h); },
        _ => {}
    }
}
/// Draws the landmarks in view. From far away each is only a handful of triangles.
pub fn landmarks(w: &mut World, g: &mut Gfx, t: f32, night: f32, pet: V3) {
    let far = |g: &Gfx, p: V3| { let d = p - g.eye; d.x * d.x + d.z * d.z }; let up = v3(0., 1., 0.);
    // Highcrag: a cairn of flat stones on the summit, with a long pennant.
    let c = REGIONS[CRAG].at; let c = v3(c.x, w.floor(c.x, c.z), c.z); let d = far(g, c);
    if d < 100. * 100. && g.sees(c + up * 1.6, 2.) {
        let near = d < 900.; let mut y = -0.12;
        for (k, (r, h)) in [(0.74f32, 0.36f32), (0.58, 0.32), (0.44, 0.3), (0.29, 0.28)].into_iter().enumerate() { let k = k as u32; if !near && k & 1 == 1 { y += h; continue; }
            let h2 = if near { h } else { h * 2. }; rough(g, &M::trans(c + v3(0.05 * sin(k as f32 * 2.), y + h2 * 0.5, 0.05 * cos(k as f32 * 3.))).ry(k as f32 * 1.3), v3(r, h2 * 0.62, r * 0.86), rgb(0x8f8a86).lerp(rgb(0xdfe6ee), 0.12 * k as f32), if near { 7 } else { 4 }, 3, 0.1, 810 + k, tex::STONE); y += h; }
        let top = c + up * 3.1; prism(g, &M::trans(c + up), 0.045, 0.03, 2.1, 3, rgb(0x6a5442), 0.0, tex::STONE);
        let wave = |k: f32| v3(0.62 * k + 0.05 * sin(t * 3. - k), 0.12 * sin(t * 4.1 - k * 2.2) - 0.05 * k, 0.32 * k + 0.12 * sin(t * 3.3 - k * 1.7)); let ink = |g: &Gfx, p: V3| { let s = g.shade(p, up, rgb(0xd8743c)); g.project(p, s) };
        let (a, b, m, n, e) = (top, top - up * 0.5, top + wave(1.), top - up * 0.34 + wave(1.), top - up * 0.2 + wave(2.4)); let (a, b, m, n, e) = (ink(g, a), ink(g, b), ink(g, m), ink(g, n), ink(g, e));
        g.tri::<OPAQUE>(a, b, n, false); g.tri::<OPAQUE>(a, n, m, false); g.tri::<OPAQUE>(m, n, e, false);
    }
    // Deepwood: the hollow tree, higher and far thicker than any other, with a lit doorway.
    let c = REGIONS[WOOD].at; let c = v3(c.x, w.floor(c.x, c.z), c.z); let d = far(g, c);
    if d < 95. * 95. && g.sees(c + up * 6.5, 8.5) {
        let near = d < 26. * 26.; let bark = rgb(0x6d5846); let m = M::trans(c - up * 0.2);
        hollow(g, &m, if near { 10 } else { 6 }, bark, near);
        if near {
            for k in 0..6 { let a = 0.75 + k as f32 * 0.96; let q = m.at(v3(2.15 * cos(a), 0.15, 2.15 * sin(a))).ry(-a); ell(g, &q, v3(1.15, 0.5, 0.42), bark * 0.85, 5, 3, 0.0); }
            let glow = 0.35 + 0.5 * night; ell(g, &m.at(v3(0., 0.24, 0.)), v3(1.9, 0.06, 1.9), rgb(0x8a6a3c), 8, 2, 0.1); ell(g, &m.at(v3(-0.9, 1.9 + 0.05 * sin(t), 0.)), v3(0.16, 0.2, 0.16), rgb(0xffcf6a), 5, 3, 0.7 + 0.3 * night); g.glow(m.pt(v3(-0.9, 1.9, 0.)), 1.5, rgb(0xffb050) * glow);
        }
        // Three great boughs of leaves; they are trees themselves, growing out of the trunk.
        let inside = { let d = pet - c; d.x * d.x + d.z * d.z < 7.5 && pet.y < c.y + 4. };
        if !inside { for (k, (x, y, z, s)) in [(-1.7f32, 4.6f32, -1.2f32, 2.3f32), (1.6, 4.9, -0.5, 2.15), (0., 5.3, 1.6, 2.4)].into_iter().enumerate() { let p = c + v3(x, y, z); if far(g, p) > 30. { w.tree(g, 41 + k * 7, 60_000 + k as u16, p, s, t, pet); } } }
    }
    // Amber Dunes: the Sunsteps.
    let c = REGIONS[DUNES].at; let d = far(g, c);
    if d < 95. * 95. && g.sees(v3(c.x, 2.8, c.z), 7.5) { let near = d < 30. * 30.; for k in 0..STEPS {
        let (p, h) = step(k); let y = w.seat(g, v3(p.x, w.floor(p.x, p.z), p.z)); if !g.sees(v3(p.x, y + h * 0.5, p.z), h * 0.6 + 0.6) { continue; } let a = 1.9 + k as f32 * 0.68;
        let m = M::trans(v3(p.x, y - 0.3, p.z)).ry(-a).rz(0.05 * sin(k as f32 * 2.3)); let c = rgb(0xc89a62).lerp(rgb(0xb07a50), hash(k as u32 + 33)); prism(g, &m, 0.66, 0.5, h + 0.3, if near { 5 } else { 4 }, c, 0.0, tex::STONE);
        // Each wears a band of blue glaze, and the last a golden ball that once told the time.
        if near { prism(g, &m.at(up * (h - 0.35)), 0.56, 0.55, 0.22, 5, rgb(0x3f8a96), 0.1, tex::STONE); }
        if k == STEPS - 1 { ell(g, &m.at(up * (h + 0.72)), v3(0.5, 0.5, 0.5), rgb(0xf0bc4a), if near { 8 } else { 5 }, if near { 5 } else { 3 }, 0.15 + 0.3 * night); }
    } }
    // Thistledown: a windmill with five petal sails, looking out over the village green.
    let c = v3(MILL.x, w.floor(MILL.x, MILL.z), MILL.z); let d = far(g, c);
    if d < 100. * 100. && g.sees(c + up * 4.5, 6.) {
        let near = d < 32. * 32.; let n = if near { 9 } else { 5 }; let m = M::trans(c - up * 0.2).ry(atan2(REGIONS[THISTLE].at.x - c.x, REGIONS[THISTLE].at.z - c.z));
        prism(g, &m, 1.55, 1.25, 1.6, n, rgb(0x9b8f84), 0.0, tex::STONE); prism(g, &m.at(up * 1.6), 1.32, 0.9, 3.4, n, rgb(0xe6dcc6), 0.0, tex::STONE); cone(g, &m.at(up * 5.0), 1.12, 0.05, 1.3, n, rgb(0x7b5a86), 0.0);
        if near { ell(g, &m.at(v3(0., 0.85, 1.42)), v3(0.42, 0.8, 0.14), rgb(0x5f4632), 7, 4, 0.0); ell(g, &m.at(v3(0., 3.2, 1.06)), v3(0.22, 0.28, 0.1), rgb(0xffd070), 6, 3, 0.15 + 0.8 * night); }
        let hub = m.pt(v3(0., 4.7, 1.45)); let (f, s) = (m.dir(v3(0., 0., 1.)), m.dir(v3(1., 0., 0.))); ell(g, &m.at(v3(0., 4.7, 1.2)), v3(0.2, 0.2, 0.36), rgb(0x6a5442), 5, 3, 0.0);
        for k in 0..5 { let a = t * 0.55 + k as f32 * (TAU / 5.); let (o, q) = (s * cos(a) + up * sin(a), up * cos(a) - s * sin(a)); let c = if k & 1 == 0 { rgb(0xe9dcc0) } else { rgb(0xb98ac0) }; let ink = |g: &Gfx, p: V3, k: f32| { let c = g.shade(p, f, c * k); g.project(p, c) };
            let (a, b, d, e) = (ink(g, hub + o * 0.2, 0.8), ink(g, hub + o * 1.5 + q * 0.62 + f * 0.1, 1.05), ink(g, hub + o * 3.3 + q * 0.12, 1.1), ink(g, hub + o * 1.7 - q * 0.3, 0.9)); g.tri::<OPAQUE>(a, b, d, false); g.tri::<OPAQUE>(a, d, e, false); }
    }
    // Croak Fen: giant bulrushes, nodding, and mist that lies on the water.
    let c = REGIONS[FEN].at; let d = far(g, c);
    if d < 85. * 85. && g.sees(v3(c.x, 2., c.z), 12.) {
        for (k, (x, z, h)) in RUSH.into_iter().enumerate() {
            let V3 { x, z, .. } = go(FEN, x, 0., z); let p = v3(x, w.floor(x, z), z); let e = far(g, p); if !g.sees(p + up * (h * 0.5), h * 0.6) { continue; } let near = e < 400.; let sway = v3(0.09 * h * sin(t * 0.7 + k as f32), h, 0.07 * h * cos(t * 0.6 + k as f32 * 2.));
            let (r, top) = (0.07f32, p + sway); let ink = |g: &Gfx, p: V3, k: f32| { let c = g.shade(p, up, rgb(0x6c8446) * k); g.project(p, c) }; let wide = (r * 1.4).max(0.6 * (p - g.eye).dot(g.fw) * recip(g.focal)); let end = top - up * 0.7; let (a, b, c, d) = (ink(g, p - g.rt * wide, 0.6), ink(g, p + g.rt * wide, 0.7), ink(g, end - g.rt * (wide * 0.8), 1.1), ink(g, end + g.rt * (wide * 0.8), 1.0)); g.tri::<OPAQUE>(a, c, b, false); g.tri::<OPAQUE>(b, c, d, false);
            ell(g, &M::trans(top - up * 0.35), v3(0.2, 0.62, 0.2), rgb(0x7a4a2c), if near { 7 } else { 4 }, if near { 4 } else { 3 }, 0.0);
            if near { let l = ink(g, p + sway * 0.45 + g.rt * 0.75 + up * 0.5, 1.2); let (a, b) = (ink(g, p + g.rt * 0.02, 0.6), ink(g, p + g.rt * 0.2, 0.7)); g.tri::<OPAQUE>(a, l, b, false); }
        }
        let fog = g.env.horizon.mulv(g.env.sky_amb * 0.5 + v3(0.5, 0.5, 0.5)); for k in 0..5u32 { let a = k as f32 * 1.26 + t * 0.03; let r = 3.5 + 6.5 * hash(k + 610); let p = v3(c.x + r * cos(a), 0.45 + 0.2 * sin(t * 0.3 + k as f32), c.z + r * sin(a)); let s = g.project(p, V3::default()); if s.w == 0. || far(g, p) < 36. { continue; }
            let size = 2.4 * g.focal * s.w * (1.0 / (65000.0 * NEAR)); if s.x > -size && s.x < W as f32 + size { g.disc(s.x, s.y, size.min(34. * SF), fog, 2, s.w as u16); } }
    }
    // Shard Hollow: tall crystals that shine by themselves, most of all at night.
    let c = REGIONS[SHARD].at; let d = far(g, c);
    if d < 95. * 95. && g.sees(v3(c.x, 1., c.z), 9.5) { let near = d < 28. * 28.; for (k, (x, z, h, r, lean, hue)) in GEMS.into_iter().enumerate() {
        if !near && k > 2 { break; } let V3 { x, z, .. } = go(SHARD, x, 0., z); let p = v3(x, w.floor(x, z) - 0.3, z); if !g.sees(p + up * (h * 0.5), h * 0.6) { continue; }
        let c = [rgb(0x9a7cf0), rgb(0x62c8dc), rgb(0xe08ccc)][hue as usize]; let m = M::trans(p).ry(k as f32 * 1.7).rz(lean); let n = if near { 6 } else { 4 }; let shine = 0.22 + 0.4 * night + 0.06 * sin(t * 1.3 + k as f32 * 2.);
        cone(g, &m, r * 0.72, r, h * 0.62, n, c * 0.85, shine); cone(g, &m.at(up * (h * 0.62)), r, 0.03, h * 0.38, n, c.lerp(v3(255., 255., 255.), 0.25), shine + 0.12);
        if k < 3 || near && night > 0.3 { g.glow(m.pt(up * (h * 0.5)), h * 0.55, c * (0.10 + 0.22 * night)); }
    } }
}
/// The same for the Playdate, of simple shapes. (From inside, the hollow tree is still the full one.)
#[cfg(feature = "mono")] #[inline(never)] pub fn marks(w: &mut World, g: &mut Gfx, l: &crate::props::Lit, t: f32, night: f32, pet: V3) {
    use crate::props::*; next_turn(); let up = v3(0., 1., 0.); let far = |g: &Gfx, p: V3| { let d = p - g.eye; d.x * d.x + d.z * d.z };
    for k in [CRAG, WOOD, DUNES, THISTLE, FEN, SHARD] {
        let m = REGIONS[k].at; let (at, see, h, r) = match k { CRAG => (m, 100., 12., 6.), WOOD => (m, 95., 6.5, 8.5), DUNES => (m, 95., 2.8, 7.5), THISTLE => (MILL, 100., 4.5, 7.), FEN => (m, 85., 2., 12.), _ => (m, 95., 2., 9.5) }; let d = far(g, at); if d > see * see || !g.sees(at + up * h, r) { continue; }
        let c = v3(at.x, w.floor(at.x, at.z), at.z);
        match k {
            CRAG => { let mut y = -0.12; for (k, (r, h)) in [(0.74f32, 0.36f32), (0.58, 0.32), (0.44, 0.3), (0.29, 0.28)].into_iter().enumerate() { lump(g, l, c + v3(0.05 * sin(k as f32 * 2.), y + h * 0.5, 0.), r, h * 0.62, 0., rgb(0x8f8a86).lerp(rgb(0xdfe6ee), 0.12 * k as f32), 0., STONY); y += h; }
                let top = c + up * 3.1; post(g, l, c + up, top, 0.045, 0.03, rgb(0x6a5442), 0., SMOOTH, false); let ink = l.flat(g, top, rgb(0xd8743c)); let v = |g: &Gfx, p: V3| g.project(p, ink); let (a, b, e) = (v(g, top), v(g, top - up * 0.5), v(g, top + v3(1.5, 0.12 * sin(t * 4.1) - 0.3, 0.77 + 0.12 * sin(t * 3.3)))); g.tri::<OPAQUE>(a, b, e, false); }
            WOOD => { let bark = rgb(0x6d5846); let b = c - up * 0.2;
                if d < 12. * 12. { hollow(g, &M::trans(b), 8, bark, true); lump(g, l, b + v3(-0.9, 1.9 + 0.05 * sin(t), 0.), 0.16, 0.2, 0., rgb(0xffcf6a), 0.7 + 0.3 * night, SMOOTH); }
                else { post(g, l, b, b + up, 2.75, 2.1, bark, 0., STONY, false); post(g, l, b + up, b + up * 4.8, 2.1, 1.75, bark, 0., STONY, false); post(g, l, b + up * 4.8, b + up * 6.6, 1.75, 2.2, bark, 0., STONY, false); if g.eye.x > c.x { lump(g, l, b + v3(2.1, 1.1, 0.), 0.75, 1.3, 1., rgb(0x3a2c24).lerp(rgb(0xffb050), 0.6 * night), 0.3 * night, SMOOTH); } }
                if d < 26. * 26. { g.glow(b + v3(-0.9, 1.9, 0.), 1.5, rgb(0xffb050) * (0.35 + 0.5 * night)); }
                let inside = { let d = pet - c; d.x * d.x + d.z * d.z < 7.5 && pet.y < c.y + 4. }; if !inside { for (k, (x, y, z, s)) in [(-1.7f32, 4.6f32, -1.2f32, 2.3f32), (1.6, 4.9, -0.5, 2.15), (0., 5.3, 1.6, 2.4)].into_iter().enumerate() { let p = c + v3(x, y, z); if far(g, p) > 30. { w.tree(g, 41 + k * 7, 60_000 + k as u16, p, s, t, pet); } } } }
            DUNES => for k in 0..STEPS { let (p, h) = step(k); let y = w.seat(g, v3(p.x, w.floor(p.x, p.z), p.z)); let b = v3(p.x, y - 0.3, p.z); post(g, l, b, b + up * (h + 0.3), 0.66, 0.5, rgb(0xbc8a59), 0., STONY, true); if d < 900. { post(g, l, b + up * (h - 0.35), b + up * (h - 0.13), 0.57, 0.55, rgb(0x3f8a96), 0.1, SMOOTH, false); }
                if k == STEPS - 1 { lump(g, l, b + up * (h + 0.72), 0.5, 0.5, 0., rgb(0xf0bc4a), 0.15 + 0.3 * night, SMOOTH); } },
            THISTLE => { let b = c - up * 0.2; let f = (REGIONS[THISTLE].at - MILL).norm(); let s = v3(f.z, 0., -f.x);
                for (y, h, r0, r1, c) in [(0., 1.6, 1.55, 1.25, rgb(0x9b8f84)), (1.6, 3.4, 1.32, 0.9, rgb(0xe6dcc6)), (5.0, 1.3, 1.12, 0.05, rgb(0x7b5a86))] { post(g, l, b + up * y, b + up * (y + h), r0, r1, c, 0., STONY, false); }
                if faces(g, b + f, f) { pane(g, l, b + f * 1.45 + up * 0.85, f, 0.42, 0.8, 0.3, rgb(0x5f4632), 0.); pane(g, l, b + f * 1.1 + up * 3.2, f, 0.22, 0.28, 0.3, rgb(0xffd070), 0.15 + 0.8 * night); }
                let hub = b + f * 1.45 + up * 4.7; let (pale, pink) = (l.flat(g, hub, rgb(0xe9dcc0)), l.flat(g, hub, rgb(0xb98ac0))); for k in 0..5 { let a = t * 0.55 + k as f32 * (TAU / 5.); let (sn, cs) = (sin(a), cos(a)); let (o, q) = (s * cs + up * sn, up * cs - s * sn); let ink = if k & 1 == 0 { pale } else { pink }; let v = |g: &Gfx, p: V3| g.project(p, ink);
                    let (a, b, d, e) = (v(g, hub + o * 0.2), v(g, hub + o * 1.5 + q * 0.62), v(g, hub + o * 3.3 + q * 0.12), v(g, hub + o * 1.7 - q * 0.3)); g.tri::<OPAQUE>(a, b, d, false); g.tri::<OPAQUE>(a, d, e, false); } }
            FEN => for (k, (x, z, h)) in RUSH.into_iter().enumerate() { let V3 { x, z, .. } = go(FEN, x, 0., z); let p = v3(x, w.floor(x, z), z); let top = p + v3(0.09 * h * sin(t * 0.7 + k as f32), h, 0.07 * h * cos(t * 0.6 + k as f32 * 2.)); post(g, l, p, top - up * 0.7, 0.1, 0.08, rgb(0x6c8446), 0., SMOOTH, false); lump(g, l, top - up * 0.35, 0.2, 0.62, 0., rgb(0x7a4a2c), 0., SMOOTH); },
            _ => { let near = d < 28. * 28.; for (k, (x, z, h, r, lean, hue)) in GEMS.into_iter().enumerate() { if !near && k > 2 { break; } let V3 { x, z, .. } = go(SHARD, x, 0., z); let p = v3(x, w.floor(x, z) - 0.3, z); let a = k as f32 * 1.7; let tip = p + v3(-lean * h * cos(a), h, lean * h * sin(a)); let mid = p.lerp(tip, 0.62);
                let c = [rgb(0x9a7cf0), rgb(0x62c8dc), rgb(0xe08ccc)][hue as usize]; let shine = 0.22 + 0.4 * night + 0.06 * sin(t * 1.3 + k as f32 * 2.); post(g, l, p, mid, r * 0.72, r, c * 0.85, shine, SMOOTH, false); post(g, l, mid, tip, r, 0.03, c.lerp(v3(255., 255., 255.), 0.25), shine + 0.12, SMOOTH, false);
                if near && k < 3 { g.glow(p.lerp(tip, 0.5), h * 0.55, c * (0.10 + 0.22 * night)); } } }
        }
    }
}
/// A thick hollow trunk: an outer and an inner wall with a doorway towards the east, and a rim on top.
fn hollow(g: &mut Gfx, m: &M, n: usize, c: V3, near: bool) {
    // Radius and height of the outer wall, from the roots up.
    const OUT: [(f32, f32); 5] = [(2.75, 0.), (2.1, 1.0), (1.9, 2.7), (1.75, 4.8), (2.2, 6.6)]; let door = 0.33f32;
    let at = |k: usize, r: f32, y: f32| { let a = door + (TAU - 2. * door) * k as f32 * recip(n as f32); let r = r * (1. + 0.07 * sin(a * 5.) + 0.05 * sin(a * 9. + y)); v3(r * cos(a), y, r * sin(a)) };
    let v = |g: &Gfx, p: V3, d: V3, c: V3, u: usize| g.vert(m.pt(p), m.dir(d).norm(), c).uv((u * 420) as i16, (p.y * 260.) as i16);
    let side = |g: &mut Gfx, a: Sv, b: Sv, c: Sv, d: Sv| { const K: u8 = TEXTURED + tex::STONE; g.tri_mode(K, &a, &b, &c, true); g.tri_mode(K, &a, &c, &d, true); };
    for k in 0..n { for r in 1..OUT.len() { if !near && r == 2 { continue; } let q = if !near && r == 3 { 1 } else { r - 1 };
        let p = |g: &Gfx, k: usize, r: usize| { let p = at(k, OUT[r].0, OUT[r].1); v(g, p, v3(p.x, 0.4, p.z), c * (0.75 + 0.07 * r as f32 + 0.12 * (k & 1) as f32), k) }; let (a, b, e, f) = (p(g, k, q), p(g, k, r), p(g, k + 1, r), p(g, k + 1, q)); side(g, a, b, e, f);
        // Inside.
        if near && r < 4 { let p = |g: &Gfx, k: usize, r: usize| { let p = at(k, 1.55, OUT[r].1); v(g, p, v3(-p.x, 0.2, -p.z), c * 0.55, k) }; let (a, b, e, f) = (p(g, k + 1, q), p(g, k + 1, r), p(g, k, r), p(g, k, q)); side(g, a, b, e, f); }
    } }
    // Over the door, and its two posts.
    let (l, r) = (n, 0); let q = |g: &Gfx, k: usize, r: f32, y: f32, s: f32| { let p = at(k, r, y); v(g, p, v3(p.x, 0.4, p.z), c * s, 0) };
    for (y0, y1, r0, r1) in [(2.4f32, 4.8f32, 1.93f32, 1.75f32), (4.8, 6.6, 1.75, 2.2)] { let (a, b, e, f) = (q(g, l, r0, y0, 0.9), q(g, l, r1, y1, 0.95), q(g, r, r1, y1, 0.95), q(g, r, r0, y0, 0.9)); side(g, a, b, e, f); }
    for (k, turn) in [(l, false), (r, true)] { let (a, b, e, f) = (q(g, k, 2.4, 0., 0.6), q(g, k, 1.92, 2.5, 0.7), q(g, k, 1.5, 2.5, 0.45), q(g, k, 1.5, 0., 0.4)); if turn { side(g, f, e, b, a); } else { side(g, a, b, e, f); } }
}
