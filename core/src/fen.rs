//! Croak Fen: Bulla, a broad old fen toad with a moss moustache, leads a choir of three who sit on leaves in the middle pool and have forgotten their
//! tune. Each remembers a few notes, and is sure of them once the pet has played them back. Afterwards the pool answers every note, a jump from a
//! leaf goes high, and at night the choir hums among fireflies.
use super::*; use super::tales::*;
// The words themselves are in `story/story.json`, under "lines", as fen.NAME.
use crate::story::said::fen::{ASK, LEAVES, WRONG, PIECES, READY_ALL, THANKS, ALL_WELL, NUTS, GATE, NIGHT, FROZEN, ANSWERS, FLUNG, PEBBLES, PIANO, HICCUPS, MIST, LOSE, LOST, FOUND, SURE, TELL, NIB_NIGHT, DUMPLE_NIGHT, LOO_NIGHT, LOO_DAWN, CHATS};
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
// bits 2 to 4, how many notes the pet has played back, or afterwards the note (1 to 5) still to be echoed.
// `t`: the clock of the part being sung, below zero while drawing breath, and afterwards seconds until the echo.
// `u`: seconds of giggling left, and once all are ready the clock of the great song (0 when it is quiet).
// `at`: x, who made a sound last (3 for all); y, how long the mouth stays open; z, seconds of fireflies left.

// ---- what Bulla says: a conductor, grand, generous, and in tears. It is the mist ----

// ---- the choir: Nib is loud, Dumple is hungry, Loo is sad and enjoys it ----
const WHO: [Who; 3] = [Who::Nib, Who::Dumple, Who::Loo];

fn part(k: usize) -> &'static [u8] { &TUNE[FROM[k]..FROM[k + 1]] }
fn sure(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn who(g: &Game) -> Option<usize> { let c = g.tales.n[K] & 3; if g.tales.step[K] == ASKED && c > 0 { Some(c as usize - 1) } else { None } }
fn count(g: &Game) -> usize { (g.tales.n[K] >> 2 & 7) as usize }
fn set(g: &mut Game, who: u8, count: usize) { g.tales.n[K] = who | (count as u8) << 2; }
/// Where a singer sits, for the speech box.
pub(super) fn seat_of(k: usize) -> V3 { v3(SEAT[k].x, TOP, SEAT[k].z) }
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
/// The singer within reach. Two can be: then it is the nearer one.
fn beside(g: &Game) -> Option<usize> { (0..3).filter(|k| g.by(SEAT[*k], 2.7)).min_by(|a, b| flat(g.pos, SEAT[*a]).total_cmp(&flat(g.pos, SEAT[*b]))) }
fn hint(g: &Game) -> Option<&'static str> {
    if g.mount { return None; } let step = g.tales.step[K];
    if step >= READY && g.tales.u[K] > 0. { return None; }
    if g.by(BULLA, 2.3) { return Some(match step { READY => "E: start the song", DONE => "E: hear the choir", _ => "E: talk to Bulla" }); }
    let k = beside(g)?; Some(if who(g) == Some(k) { "E: hear it again" } else { ["E: talk to Nib", "E: talk to Dumple", "E: talk to Loo"][k] })
}
fn act(g: &mut Game) {
    let step = g.tales.step[K];
    if g.by(BULLA, 2.3) {
        g.face(BULLA); g.synth.play(Tone::Whale, 98., 20., 0.4, 0.3);
        match step {
            NEW => { g.tale_ask(K, ""); g.msg_t = 0.; g.speak(Who::Bulla, ASK); }
            READY => { g.tales.u[K] = 0.01; g.speak(Who::Bulla, READY_ALL); }
            _ => {
                let (asked, done) = (step == ASKED, step == DONE); if done { g.tales.u[K] = 0.01; }
                g.chat(Who::Bulla, &[(asked && g.tales.got[K] & 7 != 0, PIECES), (asked, LEAVES), (asked, WRONG),
                    (done && g.can(path::ENDED), ALL_WELL), (done && g.can(path::HUM) && g.closed(SHARD), GATE), (done && g.stage == 3 && g.closed(DUNES), NUTS), (done && dark(g), NIGHT), (done && g.world.season == 3, FROZEN),
                    (done, ANSWERS), (done, FLUNG), (done, PIANO), (done, PEBBLES), (done, HICCUPS), (done, MIST), (done, LOSE)]);
            }
        } return;
    }
    let Some(k) = beside(g) else { return }; g.face(SEAT[k]);
    if who(g) == Some(k) { set(g, k as u8 + 1, 0); g.tales.t[K] = -0.3; return; }
    match step {
        NEW => g.speak(WHO[k], LOST[k]),
        DONE => { let n = part(k)[0] as usize; solo(g, k, n); let (c, dawn) = (&CHATS[k], g.day < 0.12 || g.day >= 0.95); g.chat(WHO[k], &[(dark(g), [NIB_NIGHT, DUMPLE_NIGHT, LOO_NIGHT][k]), (k == 2 && dawn, LOO_DAWN), (true, c[0]), (true, c[1]), (true, c[2]), (true, c[3])]); }
        _ => { let n = part(k)[0] as usize; solo(g, k, n); g.speak(WHO[k], if step == READY { TELL[k] } else { SURE[k] }); }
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
        if g.tales.got[K] & 7 == 7 { g.tale_ready(K, ""); g.msg_t = 0.; g.then("All three know it! Go to Bulla"); } g.speak(WHO[k], FOUND[k]);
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
        // The song waits until Bulla has finished the sentence, but not until it has been read.
        if g.tales.u[K] < 0.5 && g.box_says().is_some_and(|b| !b.2) { return; }
        if flat(g.pos, POOL) < 100. {
            // Not from right behind Bulla's broad back.
            let q = g.pos; let o = wrap_angle(atan2(POOL.x - q.x, POOL.z - q.z) + PI - atan2(BULLA.x - q.x, BULLA.z - q.z)); let off = if abs(o) < 0.95 { (0.95 - abs(o)) * if o < 0. { -1. } else { 1. } } else { 0. }; watch(g, POOL, off, dt); }
        let was = g.tales.u[K]; let now = was + dt; g.tales.u[K] = now;
        for i in 0..9 { if was < WHEN[i] && now >= WHEN[i] {
            let n = TUNE[i] as usize; let f = SCALE[n]; g.synth.play(Tone::Whale, f, 0., 0.7, 0.26); g.synth.play(Tone::Whale, f * (2. / 3.), 0., 0.7, 0.2); g.synth.play(Tone::Chime, f * 2., 0., 0.8, 0.16);
            g.note_flash[n] = 1.; open(g, 3, 0.42); for k in 0..3 { puff(g, k, n); }
        } }
        if now >= END { g.tales.u[K] = 0.; g.tales.at[K].z = 20.; if step == READY { g.msg_t = 0.; g.speak(Who::Bulla, THANKS); g.tale_end(K, ""); } }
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
    let dusk = wide::dusk(g);
    for k in 0..3 {
        let c = SEAT[k]; let d = flat(c, g.eye); if d > 3600. { continue; } let p = v3(c.x, TOP + 0.012 * sin(t * 1.3 + k as f32 * 2.), c.z); if !g.sees(p + v3(0., 0.4, 0.), 1.1) { continue; }
        show(g, 173 + k as u32, (d < 400.) as u32 + dusk(k), 60, &M::trans(p), &mut |g| leaf(g, p, k as f32 * 2.1 + 0.6, d));
        // They look at the pet when it is near, else over the water to Bulla.
        let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(8., 5.5, to.len()); let out = atan2(BULLA.x - p.x, BULLA.z - p.z); let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
        let mine = voice.x as usize == k || voice.x as usize == 3; let sing = if mine { smooth(0., 0.12, voice.y) } else { 0. }; let joy = if mine && voice.x < 3. { smooth(0.5, 0.8, voice.y) } else { 0. };
        let giggle = if who(s) == Some(k) { smooth(0., 0.2, s.tales.u[K]) } else { 0. }; let q = p + v3(0., 0.16 * joy * abs(sin(t * 7.)) + 0.035 * giggle * abs(sin(t * 16.)), 0.);
        let at = M::trans(q).ry(yaw).rz(0.12 * giggle * sin(t * 21.) + if song > 0. { 0.09 * sin(t * 5.2) } else { 0.03 * sin(t * 1.1 + k as f32) }); wide::figure(g, 176 + k as u32, (sing > 0.5) as u32, &at, sqrt(d), None, &mut |g| singer(g, &at, k, d, sing, giggle.max(joy), night, t + k as f32 * 1.9));
        if step == ASKED && !sure(s, k) && who(s) != Some(k) { g.glow(p + v3(0., 1.35 + 0.08 * sin(t * 4. + k as f32), 0.), 0.34, HUE[k]); }
    }
    let d = flat(BULLA, g.eye); if d < 3600. { let p = v3(BULLA.x, s.world.seat(g, v3(BULLA.x, s.world.floor(BULLA.x, BULLA.z), BULLA.z)), BULLA.z); if !g.sees(p + v3(0., 0.7, 0.), 1.3) { } else if MONO && d < 16. { /* So close she has more corners than a film can hold. */ bulla(s, g, p, d, song, night); } else { wide::figure(g, 179, (song > 0.) as u32, &M::trans(p).ry(heed(s, p, song).0), sqrt(d), if d > 625. { None } else { Some((p + v3(0., 0.05, 0.), 0.8, 0.9)) }, &mut |g| bulla(s, g, p, d, song, night)); } }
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
        let s = sign(q); for (i, col) in s.iter().enumerate() { for j in 0..7 { if col >> j & 1 == 1 { g.dot(spot(x + 3 + (5 - s.len() as i32) * size / 2 + i as i32 * size, y + 3 + j * size), size, if gone { c } else { ink }); } } }
    }
}
/// A big round leaf with a notch, its rim turned up.
fn leaf(g: &mut Gfx, p: V3, turn: f32, d: f32) {
    let n = if d < 400. { 11 } else { 6 }; let green = rgb(0x6f9a4c); let up = v3(0., 1., 0.); let ink = |g: &Gfx, a: f32, r: f32, y: f32, c: V3| { let q = p + v3(r * cos(a), y, r * sin(a)); let s = g.shade(q, up, c); g.project(q, s) };
    let mid = ink(g, turn, 0.1, 0., green * 0.8); let at = |j: usize| turn + 0.2 + (TAU - 0.4) * j as f32 / n as f32;
    for j in 0..n { let (a, b) = (at(j), at(j + 1)); let c = if j & 1 == 0 { green } else { green * 0.93 }; let (q, r) = (ink(g, a, LEAF * 0.9, 0., c), ink(g, b, LEAF * 0.9, 0., c)); g.tri::<OPAQUE>(mid, q, r, false);
        if d < 400. { let (e, f) = (ink(g, a, LEAF, 0.07, c * 1.25), ink(g, b, LEAF, 0.07, c * 1.25)); g.tri::<OPAQUE>(q, e, f, false); g.tri::<OPAQUE>(q, f, r, false); } }
}
/// The choir. Nib, a small newt with gill feathers, and Loo, a tall mudfish on her own tail, from the neck to the tail; Dumple, a plump frog, from the ground up.
static NIB: [[f32; 5]; 7] = [[0., 0.36, 0.0, 0.10, 0.10], [0., 0.27, 0.01, 0.135, 0.125], [0., 0.16, 0.01, 0.155, 0.145], [0., 0.085, -0.09, 0.105, 0.10], [0.03, 0.06, -0.21, 0.055, 0.06], [0.11, 0.075, -0.29, 0.025, 0.055], [0.20, 0.13, -0.30, 0.004, 0.01]];
static DUMPLE: [[f32; 4]; 8] = [[0.02, 0.0, 0.23, 0.205], [0.07, 0.0, 0.30, 0.265], [0.15, 0.005, 0.337, 0.302], [0.24, 0.01, 0.33, 0.298], [0.32, 0.015, 0.295, 0.27], [0.40, 0.02, 0.242, 0.22], [0.46, 0.02, 0.205, 0.185], [0.52, 0.02, 0.17, 0.15]];
static LOO: [[f32; 5]; 8] = [[0., 0.70, 0.01, 0.11, 0.11], [0., 0.58, 0.005, 0.142, 0.132], [0., 0.43, 0.02, 0.165, 0.155], [0., 0.28, 0.025, 0.15, 0.15], [0., 0.15, -0.02, 0.108, 0.115], [0., 0.075, -0.13, 0.07, 0.08], [0., 0.07, -0.25, 0.038, 0.06], [0., 0.10, -0.33, 0.012, 0.05]];
static CHEEK: [[[f32; 5]; 7]; 3] = [
    [[0., 0.0, -0.16, 0.02, 0.02], [0., 0.0, -0.13, 0.12, 0.08], [0., 0.01, -0.04, 0.21, 0.125], [0., 0.01, 0.05, 0.225, 0.13], [0., -0.002, 0.13, 0.178, 0.105], [0., -0.015, 0.185, 0.10, 0.062], [0., -0.02, 0.205, 0.015, 0.012]],
    [[0., -0.03, -0.20, 0.03, 0.03], [0., -0.015, -0.16, 0.17, 0.095], [0., 0.0, -0.05, 0.285, 0.15], [0., 0.0, 0.07, 0.305, 0.15], [0., -0.015, 0.175, 0.24, 0.115], [0., -0.03, 0.245, 0.135, 0.068], [0., -0.035, 0.27, 0.02, 0.015]],
    [[0., 0.0, -0.14, 0.02, 0.02], [0., 0.0, -0.115, 0.08, 0.085], [0., 0.01, -0.03, 0.142, 0.135], [0., 0.005, 0.06, 0.155, 0.13], [0., -0.012, 0.145, 0.125, 0.098], [0., -0.03, 0.205, 0.072, 0.058], [0., -0.035, 0.225, 0.012, 0.012]]];
/// One of the choir: Nib with his gill feathers, Dumple under a water flower, Loo with a tuft of reed.
pub(super) fn singer(g: &mut Gfx, m: &M, k: usize, d: f32, sing: f32, glad: f32, night: f32, t: f32) {
    g.who();
    use super::thistle::{blade, body, dab, frill, grin, limb, maw, on, spine, toes}; use crate::sculpt;
    let k = k.min(2); let coat = [rgb(0xaa6450), rgb(0x5a7888), rgb(0x98803f)][k]; let pale = coat.lerp(rgb(0xe8dcc0), 0.62); let dark = coat * 0.7; let lit = 0.07 * night; let b = 0.012 * sin(t * 2.1);
    if d > 625. { let (w, h) = [(0.2, 0.25), (0.31, 0.32), (0.17, 0.42)][k]; ell(g, &m.at(v3(0., h, 0.)), v3(w, h, w), coat, 5, 3, lit); g.who_end(); return; }
    let (_, lod) = sculpt::detail(g, m); let two = |_: usize| (coat, pale); let open = sing.max(glad * 0.5); let front = m.z.dot(g.eye - m.t) > 0.;
    match k {
        0 => { let mut r = NIB; r[5][0] += 0.02 * sin(t * 1.6); r[6][0] += 0.04 * sin(t * 1.6); spine(g, m, sculpt::SOFT, 9, 2, lod, &r, &two); }
        1 => body(g, &m.scale(v3(1. + b, 1., 1. + b)), sculpt::SOFT, 10, lod, lod > 1, &DUMPLE, &two),
        _ => { let mut r = LOO; r[6][0] = 0.02 * sin(t * 1.4); r[7][0] = 0.05 * sin(t * 1.4); let ridge = spine(g, m, sculpt::SOFT, 9, 2, lod, &r, &two); let fin = coat.lerp(rgb(0x8a5a30), 0.5);
            // A tail fin spread on the leaf behind her, and a sail down her back.
            let root = v3(r[7][0], 0.10, -0.31); for x in [-1.0f32, 1.0] { blade(g, m, root, root + v3(0.10 * x + r[7][0], 0.15, -0.13), v3(0.5, -0.4 * x, 0.6 * x), 0.05, 0.5, v3(0., 0., -0.015), v3(0., 1., -0.3), fin, lod); }
            if lod < 2 { static HIGH: [f32; 7] = [0.0, 0.05, 0.085, 0.065, 0.075, 0.045, 0.0]; frill(g, m, &ridge, &r, &HIGH, lod + 1, coat, fin); } }
    }
    let up = [0.425, 0.545, 0.765][k]; let face = &CHEEK[k]; let h = m.at(v3(0., up + b, [0.02, 0.03, 0.02][k])).rx(-0.10 * sing).rz(0.05 * sin(t * 0.9));
    // The throat swells with every note.
    let w = [0.10, 0.14, 0.088][k]; let f = 0.5 + 0.7 * sing + 2. * b; if sing > 0.05 { ell(g, &h.at(v3(0., [-0.09, -0.12, -0.10][k] - [0.035, 0.06, 0.035][k] * sing, [0.075, 0.115, 0.085][k] + 0.02 * sing)), v3(w * f * 1.1, w * f * 0.95, w * f), pale * 0.96, if lod == 0 { 9 } else { 6 }, if lod == 0 { 6 } else { 4 }, lit + 0.08 * sing); }
    spine(g, &h, sculpt::SOFT, 10, 3, lod, face, &|i| (coat * 1.05, if i > 1 { pale } else { coat }));
    // Eyes under lids, on two low swellings of the skull.
    let (ex, ey, ez, er) = [(0.125, 0.075, 0.055, 0.062), (0.165, 0.10, 0.06, 0.078), (0.088, 0.082, 0.065, 0.054)][k]; let n = v3(0.4, 0.14, 0.9); let e = v3(ex, ey, ez);
    if lod < 3 { for x in [-1.0f32, 1.0] { ell(g, &h.at(v3(ex * x, ey, ez)), v3(er, er, er), coat * 1.05, if lod == 0 { 8 } else { 5 }, if lod == 0 { 6 } else { 3 }, lit); } }
    sculpt::eyes(g, &h, &sculpt::Eyes { at: e + n * (er * 0.88), n, r: (er * 0.6, er * 0.6), white: v3(0., 0., 0.), iris: [rgb(0x7e6230), rgb(0x8a6e38), rgb(0x7a5c2c)][k], pupil: 0.74, lid: coat, open: if glad > 0.5 { 0. } else { sculpt::blink(t, k as f32) * if lod > 0 { 0.94 } else { lerp(0.76, 0.68, sing) } }, slant: [0.3, 0.34, 0.24][k] + 0.16 * sing });
    // The mouth: a long quiet line, or round and open to sing.
    if open > 0.08 { let z = face[5][2] - 0.012; let q = on(face, z, PI); if lod < 3 { maw(g, &h, v3(0., q.y + [0.035, 0.05, 0.035][k], z + 0.015), v3(0., -0.12, 1.), [0.066, 0.10, 0.054][k] * (0.6 + 0.4 * open), [0.045, 0.06, 0.045][k] * open, rgb(0x4a2630)); } }
    else if lod < 2 { let z = face[4][2]; grin(g, &h, face, [(z - 0.03, 1.68), (z + 0.03, 1.9), (face[6][2] - 0.012, 1.9)], 0.007, dark * if lod > 0 { 0.95 } else { 0.55 }); }
    for x in [-1.0f32, 1.0] {
        let flip = |v: V3| v3(v.x * x, v.y, v.z);
        // Little arms: hands folded on the chest, or thrown wide on a long note.
        let wide = clamp(sing + 0.7 * glad, 0., 1.); let [sh, e0, f0, e1, f1] = [[v3(0.08, 0.27, 0.03), v3(0.165, 0.16, 0.09), v3(0.055, 0.21, 0.165), v3(0.20, 0.27, 0.07), v3(0.30, 0.35, 0.12)], [v3(0.20, 0.36, 0.06), v3(0.335, 0.21, 0.18), v3(0.09, 0.29, 0.315), v3(0.37, 0.36, 0.11), v3(0.49, 0.45, 0.17)], [v3(0.10, 0.50, 0.03), v3(0.195, 0.375, 0.09), v3(0.055, 0.44, 0.185), v3(0.23, 0.50, 0.07), v3(0.33, 0.60, 0.12)]][k];
        let (e, f) = (e0.lerp(e1, wide), f0.lerp(f1, wide)); let j = (f - e).norm() * [0.045, 0.055, 0.045][k]; let r = [0.8, 1.15, 0.8][k]; limb(g, m, lod, [flip(sh), flip(e), flip(f), flip(f + j)], [0.052 * r, 0.038 * r, 0.029 * r, 0.036 * r], coat, coat * 0.85); if lod == 0 { toes(g, m, flip(f + j * 0.7), flip(j * 0.85), flip(j).cross(v3(0., 0., 1.)).norm() * (0.026 * r), 0.013 * r, coat * 0.85); }
        // Folded frog's legs, a newt's short ones, a fish's two fins.
        if lod < 3 { match k {
            0 => limb(g, m, lod, [v3(0.08 * x, 0.12, 0.0), v3(0.175 * x, 0.11, 0.07), v3(0.15 * x, 0.035, 0.06), v3(0.185 * x, 0.02, 0.16)], [0.06, 0.045, 0.032, 0.036], coat, dark),
            1 => { sculpt::tube(g, m, sculpt::SOFT, 7, 3, lod, &[v3(0.15 * x, 0.12, -0.10), v3(0.24 * x, 0.14, -0.03), v3(0.33 * x, 0.14, 0.10), v3(0.355 * x, 0.075, 0.17), v3(0.34 * x, 0.03, 0.17)], &[0.02, 0.105, 0.08, 0.045, 0.02], 1., &|_| coat); limb(g, m, lod, [v3(0.30 * x, 0.04, 0.06), v3(0.31 * x, 0.032, 0.15), v3(0.335 * x, 0.03, 0.22), v3(0.355 * x, 0.02, 0.33)], [0.035, 0.04, 0.045, 0.058], coat, dark); }
            _ => blade(g, m, v3(0.05 * x, 0.11, 0.04), v3(0.135 * x, 0.012, 0.23), v3(0.85, 0.05 * x, -0.45 * x), 0.052, 0.6, v3(0., 0.02, 0.), v3(0., 1., 0.4), coat * 0.85, lod),
        } }
        // Gill feathers that stir as he breathes.
        if k == 0 { for i in 0..if lod == 0 { 3 } else { 2 } { let a = 0.25 + (0.55 - 0.12 * sing) * i as f32 * if lod == 0 { 1. } else { 1.6 } + 0.06 * sin(t * 2.3 + i as f32); let root = v3(0.17 * x, 0.03 + 0.03 * (1. - i as f32), -0.05); let tip = root + v3(0.17 * cos(a - 0.45) * x, 0.16 * sin(1.35 - a), -0.075); blade(g, &h, root, tip, v3(0.35 * x, -0.9, 0.2), 0.03, 0.4, v3(0., 0.008, 0.015), v3(0.3 * x, 0.6, if front { 0.7 } else { -0.7 }), rgb(0x8c4256), lod); } }
        if lod == 0 { dab(g, &h, on(face, face[5][2] + 0.004, 0.7 * x), v3(0.3 * x, 0.5, 1.), 0.006, dark * 0.5); for i in 0..3 { let j = i as f32; let r = [0.15, 0.32, 0.158][k]; let (y, a) = ([0.17, 0.2, 0.44][k] + 0.055 * j * (0.6 + 0.4 * k as f32), 2.0 + 0.4 * (i & 1) as f32); dab(g, m, v3(r * sin(a) * x, y, r * 0.92 * cos(a)), v3(sin(a) * x, 0., cos(a)), 0.02, dark); } }
    }
    match k {
        1 => { let f = h.at(v3(0.02, 0.155, -0.03)).rz(-0.12).rx(-0.08); for i in 0..if lod == 0 { 8 } else { 5 } { let q = f.ry(i as f32 * if lod == 0 { TAU / 8. } else { TAU / 5. }); let l = if i & 1 == 0 { 0.17 } else { 0.14 }; let y = if i & 1 == 0 { 0.075 } else { 0.12 }; blade(g, &q, v3(0., -0.005, 0.01), v3(0., y, l), v3(1., 0., 0.), 0.045, 0.45, v3(0., -0.018, 0.01), v3(0., 1., 0.35), if i & 1 == 0 { rgb(0xbf9aa2) } else { rgb(0xcfb0b4) }, lod); } ell(g, &f.at(v3(0., 0.03, 0.)), v3(0.04, 0.035, 0.04), rgb(0xcfa24c), 6, 3, 0.15); }
        2 => for i in 0..if lod == 0 { 4 } else { 3 } { let j = if lod == 0 { i as f32 - 1.4 } else { (i as f32 - 1.) * 1.3 }; let s = 0.02 * sin(t * 1.7 + i as f32); let root = v3(0.012 * j, 0.125, -0.02); blade(g, &h, root, root + v3(0.085 * j + s, 0.29 - 0.045 * j * j + 0.03 * (i & 1) as f32, -0.06 - 0.05 * (i & 1) as f32), v3(1., -0.3 * j, 0.2), if lod == 0 { 0.02 } else { 0.034 }, 0.4, v3(0., 0.01, 0.012), v3(0.2 * j, 0.7, if front { 0.7 } else { -0.7 }), if i & 1 == 0 { rgb(0x67783f) } else { rgb(0x536638) }, lod); },
        _ => {}
    }
    g.who_end();
}
/// Bulla from the ground to the neck, and his head from the nape to the lips.
static TOAD: [[f32; 4]; 8] = [[0.03, 0.0, 0.34, 0.30], [0.12, 0.0, 0.52, 0.45], [0.28, 0.015, 0.585, 0.52], [0.44, 0.02, 0.565, 0.505], [0.58, 0.02, 0.50, 0.45], [0.69, 0.025, 0.44, 0.395], [0.78, 0.03, 0.38, 0.34], [0.87, 0.03, 0.30, 0.27]];
static TOAD_HEAD: [[f32; 5]; 8] = [[0., -0.06, -0.38, 0.04, 0.04], [0., -0.04, -0.32, 0.24, 0.14], [0., 0.0, -0.16, 0.44, 0.21], [0., 0.01, 0.02, 0.50, 0.222], [0., -0.01, 0.18, 0.455, 0.19], [0., -0.035, 0.31, 0.335, 0.135], [0., -0.05, 0.385, 0.19, 0.08], [0., -0.055, 0.41, 0.03, 0.02]];
/// Which way Bulla turns, and how much he heeds the pet: not at all while he conducts.
fn heed(s: &Game, p: V3, song: f32) -> (f32, f32) { let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = if song > 0. { 0. } else { smooth(9., 6., to.len()) }; let out = atan2(POOL.x - p.x, POOL.z - p.z); (out + wrap_angle(atan2(to.x, to.z) - out) * near, near) }
/// Bulla: as broad as he is tall, olive and cream, with golden eyes under heavy lids, a moustache of moss, a coat of leaves, and a bulrush for a baton.
pub(super) fn bulla(s: &Game, g: &mut Gfx, p: V3, d: f32, song: f32, night: f32) {
    g.who();
    use super::thistle::{body, dab, grin, limb, on, spine, toes, wrap}; use crate::sculpt;
    let t = s.t; let step = s.tales.step[K]; let (yaw, near) = heed(s, p, song);
    let b = 0.02 * sin(t * 1.7); let m = M::trans(p + v3(0., if song > 0. { 0.05 * abs(sin(t * 6.28)) } else { 0. }, 0.)).ry(yaw).rz(if song > 0. { 0.07 * sin(t * 6.28) } else { 0. }); let lit = 0.06 * night;
    let (coat, pale, moss, gold) = (rgb(0x76794b), rgb(0xcbbd92), rgb(0x5f7440), rgb(0xc8923a)); let (leafy, hem) = (rgb(0x46643f), rgb(0x82703f));
    if d > 625. { ell(g, &m.at(v3(0., 0.42, 0.)), v3(0.58, 0.44, 0.5), leafy, 6, 3, lit); ell(g, &m.at(v3(0., 0.90, 0.1)), v3(0.48, 0.25, 0.4), coat * 1.08, 5, 3, lit); g.who_end(); return; }
    // What is turned away from the camera is not worth drawing.
    let side = m.z.dot((g.eye - p).norm()); let (front, back) = (side > -0.2, side < 0.05); if !wide::filming(g) { shadow(g, p + v3(0., 0.05, 0.), 0.8, 0.9); } let (_, lod) = sculpt::detail(g, &m);
    let q = m.scale(v3(1. + b, 1., 1. + b)); body(g, &q, sculpt::SOFT, 11, lod, lod > 0, &TOAD, &|i| if lod > 0 && i > 5 { (leafy, pale) } else { (coat, if i < 1 { coat } else { pale }) });
    // The coat of leaves lies on his shoulders, open in front, its hem in points.
    let on_him = |i: usize, half: f32| { let [y, z, rx, rz] = TOAD[i]; let o = if lod == 0 { 1.055 } else { 1.08 }; [y, z, rx * o, rz * o, half] };
    let end = [0.17, 0.0, 0.60, 0.555, 1.9]; if lod == 0 { wrap(g, &q, 0, PI, 12, &[on_him(7, 2.7), on_him(6, 2.6), on_him(5, 2.5), on_him(4, 2.38), on_him(3, 2.25), on_him(2, 2.1), end], 0.09, leafy, hem); } else { wrap(g, &q, lod, PI, 16, &[on_him(6, 2.6), on_him(4, 2.35), on_him(2, 2.1), end], 0.09, leafy, hem); }
    // A collar of smaller leaves over it.
    if lod == 0 { let o = |i: usize, half: f32, k: f32| { let [y, z, rx, rz] = TOAD[i]; [y, z, rx * k, rz * k, half] }; wrap(g, &q, 0, PI, 12, &[o(7, 2.75, 1.09), o(6, 2.6, 1.12), o(5, 2.45, 1.15), [0.56, 0.02, 0.605, 0.55, 2.3]], 0.07, leafy * 1.18, hem); }
    if back && lod < 2 { for x in [-1.0f32, 0., 1.0] { let f = |i: usize| { let [y, z, rx, rz] = TOAD[i]; let a = PI + 0.75 * x; v3(rx * 1.065 * sin(a), y, z + rz * 1.065 * cos(a)) }; let e = f(2); sculpt::stroke(g, &q, &[f(4) - v3(0., 0.08, 0.), f(3), e, v3(e.x * 1.03, 0.19, e.z * 1.05)], 0.012, v3(-0.6 * x, 0., -1.), leafy.lerp(hem, 0.6)); } }
    let h = m.at(v3(0., 0.955 + b, 0.085)).rx(0.02);
    // His throat fills with air, slowly, and more so when he sings along.
    let chin = 0.5 + 0.5 * sin(t * 1.7); let chin = if song > 0. { 0.5 + 0.5 * abs(sin(t * 6.28)) } else { 0.35 * chin }; if front { ell(g, &h.at(v3(0., -0.165 - 0.03 * chin, 0.10)), v3(0.345 + 0.05 * chin, 0.19 + 0.06 * chin, 0.265 + 0.08 * chin), pale, if lod == 0 { 12 } else { 8 }, if lod == 0 { 7 } else { 4 }, lit); }
    spine(g, &h, sculpt::SOFT, 11, 3, lod, &TOAD_HEAD, &|i| (coat * 1.08, if i > 1 { pale } else { coat }));
    let n = v3(0.42, 0.08, 0.90);
    for x in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.27 * x, 0.165, 0.09)), v3(0.135, 0.13, 0.13), coat * 1.1, if lod == 0 { 9 } else { 6 }, if lod == 0 { 6 } else { 4 }, lit); }
    sculpt::eyes(g, &h, &sculpt::Eyes { at: v3(0.27, 0.165, 0.09) + n * 0.118, n, r: (0.082, 0.078), white: v3(0., 0., 0.), iris: gold, pupil: 0.62, lid: coat, open: if lod > 0 { 0.86 } else { 0.72 } * sculpt::blink(t, 0.), slant: 0.36 });
    if front {
        if lod < 2 { grin(g, &h, &TOAD_HEAD, [(0.12, 1.78), (0.28, 1.86), (0.402, 1.8)], 0.012, coat * if lod > 0 { 0.65 } else { 0.4 }); }
        for x in [-1.0f32, 1.0] {
            // The moustache: moss that grows from under his nose, lifts, and droops at the ends.
            let s = 0.02 * sin(t * 2.2 + x); sculpt::tube(g, &h, FURRY, 6, 3, lod, &[v3(-0.01 * x, -0.035, 0.40), v3(0.07 * x, -0.03, 0.41), v3(0.19 * x, -0.045, 0.375), v3(0.30 * x, -0.10 + s, 0.33), v3(0.345 * x, -0.19 + s, 0.31)], &[0.02, 0.05, 0.05, 0.034, 0.005], 0.8, &|i| if i > 2 { moss * 1.12 } else { moss });
            if lod == 0 { dab(g, &h, on(&TOAD_HEAD, 0.36, 0.45 * x), v3(0.2 * x, 0.6, 0.9), 0.014, coat * 0.4); }
        }
    }
    for x in [-1.0f32, 1.0] {
        // Haunches folded beside him, long toes in front.
        sculpt::tube(g, &m, sculpt::SOFT, 7, 3, lod, &[v3(0.30 * x, 0.16, -0.12), v3(0.46 * x, 0.19, 0.02), v3(0.60 * x, 0.215, 0.24), v3(0.52 * x, 0.06, 0.18)], &[0.04, 0.155, 0.105, 0.05], 1., &|_| coat);
        limb(g, &m, lod, [v3(0.50 * x, 0.05, 0.10), v3(0.52 * x, 0.04, 0.24), v3(0.55 * x, 0.038, 0.36), v3(0.58 * x, 0.022, 0.52)], [0.05, 0.055, 0.06, 0.075], coat, coat * 0.8); if lod == 0 { toes(g, &m, v3(0.565 * x, 0.026, 0.47), v3(0.02 * x, 0., 0.075), v3(0.06, 0., -0.015 * x), 0.024, coat * 0.8); }
        if lod == 0 { for (z, a, r) in [(-0.22f32, 0.75f32, 0.024f32), (-0.10, 0.3, 0.02), (-0.05, 1.2, 0.028), (0.06, 1.45, 0.022), (0.17, 0.35, 0.018), (-0.18, 1.35, 0.02)] { let q = on(&TOAD_HEAD, z, a * x); ell(g, &h.at(q), v3(r, r * 0.8, r), coat * 1.04, 5, 3, lit); } }
    }
    // One hand on his belly, the other with the baton, which beats time as long as there is a song.
    let hand = coat.lerp(pale, 0.22); limb(g, &m, lod, [v3(-0.34, 0.68, 0.06), v3(-0.60, 0.50, 0.17), v3(-0.45, 0.40, 0.45), v3(-0.34, 0.39, 0.52)], [0.14, 0.105, 0.065, 0.075], leafy, hand); if lod == 0 { toes(g, &m, v3(-0.36, 0.39, 0.515), v3(-0.055, -0.012, 0.018).mulv(v3(-1., 1., 1.)), v3(0., 0.042, 0.), 0.027, hand); }
    let beat = if song > 0. { sin(t * 6.28) } else { 0.12 * sin(t * 1.4) }; let ready = if step == READY || song > 0. { 1. } else { 0.25 + 0.5 * near };
    let e = v3(0.62, 0.55 + 0.10 * ready, 0.17); let f = v3(0.70 + 0.05 * beat, 0.58 + 0.30 * ready + 0.09 * beat, 0.36); limb(g, &m, lod, [v3(0.34, 0.68, 0.06), e, f, f + (f - e).norm() * 0.10], [0.14, 0.105, 0.065, 0.078], leafy, hand);
    let f = f + (f - e).norm() * 0.06; let r = m.at(f).rz(-0.5 * beat - 0.16 + 0.1 * ready).rx(0.25); let (reed, rush) = (rgb(0x7c8450), rgb(0x5e3c28)); sculpt::skin(g, &r, sculpt::SOFT, 6, 3, lod, &[[-0.17, 0., 0.004, 0.004], [-0.16, 0., 0.017, 0.017], [0.40, 0., 0.013, 0.013], [0.42, 0., 0.046, 0.046], [0.62, 0., 0.048, 0.048], [0.66, 0., 0.01, 0.01], [0.76, 0., 0.003, 0.003]], &|i| if i == 3 || i == 4 { (rush, rush) } else { (reed, reed) });
    if step == NEW || step == READY && song == 0. { g.glow(p + v3(0., 1.75 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
    g.who_end();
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
    if g.tale(K) != READY || !g.walk_to(BULLA, 2., 30.) { return false; } g.press_e(); g.rest(END + 4.); if g.tale(K) != DONE { return false; }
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
