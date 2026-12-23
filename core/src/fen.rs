//! Croak Fen: Bulla, a broad old fen toad with a moss moustache, leads a choir of three who sit on leaves in the middle pool and have forgotten their
//! tune. Each remembers a few notes, and is sure of them once the pet has played them back. Afterwards the pool answers every note, a jump from a
//! leaf goes high, and at night the choir hums among fireflies.
use super::*; use super::tales::*;
const K: usize = FEN;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, stand, draw, update, hint, act, mark, note, goal, ..NOTHING };

/// The pool, Bulla on its shore where the path comes in, and the three leaves: Nib, Dumple and Loo.
const POOL: V3 = REGIONS[K].at; const BULLA: V3 = v3(-33.3, 0., -34.0); const SEAT: [V3; 3] = [v3(-38.44, 0., -33.49), v3(-40.54, 0., -36.27), v3(-37.21, 0., -38.43)];
/// How wide a leaf is, and how high it lies.
const LEAF: f32 = 0.92; const TOP: f32 = WATER + 0.07;
const HUE: [V3; 3] = [rgb(0xd08064), rgb(0x7096ae), rgb(0xd2a850)];
/// The whole tune, which note begins each singer's part, and when each note comes when all sing it together.
static TUNE: [u8; 9] = [1, 3, 3, 1, 2, 2, 4, 3, 0]; const FROM: [usize; 4] = [0, 2, 5, 9];
const WHEN: [f32; 9] = [1.0, 1.5, 2.5, 3.0, 3.5, 4.5, 5.0, 5.5, 6.0]; const END: f32 = 7.8;
/// Seconds from note to note when one sings alone; how near the pet has to come; seconds until it is sung once more by itself.
const BEAT: f32 = 0.62; const EAR: f32 = 3.5; const AGAIN: f32 = 10.;

// What the shared state means here. `got`: who is sure of their part again. `n`: bits 0 and 1, who is singing to the pet (1 to 3, or 0);
// bits 2 to 4, how many notes the pet has played back, or afterwards the note (1 to 5) still to be echoed; bits 5 and 6, what Bulla says next.
// `t`: the clock of the part being sung, below zero while drawing breath, and afterwards seconds until the echo.
// `u`: seconds of giggling left, and once all are ready the clock of the great song (0 when it is quiet).
// `at`: x, who made a sound last (3 for all); y, how long the mouth stays open; z, seconds of fireflies left.
fn part(k: usize) -> &'static [u8] { &TUNE[FROM[k]..FROM[k + 1]] }
fn sure(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn who(g: &Game) -> Option<usize> { let c = g.tales.n[K] & 3; if g.tales.step[K] == ASKED && c > 0 { Some(c as usize - 1) } else { None } }
fn count(g: &Game) -> usize { (g.tales.n[K] >> 2 & 7) as usize }
fn set(g: &mut Game, who: u8, count: usize) { g.tales.n[K] = g.tales.n[K] & 0x60 | who | (count as u8) << 2; }
fn sung(k: usize) -> f32 { part(k).len() as f32 * BEAT }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); x * x + z * z }
fn head(k: usize) -> V3 { v3(SEAT[k].x, TOP + 0.8, SEAT[k].z) }
/// A singer, or all three, open their mouths for `secs`.
fn open(g: &mut Game, k: usize, secs: f32) { g.tales.at[K].x = k as f32; g.tales.at[K].y = secs; }
fn puff(g: &mut Game, k: usize, n: usize) { let a = g.rng.f() * TAU; g.part(head(k), v3(0.35 * cos(a), 0.9, 0.35 * sin(a)), NOTE_COL[TONE[n]], 1.2, 0.); }
fn solo(g: &mut Game, k: usize, n: usize) { g.synth.play(Tone::Whale, SCALE[n], 0., 0.62, 0.34); g.synth.play(Tone::Chime, SCALE[n], 0., 0.7, 0.2); g.note_flash[n] = 1.; open(g, k, 0.45); puff(g, k, n); }

fn collide(w: &World, p: &mut V3) {
    let mut push = |c: V3, r: f32, top: f32| { let d = flat(*p, c); if d < r * r && d > 1e-6 && p.y < top { let k = r * inv_sqrt(d); p.x = c.x + (p.x - c.x) * k; p.z = c.z + (p.z - c.z) * k; } };
    push(BULLA, 0.62, w.floor(BULLA.x, BULLA.z) + 1.2);
    // A swimmer goes round the leaves; whoever stands on one has the singer beside them.
    for c in SEAT { push(c, 0.44, TOP + 0.8); push(c, LEAF, TOP - 0.3); }
}
fn stand(_: &World, p: V3) -> Option<f32> { if p.y > TOP - 0.3 && SEAT.iter().any(|c| flat(p, *c) < LEAF * LEAF) { Some(TOP) } else { None } }
fn hint(g: &Game) -> Option<&'static str> {
    if g.mount { return None; } let step = g.tales.step[K];
    if step >= READY && g.tales.u[K] > 0. { return None; }
    if g.by(BULLA, 2.3) { return Some(match step { READY => "E: start the song", DONE => "E: hear the choir", _ => "E: talk to Bulla" }); }
    let k = (0..3).find(|k| g.by(SEAT[*k], 2.7))?; Some(if who(g) == Some(k) { "E: hear it again" } else { ["E: talk to Nib", "E: talk to Dumple", "E: talk to Loo"][k] })
}
fn act(g: &mut Game) {
    let step = g.tales.step[K];
    if g.by(BULLA, 2.3) {
        g.face(BULLA); g.synth.play(Tone::Whale, 98., 20., 0.4, 0.3);
        match step {
            NEW => g.tale_ask(K, "Our choir forgot its song! Help them?"),
            ASKED => g.tell("Go to a singer, then play it back!"),
            READY => { g.tales.u[K] = 0.01; g.tell("All together now! And one, two..."); }
            _ => { let n = g.tales.n[K]; g.tales.n[K] = n & 31 | ((n >> 5) + 1) % 3 << 5; g.tales.u[K] = 0.01; g.tell(["Play any note, the pool will answer!", "Jump from a leaf. Up you go! Boing!", "At night we hum with the fireflies"][(n >> 5) as usize % 3]); }
        } return;
    }
    let Some(k) = (0..3).find(|k| g.by(SEAT[*k], 2.7)) else { return }; g.face(SEAT[k]);
    if who(g) == Some(k) { set(g, k as u8 + 1, 0); g.tales.t[K] = -0.3; return; }
    match step {
        NEW => g.tell(["Hm hm... how did it go? Ask Bulla!", "La la... no. Ask Bulla for help!", "Oooh... I forgot! Bulla is so sad"][k]),
        DONE => { let n = part(k)[0] as usize; solo(g, k, n); g.tell(["I am Nib! Small, but so loud!", "Dumple is me. I sing with my tummy!", "I am Loo. The low notes are my best!"][k]); }
        _ => { let n = part(k)[0] as usize; solo(g, k, n); g.tell(if step == READY { "We are ready! Tell Bulla" } else { "Now I know it! Thank you!" }); }
    }
}
/// The pet has played a note: to a singer it is an answer, in the great song it is one more voice, and later on the pool sends it back.
fn note(g: &mut Game, n: usize) -> bool {
    let step = g.tales.step[K];
    if step >= READY && g.tales.u[K] > 0. { let q = g.pos + v3(0., 1.2, 0.); g.burst(q, 6, NOTE_COL[TONE[n]], 1.4); g.happy = 1.; return true; }
    if step == DONE { if flat(g.pos, POOL) < 81. { if g.tales.t[K] > 0. { echo(g); } g.tales.t[K] = 0.34; set(g, 0, n + 1); } return false; }
    let Some(k) = who(g) else { return false }; let p = part(k); let c = count(g); let done = g.tales.t[K] >= sung(k);
    if p[c.min(p.len() - 1)] as usize == n {
        g.tales.t[K] = sung(k); g.tales.u[K] = 0.; puff(g, k, n); open(g, k, 0.3);
        if c + 1 < p.len() { set(g, k as u8 + 1, c + 1); return true; }
        set(g, 0, 0); let q = head(k); g.tale_got(K, k as u8, q, HUE[k]); open(g, k, 1.4);
        if g.tales.got[K] & 7 == 7 { g.tale_ready(K, "All three know it! Go to Bulla"); } else { g.tell(["Yes, that is it! says Nib", "Oh yes! My tummy remembers!", "Aah, there it is! sings Loo"][k]); }
    } else if done || c > 0 {
        // Nobody minds a wrong note: it tickles, and then the part is sung once more.
        set(g, k as u8 + 1, 0); g.tales.t[K] = -1.3; g.tales.u[K] = 1.; g.tell("Hihihi, that tickles! Listen again"); for i in 0..3 { g.synth.play(Tone::Blip, 620. + 130. * i as f32, 900., 0.09 + 0.07 * i as f32, 0.14); }
    } true
}
/// The pool's answer: the same note a fifth lower, from one of the three.
fn echo(g: &mut Game) {
    let c = count(g); g.tales.t[K] = 0.; set(g, 0, 0); if c == 0 { return; } let n = (c - 1).min(4); let f = SCALE[n] * (2. / 3.);
    g.synth.play(Tone::Whale, f, -25., 0.5, 0.4); g.synth.play(Tone::Blip, f * 0.5, -60., 0.14, 0.2); open(g, n % 3, 0.5); puff(g, n % 3, n); let c = SEAT[n % 3]; g.ripple(v3(c.x, WATER, c.z));
}
/// The next singer to visit: the one who is singing to the pet, or the first who is not sure yet.
fn next(g: &Game) -> Option<usize> { who(g).or_else(|| (0..3).find(|k| !sure(g, *k))) }
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    match g.tales.step[K] {
        NEW => Some((BULLA, "Say hello to Bulla the toad")),
        ASKED => next(g).map(|k| (SEAT[k], if who(g).is_some() { ["Play it back: keys S F", "Play it back: keys F S D", "Play it back: keys D G F A"][k] } else { ["Listen to little Nib on her leaf", "Listen to round Dumple", "Listen to tall Loo"][k] })),
        READY => Some((BULLA, if g.tales.u[K] > 0. { "Sing along: play any note!" } else { "Bulla can start the song now" })),
        _ => None,
    }
}
/// While the pet stands and listens, the view drifts round until what it hears is in sight, `off` to the side of the pet.
fn watch(g: &mut Game, c: V3, off: f32, dt: f32) { if g.speed < 0.1 && g.prev.cam == 0. && g.act == Act::Free { let a = atan2(c.x - g.pos.x, c.z - g.pos.z) + off; g.cam_yaw += wrap_angle(a - g.cam_yaw) * (dt * 1.5).min(1.); } }
fn update(g: &mut Game, dt: f32) {
    // No new mope comes and mixes its own notes in while the pet is learning or singing.
    if who(g).is_some() || g.tales.step[K] >= READY && g.tales.u[K] > 0. { g.fun.wait = g.fun.wait.max(5.); }
    let s = &mut g.tales; let step = s.step[K]; s.at[K].y = (s.at[K].y - dt).max(0.); s.at[K].z = (s.at[K].z - dt).max(0.);
    if step == ASKED {
        s.u[K] = (s.u[K] - dt).max(0.);
        let Some(k) = who(g) else {
            // Whoever is nearest and not sure yet begins as soon as the pet is close.
            if g.act != Act::Free { return; } let mut best = (EAR * EAR, 9); for k in 0..3 { let d = flat(g.pos, SEAT[k]); if !sure(g, k) && d < best.0 && abs(g.pos.y - TOP) < 2.5 { best = (d, k); } }
            if best.1 < 3 { set(g, best.1 as u8 + 1, 0); g.tales.t[K] = -0.5; } return;
        };
        if flat(g.pos, SEAT[k]) > 5.5 * 5.5 { set(g, 0, 0); g.tales.u[K] = 0.; return; }
        watch(g, SEAT[k], 0.45, dt); let was = g.tales.t[K]; let now = was + dt; g.tales.t[K] = now; let p = part(k);
        if now >= 0. && now < sung(k) { let i = (now / BEAT) as usize; if (was < 0. || (was / BEAT) as usize != i) && i < p.len() { solo(g, k, p[i] as usize); } }
        else if was < sung(k) && now >= sung(k) { g.say(["Your turn, says Nib! Play S F", "Now you, says Dumple! Play F S D", "Your turn, hums Loo! Play D G F A"][k], ""); g.msg_t = 6.; }
        else if now > sung(k) + AGAIN { set(g, k as u8 + 1, 0); g.tales.t[K] = -0.3; }
        return;
    }
    if step < READY { return; }
    if g.tales.u[K] > 0. {
        if flat(g.pos, POOL) < 100. {
            // Not from right behind Bulla's broad back.
            let q = g.pos; let o = wrap_angle(atan2(POOL.x - q.x, POOL.z - q.z) + PI - atan2(BULLA.x - q.x, BULLA.z - q.z)); let off = if abs(o) < 0.95 { (0.95 - abs(o)) * if o < 0. { -1. } else { 1. } } else { 0. }; watch(g, POOL, off, dt); }
        let was = g.tales.u[K]; let now = was + dt; g.tales.u[K] = now;
        for i in 0..9 { if was < WHEN[i] && now >= WHEN[i] {
            let n = TUNE[i] as usize; let f = SCALE[n]; g.synth.play(Tone::Whale, f, 0., 0.7, 0.26); g.synth.play(Tone::Whale, f * (2. / 3.), 0., 0.7, 0.2); g.synth.play(Tone::Chime, f * 2., 0., 0.8, 0.16);
            g.note_flash[n] = 1.; open(g, 3, 0.42); for k in 0..3 { puff(g, k, n); }
        } }
        if now >= END { g.tales.u[K] = 0.; g.tales.at[K].z = 20.; if step == READY { g.tale_end(K, "Our song is back! Look, fireflies!"); } }
        return;
    }
    if step != DONE { return; }
    if g.tales.t[K] > 0. { g.tales.t[K] -= dt; if g.tales.t[K] <= 0. { echo(g); } }
    // A leaf throws a jumper high into the air.
    if !g.mount && !g.grounded && g.vel.y > 4.8 && g.vel.y < 5.7 && g.flaps == 0 && g.pos.y > TOP - 0.05 && g.pos.y < TOP + 0.4 { if let Some(k) = (0..3).find(|k| flat(g.pos, SEAT[*k]) < LEAF * LEAF) {
        g.vel.y = 9.; g.squash = -0.3; g.happy = 1.5; let n = part(k)[1] as usize; solo(g, k, n); g.synth.play(Tone::Blip, 240., 1500., 0.22, 0.2); let c = SEAT[k]; g.ripple(v3(c.x, WATER, c.z)); } }
    // At night they hum the tune, very slowly.
    if dark(g) { let d = flat(g.pos, POOL); let k = g.t * 0.36; if d < 576. && floor(k) != floor(k - dt * 0.36) { let n = TUNE[k as usize % 9] as usize; g.synth.play(Tone::Whale, SCALE[n] * 0.5, 0., 2.6, 0.13 * smooth(576., 60., d)); open(g, 3, 1.6); let q = k as usize % 3; puff(g, q, n); } }
}
fn dark(g: &Game) -> bool { g.day > 0.54 && g.day < 0.95 }

// ---- drawing ----
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    if !g.sees(POOL + v3(0., 0.8, 0.), 6.5) { return; } let t = s.t; let step = s.tales.step[K]; let song = if step >= READY { s.tales.u[K] } else { 0. }; let voice = s.tales.at[K];
    for k in 0..3 {
        let c = SEAT[k]; let d = flat(c, g.eye); if d > 3600. { continue; } let p = v3(c.x, TOP + 0.012 * sin(t * 1.3 + k as f32 * 2.), c.z); if !g.sees(p + v3(0., 0.4, 0.), 1.1) { continue; }
        leaf(g, p, k as f32 * 2.1 + 0.6, d);
        // They look at the pet when it is near, else over the water to Bulla.
        let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(8., 5.5, to.len()); let out = atan2(BULLA.x - p.x, BULLA.z - p.z); let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
        let mine = voice.x as usize == k || voice.x as usize == 3; let sing = if mine { smooth(0., 0.12, voice.y) } else { 0. }; let joy = if mine && voice.x < 3. { smooth(0.5, 0.8, voice.y) } else { 0. };
        let giggle = if who(s) == Some(k) { smooth(0., 0.2, s.tales.u[K]) } else { 0. }; let q = p + v3(0., 0.16 * joy * abs(sin(t * 7.)) + 0.035 * giggle * abs(sin(t * 16.)), 0.);
        singer(g, &M::trans(q).ry(yaw).rz(0.12 * giggle * sin(t * 21.) + if song > 0. { 0.09 * sin(t * 5.2) } else { 0.03 * sin(t * 1.1 + k as f32) }), k, d, sing, giggle.max(joy), night, t + k as f32 * 1.9);
        if step == ASKED && !sure(s, k) && who(s) != Some(k) { g.glow(p + v3(0., 1.35 + 0.08 * sin(t * 4. + k as f32), 0.), 0.34, HUE[k]); }
    }
    let d = flat(BULLA, g.eye); if d < 3600. { let p = v3(BULLA.x, s.world.seat(g, v3(BULLA.x, s.world.floor(BULLA.x, BULLA.z), BULLA.z)), BULLA.z); if g.sees(p + v3(0., 0.7, 0.), 1.3) { bulla(s, g, p, d, song, night); } }
    if step == DONE && (night > 0.15 || voice.z > 0.) { flies(g, t, night, voice.z); }
    // The notes to play, over the head of whoever sings them.
    if s.act != Act::Free || s.page > 0 { return; }
    if song > 0. { let i = WHEN.iter().filter(|w| **w <= song).count(); if i > 0 && flat(s.pos, POOL) < 200. { tiles(g, &TUNE[..i], 9, i, false, (120., 50.), 1, t); } }
    else if let Some(k) = who(s) {
        let c = s.tales.t[K]; let p = part(k); let q = g.project(v3(SEAT[k].x, TOP + 1.25, SEAT[k].z), V3::default()); let at = if q.w > 0. { (q.x * (1. / SF), q.y * (1. / SF)) } else { (120., 60.) };
        if c >= sung(k) { tiles(g, p, p.len(), count(s), true, at, 2, t); } else if c >= 0. { let i = (c / BEAT) as usize + 1; tiles(g, &p[..i.min(p.len())], p.len(), i, false, at, 2, t); }
    }
}
/// Notes as coloured tiles with their letters, in front of everything, their lower edge at `at`. `all` is how many there will be. While the pet
/// answers, the `n` notes it has already played are dark and the next one bobs; while someone sings, note `n` is the newest.
fn tiles(g: &mut Gfx, notes: &[u8], all: usize, n: usize, answer: bool, at: (f32, f32), size: i32, t: f32) {
    let (w, h) = (6 * size + 5, 8 * size + 4); let full = all as i32 * (w + 1) - 1; let x0 = (at.0 as i32 - full / 2).clamp(26, 236 - full); let y0 = (at.1 as i32 - h).clamp(38, 84); let (ink, white) = (rgb(0x181230), rgb(0xfffaf0));
    // A spot on the screen, just in front of the camera.
    const Z: f32 = NEAR * 1.03; let up = v3(0., 1., 0.); let (cy, k) = (g.cy, Z * recip(g.focal)); let (eye, fw, rt) = (g.eye, g.fw, g.rt); let spot = move |x: i32, y: i32| eye + fw * Z + rt * (((x as f32 + 0.3) * SF - W as f32 * 0.5) * k) + up * ((cy - (y as f32 + 0.3) * SF) * k);
    for (i, q) in notes.iter().enumerate() {
        let q = *q as usize; let now = if answer { i == n } else { i + 1 == n }; let gone = answer && i < n; let x = x0 + i as i32 * (w + 1); let y = y0 - if now { (2.4 * abs(sin(t * 5.))) as i32 } else { 0 };
        let mut card = |x: i32, y: i32, w: i32, h: i32, c: V3| { let v = |x: i32, y: i32| Sv { x: x as f32 * SF, y: y as f32 * SF, w: 60000., c, u: 0, v: 0 }; g.tri::<OPAQUE>(v(x, y), v(x + w, y), v(x + w, y + h), false); g.tri::<OPAQUE>(v(x, y), v(x + w, y + h), v(x, y + h), false); };
        card(x - 1, y - 1, w + 2, h + 2, if now { white } else { ink }); let c = NOTE_COL[TONE[q]]; card(x, y, w, h, if gone { rgb(0x4a4468) } else { c });
        for (i, col) in crate::font::glyph(KEYS[q]).iter().enumerate() { for j in 0..7 { if col >> j & 1 == 1 { g.dot(spot(x + 3 + i as i32 * size, y + 3 + j * size), size, if gone { c } else { ink }); } } }
    }
}
/// A big round leaf with a notch, its rim turned up.
fn leaf(g: &mut Gfx, p: V3, turn: f32, d: f32) {
    let n = if d < 400. { 11 } else { 6 }; let green = rgb(0x6f9a4c); let up = v3(0., 1., 0.); let ink = |g: &Gfx, a: f32, r: f32, y: f32, c: V3| { let q = p + v3(r * cos(a), y, r * sin(a)); let s = g.shade(q, up, c); g.project(q, s) };
    let mid = ink(g, turn, 0.1, 0., green * 0.8); let at = |j: usize| turn + 0.2 + (TAU - 0.4) * j as f32 / n as f32;
    for j in 0..n { let (a, b) = (at(j), at(j + 1)); let c = if j & 1 == 0 { green } else { green * 0.93 }; let (q, r) = (ink(g, a, LEAF * 0.9, 0., c), ink(g, b, LEAF * 0.9, 0., c)); g.tri::<OPAQUE>(mid, q, r, false);
        if d < 400. { let (e, f) = (ink(g, a, LEAF, 0.07, c * 1.25), ink(g, b, LEAF, 0.07, c * 1.25)); g.tri::<OPAQUE>(q, e, f, false); g.tri::<OPAQUE>(q, f, r, false); } }
}
/// One of the choir. Nib is a small round one with frilled cheeks, Dumple a plump one under a water flower, Loo a tall one with a crest of reed.
pub(super) fn singer(g: &mut Gfx, m: &M, k: usize, d: f32, sing: f32, glad: f32, night: f32, t: f32) {
    let (w, h) = [(0.25, 0.25), (0.34, 0.3), (0.21, 0.4)][k]; let coat = HUE[k]; let pale = coat.lerp(rgb(0xfff2d4), 0.68); let lit = 0.07 * night; let b = 0.012 * sin(t * 2.1);
    if d > 625. { ell(g, &m.at(v3(0., h, 0.)), v3(w, h, w), coat, 5, 3, lit); return; } let near = d < 100.;
    let body = m.at(v3(0., h * 0.95, 0.)); ell(g, &body, v3(w + b, h * (1. + 0.06 * sing), w * 0.94 + b), coat, 8, 5, lit);
    // The throat swells with every note.
    let y = h * 1.12; ell(g, &m.at(v3(0., y - 0.1 - 0.02 * sing, w * 0.55)), v3(w * (0.7 + 0.2 * sing), 0.14 + 0.05 * sing + b, w * (0.6 + 0.25 * sing)), pale, 7, 4, lit + 0.08 * sing);
    let top = h * 1.72; let shut = glad > 0.5 || t * 0.31 - floor(t * 0.31) < 0.04; let e = w * 0.56;
    if near { ell(g, &m.at(v3(0., y + 0.035, w * 0.9)), v3(0.055 + 0.03 * glad + 0.012 * sing, 0.014 + 0.05 * sing + 0.02 * glad, 0.04), rgb(0x5c2c38), 6, 3, 0.); }
    for x in [-1.0f32, 1.0] {
        ell(g, &m.at(v3(e * x, top, w * 0.42)), v3(0.1, 0.1, 0.09), coat * 1.05, 6, 4, lit); let q = m.at(v3(e * x * 1.04, top + 0.01, w * 0.42 + 0.062)); ell(g, &q, v3(0.062, if shut { 0.012 } else { 0.07 }, 0.045), rgb(0x1f1a2a), 6, 3, 0.);
        if near { if !shut { g.dot(q.pt(v3(0.016, 0.03, 0.045)), 1, rgb(0xfffaf0)); } ell(g, &m.at(v3(w * 0.62 * x, 0.03, w * 0.7)), v3(0.085, 0.035, 0.11), coat * 0.82, 5, 3, lit); }
        // Little arms: folded, or thrown wide on a long note.
        let a = m.at(v3(w * 0.86 * x, h * 0.95, 0.06)).rz(x * (0.5 + 1.0 * sing + 0.7 * glad)); ell(g, &a.at(v3(0., -0.09, 0.02)), v3(0.042, 0.12, 0.045), coat * 0.9, 4, 3, lit);
        if k == 0 { for i in 0..if near { 3 } else { 1 } { let l = m.at(v3(w * 0.8 * x, h * 1.3, -0.03)).rz(-x * (0.55 + 0.42 * i as f32 + 0.06 * sin(t * 2.3 + i as f32) - 0.2 * sing)); ell(g, &l.at(v3(0., 0.13, 0.)), v3(0.035, 0.14, 0.05), rgb(0xb0506a), 4, 3, lit); } }
    }
    match k {
        1 => { let f = m.at(v3(0.03, h * 1.9, 0.04)).rz(-0.15).rx(0.35); for i in 0..5 { let l = f.ry(i as f32 * 1.2566).rx(0.95); ell(g, &l.at(v3(0., 0.12, 0.02)), v3(0.08, 0.13, 0.03), rgb(0xf0c4d0), 4, 3, lit + 0.06); } ell(g, &f.at(v3(0., 0.08, 0.)), v3(0.06, 0.06, 0.06), rgb(0xf0c860), 4, 3, 0.2); }
        2 => for i in 0..3 { let l = m.at(v3(0., h * 1.85, -0.06)).rx(-0.25 - 0.3 * i as f32).rz((i as f32 - 1.) * 0.34 + 0.05 * sin(t * 1.7 + i as f32)); ell(g, &l.at(v3(0., 0.16, 0.)), v3(0.04, 0.19, 0.025), if i == 1 { rgb(0x96ac58) } else { rgb(0x7c964a) }, 4, 3, lit); },
        _ => {}
    }
}
/// Bulla: as broad as he is tall, olive and cream, with golden eyes under heavy lids, a moustache of moss, tails of leaves, and a bulrush for a baton.
pub(super) fn bulla(s: &Game, g: &mut Gfx, p: V3, d: f32, song: f32, night: f32) {
    let t = s.t; let step = s.tales.step[K]; let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = if song > 0. { 0. } else { smooth(9., 6., to.len()) }; let out = atan2(POOL.x - p.x, POOL.z - p.z); let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
    let b = 0.02 * sin(t * 1.7); let m = M::trans(p + v3(0., if song > 0. { 0.05 * abs(sin(t * 6.28)) } else { 0. }, 0.)).ry(yaw).rz(if song > 0. { 0.07 * sin(t * 6.28) } else { 0. }); let lit = 0.06 * night;
    let (coat, pale, moss, gold) = (rgb(0x84884e), rgb(0xe6d8a8), rgb(0x587a3c), rgb(0xe0a83c));
    if d > 625. { ell(g, &m.at(v3(0., 0.45, 0.)), v3(0.62, 0.47, 0.54), coat, 6, 3, lit); ell(g, &m.at(v3(0., 0.88, 0.1)), v3(0.5, 0.26, 0.4), coat * 1.08, 5, 3, lit); return; }
    // What is turned away from the camera is not worth drawing.
    let side = m.z.dot((g.eye - p).norm()); let (front, back) = (side > -0.2, side < 0.05); shadow(g, p + v3(0., 0.05, 0.), 0.8, 0.9);
    ell(g, &m.at(v3(0., 0.45, 0.)), v3(0.62 + b, 0.46, 0.54 + b), coat, 8, 4, lit); if front { ell(g, &m.at(v3(0., 0.38, 0.19)), v3(0.48 + b, 0.36, 0.43 + b), pale, 7, 4, lit); }
    let h = m.at(v3(0., 0.87 + b, 0.1)); ell(g, &h, v3(0.52, 0.27, 0.41), coat * 1.08, 8, 4, lit);
    // His chin fills with air, slowly, and more so when he sings along.
    let chin = 0.5 + 0.5 * sin(t * 1.7); let chin = if song > 0. { 0.5 + 0.5 * abs(sin(t * 6.28)) } else { 0.35 * chin }; if front { ell(g, &h.at(v3(0., -0.15, 0.17)), v3(0.4 + 0.05 * chin, 0.17 + 0.07 * chin, 0.27 + 0.07 * chin), pale * 1.03, 7, 3, lit); ell(g, &h.at(v3(0., -0.045, 0.3)), v3(0.31, 0.022, 0.135), rgb(0x54382e), 6, 3, 0.); }
    let shut = t * 0.23 - floor(t * 0.23) < 0.04;
    for x in [-1.0f32, 1.0] {
        ell(g, &h.at(v3(0.29 * x, 0.23, 0.1)), v3(0.155, 0.15, 0.14), coat * 1.12, 6, 3, lit); let e = h.at(v3(0.3 * x, 0.24, 0.185)); if front {
            ell(g, &e, v3(0.105, 0.11, 0.075), gold, 6, 3, 0.12 + 0.2 * night);
            ell(g, &e.at(v3(0.004, -0.005, 0.07)), v3(0.066, if shut { 0.008 } else { 0.055 }, 0.03), rgb(0x1f1a22), 5, 3, 0.); ell(g, &e.at(v3(0., if shut { 0.02 } else { 0.082 }, 0.012)).rz(-0.4 * x), v3(0.12, if shut { 0.1 } else { 0.05 }, 0.085), coat, 5, 3, lit); if !shut { g.dot(e.pt(v3(0.022, 0.014, 0.13)), 1, rgb(0xfffaf0)); }
            // The moustache.
            ell(g, &h.at(v3(0.17 * x, -0.035, 0.4)).rz(-x * (0.42 + 0.05 * sin(t * 2.2))), v3(0.2, 0.06, 0.055), moss, 5, 3, lit);
        }
        ell(g, &m.at(v3(0.42 * x, 0.06, 0.34)), v3(0.2, 0.07, 0.25), coat * 0.86, 5, 3, lit);
        if back { ell(g, &m.at(v3(0.2 * x, 0.42, -0.46)).rx(0.35).rz(0.1 * x), v3(0.2, 0.36, 0.05), moss * 0.85, 5, 3, lit); for i in 0..2 { let a = 0.7 + 0.75 * i as f32; ell(g, &m.at(v3(0.5 * x * sin(a), 0.62 + 0.14 * i as f32, -0.36 * cos(a) - 0.08)), v3(0.07, 0.06, 0.07), coat * 1.25, 4, 3, lit); } }
    }
    // One hand on his belly, the other with the baton, which beats time as long as there is a song.
    let l = m.at(v3(-0.54, 0.56, 0.14)).rx(-0.7).rz(0.3); ell(g, &l.at(v3(0., -0.15, 0.)), v3(0.095, 0.2, 0.1), coat * 0.94, 4, 3, lit); if front { ell(g, &m.at(v3(-0.4, 0.42, 0.44)), v3(0.1, 0.075, 0.07), pale * 0.95, 4, 3, lit); }
    let beat = if song > 0. { sin(t * 6.28) } else { 0.12 * sin(t * 1.4) }; let ready = if step == READY || song > 0. { 1. } else { 0.25 + 0.5 * near }; let a = m.at(v3(0.54, 0.62, 0.14)).rz(0.9 + 0.9 * ready + 0.35 * beat).rx(-0.45);
    ell(g, &a.at(v3(0., -0.17, 0.)), v3(0.09, 0.22, 0.095), coat * 0.94, 5, 3, lit); let f = a.at(v3(0., -0.38, 0.)); ell(g, &f, v3(0.09, 0.085, 0.08), pale * 0.95, 4, 3, lit);
    let r = M { t: f.t, ..m }.rz(-0.5 * beat - 0.35 + 0.2 * ready).rx(0.25); cone(g, &r.at(v3(0., -0.16, 0.)), 0.018, 0.014, 0.75, 3, rgb(0x9aa85c), lit); ell(g, &r.at(v3(0., 0.62, 0.)), v3(0.055, 0.15, 0.055), rgb(0x7a4a2c), 5, 3, lit);
    if step == NEW || step == READY && song == 0. { g.glow(p + v3(0., 1.75 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
}
/// Fireflies over the pool: every night, and for a while after the great song, when they rise from the water. `left` is how long that lasts.
fn flies(g: &mut Gfx, t: f32, night: f32, left: f32) {
    let shine = night.max(smooth(0., 3., left)); let rise = smooth(20., 15., left); let n = if left > 0. { 20 } else { 13 };
    for i in 0..n { let k = i as f32; let a = k * 2.4 + 0.11 * t * (0.6 + hash(i + 90)); let r = 1.0 + 4.4 * hash(i + 40); let y = WATER + 0.15 + rise * (0.5 + 1.7 * hash(i + 60)) + 0.25 * sin(t * 0.9 + k * 1.7); let p = POOL + v3(r * cos(a) + 0.4 * sin(t * 0.7 + k), y, r * sin(a) + 0.4 * cos(t * 0.6 + k * 2.));
        let b = 0.35 + 0.65 * smooth(-0.3, 0.6, sin(t * 1.9 + k * 2.3)); if b * shine < 0.2 { continue; } g.dot(p, if (p - g.eye).dot(g.fw) < 9. { 2 } else { 1 }, rgb(0xf4ffa0) * (0.55 + 0.45 * b)); if i & 1 == 0 { g.glow(p, 0.3, rgb(0xb8d850) * (0.55 * b * shine)); } }
}
fn mark(s: &Game, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let (x, y) = at(BULLA.x, BULLA.z); if all { g.rect(x - 1, y - 1, 3, 3, ink); g.rect(x, y, 1, 1, rgb(0xc8cc60)); return; } let on = |x: i32, y: i32| (4..134).contains(&x) && (5..131).contains(&y);
    for k in 0..3 { let (x, y) = at(SEAT[k].x, SEAT[k].z); if !on(x, y) { continue; } g.rect(x - 2, y - 1, 5, 3, rgb(0x6f9a4c)); g.rect(x - 1, y - 2, 3, 3, ink); g.rect(x, y - 1, 1, 1, HUE[k]); if s.tales.step[K] == ASKED && !sure(s, k) { g.rect(x, y - 6, 1, 3, rgb(0xffd878)); g.rect(x - 1, y - 4, 1, 1, rgb(0xffd878)); } }
    if on(x, y) { g.rect(x - 3, y - 2, 7, 5, ink); g.rect(x - 2, y - 1, 5, 3, rgb(0x9aa050)); g.rect(x - 2, y - 2, 1, 1, rgb(0xe0a83c)); g.rect(x + 2, y - 2, 1, 1, rgb(0xe0a83c)); }
}

/// Plays the whole story the way a child would, with one mistake and one walk away on the way, and says whether it can be finished.
pub fn try_it(g: &mut Game) -> bool {
    g.setup_tale(K, -31., -31.5); let bank = [v3(-38.9, 0., -31.2), v3(-42.9, 0., -35.4), v3(-36.5, 0., -40.7)];
    if !g.walk_to(BULLA, 2., 20.) { return false; } g.press_e(); if g.tale(K) != ASKED { return false; }
    for (i, k) in [0usize, 1, 2].into_iter().enumerate() {
        if !g.walk_to(bank[k], 0.9, 30.) || who(g) != Some(k) { return false; }
        if i == 1 {
            // Listens to the end, plays a wrong note, hears a giggle, and is sung to again. Then walks off, comes back, and it starts anew.
            g.rest(3.5); g.press_note(part(k)[0] as usize); if count(g) != 1 { return false; } g.press_note(4); if g.tale(K) != ASKED || count(g) != 0 || g.tales.t[K] > 0. || sure(g, k) { return false; }
            g.rest(4.5); if g.tales.t[K] < sung(k) { return false; } if !g.walk_to(v3(-36.5, 0., -31.), 1., 20.) || who(g).is_some() { return false; } if !g.walk_to(bank[1], 0.9, 20.) || who(g) != Some(k) { return false; }
        }
        g.rest(3.8); for n in part(k) { if who(g) != Some(k) { return false; } g.press_note(*n as usize); } if !sure(g, k) || who(g).is_some() { return false; }
    }
    if g.tale(K) != READY || !g.walk_to(BULLA, 2., 30.) { return false; } g.press_e(); g.rest(END + 1.); if g.tale(K) != DONE { return false; }
    // The pool answers, and the known songs still work beside it.
    g.press_note(2); if count(g) != 3 { return false; } g.rest(0.6); if count(g) != 0 || g.tales.at[K].x != 2. { return false; }
    let was = g.world.season; for n in SONGS[0] { g.press_note(n as usize); } if g.world.season == was { return false; } g.rest(4.);
    // The choir sings again when asked, with the pet joining in.
    if !g.walk_to(BULLA, 2., 20.) { return false; } g.press_e(); if g.tales.u[K] <= 0. { return false; } g.rest(3.); g.press_note(4); if count(g) != 0 { return false; } g.rest(END); if g.tales.u[K] != 0. { return false; }
    // Hops onto a leaf, stands there dry, and is thrown up far higher than by an ordinary jump.
    let c = SEAT[0]; if !g.walk_to(bank[0], 0.4, 30.) { return false; } let edge = c + (bank[0] - c).norm() * 0.68; let mut on = false;
    for f in 0..150 { let d = v3(edge.x - g.pos.x, 0., edge.z - g.pos.z); let a = atan2(d.x, d.z) - g.cam_yaw; let go = clamp(d.len() * 2., 0., 1.); let go = if go < 0.2 { 0. } else { 1. }; g.update(1. / 30., &Input { x: sin(a) * go, y: cos(a) * go, jump: f < 3, ..Default::default() }); if g.grounded && abs(g.pos.y - TOP) < 0.02 { on = true; break; } }
    if !on { return false; } g.rest(1.); if !g.grounded || abs(g.pos.y - TOP) > 0.02 { return false; } let mut high = 0f32; g.update(1. / 30., &Input { jump: true, ..Default::default() }); for _ in 0..60 { g.update(1. / 30., &Input::default()); high = high.max(g.pos.y - TOP); } if high < 2.4 { return false; }
    // Any keys at all, all over the fen.
    for _ in 0..400 { let b = g.rng.next() >> 8; let i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [1., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 3 == 0, action: b >> 6 & 3 == 0, notes: if b >> 8 & 1 == 0 { 1 << (b >> 9 & 7) } else { 0 }, ..Default::default() }; for _ in 0..7 { g.update(1. / 30., &i); if !g.healthy() { return false; } } }
    g.tale(K) == DONE
}
