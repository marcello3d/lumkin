//! Glassmere: Ollo the ferry newt has lost three paper lamps to a gust. The pet swims to each one, it lights up and paddles along behind
//! like a duckling, and at the landing on the isle all three are hung up. From then on the raft sails, and lamps ring the isle at night.
use super::*; use super::tales::*;
// The words themselves are in `story/story.json`, under "lines", as glass.NAME.
use crate::story::said::glass::{ASK, ASK_ICE, TOUCH, BOB, COUNTED, POST_BY, THANKS, ALL_WELL, LAMP, NIGHT, ICE, COLD_UP, NUTS, WHALE, FISH, ROWING, WICK_WAVES, REEDS, PLUM};
const K: usize = GLASS;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, draw, update, hint, act, mark, goal, ..NOTHING };

/// Ollo; the post on the isle where the lamps hang; and for each end of the ferry where one steps ashore and where the raft lies.
const OLLO: V3 = go(GLASS, 34.2, 0., 9.4); const POST: V3 = go(GLASS, 47.7, 0., 5.0);
const LAND: [V3; 2] = [go(GLASS, 35.7, 0., 6.9), go(GLASS, 46.8, 0., 6.3)]; const MOOR: [V3; 2] = [go(GLASS, 37.4, 0., 7.0), go(GLASS, 45.0, 0., 6.4)];
/// The middle of each lamp's slow round on the water, and its paper.
const DRIFT: [V3; 3] = [go(GLASS, 43.4, 0., 0.8), go(GLASS, 41.6, 0., 12.6), go(GLASS, 56.4, 0., 12.6)]; const PAPER: [V3; 3] = [rgb(0xf09a5c), rgb(0x8cc886), rgb(0xd288bc)];
/// Metres of string between two lamps that follow; seconds for a crossing; how high the raft's deck is.
const STRING: f32 = 0.85; const CROSS: f32 = 5.5; const DECK: f32 = WATER + 0.19;

// What the shared state means here. `got`: bits 0 to 2, lamps alight; bits 4 to 6, lamps hung up.
// Until all are hung: `at` is the first lamp behind the pet (its y is the string to the second), `t` and `u` are the directions from the first to
// the second and on to the third, and `n` says which lamp is where, two bits each. Later: `t` is where the raft is, from 0 at the shore to 1 at
// the isle, and `n` has where it is bound (bit 0) and whether the pet is aboard (bit 1).
const ABOARD: u8 = 2;

// ---- what Ollo says: long rocking sentences with "and", like oar strokes, and then a very short one ----

/// The nearest point to this one that is well out on the lake, clear of the shore and of the isle.
fn afloat(p: V3) -> V3 {
    let i = isle(p.x, p.z); let p = if i > -0.55 { let d = v3(p.x - ISLE.x, 0., p.z - ISLE.z); p + d.norm() * (i + 0.55) } else { p };
    let c = POOLS[MERE].0; let d = v3(p.x - c.x, 0., p.z - c.z); let r = shore(MERE, d.x, d.z) - 0.6; if d.dot(d) > r * r { let q = d.norm() * r; v3(c.x + q.x, 0., c.z + q.z) } else { v3(p.x, 0., p.z) }
}
fn way(a: f32, r: f32) -> V3 { v3(r * sin(a), 0., r * cos(a)) }
fn raft(g: &Game) -> V3 { let k = if g.tales.step[K] >= READY { smooth(0., 1., g.tales.t[K]) } else { 0. }; MOOR[0].lerp(MOOR[1], k) }
/// Lamps that follow the pet: how many, and which is the `i`th.
fn tail(g: &Game) -> usize { let b = g.tales.got[K]; (b & 7 & !(b >> 4)).count_ones() as usize }
fn who(g: &Game, i: usize) -> usize { (g.tales.n[K] as usize >> (2 * i) & 3).min(2) }
/// Where the `i`th of them floats.
fn duck(g: &Game, i: usize) -> V3 {
    let s = &g.tales; let a = s.at[K]; let mut p = v3(a.x, 0., a.z); if i > 0 { p = afloat(p + way(s.t[K], a.y)); } if i > 1 { p = afloat(p + way(s.u[K], STRING)); } p
}
/// Where a lamp nobody has touched yet drifts. The wave in front of a swimmer nudges it along a little, but never faster than a pet can swim.
fn adrift(g: &Game, k: usize) -> V3 {
    let V3 { x, z, .. } = DRIFT[k]; let a = g.t * 0.1 + k as f32 * 2.; let p = v3(x + 1.5 * cos(a), 0., z + 1.3 * sin(a));
    let d = v3(p.x - g.pos.x, 0., p.z - g.pos.z); let r = d.dot(d); if r > 12. { return p; } let r = sqrt(r); afloat(p + d.norm() * (0.8 * smooth(3.4, 1.7, r) * smooth(0.5, 1.5, r)))
}
/// The nearest lamp still adrift.
fn next(g: &Game) -> Option<V3> { let mut best = (1e9f32, None); for k in 0..3 { if g.tales.got[K] >> k & 1 == 0 { let p = adrift(g, k); let d = v3(p.x - g.pos.x, 0., p.z - g.pos.z); let d = d.dot(d); if d < best.0 { best = (d, Some(p)); } } } best.1 }
/// The end of the ferry where the pet stands beside the waiting raft.
fn boards(g: &Game) -> Option<usize> { let s = &g.tales; if s.step[K] < READY || s.n[K] & ABOARD > 0 { return None; } let k = (s.n[K] & 1) as usize; if s.t[K] == k as f32 && g.by(LAND[k], 1.7) { Some(k) } else { None } }

fn collide(w: &World, p: &mut V3) {
    for (c, r, h) in [(OLLO, 0.45, 1.5), (POST, 0.24, 1.9)] { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 && p.y < w.floor(c.x, c.z) + h { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } }
}
fn hint(g: &Game) -> Option<&'static str> {
    if g.mount || g.tales.step[K] >= READY && g.tales.n[K] & ABOARD > 0 { None } else if g.by(OLLO, 2.0) { Some("E: talk to Ollo") } else { boards(g).map(|_| "E: ride the raft") }
}
fn act(g: &mut Game) {
    if !g.by(OLLO, 2.0) { if let Some(k) = boards(g) { let s = &mut g.tales; s.n[K] = s.n[K] & !1 | (1 - k as u8) | ABOARD; g.squash = 0.2; g.happy = 2.; g.synth.play(Tone::Blip, 260., 500., 0.16, 0.2); } return; }
    g.face(OLLO); let ice = g.world.season == 3;
    match g.tales.step[K] {
        NEW => { g.tale_ask(K, ""); g.msg_t = 0.; g.speak(Who::Ollo, if ice { ASK_ICE } else { ASK }); }
        READY => { g.msg_t = 0.; g.speak(Who::Ollo, THANKS); g.tale_end(K, ""); }
        s => {
            let (asked, done, all) = (s == ASKED, s == DONE, next(g).is_none()); let night = g.day > 0.54 && g.day < 0.95; let ended = g.can(path::ENDED); let grown = done && g.stage == 3;
            g.chat(Who::Ollo, &[(asked && all, COUNTED), (asked && all, POST_BY), (asked && !all, TOUCH), (asked && !all, BOB),
                (done && ended, ALL_WELL), (done && g.lit && !ended, LAMP), (grown && !g.can(path::COAT), COLD_UP), (grown && g.closed(DUNES), NUTS), (done && night, NIGHT), (done && ice, ICE),
                (done, FISH), (done, WICK_WAVES), (done, ROWING), (done, PLUM), (done, REEDS), (done, WHALE)]);
        }
    }
}
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    match g.tales.step[K] {
        NEW => Some((OLLO, "Say hello to Ollo by the lake")),
        ASKED => Some(match next(g) { Some(p) => (p, if g.world.season == 3 { "Run to a paper lamp" } else { "Swim to a paper lamp" }), None => (LAND[1], "Lead the lamps to the isle") }),
        READY => Some(if g.tales.n[K] & ABOARD == 0 && isle(g.pos.x, g.pos.z) > -1. { (LAND[1], "Take the raft back to Ollo") } else { (OLLO, "Tell Ollo the good news") }),
        _ => None,
    }
}
fn update(g: &mut Game, dt: f32) {
    let c = REGIONS[K].at; let (dx, dz) = (g.pos.x - c.x, g.pos.z - c.z); if dx * dx + dz * dz > 32. * 32. { g.tales.n[K] &= if g.tales.step[K] >= READY { !ABOARD } else { 255 }; return; }
    if g.tales.step[K] >= READY { sail(g, dt); return; }
    // Touching a lamp lights it, and it takes its place right behind the pet, in front of any others.
    if g.pos.y < WATER + 1.1 { for k in 0..3 { if g.tales.got[K] >> k & 1 == 0 {
        let p = adrift(g, k); let (dx, dz) = (p.x - g.pos.x, p.z - g.pos.z); let r = if g.mount { 1.4 } else { 0.95 }; if dx * dx + dz * dz > r * r { continue; }
        let n = tail(g); let s = &mut g.tales; let d = v3(s.at[K].x - p.x, 0., s.at[K].z - p.z); s.u[K] = s.t[K]; if n > 0 { s.t[K] = atan2(d.x, d.z); }
        s.at[K] = v3(p.x, if n > 0 { d.len().min(3.) } else { STRING }, p.z); s.n[K] = s.n[K] << 2 & 60 | k as u8; let first = s.step[K] == NEW; s.step[K] = ASKED;
        g.tale_got(K, k as u8, v3(p.x, WATER + 0.4, p.z), PAPER[k]); let lit = (g.tales.got[K] & 7).count_ones();
        g.tell(if first { "A lost paper lamp! It follows you" } else { match (lit, n) { (3, 2) => "All three! Now lead them to the isle", (3, _) => "The last one! Now off to the isle", (_, 1) => "Two little lamps behind you now!", _ => "It lit up! Now it follows you" } }); break;
    } } }
    let n = tail(g); if n == 0 { return; }
    // Each is drawn along by the one before it, and all of them keep to the lake.
    let (second, third) = (duck(g, 1), duck(g, 2)); let a = g.tales.at[K]; let d = v3(g.pos.x - a.x, 0., g.pos.z - a.z); let far = d.len();
    let first = if far > 1.15 { afloat(v3(a.x, 0., a.z) + d.norm() * (far - 1.15).min((1. + 1.6 * far).min(5.5) * dt)) } else { v3(a.x, 0., a.z) };
    let s = &mut g.tales; s.at[K] = v3(first.x, a.y + (STRING - a.y) * (dt * 2.).min(1.), first.z);
    if n > 1 { let d = second - first; if d.dot(d) > 0.01 { s.t[K] = atan2(d.x, d.z); } } if n > 2 { let q = duck(g, 1); let d = third - q; if d.dot(d) > 0.01 { g.tales.u[K] = atan2(d.x, d.z); } }
    // At the landing they are hung up, one after the other.
    let near = { let (dx, dz) = (first.x - LAND[1].x, first.z - LAND[1].z); dx * dx + dz * dz < 9. }; let beat = (g.t * 1.6) as i32 != ((g.t - dt) * 1.6) as i32;
    if near && beat && g.by(LAND[1], 3.2) {
        let k = who(g, 0); let q = duck(g, 1); let s = &mut g.tales; s.at[K] = v3(q.x, STRING, q.z); s.t[K] = s.u[K]; s.n[K] >>= 2; let p = hook(&g.world, k); g.tale_got(K, k as u8 + 4, p, PAPER[k]);
        if g.tales.got[K] == 0x77 { let s = &mut g.tales; s.t[K] = 0.; s.n[K] = 1; g.tale_ready(K, "The isle glows! Here comes Ollo's raft"); } else if next(g).is_some() { g.tell("It hangs on the post. Now the others!"); }
    }
}
/// The raft goes where it is bound, and comes by itself to the end where the pet is waiting.
fn sail(g: &mut Game, dt: f32) {
    let was = raft(g); let s = &mut g.tales; let to = (s.n[K] & 1) as f32; let go = s.t[K] != to;
    if go { let d = dt / CROSS; s.t[K] = if to > s.t[K] { (s.t[K] + d).min(to) } else { (s.t[K] - d).max(to) }; }
    let aboard = s.n[K] & ABOARD > 0; let p = raft(g); let v = (p - was) * recip(dt);
    if go && g.world.season != 3 && (g.t * 1.8) as i32 != ((g.t - dt) * 1.8) as i32 && v.dot(v) > 0.3 { g.ripple(v3(p.x, WATER, p.z) - v.norm() * 0.9); }
    if !aboard { let k = (g.tales.n[K] & 1) as usize; if !go && g.by(LAND[1 - k], 3.6) { g.tales.n[K] ^= 1; } return; }
    // Jumping, or climbing onto something else, is a fine way to leave.
    if g.mount || g.room > 0 || matches!(g.act, Act::Ride | Act::Duel) || g.vel.y > 3.5 { g.tales.n[K] &= !ABOARD; return; }
    if go {
        let deck = v3(p.x, DECK + bob(g.t), p.z); g.pos = g.pos + (deck - g.pos) * (dt * 9.).min(1.); g.vel = V3::default(); g.speed = 0.; g.grounded = true; g.idle = 0.; g.joy = (g.joy + dt * 0.01).min(1.);
        let d = MOOR[to as usize] - MOOR[1 - to as usize]; let a = atan2(d.x, d.z); g.yaw += wrap_angle(a - g.yaw) * (dt * 3.).min(1.); g.cam_yaw += wrap_angle(a - g.cam_yaw) * (dt * 1.4).min(1.);
    } else {
        // There: a hop onto dry land.
        g.tales.n[K] &= !ABOARD; let c = LAND[to as usize]; let d = v3(c.x - g.pos.x, 0., c.z - g.pos.z); g.vel = d * 3.4; g.vel.y = 4.2; g.pos.y += 0.05; g.grounded = false; g.squash = -0.2; g.happy = 1.5; g.synth.play(Tone::Blip, 420., 1300., 0.12, 0.2);
    }
}
fn bob(t: f32) -> f32 { 0.02 * sin(t * 1.7) }
/// The hook for lamp `k`, on the arm of the post.
fn hook(w: &World, k: usize) -> V3 { v3(POST.x - 0.05, w.floor(POST.x, POST.z) + 1.3, POST.z + (k as f32 - 1.) * 0.52) }

// ---- drawing ----
/// A paper lamp, `p` being its foot. `on` runs from 0, out, to 1, alight.
fn lamp(g: &mut Gfx, p: V3, k: usize, on: f32, night: f32, t: f32, leaf: bool) {
    let q = p + v3(0., 0.2, 0.); if !g.sees(q, 0.45) { return; } let d = q - g.eye; let d = d.dot(d); let c = PAPER[k % 3]; let c = if on > 0. { c.lerp(rgb(0xffe2a0), 0.2) } else { c.lerp(rgb(0xcfc6b8), 0.45) }; let shine = on * (0.35 + 0.55 * night);
    let m = M::trans(p).ry(k as f32 + 0.2 * sin(t * 0.6 + k as f32)).rz(0.06 * sin(t * 1.5 + k as f32 * 2.));
    let dusk = wide::dusk(g); show(g, k as u32 + if leaf { 165 } else { 180 }, (d < 100.) as u32 + (on > 0.) as u32 * 2 + (shine * 12.) as u32 * 4 + dusk(k), 60, &m, &mut |g| if d < 100. {
        // A folded bud of paper on a round leaf, with a flame-coloured rim.
        if leaf { ell(g, &m.at(v3(0., 0.02, 0.)), v3(0.31, 0.05, 0.31), rgb(0x5f7d48), 7, 3, 0.); }
        cone(g, &m.at(v3(0., 0.04, 0.)), 0.12, 0.23, 0.17, 6, c * 0.92, shine); cone(g, &m.at(v3(0., 0.21, 0.)), 0.23, 0.09, 0.2, 6, c, shine); ell(g, &m.at(v3(0., 0.42, 0.)), v3(0.07, 0.05, 0.07), rgb(0x8a5a3c).lerp(rgb(0xfff0b8), on * 0.8), 5, 3, on * 0.7);
    } else { ell(g, &m.at(v3(0., 0.2, 0.)), v3(0.22, 0.22, 0.22), c, 5, 3, shine); });
    if on > 0. { g.glow(q, 0.62 + 0.45 * night, rgb(0xffa850) * (on * (0.16 + 0.24 * night + 0.03 * sin(t * 5. + k as f32 * 2.)))); }
}
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let dusk = wide::dusk(g);
    let t = s.t; let flat = |g: &Gfx, p: V3| { let (x, z) = (p.x - g.eye.x, p.z - g.eye.z); x * x + z * z }; let on = |p: V3, k: usize| v3(p.x, WATER + 0.02 + 0.025 * sin(t * 1.9 + k as f32 * 2.), p.z);
    let c = v3(OLLO.x, s.world.floor(OLLO.x, OLLO.z), OLLO.z); let d = flat(g, c);
    if d < 3600. && g.sees(c + v3(0., 0.7, 0.), 1.2) { let y = s.world.seat(g, c); let p = v3(c.x, y, c.z); wide::figure(g, 160, s.tales.step[K] as u32, &M::trans(p).ry(heed(s, p).0), sqrt(d), if d > 625. { None } else { Some((p + v3(0., 0.05, 0.), 0.55, 0.9)) }, &mut |g| ollo(s, g, p, d, night)); }
    let step = s.tales.step[K]; let got = s.tales.got[K];
    // The raft: five logs and two slats, with a stake to tie it to at either end.
    let r = raft(s); let d = flat(g, r); if d < 2500. && g.sees(v3(r.x, WATER, r.z), 1.3) {
        let m = M::trans(v3(r.x, WATER + 0.05 + bob(t), r.z)).ry(atan2(MOOR[1].x - MOOR[0].x, MOOR[1].z - MOOR[0].z)).rz(0.02 * sin(t * 1.3)); let near = d < 400.; let wood = rgb(0xa27c52);
        show(g, 161, near as u32 + dusk(1), 60, &m, &mut |g| if near {
            for i in 0..5 { let x = (i as f32 - 2.) * 0.27; prism(g, &m.at(v3(x, 0., -0.85 - 0.06 * (i & 1) as f32)).rx(PI * 0.5), 0.14, 0.13, 1.75, 5, wood * (0.86 + 0.09 * (i * 2 % 3) as f32), 0., crate::tex::STONE); }
            for z in [-0.55f32, 0.55] { cone(g, &square(&m.at(v3(0., 0.1, z)), 0.68, 0.07), 1., 1., 0.05, 4, rgb(0x7a5a3c), 0.); }
        } else { cone(g, &square(&m.at(v3(0., -0.08, 0.)), 0.68, 0.88), 1., 1., 0.2, 4, wood, 0.); });
    }
    for (k, V3 { x, z, .. }) in [go(GLASS, 36.5, 0., 5.9), go(GLASS, 45.7, 0., 5.4)].into_iter().enumerate() { let p = v3(x, s.world.floor(x, z).max(WATER - 0.4) - 0.1, z); if flat(g, p) < 900. && g.sees(p, 0.9) { let m = M::trans(p).rz(0.07 - 0.14 * k as f32); show(g, 162 + k as u32, dusk(2 + k), 90, &m, &mut |g| prism(g, &m, 0.08, 0.06, 1.0, 5, rgb(0x7d6248), 0., crate::tex::STONE)); } }
    // The post with its arm, bare hooks and all.
    let p = v3(POST.x, s.world.floor(POST.x, POST.z), POST.z); let d = flat(g, p); if d < 3000. && g.sees(p + v3(0., 1., 0.), 1.2) {
        let near = d < 500.; let wood = rgb(0x7d6248); show(g, 164, near as u32 + dusk(4), 90, &M::trans(p), &mut |g| { prism(g, &M::trans(p - v3(0., 0.15, 0.)), 0.1, 0.07, 2.1, if near { 6 } else { 4 }, wood, 0., crate::tex::STONE); prism(g, &M::trans(p + v3(0., 1.83, -0.8)).rx(PI * 0.5), 0.05, 0.05, 1.6, 4, wood * 1.15, 0., crate::tex::STONE); });
        for k in 0..3 { let q = hook(&s.world, k); if near { let (a, b) = (q + v3(0., 0.4, 0.), q + v3(0., 0.55, 0.)); let ink = |g: &Gfx, p: V3| { let c = g.shade(p, v3(-1., 0., 0.), rgb(0x54422f)); g.project(p, c) }; let (a, b, e) = (ink(g, a), ink(g, b - v3(0., 0., 0.025)), ink(g, b + v3(0., 0., 0.025))); g.tri::<OPAQUE>(a, b, e, false); }
            if got >> (k + 4) & 1 == 1 { lamp(g, q, k, 1., night, t, false); } }
    }
    if flat(g, REGIONS[K].at) > 45. * 45. { return; }
    if step < READY {
        for k in 0..3 { if got >> k & 1 == 0 { let p = adrift(s, k); lamp(g, on(p, k), k, 0., night, t, true); } }
        for i in 0..tail(s) { let k = who(s, i); lamp(g, on(duck(s, i), k), k, 1., night, t, true); }
    } else {
        // Ollo has set more of them afloat round the isle, all but where the raft comes in.
        for i in 0..8 { let a = 3.55 + i as f32 * (TAU - 1.2) / 7.; let p = v3(ISLE.x + 5.3 * cos(a), 0., ISLE.z + 5.3 * sin(a)); lamp(g, on(p, i), i, 0.35 + 0.65 * night, night, t, true); }
    }
}
/// Ollo's body from the neck to the tip of his tail, and his head from the nape to the snout.
static NEWT: [[f32; 5]; 11] = [[0., 0.82, 0.05, 0.10, 0.10], [0., 0.71, 0.03, 0.135, 0.12], [0., 0.56, 0.04, 0.166, 0.152], [0., 0.40, 0.045, 0.186, 0.175], [0., 0.26, 0.0, 0.176, 0.18], [0., 0.155, -0.14, 0.13, 0.15], [-0.01, 0.105, -0.32, 0.08, 0.105], [-0.05, 0.10, -0.47, 0.052, 0.10], [-0.15, 0.145, -0.59, 0.036, 0.10], [-0.26, 0.25, -0.65, 0.024, 0.085], [-0.34, 0.39, -0.66, 0.004, 0.01]];
static NEWT_HEAD: [[f32; 5]; 8] = [[0., 0.0, -0.2, 0.03, 0.03], [0., 0.0, -0.165, 0.12, 0.085], [0., 0.01, -0.07, 0.20, 0.125], [0., 0.01, 0.04, 0.24, 0.14], [0., 0.0, 0.14, 0.23, 0.122], [0., -0.015, 0.23, 0.175, 0.09], [0., -0.025, 0.29, 0.10, 0.055], [0., -0.03, 0.31, 0.02, 0.015]];
/// Which way Ollo turns, and how much he heeds the pet.
fn heed(s: &Game, p: V3) -> (f32, f32) { let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(8., 5., to.len()); (1.45 + wrap_angle(atan2(to.x, to.z) - 1.45) * near, near) }
/// Ollo: a slim old lake newt, green as a pond, who stands up straight on bent legs, his crest running down into a coral-tipped tail; with a hat of woven
/// reeds, and an oar taller than himself.
pub(super) fn ollo(s: &Game, g: &mut Gfx, p: V3, d: f32, night: f32) {
    g.who();
    use super::thistle::{dab, frill, grin, gaze, limb, on, spine, toes}; use crate::sculpt;
    let t = s.t; let (yaw, near) = heed(s, p); let step = s.tales.step[K];
    let glad = if step >= READY { abs(sin(t * 4.)) * 0.08 * near } else { 0. }; let breath = 0.02 * sin(t * 2.1); let m = M::trans(p + v3(0., glad, 0.)).ry(yaw);
    let (back, belly, reed, coral) = (rgb(0x597a58), rgb(0xd6a670), rgb(0xb89a5c), rgb(0xc4705a)); let lit = 0.06 * night;
    if d > 625. {
        ell(g, &m.at(v3(0., 0.34, 0.)), v3(0.24, 0.36, 0.24), back, 5, 3, lit); ell(g, &m.at(v3(0., 0.84, 0.08)), v3(0.25, 0.15, 0.25), back * 1.1, 5, 3, lit); cone(g, &m.at(v3(0., 0.94, 0.)), 0.34, 0.03, 0.24, 5, reed, lit); g.who_end(); return;
    }
    if !wide::filming(g) { shadow(g, p + v3(0., 0.05, 0.), 0.55, 0.9); } let (_, lod) = sculpt::detail(g, &m);
    // Neck, belly and tail in one curve; the tail sways, and its end is coral.
    let mut r = NEWT; r[3][3] += breath * 0.6; r[3][4] += breath * 0.6; for i in 6..11 { let k = (i - 5) as f32; r[i][0] += 0.014 * k * sin(t * 1.3 - 0.4 * k); }
    let ridge = spine(g, &m, sculpt::SOFT, 10, 2, lod, &r, &|i| if i > 8 { (coral, coral) } else if i > 7 { (back.lerp(coral, 0.55), coral) } else if i > 5 { (back, back.lerp(belly, 0.4)) } else { (back, belly) });
    let h = m.at(v3(0., 0.885 + breath * 0.5, 0.06)).rz(0.06 * sin(t * 0.9)).rx(0.03 + 0.03 * sin(t * 0.7));
    // The crest, a low ragged frill from the nape to the tail.
    if lod < 2 { static HIGH: [f32; 10] = [0.0, 0.035, 0.05, 0.04, 0.06, 0.045, 0.055, 0.04, 0.03, 0.0]; frill(g, &m, &ridge, &r, &HIGH, lod + 1, back, back.lerp(coral, 0.8)); }
    // Legs bent like a newt's, toes turned out.
    if lod < 3 { for x in [-1.0f32, 1.0] {
        limb(g, &m, lod, [v3(0.09 * x, 0.26, 0.0), v3(0.21 * x, 0.205, 0.115), v3(0.168 * x, 0.055, 0.05), v3(0.215 * x, 0.022, 0.21)], [0.105, 0.074, 0.044, 0.046], back, back * 0.8);
        if lod == 0 { toes(g, &m, v3(0.203 * x, 0.024, 0.18), v3(0.02 * x, -0.004, 0.07), v3(0.036, 0., -0.012 * x), 0.02, back * 0.8); }
    } }
    // A broad gentle head: eyes on its slopes, a long mild smile.
    spine(g, &h, sculpt::SOFT, 10, 3, lod, &NEWT_HEAD, &|i| (back * 1.08, if i > 1 { belly } else { back }));
    let (z, a) = (0.135, 0.93); sculpt::eyes(g, &h, &sculpt::Eyes { at: on(&NEWT_HEAD, z, a), n: gaze(g, &h, &NEWT_HEAD, z, a, 0.5), r: (0.042, 0.044), white: v3(0., 0., 0.), iris: rgb(0x76582e), pupil: 0.74, lid: back, open: sculpt::blink(t, 1.) * if lod > 0 { 0.92 } else { 0.76 }, slant: 0.22 });
    if lod < 2 { grin(g, &h, &NEWT_HEAD, [(0.13, 1.72), (0.22, 1.9), (0.298, 1.9)], 0.008, back * if lod > 0 { 0.7 } else { 0.42 }); }
    if lod == 0 {
        for x in [-1.0f32, 1.0] { dab(g, &h, on(&NEWT_HEAD, 0.292, 0.6 * x), v3(0.3 * x, 0.5, 1.), 0.011, back * 0.5); }
    }
    // Freckles down his back and flanks.
    if lod < 2 { static FRECKLE: [(f32, f32, f32, f32); 9] = [(0.62, 0.153, 1.9, 0.02), (0.50, 0.185, 2.25, 0.026), (0.38, 0.2, 1.75, 0.022), (0.30, 0.19, 2.3, 0.024), (0.44, 0.196, 2.8, 0.02), (0.57, 0.165, 2.7, 0.022), (0.34, 0.195, 1.35, 0.016), (0.53, 0.176, 1.4, 0.016), (0.68, 0.14, 2.35, 0.018)];
        for (i, &(y, q, a, w)) in FRECKLE.iter().enumerate() { if lod > 0 && i > 3 { break; } for x in [-1.0f32, 1.0] { let (s, c) = (sin(a + 0.1 * x) * x, cos(a + 0.1 * x)); dab(g, &m, v3(q * s, y + 0.015 * x, 0.035 + q * 0.92 * c), v3(s, 0., c), w, back * 0.62); } } }
    // The hat: rings of reed, pushed back from his eyes.
    let c = h.at(v3(0., 0.105, -0.05)).rx(-0.24).rz(0.05); sculpt::skin(g, &c, sculpt::SOFT, 12, 2, lod, &[[0.0, 0., 0.315, 0.315], [0.035, 0., 0.235, 0.235], [0.075, 0., 0.165, 0.165], [0.145, 0., 0.105, 0.105], [0.205, 0., 0.05, 0.05], [0.225, 0., 0.008, 0.008]], &|i| if i & 1 == 0 { (reed * 0.82, reed * 0.82) } else { (reed, reed) });
    // One hand on the oar, the other up to wave to a friend.
    let w = near * if step == ASKED { 0.15 } else { 1. }; let q = 0.06 * sin(t * 7.) * w; let sh = v3(-0.085, 0.665, 0.04);
    let (e, f) = (v3(-0.215, 0.545, 0.05).lerp(v3(-0.25, 0.60, 0.10), w), v3(-0.20, 0.42, 0.13).lerp(v3(-0.335 - q, 0.765, 0.14), w)); let k = (f - e).norm(); limb(g, &m, lod, [sh, e, f, f + k * 0.075], [0.06, 0.044, 0.032, 0.038], back, belly * 0.95); if lod == 0 { toes(g, &m, f + k * 0.055, k * 0.055, v3(0.028, 0.008, 0.), 0.013, belly * 0.95); }
    let o = m.at(v3(0.40, 0., 0.17)).rz(-0.04); let grip = v3(0.418, 0.50, 0.17); limb(g, &m, lod, [v3(0.085, 0.665, 0.04), v3(0.235, 0.535, 0.045), v3(0.375, 0.49, 0.155), grip + v3(0.035, 0.012, 0.015)], [0.06, 0.044, 0.032, 0.042], back, belly * 0.95);
    let wood = rgb(0x8a6a48); sculpt::skin(g, &o, sculpt::SOFT, 6, 3, lod, &[[0.0, 0., 0.01, 0.01], [0.01, 0., 0.021, 0.021], [1.02, 0., 0.021, 0.021], [1.10, 0., 0.05, 0.019], [1.20, 0., 0.088, 0.016], [1.40, 0., 0.082, 0.013], [1.50, 0., 0.01, 0.006]], &|i| if i > 3 { (wood * 1.18, wood * 1.18) } else { (wood, wood) });
    if step == NEW || step == READY { g.glow(p + v3(0., 1.75 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
    g.who_end();
}
fn mark(s: &Game, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let (x, y) = at(OLLO.x, OLLO.z); let ink = rgb(0x241c40); if all { g.rect(x - 1, y - 1, 3, 3, ink); g.rect(x, y, 1, 1, rgb(0xf0b27c)); return; } if !(2..134).contains(&x) || !(4..132).contains(&y) { return; }
    g.rect(x - 2, y - 2, 5, 5, ink); g.rect(x - 1, y - 1, 3, 3, rgb(0x7fa6bc)); g.rect(x - 2, y - 3, 5, 1, rgb(0xd2b268));
    if s.tales.step[K] == ASKED { for k in 0..3 { if s.tales.got[K] >> k & 1 == 0 { let p = adrift(s, k); let (x, y) = at(p.x, p.z); if (2..134).contains(&x) && (2..132).contains(&y) { g.rect(x - 1, y - 1, 3, 3, ink); g.rect(x, y - 1, 1, 3, PAPER[k]); } } } }
}

/// Plays the whole story the way a child would and says whether it can be finished: once on ice, once in water.
pub fn try_it(g: &mut Game) -> bool {
    for season in [3u8, 0] {
        g.setup_tale(K, 33.5, 5.); g.world.set_season(season, g.pos); g.rest(6.);
        if !g.walk_to(OLLO, 1.6, 20.) { return false; } g.press_e(); if g.tale(K) != ASKED { return false; }
        // To each lamp, wherever it has drifted by now: on ice straight over the isle, in water round it with the others in tow.
        for _ in 0..300 { if season == 0 && g.tales.got[K] == 3 && g.pos.z < 12. && !g.walk_to(go(GLASS, 45., 0., 13.5), 1., 20.) { return false; } let Some(p) = next(g) else { break }; g.walk_to(p, 0.3, 0.4); } if g.tales.got[K] & 7 != 7 { return false; }
        // Round the north side of the isle, with the three of them behind, and ashore.
        for (x, z) in [(50., 13.5), (44.5, 9.)] { if !g.walk_to(go(GLASS, x, 0., z), 1.2, 30.) { return false; } } if !g.walk_to(LAND[1], 0.8, 20.) { return false; } g.rest(3.); if g.tale(K) != READY { return false; }
        // The raft comes over by itself, and takes the pet to Ollo.
        g.rest(CROSS); if !g.walk_to(LAND[1], 1., 8.) { return false; } g.press_e(); g.rest(CROSS + 2.); if !g.by(LAND[0], 2.2) { return false; }
        if !g.walk_to(OLLO, 1.6, 20.) { return false; } g.press_e(); if g.tale(K) != DONE { return false; }
        // Out again, jumping off half-way; ashore by swimming, and the raft is there again.
        if !g.walk_to(LAND[0], 1., 20.) { return false; } g.rest(CROSS); g.press_e(); g.rest(CROSS * 0.5); if isle(g.pos.x, g.pos.z) > 0. || !g.by(raft(g), 1.) { return false; }
        g.update(1. / 30., &Input { jump: true, ..Default::default() }); g.rest(2.); if g.tales.n[K] & ABOARD > 0 || !g.walk_to(LAND[0], 1., 20.) { return false; }
        g.rest(CROSS * 2.); g.press_e(); g.rest(CROSS + 2.); if !g.by(LAND[1], 2.2) { return false; }
    }
    g.tale(K) == DONE
}
