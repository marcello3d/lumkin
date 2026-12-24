//! The tireless player, for tests only: plays the whole story by real key presses. It either follows the gold arrow and the words on the
//! screen like a child would, or does any odd thing at any time first. It notes every line and every dead end. Used by the simulator's `story` and `keep`.
extern crate std;
use super::*;
use std::{boxed::Box, format, println, string::{String, ToString}, sync::OnceLock, vec, vec::Vec};

const DT: f32 = 1. / 30.;
const M: usize = 144;
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
fn cell(p: V3) -> usize { let f = |v: f32| clamp(v + 72., 0., 143.9) as usize; f(p.z) * M + f(p.x) }
fn mid(c: usize) -> V3 { v3((c % M) as f32 - 71.5, 0., (c / M) as f32 - 71.5) }
fn out(k: usize) -> V3 { (path::GATE[k] - REGIONS[k].at).norm() }
/// What the ground is like, once for all games: 0 none, 1 free, 2 water, 3 something in the way.
fn chart(g: &Game) -> &'static [u8] {
    static MAP: OnceLock<Vec<u8>> = OnceLock::new();
    MAP.get_or_init(|| (0..M * M).map(|c| { let p = mid(c); let y = g.world.ground(p.x, p.z); let Some(y) = y else { return 0 }; let mut q = v3(p.x, y, p.z); g.world.collide(&mut q); if flat(q, p) > 0.3 { 3 } else if wet(p.x, p.z, 0.) { 2 } else { 1 } }).collect())
}

pub struct Player {
    pub g: Box<Game>, rng: Rng, pub say_all: bool, pub reload: bool, /// Switches the game off and on at any moment at all, on average once in so many steps (0: never).
    pub power: u32, /// Steps of the story that have happened, as in `story/story.json`, and in what order.
    pub steps: u32, pub order: Vec<&'static str>, busy: bool, odd: bool, cut_nap: bool, fresh: bool, /// Called a moment after a line comes up for the first time, to take a picture.
    pub eye: Option<fn(&mut Game, &str, u32)>, snap: u32, news: bool, pub trouble: Vec<String>, pub cut: Vec<String>, pub frames: u32, pub helped: u32,
    line: String, boxed: String, heard: std::collections::BTreeSet<&'static str>, line_t: f32, shown: f32, arrow: &'static str, seen: std::collections::BTreeSet<String>, before: u32,
    /// Bells earned so far, noted every ten minutes of play.
    pub earned: Vec<u16>, pub got: u16,
    /// Spends every bell on hats, toys and signs as soon as there are any: the story must not mind.
    pub spender: bool, /// Plays with the Playdate's buttons only: every key it wants is pressed as those allow.
    #[cfg(feature = "mono")] pub pads: Option<crate::pad::Pad>, #[cfg(feature = "mono")] down: (bool, u32), /// Everything that happened, as one number: two builds that play alike have the same.
    pub trace: u64,
    make: fn(u32, Option<&[u8; SAVE_LEN]>) -> Box<Game>,
}
impl Game {
    /// Which steps of `story/story.json` have happened, as bits in the order of that file.
    pub fn steps(&self) -> u32 {
        let sung = |k: u32| self.learned >> k & 1 == 1; let mut b = 0; for (k, (name, ..)) in crate::story::STEPS.iter().enumerate() { let yes = match *name {
            "hatch" => self.stage >= 1, "keeper" => self.hunting, "coin" => self.quest > 0, "lull" => sung(2), "feather" => sung(3), "tunes" => sung(0) && sung(1), "call" => sung(4), "wings" => self.stage >= 2, "cocoon" => self.stage == 3, "seeds" => self.seeds == 127, "lamp" => self.lit,
            "soft" => self.can(SOFT), "gale" => self.can(GALE), "sun" => self.can(SUN), "climb" => self.can(CLIMB), "tried" => self.can(TRIED), "coat" => self.can(COAT), "boom" => self.can(BOOM), "glide" => self.can(GLIDE), "fly" => self.can(FLY), "hum" => self.can(HUM), "end" => self.can(ENDED),
            "crag" => !self.closed(CRAG), "thistle" => self.done(THISTLE), "glass" => self.done(GLASS), "wood" => self.done(WOOD), "dunes" => self.done(DUNES), "fen" => self.done(FEN), "shard" => self.done(SHARD), _ => panic!("story.json has a step that the game does not know: {name}") }; b |= (yes as u32) << k; } b
    }
    fn trace(&mut self, h: u64) -> u64 {
        let mut b = [0i16; 533]; self.audio(&mut b); let mut h = h; let mut f = |x: u32| h = (h ^ x as u64).wrapping_mul(0x100_0000_01b3).rotate_left(5); for w in b.chunks(2) { f(w[0] as u16 as u32 | (*w.last().unwrap_or(&0) as u32) << 16); }
        for v in [self.pos, self.vel, self.cam, self.cam_look, self.steed, self.pal, self.safe] { for x in [v.x, v.y, v.z] { f(x.to_bits()); } } for x in [self.yaw, self.cam_yaw, self.day, self.glow, self.joy, self.tummy, self.energy, self.walk, self.steed_yaw, self.warmth, self.happy, self.msg_t, self.fade] { f(x.to_bits()); }
        for p in &self.parts { f(p.p.x.to_bits() ^ p.life.to_bits().rotate_left(9)); } f(self.rng.0); f(self.stage as u32 | (self.bells as u32) << 8 | (self.page as u32) << 16 | (self.room as u32) << 24); h } }
impl Player {
    pub fn new(seed: u32, make: fn(u32, Option<&[u8; SAVE_LEN]>) -> Box<Game>) -> Player { Player { g: make(seed, None), rng: Rng(seed.wrapping_mul(7919) | 1), say_all: false, reload: false, steps: 0, order: vec![], power: 0, busy: false, odd: false, cut_nap: false, fresh: true, eye: None, snap: 0, news: false, trouble: vec![], cut: vec![], frames: 0, helped: 0, line: String::new(), boxed: String::new(), heard: Default::default(), line_t: 0., shown: 0., arrow: "", seen: Default::default(), before: 0, earned: vec![], got: 0, spender: false, #[cfg(feature = "mono")] pads: None, #[cfg(feature = "mono")] down: (false, 0), trace: 0, make } }
    #[cfg(not(feature = "mono"))] fn feed(&mut self, i: &Input) { self.g.update(DT, i); }
    #[cfg(feature = "mono")] fn feed(&mut self, i: &Input) {
        use crate::pad::*; if self.pads.is_none() || i.ch != 0 { self.g.update(DT, i); return; }
        let mut frame = |g: &mut Game, held: u32, crank: f32, extra: u32| { let o = self.pads.as_mut().unwrap().read(g, DT, crank, held, extra); g.update(DT, &o); }; let g = &mut *self.g;
        let on = |b: bool, k: u32| if b { k } else { 0 }; let walk = on(i.x > 0.4, RIGHT) | on(i.x < -0.4, LEFT) | on(i.y > 0.4, UP) | on(i.y < -0.4, DOWN); let mut held = walk | on(i.jump, A);
        let press = i.action || i.back; let fresh = press && !self.down.0; self.down.0 = press;
        // Nobody can hum and walk at once: first the one, for half a second and a bit, then the other.
        if i.notes & 31 != 0 { self.down.1 += 1; if walk == 0 || self.down.1 % 90 < 18 { held = B | [DOWN, LEFT, UP, RIGHT, A][(i.notes & 31).trailing_zeros() as usize]; } } else { self.down.1 = 0; }
        if fresh && i.notes == 0 { if g.at_crank() { for _ in 0..8 { frame(g, 0, 40., 0); } return; } if !g.holds_b() { frame(g, B, 0., 0); held &= !B; } else { held |= B; } } else if press && i.notes == 0 { held |= B; }
        frame(g, held, i.cam * 57.3 * DT * 2.2, i.menu as u32);
    }
    pub fn lines(&self) -> impl Iterator<Item = &String> { self.seen.iter() }
    pub fn minutes(&self) -> f32 { self.frames as f32 / 1800. }
    fn note(&mut self, s: String) { if self.say_all { println!("{:6.1}  {s}", self.minutes()); } }
    fn bad(&mut self, s: String) { if self.trouble.iter().any(|t| t.starts_with(&s)) { return; } let s = format!("{s}  [{}]", self.state()); if self.say_all { println!("  !!!!  {s}"); } if self.trouble.len() < 40 { self.trouble.push(s); } }
    pub fn state(&self) -> String { let g = &self.g; format!("can {:03x} open {:02x} done {:02x} stage {} songs {:02x} coins {}.{} seeds {} lit {} at {:.1},{:.1},{:.1} room {} mount {} act {:?} near {:?} arrow '{}'", g.path.can, g.path.open, (1..LANDS).fold(0u8, |a, k| a | (g.done(k) as u8) << k), g.stage, g.learned, g.quest, g.qs, g.seeds.count_ones(), g.lit, g.pos.x, g.pos.y, g.pos.z, g.room, g.mount, g.act, g.near(), g.guide().1) }
    /// One step of play, and a look at the screen.
    pub fn tick(&mut self, i: Input) {
        let had = self.g.bells; self.feed(&i); self.frames += 1; self.trace = self.g.trace(self.trace); self.got += self.g.bells.saturating_sub(had) as u16; if self.frames % 18000 == 0 { self.earned.push(self.got); } let g = &self.g;
        if !g.healthy() { self.bad("bad numbers".to_string()); return; }
        // The rules that must hold at every moment, for a pet that began with this story.
        let new = self.fresh; let broken = if new && g.stage == 3 && !g.can(TRIED) { "grown up without a cocoon" } else if new && g.lit && !(g.stage == 3 && g.can(TRIED | FLY)) { "the lamp burns too early" } else if g.lamp_ready() && new && !g.can(TRIED) { "the lamp is ready without a cocoon" } else if g.can(FLY) && g.stage < 3 { "flies on little wings" } else if g.stage == 2 && new && !g.done(THISTLE) { "wings before Thistledown" } else if new && g.can(ENDED) && g.lights() < 7 { "the end came too soon" } else { "" };
        if !broken.is_empty() { self.bad(broken.to_string()); }
        if new { let now = self.g.steps(); let mut late = vec![]; for (k, (name, needs, either)) in crate::story::STEPS.iter().enumerate() { if (now & !self.steps) >> k & 1 == 1 { self.order.push(*name); if *either != 0 && now & either == 0 { late.push(format!("story.json is wrong: {name} happened without any of what opens it")); } for (n, (what, ..)) in crate::story::STEPS.iter().enumerate() { if needs & !now & 1 << n != 0 { late.push(format!("story.json is wrong: {name} happened before {what}")); } } } } self.steps |= now; for l in late { self.bad(l); } } let g = &self.g;
        let line = if g.msg_t > 0. { core::str::from_utf8(&g.msg[..g.msg_n]).unwrap_or("?").to_string() } else { String::new() };
        let t = g.msg_t;
        if line != self.line || t > self.line_t + 0.5 {
            if !self.line.is_empty() && self.shown < 1.5 && self.line_t > 0.3 && self.line != line { let c = format!("'{}' cut short after {:.1} s by '{line}'", self.line, self.shown); self.cut.push(c); }
            self.line = line.clone(); self.shown = 0.; if !line.is_empty() { let s = format!("\"{line}\""); self.note(s); self.news = self.seen.insert(line); }
        }
        if self.power > 0 && !self.busy && self.rng.next() % self.power == 0 { self.busy = true; self.again(); self.busy = false; return; }
        // The box: every text once, as it comes up.
        let said = self.g.box_says().map(|b| format!("{}: {}", b.0, b.1)).unwrap_or_default(); if said != self.boxed { self.boxed = said.clone(); if !said.is_empty() { self.note(format!("[{said}]")); if self.seen.insert(said.clone()) { self.snap += 1; if let Some(f) = self.eye { f(&mut self.g, &said, self.snap); } } } }
        self.shown += DT; if self.news && self.shown > 0.4 { self.news = false; self.snap += 1; if let Some(f) = self.eye { let l = self.line.clone(); f(&mut self.g, &l, self.snap); } }
        self.line_t = t; let a = self.g.guide().1; if a != self.arrow { self.arrow = a; self.arrow_true(); self.seen.insert(format!("-> {a}")); let s = format!("     -> {a}"); self.note(s); }
        let h = self.g.hint_line(self.g.near()); if !h.is_empty() && !self.seen.contains(&format!("({h})")) { self.seen.insert(format!("({h})")); let s = format!("          ({h})"); self.note(s); }
    }
    pub fn rest(&mut self, secs: f32) { for _ in 0..(secs * 30.) as u32 { self.tick(Input::default()); } }
    /// Reads what somebody says to the end, at a quick reader's pace, and hurries through what it has read before.
    fn listen(&mut self) { for _ in 0..40 { let Some((_, s, _)) = self.g.box_says() else { return }; if self.g.page > 0 { return; } let new = self.heard.insert(s); self.rest(if new { 0.4 + s.len() as f32 * 0.05 } else { 0.15 }); if self.g.talking() { self.tick(Input { action: true, ..Default::default() }); self.tick(Input::default()); } } }
    /// Presses E. If the words on the screen promise something, something has to happen.
    fn e(&mut self) {
        self.listen();
        if self.g.prev.action { self.tick(Input::default()); }
        let h = self.hint(); let see = |g: &Game| ((g.act_code(), g.bells), g.room, g.mount, g.msg_t > 3.2 || g.talking(), g.path.nut, g.fun.run, g.page, g.happy > 1.2, g.evolve > 0.); let was = see(&self.g); let held = self.busy; self.busy = true; self.tick(Input { action: true, ..Default::default() }); let now = see(&self.g); self.busy = held;
        if h.starts_with("E: ") && !held && was == now && !now.3 && h != "E: hop in!" && !(h == "E: dig here!" && !self.g.grounded) { let s = format!("E does nothing though it says '{h}', whale {:.1} evolve {:.1} msg {}", self.g.whale_t, self.g.evolve, self.line); self.bad(s); } self.tick(Input::default());
    }
    /// Is the arrow honest? It never points into a land that is closed, nor at a place where nobody could stand.
    fn arrow_true(&mut self) {
        let (to, text) = self.g.guide(); let Some(c) = to else { return }; if self.g.fun.run > 0 || self.g.scene != Scene::Play { return; }
        for k in 1..LANDS { let d = flat(c, REGIONS[k].at); if self.g.closed(k) && d < REGIONS[k].r - 0.5 && flat(self.g.pos, REGIONS[k].at) > REGIONS[k].r + 2. && flat(c, self.g.steed) > 0.1 { let s = format!("arrow '{text}' points into {}, which is closed", REGIONS[k].name); self.bad(s); } }
        if self.g.world.ground(c.x, c.z).is_none() && !text.contains("moonseed") && !text.contains("tail") && !text.contains("bridge") { let s = format!("arrow '{text}' points at open sky {:.0},{:.0}", c.x, c.z); self.bad(s); }
    }
    /// Can everything that E is needed for right now be reached, whatever stands beside it? Tries places all round each thing.
    pub fn e_free(&mut self) {
        if self.g.room > 0 || self.g.act != Act::Free || self.g.mount || self.g.evolve > 0. || self.g.path.nut > 0 || self.g.fun.run > 0 { return; } let mut want: Vec<(String, V3, f32, Near)> = vec![]; let g = &self.g;
        for s in 0..5usize { if g.learned >> s & 1 == 0 && s < 4 { want.push((format!("stone {s}"), STONES[s], 2., Near::Stone(s as u8))); } } want.push(("the Keeper".into(), KEEPER, 1.8, Near::Keeper)); want.push(("Mr Moss".into(), FOLK[1], 1.9, Near::Folk(1))); want.push(("the nest".into(), NEST, 1.8, Near::Nest));
        if !g.gale_bun() { for k in 0..3 { want.push((format!("door {k}"), HOUSES[k].door(), 1., Near::House(k as u8))); } } if g.guide().1.contains("Gale") { want.push(("Gale".into(), g.steed, 1.6, Near::Steed)); } if g.quest < 6 && g.qs == 3 { want.push(("the chest".into(), g.chest_at(g.quest as usize), 1.4, Near::Chest(g.quest))); }
        if g.hunting && g.quest > 0 && g.curios < 8 { let ((x, z), ..) = CURIOS[g.curios as usize]; want.push(("the buried curio".into(), v3(x, 0., z), 1.6, Near::None)); }
        if g.closed(GLASS) { want.push(("the crank".into(), g.crank_at(), 1.6, Near::Crank)); } if g.closed(DUNES) && g.can(BOOM) { want.push(("a boom-nut".into(), path::NUTS, 1.5, Near::Nut)); } if g.cocoon_ready() { want.push(("the cocoon".into(), TOWER, 2.6, Near::Story(1))); } if g.may_end() && !g.can(ENDED) { want.push(("good night".into(), TOWER, 2.6, Near::Story(2))); }
        let (pos, ground, warm) = (g.pos, g.grounded, g.warmth); let mut bad = vec![];
        for (what, c, r, near) in want { let (mut free, mut good, mut other) = (0, 0, String::new()); for k in 0..48 { let a = k as f32 * TAU / 16.; let d = r * [0.95, 0.75, 0.5][k / 16]; let mut p = v3(c.x + d * cos(a), 0., c.z + d * sin(a)); let Some(y) = self.g.world.ground(p.x, p.z) else { continue }; p.y = y; let q = p; self.g.world.collide(&mut p); if flat(p, q) > 0.05 { continue; }
                // The warmth of a buried curio is worked out from the place, as the game does.
                self.g.pos = p; self.g.grounded = true; self.g.warmth = 0.; if self.g.hunting && self.g.quest > 0 && self.g.curios < 8 { let ((x, z), ..) = CURIOS[self.g.curios as usize]; self.g.warmth = clamp(1. - (flat(p, v3(x, 0., z)) - 0.6) / 6.5, 0., 1.); }
                free += 1; if self.g.near() == near { good += 1; } else { other = format!("{:?}", self.g.near()); } }
            if free > 0 && good * 6 < free { bad.push(format!("E hardly reaches {what}: {good} of {free} places round it, else {other}")); } }
        self.g.pos = pos; self.g.grounded = ground; self.g.warmth = warm; for b in bad { self.bad(b); }
    }
    /// Gale left right beside something that E is needed for: how long until she has stepped aside? The longest wait in seconds, and where.
    pub fn try_parked(make: fn(u32, Option<&[u8; SAVE_LEN]>) -> Box<Game>) -> (f32, String) {
        let mut worst = (0f32, String::new()); let spots: Vec<(String, V3)> = STONES[..4].iter().enumerate().map(|(k, s)| (format!("stone {k}"), *s)).chain(HOUSES.iter().enumerate().map(|(k, h)| (format!("door {k}"), h.door()))).chain([("the Keeper".to_string(), KEEPER), ("Mr Moss".to_string(), FOLK[1]), ("the nest".to_string(), NEST)]).collect();
        for (n, (what, c)) in spots.iter().enumerate() { for k in 0..12 { let a = k as f32 * TAU / 12.; let mut p = v3(c.x + 1.2 * cos(a), 0., c.z + 1.2 * sin(a)); let mut g = make(n as u32 * 31 + k + 1, None); g.setup(2, 15, 0, 0.3, c.x + 4., c.z + 4.); g.world.collide(&mut p); if g.world.ground(p.x, p.z).is_none() || wet(p.x, p.z, 0.2) { continue; } p.y = g.world.floor(p.x, p.z); g.steed = p; g.steed_to = p;
            let mut t = 0f32; while flat(g.steed, *c) < 2.4 && t < 60. { g.update(DT, &Input::default()); t += DT; } if t > worst.0 { worst = (t, format!("{what}, she stood at {:.1},{:.1}", p.x, p.z)); } } } worst
    }
    fn hint(&self) -> &'static str { self.g.hint_line(self.g.near()) }
    /// Waits until the pet has its paws free again.
    fn free(&mut self) { self.listen(); for f in 0..2400u32 { match self.g.act { /* Hums along, as the lamp and the Great Mope ask. */ Act::Lull if self.g.end_state().1 == 2 => self.tick(Input { notes: 2, ..Default::default() }), Act::Free if self.g.evolve <= 0. && self.g.lit_t <= 6. => return, Act::Learn(_) | Act::Shop | Act::Duel | Act::Swing => { self.tick(Input { back: f % 4 == 0, ..Default::default() }); } _ => self.tick(Input::default()) } } self.bad("never free again".to_string()); }
    /// Holds something down for a while.
    fn held(&mut self, i: Input, secs: f32) { for _ in 0..(secs * 30.) as u32 { self.tick(i); } self.tick(Input::default()); }

    // ---- walking ----
    /// A way over the land, round water, walls and the gap.
    fn route(&self, to: V3) -> Vec<V3> {
        let g = &self.g; let map = chart(g); let goal = cell(to); let from = cell(g.pos);
        let shut: Vec<usize> = (1..LANDS).filter(|k| g.closed(*k) && flat(to, REGIONS[*k].at) > REGIONS[*k].r + 0.5 && flat(g.pos, REGIONS[*k].at) > REGIONS[*k].r + 0.5).collect();
        let bridge = |p: V3| { let k = GLASS; let o = out(k); let d = p - path::GATE[k]; let (a, s) = (d.x * o.x + d.z * o.z, abs(d.x * o.z - d.z * o.x)); !g.closed(k) && s < 1.1 && a > -3. && a < path::MOAT + 2. };
        let cost = |c: usize| -> f32 { let p = mid(c); if bridge(p) { return 1.; }
            for k in &shut { if flat(p, REGIONS[*k].at) < REGIONS[*k].r + path::RIM + 1. { return 1e9; } }
            for k in [DUNES, SHARD] { if abs(flat(p, REGIONS[k].at) - REGIONS[k].r - path::RIM) < 1.1 && flat(p, path::GATE[k]) > 1.8 { return 60.; } }
            match map[c] { 0 => 1e9, 1 => 1., 2 => 2.5, _ => 12. } };
        let mut d = vec![1e9f32; M * M]; let mut by = vec![usize::MAX; M * M]; let mut q = std::collections::BinaryHeap::new(); d[from] = 0.; q.push((std::cmp::Reverse(0u32), from));
        while let Some((std::cmp::Reverse(k), c)) = q.pop() { if c == goal { break; } if k as f32 > d[c] * 64. + 1. { continue; } let (x, z) = ((c % M) as i32, (c / M) as i32);
            for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (a, b) = (x + i, z + j); if !(0..M as i32).contains(&a) || !(0..M as i32).contains(&b) { continue; } let n = b as usize * M + a as usize; let w = if n == goal { 1. } else { cost(n) }; if w > 1e8 { continue; } let e = d[c] + w * if i != 0 && j != 0 { 1.42 } else { 1. }; if e < d[n] { d[n] = e; by[n] = c; q.push((std::cmp::Reverse((e * 64.) as u32), n)); } } }
        let mut way = vec![to]; // Where nobody can walk, as near as one can.
        let mut c = if by[goal] != usize::MAX { by[goal] } else { (0..M * M).filter(|q| d[*q] < 1e9).min_by(|a, b| flat(mid(*a), to).total_cmp(&flat(mid(*b), to))).unwrap_or(from) }; while c != from && c != usize::MAX { way.push(mid(c)); c = by[c]; } way.reverse(); way
    }
    /// Walks (or rides) there with some keys held, for at most `secs`. True on arrival.
    pub fn go(&mut self, to: V3, r: f32, secs: f32, keys: Input) -> bool {
        if self.g.room > 0 { self.leave(); } let mut way = vec![]; let mut at = 0; let (mut stuck, mut was) = (0f32, self.g.pos); let mut side = 1.4;
        for f in 0..(secs * 30.) as u32 {
            if self.g.act != Act::Free || self.g.evolve > 0. { self.free(); } if flat(self.g.pos, to) < r { return true; }
            if f % 90 == 0 || at >= way.len() && f % 15 == 0 { way = self.route(to); at = 0; }
            while at + 1 < way.len() && (flat(self.g.pos, way[at]) < 1.1 || flat(self.g.pos, way[at + 1]) < 1.3) { at += 1; }
            let aim = if flat(self.g.pos, to) < 2. || way.is_empty() { to } else { way[at.min(way.len() - 1)] }; let mut a = atan2(aim.x - self.g.pos.x, aim.z - self.g.pos.z) - self.g.cam_yaw; let mut i = keys;
            if stuck > 0. { stuck -= DT; a += side; i.jump = f % 30 < 8; } if f % 40 == 39 { if flat(self.g.pos, was) < if keys.action { 0.4 } else { 0.7 } { stuck = 0.9; side = -side; } was = self.g.pos; }
            i.x = sin(a); i.y = cos(a); self.tick(i);
        } false
    }
    fn walk(&mut self, to: V3, r: f32) -> bool { let n = self.g.pos; self.go(to, r, 20. + flat(n, to) * 1.1, Input::default()) }
    fn on_foot(&mut self) { for _ in 0..40 { if !self.g.mount { return; } self.e(); if self.g.mount { let i = self.g.steer(0., 0.); self.held(i, 0.6); } if self.g.act != Act::Free { self.free(); } self.rest(0.3); } if self.g.mount { self.bad("cannot get off Gale".to_string()); } }
    /// Out by the door, stepping round the counter and the tables.
    fn leave(&mut self) {
        let mut was = self.g.pos; let mut side = 0f32;
        for f in 0..900u32 { if self.g.room == 0 { return; } if self.g.act != Act::Free { self.free(); } if f % 20 == 19 { side = if flat(self.g.pos, was) < 0.25 { if side > 0. { -1.5 } else { 1.5 } } else { 0. }; was = self.g.pos; }
            let p = self.g.pos; let i = if self.g.room == 2 && p.z < -0.5 && p.x > -0.8 { self.g.steer(-1.4, -1.6) } else { self.g.steer(0., 3.2) }; let (s, c) = (sin(side), cos(side)); self.tick(Input { x: i.x * c + i.y * s, y: i.y * c - i.x * s, ..Default::default() }); if self.g.room > 0 && self.hint() == "E: go outside" { self.e(); } }
        self.bad("cannot leave the house".to_string());
    }
    fn enter(&mut self, k: usize) -> bool { if self.g.room == k as u8 + 1 { return true; } if self.g.room > 0 { self.leave(); } let d = HOUSES[k].door(); for _ in 0..4 { self.walk(d, 0.4); self.free(); self.tick(Input::default()); if self.hint().starts_with("E: go ") { self.e(); if self.g.room == k as u8 + 1 { return true; } } if self.g.mount { self.on_foot(); } } let s = format!("cannot enter house {k}, hint '{}'", self.hint()); self.bad(s); false }
    /// Across the floor of a room.
    fn cross(&mut self, to: V3, r: f32) -> bool { for f in 0..300 { if self.g.act != Act::Free { self.free(); } if flat(self.g.pos, to) < r { return true; } let j = if f % 80 > 60 { 1.3 } else { 0. }; let i = self.g.steer(to.x, to.z); let (s, c) = (sin(j), cos(j)); self.tick(Input { x: i.x * c + i.y * s, y: i.y * c - i.x * s, ..Default::default() }); } false }
    /// Presses E as soon as the words on the screen promise this.
    fn press(&mut self, want: &str) -> bool { for f in 0..60 { if self.g.act != Act::Free { self.free(); } let h = self.hint(); if h.starts_with(want) { self.e(); return true; } self.tick(Input::default()); if f == 40 { let i = self.g.steer(0., 0.); self.held(i, 0.25); } } false }

    // ---- people ----
    /// Finds someone and talks to them: 0 to 2 as in `FOLK`, 3 the Keeper.
    pub fn talk_to(&mut self, k: usize) {
        self.free(); if self.g.mount && k < 3 { self.on_foot(); } if self.g.room > 0 && k % 2 == 1 { self.leave(); }
        let (c, want) = match k { 0 => { if !self.enter(0) { return; } (homes::FERN, "E: talk to Miss Fern") } 2 => { if !self.enter(1) { return; } (v3(1.4, 0., 0.2), "E: talk or shop") } 1 => (FOLK[1], "E: talk to Mr Moss"), _ => (KEEPER, "E: ") };
        if self.g.room > 0 { self.cross(c, if k == 2 { 0.3 } else { 1.5 }); } else { self.walk(c, 1.6); }
        // Whoever wants Moss and stands by a stone steps round to him.
        let h = self.hint(); if h == "E: dig here!" { self.e(); self.free(); } if (!h.starts_with(want) || k == 3 && self.g.near() != Near::Keeper) && self.g.path.lesson == 0 { let q = c + (c - self.g.pos).norm() * 1.4; if self.g.room == 0 { self.go(q, 0.7, 8., Input::default()); } }
        let h = self.hint(); if h.starts_with(want) && (k < 3 || self.g.near() == Near::Keeper) || self.g.path.lesson > 0 { self.e(); } else { let s = format!("no way to talk to {k}: hint is '{h}'"); self.bad(s); return; }
        self.listen(); self.lesson(); if self.g.act == Act::Shop { self.shop(); }
    }
    /// Does what a teacher asks, just as they put it.
    fn lesson(&mut self) {
        for _ in 0..4 { match self.g.path.lesson {
            1 => { self.tick(Input::default()); for f in 0..150 { if self.g.path.lesson == 0 { break; } let a = f as f32 * 0.05; self.tick(Input { x: sin(a), y: cos(a), action: true, ..Default::default() }); } self.tick(Input::default()); }
            2 => { self.rest(0.4); self.held(Input { action: true, ..Default::default() }, 1.4); }
            _ => return } }
    }
    fn shop(&mut self) {
        self.rest(0.4); if let Some((_, Want::Food(n), ..)) = QUESTS.get(self.g.quest as usize) { if self.g.qs == 1 { self.choose(*n); } }
        if self.g.act == Act::Shop { self.choose(5); }
    }
    /// Goes down the list to line `n` and takes it.
    fn choose(&mut self, n: u8) {
        self.rest(0.5); for _ in 0..6 { if self.g.act != Act::Shop || self.g.chosen() == n { break; } self.tick(Input { y: -1., ..Default::default() }); self.tick(Input::default()); }
        if self.g.act == Act::Shop { if self.g.chosen() != n { self.bad(format!("cannot choose line {n} in the shop")); } self.tick(Input { jump: true, ..Default::default() }); self.tick(Input::default()); }
    }
    fn mission(&mut self) {
        let g = &self.g; if g.quest >= 6 { return; } let (from, want, ..) = QUESTS[g.quest as usize];
        match (g.qs, want) { (0, _) | (2, _) => self.talk_to(from as usize),
            (1, Want::Food(n)) => { if self.g.bells < FOODS[n as usize].1 { self.bell(); } else { self.talk_to(2); } }
            (1, Want::Meet(k)) => self.talk_to(k as usize), (1, _) => { if self.enter(0) { let s = (0..5).find(|s| self.g.learned >> s & 1 == 1); if let Some(s) = s { self.sing(s); } self.talk_to(0); } }
            _ => { let k = self.g.quest as usize; for _ in 0..8 { let c = self.g.chest_at(k); self.go(c, 1.3, 30., Input::default()); if self.g.mount { self.on_foot(); } if flat(self.g.chest_at(k), self.g.pos) < 1.6 && self.g.fun.dash_t() <= 0. { self.rest(0.2); if self.press("E: open the chest") { break; } } } self.free(); } }
    }
    fn bell(&mut self) { let b = self.g.next_bell(); self.go(b, 0.6, 40., Input::default()); }

    // ---- songs ----
    pub fn sing(&mut self, s: usize) { self.free(); self.rest(0.2); for n in SONGS[s] { self.tick(Input { notes: 1 << n, ..Default::default() }); self.tick(Input::default()); self.tick(Input::default()); } }
    fn stone(&mut self, s: usize) {
        self.on_foot(); self.walk(STONES[s], 1.7); if !self.press(if self.g.learned >> s & 1 == 0 { "E: learn a song" } else { "E: listen" }) { if self.g.learned >> s & 1 == 0 && !(self.odd && self.g.gale_bun()) { let t = format!("stone {s} at {:?}, Gale {:?}: hint is '{}'", (STONES[s].x, STONES[s].z), (self.g.steed.x, self.g.steed.z), self.hint()); self.bad(t); } return; }
        self.rest(3.8); for _ in 0..3 { if let Act::Learn(_) = self.g.act { for n in SONGS[s] { self.tick(Input { notes: 1 << n, ..Default::default() }); self.rest(0.2); } } } self.free();
    }
    /// To the islet by air: a run, a leap, wings if there are any.
    fn islet(&mut self) {
        self.on_foot(); let c = ISLET; let from = v3(c.x - 3., 0., c.z + 8.); let mut edge = from; let mut best = 1e9;
        for k in 0..64 { let a = k as f32 * TAU / 64.; for r in 5..14 { let q = v3(c.x + r as f32 * cos(a), 0., c.z + r as f32 * sin(a)); if self.g.world.ground(q.x, q.z).is_some() && !wet(q.x, q.z, 0.3) && chart(&self.g)[cell(q)] == 1 && (r as f32) < best { best = r as f32; edge = q; } } }
        let away = (edge - v3(c.x, 0., c.z)).norm();
        for _ in 0..6 { self.walk(edge + away * 3., 0.8); if self.g.learned & 8 != 0 && self.g.stage < 3 { self.sing(3); }
            for f in 0..240u32 { let p = self.g.pos; let i = self.g.steer(c.x, c.z); let near = flat(p, c); if near < 2. && self.g.grounded { break; } let gap = self.g.world.ground(p.x + (c.x - p.x) * 0.06, p.z + (c.z - p.z) * 0.06).is_none();
                let jump = if self.g.grounded { gap } else if self.g.vel.y < 0.5 && self.g.flaps < 2 { f % 3 == 0 } else { near > 1.2 || p.y < 2. }; self.tick(Input { jump, ..i }); if self.g.fade > 0.85 { break; } }
            if flat(self.g.pos, c) < 2.4 && self.g.grounded { return; } self.rest(1.5); }
        if self.odd { return; } self.bad("could not reach the islet".to_string()); self.helped += 1; self.g.pos = c; self.g.pos.y = self.g.world.floor(c.x, c.z); self.g.vel = V3::default();
    }
    /// Whether a pet of this stage, with these songs and no skills, gets to the islet on its own. For `story/story.json`.
    pub fn gets_to_islet(&mut self, stage: u8, songs: u8) -> bool { self.g.setup(stage, songs, 0, 0.3, 17., -6.); self.g.path.can = 0; self.odd = true; self.islet(); flat(self.g.pos, ISLET) < 2.4 && self.g.grounded }
    /// Off a place with no way down but the air.
    fn seed(&mut self, k: usize) {
        self.on_foot(); let c = SEEDS[k]; let has = |p: &Player| p.g.seeds >> k & 1 == 1; if has(self) { return; }
        for t in 0..5 { let s = format!("seed {k} try {t}: {}", self.state()); self.note(s); let a = t as f32 * 1.3 + 0.4; let mut foot = c + v3(3.2 * cos(a), 0., 3.2 * sin(a)); if self.g.world.ground(foot.x, foot.z).is_none() || chart(&self.g)[cell(foot)] != 1 { let map = chart(&self.g); foot = (0..M * M).filter(|q| map[*q] == 1).map(mid).min_by(|a, b| flat(*a, c).total_cmp(&flat(*b, c))).unwrap_or(c); } self.go(foot, 1.2, 40., Input::default()); if has(self) { return; }
            for f in 0..200u32 { if has(self) { return; } let i = self.g.steer(c.x, c.z); let d = flat(self.g.pos, c); let up = c.y - self.g.pos.y; let i = if d < 0.3 { Input::default() } else { i }; let jump = if self.g.grounded { up > 0.6 && f % 2 == 0 } else if up > 0. { self.g.flaps > 0 && f % 12 != 0 || f % 2 == 0 } else { false }; self.tick(Input { jump, ..i }); } }
        if self.odd { return; } let t = format!("could not reach moonseed {k} at {:?}", (c.x, c.y, c.z)); self.bad(t); self.helped += 1; let i = self.g.pos; self.g.pos = c - v3(0., 0.5, 0.); self.g.vel = V3::default(); self.tick(Input::default()); self.g.pos = i;
    }
    /// Calls the whale, rides it for a while, and drops off.
    pub fn whale(&mut self, secs: f32) {
        if self.g.learned & 16 == 0 { return; } self.on_foot(); if self.g.room > 0 { self.leave(); } if self.g.whale_t <= 0. { self.sing(4); }
        for f in 0..300 { if self.g.whale_t < 53. && self.hint().starts_with("E: ride the whale") { break; } if self.g.whale_t <= 0. { return; } if f % 60 == 59 { let i = self.g.steer(3., 3.); self.held(i, 1.); } self.tick(Input::default()); }
        if !self.hint().starts_with("E: ride the whale") { return; } self.e(); if self.g.act != Act::Ride { self.bad("the whale did not take us".to_string()); return; }
        let a = self.rng.range(-1., 1.); let end = self.frames + (secs * 30.) as u32; while self.frames < end && self.g.act == Act::Ride { self.tick(Input { x: a, ..Default::default() }); } if self.g.act == Act::Ride { self.e(); } self.land();
    }
    fn land(&mut self) { for f in 0..900 { if f == 300 { let i = self.g.steer(0., 0.); self.held(i, 0.6); } if self.g.grounded && !(1..LANDS).any(|k| k != GLASS && self.g.closed(k) && flat(self.g.pos, REGIONS[k].at) < REGIONS[k].r - 0.8) { return; } self.tick(Input::default()); } self.bad("never lands".to_string()); }

    // ---- Gale, and the ways in ----
    pub fn mount(&mut self) -> bool {
        self.free(); if self.g.mount { return true; } if self.g.room > 0 { self.leave(); }
        for _ in 0..5 { if self.g.mount { return true; }
            let shy = !self.g.can(GALE); let c = self.g.steed; if shy && !self.g.gale_bun() { return false; }
            self.go(c, if shy { 7. } else { 0.8 }, 60., Input::default());
            // Holding E begins with pressing it: not beside a stone, a bush or a bed.
            if shy { for t in 0..6 { if !self.hint().starts_with("E: ") || self.hint().contains("bun") { break; } let a = t as f32 * 1.1; let c = self.g.steed; self.go(c + v3(6.4 * cos(a), 0., 6.4 * sin(a)), 1., 12., Input::default()); }
                for _ in 0..8 { let c = self.g.steed; if self.go(c, 1.5, 4., Input { action: true, ..Default::default() }) { break; } } self.tick(Input::default()); }
            if self.hint() == "E: dig here!" { self.e(); self.free(); } let h = self.hint(); if h.starts_with("E: ride Gale") || h.starts_with("E: offer the bun") { self.e(); if self.g.mount { return true; } } else { self.rest(1.); }
        }
        let s = format!("cannot get onto Gale at {:.1},{:.1}, hint '{}'", self.g.steed.x, self.g.steed.z, self.hint()); self.bad(s); false
    }
    /// Goes up to a way in and tries what it takes, or, without the skill, just pushes at it.
    pub fn way(&mut self, k: usize) {
        self.free(); self.land(); let o = out(k); let gate = path::GATE[k]; let c = REGIONS[k].at; if !self.g.closed(k) { return; } let knows = self.g.way_known(k); let act = Input { action: true, ..Default::default() };
        if k == GLASS {
            let leap = self.g.stage == 3 && self.g.can(GLIDE); if self.g.can(GALE) && !(leap && self.rng.f() < 0.4) { if !self.mount() { return; } } else { self.on_foot(); }
            for _ in 0..4 { self.go(gate + o * 13., 1.5, 60., Input::default()); if self.g.mount || leap {
                for f in 0..400u32 { let p = self.g.pos; if flat(p, c) < REGIONS[k].r - 0.5 && self.g.grounded { break; } let q = flat(p, gate); let i = self.g.steer(c.x, c.z); let jump = if self.g.mount { q < 1.2 + path::MOAT || flat(p, c) < REGIONS[k].r + 1. } else if self.g.grounded { q < path::MOAT + 0.8 } else { self.g.vel.y > 0. || self.g.flaps > 1 || f % 2 == 0 }; self.tick(Input { jump, ..i }); if self.g.fade > 0.85 { break; } }
                self.rest(0.5); if flat(self.g.pos, c) < REGIONS[k].r + 1. { let q = self.g.crank_at(); self.go(q, 1.3, 20., Input::default()); if self.press("E: turn the crank") { return; } self.bad("no crank".to_string()); } } else { let i = self.g.steer(c.x, c.z); self.held(i, 3.); return; } }
            if self.g.closed(k) && (knows || leap) { self.bad("could not leap the gap".to_string()); } return;
        }
        if k == DUNES && knows && self.g.stage == 3 {
            self.on_foot(); for _ in 0..4 { let c0 = path::NUTS + (path::NUTS - c).norm() * 1.2; self.go(c0, 0.4, 60., Input::default()); if self.g.path.nut == 0 && !self.press("E: pick up a boom-nut") { let t = format!("no nut: {}", self.state()); self.note(t); continue; } let ok = self.go(gate + o * 2.4, 0.6, 20., Input::default()); let t = format!("nut to the rocks {ok}: {}", self.state()); self.note(t); if self.g.path.nut == 0 { continue; }
                for _ in 0..3 { let i = self.g.steer(gate.x, gate.z); self.tick(i); } self.tick(Input::default()); self.e(); for _ in 0..80 { let i = self.g.steer(gate.x + o.x * 12., gate.z + o.z * 12.); self.tick(i); } if !self.g.closed(k) { return; } }
            self.bad("the rockfall would not open".to_string()); return;
        }
        if k != FEN { self.on_foot(); } if !self.go(gate + o * 3., 0.8, 90., Input::default()) { let t = format!("never came to the gate of {}: {}", REGIONS[k].name, self.state()); self.note(t); }
        if k == WOOD && knows { self.rest(0.4); let a = self.state(); self.held(act, 1.3); if self.g.path.shine <= 0. { let t = format!("no shine: {a}, then {}", self.state()); self.note(t); } }
        let n = self.g.shard_note(); let keys = match k { THISTLE if knows => act, FEN if knows => Input { notes: 2, ..Default::default() }, SHARD if knows => Input { notes: 1 << n, ..Default::default() }, _ => Input::default() };
        self.tick(Input::default()); self.rest(0.2); for _ in 0..if knows { 400 } else { 150 } { if !self.g.closed(k) { break; } if self.g.act != Act::Free { self.free(); } let i = self.g.steer(c.x, c.z); self.tick(Input { x: i.x, y: i.y, ..keys }); } self.tick(Input::default());
        if self.g.closed(k) && knows && (k != CRAG || self.g.stage == 3) { let s = format!("{} would not open, shine {:.1} soft {} {}", REGIONS[k].name, self.g.path.shine, self.g.path.soft, self.line); self.bad(s); }
    }
    /// Goes on with a neighbour's story by one step.
    pub fn tale(&mut self, k: usize) {
        self.free(); if self.g.room > 0 { self.leave(); } if self.g.closed(k) { self.way(k); if self.g.closed(k) { return; } }
        if flat(self.g.pos, REGIONS[k].at) > REGIONS[k].r - 1. { let c = path::GATE[k] - out(k) * 3.; self.go(c, 1.5, 120., Input::default()); }
        if !matches!(k, THISTLE) { self.on_foot(); }
        let Some((Some(to), text)) = self.g.tale_goal() else { return };
        match k {
            CRAG => { if text.starts_with("Jump into") { self.go(to, 0.8, 60., Input::default()); for f in 0..60u32 { if self.g.tales.n[k] > 0 { break; } self.tick(Input { jump: f % 20 > 2, ..Default::default() }); } for _ in 0..600 { if self.g.grounded { break; } self.tick(Input::default()); } } else { self.go(to, 1.5, 60., Input::default()); } self.maybe("E: "); }
            SHARD if self.g.tale(k) == NEW => { self.go(to, 1.2, 40., Input::default()); if !self.maybe("E: say") { self.rest(1.); } }
            WOOD => { if let Some(h) = wood::seek_at(&self.g) { self.go(to, 1., 20., Input::default()); self.go(h, 1.2, 12., Input::default()); self.rest(0.3); } else { self.go(to, 1.4, 40., Input::default()); self.maybe("E: "); } }
            DUNES if self.g.tale(k) == ASKED => { dunes::climb_on(&mut self.g); }
            SHARD if self.g.tale(k) != NEW => { if self.g.tale(k) == READY { self.rest(4.); } else { self.go(to, 2.2, 20., Input::default()); for _ in 0..24 { if shard::answer(&self.g).is_some() { break; } self.rest(0.5); } shard::strike_at(&mut self.g); } }
            FEN => { if text.starts_with("Play it back") { self.rest(2.5); for w in text.split(' ').skip(4) { if let Some(n) = b"ASDFG".iter().position(|q| w.as_bytes() == [*q]) { self.tick(Input { notes: 1 << n, ..Default::default() }); self.rest(0.25); } } } else { self.go(to, if self.g.tale(k) == ASKED { 3.2 } else { 2. }, 40., Input::default()); if self.g.tale(k) != ASKED { self.maybe("E: "); self.rest(if self.g.tale(k) == READY { 9. } else { 0.3 }); } else { self.rest(1.); } } }
            GLASS if text.contains("paper lamp") => { self.go(to, 0.4, 2., Input::default()); }
            GLASS if text.starts_with("Take the raft") => { self.go(to, 1., 20., Input::default()); if !self.maybe("E: ride the raft") { let t = format!("raft: hint '{}' t {} n {}", self.hint(), self.g.tales.t[k], self.g.tales.n[k]); self.note(t); } self.rest(7.5); }
            GLASS if text.starts_with("Lead") => { self.go(to, 0.8, 60., Input::default()); self.rest(3.); }
            _ => { self.go(to, 1.7, 40., Input::default()); self.maybe("E: "); }
        }
    }
    fn maybe(&mut self, want: &str) -> bool { self.tick(Input::default()); if self.hint().starts_with(want) && self.hint() != "E: ride Gale" { self.e(); true } else { false } }
    fn tuft(&mut self) { self.on_foot(); let c = self.g.tuft_next(); self.go(c, 3.5, 90., Input::default()); self.tick(Input::default()); self.go(c, 0.8, 12., Input { action: true, ..Default::default() }); self.tick(Input::default()); }
    fn eat(&mut self) { self.on_foot(); let b = self.g.ripe(); self.walk(b, 1.5); self.press("E: eat"); self.free(); }
    fn nap(&mut self) { self.on_foot(); self.walk(NEST, 1.6); self.press("E: nap"); self.rest(2.); self.free(); }
    fn tower(&mut self) { self.on_foot(); self.walk(TOWER, 2.2); }
    fn duel(&mut self) { for f in 0..6000 { if self.g.act != Act::Duel { return; } let n = if f % 8 == 0 { self.g.duel_answer() } else { None }; self.tick(Input { notes: n.map_or(0, |n| 1 << n), ..Default::default() }); } self.bad("the Great Mope never ends".to_string()); }
    fn lull(&mut self) {
        // Six notes in turn, then one held as long as it takes.
        for t in 0..40 { if self.g.act != Act::Lull { return; } if self.g.learn_i < 6 { let n = SONGS[2][self.g.learn_i]; self.tick(Input { notes: 1 << n, ..Default::default() }); self.rest(1.2 + 0.2 * t as f32); } else if self.g.learn_i == 6 { self.rest(1.); self.held(Input { notes: 4, ..Default::default() }, 4.); } else { self.rest(5.); } }
        for _ in 0..3000 { if self.g.act != Act::Lull { return; } self.tick(Input::default()); } self.bad("the good night never ends".to_string());
    }
    fn cocoon(&mut self) { for f in 0..4000u32 { if self.g.act != Act::Cocoon { break; } self.tick(Input { jump: f % 40 == 0, ..Default::default() }); if f == 200 && self.reload && !self.cut_nap { self.cut_nap = true; self.again(); return; } } self.free(); }

    // ---- saving ----
    /// Saves, switches off, and starts again. Everything the story knows must come back.
    pub fn again(&mut self) {
        let Some(s) = self.g.snapshot() else { return }; let old = (self.g.path.can, self.g.path.open, self.g.path.fluff, self.g.stage, self.g.quest, self.g.qs, self.g.learned, self.g.tales.chests, self.g.lit);
        let done: Vec<bool> = (0..LANDS).map(|k| self.g.done(k)).collect(); let seed = self.rng.next(); let mut n = (self.make)(seed, Some(&s)); let see = (n.path.can, n.path.open, n.path.fluff, n.stage, n.quest, n.qs, n.learned, n.tales.chests, n.lit);
        if see != old || (0..LANDS).any(|k| n.done(k) != done[k]) { let t = format!("save lost something: {old:x?} became {see:x?}"); self.bad(t); }
        n.setup_awake(); if n.scene != Scene::Play { self.bad("did not wake up".to_string()); } self.g = n; self.line.clear(); self.line_t = 0.; self.rest(0.5);
    }

    // ---- following the arrow ----
    fn mark(&self) -> String { let g = &self.g; format!("{:x} {:x} {} {} {:x} {} {} {:x} {:?} {:?} {:?} {:x} {} {}", g.path.can, g.path.open, g.path.fluff, g.stage, g.learned, g.quest, g.qs, g.seeds, g.tales.step, g.tales.got, g.tales.n, g.sparks, g.lit, g.hunting) }
    /// Does what the arrow and the words say, once.
    pub fn follow(&mut self) {
        if self.reload && self.g.evolve <= 0. && !(1..LANDS).any(|k| matches!(self.g.tale(k), ASKED | READY)) { self.again(); } self.free(); let (to, text) = self.g.aim();
        if let Some(c) = to { if self.g.room == 0 && flat(c, self.g.pos) > 9. { let soft = text.contains("iptoe"); self.go(c, if soft { 7. } else { 5. }, 25., Input::default()); if self.g.guide().1 != text { return; } } }
        let here = self.g.wide.here as usize; if self.g.tale_goal().is_some_and(|q| q.1 == text) { self.tale(here); return; }
        let at = |c: V3| to.is_some_and(|t| flat(t, c) < 0.1);
        match text {
            "The Keeper is calling you" | "The Keeper would love a bun" | "Go and ask the Keeper" | "Say hello to the Keeper" | "Tell the Keeper it is done!" => self.talk_to(3),
            "Miss Fern has a secret. Shh!" => self.talk_to(0), "Mr Moss has something LOUD" => self.talk_to(1),
            "Turn the crank: bridge down!" => { let q = self.g.crank_at(); self.go(q, 1.3, 20., Input::default()); self.press("E: turn the crank"); }
            "Hold E: tiptoe to Gale, with bun" => { self.mount(); }
            "Fetch Gale: she leaps that gap!" | "Leap the gap with Gale" => self.way(GLASS),
            "Hold E: soft feet through fluff" => self.way(THISTLE), "Shine at the sleepy ferns" => self.way(WOOD), "Climb the cliffs of Highcrag" => self.way(CRAG), "Boom-nuts for the rockfall!" => self.way(DUNES), "Hum past the yawning pools" => self.way(FEN), "Hum the note of the crystal gate" => self.way(SHARD),
            "Tiptoe to tufts of thistle fluff" => self.tuft(), "Eat first, then spin your cocoon" => self.eat(), "Nap first, then spin your cocoon" => self.nap(),
            "Play first: sing, hop or swim!" => { let s = (0..4).find(|s| self.g.learned >> s & 1 == 1 && *s != 2).unwrap_or(2); self.sing(s); self.free(); }
            "Spin your cocoon by the lamp" => { self.tower(); if self.press("E: spin your cocoon") { self.cocoon(); } }
            "Learn the tune of the lamp" => self.stone(2),
            "Play Lantern Lull at the lamp" => { self.tower(); self.sing(2); self.rest(0.5); if self.g.act == Act::Duel { self.duel(); } self.free(); }
            "Crumb could knit you a warm coat" => { self.on_foot(); self.go(thistle::CRUMB, 1.7, 60., Input::default()); self.press("E: talk to Crumb"); }
            "Play Whale Call, ride the whale!" | "The whale is here! Press E" => { let t = self.rng.range(3., 25.); self.whale(t); }
            "Ask the Great Mope at the tower" => { self.tower(); if self.press("E: hum with the Great Mope") { self.free(); } }
            "To the tower! Say good night" => { self.tower(); if self.press("E: say good night") { self.lull(); } }
            "Find a humming stone, press E" | "Find the next humming stone" => { if let Some(s) = (0..4).find(|s| at(STONES[*s])) { self.stone(s); } }
            "Glide to the stone on the islet" => { self.islet(); self.stone(4); self.islet_off(); }
            "Find the seven moonseeds" => { if let Some(k) = (0..7).find(|k| at(SEEDS[*k])) { self.seed(k); } }
            t if GO_ALL(t) => { let k = (1..LANDS).find(|k| path::go_line(*k) == t).unwrap_or(1); self.tale(k); }
            _ if self.g.quest < 6 => self.mission(), _ => { self.rest(1.); }
        }
    }
    fn islet_off(&mut self) { for t in 0..4 { let a = atan2(-ISLET.x, -ISLET.z); let _ = t; for f in 0..200u32 { let i = self.g.steer(self.g.pos.x + sin(a) * 9., self.g.pos.z + cos(a) * 9.); self.tick(Input { jump: f % 2 == 0 && self.g.vel.y < 1. || !self.g.grounded && self.g.flaps > 1, ..i }); if self.g.grounded && flat(self.g.pos, ISLET) > 4. { return; } } } self.bad("cannot leave the islet".to_string()); }
    /// Follows the arrow until the land has said good night. False when nothing new happens for a long time.
    pub fn to_the_end(&mut self, minutes: f32) -> bool {
        let mut was = self.mark(); let mut since = self.frames; let mut tries = 0; self.before = self.frames;
        while !self.g.can(ENDED) { self.follow(); tries += 1; self.tick(Input::default()); let m = self.mark(); if m != was { was = m; since = self.frames; tries = 0; self.e_free(); }
            if self.frames - since > 9000 || tries > 60 { self.bad("STUCK: nothing new for a long time".to_string()); return false; } if (self.frames - self.before) as f32 > minutes * 1800. { self.bad("ran out of time".to_string()); return false; } }
        true
    }
    /// An impatient child: follows the arrow a little, then does something else entirely, and so on to the very end.
    pub fn impatient(&mut self, minutes: f32) -> bool {
        self.before = self.frames; let mut was = self.mark(); let mut tries = 0;
        while !self.g.can(ENDED) { if self.spender { self.odd = true; self.spend(); self.odd = false; if self.g.can(ENDED) { return true; } } for _ in 0..self.rng.next() >> 9 & 3 { self.any(); if self.g.can(ENDED) { return true; } } for _ in 0..1 + (self.rng.next() >> 9) % 3 { if self.g.can(ENDED) { return true; } self.follow(); tries += 1; self.tick(Input::default()); self.e_free(); }
            let m = self.mark(); if m != was { was = m; tries = 0; } if tries > 80 { self.bad("STUCK: nothing new for a long time".to_string()); return false; } if (self.frames - self.before) as f32 > minutes * 1800. { self.bad("ran out of time".to_string()); return false; } } true
    }
    /// From the egg to the first step, with a name.
    pub fn hatch(&mut self) { self.rest(1.4); for k in 0..80 { self.tick(Input { jump: k & 1 == 0, ..Default::default() }); } self.rest(1.4); self.tick(Input { ch: 13, ..Default::default() }); self.tick(Input::default()); if self.g.scene != Scene::Play { self.bad("no name".to_string()); } }

    // ---- anything at all ----
    /// Goes shopping: Pip's hats and wings, something for the house, a sign, a rocket, the fountain or the swing.
    fn spend(&mut self) {
        self.free(); if self.g.act != Act::Free { return; } let r = (self.rng.next() >> 7) as usize; let k = r / 8 % 3; self.note(format!("spends {} bells, way {}", self.g.bells, r % 6));
        match r % 6 {
            0 | 1 => { self.on_foot(); if !self.enter(1) { return; } self.cross(v3(1.4, 0., 0.2), 0.3); if self.g.qs == 0 || self.g.qs == 2 { self.press("E: talk or shop"); self.free(); } if !self.press("E: talk or shop") || self.g.act != Act::Shop { self.free(); return; }
                for _ in 0..1 + k % 2 { self.tick(Input { x: 1., ..Default::default() }); self.tick(Input::default()); } for n in [4u8, 3, 2, 1, 0, 5] { self.choose(n); } self.free(); }
            2 => { self.on_foot(); if !self.enter(2) { return; } let p = homes::PIECES[r / 32 % 6].near; self.cross(p, 0.35); let h = self.hint(); if h.starts_with("E: ") && h != "E: go outside" { self.e(); self.rest(0.5); self.free(); } }
            3 => { if self.g.room > 0 { self.leave(); } self.on_foot(); let at = if self.g.built(k) { shop::SITES[k].at + v3(0., 0., 1.4) } else { shop::SITES[k].sign }; self.walk(at, 1.2); for _ in 0..12 { let h = self.hint(); if !h.starts_with("E: give") && !h.starts_with("E: splash") && !h.starts_with("E: hop on") { break; } self.e(); self.rest(0.3); self.free(); } }
            4 => { if self.g.room > 0 { self.leave(); } self.on_foot(); self.walk(shop::ROCKETS, 1.); if self.maybe("E: sky rocket") { self.rest(3.); } }
            _ => {}
        }
    }
    /// Does any one thing that a player could do right now, sensible or not.
    pub fn any(&mut self) { self.odd = true; self.one(); self.odd = false; }
    fn one(&mut self) {
        if self.reload || self.rng.f() < 0.08 { if self.g.evolve <= 0. { self.again(); } } self.free(); let r = self.rng.next() >> 7; let k = 1 + (r >> 8) as usize % 7; let n = r % 24; let songs: Vec<usize> = (0..5).filter(|s| self.g.learned >> s & 1 == 1).collect(); let pick = |r: u32| songs.get((r >> 4) as usize % songs.len().max(1)).copied();
        let s = format!("any {n} (land {k})"); self.note(s);
        match n {
            0..=3 => self.talk_to(n as usize), 4 => self.mission(), 5 => self.stone((r >> 5) as usize % 4), 6 => { if let Some(s) = pick(r) { self.sing(s); self.rest(1.); } }
            7 | 8 => { if (1..LANDS).any(|k| !self.g.closed(k)) || r & 64 == 0 { self.way(k); } else { self.way(THISTLE); } }
            9..=11 => { for _ in 0..1 + (r >> 6) % 14 { if self.g.closed(k) && !self.g.way_known(k) { break; } self.tale(k); } }
            12 => { if self.g.can(GALE) || self.g.gale_bun() { self.mount(); let c = REGIONS[k].at; if !self.g.closed(k) { self.go(c, 8., 60., Input::default()); } else { self.go(v3(9., 0., -4.), 3., 30., Input::default()); } if r & 32 == 0 { self.on_foot(); } } else { let c = self.g.steed; self.go(c, 1.5, 8., Input::default()); self.maybe("E: say hello"); } }
            13 => { let t = self.rng.range(1., 40.); self.whale(t); }
            14 => { if self.g.learned & 8 != 0 { self.islet(); if self.g.learned & 16 == 0 { self.stone(4); } self.islet_off(); } }
            15 => { if self.g.learned & 8 != 0 { self.on_foot(); let g = path::GATE[GLASS] + out(GLASS) * 9.; self.go(g, 1., 60., Input::default()); self.sing(3); let c = REGIONS[GLASS].at; for f in 0..300 { let i = self.g.steer(c.x, c.z); self.tick(Input { jump: f % 9 == 0, ..i }); } } }
            16 => { self.tower(); if songs.contains(&2) { self.sing(2); self.rest(0.5); if self.g.act == Act::Duel { if r & 32 == 0 { self.duel(); } } self.free(); } else { self.e(); } if self.g.act == Act::Cocoon { self.cocoon(); } }
            17 => self.eat(), 18 => self.nap(), 19 => { if !self.g.closed(THISTLE) { self.tuft(); } }
            20 => { self.on_foot(); self.go(path::NUTS, 1.4, 60., Input::default()); self.maybe("E: pick up"); let i = self.g.steer(0., 0.); self.held(i, 1.); self.e(); self.rest(3.); }
            21 => self.seed((r >> 9) as usize % 7), 22 => self.bell(),
            _ => { let mut i = Input::default(); for f in 0..600 { if f % 7 == 0 { let b = self.rng.next() >> 3; i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [1., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 3 == 0, action: b >> 6 & 3 == 0, menu: b >> 9 & 63 == 0, back: b >> 15 & 63 == 0, notes: if b >> 21 & 3 == 0 { 1 << (b >> 23 & 7) } else { 0 }, ..Default::default() }; } self.tick(i); } self.g.page = 0; self.free(); if self.g.act == Act::Free && self.g.fun.run > 0 { self.rest(1.); } }
        }
    }
}
#[allow(non_snake_case)] fn GO_ALL(t: &str) -> bool { (1..LANDS).any(|k| path::go_line(k) == t) }

// ---- the save ----
/// Sets every bit of the story in turn and at random, saves, and loads. Says how many saves were tried and what was lost.
pub fn try_bits(make: fn(u32, Option<&[u8; SAVE_LEN]>) -> Box<Game>) -> (u32, Vec<String>) {
    let mut r = Rng(77); let mut lost = vec![]; let mut n = 0; let all = SOFT | GALE | SUN | CLIMB | GLIDE | FLY | HUM | TRIED | ENDED | COAT | BOOM;
    let see = |g: &Game| (g.path.can, g.path.open, (1..LANDS).fold(0u8, |a, k| a | (g.done(k) as u8) << k), g.path.fluff, g.tales.chests, [g.stage, g.learned, g.seeds, g.quest, g.qs, g.days, g.gift, g.curios, g.favour, g.world.season, g.bells, g.scarf], g.lit, g.hunting);
    for t in 0..900u32 {
        let mut a = make(1, None); a.name_n = 8; a.name = *b"LUMKINXY"; let one = |k: u32, of: u32| t >= k && t < k + of; let b = |r: &mut Rng, k: u32, of: u32| if one(k, of) { 1u32 << (t - k) } else if t < 60 { 0 } else { r.next() >> 5 & ((1 << of) - 1) };
        a.path.can = b(&mut r, 0, 11) as u16 & all; a.path.open = (b(&mut r, 11, 7) << 1) as u8; let done = (b(&mut r, 18, 7) << 1) as u8; a.tales.chests = (b(&mut r, 25, 7) << 1) as u8; a.path.fluff = (b(&mut r, 32, 2) as u8).min(3);
        for k in 1..LANDS { a.tales.step[k] = if done >> k & 1 == 1 { DONE } else { NEW }; } a.stage = 1 + (r.next() >> 9) as u8 % 3; a.learned = b(&mut r, 34, 5) as u8; a.seeds = b(&mut r, 39, 7) as u8; a.lit = r.next() >> 9 & 1 == 1; a.hunting = r.next() >> 9 & 1 == 1;
        let mut of = |m: u32| (r.next() >> 9) as u8 % m as u8; a.quest = of(7); a.qs = of(4); a.days = of(21); a.gift = of(3); a.curios = of(9); a.favour = of(FAVOURS.len() as u32 + 1); a.world.season = of(4); a.bells = of(251); a.scarf = of(7); a.scene = Scene::Play;
        // What always goes together is put right by loading, and so is not a loss.
        if a.done(WOOD) { a.path.can |= CLIMB; } if a.done(CRAG) { a.path.can |= GLIDE; } if a.lit { a.path.can |= HUM; }
        // Everything that can be bought, too; what is worn has to be owned.
        let o = { let (hats, wings, own) = (of(32), of(32), of(64)); let worn = |k: u8, own: u8| if k > 0 && own >> (k - 1) & 1 == 1 { k } else { 0 }; [hats, worn(of(6), hats), wings, worn(of(4), wings & 7), worn(of(3), wings >> 3), own, if own >> 4 & 1 == 1 { 1 + of(7) } else { 0 }, of(4), of(shop::SITES[0].steps as u32 + 1), of(shop::SITES[1].steps as u32 + 1), of(shop::SITES[2].steps as u32 + 1)] }; a.setup_owned(o);
        let s = a.save(); let g = make(2, Some(&s)); n += 1; if g.owned()[..11] != o && lost.len() < 5 { lost.push(format!("bought {o:?} became {:?}", g.owned())); }
        // The same save as it was before there was anything to buy: 64 bytes, then nothing or blank flash.
        for rest in [0u8, 255] { let mut q = s; q[64..].fill(rest); let g = make(2, Some(&q)); if (g.owned()[..11] != [0; 11] || see(&a) != see(&g)) && lost.len() < 5 { lost.push(format!("an old save became {:?} {:x?}", g.owned(), see(&g))); } }
        if see(&a) != see(&g) && lost.len() < 5 { lost.push(format!("{:x?}\n became {:x?}", see(&a), see(&g))); } if g.save() != s && lost.len() < 5 { lost.push(format!("saved again it differs, at byte {:?}", s.iter().zip(&g.save()).position(|(a, b)| a != b))); }
    }
    (n, lost)
}
impl Player {
    /// After the end: does each land look and work the same when the game has been switched off and on? Lists every difference.
    pub fn try_after(&mut self) -> Vec<String> {
        let mut bad = vec![]; self.rest(20.); let Some(s) = self.g.snapshot() else { return vec!["no save".to_string()] }; let mut n = (self.make)(3, Some(&s)); n.setup_awake();
        for k in 1..LANDS { let (a, b) = (&self.g.tales, &n.tales);
            println!("  {:<13} got {:x} n {:x} t {:.1} u {:.1}   loaded: got {:x} n {:x} t {:.1} u {:.1}", REGIONS[k].name, a.got[k], a.n[k], a.t[k], a.u[k], b.got[k], b.n[k], b.t[k], b.u[k]);
            // The party bun of the day (the high bits at Crumb's table) may be eaten once more; that is all.
            let m = if k == THISTLE { 15 } else { 255 }; if (a.step[k], a.got[k] & m) != (b.step[k], b.got[k] & m) { bad.push(format!("{}: step {} got {:x} n {:x} t {:.1} u {:.1} became step {} got {:x} n {:x} t {:.1} u {:.1}", REGIONS[k].name, a.step[k], a.got[k], a.n[k], a.t[k], a.u[k], b.step[k], b.got[k], b.n[k], b.t[k], b.u[k])); } }
        let mut q = Player::new(9, self.make); q.g = n; let still = |g: &mut Player, k: usize| { let c = REGIONS[k].at; g.g.pos = v3(c.x, g.g.world.floor(c.x, c.z) + 0.1, c.z); g.g.vel = V3::default(); g.g.idle = 0.; g.g.target = None; g.rest(3.); g.g.pos };
        for k in 1..LANDS { let at = still(self, k); let now = still(&mut q, k); if !q.g.healthy() { bad.push(format!("{}: not healthy", REGIONS[k].name)); } if q.g.tale_goal().is_some() { bad.push(format!("{}: still wants something", REGIONS[k].name)); } let d = now - at; if d.dot(d) > 64. || q.g.world.ground(now.x, now.z).is_none() { // The wind may push it a little.
                bad.push(format!("{}: stands at {:?}, stood at {:?}, act {:?} {:?}", REGIONS[k].name, (now.x, now.y, now.z), (at.x, at.y, at.z), self.g.act, self.g.room)); } }
        bad
    }
    /// Goes on from an old save: is everything it could do still there, and can the story be told to the end?
    pub fn old(b: &[u8; SAVE_LEN], make: fn(u32, Option<&[u8; SAVE_LEN]>) -> Box<Game>) -> (Player, String) {
        let mut p = Player::new(4, make); p.fresh = b[12] & 0x80 != 0; p.g = make(4, Some(b)); p.g.setup_awake(); p.rest(1.); let g = &p.g; let mut bad = String::new();
        if g.stage != (b[12] & 3).max(1) { bad += " stage"; } if g.learned != b[13] & 31 { bad += " songs"; } if g.seeds != b[14] & 127 { bad += " seeds"; } if g.lit != (b[15] & 4 != 0) { bad += " lamp"; } if g.quest != (b[47] & 7).min(6) || g.qs != b[48] & 3 { bad += " coins"; } if g.bells < b[17].min(crate::game::shop::PURSE) { bad += " bells"; }
        if b[12] & 0x80 == 0 && (!g.can(GALE) || g.stage > 1 && !g.can(GLIDE) || g.stage > 2 && !g.can(FLY) || g.wants_cocoon()) { bad += " skills"; } (p, bad)
    }
}
impl Game { pub fn setup_lit(&mut self) { self.lit = true; }
    pub fn setup_up(&mut self, y: f32) { self.pos.y = y; self.vel = V3::default(); }
    /// Past the title, for a pet that has been loaded.
    pub fn setup_awake(&mut self) { for f in 0..150 { if self.scene == Scene::Play { return; } self.update(DT, &Input { jump: f > 60 && f % 4 == 0, ..Default::default() }); } } }
