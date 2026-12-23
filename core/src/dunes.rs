//! Amber Dunes: the Sunsteps. Oona Slow, whose shell is a worn sundial, has lost the time. Hop the eight stones from the lowest to the
//! highest; each sings a higher note and lights up. Fall off, and only the last one goes dark, while a warm wind at the foot of the one
//! before lifts the pet back up. On the last stone the golden ball opens its rays, and the great shadow on the sand moves on to the golden
//! hour. From then on the golden stone turns day to evening and evening to morning, a warm wind lifts anyone up to it, and the stones sing.
//! How `Tales` is used here: `n` stones lit; `got` bit 0 fallen, bit 1 carried by the wind, bits 4 to 7 one more than the stone underfoot;
//! `t` seconds on the sand, or carried; `u` how much of a day is still to pass; `at` seconds of flash of a stone (x), which way Oona
//! looks (y), seconds left of the awakening (z).
use super::*; use super::tales::*;
const K: usize = DUNES;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, stand, draw, update, hint, act, mark, goal, ..NOTHING };
const UP: V3 = v3(0., 1., 0.);
/// Oona rests in the middle of the ring, like the pin of a sundial.
const OONA: V3 = REGIONS[K].at;
/// A low slab beside the first stone, to step up from.
const SLAB: V3 = v3(7.75, 0., -42.4); const LOW: f32 = 0.42;
const LAST: usize = 7; const FALLEN: u8 = 1; const CARRIED: u8 = 2;
/// How thick the flat top of a stone is, and how long the ball takes to wake.
const CAP: f32 = 0.16; const WAKE: f32 = 4.5;
/// The golden hour, evening and morning. From `LATE` on, evening is so near that the golden stone turns to morning instead.
const GOLDEN: f32 = 0.475; const EVENING: f32 = 0.58; const LATE: f32 = 0.54; const MORNING: f32 = 1.06;

// ---- the stones: place and height as in `wide.rs` ----
fn step(k: usize) -> (V3, f32) { let a = 1.9 + k as f32 * 0.68; (v3(OONA.x + 5.6 * cos(a), 0., OONA.z + 5.6 * sin(a)), 1.0 + 0.62 * k as f32) }
fn wide(k: usize) -> f32 { if k == LAST { 1.35 } else { 1. } }
fn top(w: &World, k: usize) -> f32 { let (c, h) = step(k); w.floor(c.x, c.z) + h + CAP }
fn on(p: V3, w: &World) -> V3 { v3(p.x, w.floor(p.x, p.z), p.z) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// The stone whose top is above or below this point.
fn at_stone(p: V3) -> Option<usize> { let d = flat(p, OONA); if !(4.2..7.).contains(&d) { return None; } (0..=LAST).find(|k| flat(p, step(*k).0) < wide(*k)) }
/// The stone the pet stands on.
fn under(g: &Game) -> Option<usize> { if !g.grounded { return None; } at_stone(g.pos).filter(|k| abs(g.pos.y - top(&g.world, *k)) < 0.12) }
fn flag(g: &Game, f: u8) -> bool { g.tales.got[K] & f != 0 }
fn pitch(k: usize) -> f32 { SCALE[k % 5] * if k > 4 { 2. } else { 1. } }
/// The stone at whose foot the warm wind rises, if it does.
fn wind(g: &Game) -> Option<usize> { match g.tale(K) { ASKED if flag(g, FALLEN) => Some((g.tales.n[K] as usize).max(1) - 1), READY | DONE => Some(LAST), _ => None } }
/// Where to jump into the wind: on the side of the middle.
fn foot(k: usize) -> V3 { let c = step(k).0; c + (OONA - c).norm() * 1.6 }

fn collide(w: &World, p: &mut V3) {
    let mut push = |c: V3, r: f32, lo: f32, hi: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 { let y = p.y - w.floor(c.x, c.z); if y > lo && y < hi { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } } };
    push(OONA, 0.85, -9., 0.95); let (c, h) = step(LAST); push(c, 0.72, h - 0.1, h + 1.2);
}
fn stand(w: &World, p: V3) -> Option<f32> {
    if let Some(k) = at_stone(p) { let y = top(w, k); if p.y > y - 0.45 { return Some(y); } }
    if flat(p, SLAB) < 0.72 { let y = w.floor(SLAB.x, SLAB.z) + LOW; if p.y > y - 0.55 { return Some(y); } } None
}

// ---- the rules ----
fn update(g: &mut Game, dt: f32) {
    // Time flows on gently until the hand has got there.
    let u = g.tales.u[K]; if u != 0. {
        let s = (clamp(abs(u) * 1.4, 0.03, 0.3) * dt).min(abs(u)) * if u < 0. { -1. } else { 1. }; let to = g.day + s;
        if to < 0. { g.tales.u[K] = 0.; } else { let to = if to >= 1. { g.day.max(0.99999) } else { to }; g.tales.u[K] = if abs(u) <= abs(s) { 0. } else { u - (to - g.day) }; g.day = to; }
    }
    let far = flat(g.pos, OONA); if far > 24. { g.tales.got[K] &= !CARRIED; return; }
    let a = &mut g.tales.at[K]; a.x = (a.x - dt).max(0.); a.z = (a.z - dt).max(0.);
    let look = if far < 7. { atan2(g.pos.x - OONA.x, g.pos.z - OONA.z) } else { 0.15 }; a.y = wrap_angle(a.y + wrap_angle(look - a.y) * (dt * 1.3).min(1.));
    if a.z > 1. && g.rng.f() < dt * 26. { let (c, h) = step(LAST); let c = on(c, &g.world) + UP * (h + 0.72); let e = g.rng.f() * TAU; g.part(c, v3(2.2 * cos(e), 1.6, 2.2 * sin(e)), rgb(0xffe08a), 1.1, 2.); }
    if g.act != Act::Free { return; }
    breeze(g, dt);
    let was = g.tales.got[K] >> 4; let k = under(g); g.tales.got[K] = g.tales.got[K] & 15 | (k.map_or(0, |k| k as u8 + 1)) << 4;
    let n = g.tales.n[K] as usize; let under_way = g.tale(K) == ASKED;
    let Some(k) = k else {
        // A moment on the sand is nothing. After that the last stone goes dark, once, and never the very first.
        if under_way && !g.mount && !flag(g, FALLEN) && n > 0 && g.grounded { g.tales.t[K] += dt; if g.tales.t[K] > 1.2 {
            g.tales.t[K] = 0.; g.tales.got[K] |= FALLEN; g.tales.n[K] = (n - 1).max(1) as u8; g.tell("Whoops! Jump into the warm wind"); g.synth.play(Tone::Flute, 330., -160., 0.6, 0.2); } }
        // The stone to hop on next sparkles.
        if under_way && g.rng.f() < dt * 5. { sparkle(g, n.min(LAST)); } return;
    };
    if under_way && g.rng.f() < dt * 5. { sparkle(g, n.min(LAST)); }
    let fresh = was != k as u8 + 1; if fresh { g.synth.play(Tone::Chime, pitch(k), 0., 1.2, 0.3); g.synth.play(Tone::Flute, pitch(k) * 0.5, 0., 0.5, 0.1); }
    if !under_way { return; }
    if g.mount { if fresh { g.tell("Hop off Gale, this is for small feet"); } return; }
    g.tales.t[K] = 0.; if k + 1 >= n { g.tales.got[K] &= !FALLEN; }
    if k > n { if fresh { g.tell("Too soon! First the one that glows"); } return; } if k < n { return; }
    // The right one: it lights up.
    g.tales.n[K] = n as u8 + 1; g.tales.at[K].x = 1.; g.happy = 1.5; g.joy = (g.joy + 0.02).min(1.); let q = g.pos + UP * 0.2; g.burst(q, 14, rgb(0xffd46a), 1.7);
    if k < LAST { if k == 3 { g.tell("Half way! Listen how they sing"); } else if k == LAST - 1 { g.tell("Now the big jump to the gold one!"); } return; }
    g.tales.at[K].z = WAKE; g.tale_ready(K, "The sun ball wakes! Go tell Oona"); g.synth.play(Tone::Whale, 196., 60., 2.6, 0.25); for i in 0..3 { g.synth.play(Tone::Chime, SCALE[2 * i], 0., 1.4 + 0.4 * i as f32, 0.2); }
    // On to the golden hour. A dusk that has just begun rolls back a little; at night it is quicker to go on through the morning.
    let d = g.day; g.tales.u[K] = if d < 0.62 { GOLDEN - d } else { 1. + GOLDEN - d };
}
fn sparkle(g: &mut Game, k: usize) { let c = step(k).0; let (a, r) = (g.rng.f() * TAU, wide(k) * 0.8); let q = v3(c.x + r * cos(a), top(&g.world, k) + 0.1, c.z + r * sin(a)); g.part(q, v3(0., 1.1, 0.), rgb(0xffe49a), 1.1, 0.); }
/// The warm wind takes whoever jumps into it from the sand, carries the pet up beside the stone, and sets it down on top.
fn breeze(g: &mut Game, dt: f32) {
    let Some(k) = wind(g) else { g.tales.got[K] &= !CARRIED; return }; let c = step(k).0; let y = top(&g.world, k); let p = g.pos; let d = flat(p, c);
    if g.rng.f() < dt * 9. { let a = g.rng.f() * TAU; let q = on(v3(c.x + 1.3 * cos(a), 0., c.z + 1.3 * sin(a)), &g.world); g.part(q, v3(-0.8 * sin(a), 2.6, 0.8 * cos(a)), rgb(0xffe2a8), 1.3, 0.); }
    if g.mount { g.tales.got[K] &= !CARRIED; return; }
    if !flag(g, CARRIED) { if g.prev.jump && !g.grounded && d < 2.4 && p.y < (y - 0.3).min(g.world.floor(c.x, c.z) + 1.8) { g.tales.got[K] |= CARRIED; g.tales.t[K] = 0.; g.happy = 2.; g.synth.play(Tone::Whale, 220., 240., 1.3, 0.22); } else { return; } }
    g.tales.t[K] += dt; g.flaps = 0; g.wing_air = 1.; g.flap = g.flap.max(0.4); let rest = if k == LAST { 1.0 } else { 0.35 };
    if g.tales.t[K] > 5. || d < rest + 0.12 && p.y > y { g.tales.got[K] &= !CARRIED; g.tales.t[K] = 0.; g.vel = v3(0., g.vel.y.min(0.5), 0.); return; }
    // Up beside the stone first, then in over its rim.
    let high = p.y > y + 0.15; let want = if high { rest } else { wide(k) + 0.45 }; let o = v3(c.x - p.x, 0., c.z - p.z) * recip(d.max(0.05)); let s = clamp((d - want) * 4., -3., 3.); let f = (dt * 9.).min(1.); let rise = if p.y > y + 0.7 { 0. } else { 5. };
    g.grounded = false; g.vel.x += (o.x * s - g.vel.x) * f; g.vel.z += (o.z * s - g.vel.z) * f; g.vel.y += (rise - g.vel.y) * f;
}

fn hint(g: &Game) -> Option<&'static str> {
    if g.mount { return None; }
    if g.tale(K) == DONE && under(g) == Some(LAST) { return if g.tales.u[K] != 0. { None } else if g.day < LATE { Some("E: turn day to evening") } else { Some("E: turn night to morning") }; }
    if !g.by(OONA, 2.3) { return None; } Some(if g.tale(K) == READY { "E: tell Oona the time" } else { "E: talk to Oona Slow" })
}
fn act(g: &mut Game) {
    if g.tale(K) == DONE && under(g) == Some(LAST) {
        let eve = g.day < LATE; g.tales.u[K] = if eve { EVENING } else { MORNING } - g.day; g.tales.at[K].z = WAKE; g.happy = 2.; g.tell(if eve { "Round it goes! Good evening, dunes" } else { "Round it goes! Good morning, dunes" });
        for i in 0..4 { g.synth.play(Tone::Chime, pitch(if eve { 7 - 2 * i } else { 1 + 2 * i }), 0., 0.8 + 0.4 * i as f32, 0.16); } return;
    }
    g.face(OONA);
    match g.tale(K) {
        NEW => { g.tale_ask(K, "I lost the time! Wake the Sunsteps?"); g.happy = 0.5; }
        ASKED => g.tell(if flag(g, FALLEN) { "A warm wind blows. Jump right in!" } else if g.tales.n[K] == 0 { "Hop on the glowing stone, then up!" } else { "Slowly, slowly. The stones can wait" }),
        READY => { let q = on(OONA, &g.world) + UP * 1.; g.burst(q, 18, rgb(0xffd070), 2.); g.tale_end(K, "Golden hour! The gold stone is yours"); }
        _ => { let n = (g.rng.next() >> 9) as usize % 3; g.tell(["Jump by the gold stone: up you go!", "Tick... tock. I am never late now", "Hop a tune for me on the stones!"][n]) }
    }
}
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    Some(match g.tale(K) {
        NEW => (OONA, "Who rests among the tall stones?"), READY => (OONA, "Tell Oona what time it is"),
        _ => { let n = (g.tales.n[K] as usize).min(LAST); match wind(g) { Some(k) => (foot(k), "Jump into the warm wind"), None => (step(n).0, if n == 0 { "Hop on the glowing stone" } else if n == LAST { "Jump to the golden stone!" } else { "Hop to the next glowing stone" }) } }
    })
}
fn mark(g: &Game, f: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let mut pin = |c: V3, w: i32, h: i32, col: V3| { let (x, y) = at(c.x, c.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, ink); f.rect(x - w / 2, y - h / 2, w, h, col); } };
    if all { pin(OONA, 2, 2, rgb(0x9cc0a4)); return; }
    for k in 0..=LAST { pin(step(k).0, 2, 2, if lit(g, k) { rgb(0xffd860) } else { rgb(0x9a7a54) }); }
    pin(OONA, 5, 4, rgb(0xd8bc8c)); let (x, y) = at(OONA.x, OONA.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x, y - 2, 1, 3, rgb(0x5a4636)); f.rect(x + 3, y - 1, 2, 2, rgb(0x86a890)); }
}

// ---- drawing ----
fn lit(g: &Game, k: usize) -> bool { g.tale(K) >= READY || k < g.tales.n[K] as usize }
/// Where the great shadow points: to the golden stone at the golden hour, once round the ring in a day. Until the story is told it only wavers.
fn hand(g: &Game) -> f32 { let lost = 1.1 + 0.3 * sin(g.t * 0.7) + 0.12 * sin(g.t * 1.9); if g.tale(K) < READY { return lost; } let to = 1.9 + 0.68 * LAST as f32 + (g.day - GOLDEN) * TAU; lost + wrap_angle(to - lost) * if g.tale(K) == READY { smooth(WAKE, WAKE - 1.5, g.tales.at[K].z) } else { 1. } }
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let (w, t, a) = (&s.world, s.t, s.tales.at[K]); let d = flat(OONA, g.eye); if d > 60. { return; }
    let near = d < 30.;
    if near && g.sees(on(OONA, w), 5.) {
        let e = hand(s); let (dx, dz) = (cos(e), sin(e)); let dark = v3(lerp(105., 60., night), 0., 0.);
        let pt = |g: &Gfx, r: f32, o: f32| { let p = v3(OONA.x + dx * r - dz * o, 0., OONA.z + dz * r + dx * o); let p = on(p, w); let y = w.seat(g, p); g.project(v3(p.x, y + 0.05, p.z), dark) };
        for i in 0..3 { let (r0, r1) = (0.5 + 1.35 * i as f32, 1.85 + 1.35 * i as f32); let (o0, o1) = (0.3 - 0.1 * i as f32, 0.2 - 0.1 * i as f32); let (p, q, m, n) = (pt(g, r0, o0), pt(g, r0, -o0), pt(g, r1, o1), pt(g, r1, -o1)); g.tri::<DARK>(p, q, n, false); if i < 2 { g.tri::<DARK>(p, n, m, false); } }
    }
    if near && g.sees(SLAB, 0.9) { let c = on(SLAB, w); prism(g, &M::trans(v3(c.x, w.seat(g, c) - 0.2, c.z)).ry(0.4), 0.8, 0.72, LOW + 0.2, 6, rgb(0xb98c58), 0., crate::tex::STONE); }
    let next = if s.tale(K) == ASKED { s.tales.n[K] as usize } else { 99 }; let pulse = 0.5 + 0.5 * sin(t * 4.);
    for k in 0..=LAST {
        let (p, h) = step(k); let y = w.seat(g, on(p, w)); if !g.sees(v3(p.x, y + h, p.z), wide(k) + 0.3) { continue; }
        // The same lean as the stone below.
        let m = M::trans(v3(p.x, y - 0.3, p.z)).ry(-1.9 - k as f32 * 0.68).rz(0.05 * sin(k as f32 * 2.3)).at(UP * (h + 0.3)); let flash = if s.tales.n[K] as usize == k + 1 { a.x } else { 0. }; let on = lit(s, k);
        let (c, glow) = if k == next { (rgb(0xe6b868), 0.15 + 0.4 * pulse) } else if on { (rgb(0xeaa848), 0.15 + 0.3 * night + 0.4 * flash) } else { (rgb(0xcda06a), 0.) }; let r = wide(k);
        cone(g, &m.at(UP * -0.16), 0.5, r, CAP + 0.14, if near { 8 } else { 5 }, c * 0.8, glow * 0.6); if !near { continue; }
        prism(g, &m.at(UP * (CAP - 0.02)), r * 0.8, r * 0.76, 0.025, 8, c, glow, crate::tex::STONE);
        if on { prism(g, &m.at(UP * -0.42), 0.6, 0.58, 0.24, 5, rgb(0xffcf62), 0.4 + 0.3 * flash, crate::tex::STONE); }
        let lamp = m.pt(UP * 0.3); if k == next { g.glow(lamp, 1.5, rgb(0xffc860) * (0.22 + 0.22 * pulse)); } else if flash > 0. { g.glow(lamp, 2., rgb(0xffd878) * (0.5 * flash)); } else if on && night > 0.2 { g.glow(lamp, 1.2, rgb(0xffb850) * (0.2 * night)); }
        // The shade of the pet shows where it will land.
        let (e, dy) = (flat(s.pos, p), s.pos.y - top(w, k)); if e < r && dy > -0.1 && dy < 4. { shadow(g, v3(s.pos.x, y + h + CAP + 0.04, s.pos.z), 0.42, 1. / (1. + 0.4 * dy.max(0.))); }
        if k == LAST {
            // The ball sits in a cup. Awake, it wears a crown of rays that turns slowly, and whirls when time moves.
            cone(g, &m.at(UP * CAP), 0.4, 0.3, 0.14, 6, rgb(0xa8743c), 0.); if !on { continue; }
            let grow = if s.tale(K) == READY { smooth(WAKE, WAKE - 1.2, a.z) } else { 1. }; let ball = m.at(UP * 0.72).ry(t * 0.4 + 5. * a.z * a.z * 0.5);
            ell(g, &ball, v3(0.52, 0.52, 0.52), rgb(0xf6bc46), 8, 5, 0.4 + 0.2 * night);
            for i in 0..6 { cone(g, &ball.ry(i as f32 * TAU / 6.).rx(0.95).at(UP * 0.46), 0.13, 0.01, 0.42 * grow + 0.01, 3, rgb(0xffd45e), 0.45 + 0.3 * night); }
            g.glow(ball.t, 1.6 + 0.5 * a.z.min(1.), rgb(0xffb848) * (0.14 + 0.25 * night + 0.25 * a.z.min(1.)));
        }
    }
    // Warm air shimmers up beside a stone.
    if let (Some(k), true) = (wind(s), near) { let c = on(step(k).0, w); let high = top(w, k) + 0.6 - c.y; if g.sees(c + UP * (high * 0.5), high * 0.6 + 1.4) { for i in 0..6u32 {
        let u = t * 0.45 + i as f32 / 6.; let u = u - floor(u); let e = i as f32 * 1.05 + t * 0.9; let ink = rgb(0xffd89a) * (0.42 * sin(u * PI)); let q = |g: &Gfx, a: f32, y: f32, ink: V3| g.project(v3(c.x + 1.35 * cos(a), y, c.z + 1.35 * sin(a)), ink);
        let y = c.y + u * high; let (p, n, m) = (q(g, e, y, V3::default()), q(g, e + 0.35, y + 0.5, ink), q(g, e + 0.55, y + 1.3, V3::default())); let l = q(g, e + 0.22, y + 0.65, ink); g.tri::<ADD>(p, n, m, false); g.tri::<ADD>(p, m, l, false); } } }
    let p = on(OONA, w); let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.6, 1.2) { return; }
    if d < 25. { shadow(g, p + UP * 0.04, 0.95, 0.8); } let to = s.pos - p; let see = if to.dot(to) < 81. { wrap_angle(atan2(to.x, to.z) - a.y) } else { 0.5 * sin(t * 0.3) }; let turn = clamp(see, -1.2, 1.2) * smooth(PI, 2.3, abs(see)); let lift = clamp((to.y - 0.3) * recip(sqrt(to.x * to.x + to.z * to.z).max(1.5)), -0.1, 0.8);
    oona(g, M::trans(p).ry(a.y).scale(v3(1.25, 1.25, 1.25)), t, d, turn, lift, hand(s), s.tale(K) >= READY, night);
}
/// Oona Slow: a shell like a worn sundial, a long patient neck in a blue-green shawl, heavy eyelids, and a tuft of dune grass that grew on her while she waited.
pub(super) fn oona(g: &mut Gfx, m: M, t: f32, d: f32, turn: f32, lift: f32, hand: f32, awake: bool, night: f32) {
    let (skin, dark, stone, pale, shawl) = (rgb(0x8aa68c), rgb(0x5f7a68), rgb(0xa87e54), rgb(0xba9a6a), rgb(0x3f8a96)); let b = 0.012 * sin(t * 1.4);
    if d > 25. { cone(g, &m.at(UP * 0.1), 0.45, 0.6, 0.4, 5, stone, 0.); ell(g, &m.at(v3(0., 0.75, 0.75)), v3(0.18, 0.17, 0.2), skin, 4, 3, 0.); return; }
    for (x, z) in [(-0.4f32, 0.32f32), (0.4, 0.32), (-0.4, -0.32), (0.4, -0.32)] { ell(g, &m.at(v3(x, 0.08, z)), v3(0.14, 0.11, 0.17), dark, 5, 3, 0.); }
    cone(g, &m.at(v3(0., 0.16, -0.5)).rx(-1.9), 0.09, 0.02, 0.3, 4, skin, 0.);
    // The shell, in two worn tiers, leaning a little towards whoever comes.
    let s = m.at(v3(0., 0.14 + b, 0.)).rx(0.1); prism(g, &s, 0.46, 0.62, 0.17, 9, stone * 0.85, 0., crate::tex::STONE); prism(g, &s.at(UP * 0.17), 0.62, 0.56, 0.12, 9, stone, 0., crate::tex::STONE); let f = s.at(UP * 0.29); prism(g, &f, 0.5, 0.47, 0.06, 9, pale, 0.05, crate::tex::STONE);
    let f = f.at(UP * 0.065); let ink = |g: &Gfx, m: &M, x: f32, y: f32, z: f32, c: V3| { let p = m.pt(v3(x, y, z)); let c = g.shade(p, m.y.norm(), c); g.project(p, c) };
    if d < 14. { for i in 0..8 { let q = f.ry(i as f32 * TAU / 8.); let c = if i == 0 { shawl } else { rgb(0x7a5636) }; let (x, y, z) = (ink(g, &q, -0.05, 0.005, 0.43, c), ink(g, &q, 0.05, 0.005, 0.43, c), ink(g, &q, 0., 0.005, 0.24, c)); g.tri::<OPAQUE>(x, y, z, false); } }
    // The pin of the dial, and its own small shadow: it turns with the great one.
    let bronze = if awake { rgb(0xf0bc4a) } else { rgb(0xa87844) }; let (x, y, z) = (ink(g, &f, 0., 0., -0.2, bronze), ink(g, &f, 0., 0.3, -0.14, bronze * 1.15), ink(g, &f, 0., 0., 0.2, bronze * 0.8)); g.tri::<OPAQUE>(x, y, z, false);
    let to = v3(cos(hand), 0., sin(hand)); let (lx, lz) = (m.x.norm().dot(to), m.z.norm().dot(to));
    let k = v3(lerp(120., 50., night), 0., 0.); let q = |g: &Gfx, r: f32, o: f32| g.project(f.pt(v3(lx * r - lz * o, 0.008, lz * r + lx * o)), k); let (x, y, z) = (q(g, 0., 0.05), q(g, 0., -0.05), q(g, 0.4, 0.)); g.tri::<DARK>(x, y, z, false);
    // Dune grass and a small flower on the rim.
    if d < 14. { let r = s.at(v3(-0.44, 0.28, -0.3)); for i in 0..3 { cone(g, &r.at(v3(0.05 * i as f32, 0., 0.03 * i as f32)).rz(0.5 - 0.45 * i as f32 + 0.08 * sin(t * 1.7 + i as f32)), 0.025, 0.004, 0.26, 3, rgb(0x9a9a4c), 0.); } ell(g, &r.at(v3(-0.1, 0.2, 0.)), v3(0.05, 0.05, 0.05), rgb(0xe0846a), 5, 3, 0.15); }
    // The neck, the shawl, and the head, which follows its friend.
    let n = m.at(v3(0., 0.26, 0.46)).ry(0.35 * turn).rx(0.55); cone(g, &n, 0.17, 0.12, 0.42, 6, skin, 0.); cone(g, &n.at(v3(0., 0.02, 0.)), 0.22, 0.16, 0.15, 7, shawl, 0.05); ell(g, &n.at(v3(0.05, 0.03, 0.19)), v3(0.07, 0.1, 0.04), shawl * 1.2, 4, 3, 0.05);
    let e = n.pt(UP * 0.44); let h = M { t: e, ..m }.ry(turn + 0.05 * sin(t * 0.8)).rx(-0.7 * lift + 0.05 * sin(t * 1.1)).at(v3(0., 0.08 + b, 0.04)); fur(g, &h, v3(0.19, 0.17, 0.22), skin, 8, 5, 0.); ell(g, &h.at(v3(0., -0.05, 0.13)), v3(0.135, 0.09, 0.13), skin.lerp(rgb(0xe8d8b0), 0.45), 7, 4, 0.);
    let blink = if (t * 0.19) % 1. < 0.05 { 0.15 } else { 1. };
    for s in [-1.0f32, 1.] {
        let q = h.at(v3(0.115 * s, 0.05, 0.135)).ry(0.45 * s); ell(g, &q, v3(0.062, 0.07 * blink, 0.045), rgb(0xfaf0d4), 6, 4, 0.25); if blink > 0.5 { let e = q.at(v3(-0.008 * s, -0.012, 0.026)); ell(g, &e, v3(0.036, 0.044, 0.026), rgb(0x2a1e26), 5, 3, 0.1); if d < 12. { g.dot(e.pt(v3(0.008, 0.01, 0.034)), 1, rgb(0xffffff)); } }
        ell(g, &q.at(v3(0., 0.056, 0.002)).rz(-0.16 * s), v3(0.078, 0.036, 0.058), dark, 5, 3, 0.);
        if d < 8. { ell(g, &h.at(v3(0.035 * s, -0.02, 0.25)), v3(0.012, 0.01, 0.01), dark * 0.6, 3, 3, 0.); }
    }
    if d < 10. { ell(g, &h.at(v3(0., -0.075, 0.245)), v3(0.06, 0.012, 0.015), rgb(0x4a3432), 4, 3, 0.); }
}

// ---- the test ----
/// One jump from wherever the pet stands to the top of stone `k`, with the keys a child would press.
fn hop(g: &mut Game, k: usize) -> bool {
    let c = step(k).0; let from = g.pos; let mut up = 0;
    for f in 0..150 {
        let d = flat(g.pos, c); if f > 3 && under(g) == Some(k) { g.rest(0.25); return under(g) == Some(k); }
        let a = atan2(c.x - g.pos.x, c.z - g.pos.z) - g.cam_yaw; let far = d > if k == LAST { 1.05 } else { 0.35 }; if up == 0 && flat(g.pos, from) > 0.5 && g.grounded { up = f + 1; } let jump = up > 0 && f < up + 6;
        g.update(1. / 30., &Input { x: if far { sin(a) } else { 0. }, y: if far { cos(a) } else { 0. }, jump, ..Default::default() });
        if up > 0 && f > up + 9 && g.grounded && under(g).is_none() { return false; }
    } false
}
/// Walks to the warm wind and jumps in. True when it has set the pet down on top.
fn ride(g: &mut Game, k: usize) -> bool { let c = foot(k); if !g.walk_to(c, 0.6, 25.) { return false; } for _ in 0..6 { g.update(1. / 30., &Input { jump: true, ..Default::default() }); } for _ in 0..150 { g.update(1. / 30., &Input::default()); if under(g) == Some(k) { return true; } } false }
fn talk(g: &mut Game) -> bool { g.walk_to(OONA, 1.7, 30.); g.rest(0.2); if hint(g).is_none() { return false; } g.press_e(); true }
fn play(g: &mut Game) -> bool {
    // Nothing wakes before Oona has asked.
    if !talk(g) || g.tale(K) != ASKED { return false; }
    let slab = |g: &mut Game| { g.walk_to(v3(8.6, 0., -44.6), 0.6, 20.); g.walk_to(SLAB, 0.25, 10.) && g.pos.y > g.world.floor(SLAB.x, SLAB.z) + 0.3 };
    if !slab(g) || !hop(g, 0) || g.tales.n[K] != 1 { return false; }
    for k in 1..4 { if !hop(g, k) || g.tales.n[K] as usize != k + 1 { return false; } }
    // Off into the sand on purpose: one stone goes dark, only one, and the wind brings the pet back to the one before.
    if !g.walk_to(OONA, 2., 20.) { return false; } g.rest(5.); if g.tales.n[K] != 3 || !flag(g, FALLEN) || g.tale(K) != ASKED { return false; }
    if !ride(g, 2) || flag(g, FALLEN) || g.tales.n[K] != 3 { return false; } g.rest(0.3);
    for k in 3..=LAST { if !hop(g, k) { return false; } } if g.tale(K) != READY { return false; }
    g.rest(8.); if abs(g.day - GOLDEN) > 0.03 { return false; }
    if !talk(g) || g.tale(K) != DONE { return false; }
    // Up again with the wind, to turn day to evening and evening to morning.
    if !ride(g, LAST) { return false; } g.rest(0.3); if hint(g).is_none() { return false; } g.press_e(); g.rest(5.); if abs(g.day - EVENING) > 0.03 || under(g) != Some(LAST) { return false; }
    g.press_e(); g.rest(7.); g.day > 0.04 && g.day < 0.12 && g.healthy()
}
/// Plays the whole story the way a child would and says whether it can be finished: grown, and as the smallest pet, which has no wings yet.
pub fn try_it(g: &mut Game) -> bool { for stage in [1, 3] { g.setup_tale(K, 8.4, -40.); g.stage = stage; if !play(g) { return false; } } g.tale(K) == DONE }
