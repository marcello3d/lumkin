//! The lamp and the last good night: the small ending when the lamp comes alight, the lesson in humming, the far lights,
//! Lantern Lull from the top of the tower with every land answering, and what the lamp did that night.
//! All of it happens in `Act::Lull`; `End::part` says which. While it lasts nothing else is drawn but the land and what is on stage here.
use super::*;

const LULL: u8 = 0; const LAMP: u8 = 1; const LESSON: u8 = 2; const SHOW: u8 = 3;
/// Which part is on, its clock, whether that clock is hurrying to the next line, how long the last note (or the lesson's hum) has been held,
/// seconds since a land answered, which way the view is turned, the last note chosen, the shot last seen, the season to go back to (9: none), and seconds since this part began.
pub struct End { part: u8, t: f32, rush: bool, held: f32, ring: f32, wrong: f32, turn: f32, note: u8, shot: u8, season: u8, age: f32, /** The hum has only now been learned, not hummed again. */ pub(super) first: bool }
impl End { pub const fn new() -> End { End { part: LULL, t: 0., rush: false, held: 0., ring: 99., wrong: 99., turn: 0., note: 4, shot: 0, season: 9, age: 0., first: false } } }

/// The great ring: the order in which the lands answer. Glassmere is the last, for the note the player chooses.
const ROUND: [usize; 7] = [CRAG, THISTLE, WOOD, FEN, DUNES, SHARD, GLASS];
/// By the fire at home.
pub(super) const SEAT: V3 = v3(1.35, 0., -1.15);
/// The very spot where the game begins.
const SPOT: V3 = v3(-2.6, 0., 2.6);
/// How finely the crowd at the party is drawn, near and far.
const FINE: f32 = 9.; const ROUGH: f32 = 700.;
/// How fast the view turns once round the whole horizon, so that the far lights can be counted.
const ROUND_IN: f32 = TAU / 12.8;
/// Seconds of humming in the lesson; seconds the last note is held at least, and after which it ends by itself.
const HUMMED: f32 = 2.4; const LEAST: f32 = 2.4; const MOST: f32 = 9.;

/// What is said: when, how long it stays at least, and one or two lines, which come from `story/story.json`. `@` is the pet's name, `#` how many far lights burn.
/// The Keeper wrote it all down, so what is said here answers what the neighbors have said on the way: see `voices/story.rs`.
use crate::story;
type Cue = (f32, f32, [&'static str; 2]);
static LAMP_CUES: [Cue; 8] = [(0., 2.4, story::LAMP_SCENE[0]), (LOOK, 2.8, story::LAMP_SCENE[1]), (CURL, 2.6, story::LAMP_SCENE[2]), (12.7, 1.6, story::LAMP_SCENE[3]), (TURN, 1.6, story::LAMP_SCENE[4]),
    (17., 3.2, story::LAMP_SCENE[5]), (22.2, 3.4, story::LAMP_SCENE[6]), (27.4, 0., story::LAMP_SCENE[7])];
static SHOW_CUES: [Cue; 18] = [(0., 2.8, story::SHOW_SCENE[0]), (4.8, 2.6, story::SHOW_SCENE[1]), (9., 2.6, story::SHOW_SCENE[2]), (12.4, 3., story::SHOW_SCENE[3]),
    (20., 3., story::SHOW_SCENE[4]), (24.4, 3.6, story::SHOW_SCENE[5]), (30.4, 3.2, story::SHOW_SCENE[6]), (35., 3., story::SHOW_SCENE[7]),
    (39., 3.2, story::SHOW_SCENE[8]), (44., 3.6, story::SHOW_SCENE[9]), (50., 3., story::SHOW_SCENE[10]), (55., 3.4, story::SHOW_SCENE[11]),
    (60.4, 3., story::SHOW_SCENE[12]), (65., 3., story::SHOW_SCENE[13]), (69.6, 4., story::SHOW_SCENE[14]), (76.4, 3., story::SHOW_SCENE[15]), (THE_END, 3.2, story::SHOW_SCENE[16]), (LAST, 0., story::SHOW_SCENE[17])];
/// The lamp scene: the Keeper points at the light, the Great Mope curls up, the view turns round the horizon.
const LOOK: f32 = 4.6; const CURL: f32 = 9.6; const TURN: f32 = 14.6;
/// Where each shot begins. The sixth has three pictures.
const CUTS: [f32; 9] = [0., 9., 20., 39., 50., 60.4, 65., 69.6, 76.4];
const THE_END: f32 = 84.; const LAST: f32 = 99.; const CREDITS: f32 = 100.;

#[allow(dead_code)]
impl Game {
    // ---- beginning and leaving ----
    fn curtain_up(&mut self, part: u8) {
        self.set(Act::Lull); self.page = 0; self.msg_t = 0.; self.whale_t = 0.; self.fade = 1.; self.end = End { part, ..End::new() }; self.happy = 0.; self.idle = 0.; self.speed = 0.; self.grounded = true; self.feather = 0.;
        for q in self.parts.iter_mut() { q.life = 0.; } self.world.refresh();
    }
    /// Called whenever the act ends, however it ends.
    pub(super) fn curtain_down(&mut self) { if self.end.season < 9 { self.season_is(self.end.season); self.end.season = 9; } self.cut = true; self.world.refresh();
        // Nobody is left standing on the roof.
        if self.pos.y > self.world.floor(self.pos.x, self.pos.z) + 1. { self.pos = self.foot(); self.safe = self.pos + v3(0., 0.5, 0.); self.vel = V3::default(); } }
    fn season_is(&mut self, s: u8) { self.world.season = s; self.world.prev = s; self.world.wave = WAVE_MAX; self.world.refresh(); }
    /// The season it really is, for saving, whatever is on stage.
    pub(super) fn true_season(&self) -> u8 { if self.end.season < 9 { self.end.season } else { self.world.season } }
    /// The foot of the tower, on the side of the meadow; and the top of its roof.
    fn foot(&self) -> V3 { let (x, z) = (TOWER.x + 0.3, TOWER.z + 2.5); v3(x, self.world.floor(x, z), z) }
    fn base(&self) -> V3 { v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z), TOWER.z) }
    fn end_spot(&self) -> V3 { v3(SPOT.x, self.world.floor(SPOT.x, SPOT.z), SPOT.z) }
    fn step_off(&mut self) { self.set(Act::Free); self.pos = self.foot(); self.safe = self.pos + v3(0., 0.5, 0.); self.vel = V3::default(); self.yaw = 0.; self.cam_yaw = PI; self.fade = 0.8; self.grounded = true; }
    /// The lamp has just come alight.
    pub(super) fn lamp_lit(&mut self) { self.curtain_up(LAMP); self.lit_t = 5.; self.day = 0.66; self.pos = self.foot(); self.yaw = 0.; }
    pub(super) fn hum_start(&mut self) { self.curtain_up(LESSON); self.pos = self.perch(); self.yaw = 0.3; self.say("Hold one key and hum with me", ""); self.msg_t = 5.; }
    pub(super) fn lull_start(&mut self) {
        self.curtain_up(LULL); self.learn_i = 0; if !(self.day > 0.44 && self.day < 0.86) { self.day = 0.44; }
        self.pos = self.base() + v3(0., 4.35, 0.); self.end.turn = self.way(CRAG); self.yaw = self.end.turn; self.say("Say good night with the lamp", ""); self.msg_t = 6.;
    }
    /// The way from the tower to a land.
    fn way(&self, k: usize) -> f32 { let p = self.light_at(k); atan2(p.x - TOWER.x, p.z - TOWER.z) }

    // ---- one step ----
    /// `any` is true when some key has just gone down.
    pub(super) fn lulling(&mut self, dt: f32, i: &Input, any: bool, leave: bool) {
        self.end.ring += dt; self.end.wrong += dt; self.end.age += dt; let humming = self.path.hum > 0.05 && i.notes != 0;
        match self.end.part {
            LULL => {
                self.end.t += dt; if self.day < 0.66 { self.day += dt * 0.05; }
                if leave && self.end.age > 1. { self.step_off(); self.say("Come back when you are ready", ""); return; }
                // The view stays with the land that has just answered, then turns to the next.
                let k = if self.end.ring < 1.9 && self.learn_i > 0 && self.learn_i < 7 { self.learn_i - 1 } else { self.learn_i.min(6) }; let to = wrap_angle(self.way(ROUND[k]) - self.end.turn); self.end.turn = wrap_angle(self.end.turn + to * (dt * 2.6).min(1.)); self.yaw = self.end.turn;
                if self.learn_i > 0 && self.end.ring > 0.6 && self.end.ring - dt <= 0.6 { let k = self.learn_i - 1; let n = SONGS[2][k.min(5)] as usize; self.synth.play(Tone::Chime, SCALE[n], 0., 2.6, 0.13); let p = self.light_at(ROUND[k]); let c = rgb(REGIONS[ROUND[k]].ink); for a in 0..14 { let a = a as f32 * 0.45; let v = v3(cos(a) * 9., 5. + 5. * self.rng.f(), sin(a) * 9.); self.part(p, v, c.lerp(rgb(0xffe0a0), 0.5), 1.5, 2.); } }
                if self.end.wrong > 0.7 && self.end.wrong - dt <= 0.7 && self.learn_i < 6 { let n = SONGS[2][self.learn_i] as usize; self.note_flash[n] = 1.; self.synth.play(Tone::Chime, SCALE[n], 0., 1.2, 0.35); }
                if self.learn_i == 6 && self.end.ring > 2.4 && self.end.ring - dt <= 2.4 && self.end.held <= 0. { self.say("One more. Hold any note you like", ""); self.msg_t = 9.; }
                if self.learn_i == 6 && self.end.ring > 1.4 {
                    if humming { if (self.end.held * 2.) as i32 != ((self.end.held + dt) * 2.) as i32 { let n = self.path.hum_n as usize % 5; self.synth.play(Tone::Chime, SCALE[n] * 2., 0., 2., 0.08); } self.end.held += dt; self.end.note = self.path.hum_n % 5; self.happy = 0.5; if self.end.held > 0.8 && self.msg_t > 0.4 { self.msg_t = 0.4; } }
                    else if self.end.held > 0.2 && self.end.held < LEAST && self.msg_t <= 0. { self.say("Lovely! Hold it a little longer", ""); }
                    if self.end.held >= MOST || self.end.held >= LEAST && !humming { let n = self.end.note; self.curtain_up(SHOW); self.end.note = n; self.set_stage(); }
                }
            }
            LESSON => {
                self.end.t += dt; if self.day < 0.5 || self.day > 0.9 { self.end.shot = 1; }
                if leave && self.end.age > 1. { self.step_off(); self.say("Come back and hum when you like", ""); return; }
                if self.end.held < HUMMED {
                    if humming { let was = self.end.held; self.end.held += dt; self.happy = 0.5; if (was * 2.) as i32 != (self.end.held * 2.) as i32 { let n = self.path.hum_n as usize % 5; self.synth.play(Tone::Whale, SCALE[n] * 0.25, 0., 1.1, 0.16); }
                        if self.end.held >= HUMMED { self.end.t = 0.; self.end.first = !self.can(HUM); self.learn(HUM); self.path.can |= HUM; self.say("Mmmmm! That is the Long Hum", ""); self.msg_t = 5.; } }
                    // Letting go loses a little, never all of it.
                    else { self.end.held = (self.end.held - dt * 0.4).max(0.); if self.msg_t <= 0. { self.say("Hold one key and hum with me", ""); self.msg_t = 4.; } }
                } else if self.end.t > 3.6 || any && self.end.t > 1.8 { self.step_off(); self.hum_learned(); }
            }
            p => {
                let cues: &[Cue] = if p == LAMP { &LAMP_CUES } else { &SHOW_CUES }; let was = self.end.t;
                if was >= CREDITS { self.end.t += dt; if any && self.end.t > CREDITS + 3. { self.new_morning(); } return; }
                let k = cues.iter().rposition(|c| c.0 <= was).unwrap_or(0); let next = cues.get(k + 1).map_or(LAST, |c| c.0);
                // A key makes time hurry on to the next line, once this one has had its due: everything is still seen.
                if any && was - cues[k].0 > cues[k].1 { self.end.rush = true; }
                let mut now = was + dt * if self.end.rush { 7. } else { 1. }; if now >= next { if self.end.rush { now = next; } self.end.rush = false; }
                if p == SHOW && now >= LAST { now = LAST; if any && was >= THE_END + 3. { self.end.t = CREDITS; return; } }
                self.end.t = now; self.music(was, now); self.set_stage();
                if p == LAMP && now >= 27.4 { self.hum_start(); self.fade = 0.5; }
                if p == SHOW && now >= CUTS[8] && !self.can(ENDED) { self.path.can |= ENDED; self.dirty = true; }
            }
        }
    }
    /// A right note is answered by the next land; a wrong one is simply hummed again.
    pub(super) fn lull_note(&mut self, n: usize) {
        if self.end.part != LULL || self.learn_i > 5 || self.end.t < 0.6 { return; }
        if SONGS[2][self.learn_i] as usize == n { self.learn_i += 1; self.end.ring = 0.; self.end.wrong = 99.; self.msg_t = self.msg_t.min(0.3); let q = self.pos + v3(0., 1., 0.); self.burst(q, 6, NOTE_COL[TONE[n]], 1.); if self.learn_i == 6 { self.path.hum = 0.; } }
        else { self.end.wrong = 0.; self.say("Nearly! Listen once more", ""); }
    }
    /// Lantern Lull, slowly, on chimes, and the few other sounds. Nothing depends on hearing them.
    fn music(&mut self, was: f32, now: f32) {
        if self.end.rush { return; }
        let hit = |t: f32| was < t && now >= t || t == 0. && was == 0.; let mut play = |n: usize, up: f32, secs: f32, v: f32| self.synth.play(Tone::Chime, SCALE[n] * up, 0., secs, v);
        let mut tune = |from: f32, gap: f32, up: f32, v: f32| for (k, n) in SONGS[2].iter().enumerate() { if hit(from + k as f32 * gap) { play(*n as usize, up, 2.8, v); if k & 1 == 0 { play(0, up * 0.5, 3.2, v * 0.6); } } };
        if self.end.part == LAMP { tune(9.9, 1.25, 1., 0.18); if hit(LOOK + 0.8) { for n in [0, 2, 4] { play(n, 1., 2.6, 0.14); } } return; }
        tune(0.6, 0.95, 1., 0.2); tune(22., 2.3, 1., 0.2); tune(60.6, 1.5, 1., 0.18); tune(69.8, 1., 2., 0.08); tune(77., 1.2, 1., 0.14);
        let last = self.end.note as usize % 5; if hit(6.4) { play(last, 1., 3., 0.2); } if hit(7.6) { for n in [0, 2, 4] { play(n, 1., 3., 0.13); } } if hit(37.4) { play(0, 1., 3.4, 0.24); }
        for (k, n) in [0usize, 2, 3, 4].into_iter().enumerate() { if hit(39.3 + 0.16 * k as f32) { play(n, 1., 2.4, 0.2); } } if hit(50.6) { play(1, 1., 2.4, 0.18); } if hit(55.4) { play(3, 1., 2.6, 0.18); play(0, 1., 2.6, 0.14); } if hit(THE_END + 1.) { play(last, 2., 4., 0.16); }
        if hit(9.6) { self.synth.play(Tone::Whale, 130., 70., 3., 0.45); } if hit(25.) { self.synth.play(Tone::Whale, 105., 20., 2.6, 0.2); } if hit(66.) { self.synth.play(Tone::Whale, 98., 0., 3., 0.14); }
    }
    /// The next day, at home, with everything kept.
    fn new_morning(&mut self) {
        self.set(Act::Free); self.day = 0.9999; self.pos = self.end_spot(); self.safe = self.pos + v3(0., 0.5, 0.); self.vel = V3::default(); self.yaw = 0.6; self.cam_yaw = 0.6 + PI; self.fade = 1.; self.happy = 3.; self.tummy = self.tummy.max(0.6); self.energy = 1.; self.joy = 1.; self.dirty = true; self.scene_t = 20.;
        self.speak(Who::Keeper, keeper::MORNING);
    }

    // ---- the evenings after ----
    /// After the ending, each evening another of the seven sits by the fire at home.
    fn visitor(&self) -> Option<usize> { if self.room == 3 && self.can(ENDED) && self.act != Act::Lull && self.day > 0.5 && self.day < 0.97 { Some(1 + self.days as usize % 7) } else { None } }
    /// They have something to say when the pet comes near, once each evening.
    pub(super) fn visit(&mut self) {
        let Some(k) = self.visitor() else { return }; let d = self.pos - SEAT;
        // Nobody walks through a guest.
        let r2 = d.x * d.x + d.z * d.z; if r2 < 0.64 { let k = 0.8 * inv_sqrt(r2.max(1e-4)); self.pos.x = SEAT.x + d.x * k; self.pos.z = SEAT.z + d.z.abs() * k; }
        if self.end.note == 100 + self.days || !self.quiet() || self.act != Act::Free || r2 > 8. { return; }
        self.end.note = 100 + self.days; self.happy = 1.5; self.guest_says(k);
    }
    #[inline(never)]
    pub(super) fn draw_visitor(&mut self, g: &mut Gfx) { if let Some(k) = self.visitor() { let near = self.pos - SEAT; let yaw = if near.dot(near) < 6. { atan2(near.x, near.z) } else { -0.35 }; self.guest(g, k, SEAT, yaw, 9., 0.6); } }

    // ---- where everyone is ----
    fn shot(&self) -> usize { CUTS.iter().rposition(|c| *c <= self.end.t).unwrap_or(0) }
    /// Time within the shot.
    fn u(&self) -> f32 { self.end.t - CUTS[self.shot()] }
    /// Puts pet, time of day and season where this moment needs them.
    fn set_stage(&mut self) {
        if self.end.part == LAMP { self.day = 0.66; self.happy = if self.end.t > TURN { 0. } else { 0.6 }; let (t, spot) = (self.end.t, self.end_spot()); self.pos = self.foot(); self.yaw = 0.;
            // It turns to look at the lamp, and shows its wings; then it flutters up and falls asleep on the softest of clouds.
            if t >= LOOK && t < CURL { self.pos = spot + v3(-0.55, 0., 0.); self.yaw = 0.15 + 2.35 * smooth(5.7, 6.5, t) * smooth(8.8, 8.1, t); self.flap = 0.42 * smooth(5.9, 6.5, t) * smooth(8.8, 8.2, t); }
            else if t >= CURL && t < TURN { let k = self.fly_in(); self.pos = (self.perch() + v3(3.6, -0.5, 1.0)).lerp(self.perch(), k) + v3(0., 0.7 * sin(PI * k), 0.); self.yaw = lerp(-1.2, 0.75, smooth(0.5, 1., k)); if k > 0. && k < 1. { self.flap = 0.25 + 0.22 * sin(self.t * 21.); } return; }
            self.pos.y = self.world.floor(self.pos.x, self.pos.z); return; }
        let s = self.shot(); let new = s as u8 != self.end.shot; self.end.shot = s as u8;
        self.day = [0.68, 0.67, 0.64, 0.68, 0.68, 0.68, 0.68, 0.68, 0.572][s]; if new { self.world.refresh(); for q in self.parts.iter_mut() { q.life = 0.; } }
        // That night it was winter.
        if s == 2 { if self.end.season == 9 { self.end.season = self.world.season; self.season_is(3); } } else if self.end.season < 9 { let k = self.end.season; self.end.season = 9; self.season_is(k); }
        let spot = self.end_spot(); let c = self.feast_at();
        (self.pos, self.yaw) = match s { 0 | 1 | 8 => (self.base() + v3(0., 4.35, 0.), self.yaw), 4 => (spot + v3(-0.55, 0., 0.), 0.15), 5 | 6 | 7 => (c + v3(0.2, 0., 1.0), 0.1), _ => (spot, 0.6) }; self.pos.y = if matches!(s, 0 | 1 | 8) { self.pos.y } else { self.world.floor(self.pos.x, self.pos.z) };
        if s < 2 { let e = self.scene_eye().0; self.yaw = if s == 0 { atan2(e.x - self.pos.x, e.z - self.pos.z) + PI } else { let w = self.guest_whale().t; atan2(w.x - self.pos.x, w.z - self.pos.z) }; }
        self.happy = if s >= 3 { 1. } else { 0. };
        // "That was me!"
        if s == 3 { let k = clamp(self.u() * 1.6 - 1.2, 0., 2.); if k > 0. && k < 2. { self.pos.y += 0.42 * abs(sin(PI * k)); self.flap = 0.35; } }
    }
    /// On the Great Mope's softest side, right beside its cheek; and how far the pet has come on its way there.
    fn perch(&self) -> V3 { self.base() + v3(1.02, 3.2 + 0.02 * sin(self.t * 1.5), 0.86) }
    fn fly_in(&self) -> f32 { smooth(10.9, 12.5, self.end.t) }
    /// The middle of the party, on the grass before the tower.
    fn feast_at(&self) -> V3 { let (x, z) = (-4.9, -1.5); v3(x, self.world.floor(x, z), z) }
    /// The whale: coming in low with friends on its back, hanging beside the tower that night, and crossing the moon.
    fn guest_whale(&self) -> M {
        let u = self.u(); let b = self.base(); match self.shot() {
            1 => { let f = clamp(u * (1. / 11.), 0., 1.); let f = 1. - (1. - f) * (1. - f); let (p0, p1, p2) = (b + v3(50., 17., 2.), b + v3(23., 3.6, 7.), b + v3(5.8, 3.9 + 0.2 * sin(self.t), -0.8)); let p = p0.lerp(p1, f).lerp(p1.lerp(p2, f), f); let d = p1.lerp(p2, f) - p0.lerp(p1, f); M::trans(p).ry(atan2(d.x, d.z)).rx(-0.05).rz(0.05 * sin(self.t * 0.8)) }
            2 => M::trans(b + v3(6.4, 4.3 + 0.25 * sin(self.t * 0.7), -2.5)).ry(-0.95).rx(0.1),
            _ => { // Across the moon, which hangs in the same place whoever looks.
                let e = self.scene_eye().0; let a = self.day * TAU + PI; let m = v3(cos(a) * 60., sin(a) * 34. + 8., 52.); let d = m.norm(); let side = v3(d.z, 0., -d.x).norm(); let p = e + d * 52. + side * (-26. + 2.8 * u) + v3(0., -1.2 + 0.5 * sin(self.t * 0.6), 0.); M::trans(p).ry(atan2(side.x, side.z)).rx(-0.08) }
        }
    }
    /// Where the camera stands, and what it looks at.
    fn scene_eye(&self) -> (V3, V3) {
        let up = v3(0., 1., 0.); let b = self.base(); let spot = self.end_spot(); let t = self.end.t;
        match self.end.part {
            LULL => { let d = v3(sin(self.end.turn), 0., cos(self.end.turn)); let r = v3(d.z, 0., -d.x); let p = b + up * 4.35; (p - d * 3.5 + r * 1.15 + up * 1.75, p + d * 8. + r * 1.15 + up * 0.35) }
            LESSON => (b + v3(1.8, 2.9, 6.0), b + v3(0.45, 3.65, 0.)),
            LAMP => if t < LOOK { let a = 0.2 + 0.09 * t; (b + v3(sin(a) * 9.6, 3.2, cos(a) * 9.6), b + up * 5.0) } else if t < CURL { let z = 4.2 + 0.08 * (t - LOOK); (spot + v3(-0.1, 1.1, z), spot + v3(-0.1, 1.75, 0.)) } else if t < TURN { let k = smooth(CURL + 0.4, 12.6, t); (b + v3(2.2, 2.6, 8.2).lerp(v3(1.7, 3.0, 5.2), k), b + v3(0.3, 4.6, 0.).lerp(v3(0.45, 3.55, 0.), k)) }
                else { let a = 0.9 + ROUND_IN * (t - TURN); (b + v3(-sin(a) * 6.2, 6.6, -cos(a) * 6.2), b + v3(sin(a) * 6., 4.6, cos(a) * 6.)) },
            _ => { let u = self.u(); match self.shot() {
                0 => { let a = 0.9 - 0.5 * u; (b + v3(sin(a) * 6.4, 6.9, cos(a) * 6.4), b + v3(0., 4.7, 0.)) }
                1 => { let e = b + v3(-2.2, 1.7, 9.4); let w = self.guest_whale().t; (e, w.lerp(b + up * 4.4, 0.35 + 0.1 * smooth(6., 11., u))) }
                2 => { let k = smooth(14.6, 18.2, u); (spot + v3(-0.5, 1.9, 5.45).lerp(v3(1.92, 1.5, 2.8), k), spot + v3(-0.4, 1.62, 0.).lerp(v3(0., 0.78, 0.), k)) }
                3 => (spot + v3(1.92, 1.5, 2.8).lerp(v3(1.5, 1.2, 2.2), smooth(0., 9., u)), spot + up * 0.78),
                4 => (spot + v3(-0.1, 1.2, 4.2).lerp(v3(-0.1, 1.25, 4.8), smooth(0., 9., u)), spot + v3(-0.1, 1.5, 0.)),
                k @ (5 | 6) => { let c = self.feast_at(); let x = if k == 5 { -0.5 + 0.18 * u } else { 0.5 - 0.18 * u }; (c + v3(x + 0.1, 1.35, 5.0), c + v3(x, 1.2, 0.)) }
                7 => { let c = self.feast_at(); let k = smooth(0., 6.8, u); (c + v3(0.5, 1.7, 6.2).lerp(v3(0.8, 2.2, 7.4), k), c + v3(0., 1.35, 0.).lerp(v3(0., 2.45, 0.), k)) }
                _ => { let k = smooth(0.6, 8.5, u); let a = 0.6; let r = 40. + 58. * k; (v3(-sin(a) * r, 17. + 4. * k, -cos(a) * r), v3(0., 4.6 + 21.4 * k, 0.)) }
            } }
        }
    }
    /// Instead of the usual camera.
    pub(super) fn scene_camera(&mut self, dt: f32) { let (e, l) = self.scene_eye(); let k = if self.end.part == LESSON || self.end.part == LULL { (dt * 6.).min(1.) } else { 1. }; let k = if self.end.t < 0.1 || core::mem::take(&mut self.cut) { 1. } else { k }; self.cam = self.cam.lerp(e, k); self.cam_look = self.cam_look.lerp(l, k); }

    // ---- lights ----
    /// Each land's light sits on its landmark.
    pub(super) fn light_at(&self, k: usize) -> V3 { let (x, y, z) = [(0., 0., 0.), (8., 3.4, 48.), (50.4, 3.0, 5.4), (-45.4, 5.2, 4.), (13.3, 6.6, -45.9), (-27., 6.7, 48.), (-33.6, 5.6, -39.4), (45.6, 7.2, -39.6)][k & 7]; let V3 { x, z, .. } = go(k & 7, x, 0., z); v3(x, y + self.world.floor(x, z), z) }
    /// How brightly the light of a land burns now, from 0 to 1.
    fn burning(&self, k: usize) -> f32 {
        if self.act != Act::Lull || self.end.part == LESSON || self.end.part == LAMP { return self.done(k) as u8 as f32; }
        if self.end.part == LULL { let i = ROUND.iter().position(|r| *r == k).unwrap_or(0); return if i + 1 < self.learn_i { 1. } else if i + 1 == self.learn_i { 0.2 + 1.5 * smooth(0.25, 0.7, self.end.ring) - 0.7 * smooth(1., 2.2, self.end.ring) } else if i == 6 { 0.2 + 0.8 * clamp(self.end.held * (1. / LEAST), 0., 1.) } else { 0.2 }; }
        if self.shot() == 2 { 0.7 } else { 1. }
    }
    /// Far lights: one over every land whose story is told. Two marks each, and only by night.
    #[inline(never)]
    pub(super) fn draw_lights(&self, g: &mut Gfx, night: f32) {
        if night < 0.15 { return; }
        for k in 1..LANDS { let on = self.burning(k) * night; if on <= 0. { continue; } let p = self.light_at(k); if !g.sees(p, 3.) { continue; }
            let d = p - g.eye; let far = sqrt(d.dot(d)); if far < 9. { continue; } let near = smooth(9., 24., far); let c = rgb(0xffc060).lerp(rgb(REGIONS[k].ink), 0.22); let beat = 1. + 0.12 * sin(self.t * 1.7 + k as f32 * 1.9);
            g.glow(p, far * 0.075 * beat * (0.55 + 0.45 * on.min(1.4)), c * (0.6 * on.min(1.4) * near)); g.speck(p, (0.9 + 0.8 * on.min(1.6)) * SF, c.lerp(rgb(0xfff6dc), 0.6 * on.min(1.)) * (0.45 + 0.55 * on.min(1.)));
        }
        if self.act == Act::Lull && (self.end.part == LULL && self.end.held > 0. || self.end.part == SHOW && self.shot() == 0) { self.paper_lamps(g, if self.end.part == SHOW { 99. } else { self.end.held }); }
    }
    /// The paper lamps of Glassmere come on one by one.
    fn paper_lamps(&self, g: &mut Gfx, held: f32) {
        for i in 0..18 { let on = clamp(held * 2.6 - i as f32, 0., 1.); if on <= 0. { break; } let a = i as f32 * 2.4 + 2.8; let r = 5.5 + 7.5 * hash(i as u32 + 70); let p = go(GLASS, 47. + r * cos(a), 0.6 + 0.35 * (held.min(9.) - i as f32 * 0.38).max(0.) + 0.1 * sin(self.t * 1.4 + i as f32), 8. + r * sin(a)); if !g.sees(p, 1.) { continue; }
            let c = [rgb(0xffb050), rgb(0xff9a68), rgb(0xffd878)][i % 3]; g.glow(p, 2.4 * on, c * 0.45); g.speck(p, (0.8 + 0.7 * on) * SF, c.lerp(rgb(0xfff4d8), 0.5)); }
    }
    /// What the lamp glows like: the pet's own colours, or that night, plain gold until it was all given away.
    fn lamp_glow(&self) -> (V3, f32) {
        if self.memory() { return (rgb(0xffcf60), 1.15 - 1.15 * smooth(10.6, 15., self.u())); }
        if self.act == Act::Lull && self.end.part == LAMP { return (self.lamp_hue(), smooth(0., 1.6, self.end.t) * (1.25 - 0.25 * smooth(2., 5., self.end.t))); } (self.lamp_hue(), if self.lit { 1. } else { 0. })
    }
    pub(super) fn memory(&self) -> bool { self.act == Act::Lull && self.end.part == SHOW && self.end.t < CREDITS && self.shot() == 2 }
    /// The wings' own colour, deeper, as light is.
    fn lamp_hue(&self) -> V3 { let w = self.wing(); let m = (w.x + w.y + w.z) * 0.333; let c = v3(m, m, m) + (w - v3(m, m, m)) * 2.; v3(clamp(c.x, 40., 255.), clamp(c.y, 40., 255.), clamp(c.z, 40., 255.)) }
    /// For the tower itself: how bright its glass is.
    pub(super) fn lamp_now(&self, night: f32) -> f32 { self.lamp_glow().1 * (0.4 + 0.6 * night) }
    /// The lamp, its beams, the far lights, and the Great Mope asleep around it.
    #[inline(never)]
    pub(super) fn draw_lamp(&self, g: &mut Gfx, night: f32) {
        self.draw_lights(g, night); let (c, on) = self.lamp_glow(); let b = self.base(); let o = b + v3(0., 3.62, 0.); let e = o - g.eye; let d2 = e.dot(e);
        let staged = self.act == Act::Lull; if self.lit && !staged && d2 < 45. * 45. && g.sees(b + v3(0., 3.2, 0.), 2.) { let hum = if self.path.hum > 0.4 && self.by_tower() { 1. } else { 0. }; self.great(g, 1., hum, if hum > 0. { 0. } else { 1. }, 0.5, night); }
        if on < 0.02 || d2 > 120. * 120. { return; } let c = c.lerp(rgb(0xffe6b0), 0.12);
        if d2 < 60. * 60. && g.sees(o, 1.) { cone(g, &M::trans(b + v3(0., 3.25, 0.)), 0.53, 0.53, 0.62, if d2 < 400. { 7 } else { 4 }, c.lerp(rgb(0xffffff), 0.25), on); }
        if night > 0.3 {
            let wide = 2.6f32.max(sqrt(d2) * 0.095); g.glow(o, wide * on, c * (0.7 * night * on.min(1.))); if d2 < 500. { g.glow(o, 1.1, rgb(0xfff0d0) * (0.4 * on.min(1.))); }
            let beam = |g: &mut Gfx, d: V3, wide: f32, k: f32| { let e = o + d * 15.; let w = d.cross(e - g.eye).norm() * wide; let (p, q, r) = (g.project(o, c * (k * night)), g.project(e + w, V3::default()), g.project(e - w, V3::default())); g.tri::<ADD>(p, q, r, false); };
            let to = |k: usize| { let a = self.way(k); v3(sin(a), -0.05, cos(a)) };
            if self.memory() { return; }
            if staged && self.end.part == LULL { // Out over the land to the light that is asked.
                let a = self.end.turn; let e = o + v3(sin(a), 0.045, cos(a)) * 34.; let w = v3(-cos(a), 0., sin(a)) * 3.2; let c = c * (night * (0.2 + 0.35 * smooth(1.8, 0.3, self.end.ring) + if self.end.held > 0. { 0.2 } else { 0. })); let (p, q, r) = (g.project(o + v3(sin(a), 0.2, cos(a)) * 3., c), g.project(e + w, V3::default()), g.project(e - w, V3::default())); g.tri::<ADD>(p, q, r, false); }
            else if staged && self.end.part == SHOW && self.end.t < CREDITS && self.shot() == 0 { for (i, k) in ROUND.iter().enumerate() { let on = smooth(0., 0.7, self.end.t - 0.6 - 0.95 * i as f32); if on > 0. { beam(g, to(*k), 1.1, 0.34 * on); } } }
            else if !(staged && (self.end.part == LAMP && self.end.t < 3. || self.end.part == SHOW && !matches!(self.end.shot, 1 | 8))) { let a = if staged && self.end.part == LAMP && self.end.t > TURN { PI * 0.5 - (0.9 + ROUND_IN * (self.end.t - TURN)) + 0.5 * sin((self.end.t - TURN) * 0.9) } else { self.t * 0.5 }; for s in [0., PI] { beam(g, v3(cos(a + s), -0.06, sin(a + s)), 1.5, 0.32); } }
        }
    }

    // ---- the Great Mope ----
    /// `curl` runs from 0, floating over the tower, to 1, lying round the lamp like a cat. `hum` opens its mouth, `shut` closes its eyes, `warm` is how golden it is.
    #[inline(never)]
    fn great(&self, g: &mut Gfx, curl: f32, hum: f32, shut: f32, warm: f32, night: f32) {
        let t = self.t; let b = self.base(); let k = smooth(0., 1., curl); let lit = 0.1 + 0.2 * night; let col = if warm < 0.5 { rgb(0x8f78d8).lerp(rgb(0xe0a4d0), warm * 2.) } else { rgb(0xe0a4d0).lerp(rgb(0xffdc9c), warm * 2. - 1.) }; if !g.sees(b + v3(0., 3.4 + 2.8 * (1. - k), 0.), 2.3) { return; } let far = { let d = b - g.eye; d.dot(d) > 18. * 18. }; let br = sin(t * 1.5) * 0.03;
        // The head: high up and huge at first, then resting on the edge of the gallery, on the meadow's side.
        let front = 0.35; let up = b + v3(0.2 * sin(t * 0.8), 6.5 + 0.18 * sin(t * 1.3), 0.); let rest = b + v3(sin(front) * 1.34, 3.02 + br, cos(front) * 1.34); let mid = v3(sin(front) * 1.2, 0., cos(front) * 1.2) * sin(PI * k);
        let s = lerp(1.7, 0.72, k); let m = M::trans(up.lerp(rest, k) + mid).ry(front * k).rx(lerp(0.3, 0.12, k)).rz(0.09 * k + 0.03 * sin(t * 1.1)).scale(v3(s * (1. + br), s * (1. - br), s * (1. + br)));
        ell(g, &m, v3(0.95, 0.78, 0.82), col, if far { 7 } else { 11 }, if far { 4 } else { 7 }, lit);
        // Body and tail: five puffs under its chin while it floats, which stream out one after another and close the ring.
        for i in 0..8 { let f = i as f32; let h = smooth(0.08 * f, 0.4 + 0.08 * f, k); let a = 0.4 + f * 1.05; let hide = m.pt(v3(0.62 * cos(a), -0.48 + 0.05 * sin(t * 2.4 + f), 0.55 * sin(a))); let w = front + 0.55 + f * 0.66; let r = 1.16 + 0.04 * sin(t * 1.5 - f * 0.5);
            let lie = b + v3(sin(w) * r, 2.86 + 0.03 * sin(t * 1.5 - f * 0.7) + if i == 7 { 0.16 } else { 0. }, cos(w) * r); let p = hide.lerp(lie, h); if far && i & 1 == 1 { continue; }
            let size = lerp(0.42 * s, 0.6 - 0.03 * f, h) * if far { 1.35 } else { 1. }; let e = p - b; let v = (g.eye - b).norm(); if h > 0.9 && e.x * v.x + e.z * v.z < -0.8 { continue; }
            ell(g, &M::trans(p).ry(w), v3(size * 1.1, size * 0.84, size), col * (0.9 + 0.03 * (i & 1) as f32), if far { 5 } else { 7 }, if far { 3 } else { 4 }, lit); }
        // The curl on its brow, which has sprung up for good.
        for i in 0..3 { let u = i as f32; ell(g, &m.at(v3(0.12 * sin(t * 1.6 + u) + 0.08 * u, 0.78 + 0.23 * u, 0.12 + 0.03 * u)), v3(0.21, 0.18, 0.21) * (1. - 0.2 * u), col.lerp(rgb(0xb8a4f4), 0.35), 6, 4, lit + 0.1); }
        if far { return; }
        let ink = rgb(0x3a2440); let z = v3(0., 0., 1.);
        for x in [-1.0f32, 1.] {
            if shut > 0.5 { crate::sculpt::stroke(g, &m, &[v3(0.2 * x, 0.1, 0.835), v3(0.27 * x, 0.03, 0.83), v3(0.36 * x, 0.02, 0.8), v3(0.45 * x, 0.09, 0.755)], 0.032, z, ink); }
            else { ell(g, &m.at(v3(0.33 * x, 0.12, 0.7)), v3(0.17, 0.2, 0.12), rgb(0xfff6e0), 7, 5, 0.6); ell(g, &m.at(v3(0.31 * x, 0.14, 0.81)), v3(0.085, 0.12, 0.05), rgb(0x241a38), 6, 4, 0.); g.speck(m.pt(v3(0.31 * x + 0.03, 0.2, 0.87)), 0.8 * SF, rgb(0xffffff)); }
            ell(g, &m.at(v3(0.55 * x, -0.13, 0.63)).ry(0.65 * x), v3(0.13, 0.075, 0.05), col.lerp(rgb(0xf08878), 0.65), 6, 3, lit);
        }
        if hum > 0.1 { ell(g, &m.at(v3(0., -0.2, 0.8)), v3(0.1, 0.09 + 0.05 * hum + 0.02 * sin(t * 9.), 0.05), ink, 7, 4, 0.); } else { crate::sculpt::stroke(g, &m, &[v3(-0.24, -0.14, 0.8), v3(-0.13, -0.24, 0.815), v3(0., -0.275, 0.815), v3(0.13, -0.24, 0.815), v3(0.24, -0.14, 0.8)], 0.034, z, ink); }
    }

    // ---- the stage ----
    /// Light that differs from that of an ordinary evening.
    pub(super) fn scene_env(&self, e: &mut Env) {
        if self.end.part == LAMP && self.end.t >= LOOK && self.end.t < CURL { e.lamp_pos = self.end_spot() + v3(0.3, 1.2, 0.9); e.lamp = rgb(0xffc890) * (1.1 / 255.); } if self.end.part != SHOW { return; } match if self.end.t >= CREDITS { 8 } else { self.shot() } {
            2 => { let w = smooth(11.2, 17., self.u()); e.lamp_pos = self.end_spot() + v3(0.1, 1., 0.2); e.lamp = rgb(0xffb868) * (w * 1.5 / 255.); e.zenith = rgb(0x1b2048); e.horizon = rgb(0x5a5a88); e.abyss = rgb(0x34365c); }
            3 => e.lamp = e.lamp * 1.25, 4 => { e.lamp_pos = self.end_spot() + v3(0.3, 1.2, 0.9); e.lamp = rgb(0xffc890) * (1.1 / 255.); } 5 | 6 | 7 => { e.lamp_pos = self.feast_at() + v3(0.2, 2.2, 2.4); e.lamp = rgb(0xffcc98) * (4.2 / 255.); } 8 => { e.fog0 = 60.; e.fog1 = 260.; } _ => {} }
    }
    /// `d` is how far away its own drawing thinks it is, which says how fine it is made.
    fn guest(&mut self, g: &mut Gfx, k: usize, p: V3, yaw: f32, d: f32, night: f32) {
        let t = self.t + k as f32 * 1.7; let big = d < 100.; if !g.sees(p + v3(0., 0.7, 0.), 1.2) { return; } let m = M::trans(p).ry(yaw); let z = |s: f32| m.scale(v3(s, s, s));
        if big && !matches!(k, GLASS | THISTLE | FEN) { shadow(g, p + v3(0., 0.04, 0.), 0.55, 0.8); }
        // Those who turn to look at the pet by themselves are given something to look at.
        let was = self.pos; self.pos = p + v3(sin(yaw), 0., cos(yaw)) * 3.;
        match k { CRAG => crag::wick(g, z(1.22), t, 1., d), GLASS => glass::ollo(self, g, p, d, night), WOOD => wood::nana(g, z(1.2), t, 1., d), DUNES => dunes::oona(g, z(1.25), t, d, 0., 0.15, 0.6, true, night), THISTLE => thistle::crumb(self, g, p, d, night), FEN => fen::bulla(self, g, p, d, 0., night), _ => shard::glint(g, z(1.12), t, 1., d, 1., night) }
        self.pos = was;
    }
    /// A Mope that has been told good night: small, round, golden, and lighter than air. Those from `k` 91 on always show their face.
    pub(super) fn paper_lamp(&self, g: &mut Gfx, p: V3, s: f32, gold: f32, k: usize) {
        if !g.sees(p, s * 2.) { return; } let c = rgb(0x6c6488).lerp(rgb(0xffd070), gold); let near = s > 0.4 || k > 90; let turn = if near { atan2(g.eye.x - p.x, g.eye.z - p.z) } else { k as f32 }; let m = M::trans(p).ry(turn + 0.3 * sin(self.t + k as f32)); let lit = 0.1 + 0.75 * gold; let d = p - g.eye; if gold > 0.05 { g.glow(p, s * 3.2, rgb(0xffa840) * (0.38 * gold)); }
        if d.dot(d) > 26. * 26. { g.speck(p, (1. + s) * SF, c.lerp(rgb(0xfff0c0), 0.5)); return; }
        ell(g, &m, v3(s, s * 0.86, s), c, if near { 8 } else { 5 }, if near { 5 } else { 3 }, lit); for i in 0..if near { 2 } else { 0 } { let a = i as f32 * 2.1 + 0.5; ell(g, &m.at(v3(0.6 * s * cos(a), -0.55 * s, 0.6 * s * sin(a))), v3(0.5, 0.36, 0.5) * s, c * 0.95, 6, 3, lit); }
        if near { let (ink, h) = (rgb(0x4a3040), m.scale(v3(s, s, s))); for x in [-0.33f32, 0.33] { ell(g, &h.at(v3(x, 0.16, 0.9)), v3(0.085, 0.13, 0.06), ink, 5, 3, 0.); ell(g, &h.at(v3(x * 1.7, -0.06, 0.76)), v3(0.13, 0.08, 0.05), rgb(0xf09070), 5, 3, lit); } crate::sculpt::stroke(g, &h, &[v3(-0.17, -0.03, 0.97), v3(0., -0.13, 0.985), v3(0.17, -0.03, 0.97)], 0.05, v3(0., 0., 1.), ink); } ell(g, &m.at(v3(0., s * (0.95 + 0.1 * gold), 0.05 * s)), v3(0.22, 0.24, 0.22) * s, c.lerp(rgb(0xffffff), 0.3), 4, 2, lit);
    }
    #[inline(never)]
    pub(super) fn draw_scene(&mut self, g: &mut Gfx, night: f32) {
        self.world.pools(g, self.t, &self.fun.rings); for k in 0..3 { let h = HOUSES[k].at; let d = h - g.eye; if d.x * d.x + d.z * d.z < 62. * 62. && g.sees(h + v3(0., 1.6, 0.), 3.4) { homes::house(g, k, self.world.floor(h.x, h.z), self.t, if self.memory() { 0. } else { night }); } }
        self.draw_lamp(g, night); let t = self.end.t;
        match self.end.part {
            LULL => self.draw_pet(g, night),
            LESSON => { let done = self.end.held >= HUMMED; let hum = !done && self.path.hum > 0.05; self.great(g, 1., if hum { 1. } else { 0. }, if done || hum { 1. } else { 0. }, 0.5, night); self.draw_pet(g, night); self.draw_keeper(g, KEEPER, 0., night);
                if hum { let c = NOTE_COL[TONE[self.path.hum_n as usize % 5]]; let a = self.pos + v3(0., 0.9, 0.2); let b = self.base() + v3(0.1, 4.7, 1.); for i in 0..10 { let f = (self.t * 0.8 + i as f32 * 0.1) % 1.; let p = a.lerp(b, f) + v3(0.25 * sin(f * 9. + self.t * 3.), 0.5 * sin(PI * f), 0.); g.speck(p, 1.6 * SF, c); } } }
            LAMP => if t < TURN { self.great(g, (t - CURL - 0.4) * 0.42, 0., if t > 13.1 { 1. } else { 0. }, 1. - smooth(0., 5., t) * 0.5, night); if t < CURL || t > 10.9 { self.draw_pet(g, night); }
                if t >= LOOK && t < CURL { self.draw_keeper(g, self.end_spot() + v3(0.62, 0., 0.), smooth(LOOK + 0.2, LOOK + 1., t), night); g.glow(self.pos + v3(0., 0.75, 0.), 1.7, self.wing() * (0.5 * smooth(5.4, 6.4, t))); } } else { self.great(g, 1., 0., 1., 0.5, night); }
            _ => self.draw_show_scene(g, night),
        }
        for q in self.parts.iter().filter(|q| q.life > 0.) { let n = if (q.p - g.eye).dot(g.fw) < 6. { 2 } else { 1 }; Self::mote(g, q, n + (q.life > 0.9) as i32); }
        self.scene_hud(g); g.fade(self.fade, rgb(0x0c0a20));
    }
    fn draw_pet(&self, g: &mut Gfx, night: f32) { if let (Some(y), true) = (self.world.ground(self.pos.x, self.pos.z), self.pos.y < self.world.floor(self.pos.x, self.pos.z) + 1.) { shadow(g, v3(self.pos.x, y + 0.05, self.pos.z), 0.55, 0.9); } let mut q = self.pose(night); let t = self.end.t; if self.end.part == LAMP && t >= CURL && t < TURN { let k = self.fly_in(); q.air = if k < 1. { 1. } else { 0. }; q.sleep = smooth(12.7, 13.7, t); } if self.end.part == LESSON { q.ride = 1.; } lumkin(g, M::trans(self.pos).ry(self.yaw), &q); }
    fn draw_keeper(&self, g: &mut Gfx, p: V3, wave: f32, night: f32) { let p = v3(p.x, self.world.floor(p.x, p.z), p.z); let d = g.eye - p; keeper(g, M::trans(p).ry(atan2(d.x, d.z)), self.t, wave, night); }
    /// The whale, with a soft light from below, or it would be lost against the night.
    fn lit_whale(&self, g: &mut Gfx, m: M) { let was = (g.env.lamp, g.env.lamp_pos); g.env.lamp = rgb(0xffe0b8) * (3. / 255.); g.env.lamp_pos = m.t + (g.eye - m.t).norm() * 3. - v3(0., 1.6, 0.); whale(g, m, self.t); (g.env.lamp, g.env.lamp_pos) = was; }
    #[inline(never)]
    #[cfg_attr(target_arch = "xtensa", optimize(size))] fn draw_show_scene(&mut self, g: &mut Gfx, night: f32) {
        let u = self.u(); let up = v3(0., 1., 0.); let (spot, b) = (self.end_spot(), self.base()); let s = if self.end.t >= CREDITS { 8 } else { self.shot() };
        match s {
            0 => { self.great(g, 1., 0., 1., 0.5, night); self.draw_pet(g, night); }
            1 => { let m = self.guest_whale(); self.lit_whale(g, m); self.great(g, 1., 0., 0., 0.5, night); self.draw_pet(g, night);
                // Seven small shapes on its back, each with a light of its own.
                for i in 0..7 { let z = 1.95 - 0.62 * i as f32; let y = 1.22 * sqrt(1. - z * z * (1. / 9.4)); let p = m.pt(v3(0.14 * (i & 1) as f32 - 0.07, y - 0.05 + 0.05 * abs(sin(self.t * 4. + i as f32)), z)); self.guest(g, ROUND[i], p, atan2(g.eye.x - p.x, g.eye.z - p.z), 700., night); let q = p + v3(0., 1.25, 0.) + m.x * 0.3; g.glow(q, 0.7, rgb(0xffa840) * 0.32); g.speck(q, 1. * SF, rgb(0xffe8b0)); } }
            2 => { let m = self.guest_whale(); self.lit_whale(g, m); let warm = smooth(11.2, 17., u); egg(g, spot, warm, self.t);
                // The light pours down, slowly at first.
                let on = smooth(9.8, 11.5, u) * smooth(16.4, 15., u); if on > 0. { let a = b + up * 3.6; let e = spot + up * 0.55; let c = rgb(0xffd878); for i in 0..44 { let f = (self.t * 0.3 + hash(i + 11)) % 1.; if hash(i + 60) > on || f < 0.02 { continue; } let w = 0.5 * sin(PI * f); let p = a.lerp(e, f) + v3(w * sin(i as f32 * 2.4 + f * 5.), 1.5 * sin(PI * f) + w * cos(i as f32 * 1.7 + f * 6.), 0.); g.speck(p, (1. + hash(i)) * SF, c); if i % 3 == 0 && f > 0.18 { g.glow(p, 0.6, c * 0.35); } } } }
            3 => { g.glow(spot + up * 0.7, 2.2, self.wing() * (0.4 + 0.25 * smooth(4., 0., u))); self.draw_pet(g, night); }
            4 => { let side = v3(-1., 0., 0.); let k = spot - side * 0.62; let p = self.pos; self.draw_pet(g, night); self.draw_keeper(g, k, smooth(4.6, 5.4, u), night); let w = 0.3 + 0.35 * smooth(5., 7., u); g.glow(p + up * 0.7, 1.9, self.wing() * w); g.glow(v3(k.x, p.y + 0.5, k.z) + side * 0.42, 1.5, rgb(0xffb850) * (w * 0.6)); }
            5 | 6 => { let c = self.feast_at(); let who: &[(usize, f32, f32)] = if s == 5 { &[(CRAG, -2.3, 0.2), (GLASS, -0.8, -0.4), (WOOD, 0.95, 0.1)] } else { &[(DUNES, -2.5, 0.3), (THISTLE, -0.75, -0.4), (FEN, 0.95, -0.3), (SHARD, 2.45, 0.4)] };
                for (k, x, z) in who { let p = v3(c.x + x, 0., c.z + z); let p = v3(p.x, self.world.floor(p.x, p.z), p.z); self.guest(g, *k, p, atan2(g.eye.x - p.x, g.eye.z - p.z), 9., night); }
                if s == 5 { for i in 0..3 { let (x, z) = (c.x + 1.75 + 0.5 * i as f32, c.z + 0.75 - 0.35 * i as f32); let y = self.world.floor(x, z) + 0.22 * abs(sin(self.t * 5. + i as f32 * 1.3)); wood::puff(g, M::trans(v3(x, y, z)).ry(0.2).scale(v3(1.3, 1.3, 1.3)), i, self.t, 9.); } }
                self.great(g, 1., 0., 0., 0.5, night); }
            7 => { let c = self.feast_at(); // Two stand near and show their faces, five stand behind: together with the pet and the Mopes that is as much as one picture can hold.
                for (k, x, z) in [(FEN, -1.5, -1.5), (DUNES, 0.2, -1.9), (THISTLE, 1.9, -1.4), (CRAG, -2.75, -1.1), (GLASS, -1.15, 0.2), (WOOD, 1.45, 0.2), (SHARD, 3.1, -1.05)] { let p = v3(c.x + x, 0., c.z + z); let p = v3(p.x, self.world.floor(p.x, p.z), p.z); self.guest(g, k, p, atan2(g.eye.x - p.x, g.eye.z - p.z), if z > -1. { FINE } else { ROUGH }, night); }
                self.draw_pet(g, night); self.great(g, 1., 0., 0., 0.5, night);
                for i in 0..11usize { let (a, r) = (i as f32 * 2.4, 2.6 + 6.2 * hash(i as u32 + 31)); let (x, z) = (c.x + r * sin(a), c.z + 1.2 + 0.7 * r * cos(a)); let f = (u - 0.7 - 1.8 * hash(i as u32 + 5)).max(0.); let y = self.world.floor(x, z) + 0.36 + 0.42 * f * f.min(1.5); let (p, gold) = (v3(x + 0.25 * sin(f + i as f32), y, z), smooth(0., 1.2, f)); if i > 1 { self.paper_lamp(g, p, 0.3 + 0.08 * hash(i as u32), gold, i); } }
                // The two nearest show their faces.
                for i in 0..2usize { let f = (u - 0.9 - 0.8 * i as f32).max(0.); let (x, z) = (c.x + [-2.5, 2.5][i], c.z + [2.2, 1.9][i]); let p = v3(x + 0.2 * sin(f + i as f32), self.world.floor(x, z) + 0.4 + 0.34 * f * f.min(1.5), z); let gold = smooth(0., 1.2, f); if g.sees(p, 0.8) { self.paper_lamp(g, p, 0.42, gold, i); } } }
            _ => { let m = self.guest_whale(); if s == 8 && self.end.t < CREDITS && u < 11. { whale(g, m, self.t); } for i in 0..12u32 { let (a, r) = (i as f32 * 2.4, 4. + 12. * hash(i + 31)); let y = 4. + 7. * hash(i + 90) + 0.3 * u.min(30.) + sin(self.t * 0.5 + i as f32); let p = v3(TOWER.x + r * sin(a), y, TOWER.z + r * cos(a)); g.glow(p, 1.3, rgb(0xffa840) * 0.4); g.speck(p, 1. * SF, rgb(0xffe0a0)); } }
        }
    }
    // ---- words ----
    /// The line of the moment, with the name and the number put in.
    fn words(&self, s: &str, b: &mut [u8; 48]) -> usize {
        let mut n = 0; let mut put = |c: u8| { if n < 48 { b[n] = c; n += 1; } }; for c in s.bytes() { match c { b'@' => for c in self.name_str().bytes() { put(c); }, b'#' => match self.lights() { 0 => for c in *b"none" { put(c); }, k => put(b'0' + k) }, _ => put(c) } } n
    }
    #[inline(never)]
    fn scene_hud(&self, g: &mut Gfx) {
        let (white, gold, dim, dark) = (rgb(0xfffaf0), rgb(0xffd878), rgb(0xb8b4d8), rgb(0x0a0818)); let t = self.end.t;
        match self.end.part {
            LULL => {
                if self.learn_i > 0 && self.learn_i < 7 { let r = &REGIONS[ROUND[self.learn_i - 1]]; let k = smooth(0.3, 0.8, self.end.ring) * smooth(2.8, 2., self.end.ring); if k > 0. { let x = (242 - r.name.len() as i32 * 12) / 2; g.text_soft(r.name, x + 1, 6, 2, rgb(0x120e28), k * 0.6); g.text_soft(r.name, x, 4, 2, rgb(r.ink), k); } }
                if self.end.held > 1.3 { let r = &REGIONS[GLASS]; let k = smooth(1.3, 1.9, self.end.held); let x = (242 - r.name.len() as i32 * 12) / 2; g.text_soft(r.name, x + 1, 6, 2, rgb(0x120e28), k * 0.6); g.text_soft(r.name, x, 4, 2, rgb(r.ink), k); }
                self.message(g); g.panel(28, 88, 184, 46); staff(g, 36, 94, 168, 5);
                for k in 0..6 { let q = SONGS[2][k] as usize; let b = if k < self.learn_i { 1. } else if k == self.learn_i { (0.6 + 0.3 * sin(self.t * 6.)).max(self.note_flash[q]) } else { 0.25 }; score_note(g, 60 + k as i32 * 20, 94, 5, q, b); if k == self.learn_i { g.rect(60 + k as i32 * 20, 131, 9, 1, gold); } }
                let x = 182; if self.learn_i < 6 { g.text_raw("?", x + 1, 101, 1, rgb(0x5a5478)); } else if self.end.held <= 0. { if self.t * 1.6 - floor(self.t * 1.6) < 0.65 { g.text_raw("?", x - 2, 97, 2, gold); } }
                else { let n = self.end.note as usize; score_note(g, x - 2, 94, 5, n, 1.); let y = 94 + 20 - STEP[n] * 5 / 2; g.rect(x + 7, y, (self.end.held * 3.) as i32 + 1, 2, NOTE_COL[TONE[n]]); }
                if self.msg_t <= 0. && self.end.held <= 0. && (self.learn_i == 0 || self.end.ring > 2.8) { g.text("Z: later", 188, 4, 1, dim); }
            }
            LESSON => {
                self.message(g); let done = self.end.held >= HUMMED; g.panel(40, 104, 160, 28); let n = self.path.hum_n as usize; let on = self.path.hum > 0.05 && n < 5; let c = if on || done { NOTE_COL[TONE[n % 5]] } else { gold };
                for k in 0..5 { let x = 48 + k as i32 * 13; let hot = on && k == n; g.rect(x, 108, 11, 12, dark); g.rect(x + 1, 109, 9, 10, if hot { NOTE_COL[TONE[k]].lerp(white, 0.4) } else { NOTE_COL[TONE[k]] * if on { 0.45 } else { 0.9 } }); g.text_raw(core::str::from_utf8(&KEYS[k..k + 1]).unwrap_or(""), x + 3, 111, 1, dark); }
                g.text(if done { "well done!" } else if on { "mmmmm..." } else { "hold one key" }, 119, 111, 1, white); g.rect(48, 123, 144, 5, rgb(0x2a2248)); g.rect(49, 124, (142. * clamp(self.end.held * (1. / HUMMED), 0., 1.)) as i32, 3, c); g.text("Z: later", 188, 4, 1, dim);
            }
            p => {
                if p == SHOW && t >= CREDITS { self.credits(g); return; }
                // Fades between the shots: dark for a change of place, pale for a step back in time, golden for the step home.
                if p == SHOW { let (k, c) = self.veil(); g.fade(k, c); } else { g.fade(smooth(0.45, 0., abs(t - TURN)).max(smooth(0.3, 0., abs(t - LOOK))).max(smooth(0.3, 0., abs(t - CURL))), rgb(0x0c0a20)); }
                let bare = p == SHOW && t >= CUTS[8]; if !bare { g.rect(0, 0, 240, 8, dark); g.rect(0, 116, 240, 19, dark); }
                let cues: &[Cue] = if p == LAMP { &LAMP_CUES } else { &SHOW_CUES }; let k = cues.iter().rposition(|c| c.0 <= t).unwrap_or(0); let c = &cues[k]; let n = c.2[0].len(); let two = !c.2[1].is_empty();
                // The second line comes a little after the first, as one speaks.
                for (i, l) in c.2.iter().enumerate() { if !l.is_empty() && t - c.0 > [0.25, 1.1][i] { let mut b = [0u8; 48]; let n = self.words(l, &mut b); g.text_c(core::str::from_utf8(&b[..n]).unwrap_or(""), if two { 117 + 9 * i as i32 } else { 122 }, 1, gold); } }
                // A small sign that a key may be pressed.
                if !bare && n > 0 && !self.end.rush && t - c.0 > c.1 && self.t * 1.4 - floor(self.t * 1.4) < 0.6 { for i in 0..3 { g.rect(233 + i, 129 + i, 1, 5 - 2 * i, dim); } }
                if bare { let k = smooth(THE_END - 1.6, THE_END + 0.6, t); let s = "The End"; g.text_soft(s, 59, 49, 3, rgb(0x120e28), k * 0.7); g.text_soft(s, 57, 46, 3, rgb(0xffe6a8), k); if t > THE_END + 4. && self.t * 1.2 - floor(self.t * 1.2) < 0.7 { g.text_c("press any key", 126, 1, dim); } }
            }
        }
    }
    fn veil(&self) -> (f32, V3) {
        let t = self.end.t; let mut best = (0f32, rgb(0x0c0a20)); for (k, c) in CUTS.iter().enumerate().skip(1) { let (w, col) = match k { 2 => (0.9, rgb(0xe4e0f4)), 3 => (1.0, rgb(0xfff0c8)), 6 | 7 => (0.35, rgb(0x0c0a20)), _ => (0.6, rgb(0x0c0a20)) }; let v = smooth(w, 0., abs(t - c)); if v > best.0 { best = (v, col); } }
        // That night is seen through a thin veil.
        if best.0 < 0.1 && self.memory() { best = (0.1, rgb(0xb8b4e0)); } best
    }
    #[inline(never)]
    fn credits(&self, g: &mut Gfx) {
        let k = smooth(0., 1.2, self.end.t - CREDITS); g.fade(0.74 * k, rgb(0x0c0a20)); let (white, gold, dim) = (rgb(0xfffaf0), rgb(0xffd878), rgb(0xb8b4d8));
        const PAGE: [(&str, i32, u8); 9] = [("with @, Gale and the Keeper", 28, 0), ("Miss Fern, Mr Moss and Pip", 38, 0), ("Wick, Ollo, Nana Burr and the Nibs", 48, 0), ("Oona Slow, Crumb, Bulla and Glint", 58, 0), ("one Great Mope and many small ones", 68, 0), ("Made by", 84, 2), ("you and your family", 95, 1), ("Thank you for keeping the egg warm", 112, 0), ("", 0, 0)];
        let s = "LUMKIN"; g.text_soft(s, 85, 9, 2, rgb(0x120e28), k * 0.7); g.text_soft(s, 84, 7, 2, gold, k);
        for (s, y, c) in PAGE { if s.is_empty() || self.end.t - CREDITS < 0.5 + 0.012 * y as f32 { continue; } let mut b = [0u8; 48]; let n = self.words(s, &mut b); g.text_c(core::str::from_utf8(&b[..n]).unwrap_or(""), y, 1, [white, gold, dim][c as usize]); }
        if self.end.t > CREDITS + 3. && self.t * 1.2 - floor(self.t * 1.2) < 0.7 { g.text_c("press any key", 126, 1, dim); }
    }
    // ---- test hooks ----
    /// Everything done, on the last evening; `part` 0 the lull, 1 the lamp scene, 2 the lesson, 3 the closing scene, 4 ordinary play the evening after; `t` seconds in.
    pub fn setup_end(&mut self, part: u8, t: f32, done: u8) {
        self.setup(3, 31, 127, 0.66, TOWER.x + 0.3, TOWER.z + 2.5); let can = if part == 1 { ALL & !ENDED & !HUM } else { ALL & !ENDED }; self.setup_path(can, 0xfe, done); self.lit = true; self.mount = false; self.set(Act::Free);
        match part { 0 => self.lull_start(), 1 => self.lamp_lit(), 2 => self.hum_start(), 3 => { self.curtain_up(SHOW); self.set_stage(); } _ => { self.path.can |= ENDED; self.camera_free(); return; } } if part & 1 == 1 { self.end.t = t; self.set_stage(); } self.fade = 0.;
    }
    fn camera_free(&mut self) { self.cam_yaw = PI; self.fade = 0.; self.cut = true; }
    pub fn setup_end_season(&mut self, s: u8) { self.season_is(s); }
    pub fn setup_visit(&mut self, k: u8) { self.days = k + 6; self.setup_room(2); self.pos = v3(-0.3, 0., 0.6); }
    pub fn setup_lamp(&mut self) { self.lit = true; }
    pub fn season_of(&self) -> u8 { self.world.season }
    pub fn can_bits(&self) -> u16 { self.path.can }
    pub fn end_state(&self) -> (u8, u8, f32, usize, f32, bool) { (self.act_code(), if self.end.part == SHOW { 3 + self.shot() as u8 } else { self.end.part }, self.end.t, self.learn_i, self.end.held, self.can(ENDED)) }
}
