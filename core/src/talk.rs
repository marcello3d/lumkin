//! The speech box: who is speaking, up to three lines of what they say, letter by letter, and E for the rest.
//! To make somebody speak: `self.speak(Who::Fern, fern::NAP)`, where a `Speech` is one text after the other, each a boxful of 60 to 105 letters.
//! `self.speak_then(..)` waits until the box is free. `self.chat(Who::Fern, &[(self.lit, LAMP), (true, HOME)])` picks one that is true now and was not heard lately.
//! `@` in a text is the pet's name. Keys are written as on the keyboard (E, Z, TAB); the Playdate's buttons are put in before the words are wrapped.
//! What everybody says lives in `voices/`, a file for each. Short remarks in passing (`say`, `tell`, `then`) keep the small line at the top; those that wait, wait for the box too.
//! The box never holds anybody up: nothing in the game stops for it, walking on or playing a note closes it, and it goes by itself. So what must be known stays in the goal line as well.
use super::*;
#[path = "voices/fern.rs"] pub mod fern;
#[path = "voices/keeper.rs"] pub mod keeper;
#[path = "voices/moss.rs"] pub mod moss;
#[path = "voices/pip.rs"] pub mod pip;
#[path = "voices/crumb.rs"] pub mod crumb;
#[path = "voices/nana.rs"] pub mod nana;
#[path = "voices/wick.rs"] pub mod wick;
#[path = "voices/ollo.rs"] pub mod ollo;
#[path = "voices/oona.rs"] pub mod oona;
#[path = "voices/bulla.rs"] pub mod bulla;
#[path = "voices/glint.rs"] pub mod glint;
#[path = "voices/others.rs"] pub mod others;
#[path = "voices/story.rs"] pub mod story;

/// One text after the other.
pub type Speech = &'static [&'static str];
/// Everybody who has a voice, in the order of `VOICES`.
#[derive(Clone, Copy, PartialEq, Debug)] #[repr(u8)] pub enum Who { Keeper, Fern, Moss, Pip, Pupils, Crumb, Wick, Ollo, Nana, Titter, Glim, Tuft, Oona, Bulla, Nib, Dumple, Loo, Glint, Mallow, Thimble, Bodkin, Whale, Mope, GreatMope, /** Nobody: what is told, not said. Without a name on the rim. */ Tale }
/// The name on the rim, how high the voice is in Hz, and the colour of the name's label.
pub struct Voice { pub name: &'static str, pub hz: f32, pub c: V3 }
const fn voice(name: &'static str, hz: f32, c: u32) -> Voice { Voice { name, hz, c: rgb(c) } }
pub const VOICES: [Voice; 25] = [voice("The Keeper", 300., 0xf0c860), voice("Miss Fern", 520., 0x9fe0a8), voice("Mr Moss", 210., 0xc8b0f0), voice("Pip", 640., 0xf4b070), voice("The class", 880., 0xffe9a8),
    voice("Crumb", 460., 0xf0c0a0), voice("Wick", 560., 0xffd870), voice("Ollo", 260., 0x9fd8f0), voice("Nana Burr", 350., 0xd8c090), voice("Titter", 940., 0xffb0c8), voice("Glim", 760., 0xc0f0c0), voice("Tuft", 1040., 0xf0e0ff),
    voice("Oona Slow", 170., 0xe8d0a0), voice("Bulla", 150., 0xa8d890), voice("Nib", 820., 0xb8e8a0), voice("Dumple", 310., 0xa0d8b0), voice("Loo", 430., 0xb0e0d8), voice("Glint", 700., 0xd0c0ff), voice("Mallow", 540., 0xf0d890), voice("Thimble", 600., 0xd8b8f0), voice("Bodkin", 400., 0xf0a8a0),
    voice("The sky whale", 120., 0xb8d8ff), voice("A Mope", 240., 0xb8b4d8), voice("The Great Mope", 110., 0xc0a8ff), voice("", 330., 0xffe9a8)];

/// Letters in a line, and lines in a box.
pub const WIDE: usize = 36; pub const ROWS: usize = 3;
/// A boxful, ready to be drawn: laid out once, when it comes up. `next`: where in the text the next boxful begins, or 0. `cut`: a word was too long for a line.
#[derive(Clone, Copy)] pub struct Leaf { pub b: [[u8; WIDE]; ROWS], pub n: [u8; ROWS], pub next: u16, pub cut: bool }
impl Leaf {
    pub const NONE: Leaf = Leaf { b: [[b' '; WIDE]; ROWS], n: [0; ROWS], next: 0, cut: false };
    pub fn row(&self, k: usize) -> &str { core::str::from_utf8(&self.b[k][..self.n[k] as usize]).unwrap_or("") }
    pub fn letters(&self) -> usize { self.n.iter().map(|n| *n as usize).sum() }
    fn rows(&self) -> i32 { self.n.iter().filter(|n| **n > 0).count() as i32 }
    /// Letter `k`, counted through all lines.
    fn letter(&self, mut k: usize) -> u8 { for r in 0..ROWS { let n = self.n[r] as usize; if k < n { return self.b[r][k]; } k -= n; } b' ' }
}
/// One word as this machine says it: the keys' own names here, and the pet's name for `@`. Gives how many letters there are, which may be more than fit.
fn put(w: &[u8], name: &[u8], to: &mut [u8; WIDE]) -> usize {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'\''; let (mut i, mut n) = (0, 0); let mut add = |s: &[u8]| for c in s { if n < WIDE { to[n] = *c; } n += 1; };
    while i < w.len() {
        if w[i] == b'@' { for (k, c) in name.iter().enumerate() { add(&[if k == 0 { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() }]); } i += 1; continue; }
        let mut j = i; while j < w.len() && word(w[j]) { j += 1; } if j == i { add(&w[i..i + 1]); i += 1; continue; }
        add(match &w[i..j] { b"E" if MONO => b"B", b"Z" if MONO => b"A", b"TAB" if MONO => b"MENU", s => s }); i = j;
    }
    n
}
/// Wraps the text from letter `from` on, whole words only, until the box is full.
pub fn lay(text: &str, from: usize, name: &[u8]) -> Leaf {
    let s = text.as_bytes(); let mut l = Leaf::NONE; let (mut i, mut r) = (from, 0);
    loop {
        while i < s.len() && s[i] == b' ' { i += 1; } if i >= s.len() { return l; }
        let mut j = i; while j < s.len() && s[j] != b' ' { j += 1; } let mut w = [0; WIDE]; let n = put(&s[i..j], name, &mut w); l.cut |= n > WIDE; let n = n.min(WIDE);
        let x = l.n[r] as usize; let x = if x > 0 && x + 1 + n > WIDE { r += 1; if r == ROWS { l.next = i as u16; return l; } 0 } else if x > 0 { x + 1 } else { 0 };
        l.b[r][x..x + n].copy_from_slice(&w[..n]); l.n[r] = (x + n) as u8; i = j;
    }
}

/// How many letters appear in a second, and how long a finished box stays: this and a bit more for each letter.
const QUICK: f32 = 46.; const STAY: f32 = 2.6; const READ: f32 = 0.065;
/// Walking closes the box after this many seconds. If the key was still down from before it opened, it stays until its words have come out and for this long after, box by box:
/// many things are said to a child who is still leaning on the key.
const STEP_ON: f32 = 0.45; const WALK_ON: f32 = 1.5;
/// Who was playing notes this short a while ago is playing along, and does not mean to close the box.
const TUNE: f32 = 1.2;
pub struct Talk {
    open: bool, who: Who, speech: Speech, /** Which text of the speech, and where in it this box begins. */ at: usize, from: usize, leaf: Leaf,
    /// Letters that can be seen, seconds this box has been up, seconds since its last letter.
    seen: f32, t: f32, rest: f32,
    /// Seconds of walking, and whether the keys were down before the box came.
    away: f32, led: bool, room: u8,
    /// Seconds since a note was played, and whether that was still going on when the box came.
    sang: f32, tune: bool,
    /// At the top of the picture, so as not to cover anybody; and for how long the other place would have been better.
    top: bool, wrong: f32, /** For the tests: how much of the pet and of the speaker the box covers, in the small picture's points. */ hid: [f32; 2],
    wait: [(Who, Speech); 7], wait_n: usize,
    /// What each has said already, for `chat`, a bit each; and the last one.
    heard: [u16; VOICES.len()], last: [u8; VOICES.len()],
}
impl Talk {
    pub const fn new() -> Talk { Talk { open: false, who: Who::Keeper, speech: &[], at: 0, from: 0, leaf: Leaf::NONE, seen: 0., t: 0., rest: 0., away: 0., led: false, room: 0, sang: 99., tune: false, top: false, wrong: 0., hid: [0.; 2], wait: [(Who::Keeper, &[]); 7], wait_n: 0, heard: [0; VOICES.len()], last: [255; VOICES.len()] } }
    pub(super) fn close(&mut self) { self.open = false; self.wait_n = 0; }
    fn full(&self) -> bool { self.seen >= self.leaf.letters() as f32 }
    fn more(&self) -> bool { self.leaf.next > 0 || self.at + 1 < self.speech.len() || self.wait_n > 0 }
}
impl Game {
    /// Somebody speaks: each text gets a box, or more if it is long. Whatever was being said gives way.
    pub(super) fn speak(&mut self, who: Who, s: Speech) { self.talk.wait_n = 0; self.begin(who, s); let i = &self.prev; self.talk.led = abs(i.x) + abs(i.y) > 0.1; self.talk.away = 0.; self.talk.tune = self.talk.sang < TUNE; self.talk.room = self.room; }
    /// The same, once the box is free.
    pub(super) fn speak_then(&mut self, who: Who, s: Speech) { if !self.talk.open { self.speak(who, s); } else if let Some(w) = self.talk.wait.get_mut(self.talk.wait_n) { *w = (who, s); self.talk.wait_n += 1; } }
    /// Says one of these: the first that is true now and has not been heard yet, so put what is news at the top. When all have been heard, they come round again, but never the same one twice in a row.
    pub(super) fn chat(&mut self, who: Who, all: &[(bool, Speech)]) {
        let w = who as usize; let first = self.talk.heard[w] == 0 && self.talk.last[w] == 255 && self.resume;
        // What was heard before the game was last switched off is not kept, so then half of what is true already counts as known: else every day would begin with the same words.
        if first { let r = self.rng.next() >> 7; self.talk.heard[w] = all.iter().take(16).enumerate().fold(0, |m, (k, (on, _))| m | (*on as u16) << k) & r as u16; }
        let t = &mut self.talk; let find = |not: u16| all.iter().take(16).enumerate().position(|(k, (on, _))| *on && not >> k & 1 == 0);
        let last = if t.last[w] < 16 { 1u16 << t.last[w] } else { 0 }; let k = find(t.heard[w]).or_else(|| { t.heard[w] = 0; find(last) }).or_else(|| find(0));
        if let Some(k) = k { t.heard[w] |= 1 << k; t.last[w] = k as u8; self.speak(who, all[k].1); }
    }
    /// Is somebody speaking in the box?
    pub fn talking(&self) -> bool { self.talk.open }
    /// Is the box to be seen? The map and the other pages go over it, and it waits for them.
    pub(super) fn talk_up(&self) -> bool { self.talk.open && self.page == 0 }
    /// Is anything being said at all, in the box or in the small line?
    pub(super) fn saying(&self) -> bool { self.talk.open || self.msg_t > 0. }
    fn begin(&mut self, who: Who, s: Speech) { self.talk.who = who; self.talk.speech = s; self.talk.at = 0; self.talk.open = !s.is_empty(); self.talk.top = false; self.talk.wrong = 1.; self.leaf(0); }
    fn leaf(&mut self, from: usize) { let l = lay(self.talk.speech.get(self.talk.at).copied().unwrap_or(""), from, &self.name[..self.name_n.max(1)]); let t = &mut self.talk; t.from = from; t.leaf = l; t.seen = 0.; t.t = 0.; t.rest = 0.; }
    /// On to the next box, or the end.
    fn turn_leaf(&mut self) {
        let t = &mut self.talk; if t.leaf.next > 0 { let n = t.leaf.next as usize; self.leaf(n); } else if t.at + 1 < t.speech.len() { t.at += 1; self.leaf(0); }
        else if t.wait_n > 0 { let (w, s) = t.wait[0]; t.wait.copy_within(1.., 0); t.wait_n -= 1; self.begin(w, s); } else { t.open = false; }
    }
    /// One step of the box. True when this press of E was for it, and for nothing else.
    pub(super) fn talk_step(&mut self, dt: f32, i: &Input, act: bool, back: bool, fresh: bool) -> bool {
        let t = &mut self.talk; t.sang = if i.notes != 0 { 0. } else { (t.sang + dt).min(99.) }; if t.sang >= TUNE { t.tune = false; }
        if !t.open { return false; } let moving = abs(i.x) + abs(i.y) > 0.1; if moving { t.away += dt; } else { t.away = 0.; t.led = false; }
        // It waits under the map and the other pages. E puts those away and goes on listening, for behind them it would begin another talk and wipe out this one; and whoever walks off underneath has left.
        if self.page > 0 { if t.away > STEP_ON { t.close(); return false; } if act { self.page = 0; self.synth.play(Tone::Blip, 700., 0., 0.06, 0.2); } return act || fresh && self.act == Act::Shop; }
        // Races, lessons and the big scenes have words of their own, and nobody talks through a wall.
        if self.fun.run > 0 || self.talk.room != self.room || matches!(self.act, Act::Learn(_) | Act::Duel | Act::Cocoon | Act::Lull) { self.talk.close(); return false; }
        let t = &mut self.talk; t.t += dt;
        // On the whale's back one steers all the time, and she takes a while to say anything.
        let (was, all) = (t.seen as usize, t.leaf.letters());
        if if self.act == Act::Ride { t.away > 6. } else if t.led { t.rest > WALK_ON } else { t.away > STEP_ON } || fresh && t.t > 0.6 && !t.tune && self.act != Act::Shop { t.close(); return false; }
        // Pip's shelves wait until he has finished, so the keys that buy things only go on in what he says.
        if act || back || fresh && self.act == Act::Shop { if t.full() { self.turn_leaf(); } else { t.seen = all as f32; } return true; }
        if was < all {
            // A breath after a comma or the end of a sentence.
            let slow = was > 0 && matches!(t.leaf.letter(was - 1), b'.' | b'!' | b'?' | b','); t.seen = (t.seen + dt * if slow { QUICK * 0.2 } else { QUICK }).min(all as f32);
            let now = t.seen as usize; if now / 3 != was / 3 { let c = t.leaf.letter(now.min(all) - 1); if c.is_ascii_alphanumeric() { let hz = VOICES[t.who as usize].hz * (0.94 + 0.03 * (c % 5) as f32); self.synth.play(Tone::Blip, hz, 0., 0.045, 0.09); } }
        } else { t.rest += dt; if t.rest > STAY + READ * all as f32 { self.turn_leaf(); } }
        false
    }
    /// Where the one who speaks is standing, if that is known.
    fn speaker(&self) -> Option<V3> {
        let w = self.talk.who; match w { Who::Keeper if self.room == 0 => Some(KEEPER), Who::Fern | Who::Pupils => Some(self.folk_at(0)), Who::Moss => Some(FOLK[1]), Who::Pip => Some(self.folk_at(2)), Who::Mallow | Who::Thimble | Who::Bodkin if self.room == 0 => Some(thistle::FOLKS[w as usize - Who::Mallow as usize]),
            Who::Titter | Who::Glim | Who::Tuft if self.room == 0 => Some(wood::nib_at(self, w as usize - Who::Titter as usize)), Who::Nib | Who::Dumple | Who::Loo if self.room == 0 => return Some(fen::seat_of(w as usize - Who::Nib as usize)), Who::Tale | Who::Whale | Who::Mope | Who::GreatMope | Who::Keeper => None, _ if self.room == 3 => Some(ending::SEAT),
            _ => path::HOSTS.into_iter().find(|h| w as u8 >= Who::Crumb as u8 && self.by(*h, 9.)) }.map(|p| if self.room == 0 { v3(p.x, self.world.floor(p.x, p.z), p.z) } else { p })
    }
    pub(super) fn talk_high(&self) -> bool { self.talk.top }
    /// How far the camera looks down while the box is at the bottom, so that everybody stands a little higher in the picture and keeps their feet.
    pub(super) fn talk_nod(&self, eye: V3, look: V3) -> f32 { if self.talk_up() && !self.talk.top && self.scene == Scene::Play && !matches!(self.act, Act::Ride | Act::Swing) { 0.075 * (eye - look).len() } else { 0. } }
    /// Top and height of the box, in the small picture's points.
    fn talk_at(&self, top: bool) -> (i32, i32) { let h = self.talk.leaf.rows().max(1) * 10 + 9; (if top { 24 } else { 131 - h }, h) }
    /// Picks the side of the picture where the box covers neither the pet nor the one who speaks. Called right before the words are drawn.
    #[inline(never)] pub(super) fn talk_place(&mut self, g: &Gfx) {
        if !self.talk_up() { return; }
        // The pet counts twice, and somebody far off not at all.
        let who = self.speaker().filter(|p| { let d = *p - self.pos; d.x * d.x + d.z * d.z < 30. }); let pet = 1.5 * stage_scale(self.stage) + self.mount as u8 as f32;
        // How many of the small picture's points of somebody are behind the box.
        let over = |top: bool, p: Option<V3>, tall: f32| { let Some(p) = p else { return 0. }; let (y, h) = self.talk_at(top); let (y0, y1) = ((y - 7) as f32, (y + h) as f32); let (a, b) = (g.project(p + v3(0., tall, 0.), rgb(0)), g.project(p, rgb(0))); if a.w <= 0. || b.w <= 0. || b.x < 0. || b.x > W as f32 { return 0f32; }
            let at = |y: f32| if MONO { (y - crate::gfx::TOP) / SF } else { y / SF }; (at(b.y).min(y1) - at(a.y).max(y0)).max(0.) };
        let hide = |top: bool| [over(top, Some(self.pos), pet), over(top, who, 1.7)];
        let (now, else_) = (hide(self.talk.top), hide(!self.talk.top)); let (here, there) = (now[0] * 2. + now[1], else_[0] * 2. + else_[1]); let t = &mut self.talk; t.hid = now;
        // Settled at once when the box comes up; later only if it stays that way, so that it does not hop about.
        if there + 2. < here { t.wrong += 0.04; if t.wrong > 0.5 { t.top = !t.top; t.wrong = 0.; t.hid = else_; } } else { t.wrong = 0.; }
    }
    #[inline(never)] pub(super) fn talk_box(&self, g: &mut Gfx) {
        let t = &self.talk; let v = &VOICES[t.who as usize]; let ink = rgb(0x181230); let white = rgb(0xfffaf0); let (y, h) = self.talk_at(t.top);
        g.panel(6, y, 228, h); if !v.name.is_empty() { let w = v.name.len() as i32 * 6 + 9; g.rect(13, y - 7, w + 2, 12, ink); g.rect(14, y - 6, w, 10, v.c); g.text_raw(v.name, 19, y - 5, 1, ink); }
        let mut left = t.seen as usize; for k in 0..ROWS { let s = t.leaf.row(k); let n = left.min(s.len()); left -= n; if n == 0 { break; } let (x, y) = (12, y + 7 + k as i32 * 10); if MONO { g.text_raw(&s[..n], x, y, 1, white); } else { g.text(&s[..n], x, y, 1, white); } }
        // There is more: a small arrow in the corner. Low enough to miss a line that is quite full. It stands still, for what stands still costs the Playdate nothing.
        if t.full() && t.more() { let (x, y) = (218, y + h - 3); g.rect(x - 2, y - 1, 13, 8, ink); g.rect(x, y, 9, 2, v.c); g.rect(x + 2, y + 2, 5, 2, v.c); g.rect(x + 4, y + 4, 1, 2, v.c); }
    }
    // ---- test hooks ----
    /// The words in the box, and whether they are all there; what the box covers is for the pictures.
    pub fn box_says(&self) -> Option<(&'static str, &'static str, bool)> { let t = &self.talk; if t.open { Some((VOICES[t.who as usize].name, &t.speech[t.at.min(t.speech.len() - 1)][t.from..], t.full())) } else { None } }
    /// How much of the pet and of the speaker the box covers, whether it is at the top, and how many speeches wait behind this one.
    pub fn box_hides(&self) -> ([f32; 2], bool, usize) { (self.talk.hid, self.talk.top, self.talk.wait_n) }
    /// No Mope comes along by itself.
    pub fn fun_quiet(&mut self) { self.fun.wait = 1e6; }
    /// Presses E until nobody speaks any more, as an impatient child does.
    pub fn hear_out(&mut self) { for _ in 0..60 { if !self.talk_up() { return; } self.update(1. / 30., &Input { action: true, ..Default::default() }); self.update(1. / 30., &Input::default()); } }
    pub fn setup_speech(&mut self, who: usize, s: Speech) { let all = [Who::Keeper, Who::Fern, Who::Moss, Who::Pip]; self.speak(all[who % 4], s); }
}
