//! The path through the story: what the Lumkin has learned, which lands are open, who teaches what, and where to go next.
//! The agreed story is in `STORY-PLAN.md`. The looks of the seven ways in are in `rings.rs`, the cocoon in `cocoon.rs`, the ending in `ending.rs`.
use super::*;

/// Things learned and lived through, as bits of `Path::can`. All eleven are saved.
pub const SOFT: u16 = 1; pub const GALE: u16 = 2; pub const SUN: u16 = 4; pub const CLIMB: u16 = 8; pub const GLIDE: u16 = 16; pub const FLY: u16 = 32; pub const HUM: u16 = 64;
/// The lamp was tried too early. The whole land has said good night.
pub const TRIED: u16 = 128; pub const ENDED: u16 = 256;
/// A coat of cocoon silk, and Mr Moss's leave to use boom-nuts.
pub const COAT: u16 = 512; pub const BOOM: u16 = 1024; pub const ALL: u16 = 0x7ff;
/// What each neighbour saw on the night the lamp went dark.
pub const CLUES: [&str; LANDS] = ["", "No wind blew that night. Not a puff!", "The sky whale flew low that night!", "A small round thing lay in the cold", "It went dark the night your egg came", "The lamp hummed before it went dark!", "A Mope is a good night nobody said", "It did not go out. It went IN."];
/// What is said at a way in that is not open yet.
const BACK: [&str; LANDS] = ["", "Too steep! Who knows how to climb?", "The bridge is up! Who could leap that?", "Shh. The ferns think it is night", "Rocks! Something should go BOOM here", "Achoo! Running stirs up the fluff", "Yaaawn... your feet turn back to bed", "The gate is singing one note"];
/// What the arrow says about each land.
const WAY: [&str; LANDS] = ["", "Climb the cliffs of Highcrag", "Leap the gap with Gale", "Shine at the sleepy ferns", "Boom-nuts for the rockfall!", "Hold E: soft feet through fluff", "Hum past the yawning pools", "Hum the note of the crystal gate"];
/// The rim of a land lies this far outside its edge: walls stand there, and from there one is turned back. How far in one may lean on a soft one, and where one is through.
pub const RIM: f32 = 1.2; const LEAN: f32 = 1.3; const IN: f32 = 0.3;
/// Where each land is entered (on the paths from the old isle), and half the width of a gate.
pub const GATE: [V3; LANDS] = [v3(0., 0., 0.), v3(7.2, 0., 29.8), v3(29.9, 0., 5.4), v3(-29.8, 0., 1.1), v3(6.6, 0., -29.9), v3(-23.4, 0., 30.2), v3(-28.1, 0., -23.2), v3(27.6, 0., -31.1)];
pub const GAP: f32 = 1.9;
/// Walls are this high. Whoever can fly may pass over them, once the way in has been opened.
pub const TALL: f32 = 4.5;
/// The gap round Glassmere: from the rim outwards. A leap on Gale clears it, a jump on foot does not.
pub use crate::lay::MOAT;
/// Boom-nuts grow here, beside the rockfall. How near to the rocks one has to go off.
pub const NUTS: V3 = v3(2.4, 0., -26.6); pub const BLAST: f32 = 3.4; pub const FUSE: f32 = 2.4;
/// Seconds a Little Sunrise lasts, and how long E is held for it.
pub const SHINE: f32 = 30.; pub const CHARGE: f32 = 1.;
/// Tufts of fluff for the cocoon.
pub const TUFTS: u8 = 3;

pub struct Path {
    pub can: u16,
    /// Lands whose ring has been passed, by bit of region number. Tufts gathered for the cocoon.
    pub open: u8, pub fluff: u8,
    /// How long E has been held; whether it began as a tap on nothing; tiptoeing now; light left; the note held, and for how long.
    pub hold: f32, tap: bool, pub soft: bool, pub shine: f32, pub hum: f32, pub hum_n: u8,
    /// Lesson under way: 1 Soft Feet, 2 Little Sunrise. Progress of it.
    pub lesson: u8, pub lesson_n: f32,
    /// A boom-nut: 0 none, 1 carried, 2 rolling. Where, how fast, and how long until it goes off. Seconds since the last boom, for the looks.
    pub nut: u8, pub nut_at: V3, pub nut_v: V3, pub fuse: f32, pub boom_t: f32,
    /// Climbing now, 0 to 1.
    pub climb: f32,
    /// Gale's mane is a cloud while this is above zero. She is startled while `shy` is.
    pub mane: f32, pub shy: f32,
    /// The land that has just turned us back, and how long ago, for the looks and so that nobody repeats themselves.
    pub back: u8, pub back_t: f32, pub thru: u8, pub thru_t: f32, /** Where on the rim the pet stood when it opened, as an angle. */ pub thru_a: f32,
    /// Seconds since the lamp flickered. How stirred up the fluff, or the cocoon, is just now. Who has already marvelled at the new wings (top bit: there is something to marvel at).
    pub flick: f32, pub stir: f32, pub woke: u16,
    /// Lines waiting to be said, one after another.
    lines: [&'static str; 6], lines_n: usize,
}
impl Path { pub const fn new() -> Path { Path { can: 0, open: 0, fluff: 0, hold: 0., tap: false, soft: false, shine: 0., hum: 0., hum_n: 9, lesson: 0, lesson_n: 0., nut: 0, nut_at: V3 { x: 0., y: 0., z: 0. }, nut_v: V3 { x: 0., y: 0., z: 0. }, fuse: 0., boom_t: 99., climb: 0., mane: 0., shy: 0., back: 0, back_t: 99., thru: 0, thru_a: 0., thru_t: 99., flick: 99., stir: 0., woke: 0, lines: [""; 6], lines_n: 0 } } }

impl Path { /// Forget the lines that are still waiting.
    pub fn hush(&mut self) { self.lines_n = 0; } }
#[allow(dead_code)]
impl Game {
    pub fn can(&self, k: u16) -> bool { self.path.can & k == k }
    pub fn done(&self, k: usize) -> bool { self.tales.step[k] == DONE }
    /// How many far lights are burning.
    pub fn lights(&self) -> u8 { self.tales.step[1..].iter().filter(|s| **s == DONE).count() as u8 }
    /// A line to be said once the present one has been read.
    pub(super) fn then(&mut self, line: &'static str) { if self.path.lines_n < 6 { self.path.lines[self.path.lines_n] = line; self.path.lines_n += 1; } }
    /// Only one line is up, and nothing waits behind it.
    pub(super) fn quiet_after(&self) -> bool { self.path.lines_n == 0 }
    pub(super) fn quiet(&self) -> bool { self.path.lines_n == 0 && self.msg_t <= 0. }
    pub(super) fn learn(&mut self, k: u16) { if !self.can(k) { self.path.can |= k; self.dirty = true; self.love(0.2, 3.); let q = self.pos + v3(0., 1., 0.); self.burst(q, 24, rgb(0xffe9a0), 2.); for (i, n) in [1usize, 2, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 1. + 0.3 * i as f32, 0.2); } } }
    /// Is this land's way in still closed? Whoever has been inside, or has finished its story, may always come back.
    pub fn closed(&self, k: usize) -> bool { self.path.open >> k & 1 == 0 && !self.done(k) }
    /// Has the pet what it takes to get in, at this very moment? The bridge and the rockfall are opened by hand: see `crank` and `boom`.
    fn passing(&self, k: usize) -> bool {
        let p = &self.path;
        match k { WOOD => p.shine > 0., THISTLE => p.soft, FEN => p.hum > 0.2, SHARD => p.hum > 0.2 && p.hum_n == self.shard_note() && self.by(GATE[k], 6.), _ => false }
    }
    /// The note the crystals of Shard Hollow are ringing today.
    pub fn shard_note(&self) -> u8 { (self.days * 3 + 2) % 5 }
    /// Whether what this land asks for has been learned.
    pub fn way_known(&self, k: usize) -> bool { self.can([0, CLIMB | COAT, GALE, SUN, BOOM, SOFT, HUM, HUM][k]) }

    /// Everything the path does each step of play, indoors and out.
    pub(super) fn story(&mut self, dt: f32, i: &Input) {
        let moving = abs(i.x) + abs(i.y) > 0.1; let free = self.act == Act::Free;
        let p = &mut self.path; p.back_t += dt; p.thru_t += dt; p.flick += dt; p.shine = (p.shine - dt).max(0.); p.mane = (p.mane - dt).max(0.); p.shy = (p.shy - dt).max(0.);
        // Notes held down: a hum, once it has been taught.
        let n = i.notes.trailing_zeros() as u8; if i.notes != 0 && n == p.hum_n { p.hum += dt; } else { p.hum = 0.; p.hum_n = if i.notes != 0 { n } else { 9 }; }
        if p.can & HUM == 0 && self.act != Act::Lull { p.hum = 0.; }
        let was = p.hold; p.hold = if i.action { p.hold + dt } else { 0. };
        // A tap on nothing is a hop for joy, but only once it is clear that E is not being held.
        if p.tap && (!i.action || p.hold > 0.35) { p.tap = false; if !i.action && free && !moving { self.hop_for_joy(); } }
        let p = &mut self.path; p.soft = i.action && p.hold > 0.12 && free && !self.mount && (p.can & SOFT != 0 || p.lesson == 1);
        if self.path.hum > 0.3 && (self.path.hum * 3.) as i32 != ((self.path.hum - dt) * 3.) as i32 { let n = self.path.hum_n as usize % 5; self.synth.play(Tone::Chime, SCALE[n] * 0.5, 0., 0.6, 0.16); if self.lit && free && self.by_tower() { self.synth.play(Tone::Whale, SCALE[n] * 0.25, 0., 0.7, 0.14); } let q = self.pos + v3(0., 1.1, 0.); let v = v3(self.rng.range(-0.5, 0.5), 0.5, self.rng.range(-0.5, 0.5)); self.part(q, v, NOTE_COL[TONE[n]], 0.9, 0.); }
        // Little Sunrise: stand still and hold E.
        if free && !moving && !self.mount && self.grounded && (self.can(SUN) || self.path.lesson == 2) {
            if self.path.hold > 0.3 && self.path.hold < CHARGE && self.rng.f() < dt * 26. { let a = self.rng.f() * TAU; let q = self.pos + v3(cos(a), 0.6, sin(a)); let c = self.wing(); self.part(q, v3(-cos(a) * 1.8, 0.2, -sin(a) * 1.8), c, 0.5, 0.); }
            if was < CHARGE && self.path.hold >= CHARGE { self.shine_up(); }
        }
        // A cloud for a mane: Gale leaps, and Z stays down.
        if self.mount && self.can(GALE) && i.jump && !self.grounded { if self.path.mane <= 0. { self.synth.play(Tone::Blip, 300., 500., 0.4, 0.14); } self.path.mane = 0.5; }
        p_climb(&mut self.path.climb, dt); self.lessons(dt, moving); self.grow_up();
        if self.msg_t <= 0. && self.path.lines_n > 0 && self.act != Act::Cocoon && self.act != Act::Lull { let l = self.path.lines[0]; self.path.lines.copy_within(1.., 0); self.path.lines_n -= 1; self.tell(l); self.msg_t = 4.6; }
        if self.room == 0 { self.shy_gale(dt); self.ground_step(dt); self.rings_step(dt, i); self.nut_step(dt); } else { self.visit(); }
    }
    pub(super) fn hop_for_joy(&mut self) { self.happy = 1.5; self.squash = 0.3; self.synth.play(Tone::Blip, 620., 1800., 0.14, 0.22); let q = self.pos + v3(0., 1.3, 0.); self.burst(q, 3, rgb(0xff9fc4), 0.6); }
    /// E with nothing near: roll the boom-nut if there is one in the paws, otherwise wait and see whether it is a tap or being held.
    pub(super) fn e_on_nothing(&mut self) {
        self.log.add(log::EMPTY, 1);
        if self.path.nut == 1 { self.roll_nut(); return; }
        if self.can(SOFT) || self.can(SUN) || self.path.lesson > 0 { self.path.tap = true; } else { self.hop_for_joy(); }
    }
    fn shine_up(&mut self) {
        self.path.shine = SHINE; self.happy = 2.; let q = self.pos + v3(0., 0.8, 0.); let c = self.wing(); self.burst(q, 30, c, 2.6); self.burst(q, 12, rgb(0xfff4d0), 1.8);
        for n in [0usize, 2, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1.6, 0.16); }
        if self.path.lesson == 2 && self.room == 0 { let d = self.pos - KEEPER; if d.x * d.x + d.z * d.z < 9. { self.path.lesson = 0; self.learn(SUN); self.say("Oh! So THAT is where it... never mind!", ""); self.msg_t = 5.; self.then("My lantern is warm! And you still glow"); self.then("Ferns only open when the sun is up"); } }
    }
    /// Moments that make the Lumkin grow. Wings first bud when it has helped its first land; the rest takes a cocoon.
    fn grow_up(&mut self) { if self.stage == 1 && self.done(THISTLE) && self.evolve <= 0. && self.act == Act::Free && !self.mount && self.quiet() { self.evolve = 4.; for (i, n) in [0usize, 2, 3, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 1.5 + i as f32 * 0.6, 0.2); } } }

    // ---- teachers ----
    fn lessons(&mut self, dt: f32, moving: bool) {
        match self.path.lesson {
            // Miss Fern's class is napping: cross the room on soft feet.
            1 => { if self.room != 1 { self.path.lesson = 0; return; }
                if self.path.soft && moving && self.speed > 0.1 { self.path.lesson_n += dt; if self.path.lesson_n > 2.4 { self.path.lesson = 0; self.learn(SOFT); self.say("Not a squeak! You have Soft Feet", ""); self.msg_t = 5.; self.then("Thistle fluff hates running feet"); } }
                else if self.speed > 0.35 && !self.path.soft && self.path.lesson_n > 0.2 { self.path.lesson_n = 0.; self.tell("Hihi! They woke up. Softly, hold E"); } }
            2 if self.room > 0 || { let d = self.pos - KEEPER; d.x * d.x + d.z * d.z > 100. } => self.path.lesson = 0,
            _ => {}
        }
    }
    /// Miss Fern's lesson comes before her errands, once the first coin is found. True when she has said something.
    pub(super) fn fern_teaches(&mut self) -> bool {
        if self.quest == 0 || self.can(SOFT) || self.room != 1 { return false; }
        self.path.lesson = 1; self.path.lesson_n = 0.; self.tell("Shh, nap time! Hold E, walk softly"); true
    }
    /// Mr Moss hands out boom-nuts to grown paws. True when he has said something.
    pub(super) fn moss_teaches(&mut self) -> bool {
        if self.can(BOOM) || self.stage < 3 || !self.can(TRIED) && self.quest < 2 { return false; }
        self.learn(BOOM); self.tell("Science time! Boom-nuts, by the dunes"); self.then("E picks one up, E rolls it. Stand back!"); true
    }
    /// Crumb knits the coat out of cocoon silk (or, for a pet that never needed one, out of thistle fluff).
    pub(super) fn crumb_near(&self) -> bool { self.by(thistle::CRUMB, 2.1) }
    pub(super) fn crumb_knits(&mut self) -> bool {
        if self.can(COAT) || self.stage < 3 || !self.done(THISTLE) { return false; }
        self.learn(COAT); self.tell("Click, click... a coat from your silk!"); self.then("Now no mountain is too cold for you"); true
    }
    /// The Keeper's part of the story. True when they have said something.
    pub(super) fn keeper_tells(&mut self) -> bool {
        if self.path.lesson == 2 { self.tell("Stand still and hold E. Shine!"); return true; }
        if !self.done(THISTLE) || self.can(SUN) { return false; }
        self.path.lesson = 2; self.tell("A bun! Yum! But my lantern is cold"); self.then("Stand still and hold E. Shine!"); true
    }
    /// The bun for Gale is in the bag from the moment Crumb hands it over until she has eaten it.
    pub fn gale_bun(&self) -> bool { self.done(THISTLE) && !self.can(GALE) }
    pub(super) fn meet_gale(&mut self) {
        let c = self.steed; self.face(c);
        if self.gale_bun() { self.learn(GALE); self.mount = true; self.pos = self.steed; self.yaw = self.steed_yaw; self.happy = 3.; self.say("Munch! Gale lets you snuggle in", ""); self.msg_t = 5.; self.then("Leap with Z and hold it: Cloud Mane!"); self.synth.play(Tone::Blip, 900., -700., 0.5, 0.15); }
        else { self.tell("Gale sniffs. She would love a treat"); }
    }
    /// Until she knows you, she trots off from running feet. Soft feet may come close.
    fn shy_gale(&mut self, dt: f32) {
        if self.can(GALE) || self.mount { return; }
        let d = v3(self.steed.x - self.pos.x, 0., self.steed.z - self.pos.z); let r = d.dot(d); if r > 30. || self.path.soft || self.speed < 0.3 { return; }
        if self.path.shy <= 0. { self.synth.play(Tone::Blip, 800., -500., 0.3, 0.14); if r < 16. && self.quiet() { self.say(if self.can(SOFT) { "Too loud for Gale! Hold E, tiptoe" } else { "The shy sky colt trots away" }, ""); } }
        self.path.shy = 1.2; let a = atan2(d.x, d.z);
        for t in [0f32, 0.7, -0.7, 1.4, -1.4, 2.2, -2.2] { let q = self.steed + v3(sin(a + t), 0., cos(a + t)) * 5.; let o = self.world.inward(q, 1.6); let home = q.x * q.x + q.z * q.z < 330.; if home && !wet(q.x, q.z, 0.9) && o.dot(o) < 0.1 { self.steed_to = q; break; } }
        let _ = dt;
    }

    // ---- the seven ways in ----
    fn rings_step(&mut self, dt: f32, i: &Input) {
        if self.act == Act::Ride || self.act == Act::Cocoon || self.act == Act::Lull { return; }
        for k in 1..LANDS {
            // The gap and the cliff need no wall: see `ground.rs`.
            if k == GLASS || k == CRAG { continue; }
            let shut = self.closed(k); let walled = k == DUNES || k == SHARD; if !shut && !walled { continue; }
            let c = REGIONS[k].at; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); let d2 = dx * dx + dz * dz; let rim = REGIONS[k].r + RIM; if d2 > (rim + 3.) * (rim + 3.) { continue; }
            let d = sqrt(d2).max(0.01); let o = v3(dx, 0., dz) * recip(d); let inner = REGIONS[k].r + IN; let g = v3(self.pos.x - GATE[k].x, 0., self.pos.z - GATE[k].z); let at_gate = g.dot(g) < GAP * GAP * 1.6;
            if shut {
                // Ferns uncurl, and the crystal gate swings, for whoever is close and does the right thing.
                if (k == WOOD || k == SHARD) && self.passing(k) && d < rim + 2.6 { self.open_way(k); continue; }
                if d > rim + 0.6 { continue; }
                // Already inside: on the ground that counts as having come in. Anyone still in the air is carried back out by the wind.
                if d < inner - 1. { if self.grounded { self.open_way(k); self.say("You found a way in! It stays open", ""); } else { self.vel.y = self.vel.y.max(-1.2); self.vel.x += (o.x * 7.5 - self.vel.x) * (dt * 4.).min(1.); self.vel.z += (o.z * 7.5 - self.vel.z) * (dt * 4.).min(1.); } continue; }
                if self.passing(k) { if d < inner { self.open_way(k); } continue; }
                if k == THISTLE || k == FEN {
                    // The two soft ones turn you round. All the others are simply solid.
                    let least = rim - LEAN; let v = self.vel.x * o.x + self.vel.z * o.z; let push = 1.2 + 3. * (rim - d);
                    // Whoever keeps pushing hears why: at a walk the push alone stops them, long before `least`.
                    if d < rim - 0.3 && v < 0.5 && (i.x != 0. || i.y != 0.) { self.back(k); }
                    if d < rim && v < push { let s = (push - v) * (dt * 14.).min(1.); self.vel.x += o.x * s; self.vel.z += o.z * s; }
                    if d < least { self.pos.x = c.x + o.x * least; self.pos.z = c.z + o.z * least; let v = self.vel.x * o.x + self.vel.z * o.z; if v < 3. { self.vel.x += o.x * (3. - v); self.vel.z += o.z * (3. - v); } self.back(k); }
                    continue;
                }
            } else if at_gate || self.pos.y > self.world.floor(self.pos.x, self.pos.z) + TALL { continue; }
            // Beyond the edge of the land there is no wall. While the land is closed the wind keeps its place.
            if self.world.ground(c.x + o.x * rim, c.z + o.z * rim).is_none() && self.world.ground(self.pos.x, self.pos.z).is_none() { if shut { self.vel.x += (o.x * 7.5 - self.vel.x) * (dt * 4.).min(1.); self.vel.z += (o.z * 7.5 - self.vel.z) * (dt * 4.).min(1.); } continue; }
            // Solid, from both sides.
            if abs(d - rim) < 0.6 { let to = if d < rim && !shut { rim - 0.6 } else { rim + 0.6 }; self.pos.x = c.x + o.x * to; self.pos.z = c.z + o.z * to; let s = if d < rim && !shut { -1. } else { 1. }; let v = (self.vel.x * o.x + self.vel.z * o.z) * s; if v < 0. { self.vel.x -= o.x * v * s; self.vel.z -= o.z * v * s; } if shut { self.back(k); } }
        }
        // The boom-nut bush is in the way, too.
        { let (dx, dz) = (self.pos.x - NUTS.x, self.pos.z - NUTS.z); let d2 = dx * dx + dz * dz; if d2 < 0.64 && d2 > 0.0001 && self.pos.y < self.world.floor(NUTS.x, NUTS.z) + 1. { let k = 0.8 * recip(sqrt(d2)); self.pos.x = NUTS.x + dx * k; self.pos.z = NUTS.z + dz * k; } }
    }
    /// Standing at a way in that is still closed: a word about it, now and then.
    pub(super) fn back(&mut self, k: usize) {
        if self.path.back != k as u8 || self.path.back_t > 6. {
            let soft = k == THISTLE || k == FEN;
            self.tell(match k { CRAG if self.pos.y > crate::lay::LEDGE - 0.8 && !self.can(COAT) => "Brrr! Too cold up there without a coat", CRAG if self.pos.y > crate::lay::LEDGE - 0.8 && !self.can(CLIMB) => "Whoosh! Only claws hold on up here", CRAG if self.mount && self.can(CLIMB) => "Gale waits below. E: hop off", CRAG if self.can(CLIMB) && self.stage < 3 => "Puff! These cliffs need bigger paws", CRAG if self.can(CLIMB) => "Brrr! Too cold up there without a coat", DUNES if self.can(BOOM) => "Roll a boom-nut here, then stand back!", _ => BACK[k] });
            if soft { self.squash = 0.25; self.synth.play(Tone::Blip, 260., -120., 0.3, 0.2); let q = self.pos + v3(0., 0.6, 0.); self.burst(q, 10, rgb(REGIONS[k].ink), 1.4); }
            if k == SHARD { let n = self.shard_note() as usize; self.note_flash[n] = 1.; self.synth.play(Tone::Chime, SCALE[n], 0., 1.8, 0.25); }
        }
        // The fluff billows and the pools yawn to the end before they begin again, however long someone keeps pushing.
        if self.path.back != k as u8 || self.path.back_t > 2.8 || !(k == THISTLE || k == FEN) { self.path.back = k as u8; self.path.back_t = 0.; }
    }
    /// A way in opens, for good.
    pub(super) fn open_way(&mut self, k: usize) {
        if !self.closed(k) { return; }
        self.path.open |= 1 << k; self.path.thru = k as u8; self.path.thru_t = 0.; self.path.thru_a = atan2(self.pos.z - REGIONS[k].at.z, self.pos.x - REGIONS[k].at.x); self.dirty = true; self.happy = 2.; let q = self.pos + v3(0., 0.8, 0.); self.burst(q, 26, rgb(REGIONS[k].ink), 2.2);
        for (i, n) in [0usize, 1, 2, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 0.8 + 0.3 * i as f32, 0.2); }
        self.say(["", "Up on Highcrag! What a view", "Down comes the bridge!", "Good morning, ferns!", "BOOM! The way is open", "Not one sneeze! You are through", "Not one yawn! You are through", "The gate knows your song!"][k], ""); self.msg_t = 4.;
    }
    /// The crank of the bridge stands on the far side of the gap.
    pub fn crank_at(&self) -> V3 { let d = (REGIONS[GLASS].at - GATE[GLASS]).norm(); GATE[GLASS] + d * 1.6 + v3(-d.z, 0., d.x) * 1.9 }

    // ---- boom-nuts ----
    pub(super) fn nut_near(&self) -> bool { self.room == 0 && !self.mount && self.path.nut == 0 && self.grounded && self.by(NUTS, 1.7) }
    pub(super) fn nut_take(&mut self) {
        self.face(NUTS);
        if !self.can(BOOM) { self.tell("Fizzy nuts! Mr Moss loves loud things"); return; }
        if self.stage < 3 { self.squash = 0.3; self.tell("Hnngh! Too heavy for little paws"); return; }
        self.path.nut = 1; self.path.fuse = FUSE; self.happy = 1.; self.synth.play(Tone::Blip, 400., 600., 0.12, 0.2);
    }
    fn roll_nut(&mut self) {
        let f = v3(sin(self.yaw), 0., cos(self.yaw)); self.path.nut = 2; self.path.nut_at = self.pos + f * 0.8 + v3(0., 0.7, 0.); self.path.nut_v = f * 5.6 + v3(0., 2., 0.); self.path.fuse = FUSE; self.synth.play(Tone::Blip, 300., 300., 0.2, 0.2);
    }
    fn nut_step(&mut self, dt: f32) {
        self.path.boom_t += dt;
        if self.path.nut == 1 { if self.mount || self.act != Act::Free { self.path.nut = 0; } return; } if self.path.nut != 2 { return; }
        let mut q = self.path.nut_at + self.path.nut_v * dt; self.path.nut_v.y -= 13. * dt; let y = self.world.floor(q.x, q.z) + 0.25;
        // It stops against the rockfall.
        let (c, rim) = (REGIONS[DUNES].at, REGIONS[DUNES].r + RIM + 0.95); let (dx, dz) = (q.x - c.x, q.z - c.z); if self.closed(DUNES) && dx * dx + dz * dz < rim * rim { let k = rim * inv_sqrt(dx * dx + dz * dz); q.x = c.x + dx * k; q.z = c.z + dz * k; self.path.nut_v.x = 0.; self.path.nut_v.z = 0.; }
        if q.y < y { q.y = y; self.path.nut_v = v3(self.path.nut_v.x, abs(self.path.nut_v.y) * 0.35, self.path.nut_v.z) * (1. - 1.6 * dt); }
        self.path.nut_at = q; self.path.fuse -= dt; if self.rng.f() < dt * 30. { let u = v3(self.rng.range(-0.6, 0.6), 1.6, self.rng.range(-0.6, 0.6)); self.part(q + v3(0., 0.3, 0.), u, rgb(0xffd060), 0.4, 4.); }
        if self.path.fuse <= 0. { self.boom(q); }
    }
    fn boom(&mut self, at: V3) {
        self.path.nut = 0; self.path.boom_t = 0.; self.burst(at, 44, rgb(0xffb050), 3.6); self.burst(at, 30, rgb(0xb89a70), 2.6); self.synth.play(Tone::Whale, 90., -50., 0.9, 0.5); self.synth.play(Tone::Blip, 120., -90., 0.4, 0.4);
        // Too close: a somersault and a giggle, nothing worse.
        let d = v3(self.pos.x - at.x, 0., self.pos.z - at.z); if d.dot(d) < 7. && self.act == Act::Free { let n = if d.dot(d) > 0.01 { d.norm() } else { v3(1., 0., 0.) }; self.vel = n * 5. + v3(0., 5., 0.); self.grounded = false; self.happy = 2.; self.say("Boom! Hihi, sooty whiskers", ""); }
        let g = v3(GATE[DUNES].x - at.x, 0., GATE[DUNES].z - at.z); if self.closed(DUNES) && g.dot(g) < BLAST * BLAST { self.open_way(DUNES); }
        else if self.closed(DUNES) && self.quiet() { self.say("What a BOOM! Now one by the rockfall", ""); }
    }

    // ---- the lamp ----
    /// Helped all the near lands, and still small.
    pub fn may_try(&self) -> bool { self.stage < 3 && !self.can(TRIED) && self.done(THISTLE) && self.done(GLASS) && self.done(WOOD) }
    pub(super) fn try_lamp(&mut self) {
        let again = self.can(TRIED); self.path.flick = 0.; self.hist = [255; 6]; self.learn(TRIED); let c = self.wing(); let q = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 5.6, TOWER.z); self.burst(q, 40, c, 2.8); self.synth.play(Tone::Whale, 220., 60., 2., 0.25);
        if again { self.say("A flicker... and out it goes again", ""); self.msg_t = 5.; self.then("First a cocoon. Then you will be big!"); return; }
        self.say("It flickered! In YOUR colours!", ""); self.msg_t = 5.; self.then("Then it went out. So much light!"); self.then("You are still too small to hold it"); self.then("Part moth, aren't you? Spin a cocoon!");
    }
    pub fn wants_cocoon(&self) -> bool { self.can(TRIED) && self.stage < 3 }
    pub fn cocoon_ready(&self) -> bool { self.wants_cocoon() && self.path.fluff >= TUFTS && self.tummy > 0.5 && self.energy > 0.5 }
    pub fn may_end(&self) -> bool { self.lit && self.lights() == 7 }
    /// Story things at the foot of the tower: 1 the cocoon, 2 the last good night, 3 the Great Mope once more, 4 a cocoon that still lacks something.
    pub(super) fn tower_near(&self) -> u8 { let (dx, dz) = (self.pos.x - TOWER.x, self.pos.z - TOWER.z); if self.mount || dx * dx + dz * dz > 7.3 || self.pos.y > self.world.floor(TOWER.x, TOWER.z) + 3. { 0 } else if self.cocoon_ready() { 1 } else if self.may_end() { 2 } else if self.lit && !self.can(ENDED) { 3 } else if self.wants_cocoon() { 4 } else { 0 } }
    pub(super) fn tower_act(&mut self, k: u8) { match k { 1 => self.cocoon_start(), 2 => self.lull_start(), 4 => self.tell(if self.path.fluff < TUFTS { "Three tufts of fluff, from Thistledown" } else if self.tummy <= 0.5 { "Too hungry to spin. Berries first!" } else { "Too sleepy to spin. A nap first!" }), _ => self.hum_start() } }

    // ---- what to do next ----
    /// The story's part of the arrow. A song, a coin and a land take turns.
    pub(super) fn path_goal(&self) -> Option<(Option<V3>, &'static str)> {
        let land = |k: usize| Some((Some(if !self.closed(k) { REGIONS[k].at } else if k == DUNES && self.path.nut == 0 { NUTS } else { GATE[k] }), WAY[k]));
        let (done, near) = (self.lights(), |a: usize, b: usize| { let f = |k: usize| { let d = REGIONS[k].at - self.pos; if self.done(k) { 1e9 } else { d.x * d.x + d.z * d.z } }; if f(b) < f(a) { b } else { a } });
        if self.may_end() && !self.can(ENDED) { return Some((Some(TOWER), "To the tower! Say good night")); }
        if self.quest == 0 || self.qs == 3 { return None; }
        if !self.can(SOFT) { return Some((Some(FOLK[0]), "Miss Fern has a secret. Shh!")); }
        if !self.done(THISTLE) { return land(THISTLE); }
        if self.gale_bun() { return Some((Some(self.steed), "Hold E: tiptoe to Gale, with bun")); }
        if !self.can(SUN) { return Some((Some(KEEPER), "The Keeper would love a bun")); }
        if self.wants_cocoon() {
            if self.path.fluff < TUFTS { return Some((Some(self.tuft_next()), "Tiptoe for tufts of thistle fluff")); }
            if self.tummy <= 0.5 { return Some((Some(BUSHES[0]), "Eat first: a cocoon is hungry work")); }
            if self.energy <= 0.5 { return Some((Some(NEST), "Nap first, then spin your cocoon")); }
            return Some((Some(TOWER), "Spin your cocoon by the lamp"));
        }
        if self.stage < 3 {
            if done >= 3 { return Some(if self.learned & 4 == 0 { (Some(STONES[2]), "Learn the tune of the lamp") } else { (Some(TOWER), "Play Lantern Lull at the lamp") }); }
            return if done < self.quest || self.quest == 6 || self.learned == 15 && self.quest >= 4 { land(near(GLASS, WOOD)) } else { None };
        }
        // New wings go to the wind first. Then the islet, the whale, and the other lands as before.
        if !self.can(COAT) { return if self.done(THISTLE) { Some((Some(thistle::CRUMB), "Crumb could knit you a warm coat")) } else { land(THISTLE) }; }
        if !self.can(CLIMB) { return if self.done(WOOD) { Some((Some(wood::NANA), "The Nibs know how to climb")) } else { land(WOOD) }; }
        if !self.done(CRAG) { return land(CRAG); }
        if self.learned == 31 && !self.can(FLY) { return Some((None, "Play Whale Call, ride the whale!")); }
        if !self.done(GLASS) || !self.done(WOOD) { return land(near(GLASS, WOOD)); }
        if !self.can(BOOM) { return Some((Some(FOLK[1]), "Mr Moss has something LOUD")); }
        if !self.done(DUNES) && (done <= self.quest || self.learned & 15 == 15) { return land(DUNES); }
        if self.lit { if !self.can(HUM) { return Some((Some(TOWER), "Ask the Great Mope at the tower")); } if !self.done(FEN) || !self.done(SHARD) { return land(near(FEN, SHARD)); } }
        None
    }
    /// The words under the picture for story things that E does.
    pub(super) fn story_hint(&self) -> Option<&'static str> {
        if self.path.lesson == 1 { return Some("hold E and walk softly"); } if self.path.lesson == 2 { return Some("stand still, hold E: shine!"); }
        if self.act != Act::Free || self.room > 0 { return None; }
        if self.path.nut == 1 { return Some("E: roll it, then stand back!"); }
        if self.wants_cocoon() && self.path.fluff < TUFTS && self.by(self.tuft_next(), 4.5) { return Some("hold E: tiptoe to the fluff"); }
        // By a closed way in with the right skill: what to press.
        for k in 1..LANDS { if !self.closed(k) || !self.way_known(k) { continue; } let c = if k == GLASS { GATE[k] } else { REGIONS[k].at }; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); let r = if k == GLASS { 15. } else { REGIONS[k].r + RIM + 3.5 }; if dx * dx + dz * dz < r * r {
            return match k { CRAG => Some(if self.mount { "Gale waits below. E: hop off" } else { "walk up the cliff to climb" }), GLASS => Some(if { let d = self.pos - REGIONS[GLASS].at; d.x * d.x + d.z * d.z < crate::lay::GAP_IN * crate::lay::GAP_IN } { "that crank lowers the bridge" } else if self.mount { "gallop, then hold Z: leap!" } else { "Gale could leap this gap" }), WOOD => Some("stand still, hold E: shine!"), THISTLE => Some("hold E: tiptoe through"), DUNES => None, SHARD => Some(["hold A and hum with the gate", "hold S and hum with the gate", "hold D and hum with the gate", "hold F and hum with the gate", "hold G and hum with the gate"][self.shard_note() as usize % 5]), _ => Some("hold a note, and walk in") }; } }
        None
    }

    // ---- saving ----
    /// Story progress goes into bits that older games left at zero, so their saves still fit.
    pub(super) fn path_save(&self, b: &mut [u8; SAVE_LEN]) {
        let (p, done) = (&self.path, (1..LANDS).fold(0u8, |a, k| a | (self.done(k) as u8) << k)); let ch = self.tales.chests;
        b[12] |= p.fluff.min(3) << 2 | 0x80; b[44] |= (p.can as u8 & 15) << 4; b[45] |= ((p.can >> 4) as u8 & 31) << 3; b[47] |= (p.open >> 1 & 31) << 3; b[48] |= (p.open >> 6 & 3) << 2 | (done >> 1 & 15) << 4; b[49] |= (done >> 5 & 7) << 5; b[50] |= (ch >> 1 & 63) << 2; b[14] |= ch & 0x80; b[13] |= ((p.can >> 9) as u8 & 3) << 5;
    }
    pub(super) fn path_load(&mut self, b: &[u8; SAVE_LEN]) {
        self.path = Path::new(); self.tales = Tales::new();
        // A pet from before this story keeps everything it could already do.
        if b[12] & 0x80 == 0 { self.path.can = GALE | if self.stage > 1 { GLIDE } else { 0 } | if self.stage > 2 { FLY } else { 0 }; return; }
        let p = &mut self.path; p.fluff = b[12] >> 2 & 3; p.can = (b[44] >> 4) as u16 | ((b[45] >> 3) as u16) << 4 | (b[13] >> 5 & 3) as u16 * 512; p.open = (b[47] >> 3 & 31) << 1 | (b[48] >> 2 & 3) << 6; let done = (b[48] >> 4 & 15) << 1 | (b[49] >> 5 & 7) << 5; self.tales.chests = (b[50] >> 2 & 63) << 1 | b[14] & 0x80;
        // Just woken up, and no coat yet: whoever has not marvelled at the wings may still do so.
        if self.stage == 3 && self.can(TRIED) && !self.can(COAT) { self.path.woke = 0x8000; }
        for k in 1..LANDS { if done >> k & 1 == 1 { self.tales.step[k] = DONE; self.tales.got[k] = [0, 7, 0x77, 7, 0xff, 7, 7, 7][k]; } }
        self.set_bridge();
    }
    /// Test hooks.
    pub fn setup_path(&mut self, can: u16, open: u8, done: u8) { self.path = Path::new(); self.path.can = can; self.path.open = open; for k in 1..LANDS { self.tales.step[k] = if done >> k & 1 == 1 { DONE } else { NEW }; } self.set_bridge(); }
    pub fn setup_crank(&mut self) { self.open_way(GLASS); }
    pub fn feet(&self) -> f32 { self.pos.y }
    pub fn fetch_nut(&mut self) -> bool { let to = NUTS + (NUTS - REGIONS[DUNES].at).norm() * 1.2; self.walk_to(to, 0.9, 25.) && { self.press_e(); self.path.nut == 1 } }
    pub fn path_state(&self) -> (u16, u8, u8, u8, u8) { (self.path.can, self.path.open, (1..LANDS).fold(0u8, |a, k| a | (self.done(k) as u8) << k), self.path.fluff, self.stage) }
}
fn p_climb(c: &mut f32, dt: f32) { *c = (*c - dt * 3.).max(0.); }
