//! Game rules: hatching, caring for the Lumkin, songs, moonseeds and the whale ride.
use crate::finds::{self, CHESTS, COINS, CURIOS, FAVOURS, FIND_THEM, FOLK, FOODS, GIFTS, GIFT_IS, HABITS, HOLES, QUESTS, SPARKS, Want};
use crate::icons::{put, Icon, COIN, EMBLEM, FAINT, FOUND, GAP, PLAIN};
use crate::homes::{self, HOUSES};
use crate::audio::*;
use crate::gfx::*;
use crate::math::*;
use crate::models::*;
use crate::wide::{self, Place, NOTHING, PLACES};
use crate::world::*;

/// The first 64 bytes are the save as it always was, with its own checksum; the 32 behind them hold everything bought (`shop::Goods::pack`), with theirs.
pub const SAVE_LEN: usize = 96;
const MAGIC: u32 = 0x4c4d_4b31;
const KEEPER: V3 = v3(-1.7, 0., -2.7);
const BELLS: [(f32, f32); 12] = [(-0.5, 7.2), (3.4, 13.6), (13.0, 11.8), (15.2, -4.0), (6.6, -14.2), (-2.6, -10.8), (-15.0, -9.0), (-13.2, -0.8), (-14.6, 10.6), (2.0, 1.2), (23.2, -12.2), (7.0, 18.0)];
const DAY_LEN: f32 = 480.0;
/// Stands in a save for "Gale is with the pet": one step beyond the farthest place that fits.
const ASTRAY: u8 = 0x80;
const NP: usize = 70;

#[path = "fun.rs"] pub mod fun;
#[path = "log.rs"] pub mod log;
#[path = "shop.rs"] pub mod shop;
#[path = "tales.rs"] pub mod tales;
#[path = "crag.rs"] pub mod crag;
#[path = "glass.rs"] pub mod glass;
#[path = "wood.rs"] pub mod wood;
#[path = "dunes.rs"] pub mod dunes;
#[path = "thistle.rs"] pub mod thistle;
#[path = "fen.rs"] pub mod fen;
#[path = "shard.rs"] pub mod shard;
#[cfg(feature = "count")] #[path = "cast.rs"] pub mod cast;
use fun::*;
use shop::*;
#[path = "path.rs"] pub mod path; #[path = "cocoon.rs"] pub mod cocoon; #[path = "ending.rs"] pub mod ending; #[path = "rings.rs"] pub mod rings; #[path = "ground.rs"] pub mod ground; #[path = "tutor.rs"] pub mod tutor;
#[cfg(feature = "count")] #[path = "player.rs"] pub mod player;
use path::*;
use tales::*;
/// All buttons are "held" state; the game finds the edges itself.
#[derive(Clone, Copy, Default)]
pub struct Input { pub x: f32, pub y: f32, pub jump: bool, pub action: bool, pub menu: bool, pub back: bool, pub cam: f32, pub notes: u8, pub ch: u8, pub shake: bool, pub tilt: [f32; 2] }

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Scene { Title, Egg, Name, Play }
#[derive(Clone, Copy, PartialEq, Debug)] pub(crate) enum Act { Free, Shop, Dig, Eat, Sleep, Dance, Learn(u8), Ride, Duel, Cocoon, Lull, Swing }
#[derive(Clone, Copy, PartialEq, Debug)] enum Near { None, Bush(u8), Nest, Stone(u8), Whale, Steed, Keep(u8), Keeper, Folk(u8), Chest(u8), Hole(u8), House(u8), Door, Shelf, Race(u8), Spot(u8), Story(u8), Nut, Crank, Mirror, Piece(u8), Site(u8), Rockets }

/// How loud it is to begin with, and what each step means: every one sounds about as much louder as the one before.
const LOUD: u8 = 6; const LOUDNESS: [f32; 9] = [0., 0.035, 0.07, 0.125, 0.2, 0.31, 0.46, 0.68, 1.];
pub const SONGS: [[u8; 6]; 5] = [[0, 2, 3, 4, 3, 1], [2, 3, 2, 1, 0, 1], [4, 3, 1, 2, 0, 0], [0, 3, 1, 4, 2, 4], [0, 4, 0, 3, 0, 1]];
const SONG_NAMES: [&str; 5] = ["Season Round", "Bloom Jig", "Lantern Lull", "Feather Air", "Whale Call"];
const SONG_HELP: [&str; 5] = ["turns the season", "wakes the flowers", "dawn or dusk", "makes you light", "calls a friend"];
/// The letter, or on the Playdate the arrow, that stands for a note on signs out in the land.
fn sign(n: usize) -> &'static [u8; 5] { #[cfg(feature = "mono")] return crate::mono::shape(KEYS[n]); #[cfg(not(feature = "mono"))] crate::font::glyph(KEYS[n]) }
/// The note keys. On the Playdate: B held, with down, left, up, right or A.
const KEYS: &[u8; 5] = if crate::gfx::MONO { b"\x01\x02\x03\x04A" } else { b"ASDFG" };
/// Height of each note on the staff, in half-spaces above the bottom line.
const STEP: [i32; 5] = [2, 3, 4, 6, 7];
const NOTE_COL: [V3; 8] = [rgb(0xff7a7a), rgb(0xffa860), rgb(0xffe066), rgb(0x8fe07a), rgb(0x66dccb), rgb(0x74b4ff), rgb(0xa896ff), rgb(0xff96d6)];

#[derive(Clone, Copy)] struct Part { p: V3, v: V3, c: V3, life: f32, g: f32 }
#[derive(Clone, Copy)] struct Flower { p: V3, age: f32, k: u8 }

pub struct Game {
    pub scene: Scene, pub world: World, pub synth: Synth, rng: Rng, t: f32, scene_t: f32, prev: Input,
    name: [u8; 8], name_n: usize, warm: f32,
    pos: V3, vel: V3, yaw: f32, speed: f32, walk: f32, grounded: bool, flap: f32, squash: f32, blink: f32, happy: f32, look: f32, idle: f32, target: Option<V3>, flaps: u8, wing_air: f32,
    tummy: f32, joy: f32, energy: f32, glow: f32, stage: u8, learned: u8, seeds: u8, fruit: [f32; BUSHES.len()],
    act: Act, act_t: f32, learn_i: usize, hist: [u8; 6], hist_t: f32, note_flash: [f32; 8],
    pub day: f32, feather: f32, whale_t: f32, whale_a: f32, evolve: f32,
    /// Open page: 0 none, 1 map of the whole land, 2 songbook, 3 treasures, 4 missions, 5 the map close up.
    page: u8,
    /// Curios dug up (count), sparks caught (bits), and the Keeper's favour: its number, and whether it is done.
    /// Missions: which one (also how many coins are found), and its step: 0 not asked, 1 asked, 2 ready to hand in, 3 chest known.
    quest: u8, qs: u8,
    /// 0 outdoors, else one more than the house we are in. `cut` moves the camera at once.
    room: u8, cut: bool,
    /// Game days, and this week's surprise: 0 waiting, 1 found, 2 finished.
    days: u8, gift: u8, grow: f32, pal: V3, detail: f32, over: f32,
    curios: u8, sparks: u32, favour: u8, done: bool, hunting: bool, warmth: f32, lit: bool, lit_t: f32,
    pub wide: wide::Wide, pub tales: Tales, pub path: Path, ways: ground::Ways, end: ending::End,
    fun: Fun, goods: Goods, cam_yaw: f32, cam: V3, cam_look: V3, parts: [Part; NP], /** Which parts still fly, a bit each: most of the time few do, and looking at them all costs more than moving those. */ alive: u128, pi: usize, flowers: [Flower; 40], fi: usize, /** Seconds for which there may be flowers. */ bloom: f32,
    msg: [u8; 40], msg_n: usize, msg_t: f32, fade: f32, save_t: f32, dirty: bool, safe: V3, resume: bool, pub tris: u32,
    mount: bool, steed: V3, steed_yaw: f32, steed_to: V3, /** Where Gale last stood clear of everything, with the fountain and the bridge as they were. */ steed_ok: (V3, f32, bool), steed_speed: f32, steed_walk: f32, bells: u8, scarf: u8, bell: [f32; 12],
    /// Optional cycle counter and the cost of each drawing stage, for tuning on the device.
    /// Sound is off until the player presses M; the choice is saved.
    pub mute: bool, /** How loud, 1 to 8. */ pub loud: u8, /** Seconds the volume bar still shows. */ loud_t: f32,
    /// K saves at once and says so. 1 asked, 2 being written, 3 written, 4 could not, 5 no pet yet; and how long the words still show.
    kept: u8, kept_t: f32,
    /// What this player does and skips, kept on the device to help improve the game.
    pub log: log::Log, /** What teaches the instrument. */ tutor: tutor::Tutor,
    /// Percent left in the battery, set from outside; 255 is unknown, and then nothing about it shows. Low from 15 down to when it is back at 20.
    pub battery: u8, weary: bool, /** The player has been told, until it has been charged. */ weary_told: bool,
    /// Smoothed frames per second, shown in the corner until P hides it.
    fps: f32, show_fps: bool, /** Counts steps, for what need not be done at each. */ turn: u8, pub clock: fn() -> u32, pub prof: [u32; 8],
}

/// Metres to the end of the fog on the Playdate.
#[cfg(feature = "mono")] const FOG: f32 = match option_env!("FOG") { Some(s) => { let b = s.as_bytes(); let mut n = 0; let mut i = 0; while i < b.len() { n = n * 10 + (b[i] - b'0') as u32; i += 1; } n as f32 } None => 45. };
impl Game {
    pub fn new(grid: &'static mut crate::land::Grid, seed: u32, save: Option<&[u8; SAVE_LEN]>) -> Game {
        let mut slot = core::mem::MaybeUninit::uninit(); Game::new_in(&mut slot, grid, seed, save);
        // Safety: `new_in` fills every field.
        unsafe { slot.assume_init() }
    }
    /// The same, built where it will stay, one field at a time: the Cardputer has no room to put it together on the stack.
    pub fn new_in<'a>(slot: &'a mut core::mem::MaybeUninit<Game>, grid: &'static mut crate::land::Grid, seed: u32, save: Option<&[u8; SAVE_LEN]>) -> &'a mut Game {
        // Never inlined, so that no two fields are on the stack at once.
        #[inline(never)] unsafe fn put<T>(at: *mut T, make: impl FnOnce() -> T) { unsafe { at.write(make()) } }
        // Safety: every field is written exactly once; the pattern does not compile if one is missing.
        macro_rules! fill { ($p:expr, $($f:ident : $v:expr),* $(,)?) => {{ let p: *mut Game = $p; let _ = |g: Game| { let Game { $($f: _),* } = g; }; $( unsafe { put(&raw mut (*p).$f, || $v); } )* unsafe { &mut *p } }}; }
        let g = fill!(slot.as_mut_ptr(),
            scene: Scene::Title, world: World::new(grid), synth: Synth::new(), rng: Rng(seed | 1), t: 0., scene_t: 0., prev: Input::default(),
            name: *b"LUMKIN  ", name_n: 0, warm: 0.,
            pos: v3(-2.6, 0., 2.6), vel: V3::default(), yaw: 0.6, speed: 0., walk: 0., grounded: true, flap: 0., squash: 0., blink: 0., happy: 0., look: 0., idle: 0., target: None, flaps: 0, wing_air: 1.,
            tummy: 0.7, joy: 0.7, energy: 0.9, glow: 0., stage: 0, learned: 0, seeds: 0, fruit: [1.; BUSHES.len()],
            act: Act::Free, act_t: 0., learn_i: 0, hist: [255; 6], hist_t: 0., note_flash: [0.; 8],
            day: 0.1, feather: 0., whale_t: 0., whale_a: 0., evolve: 0., page: 0, room: 0, cut: false, quest: 0, qs: 0, days: 0, gift: 0, grow: 0., pal: V3::default(), detail: if MONO { 0.55 } else { 1. }, over: -1., curios: 0, sparks: 0, favour: 0, done: false, hunting: false, warmth: 0., lit: false, lit_t: 0.,
            wide: wide::Wide::new(), tales: Tales::new(), path: Path::new(), ways: ground::Ways::new(), end: ending::End::new(), fun: Fun::new(), goods: Goods::new(), cam_yaw: 0.6, cam: v3(0., 6., -12.), cam_look: V3::default(), parts: [Part { p: V3::default(), v: V3::default(), c: V3::default(), life: 0., g: 0. }; NP], alive: 0, pi: 0,
            flowers: [Flower { p: V3::default(), age: -1., k: 0 }; 40], fi: 0, bloom: 0.,
            msg: [0; 40], msg_n: 0, msg_t: 0., fade: 1., save_t: 0., dirty: false, safe: v3(-2.6, 0.5, 2.6), resume: false, tris: 0,
            mount: false, steed: v3(2.2, 0., 11.4), steed_yaw: 2.4, steed_to: v3(2.2, 0., 11.4), steed_ok: (V3 { x: 0., y: -99., z: 0. }, 0., false), steed_speed: 0., steed_walk: 0., bells: 0, scarf: 0, bell: [1.; 12], mute: !MONO, loud: if MONO { 8 } else { LOUD }, loud_t: 0., kept: 0, kept_t: 0., log: log::Log::new(), tutor: tutor::Tutor::NEW, battery: 255, weary: false, weary_told: false, fps: 30., show_fps: true, turn: 0, clock: || 0, prof: [0; 8],
        );
        g.pos.y = g.world.floor(g.pos.x, g.pos.z);
        if let Some(s) = save { g.resume = g.load(s); }
        g
    }
    // ---- saving ----
    fn sum(b: &[u8]) -> u32 { b.iter().fold(0x811c_9dc5, |h, x| (h ^ *x as u32).wrapping_mul(0x0100_0193)) }
    fn save(&self) -> [u8; SAVE_LEN] {
        let mut b = [0u8; SAVE_LEN];
        b[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        b[4..12].copy_from_slice(&self.name); b[12] = self.stage; b[13] = self.learned; b[14] = self.seeds; b[15] = self.true_season() | (self.lit as u8) << 2; b[16] = self.name_n as u8; b[17] = self.bells; b[18] = self.scarf; b[19] = !self.mute as u8 | self.loud << 1;
        for (i, f) in [self.tummy, self.joy, self.energy, self.glow, self.day].iter().enumerate() { b[20 + i * 4..24 + i * 4].copy_from_slice(&f.to_le_bytes()); }
        b[40..44].copy_from_slice(&self.sparks.to_le_bytes()); b[43] = self.fun.wish_n.min(127) | (self.fun.asked as u8) << 7; b[44] = self.curios; b[45] = self.favour; b[46] = self.done as u8 | (self.hunting as u8) << 1 | self.fun.cheered << 2;
        b[47] = self.quest; b[48] = self.qs; b[49] = self.days; b[50] = self.gift;
        // Where we are, to the centimetre. Indoors counts as standing at that house's door.
        let p = if self.room > 0 { HOUSES[(self.room as usize - 1).min(2)].door() } else { self.pos };
        for (i, f) in [p.x, p.z].iter().enumerate() { b[51 + i * 2..53 + i * 2].copy_from_slice(&((clamp(*f, -300., 300.) * 100.) as i16).to_le_bytes()); }
        b[55] = ((wrap_angle(self.yaw) + PI) * 40.) as u8; b[56] = 1 | self.fun.best[1].min(127) << 1; b[59] = self.fun.best[0]; 
        // Gale's place reaches 25 m from the middle. When she is farther off, she is found beside the pet next time.
        if abs(self.steed.x) > 25. || abs(self.steed.z) > 25. { b[57] = ASTRAY; b[58] = ASTRAY; } else { b[57] = (self.steed.x * 5.) as i8 as u8; b[58] = (self.steed.z * 5.) as i8 as u8; }
        self.path_save(&mut b); if self.tutor.knows && self.learned == 0 { b[13] |= 0x80; }
        let c = Self::sum(&b[..60]); b[60..64].copy_from_slice(&c.to_le_bytes()); self.goods.pack(&mut b); b
    }
    fn load(&mut self, b: &[u8; SAVE_LEN]) -> bool {
        let u = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        if u(0) != MAGIC || u(60) != Self::sum(&b[..60]) { return false; }
        let f = |i: usize, lo: f32, hi: f32| { let x = f32::from_bits(u(20 + i * 4)); if x >= lo && x <= hi { x } else { lo.max(0.5f32.min(hi)) } };
        self.tummy = f(0, 0., 1.); self.joy = f(1, 0., 1.); self.energy = f(2, 0., 1.); self.glow = f(3, 0., 1e6); self.day = f(4, 0., 1.);
        self.name.copy_from_slice(&b[4..12]); for c in self.name.iter_mut() { if !(32..=122).contains(c) { *c = b' '; } }
        self.name_n = (b[16] as usize).clamp(1, 8); self.stage = (b[12] & 3).max(1); self.learned = b[13] & 31; self.tutor.knows = b[13] & 0x80 != 0; self.seeds = b[14] & 127; self.bells = b[17].min(PURSE); self.scarf = b[18].min(6); if !MONO { self.mute = b[19] & 1 == 0; self.loud = match b[19] >> 1 { n @ 1..=8 => n, _ => LOUD }; }
        self.sparks = u(40) & 0xf_ffff; self.curios = (b[44] & 15).min(8); self.favour = (b[45] & 7).min(FAVOURS.len() as u8); self.done = b[46] & 1 != 0; self.hunting = b[46] & 2 != 0; self.fun.cheered = b[46] >> 2; self.fun.wish_n = b[43] & 127; self.fun.asked = b[43] >> 7 == 1; if self.fun.wish_n >= 99 { self.fun.wish_t = 0.; } self.fun.best = [b[59], b[56] >> 1];
        self.quest = (b[47] & 7).min(6); self.qs = b[48] & 3; self.days = (b[49] & 31) % 21; self.gift = (b[50] & 3).min(2); self.grow = if self.gift > 0 { 1. } else { 0. };
        self.path_load(b); self.goods.unpack(b); self.world.basin = if self.goods.built[0] > 0 { BASIN } else { 0. };
        self.lit = b[15] & 4 != 0; self.world.season = b[15] & 3; self.world.prev = self.world.season;
        // Older saves have no place in them, and nobody should wake up in mid-air beyond the edge.
        if b[56] & 1 == 1 {
            let at = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]) as f32 * 0.01; let mut p = v3(at(51), 0., at(53));
            if self.world.ground(p.x, p.z).is_some() { self.world.collide(&mut p); if let Some(y) = self.world.ground(p.x, p.z) { p.y = y; self.pos = p; self.safe = p + v3(0., 0.5, 0.); self.yaw = b[55] as f32 * 0.025 - PI; self.cam_yaw = self.yaw; } }
            let (x, z) = if b[57] == ASTRAY { self.beside() } else { (b[57] as i8 as f32 * 0.2, b[58] as i8 as f32 * 0.2) }; if self.world.ground(x, z).is_some() { self.steed = v3(x, 0., z); self.steed_to = self.steed; }
        }
        if !self.firm() { self.safe = self.sound(self.pos); }
        self.wide.settle(self.pos); true
    }
    /// A dry, level spot for Gale next to the pet.
    fn beside(&self) -> (f32, f32) {
        let p = self.pos; for k in 0..16 { let (a, r) = (self.yaw + 1.2 + k as f32 * 2.4, 2.2 + 0.25 * k as f32); let q = v3(p.x + r * sin(a), p.y, p.z + r * cos(a)); let mut c = q; self.world.collide(&mut c);
            if let Some(y) = self.world.ground(q.x, q.z) { let (o, m) = (self.world.inward(q, 1.6), c - q); if abs(y - p.y) < 1.2 && o.dot(o) < 0.1 && m.dot(m) < 1e-4 && !wet(q.x, q.z, 0.9) { return (q.x, q.z); } } }
        (2.2, 11.4)
    }
    /// The game as it is right now, once there is a pet to keep.
    pub fn snapshot(&self) -> Option<[u8; SAVE_LEN]> { if self.scene == Scene::Play && self.stage > 0 { Some(self.save()) } else { None } }
    /// Returns a save image when there is something worth writing.
    pub fn take_save(&mut self) -> Option<[u8; SAVE_LEN]> {
        if self.scene == Scene::Play && self.stage > 0 && (self.dirty || self.save_t > 90.0 || self.kept == 1) { self.dirty = false; self.save_t = 0.0; if self.kept == 1 { self.kept = 2; } Some(self.save()) } else { None }
    }
    /// Whoever stored the last save says here whether it worked. Only then is the player told that it is safe to turn off.
    pub fn saved(&mut self, ok: bool) { if self.kept == 2 { self.kept = if ok { 3 } else { 4 }; self.kept_t = 5.; if ok { self.synth.play(Tone::Chime, 660., 0., 0.5, 0.2); } } }
    /// What the save key has to say right now, or nothing.
    pub fn save_words(&self) -> &'static str { if self.kept_t <= 0. { "" } else { ["", "Saving...", "Saving...", "Saved! OK to turn off", "Not saved! Press K again", "Nothing to save yet"][(self.kept as usize).min(5)] } }
    // ---- helpers ----
    fn say(&mut self, a: &str, b: &str) { let mut n = 0; for c in a.bytes().chain(b.bytes()).take(40) { self.msg[n] = c; n += 1; } self.msg_n = n; self.msg_t = 3.6; }
    fn name_str(&self) -> &str { core::str::from_utf8(&self.name[..self.name_n.max(1)]).unwrap_or("Lumkin") }
    fn part(&mut self, p: V3, v: V3, c: V3, life: f32, g: f32) { self.parts[self.pi] = Part { p, v, c, life, g }; self.alive |= 1 << self.pi; self.pi = (self.pi + 1) % NP; }
    fn burst(&mut self, p: V3, n: usize, c: V3, sp: f32) { for _ in 0..n { let (a, u) = (self.rng.f() * TAU, self.rng.f()); let v = v3(cos(a) * sp, (1.0 + u * 1.5) * sp, sin(a) * sp); self.part(p, v, c, 0.5 + 0.6 * u, 4.0); } }
    fn love(&mut self, joy: f32, glow: f32) {
        self.joy = clamp(self.joy + joy, 0., 1.); self.glow += glow; self.happy = 2.2; self.dirty = true;
    }
    fn whale_at(&self) -> M {
        let a = self.whale_a; let (r, y) = whale_path(a); let r = r + self.fun.swing; let y = y - 1.5 + self.fun.lift + 1.1 * sin(a * 2.0) + smooth(6., 0., self.whale_t) * 14.0 + smooth(54., 60., self.whale_t) * 14.0;
        M::trans(v3(r * cos(a), y, r * sin(a))).ry(-a).rz(-0.16).rx(-0.12 * cos(a * 2.0))
    }
    fn near(&self) -> Near {
        let d = |c: V3, r: f32| { let q = v3(self.pos.x - c.x, 0., self.pos.z - c.z); q.dot(q) < r * r };
        if self.room > 0 { return self.room_near(); }
        // Paws full: E rolls the boom-nut, whoever else is about.
        if self.path.nut == 1 { return Near::None; }
        // Hands off until "GO!". After that a race stops nothing else.
        if self.holding() { return Near::None; }
        if self.qs == 3 && self.quest < 6 && d(self.chest_at(self.quest as usize), 1.6) { return Near::Chest(self.quest); }
        let tower = self.tower_near(); if tower == 1 || tower == 2 && !self.can(ENDED) { return Near::Story(tower); }
        if self.nut_near() { return Near::Nut; } if self.closed(GLASS) && self.by(self.crank_at(), 1.8) { return Near::Crank; }
        // Gale grazes everywhere: whatever is nearer than she is comes first, and for a shy Gale the bun does.
        let far = |c: V3| { let (x, z) = (self.pos.x - c.x, self.pos.z - c.z); x * x + z * z };
        let gale = if !self.mount && d(self.steed, 1.9) { far(self.steed) } else { 1e9 }; if gale < 1e9 && self.gale_bun() { return Near::Steed; } let near = |c: V3| far(c) < gale;
        for (i, s) in STONES.iter().enumerate() { if self.learned >> i & 1 == 0 && d(*s, 2.2) && near(*s) { return Near::Stone(i as u8); } }
        for (i, b) in BUSHES.iter().enumerate() { if d(*b, 1.8) && near(*b) && self.fruit[i] >= 1. { return Near::Bush(i as u8); } }
        if let Near::Race(k) = self.race_near() { return Near::Race(k); }
        if d(NEST, 2.0) && near(NEST) { return Near::Nest; }
        if d(KEEPER, 2.0) && near(KEEPER) { return Near::Keeper; }
        if d(FOLK[1], 2.1) && near(FOLK[1]) { return Near::Folk(1); }
        if let Some(k) = self.keep_near() { return Near::Keep(k); }
        for (k, q) in PLACES.iter().enumerate() { if !q.near(self.pos, 0.) { continue; } if (q.hint)(self).is_some() { return if gale < 0.8 && self.done(q.region) { Near::Steed } else { Near::Spot(k as u8) }; } }
        for (i, h) in HOUSES.iter().enumerate() { if d(h.door(), if self.mount { 1.7 } else { 1.15 }) && (near(h.door()) || far(h.door()) < 0.4) { return Near::House(i as u8); } }
        for i in 0..CHESTS.len() { if i as u8 >= self.quest && d(self.chest_at(i), 1.6) && near(self.chest_at(i)) { return Near::Chest(i as u8); } }
        if self.week() == 2 && self.gift > 0 && !self.mount { for (i, c) in HOLES.iter().enumerate() { if d(*c, 0.9) && near(*c) { return Near::Hole(i as u8); } } }
        // A buried curio, right here: it never hides a door, a stone or a friend, but Gale and the whale can wait.
        if self.warmth > 0.8 && self.grounded && !self.mount { return Near::None; }
        // What bells can do comes after everything the story may want here: a sign, the fountain, the swing, the rocket box.
        if !self.mount && self.act == Act::Free { let (n, c) = self.site_near(); if n != Near::None && near(c) && self.story_hint().is_none() { return n; } }
        if gale < 1e9 && !self.by_tuft() { return Near::Steed; }
        if self.whale_t > 6. && self.whale_t < 54. && !self.mount && !self.hold_here() { return Near::Whale; }
        // Things that can wait: the Great Mope once more, and stones that have nothing new to teach.
        if tower > 0 { return Near::Story(tower); }
        for (i, s) in STONES.iter().enumerate() { if !self.mount && d(*s, 2.2) { return Near::Stone(i as u8); } }
        Near::None
    }
    fn set(&mut self, a: Act) { if self.act == Act::Lull && a != Act::Lull { self.curtain_down(); } if a != Act::Free { self.hop_off(); self.vel.x = 0.; self.vel.z = 0.; self.speed = 0.; } self.act = a; self.act_t = 0.; self.target = None; self.goods.trying = 0; }

    pub fn update(&mut self, dt: f32, input: &Input) {
        let dt = clamp(dt, 0.001, 0.1);
        if !MONO { self.fps += (recip(dt) - self.fps) * 0.06; }
        // Ease off distant detail when frames run late, and bring it back when there is time to spare.
        if MONO { } else if self.fps < 29.7 { self.detail = (self.detail - dt * 0.25).max(0.55); } else if self.fps > 32.5 { self.detail = (self.detail + dt * 0.1).min(1.); }
        let mut i = *input; self.holds_notes(dt, &mut i); let p = self.prev; self.prev = i; self.loud_t -= dt; self.kept_t -= dt;
        // The sound and fps keys work everywhere but in a name, and nothing else ever hears of them: no scene is skipped by turning it down. The Playdate has a volume of its own.
        if !MONO && self.scene != Scene::Name { match i.ch { b'p' | b'P' => self.show_fps = !self.show_fps, b'm' | b'M' => self.sound_is(self.mute, self.loud), b'-' | b'_' => { let n = if self.mute { 0 } else { self.loud }; if n <= 1 { self.sound_is(false, 1); } else { self.sound_is(true, n - 1); } } b'=' | b'+' => { let n = if self.mute { self.loud } else { (self.loud + 1).min(8) }; self.sound_is(true, n); } b'k' | b'K' => { self.kept = if self.snapshot().is_some() { 1 } else { 5 }; self.kept_t = 3.; } _ => {} } if matches!(i.ch, b'k' | b'K' | b'p' | b'P' | b'm' | b'M' | b'-' | b'_' | b'=' | b'+') { i.ch = 0; } }
        let (jump, act, menu, back) = (i.jump && !p.jump, i.action && !p.action, i.menu && !p.menu, i.back && !p.back);
        let any = jump || act || menu || i.ch != 0 || i.notes & !p.notes != 0 || (i.x != 0. && p.x == 0.) || (i.y != 0. && p.y == 0.);
        self.t += dt; if self.t > 10_000. { self.t -= 9424.778; }
        self.scene_t += dt; self.fade = (self.fade - dt * 1.6).max(0.); self.msg_t -= dt;
        for f in self.note_flash.iter_mut() { *f = (*f - dt * 2.5).max(0.); }
        // The change of season gathers speed, and is all round the land in some four seconds.
        self.world.wave = (self.world.wave + dt * (9.0 + 0.6 * self.world.wave)).min(WAVE_MAX);
        // The Playdate's band runs half a second ahead anyway.
        self.turn = self.turn.wrapping_add(1); if !MONO || self.turn & 3 == 0 { let c = self.cue(); self.synth.cue(c); }
        let mut left = self.alive; while left != 0 { let k = left.trailing_zeros() as usize; left &= left - 1; let q = &mut self.parts[k % NP]; if q.life > 0. { q.life -= dt; q.v.y -= q.g * dt; q.p = q.p + q.v * dt; } else { self.alive &= !(1 << k); } }
        if self.bloom > 0. { self.bloom -= dt; for f in self.flowers.iter_mut() { if f.age >= 0. { f.age += dt; if f.age > 50. { f.age = -1.; } } } }
        match self.scene {
            Scene::Title => {
                self.cam_yaw += dt * 0.12; self.day += dt / 90.; self.day -= floor(self.day);
                // Starting over needs a long hold, and the old save stays until the new egg hatches.
                if menu && self.resume && self.scene_t > 0.6 { self.over = if self.over < 0. { 0. } else { -1. }; }
                else if self.over >= 0. { if i.jump { self.over += dt; if self.over > 3. { self.start_over(); } } else { self.over = 0.; if any && !jump { self.over = -1.; } } }
                else if self.scene_t > 0.6 && any { self.go(if self.resume { Scene::Play } else { Scene::Egg }); self.day = if self.resume { self.day } else { 0.02 }; }
            }
            Scene::Egg => {
                if any { self.warm += 0.055; self.synth.play(Tone::Chime, 440. + 500. * self.warm, 0., 0.6, 0.25); let q = self.pos; self.burst(q + v3(0., 0.6, 0.), 3, rgb(0xffd890), 1.0); }
                else { self.warm = (self.warm - dt * 0.01).max(0.); }
                if self.warm >= 1. { self.stage = 1; let q = self.pos; self.burst(q + v3(0., 0.6, 0.), 40, rgb(0xf4ecff), 2.2); for n in [0, 2, 3, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 2.0, 0.2); } self.go(Scene::Name); self.happy = 3.; }
            }
            Scene::Name => {
                self.happy = 1.;
                if i.ch == 8 { self.name_n = self.name_n.saturating_sub(1); }
                else if i.ch == 13 && self.scene_t > 0.5 { if self.name_n == 0 { self.name = *b"LUMKIN  "; self.name_n = 6; } self.go(Scene::Play); self.dirty = true; self.say("Hello, ", ""); let nm = self.name; let n = self.name_n; let mut b = [0u8; 9]; b[..n].copy_from_slice(&nm[..n]); b[n] = b'!'; self.say("Hello, ", core::str::from_utf8(&b[..n + 1]).unwrap_or("")); }
                else if (33..=122).contains(&i.ch) && self.name_n < 8 && self.scene_t > 1.2 { self.name[self.name_n] = i.ch.to_ascii_uppercase(); self.name_n += 1; self.synth.play(Tone::Chime, SCALE[self.name_n % 5], 0., 0.5, 0.25); }
            }
            Scene::Play => self.play(dt, &i, &p, jump, act, menu, back),
        }
        self.watch(dt, jump, act); self.power();
        if self.scene == Scene::Play && self.room == 0 { let p = self.pos; self.wide.step(dt, p); for q in PLACES { (q.update)(self, dt); } self.tales(dt); }
        self.camera(dt, &i);
    }
    /// The low battery is told once a charge, at a moment when nothing else is being said or done.
    fn power(&mut self) {
        let b = self.battery; self.weary = b <= if self.weary { 19 } else { 15 }; if (50..=100).contains(&b) { self.weary_told = false; }
        if self.weary && !self.weary_told && self.scene == Scene::Play && self.scene_t > 5. && self.act == Act::Free && self.page == 0 && self.fun.run == 0 && self.msg_t <= 0. { self.weary_told = true; self.say("Battery low! Please charge me soon!", ""); self.msg_t = 6.; }
    }
    /// Test hook: jump to a state (used by the simulator and remote checks).
    pub fn setup(&mut self, stage: u8, learned: u8, seeds: u8, day: f32, x: f32, z: f32) { self.stage = stage; self.learned = learned; self.seeds = seeds; self.day = day; self.glow = [0., 1., 23., 61.][stage as usize & 3]; self.path = Path::new(); self.path.can = ALL & !ENDED; self.path.open = 0xfe; self.pos = v3(x, self.world.floor(x, z), z); self.vel = V3::default(); self.scene = Scene::Play; self.room = 0; self.scene_t = 20.; self.name = *b"MOMO    "; self.name_n = 4; self.fade = 0.; self.world.refresh(); if self.firm() { self.safe = self.pos; } self.wide.settle(self.pos); }
    /// For pictures: put the camera anywhere.
    pub fn setup_eye(&mut self, eye: V3, look: V3) { self.cam = eye; self.cam_look = look; }
    pub fn window_true(&self, x: f32, z: f32) -> bool { self.world.window_true(x, z) }
    pub fn eye(&self) -> V3 { self.cam }
    pub fn eye_look(&self) -> V3 { self.cam_look }
    /// For tests and pictures: jump to a mission step, day and surprise.
    pub fn setup_room(&mut self, k: u8) { self.enter(k); self.fade = 0.; }
    /// Test hook: the detail the game would settle on when the device is slow (0.55) or quick (1).
    pub fn page_is(&self) -> u8 { self.page }
    pub fn setup_detail(&mut self, k: f32) { self.detail = k; }
    pub fn setup_quest(&mut self, quest: u8, qs: u8, days: u8, gift: u8, bells: u8) { self.quest = quest.min(6); self.qs = qs; self.days = days % 21; self.gift = gift; self.grow = if gift > 0 { 1. } else { 0. }; self.pal = self.pos; self.bells = bells.min(PURSE); }
    pub fn progress(&self) -> (u8, u8, u8, u8) { (self.quest, self.qs, self.gift, self.bells) }
    /// True while every number the renderer relies on is finite and sane.
    /// Where the pet is, and whether that is a plain spot outdoors on solid ground.
    pub fn place(&self) -> (f32, f32, bool) { (self.pos.x, self.pos.z, self.room == 0 && self.world.ground(self.pos.x, self.pos.z).is_some()) }
    pub fn healthy(&self) -> bool { let ok = |v: V3| v.dot(v) < 1e6; ok(self.pos) && ok(self.vel) && ok(self.cam) && ok(self.cam_look) && abs(self.yaw) < 1e5 && abs(self.cam_yaw) < 1e5 && self.t >= 0. }
    pub fn stats(&self) -> (u8, u8, u8, f32) { (self.stage, self.learned, self.seeds, self.glow) }
    pub(crate) fn act_code(&self) -> u8 { match self.act { Act::Free => 0, Act::Shop => 1, Act::Dig => 2, Act::Eat => 3, Act::Sleep => 4, Act::Dance => 5, Act::Learn(_) => 6, Act::Ride => 7, Act::Duel => 8, Act::Cocoon => 9, Act::Lull => 10, Act::Swing => 11 } }
    fn go(&mut self, s: Scene) { self.scene = s; self.scene_t = 0.; self.fade = 0.8; }

    fn start_over(&mut self) { self.fun = Fun::new(); self.tutor = tutor::Tutor::NEW; self.goods = Goods::new(); self.world.basin = 0.; self.wide = wide::Wide::new(); self.tales = Tales::new(); self.path = Path::new(); self.world.refresh(); self.pos = v3(-2.6, self.world.floor(-2.6, 2.6), 2.6); self.safe = self.pos + v3(0., 0.5, 0.); self.vel = V3::default(); self.mount = false; self.steed = v3(2.2, 0., 11.4); self.steed_to = self.steed;
        self.name = *b"LUMKIN  "; self.name_n = 0; self.warm = 0.; self.stage = 0; self.learned = 0; self.seeds = 0; self.bells = 0; self.scarf = 0; self.tummy = 0.7; self.joy = 0.7; self.energy = 0.9; self.glow = 0.;
        self.curios = 0; self.sparks = 0; self.favour = 0; self.done = false; self.hunting = false; self.lit = false; self.room = 0; self.quest = 0; self.qs = 0; self.days = 0; self.gift = 0; self.grow = 0.; self.fruit = [1.; BUSHES.len()]; self.bell = [1.; 12];
        self.world.season = 0; self.world.prev = 0; self.resume = false; self.dirty = false; self.over = -1.; self.day = 0.02; self.go(Scene::Egg);
    }
    /// Back to the title screen; any key goes on from here.
    pub fn to_title(&mut self) { self.fun.away = 0.; self.set(Act::Free); self.page = 0; self.fun.run = 0; self.whale_t = 0.; self.resume = true; self.over = -1.; self.go(Scene::Title); }
    /// For the Playdate, whose frames can take longer than `update` may be told at once: how long the last frame really was, in seconds, and how much of that was work (0: not known).
    pub fn frame_was(&mut self, secs: f32, work: f32) {
        // Frames in the last half second or so. Each counts for as long as it lasted, or a few quick ones would hide a slow one.
        self.fps += (recip(secs) - self.fps) * (secs * 2.).min(1.);
        // Held to an even 30 a second, only the work tells whether there is time to spare.
        if work > 0.031 { self.detail = (self.detail - secs * 0.25).max(0.55); } else if work > 0. && work < 0.024 { self.detail = (self.detail + secs * 0.1).min(1.); }
    }
    fn play(&mut self, dt: f32, i: &Input, p: &Input, jump: bool, act: bool, menu: bool, back: bool) {
        // Nobody there: save, then wait on the title screen, where time stands still and no one gets hungry.
        self.fun.away = if i.x != 0. || i.y != 0. || i.jump || i.action || i.menu || i.back || i.notes != 0 || i.ch != 0 || i.shake || i.cam != 0. { 0. } else { self.fun.away + dt };
        if self.fun.away > 180. && self.fun.away - dt <= 180. { self.dirty = true; }
        if self.fun.away > 181. && self.room == 0 && self.act != Act::Duel || self.fun.away > 240. { self.to_title(); return; }
        self.save_t += dt; self.act_t += dt; self.day += dt / DAY_LEN;
        if self.day >= 1. { self.fun.wish_n = 0; self.fun.wish_t = 14.; self.fun.asked = false; self.day -= 1.; self.days = (self.days + 1) % 21; self.dirty = true; self.new_day(); if self.days % 7 == 0 { self.gift = 0; self.grow = 0.; self.say("A new week! Find the new surprise", ""); } }
        let still = Input { x: 0., y: 0., jump: false, ..*i }; let hold = self.holding(); let i = if hold { &still } else { i }; let (jump, act) = (jump && !hold, act && !hold);
        let rest = self.act == Act::Sleep;
        self.tummy = (self.tummy - dt / 700.).max(0.); self.joy = (self.joy - dt / 600.).max(0.);
        self.energy = clamp(self.energy + if rest { dt / 7. } else { -dt / 1200. }, 0., 1.);
        for f in self.fruit.iter_mut() { *f = (*f + dt / 60.).min(1.); }
        self.happy = (self.happy - dt).max(0.); self.feather = (self.feather - dt).max(0.);
        self.blink = if self.t * 0.37 - floor(self.t * 0.37) < 0.05 { 1. } else { 0. };
        self.squash += (0. - self.squash) * (dt * 9.).min(1.); self.flap = (self.flap - dt * 2.).max(0.);
        if self.evolve > 0. {
            let was = self.evolve; self.evolve -= dt; self.yaw += dt * 9.;
            let a = self.t * 7.; let q = self.pos + v3(cos(a), 0.2 + (4. - self.evolve) * 0.4, sin(a)); let c = self.wing(); self.part(q, v3(0., 0.8, 0.), c, 1.0, 0.);
            if was > 1.5 && self.evolve <= 1.5 { self.stage = self.stage.max(2); let q = self.pos; self.burst(q + v3(0., 0.8, 0.), 36, rgb(0xfff0b0), 2.4); self.dirty = true;
                self.say("Little wings! Press Z twice", ""); }
            return;
        }
        self.lit_t = (self.lit_t - dt).max(0.); self.goods(dt);
        if self.lit_t > 0. && self.rng.f() < dt * 5. { let c = SONG_COL[(self.rng.next() % 5) as usize]; let q = v3(TOWER.x + self.rng.range(-2., 2.), self.world.floor(TOWER.x, TOWER.z) + self.rng.range(5., 7.), TOWER.z + self.rng.range(-2., 2.)); self.burst(q, 14, c, 1.7); }
        if self.act != Act::Cocoon && self.act != Act::Lull && (menu || back && self.page > 0) { self.page = if back { 0 } else { [1, 5, 3, 4, 6, 2, 0][self.page as usize % 7] }; self.synth.play(Tone::Blip, 700., 0., 0.06, 0.2); }
        // Notes always play; the last six are matched against songs.
        let fresh = i.notes & !p.notes;
        for n in 0..5 { if fresh >> n & 1 == 1 { self.note(n); } } self.tutoring(dt, i);
        self.hist_t += dt; if self.hist_t > 3.5 && self.act != Act::Free { } else if self.hist_t > 3.5 { self.hist = [255; 6]; }
        if self.whale_t > 0. { self.whale_t -= dt; self.whale_a += dt * 0.17; if self.whale_t <= 0. && self.act == Act::Ride { self.dismount(); } }

        match self.act {
            Act::Free => {
                if act { match self.near() {
                    Near::Bush(b) if self.fun.run > 0 => self.snack(b),
                    Near::Bush(b) => { self.fruit[b as usize] = 0.; self.set(Act::Eat); let c = BUSHES[b as usize]; self.yaw = atan2(c.x - self.pos.x, c.z - self.pos.z); }
                    Near::Nest => self.sleep(),
                    Near::Stone(s) => { self.set(Act::Learn(s)); self.learn_i = 0; }
                    Near::Keep(k) => self.keep_open(k as usize),
                    Near::Spot(k) => { let chat = (PLACES[k as usize].hint)(self).map_or(false, |h| h.starts_with("E: talk")); let r = PLACES[k as usize].region; let was = self.done(r); /* The coat comes before any marvelling: nobody may have to ask twice for what the story needs. */ if r == THISTLE && chat && self.crumb_near() && self.crumb_knits() || self.greet_land(r, chat) { return; } (PLACES[k as usize].act)(self); if chat && was && self.quiet_after() { self.remind(10 + r); self.then(if self.may_end() && !self.can(ENDED) { "Go on ahead! I am right behind you" } else { CLUES[r] }); } }
                    Near::Whale => { self.set(Act::Ride); self.happy = 4.; self.synth.play(Tone::Whale, 180., 90., 2.2, 0.4); self.love(0.4, 6.); self.say("Steer into the cloud puffs!", ""); }
                    Near::Story(k) => self.tower_act(k), Near::Nut => self.nut_take(),
                    Near::Crank => { let c = self.crank_at(); self.face(c); self.open_way(GLASS); }
                    Near::Steed if !self.can(GALE) => self.meet_gale(),
                    Near::Steed => { self.greet(4); self.mount = true; self.pos = self.steed; self.yaw = self.steed_yaw; self.happy = 2.; self.love(0.1, 0.5); self.synth.play(Tone::Blip, 700., -900., 0.35, 0.25); self.synth.play(Tone::Blip, 900., -700., 0.5, 0.15); }
                    Near::Folk(k) => { let c = self.folk_at(k); self.yaw = atan2(c.x - self.pos.x, c.z - self.pos.z); self.log.add(log::TALK + k as usize, 1); self.talk(k); }
                    Near::House(k) => { self.hop_off(); self.enter(k) }
                    Near::Door => self.leave(),
                    Near::Race(k) => self.start_race(k),
                    Near::Shelf => { self.page = 3; self.synth.play(Tone::Blip, 700., 0., 0.06, 0.2); }
                    Near::Chest(k) => self.open(k), Near::Mirror => self.look_in(), Near::Piece(k) => self.touch(k as usize), Near::Site(k) => self.site(k as usize), Near::Rockets => self.light_fuse(),
                    Near::Hole(k) => { let q = self.pos; self.burst(q, 10, rgb(0x8a6a48), 1.5); let n = HOLES[(k as usize + 1) % 3]; self.pos = v3(n.x, self.world.floor(n.x, n.z) + 0.3, n.z); self.vel = v3(0., 5., 0.); self.grounded = false; self.happy = 1.5; let q = self.pos; self.burst(q, 14, rgb(0x8a6a48), 1.8); self.synth.play(Tone::Blip, 300., 1400., 0.3, 0.25); }
                    Near::Keeper => { self.log.add(log::TALK + 3, 1); let y = atan2(KEEPER.x - self.pos.x, KEEPER.z - self.pos.z); self.yaw = y;
                        if self.greet(3) || self.keeper_tells() {} else if self.quest < 6 && self.qs == 1 && QUESTS[self.quest as usize].1 == Want::Meet(3) { self.reveal(); } else if !self.hunting { self.hunting = true; self.dirty = true; self.say("The light is gone. I looked everywhere!", ""); self.msg_t = 4.6; self.then("Our lamp said good night to everyone"); self.then("Now nobody out there can sleep!"); self.then("Help me look? Here is a map: TAB"); for n in [1usize, 2, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1., 0.2); } }
                        else if self.done { self.done = false; self.fun.asked = false; self.favour += 1; self.earn(5); self.love(0.3, 5.); self.say("Thank you! 5 bells for you", ""); let q = self.pos + v3(0., 1., 0.); self.burst(q, 20, rgb(0xffe08a), 1.6); for n in [2usize, 3, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1.2, 0.2); } }
                        else if self.bells >= 10 && (self.fun.asked || self.favour as usize >= FAVOURS.len()) { self.bells -= 10; self.scarf = self.scarf % 6 + 1; self.love(0.2, 3.); self.say("A new scarf for you!", ""); let q = self.pos + v3(0., 1., 0.); self.burst(q, 18, SCARF[self.scarf as usize - 1], 1.6); for n in [2usize, 3, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1.2, 0.2); } }
                        else { self.fun.asked = true; self.remind(3); self.say(FAVOURS.get(self.favour as usize).copied().unwrap_or("Bring me 10 golden bells!"), ""); self.msg_t = 5.; self.synth.play(Tone::Chime, 440., 0., 0.6, 0.2); } }
                    Near::None if self.holding() => {}
                    Near::None if self.path.nut == 1 => self.e_on_nothing(),
                    Near::None if self.mount => self.hop_off(),
                    Near::None if self.warmth > 0.8 && self.grounded => self.set(Act::Dig),
                    Near::None => self.e_on_nothing(),
                } }
                // On the Playdate a step can be three times as long as elsewhere, and jumps made of such steps fall short of the gap, the islet and more: so walking and jumping keep to about a thirtieth.
                let n = if MONO { ((dt * 30. + 0.7) as i32).max(1) } else { 1 }; for k in 0..n { if self.act == Act::Free { self.walk_around(if n == 1 { dt } else { dt / n as f32 }, i, jump && k == 0); } }
            }
            Act::Eat => {
                self.physics(dt);
                if (self.act_t * 5.) as i32 != ((self.act_t - dt) * 5.) as i32 { self.synth.play(Tone::Blip, 240. + 60. * self.rng.f(), -500., 0.07, 0.3); let q = self.pos + v3(sin(self.yaw) * 0.4, 0.75, cos(self.yaw) * 0.4); self.burst(q, 2, rgb(0xff6a4a), 0.7); }
                if self.act_t > 1.7 { self.wish(4); self.tummy = (self.tummy + 0.34).min(1.); self.love(0.06, 3.); self.set(Act::Free); }
            }
            // Left and right turn the pages; up, down or E walk away.
            Act::Shop => { self.physics(dt); let flip = abs(i.x) > 0.5 && abs(i.x) > abs(i.y); if flip && abs(p.x) <= 0.5 { self.turn_page(i.x); } if self.goods.page > 0 { self.fit_yaw(dt); } if back || act && self.act_t > 0.3 || i.y != 0. && !flip || i.x != 0. && self.goods.page == 3 { self.set(Act::Free); } }
            Act::Swing => self.swinging(dt, jump, (back || act) && self.act_t > 0.5),
            Act::Dig => {
                self.physics(dt); self.yaw += sin(self.act_t * 16.) * dt * 4.;
                if (self.act_t * 7.) as i32 != ((self.act_t - dt) * 7.) as i32 { self.squash = 0.25; let q = self.pos + v3(sin(self.yaw) * 0.5, 0.15, cos(self.yaw) * 0.5); self.burst(q, 4, rgb(0x8a6a48), 1.3); self.synth.play(Tone::Blip, 160. + 50. * self.rng.f(), -300., 0.08, 0.3); }
                if self.act_t > 1.8 {
                    let c = &CURIOS[(self.curios as usize).min(7)]; self.fun.show = 11 + self.curios.min(7); self.fun.show_t = 2.6; self.curios = (self.curios + 1).min(8); self.warmth = 0.; self.say("You dug up: ", c.1); self.msg_t = 5.; self.earn(3); self.set(Act::Dance); self.love(0.25, 5.);
                    let q = self.pos + v3(0., 0.8, 0.); self.burst(q, 16, c.2, 1.9); self.burst(q, 16, c.3, 1.4); for (z, n) in [1usize, 2, 3, 4].iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*n], 0., 0.8 + z as f32 * 0.4, 0.2); }
                }
            }
            Act::Sleep => {
                self.physics(dt); self.day += dt * 0.045;
                let dawn = self.day - floor(self.day);
                if self.act_t > 2. && (self.energy >= 1. && (abs(dawn - 0.02) < 0.012 || abs(dawn - 0.55) < 0.012) || i.x != 0. || i.y != 0. || jump) { self.love(0.08, 3.); self.set(Act::Free); self.say("Good stretch!", ""); }
                if (self.act_t * 0.8) as i32 != ((self.act_t - dt) * 0.8) as i32 { let q = self.pos + v3(0.2, 1., 0.); self.part(q, v3(0.25, 0.5, 0.), rgb(0xcfd8ff), 1.8, 0.); }
            }
            Act::Dance => {
                self.physics(dt); self.yaw += dt * 5.; if self.grounded { self.vel.y = 2.6; self.grounded = false; }
                if self.act_t > 2.4 { self.set(Act::Free); }
            }
            Act::Learn(s) => {
                self.physics(dt); let c = STONES[s as usize]; self.yaw = atan2(c.x - self.pos.x, c.z - self.pos.z);
                // The stone hums first, then waits for the player.
                let k = self.act_t - 0.4; let n = floor(k / 0.5) as i32; let m = floor((k - dt) / 0.5) as i32;
                if n != m && (0..6).contains(&n) { let q = SONGS[s as usize][n as usize] as usize; self.note_flash[q] = 1.; self.synth.play(Tone::Chime, SCALE[q], 0., 0.9, 0.4); let t = c + v3(0., 1.9, 0.); self.burst(t, 3, NOTE_COL[q], 0.7); }
                if back || i.x != 0. || i.y != 0. { self.set(Act::Free); }
            }
            Act::Duel => self.duel(dt, back || jump),
            Act::Cocoon => self.cocooning(dt, act || jump || menu || back || fresh != 0 || i.ch != 0 && p.ch == 0 || i.shake && !p.shake || i.x != 0. && p.x == 0. || i.y != 0. && p.y == 0. || i.cam != 0. && p.cam == 0.),
            Act::Lull => { let key = jump || act || menu || back || fresh != 0 || i.ch != 0 && i.ch != p.ch || i.x != 0. && p.x == 0. || i.y != 0. && p.y == 0.; self.lulling(dt, i, key, back || jump) }
            Act::Ride => {
                self.puffs(dt, i); let m = self.whale_at(); self.pos = m.pt(v3(0., 1.2, 0.5)); self.vel = V3::default(); self.yaw = atan2(m.z.x, m.z.z); self.speed = 0.; self.happy = 1.; self.joy = (self.joy + dt * 0.02).min(1.);
                let q = self.pos + v3(self.rng.range(-2., 2.), self.rng.range(-1., 1.), self.rng.range(-2., 2.)); self.part(q, m.z * -2., rgb(0xd8f4ff), 0.9, 0.);
                if (act || jump) && self.act_t > 0.8 { self.dismount(); }
            }
        }
        if i.shake && !p.shake && self.act == Act::Free { self.happy = 1.5; self.vel.y = 3.; self.grounded = false; self.flap = 1.; self.joy = (self.joy + 0.02).min(1.); self.synth.play(Tone::Blip, 500., 2600., 0.2, 0.25); }
        self.story(dt, i);
        if self.room > 0 {
            if self.act == Act::Free && i.y < 0. && self.pos.z > 2.3 && abs(self.pos.x) < 0.8 { self.leave(); }
            if self.week() == 1 && self.gift > 0 { let a = self.t * 0.9; let to = self.pos + v3(0.9 * cos(a), 1.1 + 0.1 * sin(self.t * 3.), 0.9 * sin(a)); self.pal = self.pal + (to - self.pal) * (dt * 3.).min(1.); }
            return;
        }
        self.seasons(); self.steed_life(dt); self.finds(dt); self.cocoon_step(dt); self.weekly(dt, i.jump); self.fun(dt);
        for k in 0..12 { let (x, z) = BELLS[k]; self.bell[k] = (self.bell[k] + dt / 80.).min(1.); let (dx, dz) = (self.pos.x - x, self.pos.z - z);
            if self.bell[k] >= 1. && dx * dx + dz * dz < 1.0 && self.pos.y < self.world.floor(x, z) + 1.6 { self.wish(3); self.bell[k] = 0.; self.earn(1); self.joy = (self.joy + 0.02).min(1.); self.dirty = true; let q = v3(x, self.world.floor(x, z) + 0.6, z); self.burst(q, 8, rgb(0xffe08a), 1.2); self.synth.play(Tone::Chime, 1568., 0., 0.5, 0.2); self.synth.play(Tone::Chime, 2093., 0., 0.9, 0.16); } }
        for k in 0..7 { if self.seeds >> k & 1 == 0 { let d = self.pos + v3(0., 0.5, 0.) - SEEDS[k]; if d.dot(d) < 0.9 {
            self.seeds |= 1 << k; self.love(0.2, 4.); let q = SEEDS[k]; self.burst(q, 24, rgb(0xfff6c8), 1.8);
            for (z, n) in [2usize, 3, 4].iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*n] * 2., 0., 0.7 + z as f32 * 0.5, 0.2); }
            if self.seeds == 127 { self.say("All 7 moonseeds! A star crown!", ""); } else { let c = [b'0' + self.seeds.count_ones() as u8]; self.say("Moonseed! Found ", core::str::from_utf8(&c).unwrap_or("")); }
        } } }
    }
    /// Whether spark `k` is showing itself right now.
    fn spark_out(&self, k: usize) -> bool {
        if self.sparks >> k & 1 == 1 { return false; }
        let (x, _, z) = SPARKS[k]; let (dx, dz) = (self.pos.x - x, self.pos.z - z); let close = dx * dx + dz * dz < 36.;
        match k & 3 { 0 => self.day > 0.5 && self.day < 0.97, 1 => close && self.idle > 2., 2 => close && self.hist[5] != 255, _ => true }
    }
    fn spark_at(&self, k: usize) -> V3 { let (x, y, z) = SPARKS[k]; let t = self.t * 1.3 + k as f32; v3(x + 0.25 * sin(t), self.world.floor(x, z) + y + 0.1 * sin(t * 1.7), z + 0.25 * cos(t)) }
    fn week(&self) -> usize { self.days as usize / 7 % 3 }
    fn talk(&mut self, who: u8) {
        self.synth.play(Tone::Chime, 440. + 60. * who as f32, 0., 0.5, 0.2);
        if self.greet(who) || who == 0 && self.fern_teaches() || who == 1 && self.moss_teaches() { return; } self.remind(who as usize);
        if self.quest < 6 {
            let (from, want, ask, clue) = QUESTS[self.quest as usize];
            if self.qs == 1 && want == Want::Meet(who) || self.qs == 2 && who == from { self.reveal(); return; }
            if self.qs < 2 && who == from && !(who == 2 && self.qs == 1) { self.qs = 1; self.dirty = true; self.say(ask, ""); self.msg_t = 6.; return; }
            if who != 2 { self.say(if self.qs == 3 { clue } else { FIND_THEM[from as usize] }, ""); self.msg_t = 5.; return; }
        } else if who != 2 { self.fun.chat = (self.fun.chat + 1) % 4; self.say(if self.lit { ["The lamp is lovely! Well done!", "Do Mopes like jokes, I wonder?", "I saw something shiny last night", "How fast can Gale go?"] } else { ["You found every coin! Well done!", "Springcaps! Three bounces in a row!", "Mopes just need a kind tune", "The lamp has been dark so long..."] }[self.fun.chat as usize], ""); self.msg_t = 5.; return; }
        self.set(Act::Shop); self.pip_says();
    }
    /// The mission is done: its chest goes on the map.
    fn reveal(&mut self) {
        self.qs = 3; self.say(QUESTS[self.quest as usize].3, ""); self.msg_t = 6.; self.love(0.15, 2.);
        for n in [1usize, 2, 4] { self.synth.play(Tone::Chime, SCALE[n], 0., 1.1, 0.2); }
    }
    fn buy(&mut self, n: usize) {
        if self.goods.page > 0 { self.wear(n); return; }
        let (name, price, c) = FOODS[n.min(4)];
        if !self.pay(price) { return; } self.log.add(log::FOOD, 1); let q = self.pos + v3(0., 1.1, 0.); self.burst(q, 8, c, 1.2);
        if self.quest < 6 && self.qs == 1 && QUESTS[self.quest as usize].1 == Want::Food(n as u8) { self.qs = 2; self.say("Got it! Take it to ", ["Miss Fern", "Mr Moss", "Pip"][QUESTS[self.quest as usize].0 as usize]); self.msg_t = 5.; self.set(Act::Free); }
        else { self.tummy = (self.tummy + 0.3).min(1.); self.love(0.04, 1.); self.say("Yum! ", name); }
    }
    fn open(&mut self, k: u8) {
        if k != self.quest || self.qs != 3 { self.say("Locked! Ask around for a mission", ""); self.synth.play(Tone::Blip, 200., -200., 0.12, 0.2); return; }
        let (coin, gem, c) = COINS[k as usize]; self.quest += 1; self.qs = 0; self.set(Act::Dance); self.love(0.4, 6.);
        let q = self.chest_at(k as usize); self.fun.show = k + 1; self.fun.show_t = 2.6; let q = v3(q.x, self.world.floor(q.x, q.z) + 0.5, q.z); self.burst(q, 22, c, 2.2); self.burst(q, 22, rgb(0xffd860), 1.6);
        for (z, n) in [0usize, 2, 3, 4].iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*n], 0., 0.9 + z as f32 * 0.5, 0.2); }
        if self.quest == 6 { self.earn(30); self.say("Star Coin and a DIAMOND! All six!", ""); } else { self.earn(5); self.say(coin, if matches!(gem.as_bytes()[0], b'a' | b'e') { " and an " } else { " and a " }); let mut n = self.msg_n; for b in gem.bytes().chain(*b"!") { if n < 40 { self.msg[n] = b; n += 1; } } self.msg_n = n; }
        self.msg_t = 6.;
    }
    /// The surprise of the week: a climbing vine, an egg that hatches into a friend, or linked burrows.
    fn weekly(&mut self, dt: f32, up: bool) {
        let w = self.week(); let at = GIFTS[w]; let (dx, dz) = (self.pos.x - at.x, self.pos.z - at.z); let d = dx * dx + dz * dz;
        let base = if d < 2.6 { self.world.floor(at.x, at.z) } else { 0. };
        if self.gift == 0 { if d < 1.2 && self.act == Act::Free { self.gift = 1; self.grow = 0.; self.pal = v3(at.x, base, at.z); self.love(0.2, 3.); self.say(GIFT_IS[w], ""); self.msg_t = 6.; let q = v3(at.x, base + 0.5, at.z); self.burst(q, 24, rgb(0xc8a0ff), 1.8); self.synth.play(Tone::Chime, SCALE[4], 0., 1.2, 0.2); } return; }
        self.grow = (self.grow + dt * if w == 1 { 1. / 40. } else { 0.1 }).min(1.);
        if w == 0 && self.grow >= 1. && d < 2.6 && self.act == Act::Free && !self.mount {
            if up && self.pos.y < base + 7.2 { self.vel.y = 3.4; self.grounded = false; self.pos.x -= dx * dt * 3.; self.pos.z -= dz * dt * 3.; }
            if self.gift == 1 && self.pos.y > base + 6.4 { self.gift = 2; self.earn(10); self.love(0.2, 3.); self.say("Top of the vine! 10 golden bells", ""); let q = self.pos; self.burst(q, 24, rgb(0xffd860), 1.8); }
        }
        if w == 1 {
            let a = self.t * 0.9; let to = self.pos + if self.gift == 2 { v3(cos(a), 1.3 + 0.15 * sin(self.t * 3.), sin(a)) } else { v3(-sin(self.yaw), 0.25, -cos(self.yaw)) }; self.pal = self.pal + (to - self.pal) * (dt * 3.).min(1.);
            if self.gift == 1 && self.grow >= 1. { self.gift = 2; self.love(0.3, 4.); self.say("It hatched! A tiny friend for you", ""); self.msg_t = 5.; let q = self.pal; self.burst(q, 24, rgb(0x8fd8c8), 1.8); }
        }
    }
    fn finds(&mut self, dt: f32) {
        // Antennae flicker faster as the buried curio gets closer.
        self.warmth = 0.;
        if self.hunting && self.quest > 0 && self.curios < 8 && self.act == Act::Free && !self.mount {
            let ((x, z), ..) = CURIOS[self.curios as usize]; let (dx, dz) = (self.pos.x - x, self.pos.z - z); let d = sqrt(dx * dx + dz * dz); self.warmth = clamp(1. - (d - 0.6) * (1. / 6.5), 0., 1.);
            if self.warmth > 0. {
                let rate = 0.8 + self.warmth * self.warmth * 9.; let f = self.t * rate;
                if self.rng.f() < dt * rate { let q = self.pos + v3(0., 1.35 * stage_scale(self.stage), 0.); let c = rgb(0x7fb8ff).lerp(rgb(0xff7a3a), self.warmth); self.part(q, v3(0., 1.2, 0.), c, 0.7, 0.); }
                if floor(f) != floor(f - dt * rate) { self.synth.play(Tone::Blip, 500. + 700. * self.warmth, 0., 0.05, 0.12); }
            }
        }
        // They sway a quarter of a metre at most, so most are ruled out before anything is worked out.
        for k in 0..SPARKS.len() { let (x, _, z) = SPARKS[k]; if abs(self.pos.x - x) > 1.4 || abs(self.pos.z - z) > 1.4 { continue; } if self.spark_out(k) {
            let q = self.spark_at(k); let d = self.pos + v3(0., 0.5, 0.) - q;
            if d.dot(d) < 1.1 {
                self.sparks |= 1 << k; self.love(0.08, 1.5); self.burst(q, 14, rgb(0xffd070), 1.6); self.synth.play(Tone::Chime, SCALE[k % 5] * 2., 0., 1.0, 0.22);
                let n = self.sparks.count_ones() as u8; let b = [b'0' + n / 10, b'0' + n % 10]; let s = core::str::from_utf8(&b[(n < 10) as usize..]).unwrap_or("");
                if n == 20 { self.say("All 20 sparks are home!", ""); self.earn(20); } else { self.say("A lost spark! Found ", s); }
            }
        } }
        let near = |a: V3, r: f32| { let (dx, dz) = (self.pos.x - a.x, self.pos.z - a.z); dx * dx + dz * dz < r * r };
        let ok = self.hunting && !self.done && match self.favour {
            0 => self.mount && near(RING, 4.5), 1 => self.world.season == 3, 2 => near(LAKE, 9.) && self.flowers.iter().any(|f| f.age >= 0. && f.age < 1.),
            3 => self.sparks.count_ones() >= 5, 4 => near(TOWER, 1.1) && self.grounded && self.pos.y > self.world.floor(TOWER.x, TOWER.z) + 3.5, 5 => self.curios >= 3, 6 => self.act == Act::Ride, _ => false };
        if ok { self.done = true; self.dirty = true; self.say("Favour done! Tell the Keeper", ""); self.synth.play(Tone::Chime, SCALE[3], 0., 0.9, 0.2); }
    }
    fn hop_off(&mut self) {
        // Not in the middle of a leap over open sky: Gale would be left standing on nothing.
        if !self.mount || self.world.ground(self.pos.x, self.pos.z).is_none() { return; }
        self.mount = false; self.steed = self.pos; self.steed_to = self.pos; self.steed_yaw = self.yaw; self.vel.y = 3.; self.grounded = false; let s = self.hop_side(v3(cos(self.yaw), 0., -sin(self.yaw)) * 0.9); let mut q = self.pos + s + v3(0., 0.5, 0.); self.world.collide(&mut q); self.pos = q;
    }
    fn dismount(&mut self) { self.set(Act::Free); if self.stage == 3 && !self.can(FLY) { self.learn(FLY | GLIDE); self.say("Hold Z! The whale taught you to FLY", ""); self.msg_t = 6.; } else if self.stage < 3 { self.say("Grow big wings, and I teach you to fly!", ""); self.msg_t = 5.; } self.feather = 14.; self.grounded = false; self.vel = v3(-self.pos.x, 0., -self.pos.z).norm() * 5.; self.vel.y = 4.; self.flap = 1.; }
    fn sleep(&mut self) { if self.room == 3 { self.pos = homes::BED + v3(0., 0.5, -0.1); self.vel = V3::default(); self.yaw = 0.3; } self.set(Act::Sleep); self.synth.play(Tone::Chime, 330., 0., 2., 0.2); }
    /// The colour of the wings, and so of the lamp, the silk and the sunrise too: "it shines in YOUR colours". It follows the season until a colour is chosen;
    /// with all seven moonseeds the season's colours all shimmer together, and a chosen colour keeps some of that shimmer.
    fn wing(&self) -> V3 { self.wing_at(self.t) }
    fn wing_at(&self, t: f32) -> V3 {
        let own = self.paint(t); if self.seeds == 127 { let t = t * 0.7; let all = v3(200. + 55. * sin(t), 200. + 55. * sin(t + 2.1), 200. + 55. * sin(t + 4.2)); own.map_or(all, |c| c.lerp(all, 0.28)) }
        else { own.unwrap_or([rgb(0xff9ec6), rgb(0xffd45c), rgb(0xff9450), rgb(0x86dcff)][self.world.season as usize]) }
    }

    fn note(&mut self, n: usize) {
        self.synth.note(n); self.note_flash[n] = 1.; self.hist.copy_within(1..6, 0); self.hist[5] = n as u8; self.hist_t = 0.;
        let q = self.pos + v3(0., 1.35, 0.); let a = self.rng.f() * TAU; self.part(q, v3(cos(a) * 0.4, 1.0, sin(a) * 0.4), NOTE_COL[n], 1.1, 0.);
        self.squash = 0.1;
        if let Act::Learn(s) = self.act {
            if self.lesson_note(s as usize, n) { let new = self.learned >> s & 1 == 0; if self.learned == 0 { self.then("Play it any time! TAB: songs"); } self.learned |= 1 << s; self.set(Act::Free); if new { self.love(0.2, 6.); } self.sing(s as usize); }
            return;
        }
        if self.act == Act::Shop { self.buy(n); return; }
        if self.act == Act::Duel { self.duel_note(n); return; }
        if self.act == Act::Lull { self.lull_note(n); return; }
        if self.act != Act::Free { return; }
        self.tutor_note(n); self.mope_hears(n);
        if self.room == 0 { for q in PLACES { if q.near(self.pos, 0.) && (q.note)(self, n) { self.hist = [255; 6]; return; } } }
        for s in 0..5 { if self.learned >> s & 1 == 1 && self.hist == SONGS[s] { self.sing(s); return; } }
    }
    fn by_tower(&self) -> bool { if self.room > 0 { return false; } let (dx, dz) = (self.pos.x - TOWER.x, self.pos.z - TOWER.z); dx * dx + dz * dz < 49. }
    fn lamp_ready(&self) -> bool { !self.lit && self.stage == 3 && self.learned == 31 && self.seeds == 127 }
    /// The end of the story: the lamp burns again.
    fn relight(&mut self) {
        self.hist = [255; 6]; self.fun.told_t = 0.; self.lit = true; self.dirty = true; self.love(1., 10.); self.lamp_lit();
        for (i, n) in [0usize, 2, 3, 4].iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*n], 0., 2.5 + i as f32 * 0.5, 0.2); }
    }
    fn sing(&mut self, s: usize) {
        self.log.add(log::SONG + s, 1);
        self.page = 0; self.hist = [255; 6]; self.say(SONG_NAMES[s], "!"); self.wish(5);
        for (i, k) in [0usize, 2, 3].iter().enumerate() { self.synth.play(Tone::Chime, SCALE[*k], 0., 1.6 + i as f32 * 0.4, 0.2); }
        if self.quest < 6 && self.qs == 1 { let (who, want, ..) = QUESTS[self.quest as usize]; let d = self.pos - FOLK[who as usize]; if want == Want::Song && (self.room == 1 || self.room == 0 && d.x * d.x + d.z * d.z < 49.) { self.qs = 2; } }
        let p = self.pos; self.burst(p + v3(0., 1., 0.), 16, SONG_COL[s], 1.6); self.love(0.08, 0.5);
        match s {
            0 => { let n = (self.world.season + 1) & 3; self.world.set_season(n, p); self.set(Act::Dance); }
            1 => { if self.room == 0 { for k in 0..24 { let (a, r) = (k as f32 * 2.4, 0.5 + 0.17 * k as f32); let (x, z) = (p.x + r * cos(a), p.z + r * sin(a)); if let Some(y) = self.world.ground(x, z) { if y > WATER { self.flowers[self.fi] = Flower { p: v3(x, y, z), age: 0., k: (k % 8) as u8 }; self.bloom = 52.; self.fi = (self.fi + 1) % 40; } } } } self.fruit = [1.; BUSHES.len()]; self.set(Act::Dance); }
            2 if self.lamp_ready() && self.by_tower() => self.duel_start(),
            2 if (self.may_try() || self.wants_cocoon()) && self.by_tower() => self.try_lamp(),
            2 => self.sleep(),
            3 => { self.feather = 45.; self.vel.y = 6.; self.grounded = false; }
            _ => { if self.whale_t <= 0. { self.whale_t = 60.; self.fun.puffs = 0; self.fun.swing = 0.; self.fun.lift = 0.; self.whale_a = atan2(p.z, p.x) - 1.6; self.synth.play(Tone::Whale, 130., 70., 3.0, 0.45); } }
        }
    }
    fn enter(&mut self, k: u8) { self.fun.run = 0; self.room = k + 1; self.pos = v3(0., 0., 1.5); self.yaw = PI; self.moved(); }
    fn leave(&mut self) { let h = &HOUSES[self.room as usize - 1]; let d = h.door() + h.dir() * 0.4; self.room = 0; self.pos = v3(d.x, self.world.floor(d.x, d.z), d.z); self.yaw = h.yaw; self.cam_yaw = h.yaw; self.safe = self.pos; self.moved(); }
    fn moved(&mut self) { self.set(Act::Free); self.vel = V3::default(); self.speed = 0.; self.idle = 0.; self.warmth = 0.; self.fade = 0.9; self.cut = true; self.pal = self.pos; for q in self.parts.iter_mut() { q.life = 0.; } self.synth.play(Tone::Blip, 260., -300., 0.12, 0.2); }
    /// Where someone stands, in whichever space we are in.
    fn folk_at(&self, k: u8) -> V3 { match (self.room, k) { (1, 0) => homes::FERN, (2, 2) => homes::PIP, _ => FOLK[k as usize % 3] } }
    fn room_near(&self) -> Near {
        let d = |c: V3, r: f32| { let q = v3(self.pos.x - c.x, 0., self.pos.z - c.z); q.dot(q) < r * r };
        if d(v3(0., 0., 2.4), 1.0) { return Near::Door; } if self.room == 3 { let n = self.piece_near(); if n != Near::None { return n; } }
        match self.room { 1 if d(homes::FERN, 1.7) => Near::Folk(0), 2 if d(homes::PIP, 2.4) => Near::Folk(2), 3 if d(homes::BED, 1.7) => Near::Nest, 3 if d(homes::CASE, 1.6) => Near::Shelf, _ => Near::None }
    }
    fn room_physics(&mut self, dt: f32) {
        self.vel.y -= 13. * dt; let mut p = self.pos + self.vel * dt;
        let own = if self.room == 3 { self.goods.cosy.own } else { 0 }; let mine = homes::PIECES.iter().enumerate().filter(|(k, q)| own >> k & 1 == 1 && q.r > 0.).map(|(_, q)| (q.at.x, q.at.z, q.r));
        for (x, z, r) in homes::furniture(self.room).iter().copied().chain(mine) { let (dx, dz) = (p.x - x, p.z - z); let d = dx * dx + dz * dz; let r = r + 0.25; if d < r * r && d > 1e-6 { let k = r * inv_sqrt(d); p.x = x + dx * k; p.z = z + dz * k; } }
        p.x = clamp(p.x, -4.0, 4.0); p.z = clamp(p.z, -2.2, 2.4);
        let y = homes::floor_at(self.room, p); if p.y <= y { p.y = y; self.vel.y = 0.; self.grounded = true; self.flaps = 0; self.wing_air = 1.; } else if p.y > y + 0.05 { self.grounded = false; }
        if p.y > 1.7 { p.y = 1.7; self.vel.y = self.vel.y.min(0.); }
        self.pos = p;
    }
    fn physics(&mut self, dt: f32) {
        if self.room > 0 { self.room_physics(dt); return; }
        // The Playdate's steps can be a tenth of a second. A fast fall takes several short ones, or the pet would drop right through the tower, a roof or even the ground.
        let n = if MONO { ((self.vel.y * dt * -2.5) as i32 + 1).clamp(1, 12) } else { 1 }; if n == 1 { return self.fall(dt); } for _ in 0..n { self.fall(dt / n as f32); }
    }
    fn fall(&mut self, dt: f32) {
        let (was, from) = (self.vel.y, self.pos);
        let grav = if self.feather > 0. && !self.gusty() { 4.2 } else { 13. };
        self.vel.y -= grav * dt; self.pos = self.pos + self.vel * dt;
        let mut q = self.pos; self.world.collide(&mut q);
        for k in 0..CHESTS.len() { let c = self.chest_at(k); let (dx, dz) = (q.x - c.x, q.z - c.z); let d = dx * dx + dz * dz; if d < 0.36 && d > 1e-6 { let s = 0.6 * inv_sqrt(d); q.x = c.x + dx * s; q.z = c.z + dz * s; } }
        self.pos = q; self.crag_step(from, dt); self.on_ropes();
        let mut floor = self.world.ground(self.pos.x, self.pos.z);
        let (dx, dz) = (self.pos.x - TOWER.x, self.pos.z - TOWER.z);
        if dx * dx + dz * dz < 1.1 { let ty = self.world.floor(TOWER.x, TOWER.z) + 4.35; if self.pos.y > ty - 0.6 { floor = Some(ty); } }
        if self.week() == 0 && self.gift > 0 && self.grow >= 1. { let c = GIFTS[0]; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); if dx * dx + dz * dz < 1.3 { let y = self.world.floor(c.x, c.z) + 6.7; if self.pos.y > y - 0.3 { floor = Some(y); } } }
        for q in PLACES { if q.near(self.pos, 0.) { if let Some(y) = (q.stand)(&self.world, self.pos) { floor = Some(floor.map_or(y, |f| f.max(y))); } } }
        for h in &HOUSES { let (x, z) = (self.pos.x - h.at.x, self.pos.z - h.at.z); if x * x + z * z > 7.3 { continue; } if let Some(r) = h.roof_at(self.pos) { let r = r + self.world.floor(h.at.x, h.at.z); if self.pos.y > r - 0.7 { floor = Some(r); } } }
        let pd = wet(self.pos.x, self.pos.z, 0.);
        if let Some(y) = floor {
            let ice = self.world.season == 3;
            let y = if pd { y.max(WATER - if ice { 0. } else { self.sink() }) } else { y };
            if self.pos.y <= y && self.pos.y > y - self.reach() {
                self.pos.y = y;
                if !self.grounded && was < -3. { self.squash = 0.35; if pd && !ice { let p = self.pos; self.burst(v3(p.x, WATER + 0.1, p.z), 18, rgb(0xbfe8ff), 1.5); self.ripple(p); self.fun.ring_t = 0.25; self.love(0.05, 0.3); self.synth.play(Tone::Blip, 300., -900., 0.2, 0.2); } else { self.synth.play(Tone::Blip, 150., -300., 0.07, 0.25); } }
                self.vel.y = 0.; self.grounded = true; self.flaps = 0; self.wing_air = 1.;
                if !pd && self.firm() { self.safe = self.pos; }
            } else if self.pos.y > y + 0.12 { self.grounded = false; } else if self.grounded { self.pos.y = y; self.vel.y = 0.; }
        } else { self.grounded = false; }
        if self.pos.y < -4.5 { self.log.add(log::FALL, 1); if self.mount { self.steed = self.safe; self.steed_to = self.safe; } let low = self.gusty(); self.ways.over = false; self.pos = self.safe + v3(0., if low { 2. } else { 5. }, 0.); self.fun.run = 0;
            // Set down where the ground was last firm, facing away from the edge.
            let o = self.world.inward(self.safe, 4.); let o = if o.dot(o) > 0.1 { o } else { self.safe * -1. }; self.cam_yaw = atan2(o.x, o.z); self.yaw = self.cam_yaw; self.cut = true; self.vel = V3::default(); self.feather = self.feather.max(3.); self.fade = 0.9; self.say("The wind carried you back", ""); }
    }
    /// Solid ground all around, so a good place to be brought back to. The islet does not count: it has no way off but the air.
    fn firm(&self) -> bool { let o = self.world.inward(self.pos, 1.3); let d = self.pos - ISLET; o.dot(o) < 0.1 && d.x * d.x + d.z * d.z > 9. && !wet(self.pos.x, self.pos.z, 0.) }
    /// Firm ground near `p`: a little further from the edge, or else by the nest.
    fn sound(&self, p: V3) -> V3 { let mut q = p; for _ in 0..12 { let o = self.world.inward(q, 1.6); if o.dot(o) < 0.1 && !wet(q.x, q.z, 0.3) { if let Some(y) = self.world.ground(q.x, q.z) { let d = q - ISLET; if d.x * d.x + d.z * d.z > 9. { return v3(q.x, y + 0.5, q.z); } } } let o = if o.dot(o) < 0.1 { v3(-q.x, 0., -q.z).norm() } else { o }; q = q + o * 0.8; } v3(-2.6, self.world.floor(-2.6, 2.6) + 0.5, 2.6) }
    /// Gale grazes and wanders when nobody is riding.
    fn steed_life(&mut self, dt: f32) {
        if self.mount { self.steed = self.pos; self.steed_yaw = self.yaw; self.steed_speed = self.speed; self.steed_walk = self.walk; return; }
        // She strolls about, and soon steps aside when she was left in front of a door or a stone.
        let still = { let d = self.steed_to - self.steed; d.x * d.x + d.z * d.z < 0.3 }; let r = self.rng.f(); if r < dt * 6. && r < dt * if !still || self.roomy(self.steed) { 0.12 } else { 6. } { let (a, r) = (self.rng.f() * TAU, self.rng.range(2., 14.)); let c = self.steed;
            // Far from home she keeps to the meadow where she was left, and to ground that is firm and fairly level.
            let q = if c.x * c.x + c.z * c.z < 324. { v3(r * cos(a), 0., r * sin(a)) } else { v3(c.x + 0.6 * r * cos(a), 0., c.z + 0.6 * r * sin(a)) }; let o = self.world.inward(q, 1.6); if !wet(q.x, q.z, 0.9) && o.dot(o) < 0.1 && abs(self.world.floor(q.x, q.z) - c.y) < 2.5 && self.roomy(q) && self.same_side(c, q) { self.steed_to = q; } }
        let d = v3(self.steed_to.x - self.steed.x, 0., self.steed_to.z - self.steed.z); let go = d.dot(d) > 0.3; let was = self.steed;
        if go { let n = d.norm(); self.steed = self.steed + n * (if self.path.shy > 0. { 4.4 } else { 1.5 } * dt); let a = atan2(n.x, n.z); self.steed_yaw += wrap_angle(a - self.steed_yaw) * (dt * 4.).min(1.); }
        // Standing still in a good spot she is not looked at again.
        let here = (self.world.basin, self.world.bridge); if self.steed_ok != (self.steed, here.0, here.1) { let mut q = self.steed; self.world.collide(&mut q); if q == self.steed { self.steed_ok = (q, here.0, here.1); } self.steed = q; }
        // Up against a wall she soon thinks of somewhere else to go.
        if go { let d = self.steed - was; if d.x * d.x + d.z * d.z < 0.25 * dt * dt { self.steed_to = self.steed; } }
        if (self.steed.x != was.x || self.steed.z != was.z) && (wet(self.steed.x, self.steed.z, 0.2) && !wet(was.x, was.z, 0.2) || self.world.ground(self.steed.x, self.steed.z).is_none() && self.world.ground(was.x, was.z).is_some()) { self.steed = was; self.steed_to = was; }
        if go && self.world.climb(was, self.steed - was) > 1.4 { self.steed = was; self.steed_to = was; }  // Not up a cliff.
        let y = self.world.floor(self.steed.x, self.steed.z); self.steed.y += (y - self.steed.y) * (dt * 10.).min(1.);
        self.steed_speed += (if go { 0.35 } else { 0. } - self.steed_speed) * (dt * 6.).min(1.); self.steed_walk += dt * 6. * self.steed_speed / 0.35; if self.steed_walk > TAU { self.steed_walk -= TAU; }
    }
    fn walk_around(&mut self, dt: f32, i: &Input, jump: bool) {
        let moving = abs(i.x) + abs(i.y) > 0.1;
        if moving || jump || i.notes != 0 || i.action { self.idle = 0.; self.target = None; } else { self.idle += dt; }
        let mut want = V3::default();
        if moving {
            let (s, c) = (sin(self.cam_yaw), cos(self.cam_yaw));
            want = v3(s * i.y + c * i.x, 0., c * i.y - s * i.x).norm();
        } else if self.idle > 12. && self.grounded && self.room == 0 {
            // Left alone, the Lumkin potters about, naps when tired and hops when happy.
            if self.mount { self.hop_off(); return; } if self.energy < 0.15 { self.sleep(); return; }
            if self.target.is_none() && self.rng.f() < dt * 0.35 { let (a, r) = (self.rng.f() * TAU, self.rng.range(1.5, 7.)); let q = v3(self.pos.x + r * cos(a), 0., self.pos.z + r * sin(a)); let o = self.world.inward(q, 1.5); if !wet(q.x, q.z, 0.6) && o.dot(o) < 0.1 && self.world.climb(self.pos, q - self.pos) < 0.8 { self.target = Some(q); } }
            if let Some(t) = self.target { let d = v3(t.x - self.pos.x, 0., t.z - self.pos.z); if d.dot(d) < 0.3 || self.rng.f() < dt * 0.1 { self.target = None; self.happy = 1.; } else { want = d.norm() * 0.45; } }
        }
        // The wind steers anyone adrift beyond the edge back towards firm ground.
        if !moving && self.feather > 0. && !self.grounded && self.world.ground(self.pos.x, self.pos.z).is_none() { let d = self.safe - self.pos; want = v3(d.x, 0., d.z).norm() * 1.4; }
        // A tired or hungry pet walks slower, but it jumps as far as ever: no gap may be too wide for want of a berry.
        let tired = if self.energy < 0.2 || self.tummy < 0.12 { 0.7 } else { 1.0 };
        let top = if self.mount { 7.4 } else if self.path.soft { 1.9 } else if self.grounded { 4.1 * tired } else { 4.1 } * if self.in_water() { if self.mount { 0.6 } else { 0.66 } } else { 1. };
        // A steep slope is slow going; the trail up Highcrag is not steep.
        let top = if self.grounded && moving && self.room == 0 && self.pos.x * self.pos.x + self.pos.z * self.pos.z > 441. { top * (1. - 0.72 * smooth(0.6, 1.4, self.world.climb(self.pos, want))) } else { top };
        let k = (dt * if self.grounded { 10. } else { 3.5 }).min(1.);
        self.vel.x += (want.x * top - self.vel.x) * k; self.vel.z += (want.z * top - self.vel.z) * k;
        // Gale turns along the edge by herself. Jumping is the only way over it.
        if self.mount && self.grounded && !i.jump { let a = self.pos + self.vel * 0.24; if self.world.ground(a.x, a.z).is_none() { let n = self.world.inward(self.pos, 1.9); let o = if n.dot(n) > 0.1 { n * -1. } else { v3(self.pos.x, 0., self.pos.z).norm() }; let o = self.bridge_side().unwrap_or(o); let out = self.vel.x * o.x + self.vel.z * o.z; if out > -0.6 { let s = if o.x * self.vel.z - o.z * self.vel.x > 0. { 1. } else { -1. }; let go = sqrt(self.vel.x * self.vel.x + self.vel.z * self.vel.z); self.vel.x = -o.z * s * go * 0.97 - o.x * 0.9; self.vel.z = o.x * s * go * 0.97 - o.z * 0.9; } } }
        let v = sqrt(self.vel.x * self.vel.x + self.vel.z * self.vel.z);
        self.speed += (clamp(v / top, 0., 1.) - self.speed) * (dt * 12.).min(1.);
        self.walk += dt * v * if self.mount { 2.0 } else { 4.2 }; if self.walk > TAU { self.walk -= TAU; }
        if v > 0.3 { let a = atan2(self.vel.x, self.vel.z); self.yaw += wrap_angle(a - self.yaw) * (dt * 11.).min(1.); }
        else if self.idle > 2.5 { let a = self.cam_yaw + PI; self.yaw += wrap_angle(a - self.yaw) * (dt * 3.).min(1.); }
        self.look = if self.idle > 4. { 0.35 * sin(self.t * 0.8) } else { 0. };
        if jump && self.ways.slip <= 0. {
            if self.grounded { if !self.mount { let k = recip(tired); self.vel.x *= k; self.vel.z *= k; } self.vel.y = if self.mount { 6.8 } else { 5.6 }; self.grounded = false; self.squash = -0.25; self.synth.play(Tone::Blip, 380., 1500., 0.12, 0.2); }
            else if !self.mount && self.stage >= 2 && self.flaps < 1 + (self.stage == 3) as u8 { self.flaps += 1; self.vel.y = if self.stage == 3 || self.can(GLIDE) { 5.4 } else { 4.4 }; self.flap = 1.; self.synth.play(Tone::Blip, 520., 1700., 0.12, 0.2); }
        }
        if i.jump && !self.grounded && self.mount { self.vel.y = self.vel.y.max(-1.5); }
        if i.jump && !self.grounded && !self.mount {
            if self.stage == 3 && self.can(FLY) && self.wing_air > 0. && self.vel.y < 1.8 { self.vel.y = (self.vel.y + 30. * dt).min(1.8); self.wing_air -= dt * 0.45; self.flap = 0.8; }
            else if self.stage >= 2 && self.can(GLIDE) && self.vel.y < -1.6 { self.vel.y = -1.6; self.flap = self.flap.max(0.35); }
        }
        if self.speed > 0.5 && self.grounded && !self.in_water() && self.rng.f() < dt * 9. { let c = [rgb(0xbfe8a0), rgb(0xd8e890), rgb(0xf0b060), rgb(0xffffff)][self.world.season as usize]; let q = self.pos + v3(0., 0.08, 0.); self.part(q, v3(0., 0.9, 0.), c, 0.4, 3.); }
        self.physics(dt);
    }
    /// Falling petals, leaves, snow and night fireflies around the camera.
    fn seasons(&mut self) {
        let s = self.world.season as usize; let night = self.day > 0.54 && self.day < 0.95;
        let q = self.cam_look + v3(self.rng.range(-7., 7.), self.rng.range(3., 6.), self.rng.range(-7., 7.));
        let r = self.rng.f();
        if night && r < 0.06 && s != 3 { let p = v3(q.x, self.world.floor(q.x, q.z) + 0.6, q.z); self.part(p, v3(0.2, 0.15, 0.2), rgb(0xe8ff90), 2.6, 0.); }
        else if [0.05, 0.0, 0.10, 0.5][s] > r { let v = v3(self.rng.range(-0.6, 0.6), -1.3, self.rng.range(-0.3, 0.6)); self.part(q, v, [rgb(0xffc0d8), rgb(0xffffff), rgb(0xf08a38), rgb(0xffffff)][s], 3.5, 0.); }
    }
    fn camera(&mut self, dt: f32, i: &Input) {
        if self.act == Act::Lull && self.scene == Scene::Play { self.scene_camera(dt); return; }
        let (eye, look) = match self.scene {
            Scene::Title => (v3(sin(self.cam_yaw) * -40., 17. + 2. * sin(self.t * 0.2), cos(self.cam_yaw) * -40.), v3(0., 4.6, 0.)),
            Scene::Egg | Scene::Name => { let a = 0.6 + PI + 0.35 * sin(self.t * 0.3); self.yaw = 0.6; self.cam_yaw = 0.6; (self.pos + v3(-sin(a) * 3.4, 1.7, -cos(a) * 3.4), self.pos + v3(0., 0.62, 0.)) }
            Scene::Play if self.room > 0 && self.fitting() => { self.cam_yaw = PI; self.fit_cam() }
            Scene::Play if self.room > 0 => { self.cam_yaw = PI; let x = self.pos.x; (v3(x * 0.6, 2.35, 5.0 + 0.2 * self.pos.z), v3(x * 0.66, 0.95 + 0.3 * self.pos.y, -0.6 + 0.2 * self.pos.z)) }
            Scene::Play => {
                self.cam_yaw += i.cam * dt * 2.2;
                if self.act == Act::Free && self.speed > 0.3 && i.cam == 0. { let d = wrap_angle(self.yaw - self.cam_yaw); if abs(d) < 2.3 { self.cam_yaw += d * dt * 1.1; } }
                if let Some(a) = self.bridge_show() { if i.cam == 0. { self.cam_yaw += wrap_angle(a - self.cam_yaw) * (dt * 5.).min(1.); } }
                let (mut back, mut up, mut lift) = (5.4, 2.7, 0.9);
                match self.act { Act::Learn(_) => { back = 4.2; up = 2.2; } Act::Ride => { back = 12.; up = 4.5; lift = 1.4; self.cam_yaw += wrap_angle(self.yaw + 0.35 - self.cam_yaw) * dt * 1.5; } Act::Sleep => { back = 4.2; up = 2.4; } Act::Duel => { back = 5.6; up = 1.3; } _ => {} }
                if self.mount { back = 7.2; up = 3.3; lift = 1.4; }
                if self.evolve > 0. { back = 3.6; up = 1.5; } if self.fun.show_t > 0. { back = 4.6; up = 1.9; lift = 1.5; }
                // Step round and look up while a sky rocket climbs and bursts.
                let sky = self.skygaze(); if sky > 0. { self.cam_yaw += wrap_angle(SKYWARD - self.cam_yaw) * (dt * 6. * sky).min(1.); up = lerp(up, 1.4, sky); }
                let f = v3(sin(self.cam_yaw), 0., cos(self.cam_yaw));
                // Pull the camera in when the tower would block the view.
                if self.pos.y < 6. { let o = v3(TOWER.x - self.pos.x, 0., TOWER.z - self.pos.z); let along = -(o.x * f.x + o.z * f.z); let side = o.x * f.z - o.z * f.x;
                    if along > 0. && abs(side) < 1.9 { let hit = along - sqrt(3.6 - side * side); if hit < back { let n = clamp(hit, 1.6, back); up += (back - n) * 0.3; back = n; } } }
                // The same for houses.
                let mut swing = 0f32;
                if self.pos.y < 2.5 { for h in &HOUSES { let o = v3(h.at.x - self.pos.x, 0., h.at.z - self.pos.z); let along = -(o.x * f.x + o.z * f.z); let side = o.x * f.z - o.z * f.x;
                    // Too close to look over: the camera swings round to where it can see the pet.
                    if along > 0. && along < 6.6 && abs(side) < 2.7 && i.cam == 0. { swing = (3. - abs(side)) * if side < 0. { -1. } else { 1. }; }
                    if along > 0. && along < back + 2.4 && abs(side) < 2.1 { let n = clamp(along - sqrt(4.42 - side * side), 3.4_f32.min(back), back); up += (back - n) * 0.35; back = n; } } }
                self.cam_yaw += swing * dt * 1.4;
                let far = clamp((back - 1.6) * 0.34, 0., 1.); let mut look = self.pos + v3(0., lift * (0.35 + 0.65 * far), 0.) + f * (0.6 * far);
                if self.act == Act::Duel { look = self.duel_at() - v3(0., 1.1, 0.); }
                // Turn to watch the whale arrive.
                if self.whale_t > 51. && self.act != Act::Ride { let w = self.whale_at().t; let k = smooth(51., 52.5, self.whale_t) * smooth(60., 58., self.whale_t); let d = w - self.pos; self.cam_yaw += wrap_angle(atan2(d.x, d.z) - self.cam_yaw) * dt * 3.0 * k; look = look.lerp(self.pos + d.norm() * 5. + v3(0., 0.8, 0.), 0.55 * k); }
                // Step back and look up while the lamp comes alight.
                if self.lit_t > 6. {
                    let top = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 3.4, TOWER.z); let a = atan2(self.pos.x - TOWER.x, self.pos.z - TOWER.z) + (14. - self.lit_t) * 0.12;
                    (top + v3(sin(a) * 10.5, 0.6, cos(a) * 10.5), top)
                } else if self.act == Act::Duel { let y = self.world.floor(TOWER.x, TOWER.z) - 0.5; (v3(TOWER.x - f.x * 10.4, y, TOWER.z - f.z * 10.4), look)
                } else { let e = self.pos - f * back + v3(0., up, 0.); (e, look.lerp(e + f * back + v3(0., 0.18 * back, 0.), sky)) }
            }
        };
        let (mut eye, mut look) = if self.scene == Scene::Play { self.story_view().unwrap_or((eye, look)) } else { (eye, look) };
        if self.scene == Scene::Play && self.room == 0 { eye = self.cliff_eye(eye); if let Some(y) = self.world.ground(eye.x, eye.z) { eye.y = eye.y.max(y + 0.9); }
            for h in &HOUSES { let (dx, dz) = (eye.x - h.at.x, eye.z - h.at.z); let d = dx * dx + dz * dz; if d < 6.2 && eye.y < self.world.floor(h.at.x, h.at.z) + 3.2 { let k = 2.49 * inv_sqrt(d + 1e-3); eye.x = h.at.x + dx * k; eye.z = h.at.z + dz * k; } }
            let (dx, dz) = (eye.x - TOWER.x, eye.z - TOWER.z); let d = dx * dx + dz * dz; if d < 3.2 && eye.y < 8.5 { let k = 1.79 * inv_sqrt(d + 1e-3); eye.x = TOWER.x + dx * k; eye.z = TOWER.z + dz * k; } }
        // Where the land rises between the camera and the pet, look over it.
        if self.scene == Scene::Play && self.room == 0 { let mut up = 0f32; for f in [0.3f32, 0.5, 0.7, 0.85] { let p = look.lerp(eye, f); if let Some(y) = self.world.ground(p.x, p.z) { up = up.max((y + 0.45 - p.y) * recip(f)); } } eye.y += up.min(6.); }
        // Never look down so steeply that the pet slides off the bottom of the screen.
        if self.scene == Scene::Play && self.room == 0 && self.act != Act::Ride { let (x, z) = (eye.x - look.x, eye.z - look.z); let flat = sqrt(x * x + z * z).max(1.); eye.y = eye.y.min(look.y + flat); if let Some(y) = self.world.ground(eye.x, eye.z) { eye.y = eye.y.max(y + 0.5); } }
        if self.scene == Scene::Play && self.room == 0 { if let Some(e) = self.cliff_over(eye) { eye = e; look = self.pos + v3(0., 0.5, 0.); } }
        let k = if self.scene_t < dt * 1.5 || core::mem::take(&mut self.cut) { 1. } else { (dt * 5.5).min(1.) };
        self.cam = self.cam.lerp(eye, k); self.cam_look = self.cam_look.lerp(look, (k * 1.6).min(1.));
    }
    pub fn audio(&mut self, out: &mut [i16]) { if self.mute { out.fill(0); } else { self.synth.volume = LOUDNESS[(self.loud as usize).min(8)]; self.synth.render(out); } }
    pub fn play_test(&mut self) { self.synth.play(Tone::Flute, 440., 0., 0.6, 0.5); }
    /// Turns the sound on or off, sets how loud it is and shows it for a moment.
    fn sound_is(&mut self, on: bool, loud: u8) { self.mute = !on; self.loud = loud.clamp(1, 8); self.loud_t = 1.8; self.dirty = true; if on { self.synth.play(Tone::Chime, SCALE[(self.loud / 2) as usize % 5], 0., 0.5, 0.25); } }
    /// What the music should know of just now.
    fn cue(&self) -> Cue {
        let mut tune = match self.scene { Scene::Title => Tune::Title, Scene::Egg | Scene::Name => Tune::Hatch, Scene::Play => match self.act { Act::Cocoon => Tune::Cocoon, Act::Lull => Tune::Ending, Act::Learn(_) | Act::Duel => Tune::Listen, _ if self.room > 0 => Tune::Indoors, _ if self.fun.run > 0 => Tune::Race, _ => Tune::Land(0) } };
        if let Tune::Land(k) = &mut tune { *k = (1..REGIONS.len()).find(|k| { let r = &REGIONS[*k]; let (x, z) = (self.pos.x - r.at.x, self.pos.z - r.at.z); x * x + z * z < (r.r + 1.5) * (r.r + 1.5) }).unwrap_or(if self.pos.x * self.pos.x + self.pos.z * self.pos.z < 24. * 24. { 0 } else { 8 }) as u8; }
        Cue { tune, season: self.world.season, night: self.day > 0.54 && self.day < 0.95, asleep: self.act == Act::Sleep, riding: self.mount, told: if let Tune::Land(k @ 1..=7) = tune { self.done(k as usize) } else { false }, playing: self.hist_t < 3. }
    }

    // ---- drawing ----
    pub fn render(&mut self, fb: &mut [u16], zb: &mut [u16]) { self.render_on(fb, zb, None) }
    /// Draws a frame. With a queue, another core must be calling `Queue::work`; returns once every pixel is done.
    pub fn render_on(&mut self, fb: &mut [u16], zb: &mut [u16], q: Option<&Queue>) {
        let (mut env, night) = daylight(self.day, self.world.season);
        env.lamp_pos = self.pos + v3(0., 1.2, 0.); env.lamp = self.own_light(night);
        if self.scene == Scene::Egg { env.lamp = rgb(0xffb060) * (self.warm / 200.); }
        let inside = self.room > 0 && self.scene == Scene::Play; let sky = env.zenith.lerp(env.horizon, 0.5); if inside && !matches!(self.page, 1 | 5) { env = homes::light(self.t, night); if self.room == 3 && self.goods.cosy.own >> 3 & 1 == 1 { let l = env.lamp; env.lamp = l.lerp(LAMPS[self.goods.cosy.lamp as usize & 3] * ((l.x + l.y + l.z) * 0.0021), 0.6); } }
        let staged = self.act == Act::Lull && self.scene == Scene::Play; if staged { self.scene_env(&mut env); }
        let mut g = Gfx::new(fb, zb, env, q);
        g.detail = self.detail;
        g.focal = if self.act == Act::Ride { 125. * SF } else if staged && self.memory() { 128. * SF } else { 150. * SF };
        { let q = self.shake(); g.look(self.cam + q, self.cam_look + q); }
        #[cfg(feature = "mono")] crate::reel::frame(self.t);
        // The higher the eye, the farther the ground it looks down on.
        #[cfg(feature = "mono")] if !inside && !staged && self.scene != Scene::Title { g.thick(FOG + 2. * (g.eye.y - 6.).max(0.)); }
        let ck = self.clock; let mut pr = [0u32; 8]; let mut t0 = ck();
        let mut lap = |i: usize| { let n = ck(); pr[i] = n.wrapping_sub(t0); t0 = n; };
        if matches!(self.page, 1 | 5) && self.scene == Scene::Play {
            g.sky(); self.map(&mut g); if self.kept_t > 0. { self.fps_mark(&mut g); } g.fade(self.fade, rgb(0x0c0a20)); g.finish(); self.tris = g.tris; return;
        }
        if inside { self.indoors(&mut g, night, sky); g.finish(); self.tris = g.tris; return; }
        g.sky_open(); lap(0); sky_things(&mut g, self.t, self.day, night); lap(1);
        let near = self.near();
        self.world.terrain(&mut g, self.t);
        // Rarely, about one frame in 200 of a whole story: see `missed`.
        #[cfg(feature = "mono")] if unsafe { crate::grey::missed() } { g.sky_open(); sky_things(&mut g, self.t, self.day, night); self.world.terrain(&mut g, self.t); }
        let late = self.fun.swim > 0.01 || wet(self.pos.x, self.pos.z, 0.6) || wet(self.steed.x, self.steed.z, 0.9); if !late && !staged { self.world.pools(&mut g, self.t, &self.fun.rings); } lap(2);
        let focus = if self.scene == Scene::Play { self.pos + v3(0., 0.6, 0.) } else { g.eye };
        self.world.scenery(&mut g, self.t, self.lamp_now(night), night, &self.fruit, self.learned, if let Near::Stone(s) = near { s as usize } else { 99 }, focus); lap(3);
        if staged { self.draw_scene(&mut g, night); lap(4); g.finish(); self.tris = g.tris; self.prof = pr; return; }
        for f in self.flowers.iter().filter(|f| f.age >= 0.) {
            let s = smooth(0., 0.7, f.age) * smooth(50., 47., f.age) * (1. + 0.1 * sin(self.t * 3. + f.p.x));
            let c = f.p + v3(0., 0.34 * s, 0.); let col = NOTE_COL[f.k as usize];
            for k in 0..5 { let a = k as f32 * 1.2566 + f.p.x; ell(&mut g, &M::trans(c + v3(0.13 * s * cos(a), 0., 0.13 * s * sin(a))), v3(0.09, 0.05, 0.09) * s, col, 5, 3, 0.35); }
            ell(&mut g, &M::trans(c + v3(0., 0.04, 0.)), v3(0.07, 0.06, 0.07) * s, rgb(0xfff0a0), 5, 3, 0.5);
        }
        for k in 0..7 { if self.seeds >> k & 1 == 0 && self.scene == Scene::Play {
            let p = SEEDS[k] + v3(0., 0.15 + 0.1 * sin(self.t * 2. + k as f32), 0.);
            let d = p - g.eye; if d.dot(d) < 320. { ell(&mut g, &M::trans(p).ry(self.t * 1.5), v3(0.16, 0.24, 0.16), rgb(0xfff2b8), 5, 4, 0.8); g.glow(p, 0.55, rgb(0xffe9a0) * (0.45 + 0.2 * sin(self.t * 4.))); }
        } }
        // Things on the old isle need not be drawn from the far side of the land.
        let here = |g: &Gfx, x: f32, z: f32, far: f32| { let (dx, dz) = (x - g.eye.x, z - g.eye.z); dx * dx + dz * dz < far * far };
        if self.act != Act::Cocoon && here(&g, self.steed.x, self.steed.z, 60.) && g.sees(self.steed + v3(0., 1., 0.), 1.9) {
        if let (Some(y), false) = (self.world.ground(self.steed.x, self.steed.z), self.scene == Scene::Title) { if self.steed.y > y - 0.3 { shadow(&mut g, v3(self.steed.x, y + 0.05, self.steed.z), 0.8, 0.9); } }
        let air = self.mount && !self.grounded; g.who();
        let m = M::trans(self.steed).ry(self.steed_yaw); #[cfg(feature = "mono")] self.steed_film(&mut g, &m, air); #[cfg(not(feature = "mono"))] show(&mut g, 80, (air as u32) << 1 | self.mount as u32, if self.steed_speed > 0.02 || air { 1 } else { 3 }, &m, &mut |g| steed(g, m, self.steed_walk, self.steed_speed, air, self.mount, self.t)); g.who_end();
        }
        g.who();
        if !self.keeper_out() && here(&g, KEEPER.x, KEEPER.z, 45.) && (!MONO || g.sees(v3(KEEPER.x, 1.5, KEEPER.z), 4.)) { let kp = v3(KEEPER.x, self.world.floor(KEEPER.x, KEEPER.z), KEEPER.z); let to = self.pos - kp; let close = to.dot(to) < 30.;
        if g.sees(kp + v3(0., 0.7, 0.), 1.2) { let m = M::trans(kp).ry(if close { atan2(to.x, to.z) } else { 0.5 });
            #[cfg(feature = "mono")] { let night = if self.lantern() { night } else { -1. }; folk(&mut g, 81, close, (night * 8.) as i32 as u32 & 63, 0., self.t, &m, &mut |g, t| keeper(g, m, t, close as u8 as f32, night)); }
            #[cfg(not(feature = "mono"))] show(&mut g, 81, close as u32, 3, &m, &mut |g| keeper(g, m, self.t, if close { 1. } else { 0. }, if self.lantern() { night } else { -1. })); }
        if self.scene == Scene::Play && (self.hunting && self.done || self.quest < 6 && self.qs == 1 && QUESTS[self.quest as usize].1 == Want::Meet(3)) { g.glow(kp + v3(0., 1.95 + 0.08 * sin(self.t * 4.), 0.), 0.35, rgb(0xffd050)); } }
        for k in 0..3 {
            let c = FOLK[k]; if !here(&g, c.x, c.z, 45.) || MONO && !g.sees(v3(c.x, 1.5, c.z), 4.) { continue; } let p = v3(c.x, self.world.floor(c.x, c.z), c.z); let d = self.pos - p; let close = d.dot(d) < 25.;
            let (coat, hair, skin) = [(rgb(0x5a8a6a), rgb(0x3a2a24), rgb(0x9a6a48)), (rgb(0x6a5a8a), rgb(0xb8b0a8), rgb(0xd8a882)), (rgb(0xb06a3c), rgb(0x7a3a20), rgb(0xb88058))][k];
            if k == 1 && (!MONO || g.sees(p + v3(0., 0.8, 0.), 1.3)) { let m = M::trans(p).ry(if close { atan2(d.x, d.z) } else { [1.2, -2.4, 0.2][k] }); #[cfg(feature = "mono")] folk(&mut g, 82, close, k as u32, 2., self.t + k as f32, &m, &mut |g, t| person(g, m, t, close as u8 as f32, coat, hair, skin, k as u8)); #[cfg(not(feature = "mono"))] show(&mut g, 82, close as u32, 3, &m, &mut |g| person(g, m, self.t + k as f32, close as u8 as f32, coat, hair, skin, k as u8)); }
            // A star over anyone who has a mission or is waiting for you.
            if self.scene == Scene::Play && self.quest < 6 { let (from, want, ..) = QUESTS[self.quest as usize]; if (self.qs == 0 || self.qs == 2) && from == k as u8 || self.qs == 1 && want == Want::Meet(k as u8) { g.glow(p + v3(0., 1.95 + 0.08 * sin(self.t * 4.), 0.), 0.35, rgb(0xffd050)); } }
        }
        g.who_end();
        for k in 0..3 { if !here(&g, HOUSES[k].at.x, HOUSES[k].at.z, 62.) || !g.sees(HOUSES[k].at + v3(0., 1.6, 0.), 3.4) { continue; } let y = self.world.floor(HOUSES[k].at.x, HOUSES[k].at.z);
            #[cfg(feature = "mono")] homes::stand(&mut g, k, y, self.t, night); #[cfg(not(feature = "mono"))] homes::house(&mut g, k, y, self.t, night); }
        for k in 0..CHESTS.len() { let c = self.chest_at(k); let d = c - g.eye; if d.x * d.x + d.z * d.z < 500. && g.sees(v3(c.x, 0.8, c.z), 2.2) { let m = M::trans(v3(c.x, self.world.floor(c.x, c.z) + self.chest_hop(k), c.z)).ry(atan2(-c.x, -c.z)); let open = k < self.quest as usize; show(&mut g, 10 + k as u32, open as u32, 20, &m, &mut |g| chest(g, m, open, COINS[k].2, self.t)); } }
        if self.scene == Scene::Play {
            let w = self.week(); let c = GIFTS[w]; let far = !here(&g, c.x, c.z, 55.); let y = if far { 0. } else { self.world.floor(c.x, c.z) };
            if far && (w != 1 || self.gift == 0) { } else if self.gift == 0 { let q = v3(c.x, y + 0.55 + 0.08 * sin(self.t * 2.), c.z); ell(&mut g, &M::trans(q).ry(self.t), v3(0.24, 0.3, 0.24), rgb(0xb890f0), 6, 4, 0.4); g.glow(q, 0.9, rgb(0xb080ff) * 0.4); }
            else if w == 0 && self.lit_t > 6. { } else if w == 0 { if self.grow >= 1. { ell(&mut g, &M::trans(v3(c.x, y + 6.64, c.z)), v3(1.15, 0.07, 1.15), rgb(0x5cae4a), 9, 4, 0.1); } vine(&mut g, M::trans(v3(c.x, y, c.z)), 0.3 + 6.7 * self.grow, self.t); }
            else if w == 1 { if self.gift == 2 { let a = self.yaw; pal(&mut g, M::trans(self.pal).ry(a), self.t); } else { ell(&mut g, &M::trans(self.pal).rz(0.12 * sin(self.t * (3. + 12. * self.grow))), v3(0.2, 0.26, 0.2), rgb(0xd8c8f0), 8, 5, 0.1); } }
            else { for h in HOLES { hole(&mut g, M::trans(v3(h.x, self.world.floor(h.x, h.z), h.z))); } }
        }
        if self.scene == Scene::Play { for k in 0..SPARKS.len() {
            let out = self.spark_out(k); if !out && (self.sparks >> k & 1 == 1 || (self.t * 0.7 + k as f32 * 0.37) % 1. > 0.12) { continue; }
            let q = self.spark_at(k); let d = q - g.eye; if d.dot(d) > 400. || !g.sees(q, 0.6) { continue; }
            // A hidden spark only winks now and then.
            if out { g.speck(q, 1.6 * SF, rgb(0xfff4c8)); g.glow(q, 0.42, rgb(0xffb040) * (0.5 + 0.25 * sin(self.t * 7. + k as f32))); } else { g.dot(q, 1, rgb(0xffe0a0)); }
        } }
        for k in 0..12 { if self.bell[k] >= 1. && self.scene != Scene::Title { let (x, z) = BELLS[k]; if !here(&g, x, z, 34.) { continue; } if MONO && !g.sees(v3(x, 1.2, z), 2.) { continue; } let q = v3(x, self.world.floor(x, z) + 0.6 + 0.07 * sin(self.t * 2.5 + k as f32), z); #[cfg(feature = "mono")] bell_film(&mut g, q, self.t + k as f32); #[cfg(not(feature = "mono"))] show(&mut g, 30 + k as u32, 0, 2, &M::trans(q), &mut |g| bell(g, q, self.t + k as f32)); } }
        g.who();
        self.draw_goods(&mut g, night); if self.scene != Scene::Title { self.draw_fun(&mut g); }
        g.who_end();
        #[cfg(feature = "mono")] let end = g.end; #[cfg(not(feature = "mono"))] let end = 1e9;
        for q in PLACES { if q.near(g.eye, (q.see - q.r).min(end)) { (q.draw)(self, &mut g, night); } }
        self.draw_keeps(&mut g); self.draw_rings(&mut g, night); self.draw_cocoon(&mut g, night);
        g.who();
        if self.whale_t > 0. { let m = self.whale_at(); whale(&mut g, m, self.t); }
        if self.scene == Scene::Egg { shadow(&mut g, self.pos + v3(0., 0.04, 0.), 0.6, 1.); egg(&mut g, self.pos, self.warm, self.t); }
        else if self.act != Act::Cocoon && (self.scene != Scene::Title || self.resume) {
            if let Some(y) = self.world.ground(self.pos.x, self.pos.z) { if self.act != Act::Ride && self.pos.y > y - 0.3 { let h = self.pos.y - y; shadow(&mut g, v3(self.pos.x, y + 0.05, self.pos.z), 0.55 * stage_scale(self.stage) * (1. + h * 0.1), 1. / (1. + h * 0.5)); } }
            let mut pose = self.pose(night);
            #[cfg(feature = "mono")] self.pet_film(&mut g, &mut pose);
            #[cfg(not(feature = "mono"))]
            if self.mount { let puff = smooth(0., 0.35, self.path.mane); let (w, v) = (self.walk, self.speed); let at = M::trans(self.pos).ry(self.yaw); let mut m = at; show(&mut g, 83, 9, 1, &at, &mut |g| m = rider(g, at, &pose, w, v, puff)); self.draw_coat(&mut g, m, &pose); }
            else { let at = M::trans(self.pos).ry(self.yaw); let m = self.held(at, &mut pose); let calm = self.grounded && self.speed < 0.03 && self.flap <= 0. && self.act == Act::Free && self.happy <= 0. && self.vel.y == 0.;
                show(&mut g, 83, self.stage as u32, if calm { 2 } else { 1 }, &at, &mut |g| lumkin(g, m, &pose)); self.draw_coat(&mut g, m, &pose); }
        }
        g.who_end();
        #[cfg(feature = "mono")] crate::reel::flush(&mut g);
        if late { self.world.pools(&mut g, self.t, &self.fun.rings); } self.draw_haze(&mut g, night);
        lap(4);
        for q in self.parts.iter().filter(|q| q.life > 0.) { let n = if (q.p - g.eye).dot(g.fw) < 6. { 2 } else { 1 }; Self::mote(&mut g, q, n + (q.life > 0.9) as i32); }
        self.draw_lamp(&mut g, night);
        if self.world.wave < 1.0 { g.fade((1.0 - self.world.wave) * 0.35, rgb(0xfff8e0)); }
        if self.evolve > 1.2 && self.evolve < 2.0 { g.fade(1.0 - abs(self.evolve - 1.5) * 1.8, rgb(0xffffff)); }
        lap(5);
        self.hud(&mut g, near); lap(6);
        self.fps_mark(&mut g);
        g.fade(self.fade, rgb(0x0c0a20)); lap(7);
        g.finish(); self.tris = g.tris; self.prof = pr;
    }
    /// The colt from her films: a dozen poses for a stride, at each of a few speeds, and twenty for standing about: up with the head, a look round, down to graze, and back.
    #[cfg(feature = "mono")] #[inline(never)]
    fn steed_film(&self, g: &mut Gfx, m: &M, air: bool) {
        use crate::reel::*; let (m, ridden) = (*m, self.mount); let state = (air as u32) << 1 | ridden as u32; let v = self.steed_speed;
        if v > 0.02 && !air { let (k, walk, v) = trot(self.steed_walk, v); play(g, 80, state, &Way { pose: k, own: true, ..STILL }, &m, &mut |g| steed(g, m, walk, v, false, ridden, 1.)); }
        else if air { play(g, 80, state, &Way { every: 1, now: true, ..STILL }, &m, &mut |g| steed(g, m, self.steed_walk, v, air, ridden, self.t)); }
        else { let (k, t) = to_and_fro(self.t, 10., 20); let shut = sin(self.t * 1.1) + sin(self.t * 2.7) > 1.93 && beady(80); play(g, 80, state, &Way { pose: 64 + k, shut, ..STILL }, &m, &mut |g| steed(g, m, 0., 0., false, ridden, t + 2.8)); }
    }
    /// The pet from its films. Standing about it goes back and forth through sixteen poses, some eight seconds long; walking and riding it has a dozen for a stride.
    /// All that happens only now and then, leaps and flaps and joy, is filmed as it comes.
    #[cfg(feature = "mono")] #[inline(never)]
    fn pet_film(&self, g: &mut Gfx, pose: &mut Pose) {
        use crate::reel::*; let at = M::trans(self.pos).ry(self.yaw); let quiet = self.grounded && self.flap <= 0. && self.happy <= 0. && abs(self.squash) < 0.02 && pose.sleep <= 0. && pose.chew == 0. && (pose.swim < 0.02 || pose.swim > 0.98) && pose.air < 0.02 && self.ways.cold <= 0.25;
        // New wings are to be seen at once.
        let dye = { let c = self.wing_at(1.); (c.x as u32 >> 3) << 18 | (c.y as u32 >> 3) << 23 | (c.z as u32 >> 4) << 28 };
        let state = self.stage as u32 | (pose.scarf as u32) << 2 | (pose.hat as u32) << 5 | (pose.crown as u32) << 8 | ((pose.night * 8.) as u32) << 9 | (self.mount as u32) << 13 | (self.world.season as u32) << 14 | dye;
        let shut = pose.blink > 0.5; let still = self.speed < 0.03; let quiet = quiet && (!shut || beady(83));
        if self.mount {
            let puff = smooth(0., 0.35, self.path.mane); let quiet = quiet && (puff <= 0. || puff >= 1.); let mut way = Way { every: 1, now: true, ..STILL }; let (mut w, mut v) = (self.walk, self.speed);
            if quiet { let k; (k, w, v) = if still { (13, 0., 0.) } else { stride(w, v) }; way = Way { pose: k, own: !still, shut, ..STILL }; pose.t = 1.; pose.wing = self.wing_at(1.); pose.blink = 0.; pose.squash = 0.; pose.look = 0.; pose.swim = 0.; pose.air = 0.; }
            play(g, 83, state | ((puff > 0.) as u32) << 16, &way, &at, &mut |g| { rider(g, at, pose, w, v, puff); }); let m = saddle(at, pose, w, v); self.draw_coat(g, m, pose); return;
        }
        let mut way = Way { every: 1, now: true, shut: false, ..STILL }; let mut idle = 0;
        if quiet && self.act == Act::Free && self.path.climb <= 0. {
            pose.blink = 0.; pose.squash = 0.; pose.air = 0.; pose.look = 0.; let afloat = pose.swim > 0.98; pose.swim = afloat as u8 as f32;
            // Afloat it paddles all the time, whether it gets anywhere or not.
            if afloat { let u = (self.walk + self.t * 5.) * (1. / TAU); let on = self.speed > 0.4; let (k, w, _) = stride((u - floor(u)) * TAU, 0.); pose.t = 1.; pose.walk = w - 5.; pose.speed = on as u8 as f32; way = Way { pose: k + if on { 96 } else { 108 }, own: true, shut, ..STILL }; }
            else if still { let (k, t) = to_and_fro(self.t, 7.86, 16); pose.t = t; if self.idle > 4. { pose.look = 0.35 * sin(t * 0.8); idle = 1; } pose.speed = 0.; way = Way { pose: k, shut, ..STILL }; }
            else { let (k, w, v) = stride(self.walk, self.speed); pose.t = 1.; pose.walk = w; pose.speed = v; way = Way { pose: k + 32, own: true, shut, ..STILL }; }
            pose.wing = self.wing_at(pose.t);
        }
        let m = self.held(at, pose); play(g, 83, state | idle << 17, &way, &at, &mut |g| lumkin(g, m, pose)); self.draw_coat(g, m, pose);
    }
    fn pose(&self, night: f32) -> Pose { let yawn = self.pet_yawn(); Pose { stage: self.stage, walk: self.walk, speed: if self.mount { 0. } else { self.speed }, flap: self.flap, squash: self.squash - 0.1 * yawn, blink: self.blink.max((yawn * 3.).min(1.)), sleep: if self.act == Act::Sleep { smooth(0., 1., self.act_t) } else { 0. }, happy: clamp(self.happy * 2., 0., 1.), chew: (self.act == Act::Eat) as u8 as f32 - 1.3 * yawn, look: self.look, night, t: self.t, wing: self.wing(), crown: self.seeds == 127, scarf: self.scarf, hat: self.hat_on(), ride: self.mount as u8 as f32, air: if self.mount || self.grounded || self.act == Act::Swing { 0. } else { clamp((self.pos.y - self.world.floor(self.pos.x, self.pos.z)) * 3., 0., 1.) }, swim: if self.mount { 0. } else { self.fun.swim } } }
    fn fps_mark(&self, g: &mut Gfx) {
        let s = self.save_words(); if !s.is_empty() && self.scene != Scene::Name { let w = s.len() as i32 * 6 + 16; g.panel((240 - w) / 2, 38, w, 18); g.text_c(s, 43, 1, if self.kept == 4 { rgb(0xff8a78) } else if self.kept == 3 { rgb(0xa8f0a0) } else { rgb(0xfffaf0) }); }
        // The volume: a little speaker and eight steps.
        if !MONO && self.loud_t > 0. && self.scene != Scene::Name { let (x, y) = (73, 20); let on = !self.mute; let c = if on { rgb(0xffe9a8) } else { rgb(0x8a86a0) }; g.panel(x, y, 94, 16); g.rect(x + 6, y + 6, 3, 4, c); g.rect(x + 9, y + 5, 1, 6, c); g.rect(x + 10, y + 4, 1, 8, c); g.rect(x + 11, y + 3, 1, 10, c);
            if on { for k in 0..8 { let h = 3 + k; g.rect(x + 18 + k * 9, y + 13 - h, 6, h, if k < self.loud as i32 { rgb(0xffc85a) } else { rgb(0x4a4468) }); } } else { g.text("sound off", x + 22, y + 5, 1, c); } }
        if self.show_fps && self.page == 0 { let n = clamp(self.fps + 0.5, 0., 99.) as u8; let b = [b'0' + n / 10, b'0' + n % 10, b'f', b'p', b's']; g.text(core::str::from_utf8(&b).unwrap_or(""), 209, 126, 1, rgb(0x9fd68a)); }
    }
    #[inline(never)]
    fn indoors(&mut self, g: &mut Gfx, night: f32, sky: V3) {
        let ck = self.clock; let mut pr = [0u32; 8]; let mut t0 = ck(); let mut lap = |i: usize| { let n = ck(); pr[i] = n.wrapping_sub(t0); t0 = n; };
        g.sky(); g.share(); lap(0); homes::room(g, self.room, self.t, night, sky, self.curios, self.quest, self.pos); if self.room == 3 { homes::pieces(g, &self.goods.cosy, self.t); } lap(3);
        if self.quest < 6 { let (from, want, ..) = QUESTS[self.quest as usize]; for (r, k) in [(1u8, 0u8), (2, 2)] { if self.room == r && ((self.qs == 0 || self.qs == 2) && from == k || self.qs == 1 && want == Want::Meet(k)) { g.glow(self.folk_at(k) + v3(0., 1.95 + 0.08 * sin(self.t * 4.), 0.), 0.35, rgb(0xffd050)); } } }
        #[cfg(feature = "mono")] crate::reel::flush(g);
        self.draw_visitor(g);
        if self.week() == 1 && self.gift == 2 { pal(g, M::trans(self.pal).ry(self.yaw), self.t); }
        shadow(g, v3(self.pos.x, homes::floor_at(self.room, self.pos) + 0.04, self.pos.z), 0.5 * stage_scale(self.stage), recip(1. + self.pos.y));
        g.who();
        #[cfg(feature = "mono")] { let mut pose = self.pose(0.); self.pet_film(g, &mut pose); }
        #[cfg(not(feature = "mono"))] lumkin(g, M::trans(self.pos).ry(self.yaw), &self.pose(0.));
        g.who_end();
        lap(4); for q in self.parts.iter().filter(|q| q.life > 0.) { Self::mote(g, q, 2); }
        self.hud(g, self.near()); self.fps_mark(g); lap(6); g.fade(self.fade, rgb(0x0c0a20)); self.prof = pr;
    }
    /// Hungry or sleepy: said now and then, never all the time, and never in place of something to do.
    fn wants(&self) -> &'static str { let k = self.t * 0.03; if self.act != Act::Free || k - floor(k) > 0.2 { "" } else if self.tummy < 0.2 { "hungry! find a berry bush" } else if self.energy < 0.2 { "sleepy... find the nest" } else { "" } }
    /// The words under the picture: what E does here, or what else would help right now.
    fn hint_line(&self, near: Near) -> &'static str {
        let hint = match (self.act, near) { (Act::Swing, _) => "Z: swing higher   E: leap off", (Act::Free, Near::Mirror) => "E: look in the mirror", (Act::Free, Near::Piece(k)) => { let q = &homes::PIECES[k as usize % 6]; if self.goods.cosy.own >> k & 1 == 1 { q.play } else { q.ask } } (Act::Free, Near::Site(k)) => if !self.built(k as usize) { if self.bells < 10 { "E: read the sign" } else { "E: give 10 bells" } } else if k == 0 { "E: splash!" } else { "E: hop on the swing" }, (Act::Free, Near::Rockets) => if self.soaring() { "" } else { "E: sky rocket, 5 bells" }, (Act::Free, Near::Keep(_)) => "E: open the chest", (Act::Free, Near::Spot(k)) => (PLACES[k as usize].hint)(self).unwrap_or(""), (Act::Ride, _) => "E: hop off", (Act::Free, Near::Whale) => "E: ride the whale!", (Act::Free, Near::Bush(_)) => "E: eat berries", (Act::Free, Near::Folk(2)) => "E: talk or shop", (Act::Free, Near::Folk(0)) => "E: talk to Miss Fern", (Act::Free, Near::Folk(_)) => "E: talk to Mr Moss", (Act::Free, Near::Chest(_)) => "E: open the chest", (Act::Free, Near::Hole(_)) => "E: hop in!", (Act::Free, Near::House(k)) => ["E: go into the school", "E: go into the shop", "E: go home"][k as usize], (Act::Free, Near::Door) => "E: go outside", (Act::Free, Near::Shelf) => "E: look at your treasures", (Act::Free, Near::Race(1)) => "E: start the race!", (Act::Free, Near::Race(_)) => "E: fly the sky rings!", (Act::Free, Near::Nest) => "E: nap", (Act::Free, Near::Nut) => "E: pick up a boom-nut", (Act::Free, Near::Crank) => "E: turn the crank", (Act::Free, Near::Story(k)) => ["", "E: spin your cocoon", "E: say good night", "E: hum with the Great Mope", ""][k as usize % 5], (Act::Free, Near::Steed) => if self.can(GALE) { "E: ride Gale" } else if self.gale_bun() { "E: offer the bun" } else { "E: say hello" }, (Act::Free, Near::Keeper) => if self.bells >= 10 && self.hunting && !self.done && (self.fun.asked || self.favour as usize >= FAVOURS.len()) { "E: trade 10 bells" } else { "E: say hello" }, (Act::Free, Near::Stone(k)) => if self.learned >> k & 1 == 0 { "E: learn a song" } else { "E: listen" }, (Act::Free, Near::None) if self.warmth > 0.8 => "E: dig here!", (Act::Free, Near::None) if self.warmth > 0.55 => "hot!", (Act::Free, Near::None) if self.warmth > 0.25 => "warm...", _ => self.wants() };
        let hint = if near == Near::None || near == Near::Story(4) || self.path.lesson > 0 { self.story_hint().unwrap_or(hint) } else { hint };
        let hint = if self.lit_t > 6. { "" } else if near == Near::None && self.lamp_ready() && self.by_tower() { "" } else if near == Near::None && self.vine_here() { "hold Z: climb the vine!" } else { hint };
        let (px, pz) = (self.pos.x - RIDE[0].x, self.pos.z - RIDE[0].z); if !hint.is_empty() || self.act != Act::Free || self.room > 0 || self.fun.run > 0 { hint } else if self.mount && self.speed < 0.1 { "E: hop off" } else if !self.mount && self.can(GALE) && px * px + pz * pz < 5.8 { "Ride Gale here to race!" } else { hint }
    }
    fn hud(&self, g: &mut Gfx, near: Near) {
        let white = rgb(0xfffaf0); let gold = rgb(0xffd878); let dim = rgb(0xb8b4d8);
        match self.scene {
            Scene::Title => {
                let s = "LUMKIN"; let mut x = 52;
                for (i, c) in s.bytes().enumerate() { let y = 16 + (3. * sin(self.t * 2. + i as f32 * 0.7)) as i32; let b = [c]; let u = core::str::from_utf8(&b).unwrap_or(""); g.text_raw(u, x + 2, y + 3, 4, rgb(0x2a1c4c)); g.text_raw(u, x, y, 4, NOTE_COL[i + 1].lerp(white, 0.45)); x += 24; }
                if self.over >= 0. { g.panel(20, 84, 200, 40); g.text_c("Start again with a new egg?", 90, 1, white); g.text_c("Hold Z to say goodbye. TAB: no", 101, 1, dim); g.rect(60, 113, 120, 5, rgb(0x2a2248)); g.rect(61, 114, (118. * clamp(self.over / 3., 0., 1.)) as i32, 3, gold); }
                else if self.t * 1.2 - floor(self.t * 1.2) < 0.7 { g.text_c("press any key", 114, 1, white); }
                if self.resume && self.over < 0. { if MONO { g.text("MENU: map & songs, new egg", 4, 126, 1, dim); } else { g.text("TAB: new egg", 160 - 24, 126, 1, dim); } }
                if !MONO { g.text(if self.mute { "M: sound on" } else { "- = volume  M: off" }, 4, 126, 1, dim); }
            }
            Scene::Egg => { g.text_c("Something is asleep inside...", 8, 1, white); g.text_c("Tap any keys to keep it warm!", 108, 1, gold); g.rect(60, 122, 120, 5, rgb(0x2a2248)); g.rect(61, 123, (118. * clamp(self.warm, 0., 1.)) as i32, 3, rgb(0xffa850)); }
            Scene::Name => {
                g.text_c("A Lumkin! What is its name?", 8, 1, white); g.panel(56, 98, 128, 32);
                let n = self.name_n; let s = core::str::from_utf8(&self.name[..n]).unwrap_or(""); g.text(s, 68, 102, 2, gold);
                if self.t * 2. - floor(self.t * 2.) < 0.5 && n < 8 { g.rect(68 + n as i32 * 12, 116, 10, 2, white); }
                g.text_c("OK / ENTER when done", 121, 1, dim);
            }
            Scene::Play if self.watching() => self.cocoon_words(g),
            Scene::Play => {
                for (k, (v, c)) in [(self.tummy, rgb(0xff7a5c)), (self.joy, rgb(0xffd35c)), (self.energy, rgb(0x86b8ff))].iter().enumerate() {
                    let x = 5 + k as i32 * 31; let low = *v < 0.25 && self.t * 2.5 - floor(self.t * 2.5) < 0.5;
                    if !put(g, x + 1, 7, [Icon::APPLE, Icon::HEART, Icon::MOON][k], if low { FAINT } else { PLAIN }) { icon(g, x, 4, k, if low { white } else { *c }); }
                    g.rect(x + 9, 5, 18, 5, rgb(0x241c40)); g.rect(x + 10, 6, (16. * *v) as i32 + 1, 3, *c);
                }
                if self.seeds > 0 { let b = [b'0' + self.seeds.count_ones() as u8, b'/', b'7']; if !put(g, 211, 7, Icon::SEED, PLAIN) { g.dot2d(209, 5, gold); } g.text(core::str::from_utf8(&b).unwrap_or(""), 218, 4, 1, gold); }
                if self.bells > 0 { if !put(g, 110, 7, Icon::BELL, PLAIN) { g.rect(107, 5, 4, 2, gold); g.rect(106, 7, 6, 3, gold); g.rect(105, 10, 8, 1, gold); g.rect(108, 11, 2, 1, gold); } Self::num(g, self.bells, if self.bells > 99 { 133 } else { 127 }, 4, gold); }
                if !crate::gfx::MONO { self.cell(g, 167, 4); }
                if self.page == 2 { self.songbook(g); return; } if self.page == 3 { self.shelf(g); return; } if self.page == 4 { self.missions(g); return; } if self.page == 6 { self.tale_page(g); return; } if self.act == Act::Shop { self.shop(g); self.message(g); return; }
                if let Act::Learn(s) = self.act { self.lesson(g, &SONGS[s as usize], self.act_t < 3.4, (self.act_t - 0.4) / 0.5, SONG_COL[s as usize]); return; }
                if self.act == Act::Duel { self.message(g); let n = self.duel_len(); self.lesson(g, &self.fun.duel[..n], self.act_t < self.duel_turn(), (self.act_t - 1.6) / 0.55, rgb(0xc0a8ff)); return; }
                if self.room == 0 { self.leads(g); self.hud_fun(g); }
                let hint = self.hint_line(near);
                if let (Act::Free, Near::Site(k)) = (self.act, near) { if !self.built(k as usize) && self.page == 0 { self.site_line(g, k as usize, hint); self.message(g); return; } }
                if self.tutor_hud(g) { }
                else if self.hist_t < 3. && self.hist[4] != 255 && (self.room > 0 || !self.mope_by()) { self.score(g); }
                else if !hint.is_empty() { let w = hint.len() as i32 * 6 + 12; g.panel((240 - w) / 2, 110, w, 14); g.text_c(hint, 113, 1, white); }
                else if self.lamp_ready() && self.by_tower() { g.panel(43, 110, 154, 14); g.text_c("play the Lantern Lull!", 113, 1, gold); }
                else if self.scene_t < 22. && self.learned == 0 {
                    let l = ["arrows: walk     Z: jump", "Follow the gold arrow!", "E: use   ASDFG: music", "Where did the lamp's light go?", "Help your Lumkin light it!", "TAB: map and songs"][((self.scene_t * (6. / 22.)) as usize).min(5)];
                    let w = l.len() as i32 * 6 + 12; g.panel((240 - w) / 2, 110, w, 14); g.text_c(l, 113, 1, white);
                }
                else if let Some(l) = self.told() { let w = l.len() as i32 * 6 + 12; g.panel((240 - w) / 2, 110, w, 14); g.text_c(l, 113, 1, rgb(0xffe9a0)); }
                self.message(g);
                if self.scene_t < 5. { let n = self.name_str(); let x = 236 - n.len() as i32 * 6; g.text(n, x, if self.seeds > 0 { 15 } else { 4 }, 1, white); }
            }
        }
    }
    /// A little battery, 17 by 8 with its shadow: green, or a slowly breathing red when it is low.
    fn cell(&self, g: &mut Gfx, x: i32, y: i32) {
        if self.battery > 100 { return; } let (ink, rim) = (rgb(0x241c40), rgb(0xb8b4d8)); let c = if self.weary { rgb(0x702030).lerp(rgb(0xff5a50), 0.5 + 0.5 * sin(self.t * 4.)) } else { rgb(0x9fd68a) }; let rim = if self.weary { c } else { rim };
        g.rect(x + 1, y + 1, 14, 7, ink); g.rect(x + 15, y + 3, 2, 3, ink); g.rect(x, y, 14, 7, rim); g.rect(x + 14, y + 2, 2, 3, rim); g.rect(x + 1, y + 1, 12, 5, ink); g.rect(x + 2, y + 2, ((self.battery as i32 + 5) / 10).max(1), 3, c);
    }
    fn message(&self, g: &mut Gfx) { let gold = rgb(0xffd878); if self.msg_t > 0. { let s = core::str::from_utf8(&self.msg[..self.msg_n]).unwrap_or(""); let y = 22 - (smooth(0.4, 0., self.msg_t) * 12.) as i32; let w = s.len() as i32 * 6 + 14; g.panel((240 - w) / 2, y - 4, w, 15); g.text_c(s, y, 1, gold); } }
    /// The last few notes played, written onto a floating score.
    fn score(&self, g: &mut Gfx) {
        let b = clamp((3. - self.hist_t) * 2., 0., 1.); if b < 0.1 { return; }
        g.panel(34, 88, 172, 46); staff(g, 42, 94, 156, 5);
        for k in 0..6 { let n = self.hist[k] as usize; if n < 5 { score_note(g, 70 + k as i32 * 21, 94, 5, n, if k == 5 { 1. } else { 0.75 }); } }
    }
    fn map(&mut self, g: &mut Gfx) {
        // Page 1 shows all of the land, with small marks, and page 5 the part around the pet, as large as the old isle always was.
        let me = if self.room > 0 { HOUSES[self.room as usize - 1].door() } else { self.pos }; let all = self.page == 1; let sc: f32 = if all { 0.93 } else { 2.45 }; let (cx, cy) = (68., 68.);
        let (mx, mz) = if all || me.x * me.x + me.z * me.z < 441. { (0., 0.) } else { (clamp(me.x, -46., 46.), clamp(me.z, -46., 46.)) };
        self.world.map(g, cx, cy, sc, mx, mz, 140);
        let at = |x: f32, z: f32| ((cx + (x - mx) * sc) as i32, (cy - (z - mz) * sc) as i32);
        let ink = rgb(0x241c40); let white = rgb(0xfffaf0); let gold = rgb(0xffd878); let blink = self.t * 1.6 - floor(self.t * 1.6) < 0.65;
        if all { self.map_small(g, &at, blink); } else {
        let (x, y) = at(TOWER.x, TOWER.z); if !put(g, x, y - 2, if self.lit { Icon::LIT } else { Icon::TOWER }, PLAIN) { g.rect(x - 3, y - 6, 7, 9, ink); g.rect(x - 2, y - 2, 5, 4, rgb(0xd8cdb8)); g.rect(x - 1, y - 5, 3, 3, if self.lit { rgb(0xffe07a) } else { rgb(0x77708a) }); }
        let (x, y) = at(NEST.x, NEST.z); if !put(g, x, y, Icon::NEST, PLAIN) { g.rect(x - 3, y - 2, 7, 5, ink); g.rect(x - 2, y - 1, 5, 3, rgb(0xb08a58)); }
        let (x, y) = at(HILL.x, HILL.z); if !put(g, x, y - 1, Icon::KITE, PLAIN) { g.rect(x - 1, y - 3, 3, 3, rgb(0xc0564a)); g.rect(x, y, 1, 3, rgb(0xd8c08a)); }
        let (x, y) = at(KEEPER.x, KEEPER.z); if !put(g, x, y, Icon::LANTERN, PLAIN) { g.rect(x - 2, y - 2, 4, 4, ink); g.rect(x - 1, y - 1, 2, 2, rgb(0xf0c040)); }
        let (x, y) = at(self.steed.x, self.steed.z); if !put(g, x, y, Icon::HORSE, PLAIN) { g.rect(x - 2, y - 2, 4, 4, ink); g.rect(x - 1, y - 1, 2, 2, rgb(0x9cc4e8)); }
        for i in 0..5 {
            let (x, y) = at(STONES[i].x, STONES[i].z);
            if put(g, x, y, if self.learned >> i & 1 == 1 { Icon::STONE } else { Icon::WHICH }, if self.learned >> i & 1 == 1 || blink { PLAIN } else { FAINT }) {}
            else if self.learned >> i & 1 == 1 { g.rect(x - 2, y - 3, 5, 7, ink); g.rect(x - 1, y - 2, 3, 5, SONG_COL[i]); }
            else { g.rect(x - 4, y - 5, 9, 11, ink); g.text_raw("?", x - 2, y - 3, 1, if blink { white } else { rgb(0x9a8fc0) }); }
        }
        // Search ring for the next curio.
        if self.hunting && self.curios < 8 { let (rx, rz) = finds::ring(self.curios as usize); let (x, y) = (cx + (rx - mx) * sc, cy - (rz - mz) * sc); for i in 0..14 { let a = i as f32 * TAU / 14. + self.t * 0.4; g.rect((x + 9. * cos(a)) as i32, (y + 9. * sin(a)) as i32, 2, 2, rgb(0xff9a4a)); } }
        for (c, _) in BUSHES.iter().zip(&self.fruit).filter(|q| *q.1 >= 1.) { let (x, y) = at(c.x, c.z); if x < 132 { tutor::berries(g, x - 3, y - 4); } }
        for h in &HOUSES { let (x, y) = at(h.at.x, h.at.z); if put(g, x, y, Icon::HOUSE, PLAIN) { continue; } g.rect(x - 4, y - 1, 9, 6, ink); g.rect(x - 3, y, 7, 4, h.wall); for i in 0..4 { g.rect(x - 4 + i, y - 1 - i, 9 - 2 * i, 1, h.roof); } }
        // Signs that ask for bells, or what has been built there, and the rocket box.
        for (k, s) in SITES.iter().enumerate() { let c = if self.built(k) { [rgb(0x8fd8f4), rgb(0xffe27a), rgb(0xe8806a)][k] } else if blink { gold } else { white }; let p = if self.built(k) { s.at } else { s.sign }; let (x, y) = at(p.x, p.z); if put(g, x, y, if self.built(k) { Icon::SPARKLE } else { Icon::SIGN }, if self.built(k) || blink { PLAIN } else { FAINT }) { continue; } g.rect(x - 3, y - 3, 6, 6, ink); g.rect(x - 1, y - 2, 2, 4, c); g.rect(x - 2, y - 1, 4, 2, c); }
        let (x, y) = at(ROCKETS.x, ROCKETS.z); if !put(g, x, y, Icon::ROCKET, PLAIN) { g.rect(x - 2, y - 3, 4, 6, ink); g.rect(x - 1, y - 2, 2, 4, rgb(0xff8fb4)); }
        for (k, f) in FOLK.iter().enumerate() { let (x, y) = at(f.x, f.z); if put(g, x, y, Icon::PERSON, PLAIN) { continue; } g.rect(x - 2, y - 2, 4, 4, ink); g.rect(x - 1, y - 1, 2, 2, [rgb(0x8fe0a0), rgb(0xc0a0f0), rgb(0xf0a060)][k]); }
        if self.gift == 0 { let c = GIFTS[self.week()]; let (x, y) = at(c.x, c.z); if !put(g, x, y, Icon::GIFT, PLAIN) { g.rect(x - 3, y - 4, 7, 9, ink); g.text_raw("!", x - 2, y - 3, 1, rgb(0xd0a0ff)); } }
        if self.quest < 6 && self.qs == 3 { let c = self.chest_at(self.quest as usize); let (x, y) = at(c.x, c.z); if put(g, x, y, Icon::CROSS, if blink { PLAIN } else { FAINT }) { } else { g.rect(x - 4, y - 5, 9, 11, ink); } if !MONO { g.text_raw("X", x - 2, y - 3, 1, if blink { rgb(0xff6a5a) } else { gold }); } }
        // Moonseeds show themselves once every song is known.
        if self.learned == 31 { for k in 0..7 { if self.seeds >> k & 1 == 0 && (self.t * 2. + k as f32 * 0.9) % 2. < 1.3 { let (x, y) = at(SEEDS[k].x, SEEDS[k].z); if !put(g, x, y, Icon::DROP, PLAIN) { g.dot2d(x - 3, y - 3, rgb(0xfff2b8)); } } } }
        }
        for q in PLACES { (q.mark)(self, g, &at, all); }
        // A ring around the place to go next.
        if let Some(to) = self.guide().0 { let (x, y) = at(to.x, to.z); let r = if all { 4.5 } else { 8. } + sin(self.t * 5.); for i in 0..10 { let a = i as f32 * TAU / 10. - self.t * 0.8; let (x, y) = (x + (r * cos(a)) as i32, y + (r * sin(a)) as i32); if x < 138 { g.rect(x, y, if all { 1 } else { 2 }, if all { 1 } else { 2 }, rgb(0xffe27a)); } } }
        if all { let here = region_at(me.x, me.z); for (k, r) in REGIONS.iter().enumerate().skip(1) {
            // The names keep clear of the marks: where each goes, from the middle of its region.
            let (dx, dy) = [(0, 0), (0, -11), (-8, 0), (4, -2), (0, 3), (3, 0), (3, 3), (-6, 1)][k]; let n = r.name.len() as i32 * 6; let (x, y) = at(r.at.x, r.at.z); let (x, y) = ((x + dx - n / 2).clamp(1, 139 - n), (y + dy - 4).clamp(1, 126));
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] { g.text_soft(r.name, x + dx, y + dy, 1, rgb(0x120e28), 0.5); } g.text_raw(r.name, x, y, 1, if here == Some(k) { rgb(0xffffff) } else { rgb(r.ink) });
        } }
        // You are here.
        let (px, py) = (clamp(cx + (me.x - mx) * sc, 6., 134.), clamp(cy - (me.z - mz) * sc, 6., 129.)); let (f, h) = (sin(self.yaw), cos(self.yaw));
        for (k, c) in [(1.45, ink), (1.0, rgb(0xffffff))] {
            let v = |a: f32, b: f32| Sv { x: (px + (f * a + h * b) * k * if all { 0.75 } else { 1. }) * SF, y: (py - (h * a - f * b) * k * if all { 0.75 } else { 1. }) * SF + crate::gfx::TOP, w: 65000., c, u: 0, v: 0 };
            g.tri::<OPAQUE>(v(6., 0.), v(-4., 4.), v(-4., -4.), false);
        }
        g.panel(141, 4, 96, 127); { let (s, c) = match region_at(me.x, me.z) { Some(k) => (REGIONS[k].name, rgb(REGIONS[k].ink)), None => ("The meadows", gold) }; g.text(s, 189 - s.len() as i32 * 3, 9, 1, c); }
        g.text("Next:", 147, 23, 1, rgb(0xa8a4c8));
        // Wrap the goal to the narrow column.
        let (mut x, mut y) = (0, 34); for w in self.guide().1.split(' ') { let n = w.len() as i32; if x > 0 && x + n > 14 { x = 0; y += 10; } g.text(w, 147 + x * 6, y, 1, white); x += n + 1; }
        let count = |g: &mut Gfx, y: i32, s: &str, n: u32, of: u8, c: V3| { let b = [b'0' + n as u8, b'/', b'0' + of]; g.text(s, 147, y, 1, c); g.text(core::str::from_utf8(&b).unwrap_or(""), 213, y, 1, c); };
        if self.stage < 3 { g.text("growing", 147, 81, 1, rgb(0xff9fc4)); g.rect(192, 82, 40, 5, rgb(0x2a2248)); g.rect(193, 83, (38. * self.growing()) as i32, 3, rgb(0xff9fc4)); }
        count(g, 92, "songs", self.learned.count_ones(), 5, rgb(0x9fd68a)); count(g, 103, "moonseeds", self.seeds.count_ones(), 7, gold);
        g.text(if all { "TAB: close up" } else { "TAB: songs" }, 147, if crate::gfx::MONO { 118 } else { 112 }, 1, rgb(0xa8a4c8)); if !crate::gfx::MONO { g.text("K: save", 147, 121, 1, rgb(0xa8a4c8)); }
    }
    /// The old isle is small on the map of the whole land, so there every mark is a few bright pixels.
    #[inline(never)]
    fn map_small(&self, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), blink: bool) {
        let ink = rgb(0x241c40); let pin = |g: &mut Gfx, p: V3, w: i32, h: i32, c: V3| { let (x, y) = at(p.x, p.z); if x < 137 { g.rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, ink); g.rect(x - w / 2, y - h / 2, w, h, c); } };
        if MONO { let mut set = |p: V3, i: Icon, how: u32| { let (x, y) = at(p.x, p.z); put(g, x, y, i, how); }; for h in &HOUSES { set(h.at, Icon::HOUSE, PLAIN); } set(TOWER, if self.lit { Icon::LIT } else { Icon::TOWER }, PLAIN); set(self.steed, Icon::HORSE, PLAIN); for i in 0..5 { if self.learned >> i & 1 == 0 { set(STONES[i], Icon::DROP, if blink { PLAIN } else { FAINT }); } } if self.gift == 0 { set(GIFTS[self.week()], Icon::GIFT, PLAIN); } if self.quest < 6 && self.qs == 3 { set(self.chest_at(self.quest as usize), Icon::CROSS, if blink { PLAIN } else { FAINT }); } }
        else {
        for h in &HOUSES { pin(g, h.at, 3, 2, h.roof * 1.15); } pin(g, NEST, 2, 2, rgb(0xb08a58)); pin(g, HILL, 1, 2, rgb(0xe0705a)); pin(g, TOWER, 2, 4, if self.lit { rgb(0xffe07a) } else { rgb(0xd8cdb8) });
        for i in 0..5 { let on = self.learned >> i & 1 == 1; if on || blink { pin(g, STONES[i], 1, 2, if on { SONG_COL[i] } else { rgb(0xffffff) }); } }
        for (c, _) in BUSHES.iter().zip(&self.fruit).filter(|q| *q.1 >= 1.) { let (x, y) = at(c.x, c.z); g.rect(x, y, 2, 2, rgb(0xff4a50)); }
        if self.berry_time() { let b = self.ripe(); let (x, y) = at(b.x, b.z); tutor::berries(g, x - 3, y - 7); }
        for (k, f) in FOLK.iter().enumerate() { let (x, y) = at(f.x, f.z); g.rect(x, y, 1, 1, [rgb(0x8fe0a0), rgb(0xc0a0f0), rgb(0xf0a060)][k]); } { let (x, y) = at(KEEPER.x, KEEPER.z); g.rect(x, y, 1, 1, rgb(0xf0c040)); }
        }
        if self.hunting && self.curios < 8 { let (rx, rz) = finds::ring(self.curios as usize); let (x, y) = at(rx, rz); for i in 0..10 { let a = i as f32 * TAU / 10. + self.t * 0.4; g.rect(x + (4.4 * cos(a)) as i32, y + (4.4 * sin(a)) as i32, 1, 1, rgb(0xff9a4a)); } }
        if !MONO && self.gift == 0 { pin(g, GIFTS[self.week()], 2, 2, rgb(0xd0a0ff)); }
        if !MONO && self.quest < 6 && self.qs == 3 { pin(g, self.chest_at(self.quest as usize), 3, 3, if blink { rgb(0xff6a5a) } else { rgb(0xffd878) }); }
        if self.learned == 31 { for k in 0..7 { if self.seeds >> k & 1 == 0 && (self.t * 2. + k as f32 * 0.9) % 2. < 1.3 { let (x, y) = at(SEEDS[k].x, SEEDS[k].z); g.rect(x - 1, y, 3, 1, rgb(0xfff2b8)); g.rect(x, y - 1, 1, 3, rgb(0xfff2b8)); } } }
        if !MONO { pin(g, self.steed, 2, 2, rgb(0x9cc4e8)); }
    }
    /// Special coins, the current mission and this week's surprise.
    fn missions(&self, g: &mut Gfx) {
        let dim = rgb(0x8884a8); let gold = rgb(0xffd878); let white = rgb(0xfffaf0); let ink = rgb(0x3a3258);
        g.panel(6, 13, 228, 120); g.text_c("SPECIAL COINS", 17, 1, gold); save_hint(g, 17);
        for (k, c) in COINS.iter().enumerate() {
            let x = 20 + k as i32 * 36; let has = k < self.quest as usize; if put(g, x + 10, 40, EMBLEM[k], if has { COIN } else { GAP }) { continue; } let (a, b) = if has { (gold, c.2) } else { (ink, rgb(0x2a2444)) };
            g.rect(x + 4, 30, 12, 20, a); g.rect(x, 34, 20, 12, a); g.rect(x + 2, 32, 16, 16, a); g.rect(x + 7, 35, 6, 10, b); g.rect(x + 5, 37, 10, 6, b); if has { g.rect(x + 8, 36, 2, 3, white); }
        }
        g.text("Mission:", 14, 60, 1, gold);
        let (a, b) = if self.quest >= 6 { ("You found all six coins!", "Every gem is yours") } else { let (from, _, ask, clue) = QUESTS[self.quest as usize]; match self.qs { 0 => (FIND_THEM[from as usize], "look for the gold star"), 1 => (ask, ""), 2 => ("Go back to ", ["Miss Fern", "Mr Moss", "Pip"][from as usize]), _ => (clue, "X marks it on your map") } };
        g.text(a, 14, 71, 1, white); g.text(b, 14, 82, 1, dim);
        g.text("This week's surprise:", 14, 98, 1, rgb(0xd0a0ff));
        g.text(match (self.gift, self.week()) { (0, _) => "find the ! on your map", (_, 0) => "magic vine: hold Z to climb it", (1, 1) => "the egg is nearly ready...", (_, 1) => "your tiny friend is with you", _ => "holes: hop in and see!" }, 14, 109, 1, white);
        self.wish_line(g, 14, 120);
    }
    /// Curios, sparks and the current favour.
    fn shelf(&self, g: &mut Gfx) {
        let dim = rgb(0x8884a8); let gold = rgb(0xffd878); let white = rgb(0xfffaf0);
        g.panel(6, 13, 228, 120); g.text_c("TREASURES", 16, 1, gold); save_hint(g, 16);
        for (k, c) in CURIOS.iter().enumerate() {
            let (x, y) = (12 + (k as i32 / 4) * 110, 28 + (k as i32 % 4) * 13);
            if k < self.curios as usize && put(g, x + 4, y + 4, FOUND[k], PLAIN) { g.text(c.1, x + 14, y + 1, 1, white); }
            else if k < self.curios as usize { g.rect(x, y, 9, 9, c.2 * 0.5); g.rect(x + 1, y + 1, 7, 7, c.2); g.rect(x + 3, y + 2, 3, 4, c.3); g.text(c.1, x + 14, y + 1, 1, white); }
            else { g.rect(x, y, 9, 9, rgb(0x3a3258)); g.text(if k == self.curios as usize && self.hunting { "on your map" } else { "? ? ?" }, x + 14, y + 1, 1, dim); }
        }
        let n = self.sparks.count_ones() as u8; let b = [b'0' + n / 10, b'0' + n % 10]; g.text("Lost sparks:", 12, 83, 1, gold); g.text(core::str::from_utf8(&b[(n < 10) as usize..]).unwrap_or(""), 90, 83, 1, white); g.text("of 20", 108, 83, 1, dim);
        // One clue at a time, for a spark that is still out there.
        if let Some(k) = (0..4).map(|i| (i + (self.t * 0.25) as usize) % 4).find(|h| (0..5).any(|j| self.sparks >> (j * 4 + h) & 1 == 0)) { g.text("One ", 12, 94, 1, dim); g.text(HABITS[k], 36, 94, 1, rgb(0xffc070)); }
        g.text("Keeper's favour:", 12, 108, 1, gold);
        g.text(if !self.hunting { "go and say hello to the Keeper" } else if self.done { "done! go and tell the Keeper" } else { FAVOURS.get(self.favour as usize).copied().unwrap_or("all done. Thank you!") }, 12, 119, 1, white);
    }
    fn songbook(&self, g: &mut Gfx) {
        g.panel(6, 13, 228, 120); g.text_c("SONGBOOK", 16, 1, rgb(0xffd878)); save_hint(g, 16);
        for s in 0..5 {
            let y = 27 + s as i32 * 21;
            if self.learned >> s & 1 == 1 {
                g.text(SONG_NAMES[s], 13, y, 1, SONG_COL[s]);
                staff(g, 120, y, 106, 2);
                for k in 0..6 { score_note(g, 134 + k as i32 * 15, y, 2, SONGS[s][k] as usize, 1.); }
                // The help line only has room for its first words, so keep it short.
                g.text(SONG_HELP[s], 13, y + 9, 1, rgb(0xa8a4c8));
            } else { g.text("? ? ?", 13, y, 1, rgb(0x8884a8)); g.text("find a humming stone", 13, y + 9, 1, rgb(0x6c688c)); }
        }
    }
}
/// The save key, in the top corner of each TAB page. The Playdate has no such key and saves by itself.
pub(crate) fn save_hint(g: &mut Gfx, y: i32) { if !crate::gfx::MONO { g.text("K: save", 187, y, 1, rgb(0xa8a4c8)); } }
/// Five staff lines `gap` pixels apart, with a small clef curled around the G line.
fn staff(g: &mut Gfx, x: i32, y: i32, w: i32, gap: i32) {
    #[cfg(feature = "mono")] if MONO { return crate::mono::staff(x, y, w, gap > 3); }
    let ink = rgb(0xb9b2cf);
    for k in 0..5 { g.rect(x, y + k * gap, w, 1, ink * 0.7); }
    if gap < 4 { g.rect(x + 4, y - 1, 1, 4 * gap + 3, ink); g.rect(x + 2, y + 2 * gap, 5, 1, ink); g.rect(x + 2, y + 2 * gap, 1, gap + 1, ink); g.rect(x + 2, y + 3 * gap + 1, 5, 1, ink); return; }
    const CLEF: [u16; 28] = [0x030, 0x048, 0x048, 0x048, 0x048, 0x050, 0x060, 0x040, 0x0c0, 0x140, 0x240, 0x220, 0x420, 0x4f0, 0x528, 0x524, 0x524, 0x514, 0x214, 0x118, 0x0f0, 0x010, 0x010, 0x008, 0x188, 0x188, 0x088, 0x070];
    for (j, r) in CLEF.iter().enumerate() { for i in 0..11 { if r >> (10 - i) & 1 == 1 { g.rect(x + 4 + i, y - 4 + j as i32, 1, 1, ink); } } }
}
/// One note on the staff with its key letter beneath; `b` is how brightly it is lit.
fn score_note(g: &mut Gfx, x: i32, y: i32, gap: i32, n: usize, b: f32) {
    let hollow = MONO && b < 0.7; let c = if hollow { rgb(0xffffff) } else { rgb(0x3a3258).lerp(NOTE_COL[TONE[n]], clamp(b, 0., 1.)) }; let cy = y + 4 * gap - STEP[n] * gap / 2;
    let k = [KEYS[n]]; let k = core::str::from_utf8(&k).unwrap_or("");
    #[cfg(feature = "mono")] if MONO { crate::mono::head(x, y, STEP[n], gap > 3, b > 0.4); if gap < 4 { g.text_raw(k, x, y + 4 * gap + 3, 1, rgb(0xffffff)); } else { g.text(k, x + 2, y + 4 * gap + 9, 1, rgb(0xffffff)); } return; }
    if gap < 4 { g.rect(x + 1, cy - 1, 3, 3, c); g.rect(x, cy, 5, 1, c); g.text_raw(k, x, y + 4 * gap + 3, 1, c); return; }
    g.rect(x + 2, cy - 2, 5, 5, c); g.rect(x + 1, cy - 1, 7, 3, c); g.rect(x + 3, cy - 1, 2, 1, c.lerp(rgb(0xffffff), 0.6 * b));
    // In black and white a note still to come is hollow.
    if hollow { g.rect(x + 3, cy - 1, 3, 3, rgb(0)); }
    // Stems point down once a note reaches the middle line.
    if STEP[n] < 4 { g.rect(x + 7, cy - 13, 1, 13, c); } else { g.rect(x + 1, cy, 1, 13, c); }
    g.text(k, x + 2, y + 4 * gap + 9, 1, c.lerp(rgb(0xffffff), 0.35 * b));
}
fn icon(g: &mut Gfx, x: i32, y: i32, k: usize, c: V3) {
    const I: [[u8; 7]; 3] = [[0x08, 0x36, 0x7f, 0x7f, 0x3e, 0x3e, 0x1c], [0x36, 0x7f, 0x7f, 0x7f, 0x3e, 0x1c, 0x08], [0x1c, 0x0e, 0x07, 0x07, 0x47, 0x7e, 0x3c]];
    for (pass, d) in [(0, 1), (1, 0)] { for (j, r) in I[k].iter().enumerate() { for i in 0..7 { if r >> i & 1 == 1 { g.rect(x + i + d, y + j as i32 + d, 1, 1, if pass == 0 { rgb(0x181230) } else { c }); } } } }
}
impl<'a> Gfx<'a> { fn dot2d(&mut self, x: i32, y: i32, c: V3) { self.rect(x + 2, y, 2, 6, c); self.rect(x, y + 2, 6, 2, c); self.rect(x + 1, y + 1, 4, 4, c); } }
/// The Playdate's films of anyone who stands about: eight poses back and forth between two blinks, `k` being whose blinks they are, and eight for waving, one wave long.
#[cfg(feature = "mono")]
pub(crate) fn folk(g: &mut Gfx, id: u32, close: bool, state: u32, k: f32, t: f32, m: &M, draw: &mut dyn FnMut(&mut Gfx, f32)) {
    use crate::reel::*; let mid = (0.5175 - k * 0.37) * (1. / 0.27); let shut = crate::sculpt::blink(t, k) < 0.5 && beady(id);
    let (n, at) = if close { let u = t * (8. / TAU); let n = ((u - floor(u)) * 8.) as u32; (n + 9, mid + n as f32 * (TAU / 64.)) } else { let (n, u) = to_and_fro(t, 6.8, 8); (n, mid + u) };
    play(g, id, state << 1 | close as u32, &Way { pose: n, shut, ..STILL }, m, &mut |g| draw(g, at));
}
