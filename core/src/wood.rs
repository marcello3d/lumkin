//! Deepwood: hide and seek. Nana Burr, round and barky, has lost sight of her three Nibs, moss puffs no higher than her knee. Each gives
//! itself away: Titter giggles, Glim glows, Tuft's leaf hat peeks out. All of them hum back at a note, so a tune helps to find them. Titter
//! runs off once, laughing. Found Nibs hop along behind the pet; at home they dance round the hollow tree, and they will hide again if asked.
//! How `Tales` is used here: `got` bits 0 to 2 Nibs found, bit 3 the second set of hiding places; `n` who hops first, second and third (two
//! bits each), then a bit for Titter having run off and one for another round after the story, and between rounds bit 0 for whether Nana Burr
//! offers one next time and bit 1 while she does (`at.x` seconds left of that); `u` seconds left of the Nibs' latest run;
//! `t` ten times the note they are humming, plus the seconds left of it; `at` the end of the line behind the pet (x, z) and its heading (y).
use super::*; use super::tales::*;
// The words themselves are in `story/story.json`, under "lines", as wood.NAME.
use crate::story::said::wood::{ASK, PLAY, SEEK, TWO, THANKS, HOME_AGAIN, OFFER, OFF, ALL_WELL, LAMP, NO_COAT, TOO_SMALL, NUTS, LATE, SNOW, COUNTING, ACORN, GLASSES, SHAWL, STRICT, FOUND, PIPE};
const K: usize = WOOD;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, see: 62., collide, draw, update, hint, act, note, mark, goal, ..NOTHING };
const TREE: V3 = REGIONS[K].at; const UP: V3 = v3(0., 1., 0.);
/// Nana Burr, between the doorway of the hollow tree and its next root, by the path.
pub(super) const NANA: V3 = go(WOOD, -44.9, 0., 5.5);
const TITTER: usize = 0; const GLIM: usize = 1; const TUFT: usize = 2; const RAN: u8 = 64; const AGAIN: u8 = 128;

// ---- what Nana Burr says: scoldings that turn out to be hugs, and proverbs she has clearly just made up ----

// ---- the Nibs: Titter cannot stop, Glim asks, Tuft collects long words ----
const NIBS: [Who; 3] = [Who::Titter, Who::Glim, Who::Tuft];
/// Between rounds: she offers one next time; she is offering one now, and for how long after she has finished.
const NEXT: u8 = 1; const OPEN: u8 = 2; const OFFERS: f32 = 9.;

/// Two sets of hiding places: Titter's, Glim's, Tuft's, and where Titter runs to. Then the bend in that run, and the trunk that Tuft peeks round.
const HIDES: [[V3; 4]; 2] = [[go(WOOD, -41.3, 0., -3.0), go(WOOD, -56.5, 0., 7.0), go(WOOD, -50.1, 0., 11.8), go(WOOD, -50.1, 0., -2.8)], [go(WOOD, -53.9, 0., -7.2), go(WOOD, -37.2, 0., 6.8), go(WOOD, -42.3, 0., 9.6), go(WOOD, -55.4, 0., 0.1)]];
const BEND: [V3; 2] = [go(WOOD, -44.5, 0., 1.), go(WOOD, -55.2, 0., -5.)]; const TRUNK: [V3; 2] = [go(WOOD, -49.28, 0., 10.98), go(WOOD, -42.24, 0., 8.5)];
/// Seconds that Titter's run, a hop into line, and the way home or into hiding take. Seconds of one hum.
const RUN: f32 = 1.9; const JOIN: f32 = 0.7; const HOME: f32 = 2.4; const HUM: f32 = 1.5;
const COATS: [V3; 3] = [rgb(0x7f8c44), rgb(0x9cb890), rgb(0x66703e)];

fn on(p: V3, w: &World) -> V3 { v3(p.x, w.floor(p.x, p.z), p.z) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// Is a round of hide and seek under way?
fn hunt(g: &Game) -> bool { matches!(g.tale(K), ASKED | READY) || again(g) }
fn again(g: &Game) -> bool { g.tale(K) == DONE && g.tales.n[K] & AGAIN != 0 }
/// Has Nana Burr just offered another round?
fn offered(g: &Game) -> bool { g.tale(K) == DONE && !again(g) && g.tales.u[K] <= 0. && g.tales.n[K] & OPEN != 0 }
fn found(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn many(g: &Game) -> usize { (g.tales.got[K] & 7).count_ones() as usize }
fn ran(g: &Game) -> bool { g.tales.n[K] & RAN != 0 }
/// She is offering a round of hide and seek, or it is on: then she speaks of nothing else.
pub(super) fn busy(g: &Game) -> bool { g.tales.n[K] & (OPEN | AGAIN) != 0 }
fn set(g: &Game) -> usize { (g.tales.got[K] >> 3 & 1) as usize }
fn hide(g: &Game, k: usize) -> V3 { HIDES[set(g)][if k == TITTER && ran(g) { 3 } else { k }] }
/// The note being hummed, and the seconds left of it.
fn hum(g: &Game) -> Option<(usize, f32)> { let t = g.tales.t[K]; if t <= 0. { return None; } let n = (t * 0.1) as usize; Some((n % 5, t - 10. * n as f32)) }

// ---- where the Nibs are ----
/// The line behind the pet starts here. The Nibs never leave the wood: at its edge they wait.
fn lead(g: &Game) -> V3 { let d = g.pos - TREE; let l = sqrt(d.x * d.x + d.z * d.z); if l > 20. { TREE + v3(d.x, 0., d.z) * (20. * recip(l)) } else { g.pos } }
fn long(g: &Game) -> f32 { 0.45 + 0.55 * many(g) as f32 + if g.mount { 0.8 } else { 0. } }
/// The place of Nib `k` in the line, which bends as the pet turns, and which way it looks.
fn line(g: &Game, k: usize) -> (V3, f32) {
    let i = (0..3).find(|i| (g.tales.n[K] >> (2 * i) & 3) as usize == k && *i < many(g)).unwrap_or(k); let (a, l, e) = (lead(g), long(g), g.tales.at[K]);
    let f = clamp((l - 0.55 * (many(g) as f32 - 1. - i as f32)) * recip(l), 0., 1.); let b = a - v3(sin(e.y), 0., cos(e.y)) * (l * 0.5); let (p, q) = (a.lerp(b, f), b.lerp(e, f)); (p.lerp(q, f), atan2(p.x - q.x, p.z - q.z))
}
/// The place of Nib `k` in the dance.
fn dance(t: f32, k: usize) -> (V3, f32) { let a = t * 0.34 - 0.27 * k as f32; let s = t * 0.16 - floor(t * 0.16); (TREE + v3(4.5 * cos(a), 0., 4.5 * sin(a)), -a + TAU * smooth(0.72, 0.9, s)) }
/// Where Nib `k` is now, on the ground, which way it looks, and how high it hops.
fn nib(g: &Game, k: usize) -> (V3, f32, f32) {
    let u = g.tales.u[K]; let beat = |f: f32| abs(sin(g.t * f + k as f32 * 0.9)); let to = |p: V3, y: f32, q: V3, z: f32, f: f32| (p.lerp(q, f), y + wrap_angle(z - y) * f);
    let (mut p, yaw, hop) = if hunt(g) && found(g, k) {
        let (p, y) = line(g, k); let last = many(g) > 0 && (g.tales.n[K] >> (2 * (many(g) - 1)) & 3) as usize == k; let f = if last { 1. - clamp(u * recip(JOIN), 0., 1.) } else { 1. };
        (hide(g, k).lerp(p, f), y, beat(8.) * (0.03 + 0.16 * g.speed) + 0.5 * f * (1. - f))
    } else if hunt(g) {
        let h = hide(g, k); let look = atan2(g.pos.x - h.x, g.pos.z - h.z); let near = flat(g.pos, h);
        if k == TITTER && ran(g) && u > 0. { let f = 1. - u * recip(RUN); let (a, b) = (HIDES[set(g)][0], BEND[set(g)]); let (p, q) = (a.lerp(b, f), b.lerp(h, f)); (p.lerp(q, f), atan2(q.x - p.x, q.z - p.z), beat(13.) * 0.3) }
        else if again(g) && many(g) == 0 && !ran(g) && u > 0. { let (d, y) = dance(g.t, k); let (p, y) = to(d, y, h, atan2(h.x - d.x, h.z - d.z), 1. - u * recip(HOME)); (p, y, beat(12.) * 0.25) }
        else if k == TUFT { let c = TRUNK[set(g)]; let side = v3(g.pos.z - c.z, 0., c.x - g.pos.x).norm(); (h + side * (peek(g.t) * smooth(1.8, 3.5, near)), look, 0.05 * peek(g.t)) }
        else if k == TITTER { let s = giggle(g.t) * smooth(9., 6., near); (h + v3(0.03 * sin(g.t * 47.) * s, 0., 0.), look, 0.06 * abs(sin(g.t * 24.)) * s) }
        else { (h, look, 0.) }
    } else { let (d, y) = dance(g.t, k); let f = 1. - clamp(u * recip(HOME), 0., 1.); if f < 1. { let (p, z) = line(g, k); let (p, y) = to(p, z, d, y, f); (p, y, beat(9.) * 0.25) } else { (d, y, beat(4.6) * 0.17) } };
    // Nobody hops over the edge of the land.
    for _ in 0..8 { if g.world.ground(p.x, p.z).is_some() { break; } p = p + (TREE - p).norm(); }
    p.y = g.world.floor(p.x, p.z); if !hunt(g) || found(g, k) || u > 0. { g.world.collide(&mut p); p.y = g.world.floor(p.x, p.z); }
    // Humming lifts a Nib off its feet.
    let hop = hop + hum(g).map_or(0., |(_, s)| { let s = HUM - s - 0.22 * (k + 1) as f32; if s > 0. && s < 0.6 { 0.35 * sin(s * PI * recip(0.6)) } else { 0. } }); (p, yaw, hop)
}
/// How far Tuft leans out: now to one side, now to the other. And how hard Titter is laughing.
fn peek(t: f32) -> f32 { let s = t * 0.3; let n = floor(s); let s = s - n; let way = if (n as i32) & 1 == 0 { 1. } else { -1. }; 1.08 * way * smooth(0.1, 0.25, s) * smooth(0.72, 0.62, s) }
const LAUGH: f32 = 2.6; fn giggle(t: f32) -> f32 { let s = t - LAUGH * floor(t * recip(LAUGH)); if s < 0.9 { 1. } else { 0. } }

/// The same, for the speech box.
pub(super) fn nib_at(g: &Game, k: usize) -> V3 { nib(g, k).0 }

// ---- the rules ----
fn collide(w: &World, p: &mut V3) { let (dx, dz) = (p.x - NANA.x, p.z - NANA.z); let d = dx * dx + dz * dz; if d < 0.45 * 0.45 && d > 1e-6 && p.y < w.floor(NANA.x, NANA.z) + 1.2 { let k = 0.45 * inv_sqrt(d); p.x = NANA.x + dx * k; p.z = NANA.z + dz * k; } }
fn update(g: &mut Game, dt: f32) {
    let u = g.tales.u[K]; g.tales.u[K] = (u - dt).max(0.); if g.tale(K) == NEW { return; }
    // The Nibs are home again: who came in which order is no longer needed.
    if g.tale(K) == DONE && !again(g) && u > 0. && u <= dt { g.tales.n[K] = 0; g.tales.at[K] = V3::default(); }
    // An offer stands until she has been heard out, and a good while after, for the box takes E and covers the hint.
    if offered(g) { let left = if g.talking() { OFFERS } else { g.tales.at[K].x - dt }; g.tales.at[K].x = left; if left <= 0. || !g.by(NANA, 7.) { g.tales.n[K] &= !OPEN; } }
    let away = flat(g.pos, TREE);
    if let Some((n, s)) = hum(g) {
        g.tales.t[K] = if s > dt { 10. * n as f32 + s - dt } else { 0. };
        // One after the other they hum: the same note, then one that goes with it, then the first again higher up.
        for k in 0..3 { let at = HUM - 0.22 * (k + 1) as f32; if s > at && s - dt <= at { let (p, _, h) = nib(g, k); let d = flat(p, g.pos); if d < 18. {
            g.synth.play(Tone::Flute, [SCALE[n], SCALE[(n + 2) % 5], SCALE[n] * 2.][k], 0., 0.7, 0.2 * smooth(20., 4., d) + 0.05); for i in 0..4 { let c = NOTE_COL[n]; g.part(p + UP * (0.5 + h + 0.12 * i as f32), v3(0.3 * sin(i as f32 * 2.4), 1.5, 0.3 * cos(i as f32 * 2.4)), c, 1.3, 0.); } } } }
    }
    if !hunt(g) || away > 45. { return; }
    // The line follows like a string that is pulled along, and backs away when the pet turns into it.
    let (a, l) = (lead(g), long(g)); let mut e = g.tales.at[K]; e.y += wrap_angle(g.yaw - e.y) * (dt * 4.).min(1.); let d = v3(e.x - a.x, 0., e.z - a.z); let r = sqrt(d.dot(d));
    if r > l { e.x = a.x + d.x * l * recip(r); e.z = a.z + d.z * l * recip(r); } else if r < l * 0.75 { let o = if r > 0.05 { d * recip(r) } else { v3(-sin(e.y), 0., -cos(e.y)) }; let s = (dt * 2.).min(l * 0.75 - r); e.x += o.x * s; e.z += o.z * s; } g.tales.at[K] = e;
    if many(g) == 3 { return; }
    // Each gives itself away in its own manner.
    let every = |t: f32, p: f32, at: f32| { let s = t - at; floor(s * recip(p)) != floor((s - dt) * recip(p)) }; let t = g.t; let gone = ran(g) && !found(g, TITTER) && u > 0.;
    if gone { if every(t, 0.13, 0.) { let f = 560. + 90. * g.rng.f() + 240. * abs(sin(t * 6.)); g.synth.play(Tone::Blip, f, 500., 0.07, 0.12); let (p, _, h) = nib(g, TITTER); g.part(p + UP * (0.2 + h), v3(0., 0.8, 0.), COATS[TITTER], 0.6, 0.); } }
    else if !found(g, TITTER) { let d = flat(g.pos, hide(g, TITTER)); if d < 12. { for (i, f) in [640f32, 760., 700., 860.].into_iter().enumerate() { if every(t, LAUGH, 0.14 * i as f32 + 0.05) { g.synth.play(Tone::Blip, f, 420., 0.08, 0.13 * smooth(13., 3., d) + 0.02); } } } }
    if !found(g, GLIM) && every(t, 0.55, 0.) { let p = on(hide(g, GLIM), &g.world); if flat(p, g.pos) < 22. { let q = p + v3(g.rng.range(-0.3, 0.3), 0.4, g.rng.range(-0.3, 0.3)); g.part(q, v3(0., 0.75, 0.), rgb(0xe8f4a0), 1.6, 0.); } }
    if !found(g, TUFT) && every(t, 1. / 0.3, 0.5) { let d = flat(g.pos, hide(g, TUFT)); if d < 8. { g.synth.play(Tone::Blip, 210., -260., 0.09, 0.1); } }
    // Walk right up to one, and it is found.
    if g.act != Act::Free || u > 0. { return; }
    for k in 0..3 { if found(g, k) || !g.by(hide(g, k), if k == TITTER && !ran(g) { 1.9 } else { 1.45 }) { continue; }
        if k == TITTER && !ran(g) { g.tales.n[K] |= RAN; g.tales.u[K] = RUN; g.tell("Hee hee! Catch me first!"); return; }
        let p = on(hide(g, k), &g.world); if many(g) == 0 { let y = g.yaw; g.tales.at[K] = v3(p.x, y, p.z); }
        g.tales.n[K] = g.tales.n[K] & !(3 << (2 * many(g))) | (k as u8) << (2 * many(g)); g.tale_got(K, k as u8, p + UP * 0.4, COATS[k].lerp(rgb(0xfff4c0), 0.4)); g.tales.u[K] = JOIN;
        let story = g.tale(K) == ASKED; if many(g) == 3 { if story { g.tale_ready(K, ""); g.msg_t = 0.; } g.then(if story { "All three! Hop home to Nana Burr" } else { "All three again! Home to Nana Burr" }); } g.speak(NIBS[k], FOUND[k][!story as usize]);
        return;
    }
}
fn note(g: &mut Game, n: usize) -> bool { if g.tale(K) != NEW { g.tales.t[K] = 10. * n as f32 + HUM; } false }

fn hint(g: &Game) -> Option<&'static str> {
    if g.mount || !g.by(NANA, 1.9) { return None; }
    Some(if hunt(g) && many(g) == 3 { "E: bring the Nibs home" } else if offered(g) { "E: hide and seek again!" } else { "E: talk to Nana Burr" })
}
fn act(g: &mut Game) {
    g.face(NANA);
    if hunt(g) && many(g) == 3 {
        g.tales.u[K] = HOME; let q = on(NANA, &g.world) + UP * 1.2; g.burst(q, 14, COATS[GLIM], 1.8);
        if again(g) { g.tales.n[K] &= !AGAIN; g.earn(2); g.happy = 2.; g.speak(Who::Nana, HOME_AGAIN[set(g)]); }
        else { g.msg_t = 0.; g.speak(Who::Nana, THANKS); g.tale_end(K, ""); }
    } else if hunt(g) {
        // A little help, about one who is still hiding.
        chat(g);
    } else if g.tale(K) == NEW { g.tale_ask(K, ""); g.msg_t = 0.; g.speak(Who::Nana, ASK); g.happy = 0.5; }
    else if offered(g) { g.tales.got[K] = g.tales.got[K] & 8 ^ 8; g.tales.n[K] = AGAIN; g.tales.u[K] = HOME; g.speak(Who::Nana, OFF[set(g)]); }
    else if g.tales.u[K] <= 0. && g.tales.n[K] & NEXT != 0 { g.tales.n[K] = OPEN; g.tales.at[K] = v3(OFFERS, 0., 0.); g.speak(Who::Nana, OFFER[set(g)]); }
    // News from her, and one of the three has to say something too.
    else { chat(g); if g.tales.u[K] <= 0. { g.tales.n[K] = NEXT; } let n = (g.rng.next() >> 9) as usize; let k = n % 3; g.speak_then(NIBS[k], PIPE[k][n / 3 % 3]); }
}
fn chat(g: &mut Game) {
    let done = g.tale(K) == DONE && !again(g); let left = |k: usize| !done && !found(g, k); let night = g.day > 0.54 && g.day < 0.95; let ended = g.can(path::ENDED);
    g.chat(Who::Nana, &[(!done && many(g) == 2, TWO), (left(TITTER), SEEK[TITTER]), (left(GLIM), SEEK[GLIM]), (left(TUFT), SEEK[TUFT]), (!done, PLAY),
        (done && ended, ALL_WELL), (done && g.lit && !ended, LAMP), (done && g.closed(CRAG) && !g.can(path::COAT), if g.stage == 3 { NO_COAT } else { TOO_SMALL }), (done && g.stage == 3 && g.closed(DUNES), NUTS), (done && night, LATE), (done && g.world.season == 3, SNOW),
        (done, COUNTING), (done, SHAWL), (done, ACORN), (done, GLASSES), (done, STRICT)]);
}
/// The nearest one still hiding.
fn next(g: &Game) -> Option<usize> { let mut best = (1e9f32, None); for k in 0..3 { if !found(g, k) { let d = flat(g.pos, hide(g, k)); if d < best.0 { best = (d, Some(k)); } } } best.1 }
/// Roughly there: a few steps short of the hiding place, on the side of the hollow tree.
fn about(g: &Game, k: usize) -> V3 { let h = hide(g, k); h + (TREE - h).norm() * 2.8 }
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    Some(match g.tale(K) { NEW => (NANA, "Say hello to Nana Burr"), READY => (NANA, "Take the Nibs home to Nana Burr"),
        _ => { let k = next(g)?; (about(g, k), if flat(g.pos, hide(g, k)) < 5. { ["Shh! Giggles! Go and look", "It glows! Go and look", "A leaf hat! Go and look"][k] } else { ["Listen! Who giggles over there?", "Look! What glows over there?", "Seek a leaf hat that peeks out"][k] }) } })
}
fn mark(g: &Game, f: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let mut pin = |c: V3, w: i32, h: i32, col: V3| { let (x, y) = at(c.x, c.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, ink); f.rect(x - w / 2, y - h / 2, w, h, col); } };
    if all { pin(NANA, 2, 2, rgb(0xc2cf98)); return; }
    if g.tale(K) != NEW { for k in 0..3 { if hunt(g) && !found(g, k) { pin(about(g, k), 2, 2, rgb(0xf4e8a0)); } else if !hunt(g) { pin(dance(g.t, k).0, 1, 1, COATS[k]); } } }
    pin(NANA, 4, 3, rgb(0x8c6e50)); let (x, y) = at(NANA.x, NANA.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - 1, y - 2, 2, 1, rgb(0xb8c890)); f.rect(x - 2, y, 1, 1, rgb(0xf4e8c0)); f.rect(x, y, 1, 1, rgb(0xf4e8c0)); }
}

// ---- drawing ----
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let (w, t) = (&s.world, s.t);
    if s.tale(K) != NEW { for k in 0..3 {
        let hid = hunt(s) && !found(s, k); let rough = if hid { hide(s, k) } else if hunt(s) { lead(s) } else { TREE }; if flat(rough, g.eye) > 48. { continue; }
        let (p, yaw, hop) = nib(s, k); let d = flat(p, g.eye); if d > 42. { continue; } let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.3, 0.7) { continue; }
        if d < 16. { shadow(g, p + UP * 0.04, 0.22, 0.7); } let at = M::trans(p + UP * hop).ry(yaw); wide::figure(g, 120 + k as u32, 0, &at, d, None, &mut |g| puff(g, at.scale(v3(1., 1., 1.) * if k != TUFT { 1.3 } else if s.stage == 3 { 1.8 } else { 1.1 }), k, t, d));
        // Glim always glows a little. After the story, all three light up the glade at night.
        let shine = if k == GLIM { 0.16 + 0.3 * night + 0.05 * sin(t * 2.2) } else if !hid { 0.18 * night } else { 0. }; if shine > 0.02 { g.glow(p + UP * (0.25 + hop), if k == GLIM { 1.1 } else { 0.8 }, rgb(0xd8f090) * shine); }
    } }
    let p = on(NANA, w); let d = flat(p, g.eye); if d > 60. { return; } let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.55, 0.9) { return; }
    let to = s.pos - p; let close = smooth(9., 6., sqrt(to.dot(to))); let rest = 1.5 + 0.3 * sin(t * 0.35); let yaw = rest + wrap_angle(atan2(to.x, to.z) - rest) * close;
    if d < 25. { shadow(g, p + UP * 0.04, 0.52, 0.8); } let at = M::trans(p).ry(yaw); wide::figure(g, 123, 0, &at, d, None, &mut |g| nana(g, at.scale(v3(1.2, 1.2, 1.2)), t, close, d));
}
/// A Nib: a seed-sprite no higher than a knee, green behind, with a pale face like the inside of a nut.
#[inline(never)]
pub(super) fn puff(g: &mut Gfx, m: M, k: usize, t: f32, d: f32) {
    g.who();
    use crate::sculpt::*; use crate::spirits::{restore, shine};
    // The Nibs from the feet up: height, shift forward, half-width, half-depth. Titter is a plump pip that leans back to laugh, Glim a slim seed, Tuft a squat nut.
    static PIPS: [[[f32; 4]; 8]; 3] = [
        [[0.025, 0.0, 0.03, 0.03], [0.04, 0.0, 0.106, 0.098], [0.095, 0.005, 0.151, 0.139], [0.16, 0.003, 0.154, 0.142], [0.23, -0.005, 0.13, 0.121], [0.29, -0.012, 0.096, 0.09], [0.34, -0.018, 0.05, 0.05], [0.365, -0.02, 0.01, 0.01]],
        [[0.025, 0.0, 0.03, 0.03], [0.045, 0.0, 0.07, 0.066], [0.1, 0.002, 0.098, 0.092], [0.17, 0.005, 0.11, 0.104], [0.24, 0.008, 0.107, 0.102], [0.31, 0.006, 0.082, 0.08], [0.375, 0.0, 0.038, 0.038], [0.41, 0.0, 0.01, 0.01]],
        [[0.02, 0.0, 0.03, 0.03], [0.035, 0.0, 0.13, 0.12], [0.09, 0.0, 0.17, 0.16], [0.15, 0.004, 0.176, 0.167], [0.21, 0.01, 0.164, 0.156], [0.265, 0.008, 0.14, 0.135], [0.305, 0.0, 0.075, 0.075], [0.32, 0.0, 0.01, 0.01]]];
    // A laughing mouth, flat on the face.
    fn grin(g: &mut Gfx, h: &M, p: V3, w: f32, deep: f32, c: V3) {
        if h.z.dot(g.eye - h.t) < 0. { return; } let c = g.shade(h.pt(p), h.z.norm(), c); let at = |g: &Gfx, x: f32, y: f32| g.project(h.pt(p + v3(x * w, y * deep, 0.004 - 0.008 * x * x)), c);
        let (o, mut a) = (at(g, 0., -0.1), at(g, -1., 0.12)); for (x, y) in [(-0.8f32, -0.5f32), (-0.42, -0.92), (0., -1.05), (0.42, -0.92), (0.8, -0.5), (1., 0.12), (0., -0.02)] { let b = at(g, x, y); g.tri_mode(OPAQUE, &o, &a, &b, false); a = b; }
    }
    let c = COATS[k]; let (px, _) = detail(g, &m); let _ = d; let near = if px > 100. { 0 } else if px > 48. { 1 } else if px > 13. { 2 } else { 3 }; let laugh = if k == TITTER { abs(sin(t * 9.)) * giggle(t) } else { 0. };
    let m = m.rz(0.05 * sin(t * 1.7 + k as f32 * 2.)); let b = 1. + 0.03 * sin(t * 3. + k as f32 * 2.) - 0.04 * laugh; let h = m.scale(v3(2. - b, b, 2. - b)); let face = [rgb(0xdcc894), rgb(0xd8d8b4), rgb(0xc8a070)][k]; let dark = c * 0.72;
    let y = [0.225, 0.245, 0.185][k]; let z = [0.108, 0.1, 0.156][k];
    let old = shine(g, if k == GLIM { 0.4 } else { 0. });
    skin(g, &h, SOFT, 10, 3, near, &PIPS[k], &|i| if i < 3 { (dark, c) } else if i < 6 { (c, face) } else { (c, c) });
    if near == 3 { if k == TUFT { ell(g, &h.at(v3(0., 0.31, 0.)), v3(0.2, 0.1, 0.2), rgb(0xc8682c), 5, 3, 0.); } restore(g, old); g.who_end(); return; }
    let limb = [rgb(0x6c7438), rgb(0x9aa87c), rgb(0x6a4c34)][k];
    for s in [-1.0f32, 1.] {
        if near > 1 && k == GLIM { continue; } if near < 2 { foot(g, &m.at(v3([0.06, 0.045, 0.085][k] * s, 0., 0.)).ry(0.3 * s), v3(0., 0., 0.03), 0.034, 0.05, 0.085, limb, near.max(1)); }
        // Titter throws up its arms, Glim folds its hands, Tuft holds on to its hat.
        let w = 0.02 * sin(t * 3. + s); let p = match k { TITTER => [v3(0.1, 0.14, 0.02), v3(0.175, 0.15 + 0.03 * laugh, 0.03), v3(0.215, 0.215 + w + 0.05 * laugh, 0.05)], GLIM => [v3(0.075, 0.155, 0.045), v3(0.106, 0.108, 0.07), v3(0.02, 0.132, 0.117)], _ => [v3(0.13, 0.12, 0.03), v3(0.212, 0.155, 0.06), v3(0.222, 0.262, 0.085)] };
        let q = p.map(|p| v3(p.x * s, p.y, p.z)); if near < 2 { tube(g, &m, SOFT, 6, 2, near, &[q[0], q[0].lerp(q[1], 0.7), q[1].lerp(q[0].lerp(q[2], 0.5), 0.15), q[1].lerp(q[2], 0.3), q[2], q[2] + (q[2] - q[1]) * 0.12, q[2] + (q[2] - q[1]) * 0.2], &[0.026, 0.021, 0.019, 0.018, 0.021, 0.017, 0.003], 1., &|_| limb); }
        else { tube(g, &m, SOFT, 5, 2, near, &[q[0], q[1], q[2]], &[0.024, 0.02, 0.02], 1., &|_| limb); }
    }
    let (r, open, slant) = [((0.019, 0.023), 0.88, 0.), ((0.018, 0.022), 0.76, 0.3), ((0.018, 0.022), 0.88, 0.1)][k];
    let e = Eyes { at: v3([0.058, 0.044, 0.062][k], y, z), n: v3(0.38, 0.05, 1.), r, white: v3(0., 0., 0.), iris: rgb([0x34281c, 0x2c3a38, 0x32241a][k]), pupil: 0.6, lid: face, open: open * blink(t, 0.4 + k as f32 * 0.5), slant };
    if near < 2 { eyes(g, &h, &e); }
    // As small as this, an eye is two clean dots, one above the other; shut, only the lower one.
    else { for s in [-1.0f32, 1.] { let p = h.pt(v3(e.at.x * s * 1.1, e.at.y, e.at.z)); let n = h.dir(v3(e.n.x * s, e.n.y, e.n.z)).norm(); let v = g.eye - p; if n.dot(v.norm()) < 0.3 { continue; } let q = p + v.norm() * 0.04; let c = g.shade(p, n, e.iris * 0.5); g.dot(q, 1, c); if e.open > 0.3 && px > 22. { g.dot(q + UP * (SF * (p - g.eye).dot(g.fw) * recip(g.focal)), 1, c); } } }
    if near < 2 {
        let ink = rgb(0x6a3830); let v = y - 0.055;
        match k { TITTER => grin(g, &h, v3(0., v + 0.012, z + 0.04), 0.034, 0.026 + 0.012 * laugh, ink), GLIM => stroke(g, &h, &[v3(-0.016, v + 0.014, z + 0.01), v3(0., v + 0.008, z + 0.012), v3(0.016, v + 0.014, z + 0.01)], 0.005, v3(0., 0., 1.), ink), _ => stroke(g, &h, &[v3(-0.03, v + 0.018, z), v3(-0.008, v + 0.01, z + 0.004), v3(0.012, v + 0.01, z + 0.004), v3(0.034, v + 0.024, z)], 0.006, v3(0., 0., 1.), ink) }
    }
    match k {
        // A bud on a stalk with two leaves.
        TITTER => { let q = h.at(v3(0., 0.35, -0.02)).rz(0.12 * sin(t * 5.)); let top = v3(0.025, 0.125, 0.); tube(g, &q, SOFT, 4, 0, near, &[v3(0., 0., 0.), v3(-0.012, 0.06, 0.), top], &[0.016, 0.011, 0.012], 1., &|_| rgb(0x6a7c3c));
            skin(g, &q.at(top).rz(-0.25), SOFT, 6, 3, near, &[[-0.01, 0., 0.01, 0.01], [0.012, 0., 0.036, 0.036], [0.034, 0., 0.045, 0.045], [0.064, 0., 0.028, 0.028], [0.095, 0., 0.004, 0.004]], &|i| if i < 2 { (rgb(0x8a9a4c), rgb(0x8a9a4c)) } else { (rgb(0xc8788c), rgb(0xdc94a0)) });
            if near < 2 { for s in [-1.0f32, 1.] { leaf(g, q.pt(v3(0., 0.01, 0.)), q.pt(v3(0.11 * s, 0.045, 0.02)), q.z, 0.035, q.y * 0.02, rgb(0x8a9e48), rgb(0x74863c)); } } }
        // Two wisps of light.
        GLIM => for s in [-1.0f32, 1.] { let a = 0.015 * sin(t * 2. + s); tube(g, &h, SOFT, 4, 2, near, &[v3(0.004 * s, 0.4, 0.), v3((0.02 + a) * s, 0.465, -0.012), v3((0.075 + a) * s, 0.51, -0.01), v3((0.13 + a) * s, 0.495, 0.0), v3((0.135 + a) * s, 0.46, 0.005)], &[0.016, 0.009, 0.008, 0.009, 0.003], 1., &|_| rgb(0xe4e4b0)); let q = h.pt(v3((0.128 + a) * s, 0.468, 0.005)); g.glow(q, 0.12, rgb(0xe0e890) * 0.35); g.speck(q, (0.02 * px).max(0.7 * SF), rgb(0xfffce0)); },
        // An autumn leaf, five lobes round a middle, bent down over its brow; the stem stands up.
        _ => { let q = h.at(v3(0., 0.3, 0.)).rx(-0.12).rz(0.07 * sin(t * 2.7)); let (gold, red) = (rgb(0xc48638), rgb(0xa84c2a)); let o = g.vert(q.pt(v3(0., 0.09, -0.01)), q.y, gold);
            let v = |g: &Gfx, j: usize| { let (sn, cs) = CIRCLE[10][j % 10]; let (sn, cs) = (cs, sn); let out = j & 1 == 1; let r = if out { [0.25, 0.27, 0.25, 0.3, 0.25][j / 2 % 5] } else { 0.165 }; let y = if out { -0.03 } else { 0.035 }; g.vert(q.pt(v3(sn * r, y, cs * r)), q.dir(v3(sn, 1.1, cs)).norm(), if out { red } else { gold * 0.92 }) };
            let mut a = v(g, 0); for j in 1..=10 { let b = v(g, j); g.tri_mode(OPAQUE, &o, &a, &b, false); a = b; }
            if near == 0 { for j in 0..5 { let (cs, sn) = CIRCLE[10][j * 2 + 1]; stroke(g, &q, &[v3(0., 0.089, -0.01), v3(sn * 0.12, 0.034, cs * 0.12), v3(sn * 0.22, -0.012, cs * 0.22)], 0.005, v3(sn, 1.1, cs), red * 0.85); } }
            tube(g, &q, SOFT, 4, 2, near, &[v3(0., 0.08, 0.), v3(0.01, 0.13, -0.02), v3(0.045, 0.175, -0.04)], &[0.014, 0.011, 0.008], 1., &|_| rgb(0x7a4a2c)); }
    }
    restore(g, old);
    g.who_end();
}
/// Nana Burr: a very old burr-spirit, bent under a shawl of moss, who looks at the world over a pair of round spectacles.
#[inline(never)]
pub(super) fn nana(g: &mut Gfx, m: M, t: f32, hello: f32, d: f32) {
    g.who();
    use crate::sculpt::*;
    /// Small round spectacles, two rings of wire low on the nose, a bridge between them and the wires to the ears.
    #[inline(never)]
    fn rims(g: &mut Gfx, h: &M, near: usize) {
        let brass = if near == 0 { rgb(0xb8863c) } else { rgb(0x8a5c28) }; let n = if near == 0 { 12 } else { 8 }; let (big, small) = if near == 0 { (0.056, 0.047) } else { (0.066, 0.046) };
        for s in [-1.0f32, 1.] { let q = h.at(v3(0.072 * s, -0.002, 0.194)).ry(0.2 * s).rx(0.08); let nn = q.z.norm(); if nn.dot((g.eye - q.t).norm()) < -0.2 { continue; } let c = g.shade(q.t, nn, brass); let v = |g: &Gfx, j: usize| { let (a, b) = CIRCLE[n][j % n]; (g.project(q.pt(v3(a * big, b * big, 0.)), c), g.project(q.pt(v3(a * small, b * small, 0.)), c)) };
            // From afar the glass is a pale round, so that the eye behind it still shows.
            if near > 0 { let c = g.shade(q.t, nn, rgb(0xd8c09c)); let f = |g: &Gfx, j: usize| { let (a, b) = CIRCLE[6][j]; g.project(q.pt(v3(a * big, b * big, -0.012)), c) }; let (o, mut a) = (f(g, 0), f(g, 1)); for j in 2..6 { let b = f(g, j); g.tri_mode(OPAQUE, &o, &a, &b, false); a = b; } }
            let mut a = v(g, 0); for j in 1..=n { let b = v(g, j); g.tri_mode(OPAQUE, &a.0, &b.0, &b.1, false); g.tri_mode(OPAQUE, &a.0, &b.1, &a.1, false); a = b; }
            if near < 2 { stroke(g, h, &[v3(0.132 * s, 0.0, 0.184), v3(0.175 * s, 0.01, 0.12), v3(0.2 * s, 0.01, 0.03)], 0.006, v3(s, 0., 0.4), brass); } }
        if near < 2 { stroke(g, h, &[v3(-0.022, 0.0, 0.205), v3(0., 0.01, 0.21), v3(0.022, 0.0, 0.205)], 0.006, v3(0., 0., 1.), brass); }
    }
    let (bark, dark, moss, hair) = (rgb(0x967a5c), rgb(0x64503c), rgb(0x728556), rgb(0xa2ae86)); let b = 0.006 * sin(t * 1.8); let m = m.rz(0.02 * sin(t * 0.9));
    let (px, _) = detail(g, &m); let _ = d; let near = if px > 75. { 0 } else if px > 16. { 1 } else if px > 7. { 2 } else { 3 }; const WOOD: u8 = TEXTURED + crate::tex::STONE;
    // Feet like two roots; a seed of a body, bent forward.
    if near < 3 { for s in [-1.0f32, 1.] { foot(g, &m.at(v3(0.13 * s, 0., 0.06)).ry(0.35 * s), v3(0., 0., 0.08), 0.07, 0.1, 0.2, dark, near); } }
    skin(g, &m, WOOD, 12, 0, near, &[[0.035, -0.04, 0.2, 0.18], [0.07, -0.04, 0.29, 0.27], [0.2, -0.05, 0.355, 0.33], [0.36, -0.03, 0.335, 0.32], [0.52, 0.03, 0.25, 0.25], [0.66, 0.1, 0.12, 0.12]], &|i| if i < 2 { (dark, dark) } else { (bark * 0.85, bark) });
    // The shawl, crossed in front, with a berry for a pin.
    drape(g, &m.at(v3(0., 0.385 + b, 0.02)).rx(0.16), FURRY, v3(0.375, 0.3, 0.36), 12, 4, near, &|x, z| if z > 0.8 { -0.05 } else if z > 0.3 { 0.2 } else if z > -0.3 { -0.12 } else { -0.3 - 0.1 * abs(x) }, moss, moss * 0.75);
    // Twigs for arms: one holds the shawl, the other beckons to a friend.
    if near < 3 { for s in [-1.0f32, 1.] {
        let w = if s < 0. { hello } else { 0. }; let a = 0.05 * sin(t * 5.) * w; let e = v3(0.36 * s, 0.35, 0.2).lerp(v3(0.46 * s, 0.42, 0.14), w); let q = v3(0.08 * s, 0.31, 0.39).lerp(v3(0.5 * s + a, 0.66, 0.24), w); let o = (q - e).norm();
        let a = v3(0.26 * s, 0.46, 0.06); tube(g, &m, SOFT, 6, 2, near, &[a, e.lerp(a, 0.2), e.lerp(q, 0.18), q, q + o * 0.03], &if near == 0 { [0.05, 0.036, 0.034, 0.028, 0.01] } else { [0.05, 0.042, 0.042, 0.038, 0.01] }, 1., &|_| dark.lerp(bark, 0.35));
        if near < 2 && w > 0.4 { let u = o.cross(v3(0., 0., 1.)).norm(); for f in [-1.0f32, 0., 1.] { stroke(g, &m, &[q, q + o * 0.05 + u * (0.025 * f), q + o * 0.1 + u * (0.045 * f)], 0.012, v3(0., 0.2, 1.), dark.lerp(bark, 0.35)); } }
    } }
    if near == 0 { ell(g, &m.at(v3(0., 0.43 + b, 0.352)), v3(0.03, 0.03, 0.03), rgb(0xa8453c), 6, 4, 0.); }
    // The head hangs low and forward.
    let h = m.at(v3(0., 0.705 + b, 0.175)).rx(0.1).rz(0.05 * sin(t * 0.7)).ry(0.06 * sin(t * 0.43)); let face = rgb(0xb0926a);
    skin(g, &h, SOFT, 10, 3, near, &[[-0.18, 0.05, 0.02, 0.02], [-0.165, 0.045, 0.085, 0.08], [-0.1, 0.02, 0.17, 0.155], [-0.02, 0.0, 0.195, 0.175], [0.08, -0.01, 0.18, 0.17], [0.15, -0.02, 0.12, 0.12], [0.18, -0.02, 0.02, 0.02]], &|i| (bark, if i == 2 { face.lerp(rgb(0xc87858), 0.25) } else { face }));
    if near == 3 { ell(g, &h.at(v3(0., 0.1, -0.05)), v3(0.22, 0.14, 0.2), hair, 5, 3, 0.); g.who_end(); return; }
    // Moss for hair, parted over the brow and gathered in a bun, with a fern uncurling from it.
    drape(g, &h.at(v3(0., 0.01, -0.02)), FURRY, v3(0.213, 0.2, 0.198), 12, 4, near, &|x, z| if z > 0. { lerp(-0.2, 0.66, smooth(0., 0.85, z)) } else if z > -0.2 { -0.25 } else { -0.55 - 0.1 * x * x }, hair, hair * 0.85);
    skin(g, &h.at(v3(0., 0.17, -0.13)).rx(-0.5), FURRY, 9, 2, near, &[[-0.04, 0., 0.09, 0.09], [0.02, 0., 0.12, 0.12], [0.08, 0., 0.105, 0.105], [0.125, 0., 0.05, 0.05], [0.135, 0., 0.01, 0.01]], &|_| (hair, hair));
    let a = 0.02 * sin(t * 1.3); tube(g, &h, SOFT, 5, 2, near, &[v3(0.02, 0.27, -0.17), v3(0.0, 0.34, -0.18), v3(0.03 + a, 0.4, -0.17), v3(0.1 + a, 0.41, -0.16), v3(0.125 + a, 0.35, -0.16), v3(0.09 + a, 0.325, -0.16)], &[0.02, 0.018, 0.017, 0.016, 0.014, 0.006], 1., &|_| rgb(0x7c9648));
    // Kind crinkled eyes, a nose for the spectacles to slide down, and a tiny smile.
    rims(g, &h, near);
    eyes(g, &h, &Eyes { at: v3(0.076, 0.012, if near == 0 { 0.16 } else { 0.196 }), n: v3(0.36, 0., 1.), r: if near == 0 { (0.026, 0.028) } else { (0.024, 0.024) }, white: v3(0., 0., 0.), iris: rgb(0x4e3a2c), pupil: 0.55, lid: face, open: blink(t, 0.7) * 0.74, slant: 0.4 });
    if near < 3 { tube(g, &h, SOFT, 6, 3, near, &[v3(0., 0.02, 0.158), v3(0., -0.02, 0.182), v3(0., -0.048, 0.197), v3(0., -0.07, 0.165)], &[0.005, 0.018, 0.03, 0.006], 0.9, &|_| rgb(0xa8785a)); }
    stroke(g, &h, &[v3(-0.062, -0.082, 0.163), v3(-0.03, -0.1, 0.176), v3(0.03, -0.1, 0.176), v3(0.062, -0.082, 0.163)], 0.007, v3(0., 0., 1.), rgb(0x54382a));
    if near == 0 { for s in [-1.0f32, 1.] { for v in [0.014f32, -0.008] { stroke(g, &h, &[v3(0.126 * s, 0.008 + v * 0.5, 0.137), v3(0.137 * s, 0.002 + v, 0.128), v3(0.15 * s, -0.008 + v * 1.5, 0.113)], 0.004, v3(0.7 * s, 0., 1.), face * 0.72); } } }
    g.who_end();
}
// ---- the test ----
/// Goes where the arrow points, then up to whoever hides there, as a child would. True once that Nib hops along.
fn seek(g: &mut Game, k: usize) -> bool { let near = about(g, k); g.walk_to(near, 0.8, 25.); for _ in 0..3 { let h = hide(g, k); g.walk_to(h, 1.2, 12.); g.rest(0.2); if found(g, k) { return true; } } false }
fn home(g: &mut Game) -> bool { g.walk_to(go(WOOD, -42.6, 0., 5.2), 0.8, 40.); g.walk_to(NANA, 1.2, 10.); g.rest(0.2); hint(g).is_some() }
/// Plays the whole story the way a child would and says whether it can be finished.
pub fn try_it(g: &mut Game) -> bool {
    g.setup_tale(K, -39., 1.6); let me = |g: &mut Game| { if !home(g) { return false; } g.press_e(); true };
    // Nobody is found before Nana Burr has asked, not even by walking right through a hiding place.
    g.walk_to(HIDES[0][0], 1.2, 15.); g.rest(1.); if many(g) != 0 || ran(g) { return false; } if !me(g) || g.tale(K) != ASKED { return false; }
    // Titter runs off laughing the first time, and cannot be caught while running.
    let c = about(g, TITTER); g.walk_to(c, 0.8, 25.); g.walk_to(HIDES[0][0], 1.7, 10.); g.rest(0.1); if !ran(g) || found(g, TITTER) { return false; } g.rest(2.); if found(g, TITTER) || !seek(g, TITTER) { return false; }
    // Going home too early only brings a hint, and the search goes on. A note makes the others hum.
    if !me(g) || g.tale(K) != ASKED || many(g) != 1 { return false; } g.press_note(2); if hum(g).is_none() { return false; } g.rest(2.);
    if !seek(g, TUFT) || g.tale(K) != ASKED || !seek(g, GLIM) || g.tale(K) != READY { return false; }
    // Everyone is in line behind the pet; then home.
    if (0..3).any(|k| flat(nib(g, k).0, g.pos) > 3.5) || !me(g) || g.tale(K) != DONE { return false; }
    // Another round, in other places, for whoever likes it.
    g.rest(8.); for _ in 0..3 { if !again(g) { g.press_e(); g.rest(1.); } } if !again(g) || many(g) != 0 { return false; } g.rest(3.);
    if !seek(g, GLIM) || !seek(g, TUFT) { return false; } g.walk_to(go(WOOD, -44., 0., -2.), 1., 30.); let c = about(g, TITTER); g.walk_to(c, 0.8, 30.); if !seek(g, TITTER) || !me(g) || again(g) { return false; }
    g.tale(K) == DONE && g.healthy()
}
/// For the tireless player: where the nearest Nib hides that has not been found.
#[cfg(feature = "count")] pub(super) fn seek_at(g: &Game) -> Option<V3> { if g.tale(K) == ASKED || again(g) { next(g).map(|k| hide(g, k)) } else { None } }
