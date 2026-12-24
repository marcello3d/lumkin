//! Things to do: mopes to cheer up, races, springcaps, the guide arrow, and the Great Mope at the tower.
use super::*;

/// Springy plants that throw you into the air.
pub const CAPS: [V3; 6] = [v3(2.0, 0., 6.8), v3(-8.0, 0., 11.0), v3(12.6, 0., 3.0), v3(9.0, 0., -11.0), v3(-13.0, 0., -2.6), v3(-1.0, 0., -13.0)];
/// Gale's gallop: twice round the isle, ending where it began.
pub const RIDE: [V3; 10] = [v3(4.6, 0., 10.6), v3(13.0, 0., 8.0), v3(16.4, 0., 0.6), v3(12.4, 0., -9.0), v3(5.0, 0., -13.6), v3(-3.4, 0., -14.2), v3(-15.9, 0., -9.0), v3(-15.4, 0., 2.6), v3(-10.9, 0., 13.1), v3(-2.0, 0., 12.4)];
/// The sky rings: from the top of the tower out and back. Heights are above the middle of the isle.
pub const SKY: [V3; 8] = [v3(-4.2, 7.4, -1.6), v3(-2.0, 7.0, 3.4), v3(2.6, 6.4, 6.6), v3(7.6, 6.0, 5.4), v3(10.4, 6.0, 0.6), v3(8.4, 6.2, -4.6), v3(3.6, 6.8, -8.4), v3(-1.0, 7.6, -7.4)];
/// Seconds for a gold and a silver star.
const STAR: [[f32; 2]; 2] = [[30., 40.], [14., 22.]];

#[derive(Clone, Copy)] pub struct Mope { p: V3, tune: [u8; 3], n: u8, at: u8, met: bool, age: f32, glad: f32, on: bool }
/// How far a mope can hear, squared. Its note shows only while it is listening.
const EAR: f32 = 196.;
const NO: Mope = Mope { p: v3(0., 0., 0.), tune: [0; 3], n: 1, at: 0, met: false, age: 0., glad: 0., on: false };
pub struct Fun {
    mopes: [Mope; 3], pub(super) wait: f32, pub cheered: u8,
    /// The race being run (0 none, 1 Gale, 2 sky), the next gate, and the clock: below zero is the countdown.
    pub run: u8, gate: u8, clock: f32, pub best: [u8; 2],
    cap: usize, cap_t: f32, chain: u8,
    pub duel: [u8; 5], pub round: u8, told: &'static str, pub told_t: f32,
    /// The Keeper has said what they would like today. `show`: 1 to 6 a coin, 11 to 18 a curio, held up for all to see.
    pub asked: bool, pub away: f32, pub show: u8, pub show_t: f32, pub chat: u8, /** A Mope has said today what ails it. */ sighed: bool,
    /// Steering the whale, and the cloud puffs already caught.
    pub swing: f32, /** Where the whale was called, by how much her angle there differs from that on her round, and how far she has swung out to it, from 0 to 1. */ pub call: V3, pub turn: f32, pub out: f32, pub lift: f32, pub puffs: u16,
    /// A chest that runs: where it is, how long it runs on, and how often it has run.
    dash: V3, dash_t: f32, dashes: u8, dash_k: u8,
    /// This morning's wish: how much is done (99 when granted), and when to announce it.
    pub wish_n: u8, pub wish_t: f32,
    /// 1 when afloat. Then rings on the water: where, and how old.
    pub swim: f32, pub rings: [(V3, f32); 6], pub ring_i: usize, pub ring_t: f32,
}
#[cfg(feature = "count")] impl Fun { pub fn dash_t(&self) -> f32 { self.dash_t } }
impl Fun { /// Everyone home: no mopes about for now.
    pub(super) fn mopes_home(&mut self) { self.mopes = [NO; 3]; }
    pub const fn new() -> Fun { Fun { mopes: [NO; 3], wait: 16., cheered: 0, run: 0, gate: 0, clock: 0., best: [0; 2], cap: 9, cap_t: 0., chain: 0, duel: [0; 5], round: 0, told: "", told_t: 0., asked: false, away: 0., show: 0, show_t: 0., chat: 0, sighed: false, swing: 0., call: v3(0., 0., 0.), turn: 0., out: 0., lift: 0., puffs: 0, dash: v3(0., 0., 0.), dash_t: 0., dashes: 0, dash_k: 9, wish_n: 0, wish_t: 45., swim: 0., rings: [(v3(0., 0., 0.), 9.); 6], ring_i: 0, ring_t: 0. } } }

pub(super) use crate::land::whale_path;
/// How far from whoever called the whale waits, and how long she takes to swing out to her grand round.
const WAIT_R: f32 = 21.; pub(super) const OUT_T: f32 = 7.;
impl Game {
    pub(super) fn holding(&self) -> bool { self.fun.run > 0 && self.fun.clock < 0. }
    pub(super) fn chord(&mut self, ns: &[usize], up: f32) { for (z, n) in ns.iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*n] * up, 0., 0.7 + z as f32 * 0.3, 0.2); } }
    pub(super) fn say_n(&mut self, a: &str, n: u32, b: &str) {
        let mut d = [0u8; 4]; let mut k = 4; let mut n = n; loop { k -= 1; d[k] = b'0' + (n % 10) as u8; n /= 10; if n == 0 || k == 0 { break; } }
        self.say(a, core::str::from_utf8(&d[k..]).unwrap_or("")); let mut m = self.msg_n; for c in b.bytes() { if m < 40 { self.msg[m] = c; m += 1; } } self.msg_n = m;
    }
    pub(super) fn fun(&mut self, dt: f32) {
        self.fun.cap_t = (self.fun.cap_t - dt * 2.5).max(0.); if self.fun.told_t > 0. && self.act == Act::Free && self.near() == Near::None { self.fun.told_t -= dt; }
        // The Playdate looks for something new to say a few times a second.
        if self.scene_t > 22. && self.lit_t <= 6. && (!crate::gfx::MONO || self.turn & 7 == 0) { let s = if self.fun.run > 0 { "Race through the rings!" } else { self.aim().1 }; if s != self.fun.told { self.fun.told = s; self.fun.told_t = 7.; } }
        self.fun.show_t = (self.fun.show_t - dt).max(0.); self.runaway(dt);
        if self.fun.wish_t > 0. && self.act == Act::Free && self.msg_t <= 0. && self.fun.run == 0 { self.fun.wish_t -= dt; if self.fun.wish_t <= 0. { if self.fun.wish_n < 99 { self.say("Today's wish: ", WISHES[self.wish_kind()].0); self.msg_t = 6.; } else { self.say("Today's wish came true! 8 bells", ""); self.msg_t = 5.; } } }
        self.caps(); self.race(dt); self.mopes(dt); self.water(dt);
        // Motes drift from the pet towards the next thing to do.
        if self.act == Act::Free && self.rng.f() < dt * 1.6 { if let Some(to) = self.guide().0.map(|c| self.by_road(c)) { let d = to - self.pos; let d = v3(d.x, 0., d.z); if d.dot(d) > 9. { let q = self.pos + v3(0., 1.0, 0.); self.part(q, d.norm() * 3.2 + v3(0., 0.25, 0.), rgb(0xffe9a0), 1.1, 0.); } } }
    }
    fn caps(&mut self) {
        if self.grounded { self.fun.chain = 0; }
        if self.vel.y > 1. || !matches!(self.act, Act::Free | Act::Dance) { return; }
        for (k, c) in CAPS.iter().enumerate() {
            let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); if dx * dx + dz * dz >= 0.72 { continue; } let y = self.world.floor(c.x, c.z);
            if self.pos.y < y + 0.7 {
                self.fun.chain = (self.fun.chain + 1).min(9); self.fun.cap = k; self.fun.cap_t = 1.;
                self.vel.y = 8.6 + 0.6 * self.fun.chain.min(3) as f32; self.pos.y = self.pos.y.max(y + 0.55); self.grounded = false; self.flaps = 0; self.wing_air = 1.; self.squash = -0.35; self.flap = 1.; self.joy = (self.joy + 0.015).min(1.); self.happy = 1.;
                let q = v3(c.x, y + 0.6, c.z); self.burst(q, 10, rgb(0xffc0a0), 1.4); let up = 1. + 0.12 * self.fun.chain.min(5) as f32; self.synth.play(Tone::Blip, 260. * up, 1500., 0.25, 0.25);
                if self.fun.chain == 3 { self.earn(3); self.dirty = true; self.say("Triple bounce! 3 bells", ""); self.wish(1); self.chord(&[2, 3, 4], 1.); }
                return;
            }
        }
    }
    // ---- races ----
    pub(super) fn race_near(&self) -> Near {
        if self.fun.run > 0 { return Near::None; }
        let d = |c: V3, r: f32| { let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); dx * dx + dz * dz < r * r };
        if self.mount && d(RIDE[0], 2.4) { return Near::Race(1); }
        if !self.mount && self.stage == 3 && self.can(FLY) && self.grounded && d(TOWER, 1.2) && self.pos.y > self.world.floor(TOWER.x, TOWER.z) + 3.5 { return Near::Race(2); }
        Near::None
    }
    pub(super) fn start_race(&mut self, k: u8) {
        self.fun.run = k; self.fun.gate = (k == 1) as u8; self.fun.clock = -3.; self.vel = V3::default(); for m in self.fun.mopes.iter_mut() { m.on = false; }
        let to = self.gate_at(self.fun.gate as usize); self.yaw = atan2(to.x - self.pos.x, to.z - self.pos.z); self.cam_yaw = self.yaw; self.msg_t = 0.;
    }
    fn gate_at(&self, g: usize) -> V3 { if self.fun.run == 2 { SKY[g % SKY.len()] } else { let c = RIDE[g % RIDE.len()]; v3(c.x, self.world.floor(c.x, c.z) + 1.3, c.z) } }
    fn race(&mut self, dt: f32) {
        if self.fun.run == 0 { return; }
        let was = self.fun.clock; self.fun.clock += dt; let t = self.fun.clock; let k = self.fun.run as usize - 1;
        if t < 0.2 { if floor(t) != floor(was) { self.synth.play(Tone::Chime, if t >= 0. { 880. } else { 440. }, 0., 0.5, 0.25); } return; }
        if k == 0 && !self.mount || t > [120., 63.][k] || !matches!(self.act, Act::Free) { self.fun.run = 0; self.say(if t > [120., 63.][k] { "Out of time! Try again" } else { "Race stopped. Try again any time" }, ""); return; }
        let g = self.gate_at(self.fun.gate as usize); let mut d = self.pos + v3(0., if k == 0 { 1.3 } else { 0.5 }, 0.) - g; if k == 0 { d.y = 0.; }
        if d.dot(d) > if k == 0 { 4.8 } else { 3.2 } { return; }
        // Through! A sky ring lifts you and gives your wings back.
        let n = self.fun.gate as usize; self.fun.gate += 1; self.burst(g, 16, rgb(0xffe08a), 2.2); self.synth.play(Tone::Chime, SCALE[n % 5] * if n > 4 { 2. } else { 1. }, 0., 0.8, 0.22);
        if k == 1 { self.wing_air = 1.; self.flaps = 0; self.vel.y = self.vel.y.max(3.4); self.flap = 1.; }
        if n < [2 * RIDE.len(), SKY.len() - 1][k] { if k == 0 && n == RIDE.len() { self.say("One more lap!", ""); } return; }
        let half = clamp(t * 2. + 0.99, 1., if k == 0 { 255. } else { 127. }) as u8; let old = self.fun.best[k]; let first = old == 0; let new = first || half < old;
        if new { self.fun.best[k] = half; }
        let secs = (t + 0.5) as u32; self.earn(if first { 12 } else if new { 6 } else { 2 }); self.fun.run = 0; self.love(0.25, if first { 6. } else { 1.5 });
        self.say_n(if t <= STAR[k][0] { "GOLD STAR! " } else if t <= STAR[k][1] { "Silver star! " } else { "Finished! " }, secs, if new && !first { " seconds, best!" } else { " seconds" }); self.msg_t = 7.;
        self.wish(2); self.chord(&[0, 2, 3, 4], 1.); let q = self.pos + v3(0., 1.2, 0.); self.burst(q, 30, rgb(0xffd860), 2.6);
    }
    // ---- water ----
    pub(super) fn ripple(&mut self, p: V3) { self.fun.rings[self.fun.ring_i] = (p, 0.); self.fun.ring_i = (self.fun.ring_i + 1) % 6; }
    pub(super) fn in_water(&self) -> bool { self.room == 0 && self.world.season != 3 && self.grounded && wet(self.pos.x, self.pos.z, 0.) && self.pos.y < WATER - 0.02 }
    /// How low the feet may sink: Gale wades to her chest, the Lumkin swims, and floats higher when it naps.
    pub(super) fn sink(&self) -> f32 { if self.mount { 0.75 } else if self.act == Act::Sleep { 0.16 } else { swim_depth(self.stage) - 0.025 * sin(self.t * 2.4) } }
    pub(super) fn water(&mut self, dt: f32) {
        for r in self.fun.rings.iter_mut() { if r.1 < RIPPLE { r.1 += dt; } }
        let wet_now = self.in_water();
        let afloat = if wet_now && !self.mount && self.act != Act::Sleep { let bed = self.world.floor(self.pos.x, self.pos.z); let d = swim_depth(self.stage); clamp((WATER - bed - 0.65 * d) * recip(0.35 * d), 0., 1.) } else { 0. };
        self.fun.swim += (afloat - self.fun.swim) * (dt * 7.).min(1.);
        self.fun.ring_t -= dt;
        if wet_now && self.fun.ring_t <= 0. {
            let go = self.speed > 0.15; self.fun.ring_t = if go { 0.32 } else { 1.5 }; let f = v3(sin(self.yaw), 0., cos(self.yaw)); let p = self.pos; self.ripple(p + f * if go { 0.3 } else { 0. });
            if go { self.joy = (self.joy + 0.004).min(1.); for _ in 0..3 { let v = v3(self.rng.range(-0.8, 0.8), self.rng.range(0.9, 1.7), self.rng.range(-0.8, 0.8)); self.part(v3(p.x, WATER + 0.05, p.z) + f * 0.35, v, rgb(0xd8ecf4), 0.45, 5.); } let k = 0.5 + 0.5 * self.rng.f(); self.synth.play(Tone::Blip, 330. * k + 160., -500., 0.09, 0.09); }
        }
        // Now and then a fish comes up.
        if self.rng.f() < dt * 0.12 { 
            // In whichever pool is nearest, and not too far from the pet to be seen.
            let mut best = (99f32, POOLS[0]); for p in POOLS { let d = self.pos - p.0; let d = sqrt(d.x * d.x + d.z * d.z) - p.1; if d < best.0 { best = (d, p); } } let (gap, (c, r, ..)) = best;
            let (c, r) = if r < 6. { (c, r * 0.82) } else { let n = v3(self.pos.x - c.x, 0., self.pos.z - c.z); (c + n.norm() * clamp(gap + r - 4., 0., r - 3.), 3.) }; let (a, r) = (self.rng.f() * TAU, r * self.rng.f()); self.ripple(v3(c.x + r * cos(a), WATER, c.z + r * sin(a))); }
    }
    // ---- mopes ----
    fn mopes(&mut self, dt: f32) {
        self.sights_step(dt);
        let night = self.day > 0.54 && self.day < 0.95; let calm = self.act != Act::Free || self.fun.run > 0 || self.whale_t > 0. || self.evolve > 0.;
        let out = self.fun.mopes.iter().filter(|m| m.on).count();
        if !calm && !self.mount && self.fun.away < 20. && self.scene_t > 24. && out < if night { 2 } else { 1 } { /* On the long roads they are rarer, and by the signposts there are none. */ self.fun.wait -= if region_at(self.pos.x, self.pos.z).is_some() { dt } else if self.quiet_spot() { 0. } else { dt * 0.6 }; }
        if self.fun.wait <= 0. {
            self.fun.wait = if night { 50. } else { 80. } + self.rng.f() * 40.;
            let a = self.cam_yaw + self.rng.range(-0.7, 0.7); let q = self.pos + v3(sin(a) * 8.5, 0., cos(a) * 8.5);
            let hid = HOUSES.iter().any(|h| { let (d, o) = (q - self.pos, h.at - self.pos); let t = clamp((o.x * d.x + o.z * d.z) * (1. / 72.25), 0., 1.); let (x, z) = (o.x - d.x * t, o.z - d.z * t); x * x + z * z < 3.2 }) || abs(self.world.floor(q.x, q.z) - self.pos.y) > 3.5;
            if let (Some(y), false) = (self.world.ground(q.x, q.z), wet(q.x, q.z, 0.4) || hid) { if let Some(i) = self.fun.mopes.iter().position(|m| !m.on) {
                let know = self.learned.count_ones(); /* Never more than two notes: that is what the player asked for. */ let n = if know < 2 || self.can(ENDED) { 1 } else { 2 }; let r = self.rng.next();
                self.fun.mopes[i] = Mope { p: v3(q.x, y, q.z), tune: [(r >> 4) as u8 % 5, (r >> 12) as u8 % 5, (r >> 20) as u8 % 5], n, on: true, ..NO };
                let c = v3(q.x, y + 0.5, q.z); self.burst(c, 10, rgb(0x6a5a88), 1.); self.synth.play(Tone::Blip, 240., -140., 0.4, 0.2);
                if self.fun.cheered == 0 { self.then("A Mope! Play its note to cheer it up"); }
            } } else { self.fun.wait = 1.; }
        }
        for i in 0..3 {
            let mut m = self.fun.mopes[i]; if !m.on { continue; } m.age += dt;
            if m.glad > 0. { m.glad -= dt; m.p.y += dt * 1.6; if m.glad <= 0. { m.on = false; } self.fun.mopes[i] = m; continue; }
            let d = self.pos - m.p; let flat = v3(d.x, 0., d.z); let r = sqrt(flat.dot(flat)); let n = if r > 0.01 { flat * recip(r) } else { v3(1., 0., 0.) };
            let v = if calm || r < 1.25 { 0. } else if r > 1.6 { 1.35 } else { 1.9 };
            let mut q = m.p + n * (v * dt); self.world.collide(&mut q); if let (Some(y), false) = (self.world.ground(q.x, q.z), wet(q.x, q.z, 0.1)) { m.p = v3(q.x, m.p.y + (y - m.p.y) * (dt * 8.).min(1.), q.z); }
            if r > 24. || m.age > 70. { m.on = false; }
            if m.on && !m.met && !calm && !self.mount && self.fun.away < 20. && r < 1.4 && abs(d.y) < 1.1 {
                // It only wants company: it stops beside the pet and sighs, once. It never takes anything.
                m.met = true; if self.fun.cheered == 0 && !self.fun.sighed { self.fun.sighed = true; self.mope_sighs(); } self.synth.play(Tone::Blip, 300., -110., 0.5, 0.14); let q = m.p + v3(0., 0.9, 0.); self.part(q, v3(0., 0.5, 0.), NOTE_COL[m.tune[0] as usize], 1.2, 0.);
                // Said until a few have been cheered up, and never over someone who is talking. After that the note over its head is enough.
                if self.fun.cheered < 3 { self.then(if self.can(ENDED) { "Good night? Play the note it shows!" } else { "It looks sad. Play the note it shows!" }); }
            }
            self.fun.mopes[i] = m;
        }
    }
    /// The nearest mope in earshot listens for its tune.
    /// Test hook: a Mope walks up to a pet with 9 bells; then its tune is played. Says how many bells there were before, beside it, and after.
    pub fn try_mope(&mut self) -> (u8, u8, u8, bool, f32, f32) {
        self.setup(3, 31, 127, 0.3, -4., 8.); self.mount = false; self.bells = 9; let was = self.pos; self.fun.mopes = [NO; 3]; let q = self.pos + v3(3., 0., 0.); self.fun.mopes[0] = Mope { p: q, tune: [1, 3, 0], n: 2, on: true, ..NO };
        for _ in 0..400 { self.fun.wait = 99.; self.update(1. / 30., &Input::default()); } let (by, d) = (self.bells, self.pos - was); let m = self.fun.mopes[0]; let e = m.p - self.pos; let calm = m.on && m.met; let (moved, gap) = (sqrt(d.x * d.x + d.z * d.z), sqrt(e.x * e.x + e.z * e.z));
        for n in [1u8, 3] { self.update(1. / 30., &Input { notes: 1 << n, ..Default::default() }); self.update(1. / 30., &Input::default()); } (9, by, self.bells, calm, moved, gap)
    }
    pub(super) fn mope_hears(&mut self, n: usize) {
        if self.room > 0 { return; }
        // Whoever wants this very note comes first, then whoever is nearest.
        let mut near = (2. * EAR, 9); for (i, m) in self.fun.mopes.iter().enumerate() { let d = m.p - self.pos; let d = d.dot(d); if !m.on || m.glad > 0. || d > EAR { continue; } let d = d + if m.tune[m.at as usize] as usize == n { 0. } else { EAR }; if d < near.0 { near = (d, i); } }
        if near.1 > 2 { return; } let mut m = self.fun.mopes[near.1];
        if m.tune[m.at as usize] as usize == n { m.at += 1; } else { m.at = if m.at == 2 && m.tune[0] == m.tune[1] && m.tune[1] as usize == n { 2 } else { (m.tune[0] as usize == n) as u8 }; }
        let c = m.p + v3(0., 0.7, 0.);
        if m.at >= m.n {
            m.at = 0; m.glad = 1.3; /* A good long rest after each one that has been cheered up. */ self.fun.wait = self.fun.wait.max(60.); self.fun.cheered = (self.fun.cheered + 1).min(63); let won = if self.can(ENDED) { 2 } else { 1 + m.n }; self.earn(won);
            self.love(0.06, 1.); self.burst(c, 22, rgb(0xffe08a), 2.); self.chord(&[1, 2, 4], 2.);
            let k = self.fun.cheered; if self.can(ENDED) { self.say_n("Good night to you too! ", won as u32, " bells"); } else if k == 5 || k == 15 || k == 30 { self.earn(10); self.say_n("", k as u32, " Mopes cheered! 10 extra bells"); } else { self.say_n("Cheered up! It gave you ", won as u32, if won == 1 { " bell" } else { " bells" }); } self.wish(0); if k == 1 && !self.can(ENDED) { self.mope_laughs(); }
        } else if m.at > 0 { self.burst(c, 5, NOTE_COL[n], 1.); }
        self.fun.mopes[near.1] = m;
    }
    /// A sky rocket cheers up every Mope that can see it; that is a kindness, not a way to earn bells, and so it does not count
    /// towards the 5, 15 and 30 that bring extra bells either: a milestone must not go by unpaid.
    pub(super) fn mope_smiles(&mut self, i: usize) { let m = &mut self.fun.mopes[i]; if m.on && m.glad <= 0. { m.at = 0; m.glad = 1.3; let c = m.p + v3(0., 0.7, 0.); self.burst(c, 8, rgb(0xffe08a), 1.6); } }
    // ---- the Great Mope ----
    pub(super) fn duel_start(&mut self) {
        self.set(Act::Duel); self.fun.round = 0; self.duel_tune(); self.day = 0.62; self.fade = 0.8; self.say("The Great Mope stirs. Copy its tune!", ""); self.msg_t = 4.; self.synth.play(Tone::Whale, 110., -40., 2.4, 0.4);
        let d = TOWER - self.pos; self.yaw = atan2(d.x, d.z); self.cam_yaw = self.yaw;
    }
    pub(super) fn duel_len(&self) -> usize { 2 }
    /// When the tune has been hummed and it is the player's turn.
    pub(super) fn duel_turn(&self) -> f32 { 1.6 + self.duel_len() as f32 * 0.55 }
    fn duel_tune(&mut self) { let mut p = 9; for k in 0..5 { let mut n = (self.rng.next() >> 9) as u8 % 5; if n == p { n = (n + 2) % 5; } self.fun.duel[k] = n; p = n; } self.act_t = 0.; self.learn_i = 0; }
    pub(super) fn duel_at(&self) -> V3 { v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 6.2 + 0.2 * sin(self.t * 1.3), TOWER.z) }
    pub(super) fn duel(&mut self, dt: f32, leave: bool) {
        self.physics(dt); let k = (self.act_t - 1.6) / 0.55; let n = floor(k) as i32;
        if n != floor(k - dt / 0.55) as i32 && n >= 0 && (n as usize) < self.duel_len() && self.act_t < 60. { let q = self.fun.duel[n as usize] as usize; self.note_flash[q] = 1.; self.synth.play(Tone::Chime, SCALE[q] * 0.5, 0., 0.9, 0.4); let c = self.duel_at(); self.burst(c, 8, NOTE_COL[q], 2.2); }
        if leave { self.set(Act::Free); self.say("Come back when you are ready", ""); }
    }
    pub(super) fn duel_note(&mut self, n: usize) {
        if self.act_t < self.duel_turn() { if self.act_t < 1.6 + 0.55 * (self.duel_len() - 1) as f32 { return; } self.act_t = self.duel_turn(); } let c = self.duel_at();
        if self.fun.duel[self.learn_i] as usize != n { self.duel_again(); return; }
        self.learn_i += 1; self.burst(c, 6, NOTE_COL[n], 1.6); if self.learn_i < self.duel_len() { return; }
        self.fun.round += 1; self.burst(c, 34, rgb(0xffe08a), 3.); self.chord(&[1, 2, 4], 1.);
        if self.fun.round >= 3 { self.relight(); } else { self.say(["It smiled! Now another tune", "It is giggling! One more tune"][(self.fun.round - 1) as usize], ""); self.duel_tune(); }
    }
    fn duel_again(&mut self) { self.act_t = 0.4; self.learn_i = 0; self.say("Nearly! Listen once more", ""); self.synth.play(Tone::Blip, 220., -120., 0.25, 0.2); }
    // ---- what next ----
    /// Where to go next and why. Songs and missions take turns, so there is always something new.
    pub(super) fn guide(&self) -> (Option<V3>, &'static str) {
        if self.fun.run > 0 { return (Some(self.gate_at(self.fun.gate as usize)), "Race through the rings!"); }
        let (to, s) = self.aim(); (to.map(|c| self.by_gate(c)), s)
    }
    /// Where one is bound for in the end, whatever gate or bridge lies on the way.
    pub(super) fn aim(&self) -> (Option<V3>, &'static str) { self.here_goal().or_else(|| self.path_goal()).unwrap_or_else(|| self.pastime()) }
    /// What the old isle has to offer, whenever the story has nothing more pressing.
    fn pastime(&self) -> (Option<V3>, &'static str) {
        let songs = self.learned.count_ones() as u8;
        if self.quest < 6 && (self.qs > 0 || songs > self.quest) {
            let (from, want, ..) = QUESTS[self.quest as usize]; let who = |k: u8| if k == 3 { KEEPER } else { FOLK[k as usize % 3] };
            return match (self.qs, want) {
                (0, _) => (Some(who(from)), finds::FIND_THEM[from as usize]),
                (1, Want::Food(n)) => if self.bells < finds::FOODS[n as usize % 5].1 { (Some(self.next_bell()), "Gather golden bells for the shop") } else { (Some(FOLK[2]), "Buy it at Pip's grocery shop") },
                (1, Want::Meet(k)) => (Some(who(k)), if k == 3 { "Go and ask the Keeper" } else { "Go and ask Miss Fern" }),
                (1, _) => (Some(who(from)), "Play Miss Fern's class a song"),
                (2, _) => (Some(who(from)), "Go back, someone waits for you"),
                _ => (Some(self.chest_at(self.quest as usize)), "Find the treasure chest!"),
            };
        }
        if self.learned != 31 {
            // The stone on the floating islet comes last.
            let (mut at, mut best) = (STONES[4], 1e9f32); if self.learned & 15 != 15 { for i in 0..4 { if self.learned >> i & 1 == 0 { let d = STONES[i] - self.pos; let d = d.x * d.x + d.z * d.z; if d < best { best = d; at = STONES[i]; } } } }
            return (Some(at), if songs == 0 { "Find a humming stone, press E" } else if self.learned & 15 == 15 { "Glide to the stone on the islet" } else { "Find the next humming stone" });
        }
        if self.quest < 6 { return (Some(FOLK[QUESTS[self.quest as usize].0 as usize]), FIND_THEM[QUESTS[self.quest as usize].0 as usize]); }
        if self.seeds != 127 { let (mut at, mut best) = (SEEDS[0], 1e9f32); for k in 0..7 { if self.seeds >> k & 1 == 0 { let d = SEEDS[k] - self.pos; let d = d.dot(d); if d < best { best = d; at = SEEDS[k]; } } } return (Some(at), "Find the seven moonseeds"); }
        if !self.lit { return (Some(TOWER), "Play Lantern Lull at the lamp"); }
        if self.done { return (Some(KEEPER), "Tell the Keeper it is done!"); }
        if self.can(GALE) && self.fun.best[0] == 0 { return if self.mount { (Some(RIDE[0]), "Ride Gale: win a star!") } else { (Some(self.steed), "Fetch Gale: she loves a race!") }; }
        if self.fun.best[1] == 0 { return (Some(TOWER), "Sky rings: start on the tower top"); }
        if !self.hunting || (self.favour as usize) < finds::FAVOURS.len() && !self.fun.asked { return (Some(KEEPER), "Say hello to the Keeper"); }
        if let (Some(k), true) = (self.site_open(), self.bells >= 30) { return (Some(shop::SITES[k].sign), shop::SITES[k].help); }
        if self.curios < 8 { let (x, z) = finds::ring(self.curios as usize); return (Some(v3(x, 0., z)), "Dig for treasure: warm, hot!"); }
        if let Some(at) = self.tale_next() { return (Some(at), "Someone far away needs a friend"); }
        if self.sparks != 0xf_ffff { return (None, "Lost sparks are hiding. See TAB"); }
        if (self.favour as usize) < finds::FAVOURS.len() { return (None, "A favor for the Keeper: see TAB"); }
        (None, "You are a champion! Explore and play")
    }
    /// The nearest golden bell that will ring.
    pub(super) fn next_bell(&self) -> V3 { let mut best = (1e9f32, BELLS[0]); for (k, b) in BELLS.iter().enumerate() { let (x, z) = (b.0 - self.pos.x, b.1 - self.pos.z); let d = x * x + z * z + if self.bell[k] >= 1. { 0. } else { 1e6 }; if d < best.0 { best = (d, *b); } } v3(best.1.0, 0., best.1.1) }
    // ---- wishes ----
    /// The old wishes keep their order. Every fourth day is for a rocket or a sign instead, but only once either has been tried on an earlier day.
    fn wish_kind(&self) -> usize { if self.goods.wishes && self.days % 4 == 2 { return if self.days & 4 == 0 && self.site_open().is_some() { 7 } else { 6 }; } let k = (self.days as usize * 5 + self.name[0] as usize) % 6; if k == 5 && self.learned == 0 { 4 } else { k } }
    /// Something a wish might ask for has just happened.
    pub(super) fn wish(&mut self, kind: usize) {
        if self.fun.wish_n >= 99 || self.wish_kind() != kind { return; }
        self.fun.wish_n += 1; if self.fun.wish_n < WISHES[kind].1 { return; }
        self.fun.wish_n = 99; self.fun.wish_t = 0.05; self.earn(8); self.love(0.2, 4.); self.chord(&[0, 2, 4], 2.); let q = self.pos + v3(0., 1., 0.); self.burst(q, 26, rgb(0xff9fc4), 2.2);
    }
    pub(super) fn wish_line(&self, g: &mut Gfx, x: i32, y: i32) {
        let (s, of) = WISHES[self.wish_kind()]; g.text("Today:", x, y, 1, rgb(0xff9fc4)); let x = g.text(s, x + 42, y, 1, rgb(0xfffaf0)) + 6; if self.fun.wish_n >= 99 { g.text("done!", 200, y, 1, rgb(0x9fe07a)); } else if of > 1 { let b = [b'0' + self.fun.wish_n.min(9), b'/', b'0' + of]; let _ = x; g.text(core::str::from_utf8(&b).unwrap_or(""), 212, y, 1, rgb(0xb8b4d8)); }
    }
    pub(super) fn mope_by(&self) -> bool { self.fun.mopes.iter().any(|m| { let d = m.p - self.pos; m.on && d.dot(d) < EAR }) }
    /// A Mope close by wants a note: the note, how many it has heard, how many it wants.
    pub(super) fn mope_wants(&self) -> Option<(usize, usize, usize)> { if self.room > 0 { return None; } self.fun.mopes.iter().find(|m| { let d = m.p - self.pos; m.on && m.glad <= 0. && d.dot(d) < EAR }).map(|m| (m.tune[m.at as usize % 3] as usize, m.at as usize, m.n as usize)) }
    pub(super) fn vine_here(&self) -> bool { let c = GIFTS[0]; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); self.room == 0 && self.act == Act::Free && !self.mount && self.week() == 0 && self.gift > 0 && self.grow >= 1. && dx * dx + dz * dz < 2.6 && self.pos.y < self.world.floor(c.x, c.z) + 6. }
    // ---- chests that run ----
    pub(super) fn chest_at(&self, k: usize) -> V3 { if self.fun.dash_k as usize == k && self.fun.dashes > 0 { self.fun.dash } else { CHESTS[k] } }
    pub(super) fn chest_hop(&self, k: usize) -> f32 { if self.fun.dash_k as usize == k && self.fun.dash_t > 0. { 0.35 * abs(sin(self.fun.dash_t * 15.)) } else { 0. } }
    /// The second and fifth chests are shy: they scuttle off three times before giving up.
    fn runaway(&mut self, dt: f32) {
        let k = self.quest; if self.qs != 3 || k != 1 && k != 4 { self.fun.dash_t = 0.; return; }
        if self.fun.dash_k != k { self.fun.dash_k = k; self.fun.dashes = 0; self.fun.dash_t = 0.; self.fun.dash = CHESTS[k as usize]; }
        let away = self.fun.dash - self.pos; let away = v3(away.x, 0., away.z); let r = away.dot(away);
        if self.fun.dash_t <= 0. { if r < 9. && self.fun.dashes < 3 && self.act == Act::Free { self.fun.dashes += 1; self.fun.dash_t = 1.1; self.say(["", "The chest has legs! Catch it!", "Off it goes again!", "It is getting tired..."][self.fun.dashes as usize], ""); } return; }
        self.fun.dash_t -= dt; let c = self.fun.dash; let home = v3(-c.x, 0., -c.z).norm(); let edge = smooth(11., 18., sqrt(c.x * c.x + c.z * c.z)); let side = v3(home.z, 0., -home.x); let side = if side.dot(away) < 0. { side * -1. } else { side };
        let d = (away.norm() * (1. - edge) + side * edge + home * (edge * 0.5)).norm(); let mut q = c + d * (6.4 * dt); self.world.collide(&mut q);
        if self.world.ground(q.x, q.z).is_some() && !wet(q.x, q.z, 0.6) { self.fun.dash = v3(q.x, 0., q.z); }
        if floor(self.fun.dash_t * 6.) != floor((self.fun.dash_t + dt) * 6.) { self.synth.play(Tone::Blip, 300., 300., 0.05, 0.18); let p = v3(c.x, self.world.floor(c.x, c.z) + 0.1, c.z); self.burst(p, 3, rgb(0xb89a70), 0.9); }
    }
    // ---- riding the whale ----
    /// She comes to whoever called, and circles there. Only once somebody is on her back does she set out for the coast.
    pub(super) fn whale_come(&mut self) { let p = self.pos; self.whale_t = 60.; self.fun.puffs = 0; self.fun.swing = 0.; self.fun.lift = 0.; self.whale_a = atan2(p.z, p.x) - 1.6; self.fun.call = v3(p.x, self.world.floor(p.x, p.z).max(crate::land::top_near(p.x, p.z) - 4.), p.z); self.fun.turn = 0.; self.fun.out = 0.; self.synth.play(Tone::Whale, 130., 70., 3.0, 0.45); }
    pub(super) fn whale_board(&mut self) { let c = self.fun.call; let ring = self.whale_a + self.fun.turn; if c.x * c.x + c.z * c.z > 100. { self.whale_a = atan2(c.z, c.x); } self.fun.turn = ring - self.whale_a; self.whale_t = self.whale_t.max(48.); }
    /// Where she is: place, and which way round she is heading.
    pub(super) fn whale_way(&self) -> (V3, f32) {
        let a = self.whale_a; let (r, y) = whale_path(a); let r = r + self.fun.swing; let far = v3(r * cos(a), y, r * sin(a)); let k = self.fun.out; if k >= 1. { return (far, a); }
        let b = a + self.fun.turn; let near = self.fun.call + v3(WAIT_R * cos(b), 9., WAIT_R * sin(b)); let k = k * k * (3. - 2. * k); (near.lerp(far, k), a + wrap_angle(self.fun.turn) * (1. - k))
    }
    fn puff_at(&self, k: usize) -> V3 { let s = self.days as u32 * 31 + k as u32; let a = k as f32 * TAU / 12.; let (r, y) = whale_path(a); let r = r + (hash(s) - 0.5) * 6.4; v3(r * cos(a), y + (hash(s + 500) - 0.5) * 5., r * sin(a)) }
    pub(super) fn puffs(&mut self, dt: f32, i: &Input) {
        self.fun.lift = clamp(self.fun.lift + i.y * dt * 3.6, -3., 3.4); self.fun.swing = clamp(self.fun.swing + i.x * dt * 4.4, -4., 4.);
        for k in 0..12 { if self.fun.puffs >> k & 1 == 1 { continue; } let q = self.puff_at(k); let d = q - self.pos; if d.dot(d) > 6.8 { continue; }
            self.fun.puffs |= 1 << k; let n = self.fun.puffs.count_ones(); self.earn(1); self.burst(q, 20, rgb(0xe8f6ff), 2.4); self.synth.play(Tone::Chime, SCALE[n as usize % 5] * if n > 4 { 2. } else { 1. }, 0., 1., 0.22);
            if n == 12 { self.earn(15); self.love(0.4, 6.); self.say("Every cloud puff! 15 extra bells", ""); self.msg_t = 6.; self.chord(&[0, 2, 3, 4], 2.); } else { self.say_n("Cloud puffs: ", n, " of 12"); } }
    }
    // ---- drawing ----
    #[inline(never)]
    fn draw_show(&self, g: &mut Gfx) {
        let t = 2.6 - self.fun.show_t; let p = self.pos + v3(0., (1.5 + 0.35 * smooth(0., 0.4, t)) * stage_scale(self.stage) + 0.35, 0.); let s = smooth(0., 0.25, t) * smooth(0., 0.3, self.fun.show_t); let m = M::trans(p).ry(self.t * 3.);
        g.glow(p, 1.5 * s, rgb(0xffe090) * 0.5); let k = self.fun.show as usize;
        if k < 10 { let c = COINS[(k - 1).min(5)].2; ell(g, &m, v3(0.4, 0.4, 0.09) * s, rgb(0xffcf4a), 12, 7, 0.35); ell(g, &m, v3(0.16, 0.22, 0.15) * s, c, 6, 4, 0.5); }
        else { let c = &CURIOS[(k - 11).min(7)]; ell(g, &m, v3(0.3, 0.3, 0.3) * s, c.2, 9, 6, 0.3); ell(g, &m.rx(0.5), v3(0.46, 0.06, 0.46) * s, c.3, 12, 4, 0.4); ell(g, &m.at(v3(0., 0.3 * s, 0.)), v3(0.1, 0.12, 0.1) * s, c.3, 6, 4, 0.5); }
    }
    #[inline(never)]
    pub(super) fn draw_fun(&self, g: &mut Gfx) {
        for (k, c) in CAPS.iter().enumerate() { let d = *c - g.eye; if d.x * d.x + d.z * d.z > 700. { continue; } let p = v3(c.x, self.world.floor(c.x, c.z), c.z); if !g.sees(p + v3(0., 0.5, 0.), 1.) { continue; }
            let s = if self.fun.cap == k { self.fun.cap_t * sin(self.fun.cap_t * 14.) * 0.35 } else { 0.02 * sin(self.t * 2. + k as f32) }; let hop = self.fun.cap == k && self.fun.cap_t > 0.;
            // On the Playdate they sway too little to be worth a film each time.
            show(g, 70 + k as u32, hop as u32, if hop { 1 } else { 200 }, &M::trans(p), &mut |g| {
            cone(g, &M::trans(p), 0.2, 0.15, 0.42, 6, rgb(0xe8dcc0), 0.); let col = [rgb(0xf08a5c), rgb(0x58b8b0), rgb(0xe8b04a)][k % 3];
            let top = p + v3(0., 0.46 * (1. - s), 0.); ell(g, &M::trans(top), v3(0.78 * (1. + s * 0.5), 0.24 * (1. - s), 0.78 * (1. + s * 0.5)), col, 10, 5, 0.08);
            ell(g, &M::trans(top + v3(0., 0.15, 0.)), v3(0.34, 0.14, 0.34), col.lerp(rgb(0xffffff), 0.55), 7, 4, 0.15); }); }
        if self.fun.show_t > 0. && self.fun.show > 0 { self.draw_show(g); }
        if self.whale_t > 0. { for k in 0..12 { if self.fun.puffs >> k & 1 == 0 { let p = self.puff_at(k); if g.sees(p, 1.6) { g.glow(p, 1.7, rgb(0xbfe4ff) * 0.45); for z in 0..3 { let a = z as f32 * 2.1 + self.t; g.speck(p + v3(0.55 * cos(a), 0.3 * sin(a * 1.3), 0.55 * sin(a)), 3.4, rgb(0xf4fbff)); } } } } }
        // The starting posts, and the gates while a race is on.
        let p = v3(RIDE[0].x, self.world.floor(RIDE[0].x, RIDE[0].z), RIDE[0].z);
        if g.sees(p + v3(0., 1.4, 0.), 2.6) { #[cfg(feature = "mono")] let (k, t) = { let u = self.t * (3. / TAU); let k = ((u - floor(u)) * 8.) as u32; (k + 1, k as f32 * (TAU / 24.)) }; #[cfg(not(feature = "mono"))] let (k, t) = (0, self.t);
            pose(g, 77, 0, k, &M::trans(p), &mut |g| for s in [-1.7f32, 1.7] { let q = p + v3(s * 0.5, 0., s * 0.866); cone(g, &M::trans(q), 0.1, 0.07, 2.5, 5, rgb(0xb98a5a), 0.); cone(g, &M::trans(q + v3(0., 2.5, 0.)).rz(0.25 * sin(t * 3. + s)), 0.24, 0.02, 0.55, 5, if s < 0. { rgb(0x4aa8c8) } else { rgb(0xf0b040) }, 0.2); }); }
        if self.fun.run > 0 { let last = if self.fun.run == 1 { 2 * RIDE.len() } else { SKY.len() - 1 }; let from = self.fun.gate as usize;
            for k in from..=(from + 1).min(last) { self.ring(g, self.gate_at(k), if k > 0 { self.gate_at(k - 1) } else { self.pos }, k == from); } }
        else if let Near::Race(2) = self.race_near() { for k in 0..2 { self.ring(g, SKY[k], TOWER, k == 0); } }
        for m in self.fun.mopes.iter().filter(|m| m.on) { let c = m.p + v3(0., 0.62 + 0.08 * sin(self.t * 2.4 + m.age), 0.); if g.sees(c, 1.2) { if m.glad <= 0. { shadow(g, m.p + v3(0., 0.04, 0.), 0.45, 0.8); } let d = self.pos - m.p; let a = atan2(d.x, d.z);
            // Once they have all been told good night they stay as golden as they were then.
            if self.can(ENDED) { self.paper_lamp(g, c, 0.46 * if m.glad > 0. { clamp(m.glad * 1.5, 0.1, 1.) } else { 1. }, 1., 91); continue; }
            mope(g, M::trans(c).ry(a), if m.glad > 0. { 0.55 * clamp(m.glad * 1.5, 0.1, 1.) } else { 0.55 }, NOTE_COL[TONE[m.tune[0] as usize]], if m.glad > 0. { 1. } else { 0. }, 0., self.t + m.age); } }
        if self.act == Act::Duel { let d = g.eye - TOWER; let c = self.duel_at(); g.glow(c, 4.6, rgb(0x6a58c8) * 0.5); mope(g, M::trans(c).ry(atan2(d.x, d.z)).rx(0.42), 2.0 - 0.3 * self.fun.round as f32, rgb(0x9a86e0), self.fun.round as f32 * 0.4, 0.45, self.t); }
    }
    fn ring(&self, g: &mut Gfx, c: V3, from: V3, main: bool) {
        let d = v3(c.x - from.x, 0., c.z - from.z).norm(); let side = v3(d.z, 0., -d.x); let r = if self.fun.run == 1 { 1.75 } else { 1.45 }; let n = if main { 14 } else { 8 };
        for k in 0..n { let a = k as f32 * TAU / n as f32 + self.t * 0.8; let q = c + side * (r * cos(a)) + v3(0., r * sin(a), 0.); g.speck(q, SF * if main { 2.6 } else { 1.5 }, if k & 1 == 0 { rgb(0xffe27a) } else { rgb(0x9fe8ff) }); }
        if main { g.glow(c, 2.1, rgb(0xffd060) * (0.3 + 0.1 * sin(self.t * 6.))); }
    }
    #[inline(never)]
    pub(super) fn hud_fun(&self, g: &mut Gfx) {
        let gold = rgb(0xffd878); let white = rgb(0xfffaf0); let ink = rgb(0x181230);
        // The notes each mope wants, floating over its head.
        if self.act == Act::Free { for m in self.fun.mopes.iter().filter(|m| m.on && m.glad <= 0.) { let d = m.p - self.pos; if d.dot(d) > EAR { continue; } let q = g.project(m.p + v3(0., 1.55, 0.), white); if q.w <= 0. { continue; } let n = m.n as i32; let (x, y) = ((q.x / SF) as i32 - n * 6, (q.y / SF) as i32 - 8); let (x, y) = (x.clamp(26, 236 - n * 12), y.clamp(34, 104));
            for k in 0..n { let t = m.tune[k as usize] as usize; let on = k >= m.at as i32; g.rect(x + k * 12, y, 11, 12, ink); g.rect(x + k * 12 + 1, y + 1, 9, 10, if on { NOTE_COL[TONE[t]] } else { rgb(0x4a4468) }); g.text_raw(core::str::from_utf8(&KEYS[t..t + 1]).unwrap_or(""), x + k * 12 + 3, y + 3, 1, ink); } } }
        if self.fun.run > 0 {
            let t = self.fun.clock; if t < 0. { let s = ["1", "2", "3"][clamp(-t, 0., 2.9) as usize]; g.text_raw(s, 108, 42, 5, ink); g.text_raw(s, 106, 40, 5, gold); } else if t < 0.8 { g.text_raw("GO!", 84, 42, 4, ink); g.text_raw("GO!", 82, 40, 4, rgb(0x9fe07a)); }
            let n = (t.max(0.) * 10.) as u32; let b = [b'0' + (n / 1000 % 10) as u8, b'0' + (n / 100 % 10) as u8, b'0' + (n / 10 % 10) as u8, b'.', b'0' + (n % 10) as u8]; g.panel(172, 15, 64, 14); g.text(core::str::from_utf8(&b[(n < 1000) as usize..]).unwrap_or(""), 180, 18, 1, white);
            let of = if self.fun.run == 1 { 2 * RIDE.len() } else { SKY.len() - 1 }; g.rect(212, 20, 20, 3, rgb(0x3a3258)); g.rect(212, 20, 20 * self.fun.gate as i32 / (of as i32 + 1), 3, gold);
        }
        // The arrow: up means straight ahead.
        if let (Some(to), true) = (self.guide().0.map(|c| self.by_road(c)), self.act == Act::Free && self.scene_t > 6. && self.lit_t <= 6.) { let d = to - self.pos; if d.x * d.x + d.z * d.z > 6. {
            let a = atan2(d.x, d.z) - self.cam_yaw; let (s, c) = (sin(a), cos(a)); let near = d.x * d.x + d.z * d.z < 49.; let col = if near { rgb(0x9fe07a) } else { gold };
            #[cfg(feature = "mono")] { let _ = col; let v = |x: f32, y: f32| (22. + (x * c + y * s) * 1.9, 86. - (y * c - x * s) * 1.9); crate::mono::arrow([v(0., 7.), v(4.5, -5.), v(0., -2.5), v(-4.5, -5.)]); }
            #[cfg(not(feature = "mono"))]
            for (k, c3) in [(1.5, ink), (1.0, col)] { let v = |x: f32, y: f32| Sv { x: (13. + (x * c + y * s) * k) * SF, y: (46. - (y * c - x * s) * k) * SF, w: if k > 1.2 { 64000. } else { 65000. }, c: c3, u: 0, v: 0 }; g.tri::<OPAQUE>(v(0., 7.), v(4.5, -5.), v(0., -2.5), false); g.tri::<OPAQUE>(v(0., 7.), v(0., -2.5), v(-4.5, -5.), false); }
        } }
    }
    pub(super) fn told(&self) -> Option<&'static str> { if self.fun.told_t > 0. && self.fun.run == 0 && self.act == Act::Free { Some(self.fun.told) } else { None } }
    // ---- test hooks ----
    /// What to press to get to a point, and a way onto Gale's back at once.
    pub fn steer(&self, x: f32, z: f32) -> Input { let a = atan2(x - self.pos.x, z - self.pos.z) - self.cam_yaw; Input { x: sin(a), y: cos(a), ..Default::default() } }
    pub fn setup_ride(&mut self, on: bool) { self.mount = on; self.steed = self.pos; }
    /// Berries grabbed on the run, from the ground or from Gale's back: the race goes on.
    pub(super) fn snack(&mut self, b: u8) {
        self.fruit[b as usize] = 0.; self.tummy = (self.tummy + 0.34).min(1.); self.wish(4); self.love(0.06, 1.); self.dirty = true;
        let c = BUSHES[b as usize]; let q = v3(c.x, self.world.floor(c.x, c.z) + 1., c.z); self.burst(q, 10, rgb(0xff5a5a), 1.4);
        self.synth.play(Tone::Blip, 520., 900., 0.12, 0.25); self.say("Yum! Keep going!", "");
    }
    /// Tries things in the middle of a race. Returns: ate, tummy grew, still racing after eating, still racing after talking.
    pub fn try_race_snack(&mut self, k: u8) -> [bool; 4] {
        self.setup(3, 31, 127, 0.3, RIDE[0].x, RIDE[0].z); self.lit = true; self.mount = k == 1; self.start_race(k); let go = Input { action: true, ..Default::default() };
        for _ in 0..100 { self.update(1. / 30., &Input::default()); }
        let at = |g: &mut Game, c: V3| { let p = v3(c.x + 1.2, 0., c.z); g.pos = v3(p.x, g.world.floor(p.x, p.z), p.z); if g.mount { g.steed = g.pos; } g.vel = V3::default(); g.grounded = true; g.update(1. / 30., &Input::default()); g.update(1. / 30., &go); g.update(1. / 30., &Input::default()); };
        self.fruit[0] = 1.; self.tummy = 0.3; at(self, BUSHES[0]); let (ate, grew, on) = (self.fruit[0] < 0.5, self.tummy > 0.5, self.fun.run == k);
        self.msg_t = 0.; at(self, FOLK[1]); [ate, grew, on, self.fun.run == k && self.msg_t > 0.]
    }
    /// Plays a race by itself and returns its time, to check that every gate can be reached.
    pub fn try_race(&mut self, k: u8) -> (f32, u8) {
        self.setup(3, 31, 127, 0.3, RIDE[0].x, RIDE[0].z); self.lit = true; if k == 1 { self.mount = true; } else { self.pos = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 4.35, TOWER.z); } self.start_race(k);
        let mut last = 0.; let mut beat = false; for f in 0..4000 {
            if self.fun.run == 0 { return (last, 99); } last = self.fun.clock;
            let to = self.gate_at(self.fun.gate as usize) - self.pos; let a = wrap_angle(atan2(to.x, to.z) - self.cam_yaw); beat = !beat; let low = to.y > 0.3;
            let i = Input { x: sin(a), y: cos(a), jump: k == 2 && low && (self.wing_air > 0. && f % 9 != 0), ..Default::default() }; self.update(1. / 30., &i);
        } (last, self.fun.gate)
    }
    /// Rides the whale, steering for each puff in turn, and says how many were caught and whether it ended on land.
    pub fn try_whale(&mut self) -> (u32, bool) {
        self.setup(3, 31, 0, 0.3, 3., 3.); self.sing(4); for _ in 0..260 { self.update(1. / 30., &Input::default()); } self.set(Act::Ride);
        for _ in 0..1500 { if self.act != Act::Ride { break; } let mut best = (1e9f32, V3::default()); let fw = v3(sin(self.yaw), 0., cos(self.yaw)); for k in 0..12 { if self.fun.puffs >> k & 1 == 0 { let d = self.puff_at(k) - self.pos; let a = d.dot(fw); if a > -0.5 && a < best.0 { best = (a, self.puff_at(k)); } } }
            let q = best.1; let r = |p: V3| sqrt(p.x * p.x + p.z * p.z); let i = Input { x: clamp(r(q) - r(self.pos), -1., 1.), y: clamp(q.y - self.pos.y, -1., 1.), ..Default::default() }; self.update(1. / 30., &i); }
        let n = self.fun.puffs.count_ones(); let mut fell = false; for _ in 0..500 { self.update(1. / 30., &Input::default()); if self.fade > 0.85 { fell = true; } } (n, self.grounded && !fell)
    }
    pub fn setup_mope(&mut self, x: f32, z: f32, n: u8) { self.fun.mopes[0] = Mope { p: v3(x, self.world.floor(x, z), z), tune: [0, 3, 1], n, on: true, ..NO }; }
    /// For pictures: the pet `r` metres from berry bush `k`, on the side `a`, facing it; all bushes grown this far.
    pub fn setup_bush(&mut self, k: usize, r: f32, a: f32, grown: f32) { let c = BUSHES[k % 7]; self.pos = v3(c.x + r * cos(a), 0., c.z + r * sin(a)); self.pos.y = self.world.floor(self.pos.x, self.pos.z); self.fruit = [grown; BUSHES.len()]; self.setup_look(c.x, c.z); }
    pub fn setup_hungry(&mut self, full: f32) { self.tummy = full; }
    pub fn setup_duel(&mut self) { self.duel_start(); }
    /// Nap in one of several ways with a direction held throughout: (fell asleep, furthest drift asleep, seconds asleep, drift in the second after waking).
    pub fn try_nap(&mut self, how: u8, x: f32, y: f32, run: usize) -> (bool, f32, f32, f32) {
        let dt = 1. / 30.; let n = NEST;
        if how == 1 { self.setup(3, 31, 0, 0.3, 3., 3.); self.setup_room(2); self.pos = homes::BED + v3(0.9, 0., 0.6); } else { self.setup(3, 31, 0, 0.3, n.x + 1.2, n.z + 0.9); }
        if how == 4 { self.mount = true; } if how == 2 || how == 5 { self.pos = v3(3., self.world.floor(3., 3.), 3.); }
        let held = Input { x, y, ..Default::default() };
        for _ in 0..run { self.update(dt, &held); }
        if how == 5 { self.update(dt, &Input { jump: true, ..held }); for _ in 0..6 { self.update(dt, &held); } } if how >= 2 { self.sing(2); } else { self.update(dt, &Input { action: true, ..held }); }
        let ok = self.act == Act::Sleep; let from = self.pos; let (mut far, mut t) = (0f32, 0.);
        while self.act == Act::Sleep && t < 8. { let d = self.pos - from; far = far.max(sqrt(d.x * d.x + d.z * d.z)); self.update(dt, &held); t += dt; }
        let q = self.pos; for _ in 0..30 { self.update(dt, &held); } let d = self.pos - q; (ok, far, t, sqrt(d.x * d.x + d.z * d.z))
    }
    pub fn duel_answer(&self) -> Option<u8> { if self.act == Act::Duel && self.act_t >= self.duel_turn() { Some(self.fun.duel[self.learn_i]) } else { None } }
    pub fn fun_state(&self) -> (u8, u8, [u8; 2], bool) { (self.fun.cheered, self.bells, self.fun.best, self.lit) }
}
/// Morning wishes, and how many times to do each. Their order matches the calls to `wish`.
const WISHES: [(&str, u8); 8] = [("cheer up 2 Mopes", 2), ("a triple bounce", 1), ("finish a race", 1), ("ring 5 golden bells", 5), ("eat berries twice", 2), ("play a stone's song", 1), ("send up a sky rocket", 1), ("give 10 bells at a sign", 1)];
/// Which of the eight note colours each of the five notes wears.
pub const TONE: [usize; 5] = [0, 2, 3, 5, 7];
