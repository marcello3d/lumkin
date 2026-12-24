//! Thistledown: Crumb the baker mole has three hot buns for the three round houses about the green. They steam on the pet's back, and each has to
//! reach a door while it is warm; once they cool, Crumb has fresh ones at once. Afterwards a party table on the green holds a bun every day.
use super::*; use super::tales::*; use crate::sculpt;
// The words themselves are in `story/story.json`, under "lines", as thistle.NAME.
use crate::story::said::thistle::{ASK, COLD, FRESH, GO, THANKS, ALL_WELL, LAMP, MOTH, ROOMY, NIGHT, SNOW, SAPLING, TREE, KITE, FLOUR, PLASTER, HUNGRY, MOUTHFUL, M_LAMP, M_NIGHT, M_BUN, M_DOOR, M_NOON, M_WAKE, T_LAMP, T_NIGHT, T_DANCE, T_DAWN, T_FLUFF, T_SOUP, B_NUTS, B_GATE, B_DOUGH, B_KIND, B_BUN, B_SHAWL};
const K: usize = THISTLE;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, collide, stand, draw, update, hint, act, mark, goal, ..NOTHING };

/// Crumb, his clay oven, and the table on the green.
pub(super) const CRUMB: V3 = go(THISTLE, -29.8, 0., 46.8); const OVEN: V3 = go(THISTLE, -30.1, 0., 48.8); const TABLE: V3 = go(THISTLE, -36.6, 0., 44.8);
/// The round houses, their doors towards the green, and who lives there: Mallow, Thimble and Bodkin. Then what colour the petals of each roof are.
const HOME: [V3; 3] = [go(THISTLE, -44., 0., 40.), go(THISTLE, -36.5, 0., 52.), go(THISTLE, -34., 0., 32.)]; pub(super) const FOLKS: [V3; 3] = [go(THISTLE, -42.13, 0., 39.56), go(THISTLE, -36.85, 0., 50.11), go(THISTLE, -33.2, 0., 33.75)];
const PETAL: [V3; 3] = [rgb(0xe0b04c), rgb(0xb48ac4), rgb(0xd27a72)];
/// Seconds the buns stay warm; when they begin to feel cool; how long neighbours are merry; how long a bun flies to its new owner.
const WARM: f32 = 60.; const COOL: f32 = 15.; const MERRY: f32 = 3.; const FLY: f32 = 0.55;

// What the shared state means here. `got`: bits 0 to 2, who has a bun; above that, the day (from 1) on which the party bun was last eaten.
// `t`: seconds of warmth left in the buns on the pet's back. `u`: seconds of merriment left, `at` where the last bun came from.
// `n`: bits 0 and 1, who took that bun (3 when all are laughing about cold ones).

// ---- what Crumb says: he smells everything, sees next to nothing, and measures by the pinch ----

// ---- the round houses: Mallow is already leaving, Thimble is nearly asleep, Bodkin never said a word ----
const WHO: [Who; 3] = [Who::Mallow, Who::Thimble, Who::Bodkin];
/// In passing, with the other buns cooling: short, so it goes in the small line, and that stays up while one runs on.
const GIVEN: [&str; 3] = ["Mallow: Still steaming! Must dash!", "Thimble: Warm as an eiderdown...", "Bodkin: What bun? I see no bun. Mmm!"];
fn left(g: &Game) -> usize { 3 - (g.tales.got[K] & 7).count_ones() as usize }
fn has(g: &Game, k: usize) -> bool { g.tales.got[K] >> k & 1 == 1 }
fn carries(g: &Game) -> bool { g.tales.step[K] == ASKED }
fn hot(g: &Game) -> bool { carries(g) && g.tales.t[K] > 0. }
fn feast(g: &Game) -> bool { g.tales.step[K] == DONE && g.tales.got[K] >> 3 != g.days + 1 }
/// E, beside Crumb. `had`: how warm the buns were before he put new ones on the pet's back.
fn crumb_talks(g: &mut Game, had: f32) {
    let asked = carries(g); let done = !asked; let (cold, night) = (asked && had <= 0., g.day > 0.54 && g.day < 0.95); let grown = g.stage == 3 && g.can(path::TRIED);
    g.chat(Who::Crumb, &[(cold, COLD[0]), (cold, COLD[1]), (asked && !cold && had < WARM - 8., FRESH), (asked && !cold, GO[0]), (asked && !cold, GO[1]),
        (done && g.can(path::ENDED), ALL_WELL), (done && g.lit && !g.can(path::ENDED), LAMP), (done && g.wants_cocoon(), MOTH), (done && g.can(path::COAT), ROOMY),
        (done && night, NIGHT), (done && g.world.season == 3, SNOW), (done, if grown { TREE } else { SAPLING }), (done, if g.days & 1 == 0 { KITE } else { FLOUR }), (done, PLASTER)]);
}
/// E, beside one of the round houses, when no bun is waiting to be handed over.
fn folk_talks(g: &mut Game, k: usize) {
    let step = g.tales.step[K]; let new = step == NEW; let done = step == DONE; let full = !new && !done; let night = g.day > 0.54 && g.day < 0.95; let lit = done && g.lit;
    let l: [(bool, Speech); 6] = match k {
        0 => [(lit, M_LAMP), (done && night, M_NIGHT), (done, M_BUN), (done, M_DOOR), (done, M_NOON), (done, M_WAKE)],
        1 => [(lit, T_LAMP), (done && night, T_NIGHT), (done, T_DANCE), (done, T_FLUFF), (done, T_SOUP), (done, T_DAWN)],
        _ => [(done && g.stage == 3 && g.closed(DUNES), B_NUTS), (lit && g.closed(SHARD), B_GATE), (done, B_DOUGH), (done, B_SHAWL), (done, B_KIND), (done && !feast(g), B_BUN)] };
    g.chat(WHO[k], &[l[0], l[1], l[2], l[3], l[4], l[5], (new, HUNGRY[k][0]), (new, HUNGRY[k][1]), (full, MOUTHFUL[k])]);
}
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
            NEW => { load(g); g.tale_ask(K, ""); g.msg_t = 0.; g.speak(Who::Crumb, ASK); }
            // Fresh ones whenever they are asked for: nobody has to run with buns that are nearly cold.
            ASKED => { let had = g.tales.t[K]; load(g); crumb_talks(g, had); }
            READY => { g.msg_t = 0.; g.speak(Who::Crumb, THANKS); g.tale_end(K, ""); g.tales.u[K] = MERRY; g.tales.n[K] = 3; let q = v3(TABLE.x, g.world.floor(TABLE.x, TABLE.z) + 1.2, TABLE.z); for c in PETAL { g.burst(q, 10, c, 2.2); } }
            _ => crumb_talks(g, 0.),
        } return;
    }
    if let Some(k) = (0..3).find(|k| g.by(FOLKS[*k], 2.1)) {
        g.face(FOLKS[k]);
        if step == ASKED && !has(g, k) {
            if !hot(g) { g.tales.u[K] = MERRY; g.tales.n[K] |= 3; g.tell("Hihi, a cold one! Crumb has hot buns"); return; }
            let q = back(g).t + v3(0., 0.2, 0.); let s = &mut g.tales; s.at[K] = q; s.u[K] = MERRY; s.n[K] = s.n[K] & !3 | k as u8; g.tale_got(K, k as u8, q, PETAL[k]); g.squash = 0.15;
            if left(g) == 0 { g.tales.t[K] = 0.; g.tale_ready(K, GIVEN[k]); g.then("Everyone has a bun! Go tell Crumb"); } else { g.tell(GIVEN[k]); } return;
        }
        folk_talks(g, k); return;
    }
    if feast(g) && !g.mount && g.by(TABLE, 2.1) { g.face(TABLE); g.tales.got[K] = 7 | (g.days + 1) << 3; g.set(Act::Eat); g.tell("Cinnamon! There is a new one tomorrow"); }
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
    // They keep warm by his oven for as long as he is still explaining.
    if !hot(g) || g.talking() && g.by(CRUMB, 4.) { return; }
    let was = g.tales.t[K]; let now = (was - dt).max(0.); g.tales.t[K] = now;
    if was > COOL && now <= COOL { g.tell("The buns are cooling! Quick, quick!"); }
    if now < COOL && now > 0. && now as i32 != was as i32 { g.synth.play(Tone::Blip, 520., 0., 0.05, 0.12); }
    if now == 0. { g.tales.u[K] = MERRY; g.tales.n[K] |= 3; g.tell("Hihi, all cold! Crumb bakes new ones"); for n in [4usize, 2, 1] { g.synth.play(Tone::Chime, SCALE[n], 0., 0.4, 0.12); } }
}

// ---- drawing ----
/// The place on the pet's back where the buns lie.
pub(super) fn back(g: &Game) -> M {
    let k = stage_scale(g.stage); let up = if g.mount { 1.16 + 0.07 * abs(sin(g.walk)) * g.speed } else { 0.03 * abs(sin(g.walk)) * g.speed };
    let m = M::trans(g.pos + v3(0., up, 0.)).ry(g.yaw); m.at(v3(0., if g.mount { 0.47 } else { 0.8 }, -0.12) * k).scale(v3(k, k, k))
}
/// A round bun, floury on top. `warm` from 0 to 1.
pub(super) fn bun(g: &mut Gfx, m: &M, warm: f32, night: f32) {
    let c = rgb(0xa89074).lerp(rgb(0xd8924a), warm); let lit = 0.05 + 0.12 * night; ell(g, m, v3(0.175, 0.12, 0.175), c, 7, 4, lit); ell(g, &m.at(v3(0., 0.06, 0.)), v3(0.115, 0.08, 0.115), c.lerp(rgb(0xfff2dc), 0.6), 5, 3, lit);
}
/// Wisps of steam: fewer and thinner as `k` goes from 1 to 0.
pub(super) fn steam(g: &mut Gfx, p: V3, k: f32, size: f32, t: f32) {
    let c = g.env.horizon.lerp(rgb(0xffffff), 0.6).mulv(g.env.sky_amb * 0.6 + v3(0.4, 0.4, 0.4)); let n = 1 + (k * 3.9) as usize; if wide::filming(g) { return; }
    for i in 0..n { let a = t * 0.8 + i as f32 / n as f32; let a = a - floor(a); let q = p + v3(0.07 * sin(t * 2.3 + i as f32 * 2.), a * 0.75 * size, 0.07 * cos(t * 1.9 + i as f32)); let s = g.project(q, c); if s.w == 0. { continue; }
        let r = size * (0.08 + 0.13 * a) * (0.6 + 0.4 * k) * smooth(1., 0.6, a) * g.focal * s.w * (1. / (65000. * NEAR)); if r > 0.7 && s.x > -r && s.x < W as f32 + r { g.disc(s.x, s.y, r.min(12. * SF), c, 2, s.w as u16); } }
}
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let t = s.t; let step = s.tales.step[K]; let flat = |g: &Gfx, p: V3| { let (x, z) = (p.x - g.eye.x, p.z - g.eye.z); x * x + z * z }; let put = |g: &Gfx, c: V3| v3(c.x, s.world.seat(g, v3(c.x, s.world.floor(c.x, c.z), c.z)), c.z);
    let dusk = wide::dusk(g); let mid = REGIONS[K].at; let turn = |p: V3| atan2(mid.x - p.x, mid.z - p.z); let merry = s.tales.u[K]; let last = (s.tales.n[K] & 3) as usize;
    for k in 0..3 {
        let d = flat(g, HOME[k]); if d < 3600. && d > 2.6 { let p = put(g, HOME[k]); if g.sees(p + v3(0., 1.2, 0.), 2.) {
            // A house that stands between the camera and the pet shows only the foot of its wall.
            let (a, b) = (v3(s.pos.x - g.eye.x, 0., s.pos.z - g.eye.z), v3(p.x - g.eye.x, 0., p.z - g.eye.z)); let f = a.dot(b) * recip(a.dot(a).max(0.01)); let o = b - a * f;
            if f > 0. && f < 0.95 && o.dot(o) < 3.4 && s.pos.y < p.y + 1.3 && d < 100. { prism(g, &M::trans(p - v3(0., 0.4, 0.)).ry(turn(p)), 1.1, 1.1, 0.6, 9, rgb(0xa88c6c), 0., crate::tex::STONE); } else { let m = M::trans(p).ry(turn(p)); show(g, 151 + k as u32, (d > 38. * 38.) as u32 + (d < 24. * 24.) as u32 + dusk(k), 90, &m, &mut |g| house(g, &m, PETAL[k], d, night)); } } }
        let d = flat(g, FOLKS[k]); if d > 2500. { continue; } let p = put(g, FOLKS[k]); if !g.sees(p + v3(0., 0.6, 0.), 0.9) { continue; }
        // They look at whoever is near, reach out for a bun, hop when they get one, and shake with laughter over cold ones.
        let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(9., 6., to.len()); let out = turn(p); let yaw = out + wrap_angle(atan2(to.x, to.z) - out) * near;
        let fun = if merry > 0. && (last == 3 || last == k) { smooth(0., 0.6, merry) } else { 0. }; let hop = fun * if last == 3 { 0.05 * abs(sin(t * 13. + k as f32)) } else { 0.2 * abs(sin(t * 6.)) };
        let got = has(s, k); let fly = got && last == k && merry > MERRY - FLY && step < DONE; let hold = got && !fly && step < DONE;
        let wave = if step == DONE { smooth(16., 11., to.len()) } else if carries(s) && !got { near } else { 0. };
        let at = M::trans(p + v3(0., hop, 0.)).ry(yaw); wide::figure(g, 154 + k as u32, hold as u32, &at, sqrt(d), if d < 100. { Some((at.t + v3(0., 0.05, 0.), 0.42, 0.8)) } else { None }, &mut |g| folk(g, &at, k, d, wave, hold, night, t + k as f32 * 1.7));
        if carries(s) && !got && hot(s) { g.glow(p + v3(0., 1.55 + 0.08 * sin(t * 4.), 0.), 0.3, rgb(0xffb050)); }
        if fly { let f = clamp((MERRY - merry) / FLY, 0., 1.); let q = s.tales.at[K].lerp(p + v3(0., 0.55, 0.), f) + v3(0., 2.4 * f * (1. - f), 0.); bun(g, &M::trans(q).rx(f * 6.), 1., night); }
    }
    let d = flat(g, CRUMB); if d < 3600. { let p = put(g, CRUMB); if g.sees(p + v3(0., 0.7, 0.), 1.2) { let at = M::trans(p).ry(heed(s, p).0); wide::figure(g, 157, step as u32, &at, sqrt(d), if d > 625. { None } else { Some((p + v3(0., 0.05, 0.), 0.58, 0.9)) }, &mut |g| crumb(s, g, p, d, night));
        if MONO && d < 300. && (step == NEW || carries(s) && !hot(s)) { steam(g, at.pt(v3(0.12, 0.63, 0.61)), 0.4, 0.5, t); } } }
    let d = flat(g, OVEN); if d < 2500. { let p = put(g, OVEN); if g.sees(p + v3(0., 0.6, 0.), 1.4) { let m = M::trans(p).ry(atan2(CRUMB.x - p.x - 1.2, CRUMB.z - p.z)); show(g, 158, (d > 625.) as u32, wide::turn(158, if d < 150. { 5 } else { 12 }), &m, &mut |g| oven(g, &m, d, night, t)); if MONO && d < 625. { steam(g, m.pt(v3(0., 1.4, -0.2)), 1., 1.7, t * 0.5); } } }
    let d = flat(g, TABLE); if d < 2500. { let p = put(g, TABLE); if g.sees(p + v3(0., 0.8, 0.), 2.2) { let party = step == DONE; show(g, 159, (party as u32) << 1 | feast(s) as u32 | dusk(5), if !party { 90 } else { wide::turn(159, if d < 150. { 5 } else { 12 }) }, &M::trans(p), &mut |g| table(s, g, p, d, night)); if MONO && party && feast(s) { steam(g, p + v3(0., 0.88, 0.), 0.7, 0.8, t); } } }
    // The buns on the pet's back, bouncing a little behind every jump, and six sparks over its head that go out one by one, ten seconds each.
    if carries(s) && s.room == 0 {
        let m = back(s); let n = left(s);  let warm = s.tales.t[K] / WARM; let lag = clamp(-s.vel.y * 0.02, -0.02, 0.09);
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
// ---- shaping the friends (Crumb, the neighbours, Ollo, Bulla and the choir) ----
/// One skin along a bent spine: each row is a point (x, y, z), a half-width and a half-depth, listed from tail to nose or from neck to tail tip.
/// `col` gives a colour for the back (or top) and one for the belly. Every other row is left out at play distance already, so the rows that matter come at
/// even places. Answers where the ridge of the back runs, for crests.
#[inline(never)]
pub(super) fn spine(g: &mut Gfx, m: &M, mode: u8, seg: usize, ends: u8, near: usize, rows: &[[f32; 5]], col: &dyn Fn(usize) -> (V3, V3)) -> [V3; 12] {
    let n = rows.len(); let mut at = [0u8; 12]; let mut k = 0; for i in 0..n { if near < 1 || i & 1 == 0 || i + 1 == n { at[k] = i as u8; k += 1; } }
    let p = |i: usize| v3(rows[i][0], rows[i][1], rows[i][2]); let d = p(1) - p(0); let mut x = v3(if d.y + d.z < 0. { -1. } else { 1. }, 0., 0.); let mut ridge = [m.t; 12];
    crate::models::loft(g, mode, &at[..k], seg.min([12, 8, 5, 4][near.min(3)]), ends, &mut |i| {
        let d = (p((i + 1).min(n - 1)) - p(i.max(1) - 1)).norm(); x = (x - d * d.dot(x)).norm(); let y = d.cross(x) * rows[i][4]; ridge[i] = m.pt(p(i) + y); let (top, low) = col(i);
        crate::models::Ring { c: m.pt(p(i)), x: m.dir(x) * rows[i][3], y: m.dir(y), top, low }
    });
    ridge
}
/// An upright body, like `sculpt::skin`, but with `few` it leaves out every other row, however near it is.
#[inline(never)]
pub(super) fn body(g: &mut Gfx, m: &M, mode: u8, seg: usize, near: usize, few: bool, rows: &[[f32; 4]; 8], col: &dyn Fn(usize) -> (V3, V3)) {
    static FEW: [u8; 5] = [0, 2, 4, 6, 7]; static ALL: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    crate::models::loft(g, mode, if few { &FEW } else { &ALL }, seg.min([12, 8, 5, 4][near.min(3)]), 1, &mut |i| { let [y, z, rx, rz] = rows[i]; let (top, low) = col(i); crate::models::Ring { c: m.pt(v3(0., y, z)), x: m.x * rx, y: m.z * -rz, top, low } });
}
/// A blade, petal or long ear from `root` to `tip`, folded along its middle by `fold`, and lit as if it faced `n`, so that it never turns black against the light.
pub(super) fn blade(g: &mut Gfx, h: &M, root: V3, tip: V3, side: V3, wide: f32, at: f32, fold: V3, n: V3, c: V3, near: usize) {
    let n = h.dir(n).norm(); let mid = root.lerp(tip, at); let v = |g: &Gfx, p: V3, k: f32| g.vert(h.pt(p), n, c * k); let (r, t, a, b) = (v(g, root, 0.72), v(g, tip, 1.08), v(g, mid - side * wide, 0.9), v(g, mid + side * wide, 1.04));
    if near > 0 { g.tri_mode(OPAQUE, &r, &a, &t, false); g.tri_mode(OPAQUE, &r, &t, &b, false); return; }
    let hi = root.lerp(tip, at + (1. - at) * 0.55); let (e, f, k, l) = (v(g, hi - side * (wide * 0.72), 0.96), v(g, hi + side * (wide * 0.72), 1.08), v(g, mid + fold, 0.82), v(g, hi + fold * 0.7, 0.9));
    for (p, q, s) in [(&r, &a, &k), (&r, &k, &b), (&a, &e, &l), (&a, &l, &k), (&k, &l, &f), (&k, &f, &b), (&e, &t, &l), (&l, &t, &f)] { g.tri_mode(OPAQUE, p, q, s, false); }
}
/// The point on a head shaped by `spine` at `z`, `a` round from the top (half of PI is the side), for eyes and mouths.
pub(super) fn on(rows: &[[f32; 5]], z: f32, a: f32) -> V3 {
    let mut i = 0; while i + 2 < rows.len() && rows[i + 1][2] < z { i += 1; } let (p, q) = (rows[i], rows[i + 1]); let k = clamp((z - p[2]) * recip(q[2] - p[2]), 0., 1.);
    v3(lerp(p[3], q[3], k) * sin(a), lerp(p[1], q[1], k) + lerp(p[4], q[4], k) * cos(a), z)
}
/// Which way the skin faces there, turned a little to the front by `ahead`, so that both eyes lie flush and still look the same way.
pub(super) fn out(rows: &[[f32; 5]], z: f32, a: f32, ahead: f32) -> V3 {
    let p = on(rows, z, a); let n = (on(rows, z, a + 0.05) - p).cross(on(rows, z + 0.01, a) - p).norm(); let n = if n.x * sin(a) + n.y * cos(a) < 0. { n * -1. } else { n }; (n + v3(0., 0., ahead)).norm()
}
/// The same for a pair of eyes on the head `h`: when the far one would only be a sliver on the outline, both turn out a little more and it is left away.
pub(super) fn gaze(g: &Gfx, h: &M, rows: &[[f32; 5]], z: f32, a: f32, ahead: f32) -> V3 {
    let p = h.pt(v3(0., 0., z)); let v = (g.eye - p).norm(); let mut n = out(rows, z, a, ahead); let turn = |n: V3| { let k = |s: f32| h.dir(v3(n.x * s, n.y, n.z)).norm().dot(v); k(1.).min(k(-1.)) };
    if turn(n) < 0.46 { for i in 1..6 { if turn(n) < 0.08 { break; } n = out(rows, z, a, ahead - 0.14 * i as f32); } } n
}
/// A low ragged frill along the `ridge` that `spine` found, `high` above it at each row.
#[inline(never)]
pub(super) fn frill(g: &mut Gfx, m: &M, ridge: &[V3; 12], rows: &[[f32; 5]], high: &[f32], step: usize, low: V3, top: V3) {
    let side = m.x * if m.x.dot(g.eye - m.t) > 0. { 1. } else { -1. }; let n = (side + sculpt::UP).norm(); let mut old = [Sv::default(); 2]; let mut i = 0;
    while i < high.len() { let up = (ridge[i] - m.pt(v3(rows[i][0], rows[i][1], rows[i][2]))).norm(); let new = [g.vert(ridge[i] - up * 0.012, n, low), g.vert(ridge[i] + up * high[i], n, top)];
        if i > 0 { g.tri_mode(OPAQUE, &old[0], &new[0], &new[1], false); g.tri_mode(OPAQUE, &old[0], &new[1], &old[1], false); } old = new; i += step; }
}
/// A mouth drawn round the snout: three points (z, a) from its corner to the middle, then the same mirrored.
pub(super) fn grin(g: &mut Gfx, h: &M, rows: &[[f32; 5]], p: [(f32, f32); 3], w: f32, c: V3) {
    let q = |i: usize| { let (z, a) = p[i]; on(rows, z, a) }; let f = |v: V3| v3(-v.x, v.y, v.z); let (a, b, e) = (q(0), q(1), q(2)); crate::sculpt::stroke(g, h, &[a, b, e, f(e), f(b), f(a)], w, v3(0., 0., 1.), c);
}
/// A leg or an arm in one skin: from inside the body over the joint to wrist and fingertips. `r` is its thickness at each, the last one that of the hand.
#[inline(never)]
pub(super) fn limb(g: &mut Gfx, m: &M, near: usize, p: [V3; 4], r: [f32; 4], c: V3, paw: V3) {
    let palm = p[2].lerp(p[3], 0.5);
    if near == 0 { crate::sculpt::tube(g, m, OPAQUE, 7, 3, 0, &[p[0] - (p[1] - p[0]).norm() * (r[0] * 0.7), p[0], p[0].lerp(p[1], 0.6), p[1], p[1].lerp(p[2], 0.55), p[2], palm, p[2].lerp(p[3], 0.95), p[3]], &[0.01, r[0] * 0.92, lerp(r[0], r[1], 0.45), r[1], lerp(r[1], r[2], 0.6), r[2], r[3], r[3] * 0.6, 0.006], 1., &|i| if i > 5 { paw } else if i == 5 { c.lerp(paw, 0.5) } else { c }); }
    else { crate::sculpt::tube(g, m, OPAQUE, 4, 2, near, &[p[0], p[1], p[2], palm, p[3]], &[r[0], r[1], r[2], r[3], 0.01], 1., &|i| if i > 2 { paw } else { c }); }
}
/// Three fingers or toes, fanned out from `p` along `d`, `side` being the way they spread.
pub(super) fn toes(g: &mut Gfx, m: &M, p: V3, d: V3, side: V3, r: f32, c: V3) {
    for i in 0..3 { let q = p + side * (i as f32 - 1.); let e = q + d + side * (0.7 * (i as f32 - 1.)); crate::sculpt::tube(g, m, OPAQUE, 5, 2, 0, &[p.lerp(q, 0.6) - d * 0.5, q + d * 0.35, e, e + d * 0.12], &[r, r, r * 0.9, r * 0.2], 0.8, &|_| c); }
}
/// Cloth on a body: a sheet round it from `-half` to `half` about `face` (0 the front, PI the back). Each row is height, shift forward, half-width, half-depth and `half`.
/// The last row is the hem; `dip` lets it hang in points.
#[inline(never)]
pub(super) fn wrap(g: &mut Gfx, m: &M, near: usize, face: f32, cols: usize, rows: &[[f32; 5]], dip: f32, c: V3, rim: V3) {
    let cols = if near > 0 { (cols / 2).max(2) } else { cols.min(12) }; let mut old = [Sv::default(); 13]; let last = rows.len() - 1;
    for (i, &[y, z, rx, rz, half]) in rows.iter().enumerate() {
        let mut row = old; for j in 0..=cols {
            let k = j as f32 * recip(cols as f32) * 2. - 1.; let a = face + half * k; let (s, u) = (sin(a), cos(a)); let y = if i == last { y - dip * abs(sin(k * PI * 2.)) } else { y };
            let col = if i == last { rim } else if j == 0 || j == cols { if near > 0 { c.lerp(rim, 0.35) } else { rim } } else { c }; row[j] = g.vert(m.pt(v3(rx * s, y, z + rz * u)), m.dir(v3(s * recip(rx), 0.25 * recip(rx), u * recip(rz))).norm(), col);
        }
        if i > 0 { for j in 0..cols { g.tri_mode(OPAQUE, &old[j], &row[j + 1], &row[j], true); g.tri_mode(OPAQUE, &old[j], &old[j + 1], &row[j + 1], true); } } old = row;
    }
}
/// A spot on the skin: a freckle, a nostril, a wart, a rosy cheek.
pub(super) fn dab(g: &mut Gfx, m: &M, p: V3, n: V3, r: f32, c: V3) {
    let (px, _) = crate::sculpt::detail(g, m); let q = m.pt(p); let n = m.dir(n).norm(); let v = (g.eye - q).norm(); let k = n.dot(v); if k < 0.2 || r * px < 0.45 * SF { return; }
    let c = g.shade(q, n, c); g.speck(q + v * (0.6 * r * m.y.len()), r * px * (0.45 + 0.55 * k), c);
}
/// An open mouth: a dark oval lying on the skin, with a tongue in it.
pub(super) fn maw(g: &mut Gfx, h: &M, p: V3, n: V3, rx: f32, ry: f32, c: V3) {
    let q = h.pt(p); let n = h.dir(n).norm(); let v = (g.eye - q).norm(); if n.dot(v) < 0.1 { return; } let x = h.y.cross(n).norm() * h.y.len(); let y = n.cross(x);
    for (k, dy, up, c) in [(1.0f32, 0.0f32, 0.035f32, c), (0.55, -0.42, 0.045, rgb(0xb86a64))] { let c = g.shade(q, n, c); let q = q + v * up; let at = |g: &Gfx, j: usize| { let (a, b) = CIRCLE[8][j]; g.project(q + x * (a * rx * k) + y * ((b * k + dy) * ry), c) };
        let o = at(g, 0); for j in 1..7 { let (a, b) = (at(g, j), at(g, j + 1)); g.tri_mode(OPAQUE, &o, &a, &b, false); } }
}
/// The three neighbours, each from the ground up and from the nape to the nose: a slender hare, a round dormouse, a long marten.
static BODY: [[[f32; 4]; 8]; 3] = [
    [[0.03, -0.03, 0.10, 0.10], [0.10, -0.045, 0.18, 0.18], [0.21, -0.045, 0.192, 0.185], [0.34, -0.02, 0.162, 0.152], [0.46, 0.008, 0.148, 0.136], [0.56, 0.018, 0.13, 0.112], [0.64, 0.02, 0.10, 0.09], [0.71, 0.03, 0.08, 0.08]],
    [[0.02, 0.0, 0.13, 0.12], [0.07, 0.0, 0.225, 0.205], [0.18, 0.012, 0.285, 0.27], [0.33, 0.015, 0.275, 0.265], [0.45, 0.01, 0.228, 0.215], [0.54, 0.01, 0.18, 0.165], [0.61, 0.015, 0.14, 0.13], [0.68, 0.02, 0.10, 0.10]],
    [[0.03, -0.04, 0.10, 0.10], [0.11, -0.06, 0.168, 0.168], [0.23, -0.055, 0.172, 0.165], [0.39, -0.012, 0.142, 0.13], [0.54, 0.025, 0.132, 0.118], [0.66, 0.025, 0.122, 0.104], [0.75, 0.012, 0.098, 0.088], [0.83, 0.02, 0.085, 0.085]]];
static FACE: [[[f32; 5]; 8]; 3] = [
    [[0., 0.0, -0.165, 0.02, 0.02], [0., 0.005, -0.14, 0.092, 0.095], [0., 0.018, -0.045, 0.148, 0.145], [0., 0.015, 0.04, 0.15, 0.138], [0., -0.014, 0.112, 0.118, 0.105], [0., -0.034, 0.158, 0.09, 0.076], [0., -0.04, 0.186, 0.062, 0.052], [0., -0.03, 0.2, 0.012, 0.012]],
    [[0., 0.0, -0.18, 0.02, 0.02], [0., 0.0, -0.15, 0.115, 0.10], [0., 0.01, -0.06, 0.198, 0.165], [0., 0.0, 0.04, 0.205, 0.16], [0., -0.022, 0.115, 0.165, 0.122], [0., -0.042, 0.165, 0.112, 0.086], [0., -0.048, 0.198, 0.066, 0.054], [0., -0.038, 0.214, 0.012, 0.012]],
    [[0., 0.0, -0.15, 0.02, 0.02], [0., 0.0, -0.125, 0.085, 0.07], [0., 0.008, -0.05, 0.138, 0.105], [0., 0.008, 0.035, 0.14, 0.104], [0., -0.012, 0.112, 0.108, 0.082], [0., -0.028, 0.165, 0.074, 0.058], [0., -0.03, 0.20, 0.05, 0.042], [0., -0.022, 0.214, 0.01, 0.01]]];
/// One of the three neighbours: Mallow, a slender hare with leaves for ears; Tuft, a round dormouse with a crest of thistledown; Bodkin, a long marten with
/// two yellow-tipped feelers and a striped tail.
pub(super) fn folk(g: &mut Gfx, m: &M, k: usize, d: f32, wave: f32, hold: bool, night: f32, t: f32) {
    g.who();
    let (coat, pale, trim) = [(rgb(0x7d8759), rgb(0xcfc6a0), rgb(0x55713f)), (rgb(0x8c8098), rgb(0xbfb2b6), rgb(0xd0c8cc)), (rgb(0x96603f), rgb(0xdcbf94), rgb(0x5c3a30))][k]; let lit = 0.06 * night; let k = k.min(2);
    if d > 400. { let w = [0.2, 0.28, 0.18][k]; ell(g, &m.at(v3(0., 0.42, 0.)), v3(w, 0.44, w), coat, 5, 3, lit); if d < 1000. { ell(g, &m.at(v3(0., [1.05, 0.95, 0.95][k], 0.)), v3(0.17, 0.17, 0.12), trim, 4, 3, lit); } g.who_end(); return; }
    let (_, lod) = sculpt::detail(g, m); let b = 0.012 * sin(t * 2.2); if d < 100. && !wide::filming(g) { shadow(g, m.t + v3(0., 0.05, 0.), 0.42, 0.8); }
    let dark = coat * 0.66; let (face, fur) = (&FACE[k], if lod < 2 { FURRY } else { OPAQUE }); let (up, big) = [(0.80, 1.2), (0.72, 1.08), (0.89, 1.26)][k];
    let q = m.scale(v3(1. + b, 1., 1. + b)); body(g, &q, fur, 9, lod, lod > 1 || lod > 0 && k == 2, &BODY[k], &|i| (coat, if i < 1 || i < 2 && k != 1 { coat } else { pale }));
    let h = m.at(v3(0., up + b * 0.6, 0.03)).rz(0.07 * sin(t * 1.1)).ry(0.08 * sin(t * 0.6)).rx([0.04, 0.0, 0.05][k]).scale(v3(big, big, big));
    // The dormouse and the marten have tails; the hare has a scut.
    match k {
        0 => ell(g, &m.at(v3(0., 0.17, -0.205)), v3(0.06, 0.065, 0.055), pale, 5, 3, lit),
        1 => { let s = 0.03 * sin(t * 1.3); sculpt::tube(g, m, fur, 6, 2, lod, &[v3(0., 0.13, -0.18), v3(-0.02, 0.085, -0.30), v3(-0.11 + s * 0.5, 0.085, -0.385), v3(-0.205 + s, 0.15, -0.40), v3(-0.255 + s, 0.25, -0.385), v3(-0.25 + s * 1.5, 0.345, -0.36), v3(-0.22 + s * 2., 0.395, -0.345)], &[0.045, 0.05, 0.062, 0.078, 0.084, 0.062, 0.012], 1., &|i| coat.lerp(pale, 0.12 * i as f32)); }
        _ => { let s = 0.04 * sin(t * 1.5); sculpt::tube(g, m, fur, 7, 2, lod, &[v3(0., 0.12, -0.15), v3(0.01, 0.085, -0.28), v3(0.03 + s * 0.3, 0.14, -0.38), v3(0.05 + s * 0.6, 0.25, -0.42), v3(0.06 + s, 0.36, -0.41), v3(0.05 + s * 1.3, 0.47, -0.38), v3(0.03 + s * 1.6, 0.58, -0.37)], &[0.06, 0.068, 0.082, 0.09, 0.085, 0.066, 0.01], 1., &|i| if i == 0 { coat } else if i & 1 == 0 { trim } else { pale * 0.9 }); }
    }
    for x in [-1.0f32, 1.0] {
        // Haunch, shin and foot; the hare's are the longest.
        if lod < 3 { let (hx, lx, z) = [(0.125, 0.135, 0.27), (0.13, 0.155, 0.225), (0.112, 0.125, 0.225)][k];
            if k != 1 { crate::models::fur(g, &m.at(v3(hx * x, 0.165, 0.015)).rx(0.35).ry(0.12 * x), v3(0.078, 0.125, 0.135), coat * 0.97, if lod == 0 { 10 } else { 6 }, if lod == 0 { 7 } else { 4 }, lit); }
            sculpt::tube(g, m, OPAQUE, 6, 3, lod, &[v3(lx * x, 0.035, -0.06), v3(lx * x, 0.04, 0.02), v3((lx + 0.012) * x, 0.034, z * 0.8), v3((lx + 0.015) * x, 0.026, z)], &[0.02, 0.05, 0.055, 0.016], 0.75, &|_| dark); }
        // Both hands round a bun, or one of them up to wave.
        let w = if x > 0. && !hold { wave } else { 0. }; let sw = 0.05 * sin(t * 8.) * w; let (sx, sy) = [(0.088, 0.555), (0.15, 0.50), (0.088, 0.655)][k];
        let rest = [(v3(0.168, 0.425, 0.085), v3(0.07, 0.475, 0.175)), (v3(0.245, 0.385, 0.155), v3(0.12, 0.42, 0.265)), (v3(0.16, 0.515, 0.085), v3(0.066, 0.565, 0.175))][k]; let raise = (v3(sx + 0.13, sy + 0.0, 0.08), v3(sx + 0.205 + sw, sy + 0.165, 0.13)); let (by, bz) = [(0.41, 0.275), (0.40, 0.345), (0.50, 0.265)][k]; let clasp = (v3(sx + 0.085, by + 0.01, bz * 0.42), v3(0.13, by - 0.02, bz - 0.07));
        let (e, f) = if hold { clasp } else { (rest.0.lerp(raise.0, w), rest.1.lerp(raise.1, w)) }; let j = (f - e).norm(); let droop = [v3(-0.016, -0.062, 0.035), v3(-0.045, -0.045, 0.03), v3(-0.012, -0.066, 0.03)][k]; let end = f + if hold { v3(-0.02, 0.01, 0.055) } else { droop.lerp(j * 0.065, w) }; let flip = |v: V3| v3(v.x * x, v.y, v.z);
        limb(g, m, lod, [v3(sx * x, sy, 0.02), flip(e), flip(f), flip(end)], [[0.066, 0.052, 0.04, 0.046], [0.078, 0.062, 0.046, 0.052], [0.062, 0.05, 0.039, 0.045]][k], coat, dark);
    }
    // One skin from the nape to the nose, pale under the chin.
    spine(g, &h, fur, 9, 3, lod, face, &|i| if i == 7 { (rgb(0x54383a), rgb(0x54383a)) } else if i > 4 { (coat.lerp(pale, 0.55), pale) } else { (coat * 1.04, pale) });
    let (z, a, r) = [(0.098, 1.0, 0.033), (0.112, 0.98, 0.037), (0.108, 0.95, 0.027)][k]; sculpt::eyes(g, &h, &sculpt::Eyes { at: on(face, z, a), n: gaze(g, &h, face, z, a, 0.22), r: (r, r * 1.06), white: v3(0., 0., 0.), iris: [rgb(0x4a3422), rgb(0x3a2a28), rgb(0x4e3620)][k], pupil: 0.84, lid: coat, open: if wave > 0.6 { 0.7 } else if lod > 0 { 0.94 } else { [0.74, 0.8, 0.78][k] } * sculpt::blink(t, k as f32), slant: [0.26, 0.2, 0.12][k] });
    if lod == 0 { let e = face[5][2]; grin(g, &h, face, [(e - 0.012, 2.05), (e + 0.02, 2.5), (e + 0.03, 3.05)], 0.006, dark * 0.6); dab(g, &h, v3(0., face[7][1] + 0.01, face[7][2] - 0.004), v3(0., 0.2, 1.), 0.018, rgb(0x54383a)); } else if lod == 1 { dab(g, &h, v3(0., face[7][1], face[7][2]), v3(0., 0.2, 1.), 0.02, rgb(0x54383a)); }
    match k {
        // Leaves for ears, one of them a little tired.
        0 => for x in [-1.0f32, 1.0] { let s = 0.05 * sin(t * 1.9 + x); let root = v3(0.062 * x, 0.12, -0.045); let tip = if x > 0. { v3(0.17 + s, 0.46, -0.10) } else { v3(-0.31 + s, 0.33, -0.06) };
            blade(g, &h, root, tip, if x > 0. { v3(0.93, -0.3, 0.25) } else { v3(0.52, 0.85, -0.2) }, 0.074, 0.42, v3(0.008 * x, 0., -0.03), if m.z.dot(g.eye - m.t) > 0. { v3(0.2 * x, 0.6, 0.8) } else { v3(0.2 * x, 0.4, -0.9) }, trim, lod); if lod == 0 { sculpt::stroke(g, &h, &[root + v3(0., 0.04, 0.012), root.lerp(tip, 0.45) + v3(0.008 * x, 0., -0.012), root.lerp(tip, 0.92)], 0.006, v3(0., 0.1, 1.), pale * 0.9); } },
        // Thistledown that stirs in every breath of wind, and two round ears.
        1 => { for x in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.165 * x, 0.125, -0.03)).ry(0.35 * x).rz(-0.6 * x), v3(0.082, 0.09, 0.024), coat.lerp(rgb(0x9a7478), 0.4), 7, 3, lit); }
            let c = v3(0., 0.15, -0.045); let e = g.eye - h.t; let e = v3(h.x.dot(e), h.y.dot(e), h.z.dot(e)).norm(); crate::models::fur(g, &h.at(c), v3(0.105, 0.085, 0.095), rgb(0x8d6f96), if lod == 0 { 9 } else { 5 }, if lod == 0 { 6 } else { 3 }, lit);
            if lod < 3 { for i in 0..if lod == 0 { 18 } else { 6 } { let f = i as f32; let s = 0.05 * sin(t * 1.5 + f);
                // Close by the down stands up all round; from afar it is a fan that always shows its broad side.
                let d = if lod == 0 { let (a, u) = (f * 2.4, 0.12 + f * 0.062 + s); v3(sin(u) * sin(a), cos(u), sin(u) * cos(a)) } else { let u = (f - 2.5) * 0.44 + s; v3(sin(u) * e.z, cos(u), -sin(u) * e.x) };
                blade(g, &h, c + d * 0.05, c + d * (0.235 - 0.02 * (i % 3) as f32), d.cross(e).norm(), if lod == 0 { 0.021 } else { 0.03 }, 0.62, v3(0., 0., 0.), v3(d.x * 0.5, 0.8, e.z * 0.6), if i & 1 == 0 { trim * 1.12 } else { rgb(0xc4a8cc) }, 1); } } }
        // Small round ears, and feelers with yellow tips.
        _ => for x in [-1.0f32, 1.0] { ell(g, &h.at(v3(0.105 * x, 0.075, -0.045)).ry(0.4 * x).rz(-0.6 * x), v3(0.042, 0.052, 0.018), trim, 5, 3, lit); let s = 0.03 * sin(t * 2.4 + x); let tip = v3(0.125 * x + s, 0.285, 0.035); if lod > 0 { if lod < 3 { sculpt::tube(g, &h, OPAQUE, 3, 0, 1, &[v3(0.035 * x, 0.085, 0.02), v3(0.055 * x + s * 0.3, 0.19, 0.0), tip], &[0.012, 0.010, 0.009], 1., &|_| trim); } } else { sculpt::tube(g, &h, OPAQUE, 4, 0, 1, &[v3(0.035 * x, 0.085, 0.02), v3(0.048 * x + s * 0.2, 0.165, 0.0), v3(0.076 * x + s * 0.5, 0.235, 0.005), tip], &[0.012, 0.010, 0.009, 0.008], 1., &|_| trim); } ell(g, &h.at(tip), v3(0.028, 0.03, 0.028), rgb(0xd2a64a), if lod == 0 { 6 } else { 4 }, if lod == 0 { 4 } else { 3 }, lit + 0.12); },
    }
    if hold { let (y, z) = [(0.41, 0.275), (0.40, 0.345), (0.50, 0.265)][k]; bun(g, &m.at(v3(0., y, z)).scale(v3(0.86, 0.9, 0.86)), 1., night); }
    g.who_end();
}
/// Crumb from the ground to the shoulders, his head from the nape to the pink tip of his nose, and his apron.
static MOLE: [[f32; 4]; 8] = [[0.03, 0.0, 0.22, 0.20], [0.10, 0.0, 0.345, 0.315], [0.26, 0.015, 0.392, 0.365], [0.42, 0.015, 0.378, 0.352], [0.58, 0.01, 0.325, 0.298], [0.72, 0.01, 0.262, 0.24], [0.83, 0.015, 0.21, 0.20], [0.92, 0.02, 0.15, 0.15]];
static MOLE_HEAD: [[f32; 5]; 9] = [[0., -0.03, -0.24, 0.03, 0.03], [0., -0.02, -0.20, 0.14, 0.135], [0., 0.0, -0.09, 0.225, 0.20], [0., 0.0, 0.03, 0.232, 0.195], [0., -0.02, 0.13, 0.18, 0.15], [0., -0.042, 0.215, 0.112, 0.092], [0., -0.05, 0.285, 0.066, 0.056], [0., -0.045, 0.335, 0.046, 0.042], [0., -0.04, 0.36, 0.012, 0.012]];
/// Which way Crumb turns, and how much he heeds the pet.
fn heed(s: &Game, p: V3) -> (f32, f32) { let to = v3(s.pos.x - p.x, 0., s.pos.z - p.z); let near = smooth(9., 6., to.len()); (-2.0 + wrap_angle(atan2(to.x, to.z) + 2.0) * near, near) }
/// Crumb: a stout velvet mole with broad pink hands, a short pointed snout, tiny contented eyes, an apron, and a baker's cap that has risen like dough.
pub(super) fn crumb(s: &Game, g: &mut Gfx, p: V3, d: f32, night: f32) {
    g.who();
    let t = s.t; let step = s.tales.step[K]; let (yaw, near) = heed(s, p);
    let glad = if step >= READY { abs(sin(t * 4.)) * 0.09 * near } else { 0. }; let b = 0.018 * sin(t * 2.); let m = M::trans(p + v3(0., glad, 0.)).ry(yaw); let lit = 0.06 * night;
    let (coat, pink, linen, flour) = (rgb(0x74666e), rgb(0xc98c80), rgb(0xcfc4ac), rgb(0xe2dacb));
    if d > 625. { ell(g, &m.at(v3(0., 0.45, 0.)), v3(0.39, 0.5, 0.37), coat, 5, 3, lit); ell(g, &m.at(v3(0., 1.16, 0.)), v3(0.25, 0.17, 0.25), flour, 5, 3, lit); g.who_end(); return; }
    if !wide::filming(g) { shadow(g, p + v3(0., 0.05, 0.), 0.58, 0.9); } let (_, lod) = sculpt::detail(g, &m); let fur = if lod < 2 { FURRY } else { OPAQUE };
    let q = m.scale(v3(1. + b, 1., 1. + b)); body(g, &q, fur, 10, lod, lod > 1, &MOLE, &|_| (coat, coat * 1.12));
    // The apron: a bib that widens over the belly, its band, and a bow behind.
    let bib = |i: usize, half: f32, o: f32| { let [y, z, rx, rz] = MOLE[i]; [y, z, rx + o, rz + o, half] };
    if lod < 3 { wrap(g, &q, lod, 0., 12, &[bib(5, 0.55, 0.012), bib(4, 0.75, 0.014), bib(3, 1.25, 0.016), bib(2, 1.3, 0.02), [0.15, 0.01, 0.392, 0.365, 1.2]], 0., linen, linen * 0.8);
        wrap(g, &q, lod, PI, 16, &[[0.445, 0.015, 0.385, 0.36, 2.0], [0.395, 0.015, 0.392, 0.366, 2.0]], 0., linen * 0.85, linen * 0.78);
        if lod < 2 && m.z.dot(g.eye - p) < 0.6 { let o = v3(0., 0.42, -0.36); for x in [-1.0f32, 1.0] { blade(g, &q, o, v3(0.075 * x, 0.25, -0.385), v3(1., 0.3 * x, 0.), 0.026, 0.7, v3(0., 0., -0.01), v3(0.3 * x, 0.4, -1.), linen * 0.86, lod); ell(g, &q.at(v3(0.075 * x, 0.44, -0.355)).rz(0.45 * x).ry(0.25 * x), v3(0.07, 0.036, 0.024), linen * 0.94, 7, 4, lit); } ell(g, &q.at(o), v3(0.026, 0.028, 0.024), linen * 0.84, 6, 4, lit); }
        if lod == 0 { sculpt::stroke(g, &q, &[v3(-0.16, 0.36, 0.352), v3(-0.05, 0.345, 0.395), v3(0.05, 0.345, 0.395), v3(0.16, 0.36, 0.352)], 0.006, v3(0., 0., 1.), linen * 0.62); for x in [-1.0f32, 1.0] { sculpt::stroke(g, &q, &[v3(0.128 * x, 0.71, 0.232), v3(0.148 * x, 0.80, 0.178), v3(0.142 * x, 0.88, 0.115)], 0.016, v3(0.35 * x, 0.3, 1.), linen * 0.92); } } }
    // The snout sniffs at whatever comes near.
    let h = m.at(v3(0., 0.93 + b, 0.075)).rz(0.05 * sin(t * 0.9)).rx(0.05 + 0.03 * sin(t * 5.) * near);
    spine(g, &h, fur, 10, 3, lod, &MOLE_HEAD, &|i| if i > 6 { (pink, pink) } else if i > 5 { (coat.lerp(pink, 0.6), pink) } else { (coat * 1.05, coat.lerp(flour, if i > 3 { 0.35 } else { 0.15 })) });
    sculpt::eyes(g, &h, &sculpt::Eyes { at: on(&MOLE_HEAD, 0.155, 0.92), n: gaze(g, &h, &MOLE_HEAD, 0.155, 0.92, 0.3), r: (0.031, 0.032), white: v3(0., 0., 0.), iris: rgb(0x4a342c), pupil: 0.7, lid: coat * 0.7, open: if lod > 0 { 0.94 } else { 0.8 } * sculpt::blink(t, 2.), slant: 0.2 });
    if lod == 0 { grin(g, &h, &MOLE_HEAD, [(0.215, 2.1), (0.25, 2.45), (0.28, 3.0)], 0.007, coat * 0.45); for x in [-1.0f32, 1.0] { dab(g, &h, on(&MOLE_HEAD, 0.352, 0.7 * x), v3(0.5 * x, 0.2, 1.), 0.007, pink * 0.5); } }
    for x in [-1.0f32, 1.0] { sculpt::foot(g, &m.at(v3(0.17 * x, 0., 0.15)).ry(-0.25 * x), v3(0., 0., 0.02), 0.085, 0.09, 0.2, pink * 0.82, lod); if lod == 0 { toes(g, &m, v3(0.20 * x, 0.028, 0.30), v3(0.02 * x, 0., 0.045), v3(0.045, 0., -0.01 * x), 0.02, pink * 0.82); } }
    // A cap of soft linen, fuller above than its band and sinking to one side.
    let c = h.at(v3(0., 0.115, -0.045)).rx(-0.14).rz(-0.06); spine(g, &c, sculpt::SOFT, 11, 2, lod, &[[0., 0., 0., 0.19, 0.19], [0., 0.075, 0., 0.186, 0.186], [0.005, 0.10, 0., 0.222, 0.215], [0.015, 0.165, -0.005, 0.27 + b, 0.258], [0.045, 0.24, -0.01, 0.258 + b, 0.248], [0.09, 0.305, -0.02, 0.172, 0.166], [0.12, 0.33, -0.02, 0.01, 0.01]], &|i| if i < 2 { (linen * 0.95, linen * 0.95) } else if i == 2 { (flour * 0.82, flour * 0.82) } else { (flour, flour) });
    // While he has buns to give he holds them out on a board; otherwise he waves.
    let tray = step == NEW || carries(s) && !hot(s); let sw = 0.06 * sin(t * 7.) * near;
    for x in [-1.0f32, 1.0] { let w = if x > 0. { near } else { 0. }; let sh = v3(0.19 * x, 0.68, 0.03);
        let (e, f, j) = if tray { (v3(0.385 * x, 0.50, 0.15), v3(0.345 * x, 0.445, 0.36), v3(-0.03 * x, 0.0, 0.14)) } else { (v3(0.40 * x, 0.50, 0.06).lerp(v3(0.41 * x, 0.66, 0.10), w), v3(0.375 * x, 0.36, 0.17).lerp(v3(0.46 * x + sw, 0.86, 0.17), w), v3(-0.01 * x, -0.12, 0.05).lerp(v3(0.03 * x + sw, 0.14, 0.02), w)) };
        limb(g, &m, lod, [sh, e, f, f + j], [0.12, 0.09, 0.062, 0.082], coat, pink); if lod == 0 { toes(g, &m, f + j * 0.8, j * 0.42, if tray { v3(0.045, 0.02, 0.) } else { v3(0.05, 0., 0.01) }, 0.022, pink * 1.05); } }
    if tray { let b = m.at(v3(0., 0.47, 0.56)); cone(g, &square(&b, 0.36, 0.17), 1., 1., 0.035, 4, rgb(0x8a6848), lit); for i in 0..3 { bun(g, &b.at(v3((i as f32 - 1.) * 0.23, 0.1, 0.)).scale(v3(0.72, 0.8, 0.72)), 1., night); } steam(g, b.pt(v3(0.12, 0.16, 0.05)), 0.4, 0.5, t); }
    if step == NEW || step == READY || tray { g.glow(p + v3(0., 1.8 + 0.08 * sin(t * 4.), 0.), 0.35, rgb(0xffd050)); }
    g.who_end();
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
        g.setup_tale(K, -34., 41.); if ride { let q = go(THISTLE, -32., 0., 42.); g.steed = v3(q.x, g.world.floor(q.x, q.z), q.z); g.steed_to = g.steed; if !g.walk_to(g.steed, 1.5, 10.) { return false; } g.press_e(); if !g.mount { return false; } }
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
        // Any keys may have begun a lesson at a humming stone, and nobody walks during one.
        g.set(Act::Free); g.rest(0.5);
    }
    g.tale(K) == DONE
}
