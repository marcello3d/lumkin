//! Tiny synth: the player's shell flute, chimes and effects on eight voices of their own, and the band in `music.rs` on others, so that music never cuts off a note.
//! Sound is made in blocks of 32 samples (2 ms). Everything slow (envelopes, pitch, loudness) is worked out once a block and glides in between, so nothing clicks.
use crate::math::*;
use crate::music::{Band, INSTS};
pub const RATE: u32 = 16_000;
/// The five playable notes: G A B D E. Any order of them sounds pleasant.
pub const SCALE: [f32; 5] = [392.0, 440.0, 493.88, 587.33, 659.26];
#[derive(Clone, Copy, PartialEq)] pub enum Tone { Flute, Chime, Blip, Whale }
/// Where the pet is, as far as the music is concerned. `Land`: 0 Homelea, 1 to 7 the regions in their order in `lay.rs`, 8 the paths between them.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Tune { Title, Hatch, Land(u8), Indoors, Race, /** Somebody plays notes to be repeated: no music in the way. */ Listen, Cocoon, Ending }
/// `told`: this region's story is finished. `playing`: the player has played a note in the last three seconds.
#[derive(Clone, Copy, PartialEq, Debug)] pub struct Cue { pub tune: Tune, pub season: u8, pub night: bool, pub asleep: bool, pub riding: bool, pub told: bool, pub playing: bool }

/// Samples in a block, and blocks in a second.
pub const BLOCK: usize = 32;
pub const TICKS: f32 = RATE as f32 / BLOCK as f32;
/// Hz to steps of a 32-bit phase per sample.
pub const STEP: f32 = 268_435.456;
/// Waves: one turn each in 128 points and one more, read with straight lines between them.
pub const SINE: u8 = 0; pub const FLUTE: u8 = 1; pub const WHALE: u8 = 2; pub const REED: u8 = 3; pub const STRING: u8 = 4; pub const BASS: u8 = 5; pub const NOISE: u8 = 6;
const HARM: [[f32; 9]; 6] = [
    [1., 0., 0., 0., 0., 0., 0., 0., 0.], [0.8, 0.22, 0.08, 0., 0., 0., 0., 0., 0.], [1., 0.4, 0.2, 0., 0., 0., 0., 0., 0.],
    [1., 0.06, 0.42, 0.05, 0.2, 0.03, 0.08, 0., 0.03], [1., 0.62, 0.42, 0.3, 0.22, 0.15, 0.1, 0.07, 0.05], [0.8, 0.7, 0.45, 0.22, 0.12, 0.05, 0., 0., 0.]];
/// The highest point of FLUTE and WHALE before they were made to fit.
const FL: f32 = 0.885; const WH: f32 = 1.26;
const GAME: usize = 8; const ALL: usize = 17;
/// Loudness 1 of an oscillator.
const ONE: f32 = 8_388_608.;

/// One sounding note: two oscillators. Kinds 0 to 3 are the game's tones, from 4 on the instruments of `music.rs`.
#[derive(Clone, Copy)] struct Voice { on: bool, up: bool, kind: u8, air: bool, age: u16, gate: u16, f: f32, df: f32, vol: f32, e: f32, eb: f32, ph: [u32; 2], amp: [i32; 2] }
/// What is left of a note whose voice was needed: a few milliseconds of fading.
#[derive(Clone, Copy)] struct Tail { left: u8, wave: [u8; 2], ph: [u32; 2], inc: [u32; 2], amp: [i32; 2] }
pub type Mix = [i32; BLOCK];
/// Blocks worked on at a time. Each voice then sings eight in a row, so that its code and its wave stay in the small cache next to the processor.
const LOT: usize = 8;
/// What holds for all voices during one block: the loudness of the band and of what lives in the air around, the slow wobble, and the wind.
#[derive(Clone, Copy)] struct Set { bus: f32, airy: f32, wob: f32, air: (i32, i32, i32) }
/// A note the band wants: instrument, pitch in Hz, how many blocks it is held, how loud, and whether it only lives in the air.
#[derive(Clone, Copy)] struct Hit { inst: u8, air: bool, gate: u16, hz: f32, vol: f32 }
/// What the band asks for in one block.
pub struct Plan { /** Loudness of the band, and of what lives in the air around. */ pub bus: f32, pub airy: f32, n: usize, hits: [Hit; 24] }
impl Plan {
    /// A note of the band: an instrument, a pitch in Hz, how many blocks it is held, how loud.
    pub fn strike(&mut self, inst: u8, hz: f32, gate: u16, vol: f32, air: bool) { if let Some(h) = self.hits.get_mut(self.n) { *h = Hit { inst, air, gate, hz, vol }; self.n += 1; } }
}

pub struct Pool { v: [Voice; ALL], tails: [Tail; 6], waves: [[i16; 129]; 6], lfo: u32, /** Game voices struck since `late` last looked, a bit each. */ fresh: u8, bus: f32, airy: f32 }
/// Adds one oscillator to the mix, its loudness gliding to `to`. This is the same sum as in the plain one below, to the last bit, for the
/// Playdate's Cortex-M7: both points of the wave come in one load and one instruction blends them (y * f - x * (f - 32768)); another scales and adds.
#[cfg(target_arch = "arm")] #[inline(never)] fn osc(m: &mut Mix, w: &[i16; 129], ph: &mut u32, inc: u32, amp: &mut i32, to: i32) {
    macro_rules! one { ($o:literal) => { concat!("lsr {t}, {p}, #25\n ubfx {c}, {p}, #10, #15\n ldr {t}, [{w}, {t}, lsl #1]\n orr {c}, {c}, {c}, lsl #16\n add {p}, {p}, {inc}\n eor {c}, {c}, #0x80000000\n",
        "smusdx {t}, {c}, {t}\n bic {c}, {a}, #255\n add {a}, {a}, {step}\n lsl {t}, {t}, #1\n smlawt {", $o, "}, {c}, {t}, {", $o, "}") } }
    let step = (to - *amp) >> 5; let mut p = *ph;
    // SAFETY: it reads and writes the 32 numbers of `m`, two at a time, and reads `w` at 0..=127 and the one after.
    unsafe { core::arch::asm!("2:", "ldrd {x}, {y}, [{m}]", one!("x"), one!("y"), "strd {x}, {y}, [{m}], #8", "subs {n}, {n}, #1", "bne 2b",
        m = inout(reg) m.as_mut_ptr() => _, w = in(reg) w.as_ptr(), p = inout(reg) p, inc = in(reg) inc, a = inout(reg) *amp => _, step = in(reg) step, n = inout(reg) BLOCK / 2 => _,
        x = out(reg) _, y = out(reg) _, t = out(reg) _, c = out(reg) _, options(nostack)); }
    *ph = p; *amp = to;
}
/// The plain one, for everything else.
#[cfg_attr(target_arch = "arm", allow(dead_code))] #[cfg_attr(target_arch = "arm", inline(never))] #[cfg_attr(not(target_arch = "arm"), inline)] fn osc_plain(m: &mut Mix, w: &[i16; 129], ph: &mut u32, inc: u32, amp: &mut i32, to: i32) {
    let step = (to - *amp) >> 5; let (mut p, mut a) = (*ph, *amp);
    for o in m.iter_mut() {
        let i = (p >> 25) as usize & 127; let (x, y) = (w[i] as i32, w[i + 1] as i32); let s = x + ((y - x) * (p >> 10 & 0x7fff) as i32 >> 15);
        *o += s * (a >> 8) >> 8; a += step; p = p.wrapping_add(inc);
    }
    *ph = p; *amp = to;
}
#[cfg_attr(feature = "mono", inline(never))] #[cfg_attr(not(feature = "mono"), inline)] fn hiss(m: &mut Mix, n: &[i16; BLOCK], amp: &mut i32, to: i32) { let step = (to - *amp) >> 5; let mut a = *amp; for (o, n) in m.iter_mut().zip(n) { *o += *n as i32 * (a >> 8) >> 8; a += step; } *amp = to; }
#[cfg(not(target_arch = "arm"))] use osc_plain as osc;
/// Test for the Playdate: does the assembly make the very same sound as the plain one? Says how many of `n` tries differ. Volumes stay below 1 << 24, as in the game (1.5 * ONE): above that the plain one overflows.
#[cfg(feature = "mono")] pub fn osc_differs(n: u32) -> u32 {
    let mut r = crate::math::Rng(7); let mut w = [0i16; 129]; for w in w.iter_mut() { *w = r.next() as i16; } let mut bad = 0;
    for _ in 0..n { let (inc, a, to) = (r.next() >> 1, (r.next() >> 8) as i32, (r.next() >> 8) as i32); let mut p = [r.next(); 2]; let mut a = [a; 2]; let mut m = [[r.next() as i32 >> 8; BLOCK]; 2];
        osc(&mut m[0], &w, &mut p[0], inc, &mut a[0], to); osc_plain(&mut m[1], &w, &mut p[1], inc, &mut a[1], to); bad += (m[0] != m[1] || p[0] != p[1] || a[0] != a[1]) as u32; } bad
}
/// One voice for as many blocks as `set` has.
#[inline(never)] fn sing(voice: &mut Voice, m: &mut [Mix], n: &[[i16; BLOCK]], set: &[Set], waves: &[[i16; 129]; 6]) {
    let mut v = *voice; let (wave, ratio) = Pool::waves_of(v.kind); let i = &INSTS[(v.kind.max(4) - 4) as usize % INSTS.len()];
    for ((m, n), g) in m.iter_mut().zip(n).zip(set) {
        // How loud each oscillator is at the end of this block, and how high it sounds.
        let mut end = false; let mut f = v.f; let (mut a, mut b);
        if v.kind < 4 {
            let k = v.age as f32 * v.eb + v.eb; let q = 1. - k; end = v.age + 1 >= v.gate; b = 0.;
            match v.kind {
                0 => { let e = (v.age as f32 * 0.192 + 0.192).min(1.) * q * (1. + k); a = e * FL; b = e * 0.03; f *= 1. + 0.004 * g.wob * (v.age as f32 * 0.02).min(1.); }
                1 => { let e = q * q; a = e * e; b = 0.35 * a * e; }
                2 => a = q * 1.25 * FL,
                _ => a = WH * if k < 0.3 { k * 3.3 } else { q * 1.42 },
            }
            v.f += v.df; if v.f < 30. * STEP { end = true; } a *= v.vol; b *= v.vol;
        } else {
            let held = v.age < v.gate;
            if v.up { v.e += i.rise; if v.e >= 1. { v.e = 1.; v.up = false; } if !held { v.up = false; } } else if held { v.e = i.keep + (v.e - i.keep) * i.fall; } else { v.e *= i.off; }
            if !v.up { v.eb *= if held { i.fall_b } else { i.fall_b.min(i.off) }; }
            a = v.e; b = i.mix * if i.fall_b >= 1. { v.e } else if v.up { v.e } else { v.eb };
            if !v.up && a < 0.005 && b < 0.005 { end = true; }
            if i.shake > 0. { let s = 1. - i.deep * (0.5 + 0.5 * waves[0][((v.age as f32 * i.shake) as i32 & 127) as usize] as f32 * (1. / 32_000.)); a *= s; b *= s; }
            if i.vib > 0. { f *= 1. + i.vib * g.wob * (v.age as f32 * 0.008).min(1.); }
            if v.age < 60 { v.f *= i.glide; }
            let g = v.vol * if v.air { g.airy } else { g.bus }; a *= g; b *= g;
        }
        if end { a = 0.; b = 0.; } let to = [(clamp(a, 0., 1.5) * ONE) as i32, (clamp(b, 0., 1.5) * ONE) as i32]; f = clamp(f, 0., 1.9e9);
        if to[0] | v.amp[0] != 0 { if wave[0] == NOISE { hiss(m, n, &mut v.amp[0], to[0]); } else { osc(m, &waves[wave[0] as usize], &mut v.ph[0], f as u32, &mut v.amp[0], to[0]); } }
        if to[1] | v.amp[1] > 1000 { if wave[1] == NOISE { hiss(m, n, &mut v.amp[1], to[1]); } else if f * ratio < 1.9e9 { osc(m, &waves[wave[1] as usize], &mut v.ph[1], (f * ratio) as u32, &mut v.amp[1], to[1]); } }
        v.age = v.age.saturating_add(1); if end { v.on = false; break; }
    }
    *voice = v;
}
impl Pool {
    fn new() -> Pool {
        let mut waves = [[0i16; 129]; 6];
        for (w, h) in waves.iter_mut().zip(&HARM) {
            let at = |i: usize| { let mut s = 0.; for (k, a) in h.iter().enumerate() { s += a * sin((i * (k + 1) & 127) as f32 * (TAU / 128.)); } s };
            let mut top = 0f32; for i in 0..128 { top = top.max(abs(at(i))); } for (i, o) in w.iter_mut().enumerate() { *o = (at(i & 127) / top * 32_000.) as i16; }
        }
        Pool { v: [Voice { on: false, up: false, kind: 0, air: false, age: 0, gate: 0, f: 0., df: 0., vol: 0., e: 0., eb: 0., ph: [0; 2], amp: [0; 2] }; ALL], tails: [Tail { left: 0, wave: [0; 2], ph: [0; 2], inc: [0; 2], amp: [0; 2] }; 6], waves, lfo: 0, fresh: 0, bus: 0., airy: 0. }
    }
    fn waves_of(k: u8) -> ([u8; 2], f32) { match k { 0 => ([FLUTE, NOISE], 1.), 1 => ([SINE, SINE], 2.76), 2 => ([FLUTE, FLUTE], 1.), 3 => ([WHALE, WHALE], 1.), _ => { let i = &INSTS[(k - 4) as usize % INSTS.len()]; ([i.a, i.b], i.ratio) } } }
    /// A free voice in a range, or the quietest one, which fades away on a tail. Held notes are given up last.
    fn claim(&mut self, from: usize, to: usize) -> usize {
        let mut best = from; let mut low = i32::MAX;
        for k in from..to { let v = &self.v[k]; if !v.on { best = k; low = 0; break; } let l = if v.up { i32::MAX - 1 } else { v.amp[0].max(v.amp[1]) + if v.kind > 3 && v.age < v.gate && INSTS[(v.kind - 4) as usize % INSTS.len()].keep > 0. { ONE as i32 / 8 } else { 0 } }; if l < low { low = l; best = k; } }
        let v = self.v[best];
        if v.on && low > 0 { let left = |t: &Tail| if t.left == 0 { -1 } else { t.amp[0].max(t.amp[1]) }; let mut t = 0; for k in 1..6 { if left(&self.tails[k]) < left(&self.tails[t]) { t = k; } } let (wave, r) = Self::waves_of(v.kind); self.tails[t] = Tail { left: 4, wave, ph: v.ph, inc: [v.f as u32, (v.f * r) as u32], amp: v.amp }; }
        best
    }
    fn strike(&mut self, h: &Hit) {
        // What lives in the air never takes a voice from the music.
        if h.air && !self.v[GAME..].iter().any(|v| !v.on) { return; }
        let k = self.claim(GAME, ALL); self.v[k] = Voice { on: true, up: true, kind: h.inst + 4, air: h.air, age: 0, gate: h.gate, f: h.hz * STEP, df: 0., vol: h.vol, e: 0., eb: 1., ph: [0; 2], amp: [0; 2] };
    }
    fn tone(&mut self, tone: Tone, f: f32, glide: f32, secs: f32, vol: f32) {
        let k = self.claim(0, GAME); self.fresh |= 1 << k; let n = clamp(secs * TICKS, 2., 60_000.);
        self.v[k] = Voice { on: true, up: false, kind: tone as u8, air: false, age: 0, gate: n as u16, f: f * STEP, df: glide * STEP / TICKS, vol: clamp(vol, 0., 1.2), e: 0., eb: recip(n), ph: [0; 2], amp: [0; 2] };
    }
    /// The slow wobble, one block further on.
    fn wobble(&mut self) -> f32 { self.lfo = self.lfo.wrapping_add(WOBBLE); self.waves[0][(self.lfo >> 25) as usize] as f32 * (1. / 32_000.) }
    /// All that sounds, for as many blocks as `set` has.
    fn blocks(&mut self, m: &mut [Mix], n: &[[i16; BLOCK]], set: &[Set]) {
        for v in self.v.iter_mut().filter(|v| v.on) { sing(v, m, n, set, &self.waves); }
        for t in self.tails.iter_mut() { for (m, n) in m.iter_mut().zip(n) { if t.left == 0 { break; } for k in 0..2 { let to = t.amp[k] / t.left as i32 * (t.left as i32 - 1); if t.wave[k] == NOISE { hiss(m, n, &mut t.amp[k], to); } else if t.inc[k] < 1_900_000_000 { osc(m, &self.waves[t.wave[k] as usize], &mut t.ph[k], t.inc[k], &mut t.amp[k], to); } } t.left -= 1; } }
    }
}
const WOBBLE: u32 = (5.3 / TICKS * 4_294_967_296.) as u32;
/// Noise, the same for every voice of a block.
fn hush(r: &mut u32, n: &mut [[i16; BLOCK]]) { let mut x = *r; if x == 0 { return; } for n in n.iter_mut().flatten() { x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); *n = (x as i32 >> 16) as i16; } *r = x.max(1); }

pub struct Synth { pool: Pool, pub band: Band, /** The state of the noise; the test tool sets 0 for none, to look for clicks. */ pub noise: u32, /** The wind and the water: two filters on the noise, and their loudness. */ low: i32, high: i32, air: i32, lim: f32, vol: f32, buf: [i16; BLOCK], at: u8, pub volume: f32 }
impl Synth {
    pub fn new() -> Self { Synth { pool: Pool::new(), band: Band::new(), noise: 77, low: 0, high: 0, air: 0, lim: 1., vol: 0., buf: [0; BLOCK], at: BLOCK as u8, volume: 0.7 } }
    /// An effect: a pitch in Hz, how fast it rises, how long and how loud.
    pub fn play(&mut self, tone: Tone, f: f32, glide: f32, secs: f32, vol: f32) { if matches!(tone, Tone::Chime | Tone::Whale) { self.band.heard(false); } self.pool.tone(tone, f, glide, secs, vol); }
    /// Called once a frame.
    pub fn cue(&mut self, c: Cue) { self.band.cue(c); }
    /// A note of the player's.
    pub fn note(&mut self, n: usize) { self.band.heard(true); self.play(Tone::Flute, SCALE[n % 5], 0., 0.55, 0.5); }
    /// The band, all voices and the wind for up to eight blocks, not yet balanced.
    #[inline(never)] fn mix(&mut self, m: &mut [Mix], set: &mut [Set]) {
        let mut noise = [[0i16; BLOCK]; LOT]; let n = &mut noise[..m.len()]; hush(&mut self.noise, n);
        let mut plan = Plan { bus: 0., airy: 0., n: 0, hits: [Hit { inst: 0, air: false, gate: 0, hz: 0., vol: 0. }; 24] }; let mut from = 0;
        for k in 0..m.len() {
            plan.n = 0; self.band.tick(&mut plan);
            // New notes may take the voices of old ones, so those sing up to here first.
            if plan.n > 0 { if k > from { self.pool.blocks(&mut m[from..k], &n[from..k], &set[from..k]); from = k; } for h in &plan.hits[..plan.n] { self.pool.strike(h); } }
            let (lo, hi, air) = self.band.air(); set[k] = Set { bus: plan.bus, airy: plan.airy, wob: self.pool.wobble(), air: (lo, hi, (air * ONE) as i32) };
        }
        self.pool.bus = plan.bus; self.pool.airy = plan.airy;
        if from < m.len() { self.pool.blocks(&mut m[from..], &n[from..], &set[from..]); }
        // Noise between two pitches: a breeze, a gale or ripples.
        let (mut lo, mut hi) = (self.low, self.high);
        for ((m, n), g) in m.iter_mut().zip(n.iter()).zip(set.iter()) { let (k1, k2, to) = g.air; let step = (to - self.air) >> 5; let mut a = self.air;
            for (o, n) in m.iter_mut().zip(n) { lo += (((*n as i32) << 6) - lo >> 8) * k1; hi += (lo - hi >> 8) * k2; *o += (lo - hi >> 6) * (a >> 8) >> 8; a += step; } self.air = to; }
        self.low = lo; self.high = hi;
    }
    /// Up to eight blocks of finished sound.
    #[inline(never)] fn blocks(&mut self, out: &mut [i16]) {
        let mut mix = [[0i32; BLOCK]; LOT]; let mut set = [Set { bus: 0., airy: 0., wob: 0., air: (0, 0, 0) }; LOT]; let k = (out.len() / BLOCK).min(LOT); self.mix(&mut mix[..k], &mut set[..k]);
        // The limiter turns loud moments down before they are heard; what still sticks out is rounded off. The player's volume comes last of all.
        for (m, out) in mix[..k].iter().zip(out.chunks_exact_mut(BLOCK)) {
            let mut top = 0i32; for o in m { top = top.max(o.abs()); } let top = top as f32 * (1. / 4_194_304.);
            let was = self.lim; let want = if top > 0.85 { 0.85 * recip(top) } else { 1. }; self.lim = if want < was { want } else { was + (want - was) * 0.012 };
            let v0 = self.vol; let d = self.volume - v0; self.vol = if abs(d) < 0.002 { self.volume } else { v0 + d * 0.25 };
            let (mut g, gs) = (was * (1. / 4_194_304.), (self.lim - was) * (1. / 4_194_304. / 32.)); let (mut v, vs) = (v0 * 30_000., (self.vol - v0) * (30_000. / 32.));
            for (o, m) in out.iter_mut().zip(m) {
                let mut x = *m as f32 * g; g += gs; v += vs;
                if abs(x) > 0.85 { let t = (abs(x) - 0.85) * (1. / 0.15); let y = 0.85 + 0.15 * t * recip(1. + t); x = if x < 0. { -y } else { y }; }
                *o = (x * v) as i32 as i16;
            }
        }
    }
    pub fn render(&mut self, out: &mut [i16]) {
        let mut out = out;
        while !out.is_empty() {
            let at = self.at as usize; let n;
            if at < BLOCK { n = out.len().min(BLOCK - at); out[..n].copy_from_slice(&self.buf[at..at + n]); self.at += n as u8; }
            else if out.len() >= BLOCK { n = (out.len() / BLOCK).min(LOT) * BLOCK; self.blocks(&mut out[..n]); }
            else { let mut b = [0; BLOCK]; self.blocks(&mut b); self.buf = b; self.at = 0; continue; }
            out = &mut out[n..];
        }
    }
    /// For a device that keeps much sound ready: the player's notes and the chimes struck since the last call are to be heard at once, not behind all that.
    /// So their first `count` blocks are made here, for `add` to lay over the blocks already waiting, the first of which is block 0; the notes then go on in `render`.
    pub fn late(&mut self, count: usize, mut add: impl FnMut(usize, &Mix)) {
        let fresh = core::mem::take(&mut self.pool.fresh); if fresh == 0 { return; }
        let mut noise = [[0i16; BLOCK]; LOT]; let mut r = self.noise ^ 0x5bd1_e995; let mut set = [Set { bus: 0., airy: 0., wob: 0., air: (0, 0, 0) }; LOT]; let mut at = 0; let lfo = self.pool.lfo;
        while at < count {
            let k = (count - at).min(LOT); let mut mix = [[0i32; BLOCK]; LOT]; hush(&mut r, &mut noise);
            // The wobble as it was back then, so that the note does not change its pitch where `render` takes over.
            for (i, g) in set.iter_mut().enumerate() { self.pool.lfo = lfo.wrapping_sub(((count - at) as u32).wrapping_sub(i as u32).wrapping_mul(WOBBLE)); g.wob = self.pool.wobble(); } self.pool.lfo = lfo; let mut any = false; let Pool { v, waves, .. } = &mut self.pool;
            for (i, v) in v[..GAME].iter_mut().enumerate() { if fresh >> i & 1 == 1 && v.on { sing(v, &mut mix[..k], &noise[..k], &set[..k], waves); any = true; } }
            if !any { return; } for (i, m) in mix[..k].iter().enumerate() { add(at + i, m); } at += k;
        }
    }
}
impl Synth { /// No number inside has run away.
    pub fn healthy(&self) -> bool { let ok = |x: f32| x.is_finite() && abs(x) < 1e10; ok(self.lim) && self.lim > 0. && ok(self.vol) && ok(self.pool.bus) && ok(self.pool.airy) && self.pool.v.iter().all(|v| !v.on || ok(v.f) && ok(v.e) && ok(v.eb) && ok(v.vol)) }
}
pub fn semis(f: f32, n: i32) -> f32 { let mut r = f; for _ in 0..n.abs() { r *= if n > 0 { 1.0594631 } else { 0.94387431 }; } r }
