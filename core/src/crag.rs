//! Highcrag: old Wick keeps a long streamer flying from the cairn. A gust has torn off its three tails, and they flap from waymarks
//! down the mountain, each a glide below the last. A column of rising wind by the foot of the path carries the pet back up.
//! Once the streamer is whole, a second column beside the summit throws the pet high for as long a glide as it likes.
//! How `Tales` is used here: `got` tails caught; `n` 0 on its own feet or wings, 1 or 2 lifted by that column, 3 carried on from there;
//! `u` seconds of that; `at` where the last long glide began; `t` below zero while the tails are sewn on, then the longest glide in metres.
use super::*; use super::tales::*;
// The words themselves are in `story/story.json`, under "lines", as crag.NAME.
use crate::story::said::crag::{ASK, EDGE, RED, FARTHER, RISING, THANKS, ALL_WELL, LAMP, MEASURED, NUTS, GATE, NIGHT, SNOW, EAST, PATCHES, BREAD, WAVES, GOOSE};
const K: usize = CRAG;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r + 3., see: 95., collide, draw, update, hint, act, mark, goal, ..NOTHING };
const TOP: V3 = REGIONS[K].at; const UP: V3 = v3(0., 1., 0.);
/// Wick, on the level round; and where the wind sets the pet down, clear of Wick and the cairn.
const WICK: V3 = go(CRAG, 6.48, 0., 47.4); const DOWN: V3 = go(CRAG, 9.2, 0., 47.1);
/// The waymarks that caught the tails, from the highest to the lowest, just off the trail; and the colours of the tails.
const POSTS: [V3; 3] = [go(CRAG, 2.4, 0., 48.), go(CRAG, 2.8, 0., 38.9), go(CRAG, 12., 0., 35.3)];
const TAILS: [V3; 3] = [rgb(0xb8463a), rgb(0xcc963a), rgb(0x2f7f7c)];
/// The rising winds: by the foot of the path, and beside the summit. Radius, and how high each blows.
const WINDS: [V3; 2] = [go(CRAG, 4.4, 0., 32.), go(CRAG, 5.6, 0., 50.3)]; const WIDE: f32 = 1.35; const REACH: [f32; 2] = [23.5, 28.5];
/// Which way cloth flies up here: the same way as the pennant on the cairn.
const LEE: V3 = v3(0.88, -0.03, 0.46);

// ---- what Wick says: like weather, in short gusts, and then one long calm sentence all the way down the mountain ----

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
            let r = p.x * p.x + p.z * p.z; let end = if r > 80. * 80. { crate::land::coast(atan2(p.z, p.x)) - 8. } else { 999. }; if r > end * end { let i = inv_sqrt(r); let out = (g.vel.x * p.x + g.vel.z * p.z) * i; let cut = out + 1.5 * smooth(end, end + 3., r * i); if cut > 0. { g.vel.x -= p.x * i * cut; g.vel.z -= p.z * i * cut; } }
        }
        _ => {}
    }
}
fn caught(g: &mut Game, k: usize, at: V3) {
    let wing = !g.grounded; let n = g.tale_got(K, k as u8, at, TAILS[k]);
    if n == 3 { g.tale_ready(K, "All three! Ride the wind up to Wick"); return; }
    if wing { g.earn(1); }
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
        NEW => { g.tale_ask(K, ""); g.happy = 0.5; if !g.can(path::GLIDE) { g.learn(path::GLIDE); g.happy = 0.5; } g.msg_t = 0.; g.speak(Who::Wick, ASK); g.then("Jump off, and hold Z to glide!"); }
        READY => { g.tales.t[K] = -2.4; g.msg_t = 0.; g.speak(Who::Wick, THANKS); g.tale_end(K, ""); let q = on(TOP, &g.world) + v3(0.6, 3.8, 0.3); for c in TAILS { g.burst(q, 10, c, 2.); } }
        s => {
            let (asked, done, none) = (s == ASKED, s == DONE, g.tales.got[K] == 0); let night = g.day > 0.54 && g.day < 0.95; let ended = g.can(path::ENDED);
            g.chat(Who::Wick, &[(asked && none, EDGE), (asked && none, RED), (asked && !none, FARTHER), (asked, RISING),
                (done && ended, ALL_WELL), (done && g.lit && !ended, LAMP), (done && g.tales.t[K] > 30., MEASURED), (done && g.stage == 3 && g.closed(DUNES), NUTS), (done && g.lit && g.closed(SHARD), GATE), (done && night, NIGHT), (done && g.world.season == 3, SNOW),
                (done, EAST), (done, WAVES), (done, PATCHES), (done, BREAD), (done, GOOSE)]);
        }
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
    let dusk = wide::dusk(g);
    let w = &s.world; let step = s.tale(K); let got = s.tales.got[K]; let t = s.t; let far = |g: &Gfx, p: V3| flat(p, g.eye);
    let c = on(TOP, w); let d = far(g, c);
    // The streamer, on a taller mast above the pennant.
    let grow = if step == DONE { smooth(-2.4, -0.4, s.tales.t[K]) } else { 0. }; let m = c + UP * 3.8; let near = d < 28.;
    if g.sees(m + LEE * 2.5, 3.2) {
        show(g, 131, near as u32 + dusk(3), 90, &M::trans(c), &mut |g| { prism(g, &M::trans(c + UP * 3.), 0.035, 0.022, 1.1, 3, rgb(0x6a5442), 0., crate::tex::STONE); if near { ell(g, &M::trans(c + UP * 4.15), v3(0.08, 0.1, 0.08), rgb(0xd8a840), 5, 3, 0.1); } });
        let body = |i: usize| if i & 1 == 0 { rgb(0xd6c6a2) } else { rgb(0x7d93b4) }; let (bl, bn) = (1.9, if near { 5 } else { 2 });
        cloth(g, m, LEE, bl, (0.62, 0.5), bn, t, false, &body);
        // The tails follow on from the rippling end of the body.
        let k = t * 4.2 - 5.5; let end = m + LEE * bl + v3(-LEE.z, 0., LEE.x) * (0.13 * bl * sin(k)) + UP * (0.05 * bl * sin(t * 3.1 - 4.));
        for (i, col) in TAILS.into_iter().enumerate() { let y = 0.17 - 0.17 * i as f32; let l = lerp(0.22, 2.7 - 0.25 * i as f32, grow); cloth(g, end + UP * y, (LEE + UP * (y * 0.5)).norm(), l, (0.17, 0.2), if near && grow > 0.1 { 4 } else { 1 }, t - 1.3 - 0.25 * i as f32, grow > 0.5, &|_| if grow > 0. { col } else { rgb(0xd6c6a2) }); }
    }
    // The waymarks, each with its tail until that is caught, and a pinwheel once all is well.
    for (k, p) in POSTS.into_iter().enumerate() {
        let d = far(g, p); if d > 55. { continue; } let y = w.seat(g, on(p, w)); let p = v3(p.x, y, p.z); if !g.sees(p + UP * 1.6, 2.6) { continue; }
        show(g, 126 + k as u32, (d < 26.) as u32 + dusk(k), 90, &M::trans(p), &mut |g| { prism(g, &M::trans(p - UP * 0.2), 0.07, 0.045, 3., 4, rgb(0x7a624c), 0., crate::tex::STONE);
        if d < 26. { rough(g, &M::trans(p + UP * 0.05), v3(0.36, 0.22, 0.32), rgb(0x9a9894), 6, 3, 0.15, 820 + k as u32, crate::tex::STONE); } });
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
    if far(g, WINDS[0]) < 30. && (!MONO || g.sees(on(WINDS[0], w), 2.)) { show(g, 125, dusk(4), 60, &M::trans(on(WINDS[0], w)), &mut |g| for j in 0..8 { let a = j as f32 * TAU * 0.125; let q = on(WINDS[0] + v3(1.6 * cos(a), 0., 1.6 * sin(a)), w); ell(g, &M::trans(v3(q.x, w.seat(g, q) + 0.06, q.z)).ry(a), v3(0.2, 0.17, 0.25), rgb(0xe2ded4), 5, 3, 0.); }); }
    for k in 0..2 { if blows(s, k) { wind(g, root(w, k), REACH[k], t, night); } }
    // Wick.
    let p = on(WICK, w); let d = far(g, p); if d > 60. { return; } let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.55, 0.9) { return; }
    let to = s.pos - p; let close = smooth(9., 6., sqrt(to.dot(to))); let rest = 2.4 + 0.25 * sin(t * 0.4); let yaw = rest + wrap_angle(atan2(to.x, to.z) - rest) * close;
    if d < 25. { shadow(g, p + UP * 0.04, 0.52, 0.8); } let at = M::trans(p).ry(yaw); wide::figure(g, 124, 0, &at, d, None, &mut |g| wick(g, at.scale(v3(1.22, 1.22, 1.22)), t, close, d));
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
/// Wick, bottom to nape: height, shift forward, half-width, half-depth. Heavy in the haunches, with shoulders that slope into the neck.
static TRUNK: [[f32; 4]; 8] = [[0.04, 0.0, 0.17, 0.17], [0.11, 0.0, 0.27, 0.25], [0.20, 0.0, 0.325, 0.295], [0.33, 0.01, 0.345, 0.32], [0.47, 0.015, 0.315, 0.295], [0.60, 0.015, 0.255, 0.24], [0.71, 0.03, 0.225, 0.21], [0.82, 0.045, 0.20, 0.19]];
/// Nape to nose: place, rise, half-width, half-height. Broad cheeks, a flat crown and a blunt muzzle.
static SKULL: [[f32; 4]; 8] = [[-0.205, -0.01, 0.02, 0.02], [-0.165, -0.01, 0.15, 0.125], [-0.06, 0.0, 0.225, 0.158], [0.055, -0.012, 0.236, 0.158], [0.135, -0.035, 0.195, 0.134], [0.20, -0.052, 0.14, 0.104], [0.25, -0.06, 0.108, 0.082], [0.284, -0.058, 0.045, 0.042]];
/// The waistcoat: height, half-width, half-depth of its hoops, and how far it stands open there.
static HOOPS: [[f32; 4]; 4] = [[0.23, 0.342, 0.312, 0.40], [0.36, 0.366, 0.342, 0.27], [0.505, 0.325, 0.307, 0.30], [0.665, 0.252, 0.24, 0.80]];
/// Wick: a stout old marmot, grey round the nose, in a waistcoat of a dozen different patches. One paw minds the cord of the streamer.
pub(super) fn wick(g: &mut Gfx, m: M, t: f32, hello: f32, d: f32) {
    g.who();
    let coat = rgb(0x8a6a4d); let breath = 0.006 * sin(t * 2.1); let m = m.rz(0.02 * sin(t * 1.1)).rx(0.03);
    if d > 25. { ell(g, &m.at(v3(0., 0.36, 0.)), v3(0.36, 0.38, 0.33), PATCH[0], 5, 3, 0.); ell(g, &m.at(v3(0., 0.82, 0.05)), v3(0.25, 0.21, 0.24), coat, 5, 3, 0.); g.who_end(); return; }
    let (_, near) = crate::sculpt::detail(g, &m);
    wick_body(g, &m, near, coat, t); waistcoat(g, &m, near, breath);
    // One paw minds the cord. The other rests on the belly, or waves to a friend.
    let w = hello * (0.9 + 0.1 * sin(t * 7.)); let sway = 0.05 * sin(t * 7.) * hello;
    wick_arm(g, &m, near, coat, [v3(0.215, 0.625, 0.03), v3(0.345, 0.475, -0.01), v3(0.445, 0.44, 0.03)]);
    wick_arm(g, &m, near, coat, [v3(-0.215, 0.625, 0.03), v3(-0.365, 0.46, 0.06).lerp(v3(-0.36, 0.585, 0.06), w), v3(-0.27, 0.40, 0.29).lerp(v3(-0.49 - sway, 0.76, 0.14), w)]);
    if near < 2 { let r = m.at(v3(0.462, 0.375, 0.045)); let n = if near == 0 { 8 } else { 4 }; cone(g, &r, 0.034, 0.034, 0.13, n, rgb(0xa8986e), 0.); if near == 0 { for y in [-0.005f32, 0.118] { cone(g, &r.at(UP * y), 0.052, 0.052, 0.018, n, rgb(0x74573e), 0.); } } }
    let h = m.at(v3(0., 0.855 + breath, 0.055)).rx(0.06 - 0.12 * hello * (0.5 + 0.5 * sin(t * 0.9))).ry(0.06 * sin(t * 0.6)); wick_head(g, &h, near, coat, t, hello);
    g.who_end();
}
const PATCH: [V3; 5] = [rgb(0x80493d), rgb(0x52646c), rgb(0x9a7f56), rgb(0x636c50), rgb(0x6a5260)];
/// Haunches, belly, feet and the bushy tail.
#[inline(never)]
fn wick_body(g: &mut Gfx, m: &M, near: usize, coat: V3, t: f32) {
    use crate::sculpt::*; let (dark, pale) = (rgb(0x4c3a2e), rgb(0xb49a74));
    let few = [TRUNK[0], TRUNK[2], TRUNK[3], [0.60, 0.015, 0.236, 0.225], TRUNK[7]]; skin(g, m, FURRY, if near < 2 { 12 } else { 5 }, 0, near.min(1), if near == 0 { &TRUNK } else { &few }, &|i| if i == 0 { (dark, dark) } else if i > 5 { (coat * 0.84, pale) } else { (coat, pale) });
    for s in [-1.0f32, 1.] { let o = m.at(v3(0.155 * s, 0., 0.09)).ry(0.3 * s);
        // Haunch, heel and a long flat foot, all in one.
        let (p, r) = ([v3(0., 0.20, -0.02), v3(0.0, 0.10, 0.03), v3(0., 0.052, 0.12), v3(0., 0.04, 0.20), v3(0., 0.035, 0.245)], [0.12, 0.115, 0.078, 0.074, 0.02]); let hue = |i: usize| if i == 0 { coat * 0.9 } else if i == 1 { coat * 0.76 } else { dark };
        if near == 0 { tube(g, &o, OPAQUE, 8, 2, near, &p, &r, 0.75, &hue); } else { tube(g, &o, OPAQUE, 5, 2, near, &[p[0], p[1], p[3], p[4]], &[0.12, 0.115, 0.075, 0.02], 0.75, &hue); }
        if near == 0 { for k in 0..3 { let x = (k as f32 - 1.) * 0.045; tube(g, &o, OPAQUE, 5, 2, near, &[v3(x, 0.035, 0.20), v3(x * 1.1, 0.02, 0.262 - 4. * x * x)], &[0.026, 0.01], 0.8, &|_| rgb(0x6e6052)); } } }
    let w = 0.05 * sin(t * 1.7); tube(g, m, FURRY, 7, 3, near, &[v3(0., 0.17, -0.22), v3(0.02 + 0.5 * w, 0.12, -0.36), v3(0.04 + w, 0.105, -0.46), v3(0.06 + 1.6 * w, 0.125, -0.56), v3(0.07 + 2. * w, 0.15, -0.63)], &[0.085, 0.096, 0.1, 0.074, 0.01], 0.85, &|i| if i < 2 { coat * 0.85 } else { dark });
}
/// Which cloth each stretch of a hoop has, so that no two patches are the same size.
static QUILT: [[u8; 16]; 3] = [[0, 0, 2, 2, 1, 1, 1, 3, 3, 0, 0, 4, 4, 2, 2, 3], [2, 2, 0, 0, 0, 3, 3, 1, 1, 1, 2, 2, 2, 0, 4, 4], [4, 4, 1, 1, 2, 2, 2, 4, 4, 0, 3, 3, 3, 1, 1, 1]];
/// Patches sewn between four hoops round the body, open in front over the belly.
#[inline(never)]
fn waistcoat(g: &mut Gfx, m: &M, near: usize, breath: f32) {
    let n = if near == 0 { 16 } else { 8 }; let trim = rgb(0x4a342c);
    let at = |i: usize, j: f32| { let [y, rx, rz, gap] = HOOPS[i]; let a = gap + j * (TAU - 2. * gap) * recip(n as f32); let (s, c) = (sin(a), cos(a)); let b = if near == 0 { 1. } else { 1.045 } + breath; (m.pt(v3(s * rx * b, y, 0.015 + c * rz * b)), m.dir(v3(s, [-0.2, 0.05, 0.35, 0.6][i], c)).norm()) };
    let quad = |g: &mut Gfx, q: [(V3, V3); 4], c: V3| { if (q[0].0 - g.eye).dot(q[0].1 + q[3].1) > 0. { return; } let v = |g: &Gfx, k: usize| g.vert(q[k].0, q[k].1, c); let (a, b, c, e) = (v(g, 0), v(g, 1), v(g, 2), v(g, 3)); g.tri::<OPAQUE>(a, b, e, false); g.tri::<OPAQUE>(a, e, c, false); };
    for i in 0..3 { for j in 0..n { let x = j as f32; quad(g, [at(i, x), at(i, x + 1.), at(i + 1, x), at(i + 1, x + 1.)], PATCH[QUILT[i][j * 16 / n] as usize]); } }
    if near > 0 { return; }
    // Piping along the hem, the neck and both fronts, lying on the cloth.
    let up = |q: (V3, V3), y: f32| (q.0 + m.y * y + q.1 * 0.005, q.1);
    for i in [0, 3] { for j in 0..n { let (a, b) = (at(i, j as f32), at(i, j as f32 + 1.)); quad(g, [up(a, -0.011), up(b, -0.011), up(a, 0.011), up(b, 0.011)], trim); } }
    for i in 0..3 { for (a, b) in [(0.0f32, 0.17f32), (15.83, 16.)] { quad(g, [up(at(i, a), 0.), up(at(i, b), 0.), up(at(i + 1, a), 0.), up(at(i + 1, b), 0.)], trim); } }
    // Big pale stitches where the rows meet.
    for i in 1..3 { for j in 0..n { let q = at(i, j as f32 + 0.5); if (q.0 - g.eye).dot(q.1) > -0.3 { continue; } let p = m.y * 0.02; let o = q.1.cross(m.y).norm() * 0.006; let c = g.shade(q.0, q.1, rgb(0xb8a88a)); let q = q.0 + q.1 * 0.006; let (a, b, c) = (g.project(q - p, c), g.project(q + p - o, c), g.project(q + p + o, c)); g.tri::<OPAQUE>(a, b, c, false); } }
    for y in [0.36f32, 0.48] { ell(g, &m.at(v3(0.135, y, 0.335 - 0.25 * (y - 0.36))), v3(0.022, 0.022, 0.014), rgb(0xc8a878), 5, 3, 0.); }
}
/// One arm from the shoulder over the elbow to a dark paw.
#[inline(never)]
fn wick_arm(g: &mut Gfx, m: &M, near: usize, coat: V3, p: [V3; 3]) {
    let (dark, d) = (rgb(0x4c3a2e), (p[2] - p[1]).norm()); let s = if p[0].x < 0. { -1. } else { 1. };
    if near > 0 { crate::sculpt::tube(g, m, FURRY, 5, 2, near, &[v3(0.1 * s, 0.69, 0.02), p[0], p[1], p[2] + d * 0.03, p[2] + d * 0.085], &[0.03, 0.09, 0.074, 0.06, 0.012], 0.9, &|i| if i > 2 { dark } else { coat }); return; }
    crate::sculpt::tube(g, m, FURRY, 8, 2, near, &[v3(0.1 * s, 0.69, 0.02), p[0], p[0].lerp(p[1], 0.6), p[1] + d * 0.02, p[1].lerp(p[2], 0.35), p[2] - d * 0.03, p[2] + d * 0.035, p[2] + d * 0.085], &[0.03, 0.088, 0.086, 0.074, 0.066, 0.052, 0.06, 0.012], 0.9, &|i| if i > 4 { dark } else { coat });
    let o = d.cross(v3(0., 0., 1.)).norm(); for k in 0..3 { let k = k as f32 - 1.; let q = p[2] + o * (0.03 * k); crate::sculpt::tube(g, m, OPAQUE, 5, 2, near, &[q + d * 0.03, q + d * 0.085 + o * (0.006 * k), q + d * (0.118 - 0.012 * abs(k)) + o * (0.006 * k)], &[0.026, 0.02, 0.006], 1., &|_| dark); }
}
/// The head in one skin with its muzzle, small round ears, brows like snowdrifts and a tuft the wind has combed for years.
#[inline(never)]
fn wick_head(g: &mut Gfx, h: &M, near: usize, coat: V3, t: f32, hello: f32) {
    use crate::sculpt::*; let (dark, grey, pale) = (rgb(0x4c3a2e), rgb(0xa89e90), rgb(0xb49a74));
    loft(g, FURRY, [&[0, 1, 2, 3, 4, 5, 6, 7][..], &[0, 1, 2, 3, 4, 6, 7], &[0, 2, 4, 7], &[0, 2, 4, 7]][near], [12, 8, 6, 4][near], 3, &mut |i| { let [z, y, rx, ry] = SKULL[i]; let (a, b) = match i { 0..=3 => (coat * 0.74, coat.lerp(pale, 0.7)), 4 => (coat * 0.84, pale.lerp(rgb(0xa07050), 0.45)), 5 => (coat.lerp(grey, 0.35), grey.lerp(pale, 0.3)), _ => (grey, grey * 1.08) }; Ring { c: h.pt(v3(0., y, z)), x: h.x * rx, y: h.y * ry, top: a, low: b } });
    if near > 2 { return; }
    for s in [-1.0f32, 1.] { ell(g, &h.at(v3(0.205 * s, 0.075, -0.04)).rz(-0.8 * s), v3(0.042, 0.045, 0.028), dark, if near == 0 { 8 } else { 4 }, if near == 0 { 5 } else { 3 }, 0.); }
    ell(g, &h.at(v3(0., -0.029, 0.27)), v3(0.042, 0.028, 0.024), rgb(0x2c2224), if near == 0 { 8 } else { 4 }, 3, 0.);
    eyes(g, h, &Eyes { at: v3(0.122, 0.036, 0.162), n: v3(0.55, 0.25, 0.8), r: if near == 0 { (0.036, 0.04) } else { (0.04, 0.044) }, white: v3(0., 0., 0.), iris: rgb(0x46301f), pupil: 0.7, lid: coat, open: 0.78 * blink(t, 3.), slant: 0.18 });
    if near > 1 { return; }
    for s in [-1.0f32, 1.] { let p = [v3(0.04 * s, 0.095 + 0.008 * hello, 0.165), v3(0.085 * s, 0.106 + 0.012 * hello, 0.155), v3(0.145 * s, 0.092 + 0.01 * hello, 0.12), v3(0.205 * s, 0.04, 0.085)]; let white = |_: usize| rgb(0xd0ccc4);
        if near == 0 { tube(g, h, FURRY, 6, 3, near, &p, &[0.012, 0.024, 0.026, 0.004], 0.8, &white); } else { tube(g, h, FURRY, 5, 3, near, &[p[0] + UP * 0.016, v3(0.115 * s, 0.121 + 0.01 * hello, 0.142), p[3] + UP * 0.016], &[0.012, 0.028, 0.004], 0.8, &white); } }
    let w = 0.012 * sin(t * 6.); tube(g, h, FURRY, 5, 3, near, &[v3(-0.07, 0.115, 0.05), v3(-0.02, 0.143, 0.04), v3(0.05, 0.158 + w, 0.01), v3(0.12, 0.152 + 2. * w, -0.02)], &[0.03, 0.045, 0.034, 0.003], 0.75, &|i| if i < 2 { coat } else { grey });
    let u = 0.006 * hello; if near > 0 { stroke(g, h, &[v3(-0.085, -0.076, 0.25), v3(0., -0.104, 0.282), v3(0.085, -0.076, 0.25)], 0.007, v3(0., -0.1, 1.), rgb(0x4a322c)); return; }
    for s in [-1.0f32, 1.] { stroke(g, h, &[v3(0., -0.062, 0.283), v3(0.004 * s, -0.095, 0.268), v3(0.035 * s, -0.108, 0.255), v3(0.07 * s, -0.097 + u, 0.24), v3(0.095 * s, -0.072 + u, 0.225)], 0.007, v3(0.35 * s, -0.1, 1.), rgb(0x4a322c)); ell(g, &h.at(v3(0.0105 * s, -0.114, 0.262)), v3(0.0105, 0.021, 0.01), rgb(0xc8bc9c), 5, 3, 0.); }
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
    let meet = go(CRAG, 7.1, 0., 46.5); g.walk_to(meet, 0.4, 8.); if hint(g).is_none() { return false; } g.press_e(); if g.tale(K) != ASKED { return false; }
    // Asking again too early only gets a kind word.
    g.rest(1.); g.press_e(); if g.tale(K) != ASKED { return false; }
    // Two glides; then a walk through the wind, which must leave us be, and a ride that brings us home with one tail missing.
    for k in 0..2 { if !fly(g, POSTS[k], 25., &|g| g.tales.got[K] >> k & 1 == 1) { return false; } }
    g.rest(3.); let c = WINDS[0]; for x in [-3., 3.] { g.walk_to(c + v3(x, 0., 0.), 0.7, 30.); } if g.tales.n[K] != 0 || g.pos.y > g.world.floor(g.pos.x, g.pos.z) + 1. { return false; }
    if ride(g, 0) < top + 4. || flat(g.pos, TOP) > 1.9 { return false; } g.walk_to(meet, 0.5, 8.); g.press_e(); if g.tale(K) != ASKED { return false; }
    if !fly(g, POSTS[2], 25., &|g| g.tales.got[K] == 7) || g.tale(K) != READY { return false; }
    g.rest(2.); if ride(g, 0) < top + 4. || flat(g.pos, TOP) > 1.9 { return false; } g.walk_to(meet, 0.5, 8.); g.press_e(); if g.tale(K) != DONE { return false; }
    // The gift: high above the summit, and a long glide towards home.
    g.rest(3.); g.walk_to(go(CRAG, 7.2, 0., 49.2), 0.4, 6.); if !fly(g, WINDS[1], 6., &|g| g.tales.n[K] == 2) { return false; } for _ in 0..200 { if g.tales.n[K] == 3 { break; } g.update(1. / 30., &Input::default()); }
    if g.pos.y < top + 9. { return false; } for _ in 0..1200 { let i = g.steer(6., 4.); g.update(1. / 30., &Input { jump: true, ..i }); if g.grounded { break; } }
    g.tale(K) == DONE && g.tales.t[K] > 30. && g.healthy()
}
