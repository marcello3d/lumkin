//! Tiny synth: a breathy shell-flute, chimes, effects, wind and sparse generative music.
use crate::math::*;
pub const RATE: u32 = 16_000;
/// The five playable notes: G A B D E. Any order of them sounds pleasant.
pub const SCALE: [f32; 5] = [392.0, 440.0, 493.88, 587.33, 659.26];
#[derive(Clone, Copy, PartialEq)] pub enum Tone { Flute, Chime, Blip, Whale }
#[derive(Clone, Copy)] struct Voice { on: bool, tone: Tone, ph: f32, f: f32, df: f32, t: u32, len: u32, vol: f32 }
/// Where the pet is, as far as the music is concerned. `Land`: 0 Homelea, 1 to 7 the regions in their order in `lay.rs`, 8 the paths between them.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Tune { Title, Hatch, Land(u8), Indoors, Race, /** Somebody plays notes to be repeated: no music in the way. */ Listen, Cocoon, Ending }
/// `told`: this region's story is finished. `playing`: the player has played a note in the last three seconds.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Cue { pub tune: Tune, pub season: u8, pub night: bool, pub asleep: bool, pub riding: bool, pub told: bool, pub playing: bool }
pub struct Synth { v: [Voice; 8], next: usize, tab: [f32; 256], rng: Rng, lp: f32, wind_ph: f32, beat: u32, step: u32, pub volume: f32, pub mode: u8, pub night: bool }
impl Synth {
    pub fn new() -> Self {
        let mut tab = [0.0; 256];
        for (i, t) in tab.iter_mut().enumerate() { *t = sin(i as f32 / 256.0 * TAU); }
        Synth { v: [Voice { on: false, tone: Tone::Chime, ph: 0., f: 0., df: 0., t: 0, len: 1, vol: 0. }; 8], next: 0, tab, rng: Rng(77), lp: 0., wind_ph: 0., beat: 0, step: 0, volume: 0.7, mode: 0, night: false }
    }
    pub fn play(&mut self, tone: Tone, f: f32, glide: f32, secs: f32, vol: f32) {
        let r = RATE as f32;
        self.v[self.next] = Voice { on: true, tone, ph: 0., f: f / r * 256.0, df: glide / r / r * 256.0, t: 0, len: (secs * r) as u32 + 1, vol };
        self.next = (self.next + 1) % 8;
    }
    /// Called once a frame.
    pub fn cue(&mut self, c: Cue) { self.mode = c.season; self.night = c.night; }
    pub fn note(&mut self, n: usize) { self.play(Tone::Flute, SCALE[n % 5], 0., 0.55, 0.5); }
    fn music(&mut self) {
        self.beat += 1;
        if self.beat < if self.night { RATE * 7 / 10 } else { RATE / 2 } { return; }
        self.beat = 0; self.step += 1;
        const MODES: [[u8; 5]; 4] = [[0, 2, 4, 7, 9], [0, 2, 4, 6, 9], [0, 3, 5, 7, 10], [0, 2, 3, 7, 8]];
        let s = &MODES[self.mode as usize & 3];
        let root = [0i32, -3, 5, -5][(self.step / 8 % 4) as usize];
        if self.step % 8 == 0 { let f = semis(261.63, root); self.play(Tone::Chime, f, 0., 3.0, 0.16); }
        let p = if self.night { 0.25 } else { 0.42 };
        if self.rng.f() < p { let k = s[(self.rng.next() % 5) as usize] as i32 + 12 * (self.rng.next() % 2) as i32; self.play(Tone::Chime, semis(523.25, k), 0., 1.8, 0.09); }
    }
    pub fn render(&mut self, out: &mut [i16]) {
        for o in out.iter_mut() {
            self.music();
            let n = (self.rng.next() >> 16) as f32 / 32768.0 - 1.0;
            self.wind_ph += 0.0045; if self.wind_ph > 256.0 { self.wind_ph -= 256.0; }
            self.lp += (n - self.lp) * 0.035;
            let mut s = self.lp * (0.10 + 0.07 * self.tab[self.wind_ph as usize & 255]);
            for v in self.v.iter_mut().filter(|v| v.on) {
                let k = v.t as f32 / v.len as f32;
                let i = v.ph as i32 as usize;
                let a = self.tab[i & 255];
                let att = (v.t as f32 * 0.006).min(1.0);
                s += v.vol * match v.tone {
                    Tone::Flute => att * (1.0 - k) * (1.0 + k) * (a * 0.8 + 0.22 * self.tab[i * 2 & 255] + 0.08 * self.tab[i * 3 & 255] + n * 0.03),
                    Tone::Chime => { let e = (1.0 - k) * (1.0 - k); e * e * (a + 0.35 * e * self.tab[(v.ph * 2.76) as i32 as usize & 255]) }
                    Tone::Blip => (1.0 - k) * (a + 0.3 * self.tab[i * 2 & 255]),
                    Tone::Whale => { let e = if k < 0.3 { k * 3.3 } else { (1.0 - k) * 1.42 }; e * (a + 0.4 * self.tab[i * 2 & 255] + 0.2 * self.tab[i * 3 & 255]) }
                };
                let vib = if v.tone == Tone::Flute { 1.0 + 0.004 * self.tab[(v.t >> 3) as usize & 255] } else { 1.0 };
                v.ph += v.f * vib; if v.ph >= 25600.0 { v.ph -= 25600.0; }
                v.f += v.df; v.t += 1;
                if v.t >= v.len || v.f <= 0.0 { v.on = false; }
            }
            *o = (clamp(s * self.volume, -1.0, 1.0) * 30000.0) as i16;
        }
    }
}
pub fn semis(f: f32, n: i32) -> f32 { let mut r = f; for _ in 0..n.abs() { r *= if n > 0 { 1.0594631 } else { 0.94387431 }; } r }
