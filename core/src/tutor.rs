//! How the instrument teaches itself: a tiny play-along after hatching, one big key at a time in every lesson, and small marks that say "berries" and "music here".
use super::*;

/// The first notes anyone plays, rising: a few different keys, and no song begins like them by accident.
const ALONG: [u8; 4] = [0, 2, 3, 4];
/// Seconds of silence after which the wanted note is hummed once more.
const PATIENCE: f32 = 4.;
/// In `Input::notes` on the Playdate: B is down and turns the buttons into notes.
pub const HELD: u8 = 0x80;
const BERRIES: [u8; 7] = [0x10, 0x18, 0x24, 0x77, 0x77, 0x77, 0x22]; const MUSIC: [u8; 7] = [0x7c, 0x7c, 0x44, 0x44, 0x66, 0x77, 0x33];

/// None of it is saved but `knows`, in the top bit of the byte that holds the songs, and that only until the first song is known.
pub struct Tutor {
    /** The notes have been played once: no more play-alongs. */ pub knows: bool,
    /** The play-along is up; its next note; how far it has slid in; how often it came, and seconds until it may again. */ on: bool, at: usize, show: f32, tries: u8, wait: f32,
    /** Metres walked since hatching, seconds stood still, and which notes have been tried. */ walked: f32, still: f32, tried: u8, /** Mopes cheered up when last looked at. */ cheered: u8,
    /** Seconds since the player's last note, since a wrong one, and for which the wanted key blinks; hums without an answer. */ quiet: f32, wrong: f32, blink: f32, hums: u8,
    /** Seconds B has been down on the Playdate; it runs out quickly once let go, so that the cross does not flicker. */ held: f32,
}
impl Tutor { pub const NEW: Tutor = Tutor { knows: false, on: false, at: 0, show: 0., tries: 0, wait: 0., walked: 0., still: 0., tried: 0, cheered: 0, quiet: 0., wrong: 9., blink: 0., hums: 0, held: 0. }; }

impl Game {
    /// B held on the Playdate is no key of its own: the rest of the game never hears of it.
    pub(super) fn holds_notes(&mut self, dt: f32, i: &mut Input) { if MONO { self.tutor.held = if i.notes & HELD != 0 { self.tutor.held + dt } else { (self.tutor.held.min(0.6) - dt).max(0.) }; i.notes &= !HELD; } }
    fn cross_up(&self) -> bool { MONO && self.tutor.held > 0.25 && self.act == Act::Free }
    fn hum(&mut self, n: usize, from: V3) { self.note_flash[n] = 1.; self.synth.play(Tone::Chime, SCALE[n], 0., 0.9, 0.35); self.burst(from, 3, NOTE_COL[TONE[n]], 0.7); self.tutor.blink = 1.2; self.tutor.quiet = 0.; self.tutor.hums = self.tutor.hums.saturating_add(1); }
    /// Each step of play: is it a good moment for a play-along, and does the one that is up still fit?
    pub(super) fn tutoring(&mut self, dt: f32, i: &Input) {
        let t = &mut self.tutor; t.wrong += dt; t.blink = (t.blink - dt).max(0.); t.wait -= dt;
        if let Act::Learn(s) = self.act { if self.act_t < 3.4 { self.tutor.quiet = 0.; self.tutor.hums = 0; } else { self.tutor.quiet += dt; if self.tutor.quiet > PATIENCE { let c = STONES[s as usize]; if self.tutor.hums < 5 { self.hum(SONGS[s as usize][self.learn_i.min(5)] as usize, c + v3(0., 1.9, 0.)); } else { self.tutor.quiet = 0.; self.tutor.blink = 1.2; } } } }
        if t_over(self) { self.tutor.on = false; self.tutor.show = 0.; return; }
        let t = &mut self.tutor; let go = i.x != 0. || i.y != 0. || i.jump; if go { t.still = 0.; t.walked += sqrt(self.vel.x * self.vel.x + self.vel.z * self.vel.z) * dt; } else { t.still += dt; }
        // A Mope teaches just as well: it shows its notes itself, and gets the big key while it is new to the player.
        if self.fun.cheered != t.cheered { if self.fun.cheered > t.cheered { t.knows = true; } t.cheered = self.fun.cheered; }
        let mope = self.mope_wants().is_some(); let free = self.room == 0 && self.act == Act::Free && self.page == 0 && !self.mount && self.fun.run == 0 && self.near() == Near::None && !self.hold_here();
        let by = |c: V3| { let d = c - self.pos; d.x * d.x + d.z * d.z < 49. }; let good = by(KEEPER) || STONES.iter().any(|s| by(*s)); let calm = self.quiet_after();
        let t = &mut self.tutor;
        if t.on {
            t.quiet += dt; let left = !free || mope || t.still == 0. && self.speed > 1.; let bored = t.hums > 3;
            if left || bored { t.on = false; t.tries += 1; t.wait = if left { 25. } else { 60. }; } else if t.quiet > PATIENCE { let q = self.pos + v3(0., 1.35, 0.); self.hum(ALONG[self.tutor.at] as usize, q); }
        } else if free && !mope && t.tries < 6 && t.wait <= 0. && t.walked > 10. && self.scene_t > 12. && t.still > if good { 1.2 } else { 3. } && self.msg_t <= 0. && calm {
            t.on = true; t.at = 0; t.hums = 0; self.hum(ALONG[0] as usize, self.pos + v3(0., 1.35, 0.));
        }
        let t = &mut self.tutor; let up = t.on || mope && free && t.still > 0.6; t.show = clamp(t.show + if up { dt * 3. } else { -dt * 3. }, 0., 1.);
    }
    /// The player played a note while free to walk about.
    pub(super) fn tutor_note(&mut self, n: usize) {
        if t_over(self) { return; } self.tutor.tried |= 1 << n;
        if !self.tutor.on { if self.tutor.tried.count_ones() > 3 { self.tutor.knows = true; self.dirty = true; } return; }
        let t = &mut self.tutor; t.hums = 0; t.still = t.still.max(0.1);
        if ALONG[t.at] as usize != n { t.wrong = 0.; t.quiet = PATIENCE - 0.9; return; }
        t.at += 1; t.quiet = 0.; t.blink = 0.; let done = t.at == ALONG.len(); let p = self.pos;
        // The pet answers with a hop and the same note, an octave up.
        self.happy = self.happy.max(1.2); self.synth.play(Tone::Chime, SCALE[n] * 2., 0., 0.7, 0.16); self.burst(p + v3(0., 1.2, 0.), 6, NOTE_COL[TONE[n]], 1.); if self.grounded { self.vel.y = 2.2; self.grounded = false; }
        if done { self.tutor.on = false; self.tutor.knows = true; self.dirty = true; self.love(0.1, 3.); self.burst(p + v3(0., 1., 0.), 20, rgb(0xffe9a0), 1.8); for (k, q) in [0usize, 2, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[q], 0., 1.4 + 0.3 * k as f32, 0.18); } self.say("You made music!", ""); self.then("Humming stones teach you songs"); }
    }
    /// A note played in a lesson. A wrong one costs nothing: the stone hums the right one again. True once the song is complete.
    pub(super) fn lesson_note(&mut self, s: usize, n: usize) -> bool {
        if self.act_t < 3.4 { self.act_t = 9.; self.learn_i = 0; } let t = &mut self.tutor; t.hums = 0; t.blink = 0.;
        if SONGS[s][self.learn_i.min(5)] as usize == n { self.learn_i += 1; t.quiet = 0.; t.wrong = 9.; } else { t.wrong = 0.; t.quiet = PATIENCE - 0.9; }
        self.learn_i > 5
    }

    /// For checks: is the play-along up, its next note, does the player know the notes; free to begin, metres walked, seconds still.
    pub fn tutor_state(&self) -> (bool, usize, bool, [bool; 4], f32, f32) { let t = &self.tutor; (t.on, t.at, t.knows, [self.near() == Near::None, self.hold_here(), self.mope_wants().is_some(), self.quiet_after()], t.walked, t.still) }

    // ---- pictures ----
    /// The panel of a lesson: what to press next, as large as fits, and the whole tune beside it.
    pub(super) fn lesson(&self, g: &mut Gfx, song: &[u8], hum: bool, at: f32, col: V3) {
        let all = song.len(); let n = if hum { clamp(floor(at) + 1., 0., all as f32) as usize } else { all }; let wrong = !hum && self.tutor.wrong < 2.;
        g.panel(6, 76, 202, 58);
        g.text_c(match (hum, !MONO && self.mute) { (true, true) => "watch... (M: hear it)", (true, _) => "listen...", _ if wrong => "nearly! this one:", (_, true) => "now you! (M: sound on)", _ => "now you play it!" }, 80, 1, if wrong { rgb(0xfffaf0) } else { col });
        let k = if hum { n.wrapping_sub(1) } else { self.learn_i }; if k < all {
            let q = song[k] as usize; if MONO { g.text(if hum { "" } else if self.tutor.held > 0.1 { "press" } else { "hold B" }, if self.tutor.held > 0.1 { 17 } else { 14 }, 90, 1, rgb(0xfffaf0)); }
            self.cap(g, 14, if MONO { 100 } else { 92 }, 36, if MONO { 30 } else { 36 }, q, hum || self.lit_now(), if MONO { 3 } else { 4 });
        }
        staff(g, 58, 94, 144, 5);
        for k in 0..n {
            let b = if hum { if k + 1 == n { 1. } else { 0.6 } } else if k < self.learn_i { 1. } else if k == self.learn_i { 0.45 + 0.2 * sin(self.t * 6.) } else { 0.22 };
            score_note(g, 82 + k as i32 * 20, 94, 5, song[k] as usize, b);
        }
    }
    /// Does the wanted key shine at this moment? It breathes slowly, and blinks when the player seems to be stuck.
    fn lit_now(&self) -> bool { let k = self.t * if self.tutor.blink > 0. { 5. } else { 1.2 }; k - floor(k) < if self.tutor.blink > 0. { 0.5 } else { 0.75 } }
    /// One key as a big button in the colour of its note.
    fn cap(&self, g: &mut Gfx, x: i32, y: i32, w: i32, h: i32, n: usize, lit: bool, sc: i32) {
        let c = NOTE_COL[TONE[n]]; let ink = rgb(0x181230); let k = &KEYS[n..n + 1];
        g.rect(x + 1, y, w - 2, h, if lit { rgb(0xfffaf0) } else { c * 0.6 }); g.rect(x, y + 1, w, h - 2, if lit { rgb(0xfffaf0) } else { c * 0.6 });
        let (face, mark) = if MONO { if lit { (rgb(0xffffff), rgb(0)) } else { (rgb(0), rgb(0xffffff)) } } else { (if lit { c } else { c * 0.72 }, ink) };
        g.rect(x + 2, y + 2, w - 4, h - 4, face); g.text_raw(core::str::from_utf8(k).unwrap_or(""), x + (w - 5 * sc + 1) / 2, y + (h - 7 * sc + 1) / 2, sc, mark);
    }
    /// The bottom of the picture while notes are being learned or played. True if it is taken.
    #[inline(never)]
    pub(super) fn tutor_hud(&self, g: &mut Gfx) -> bool {
        let white = rgb(0xfffaf0); let played = self.hist_t < 3. && self.hist[5] < 5;
        if self.tutor.show > 0. && self.act == Act::Free {
            let mope = self.mope_wants(); let (n, at, all) = mope.unwrap_or((ALONG[self.tutor.at.min(3)] as usize, self.tutor.at.min(3), 4)); let y = 92 + ((1. - self.tutor.show) * 46.) as i32;
            g.panel(56, y, 124, 42); g.text(if mope.is_some() { "Cheer it up!" } else if self.tutor.wrong < 2. { "nice! now:" } else { "Play along!" }, 63, y + 4, 1, rgb(0xffd878));
            let held = self.tutor.held > 0.1; g.text(if !MONO { "press" } else if held { "and press" } else { "hold B" }, 63, y + 14, 1, white); if MONO && !held { g.text("and press", 63, y + 23, 1, white); } if !MONO && self.mute { g.text("M: sound on", 63, y + 23, 1, rgb(0xb8b4d8)); }
            for k in 0..all { let x = 63 + k as i32 * 10; g.rect(x, y + 33, 6, 6, rgb(0xb8b4d8)); g.rect(x + 1, y + 34, 4, 4, if k < at { rgb(0xffd878) } else { rgb(0x2a2248) }); }
            self.cap(g, 141, y + 5, 33, 32, n, self.lit_now(), if MONO { 3 } else { 4 }); return true;
        }
        if self.cross_up() {
            // The cross and the A button as they lie under the thumbs, and beside them what has been played.
            let staves = played && self.hist[4] < 5 && !self.mope_by(); g.panel(4, 86, if staves { 206 } else { 80 }, 48);
            for (n, x, y) in [(2, 26, 89), (1, 10, 103), (3, 42, 103), (0, 26, 117), (4, 65, 103)] { self.cap(g, x, y, 15, 13, n, self.note_flash[n] > 0.25, 1); }
            if staves { staff(g, 84, 94, 120, 5); for k in 0..6 { let n = self.hist[k] as usize; if n < 5 { score_note(g, 104 + k as i32 * 17, 94, 5, n, 1.); } } } return true;
        }
        // The five keys in a row, for whoever has just found out that they make music.
        if !MONO && self.learned == 0 && played && self.act == Act::Free && self.hist_t < 2.6 { let y = 113 + (smooth(2.1, 2.6, self.hist_t) * 22.) as i32; g.panel(70, y - 3, 100, 23); for n in 0..5 { self.cap(g, 75 + n as i32 * 18, y, 17, 17, n, self.note_flash[n] > 0.15, 1); } return true; }
        false
    }
    /// Small marks over things out in the land: berries when the pet is hungry, music where the first song can be learned.
    #[inline(never)]
    pub(super) fn leads(&self, g: &mut Gfx) {
        if self.room > 0 || self.act != Act::Free || self.fun.run > 0 { return; } let flat = |c: V3| { let d = c - self.pos; d.x * d.x + d.z * d.z };
        if self.learned == 0 && self.stage > 0 { let mut best = (1600f32, STONES[0]); for s in STONES { if flat(s) < best.0 { best = (flat(s), s); } } if best.0 < 1600. && best.0 > 9. { self.mark(g, best.1, 2.5, &MUSIC, [rgb(0xffe27a); 2], false); } }
        let b = self.ripe(); if self.berry_time() && flat(b) < 1600. && flat(b) > 6. { self.mark(g, b, 2.0, &BERRIES, RED, true); }
    }
    /// Hungry, and there is a ripe bush to go to.
    pub(super) fn berry_time(&self) -> bool { self.tummy < 0.35 && { let b = self.ripe(); BUSHES.iter().zip(&self.fruit).any(|(c, f)| *c == b && *f >= 1.) } }
    /// A small picture bobbing over a place, or if `edge`, at the side of the picture where one has to turn to see it.
    fn mark(&self, g: &mut Gfx, c: V3, up: f32, rows: &[u8; 7], cols: [V3; 2], edge: bool) {
        let p = v3(c.x, self.world.floor(c.x, c.z) + up, c.z); let d = p - g.eye; let side = d.dot(g.rt); let q = g.project(p, cols[0]);
        let (x, y) = if q.w > 0. { ((q.x / SF) as i32 - 4, ((q.y - crate::gfx::TOP) / SF + 2. * sin(self.t * 3.)) as i32 - 8) } else { (if side > 0. { 999 } else { -999 }, 70) };
        if x < 4 || x > 228 { if !edge { return; } let y = 72; let x = if x < 4 { 14 } else { 219 }; badge(g, x, y, rows, cols); let s = if x < 100 { "<" } else { ">" }; g.text(s, if x < 100 { 5 } else { 230 }, y, 1, rgb(0xfffaf0)); return; }
        // The arrow to the next place has the left edge for itself.
        badge(g, x, y.clamp(if x < 30 { 62 } else { 16 }, 100), rows, cols);
    }
}
/// Whoever knows a song, or has played the notes once, needs no play-along.
fn t_over(g: &Game) -> bool { g.tutor.knows || g.learned != 0 }
const RED: [V3; 2] = [rgb(0x8fd070), rgb(0xff4a50)];
/// The sign for a ripe berry bush, as on the maps.
pub fn berries(g: &mut Gfx, x: i32, y: i32) { badge(g, x, y, &BERRIES, RED); }
/// Seven by seven pixels with a dark edge; the top three rows have a colour of their own.
fn badge(g: &mut Gfx, x: i32, y: i32, rows: &[u8; 7], c: [V3; 2]) {
    if put(g, x + 3, y + 3, if rows[0] == BERRIES[0] { Icon::BERRIES } else { Icon::MUSIC }, PLAIN) { return; }
    for pass in 0..2 { for (j, r) in rows.iter().enumerate() { for i in 0..7 { if r >> i & 1 == 1 { let (x, y) = (x + i, y + j as i32); if pass == 0 { g.rect(x - 1, y - 1, 3, 3, rgb(0x181230)); } else { g.rect(x, y, 1, 1, c[(j > 2) as usize]); } } } } }
}
