//! Deepwood: hide and seek. Nana Burr, round and barky, has lost sight of her three Nibs, moss puffs no higher than her knee. Each gives
//! itself away: Titter giggles, Glim glows, Tuft's leaf hat peeks out. All of them hum back at a note, so a tune helps to find them. Titter
//! runs off once, laughing. Found Nibs hop along behind the pet; at home they dance round the hollow tree, and they will hide again if asked.
//! How `Tales` is used here: `got` bits 0 to 2 Nibs found, bit 3 the second set of hiding places; `n` who hops first, second and third (two
//! bits each), then a bit for Titter having run off and one for another round after the story; `u` seconds left of the Nibs' latest run;
//! `t` ten times the note they are humming, plus the seconds left of it; `at` the end of the line behind the pet (x, z) and its heading (y).
use super::*; use super::tales::*;
const K: usize = WOOD;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, see: 62., collide, draw, update, hint, act, note, mark, goal, ..NOTHING };
const TREE: V3 = REGIONS[K].at; const UP: V3 = v3(0., 1., 0.);
/// Nana Burr, between the doorway of the hollow tree and its next root, by the path.
pub(super) const NANA: V3 = v3(-44.9, 0., 5.5);
const TITTER: usize = 0; const GLIM: usize = 1; const TUFT: usize = 2; const RAN: u8 = 64; const AGAIN: u8 = 128;
/// Two sets of hiding places: Titter's, Glim's, Tuft's, and where Titter runs to. Then the bend in that run, and the trunk that Tuft peeks round.
const HIDES: [[V3; 4]; 2] = [[v3(-41.3, 0., -3.0), v3(-56.5, 0., 7.0), v3(-50.1, 0., 11.8), v3(-50.1, 0., -2.8)], [v3(-53.9, 0., -7.2), v3(-37.2, 0., 6.8), v3(-42.3, 0., 9.6), v3(-55.4, 0., 0.1)]];
const BEND: [V3; 2] = [v3(-44.5, 0., 1.), v3(-55.2, 0., -5.)]; const TRUNK: [V3; 2] = [v3(-49.28, 0., 10.98), v3(-42.24, 0., 8.5)];
/// Seconds that Titter's run, a hop into line, and the way home or into hiding take. Seconds of one hum.
const RUN: f32 = 1.9; const JOIN: f32 = 0.7; const HOME: f32 = 2.4; const HUM: f32 = 1.5;
const COATS: [V3; 3] = [rgb(0x9aac4c), rgb(0xa2c47c), rgb(0x66884a)];

fn on(p: V3, w: &World) -> V3 { v3(p.x, w.floor(p.x, p.z), p.z) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// Is a round of hide and seek under way?
fn hunt(g: &Game) -> bool { matches!(g.tale(K), ASKED | READY) || again(g) }
fn again(g: &Game) -> bool { g.tale(K) == DONE && g.tales.n[K] & AGAIN != 0 }
fn found(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn many(g: &Game) -> usize { (g.tales.got[K] & 7).count_ones() as usize }
fn ran(g: &Game) -> bool { g.tales.n[K] & RAN != 0 }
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

// ---- the rules ----
fn collide(w: &World, p: &mut V3) { let (dx, dz) = (p.x - NANA.x, p.z - NANA.z); let d = dx * dx + dz * dz; if d < 0.45 * 0.45 && d > 1e-6 && p.y < w.floor(NANA.x, NANA.z) + 1.2 { let k = 0.45 * inv_sqrt(d); p.x = NANA.x + dx * k; p.z = NANA.z + dz * k; } }
fn update(g: &mut Game, dt: f32) {
    let u = g.tales.u[K]; g.tales.u[K] = (u - dt).max(0.); if g.tale(K) == NEW { return; } let away = flat(g.pos, TREE);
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
        if many(g) < 3 { g.tell(["Titter: You are quick! I'm with you", "Glim: Oh! Did my glow tell on me?", "Tuft: It was my hat, wasn't it?"][k]); } else if g.tale(K) == ASKED { g.tale_ready(K, "All three! Hop home to Nana Burr"); } else { g.tell("All three again! Home to Nana Burr"); }
        return;
    }
}
fn note(g: &mut Game, n: usize) -> bool { if g.tale(K) != NEW { g.tales.t[K] = 10. * n as f32 + HUM; } false }

fn hint(g: &Game) -> Option<&'static str> {
    if g.mount || !g.by(NANA, 1.9) { return None; }
    Some(if hunt(g) && many(g) == 3 { "E: bring the Nibs home" } else if g.tale(K) == DONE && !again(g) && g.msg_t > 0. && g.tales.u[K] <= 0. { "E: hide and seek again!" } else { "E: talk to Nana Burr" })
}
fn act(g: &mut Game) {
    g.face(NANA);
    if hunt(g) && many(g) == 3 {
        g.tales.u[K] = HOME; let q = on(NANA, &g.world) + UP * 1.2; g.burst(q, 14, COATS[GLIM], 1.8);
        if again(g) { g.tales.n[K] &= !AGAIN; g.bells = (g.bells + 2).min(99); g.happy = 2.; g.tell("Home again! 2 bells for a fine seeker"); } else { g.tale_end(K, "Home, my Nibs! Now they dance for you"); }
    } else if hunt(g) {
        // A little help, about one who is still hiding.
        let n = (g.rng.next() >> 9) as usize; let k = (0..3).map(|i| (n + i) % 3).find(|k| !found(g, *k)).unwrap_or(0);
        g.tell(if n >> 4 & 1 == 0 { "Play a note! Nibs always hum back" } else { ["Hush... can you hear Titter giggle?", "Glim glows. Look behind the trunks!", "Tuft's leaf hat always peeks out!"][k] });
    } else if g.tale(K) == NEW { g.tale_ask(K, "My three Nibs hid too well! Seek them?"); g.happy = 0.5; }
    else if g.msg_t > 0. && g.tales.u[K] <= 0. { g.tales.got[K] = g.tales.got[K] & 8 ^ 8; g.tales.n[K] = AGAIN; g.tales.u[K] = HOME; g.tell("Off they run! One, two, three... seek!"); }
    else { let n = (g.rng.next() >> 9) as usize % 3; g.tell(["Play a tune! My Nibs will hum along", "These spectacles see a true friend", "Best seeker in all of Deepwood!"][n]); }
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
        if d < 16. { shadow(g, p + UP * 0.04, 0.22, 0.7); } puff(g, M::trans(p + UP * hop).ry(yaw).scale(v3(1.3, 1.3, 1.3)), k, t, d);
        // Glim always glows a little. After the story, all three light up the glade at night.
        let shine = if k == GLIM { 0.16 + 0.3 * night + 0.05 * sin(t * 2.2) } else if !hid { 0.18 * night } else { 0. }; if shine > 0.02 { g.glow(p + UP * (0.25 + hop), if k == GLIM { 1.1 } else { 0.8 }, rgb(0xd8f090) * shine); }
    } }
    let p = on(NANA, w); let d = flat(p, g.eye); if d > 60. { return; } let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.55, 0.9) { return; }
    let to = s.pos - p; let close = smooth(9., 6., sqrt(to.dot(to))); let rest = 1.5 + 0.3 * sin(t * 0.35); let yaw = rest + wrap_angle(atan2(to.x, to.z) - rest) * close;
    if d < 25. { shadow(g, p + UP * 0.04, 0.52, 0.8); } nana(g, M::trans(p).ry(yaw).scale(v3(1.2, 1.2, 1.2)), t, close, d);
}
/// A Nib: a puff of moss on two feet, with big bright eyes.
pub(super) fn puff(g: &mut Gfx, m: M, k: usize, t: f32, d: f32) {
    let c = COATS[k]; let b = 0.012 * sin(t * 3. + k as f32 * 2.); let shine = if k == GLIM { 0.3 } else { 0. };
    if d < 9. { for s in [-1.0f32, 1.] { ell(g, &m.at(v3(0.08 * s, 0.03, 0.05)), v3(0.05, 0.035, 0.075), rgb(0x5c4a34), 4, 3, 0.); } }
    fur(g, &m.at(v3(0., 0.2, 0.)), v3(0.2 - b, 0.18 + b, 0.19 - b), c, 7, 4, shine);
    let blink = if (t * 0.31 + k as f32 * 0.37) % 1. < 0.04 { 0.2 } else { 1. };
    for s in [-1.0f32, 1.] { let e = m.at(v3(0.078 * s, 0.235, 0.158)); ell(g, &e, v3(0.05, 0.06 * blink, 0.035), rgb(0xfff6d0), 5, 3, 0.45); if d < 11. && blink > 0.5 { ell(g, &e.at(v3(-0.006 * s, -0.004, 0.022)), v3(0.026, 0.036, 0.02), rgb(0x241a24), 4, 3, 0.2); if d < 7. { g.dot(e.pt(v3(0.012, 0.022, 0.05)), 1, rgb(0xffffff)); } } }
    match k {
        // A bud on a stalk; a wisp of light; a leaf worn as a pointed hat.
        TITTER => { let h = m.at(v3(0., 0.36, 0.)).rz(0.2 * sin(t * 5.)); cone(g, &h, 0.014, 0.01, 0.12, 3, rgb(0x5f7a34), 0.); ell(g, &h.at(UP * 0.15), v3(0.05, 0.05, 0.05), rgb(0xd98a96), 5, 3, 0.1); }
        GLIM => for s in [-1.0f32, 1.] { cone(g, &m.at(v3(0.05 * s, 0.35, 0.)).rz(-0.4 * s + 0.1 * sin(t * 2.)), 0.035, 0.005, 0.14, 3, rgb(0xeef4b0), 0.6); },
        _ => { let h = m.at(v3(0., 0.33, -0.01)).rx(-0.15).rz(0.12 * sin(t * 2.7)); cone(g, &h, 0.21, 0.012, 0.28, 5, rgb(0xcc6e2a), 0.12); cone(g, &h.at(UP * 0.23).rz(0.6), 0.015, 0.01, 0.09, 3, rgb(0x6a4a2c), 0.); }
    }
}
/// Nana Burr: a round old burl of bark grown over with lichen, who looks at the world through two acorn cups.
pub(super) fn nana(g: &mut Gfx, m: M, t: f32, hello: f32, d: f32) {
    let (bark, dark, moss, pale) = (rgb(0x9c7c5c), rgb(0x5e4836), rgb(0x6c8648), rgb(0x9fae82)); let b = 0.014 * sin(t * 1.8); let m = m.rz(0.03 * sin(t * 0.9));
    if d > 25. { ell(g, &m.at(v3(0., 0.42, 0.)), v3(0.42, 0.42, 0.38), bark, 5, 3, 0.); ell(g, &m.at(v3(0., 0.8, -0.05)), v3(0.32, 0.17, 0.3), moss, 4, 3, 0.); return; }
    for s in [-1.0f32, 1.] { ell(g, &m.at(v3(0.17 * s, 0.05, 0.14)).ry(0.3 * s), v3(0.1, 0.06, 0.17), dark, 5, 3, 0.); }
    rough(g, &m.at(v3(0., 0.45, 0.)), v3(0.42, 0.42 + b, 0.38), bark, 9, 5, 0.07, 903, crate::tex::STONE);
    // Moss for hair, combed down behind, with a fern curl; lichen on the sides.
    fur(g, &m.at(v3(0., 0.74 + b, -0.09)).rx(-0.35), v3(0.37, 0.2, 0.33), moss, 8, 4, 0.);
    for (x, y, z, r, c) in [(-0.3f32, 0.27f32, 0.2f32, 0.1f32, pale), (0.34, 0.42, 0.13, 0.085, rgb(0xb08a4c)), (0.2, 0.17, 0.27, 0.07, pale)] { ell(g, &m.at(v3(x, y, z)), v3(r, r * 0.8, r * 0.6), c, 5, 3, 0.); }
    let mut c = m.at(v3(0.04, 0.9 + b, -0.08)).rz(-0.3 + 0.06 * sin(t * 1.3)); for i in 0..3 { cone(g, &c, 0.032 - 0.006 * i as f32, 0.026 - 0.006 * i as f32, 0.11, 3, rgb(0x9ab25c), 0.); c = c.at(UP * 0.105).rz(-0.95); }
    // Twigs for arms: one rests, the other beckons to a friend.
    for s in [-1.0f32, 1.] { let up = if s > 0. { 0.5 } else { 0.5 + hello * (1.5 + 0.25 * sin(t * 5.)) }; let a = m.at(v3(0.38 * s, 0.46, 0.06)).rz(s * up); cone(g, &a.at(v3(0., -0.27, 0.)), 0.035, 0.05, 0.27, 4, dark, 0.); ell(g, &a.at(v3(0., -0.3, 0.)), v3(0.065, 0.065, 0.065), bark, 4, 3, 0.); }
    // The spectacles, and a smile below them.
    for s in [-1.0f32, 1.] {
        let e = m.at(v3(0.158 * s, 0.54 + b, 0.33)).ry(0.16 * s); cone(g, &e.rx(PI * 0.5), 0.15, 0.142, 0.07, 8, rgb(0xb8823e), 0.05);
        let e = e.at(v3(0., 0., 0.066)); ell(g, &e, v3(0.108, 0.108, 0.016), rgb(0xf0e4bc), 8, 3, 0.2); let blink = if (t * 0.23) % 1. < 0.03 { 0.15 } else { 1. };
        let q = e.at(v3(-0.01 * s, -0.008, 0.045)); ell(g, &q, v3(0.056, 0.07 * blink, 0.03), rgb(0x2a1e22), 5, 3, 0.2); if d < 12. && blink > 0.5 { g.dot(q.pt(v3(0.018, 0.028, 0.05)), 1, rgb(0xffffff)); }
    }
    ell(g, &m.at(v3(0., 0.41 + b, 0.39)), v3(0.055, 0.05, 0.05), rgb(0xa8654a), 5, 3, 0.);
    ell(g, &m.at(v3(0., 0.29 + b, 0.365)), v3(0.09, 0.02, 0.03), rgb(0x4a2f2a), 4, 3, 0.);
}

// ---- the test ----
/// Goes where the arrow points, then up to whoever hides there, as a child would. True once that Nib hops along.
fn seek(g: &mut Game, k: usize) -> bool { let near = about(g, k); g.walk_to(near, 0.8, 25.); for _ in 0..3 { let h = hide(g, k); g.walk_to(h, 1.2, 12.); g.rest(0.2); if found(g, k) { return true; } } false }
fn home(g: &mut Game) -> bool { g.walk_to(v3(-42.6, 0., 5.2), 0.8, 40.); g.walk_to(NANA, 1.2, 10.); g.rest(0.2); hint(g).is_some() }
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
    g.rest(8.); g.press_e(); g.rest(1.); g.press_e(); if !again(g) || many(g) != 0 { return false; } g.rest(3.);
    if !seek(g, GLIM) || !seek(g, TUFT) { return false; } g.walk_to(v3(-44., 0., -2.), 1., 30.); let c = about(g, TITTER); g.walk_to(c, 0.8, 30.); if !seek(g, TITTER) || !me(g) || again(g) { return false; }
    g.tale(K) == DONE && g.healthy()
}
