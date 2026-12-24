//! What golden bells are good for: hats, wing colours and trails, cosy things for the house, sky rockets, and three
//! gifts for the whole isle that are paid for a few bells at a time. Nothing here is ever lost again, and nothing the story needs is sold here but food.
use super::*;
use crate::icons::{put, Icon, GOODS, PLAIN};
use crate::homes::{Cosy, MIRROR, PIECES};

/// The most bells a purse holds; the save keeps them in one byte.
pub const PURSE: u8 = 250;
/// Pip's second page: name, price and the colour of its picture.
pub const HATS: [(&str, u8, V3); 5] = [("Acorn cap", 12, rgb(0xa06a34)), ("Petal specs", 20, rgb(0xff8fb4)), ("Sleepy snail", 30, rgb(0xd8a868)), ("Rain cloud", 45, rgb(0xa8b8d8)), ("Firefly twigs", 60, rgb(0xd8f070))];
/// The third page: three wing colours, then two trails.
pub const WINGS: [(&str, u8, V3); 5] = [("Berry wings", 25, rgb(0xb048d8)), ("Mint wings", 35, rgb(0x4ce0a0)), ("Sunset wings", 45, rgb(0xff7048)), ("Star trail", 60, rgb(0xffe27a)), ("Bubble trail", 80, rgb(0x9fdcff))];
/// Something for everyone: where it stands, where its sign is, how many tens of bells it takes, and what is said about it.
pub struct Site { pub at: V3, pub sign: V3, pub steps: u8, pub name: &'static str, pub help: &'static str, pub tip: &'static str, pub done: &'static str }
pub const SITES: [Site; 3] = [
    Site { at: v3(6.5, 0., -6.5), sign: v3(5.7, 0., -4.6), steps: 15, name: "FOUNTAIN", help: "Spare bells? Build the fountain!", tip: "The isle needs a fountain! See map", done: "The fountain sings! Come and splash" },
    Site { at: v3(3.9, 0., -0.4), sign: v3(4.4, 0., -1.7), steps: 10, name: "LANTERN PATH", help: "Spare bells? Light the paths!", tip: "Dark paths need lanterns! See map", done: "Every path is lit! They ring too" },
    Site { at: v3(-2.6, 0., 17.0), sign: v3(-1.2, 0., 15.3), steps: 8, name: "BIG SWING", help: "Spare bells? Build the swing!", tip: "A swing with a view? See map", done: "The swing is ready! Hop on" },
];
/// One lantern for every ten bells, along the paths from home outwards.
pub const LANTERNS: [(f32, f32); 10] = [(3.9, -0.4), (5.5, -1.4), (7.6, -2.8), (8.9, -4.6), (1.6, 3.4), (1.1, 5.6), (0.8, 7.8), (8.6, -0.4), (10.3, -1.5), (12.0, -2.6)];
/// Pip's box of sky rockets.
pub const ROCKETS: V3 = v3(12.0, 0., -4.6);
pub const ROCKET_COST: u8 = 5;
/// How far out the fountain's rim keeps a walker.
pub const BASIN: f32 = 1.75;
/// The music box's own tune, two octaves of the five notes; 99 is a rest.
const TUNE: [u8; 18] = [4, 2, 5, 99, 4, 7, 6, 5, 3, 99, 2, 4, 3, 1, 2, 0, 99, 5];
const BEAT: f32 = 0.3;
/// Rockets go up where there is nothing but sky; the camera swings round to watch.
pub const SKYWARD: f32 = 1.3;
/// A rocket's clock runs down from here; it bursts at `BOOM`.
const FUSE: f32 = 3.2; const BOOM: f32 = 2.2;
/// Falling speeds that mark a particle as a twinkle or a bubble.
const TWINKLE: f32 = 0.6; const BUBBLE: f32 = -0.3;
const SEAT: f32 = 2.05;

/// The line under the five things of a page: walking away.
const LEAVE: u8 = 5;

pub struct Goods {
    /// Owned hats and wing things, one bit each, and what is worn: 0 is nothing.
    pub hats: u8, pub wings: u8, pub hat: u8, pub paint: u8, pub trail: u8,
    /// What is only being tried on in the shop, counted from 1 on the open page: free, never saved, and gone when she walks away.
    pub trying: u8,
    /// Who has already said something about the hat that is worn now, one bit each.
    pub seen: u16,
    pub cosy: Cosy, watered: bool, tune: f32,
    /// Rockets and signs have been tried, so from the next morning on they may be wished for.
    pub wishes: bool, tried: bool,
    /// Tens of bells already paid towards each of `SITES`.
    pub built: [u8; 3],
    /// Which page of the shop is open: 0 food, 1 hats, 2 wings; 3 is the mirror at home. `sel` is the chosen line, `LEAVE` the last.
    pub page: u8, pub sel: u8,
    pub tip_t: f32, tip_i: u8, rocket: f32, up: V3, kind: u8, swing: f32, ph: f32, chime: u8, jet: f32,
}
impl Goods {
    pub const fn new() -> Goods { Goods { hats: 0, wings: 0, hat: 0, paint: 0, trail: 0, trying: 0, seen: 0, cosy: Cosy { own: 0, plant: 0, lamp: 0, at: 0, t: 0. }, watered: false, wishes: false, tried: false, tune: 99., built: [0; 3], page: 0, sel: 0, tip_t: 40., tip_i: 4, rocket: 0., up: v3(0., 0., 0.), kind: 0, swing: 0., ph: 0., chime: 99, jet: 0. } }
    /// Everything bought lives in the 32 bytes behind the old 64, which are kept just as they always were:
    /// 64 layout (1); 65 hats owned, 66 wing things owned, 67 home pieces owned, one bit each; 68 hat, 69 wing colour and 70 trail worn; 71 plant size;
    /// 72 lamp colour; 73 bit 0 the plant has had its water today, bit 1 what bells can do is among the morning wishes; 74-76 tens of bells paid for
    /// fountain, lanterns and swing; 77-91 spare, zero; 92-95 a checksum of 64-91. An old save has no such checksum, and so simply nothing bought.
    pub(super) fn pack(&self, b: &mut [u8; SAVE_LEN]) {
        let c = &self.cosy; let o = [1, self.hats, self.wings, c.own, self.hat, self.paint, self.trail, c.plant, c.lamp, self.watered as u8 | (self.wishes as u8) << 1, self.built[0], self.built[1], self.built[2]];
        b[64..64 + o.len()].copy_from_slice(&o); let c = Game::sum(&b[64..92]); b[92..96].copy_from_slice(&c.to_le_bytes());
    }
    pub(super) fn unpack(&mut self, b: &[u8; SAVE_LEN]) {
        *self = Goods::new(); if b[92..96] != Game::sum(&b[64..92]).to_le_bytes() || b[64] != 1 { return; }
        self.hats = b[65] & 31; self.wings = b[66] & 31; self.cosy.own = b[67] & 63;
        // Nobody wears what they do not own.
        let worn = |own: u8, k: u8, from: u8, n: u8| if k > 0 && k <= n && own >> (from + k - 1) & 1 == 1 { k } else { 0 };
        self.hat = worn(self.hats, b[68], 0, 5); self.paint = worn(self.wings, b[69], 0, 3); self.trail = worn(self.wings, b[70], 3, 2);
        self.cosy.plant = if self.cosy.own >> 4 & 1 == 1 { b[71].clamp(1, 7) } else { 0 }; self.cosy.lamp = b[72] & 3; self.watered = b[73] & 1 == 1; self.wishes = b[73] & 2 != 0;
        for k in 0..3 { self.built[k] = b[74 + k].min(SITES[k].steps); }
    }
}
/// The next owned thing after `now` among `n` of them, or 0 for none.
fn next(own: u8, now: u8, n: u8) -> u8 { (now + 1..=n).find(|k| own >> (k - 1) & 1 == 1).unwrap_or(0) }

impl Game {
    /// Bells found or won; the purse holds only so many, and says so once when it is full.
    pub(super) fn earn(&mut self, n: u8) { let was = self.bells; self.bells = was.saturating_add(n).min(PURSE); if self.bells == PURSE && was < PURSE && self.quiet_after() { self.then("Your purse is full! Time for a treat"); } }
    pub(super) fn pay(&mut self, n: u8) -> bool {
        if self.bells < n { self.log.add(log::SHORT, 1); let k = n - self.bells; self.say_n("", k as u32, if k > 1 { " more bells to go! Look around" } else { " more bell to go! Look around" }); self.synth.play(Tone::Blip, 220., -150., 0.12, 0.2); return false; }
        self.bells -= n; self.dirty = true; true
    }
    pub(super) fn built(&self, k: usize) -> bool { self.goods.built[k] >= SITES[k].steps }
    pub(super) fn site_open(&self) -> Option<usize> { let k = self.days as usize; (0..3).map(|i| (i + k) % 3).find(|k| !self.built(*k)) }
    /// Every frame of play, indoors and out.
    pub(super) fn goods(&mut self, dt: f32) {
        // Only in a quiet moment on the old isle, with nothing in hand and no lesson going on.
        if self.goods.tip_t > 0. && self.room == 0 && self.act == Act::Free && self.quiet() && self.fun.run == 0 && self.fun.wish_t <= 0. && self.path.lesson == 0 && self.path.nut == 0 && self.wide.here == 0 && self.story_hint().is_none() { self.goods.tip_t -= dt; if self.goods.tip_t <= 0. { self.tip(); } }
        self.goods.cosy.t = (self.goods.cosy.t - dt).max(0.); self.goods.jet = (self.goods.jet - dt).max(0.);
        if self.trail_on() > 0 { self.trail(dt); }
        // The music box, a note at a time.
        let was = self.goods.tune; if was < TUNE.len() as f32 && self.room == 3 { self.goods.tune += dt * recip(BEAT); let n = floor(self.goods.tune) as usize;
            if n != floor(was) as usize && n < TUNE.len() && TUNE[n] < 10 { let k = TUNE[n] as usize; self.synth.play(Tone::Chime, SCALE[k % 5] * if k > 4 { 2. } else { 1. }, 0., 1.1, 0.22); let q = PIECES[2].at + v3(0., 1.05, 0.); let v = v3(self.rng.range(-0.3, 0.3), 0.8, 0.3); self.part(q, v, NOTE_COL[TONE[k % 5]], 1.1, 0.); } }
        if self.room > 0 { self.goods.rocket = 0.; return; }
        self.rocket(dt);
        // Lanterns ring softly as someone goes by.
        let n = self.goods.built[1] as usize; if n > 0 { let p = self.pos; let k = LANTERNS[..n].iter().position(|l| { let (dx, dz) = (p.x - l.0, p.z - l.1); dx * dx + dz * dz < 1.7 }).unwrap_or(99) as u8;
            if k != self.goods.chime { self.goods.chime = k; if k < 10 && self.act == Act::Free { let (x, z) = LANTERNS[k as usize]; let q = v3(x, self.world.floor(x, z) + 1.4, z); self.burst(q, 5, LAMPS[k as usize % 4], 0.6); self.synth.play(Tone::Chime, SCALE[k as usize % 5] * if k > 4 { 2. } else { 1. }, 0., 1.2, 0.16); self.joy = (self.joy + 0.004).min(1.); } } }
    }
    /// Now and then, a word about something she has not tried yet.
    fn tip(&mut self) {
        self.goods.tip_t = 240.; let (b, w) = (self.bells, self.site_open());
        for _ in 0..5 {
            self.goods.tip_i = (self.goods.tip_i + 1) % 5; let g = &self.goods;
            let s = match g.tip_i { 0 if g.hats != 31 && b >= 12 => "Pip sells hats now! Go and look", 1 if w.is_some() && b >= 10 => SITES[w.unwrap_or(0)].tip, 2 if b >= ROCKET_COST => "Sky rockets, down by the kite hill", 3 if g.cosy.own != 63 && b >= 15 => "New things for your house! Go home", 4 if g.wings != 31 && b >= 25 => "Pip has new wings and trails!", _ => continue };
            self.say(s, ""); self.msg_t = 6.; return;
        }
    }
    /// What is to be seen on her: the thing tried on in the shop, otherwise what is worn.
    pub(super) fn hat_on(&self) -> u8 { let g = &self.goods; if g.trying > 0 && g.page == 1 { g.trying } else { g.hat } }
    fn trail_on(&self) -> u8 { let g = &self.goods; if g.trying > 3 && g.page == 2 { g.trying - 3 } else { g.trail } }
    /// The wing colour chosen, if any.
    pub(super) fn paint(&self, t: f32) -> Option<V3> { let g = &self.goods; match if g.trying > 0 && g.trying < 4 && g.page == 2 { g.trying } else { g.paint } { 1 => Some(WINGS[0].2), 2 => Some(WINGS[1].2), 3 => Some(rgb(0xff5a50).lerp(rgb(0xffc040), 0.5 + 0.5 * sin(t * 0.9))), _ => None } }
    /// Friends notice a hat, each of them once, when there is nothing more important to say.
    pub(super) fn see_hat(&mut self, who: usize) {
        let k = self.goods.hat as usize; let bit = 1 << (if who > 9 { who - 6 } else { who } & 15); if k == 0 || who == 2 || self.goods.seen & bit != 0 || !self.quiet_after() { return; }
        self.goods.seen |= bit; self.hat_told(who, k - 1);
    }
    fn trail(&mut self, dt: f32) {
        let v = self.vel.len(); let nap = self.act == Act::Sleep; let go = v > 0.6 || self.fitting() || matches!(self.act, Act::Ride | Act::Swing);
        if self.act == Act::Duel || self.rng.f() > dt * if go { 13. } else { 3. } { return; }
        let up = if self.mount { 1.2 } else { 0. }; let k = stage_scale(self.stage); let f = v3(sin(self.yaw), 0., cos(self.yaw)); let r = v3(self.rng.range(-0.3, 0.3), self.rng.range(0.25, 0.9), self.rng.range(-0.3, 0.3)) * k;
        let q = self.pos + r + v3(0., up, 0.) - f * if go && v > 0.6 { 0.5 } else { 0. }; let i = self.rng.next() as usize >> 5;
        if self.trail_on() == 1 { let c = [rgb(0xffe27a), rgb(0xfff6d0), rgb(0xffb0dc), rgb(0xffe27a)][i & 3]; let v = v3(0., if nap { 0.45 } else { 0.25 }, 0.); self.part(q, v, c, 1.0, TWINKLE); }
        else { let c = [rgb(0x9fdcff), rgb(0xc8f0ff), rgb(0xd8c0ff), rgb(0xa8f0e0)][i & 3]; let v = v3(self.rng.range(-0.2, 0.2), 0.3, self.rng.range(-0.2, 0.2)); self.part(q, v, c, 1.4, BUBBLE); }
    }
    /// One particle: most are plain squares, but twinkles shine and bubbles are round.
    pub(super) fn mote(g: &mut Gfx, q: &Part, n: i32) {
        if q.g == TWINKLE { g.glow(q.p, 0.2, q.c * (0.55 * q.life.min(1.))); g.dot(q.p, if q.life > 0.45 { 2 } else { 1 }, q.c); }
        else if q.g == BUBBLE { let s = g.project(q.p, q.c); if s.w > 0. { let r = clamp(0.075 * g.focal * s.w * (1.0 / (65000.0 * NEAR)), 1.2, 5.); g.speck(q.p, r, q.c); g.dot(q.p + v3(0., 0.03, 0.) - g.rt * 0.02, 1, rgb(0xffffff)); } }
        else { g.dot(q.p, n, q.c); }
    }
    // ---- buying and wearing ----
    /// The shelves and the mirror: goes through the list, turns the page, takes what is chosen or leaves.
    pub(super) fn browse(&mut self, i: &Input, p: &Input, take: bool, back: bool) {
        let side = abs(i.x) > 0.5 && abs(i.x) > abs(i.y); if side && abs(p.x) <= 0.5 { self.turn_page(i.x); }
        let way = |v: &Input| (v.y < -0.5) as u8 + (v.y > 0.5) as u8 * LEAVE; let d = way(i);
        if d > 0 && d != way(p) && !side { self.goods.sel = (self.goods.sel + d) % (LEAVE + 1); self.synth.play(Tone::Blip, 520., 200., 0.04, 0.15); self.try_on(); }
        // Whoever still taps away from the talk before buys nothing by that.
        if self.act_t < 0.4 { return; } if back || take && self.goods.sel == LEAVE { self.set(Act::Free); } else if take { self.buy(self.goods.sel as usize); }
    }
    fn turn_page(&mut self, d: f32) { if self.goods.page > 2 { return; } /* What Pip said is read by now, and may belong to another page. */ self.msg_t = self.msg_t.min(0.1); self.goods.page = (self.goods.page + if d > 0. { 1 } else { 2 }) % 3; self.goods.sel = 0; self.log.add(log::PAGES, 1); self.synth.play(Tone::Blip, 640., 200., 0.06, 0.2); self.try_on(); }
    /// The pet wears whatever hat or wings are chosen in the list, whether there are bells for them or not. It costs nothing and ends when the choice moves on.
    fn try_on(&mut self) {
        let (p, n) = (self.goods.page, self.goods.sel); self.goods.trying = 0; if !(1..=2).contains(&p) || n == LEAVE { return; } let own = if p == 1 { self.goods.hats } else { self.goods.wings }; if own >> n & 1 == 1 { return; }
        self.goods.trying = n + 1; self.happy = 1.5; self.flap = 1.; self.squash = -0.1; let c = if p == 1 { HATS } else { WINGS }[n as usize].2; let q = self.pos + v3(0., 1.1, 0.); self.burst(q, 4, c, 1.);
    }
    pub(super) fn wear(&mut self, n: usize) {
        let (p, n) = (self.goods.page, n.min(4)); if p > 2 { self.mirror(n); return; }
        let (name, price, c) = if p == 1 { HATS[n] } else { WINGS[n] }; let own = if p == 1 { self.goods.hats } else { self.goods.wings }; let new = own >> n & 1 == 0;
        if new {
            if !self.pay(price) { return; } self.log.add(if p == 1 { log::HAT } else { log::WING }, 1); self.log.add(log::WORTH, price as u16);
            if p == 1 { self.goods.hats |= 1 << n; } else { self.goods.wings |= 1 << n; } self.love(0.2, 2.); self.chord(&[1, 2, 4], 1.); let q = self.pos + v3(0., 1.1, 0.); self.burst(q, 18, c, 1.6);
        }
        let v = if p == 2 && n > 2 { n as u8 - 2 } else { n as u8 + 1 }; let slot = if p == 1 { &mut self.goods.hat } else if n < 3 { &mut self.goods.paint } else { &mut self.goods.trail };
        *slot = if new || *slot != v { v } else { 0 }; let on = *slot > 0; self.goods.trying = 0; if p == 1 { self.goods.seen = 0; } self.dirty = true;
        if new && p == 2 && n < 3 && self.stage < 2 { self.say("It will show when your wings grow!", ""); } else { self.say(if new { "Yours to keep: " } else if on { "On: " } else { "Off: " }, name); }
    }
    fn mirror(&mut self, n: usize) {
        self.log.add(log::MIRROR, 1); let g = &mut self.goods;
        if g.hats | g.wings == 0 && n < 4 { self.say("Pip sells hats and wings!", ""); return; }
        match n { 0 => { g.hat = next(g.hats, g.hat, 5); g.seen = 0; } 1 => g.paint = next(g.wings & 7, g.paint, 3), 2 => g.trail = next(g.wings >> 3, g.trail, 2), 3 => { g.hat = 0; g.paint = 0; g.trail = 0; } _ => {} }
        self.dirty = true; self.happy = 2.; if n == 4 { self.vel.y = 4.; self.grounded = false; self.flap = 1.; let q = self.pos + v3(0., 1., 0.); self.burst(q, 12, NOTE_COL[7], 1.4); self.chord(&[2, 4], 2.); }
    }
    pub(super) fn look_in(&mut self) { self.set(Act::Shop); self.goods.page = 3; self.synth.play(Tone::Chime, SCALE[4], 0., 0.8, 0.15); }
    /// In front of the mirror or trying things on, the pet stands at one side of the screen and turns about.
    pub(super) fn fitting(&self) -> bool { self.act == Act::Shop && self.goods.page > 0 }
    pub(super) fn fit_cam(&self) -> (V3, V3) { let k = [1., 1., 1.12, 1.32][self.stage as usize & 3]; let p = v3(self.pos.x + k, 0., self.pos.z); (p + v3(0., 1.45 * k, 2.7 * k), p + v3(0., 0.97 * k, 0.)) }
    pub(super) fn fit_yaw(&mut self, dt: f32) { let a = if self.goods.page == 2 { 2.5 + 0.5 * sin(self.t * 0.8) } else { 0.6 * sin(self.t * 0.8) }; let a = if self.grounded { a } else { self.yaw + 1.8 }; self.yaw += wrap_angle(a - self.yaw) * (dt * 5.).min(1.); if self.goods.page == 2 && (self.t * 0.4) % 1. < 0.12 { self.flap = 0.6; } }
    // ---- at home ----
    /// The mirror or the nearest thing for the house, bought or not.
    pub(super) fn piece_near(&self) -> Near {
        let d = |c: V3| { let (x, z) = (self.pos.x - c.x, self.pos.z - c.z); x * x + z * z }; let mut best = (0.9, Near::None); if d(MIRROR) < best.0 { best = (d(MIRROR), Near::Mirror); }
        for (k, p) in PIECES.iter().enumerate() { let q = d(p.near); if q < best.0 { best = (q, Near::Piece(k as u8)); } } best.1
    }
    pub(super) fn touch(&mut self, k: usize) {
        let p = &PIECES[k.min(5)]; let mid = p.at + v3(0., 1., 0.);
        if self.goods.cosy.own >> k & 1 == 0 {
            if !self.pay(p.price) { return; } self.goods.cosy.own |= 1 << k; self.log.add(log::HOME, 1); self.log.add(log::WORTH, p.price as u16); if k == 4 { self.goods.cosy.plant = 1; self.goods.watered = false; }
            self.goods.cosy.at = k as u8; self.goods.cosy.t = 1.; self.burst(mid, 20, p.c, 1.6); self.love(0.15, 1.5); self.chord(&[0, 2, 4], 1.); self.say("How cozy! ", p.name); return;
        }
        self.log.add(log::TOUCH, 1); self.goods.cosy.at = k as u8; self.goods.cosy.t = [0.8, 1.6, TUNE.len() as f32 * BEAT, 1., 1.4, 2.4][k]; self.joy = (self.joy + 0.02).min(1.); self.happy = 1.5;
        match k {
            0 => { self.vel.y = 5.2; self.grounded = false; self.squash = -0.35; self.flap = 1.; self.burst(p.at, 8, rgb(0xe8f4ff), 1.); self.synth.play(Tone::Blip, 240., 1300., 0.3, 0.25); }
            1 => { self.burst(mid, 10, rgb(0xa8e0ff), 0.9); self.synth.play(Tone::Blip, 500., 1800., 0.12, 0.2); self.synth.play(Tone::Blip, 900., -1500., 0.3, 0.12); }
            2 => self.goods.tune = -0.5,
            3 => { let n = (self.goods.cosy.lamp + 1) & 3; self.goods.cosy.lamp = n; self.dirty = true; self.burst(mid, 8, LAMPS[n as usize], 0.8); self.synth.play(Tone::Chime, SCALE[n as usize], 0., 1., 0.2); }
            4 => {
                let n = self.goods.cosy.plant; self.burst(p.at + v3(0., 0.8, 0.), 10, rgb(0x9fd0ff), 0.7); self.synth.play(Tone::Blip, 700., -400., 0.25, 0.12);
                if self.goods.watered { self.say("It has had enough water today", ""); } else { self.goods.watered = true; self.dirty = true;
                    if n < 7 { self.goods.cosy.plant = n + 1; self.say(if n == 6 { "It is in bloom! How lovely" } else { "Watered! It grew a little" }, ""); self.synth.play(Tone::Chime, SCALE[n as usize % 5], 0., 1., 0.2); }
                    else { self.tummy = (self.tummy + 0.3).min(1.); self.say("A sweet petal to nibble! Yum", ""); self.love(0.05, 1.); } }
            }
            _ => { for i in 0..8 { let v = v3(-1.4, 0.3, 0.2 * i as f32 - 0.8); self.part(mid + v3(0.3, 0.6, 0.), v, rgb(0xd8ecf8), 0.8, 0.); } self.synth.play(Tone::Whale, 420., 160., 0.9, 0.12); }
        }
    }
    pub(super) fn new_day(&mut self) { self.goods.watered = false; self.goods.tip_t = 25.; if self.goods.tried { self.goods.wishes = true; } }
    // ---- gifts for the isle ----
    pub(super) fn site_near(&self) -> (Near, V3) {
        if self.pos.x * self.pos.x + self.pos.z * self.pos.z > 361. || self.pos.y > self.world.floor(self.pos.x, self.pos.z) + 1.5 { return (Near::None, ROCKETS); }
        let d = |c: V3, r: f32| { let (x, z) = (self.pos.x - c.x, self.pos.z - c.z); x * x + z * z < r * r };
        for (k, s) in SITES.iter().enumerate() { if if self.built(k) { k != 1 && d(s.at, if k == 0 { 2.8 } else { 1.7 }) } else { d(s.sign, 1.5) } { return (Near::Site(k as u8), if self.built(k) { s.at } else { s.sign }); } }
        (if d(ROCKETS, 1.5) { Near::Rockets } else { Near::None }, ROCKETS)
    }
    pub(super) fn site(&mut self, k: usize) {
        let s = &SITES[k]; let q = v3(s.at.x, self.world.floor(s.at.x, s.at.z) + 1., s.at.z);
        if !self.built(k) {
            if self.bells < 10 { self.log.add(log::SHORT, 1); self.say("Come back with 10 bells", ""); return; }
            self.pay(10); self.goods.tried = true; self.log.add(log::BUILD, 10); self.wish(7); self.goods.built[k] += 1; let n = self.goods.built[k] as usize;
            if k == 0 { self.world.basin = BASIN; let mut p = self.pos; self.world.collide(&mut p); self.pos = p; }
            let q = if k == 1 { let l = LANTERNS[(n - 1).min(9)]; v3(l.0, self.world.floor(l.0, l.1) + 1.4, l.1) } else { q }; self.burst(q, 14, rgb(0xffe08a), 1.8);
            if self.built(k) { self.set(Act::Dance); self.say(s.done, ""); self.msg_t = 6.; self.love(0.5, 8.); self.chord(&[0, 2, 3, 4], 2.); self.burst(q, 26, rgb(0xffb0dc), 2.6); }
            else { self.love(0.05, 0.6); self.synth.play(Tone::Chime, SCALE[n % 5], 0., 0.7, 0.2); self.synth.play(Tone::Chime, SCALE[n % 5] * 2., 0., 1., 0.14); }
            return;
        }
        if k == 0 { self.log.add(log::PLAY, 1); self.goods.jet = 3.; self.energy = (self.energy + 0.3).min(1.); self.love(0.06, 0.5); self.squash = 0.3; self.say("Splash! Fresh and full of beans", ""); let p = self.pos + v3(0., 0.8, 0.); self.burst(p, 20, rgb(0xbfe8ff), 1.7); for i in 0..5 { self.synth.play(Tone::Chime, SCALE[i] * 2., 0., 0.5 + 0.15 * i as f32, 0.12); } }
        else { self.set(Act::Swing); self.goods.swing = 0.3; self.goods.ph = 0.; self.cam_yaw = self.swing_yaw(); }
    }
    /// The swing faces out over the wide land, towards Highcrag.
    fn swing_yaw(&self) -> f32 { let s = SITES[2].at; atan2(s.x, s.z) }
    fn pivot(&self) -> V3 { let s = SITES[2].at; v3(s.x, self.world.floor(s.x, s.z) + 2.75, s.z) }
    pub(super) fn swinging(&mut self, dt: f32, push: bool, off: bool) {
        let was = sin(self.goods.ph); self.goods.ph += dt * 2.3; if self.goods.ph > TAU { self.goods.ph -= TAU; } let (s, c) = (sin(self.goods.ph), cos(self.goods.ph));
        self.goods.swing = clamp(self.goods.swing * (1. - dt * 0.05) + if push { 0.16 } else { 0. }, 0.3, 1.15); let a = self.goods.swing * s;
        let y = self.swing_yaw(); let f = v3(sin(y), 0., cos(y)); self.yaw = y; self.pos = self.pivot() + f * (SEAT * sin(a)) - v3(0., SEAT * cos(a), 0.); self.happy = 1.; self.joy = (self.joy + dt * 0.01).min(1.); self.walk = 0.;
        if push { self.flap = 0.6; self.synth.play(Tone::Blip, 420. + 260. * self.goods.swing, 700., 0.12, 0.16); } if was < 0. && s >= 0. { self.synth.play(Tone::Blip, 190. + 90. * self.goods.swing, 60., 0.2, 0.1); }
        // Leaping off always carries her up and forwards, with a little wind to land on.
        if off { let k = self.goods.swing; self.set(Act::Free); self.vel = f * (2.5 + 3.5 * k * c.max(0.)); self.vel.y = 4. + 4. * k; self.grounded = false; self.flap = 1.; self.feather = self.feather.max(2. + 3. * k); let q = self.pos; self.burst(q, 14, rgb(0xfff0b0), 1.8); self.synth.play(Tone::Blip, 500., 1700., 0.3, 0.2); }
    }
    // ---- sky rockets ----
    /// The last one is still on its way, or has only just burst.
    pub(super) fn soaring(&self) -> bool { self.goods.rocket > 1.4 }
    pub(super) fn light_fuse(&mut self) {
        if self.soaring() || !self.pay(ROCKET_COST) { return; }
        self.goods.tried = true; self.log.add(log::ROCKET, 1); let f = v3(sin(SKYWARD), 0., cos(SKYWARD)); let up = v3(self.rng.range(-0.8, 0.8), 5.3 + 0.6 * self.rng.f(), 0.);
        self.goods.up = self.pos + f * 6.4 + up; self.goods.rocket = FUSE; self.goods.kind = (self.goods.kind + 1 + (self.rng.next() >> 7) as u8 % 4) % 5; self.happy = 3.; self.yaw = SKYWARD; self.synth.play(Tone::Blip, 300., 1500., 0.9, 0.16);
    }
    fn rocket(&mut self, dt: f32) {
        let was = self.goods.rocket; if was <= 0. { return; } self.goods.rocket -= dt; let t = self.goods.rocket; let to = self.goods.up;
        if t > BOOM { let u = (FUSE - t) * recip(FUSE - BOOM); let from = v3(ROCKETS.x, self.world.floor(ROCKETS.x, ROCKETS.z) + 0.9, ROCKETS.z); let q = from.lerp(to, u) + v3(0., 1.2 * sin(u * PI), 0.); for _ in 0..2 { let v = v3(self.rng.range(-0.3, 0.3), -0.8, self.rng.range(-0.3, 0.3)); self.part(q, v, rgb(0xffd070), 0.5, TWINKLE); } return; }
        if was > BOOM {
            // Five shapes, always facing the one who lit it.
            let r = v3(cos(SKYWARD), 0., -sin(SKYWARD)); let f = v3(sin(SKYWARD), 0., cos(SKYWARD)); let k = self.goods.kind; let i = self.rng.next() as usize >> 9; let (a, b) = (NOTE_COL[i & 7], NOTE_COL[(i + 3) & 7]);
            for i in 0..54 {
                let u = i as f32 * (TAU / 54.); let (x, y, z, c) = match k {
                    0 => { let y = 1. - (i as f32 + 0.5) * (2. / 54.); let q = sqrt(1. - y * y); let w = i as f32 * 2.4; (q * cos(w), y, q * sin(w), if i & 1 == 0 { a } else { b }) }
                    1 => { let q = if i % 3 == 0 { 0.4 } else { 1.05 }; (q * cos(u), q * sin(u), 0., if i % 3 == 0 { b } else { a }) }
                    2 => { let s = sin(u); (s * s * s * 1.05, (13. * cos(u) - 5. * cos(2. * u) - 2. * cos(3. * u) - cos(4. * u)) * 0.066, 0., if i & 3 == 0 { rgb(0xffffff) } else { rgb(0xff6a9a) }) }
                    3 => { let q = 0.45 + 0.65 * abs(cos(u * 2.5)); (q * cos(u), q * sin(u), 0., if q > 0.75 { a } else { rgb(0xffe27a) }) }
                    _ => { let q = 0.15 + i as f32 * (1. / 54.); let w = i as f32 * 0.24 + (i & 1) as f32 * PI; (q * cos(w), q * sin(w), 0., if i & 1 == 0 { a } else { b }) } };
                self.part(to, (r * x + v3(0., y, 0.) + f * z) * 2.3, c, 1.5 + 0.2 * (i & 3) as f32, TWINKLE);
            }
            self.love(0.08, 0.6); self.wish(6); self.synth.play(Tone::Blip, 130., -60., 0.5, 0.4); self.chord(&[1, 2, 4], 2.);
            // Mopes cannot stay sulky under a rocket.
            for m in 0..3 { self.mope_smiles(m); }
        }
    }
    pub(super) fn skygaze(&self) -> f32 { let t = self.goods.rocket; if self.act == Act::Free && t > 0. { smooth(0., 0.6, t) * smooth(FUSE, FUSE - 0.6, t) } else { 0. } }
    // ---- drawing ----
    #[inline(never)]
    pub(super) fn draw_goods(&self, g: &mut Gfx, night: f32) {
        let far = |g: &Gfx, p: V3| { let d = p - g.eye; d.x * d.x + d.z * d.z }; let put = |p: V3| v3(p.x, self.world.floor(p.x, p.z), p.z);
        for (k, s) in SITES.iter().enumerate() { if self.built(k) || MONO && far(g, s.sign) >= 500. { continue; } let p = put(s.sign); let d = far(g, p); if d < 500. && g.sees(p + v3(0., 0.7, 0.), 0.8) { let m = M::trans(p).ry(atan2(-s.sign.x, -s.sign.z) + [0., 0.5, PI][k]); show(g, 50 + k as u32, (d > 140.) as u32 | (self.goods.built[k] as u32) << 1, 200, &m, &mut |g| sign(g, m, k, self.goods.built[k] as f32 * recip(s.steps as f32), self.t, d > 140.));
            #[cfg(feature = "mono")] if d <= 140. { bell_film(g, over_sign(&m, self.t), self.t); } } }
        if !MONO || far(g, ROCKETS) < 500. { let p = put(ROCKETS); let d = far(g, p); if d < 500. && g.sees(p + v3(0., 0.6, 0.), 0.9) { let m = M::trans(p).ry(0.5); show(g, 54, (d > 140.) as u32, 200, &m, &mut |g| rockets(g, m, self.t, d > 140.)); #[cfg(feature = "mono")] if d <= 140. { sparkler(g, &m, self.t); } } }
        if self.goods.built[0] > 0 { let p = put(SITES[0].at); if g.sees(p + v3(0., 1.4, 0.), 2.8) { let n = self.goods.built[0]; show(g, 55, n as u32, 2, &M::trans(p), &mut |g| fountain(g, p, n, self.t, night, self.goods.jet, far(g, p) > 260.)); } }
        for (k, l) in LANTERNS.iter().enumerate().take(self.goods.built[1] as usize) { if MONO && far(g, v3(l.0, 0., l.1)) >= 650. { continue; } let p = put(v3(l.0, 0., l.1)); let d = far(g, p); /* Never right in front of the lens. */ if d < 650. && d > 9. && g.sees(p + v3(0., 0.8, 0.), 1.1) { #[cfg(feature = "mono")] let t = self.t + k as f32; #[cfg(feature = "mono")] { let (n, t) = crate::reel::to_and_fro(t, 3.927, 7); pose(g, 60 + k as u32, (d > 110.) as u32 | ((night * 8.) as u32) << 1, n, &M::trans(p), &mut |g| lantern(g, p, LAMPS[k & 3], night, t, d > 110.)); }
            #[cfg(not(feature = "mono"))] show(g, 60 + k as u32, (d > 110.) as u32, 4, &M::trans(p), &mut |g| lantern(g, p, LAMPS[k & 3], night, self.t + k as f32, d > 110.)); } }
        if self.goods.built[2] > 0 { let p = put(SITES[2].at); if g.sees(p + v3(0., 1.5, 0.), 2.4) { let m = M::trans(p).ry(self.swing_yaw()); show(g, 56, self.goods.built[2] as u32, if self.act == Act::Swing { 1 } else { 4 }, &m, &mut |g| swing(g, m, self.goods.built[2], if self.act == Act::Swing { self.goods.swing * sin(self.goods.ph) } else { 0.06 * sin(self.t * 1.4) }, self.t, far(g, p) > 200.)); } }
        let t = self.goods.rocket; if t > BOOM - 0.4 && t <= BOOM { g.glow(self.goods.up, 3.4, rgb(0xfff0c8) * (0.9 * (t - BOOM + 0.4) * 2.5)); }
    }
    /// A number of up to three digits that ends at `x`.
    pub(super) fn num(g: &mut Gfx, n: u8, x: i32, y: i32, c: V3) { let b = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10]; let k = if n > 99 { 0 } else if n > 9 { 1 } else { 2 }; g.text(core::str::from_utf8(&b[k..]).unwrap_or(""), x - 6 * (3 - k as i32), y, 1, c); }
    /// What has been paid so far, over a bar that fills up.
    pub(super) fn site_line(&self, g: &mut Gfx, k: usize, hint: &str) {
        let (s, n) = (&SITES[k], self.goods.built[k]); let (gold, white) = (rgb(0xffd878), rgb(0xfffaf0)); g.panel(38, 91, 164, 40);
        g.text(s.name, 46, 95, 1, gold); Self::num(g, n * 10, 152, 95, white); g.text("of", 156, 95, 1, rgb(0xb8b4d8)); Self::num(g, s.steps * 10, 192, 95, white);
        g.rect(46, 107, 148, 6, rgb(0x2a2248)); g.rect(47, 108, 146 * n as i32 / s.steps as i32, 4, gold); for i in 1..s.steps as i32 { g.rect(47 + 146 * i / s.steps as i32, 108, 1, 4, rgb(0x2a2248)); }
        g.text_c(hint, 118, 1, white);
    }
    /// One line of a list. The chosen one lies on a bar: black on white on the Playdate.
    fn line(g: &mut Gfx, on: bool, x: i32, y: i32, w: i32) -> bool { if on { g.rect(x, y - 1, w, 10, if MONO { rgb(0xffffff) } else { rgb(0x5a4a8c) }); } on && MONO }
    #[inline(never)]
    pub(super) fn shop(&self, g: &mut Gfx) {
        let (dim, gold, white) = (rgb(0x8884a8), rgb(0xffd878), rgb(0xfffaf0)); let (p, sel) = (self.goods.page, self.goods.sel as usize);
        let write = |g: &mut Gfx, s: &str, x: i32, y: i32, c: V3, dark: bool| { if dark { g.text_raw(s, x, y, 1, rgb(0)); } else { g.text(s, x, y, 1, c); } };
        let sum = |g: &mut Gfx, n: u8, x: i32, y: i32, dark: bool| { let b = [b'0' + n / 10, b'0' + n % 10]; let k = (n < 10) as usize; write(g, core::str::from_utf8(&b[k..]).unwrap_or(""), x - 12 + 6 * k as i32, y, gold, dark); };
        let dots = |g: &mut Gfx, x: i32, y: i32| for i in 0..3 { let on = i == p as i32; let s = (MONO && !on) as i32; g.rect(x + i * 7 + s, y + s, 4 - 2 * s, 4 - 2 * s, if on || MONO { gold } else { dim * 0.6 }); };
        if p == 0 {
            g.panel(40, 36, 160, 96); g.text_c("PIP'S GROCERY SHOP", 41, 1, gold);
            for (k, (name, price, c)) in FOODS.iter().enumerate() { let y = 53 + k as i32 * 11; let d = Self::line(g, sel == k, 62, y, 132); if !put(g, 53, y + 3, GOODS[0][k], PLAIN) { g.rect(49, y, 7, 7, *c); } write(g, name, 66, y, if self.bells >= *price { white } else { dim }, d); sum(g, *price, 157, y, d); write(g, "bells", 162, y, if sel == k { white } else { dim }, d); }
            let d = Self::line(g, sel == 5, 62, 108, 132); write(g, "Leave", 66, 108, white, d); g.text(if MONO { "Z: buy  right: hats" } else { "E: buy  right: hats" }, 48, 121, 1, dim); dots(g, 172, 123); return;
        }
        g.panel(3, 34, 142, 98);
        if p == 3 {
            let w = &self.goods; g.text("MIRROR", 56, 39, 1, gold);
            for (k, (what, now)) in [("hat", if w.hat > 0 { HATS[w.hat as usize - 1].0 } else { "none" }), ("wings", if w.paint > 0 { WINGS[w.paint as usize - 1].0 } else { "my own" }), ("trail", if w.trail > 0 { WINGS[w.trail as usize + 2].0 } else { "none" }), ("take it all off", ""), ("jump for joy", ""), ("Leave", "")].iter().enumerate() { let y = 52 + k as i32 * 11; let d = Self::line(g, sel == k, 8, y, 132); write(g, what, 12, y, if now.is_empty() { white } else { dim }, d); write(g, now, 50, y, white, d); }
            g.text(if MONO { "Z: change" } else { "E: change" }, 12, 120, 1, dim); return;
        }
        let (list, own) = if p == 1 { (&HATS, self.goods.hats) } else { (&WINGS, self.goods.wings) }; g.text(if p == 1 { "HATS AND SPECS" } else { "WINGS AND TRAILS" }, if p == 1 { 32 } else { 26 }, 38, 1, gold);
        let worn = |k: usize| if p == 1 { self.goods.hat as usize == k + 1 } else if k < 3 { self.goods.paint as usize == k + 1 } else { self.goods.trail as usize == k - 2 };
        for (k, (name, price, c)) in list.iter().enumerate() {
            let y = 50 + k as i32 * 11; let has = own >> k & 1 == 1; let d = Self::line(g, sel == k, 20, y, 121); if !put(g, 13, y + 3, GOODS[(p as usize).min(2)][k], PLAIN) { g.rect(9, y, 7, 7, *c); } write(g, name, 24, y, if has || self.bells >= *price { white } else { dim }, d);
            if has { let on = worn(k); write(g, if on { "on" } else { "off" }, 120, y, if on { rgb(0x9fe07a) } else { dim }, d); } else { sum(g, *price, 131, y, d); if !put(g, 137, y + 3, Icon::CHIME, PLAIN) { g.rect(134, y + 1, 3, 1, gold); g.rect(133, y + 2, 5, 3, gold); g.rect(132, y + 5, 7, 1, gold); } }
        }
        let d = Self::line(g, sel == 5, 20, 105, 121); write(g, "Leave", 24, 105, white, d);
        // What pressing the key would do with the chosen thing.
        if let Some((_, price, _)) = list.get(sel) { if own >> sel & 1 == 1 { g.text(match (worn(sel), MONO) { (true, true) => "Z: take it off", (true, _) => "E: take it off", (_, true) => "Z: put it on", _ => "E: put it on" }, 10, 119, 1, white); } else if self.bells >= *price { g.text(match (p == 2 && sel < 3 && self.stage < 2, MONO) { (true, true) => "Z: buy for later", (true, _) => "E: buy for later", (_, true) => "Z: buy it", _ => "E: buy it" }, 10, 119, 1, gold); } else { let n = price - self.bells; sum(g, n, 22, 119, false); g.text(if n > 1 { "more bells" } else { "more bell" }, 27, 119, 1, white); } }
        dots(g, 119, 121);
    }
    // ---- test hooks ----
    /// What is being tried on, counted from 1 on the open page.
    pub fn trying(&self) -> u8 { self.goods.trying }
    /// The chosen line of the open page; 5 is leaving.
    pub fn chosen(&self) -> u8 { self.goods.sel }
    pub fn image(&self) -> [u8; SAVE_LEN] { self.save() }
    /// Everything bought and worn: hats, hat, wings, colour, trail, home, plant, lamp, and the three gifts; then the page and the act.
    pub fn owned(&self) -> [u8; 13] { let w = &self.goods; let c = &w.cosy; [w.hats, w.hat, w.wings, w.paint, w.trail, c.own, c.plant, c.lamp, w.built[0], w.built[1], w.built[2], w.page, self.act_code()] }
    pub fn setup_owned(&mut self, o: [u8; 11]) { let w = &mut self.goods; w.hats = o[0]; w.hat = o[1]; w.wings = o[2]; w.paint = o[3]; w.trail = o[4]; w.cosy.own = o[5]; w.cosy.plant = o[6]; w.cosy.lamp = o[7] & 3; w.built = [o[8].min(15), o[9].min(10), o[10].min(8)]; w.tip_t = 0.; self.world.basin = if w.built[0] > 0 { BASIN } else { 0. }; }
    /// Stands the pet at a spot in the house.
    pub fn stand(&mut self, x: f32, z: f32) { self.pos = v3(x, 0., z); self.vel = V3::default(); self.cut = true; }
}
/// The four colours of the star lamp and the path lanterns.
pub const LAMPS: [V3; 4] = [rgb(0xffd070), rgb(0xff9ac0), rgb(0x8fd8ff), rgb(0xa8f0a0)];

/// A little board with a bell on top; gold fills it from below as bells come in. From afar only the board is left.
#[inline(never)]
fn sign(g: &mut Gfx, m: M, what: usize, k: f32, t: f32, far: bool) {
    let wood = rgb(0x8a6238); if !far { for s in [-0.3f32, 0.3] { cone(g, &m.at(v3(s, -0.1, 0.)), 0.05, 0.05, 0.6, 3, wood * 0.8, 0.); } } else { cone(g, &m.at(v3(0., -0.1, 0.)), 0.07, 0.07, 0.6, 3, wood * 0.8, 0.); }
    if !far { cone(g, &square(&m.at(v3(0., 0.42, 0.)), 0.5, 0.05), 1., 1., 0.56, 4, wood, 0.); } cone(g, &square(&m.at(v3(0., 0.47, 0.)), 0.43, 0.065), 1., 1., 0.46, 4, rgb(0xe8dcb8), 0.45);
    if far { return; }
    // What it will be, in a colour: water, a light, a seat. Only the side one sees.
    let z = if m.z.dot(g.eye - m.t) > 0. { 0.075 } else { -0.075 }; ell(g, &m.at(v3(0., 0.7, z)), v3(0.13, 0.15, 0.03), [rgb(0x3f8fd0), rgb(0xf0a030), rgb(0xd85a50)][what], 6, 3, 0.4);
    if k > 0. { cone(g, &square(&m.at(v3(0., 0.47, 0.)), 0.43, 0.07), 1., 1., 0.46 * k, 4, rgb(0xf0b838), 0.45); }
    #[cfg(feature = "mono")] if g.film { return; }
    bell(g, over_sign(&m, t), t);
}
/// Where the bell over a sign floats.
fn over_sign(m: &M, t: f32) -> V3 { m.t + v3(0., 1.25 + 0.05 * sin(t * 2.), 0.) }
#[inline(never)]
fn rockets(g: &mut Gfx, m: M, t: f32, far: bool) {
    let wood = rgb(0x9a5a3c); cone(g, &square(&m, 0.5, 0.34), 1., 1., 0.42, 4, wood, 0.); if far { return; } cone(g, &square(&m.at(v3(0., 0.36, 0.)), 0.54, 0.38), 1., 1., 0.07, 4, wood * 1.3, 0.);
    for (i, c) in [rgb(0xe85a5a), rgb(0x58a8f0), rgb(0xf0c040)].iter().enumerate() { let x = -0.3 + 0.3 * i as f32; let q = m.at(v3(x, 0.42, 0.)).rz(-0.25 * x); cone(g, &q, 0.085, 0.085, 0.42, 5, *c, 0.12); cone(g, &q.at(v3(0., 0.42, 0.)), 0.12, 0.01, 0.2, 5, rgb(0xfff0d0), 0.15); }
    #[cfg(feature = "mono")] if g.film { return; }
    sparkler(g, &m, t);
}
/// The ring of lights over the rocket box.
fn sparkler(g: &mut Gfx, m: &M, t: f32) {
    let q = m.t + v3(0., 1.3 + 0.04 * sin(t * 2.), 0.); g.glow(q, 0.3, rgb(0xffb0dc) * 0.6); for i in 0..5 { let a = i as f32 * 1.2566 + t; g.dot(q + m.x * (0.16 * cos(a)) + v3(0., 0.16 * sin(a), 0.), 2, LAMPS[i & 3]); }
}
/// Basin, stem, bowl and moon rise in turn; the water comes last.
#[inline(never)]
fn fountain(g: &mut Gfx, p: V3, n: u8, t: f32, night: f32, jet: f32, far: bool) {
    let m = M::trans(p - v3(0., 0.12, 0.)); let (stone, pale) = (rgb(0x8a8478), rgb(0x9c9484)); let done = n >= 15; let seg = if far { 7 } else { 11 };
    // The first bells buy the rim, four stones at a time, around dug earth.
    if n < 4 {
        fan(g, m.t + v3(0., 0.16, 0.), 1.3, seg, rgb(0x6a4c34), 0.);
        for i in 0..n as i32 * 4 { let a = i as f32 * (TAU / 12.); cone(g, &square(&m.at(v3(1.36 * sin(a), 0., 1.36 * cos(a))).ry(a), 0.33, 0.17), 1., 0.94, 0.52 + 0.05 * (i & 1) as f32, 4, if i & 1 == 0 { stone } else { pale }, 0.04); }
        return;
    }
    prism(g, &m, 1.42, 1.5, 0.56, seg, stone, 0., crate::tex::STONE);
    { fan(g, m.t + v3(0., 0.575, 0.), 1.3, seg, if n >= 6 { rgb(0x2c6488) } else { stone * 0.55 }, 0.); if n >= 6 && !far { fan(g, m.t + v3(0., 0.59, 0.), 0.98 + 0.05 * sin(t * 1.7), 9, rgb(0x35789c), 0.2); for i in 0..9 { let a = i as f32 * 2.4 + 0.12 * sin(t + i as f32); let r = 0.5 + 0.08 * i as f32; g.dot(m.t + v3(r * cos(a), 0.61, r * sin(a)), 1, rgb(0xc8ecfa) * (0.65 + 0.35 * sin(t * 2.6 + i as f32 * 1.9))); } } }
    if n >= 7 { cone(g, &m.at(v3(0., 0.5, 0.)), 0.34, 0.2, 1.0 * smooth(5., 10., n as f32), 7, pale, 0.); }
    if n >= 11 { cone(g, &m.at(v3(0., 1.45, 0.)), 0.22, 0.74, 0.28, if far { 6 } else { 9 }, pale, 0.); fan(g, m.t + v3(0., 1.745, 0.), 0.66, if far { 6 } else { 9 }, if done { rgb(0x4488ac) } else { stone * 0.6 }, 0.); }
    if n >= 13 { let q = m.at(v3(0., 2.05 + 0.05 * sin(t * 1.3), 0.)).ry(t * 0.5); ell(g, &q, v3(0.24, 0.24, 0.24), rgb(0xf4ecc0), if far { 6 } else { 8 }, 5, 0.35 + 0.5 * night); if done { g.glow(q.t, 1.1, rgb(0xd8e8ff) * (0.12 + 0.4 * night)); } }
    if !done { return; }
    // Eight arcs of drops from the moon to the bowl's rim and on into the basin.
    let big = 1. + 0.9 * smooth(0., 0.6, jet); let c = rgb(0xa8dcf4).lerp(rgb(0xe8f8ff), 0.4);
    for i in 0..if far { 12 } else { 40 } { let a = (i % 8) as f32 * 0.7854 + 0.3; let u = (t * 0.75 + (i / 8) as f32 * 0.2 + (i % 8) as f32 * 0.07) % 1.; let r = 0.16 + 1.0 * u; let y = 2.2 + big * 1.5 * u - (1.6 + big * 1.5) * u * u; g.dot(m.t + v3(r * cos(a), y, r * sin(a)), if far { 1 } else { 2 }, if i & 1 == 0 { c } else { rgb(0xffffff) }); }
}
#[inline(never)]
fn lantern(g: &mut Gfx, p: V3, c: V3, night: f32, t: f32, far: bool) {
    let m = M::trans(p); let iron = rgb(0x4c4a58); let sway = m.at(v3(0., 1.55, 0.)).rz(0.12 * sin(t * 1.6));
    cone(g, &m.at(v3(0., -0.1, 0.)), 0.06, 0.04, 1.5, if far { 3 } else { 5 }, iron, 0.); ell(g, &sway, v3(0.17, 0.2, 0.17), c, if far { 4 } else { 7 }, if far { 3 } else { 4 }, 0.3 + 0.7 * night);
    if !far { cone(g, &sway.at(v3(0., 0.14, 0.)), 0.2, 0.03, 0.16, 6, iron, 0.); cone(g, &sway.at(v3(0., -0.24, 0.)), 0.07, 0.12, 0.06, 5, iron, 0.); }
    if night > 0.05 { g.glow(sway.t, if far { 0.75 } else { 0.8 }, c * (0.62 * night)); }
}
/// Two leaning frames, a beam with pennants, then the ropes and the seat. It swings along z.
#[inline(never)]
fn swing(g: &mut Gfx, m: M, n: u8, a: f32, t: f32, far: bool) {
    let wood = rgb(0xa87848); for (i, s) in [-1.0f32, 1.0].iter().enumerate() { if n as usize > i * 2 { for z in [-1.0f32, 1.0] { cone(g, &m.at(v3(1.05 * s, -0.1, 0.75 * z)).rx(-0.256 * z), 0.09, 0.07, 2.95, 5, wood * if z > 0. { 1. } else { 0.85 }, 0.); } } }
    if n < 5 { return; } cone(g, &m.at(v3(-1.25, 2.75, 0.)).rz(-PI * 0.5), 0.08, 0.08, 2.5, 5, wood * 1.15, 0.);
    if n >= 6 && !far { for i in 0..7 { let x = -0.96 + 0.32 * i as f32; let (a, b, c) = (m.pt(v3(x - 0.12, 2.7, 0.09)), m.pt(v3(x + 0.12, 2.7, 0.09)), m.pt(v3(x, 2.42, 0.1 + 0.05 * sin(t * 3. + i as f32)))); let l = LAMPS[i & 3]; let v = |g: &Gfx, p: V3| { let s = g.shade(p, m.z, l).lerp(g.fog(p, l), 0.4); g.project(p, s) }; let (a, b, c) = (v(g, a), v(g, b), v(g, c)); g.tri::<OPAQUE>(a, b, c, false); } }
    if n < 8 { return; } let q = m.at(v3(0., 2.75, 0.)).rx(-a);
    for s in [-0.36f32, 0.36] { cone(g, &q.at(v3(s, -SEAT - 0.02, 0.)), 0.022, 0.022, SEAT, 3, rgb(0xd8c8a0), 0.); } cone(g, &square(&q.at(v3(0., -SEAT - 0.08, 0.)), 0.44, 0.2), 1., 1., 0.07, 4, rgb(0xd86a5a), 0.);
}
