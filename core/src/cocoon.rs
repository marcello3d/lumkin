//! Growing up: the lamp tried too early, three tufts of thistle fluff, the cocoon beside the lamp tower, and what has changed when one wakes.
//! Being grown is `stage == 3`. Nothing else is saved, and the tufts are only used up at the moment the cocoon opens.
use super::*;
use super::thistle::{back, bun, crumb, steam, FOLKS}; use crate::sculpt::{leaf, tube};

/// Tall thistles in Thistledown that carry the softest fluff.
pub const TUFT_AT: [V3; 3] = [v3(-23.5, 0., 42.), v3(-29., 0., 36.5), v3(-40.6, 0., 36.)];
/// Crumb's sapling, a little way from the mill.
pub const SAPLING: V3 = v3(-28.4, 0., 43.0);
/// The cocoon hangs here, from a hook on the lamp tower.
const SPOT: V3 = v3(-2.853, 0., -5.131); const LOW: f32 = 0.42; const TALL: f32 = 1.56;
/// Pictures of the cocoon and when each ends: winding, the Keeper, Miss Fern, Gale, the season, Crumb, the Nibs, the Great Mope, trembling, wings.
const ENDS: [f32; 10] = [8.8, 13.2, 17.6, 22., 25., 29.4, 33.8, 38.2, 41.6, SLEEP];
/// From where each is seen: the direction, how far off, how high, and the height looked at.
const VIEW: [[f32; 4]; 10] = [[0.62, 4.9, 1.7, 1.35], [0.72, 4.2, 1.3, 1.25], [0.45, 4.2, 1.5, 1.25], [1.0, 6.5, 1.9, 0.35], [1.15, 9.0, 3.6, 1.3], [0.85, 4.2, 1.4, 1.25], [0.75, 4.9, 1.6, 1.45], [1.32, 8.4, 1.0, 3.2], [0.6, 3.6, 1.5, 1.35], [1.6, 3.9, 0.8, 1.35]];
/// Time of day when each begins and ends.
const LIGHT: [[f32; 2]; 10] = [[0.43, 0.49], [0.48, 0.555], [0.05, 0.12], [0.36, 0.45], [0.45, 0.485], [0.10, 0.18], [0.40, 0.465], [0.62, 0.70], [0.93, 0.995], [0.002, 0.055]];
const LINES: [&str; 10] = ["", "The Keeper keeps watch, lantern lit", "Miss Fern reads you a picture book", "Gale lies down to keep the wind off", "", "Crumb brings a warm bun, for later", "The Nibs tuck you in with leaves", "High up, a sleepy cloud peeks at you", "Shh! Something is moving...", ""];
const OPEN: usize = 9; pub const SLEEP: f32 = 48.6;
/// A key makes the cocoon glow and hurries time along by this much, but not for ever.
/// Where Gale lies.
const GALE_AT: (f32, f32) = (1.12, 2.95); const GALE_UP: (f32, f32) = (2.2, 3.3);
const NUDGE: f32 = 0.12; const HURRY: f32 = 80.;
/// How long the lamp burns when it is tried too early, and how long one looks up at it.
const BURN: f32 = 4.7; const GAZE: f32 = 7.6;

/// Which picture it is, and how long it has been up.
fn scene(t: f32) -> (usize, f32) { let k = ENDS.iter().position(|e| t < *e).unwrap_or(OPEN); (k, t - if k > 0 { ENDS[k - 1] } else { 0. }) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); x * x + z * z }

impl Game {
    // ---- the lamp, tried too early ----
    /// How brightly the lamp burns: it flares, trembles, sputters and goes out.
    fn flicker(&self) -> f32 {
        let f = self.path.flick; if f > BURN { return 0.; }
        let shake = 0.82 + 0.10 * sin(f * 17.) + 0.08 * sin(f * 41.); let gasp = if f > 3.1 { 0.5 + 0.5 * sin((f - 3.1) * 15.) } else { 1. };
        smooth(0., 0.5, f) * shake * lerp(1., gasp, smooth(3.1, 3.6, f)) * (1. - 0.75 * smooth(3.1, BURN, f))
    }
    /// The view while something of this file is going on: where the eye is and what it looks at.
    pub(super) fn story_view(&self) -> Option<(V3, V3)> {
        if self.act == Act::Cocoon {
            let (k, t) = scene(self.act_t); let [a, far, up, look] = VIEW[k]; let base = if k == OPEN { self.nest_spot().lerp(self.pos, 0.9 * smooth(3.4, 6., t)) } else { self.nest_spot() };
            let (a, far, up) = match k { 0 => (a + 0.03 * t, far - 0.08 * t, up), 4 => (a + 0.05 * t, far + 0.3 * t, up + 0.25 * t), OPEN => (a - 0.05 * t, far + 1.0 * smooth(3.0, 5.4, t), up), _ => (a + 0.02 * t, far - 0.06 * t, up) };
            return Some((base + v3(sin(a) * far, up, cos(a) * far), base + v3(0., look, 0.)));
        }
        if self.path.flick < GAZE && self.room == 0 && self.act != Act::Ride {
            let f = self.path.flick; let top = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 2.9, TOWER.z); let a = atan2(self.pos.x - TOWER.x, self.pos.z - TOWER.z); let far = 10.2 + 0.72 * sqrt(flat(self.pos, TOWER)).min(7.) - 0.7 * smooth(0., 4., f);
            // From where no roof hides the pet.
            let clear = |t: f32| { let (ex, ez) = (TOWER.x + sin(a + t) * far, TOWER.z + cos(a + t) * far); let (x, z) = (self.pos.x - ex, self.pos.z - ez); HOUSES.iter().all(|h| { let (u, v) = (h.at.x - ex, h.at.z - ez); let k = clamp((u * x + v * z) * recip(x * x + z * z + 0.01), 0., 1.); let (u, v) = (u - x * k, v - z * k); u * u + v * v > 4.4 }) };
            let a = a + 0.04 * f + [0.12f32, -0.3, 0.5, -0.7, 0.9, -1.1].into_iter().find(|t| clear(*t)).unwrap_or(0.12);
            return Some((top + v3(sin(a) * far, -0.2, cos(a) * far), top + v3(0., 0.55 - 0.19 * far, 0.)));
        }
        None
    }
    fn nest_spot(&self) -> V3 { v3(SPOT.x, self.world.floor(SPOT.x, SPOT.z), SPOT.z) }

    // ---- fluff ----
    /// The next tuft to be gathered, for the arrow.
    pub(super) fn tuft_next(&self) -> V3 { TUFT_AT[self.path.fluff.min(2) as usize] }
    /// So close to the fluff that E is for tiptoeing, even if Gale stands here too.
    pub(super) fn by_tuft(&self) -> bool { self.wants_cocoon() && self.path.fluff < TUFTS && self.by(self.tuft_next(), 3.) }
    /// Where the tuft is now: on its thistle, or a little way off when someone has been running about.
    fn tuft_at(&self) -> V3 {
        let k = self.path.fluff.min(2) as usize; let c = TUFT_AT[k]; let s = smooth(0., 1., self.path.stir); let a = 1.3 + 2.1 * k as f32 + 0.5 * sin(self.t * 0.7) * s;
        v3(c.x + 1.5 * s * sin(a), self.world.floor(c.x, c.z) + 1.36 + s * (0.95 + 0.14 * sin(self.t * 1.9)), c.z + 1.5 * s * cos(a))
    }
    /// Fluff on the thistles of Thistledown: it floats off from running feet and settles when it is quiet.
    pub(super) fn cocoon_step(&mut self, dt: f32) {
        // While the lamp flickers one stands and stares.
        if self.path.flick < GAZE && self.act == Act::Free && self.speed < 0.1 { self.idle = self.idle.min(1.); self.yaw += wrap_angle(atan2(TOWER.x - self.pos.x, TOWER.z - self.pos.z) - self.yaw) * (dt * 5.).min(1.); }
        if !self.wants_cocoon() || self.path.fluff >= TUFTS || self.act != Act::Free { return; }
        let c = self.tuft_next(); let d = flat(self.pos, c); if d > 400. { self.path.stir = 0.; return; }
        let loud = d < 14. && !self.path.soft && (self.speed > 0.3 || !self.grounded || self.mount);
        if loud && self.path.stir < 0.05 { self.synth.play(Tone::Blip, 900., 500., 0.25, 0.1); if self.quiet() { self.tell("Off it floats! Softly now, hold E"); } }
        self.path.stir = clamp(self.path.stir + if loud { dt * 2.2 } else { -dt * 0.75 }, 0., 1.);
        if self.path.soft && d < 1.2 && self.path.stir < 0.3 && self.pos.y < self.world.floor(c.x, c.z) + 1.5 {
            let q = self.tuft_at(); self.path.fluff += 1; self.path.stir = 0.; self.dirty = true; self.happy = 2.; self.burst(q, 26, rgb(0xfff6e8), 1.3); let n = self.path.fluff as usize;
            for i in 0..n { self.synth.play(Tone::Chime, SCALE[[1usize, 2, 4][i]], 0., 0.9 + 0.3 * i as f32, 0.2); }
            self.tell(["", "Soft as a cloud! Two more tufts", "So fluffy! One more tuft", "Enough fluff! Now to the lamp"][n.min(3)]);
        }
    }

    // ---- the cocoon ----
    pub(super) fn cocoon_start(&mut self) {
        self.set(Act::Cocoon); self.page = 0; self.path.hush(); self.fun.mopes_home(); self.day = LIGHT[0][0]; self.world.refresh(); self.path.lesson = 0; self.path.lesson_n = 0.; self.path.stir = 0.; self.cut = true; self.fade = 0.8; self.pos = self.nest_spot(); self.vel = V3::default(); self.grounded = true;
        // Gale will be here when it is over.
        self.steed = self.by_tower_at(GALE_UP); self.steed_to = self.steed; self.steed_yaw = 0.15;
        self.tell("Round and round, soft and warm..."); for n in 0..3 { self.synth.play(Tone::Flute, SCALE[n], 0., 1.2 + n as f32, 0.12); }
    }
    /// A place on the mound of the tower: which way from it, and how far. The mound is steep, so the guests stand round it, not in front.
    fn by_tower_at(&self, (a, r): (f32, f32)) -> V3 { let (x, z) = (TOWER.x + sin(a) * r, TOWER.z + cos(a) * r); v3(x, self.world.floor(x, z), z) }
    /// How warm the player has made it.
    fn warmed(&self) -> f32 { clamp(self.path.lesson_n * 0.05, 0., 1.) }
    pub(super) fn cocooning(&mut self, dt: f32, any: bool) {
        let was = scene(self.act_t - dt).0; let heart = self.nest_spot() + v3(0., LOW + 0.8, 0.); let last = scene(self.act_t).0;
        self.path.stir = (self.path.stir - dt * 1.6).max(0.);
        if any && last < OPEN && self.act_t > 5. {
            if self.path.lesson_n < HURRY { self.path.lesson_n += 1.; self.act_t += NUDGE; } self.path.stir = 1.; let c = self.wing(); self.burst(heart, 3, c.lerp(rgb(0xffe0a0), 0.5), 0.8);
            let n = self.path.lesson_n as usize % 5; self.synth.play(Tone::Chime, SCALE[n] * 0.5, 0., 0.9, 0.12);
        }
        let (k, t) = scene(self.act_t); let base = self.nest_spot();
        { let [a, b] = LIGHT[k]; let to = if k == 0 { ENDS[0] } else if k < OPEN { ENDS[k] - ENDS[k - 1] } else { 5. }; self.day = lerp(a, b, clamp(t / to, 0., 1.)); }
        if k != was {
            // Each visit is a small picture of its own. The dark between two of them is a few sleepy weeks.
            self.cut = true; self.fade = if k == OPEN { 0. } else { 0.95 }; if !matches!(k, 4 | OPEN) { self.world.refresh(); } if !LINES[k].is_empty() { self.tell(LINES[k]); self.msg_t = 4.; }
            match k {
                3 => self.synth.play(Tone::Blip, 700., -400., 0.5, 0.1),
                4 => { let n = (self.world.season + 1) & 3; self.world.set_season(n, base); self.msg_t = 0.; for (i, n) in [0usize, 2, 3, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 2. + 0.4 * i as f32, 0.12); } }
                6 => for n in [3usize, 4] { self.synth.play(Tone::Blip, SCALE[n] * 2., 300., 0.12, 0.1); },
                7 => self.synth.play(Tone::Whale, 90., 25., 2.6, 0.25),
                OPEN => self.cocoon_opens(),
                _ => {}
            }
        }
        self.vel = V3::default(); self.speed = 0.; self.grounded = true; self.idle = 0.;
        match k {
            0 => {
                self.yaw = wrap_angle(self.yaw + dt * 5.2 * smooth(6.6, 4.6, t)); self.pos = base + v3(0., (LOW + 0.1) * smooth(0.2, 3.2, t), 0.);
                if self.rng.f() < dt * 16. && t < 6. { let a = self.t * 6.; self.part(base + v3(sin(a) * 0.9, 0.4 + 0.25 * t, cos(a) * 0.9), v3(-sin(a) * 0.9, 0.2, -cos(a) * 0.9), rgb(0xfff4e2), 0.8, 0.); }
                if self.act_t >= 5.2 && self.act_t - dt < 5.2 { self.tell("Any key keeps it warm, like the egg!"); }
            }
            8 if self.rng.f() < dt * (2. + 8. * t) => { let c = self.wing(); self.burst(heart, 2, c, 0.8 + 0.3 * t); if self.rng.f() < 0.5 { self.synth.play(Tone::Blip, 300. + 200. * t, 200., 0.08, 0.12); } }
            OPEN => {
                // Out she comes: up out of the petals, once round with wide wings, and down onto the grass.
                let (s, c) = (sin(0.95), cos(0.95)); let out = 1.5 * smooth(2.4, 6., t); let (x, z) = (SPOT.x + s * out, SPOT.z + c * out); let y = lerp(base.y, self.world.floor(x, z), out / 1.5);
                self.pos = v3(x, y + (LOW + 0.1) * smooth(6.3, 4.6, t) + 0.3 * smooth(0.5, 2.2, t) * smooth(6.4, 4.4, t), z); self.yaw = wrap_angle(VIEW[OPEN][0] - 0.2 + TAU * smooth(3.3, 5.9, t)); self.happy = 1.; self.flap = 0.;
                if t >= 1.1 && t - dt < 1.1 { self.say("Oh! OH! Look at those WINGS!", ""); self.msg_t = 4.4; for (i, n) in [0usize, 2, 3, 4].into_iter().enumerate() { self.synth.play(Tone::Chime, SCALE[n], 0., 2. + 0.5 * i as f32, 0.2); } }
                if self.rng.f() < dt * 14. { let a = self.rng.f() * TAU; let c = self.wing(); let q = self.pos + v3(cos(a), 1.1, sin(a)); self.part(q, v3(0., -0.4, 0.), c, 1.2, 0.); }
            }
            _ => self.pos = base,
        }
        if self.act_t < SLEEP { return; }
        self.set(Act::Free); self.cam_yaw = VIEW[OPEN][0] - 0.35 + PI; self.steed = self.by_tower_at(GALE_UP); self.steed_to = self.steed; self.steed_yaw = 0.15; self.steed_speed = 0.; self.safe = self.pos; self.love(1., 4.); self.flap = 1.; self.then("A whole season went by while you slept"); self.then("Now you are big enough for the wind");
    }
    /// The moment it opens. From here on the pet is grown, whatever happens to the power.
    fn cocoon_opens(&mut self) {
        self.stage = 3; self.path.fluff = 0; self.path.woke = 0x8000; self.days = (self.days + 7) % 21; self.gift = 0; self.grow = 0.; self.tummy = self.tummy.max(0.6); self.joy = 1.; self.energy = 1.; self.dirty = true;
        let q = self.nest_spot() + v3(0., LOW + 0.9, 0.); let c = self.wing(); self.burst(q, 40, c, 2.6); self.burst(q, 24, rgb(0xfff6e0), 1.8); self.synth.play(Tone::Whale, 200., 120., 1.4, 0.2);
    }

    // ---- the first good morning ----
    /// Everyone has something to say about the wings, once. True when they have just said it.
    pub(super) fn greet(&mut self, who: u8) -> bool {
        if self.path.woke & 0x8000 == 0 || self.path.woke >> who & 1 == 1 { return false; }
        self.path.woke |= 1 << who; self.happy = 2.; self.joy = (self.joy + 0.05).min(1.); self.flap = 1.;
        self.tell(["Look at your wings! Class, come see!", "Such wings! May I measure them?", "Whoa! You will need bigger bread!", "Good morning, big one! I kept watch", "Gale nuzzles your wings. So soft!", "Look at YOU! And look at my sapling!", "You slept a whole season, sleepyhead!", "Ooh! They shimmer when you turn", "That breeze was YOU? Do it again!", "Ahoy! Those wings are proper sails!", "Little Tuft grew too! But not like YOU"][who as usize]); true
    }
    /// The same for the neighbours who live in the lands.
    pub(super) fn greet_land(&mut self, r: usize, chat: bool) -> bool {
        if self.path.woke & 0x8000 == 0 || !self.done(r) { return false; }
        match r { THISTLE if self.crumb_near() => self.greet(5), THISTLE => (0..3).find(|k| self.by(FOLKS[*k], 2.1)).map_or(false, |k| self.greet(6 + k as u8)), GLASS if chat => self.greet(9), WOOD if chat => self.greet(10), _ => false }
    }

    /// Test hooks: tufts in the bag, the cocoon begun, the lamp tried, somebody just woken up; seconds into the cocoon, or -1.
    pub fn setup_fluff(&mut self, n: u8) { self.path.fluff = n; self.tummy = 1.; self.energy = 1.; }
    pub fn setup_growing(&mut self, what: u8) { match what { 0 => self.cocoon_start(), 1 => self.try_lamp(), _ => self.path.woke = 0x8000 } }
    pub fn setup_body(&mut self, tummy: f32, energy: f32) { self.tummy = tummy; self.energy = energy; }
    pub fn watched(&self) -> bool { self.watching() }
    /// Whether E would do something of its own for somebody standing here.
    pub fn busy_at(&mut self, x: f32, z: f32) -> bool { let was = self.pos; self.pos = v3(x, self.world.floor(x, z), z); self.steed = v3(0., 0., 0.); let n = self.near(); self.pos = was; n != Near::None }
    pub fn said(&self) -> &str { core::str::from_utf8(&self.msg[..self.msg_n]).unwrap_or("") }
    pub fn cocoon_time(&self) -> f32 { if self.act == Act::Cocoon { self.act_t } else { -1. } }

    // ---- drawing ----
    /// The Keeper is somewhere else while others visit, but back at the usual place for the opening.
    pub(super) fn keeper_out(&self) -> bool { self.act == Act::Cocoon && scene(self.act_t).0 < OPEN }
    /// Pictures of their own, without the bars and hints.
    pub(super) fn watching(&self) -> bool { self.page == 0 && self.room == 0 && (self.act == Act::Cocoon || self.path.flick < GAZE) }
    /// The words under a picture: below it when what matters is up high.
    pub(super) fn cocoon_words(&self, g: &mut Gfx) {
        if self.act != Act::Cocoon || !matches!(scene(self.act_t).0, 7 | OPEN) { self.message(g); return; } if self.msg_t <= 0. { return; }
        let s = core::str::from_utf8(&self.msg[..self.msg_n]).unwrap_or(""); let y = 119 + (smooth(0.4, 0., self.msg_t) * 14.) as i32; let w = s.len() as i32 * 6 + 14; g.panel((240 - w) / 2, y - 4, w, 15); g.text_c(s, y, 1, rgb(0xffd878));
    }
    /// Whether the Keeper's little lantern burns: it was out until a small sunrise lit it.
    pub(super) fn lantern(&self) -> bool { self.can(SUN) }
    #[inline(never)]
    pub(super) fn draw_cocoon(&mut self, g: &mut Gfx, night: f32) {
        if self.path.flick < BURN + 2.5 { self.draw_flicker(g); }
        if self.can(SUN) && self.path.shine > SHINE - 3. { self.draw_lit(g); }
        let eye = g.eye; let far = |c: V3, r: f32| flat(c, eye) < r * r;
        if far(TOWER, 40.) { #[cfg(feature = "mono")] { let end = self.nest_spot() + v3(0., LOW + TALL + 0.5, 0.); if g.sees(end, 1.2) { show(g, 96, 0, 200, &M::trans(end), &mut |g| self.draw_hook(g)); } } #[cfg(not(feature = "mono"))] self.draw_hook(g); if self.act == Act::Cocoon { self.draw_spin(g, night); } }
        if self.scene == Scene::Title { return; }
        // The Playdate films what stands here: the sapling in six poses, swaying, and the thistles now and then.
        #[cfg(feature = "mono")] if far(SAPLING, 55.) { let c = SAPLING; let p = v3(c.x, self.world.seat(g, v3(c.x, self.world.floor(c.x, c.z), c.z)), c.z);
            if self.stage == 3 { self.draw_sapling(g); } else if g.sees(p + v3(0., 1.4, 0.), 1.9) { let d = flat(p, g.eye); if d < 625. { shadow(g, p + v3(0., 0.05, 0.), 0.35, 0.8); }
                let was = self.t; let (n, t) = crate::reel::to_and_fro(was, 4.488, 6); pose(g, 97, 0, n, &M::trans(p), &mut |g| { self.t = t; self.draw_sapling(g); }); self.t = was; } }
        #[cfg(feature = "mono")] for k in 0..3 { let c = TUFT_AT[k]; if far(c, 38.) { let p = v3(c.x, self.world.floor(c.x, c.z), c.z); let p = v3(p.x, self.world.seat(g, p), p.z); if !g.sees(p + v3(0., 1., 0.), 2.2) { continue; }
            let mine = self.wants_cocoon() && self.path.fluff < TUFTS; let here = mine && self.path.fluff as usize == k; show(g, 93 + k as u32, self.path.fluff as u32 | (mine as u32) << 4 | ((night * 8.) as u32) << 5, if here && self.path.stir > 0. { 1 } else if here { 2 } else { 8 }, &M::trans(p), &mut |g| self.draw_thistle(g, k, night)); } }
        #[cfg(not(feature = "mono"))] { if far(SAPLING, 55.) { self.draw_sapling(g); }
        for k in 0..3 { if far(TUFT_AT[k], 38.) { self.draw_thistle(g, k, night); } } }
        if self.wants_cocoon() && self.path.fluff > 0 && self.act == Act::Free && !self.mount && self.room == 0 { let m = back(self); for i in 0..self.path.fluff.min(3) as usize { let f = i as f32; let q = m.at(v3(0.09 * (f - 1.), 0.05 + 0.02 * sin(self.t * 3. + f), 0.1 - 0.1 * f)); fur(g, &q, v3(0.13, 0.12, 0.13), rgb(0xfff4e4), 6, 4, 0.25); } }
    }
    #[inline(never)]
    fn draw_flicker(&self, g: &mut Gfx) {
        let k = self.flicker(); let f = self.path.flick; let o = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 3.26, TOWER.z); let c = self.wing(); let mid = o + v3(0., 0.3, 0.);
        g.fade(0.42 * smooth(0., 0.4, f) * smooth(BURN + 1., BURN, f), rgb(0x1a1440));
        if k > 0.01 {
            cone(g, &M::trans(o), 0.52, 0.52, 0.6, 7, c.lerp(rgb(0xffffff), 0.35 * k), k); g.glow(mid, 1.0 + 0.6 * k, rgb(0xfff4dc) * (0.7 * k)); g.glow(mid, 3.4 * k + 0.6, c * (0.75 * k)); let c = c * (0.34 * k);
            for i in 0..6 { let a = i as f32 * TAU / 6. + 0.5 * f; let d = v3(cos(a), 0.12 * sin(a * 2.), sin(a)); let w = v3(-d.z, 0., d.x) * 0.9; let e = mid + d * (3. + 3. * k); let (p, q, r) = (g.project(mid, c), g.project(e + w, V3::default()), g.project(e - w, V3::default())); g.tri::<ADD>(p, q, r, false); }
            // The light answers the wings.
            g.glow(self.pos + v3(0., 0.7, 0.), 1.1, self.wing() * (0.4 * k));
        } else if f > BURN {
            // The last ember, and a curl of smoke.
            let u = f - BURN; g.glow(mid, 0.5, c * (0.5 * smooth(1.6, 0., u))); for i in 0..5 { let v = u * 0.8 - i as f32 * 0.22; if v > 0. && v < 1.6 { let q = mid + v3(0.3 * sin(v * 4. + 1.), 1.3 + v * 0.8, 0.); let s = g.project(q, V3::default()); if s.w > 0. { g.disc(s.x, s.y, (1.5 + 2.2 * v) * SF, g.env.horizon * 0.8, 2, s.w as u16); } } }
        }
    }
    /// The moment the Keeper's lantern wakes up.
    #[inline(never)]
    fn draw_lit(&self, g: &mut Gfx) {
        let kp = v3(KEEPER.x, self.world.floor(KEEPER.x, KEEPER.z), KEEPER.z); let d = self.pos - kp; if d.dot(d) > 30. { return; } let u = SHINE - self.path.shine; let k = smooth(0., 0.25, u) * smooth(3., 0.8, u);
        let p = M::trans(kp).ry(atan2(d.x, d.z)).pt(v3(-0.26, 0.36, 0.25)); g.glow(p, 0.6 + 0.9 * k, rgb(0xffc870) * (0.9 * k));
        for i in 0..6 { let a = i as f32 * 1.047 + u; let r = 0.25 + 0.5 * u; g.dot(p + v3(r * cos(a), 0.4 * u + 0.1 * sin(a * 3.), r * sin(a)), 2, rgb(0xffe6a0)); }
    }
    /// An iron hook on the tower wall.
    #[inline(never)]
    fn draw_hook(&self, g: &mut Gfx) {
        let y = self.world.floor(TOWER.x, TOWER.z); let base = self.nest_spot(); let end = v3(base.x, base.y + LOW + TALL + 0.5, base.z); let o = v3(base.x - TOWER.x, 0., base.z - TOWER.z).norm(); let wall = v3(TOWER.x, 0., TOWER.z) + o * 0.85;
        if !g.sees(end, 1.2) { return; } let iron = rgb(0x4e4650); tube(g, &M::trans(V3::default()), OPAQUE, 5, 2, 1, &[v3(wall.x, y + 2.3, wall.z), v3(wall.x, y + 2.35, wall.z) + o * 0.4, end + v3(0., 0.16, 0.) - o * 0.15, end + o * 0.02 + v3(0., 0.05, 0.), end], &[0.06, 0.05, 0.045, 0.035, 0.02], 1., &|_| iron);
    }
    /// A tall thistle; the next one carries the tuft.
    #[inline(never)]
    fn draw_thistle(&self, g: &mut Gfx, k: usize, night: f32) {
        let c = TUFT_AT[k]; let p = v3(c.x, self.world.floor(c.x, c.z), c.z); let p = v3(p.x, self.world.seat(g, p), p.z); if !g.sees(p + v3(0., 1., 0.), 2.2) { return; } let d = flat(p, g.eye); let near = if d < 100. { 0 } else if d < 400. { 1 } else { 2 };
        let (green, pale) = (rgb(0x6d8a5a), rgb(0x9fb488)); let sway = 0.05 * sin(self.t * 1.3 + k as f32 * 2.); let top = p + v3(sway, 1.16, 0.04 * sin(self.t * 1.1 + k as f32));
        tube(g, &M::trans(V3::default()), OPAQUE, 5, 0, near, &[p - v3(0., 0.1, 0.), p + v3(0.03, 0.55, 0.02), top], &[0.05, 0.036, 0.03], 1., &|i| if i == 0 { green * 0.8 } else { green });
        if d < 700. { for i in 0..5 { let a = i as f32 * 2.4 + k as f32; let (s, c) = (sin(a), cos(a)); let r = p + v3(0., 0.06 + 0.17 * i as f32, 0.); let long = 0.62 - 0.08 * i as f32; leaf(g, r, r + v3(s * long, 0.16 + 0.03 * i as f32, c * long), v3(c, 0., -s), 0.09, v3(0., 0.12, 0.), green, pale); } }
        // A second flower keeps its purple.
        let bud = p + v3(0.24, 0.9, 0.08); tube(g, &M::trans(V3::default()), OPAQUE, 4, 0, near, &[p + v3(0.03, 0.55, 0.02), p + v3(0.18, 0.7, 0.06), bud], &[0.028, 0.024, 0.022], 1., &|_| green); let head = |g: &mut Gfx, q: V3, s: f32, c: V3| { ell(g, &M::trans(q), v3(0.12, 0.13, 0.12) * s, green * 1.05, 6, 4, 0.); cone(g, &M::trans(q + v3(0., 0.06, 0.) * s), 0.075 * s, 0.15 * s, 0.13 * s, 6, c, 0.05); };
        let ink = rgb(0xb06ac0); head(g, bud, 0.85, ink);
        let mine = self.wants_cocoon() && self.path.fluff < TUFTS; if mine && self.path.fluff as usize != k || !mine { let gone = mine && (self.path.fluff as usize) > k; head(g, top, 1., if gone { pale * 0.9 } else { ink }); if !(mine && !gone) { return; } }
        let here = mine && self.path.fluff as usize == k; if here { ell(g, &M::trans(top), v3(0.12, 0.13, 0.12), green * 1.05, 6, 4, 0.); }
        let q = if here { self.tuft_at() } else { top + v3(0., 0.24, 0.) }; tuft(g, q, if here { 1. } else { 0.8 }, self.t + k as f32, d, night);
        if here { g.glow(q, 0.85 + 0.1 * sin(self.t * 2.5), rgb(0xfff0d0) * (0.22 + 0.16 * night)); }
    }
    /// Crumb's sapling, tied to a stick; after the cocoon, a small tree in blossom.
    #[inline(never)]
    fn draw_sapling(&mut self, g: &mut Gfx) {
        let c = SAPLING; let p = v3(c.x, self.world.seat(g, v3(c.x, self.world.floor(c.x, c.z), c.z)), c.z); if !g.sees(p + v3(0., 1.4, 0.), 1.9) { return; } let d = flat(p, g.eye); let near = if d < 144. { 0 } else if d < 500. { 1 } else { 2 }; let t = self.t; let o = M::trans(p); let bark = rgb(0x8c6a50);
        let filmed = MONO && self.stage < 3;
        if d < 625. && !filmed { shadow(g, p + v3(0., 0.05, 0.), if self.stage == 3 { 0.9 } else { 0.35 }, 0.8); }
        ell(g, &o.at(v3(0., 0.02, 0.)), v3(0.42, 0.09, 0.42), rgb(0x7a5a40), 8, 3, 0.);
        if self.stage < 3 {
            let s = 0.05 * sin(t * 1.4); let top = v3(0.05 + s, 0.98, 0.02); let green = rgb(0x86b85a);
            tube(g, &o, OPAQUE, 5, 2, near, &[v3(0., 0., 0.), v3(0.03, 0.45, 0.), top], &[0.032, 0.024, 0.01], 1., &|_| bark.lerp(green, 0.35));
            tube(g, &o, OPAQUE, 4, 2, near, &[v3(-0.13, -0.05, 0.05), v3(-0.11, 0.72, 0.03)], &[0.02, 0.018], 1., &|_| rgb(0xa08058));
            if d < 300. { ell(g, &o.at(v3(-0.05, 0.52, 0.03)), v3(0.1, 0.035, 0.06), rgb(0xd8604a), 6, 3, 0.05); }
            for i in 0..6 { let a = i as f32 * 2.4; let (sa, ca) = (sin(a), cos(a)); let r = p + v3(0.03 + s * 0.6, 0.55 + 0.085 * i as f32, 0.); let l = 0.34 - 0.02 * i as f32; leaf(g, r, r + v3(sa * l, 0.1, ca * l), v3(ca, 0., -sa), 0.085, v3(0., 0.06, 0.), green, rgb(0xb4d48a)); }
            return;
        }
        // Painted like the other trees of the land, only smaller, and always in blossom.
        let (w, pet) = (&mut self.world, self.pos + v3(0., 0.6, 0.)); let was = (w.prev, w.season); (w.prev, w.season) = (0, 0); w.tree(g, 3, 60_000, p - v3(0., 0.05, 0.), 0.6, t, pet); (w.prev, w.season) = was;
        if d < 300. { let c = o.at(v3(0., 0.5, 0.)); ell(g, &c, v3(0.1, 0.04, 0.1), rgb(0xd8604a), 7, 3, 0.05); }
        if d < 300. { for i in 0..5 { let u = t * 0.14 + i as f32 * 0.37; let u = u - floor(u); let a = i as f32 * 2.1; g.dot(p + v3(0.8 * cos(a) + 0.3 * sin(u * 9.), 1.9 * (1. - u) + 0.05, 0.8 * sin(a) + 0.4 * u), 1, rgb(0xffc4d8)); } }
    }

    /// The whole scene beside the tower, pet and guests included.
    #[inline(never)]
    fn draw_spin(&self, g: &mut Gfx, night: f32) {
        let (k, u) = scene(self.act_t); let t = self.t; let base = self.nest_spot(); let w = self.act_t; let az = VIEW[k][0]; let put = |g: &Gfx, p: V3| v3(p.x, self.world.seat(g, p), p.z);
        // The pet itself, while it can be seen.
        if k == 0 && u < 6.2 || k == OPEN {
            let mut pose = self.pose(night); let y = self.world.floor(self.pos.x, self.pos.z); let h = self.pos.y - y; shadow(g, v3(self.pos.x, y + 0.05, self.pos.z), 0.55 * stage_scale(self.stage), recip(1. + h));
            pose.speed = 0.; pose.air = 0.; pose.blink = 0.; pose.happy = 1.; if k == 0 { pose.sleep = smooth(4.2, 5.6, u); } else { pose.air = 0.8 * smooth(0.5, 1.6, u) * smooth(6.4, 5.4, u); pose.flap = 0.46 * smooth(0.8, 2.4, u) * smooth(6.9, 6.3, u); pose.t = 0.004 + 0.13 * (u - 2.9).max(0.); pose.night = 1.; pose.wing = pose.wing * 1.35; pose.sleep = smooth(0.9, 0.2, u); }
            let s = if k == 0 { 1. - 0.28 * smooth(1.2, 3., u) - 0.22 * smooth(3.8, 5., u) } else { 0.35 + 0.65 * smooth(0.1, 1.2, u) }; let tuck = if k == 0 { 0.42 * smooth(3.6, 5., u) } else { 0.5 * smooth(1.1, 0.2, u) }; let was = (g.env.gnd_amb, g.env.sky_amb); if k == OPEN { let f = 1. + 0.2 * smooth(0.5, 1.5, u) * smooth(7., 5.5, u); g.env.gnd_amb = was.1 * f; g.env.sky_amb = was.1 * f; } let rear = if k == OPEN { 0.36 * smooth(0.9, 2.2, u) * smooth(5.9, 4.9, u) } else { 0. }; lumkin(g, M::trans(self.pos + v3(0., tuck, 0.)).ry(self.yaw).at(v3(0., 0.45, 0.)).rx(-rear).at(v3(0., -0.45, 0.)).scale(v3(s, s, s)), &pose); (g.env.gnd_amb, g.env.sky_amb) = was;
        } else { shadow(g, base + v3(0., 0.05, 0.), 0.5, 0.7); }
        let warm = self.warmed(); let beat = smooth(0., 1., self.path.stir); let shut = if k == 0 { smooth(0.6, 6.4, u) } else { 1. };
        let shake = if k == 8 { (0.02 + 0.05 * u) * sin(t * 31.) } else { 0. }; let lean = 0.03 * sin(t * 1.1) + 0.05 * beat * sin(t * 13.) + shake; let open = if k == OPEN { smooth(0., 1.8, u) } else { 0. };
        let lit = if k == OPEN { 0.6 - 0.32 * open } else { (0.44 + 0.28 * warm + 0.04 * night + 0.05 * sin(t * 2.1)) * smooth(2.5, 6., w) + 0.3 * beat + if k == 8 { 0.12 * u } else { 0. } };
        if g.sees(base + v3(0., 1.2, 0.), 1.9) { self.shell(g, base, shut, lean, open, clamp(lit, 0., 0.92), if k == OPEN { smooth(6.4, 4.4, u) } else { 1. }); }
        let halo = lit * if k == OPEN { 1.4 * (1. - open) } else { 0.55 + 0.25 * night }; if halo > 0.03 { let c = self.wing().lerp(rgb(0xffdca0), 0.45); g.glow(base + v3(0., LOW + 0.85, 0.), 1.5 + 0.5 * beat, c * halo.min(1.)); }
        if k == OPEN && u < 1.4 { g.glow(base + v3(0., LOW + 0.9, 0.), 1. + 3. * u, rgb(0xfff2d8) * smooth(1.4, 0., u)); }
        // What earlier guests left behind, and Gale, who stays.
        if w > ENDS[2] && k != 7 || k == 7 && w > 0. { let p = put(g, self.by_tower_at(if k == OPEN { GALE_UP } else { GALE_AT })); if k != OPEN { gale(g, p, t); } else { steed(g, M::trans(p).ry(self.steed_yaw), 0., 0., false, false, t); } }
        if w > ENDS[4] && k < OPEN { let p = put(g, self.by_tower_at((0.62, 2.05))); let hot = k == 5; cone(g, &M::trans(p + v3(0., 0.02, 0.)), 0.2, 0.26, 0.05, 8, rgb(0xb8c4c0), 0.); bun(g, &M::trans(p + v3(0., 0.15, 0.)), 1., night); if hot { steam(g, p + v3(0., 0.25, 0.), 0.8, 1., t); } }
        if w > ENDS[5] && k < OPEN { self.tucked(g, base, lean, if k == 6 { smooth(0.6, 3.2, u) } else { 1. }); }
        // The guests come in from the side.
        let come = 0.8 * smooth(1.1, 0., u); let step = abs(sin(u * 9.)) * 0.05 * smooth(1.2, 0.9, u);
        match k {
            1 => { let p = put(g, self.by_tower_at((1.62 + come, 2.05))); shadow(g, p + v3(0., 0.05, 0.), 0.4, 0.9); keeper(g, M::trans(p + v3(0., step, 0.)).ry(az - 0.8 + 0.1 * sin(t * 0.8)), t, 0., night.max(0.4)); }
            2 => { let p = put(g, self.by_tower_at((1.6 + come, 2.0))); shadow(g, p + v3(0., 0.05, 0.), 0.4, 0.9); person(g, M::trans(p + v3(0., step, 0.)).ry(az - 0.8 + 0.06 * sin(t * 1.4)), t, 0., rgb(0x5a8a6a), rgb(0x3a2a24), rgb(0x9a6a48), 0); }
            5 => { let p = put(g, self.by_tower_at((0.14 - come, 2.05))); crumb(self, g, p + v3(0., step, 0.), 9., night); }
            6 => for i in 0..3 { let (a, r) = [(1.5f32, 2.0f32), (0.9, 1.72), (0.38, 2.0)][i]; let a = if i == 1 { a } else { a + 0.12 * sin(t * 1.9 + i as f32 * 2.) }; let p = put(g, self.by_tower_at((a, r))); let p = if i == 1 { base + v3(0., LOW + TALL - 0.04, 0.) } else { p }; let look = atan2(base.x - p.x, base.z - p.z); let look = look + wrap_angle(az - look) * 0.45; if i != 1 { shadow(g, p + v3(0., 0.04, 0.), 0.22, 0.7); } let hop = if i == 1 { 0. } else { 0.16 * abs(sin(t * 5. + i as f32 * 1.3)) }; wood::puff(g, M::trans(p + v3(0., hop, 0.)).ry(look).scale(v3(1.35, 1.35, 1.35)), i, t, 9.); },
            7 => self.draw_peek(g, u, night),
            _ => {}
        }
    }
    /// The Great Mope, asleep on the roof of the tower. One eye opens, looks, and closes again.
    #[inline(never)]
    fn draw_peek(&self, g: &mut Gfx, u: f32, night: f32) {
        let t = self.t; let p = v3(TOWER.x, self.world.floor(TOWER.x, TOWER.z) + 5.5 + 0.05 * sin(t * 1.2), TOWER.z); let body = rgb(0x9a86e0); let m = M::trans(p).ry(VIEW[7][0] + 0.12).rx(0.42).rz(0.06); mope(g, m, 1.5, body, 0., 0.3 + 0.1 * night, t * 0.5);
        let skin = rgb(0x5c5674).lerp(body, 0.38); let m = m.scale(v3(1.5, 1.5, 1.5)); let wide = smooth(0.9, 1.5, u) * smooth(3.9, 3.4, u);
        for (x, o) in [(-0.33f32, 0f32), (0.33, wide)] { let shut = 1. - o; ell(g, &m.at(v3(x, 0.17 + 0.17 * o, 0.735 + 0.02 * shut)), v3(0.225, 0.06 + 0.2 * shut, 0.15), skin * 0.86, 8, 5, 0.42 + 0.1 * night); if shut > 0.4 { for i in 0..4 { let a = |i: f32| v3(x + 0.05 * (i - 2.), 0.02 + 0.014 * (i - 2.) * (i - 2.), 0.9); let (a, b) = (m.pt(a(i as f32)), m.pt(a(i as f32 + 1.))); line(g, a, b, 0.022, v3(0., 1., 0.), rgb(0x2a2140)); } } }
    }
    /// The silk itself: closed up to `shut`, tipped by `lean`, falling open in six petals.
    #[inline(never)]
    fn shell(&self, g: &mut Gfx, base: V3, shut: f32, lean: f32, open: f32, lit: f32, left: f32) {
        const N: usize = 9; const SEG: usize = 12; const AT: [f32; N] = [0., 0.05, 0.16, 0.32, 0.5, 0.67, 0.81, 0.92, 1.];
        let wide = |v: f32| { let i = AT.iter().position(|a| v <= *a).unwrap_or(N - 1).max(1); const R: [f32; N] = [0.03, 0.18, 0.35, 0.47, 0.49, 0.41, 0.27, 0.12, 0.035]; lerp(R[i - 1], R[i], (v - AT[i - 1]) / (AT[i] - AT[i - 1])) };
        let hook = base + v3(0., LOW + TALL + 0.5, 0.); let foot = LOW * (1. - 0.75 * open); let o = M::trans(if open > 0. { base + v3(0., foot, 0.) } else { hook }).rz(lean).rx(lean * 0.6); let low = if open > 0. { 0. } else { -TALL - 0.5 };
        let silk = rgb(0xf6ecdc).lerp(self.wing(), 0.14); let core = self.wing().lerp(rgb(0xffe2a8), 0.55); let size = if open > 0. { lerp(0.03, 1., left) } else { 1. }; let was = (g.env.sky_amb, g.env.gnd_amb); g.env.sky_amb = was.0 * 1.25; g.env.gnd_amb = was.0.lerp(was.1, 0.4);
        // One corner: at height `v`, on side `j`, belonging to petal `q`.
        let at = |g: &Gfx, v: f32, j: usize, q: usize| {
            let (c, s) = CIRCLE[SEG][j % SEG]; let r = wide(v); let slope = (wide((v - 0.06).max(0.)) - wide((v + 0.06).min(1.))) / (0.12 * TALL); let (mut p, mut n) = (v3(c * r, v * TALL, s * r), v3(c, slope, s).norm());
            if open > 0. { let (uc, us) = CIRCLE[SEG][(q * 2 + 1) % SEG]; let a = open * (0.2 + 0.72 * v); let (ca, sa) = (cos(a), sin(a)); let turn = |p: V3| { let x = p.x * uc + p.z * us; let (nx, ny) = (x * ca + p.y * sa, p.y * ca - x * sa); v3(p.x + uc * (nx - x), ny, p.z + us * (nx - x)) }; p = turn(p) * size; n = turn(n); }
            let p = o.pt(p + v3(0., low, 0.)); let n = o.dir(n); let see = n.dot((g.eye - p).norm()); let weave = 0.93 + 0.07 * sin(v * 34. + j as f32 * 2.6); let face = clamp(abs(see), 0., 1.);
            // Silk lets the warmth through where one looks straight at it, and has a bright rim.
            let c = g.shade(p, if see < 0. && open > 0. { n * -1. } else { n }, silk * weave * (0.9 + 0.12 * (1. - face))); g.project(p, c.lerp(g.fog(p, core), clamp(lit * (0.25 + 0.95 * face * face), 0., 0.95)))
        };
        for q in 0..SEG / 2 { for j in q * 2..q * 2 + 2 {
            let mut lo = [at(g, 0., j, q), at(g, 0., j + 1, q)];
            for i in 1..N { if AT[i - 1] >= shut { break; } let v = AT[i].min(shut); let hi = [at(g, v, j, q), at(g, v, j + 1, q)]; let cull = open <= 0. && shut >= 1.; g.tri::<OPAQUE>(lo[0], hi[0], hi[1], cull); g.tri::<OPAQUE>(lo[0], hi[1], lo[1], cull); lo = hi; }
        } }
        if open > 0. { (g.env.sky_amb, g.env.gnd_amb) = was; return; }
        // Threads wound round it, and the one it hangs by. While it is being wound, the last turn is still loose.
        let thread = |g: &mut Gfx, a: V3, b: V3, n: V3, k: f32| { let v = clamp(n.dot((g.eye - a).norm()), 0., 1.); let c = g.shade(a, n, silk * k).lerp(g.fog(a, core * k), clamp(lit * (0.25 + 0.95 * v * v), 0., 0.95)); string(g, a, b, 0.009, c); }; let turns = 8.5; let steps = (turns * 9.) as usize; let end = (shut + if shut < 1. { 0.16 } else { 0. }).min(0.97);
        let on = |i: usize| { let v = 0.04 + 0.93 * i as f32 / steps as f32; let a = v * turns * TAU + if shut < 1. { self.t * 5. } else { 0. }; let loose = 1.03 + 1.6 * (v - shut).max(0.); let r = wide(v) * loose; (v, o.pt(v3(cos(a) * r, v * TALL + low + 0.03 * sin(a * 2.), sin(a) * r)), v3(cos(a), 0., sin(a))) };
        let (_, mut p, _) = on(0); for i in 1..=steps { let (v, q, n) = on(i); if v > end { break; } if n.dot(g.eye - q) > 0. || v > shut { thread(g, p, q, n, if i % 3 == 0 { 0.89 } else { 0.95 }); } p = q; }
        if shut > 0.25 { thread(g, hook, o.pt(v3(0., TALL * shut.max(0.7) + low, 0.)), v3(0., 0.4, 1.), 0.95); }
        (g.env.sky_amb, g.env.gnd_amb) = was;
    }
    /// Leaves tucked round the cocoon by the Nibs.
    fn tucked(&self, g: &mut Gfx, base: V3, lean: f32, k: f32) {
        let o = M::trans(base + v3(0., LOW + TALL + 0.5, 0.)).rz(lean).rx(lean * 0.6); let ink = [[rgb(0xa4cc62), rgb(0xcfe08c)], [rgb(0x8cc25c), rgb(0xb8d884)], [rgb(0xe8944a), rgb(0xf4c872)], [rgb(0x9cbc92), rgb(0xc8d8c0)]][self.world.season as usize];
        let was = g.env.sky_amb; g.env.sky_amb = was * 1.7;
        for i in 0..14 { if i as f32 >= k * 14. { break; } let row = i / 7; let a = i as f32 * 0.8976 + 0.45 * row as f32 + 0.3; let (s, c) = (sin(a), cos(a)); let (y0, y1) = [(0.26, 0.74), (0.04, 0.46)][row]; let (r0, r1) = [(0.41, 0.56), (0.17, 0.54)][row]; let low = -TALL - 0.5;
            leaf(g, o.pt(v3(s * r0, y0 + low, c * r0)), o.pt(v3(s * r1, y1 + low, c * r1)), o.dir(v3(c, 0., -s)), 0.115, o.dir(v3(s, 0., c)) * 0.05, ink[i & 1] * 1.1, ink[1]); }
        g.env.sky_amb = was;
    }
}
/// A thin thread of silk from `a` to `b`, turned towards the viewer.
fn line(g: &mut Gfx, a: V3, b: V3, w: f32, n: V3, c: V3) { let c = g.shade(a, n, c); string(g, a, b, w, c); }
fn string(g: &mut Gfx, a: V3, b: V3, w: f32, c: V3) {
    let v = (g.eye - a).norm(); let z = (a - g.eye).dot(g.fw).max(0.5); let w = w.max(0.6 * SF * z / g.focal); let s = (b - a).cross(v).norm() * w; let o = v * 0.012;
    let (p, q, r, t) = (g.project(a + o + s, c), g.project(a + o - s, c), g.project(b + o - s, c), g.project(b + o + s, c)); g.tri::<OPAQUE>(p, q, r, false); g.tri::<OPAQUE>(p, r, t, false);
}
/// A ball of thistle fluff: a soft heart inside a cloud of fine down, light on its tips.
fn tuft(g: &mut Gfx, p: V3, s: f32, t: f32, d: f32, night: f32) {
    let c = rgb(0xfff4e2); let deep = c.lerp(rgb(0xd8b8c8), 0.45); let near = d < 260.; let r = if near { 0.13 } else { 0.21 } * s; fur(g, &M::trans(p).ry(t * 0.3), v3(r, r * 0.95, r), if near { deep } else { c }, 7, 4, 0.2 + 0.2 * night); if !near { return; }
    for i in 0..26 { let u = 1. - (i as f32 + 0.5) / 13.; let q = sqrt(1. - u * u); let a = i as f32 * 2.4 + t * 0.3; let n = v3(q * cos(a), u, q * sin(a)); let e = p + n * (0.25 * s + 0.015 * sin(t * 3. + i as f32)); if i & 1 == 0 { line(g, p + n * (0.11 * s), e, 0.004, v3(0., 1., 0.), deep); } g.dot(e, 1 + (d < 30.) as i32, g.fog(e, c * (0.86 + 0.14 * u) * (1. - 0.3 * night))); }
}
/// Gale lying down, legs folded under her, nose near the grass.
#[inline(never)]
fn gale(g: &mut Gfx, p: V3, t: f32) {
    // The ground falls away in front of her, so she leans into it.
    let m = M::trans(p).ry(GALE_AT.0).rx(0.42).ry(1.45).at(v3(0., -0.62, 0.)); shadow(g, p + v3(0., 0.05, 0.), 0.95, 0.9); steed(g, m, 0., 0., false, false, 2.0 + 0.05 * sin(t * 0.7));
}
