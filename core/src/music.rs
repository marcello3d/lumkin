//! The band: a written theme for every place, all grown from the six notes of Lantern Lull (E D A B G G), and what lives in the air around.
//! Tunes are plain text. `c` to `b` is the octave of middle C and `C` to `B` the one above, `_` goes one lower and `^` one higher, `f` is always F sharp (everything is in G),
//! `-` is a rest, a number is how long in units, and bars end with `|`, for people only.
use crate::audio::*;
use crate::math::*;

// ---- instruments ----
/// Two oscillators: `a` carries the note, `b` at `ratio` times the pitch and `mix` as loud colours it. `rise` per block; `fall` towards `keep` while held, `off` after; `shake` and `deep` make it tremble, `glide` bends the start.
pub struct Inst { pub a: u8, pub b: u8, pub ratio: f32, pub mix: f32, pub rise: f32, pub fall: f32, pub fall_b: f32, pub keep: f32, pub off: f32, pub vib: f32, pub shake: f32, pub deep: f32, pub glide: f32 }
/// What is left after one block of a sound that dies away in about `t` seconds.
const fn d(t: f32) -> f32 { 1. - 1. / (t * TICKS) }
/// Something struck or plucked: how long the note and its bright start ring.
const fn hit(a: u8, long: f32, b: u8, ratio: f32, mix: f32, short: f32) -> Inst { Inst { a, b, ratio, mix, rise: 0.5, fall: d(long), fall_b: d(short), keep: 0., off: d(0.16), vib: 0., shake: 0., deep: 0., glide: 1. } }
/// Something blown or bowed: how slowly it starts and ends.
const fn blow(a: u8, b: u8, ratio: f32, mix: f32, start: f32, end: f32, vib: f32) -> Inst { Inst { a, b, ratio, mix, rise: 1. / (start * TICKS), fall: d(0.5), fall_b: 1., keep: 0.8, off: d(end), vib, shake: 0., deep: 0., glide: 1. } }
pub const FELT: u8 = 0; pub const MBOX: u8 = 1; pub const HORN: u8 = 2; pub const GLASS: u8 = 3; pub const OBOE: u8 = 4; pub const PLUCK: u8 = 5; pub const PIZZ: u8 = 6; pub const CLAR: u8 = 7; pub const CRYSTAL: u8 = 8; pub const WHISTLE: u8 = 9;
pub const MARIMBA: u8 = 10; pub const PAD: u8 = 11; pub const LOW: u8 = 12; pub const WOBBLE: u8 = 13; pub const DRONE: u8 = 14; pub const BREATH: u8 = 15; const DRUM: u8 = 16; const TAP: u8 = 17; const SAND: u8 = 18; const CROAK: u8 = 19; const HOOF: u8 = 20; const DRIP: u8 = 21; const CRICKET: u8 = 22; const BIRD: u8 = 23; const HEART: u8 = 24;
pub const NAMES: [&str; 25] = ["felt piano", "music box", "horn", "glass bell", "low reed", "plucked string", "pizzicato", "clarinet", "crystal", "whistle", "marimba", "pad", "plucked bass", "wobbly bass", "drone", "breath", "drum", "tap", "shaker", "croak", "hooves", "drip", "cricket", "bird", "far drum"];
pub static INSTS: [Inst; 25] = [
    hit(WHALE, 0.75, STRING, 1., 0.3, 0.1), hit(SINE, 0.8, SINE, 4., 0.22, 0.12), blow(WHALE, WHALE, 1.004, 0.45, 0.09, 0.16, 0.003), hit(SINE, 1.1, SINE, 3.01, 0.22, 0.45), blow(REED, NOISE, 1., 0.012, 0.07, 0.12, 0.004),
    hit(WHALE, 0.42, STRING, 1., 0.65, 0.09), hit(WHALE, 0.17, STRING, 1., 0.5, 0.045), blow(REED, REED, 1., 0., 0.012, 0.045, 0.002), hit(SINE, 1.6, SINE, 5.4, 0.1, 0.35), blow(FLUTE, NOISE, 1., 0.025, 0.045, 0.09, 0.005),
    hit(SINE, 0.32, SINE, 3.93, 0.3, 0.05), blow(FLUTE, FLUTE, 1.005, 0.8, 0.6, 0.7, 0.), hit(BASS, 0.5, STRING, 1., 0.12, 0.05),
    Inst { shake: 128. * 6. / TICKS, deep: 0.45, glide: SLIDE, ..blow(BASS, REED, 1., 0.12, 0.02, 0.06, 0.008) }, blow(BASS, BASS, 1.003, 0.4, 0.35, 0.5, 0.), blow(FLUTE, NOISE, 1., 0.05, 0.8, 0.9, 0.003),
    Inst { glide: 0.982, ..hit(SINE, 0.13, NOISE, 1., 0.1, 0.012) }, Inst { glide: 0.99, ..hit(SINE, 0.03, NOISE, 1., 0.3, 0.012) }, Inst { rise: 0.15, ..hit(NOISE, 0.035, NOISE, 1., 0., 0.02) },
    Inst { shake: 128. * 27. / TICKS, deep: 0.95, glide: 1.003, ..blow(BASS, REED, 1.5, 0.35, 0.03, 0.03, 0.) }, Inst { glide: 0.985, ..hit(SINE, 0.045, SINE, 2.4, 0.4, 0.02) },
    Inst { glide: 1.02, ..hit(SINE, 0.05, SINE, 1., 0., 0.02) }, Inst { shake: 128. * 23. / TICKS, deep: 1., ..blow(SINE, SINE, 1., 0., 0.08, 0.05, 0.) }, Inst { shake: 128. * 9. / TICKS, deep: 1., glide: 1.004, ..blow(SINE, SINE, 1., 0., 0.03, 0.03, 0.) },
    Inst { glide: 0.992, ..hit(BASS, 0.3, NOISE, 1., 0.02, 0.02) },
];

// ---- harmony ----
/// Its letter, a bass note, four more to pick from, and two that pads hold. None is a semitone from the notes the player has, but for the C, which stays most of an octave below the B.
pub const CHORDS: [(u8, u8, [u8; 4], [u8; 2]); 6] = [(b'G', 43, [59, 62, 67, 71], [59, 62]), (b'g', 47, [59, 62, 67, 69], [62, 67]), (b'E', 40, [59, 64, 67, 71], [59, 64]), (b'C', 48, [55, 60, 64, 67], [55, 64]), (b'D', 50, [57, 62, 69, 74], [57, 62]), (b'A', 45, [57, 60, 64, 69], [57, 64])];
fn chord(c: u8) -> usize { CHORDS.iter().position(|k| k.0 == c).unwrap_or(0) }
/// MIDI number to Hz.
pub fn hz(m: u8) -> f32 { const F: [f32; 12] = [261.626, 277.183, 293.665, 311.127, 329.628, 349.228, 369.994, 391.995, 415.305, 440., 466.164, 493.883]; F[(m % 12) as usize] * f32::from_bits((127 + m as u32 / 12 - 5) << 23) }
/// Reads the next note of a tune: its pitch, or none for a rest, and its length.
pub fn read(s: &[u8], at: &mut u16) -> Option<(Option<u8>, u8)> {
    let mut up = 0i32; let mut m = None;
    loop {
        let c = *s.get(*at as usize)?; *at += 1; let k = |c: u8| 60 + [9, 11, 0, 2, 4, 6, 7][(c - b'a') as usize & 7];
        match c { b'_' => up -= 12, b'^' => up += 12, b'a'..=b'g' => m = Some(k(c) + up), b'A'..=b'G' => m = Some(k(c + 32) + 12 + up), b'-' => {} _ => continue }
        if matches!(c, b'_' | b'^') { continue; }
        let mut n = 0u8; while let Some(q @ b'0'..=b'9') = s.get(*at as usize) { n = n * 10 + q - b'0'; *at += 1; }
        return Some((m.map(|m| m as u8), n.max(1)));
    }
}

// ---- themes ----
/// Some bars: a chord for every bar, the tune, and a second voice.
pub struct Part { pub chords: &'static [u8], pub tune: &'static [u8], pub second: &'static [u8] }
/// `unit` in seconds and `bar` in units. `form`: the order of the parts. `leads` take turns from round to round. Patterns have a letter for each unit: 0 to 7 a note of the chord, `c` all of it, and for the bass 0 the lowest, 5 its fifth, 1 to 3 the chord lower.
pub struct Theme { pub name: &'static str, pub unit: f32, pub bar: u8, pub beat: u8, pub parts: &'static [Part], pub form: &'static [u8], pub leads: [u8; 3], pub night: u8, pub second: u8, pub arp: (u8, &'static [u8], &'static [u8]), pub bass: (u8, &'static [u8]), pub drum: (&'static [u8], &'static [u8]), pub pad: u8, /** The second voice is the tune again, so many units late. */ pub echo: u8, /** How long a note is held, of its length. */ pub gate: f32, pub gain: f32, /** How much of a unit every other one comes late, for a lazy gait. */ pub swing: f32, /** Seconds of quiet after the last part, and how much longer it may be. */ pub rest: (f32, f32) }
const NONE: Part = Part { chords: b"G", tune: b"", second: b"" };
const PLAIN: Theme = Theme { name: "", unit: 0.3, bar: 8, beat: 2, parts: &[NONE], form: &[0], leads: [FELT; 3], night: WHISTLE, second: WHISTLE, arp: (PLUCK, b".", b"."), bass: (LOW, b"0......."), drum: (b".", b"."), pad: 1, echo: 0, gate: 0.95, gain: 1., swing: 0., rest: (18., 16.) };
const HOME: &[Part] = &[
    Part { chords: b"GECDGCDG", tune: b"b4 g2 |e4 g2 |a3 b1 a2 |d6 |b4 g2 |E4 D2 |a4 b2 |g2 g4", second: b"d6 |_b6 |e6 |-2 f2 a2 |d6 |g6 |f4 g2 |d6" },
    Part { chords: b"CGCECCED", tune: b"E2 G2 E2 |D6 |E2 G2 A2 |B6 |A4 G2 |E4 G2 |E2 b2 g2 |a6", second: b"g6 |b4 g2 |e6 |g4 b2 |e4 d2 |g6 |g4 e2 |-2 d2 f2" }];
pub static THEMES: [Theme; 16] = [
    // A cosy waltz. The answer of its tune is the lullaby itself.
    Theme { name: "Homelea", unit: 0.32, bar: 6, beat: 2, parts: HOME, form: &[0, 0, 1, 0], leads: [FELT, WHISTLE, PLUCK], night: WHISTLE, second: HORN, arp: (PLUCK, b"..1.2.", b"..1.23"), bass: (LOW, b"0....."), drum: (b"..t.t.", b"s.tst."), ..PLAIN },
    // Wide and slow: a horn over open fifths, and big steps to climb.
    Theme { name: "Highcrag", unit: 0.48, bar: 8, beat: 2, parts: &[
        Part { chords: b"EAGCECDE", tune: b"e2 b6 |E3 D1 a4 |b3 g1 g4 |-4 e2 g2 |e2 b6 |G3 E1 D4 |a3 b1 d4 |e8", second: b"-8 |e8 |d8 |g4 -4 |-4 g4 |e8 |f4 a4 |g8" },
        Part { chords: b"GDCGGDGE", tune: b"D4 G4 |A3 G1 D4 |E4 b4 |a8 |D4 G4 |B3 G1 A4 |E3 D1 b4 |e8", second: b"g4 b4 |a4 f4 |g8 |d8 |g4 b4 |d8 |g8 |-4 _b4" }],
        form: &[0, 1, 0], leads: [HORN, WHISTLE, GLASS], night: GLASS, second: HORN, arp: (GLASS, b"0.......3.......", b"0...2...3...1..."), bass: (DRONE, b"0......."), drum: (b".", b"h.....h.h......."), pad: 3, rest: (20., 18.), ..PLAIN },
    // Ripples in six, and glass bells: the lullaby two steps higher.
    Theme { name: "Glassmere", gain: 0.88, unit: 0.25, bar: 6, beat: 3, parts: &[
        Part { chords: b"CEgCCEDG", tune: b"A2 G1 D3 |E2 b1 b3 |-3 g1 b1 D1 |E6 |A2 G1 D3 |E2 G1 B3 |G2 A1 E3 |D6", second: b"e6 |g6 |d6 |g6 |e6 |g6 |d6 |b6" },
        Part { chords: b"EDCgEACG", tune: b"E1 G1 A1 B3 |A3 D3 |E1 G1 A1 G3 |D6 |E1 G1 A1 B3 |A2 G1 E3 |D3 E3 |G6", second: b"g6 |d6 |e6 |g6 |g6 |e6 |g6 |b6" }],
        form: &[0, 0, 1, 0, 1, 0], leads: [GLASS, MBOX, WHISTLE], night: GLASS, second: BREATH, arp: (PLUCK, b"012321", b"012343"), bass: (DRONE, b"0....."), pad: 1, rest: (18., 18.), ..PLAIN },
    // A sleepy sway in five, deep down on a reed.
    Theme { name: "Deepwood", gain: 1.2, unit: 0.47, bar: 10, beat: 2, parts: &[
        Part { chords: b"ECGDECAE", tune: b"D4 b2 g4 |a4 e6 |-2 d2 g2 b4 |a10 |D4 b2 g4 |a4 e2 e4 |g2 a2 e6 |_b4 e6", second: b"_b10 |_g10 |_b10 |d10 |_b10 |_g10 |_a4 _g6 |_g10" },
        Part { chords: b"GCgEGCAE", tune: b"g4 a2 b4 |E6 D4 |b4 g2 a4 |e6 -4 |g4 a2 b4 |a4 g2 e4 |d4 e2 g4 |e10", second: b"d10 |g6 e4 |d10 |_b10 |d10 |_g10 |_a10 |_b10" }],
        form: &[0, 1], leads: [OBOE, HORN, MARIMBA], night: HORN, second: HORN, arp: (MARIMBA, b"......2.1.......4.2.", b"..1...2.1.....4.2.1."), bass: (DRONE, b"0.....5..."), drum: (b".", b"h.....t..."), gate: 0.9, rest: (22., 18.), ..PLAIN },
    // A warm plucked groove, three and three and two, with a soft hand drum.
    Theme { name: "Amber Dunes", gain: 1.1, unit: 0.33, bar: 8, beat: 2, parts: &[
        Part { chords: b"DCDGDCAD", tune: b"a2 a1 g3 a2 |e3 g5 |a2 a1 g3 b2 |D3 E3 -2 |a2 a1 g3 a2 |G3 E5 |b3 a3 e2 |g2 d2 d4", second: b"-8 |-4 d2 e2 |-8 |-6 b1 a1 |f2 f1 d3 f2 |b3 g5 |g3 e3 _a2 |d2 _a2 _a4" },
        Part { chords: b"CGgCCAGD", tune: b"G3 E3 G2 |B6 -2 |A3 B3 G2 |E6 -2 |E2 E1 D3 E2 |G3 E5 |a2 a1 b3 g2 |a4 d4", second: b"e3 g3 e2 |d6 -2 |d3 g3 d2 |g6 -2 |g2 g1 g3 g2 |a3 a5 |d3 g3 d2 |f4 _a4" }],
        form: &[0, 0, 1, 0], leads: [PLUCK, OBOE, MARIMBA], night: WHISTLE, second: PIZZ, arp: (PIZZ, b"..1..2.1", b".11.12.1"), bass: (LOW, b"0..0..5."), drum: (b"d..t..t.", b"d.std.ts"), ..PLAIN },
    // Light and skipping, picked with the fingertips.
    Theme { name: "Thistledown", unit: 0.165, bar: 6, beat: 3, parts: &[
        Part { chords: b"GCGDGCDG", tune: b"g2 D1 b2 D1 |E3 D3 |g2 D1 b2 g1 |a3 -3 |g2 D1 b2 D1 |G2 E1 D3 |E2 D1 a2 b1 |g2 g1 G1 -2", second: b"-3 g3 |-3 g3 |-3 d3 |-3 d1 e1 f1 |-3 g3 |-3 g3 |-3 f3 |d3 -3" },
        Part { chords: b"EGCECGCD", tune: b"E1 F1 G1 E3 |D1 E1 D1 b3 |E1 F1 G1 A3 |B3 -3 |A1 G1 E1 G3 |E1 D1 b1 D3 |g1 b1 a1 g2 e1 |a3 -3", second: b"-3 b3 |-3 g3 |-3 e3 |-3 b1 a1 g1 |-3 e3 |-3 g3 |-3 e3 |-3 d1 e1 f1" },
        Part { chords: b"CECDCGDG", tune: b"E3 G3 |B4 G2 |E3 G3 |A4 -2 |G3 E3 |b3 D3 |E2 D1 a2 b1 |g4 -2", second: b"g6 |g6 |e6 |d3 f3 |e6 |g6 |f4 -2 |d4 -2" }],
        form: &[0, 1, 0, 2, 1, 0], leads: [PIZZ, WHISTLE, MARIMBA], night: MBOX, second: CLAR, arp: (PIZZ, b"..1..2", b".21.32"), bass: (LOW, b"0..5.."), drum: (b"..s..s", b"t.st.s"), gate: 0.7, ..PLAIN },
    // Big wobbly feet and a clarinet that tries to keep a straight face.
    Theme { name: "Croak Fen", gain: 1.4, unit: 0.26, bar: 8, beat: 2, parts: &[
        Part { chords: b"GGCDGECG", tune: b"-2 d1 g1 b2 g2 |D1 -1 b1 -1 g2 -2 |-2 e1 g1 a2 g2 |a1 -1 a1 b1 a2 -2 |-2 d1 g1 b2 D2 |E1 -1 D1 -1 b2 -2 |E1 -1 D1 -1 a1 -1 b1 -1 |g1 -1 g1 -5", second: b"-8 |-6 d1 e1 |-8 |-6 d1 d1 |-8 |-4 g1 -1 g1 -1 |-8 |-4 d1 -1 g1 -1" },
        Part { chords: b"CGCDCGDG", tune: b"G2 E1 G1 -2 E2 |D2 b1 D1 -4 |E2 D1 E1 -2 g2 |a2 b1 a1 -4 |G2 E1 G1 -2 E2 |D2 g1 b1 -4 |a1 -1 b1 -1 a1 g1 e1 d1 |g1 -1 d1 -1 g2 -2", second: b"e2 -4 g2 |-4 g1 b1 g2 |g2 -4 e2 |-4 d1 e1 d2 |e2 -4 g2 |-4 g1 b1 g2 |d4 d4 |-8" }],
        form: &[0, 1, 0], leads: [CLAR, MARIMBA, PIZZ], night: OBOE, second: MARIMBA, arp: (MARIMBA, b"..1...2.", b".1.2..32"), bass: (WOBBLE, b"0..05.1."), drum: (b"...k..t....k.kt.", b"d..kd.t.d..kdkts"), gate: 0.65, swing: 0.3, ..PLAIN },
    // Whole crystals ring, and every note comes back from the dark.
    Theme { name: "Shard Hollow", gain: 1.2, unit: 0.52, bar: 8, beat: 2, parts: &[
        Part { chords: b"ECGDCGAE", tune: b"B3 A5 |E3 G5 |D2 D6 |-8 |E3 G5 |B3 A5 |E3 D5 |b8", second: b"" },
        Part { chords: b"CEAGDEAE", tune: b"G3 A5 |B8 |A3 E5 |D8 |G3 A5 |B3 A5 |E3 D5 |E8", second: b"" }],
        form: &[0, 1], leads: [CRYSTAL, GLASS, HORN], night: GLASS, second: GLASS, arp: (CRYSTAL, b"c...............", b"c.......3...2..."), bass: (DRONE, b"0......."), pad: 1, echo: 3, rest: (20., 16.), ..PLAIN },
    // Paws on the path, and a whistle.
    Theme { name: "the paths", unit: 0.275, bar: 8, beat: 2, parts: &[
        Part { chords: b"GCEDGCDG", tune: b"G2 D2 E1 D1 b2 |e2 g2 a4 |b2 g2 a1 g1 e2 |d2 g2 a2 -2 |G2 D2 E1 D1 b2 |e2 g2 a4 |E3 D1 a2 b2 |g2 g4 -2", second: b"b4 g4 |_g4 e4 |e4 _b4 |-5 d1 f2 |b4 g4 |_g4 e4 |a4 d4 |d6 -2" },
        Part { chords: b"EgCDEgCD", tune: b"E4 b4 |D6 E2 |G4 E4 |A6 -2 |E4 b4 |D4 E2 G2 |E2 b2 g2 b2 |a6 -2", second: b"g4 g4 |g4 b4 |e4 g4 |-2 d2 e2 f2 |g4 g4 |g4 b4 |g4 e4 |-2 d2 e2 f2" }],
        form: &[0, 1, 0], leads: [WHISTLE, PLUCK, CLAR], night: HORN, second: FELT, arp: (PLUCK, b".1.2.1.2", b".1.2.132"), bass: (LOW, b"0.1.2.1."), drum: (b"..t...t.", b"d.t.d.ts"), gate: 0.85, swing: 0.08, ..PLAIN },
    // 9, the title: the lullaby grown to its full size, and an answer to it.
    Theme { name: "title", unit: 0.37, bar: 8, beat: 2, parts: &[
        Part { chords: b"CDEDECDG", tune: b"E4 D4 |a4 b4 |g3 g5 |-2 d2 g2 a2 |b4 E4 |G6 E2 |D4 a2 b2 |g8", second: b"g8 |d8 |e8 |-8 |g8 |g8 |g4 f4 |d8" },
        Part { chords: b"EDCDECDG", tune: b"E4 G4 |A6 G2 |E4 g2 b2 |a8 |G4 B4 |G3 A1 E4 |D4 a2 b2 |g8", second: b"b8 |d8 |e8 |d4 f4 |b8 |g8 |g4 f4 |d8" }],
        form: &[0, 1, 0], leads: [FELT, HORN, GLASS], night: FELT, second: HORN, arp: (PLUCK, b"01232321", b"01232432"), bass: (LOW, b"0......."), pad: 2, rest: (12., 8.), ..PLAIN },
    // 10, hatching: hardly more than a breath on a tiny music box.
    Theme { name: "hatching", gain: 0.6, unit: 0.42, bar: 6, beat: 2, parts: &[
        Part { chords: b"GCEDGCDG", tune: b"-2 D2 G2 |E4 -2 |-2 b2 g2 |a4 -2 |-2 D2 G2 |E2 D2 a2 |b4 g2 |g4 -2", second: b"" }], form: &[0], leads: [MBOX, GLASS, MBOX], night: MBOX, arp: (MBOX, b"0.......2...", b"0.......2..."), bass: (LOW, b"."), pad: 0, rest: (5., 3.), ..PLAIN },
    // 11, indoors: the waltz of Homelea in a music box.
    Theme { name: "indoors", gain: 0.8, unit: 0.34, bar: 6, beat: 2, parts: HOME, form: &[0, 0, 1, 0], leads: [MBOX, FELT, MBOX], night: MBOX, second: GLASS, arp: (MBOX, b"..1.2.", b"..1.2."), bass: (LOW, b"0....."), pad: 0, rest: (16., 10.), ..PLAIN },
    // 12, a race.
    Theme { name: "race", gain: 0.8, unit: 0.185, bar: 8, beat: 2, parts: &[
        Part { chords: b"GCGDGCDG", tune: b"D1 E1 D1 b1 g2 b2 |E1 G1 D1 G1 E2 -2 |D1 E1 D1 b1 g2 e2 |a1 b1 g1 b1 a2 -2 |D1 E1 D1 b1 g2 b2 |E1 G1 E1 D1 E2 G2 |E1 E1 D1 D1 a1 a1 b1 b1 |g1 g1 g2 -4", second: b"g4 g4 |g4 -4 |g4 g4 |-4 d1 e1 d2 |g4 b4 |g4 g4 |g2 g2 d2 d2 |d2 d2 -4" },
        Part { chords: b"ECGDECDD", tune: b"B2 G1 E1 G2 E2 |A1 G1 E1 D1 E2 -2 |B2 G1 D1 G2 D2 |A2 -1 A1 A2 -2 |B2 G1 E1 G2 E2 |G1 E1 D1 b1 D2 -2 |g1 b1 E1 D1 b1 g1 b1 g1 |a2 a2 a2 -2", second: b"g4 b4 |g4 g4 |b4 b4 |-4 a1 b1 a2 |g4 b4 |g4 g4 |d4 g4 |d2 d2 d2 -2" }],
        form: &[0, 1], leads: [MARIMBA, CLAR, PLUCK], night: MARIMBA, second: PIZZ, arp: (PIZZ, b".1.2.1.2", b".1.2.132"), bass: (LOW, b"0.5.0.5."), drum: (b"d.tsd.ts", b"d.tsd.ts"), pad: 0, gate: 0.7, rest: (0., 0.), ..PLAIN },
    // 13, the cocoon: a chord that breathes, and more and more of the song.
    Theme { name: "cocoon", gain: 0.7, unit: 0.5, bar: 8, beat: 2, parts: &[
        Part { chords: b"GCgE", tune: b"", second: b"" }, Part { chords: b"CDEG", tune: b"E4 D4 |a4 b4 |g8 |g8", second: b"" },
        Part { chords: b"CDEC", tune: b"E6 D2 |a4 b4 |g4 b4 |E4 G4", second: b"g8 |d8 |e8 |g8" }, Part { chords: b"CDGG", tune: b"A4 G4 |D4 E4 |b4 b4 |D8", second: b"g8 |a8 |g8 |g8" }],
        form: &[0, 1, 2, 3], leads: [BREATH, GLASS, HORN], night: BREATH, second: HORN, arp: (GLASS, b"0...2...", b"0.1.2.3."), bass: (DRONE, b"0......."), pad: 2, rest: (0., 0.), ..PLAIN },
    // 14, the ending: Lantern Lull itself, rocking, in between what the scene plays.
    Theme { name: "Lantern Lull", gain: 0.75, unit: 0.31, bar: 6, beat: 3, parts: &[
        Part { chords: b"CDGG", tune: b"E3 D3 |a3 b3 |g3 g3 |-6", second: b"g6 |d6 |d6 |-6" }, Part { chords: b"ECDD", tune: b"G3 E3 |D3 E3 |a6 |-6", second: b"b6 |g6 |d6 |-6" }, Part { chords: b"CDEG", tune: b"E3 D3 |a3 b3 |g6 |-3 d3", second: b"g6 |d6 |e6 |-6" }, Part { chords: b"GCDG", tune: b"b3 D3 |E3 D3 |a3 b3 |g6", second: b"g6 |g6 |d6 |d6" }],
        form: &[0, 1, 2, 3], leads: [FELT, WHISTLE, GLASS], night: FELT, second: HORN, arp: (PLUCK, b"0.1.2.", b"0.1.2."), bass: (LOW, b"0....."), pad: 2, rest: (5., 3.), ..PLAIN },
    // 15, asleep: one slow breath of it.
    Theme { name: "asleep", gain: 0.5, unit: 0.75, bar: 8, beat: 2, parts: &[Part { chords: b"CDG", tune: b"e4 d4 |_a4 _b4 |_g4 _g4", second: b"" }], form: &[0], leads: [BREATH; 3], night: BREATH, arp: (GLASS, b".", b"."), bass: (LOW, b"."), pad: 0, rest: (9., 5.), ..PLAIN },
];
pub const SLEEP: usize = 15;
/// The place and so the theme of a tune: Listen has none.
pub fn place(t: Tune) -> Option<usize> { Some(match t { Tune::Land(k) => (k as usize).min(8), Tune::Title => 9, Tune::Hatch => 10, Tune::Indoors => 11, Tune::Race => 12, Tune::Cocoon => 13, Tune::Ending => 14, Tune::Listen => return None }) }

// ---- the air ----
/// Noise between two pitches (about 10 Hz a step), how loud, how often it swells and how deep; then who is heard by day and by night, and about every how many seconds.
struct Air { lo: u8, hi: u8, loud: f32, swell: f32, deep: f32, day: (u8, f32), night: (u8, f32) }
const fn air(lo: u8, hi: u8, loud: f32, swell: f32, deep: f32, day: (u8, f32), night: (u8, f32)) -> Air { Air { lo, hi, loud, swell, deep, day, night } }
const NOBODY: (u8, f32) = (255, 1.);
static AIRS: [Air; 15] = [
    air(34, 9, 0.030, 0.07, 0.5, (BIRD, 9.), (CRICKET, 2.6)), air(62, 30, 0.060, 0.11, 0.8, NOBODY, NOBODY), air(110, 48, 0.022, 0.33, 0.8, (DRIP, 4.), (DRIP, 5.)), air(26, 8, 0.030, 0.05, 0.6, (BIRD, 15.), (CRICKET, 3.4)), air(96, 52, 0.024, 0.06, 0.8, NOBODY, (CRICKET, 4.)),
    air(52, 18, 0.032, 0.13, 0.6, (BIRD, 7.), (CRICKET, 3.)), air(40, 14, 0.024, 0.21, 0.5, (CROAK, 6.), (CROAK, 3.)), air(20, 5, 0.026, 0.04, 0.4, (DRIP, 3.), (DRIP, 3.)), air(38, 10, 0.032, 0.08, 0.6, (BIRD, 8.), (CRICKET, 2.8)),
    air(34, 9, 0.026, 0.06, 0.5, NOBODY, NOBODY), air(24, 7, 0.014, 0.05, 0.5, NOBODY, NOBODY), air(18, 6, 0.010, 0.05, 0.5, NOBODY, NOBODY), air(50, 16, 0.026, 0.2, 0.4, NOBODY, NOBODY), air(20, 7, 0.020, 0.07, 0.7, NOBODY, NOBODY), air(30, 8, 0.016, 0.06, 0.5, NOBODY, NOBODY)];

// ---- the player of it all ----
/// How far a theme has come. Small, so that one can be kept and taken up again.
#[derive(Clone, Copy)] struct At { part: u8, unit: u16, round: u8, /** Which instrument leads the first round. */ turn: u8, at: [u16; 2], wait: [u8; 2], /** Seconds of quiet still to come. */ rest: f32 }
const START: At = At { part: 0, unit: 0, round: 0, turn: 0, at: [0; 2], wait: [0; 2], rest: 0.4 };
const TUNE: u8 = 1; const SECOND: u8 = 2; const ARP: u8 = 4; const BASSES: u8 = 8; const DRUMS: u8 = 16; const PADS: u8 = 32; const BELLS: u8 = 64; const FULL: u8 = 128;
pub struct Band {
    cue: Cue, /** The theme now, and the place whose air is heard. */ now: u8, spot: u8, /** Seconds: since a change was wanted, since the last one, since the player's and the scene's last notes, since `kept` was put away. */ want: f32, since: f32, played: f32, scene: f32, kept_t: f32,
    leaving: bool, gain: f32, duck: f32, pos: At, kept: (u8, At), left: f32, beat: f32, trot: u8, layers: u8, chord: u8, rng: Rng, air: (f32, f32, f32), swell: (f32, f32), next: f32, chirps: u8, chirp: f32, pitch: f32, /** How often each place was come to. */ visits: [u8; 16],
}
const DT: f32 = 1. / TICKS;
impl Band {
    pub fn new() -> Band { Band { cue: Cue { tune: Tune::Title, season: 0, night: false, asleep: false, riding: false, told: false, playing: false }, now: 255, spot: 9, want: 9., since: 99., played: 99., scene: 99., kept_t: 999., leaving: false, gain: 0., duck: 1., pos: START, kept: (255, START), left: 0., beat: 0., trot: 0, layers: 0, chord: 0, rng: Rng(2_463_534_242), air: (30., 8., 0.), swell: (0., 0.3), next: 4., chirps: 0, chirp: 0., pitch: 0., visits: [2; 16] } }
    pub fn cue(&mut self, c: Cue) { self.cue = c; }
    /// Someone else has made a sound: the player a note, or the game a chime.
    pub fn heard(&mut self, player: bool) { if player { self.played = 0.; } else { self.scene = 0.; } }
    /// For the test tool: theme, part, unit, whether it rests, and which layers play.
    pub fn state(&self) -> (u8, u8, u16, bool, u8) { (self.now, self.pos.part, self.pos.unit, self.pos.rest > 0., self.layers) }
    /// The noise of the air: two filters and a loudness.
    pub fn air(&self) -> (i32, i32, f32) { let g = self.air.2 * (1. - self.deep() * (0.5 + 0.25 * (sin(self.swell.0) + sin(self.swell.1)))); (self.air.0 as i32, self.air.1 as i32, g * 4.) }
    fn deep(&self) -> f32 { AIRS[self.spot as usize].deep }

    pub fn tick(&mut self, p: &mut Plan) {
        for t in [&mut self.since, &mut self.played, &mut self.scene, &mut self.kept_t] { *t += DT; }
        self.travel(); self.breeze(p);
        // The player's notes come first: the band steps back at once and returns slowly.
        let early = matches!(self.cue.tune, Tune::Title | Tune::Hatch); let quiet = self.played < 0.1 || self.cue.playing && !early && self.played < 3.6; let to = if quiet { 0.2 } else { 1. };
        self.duck += (to - self.duck) * if quiet { DT * 25. } else { DT * 1.1 };
        let listen = self.cue.tune == Tune::Listen; let (to, secs) = if listen { (0., 0.35) } else if self.leaving { (0., self.pace().1) } else { (1., 1.2) };
        let g = self.gain; let step = DT * recip(secs); self.gain = if to > g { (g + step).min(to) } else { (g - step).max(to) };
        if self.now == 255 { p.bus = 0.; return; }
        let t = &THEMES[self.now as usize]; let dark = self.cue.night && self.now < 9; p.bus = self.gain * self.gain * self.duck * t.gain * if dark { 0.72 } else { 1. };
        // Notes that nobody would hear are not played: the tune waits where it is.
        if listen && self.gain <= 0. { return; }
        if self.pos.rest > 0. { self.pos.rest -= DT; if self.pos.rest <= 0. { self.left = 0.; self.trot = 9; } return; }
        let unit = t.unit * if dark { 1.16 } else { 1. } * if self.cue.season == 2 && self.now < 9 { 1.03 } else { 1. };
        self.left -= DT; while self.left <= 0. && self.pos.rest <= 0. { self.left += unit * if self.pos.unit & 1 == 0 { 1. + t.swing } else { 1. - t.swing }; self.step(p, t, unit); }
        // On Gale's back there are hooves under it all: long, short-short.
        if self.cue.riding && self.now < 9 {
            let mut b = unit * t.beat as f32; if b > 0.75 { b *= 0.5; } self.beat += DT; if self.beat >= b { self.beat -= b; self.trot = 0; }
            let at: [f32; 3] = if t.beat == 3 { [0., 0.34, 0.67] } else { [0., 0.5, 0.75] };
            if self.trot < 3 && self.beat >= at[self.trot as usize] * b { let k = self.trot as usize; p.strike(HOOF, [250., 330., 290.][k], 20, [0.12, 0.06, 0.08][k] * if dark { 0.8 } else { 1. }, false); self.trot += 1; }
        }
    }
    /// How long a new place must be wanted, how long the old tune takes to go, and how long it must have played.
    fn pace(&self) -> (f32, f32, f32) { match self.cue.tune { Tune::Land(_) if self.cue.asleep || self.now == SLEEP as u8 => (0.3, 1.4, 0.), Tune::Land(_) if self.now < 9 => (1., 1.7, 5.), Tune::Race => (0., 0.4, 0.), Tune::Land(_) | Tune::Indoors => (0.2, 0.9, 1.), _ => (0., 0.8, 0.) } }
    /// Goes from one theme to the next: waits until the pet has really crossed over, fades, and takes up a tune that was left not long ago.
    #[cfg_attr(feature = "mono", inline(never))] fn travel(&mut self) {
        let Some(k) = place(self.cue.tune) else { self.leaving = false; return }; let to = if self.cue.asleep { SLEEP } else { k } as u8;
        if self.now == 255 { self.visits[to as usize & 15] = 0; self.now = to; self.spot = k as u8; self.pos = START; self.since = 0.; return; }
        let pace = self.pace(); if self.leaving {
            if to == self.now { self.leaving = false; self.want = 0.; self.spot = k as u8; return; } if self.gain > 0. { return; } self.leaving = false;
            let old = (self.now, self.pos); self.pos = if self.kept.0 == to && self.kept_t < 90. { self.kept.1 } else { self.visits[to as usize & 15] = (self.visits[to as usize & 15] + 1) % 3; At { turn: self.visits[to as usize & 15] % 3, ..START } }; self.pos.rest = self.pos.rest.min(3.);
            // A tune played now, slept through or left by a door can go on later.
            if old.0 < 9 { self.kept = old; self.kept_t = 0.; }
            self.now = to; self.spot = k as u8; self.since = 0.; self.want = 0.; self.left = 0.; return;
        }
        if to == self.now { self.want = 0.; self.spot = k as u8; return; }
        self.want += DT; if self.want >= pace.0 && self.since >= pace.2 { self.leaving = true; self.spot = k as u8; }
    }
    fn busy(&self) -> bool { self.scene < 4.5 || self.played < 6. }
    /// Who plays in this part. Things begin and end with a phrase, never in the middle of one.
    fn arrange(&self, t: &Theme) -> u8 {
        let (part, round) = (self.pos.part, self.pos.round); let (told, night) = (self.cue.told, self.cue.night); let later = part > 0 || round > 0;
        match self.now {
            15 => return TUNE, 10 => return TUNE | ARP,
            13 => return if round > 0 { TUNE | SECOND | ARP | BASSES | PADS | BELLS | FULL } else { [PADS | ARP, PADS | ARP | TUNE, PADS | ARP | TUNE | SECOND | BASSES, PADS | ARP | TUNE | SECOND | BASSES | BELLS | FULL][part as usize & 3] },
            // The scene plays this song itself now and then, and so does the player: two at once would be a muddle.
            14 => return ARP | BASSES | PADS | if self.busy() { 0 } else if part & 1 == 1 { TUNE | SECOND } else { TUNE },
            _ => {}
        }
        let mut l = TUNE | ARP | BASSES; if t.pad > 1 || t.pad == 1 && told { l |= PADS; }
        if night && self.now < 9 { if told && part & 1 == 1 || t.echo > 0 { l |= SECOND; } return l; }
        if told || later || t.echo > 0 { l |= SECOND; } if told || later { l |= DRUMS; } if told { l |= FULL | BELLS; } if self.cue.season == 3 && self.now < 9 { l |= BELLS; } l
    }
    /// One unit of the theme.
    #[cfg_attr(feature = "mono", inline(never))] fn step(&mut self, p: &mut Plan, t: &Theme, unit: f32) {
        let u = self.pos.unit; if u == 0 { self.layers = self.arrange(t); self.pos.at = [0; 2]; self.pos.wait = [0, t.echo]; } if self.now == 14 && self.busy() { self.layers &= !(TUNE | SECOND); }
        let part = &t.parts[t.form[self.pos.part as usize % t.form.len()] as usize]; let l = self.layers; let bar = t.bar as u16; let on = u % bar; let night = self.cue.night && self.now < 9;
        if on == 0 {
            let mut c = part.chords[(u / bar) as usize % part.chords.len()]; let n = u / bar;
            // By night the bright chord in the middle of a line turns to its darker neighbour.
            if night && c == b'G' && n % 4 != 3 && n > 0 { c = b'E'; } self.chord = chord(c) as u8;
        }
        if on == 0 && u == 0 || t.beat == 3 && on % 3 == 0 || t.beat == 2 && on % 2 == 0 { self.beat = 0.; self.trot = 0; }
        let (_, root, tones, held) = CHORDS[self.chord as usize]; let tone = |k: usize| tones[k & 3] + 12 * (k as u8 >> 2); let blocks = |secs: f32| (secs * TICKS) as u16;
        let soft = 1. - 0.12 * self.rng.f(); let v = soft * if on == 0 { 1. } else if on % t.beat as u16 == 0 { 0.9 } else { 0.78 };
        // The tune, then the second voice.
        for k in 0..2 {
            if self.pos.wait[k] == 0 {
                let line = if k == 0 || t.echo > 0 { part.tune } else { part.second };
                if let Some((note, n)) = read(line, &mut self.pos.at[k]) {
                    self.pos.wait[k] = n;
                    let mine = l & [TUNE, SECOND][k] != 0;
                    if let (Some(m), true) = (note, mine) {
                        let long = n as f32 * unit; let turn = (self.pos.round + self.pos.turn) as usize % 3;
                        let inst = if k == 1 { t.second } else if night { t.night } else { t.leads[turn] };
                        // Deep notes need a little more on a small speaker, high ones less.
                        let level = if k == 1 { if t.echo > 0 { 0.055 } else { 0.07 } } else { 0.15 } * loud(inst) * if m > 79 { 0.8 } else if m < 65 { 1.15 } else { 1. };
                        p.strike(inst, hz(m), blocks(long * t.gate), level * v, false);
                        // Every third time round, long notes are answered by a small bell an octave higher.
                        if k == 0 && turn == 2 && n as u16 >= bar / 2 && self.now < 10 && m < 78 { p.strike(MBOX, hz(m + 12), blocks(0.8), 0.028 * v, false); }
                    }
                } else { self.pos.wait[k] = 255; }
            }
            self.pos.wait[k] -= 1;
        }
        let at = |s: &[u8]| s[u as usize % s.len()]; let full = l & FULL != 0;
        if l & ARP != 0 { let c = at(if full { t.arp.2 } else { t.arp.1 }); let a = 0.062 * v * loud(t.arp.0);
            if c == b'c' { for k in 0..3 { p.strike(t.arp.0, hz(tone(k + 1)), blocks(unit * bar as f32 * 0.9), a * 0.75, false); } }
            else if c.is_ascii_digit() && !(night && self.now != 2 && u / bar & 1 == 1 && on > bar / 2) { p.strike(t.arp.0, hz(tone((c - b'0') as usize)), blocks(unit * 2.5), a, false); } }
        if l & BASSES != 0 { let c = at(t.bass.1); let long = match t.bass.0 { DRONE => unit * if t.bass.1.contains(&b'5') { bar as f32 * 0.55 } else { bar as f32 * 0.92 }, WOBBLE => unit * 1.1, _ => unit * 2.4 };
            // Fifths of these roots are all in the scale, but the one over B; nothing below G, which no small speaker plays.
            let m = match c { b'0' => root, b'5' => if root == 47 { 55 } else { root + 7 }, b'1'..=b'3' => tones[(c - b'0') as usize] - 12, _ => 0 };
            if m > 0 { p.strike(t.bass.0, hz(m) * if t.bass.0 == WOBBLE { SCOOP } else { 1. }, blocks(long), 0.115 * v * loud(t.bass.0), false); } }
        if l & PADS != 0 && on == 0 { let long = blocks(unit * bar as f32 * 0.9); let two = if t.pad == 3 { [root + 12, root + 19] } else { held }; for m in two { p.strike(PAD, hz(m), long, 0.026, false); } }
        if l & BELLS != 0 && on == 0 { p.strike(GLASS, hz(tone(2) + 12), blocks(0.9), 0.024, false); }
        if l & DRUMS != 0 { match at(if full { t.drum.1 } else { t.drum.0 }) { b'd' => p.strike(DRUM, 210., 90, 0.17 * v, false), b't' => p.strike(TAP, 520., 40, 0.06 * v, false), b's' => p.strike(SAND, 440., 30, 0.02 * v, false), b'h' => p.strike(HEART, 118., 200, 0.09 * v, false), b'k' => { let f = if self.rng.f() < 0.5 { 147. } else { 196. }; p.strike(CROAK, f, 75, 0.075 * v, false) } _ => {} } }
        self.pos.unit += 1;
        if self.pos.unit >= bar * part.chords.len() as u16 {
            self.pos.unit = 0; self.pos.part += 1;
            if self.pos.part as usize >= t.form.len() { self.pos.part = 0; self.pos.round = if self.pos.round >= 5 { 3 } else { self.pos.round + 1 }; self.pos.rest = t.rest.0 + t.rest.1 * self.rng.f(); }
        }
    }
    /// Wind, water, and those who live there.
    fn breeze(&mut self, p: &mut Plan) {
        let a = &AIRS[self.spot as usize]; let winter = self.cue.season == 3 && self.spot < 9; let listen = self.cue.tune == Tune::Listen;
        let loud = a.loud * if listen || self.cue.asleep { 0.5 } else if winter { 1.25 } else { 1. }; let k = DT * 0.9;
        self.air.0 += (a.lo as f32 - self.air.0) * k; self.air.1 += (a.hi as f32 - self.air.1) * k; self.air.2 += (loud - self.air.2) * k;
        let s = a.swell * DT * TAU; self.swell.0 += s; self.swell.1 += s * 1.618; if self.swell.0 > TAU { self.swell.0 -= TAU; } if self.swell.1 > TAU { self.swell.1 -= TAU; }
        p.airy = if self.duck < 0.8 { 0.5 } else { 1. };
        if self.chirps > 0 { self.chirp -= DT; if self.chirp <= 0. { self.chirps -= 1; self.chirp = match self.voice() { CRICKET => 0.42, BIRD => 0.17, CROAK => 0.3, _ => 0.21 }; self.pitch *= [1., 1.12, 0.94, 1.06][(self.rng.next() >> 9 & 3) as usize]; self.call(p); } }
        self.next -= DT; if self.next > 0. { return; }
        let who = if self.cue.night { a.night } else { a.day }; self.next = who.1 * (0.5 + self.rng.f()) * if self.cue.season == 0 { 0.8 } else { 1. };
        // In winter the birds, crickets and frogs are away or asleep; nobody disturbs a lesson.
        if who.0 == 255 || listen || winter && who.0 != DRIP || self.chirps > 0 { return; }
        let r = self.rng.f(); self.pitch = match who.0 { CRICKET => 2500. + 250. * r, BIRD => 1350. + 500. * r, CROAK => 130. + 80. * r, _ => 700. + 500. * r }; self.chirps = 1 + (self.rng.next() >> 7) as u8 % if who.0 == DRIP { 2 } else { 3 }; self.chirp = 0.;
    }
    fn voice(&self) -> u8 { let a = &AIRS[self.spot as usize]; if self.cue.night { a.night.0 } else { a.day.0 } }
    #[cfg_attr(feature = "mono", inline(never))] fn call(&mut self, p: &mut Plan) {
        let who = self.voice(); let v = 0.6 + 0.4 * self.rng.f(); let (gate, loud) = match who { CRICKET => (130, 0.0065), BIRD => (55, 0.011), CROAK => (90, 0.022), DRIP => (40, 0.02), _ => return };
        p.strike(who, self.pitch, gate, loud * v * if self.cue.asleep { 0.6 } else { 1. }, true);
    }
}
/// The wobbly bass slides up into its note: its `glide`, sixty blocks long, from this far below.
const SCOOP: f32 = { let mut k = 1.; let mut n = 0; while n < 60 { k /= SLIDE; n += 1; } k }; const SLIDE: f32 = 1.0015;
/// Evens out how loud the instruments seem.
fn loud(i: u8) -> f32 { match i { HORN => 0.62, OBOE => 0.6, CLAR => 0.72, WHISTLE => 0.7, BREATH => 0.75, PIZZ => 1.25, PLUCK => 1., MARIMBA => 1.12, DRONE => 0.45, WOBBLE => 0.7, GLASS | MBOX | CRYSTAL => 0.95, _ => 1. } }
