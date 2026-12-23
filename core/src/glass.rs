//! Glassmere: Ollo the ferry newt has lost three paper lamps to a gust. The pet swims to each one, it lights up and paddles along behind
//! like a duckling, and at the landing on the isle all three are hung up. From then on the raft sails, and lamps ring the isle at night.
use super::*; use super::tales::*;
const K: usize = GLASS;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, draw, update, hint, act, mark, goal, ..NOTHING };

/// Ollo; the post on the isle where the lamps hang; and for each end of the ferry where one steps ashore and where the raft lies.
const OLLO: V3 = v3(34.2, 0., 9.4); const POST: V3 = v3(47.7, 0., 5.0);
const LAND: [V3; 2] = [v3(35.7, 0., 6.9), v3(46.8, 0., 6.3)]; const MOOR: [V3; 2] = [v3(37.4, 0., 7.0), v3(45.0, 0., 6.4)];
/// The middle of each lamp's slow round on the water, and its paper.
const DRIFT: [(f32, f32); 3] = [(43.4, 0.8), (41.6, 12.6), (56.4, 12.6)]; const PAPER: [V3; 3] = [rgb(0xf09a5c), rgb(0x8cc886), rgb(0xd288bc)];
/// Metres of string between two lamps that follow; seconds for a crossing; how high the raft's deck is.
const STRING: f32 = 0.85; const CROSS: f32 = 5.5; const DECK: f32 = WATER + 0.19;

// What the shared state means here. `got`: bits 0 to 2, lamps alight; bits 4 to 6, lamps hung up.
// Until all are hung: `at` is the first lamp behind the pet (its y is the string to the second), `t` and `u` are the directions from the first to
// the second and on to the third, and `n` says which lamp is where, two bits each. Later: `t` is where the raft is, from 0 at the shore to 1 at
// the isle, and `n` has where it is bound (bit 0), whether the pet is aboard (bit 1), and above that what Ollo says next.
const ABOARD: u8 = 2;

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
    let (x, z) = DRIFT[k]; let a = g.t * 0.1 + k as f32 * 2.; let p = v3(x + 1.5 * cos(a), 0., z + 1.3 * sin(a));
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
        NEW => g.tale_ask(K, if ice { "My 3 lamps slid off on the ice! Help?" } else { "Wind took my 3 lamps! Swim to them?" }),
        ASKED => g.tell(if next(g).is_none() { "Lead them to the post on the isle!" } else { "Touch a lamp and it will follow you" }),
        READY => g.tale_end(K, "So pretty! Ride my raft when you like"),
        _ => { let n = g.tales.n[K]; g.tales.n[K] = n & 3 | (n >> 2).wrapping_add(1) % 3 << 2; g.tell(["Even the fish come to see the lamps", "Cross at night. That is the best time!", "I wove my hat from lake reeds"][(n >> 2) as usize % 3]); }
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
    if d < 100. {
        // A folded bud of paper on a round leaf, with a flame-coloured rim.
        if leaf { ell(g, &m.at(v3(0., 0.02, 0.)), v3(0.31, 0.05, 0.31), rgb(0x5f7d48), 7, 3, 0.); }
        cone(g, &m.at(v3(0., 0.04, 0.)), 0.12, 0.23, 0.17, 6, c * 0.92, shine); cone(g, &m.at(v3(0., 0.21, 0.)), 0.23, 0.09, 0.2, 6, c, shine); ell(g, &m.at(v3(0., 0.42, 0.)), v3(0.07, 0.05, 0.07), rgb(0x8a5a3c).lerp(rgb(0xfff0b8), on * 0.8), 5, 3, on * 0.7);
    } else { ell(g, &m.at(v3(0., 0.2, 0.)), v3(0.22, 0.22, 0.22), c, 5, 3, shine); }
    if on > 0. { g.glow(q, 0.62 + 0.45 * night, rgb(0xffa850) * (on * (0.16 + 0.24 * night + 0.03 * sin(t * 5. + k as f32 * 2.)))); }
}
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let t = s.t; let flat = |g: &Gfx, p: V3| { let (x, z) = (p.x - g.eye.x, p.z - g.eye.z); x * x + z * z }; let on = |p: V3, k: usize| v3(p.x, WATER + 0.02 + 0.025 * sin(t * 1.9 + k as f32 * 2.), p.z);
    let c = v3(OLLO.x, s.world.floor(OLLO.x, OLLO.z), OLLO.z); let d = flat(g, c);
    if d < 3600. && g.sees(c + v3(0., 0.7, 0.), 1.2) { let y = s.world.seat(g, c); ollo(s, g, v3(c.x, y, c.z), d, night); }
    let step = s.tales.step[K]; let got = s.tales.got[K];
    // The raft: five logs and two slats, with a stake to tie it to at either end.
    let r = raft(s); let d = flat(g, r); if d < 2500. && g.sees(v3(r.x, WATER, r.z), 1.3) {
        let m = M::trans(v3(r.x, WATER + 0.05 + bob(t), r.z)).ry(atan2(MOOR[1].x - MOOR[0].x, MOOR[1].z - MOOR[0].z)).rz(0.02 * sin(t * 1.3)); let near = d < 400.; let wood = rgb(0xa27c52);
        if near {
            for i in 0..5 { let x = (i as f32 - 2.) * 0.27; prism(g, &m.at(v3(x, 0., -0.85 - 0.06 * (i & 1) as f32)).rx(PI * 0.5), 0.14, 0.13, 1.75, 5, wood * (0.86 + 0.09 * (i * 2 % 3) as f32), 0., crate::tex::STONE); }
            for z in [-0.55f32, 0.55] { cone(g, &square(&m.at(v3(0., 0.1, z)), 0.68, 0.07), 1., 1., 0.05, 4, rgb(0x7a5a3c), 0.); }
        } else { cone(g, &square(&m.at(v3(0., -0.08, 0.)), 0.68, 0.88), 1., 1., 0.2, 4, wood, 0.); }
    }
    for (k, (x, z)) in [(36.5, 5.9), (45.7, 5.4)].into_iter().enumerate() { let p = v3(x, s.world.floor(x, z).max(WATER - 0.4) - 0.1, z); if flat(g, p) < 900. && g.sees(p, 0.9) { prism(g, &M::trans(p).rz(0.07 - 0.14 * k as f32), 0.08, 0.06, 1.0, 5, rgb(0x7d6248), 0., crate::tex::STONE); } }
    // The post with its arm, bare hooks and all.
    let p = v3(POST.x, s.world.floor(POST.x, POST.z), POST.z); let d = flat(g, p); if d < 3000. && g.sees(p + v3(0., 1., 0.), 1.2) {
        let near = d < 500.; let wood = rgb(0x7d6248); prism(g, &M::trans(p - v3(0., 0.15, 0.)), 0.1, 0.07, 2.1, if near { 6 } else { 4 }, wood, 0., crate::tex::STONE); prism(g, &M::trans(p + v3(0., 1.83, -0.8)).rx(PI * 0.5), 0.05, 0.05, 1.6, 4, wood * 1.15, 0., crate::tex::STONE);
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
/// Ollo: a plump newt, green as a pond, with a flat head, a long finned tail, a hat of woven reeds, and an oar taller than himself.
pub(super) fn ollo(s: &Game, g: &mut Gfx, p: V3, d: f32, night: f32) {
    let t = s.t; let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(8., 5., to.len()); let out = 1.45; let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near; let step = s.tales.step[K];
    let glad = if step >= READY { abs(sin(t * 4.)) * 0.08 * near } else { 0. }; let breath = 0.02 * sin(t * 2.1); let m = M::trans(p + v3(0., glad, 0.)).ry(yaw);
    let (back, belly, reed) = (rgb(0x5f9a78), rgb(0xf4cf9a), rgb(0xd8b45e)); let lit = 0.06 * night;
    if d > 625. {
        ell(g, &m.at(v3(0., 0.34, 0.)), v3(0.34, 0.36, 0.34), back, 5, 3, lit); ell(g, &m.at(v3(0., 0.76, 0.08)), v3(0.4, 0.19, 0.3), back * 1.1, 5, 3, lit); cone(g, &m.at(v3(0., 0.88, 0.)), 0.4, 0.05, 0.26, 5, reed, lit); return;
    }
    shadow(g, p + v3(0., 0.05, 0.), 0.55, 0.9);
    ell(g, &m.at(v3(0., 0.35, 0.)), v3(0.33 + breath, 0.38, 0.32 + breath), back, 8, 5, lit); ell(g, &m.at(v3(0., 0.34, 0.15)), v3(0.23 + breath, 0.3, 0.24 + breath), belly, 6, 3, lit);
    // The tail sweeps round to one side and up, ever thinner, with a coral fin at the end.
    for i in 0..4 { let k = i as f32; let a = 2.9 - 0.07 * k * k + 0.1 * sin(t * 1.3 - k); let r = 0.28 + 0.13 * k; let q = m.at(v3(-r * sin(a), 0.15 + 0.03 * k * k, r * cos(a))); if i < 3 { ell(g, &q, v3(0.19, 0.15, 0.19) * (1. - 0.17 * k), back * (0.94 + 0.06 * k), 5, 3, lit); } else { ell(g, &q.at(v3(0., 0.02, 0.)).rz(0.7), v3(0.1, 0.2, 0.09), back.lerp(rgb(0xdf8560), 0.75), 4, 3, lit); } }
    for x in [-1.0f32, 1.0] { ell(g, &m.at(v3(0.2 * x, 0.05, 0.2)).ry(0.5 * x), v3(0.1, 0.05, 0.17), back * 0.85, 4, 3, lit); }
    // A long flat head with a blunt snout, two dark eyes far apart, and rosy cheeks.
    let h = m.at(v3(0., 0.8 + breath, 0.06)).rz(0.07 * sin(t * 0.9)); ell(g, &h, v3(0.33, 0.21, 0.31), back * 1.1, 8, 5, lit); ell(g, &h.at(v3(0., -0.05, 0.22)), v3(0.25, 0.115, 0.2), belly, 7, 3, lit);
    for x in [-0.045f32, 0.045] { if d < 60. { g.dot(h.at(v3(x, 0.02, 0.415)).t, 1, back * 0.6); } }
    let shut = t * 0.31 - floor(t * 0.31) < 0.04;
    for x in [-1.0f32, 1.0] {
        let e = h.at(v3(0.215 * x, 0.075, 0.215)); ell(g, &e, v3(0.06, if shut { 0.012 } else { 0.078 }, 0.05), rgb(0x231a2e), 5, 3, 0.); if !shut && d < 200. { g.dot(e.pt(v3(0.018, 0.03, 0.055)), 1, rgb(0xfffaf0)); }
        ell(g, &h.at(v3(0.25 * x, -0.045, 0.22)), v3(0.05, 0.035, 0.05), rgb(0xe88e78), 4, 3, lit);
    }
    cone(g, &h.at(v3(0., 0.15, -0.05)), 0.38, 0.17, 0.1, 6, reed, lit); cone(g, &h.at(v3(0., 0.245, -0.05)), 0.18, 0.05, 0.17, 5, reed * 0.88, lit);
    // One small hand on the oar, the other up to wave to a friend.
    let wave = near * (1.6 + 0.35 * sin(t * 7.)) * if step == ASKED { 0.2 } else { 1. }; let l = m.at(v3(-0.27, 0.5, 0.1)).rz(-0.6 - wave); ell(g, &l.at(v3(0., -0.13, 0.)), v3(0.045, 0.16, 0.05), back * 1.05, 4, 3, lit); ell(g, &l.at(v3(0., -0.3, 0.)), v3(0.065, 0.055, 0.05), belly, 4, 3, lit);
    let r = m.at(v3(0.27, 0.5, 0.1)).rz(1.1); ell(g, &r.at(v3(0., -0.12, 0.03)), v3(0.045, 0.16, 0.05), back * 1.05, 4, 3, lit);
    let o = m.at(v3(0.5, 0., 0.16)).rz(-0.05); ell(g, &o.at(v3(-0.02, 0.44, 0.)), v3(0.06, 0.06, 0.06), belly, 4, 3, lit); cone(g, &o, 0.03, 0.03, 1.1, 3, rgb(0x9a7448), lit); ell(g, &o.at(v3(0., 1.26, 0.)), v3(0.1, 0.26, 0.03), rgb(0xb98a56), 5, 3, lit);
    if step == NEW || step == READY { g.glow(p + v3(0., 1.75 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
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
        for _ in 0..300 { if season == 0 && g.tales.got[K] == 3 && g.pos.z < 12. && !g.walk_to(v3(45., 0., 13.5), 1., 20.) { return false; } let Some(p) = next(g) else { break }; g.walk_to(p, 0.3, 0.4); } if g.tales.got[K] & 7 != 7 { return false; }
        // Round the north side of the isle, with the three of them behind, and ashore.
        for (x, z) in [(50., 13.5), (44.5, 9.)] { if !g.walk_to(v3(x, 0., z), 1.2, 30.) { return false; } } if !g.walk_to(LAND[1], 0.8, 20.) { return false; } g.rest(3.); if g.tale(K) != READY { return false; }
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
