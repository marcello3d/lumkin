//! A private play log: what gets used, where time goes, and where a player gets stuck. Numbers only; it never leaves
//! the device unless someone copies it over USB. `tools/playlog.py` turns it into a report, so keep the two in step.
use super::{Act, Game, Scene};
use crate::math;

pub const WORDS: usize = 128;
/// Places in the table, in 16-bit steps. The first two hold the seconds played.
pub const VER: usize = 2; pub const VISITS: usize = 3; pub const EGGS: usize = 4;
/// Seconds spent: walking, riding, swimming, in the air, napping, dancing, on the whale, no buttons at all, slow picture.
pub const T: usize = 5;
/// Seconds in each house, then on each Tab page.
pub const ROOM: usize = 14; pub const PAGE: usize = 17;
/// Times done: see NAMES in playlog.py.
pub const JUMP: usize = 21; pub const EMPTY: usize = 22; pub const TALK: usize = 23; pub const EAT: usize = 27; pub const NAP: usize = 28; pub const DIG: usize = 29;
pub const GOT: usize = 30; pub const SPENT: usize = 31; pub const LOST: usize = 32; pub const FALL: usize = 33; pub const RACE: usize = 34; pub const CAP: usize = 36; pub const CHEER: usize = 37;
pub const RIDE: usize = 38; pub const WHALE: usize = 39; pub const LESSON: usize = 40; pub const SONG: usize = 41; pub const DUEL: usize = 46; pub const SOUND: usize = 47; pub const FULL: usize = 48;
/// Bells spent on: food (times), hats, wings and trails, things for the house (each bought), bells given to signs, rockets lit;
/// then things touched at home, changes at the mirror, splashes and swings, times there were not enough bells, shop pages
/// turned, and bells paid for everything that is kept.
pub const FOOD: usize = 49; pub const HAT: usize = 53; pub const WING: usize = 54; pub const HOME: usize = 55; pub const BUILD: usize = 56; pub const ROCKET: usize = 57;
pub const TOUCH: usize = 58; pub const MIRROR: usize = 59; pub const PLAY: usize = 60; pub const SHORT: usize = 61; pub const PAGES: usize = 62; pub const WORTH: usize = 63;
/// Longest stretch without getting anywhere new, in seconds, and the map square it ended in.
pub const STUCK: usize = 50; pub const STUCK_AT: usize = 51;
/// Seconds in each 18 m square of the land, 8 by 8, south-west corner first. (Version 1 had 6 m squares of the old isle alone: see `widen`.)
pub const HEAT: usize = 64; const VERSION: u16 = 2;
/// The last milestones, oldest overwritten: kind in the top 4 bits, how many so far in the next 5... see `mark`.
pub const RING: usize = 128; pub const RINGS: usize = 60; pub const RING_I: usize = 52;

#[derive(Clone, Copy, Default)]
struct Seen { bells: u8, counts: [u8; 8], act: u8, mount: bool, cheered: u8, run: u8, mute: bool, stage0: bool }
pub struct Log { pub w: [u32; WORDS], pub on: bool, tick: f32, dry: u16, seen: Seen, playing: bool }

impl Log {
    pub const fn new() -> Log { Log { w: [0; WORDS], on: true, tick: 0., dry: 0, seen: Seen { bells: 0, counts: [0; 8], act: 0, mount: false, cheered: 0, run: 0, mute: true, stage0: true }, playing: false } }
    pub fn get(&self, k: usize) -> u16 { (self.w[k / 2 % WORDS] >> (k % 2 * 16)) as u16 }
    fn put(&mut self, k: usize, v: u16) { let s = k % 2 * 16; let w = &mut self.w[k / 2 % WORDS]; *w = *w & !(0xffff << s) | (v as u32) << s; }
    pub fn add(&mut self, k: usize, n: u16) { if self.on { let v = self.get(k).saturating_add(n); self.put(k, v); } }
    /// Turns a version 1 table into this version. Its small squares lie exactly inside the big ones, so their seconds are added up
    /// and nothing is lost; everything else means what it always did.
    fn widen(&mut self) {
        const TO: [usize; 8] = [2, 3, 3, 3, 4, 4, 4, 5]; let big = |k: usize| TO[k / 8 % 8] * 8 + TO[k % 8]; let mut sum = [0u16; 16];
        for k in 0..64 { let b = big(k); let at = (b / 8 - 2) * 4 + b % 8 - 2; sum[at] = sum[at].saturating_add(self.get(HEAT + k)); self.put(HEAT + k, 0); }
        for (n, v) in sum.iter().enumerate() { self.put(HEAT + (n / 4 + 2) * 8 + n % 4 + 2, *v); }
        let at = big(self.get(STUCK_AT) as usize); self.put(STUCK_AT, at as u16);
    }
    /// Notes a milestone: two table places hold its minute, then its kind (high byte) and count (low byte).
    fn mark(&mut self, kind: u8, n: u8) {
        if !self.on { return; }
        let i = self.get(RING_I) as usize; let at = RING + i % (RINGS / 2) * 2; self.put(at, (self.w[0] / 60).min(65535) as u16); self.put(at + 1, (kind as u16) << 8 | n as u16); self.put(RING_I, (i as u16).wrapping_add(1));
        self.dry = 0;
    }
}

impl Game {
    /// Looks at what changed since the last frame. Everything is measured from the outside, so the rules need few hooks.
    pub(crate) fn watch(&mut self, dt: f32, jump: bool, used: bool) {
        let now = Seen { bells: self.bells, counts: [self.stage, self.seeds.count_ones() as u8, self.learned.count_ones() as u8, self.quest, self.curios, self.sparks.count_ones() as u8, self.favour, self.lit as u8],
            act: self.act_code(), mount: self.mount, cheered: self.fun.cheered, run: self.fun.run, mute: self.mute, stage0: self.stage == 0 };
        let was = self.log.seen; self.log.seen = now;
        if self.scene == Scene::Egg && !self.log.playing && !was.stage0 && now.stage0 { self.log.add(EGGS, 1); }
        if self.scene != Scene::Play { self.log.playing = false; return; }
        if !self.log.playing { self.log.playing = true; self.log.dry = 0; self.log.add(VISITS, 1); if self.log.on { if self.log.get(VER) == 1 { self.log.widen(); } self.log.put(VER, VERSION); } return; }
        let l = &mut self.log;
        for (k, (a, b)) in was.counts.iter().zip(&now.counts).enumerate() { if b > a { l.mark(k as u8 + 1, *b); } }
        if now.bells > was.bells { l.add(GOT, (now.bells - was.bells) as u16); l.dry = l.dry.saturating_sub(20); }
        if now.bells < was.bells { l.add(if used || was.act == 1 { SPENT } else { LOST }, (was.bells - now.bells) as u16); }
        if jump { l.add(JUMP, 1); }
        if now.act != was.act { match now.act { 3 => l.add(EAT, 1), 4 => l.add(NAP, 1), 2 => l.add(DIG, 1), 6 => l.add(LESSON, 1), 7 => l.add(WHALE, 1), 8 => l.add(DUEL, 1), 11 => l.add(PLAY, 1), _ => {} } }
        if now.mount && !was.mount { l.add(RIDE, 1); }
        if now.cheered > was.cheered { l.add(CHEER, 1); }
        if now.run != was.run && (now.run == 1 || now.run == 2) { l.add(RACE + now.run as usize - 1, 1); }
        if now.mute != was.mute { l.add(SOUND, 1); }
        l.tick += dt; if l.tick < 1. { return; }
        l.tick -= 1.; if !l.on { return; }
        l.w[0] = l.w[0].saturating_add(1); l.dry = l.dry.saturating_add(1);
        let (x, z) = (self.pos.x, self.pos.z); let sq = |v: f32| (math::clamp(v + 72., 0., 143.9) * (1. / 18.)) as usize; let at = sq(z) * 8 + sq(x);
        let (page, room, away, slow, full) = (self.page as usize, self.room as usize, self.fun.away, self.fps < 27., self.bells >= super::PURSE);
        let how = if self.act == Act::Ride { 6 } else if self.act == Act::Sleep { 4 } else if self.act == Act::Dance { 5 } else if self.mount { 1 } else if self.fun.swim > 0.5 { 2 } else if !self.grounded { 3 } else { 0 };
        let l = &mut self.log;
        if page > 0 { l.add(PAGE + [0, 0, 1, 2, 3, 0][page.min(5)], 1); } else if room > 0 { l.add(ROOM + (room - 1).min(2), 1); } else { l.add(T + how, 1); l.add(HEAT + at, 1); }
        if away > 5. { l.add(T + 7, 1); } if slow { l.add(T + 8, 1); } if full { l.add(FULL, 1); }
        if l.dry > l.get(STUCK) { let d = l.dry; l.put(STUCK, d); l.put(STUCK_AT, at as u16); }
    }
}
