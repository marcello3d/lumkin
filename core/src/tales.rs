//! Stories of the wide land: one neighbour with a small adventure in each region, and one hidden chest. This file holds what they share;
//! each region's own file (`crag.rs`, `glass.rs`, ...) holds its people, its things and its rules.
//! Nothing here is saved yet: a restart begins the stories again.
use super::*;
use crate::icons::{put, Icon, FAINT, PLAIN};

pub const LANDS: usize = 8;
/// How a story stands: nobody met, asked and under way, ready to be told, finished.
pub const NEW: u8 = 0; pub const ASKED: u8 = 1; pub const READY: u8 = 2; pub const DONE: u8 = 3;
/// All arrays are by region number (`CRAG`, ...); number 0, the old isle, stays unused.
pub struct Tales {
    pub step: [u8; LANDS],
    /// Things found or done in a story, as bits, and free use for each region: a counter, two clocks, a place.
    pub got: [u8; LANDS], pub n: [u8; LANDS], pub t: [f32; LANDS], pub u: [f32; LANDS], pub at: [V3; LANDS],
    /// Chests opened, as bits by region number. Seconds of fireworks left.
    pub chests: u8, pub feast: f32,
}
impl Tales { pub const fn new() -> Tales { Tales { step: [0; LANDS], got: [0; LANDS], n: [0; LANDS], t: [0.; LANDS], u: [0.; LANDS], at: [V3 { x: 0., y: 0., z: 0. }; LANDS], chests: 0, feast: 0. } } }

/// The hidden chests: where each stands and the keepsake inside.
pub const KEEPS: [(V3, &str, V3); LANDS] = [
    (v3(0., 0., 0.), "", rgb(0)), (go(CRAG, 14.6, 0., 53.6), "Bottled Breeze", rgb(0xbfe6f4)), (go(GLASS, 52.4, 0., 3.6), "Ripple Glass", rgb(0x6cc4e8)), (go(WOOD, -58.1, 0., 11.2), "Moss Lantern", rgb(0x8cd878)),
    (go(DUNES, 15.6, 0., -56.4), "Warm Pebble", rgb(0xf4a850)), (go(THISTLE, -43.4, 0., 47.2), "Thistle Crown", rgb(0xc890e4)), (go(FEN, -46.8, 0., -43.6), "Hum Reed", rgb(0xa8c868)), (go(SHARD, 49.6, 0., -30.6), "Prism Seed", rgb(0xf0a0e0)),
];
#[allow(dead_code)]
impl Game {
    pub fn tale(&self, k: usize) -> u8 { self.tales.step[k] }
    /// Is the pet within `r` metres of a spot, on about the same level?
    pub(super) fn by(&self, c: V3, r: f32) -> bool { let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); dx * dx + dz * dz < r * r && abs(self.pos.y - self.world.floor(c.x, c.z)) < 2.2 }
    /// Turns the pet towards a spot.
    pub(super) fn face(&mut self, c: V3) { self.yaw = atan2(c.x - self.pos.x, c.z - self.pos.z); }
    /// Someone says a line (40 letters at most), which stays up long enough to read.
    pub(super) fn tell(&mut self, line: &'static str) { self.say(line, ""); self.msg_t = 5.5; self.synth.play(Tone::Chime, 440., 0., 0.5, 0.2); }
    pub(super) fn tale_ask(&mut self, k: usize, line: &'static str) { self.tales.step[k] = ASKED; self.tell(line); }
    /// One more thing found: sparkles, a rising note, and how many there are now.
    pub(super) fn tale_got(&mut self, k: usize, bit: u8, at: V3, col: V3) -> u32 {
        self.tales.got[k] |= 1 << bit; let n = self.tales.got[k].count_ones(); self.burst(at, 16, col, 1.8); self.synth.play(Tone::Chime, SCALE[(n as usize - 1) % 5], 0., 0.9, 0.25); self.happy = 1.5; self.joy = (self.joy + 0.03).min(1.); n
    }
    pub(super) fn tale_ready(&mut self, k: usize, line: &'static str) { self.tales.step[k] = READY; self.tell(line); }
    /// The end of a story: ten bells, and a feast in the sky when it was the last. Say the thanks in the speech box BEFORE this, with `speak`, and leave `line` empty: what the neighbor saw that night then waits its turn behind them, and so does the next step. A `speak` after this would wipe it all out.
    pub(super) fn tale_end(&mut self, k: usize, line: &'static str) {
        if self.tales.step[k] == DONE { return; }
        self.tales.step[k] = DONE; self.earn(10); self.love(0.35, 6.); if !line.is_empty() { self.tell(line); } self.clue_told(k); self.dirty = true;
        // What the next step needs comes before the far light: whoever walks off early has heard it.
        if k == THISTLE { self.buns_given(); } if k == WOOD && !self.can(CLIMB) { self.learn(CLIMB); self.climb_taught(); } self.far_light();
        for (i, n) in [0usize, 2, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 1. + 0.3 * i as f32, 0.2); }
        let q = self.pos + v3(0., 1.1, 0.); self.burst(q, 30, rgb(REGIONS[k].ink), 2.4);
        if self.may_end() { self.tales.feast = 12.; }
    }
    pub(super) fn keep_near(&self) -> Option<u8> { let k = self.wide.here as usize; if (1..LANDS).contains(&k) && !self.mount && self.tales.chests >> k & 1 == 0 && self.by(KEEPS[k].0, 1.6) { Some(k as u8) } else { None } }
    pub(super) fn keep_open(&mut self, k: usize) {
        self.tales.chests |= 1 << k; let c = KEEPS[k].0; self.face(c); self.earn(8); self.love(0.2, 3.); self.say(KEEPS[k].1, "! And 8 bells"); self.msg_t = 5.5;
        let q = v3(c.x, self.world.floor(c.x, c.z) + 0.8, c.z); self.burst(q, 24, KEEPS[k].2, 2.); for n in [1usize, 3, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1.1, 0.2); }
    }
    pub(super) fn tales(&mut self, dt: f32) {
        if self.tales.feast > 0. { self.tales.feast -= dt; if self.rng.f() < dt * 4. { let c = NOTE_COL[self.rng.next() as usize >> 8 & 7]; let q = self.pos + v3(self.rng.range(-7., 7.), self.rng.range(5., 9.), self.rng.range(-7., 7.)); self.burst(q, 12, c, 1.8); } }
        // A closed chest glints now and then, so a sharp eye can find it.
        let k = self.wide.here as usize; if (1..LANDS).contains(&k) && self.tales.chests >> k & 1 == 0 && self.rng.f() < dt * 0.7 { let c = KEEPS[k].0; let q = v3(c.x, self.world.floor(c.x, c.z) + 0.9, c.z); self.part(q, v3(0., 0.7, 0.), KEEPS[k].2, 1.2, 0.); }
    }
    pub(super) fn draw_keeps(&self, g: &mut Gfx) {
        for (k, (c, _, col)) in KEEPS.iter().enumerate().skip(1) { let d = v3(c.x - g.eye.x, 0., c.z - g.eye.z); if d.dot(d) > 32. * 32. { continue; }
            let y = self.world.seat(g, v3(c.x, self.world.floor(c.x, c.z), c.z)); if g.sees(v3(c.x, y + 0.4, c.z), 1.) { let m = M::trans(v3(c.x, y, c.z)).ry(k as f32 * 0.9); let open = self.tales.chests >> k & 1 == 1; show(g, 20 + k as u32, open as u32, 20, &m, &mut |g| chest(g, m, open, *col, self.t)); } }
    }
    /// Where the arrow points while the pet is in a region whose story is not over.
    pub(super) fn tale_goal(&self) -> Option<(Option<V3>, &'static str)> {
        let k = self.wide.here as usize; if !(1..LANDS).contains(&k) || self.tales.step[k] == DONE { return None; }
        PLACES.iter().find(|p| p.region == k).and_then(|p| (p.goal)(self)).map(|(at, s)| (Some(at), s))
    }
    /// The nearest region whose story is still waiting.
    pub(super) fn tale_next(&self) -> Option<V3> {
        let mut best = (1e9f32, None); for k in 1..LANDS { if self.tales.step[k] != DONE { let c = REGIONS[k].at; let (dx, dz) = (c.x - self.pos.x, c.z - self.pos.z); let d = dx * dx + dz * dz; if d < best.0 { best = (d, Some(c)); } } } best.1
    }
    /// The page about the wide land: a star for each story told, a gem for each chest opened.
    pub(super) fn tale_page(&self, g: &mut Gfx) {
        let (dim, gold, white) = (rgb(0x8884a8), rgb(0xffd878), rgb(0xfffaf0)); g.panel(6, 13, 228, 120); g.text_c("THE WIDE LAND", 17, 1, gold); crate::game::save_hint(g, 17);
        for k in 1..LANDS { let y = 18 + k as i32 * 13; let been = self.tales.step[k] > NEW || self.tales.chests >> k & 1 == 1 || self.wide.here as usize == k;
            g.text(if been { REGIONS[k].name } else { "? ? ?" }, 14, y, 1, if been { rgb(REGIONS[k].ink) } else { dim });
            g.text(["not met yet", "under way", "go and tell!", "all done"][self.tales.step[k] as usize & 3], 104, y, 1, if self.tales.step[k] == DONE { gold } else { white });
            let open = self.tales.chests >> k & 1 == 1; let c = if open { KEEPS[k].2 } else { rgb(0x3a3258) }; if !put(g, 215, y + 3, if open { Icon::OPEN } else { Icon::CHEST }, if open { PLAIN } else { FAINT }) { g.rect(212, y, 6, 6, c); g.rect(213, y - 1, 4, 8, c); } }
    }
    /// Test hook: puts a grown pet on foot in a region, with everything else out of the way.
    /// (The place is one on the old plan.)
    pub fn setup_tale(&mut self, k: usize, x: f32, z: f32) { let V3 { x, z, .. } = go(k, x, 0., z); self.whale_t = 0.; if self.act == Act::Ride { self.set(Act::Free); } self.setup(3, 31, 127, 0.3, x, z); self.mount = false; let t = &mut self.tales; (t.step[k], t.got[k], t.n[k], t.t[k], t.u[k], t.at[k]) = (NEW, 0, 0, 0., 0., V3::default()); t.chests &= !(1 << k); self.fun.wait = 1e6; self.wide.settle(self.pos); }
    /// Test hook: everything in a land has been done, and only its neighbor has not heard of it yet.
    pub fn setup_ready(&mut self, k: usize) { self.tales.step[k] = READY; self.tales.got[k] = if k == DUNES { 0 } else { 7 }; self.fun.wait = 1e6; }
    pub fn drop_off(&mut self, x: f32, z: f32) { self.pos = v3(x, self.world.floor(x, z) + 0.1, z); self.vel = V3::default(); self.mount = false; self.wide.settle(self.pos); }
    pub fn go_host(&mut self, k: usize) -> bool { self.walk_to(path::HOSTS[k - 1], 1.7, 20.) }
    /// Test hooks: drop a pet of any size somewhere, stories untouched; and how long this game has run, in seconds.
    pub fn drop_at(&mut self, stage: u8, day: f32, x: f32, z: f32) { self.setup(stage, 31, 127, day, x, z); self.mount = false; }
    pub fn act_code_of(&self) -> (u8, f32, f32, u8, u8, u8) { (self.act_code(), self.day, self.pos.y, self.days, self.world.season, self.mount as u8) }
    pub fn light_lamp(&mut self) { self.lit = true; }
    pub fn worn_out(&mut self) { self.tummy = 0.; self.energy = 0.17; }
    pub fn height(&self) -> f32 { self.pos.y - self.world.floor(self.pos.x, self.pos.z) }
    pub fn played(&self) -> f32 { self.t }
    /// Test hook: walks to a spot like a player would, for at most `secs`. True when it got there.
    pub fn walk_to(&mut self, c: V3, r: f32, secs: f32) -> bool {
        let mut stuck = 0.; let mut was = self.pos; for f in 0..(secs * 30.) as u32 { let (dx, dz) = (c.x - self.pos.x, c.z - self.pos.z); if dx * dx + dz * dz < r * r { self.update(1. / 30., &Input::default()); return true; }
            let mut a = atan2(dx, dz) - self.cam_yaw; let mut jump = false; if stuck > 0. { stuck -= 0.033; a += 1.4; jump = f % 30 < 8; } if f % 40 == 39 { let m = self.pos - was; if m.dot(m) < 0.6 { stuck = 0.9; } was = self.pos; }
            self.update(1. / 30., &Input { x: sin(a), y: cos(a), jump, ..Default::default() }); } false
    }
    /// Test hooks: press E, play one of the five notes, stand still.
    pub fn press_e(&mut self) { self.hear_out(); self.update(1. / 30., &Input { action: true, ..Default::default() }); self.update(1. / 30., &Input::default()); }
    pub fn press_note(&mut self, n: usize) { self.update(1. / 30., &Input { notes: 1 << n, ..Default::default() }); for _ in 0..8 { self.update(1. / 30., &Input::default()); } }
    pub fn rest(&mut self, secs: f32) { for _ in 0..(secs * 30.) as u32 { self.update(1. / 30., &Input::default()); } }
}
