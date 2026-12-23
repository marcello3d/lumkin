//! Thistledown: Crumb the baker mole has three hot buns for the three round houses about the green. They steam on the pet's back, and each has to
//! reach a door while it is warm; once they cool, Crumb has fresh ones at once. Afterwards a party table on the green holds a bun every day.
use super::*; use super::tales::*;
const K: usize = THISTLE;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, stand, draw, update, hint, act, mark, goal, ..NOTHING };

/// Crumb, his clay oven, and the table on the green.
pub(super) const CRUMB: V3 = v3(-29.8, 0., 46.8); const OVEN: V3 = v3(-30.1, 0., 48.8); const TABLE: V3 = v3(-36.6, 0., 44.8);
/// The round houses, their doors towards the green, and who lives there: Mallow, Tuft and Bodkin. Then what colour the petals of each roof are.
const HOME: [V3; 3] = [v3(-44., 0., 40.), v3(-36.5, 0., 52.), v3(-34., 0., 32.)]; const FOLKS: [V3; 3] = [v3(-42.13, 0., 39.56), v3(-36.85, 0., 50.11), v3(-33.2, 0., 33.75)];
const PETAL: [V3; 3] = [rgb(0xe0b04c), rgb(0xb48ac4), rgb(0xd27a72)];
/// Seconds the buns stay warm; when they begin to feel cool; how long neighbours are merry; how long a bun flies to its new owner.
const WARM: f32 = 60.; const COOL: f32 = 15.; const MERRY: f32 = 3.; const FLY: f32 = 0.55;

// What the shared state means here. `got`: bits 0 to 2, who has a bun; above that, the day (from 1) on which the party bun was last eaten.
// `t`: seconds of warmth left in the buns on the pet's back. `u`: seconds of merriment left, `at` where the last bun came from.
// `n`: bits 0 and 1, who took that bun (3 when all are laughing about cold ones); above that, what is said next.
fn left(g: &Game) -> usize { 3 - (g.tales.got[K] & 7).count_ones() as usize }
fn has(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn carries(g: &Game) -> bool { g.tales.step[K] == ASKED }
fn hot(g: &Game) -> bool { carries(g) && g.tales.t[K] > 0. }
fn feast(g: &Game) -> bool { g.tales.step[K] == DONE && g.tales.got[K] >> 3 != g.days + 1 }
fn talk(g: &mut Game, lines: [&'static str; 3]) { let n = g.tales.n[K]; g.tales.n[K] = n & 3 | ((n >> 2) + 1) % 3 << 2; g.tell(lines[(n >> 2) as usize % 3]); }
/// The height of a petal roof above the ground, `d` metres from its middle.
fn slope(d: f32) -> f32 { 2.5 - 0.68 * d }

fn collide(w: &World, p: &mut V3) {
    for (c, r, h) in [(CRUMB, 0.45, 1.4), (OVEN, 0.8, 1.), (TABLE, 0.95, 0.5), (FOLKS[0], 0.4, 1.1), (FOLKS[1], 0.4, 1.1), (FOLKS[2], 0.4, 1.1), (HOME[0], 1.35, 1.2), (HOME[1], 1.35, 1.2), (HOME[2], 1.35, 1.2)] {
        let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 && p.y < w.floor(c.x, c.z) + h { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } }
}
/// The roofs carry a pet that glides down onto them, and so does the table.
fn stand(w: &World, p: V3) -> Option<f32> {
    for c in HOME { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < 2.2 { let y = w.floor(c.x, c.z) + slope(sqrt(d)); return if p.y > y - 0.35 { Some(y) } else { None }; } }
    let (dx, dz) = (p.x - TABLE.x, p.z - TABLE.z); let y = w.floor(TABLE.x, TABLE.z) + 0.62; if dx * dx + dz * dz < 0.9 && p.y > y - 0.2 { Some(y) } else { None }
}
/// Riding is welcome while the buns are on their way, so here E works from Gale's back too.
fn hint(g: &Game) -> Option<&'static str> {
    let step = g.tales.step[K]; if g.mount && step == DONE { return None; }
    if g.by(CRUMB, 2.1) { return Some(if carries(g) && !hot(g) { "E: get hot buns" } else { "E: talk to Crumb" }); }
    for k in 0..3 { if g.by(FOLKS[k], 2.1) { return if carries(g) && !has(g, k) { Some("E: give a bun") } else if g.mount { None } else { Some("E: say hello") }; } }
    if feast(g) && g.by(TABLE, 2.1) { Some("E: eat a party bun") } else { None }
}
fn act(g: &mut Game) {
    let step = g.tales.step[K];
    if g.by(CRUMB, 2.1) {
        g.face(CRUMB);
        match step {
            NEW => { load(g); g.tale_ask(K, "3 hot buns! One for each round house?"); }
            // Fresh ones whenever they are asked for: nobody has to run with buns that are nearly cold.
            ASKED => { let line = if !hot(g) { "No worry! Here, all hot again!" } else if g.tales.t[K] < WARM - 8. { "Here, fresh from the oven! Run!" } else { "Off you go! Look for petal roofs" }; load(g); g.tell(line); }
            READY => { g.tale_end(K, "Hooray! A party table for all of us!"); g.tales.u[K] = MERRY; g.tales.n[K] = 3; let q = v3(TABLE.x, g.world.floor(TABLE.x, TABLE.z) + 1.2, TABLE.z); for c in PETAL { g.burst(q, 10, c, 2.2); } }
            _ => talk(g, ["The table has a new bun every day!", "Hot buns make warm friends", "My nose always knows when they are done"]),
        } return;
    }
    if let Some(k) = (0..3).find(|k| g.by(FOLKS[*k], 2.1)) {
        g.face(FOLKS[k]);
        if step == ASKED && !has(g, k) {
            if !hot(g) { g.tales.u[K] = MERRY; g.tales.n[K] |= 3; g.tell("Hihi, a cold one! Crumb has hot buns"); return; }
            let q = back(g).t + v3(0., 0.2, 0.); let s = &mut g.tales; s.at[K] = q; s.u[K] = MERRY; s.n[K] = s.n[K] & !3 | k as u8; g.tale_got(K, k as u8, q, PETAL[k]); g.squash = 0.15;
            if left(g) == 0 { g.tales.t[K] = 0.; g.tale_ready(K, "Everyone has a bun! Go tell Crumb"); } else { g.tell(["Ooh, still steaming! Thank you!", "It smells like a sunny morning!", "Hot hot hot! Just how I like it!"][k]); } return;
        }
        match step { NEW => g.tell(["Sniff... buns? Crumb is by the windmill", "Crumb the baker needs quick paws!", "My tummy hums. Is Crumb baking?"][k]), DONE => talk(g, ["What a lovely party!", "Come and dance with us!", "Crumb says you run like the wind"]), _ => g.tell("Mmmh! Mmmh-mmh! (mouth full)") } return;
    }
    if feast(g) && !g.mount && g.by(TABLE, 2.1) { g.face(TABLE); g.tales.got[K] = 7 | (g.days + 1) << 3; g.set(Act::Eat); g.tell("Yum! Tomorrow there is a new one"); }
}
/// As many hot buns as there are neighbours still waiting.
fn load(g: &mut Game) { g.tales.t[K] = WARM; g.happy = 1.5; g.squash = 0.2; let q = back(g).t + v3(0., 0.3, 0.); g.burst(q, 8, rgb(0xfff4e0), 0.9); for i in 0..left(g) { g.synth.play(Tone::Blip, 300. + 90. * i as f32, -300., 0.1, 0.18); } }
/// The nearest neighbour who still waits for a bun.
fn next(g: &Game) -> Option<V3> { let mut best = (1e9f32, None); for k in 0..3 { if !has(g, k) { let d = v3(FOLKS[k].x - g.pos.x, 0., FOLKS[k].z - g.pos.z); let d = d.dot(d); if d < best.0 { best = (d, Some(FOLKS[k])); } } } best.1 }
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    match g.tales.step[K] {
        NEW => Some((CRUMB, "Say hello to Crumb the baker")),
        ASKED => Some(match next(g) { Some(p) if hot(g) => (p, "Take a hot bun to a round house"), _ => (CRUMB, "Crumb has fresh hot buns") }),
        READY => Some((CRUMB, "Tell Crumb the good news")),
        _ => None,
    }
}
fn update(g: &mut Game, dt: f32) {
    if g.tales.u[K] > 0. { g.tales.u[K] = (g.tales.u[K] - dt).max(0.); }
    if !hot(g) { return; }
    let was = g.tales.t[K]; let now = (was - dt).max(0.); g.tales.t[K] = now;
    if was > COOL && now <= COOL { g.tell("The buns are cooling! Quick, quick!"); }
    if now < COOL && now > 0. && now as i32 != was as i32 { g.synth.play(Tone::Blip, 520., 0., 0.05, 0.12); }
    if now == 0. { g.tales.u[K] = MERRY; g.tales.n[K] |= 3; g.tell("Hihi, all cold! Crumb bakes new ones"); for n in [4usize, 2, 1] { g.synth.play(Tone::Chime, SCALE[n], 0., 0.4, 0.12); } }
}

// ---- drawing ----
/// The place on the pet's back where the buns lie.
fn back(g: &Game) -> M {
    let k = stage_scale(g.stage); let up = if g.mount { 1.16 + 0.07 * abs(sin(g.walk)) * g.speed } else { 0.03 * abs(sin(g.walk)) * g.speed };
    let m = M::trans(g.pos + v3(0., up, 0.)).ry(g.yaw); m.at(v3(0., if g.mount { 0.47 } else { 0.8 }, -0.12) * k).scale(v3(k, k, k))
}
/// A round bun, floury on top. `warm` from 0 to 1.
fn bun(g: &mut Gfx, m: &M, warm: f32, night: f32) {
    let c = rgb(0xa89074).lerp(rgb(0xd8924a), warm); let lit = 0.05 + 0.12 * night; ell(g, m, v3(0.175, 0.12, 0.175), c, 7, 4, lit); ell(g, &m.at(v3(0., 0.06, 0.)), v3(0.115, 0.08, 0.115), c.lerp(rgb(0xfff2dc), 0.6), 5, 3, lit);
}
/// Wisps of steam: fewer and thinner as `k` goes from 1 to 0.
fn steam(g: &mut Gfx, p: V3, k: f32, size: f32, t: f32) {
    let c = g.env.horizon.lerp(rgb(0xffffff), 0.6).mulv(g.env.sky_amb * 0.6 + v3(0.4, 0.4, 0.4)); let n = 1 + (k * 3.9) as usize;
    for i in 0..n { let a = t * 0.8 + i as f32 / n as f32; let a = a - floor(a); let q = p + v3(0.07 * sin(t * 2.3 + i as f32 * 2.), a * 0.75 * size, 0.07 * cos(t * 1.9 + i as f32)); let s = g.project(q, c); if s.w == 0. { continue; }
        let r = size * (0.08 + 0.13 * a) * (0.6 + 0.4 * k) * smooth(1., 0.6, a) * g.focal * s.w * (1. / (65000. * NEAR)); if r > 0.7 && s.x > -r && s.x < W as f32 + r { g.disc(s.x, s.y, r.min(12. * SF), c, 2, s.w as u16); } }
}
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let t = s.t; let step = s.tales.step[K]; let flat = |g: &Gfx, p: V3| { let (x, z) = (p.x - g.eye.x, p.z - g.eye.z); x * x + z * z }; let put = |g: &Gfx, c: V3| v3(c.x, s.world.seat(g, v3(c.x, s.world.floor(c.x, c.z), c.z)), c.z);
    let mid = REGIONS[K].at; let turn = |p: V3| atan2(mid.x - p.x, mid.z - p.z); let merry = s.tales.u[K]; let last = (s.tales.n[K] & 3) as usize;
    for k in 0..3 {
        let d = flat(g, HOME[k]); if d < 3600. && d > 2.6 { let p = put(g, HOME[k]); if g.sees(p + v3(0., 1.2, 0.), 2.) {
            // A house that stands between the camera and the pet shows only the foot of its wall.
            let (a, b) = (v3(s.pos.x - g.eye.x, 0., s.pos.z - g.eye.z), v3(p.x - g.eye.x, 0., p.z - g.eye.z)); let f = a.dot(b) * recip(a.dot(a).max(0.01)); let o = b - a * f;
            if f > 0. && f < 0.95 && o.dot(o) < 3.4 && s.pos.y < p.y + 1.3 && d < 100. { prism(g, &M::trans(p - v3(0., 0.4, 0.)).ry(turn(p)), 1.1, 1.1, 0.6, 9, rgb(0xa88c6c), 0., crate::tex::STONE); } else { house(g, &M::trans(p).ry(turn(p)), PETAL[k], d, night); } } }
        let d = flat(g, FOLKS[k]); if d > 2500. { continue; } let p = put(g, FOLKS[k]); if !g.sees(p + v3(0., 0.6, 0.), 0.9) { continue; }
        // They look at whoever is near, reach out for a bun, hop when they get one, and shake with laughter over cold ones.
        let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(9., 6., to.len()); let out = turn(p); let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
        let fun = if merry > 0. && (last == 3 || last == k) { smooth(0., 0.6, merry) } else { 0. }; let hop = fun * if last == 3 { 0.05 * abs(sin(t * 13. + k as f32)) } else { 0.2 * abs(sin(t * 6.)) };
        let got = has(s, k); let fly = got && last == k && merry > MERRY - FLY && step < DONE; let hold = got && !fly && step < DONE;
        let wave = if step == DONE { smooth(16., 11., to.len()) } else if carries(s) && !got { near } else { 0. };
        folk(g, &M::trans(p + v3(0., hop, 0.)).ry(yaw), k, d, wave, hold, night, t + k as f32 * 1.7);
        if carries(s) && !got && hot(s) { g.glow(p + v3(0., 1.55 + 0.08 * sin(t * 4.), 0.), 0.3, rgb(0xffb050)); }
        if fly { let f = clamp((MERRY - merry) / FLY, 0., 1.); let q = s.tales.at[K].lerp(p + v3(0., 0.55, 0.), f) + v3(0., 2.4 * f * (1. - f), 0.); bun(g, &M::trans(q).rx(f * 6.), 1., night); }
    }
    let d = flat(g, CRUMB); if d < 3600. { let p = put(g, CRUMB); if g.sees(p + v3(0., 0.7, 0.), 1.2) { crumb(s, g, p, d, night); } }
    let d = flat(g, OVEN); if d < 2500. { let p = put(g, OVEN); if g.sees(p + v3(0., 0.6, 0.), 1.4) { oven(g, &M::trans(p).ry(atan2(CRUMB.x - p.x - 1.2, CRUMB.z - p.z)), d, night, t); } }
    let d = flat(g, TABLE); if d < 2500. { let p = put(g, TABLE); if g.sees(p + v3(0., 0.8, 0.), 2.2) { table(s, g, p, d, night); } }
    // The buns on the pet's back, bouncing a little behind every jump, and six sparks over its head that go out one by one, ten seconds each.
    if carries(s) && s.room == 0 {
        let m = back(s); let n = left(s); let warm = s.tales.t[K] / WARM; let lag = clamp(-s.vel.y * 0.02, -0.02, 0.09);
        for i in 0..n { let q = if n == 1 { v3(0., 0., 0.) } else if i == 2 { v3(0., 0.19 + lag, 0.) } else { v3(0., lag * 0.5, 0.165 - 0.33 * i as f32) }; bun(g, &m.at(q).ry(i as f32).rz(0.06 * sin(s.walk * 2. + i as f32)), smooth(0., 0.4, warm), night); }
        if hot(s) {
            steam(g, m.pt(v3(0., if n > 2 { 0.3 } else { 0.14 }, 0.)), warm, 1., t);
            let top = s.pos + v3(0., if s.mount { 2.75 } else { 1.72 }, 0.); let lit = (s.tales.t[K] * 0.1) as i32; for i in 0..6 { let on = i < lit || i == lit && (warm > 0.25 || t * 3. - floor(t * 3.) < 0.6); g.dot(top + g.rt * ((i as f32 - 2.5) * 0.15), 2, if on { rgb(0xffc060).lerp(rgb(0xff7040), 1. - warm) } else { rgb(0x4a4668) }); }
        }
    }
}
/// A round cottage under one big flower: a plaster wall, a ring of petals for a roof, and a yellow bud for a chimney.
fn house(g: &mut Gfx, m: &M, c: V3, d: f32, night: f32) {
    let wall = rgb(0xeadfc8); let bud = rgb(0xe8c86a); let near = d < 24. * 24.;
    if d > 38. * 38. { prism(g, &m.at(v3(0., -0.3, 0.)), 1.15, 1.2, 1.9, 5, wall, 0., crate::tex::STONE); cone(g, &m.at(v3(0., 1.4, 0.)), 1.75, 0.05, 1.1, 5, c, 0.); return; }
    prism(g, &m.at(v3(0., -0.4, 0.)), 1.1, 1.16, 2.1, if near { 9 } else { 6 }, wall, 0., crate::tex::STONE);
    let n = if near { 7 } else { 5 }; let ink = |g: &Gfx, p: V3, a: f32, c: V3| { let q = m.pt(p); let s = g.shade(q, m.dir(v3(0.6 * sin(a), 0.8, 0.6 * cos(a))), c); g.project(q, s) };
    let top = ink(g, v3(0., 2.5, 0.), 0., c * 1.1);
    for i in 0..n {
        // A petal: broad in the middle, raised along its vein, its tip hanging over the wall.
        let w = PI / n as f32; let a = (i as f32 * 2. + 1.) * w; let at = |r: f32, a: f32, y: f32| v3(r * sin(a), y, r * cos(a)); let c = if i & 1 == 0 { c } else { c * 0.9 };
        let (l, r) = (ink(g, at(1.22, a - w, 1.62), a - w, c * 0.72), ink(g, at(1.22, a + w, 1.62), a + w, c * 0.72)); let (v, e) = (ink(g, at(1.05, a, 1.92), a, c * 1.08), ink(g, at(1.72, a, 1.34), a, c.lerp(wall, 0.35)));
        g.tri::<OPAQUE>(top, l, v, false); g.tri::<OPAQUE>(top, v, r, false); g.tri::<OPAQUE>(l, e, v, false); g.tri::<OPAQUE>(v, e, r, false);
    }
    ell(g, &m.at(v3(0., 2.52, 0.)), v3(0.24, 0.2, 0.24), bud, 6, 3, 0.1);
    let lit = 0.12 + 0.8 * night; ell(g, &m.at(v3(0., 0.55, 1.05)), v3(0.42, 0.72, 0.12), rgb(0x7a553a), 7, 4, 0.);
    if near { ell(g, &m.at(v3(0.24, 0.55, 1.17)), v3(0.05, 0.05, 0.05), bud, 4, 3, 0.2); for x in [-1.0f32, 1.0] { ell(g, &m.at(v3(0.78 * x, 1.0, 0.8)).ry(-0.77 * x), v3(0.2, 0.2, 0.08), rgb(0xffd488), 6, 3, lit); } }
}
/// One of the three neighbours: a small pear-shaped body for all, and for each its own colours and its own ears, crest or tail.
pub(super) fn folk(g: &mut Gfx, m: &M, k: usize, d: f32, wave: f32, hold: bool, night: f32, t: f32) {
    let (coat, pale, trim) = [(rgb(0x8aa05e), rgb(0xe8e2b8), rgb(0x5f8248)), (rgb(0xa892bc), rgb(0xf0e6ec), rgb(0xf4ecf4)), (rgb(0xbe7850), rgb(0xf2d6a8), rgb(0x7f4a3c))][k]; let lit = 0.06 * night;
    if d > 400. { ell(g, &m.at(v3(0., 0.42, 0.)), v3(0.28, 0.44, 0.26), coat, 5, 3, lit); if d < 1000. { ell(g, &m.at(v3(0., 0.92, 0.)), v3(0.22, 0.14, 0.2), trim, 4, 3, lit); } return; }
    let near = d < 100.; let b = 0.012 * sin(t * 2.2); if near { shadow(g, m.t + v3(0., 0.05, 0.), 0.42, 0.8); }
    ell(g, &m.at(v3(0., 0.32, 0.)), v3(0.27 + b, 0.32, 0.25 + b), coat, 7, 4, lit); ell(g, &m.at(v3(0., 0.29, 0.14)), v3(0.18 + b, 0.23, 0.17 + b), pale, 7, 4, lit);
    let h = m.at(v3(0., 0.71 + b, 0.02)).rz(0.08 * sin(t * 1.1)); ell(g, &h, v3(0.27, 0.225, 0.24), coat * 1.06, 7, 4, lit); ell(g, &h.at(v3(0., -0.07, 0.155)), v3(0.155, 0.105, 0.14), pale, 6, 4, lit); if near { ell(g, &h.at(v3(0., -0.02, 0.29)), v3(0.04, 0.028, 0.025), rgb(0x5a3a40), 4, 3, 0.); }
    let shut = t * 0.27 - floor(t * 0.27) < 0.04;
    for x in [-1.0f32, 1.0] {
        let e = h.at(v3(0.125 * x, 0.04, 0.2)); ell(g, &e, v3(0.042, if shut { 0.01 } else { 0.058 }, 0.035), rgb(0x211a2c), 5, 3, 0.); if !shut && near { g.dot(e.pt(v3(0.012, 0.024, 0.04)), 1, rgb(0xfffaf0)); }
        if near { ell(g, &m.at(v3(0.13 * x, 0.03, 0.1)), v3(0.09, 0.045, 0.13), coat * 0.75, 4, 3, lit); }
        // Both hands round a bun, or one of them up to wave.
        let a = if hold { 1.25 } else { 0.25 }; let up = if x > 0. { wave * (2.1 + 0.4 * sin(t * 8.)) } else { 0. }; let q = m.at(v3(0.22 * x, 0.5, 0.06)).rz(x * if hold { -0.45 } else { 0.4 + up }).rx(-a); ell(g, &q.at(v3(0., -0.13, 0.)), v3(0.05, 0.15, 0.055), coat * 0.92, 4, 3, lit);
        match k {
            0 => { let l = h.at(v3(0.2 * x, 0.12, -0.02)).rz(-x * (0.95 + 0.08 * sin(t * 1.9 + x))); ell(g, &l.at(v3(0., 0.2, 0.)), v3(0.11, 0.25, 0.035), trim, 6, 3, lit); if near { ell(g, &l.at(v3(0., 0.17, 0.025)), v3(0.045, 0.17, 0.03), pale * 0.95, 4, 3, lit); } }
            1 => {}
            _ => { let l = h.at(v3(0.1 * x, 0.18, 0.04)).rz(-x * 0.4).rx(0.12 * sin(t * 2.4 + x)); cone(g, &l, 0.022, 0.016, 0.22, 3, trim, lit); ell(g, &l.at(v3(0., 0.25, 0.)), v3(0.055, 0.055, 0.055), rgb(0xecc05c), 4, 3, lit + 0.15); }
        }
    }
    match k {
        // A crest of thistledown that stirs in every breath of wind.
        1 => for i in 0..5 { let a = (i as f32 - 2.) * 0.42 + 0.06 * sin(t * 1.7 + i as f32); let l = h.at(v3(0., 0.12, -0.03)).rz(a); ell(g, &l.at(v3(0., 0.24, 0.)), v3(0.075, 0.2, 0.09), if i & 1 == 0 { trim } else { rgb(0xc78ad0) }, 5, 3, lit + 0.08); },
        2 => for i in 0..3 { let j = i as f32; let l = m.at(v3(0.04 * sin(t * 1.5) * j, 0.16 + 0.17 * j, -0.26 - 0.09 * j * (2.2 - j))); ell(g, &l, v3(0.13, 0.12, 0.13) * (1. - 0.14 * j), if i & 1 == 0 { trim } else { pale }, 5, 3, lit); },
        _ => {}
    }
    if hold { bun(g, &m.at(v3(0., 0.42, 0.34)), 1., night); }
}
/// Crumb: a stout mole in soft taupe with broad pink paws, a long snout white with flour, an apron, and a baker's cap that has risen like dough.
pub(super) fn crumb(s: &Game, g: &mut Gfx, p: V3, d: f32, night: f32) {
    let t = s.t; let step = s.tales.step[K]; let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(9., 6., to.len()); let out = -2.0; let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
    let glad = if step >= READY { abs(sin(t * 4.)) * 0.09 * near } else { 0. }; let b = 0.018 * sin(t * 2.); let m = M::trans(p + v3(0., glad, 0.)).ry(yaw); let lit = 0.06 * night;
    let (coat, pink, linen, flour) = (rgb(0x8d7a88), rgb(0xe0a294), rgb(0xe9e0cc), rgb(0xfbf5ea));
    if d > 625. { ell(g, &m.at(v3(0., 0.45, 0.)), v3(0.4, 0.5, 0.38), coat, 5, 3, lit); ell(g, &m.at(v3(0., 1.08, 0.)), v3(0.27, 0.17, 0.27), flour, 5, 3, lit); return; }
    shadow(g, p + v3(0., 0.05, 0.), 0.58, 0.9);
    fur(g, &m.at(v3(0., 0.42, 0.)), v3(0.4 + b, 0.44, 0.37 + b), coat, 8, 5, lit); ell(g, &m.at(v3(0., 0.36, 0.16)), v3(0.3 + b, 0.34, 0.28 + b), linen, 7, 5, lit);
    let h = m.at(v3(0., 0.84 + b, 0.06)).rz(0.06 * sin(t * 0.9)); fur(g, &h, v3(0.31, 0.26, 0.29), coat * 1.08, 8, 5, lit);
    // The snout sniffs at whatever comes near.
    let n = h.at(v3(0., -0.05, 0.2)).rx(-0.12 + 0.05 * sin(t * 5.) * near); ell(g, &n.at(v3(0., 0., 0.12)), v3(0.13, 0.11, 0.22), coat.lerp(pink, 0.55), 6, 4, lit); ell(g, &n.at(v3(0., 0.025, 0.27)), v3(0.095, 0.085, 0.1), flour, 6, 4, lit + 0.1); ell(g, &n.at(v3(0., -0.005, 0.36)), v3(0.045, 0.04, 0.035), pink * 0.95, 5, 3, lit);
    let shut = t * 0.29 - floor(t * 0.29) < 0.04;
    for x in [-1.0f32, 1.0] {
        ell(g, &h.at(v3(0.165 * x, 0.065, 0.215)), v3(0.075, 0.085, 0.06), flour * 0.92, 5, 3, lit); let e = h.at(v3(0.165 * x, 0.06, 0.262)); ell(g, &e, v3(0.042, if shut { 0.01 } else { 0.055 }, 0.03), rgb(0x1f1828), 5, 3, 0.); if !shut && d < 200. { g.dot(e.pt(v3(0.012, 0.022, 0.035)), 1, rgb(0xfffaf0)); }
        ell(g, &m.at(v3(0.18 * x, 0.04, 0.16)), v3(0.13, 0.06, 0.19), pink * 0.85, 5, 3, lit);
    }
    cone(g, &h.at(v3(0., 0.17, -0.03)), 0.235, 0.25, 0.1, 7, linen, lit); ell(g, &h.at(v3(0.03, 0.36, -0.05)).rz(-0.15), v3(0.32 + b, 0.17, 0.31 + b), flour, 7, 4, lit);
    // While he has buns to give he holds them out on a board; otherwise he waves.
    let tray = step == NEW || carries(s) && !hot(s); let wave = near * (1.9 + 0.35 * sin(t * 7.));
    for x in [-1.0f32, 1.0] { let a = if tray { m.at(v3(0.33 * x, 0.56, 0.08)).rx(-1.2) } else { m.at(v3(0.35 * x, 0.58, 0.06)).rz(x * (0.35 + if x > 0. { wave } else { 0. })) }; ell(g, &a.at(v3(0., -0.13, 0.)), v3(0.075, 0.17, 0.08), coat * 0.95, 5, 3, lit); ell(g, &a.at(v3(0., -0.31, 0.02)), v3(0.1, 0.09, 0.05), pink, 5, 3, lit); }
    if tray { let b = m.at(v3(0., 0.47, 0.56)); cone(g, &square(&b, 0.36, 0.17), 1., 1., 0.035, 4, rgb(0xa27a4e), lit); for i in 0..3 { bun(g, &b.at(v3((i as f32 - 1.) * 0.23, 0.1, 0.)).scale(v3(0.72, 0.8, 0.72)), 1., night); } steam(g, b.pt(v3(0., 0.2, 0.)), 0.7, 0.8, t); }
    if step == NEW || step == READY || tray { g.glow(p + v3(0., 1.8 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
}
/// The oven: a dome of clay with a fire in its mouth and a stub of chimney.
fn oven(g: &mut Gfx, m: &M, d: f32, night: f32, t: f32) {
    let clay = rgb(0xb98a6c); if d > 625. { ell(g, &m.at(v3(0., 0.3, 0.)), v3(0.75, 0.75, 0.75), clay, 5, 3, 0.); return; }
    ell(g, &m.at(v3(0., 0.2, 0.)), v3(0.76, 0.84, 0.76), clay, 9, 5, 0.); cone(g, &m.at(v3(0., 0.85, -0.2)), 0.16, 0.13, 0.5, 5, clay * 0.8, 0.);
    ell(g, &m.at(v3(0., 0.4, 0.6)), v3(0.34, 0.3, 0.17), clay * 1.15, 7, 3, 0.); let f = 0.5 + 0.1 * sin(t * 9.) + 0.08 * sin(t * 14.3); ell(g, &m.at(v3(0., 0.39, 0.7)), v3(0.23, 0.2, 0.1), rgb(0x40221a), 6, 3, 0.2); ell(g, &m.at(v3(0., 0.31, 0.77)), v3(0.15, 0.09 + 0.05 * f, 0.05), rgb(0xffa040), 5, 3, 0.9);
    g.glow(m.pt(v3(0., 0.4, 0.8)), 0.7, rgb(0xff8830) * (f * (0.25 + 0.4 * night))); steam(g, m.pt(v3(0., 1.4, -0.2)), 1., 1.7, t * 0.5);
}
/// The table on the green: bare wood, until there is something to celebrate.
fn table(s: &Game, g: &mut Gfx, p: V3, d: f32, night: f32) {
    let t = s.t; let party = s.tales.step[K] == DONE; let near = d < 400.; let m = M::trans(p).ry(0.86); let wood = rgb(0x94714e); let n = if near { 10 } else { 6 };
    prism(g, &m.at(v3(0., -0.2, 0.)), 0.3, 0.2, 0.75, 5, wood * 0.85, 0., crate::tex::STONE); cone(g, &m.at(v3(0., 0.52, 0.)), 0.9, 0.95, 0.08, n, wood, 0.); if !party { return; }
    cone(g, &m.at(v3(0., 0.38, 0.)), 1.06, 0.97, 0.24, n, rgb(0xf0e4d2), 0.05 * night); cone(g, &m.at(v3(0., 0.625, 0.)), 0.42, 0.4, 0.01, n, rgb(0xc890b8), 0.05 * night);
    if feast(s) { let b = m.at(v3(0., 0.76, 0.)); bun(g, &b.scale(v3(1.3, 1.3, 1.3)), 1., night); steam(g, b.t + v3(0., 0.12, 0.), 0.7, 0.8, t); }
    if near { for i in 0..3 { let a = i as f32 * 2.09 + 0.5; cone(g, &m.at(v3(0.66 * sin(a), 0.62, 0.66 * cos(a))), 0.06, 0.085, 0.15, 5, PETAL[i], 0.05); } }
    // Flags in the colours of the three roofs, and paper lights that glow at night.
    let ends = [m.pt(v3(-1.7, 0., -0.5)), m.pt(v3(1.7, 0., -0.5))]; for e in ends { prism(g, &M::trans(v3(e.x, s.world.floor(e.x, e.z) - 0.2, e.z)), 0.06, 0.045, 2.5, if near { 5 } else { 3 }, wood, 0., crate::tex::STONE); }
    let rope = |k: f32| { let q = ends[0].lerp(ends[1], k); v3(q.x, p.y + 2.2 - 1.8 * k * (1. - k), q.z) }; let side = m.dir(v3(1., 0., 0.)); let face = m.dir(v3(0., 0., 1.));
    for i in 0..7 { let k = (i as f32 + 0.5) / 7.; let q = rope(k); let w = face * (0.09 * sin(t * 2.6 + i as f32)); let c = PETAL[i % 3]; let ink = |g: &Gfx, p: V3, c: V3| { let c = g.shade(p, v3(face.x, 0.5, face.z), c); g.project(p, c.lerp(g.fog(p, PETAL[i % 3]), 0.1 + 0.2 * night)) };
        let (a, b, e) = (ink(g, q - side * 0.19, c * 1.1), ink(g, q + side * 0.19, c * 1.1), ink(g, q - v3(0., 0.36, 0.) + w, c * 0.85)); g.tri::<OPAQUE>(a, b, e, false); if night > 0.2 && i & 1 == 0 { g.glow(q, 0.4, rgb(0xffc070) * (0.55 * night)); } }
}
fn mark(s: &Game, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let (x, y) = at(CRUMB.x, CRUMB.z); if all { g.rect(x - 1, y - 1, 3, 3, ink); g.rect(x, y, 1, 1, rgb(0xfbf5ea)); return; } let on = |x: i32, y: i32| (4..134).contains(&x) && (5..131).contains(&y);
    for k in 0..3 { let (x, y) = at(HOME[k].x, HOME[k].z); if !on(x, y) { continue; } g.rect(x - 3, y - 3, 7, 7, ink); g.rect(x - 2, y - 2, 5, 3, PETAL[k]); g.rect(x - 1, y + 1, 3, 2, rgb(0xeadfc8)); if carries(s) && !has(s, k) { g.rect(x - 1, y - 6, 3, 2, rgb(0xffc060)); } }
    if on(x, y) { g.rect(x - 2, y - 3, 5, 6, ink); g.rect(x - 1, y - 2, 3, 2, rgb(0xfbf5ea)); g.rect(x - 1, y, 3, 2, rgb(0xb09aa8)); }
    if s.tales.step[K] == DONE { let (x, y) = at(TABLE.x, TABLE.z); if on(x, y) { g.rect(x - 2, y - 2, 4, 4, ink); g.rect(x - 1, y - 1, 2, 2, rgb(0xd8924a)); } }
}

/// Plays the whole story the way a child would and says whether it can be finished: first on foot, letting the buns go cold once, then on Gale.
pub fn try_it(g: &mut Game) -> bool {
    for ride in [false, true] {
        g.setup_tale(K, -34., 41.); if ride { g.steed = v3(-32., g.world.floor(-32., 42.), 42.); g.steed_to = g.steed; if !g.walk_to(g.steed, 1.5, 10.) { return false; } g.press_e(); if !g.mount { return false; } }
        let e = |g: &mut Game, c: V3| { let ok = g.walk_to(c, 1.8, 30.); if ok { g.press_e(); } ok };
        if !e(g, CRUMB) || g.tale(K) != ASKED || g.mount != ride { return false; }
        if !e(g, FOLKS[1]) || g.tales.got[K] != 2 { return false; }
        if !ride {
            // Dawdling: the buns go cold, the neighbour only laughs, and Crumb has new ones.
            if !g.walk_to(TABLE, 1.8, 20.) { return false; } g.rest(WARM); if hot(g) || g.tale(K) != ASKED { return false; }
            if !e(g, FOLKS[0]) || g.tales.got[K] != 2 { return false; } if !e(g, CRUMB) || !hot(g) { return false; }
        }
        for k in [0, 2] { if !e(g, FOLKS[k]) || !has(g, k) { return false; } } if g.tale(K) != READY { return false; }
        if !e(g, CRUMB) || g.tale(K) != DONE || g.mount != ride { return false; }
        // The party bun, once a day. A rider hops off first.
        if !g.walk_to(TABLE, 1.8, 20.) { return false; } if ride { g.press_e(); if g.mount || !g.walk_to(TABLE, 1.8, 10.) { return false; } }
        let was = g.tummy; if !feast(g) { return false; } g.press_e(); g.rest(3.); if g.tummy < (was + 0.2).min(0.98) || hint(g) == Some("E: eat a party bun") { return false; }
        // Any keys at all, all over the green.
        for _ in 0..400 { let b = g.rng.next() >> 8; let i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [1., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 3 == 0, action: b >> 6 & 3 == 0, ..Default::default() }; for _ in 0..7 { g.update(1. / 30., &i); if !g.healthy() { return false; } } }
    }
    g.tale(K) == DONE
}
