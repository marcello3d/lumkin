//! What there is to find on the roads between the lands: a signpost and one large oddity in each country, and a small one on every road.
//! Where each stands is worked out from the roads in `lay.rs` (`SIGHTS`); every word is in `story/story.json`, under between.NAME.
//! Two of them are lessons. The boulder on the Warm Mile and the three crystals of the Chime Barrows ask, small and safely, for just what the gates of the Dunes and of Shard Hollow will ask for a minute later.
use super::*;
use crate::lay::{country, HARP, SIGHTS};
use crate::story::said::between::{AGAIN, BIG, KNOCK, POST, SMALL};

/// Sights 0 to 6 are the signposts, by land; 7 to 13 the large ones; 14 to 27 the small ones.
const BIG0: usize = 7; const SMALL0: usize = 14;
const HEATH: usize = BIG0 + CRAG - 1; const PUDDLE: usize = BIG0 + GLASS - 1; const DOOR: usize = BIG0 + WOOD - 1; const ROCK: usize = BIG0 + DUNES - 1; const MOTHS: usize = BIG0 + THISTLE - 1; const SNORER: usize = BIG0 + FEN - 1; const TRIO: usize = BIG0 + SHARD - 1;
/// What each small sight is: 0 a snail that shows the wind, 1 a milestone, 2 a table laid for two, 3 a sleeping stone face, 4 an echo pot, 5 a boot, 6 a beehive.
const WHAT: [u8; 14] = [0, 1, 2, 3, 4, 5, 6, 1, 6, 3, 5, 0, 4, 2];
/// The notes of the three crystals.
const TRIO_N: [usize; 3] = [0, 2, 4];
const UP: V3 = v3(0., 1., 0.);
pub const BOULDER: V3 = SIGHTS[ROCK];
/// The second bush of boom-nuts, a few steps from the boulder.
pub const NUTS2: V3 = v3(BOULDER.x + 4.2, 0., BOULDER.z + 1.6);

pub struct Between {
    /// Which sights have been found, a bit each. This much is saved.
    pub found: u32,
    /** Knocks on the door so far. */ knock: u8, /** Crystals that ring, a bit each. */ rung: u8, /** Seconds since something moved here. */ t: f32, /** Seconds until the moths dare to come back. */ shy: f32, /** Whether the harp has been passed and may play again. */ harp: bool,
}
impl Between { pub const fn new() -> Between { Between { found: 0, knock: 0, rung: 0, t: 99., shy: 0., harp: true } } }
/// A hair nearer to the eye than it is, so that the ground it lies on never shows through.
fn lift(v: Sv) -> Sv { Sv { w: (v.w * if MONO { 1.12 } else { 1.035 }).min(65000.), ..v } }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// Where crystal `i` of the three stands.
fn trio(i: usize) -> V3 { let a = 0.6 + i as f32 * (TAU / 3.); SIGHTS[TRIO] + v3(1.5 * cos(a), 0., 1.5 * sin(a)) }
/// Push a walker out of whatever is solid.
pub fn collide(p: &mut V3) {
    let mut push = |c: V3, r: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
    for (k, c) in SIGHTS.iter().enumerate() { match k { 0..=6 => push(*c, 0.3), HEATH | PUDDLE => {} DOOR => push(*c, 0.6), ROCK => push(*c, 1.15), MOTHS => push(*c, 0.5), SNORER => push(*c, 1.25), TRIO => for i in 0..3 { push(trio(i), 0.35); }, _ => push(*c, [0.25, 0.4, 0.55, 0.6, 0.5, 0.6, 0.5][WHAT[k - SMALL0] as usize]) } }
}
impl Game {
    pub fn found(&self, k: usize) -> bool { self.between.found >> k & 1 == 1 }
    /// The sight that E would use here.
    pub(super) fn sight_near(&self) -> Option<u8> {
        if self.pos.x * self.pos.x + self.pos.z * self.pos.z < 24. * 24. || !self.grounded { return None; }
        SIGHTS.iter().enumerate().find(|(k, c)| *k != MOTHS && *k != HEATH && !(self.mount && *k > 6) && flat(self.pos, **c) < if *k < 7 { 1.9 } else if *k < SMALL0 { 2.5 } else { 1.7 }).map(|(k, _)| k as u8)
    }
    fn calls_gale(&self, k: usize) -> bool { k < 7 && self.found(k) && self.can(GALE) && !self.mount && flat(self.steed, self.pos) > 14. }
    pub(super) fn sight_hint(&self, k: usize) -> &'static str {
        match k { 0..=6 => if self.calls_gale(k) { "E: call Gale" } else { "E: read the signpost" }, PUDDLE => "E: look into the puddle", DOOR => "E: knock", ROCK => if self.found(ROCK) { "E: look inside" } else { "E: look at the cracks" }, SNORER => "E: sit on the hill", TRIO => "E: look at the crystals", _ => ["E: look at the snail", "E: read the milestone", "E: look at the table", "E: look at the face", "E: hum into the pot", "E: look into the boot", "E: read the note"][WHAT[k - SMALL0] as usize] }
    }
    /// Something is found for the first time: a few bells, and a cheer.
    fn find(&mut self, k: usize) {
        if self.found(k) { return; } self.between.found |= 1 << k; self.earn(if k < 7 { 2 } else if k < SMALL0 { 8 } else { 3 }); self.dirty = true; self.happy = 1.5; let c = SIGHTS[k]; let q = v3(c.x, self.world.floor(c.x, c.z) + 1., c.z); self.burst(q, 14, rgb(0xffe08a), 1.8);
        for (i, n) in [0usize, 2, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 0.5 + 0.2 * i as f32, 0.2); }
    }
    #[cfg_attr(target_arch = "xtensa", optimize(size))] pub(super) fn sight_act(&mut self, k: usize) {
        let c = SIGHTS[k]; self.yaw = atan2(c.x - self.pos.x, c.z - self.pos.z); let was = self.found(k); let b = k.wrapping_sub(BIG0); self.between.t = 0.;
        match k {
            0..=6 => if self.calls_gale(k) { self.gale_comes(); } else { self.speak(Who::Tale, POST[k]); self.find(k); },
            DOOR => { let n = self.between.knock as usize; for i in 0..=n.min(2) { self.synth.play(Tone::Blip, 210. - 24. * i as f32, -60., 0.09 + 0.12 * i as f32, 0.3); } self.speak(Who::Tale, if was { AGAIN[b] } else { KNOCK[n.min(2)] }); if n >= 2 { self.find(k); } else { self.between.knock += 1; } }
            ROCK if !was => { self.speak(Who::Tale, BIG[b]); if self.can(BOOM) { self.then("Boom-nuts grow right beside it!"); } else { self.then("Mr Moss knows how to go BOOM"); } }
            ROCK => self.speak(Who::Tale, AGAIN[b]),
            TRIO => self.speak(Who::Tale, if was { AGAIN[b] } else { BIG[b] }),
            SNORER => { self.speak(Who::Tale, if was { AGAIN[b] } else { BIG[b] }); self.find(k); let d = self.pos - c; let d = v3(d.x, 0., d.z).norm(); self.vel = d * 3.4 + UP * 5.2; self.grounded = false; self.synth.play(Tone::Whale, 92., 26., 1., 0.3); }
            PUDDLE => { self.speak(Who::Tale, if was { AGAIN[b] } else { BIG[b] }); self.find(k); self.ripple(v3(c.x, self.world.floor(c.x, c.z) + 0.05, c.z)); }
            _ => { let w = WHAT[(k - SMALL0).min(13)]; if w == 4 { for (i, n) in [1usize, 3].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n] * 0.5, 0., 0.8 + 0.5 * i as f32, 0.25); } } self.speak(Who::Tale, SMALL[k - SMALL0]); self.find(k); }
        }
    }
    /// Called from a signpost, Gale trots up from behind the pet, wherever she was grazing.
    fn gale_comes(&mut self) {
        let p = self.pos; for i in 0..12 { let a = self.cam_yaw + PI + 0.5 * ((i + 1) / 2) as f32 * if i & 1 == 0 { 1. } else { -1. }; let q = v3(p.x + 8. * sin(a), 0., p.z + 8. * cos(a)); let Some(y) = self.world.ground(q.x, q.z) else { continue }; let o = self.world.inward(q, 1.6);
            if wet(q.x, q.z, 0.9) || abs(y - p.y) > 2.5 || o.dot(o) > 0.1 { continue; } self.steed = v3(q.x, y, q.z); self.steed_to = v3(p.x + 2.2 * sin(a), 0., p.z + 2.2 * cos(a)); self.steed_yaw = atan2(p.x - q.x, p.z - q.z); break; }
        self.synth.play(Tone::Blip, 900., -700., 0.5, 0.2); self.synth.play(Tone::Blip, 700., -500., 0.7, 0.12); self.tell("Here she comes, at a trot!");
    }
    /// A note played beside the crystals. True if one of them took it.
    pub(super) fn sight_note(&mut self, n: usize) -> bool {
        if flat(self.pos, SIGHTS[TRIO]) > 4. { return false; } let Some(i) = TRIO_N.iter().position(|q| *q == n) else { return false }; self.between.t = 0.; self.between.rung |= 1 << i; let c = trio(i); let q = v3(c.x, self.world.floor(c.x, c.z) + 0.9, c.z); self.burst(q, 10, NOTE_COL[TONE[n]], 1.4); self.synth.play(Tone::Chime, SCALE[n], 0., 1.4, 0.3);
        if self.between.rung == 7 && !self.found(TRIO) { self.find(TRIO); self.speak(Who::Tale, AGAIN[SHARD - 1]); } true
    }
    /// A boom at `at`: did it crack the boulder?
    pub(super) fn sight_boom(&mut self, at: V3) -> bool { if self.found(ROCK) || flat(at, BOULDER) > path::BLAST { return false; } self.between.t = 0.; self.find(ROCK); self.speak_then(Who::Tale, AGAIN[DUNES - 1]); true }
    pub(super) fn sights_step(&mut self, dt: f32) {
        let b = &mut self.between; b.t = (b.t + dt).min(99.); b.shy = (b.shy - dt).max(0.); if self.room > 0 || self.act != Act::Free { return; }
        let d = flat(self.pos, SIGHTS[TRIO]); if d > 14. && b.rung != 0 { b.rung = 0; }
        // The harp is played by whoever goes by, one string after the other.
        let d = flat(self.pos, SIGHTS[HEATH]); if d > 9. { b.harp = true; }
        if d < 3.2 && b.harp && self.speed > 0.5 { b.harp = false; b.t = 0.; let q = if self.mount { 0.6 } else { 1. }; for i in 0..5 { self.synth.play(Tone::Chime, SCALE[i], 0., (0.5 + 0.22 * i as f32) * q, 0.16); } if !self.found(HEATH) { self.find(HEATH); self.speak(Who::Tale, BIG[HEATH - BIG0]); } }
        let d = flat(self.pos, SIGHTS[MOTHS]); if d < 5. && self.between.shy <= 0. {
            if self.path.soft && d < 2.2 { if !self.found(MOTHS) { self.find(MOTHS); self.speak(Who::Tale, BIG[MOTHS - BIG0]); } }
            else if !self.path.soft && (self.mount || self.speed > 0.4 || !self.grounded) && d < 4. { self.between.shy = 9.; self.between.t = 0.; if !self.found(MOTHS) { self.tell(if self.can(SOFT) { "Up they go! Hold E and tiptoe" } else { "Up they go! Softer feet, next time" }); } }
        }
    }
    /// Is a Mope unwelcome here? By the signposts there is peace.
    pub(super) fn quiet_spot(&self) -> bool { SIGHTS[..7].iter().any(|c| flat(self.pos, *c) < 15.) }
    /// Where the arrow points on the way to somewhere far off: along the road, a little ahead.
    #[cfg_attr(target_arch = "xtensa", optimize(size))] pub(super) fn by_road(&self, to: V3) -> V3 {
        let p = self.pos; if self.room > 0 || self.fun.run > 0 || flat(p, to) < 20. { return to; } let r = |c: V3| sqrt(c.x * c.x + c.z * c.z); let home = |c: V3| r(c) < 27.; let inside = |c: V3| (1..LANDS).find(|k| flat(c, REGIONS[*k].at) < REGIONS[*k].r + 2.5);
        let (k, out) = match (inside(p), inside(to)) { (None, Some(k)) if home(p) || country(p.x, p.z) == k => (k, true), (None, None) if home(to) && !home(p) => (country(p.x, p.z), false), _ => return to };
        if r(p) < 20.5 && out { let (x, z) = crate::lay::ROADS[k][0]; return v3(x, 0., z); }
        let road = crate::lay::ROADS[k]; let (mut best, mut at) = (1e9f32, (0usize, 0f32)); for i in 0..road.len() - 1 { let (a, b) = (road[i], road[i + 1]); let (dx, dz) = (b.0 - a.0, b.1 - a.1); let t = clamp(((p.x - a.0) * dx + (p.z - a.1) * dz) * recip(dx * dx + dz * dz), 0., 1.); let (x, z) = (a.0 + dx * t - p.x, a.1 + dz * t - p.z); let d = x * x + z * z; if d < best { best = d; at = (i, t); } }
        // Over the meadows or in the air one has left the road for good reasons.
        if best > 18. * 18. { return to; }
        let mut left = 9f32; let (mut i, mut t) = at; loop { let (a, b) = (road[i], road[i + 1]); let l = sqrt((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)); let more = if out { 1. - t } else { t } * l; if left <= more { let t = t + if out { left } else { -left } * recip(l); return v3(lerp(a.0, b.0, t), 0., lerp(a.1, b.1, t)); }
            left -= more; if out { if i + 2 >= road.len() { return to; } i += 1; t = 0.; } else { if i == 0 { return to; } i -= 1; t = 1.; } }
    }

    // ---- drawing ----
    #[cfg_attr(target_arch = "xtensa", optimize(size))] #[inline(never)] pub(super) fn draw_sights(&self, g: &mut Gfx, night: f32) {
        if g.eye.x * g.eye.x + g.eye.z * g.eye.z < 9. { return; }
        for (k, c) in SIGHTS.iter().enumerate() {
            let d = flat(*c, g.eye); let see = if k < SMALL0 { 46. } else { 34. }; if d > see || MONO && d > 42. || !g.sees(v3(c.x, self.world.floor(c.x, c.z) + 0.8, c.z), 2.6) { continue; }
            let y = self.world.seat(g, v3(c.x, self.world.floor(c.x, c.z), c.z)); let p = v3(c.x, y, c.z); let near = d < 14.; let t = self.t; let id = 200 + k as u32; let far = !near as u32;
            // Things face the road. (The strings of the harp are too thin for the Playdate's films, and so are drawn afresh.)
            let (rx, rz) = crate::lay::to_road(k); let m = M::trans(p).ry(atan2(rx, rz));
            if k < 7 { show(g, id, far, 200, &m, &mut |g| post(g, &m, rgb(REGIONS[k + 1].ink), near)); continue; }
            if MONO && k == HEATH { strings(g, &m, self.between.t, near); }
            match k {
                HEATH => show(g, id, far, if near { 6 } else { 60 }, &m, &mut |g| { harp(g, &m, near); if !MONO { strings(g, &m, self.between.t, near); } }),
                PUDDLE => { /* It lies along the slope, so that no edge of it sinks into the hill. */ let h = |x: f32, z: f32| self.world.floor(c.x + x, c.z + z); let (sx, sz) = ((h(1.2, 0.) - h(-1.2, 0.)) * (1. / 2.4), (h(0., 1.) - h(0., -1.)) * 0.5); let n = if near { 14 } else { 8 }; let ink = rgb(if MONO { 0x04040c } else { 0x141a44 }); let rim = |i: usize, k: f32| { let a = (i % n) as f32 * TAU / n as f32; let (x, z) = (1.5 * k * cos(a), 1.2 * k * sin(a)); let q = p + v3(x, 0.07 + sx * x + sz * z, z); lift(g.project(q, g.fog(q, ink * (0.8 + 0.5 * k)))) }; let mid = p + UP * 0.07; let mid = lift(g.project(mid, g.fog(mid, ink))); let ring: [Sv; 14] = core::array::from_fn(|i| rim(i, 1.)); for i in 0..n { g.tri::<OPAQUE>(mid, ring[i], ring[(i + 1) % n], false); g.tri::<OPAQUE>(mid, ring[(i + 1) % n], ring[i], false); } for i in 0..if near { 9u32 } else { 4 } { let (a, r) = (hash(i + 5100) * TAU, 1.05 * sqrt(hash(i + 5120))); if sin(t * 1.7 + i as f32 * 2.4) > -0.6 { g.dot(p + v3(1.2 * r * cos(a), 0.09, 0.95 * r * sin(a)), 1, rgb(0xfff4c8)); } } }
                DOOR => show(g, id, far, 100, &m, &mut |g| door(g, &m, near)),
                ROCK => { let open = self.found(ROCK); show(g, id, far | (open as u32) << 1, 100, &m, &mut |g| boulder(g, &m, open, near)); }
                MOTHS => { show(g, id, far, 200, &m, &mut |g| { cone(g, &m.at(v3(0., -0.1, 0.)), 0.5, 0.42, 0.62, if near { 8 } else { 5 }, rgb(0x7a6248), 0.); cone(g, &m.at(v3(0., 0.5, 0.)), 0.42, 0.42, 0.04, if near { 8 } else { 5 }, rgb(0xc8ac7c), 0.); }); self.moths(g, p); }
                SNORER => { let breath = 0.5 + 0.5 * sin(t * 1.3); let s = v3(1.35 + 0.05 * breath, 0.95 + 0.13 * breath, 1.2); show(g, id, far, if near { 5 } else { 30 }, &m, &mut |g| { foliage(g, &m, s, self.world.tint(&TURF, 0, c.x, c.z), if near { 10 } else { 7 }, if near { 6 } else { 4 }, 5200); if near { for x in [-0.34f32, 0.34] { ell(g, &m.at(v3(x, 0.52, 1.02)), v3(0.17, 0.03, 0.05), rgb(0x2c3a20), 5, 2, 0.); } ell(g, &m.at(v3(0., 0.34, 1.16)), v3(0.13, 0.1, 0.1), rgb(0x86a058), 5, 3, 0.); cone(g, &m.at(v3(0.2, 0.9 + 0.12 * breath, 0.)).rz(-0.3), 0.02, 0.02, 0.34, 3, rgb(0x4c7a38), 0.); ell(g, &m.at(v3(0.31, 1.26 + 0.12 * breath, 0.)), v3(0.1, 0.05, 0.1), rgb(0xf4e8f0), 5, 3, 0.2); } });
                    if near { let u = t * 0.207; let u = u - floor(u); if u < 0.7 { g.dot(p + v3(0.5 + 0.5 * u, 1.3 + 1.2 * u, 0.4), if u > 0.35 { 2 } else { 1 }, rgb(0xe8f0ff)); } } }
                TRIO => for i in 0..3 { let c = trio(i); let q = v3(c.x, self.world.floor(c.x, c.z), c.z); let on = self.between.rung >> i & 1 == 1 || self.found(TRIO); let ink = NOTE_COL[TONE[TRIO_N[i]]]; let m = M::trans(q - UP * 0.1).rz(0.12 * (i as f32 - 1.)); show(g, 232 + i as u32, far | (on as u32) << 1, 60, &m, &mut |g| { let n = if near { 6 } else { 4 }; let glow = if on { 0.6 } else { 0.15 + 0.2 * night }; cone(g, &m, 0.17, 0.25, 0.55, n, ink * 0.8, glow); cone(g, &m.at(UP * 0.55), 0.25, 0.02, 0.36, n, ink.lerp(rgb(0xffffff), 0.3), glow); });
                    if d < 12. { rings::note_tile(g, q + UP * (1.35 + 0.04 * sin(t * 2. + i as f32)), TRIO_N[i], clamp((12. - d) * 0.3, 0., 1.), on as u8 as f32, 30.); } },
                _ => { let w = WHAT[k - SMALL0]; let awake = w == 3 && flat(self.pos, *c) < 5. && (self.path.soft || self.speed < 0.2); let wind = 0.5 * sin(t * 0.7 + k as f32) + 0.12 * sin(t * 2.9); show(g, id, far | (awake as u32) << 1, if w == 0 && near { 6 } else { 200 }, &m, &mut |g| small(g, &m, w, awake, wind, near)); }
            }
        }
    }
    /// Seven white moths: on the stump, up in the air, or along the ears of somebody who came on tiptoe.
    fn moths(&self, g: &mut Gfx, p: V3) {
        let up = smooth(0., 1.2, 9. - self.between.shy) * smooth(0., 2., self.between.shy); let near = flat(self.pos, SIGHTS[MOTHS]); let sit = self.path.soft && near < 2.4 && self.between.shy <= 0.;
        for i in 0..7u32 { let f = i as f32; let a = f * 0.9 + self.t * (0.5 + 1.6 * up); let rest = if sit && i < 4 { self.pos + UP * (1.15 * stage_scale(self.stage)) + v3(0.24 * cos(f * 1.6), 0.05 * f, 0.24 * sin(f * 1.6)) } else { p + v3(0.34 * cos(f * 0.9), 0.6, 0.34 * sin(f * 0.9)) }; let air = p + v3(1.7 * cos(a), 1.7 + 0.5 * sin(self.t * 3. + f * 2.), 1.7 * sin(a)); let q = rest.lerp(air, up);
            let flap = 0.03 + 0.09 * abs(sin(self.t * (2. + 16. * up) + f)); let s = g.project(q, V3::default()); if s.w <= 0. { continue; } let c = rgb(0xf8f4e8); let (l, r, b) = (g.project(q - g.rt * 0.11 + UP * flap, c), g.project(q + g.rt * 0.11 + UP * flap, c), g.project(q - UP * 0.03, c * 0.85)); let e = g.project(q + UP * 0.02, c); g.tri::<OPAQUE>(e, l, b, false); g.tri::<OPAQUE>(e, b, r, false); }
    }
    /// Found signposts on the map of everything.
    pub(super) fn sight_marks(&self, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32)) { for (k, c) in SIGHTS.iter().enumerate() { if self.found(k) { let (x, y) = at(c.x, c.z); if x < 137 { g.rect(x, y, if k < SMALL0 { 2 } else { 1 }, if k < SMALL0 { 2 } else { 1 }, if k < 7 { rgb(REGIONS[k + 1].ink) } else { rgb(0xffe08a) }); } } } }

    // ---- test hooks ----
    pub fn sights_found(&self) -> u32 { self.between.found }
    pub fn setup_found(&mut self, f: u32) { self.between = Between { found: f, ..Between::new() }; }
    pub fn road_to(&self, to: V3) -> V3 { self.by_road(to) }
    /// Walks up to sight `k` and does what it takes to find it; says whether that worked, and was paid for once and only once.
    pub fn try_sight(&mut self, k: usize) -> bool {
        self.setup(3, 31, 0, 0.3, 3., 3.); self.setup_path(0x7ff, 0xfe, 0xfe); self.between = Between::new(); self.bells = 0; self.mount = false; let c = SIGHTS[k]; let (x, z) = crate::lay::to_road(k); let near = if k == ROCK { 7. } else { 5. }; self.pos = c + v3(x * near, 0., z * near); self.pos.y = self.world.floor(self.pos.x, self.pos.z); self.update(1. / 30., &Input::default());
        let paid = |g: &Game| (g.found(k), g.bells);
        match k {
            HEATH => { self.walk_to(c, 1., 12.); }
            MOTHS => { for _ in 0..240 { let mut i = self.steer(c.x, c.z); i.action = true; self.update(1. / 30., &i); } self.update(1. / 30., &Input::default()); }
            ROCK => { self.walk_to(NUTS2, 1.3, 12.); self.press_e(); if self.path.nut != 1 { return false; } let d = (NUTS2 - c).norm(); self.walk_to(c + d * 3.2, 0.4, 12.); self.press_e(); for _ in 0..150 { let i = self.steer(c.x + d.x * 14., c.z + d.z * 14.); self.update(1. / 30., &i); } }
            TRIO => { self.walk_to(c + v3(x, 0., z) * 2.2, 0.5, 12.); for n in TRIO_N { self.press_note(n); } }
            _ => { for _ in 0..3 { self.walk_to(c, if k < 7 { 1.6 } else if k < SMALL0 { 2. } else { 1.4 }, 12.); if self.sight_near() != Some(k as u8) { return false; } self.press_e(); self.rest(1.2); if k != DOOR { break; } } }
        }
        let first = paid(self); if k > 6 && k != HEATH && k != MOTHS && k != ROCK { self.walk_to(c, 1.4, 12.); self.press_e(); self.rest(1.); } let b = self.save(); let (had, bells) = (self.between.found, self.bells); self.between = Between::new(); self.load(&b); first.0 && first.1 > 0 && first.1 < 20 && bells == first.1 && self.between.found == had
    }
}
const TURF: [[V3; 2]; 4] = [[rgb(0x6c9a48), rgb(0x7cac54)], [rgb(0x5a8a40), rgb(0x6c9c4a)], [rgb(0x9a8246), rgb(0xa8904e)], [rgb(0xd4dee4), rgb(0xdfe7ec)]];
const WOODEN: V3 = rgb(0x8a6640); const GREY: V3 = rgb(0x9a968e);
/// A post with one arm, painted at its tip in the land's own colour, and a little roof against the rain.
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn post(g: &mut Gfx, m: &M, ink: V3, near: bool) {
    cone(g, &m.at(v3(0., -0.15, 0.)), 0.075, 0.06, 1.75, if near { 5 } else { 3 }, WOODEN * 0.8, 0.);
    cone(g, &square(&m.at(v3(0.18, 1.02, 0.)), 0.52, 0.045), 1., 1., 0.32, 4, rgb(0xd8c094), 0.12); cone(g, &square(&m.at(v3(0.78, 1.06, 0.)), 0.1, 0.05), 1., 1., 0.24, 4, ink, 0.3);
    if near { cone(g, &square(&m.at(v3(0., 1.52, 0.)), 0.26, 0.2), 1., 0.1, 0.2, 4, rgb(0x8c4c3c), 0.); for (x, y, w) in [(0.1f32, 1.23f32, 0.3f32), (0.05, 1.12, 0.24)] { cone(g, &square(&m.at(v3(x, y, 0.)), w, 0.052), 1., 1., 0.03, 4, rgb(0x5c4630), 0.); } }
}
/// Three posts with strings between them, which swing after somebody has gone by.
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn harp(g: &mut Gfx, m: &M, near: bool) {
    for x in [-HARP, 0., HARP] { cone(g, &m.at(v3(x, -0.15, 0.)), 0.08, 0.06, 1.5, if near { 5 } else { 3 }, WOODEN * 0.75, 0.); }
}
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn strings(g: &mut Gfx, m: &M, t: f32, near: bool) {
    for i in 0..if near && !MONO { 5 } else { 2 } { let y = if MONO { 0.45 + 0.6 * i as f32 } else { 0.3 + 0.22 * i as f32 }; let s = if t < 2. { 0.07 * sin(t * (22. + 4. * i as f32)) * (1. - t * 0.5) } else { 0. }; for (a, b) in [(-HARP, 0.), (0., HARP)] { let mid = m.pt(v3((a + b) * 0.5, y + s, 0.)); /* Dark on the Playdate, where a pale string is lost against a pale hill. */ let (c, w, k) = if MONO { (rgb(0x181410), 0.02, 1.0) } else { (rgb(0xf4e2a8), 0.02, 1.1) }; crate::bush::strand(g, m.pt(v3(a, y, 0.)), mid, w, k, c); crate::bush::strand(g, mid, m.pt(v3(b, y, 0.)), w, k, c); } }
}
/// A green door in its frame, and nothing on either side of it.
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn door(g: &mut Gfx, m: &M, near: bool) {
    for x in [-0.56f32, 0.56] { cone(g, &square(&m.at(v3(x, -0.15, 0.)), 0.1, 0.12), 1., 1., 2.05, 4, rgb(0xe4dcc8), 0.); } cone(g, &square(&m.at(v3(0., 1.88, 0.)), 0.72, 0.15), 1., 1., 0.16, 4, rgb(0xe4dcc8), 0.); cone(g, &square(&m.at(v3(0., 0., 0.)), 0.48, 0.05), 1., 1., 1.88, 4, rgb(0x3f8464), 0.05);
    if near { for z in [-0.06f32, 0.06] { ell(g, &m.at(v3(0.34, 0.92, z)), v3(0.06, 0.06, 0.05), rgb(0xf0c458), 5, 3, 0.3); ell(g, &m.at(v3(0., 1.36, z)), v3(0.11, 0.13, 0.03), rgb(0xf0c458), 6, 3, 0.2); } cone(g, &square(&m.at(v3(0., -0.06, 0.34)), 0.46, 0.26), 1., 1., 0.1, 4, rgb(0xb07a4c), 0.); }
}
/// A boulder with dark cracks; or its two halves, with a snail between them.
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn boulder(g: &mut Gfx, m: &M, open: bool, near: bool) {
    let (n, k) = if near { (9, 6) } else { (6, 4) }; let c = rgb(0xb49470);
    if open { for s in [-1.0f32, 1.] { rough(g, &m.at(v3(s * 0.95, 0.25, 0.)).rz(s * -0.5), v3(0.5, 0.95, 0.95), c, n, k, 0.12, 5300 + (s > 0.) as u32, crate::tex::STONE); } if near { ell(g, &m.at(v3(0., 0.14, 0.2)), v3(0.13, 0.06, 0.24), rgb(0xe8d0a0), 6, 3, 0.1); ell(g, &m.at(v3(0., 0.27, 0.12)), v3(0.08, 0.15, 0.16), rgb(0xd07a5a), 6, 4, 0.1); } return; }
    rough(g, &m.at(v3(0., 0.45, 0.)), v3(1.12, 1.05, 1.02), c, n, k, 0.12, 5300, crate::tex::STONE);
    let dark = rgb(0x3a2a20); let w = if near { 0.08 } else { 0.12 }; for (a, b) in [((0.1f32, 1.48f32, 0.35f32), (-0.18f32, 1.05f32, 0.98f32)), ((-0.18, 1.05, 0.98), (0.16, 0.72, 1.16)), ((0.16, 0.72, 1.16), (-0.1, 0.2, 1.16)), ((0.16, 0.72, 1.16), (0.62, 0.5, 0.98))] { crate::bush::strand(g, m.pt(v3(a.0, a.1, a.2)), m.pt(v3(b.0, b.1, b.2)), w, 1., dark); }
}
#[cfg_attr(target_arch = "xtensa", optimize(size))] fn small(g: &mut Gfx, m: &M, what: u8, awake: bool, wind: f32, near: bool) {
    let n = if near { 7 } else { 5 };
    match what {
        0 => { cone(g, &m.at(v3(0., -0.15, 0.)), 0.05, 0.04, 1.7, 3, WOODEN * 0.7, 0.); let q = m.at(v3(0., 1.55, 0.)).ry(wind); ell(g, &q.at(v3(0., 0.08, 0.05)), v3(0.07, 0.06, 0.34), rgb(0x9fb4bc), n, 3, 0.1); ell(g, &q.at(v3(0., 0.24, -0.06)), v3(0.07, 0.2, 0.2), rgb(0xc88858), n, 4, 0.12); if near { for x in [-0.03f32, 0.03] { cone(g, &q.at(v3(x, 0.12, 0.34)).rx(0.4), 0.015, 0.015, 0.16, 3, rgb(0x9fb4bc), 0.1); } } }
        1 => { rough(g, &m.at(v3(0., 0.3, 0.)), v3(0.3, 0.58, 0.18), GREY, n, 4, 0.05, 5400, crate::tex::STONE); if near { for (y, w) in [(0.62f32, 0.13f32), (0.5, 0.17), (0.38, 0.1)] { cone(g, &square(&m.at(v3(0., y, 0.17)), w, 0.03), 1., 1., 0.035, 4, rgb(0x4c4844), 0.); } } }
        2 => { cone(g, &m.at(v3(0., -0.1, 0.)), 0.07, 0.05, 0.5, 4, WOODEN * 0.8, 0.); cone(g, &m.at(v3(0., 0.4, 0.)), 0.42, 0.42, 0.05, n + 1, rgb(0xf0e6d0), 0.1); for x in [-0.55f32, 0.55] { cone(g, &m.at(v3(x, -0.1, 0.)), 0.14, 0.16, 0.36, 5, rgb(0xb85a4a), 0.); } if near { for x in [-0.22f32, 0.22] { cone(g, &m.at(v3(x, 0.455, 0.)), 0.12, 0.13, 0.015, 7, rgb(0x8fb4d8), 0.2); ell(g, &m.at(v3(x, 0.52, 0.)), v3(0.05, 0.05, 0.05), rgb(0xe8263c), 5, 3, 0.35); } } }
        3 => { rough(g, &m.at(v3(0., 0.35, 0.)), v3(0.52, 0.72, 0.42), GREY, n + 1, 5, 0.07, 5420, crate::tex::STONE); if near { for (k, x) in [-0.2f32, 0.2].into_iter().enumerate() { let open = awake && k == 0; ell(g, &m.at(v3(x, 0.52, 0.36)), v3(0.1, if open { 0.09 } else { 0.02 }, 0.06), if open { rgb(0xf8f0d8) } else { rgb(0x4c4844) }, 6, 3, if open { 0.4 } else { 0. }); if open { ell(g, &m.at(v3(x, 0.52, 0.41)), v3(0.04, 0.05, 0.03), rgb(0x2a2420), 5, 3, 0.); } ell(g, &m.at(v3(x, 0.68, 0.34)), v3(0.14, 0.04, 0.07), rgb(0x6c8c4a), 5, 3, 0.); } ell(g, &m.at(v3(0., 0.34, 0.41)), v3(0.08, 0.13, 0.09), GREY * 0.95, 5, 3, 0.); ell(g, &m.at(v3(0., 0.1, 0.4)), v3(0.15, 0.025, 0.05), rgb(0x4c4844), 5, 2, 0.); } }
        4 => { let c = rgb(0xb8683c); cone(g, &m.at(v3(0., -0.05, 0.)), 0.26, 0.46, 0.5, n + 1, c, 0.); cone(g, &m.at(v3(0., 0.45, 0.)), 0.46, 0.27, 0.42, n + 1, c * 1.05, 0.); cone(g, &m.at(v3(0., 0.87, 0.)), 0.34, 0.36, 0.09, n + 1, c * 1.2, 0.); if near { cone(g, &m.at(v3(0., 0.94, 0.)), 0.25, 0.25, 0.025, n, rgb(0x1c1410), 0.); cone(g, &m.at(v3(0., 0.42, 0.)), 0.468, 0.468, 0.07, n + 1, rgb(0xf0d8a0), 0.1); } }
        5 => { let c = rgb(0x6c5038); cone(g, &m.at(v3(0., 0., -0.12)), 0.32, 0.36, 0.95, n, c, 0.); ell(g, &m.at(v3(0., 0.16, 0.3)), v3(0.3, 0.26, 0.5), c, n, 4, 0.); cone(g, &square(&m.at(v3(0., -0.1, 0.14)), 0.32, 0.62), 1., 1., 0.13, 4, c * 0.55, 0.); if near { cone(g, &m.at(v3(0., 0.94, -0.12)), 0.3, 0.3, 0.02, n, rgb(0x7fb4d0), 0.2); for i in 0..3 { cone(g, &square(&m.at(v3(0., 0.42 + 0.16 * i as f32, 0.21)), 0.16, 0.03), 1., 1., 0.035, 4, rgb(0xe8d8b0), 0.1); } } }
        _ => { let c = rgb(0xe0b454); for i in 0..4 { let f = i as f32; cone(g, &m.at(v3(0., 0.12 + 0.2 * f, 0.)), 0.42 - 0.05 * f - 0.03 * f * f, 0.38 - 0.06 * f - 0.035 * f * f, 0.2, n + 1, c * if i & 1 == 0 { 1. } else { 0.86 }, 0.05); } cone(g, &m.at(v3(0., -0.1, 0.)), 0.46, 0.46, 0.22, n, WOODEN, 0.); if near { ell(g, &m.at(v3(0., 0.26, 0.4)), v3(0.09, 0.08, 0.04), rgb(0x2a1c10), 5, 3, 0.); cone(g, &square(&m.at(v3(0., 0.46, 0.32)), 0.13, 0.05), 1., 1., 0.05, 4, rgb(0xf4ecd8), 0.2); } }
    }
}
