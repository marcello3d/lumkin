//! Highcrag: old Wick keeps a long streamer flying from the cairn. A gust has torn off its three tails, and they flap from waymarks
//! down the mountain, each a glide below the last. A column of rising wind by the foot of the path carries the pet back up.
//! Once the streamer is whole, a second column beside the summit throws the pet high for as long a glide as it likes.
//! How `Tales` is used here: `got` tails caught; `n` 0 on its own feet or wings, 1 or 2 lifted by that column, 3 carried on from there;
//! `u` seconds of that; `at` where the last long glide began; `t` below zero while the tails are sewn on, then the longest glide in metres.
use super::*; use super::tales::*;
const K: usize = CRAG;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r + 3., see: 95., collide, draw, update, hint, act, mark, goal, ..NOTHING };
const TOP: V3 = REGIONS[K].at; const UP: V3 = v3(0., 1., 0.);
/// Wick, on the level round; and where the wind sets the pet down, clear of Wick and the cairn.
const WICK: V3 = v3(6.48, 0., 47.4); const DOWN: V3 = v3(9.2, 0., 47.1);
/// The waymarks that caught the tails, from the highest to the lowest, just off the trail; and the colours of the tails.
const POSTS: [V3; 3] = [v3(2.4, 0., 48.), v3(2.8, 0., 38.9), v3(12., 0., 35.3)];
const TAILS: [V3; 3] = [rgb(0xb8463a), rgb(0xcc963a), rgb(0x2f7f7c)];
/// The rising winds: by the foot of the path, and beside the summit. Radius, and how high each blows.
const WINDS: [V3; 2] = [v3(4.4, 0., 32.), v3(5.6, 0., 50.3)]; const WIDE: f32 = 1.35; const REACH: [f32; 2] = [23.5, 28.5];
/// Which way cloth flies up here: the same way as the pennant on the cairn.
const LEE: V3 = v3(0.88, -0.03, 0.46);

fn on(p: V3, w: &World) -> V3 { v3(p.x, w.floor(p.x, p.z), p.z) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
/// Does this wind blow yet? And where does it begin?
fn blows(g: &Game, k: usize) -> bool { let s = g.tale(K); if k == 0 { s != NEW } else { s == DONE } }
fn root(w: &World, k: usize) -> V3 { let mut c = on(WINDS[k], w); if k == 1 { c.y = w.floor(TOP.x, TOP.z) - 0.9; } c }

fn collide(w: &World, p: &mut V3) {
    let mut push = |c: V3, r: f32, h: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 && p.y < w.floor(c.x, c.z) + h { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
    push(WICK, 0.45, 1.1); for c in POSTS { push(c, 0.26, 2.9); }
}

fn update(g: &mut Game, dt: f32) {
    if g.tales.t[K] < 0. { g.tales.t[K] = (g.tales.t[K] + dt).min(0.); }
    let p = g.pos; let far = flat(p, TOP); if far > 24. && g.tales.n[K] == 0 { return; }
    if g.act != Act::Free || g.mount || g.stage == 0 || p.y < -3. { g.tales.n[K] = 0; return; }
    // A tail comes loose at a touch, from the ground or on the wing.
    if g.tale(K) == ASKED { for k in 0..3 { if g.tales.got[K] >> k & 1 == 0 && flat(p, POSTS[k]) < 1.7 { let c = on(POSTS[k], &g.world); if p.y > c.y - 1. && p.y < c.y + 3.6 { caught(g, k, c + UP * 2.); } } } }
    let steer = abs(g.prev.x) + abs(g.prev.y) > 0.1; let hold = g.prev.jump; let k = (dt * 8.).min(1.);
    // Only a jump, or gliding in, wakes a column: it never takes anyone who just walks through.
    if hold && !g.grounded && matches!(g.tales.n[K], 0 | 3) { for c in 0..2 { let o = root(&g.world, c); if blows(g, c) && flat(p, o) < WIDE && p.y > o.y - 0.6 && p.y < REACH[c] - 4. {
        g.tales.n[K] = c as u8 + 1; g.tales.u[K] = 0.; g.happy = 2.; g.flap = 1.; g.synth.play(Tone::Whale, 190., 260., 1.6, 0.25); g.synth.play(Tone::Chime, SCALE[2 + c], 0., 0.8, 0.15); } } }
    match g.tales.n[K] {
        c @ (1 | 2) => {
            let c = c as usize - 1; let o = root(&g.world, c); g.tales.u[K] += dt; g.grounded = false; g.flaps = 0; g.wing_air = 1.; g.flap = g.flap.max(0.5);
            g.vel.y += (9. - g.vel.y) * k; g.vel.x += ((o.x - p.x) * 3. - g.vel.x) * k; g.vel.z += ((o.z - p.z) * 3. - g.vel.z) * k;
            if g.rng.f() < dt * 22. { let a = g.rng.f() * TAU; let q = p + v3(0.8 * cos(a), -0.5, 0.8 * sin(a)); g.part(q, v3(-sin(a), 5., cos(a)), rgb(0xf4fbff), 0.6, 0.); }
            if p.y > REACH[c] - 0.5 || g.tales.u[K] > 6. { g.tales.n[K] = 3; g.tales.u[K] = 0.; g.tales.at[K] = if c == 1 { p } else { V3::default() }; g.vel.y = 2.5; }
        }
        3 => {
            g.tales.u[K] += dt; if g.grounded || g.tales.u[K] > 60. { g.tales.n[K] = 0; if g.grounded { landed(g); } return; }
            // Soft air: Z floats far, letting go sinks. Hands off, and the wind sets the pet down by the cairn.
            g.vel.y = g.vel.y.max(if hold || !steer { -1.4 } else { -3.6 });
            let d = v3(DOWN.x - p.x, 0., DOWN.z - p.z); let l = sqrt(d.dot(d));
            let peak = g.world.floor(TOP.x, TOP.z); if !steer && l < 26. && p.y > peak + 0.2 { let v = d * ((l * 1.6 + 0.4).min(5.) * recip(l + 0.05)); g.vel.x = v.x; g.vel.z = v.z; if l > 1. && p.y < peak + 2.4 { g.vel.y = g.vel.y.max(0.2); } }
            // It turns back before the rim of the land.
            let r = p.x * p.x + p.z * p.z; if r > 59. * 59. { let i = inv_sqrt(r); let out = (g.vel.x * p.x + g.vel.z * p.z) * i; let cut = out + 1.5 * smooth(59., 62., r * i); if cut > 0. { g.vel.x -= p.x * i * cut; g.vel.z -= p.z * i * cut; } }
        }
        _ => {}
    }
}
fn caught(g: &mut Game, k: usize, at: V3) {
    let wing = !g.grounded; let n = g.tale_got(K, k as u8, at, TAILS[k]);
    if n == 3 { g.tale_ready(K, "All three! Ride the wind up to Wick"); return; }
    if wing { g.bells = (g.bells + 1).min(99); }
    g.tell(match (wing, n) { (true, 1) => "Caught on the wing! Two to go", (true, _) => "Caught on the wing! One to go", (_, 1) => "Got it! Two more are flapping", _ => "Got it! Just one more" });
}
/// How far was that? Only glides from the summit wind count.
fn landed(g: &mut Game) {
    let from = g.tales.at[K]; if from.y < 1. { return; } g.tales.at[K] = V3::default(); let m = flat(from, g.pos); if m < 12. { return; }
    let best = m > g.tales.t[K]; if best { g.tales.t[K] = m; g.love(0.05, 0.5); } let n = (m as u32).min(999); let mut s = *b"You glided 000 m"; for (i, d) in [100, 10, 1].into_iter().enumerate() { s[11 + i] = b'0' + (n / d % 10) as u8; } if n < 100 { s.copy_within(12.., 11); }
    let s = core::str::from_utf8(&s[..if n < 100 { 15 } else { 16 }]).unwrap_or(""); g.say(s, if best { "! Your longest yet!" } else { "!" }); g.msg_t = 4.5; g.synth.play(Tone::Chime, SCALE[if best { 4 } else { 2 }], 0., 0.8, 0.2);
}

fn hint(g: &Game) -> Option<&'static str> { if g.mount || !g.by(WICK, 1.9) { return None; } Some(if g.tale(K) == READY { "E: give Wick the tails" } else { "E: talk to Wick" }) }
fn act(g: &mut Game) {
    g.face(WICK);
    match g.tale(K) {
        NEW => { g.tale_ask(K, "A gust tore off my streamer's tails!"); g.happy = 0.5; if !g.can(path::GLIDE) { g.learn(path::GLIDE); g.happy = 0.5; } g.then("Jump off, and hold Z to glide!"); }
        ASKED => g.tell(if g.tales.got[K] == 0 { "Jump off, and hold Z to glide!" } else { "Fine flying! Look further down" }),
        READY => { g.tales.t[K] = -2.4; g.tale_end(K, "It flies! Now jump into my wind!"); let q = on(TOP, &g.world) + v3(0.6, 3.8, 0.3); for c in TAILS { g.burst(q, 10, c, 2.); } }
        _ => { let n = (g.rng.next() >> 9) as usize % 3; g.tell(["Hop in the wind! Where to today?", "My whiskers say: fine flying weather", "Just look at it dance! Thank you"][n]) }
    }
}
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    let p = g.pos; let low = p.y < g.world.floor(TOP.x, TOP.z) - 3. && g.tales.n[K] == 0; let wind = (WINDS[0], "Jump into the rising wind!");
    Some(match g.tale(K) {
        NEW => (WICK, "Climb up. Who waves up there?"), READY => if low && g.world.floor(p.x, p.z) < 9. { wind } else { (WICK, "Give Wick the three tails") },
        _ => {
            // The highest tail that can still be glided to from here; when every one left is higher up, back to the wind.
            let k = (0..3).find(|k| g.tales.got[K] >> k & 1 == 0 && { let c = on(POSTS[*k], &g.world); c.y < p.y + 1.5 || flat(p, c) < 7. });
            match k { Some(k) => (POSTS[k], ["Glide to the red tail", "Glide to the yellow tail", "Glide to the green tail"][k]), None => wind }
        }
    })
}
fn mark(g: &Game, f: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let mut pin = |c: V3, w: i32, h: i32, col: V3| { let (x, y) = at(c.x, c.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, ink); f.rect(x - w / 2, y - h / 2, w, h, col); } };
    if all { pin(WICK, 2, 2, rgb(0xe8b070)); return; }
    for k in 0..2 { if blows(g, k) { pin(WINDS[k], 1, 4, rgb(0xe4f6ff)); } }
    if g.tale(K) == ASKED { for k in 0..3 { if g.tales.got[K] >> k & 1 == 0 { pin(POSTS[k], 3, 2, TAILS[k]); } } }
    pin(WICK, 3, 4, rgb(0x9c7450)); let (x, y) = at(WICK.x, WICK.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - 1, y, 3, 1, TAILS[0]); f.rect(x - 1, y + 1, 3, 1, TAILS[1]); }
}

// ---- drawing ----
/// A strip of cloth that ripples more towards its free end: `n` lengths, `w` wide at the start and `e` at the end, with a notch if `fork`.
fn cloth(g: &mut Gfx, a: V3, dir: V3, len: f32, (w, e): (f32, f32), n: usize, t: f32, fork: bool, col: &dyn Fn(usize) -> V3) {
    let side = v3(-dir.z, 0., dir.x).norm(); let step = recip(n as f32);
    let at = |i: usize| { let k = i as f32 * step; let s = sin(t * 4.2 - k * 5.5); let c = cos(t * 4.2 - k * 5.5); (a + dir * (len * k) + side * (0.13 * len * k * s) + UP * (0.05 * len * k * sin(t * 3.1 - k * 4.)), lerp(w, e, k) * 0.5, c) };
    let mut was = at(0);
    for i in 0..n {
        let now = at(i + 1); let c = col(i); let ink = |g: &Gfx, p: V3, f: f32| { let s = g.shade(p, (UP + side * (0.8 * f)).norm(), c * (0.9 + 0.16 * f)); g.project(p, s) };
        let (p, q) = (ink(g, was.0 + UP * was.1, was.2), ink(g, was.0 - UP * was.1, was.2)); let (r, s) = (ink(g, now.0 + UP * now.1, now.2), ink(g, now.0 - UP * now.1, now.2));
        if fork && i + 1 == n { let m = ink(g, was.0.lerp(now.0, 0.45), now.2); g.tri::<OPAQUE>(p, q, m, false); g.tri::<OPAQUE>(p, m, r, false); g.tri::<OPAQUE>(q, m, s, false); } else { g.tri::<OPAQUE>(p, q, s, false); g.tri::<OPAQUE>(p, s, r, false); }
        was = now;
    }
}
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let w = &s.world; let step = s.tale(K); let got = s.tales.got[K]; let t = s.t; let far = |g: &Gfx, p: V3| flat(p, g.eye);
    let c = on(TOP, w); let d = far(g, c);
    // The streamer, on a taller mast above the pennant.
    let grow = if step == DONE { smooth(-2.4, -0.4, s.tales.t[K]) } else { 0. }; let m = c + UP * 3.8; let near = d < 28.;
    if g.sees(m + LEE * 2.5, 3.2) {
        prism(g, &M::trans(c + UP * 3.), 0.035, 0.022, 1.1, 3, rgb(0x6a5442), 0., crate::tex::STONE); if near { ell(g, &M::trans(c + UP * 4.15), v3(0.08, 0.1, 0.08), rgb(0xd8a840), 5, 3, 0.1); }
        let body = |i: usize| if i & 1 == 0 { rgb(0xd6c6a2) } else { rgb(0x7d93b4) }; let (bl, bn) = (1.9, if near { 5 } else { 2 });
        cloth(g, m, LEE, bl, (0.62, 0.5), bn, t, false, &body);
        // The tails follow on from the rippling end of the body.
        let k = t * 4.2 - 5.5; let end = m + LEE * bl + v3(-LEE.z, 0., LEE.x) * (0.13 * bl * sin(k)) + UP * (0.05 * bl * sin(t * 3.1 - 4.));
        for (i, col) in TAILS.into_iter().enumerate() { let y = 0.17 - 0.17 * i as f32; let l = lerp(0.22, 2.7 - 0.25 * i as f32, grow); cloth(g, end + UP * y, (LEE + UP * (y * 0.5)).norm(), l, (0.17, 0.2), if near && grow > 0.1 { 4 } else { 1 }, t - 1.3 - 0.25 * i as f32, grow > 0.5, &|_| if grow > 0. { col } else { rgb(0xd6c6a2) }); }
    }
    // The waymarks, each with its tail until that is caught, and a pinwheel once all is well.
    for (k, p) in POSTS.into_iter().enumerate() {
        let d = far(g, p); if d > 55. { continue; } let y = w.seat(g, on(p, w)); let p = v3(p.x, y, p.z); if !g.sees(p + UP * 1.6, 2.6) { continue; }
        prism(g, &M::trans(p - UP * 0.2), 0.07, 0.045, 3., 4, rgb(0x7a624c), 0., crate::tex::STONE);
        if d < 26. { rough(g, &M::trans(p + UP * 0.05), v3(0.36, 0.22, 0.32), rgb(0x9a9894), 6, 3, 0.15, 820 + k as u32, crate::tex::STONE); }
        let a = p + UP * 2.45; let col = TAILS[k];
        if step == DONE { let (f, r) = (v3(LEE.z, 0., -LEE.x), t * (2.6 + 0.5 * k as f32)); let a = a + UP * 0.2 + LEE * 0.12; for j in 0..4 { let q = r + j as f32 * PI * 0.5; let tip = |q: f32, l: f32| a + f * (l * cos(q)) + UP * (l * sin(q)); let v = |g: &Gfx, p: V3, c: V3| { let s = g.shade(p, UP, c); g.project(p, s) }; let (x, y, z) = (v(g, a, col * 0.7), v(g, tip(q, 0.42), col), v(g, tip(q + 0.6, 0.26), col * 1.15)); g.tri::<OPAQUE>(x, y, z, false); } }
        else if got >> k & 1 == 0 { cloth(g, a, LEE, 1.9, (0.34, 0.44), if d < 30. { 5 } else { 2 }, t + k as f32, true, &|_| col); if step == ASKED { g.glow(a + LEE * 0.9, 1.1, col.lerp(rgb(0xfff0c0), 0.5) * (0.1 + 0.05 * sin(t * 4.) + 0.12 * night)); } }
    }
    // Caught tails trail behind the pet.
    if (step == ASKED || step == READY) && got != 0 && s.room == 0 && s.act != Act::Ride {
        let z = stage_scale(s.stage); let f = v3(sin(s.yaw), 0., cos(s.yaw)); let r = v3(f.z, 0., -f.x); let lift = if s.mount { 1.2 } else { 0. }; let rise = clamp(s.vel.y * -0.12, -0.7, 0.7);
        let dir = (f * -1. + UP * (rise + 0.22 - 0.3 * (1. - s.speed))).norm();
        for k in 0..3 { if got >> k & 1 == 1 { let q = k as f32 - 1.; cloth(g, s.pos + UP * (0.86 * z + lift) + r * (0.07 * q) + f * (0.1 * z), (dir + r * (0.3 * q)).norm(), 1.35, (0.11, 0.17), 4, t * 1.4 + q, true, &|_| TAILS[k]); } }
    }
    // White stones ring the wind at the foot of the path; they lie there, still, before it wakes.
    if far(g, WINDS[0]) < 30. { for j in 0..8 { let a = j as f32 * TAU * 0.125; let q = on(WINDS[0] + v3(1.6 * cos(a), 0., 1.6 * sin(a)), w); ell(g, &M::trans(v3(q.x, w.seat(g, q) + 0.06, q.z)).ry(a), v3(0.2, 0.17, 0.25), rgb(0xe2ded4), 5, 3, 0.); } }
    for k in 0..2 { if blows(s, k) { wind(g, root(w, k), REACH[k], t, night); } }
    // Wick.
    let p = on(WICK, w); let d = far(g, p); if d > 60. { return; } let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.55, 0.9) { return; }
    let to = s.pos - p; let close = smooth(9., 6., sqrt(to.dot(to))); let rest = 2.4 + 0.25 * sin(t * 0.4); let yaw = rest + wrap_angle(atan2(to.x, to.z) - rest) * close;
    if d < 25. { shadow(g, p + UP * 0.04, 0.52, 0.8); } wick(g, M::trans(p).ry(yaw).scale(v3(1.22, 1.22, 1.22)), t, close, d);
    // The cord, from Wick's paw to the mast.
    if d < 14. { let a = p + v3(0.55 * cos(yaw), 0.52, -0.55 * sin(yaw)); let b = c + UP * 3.3; let e = v3(0.012, 0.012, 0.); let i = |g: &Gfx, p: V3| { let s = g.shade(p, UP, rgb(0xd8c8a0)); g.project(p, s) }; let (x, y, z) = (i(g, a - e), i(g, a + e), i(g, b)); g.tri::<OPAQUE>(x, y, z, false); }
}
/// Rising wind: pale streaks and a few leaves winding upwards.
fn wind(g: &mut Gfx, o: V3, top: f32, t: f32, night: f32) {
    let d = flat(o, g.eye); if d > 70. { return; } let h = top - o.y; let mid = (o.y + top) * 0.5; if !g.sees(v3(o.x, mid, o.z), h * 0.5 + 1.) { return; }
    let n = if d < 45. { 20 } else { 8 }; let pale = rgb(0xf6fbff).lerp(rgb(0x8ea4d8), night * 0.7);
    for j in 0..n {
        let f = t * 0.26 + j as f32 * recip(n as f32) * 3.; let f = f - floor(f); let a = -(j as f32 * 2.4 + t * 2.2); let r = 0.8 + 0.25 * sin(j as f32 * 1.7) + 0.3 * f; let y = o.y + 0.3 + h * f * (0.3 + 0.7 * f); let size = smooth(0., 0.1, f) * smooth(1., 0.75, f);
        let at = |a: f32, y: f32| v3(o.x + r * cos(a), y, o.z + r * sin(a));
        if j % 4 == 3 { let c = [rgb(0x8fa850), rgb(0xd08a48), rgb(0xe0a4b4)][j / 4 % 3]; let q = at(a, y); let i = |g: &Gfx, p: V3| { let s = g.shade(p, UP, c); g.project(p, s) }; let s = 0.17 * size; let (x, y, z) = (i(g, q + v3(s * cos(a * 3.), s, s * sin(a * 3.))), i(g, q - UP * s), i(g, q + v3(-s * sin(a * 3.), 0., s * cos(a * 3.)))); g.tri::<OPAQUE>(x, y, z, false); continue; }
        // A long thin curl of air, widest in the middle, following the winding.
        let i = |g: &Gfx, k: f32, w: f32| { let p = at(a + 0.62 * k, y - 0.32 * k * size + w * size); let c = g.fog(p, pale); g.project(p, c) }; let (x, u, v, p, q, z) = (i(g, -2., 0.), i(g, -0.7, 0.1), i(g, -0.7, -0.1), i(g, 0.7, 0.1), i(g, 0.7, -0.1), i(g, 2., 0.));
        g.tri::<HALF>(x, u, v, false); g.tri::<HALF>(u, v, p, false); g.tri::<HALF>(v, p, q, false); g.tri::<HALF>(p, q, z, false);
    }
}
/// Wick: stout, low in the leg, cheeks reddened by the wind, in a waistcoat of a dozen different patches.
pub(super) fn wick(g: &mut Gfx, m: M, t: f32, hello: f32, d: f32) {
    let (coat, pale, dark) = (rgb(0x9c7852), rgb(0xe4d0ac), rgb(0x5a4434)); let breath = 0.012 * sin(t * 2.1); let m = m.rz(0.025 * sin(t * 1.1));
    let cols = [rgb(0x9a4e3e), rgb(0x56707e), rgb(0xb8955a), rgb(0x6a7850), rgb(0x7c5868)];
    if d > 25. { ell(g, &m.at(v3(0., 0.36, 0.)), v3(0.36, 0.38, 0.33), cols[0], 5, 3, 0.); ell(g, &m.at(v3(0., 0.82, 0.05)), v3(0.25, 0.21, 0.24), coat, 5, 3, 0.); return; }
    for s in [-1.0f32, 1.] { ell(g, &m.at(v3(0.17 * s, 0.06, 0.16)), v3(0.11, 0.07, 0.17), dark, 5, 3, 0.); }
    fur(g, &m.at(v3(0., 0.36, 0.)), v3(0.35, 0.37 + breath, 0.32), coat, 7, 4, 0.); fur(g, &m.at(v3(0., 0.16, -0.36)).rx(0.4 + 0.1 * sin(t * 1.7)), v3(0.11, 0.09, 0.2), dark, 5, 3, 0.);
    ell(g, &m.at(v3(0., 0.4, 0.15)), v3(0.2, 0.27, 0.225), pale, 7, 4, 0.);
    // The waistcoat, open at the front: patches between three hoops round the body.
    let hoop = [(0.13f32, 0.335f32), (0.38, 0.385 + breath), (0.62, 0.285)]; let at = |i: usize, j: usize| { let a = 0.46 + j as f32 * (TAU - 0.92) * 0.125; let (y, r) = hoop[i]; let n = v3(sin(a), 0.25 * (i as f32 - 0.8), cos(a) * 0.92); (m.pt(v3(n.x * r, y, n.z * r)), m.dir(n)) };
    for i in 0..2 { for j in 0..8 {
        let (a, b, c, e) = (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1)); let n = a.1 + b.1; if (a.0 - g.eye).dot(n) > 0. { continue; }
        let col = cols[(j * 3 + i * 2 + j / 3) % 5]; let v = |g: &Gfx, q: (V3, V3)| g.vert(q.0, q.1.norm(), col); let (a, b, c, e) = (v(g, a), v(g, b), v(g, c), v(g, e)); g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(a, e, c, false);
    } }
    for s in [-1.0f32, 1.] {
        // One paw minds the cord. The other waves to a friend.
        let up = if s > 0. { 0.9 } else { 0.35 + hello * (1.9 + 0.3 * sin(t * 7.)) }; let a = m.at(v3(0.27 * s, 0.58, 0.02)).rz(s * up); ell(g, &a.at(v3(0., -0.13, 0.)), v3(0.075, 0.17, 0.085), coat, 5, 3, 0.); ell(g, &a.at(v3(0., -0.29, 0.01)), v3(0.06, 0.06, 0.06), dark, 5, 3, 0.);
    }
    let h = m.at(v3(0., 0.83 + breath, 0.05)).rx(-0.12 * hello * (0.5 + 0.5 * sin(t * 0.9))); fur(g, &h, v3(0.27, 0.215, 0.24), coat, 8, 4, 0.);
    ell(g, &h.at(v3(0., -0.06, 0.18)), v3(0.135, 0.1, 0.12), pale, 6, 3, 0.); ell(g, &h.at(v3(0., -0.005, 0.295)), v3(0.045, 0.032, 0.03), rgb(0x3a2830), 4, 3, 0.);
    for s in [-1.0f32, 1.] {
        ell(g, &h.at(v3(0.165 * s, -0.045, 0.15)), v3(0.07, 0.055, 0.065), rgb(0xd0705c), 5, 3, 0.); ell(g, &h.at(v3(0.21 * s, 0.14, -0.05)), v3(0.07, 0.075, 0.04), dark, 5, 3, 0.);
        let e = h.at(v3(0.105 * s, 0.05, 0.205)); ell(g, &e, v3(0.034, 0.046, 0.026), rgb(0x1c1626), 4, 3, 0.3); if d < 9. { g.dot(e.pt(v3(0.012, 0.022, 0.04)), 1, rgb(0xffffff)); }
        ell(g, &h.at(v3(0.11 * s, 0.13, 0.19)).rz(-0.3 * s), v3(0.065, 0.024, 0.03), rgb(0xf0ece4), 4, 3, 0.);
    }
    // A tuft that the wind has combed to one side for years.
    for k in 0..3 { cone(g, &h.at(v3(0.05 - 0.07 * k as f32, 0.19, 0.03 - 0.05 * k as f32)).rz(-0.9 - 0.25 * k as f32 + 0.08 * sin(t * 6. + k as f32)), 0.05, 0.01, 0.2, 3, dark, 0.); }
}

// ---- the test ----
/// Flies like a child who holds Z when there is far to go: jumps, steers, and lets go when nearly there. True once `done`.
fn fly(g: &mut Game, c: V3, secs: f32, done: &dyn Fn(&Game) -> bool) -> bool {
    for f in 0..(secs * 30.) as u32 { if done(g) { return true; } let y = g.world.floor(c.x, c.z) + 1.5; let i = g.steer(c.x, c.z); let jump = if g.grounded { f & 1 == 0 } else { (g.pos.y - y) * 2.4 < flat(g.pos, c) + 1. }; g.update(1. / 30., &Input { jump, ..i }); } done(g)
}
/// Jumps into a rising wind and waits for it to finish, hands off. Says how high it went.
fn ride(g: &mut Game, k: usize) -> f32 {
    if flat(g.pos, WINDS[k]) > 3. { g.walk_to(WINDS[k], if k == 0 { 0.8 } else { 2.2 }, 40.); } let mut high = g.pos.y; fly(g, WINDS[k], 4., &|g| g.tales.n[K] > 0);
    for _ in 0..900 { g.update(1. / 30., &Input::default()); high = high.max(g.pos.y); if g.tales.n[K] == 0 { break; } } high
}
/// Plays the whole story the way a child would and says whether it can be finished.
pub fn try_it(g: &mut Game) -> bool {
    g.setup_tale(K, 7.8, 30.5); let top = g.world.floor(TOP.x, TOP.z);
    // Nothing blows yet. Up the winding trail, and hello.
    for i in 0..41 { let f = i as f32 * 0.025; let (r, a) = (14.8 - 13.1 * f, f * TAU * 2.25 - PI * 0.5); if !g.walk_to(v3(TOP.x + r * cos(a), 0., TOP.z + r * sin(a)), 0.7, 12.) { return false; } }
    let meet = v3(7.1, 0., 46.5); g.walk_to(meet, 0.4, 8.); if hint(g).is_none() { return false; } g.press_e(); if g.tale(K) != ASKED { return false; }
    // Asking again too early only gets a kind word.
    g.rest(1.); g.press_e(); if g.tale(K) != ASKED { return false; }
    // Two glides; then a walk through the wind, which must leave us be, and a ride that brings us home with one tail missing.
    for k in 0..2 { if !fly(g, POSTS[k], 25., &|g| g.tales.got[K] >> k & 1 == 1) { return false; } }
    g.rest(3.); let c = WINDS[0]; for x in [-3., 3.] { g.walk_to(c + v3(x, 0., 0.), 0.7, 30.); } if g.tales.n[K] != 0 || g.pos.y > 4. { return false; }
    if ride(g, 0) < top + 4. || flat(g.pos, TOP) > 1.9 { return false; } g.walk_to(meet, 0.5, 8.); g.press_e(); if g.tale(K) != ASKED { return false; }
    if !fly(g, POSTS[2], 25., &|g| g.tales.got[K] == 7) || g.tale(K) != READY { return false; }
    g.rest(2.); if ride(g, 0) < top + 4. || flat(g.pos, TOP) > 1.9 { return false; } g.walk_to(meet, 0.5, 8.); g.press_e(); if g.tale(K) != DONE { return false; }
    // The gift: high above the summit, and a long glide towards home.
    g.rest(3.); g.walk_to(v3(7.2, 0., 49.2), 0.4, 6.); if !fly(g, WINDS[1], 6., &|g| g.tales.n[K] == 2) { return false; } for _ in 0..200 { if g.tales.n[K] == 3 { break; } g.update(1. / 30., &Input::default()); }
    if g.pos.y < top + 9. { return false; } for _ in 0..1200 { let i = g.steer(6., 4.); g.update(1. / 30., &Input { jump: true, ..i }); if g.grounded { break; } }
    g.tale(K) == DONE && g.tales.t[K] > 30. && g.healthy()
}
