//! Shard Hollow: light patterns. Glint, a snail with a shell like cut glass, keeps a spark in it that loves to dance. It hops from one singing
//! crystal to the next, and the pet copies the dance by ringing the same crystals: with E, or just by walking into them. Two hops, then three,
//! then four. A mistake only makes the crystals giggle, and the dance is shown again; after two mistakes, or a long think, the right crystal
//! wiggles. At the end a bridge of light rises from rim to rim over the dell: it can be walked on, and every few steps ring a note.
//! How `Tales` is used here: `n` the dance, two bits a hop; `got` bits 0 and 1 dances copied, 2 to 4 hops copied of this one, 5 and 6 mistakes;
//! `t` seconds left of the dance being shown, then of the spark's last flight, then the age of the bridge; `u` what the crystals are doing, times
//! ten (0 to 3 one of them rings, 4 they giggle, 5 to 9 they answer a note), plus the seconds left of it; `at.x` the crystal being touched,
//! `at.y` the part of the bridge underfoot (both from 1, 0 for none), `at.z` seconds since the pet last did something right,
//! or while the dance is shown the way the camera looks.
use super::*; use super::tales::*;
// The words themselves are in `story/story.json`, under "lines", as shard.NAME.
use crate::story::said::shard::{ASK, AGAIN, WIGGLES, COPIED, THANKS, ALL_WELL, NUTS, NIGHT, FLAKES, ANSWERS, BRIDGE, SIGNALS, PIANO, DELL, BOWS, LEAVING, LONG_WAY};
const K: usize = SHARD;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, see: 62., collide, draw, update, hint, act, note, mark, goal, ..NOTHING };
const GLINT: V3 = REGIONS[K].at; const UP: V3 = v3(0., 1., 0.);
/// The singing crystals, a ring round Glint that leaves the paths free: a spire, a cube, a ball and a star. Their colours and their voices.
const SING: [V3; 4] = [go(SHARD, 44.27, 0., -35.6), go(SHARD, 41.6, 0., -33.73), go(SHARD, 39.73, 0., -36.4), go(SHARD, 42.4, 0., -38.27)];
const HUES: [V3; 4] = [rgb(0x7cacf4), rgb(0xe08c30), rgb(0x44a878), rgb(0xe0607e)];
const VOICE: [f32; 4] = [SCALE[0], SCALE[2], SCALE[4], SCALE[1] * 2.];
/// The spark's dance: seconds of a hop, of a stay on a crystal, of the way home. How long a crystal rings, and how long they giggle or answer.
const HOP: f32 = 0.6; const STAY: f32 = 0.4; const HOME: f32 = 0.7; const RING: f32 = 0.9; const GIGGLE: f32 = 1.3; const ANSWER: f32 = 2.; const FLIGHT: f32 = 2.8;
/// The bridge of light, from the west rim, beside the path, to the east rim; half its width, its rise, seconds to grow, and how many bells it has.
const WEST: V3 = go(SHARD, 31.8, 0., -35.); const EAST: V3 = go(SHARD, 51.7, 0., -32.8); const HALF_W: f32 = 1.; const RISE: f32 = 2.2; const GROW: f32 = 3.; const BANDS: f32 = 15.;

// ---- what Glint says: one small glittering thing at a time, and then turned round to see the other side. "We" are the shell and the spark ----

fn on(p: V3, w: &World) -> V3 { v3(p.x, w.floor(p.x, p.z), p.z) }
fn flat(a: V3, b: V3) -> f32 { let (x, z) = (a.x - b.x, a.z - b.z); sqrt(x * x + z * z) }
fn round(g: &Game) -> usize { (g.tales.got[K] & 3) as usize }
/// How many hops this dance has, how many of them are copied, and which crystal each lands on.
fn long(g: &Game) -> usize { (2 + round(g)).min(4) }
fn done(g: &Game) -> usize { (g.tales.got[K] >> 2 & 7) as usize }
fn hop(g: &Game, i: usize) -> usize { (g.tales.n[K] >> (2 * i) & 3) as usize }
fn misses(g: &Game) -> u8 { g.tales.got[K] >> 5 & 3 }
fn store(g: &mut Game, round: usize, done: usize, misses: u8) { g.tales.got[K] = round as u8 | (done as u8) << 2 | misses.min(3) << 5; }
/// Is the dance being shown? Is it the pet's turn?
fn shows(g: &Game) -> bool { g.tale(K) == ASKED && g.tales.t[K] > 0. }
fn turn(g: &Game) -> bool { g.tale(K) == ASKED && g.tales.t[K] <= 0. }
/// What the crystals are doing (see the top), and the seconds left of it.
fn sound(g: &Game) -> Option<(usize, f32)> { let u = g.tales.u[K]; if u <= 0. { return None; } let n = (u * 0.1) as usize; Some((n, u - 10. * n as f32)) }
/// Seconds left when the spark lands for the `i`th time in a dance of `l` hops.
fn lands(l: usize, i: usize) -> f32 { HOME + STAY + (HOP + STAY) * (l as f32 - 1. - i as f32) }
/// Someone who finds it hard sees the right crystal wiggle.
fn help(g: &Game) -> Option<usize> { if turn(g) && (misses(g) >= 2 && g.tales.at[K].z > 2.5 || g.tales.at[K].z > 14.) { Some(hop(g, done(g))) } else { None } }

// ---- the rules ----
fn collide(w: &World, p: &mut V3) {
    let mut push = |c: V3, r: f32, h: f32| { let (dx, dz) = (p.x - c.x, p.z - c.z); let d = dx * dx + dz * dz; if d < r * r && d > 1e-6 && p.y < w.floor(c.x, c.z) + h { let k = r * inv_sqrt(d); p.x = c.x + dx * k; p.z = c.z + dz * k; } };
    push(GLINT, 0.52, 1.1); for c in SING { push(c, 0.45, 0.9); }
}
fn ring(g: &mut Game, k: usize, loud: f32) {
    g.synth.play(Tone::Chime, VOICE[k], 0., 1.5, loud); g.tales.u[K] = 10. * k as f32 + RING;
    let q = on(SING[k], &g.world) + UP * 0.8; for i in 0..5 { let a = i as f32 * 1.26; g.part(q, v3(0.8 * cos(a), 1.1, 0.8 * sin(a)), HUES[k].lerp(rgb(0xffffff), 0.4), 0.8, 1.5); }
}
/// How long the dance waits once all that Glint has to say can be read; and how long at most when nobody speaks any more.
const READ: f32 = 4.5; const SOON: f32 = 1.2;
/// Shows a dance after a pause of `wait` seconds.
fn show(g: &mut Game, wait: f32) { let l = long(g); g.tales.t[K] = lands(l, 0) + HOP + wait; g.tales.at[K].z = view(g, GLINT); }
/// The way to look from the pet towards `c`, or nearly so, without a great crystal in the way.
fn view(g: &Game, c: V3) -> f32 {
    const TALL: [(f32, f32); 6] = [(45.6, -39.6), (47.2, -38.2), (44.2, -41.), (36.6, -39.4), (46.4, -31.4), (39.4, -29.8)];
    let a = atan2(c.x - g.pos.x, c.z - g.pos.z);
    let free = |a: f32| { let (x, z) = (sin(a), cos(a)); TALL.iter().all(|c| { let c = go(SHARD, c.0, 0., c.1); let (dx, dz) = (g.pos.x - c.x, g.pos.z - c.z); let along = clamp(dx * x + dz * z, 0., 6.); let (ex, ez) = (dx - x * along, dz - z * along); ex * ex + ez * ez > 2. }) };
    [0., 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.6, -1.6].into_iter().map(|o| a + o).find(|a| free(*a)).unwrap_or(a)
}
/// While the pet stands and watches, the camera turns that way and looks up by `lift` metres.
fn gaze(g: &mut Game, dt: f32, way: f32, lift: f32) { if g.act == Act::Free && !g.mount && g.speed < 0.2 && g.prev.cam == 0. { g.cam_yaw += wrap_angle(way - g.cam_yaw) * (dt * 2.2).min(1.); g.cam_look.y += lift * (dt * 8.8).min(1.); } }
/// Makes up a new dance. The spark never lands twice running on the same crystal, so ringing one again does no harm.
fn invent(g: &mut Game) { let mut k = g.rng.next() as u8 >> 3 & 3; let mut n = 0; for i in 0..4 { n |= k << (2 * i); k = (k + 1 + (g.rng.next() >> 9) as u8 % 3) & 3; } g.tales.n[K] = n; }
/// The pet rings a crystal.
fn press(g: &mut Game, k: usize) {
    ring(g, k, 0.34); if !turn(g) { return; } let (r, d) = (round(g), done(g));
    if d > 0 && hop(g, d - 1) == k { return; } g.tales.at[K].z = 0.;
    if hop(g, d) != k {
        store(g, r, 0, misses(g) + 1); g.tales.u[K] = 40. + GIGGLE; show(g, 2.); let n = (g.rng.next() >> 9) as usize % 3;
        g.tell(["Hee hee, not that one! Watch again", "That tickles! See it dance once more", "Oops-a-daisy! Look, it hops again"][n]); return;
    }
    g.happy = 1.; if d + 1 < long(g) { store(g, r, d + 1, misses(g)); return; }
    // The whole dance is copied.
    g.happy = 2.2; g.joy = (g.joy + 0.04).min(1.); let q = g.pos + UP; g.burst(q, 14, HUES[k], 1.8); for i in [0, 2] { g.synth.play(Tone::Chime, VOICE[i] * 2., 0., 1.2, 0.12); } store(g, r + 1, 0, 0);
    if r == 2 { g.tales.t[K] = FLIGHT; g.tale_ready(K, "You danced it all! Look up, up, up!"); } else { invent(g); show(g, READ); g.speak(Who::Glint, COPIED[r]); }
}
/// The crystal within reach, unless Glint is nearer.
fn reach(g: &Game) -> Option<usize> { let k = (0..4).find(|k| flat(g.pos, SING[*k]) < 1.3)?; if flat(g.pos, SING[k]) < flat(g.pos, GLINT) && g.by(SING[k], 1.3) { Some(k) } else { None } }
fn update(g: &mut Game, dt: f32) {
    let away = flat(g.pos, GLINT); if g.tale(K) == NEW && away > 20. { return; }
    let t = g.tales.t[K]; let past = |at: f32| t > at && t - dt <= at;
    // Little noises, louder nearby.
    let ear = smooth(26., 5., away);
    if let Some((n, s)) = sound(g) {
        g.tales.u[K] = if s > dt { 10. * n as f32 + s - dt } else { 0. };
        if n == 4 && s > 0.4 && floor(s * 9.) != floor((s - dt) * 9.) { let f = 620. + 420. * g.rng.f(); g.synth.play(Tone::Blip, f, 480., 0.08, 0.12 * ear); }
        if n > 4 { for i in 0..4 { let at = ANSWER - 0.3 * (i + 1) as f32; if s > at && s - dt <= at { let k = (n - 5 + i) % 4; g.synth.play(Tone::Chime, VOICE[k], 0., 1.4, 0.2 * ear); let q = on(SING[k], &g.world) + UP * 0.9; g.part(q, v3(0., 1.2, 0.), HUES[k].lerp(rgb(0xffffff), 0.4), 1.2, 0.); } } }
    }
    match g.tale(K) {
        ASKED if t > 0. => {
            // The dance waits for a pet that has wandered off.
            // It also waits while Glint is still speaking, begins soon after E, and then the box makes room for it.
            if away > 16. { return; } let l = long(g); let first = lands(l, 0) + HOP; let mut go = dt;
            if t > first { match g.box_says() { Some((_, s, full)) => if !full || ASK[..2].contains(&s) { go = 0.; } else if t - dt <= first { g.talk.close(); }, None => if t > first + 2.4 { g.tales.t[K] = first + SOON; return; } } }
            g.tales.t[K] = (t - go).max(0.);
            for i in 0..l { if past(lands(l, i)) { let k = hop(g, i); ring(g, k, 0.34); } }
            // The camera turns so that the whole ring is in view.
            if away > 0.6 && away < 8. { let a = g.tales.at[K].z; gaze(g, dt, a, 0.); }
            if t <= dt { g.tales.at[K].z = 0.; }
        }
        ASKED => g.tales.at[K].z = if away < 12. { (g.tales.at[K].z + dt).min(99.) } else { 0. },
        READY => {
            g.tales.t[K] = t - dt; if away < 9. { let a = view(g, wide::GEM); gaze(g, dt, a, 1.8 * smooth(FLIGHT, FLIGHT - 1.2, t)); } for i in 0..4 { if past(FLIGHT - 0.35 * (i + 1) as f32) { ring(g, i, 0.24); } }
            let q = spark(g, t); g.part(q, v3(0., -0.3, 0.), HUES[(t * 12.) as usize & 3].lerp(rgb(0xffffff), 0.4), 0.9, 0.);
            if t <= dt { g.tales.t[K] = 0.; g.msg_t = 0.; g.speak(Who::Glint, THANKS); g.tale_end(K, ""); let q = heart(&g.world); for c in HUES { g.burst(q, 8, c, 3.); } }
        }
        DONE => {
            g.tales.t[K] = (t + dt).min(100.); if t < GROW { let (a, _) = deck(&g.world, t * (1. / GROW)); let c = BOW[g.rng.next() as usize >> 8 & 3]; g.part(a, v3(0., 1.4, 0.), c, 0.9, 2.); if floor(t * 4.) != floor((t - dt) * 4.) { let k = (t * 4.) as usize; g.synth.play(Tone::Chime, bell_of(k), 0., 1.2, 0.16 * ear.max(0.3)); } }
            else if away < 14. && g.rng.f() < dt * 2.5 { let q = heart(&g.world) + v3(g.rng.range(-1.6, 1.6), g.rng.range(-2.5, 2.), g.rng.range(-1.6, 1.6)); let c = HUES[g.rng.next() as usize >> 8 & 3].lerp(rgb(0xffffff), 0.5); g.part(q, v3(0., 0.5, 0.), c, 1.6, 0.); }
            // Up there! Where the bridge comes down on the far rim.
            if t < 5.5 && away < 9. { let a = view(g, EAST); gaze(g, dt, a, 1.8 * smooth(5.5, 4., t)); }
            carry(g, dt);
        }
        _ => {}
    }
    // Walking into a crystal rings it, once each time.
    if away > 6. { return; } let was = g.tales.at[K].x as usize; if was > 0 && flat(g.pos, SING[was - 1]) > 0.95 { g.tales.at[K].x = 0.; }
    if g.act != Act::Free || g.mount || g.pos.y > g.world.floor(g.pos.x, g.pos.z) + 0.8 { return; }
    for k in 0..4 { if flat(g.pos, SING[k]) < 0.6 && g.tales.at[K].x as usize != k + 1 { g.tales.at[K].x = k as f32 + 1.; if !shows(g) && g.tale(K) != READY { press(g, k); } return; } }
}
/// The middle of the great crystal, where the spark flies in the end.
fn heart(w: &World) -> V3 { on(wide::GEM, w) + UP * 4.2 }

// ---- the bridge ----
/// The middle of the bridge at `f` (0 west, 1 east), and the way across it.
fn deck(w: &World, f: f32) -> (V3, V3) { let (a, b) = (on(WEST, w), on(EAST, w)); let d = b - a; let mut p = a.lerp(b, f); p.y += 4. * RISE * f * (1. - f); (p, v3(-d.z, 0., d.x).norm()) }
/// How much of the bridge there is.
fn grown(g: &Game) -> f32 { if g.tale(K) == DONE { clamp(g.tales.t[K] * (1. / GROW), 0., 1.) } else { 0. } }
/// Is this spot over or under the bridge? How far along, how high the bridge is there, and how far from the middle of it.
fn over(g: &Game, p: V3) -> Option<(f32, f32, f32)> {
    let d = EAST - WEST; let l = d.dot(d); let (x, z) = (p.x - WEST.x, p.z - WEST.z); let f = (x * d.x + z * d.z) * recip(l); let s = (z * d.x - x * d.z) * inv_sqrt(l);
    if f < 0. || f > grown(g) || abs(s) > HALF_W + 0.1 { None } else { Some((f, deck(&g.world, f).0.y, s)) }
}
/// The note of each part of the bridge: up to the middle, and down again.
fn bell_of(k: usize) -> f32 { let k = k.min(14); let j = k.min(14 - k); SCALE[j % 5] * if j > 4 { 2. } else { 1. } }
/// Holds the pet up on the bridge, and keeps it from slipping off the sides: jumping is the way down. (`Place::stand` cannot ask how the story stands.)
fn carry(g: &mut Game, dt: f32) {
    let was = g.tales.at[K].y > 0.; let p = g.pos;
    if !g.mount && g.act != Act::Ride && g.vel.y < 0.01 { if let Some((f, y, s)) = over(g, p) { if y > g.world.floor(p.x, p.z) && p.y > y - 0.25 - 5. * dt && p.y < y + if was { 0.35 } else { 0.02 } {
        if !was && g.vel.y < -3. { g.squash = 0.35; }
        let d = EAST - WEST; let i = inv_sqrt(d.dot(d)); let slip = s - clamp(s, 0.2 - HALF_W, HALF_W - 0.2); if was { g.pos.x += d.z * i * slip; g.pos.z -= d.x * i * slip; } g.pos.y = y; g.vel.y = 0.; g.grounded = true; g.flaps = 0; g.wing_air = 1.;
        let k = 1. + floor(f * (BANDS - 0.01)); if k != g.tales.at[K].y { g.tales.at[K].y = k; g.synth.play(Tone::Chime, bell_of(k as usize - 1), 0., 1.1, 0.22); let c = BOW[k as usize % 6]; for s in [-0.5f32, 0.5] { g.part(g.pos + UP * 0.1, v3(s, 1.3, -s), c, 0.8, 2.); } }
        return;
    } } }
    g.tales.at[K].y = 0.;
}
fn note(g: &mut Game, n: usize) -> bool { if g.tale(K) == DONE { g.tales.u[K] = 50. + 10. * n as f32 + ANSWER; } false }

// ---- talking ----
fn hint(g: &Game) -> Option<&'static str> {
    if g.mount || flat(g.pos, GLINT) > 4. || shows(g) || g.tale(K) == READY { return None; }
    if reach(g).is_some() { return Some("E: ring the crystal"); } if !g.by(GLINT, 1.9) { return None; }
    Some(match g.tale(K) { NEW => "E: say hello to Glint", ASKED => "E: see the dance again", _ => "E: talk to Glint" })
}
fn act(g: &mut Game) {
    if let Some(k) = reach(g) { g.face(SING[k]); press(g, k); return; }
    g.face(GLINT);
    match g.tale(K) {
        NEW => { g.tale_ask(K, ""); g.msg_t = 0.; g.speak(Who::Glint, ASK); g.happy = 0.5; store(g, 0, 0, 0); invent(g); show(g, READ); }
        s => {
            let (asked, done, m) = (s == ASKED, s == DONE, misses(g)); if asked { let r = round(g); store(g, r, 0, m); show(g, READ); }
            g.chat(Who::Glint, &[(asked && m > 1, WIGGLES), (asked, AGAIN[0]), (asked, AGAIN[1]), (done && g.can(path::ENDED), ALL_WELL), (done && g.stage == 3 && g.closed(DUNES), NUTS), (done && g.day > 0.54 && g.day < 0.95, NIGHT), (done && g.world.season == 3, FLAKES),
                (done, SIGNALS), (done, BRIDGE), (done, ANSWERS), (done, PIANO), (done, BOWS), (done, DELL), (done, LONG_WAY), (done, LEAVING)]);
        }
    }
}
fn goal(g: &Game) -> Option<(V3, &'static str)> {
    Some(match g.tale(K) {
        NEW => (GLINT, "Say hello to Glint in the dell"), READY => (wide::GEM, "Look where the spark is flying!"),
        _ => if shows(g) { (GLINT, "Watch the spark dance!") } else if let Some(k) = help(g) { (SING[k], "Ring the one that wiggles!") } else { (GLINT, ["Ring the first crystal it lit", "And which one was second?", "And the third one?", "And the last one?"][done(g).min(3)]) }
    })
}
fn mark(_: &Game, f: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
    let ink = rgb(0x241c40); let mut pin = |c: V3, w: i32, h: i32, col: V3| { let (x, y) = at(c.x, c.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - w / 2 - 1, y - h / 2 - 1, w + 2, h + 2, ink); f.rect(x - w / 2, y - h / 2, w, h, col); } };
    if all { pin(GLINT, 2, 2, rgb(0xf0c898)); return; }
    for k in 0..4 { pin(SING[k], 1, 1, HUES[k]); } pin(GLINT, 4, 3, rgb(0xe8b080)); let (x, y) = at(GLINT.x, GLINT.z); if x > 2 && x < 136 && y > 2 && y < 132 { f.rect(x - 2, y - 2, 3, 3, rgb(0xd4ecf4)); f.rect(x - 1, y - 1, 1, 1, rgb(0xffe890)); }
}

// ---- drawing ----
/// Where the spark is with `t` seconds to go, in the dance or on its last flight.
fn spark(g: &Game, t: f32) -> V3 {
    let nest = on(GLINT, &g.world) + UP * 0.62; let arc = |a: V3, b: V3, f: f32, h: f32| a.lerp(b, f) + UP * (4. * h * f * (1. - f));
    if g.tale(K) == READY {
        // Once round the ring, rising, and into the great crystal.
        let f = clamp(1. - t * recip(FLIGHT), 0., 1.); let a = f * 9.; let r = 2.3 * sin(PI * f.min(0.5)); let o = nest + v3(r * cos(a), 3.4 * f, r * sin(a)); return o.lerp(heart(&g.world), smooth(0.55, 1., f));
    }
    let l = long(g); let top = |i: usize| on(SING[hop(g, i)], &g.world) + UP * 1.12;
    for i in 0..l { let s = t - lands(l, i); if s > 0. { let a = if i == 0 { nest } else { top(i - 1) }; let f = clamp(1. - s * (1. / HOP), 0., 1.); return arc(a, top(i), f, 0.55); } if s > -STAY { return top(i) + UP * (0.05 * sin(s * 20.)); } }
    arc(top(l - 1), nest, clamp(1. - t * (1. / HOME), 0., 1.), 0.6)
}
/// The colours of the bridge.
const BOW: [V3; 6] = [rgb(0xe07a90), rgb(0xe8a066), rgb(0xecd482), rgb(0x84c890), rgb(0x78a8e4), rgb(0xa88ade)];
fn draw(s: &Game, g: &mut Gfx, night: f32) {
    let (w, t) = (&s.world, s.t); let step = s.tale(K); let d = flat(GLINT, g.eye);
    if step == DONE {
        bridge(s, g, night, d); let q = heart(w); if g.sees(q, 3.) { let k = smooth(0., 2., s.tales.t[K]) * (0.9 + 0.1 * sin(t * 1.1)); g.glow(q, 3.6, rgb(0xf4dcc8) * ((0.16 + 0.2 * night) * k)); }
    }
    if d > 60. { return; }
    // The crystals, each with a voice and a shape of its own.
    let hear = sound(s); let aid = help(s); let dusk = wide::dusk(g);
    if d < 42. { for k in 0..4 {
        let p = on(SING[k], w); let e = flat(p, g.eye); let p = v3(p.x, w.seat(g, p), p.z); if !g.sees(p + UP * 0.5, 0.8) { continue; }
        let mut lit = 0f32; let mut shake = 0f32;
        match hear { Some((n, r)) if n == k => lit = r * (1. / RING), Some((4, r)) => shake = (r * (1. / GIGGLE)).min(1.), Some((n, r)) if n > 4 => { let i = (k + 4 - (n - 5) % 4) % 4; let q = r - (ANSWER - 0.3 * (i + 1) as f32); if q < 0. && q > -0.8 { lit = 1. + q * 1.25; } } _ => {} }
        if aid == Some(k) { shake = 0.55 * smooth(0.1, 0.6, sin(t * 3.)); lit = lit.max(0.5 * shake); }
        let lift = 0.16 * lit * (1. - lit) * 4. + 0.03 * sin(t * 1.4 + k as f32 * 1.7);
        if e < 16. { shadow(g, p + UP * 0.04, 0.42, 0.8); }
        if e < 28. { let m = M::trans(p + UP * 0.03).ry(k as f32); crate::models::show(g, 143 + k as u32, dusk(k), 90, &m, &mut |g| rough(g, &m, v3(0.34, 0.15, 0.31), rgb(0x8a86a0), 7, 3, 0.16, 960 + k as u32, crate::tex::STONE)); }
        let m = M::trans(p + UP * (0.16 + lift + 0.05 * shake * abs(sin(t * 19. + k as f32)))).rz(0.22 * shake * sin(t * 26. + k as f32 * 2.)).ry(0.3 * k as f32);
        if k == 3 { crystal(g, &m, k, 0.12 + 0.2 * night + 0.6 * lit, p); } else { crate::models::show(g, 147 + k as u32, (lit > 0.) as u32 + dusk(4 + k), if lit > 0. { 1 } else { 40 }, &m, &mut |g| crystal(g, &m, k, 0.12 + 0.2 * night + 0.6 * lit, p)); }
        g.glow(p + UP * (0.6 + lift), 0.75 + 0.9 * lit, HUES[k] * (0.03 + 0.14 * night + (0.28 + 0.2 * night) * lit));
    } }
    // Glint.
    let p = on(GLINT, w); let p = v3(p.x, w.seat(g, p), p.z);
    let flies = shows(s) && s.tales.t[K] < lands(long(s), 0) + HOP || step == READY;
    if g.sees(p + UP * 0.6, 1.1) {
        let to = if flies && step == ASKED { spark(s, s.tales.t[K]) - p } else { s.pos - p }; let near = smooth(9., 6., flat(s.pos, p)); let rest = -1.1 + 0.35 * sin(t * 0.4); let yaw = rest + wrap_angle(atan2(to.x, to.z) - rest) * near;
        // A hop for every crystal that rings right.
        let glad = match hear { Some((n, r)) if n < 4 && turn(s) => 0.12 * abs(sin(r * 7.)), _ => 0. };
        if d < 25. { shadow(g, p + UP * 0.04, 0.55, 0.8); } let at = M::trans(p + UP * glad).ry(yaw); wide::figure(g, 150, flies as u32, &at, d, None, &mut |g| glint(g, at.scale(v3(1.12, 1.12, 1.12)), t, near, d, if flies { 0. } else { 1. }, night));
    }
    // The dance so far, as beads of light over Glint: one for each hop.
    if step == ASKED && d < 30. { let l = long(s); let r = s.tales.t[K]; let n = if shows(s) { (0..l).filter(|i| r <= lands(l, *i)).count() } else { done(s) };
        for i in 0..l { let q = p + UP * 1.75 + g.rt * (0.3 * (i as f32 - 0.5 * (l as f32 - 1.))); let (rim, c) = if i < n { (rgb(0xfff4dc), HUES[hop(s, i)]) } else { (rgb(0x2c2444), rgb(0x8c84ae)) }; let px = (q - g.eye).dot(g.fw) * SF * recip(g.focal); g.dot(q, 5, rim); g.dot(q + (g.rt - UP) * px - g.fw * 0.02, 3, c); } }
    if flies { let r = s.tales.t[K]; for i in 1..5 { let q = spark(s, r + 0.045 * i as f32); g.dot(q, if i < 3 { 2 } else { 1 }, rgb(0xffe8a0).lerp(HUES[i & 3], 0.18 * i as f32)); } let q = spark(s, r); g.speck(q, 2.2 * SF, rgb(0xfffbe4)); g.glow(q, 0.55, rgb(0xffc860) * (0.5 + 0.1 * sin(t * 17.) + 0.2 * night)); }
}
fn bridge(s: &Game, g: &mut Gfx, night: f32, d: f32) {
    if !g.sees(GLINT + UP * 1.5, 11.5) { return; } let all = grown(s); let n = if d < 34. { 12 } else { 6 }; let t = s.t; let step = recip(n as f32);
    let edge = |f: f32| { let (p, side) = deck(&s.world, f); (p, side) }; let mut a = edge(0.);
    for i in 0..n {
        let f = i as f32 * step; if f >= all { break; } let e = (f + step).min(all); let b = edge(e);
        if g.sees(a.0.lerp(b.0, 0.5), 1.8) {
            let ink = |g: &Gfx, (p, side): (V3, V3), f: f32, j: usize, c: V3| { let shine = 0.94 + 0.1 * sin(f * 14. - t * 1.8); let q = p + side * (HALF_W * (j as f32 * (1. / 3.) - 1.)); let c = g.fog(q, c * (shine * (1. - 0.3 * night))); g.project(q, c) };
            for j in 0..6 { let c = BOW[j]; let (p, q, r, o) = (ink(g, a, f, j, c), ink(g, a, f, j + 1, c), ink(g, b, e, j, c), ink(g, b, e, j + 1, c)); g.tri::<HALF>(p, q, r, false); g.tri::<HALF>(q, o, r, false); }
        } a = b;
    }
    if let Some((_, y, _)) = over(s, s.pos) { let h = s.pos.y - y; if h > -0.3 && h < 4. { shadow(g, v3(s.pos.x, y + 0.03, s.pos.z), 0.45, 0.8 / (1. + 0.4 * h.max(0.))); } }
}
/// One of the four: a spire, a cube balanced on its corner, a ball, a star that turns to whoever looks.
fn crystal(g: &mut Gfx, m: &M, k: usize, shine: f32, p: V3) {
    let c = HUES[k]; let light = c.lerp(rgb(0xffffff), 0.22);
    match k {
        0 => { cone(g, m, 0.14, 0.22, 0.46, 5, c * 0.92, shine); cone(g, &m.at(UP * 0.46), 0.22, 0.01, 0.5, 5, light, shine); }
        1 => cone(g, &m.at(UP * 0.4).rz(0.62).rx(0.78).at(UP * -0.24), 0.34, 0.34, 0.48, 4, c * 0.92, shine),
        2 => { ell(g, &m.at(UP * 0.36), v3(0.3, 0.3, 0.3), c, 9, 6, shine); g.dot(m.pt(UP * 0.48) + (g.eye - p).norm() * 0.3, 2, rgb(0xffffff)); }
        _ => {
            // Ten points round two raised middles.
            let e = g.eye - p; let f = v3(e.x, 0., e.z).norm(); let r = v3(f.z, 0., -f.x); let o = m.pt(UP * 0.46); let tilt = (m.x.y + m.y.x) * 0.5;
            let at = |j: usize| { let a = j as f32 * TAU * 0.1 + PI * 0.5 + tilt; let q = if j & 1 == 0 { 0.46 } else { 0.21 }; o + r * (q * cos(a)) + UP * (q * sin(a)) };
            for j in 0..10 { let (a, b, mid) = (at(j), at((j + 1) % 10), o + f * 0.16); let n = (b - a).cross(mid - a).norm(); let n = if n.dot(f) < 0. { n * -1. } else { n }; let c = if j & 1 == 0 { light } else { c }; let v = |g: &Gfx, q: V3| { let i = g.shade(q, n, c).lerp(g.fog(q, c), shine); g.project(q, i) }; let (a, b, mid) = (v(g, a), v(g, b), v(g, mid)); g.tri::<OPAQUE>(a, b, mid, false); }
        }
    }
}
/// A lump of cut glass: three rings of facets and a flat top, `r` wide and `h` high from the middle of its foot.
fn cut(g: &mut Gfx, m: &M, r: f32, h: f32, turn: f32, warm: f32) {
    const TINT: [V3; 3] = [rgb(0x74a8c4), rgb(0x587cbc), rgb(0xa47cc0)]; const N: usize = 6;
    let rows = [(0.62f32, 0f32), (1., 0.38), (0.72, 0.82), (0.3, 1.)];
    let at = |i: usize, j: usize| { let (q, y) = rows[i]; let a = turn + (j as f32 + 0.5 * (i & 1) as f32) * (TAU / N as f32); m.pt(v3(q * r * cos(a), y * h, q * r * sin(a))) };
    let mid = m.pt(UP * (0.45 * h));
    let mut face = |a: V3, b: V3, c: V3, k: usize| {
        let n = (b - a).cross(c - a).norm(); let o = (a + b + c) * (1. / 3.) - mid; let n = if n.dot(o) < 0. { n * -1. } else { n }; if (a - g.eye).dot(n) > 0. { return; }
        let col = TINT[k % 3]; let v = |g: &Gfx, p: V3, w: f32| { let s = g.shade(p, n, col); let s = s.lerp(g.fog(p, rgb(0xffcf78)), warm * w); g.project(p, s) }; let (a, b, c) = (v(g, a, 0.08), v(g, b, 0.16), v(g, c, 0.55)); g.tri::<OPAQUE>(a, b, c, false);
    };
    for i in 0..3 { for j in 0..N { let (a, b, c, d) = if i & 1 == 0 { (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + N - 1)) } else { (at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)) }; face(a, b, c, i + j); face(c, d, a, i + j + 1); } }
    for j in 1..N - 1 { face(at(3, 0), at(3, j), at(3, j + 1), 0); }
}
/// Glint in one skin from tail to crown: rise, place forward, the way it points (0 up, a quarter turn is forward), half-width, half-height.
/// The rows from `NAPE` on are measured from the root of the neck, which nods.
static SNAIL: [[f32; 5]; 13] = [[0.02, -0.72, 1.5, 0.01, 0.01], [0.042, -0.56, 1.5, 0.095, 0.042], [0.095, -0.34, 1.5, 0.2, 0.095], [0.125, -0.06, 1.55, 0.232, 0.125], [0.135, 0.18, 1.4, 0.205, 0.128], [0.19, 0.345, 0.9, 0.165, 0.145],
    [0.02, 0.005, 0.35, 0.128, 0.118], [0.125, 0.03, 0.2, 0.112, 0.106], [0.215, 0.06, 0.35, 0.15, 0.148], [0.29, 0.088, 0.3, 0.17, 0.162], [0.355, 0.09, 0.2, 0.146, 0.142], [0.40, 0.082, 0.1, 0.09, 0.09], [0.416, 0.076, 0., 0.01, 0.01]];
const NAPE: usize = 6;
/// Glint: a soft apricot snail with bright eyes at the ends of slender feelers, under three lumps of cut glass that curl to a tip.
pub(super) fn glint(g: &mut Gfx, m: M, t: f32, hello: f32, d: f32, warm: f32, night: f32) {
    g.who();
    let b = 0.008 * sin(t * 2.); let warm = warm * (0.75 + 0.35 * night + 0.15 * sin(t * 3.1));
    let shell = m.at(v3(0., 0.2, -0.2)).rx(-0.18 + 0.03 * sin(t * 1.3));
    if d > 25. { ell(g, &m.at(v3(0., 0.2, 0.1)), v3(0.24, 0.2, 0.5), rgb(0xc08a62), 5, 3, 0.); ell(g, &shell.at(UP * 0.36), v3(0.4, 0.42, 0.4), rgb(0xc4dcec), 5, 3, 0.2 * warm); g.who_end(); return; }
    cut(g, &shell, 0.42, 0.52, 0.2, warm); let two = shell.at(v3(0., 0.47, -0.03)).rx(0.2); cut(g, &two, 0.25, 0.3, 0.7, warm * 0.8); cone(g, &two.at(v3(0., 0.262, 0.01)).rx(0.6), 0.1, 0.01, 0.22, 5, rgb(0xe6d2ee), 0.25);
    g.glow(shell.pt(UP * 0.4), 0.85, rgb(0xffd080) * ((0.1 + 0.26 * night) * warm));
    // The neck nods along.
    let h = m.at(v3(0., 0.30 + b, 0.42)).rz(0.06 * sin(t * 1.7) * (1. + hello)); snail(g, &m, &h, t, hello);
    g.who_end();
}
#[inline(never)]
fn snail(g: &mut Gfx, m: &M, h: &M, t: f32, hello: f32) {
    use crate::sculpt::{blink, eyes, stroke, tube, Eyes}; let (_, near) = crate::sculpt::detail(g, m); let (skin, hem, pale) = (rgb(0xb27e58), rgb(0x8c5c4a), rgb(0xd6b48c));
    // The foot ripples as snails' feet do.
    loft(g, OPAQUE, if near < 2 { &[0, 1, 2, 3, 4, 5] } else { &[0, 2, 5] }, [12, 8, 5, 4][near], 3, &mut |i| { let (z, r) = [(-0.77f32, 0.01f32), (-0.60, 0.115), (-0.32, 0.225), (0.0, 0.265), (0.27, 0.225), (0.46, 0.02)][i]; let r = r * (1. + 0.035 * sin(t * 2.2 + i as f32 * 1.9)); Ring { c: m.pt(v3(0., 0.03, z)), x: m.x * r, y: m.y * (0.036f32).min(r), top: hem, low: hem * 0.8 } });
    loft(g, OPAQUE, [&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12][..], &[0, 2, 3, 4, 5, 6, 7, 9, 10, 12], &[0, 3, 5, 7, 9, 12], &[0, 4, 6, 9, 12]][near], [12, 8, 5, 4][near], 3, &mut |i| {
        let [y, z, a, rx, ry] = SNAIL[i]; let (s, c) = (sin(a), cos(a)); let m = if i < NAPE { m } else { h }; let low = if i < 4 { hem } else if i < 8 { pale } else { pale.lerp(rgb(0xc08068), 0.3) }; Ring { c: m.pt(v3(0., y, z)), x: m.x * rx, y: m.y * (s * ry) - m.z * (c * ry), top: skin * 0.88, low }
    });
    // Two long feelers with an eye at each end. To greet a friend one of them waves.
    let open = 0.8 * blink(t, 0.6);
    for s in [-1.0f32, 1.] {
        let wave = if s < 0. { hello } else { 0. }; let w = 0.015 * sin(t * 1.9 + s) + wave * (0.05 + 0.055 * sin(t * 6.)); let e = v3((0.13 + w) * s, 0.565 - 0.3 * w * wave, 0.12 + 0.03 * wave); let tip = skin.lerp(pale, 0.6);
        tube(g, h, OPAQUE, 8, 3, near, &[v3(0.065 * s, 0.34, 0.08), v3(0.075 * s, 0.42, 0.092), v3((0.10 + 0.3 * w) * s, 0.50 + 0.12 * w * wave, 0.105), e - v3(0., 0.016, 0.), e + v3(0.003 * s, 0.026, 0.), e + v3(0.006 * s, 0.052, 0.)], &[0.05, 0.034, 0.025, 0.054, 0.052, 0.012], 1., &|i| if i > 2 { tip } else { skin });
        if near > 1 { continue; }
        // `eyes` draws pairs, so each of these two lies on its own mirror line.
        eyes(g, &h.at(e).ry(0.38 * s), &Eyes { at: v3(0., 0.004, 0.048), n: v3(0., 0.04, 1.), r: (0.037, 0.0435), white: v3(0., 0., 0.), iris: rgb(0x4e3828), pupil: 0.76, lid: skin, open, slant: 0. });
        if near == 0 { tube(g, h, OPAQUE, 6, 3, near, &[v3(0.095 * s, 0.262, 0.15), v3(0.125 * s, 0.258, 0.2), v3(0.142 * s, 0.264 + 0.3 * w, 0.222), v3(0.152 * s, 0.272 + 0.3 * w, 0.232)], &[0.046, 0.025, 0.016, 0.004], 1., &|_| skin); }
    }
    let u = 0.02 + 0.01 * hello; stroke(g, h, &[v3(-0.072, 0.253 + u, 0.215), v3(-0.045, 0.243, 0.229), v3(0., 0.236 - 0.2 * u, 0.236), v3(0.045, 0.243, 0.229), v3(0.072, 0.253 + u, 0.215)], 0.007, v3(0., 0., 1.), rgb(0x74443a));
}

// ---- the test ----
/// Waits until the spark is home again.
fn watch(g: &mut Game) -> bool { g.hear_out(); for _ in 0..30 { if !shows(g) { return g.tale(K) == ASKED; } g.rest(0.5); } false }
/// Goes to a crystal round the outside of Glint, never brushing another, and rings it with E or by walking into it.
fn strike(g: &mut Game, k: usize, touch: bool) {
    let c = SING[k]; let i = GLINT + (c - GLINT) * 0.62; let (a, b) = (g.pos - GLINT, c - GLINT); if a.x * b.x + a.z * b.z < 0.3 { let mut s = v3(-b.z, 0., b.x).norm(); if s.dot(a) < 0. { s = s * -1.; } g.walk_to(GLINT + (s + b.norm() * 0.2) * 1.25, 0.35, 5.); }
    g.walk_to(i, 0.35, 5.); if touch { g.walk_to(c, 0.58, 3.); g.walk_to(i, 0.3, 3.); } else { g.press_e(); } g.rest(0.3);
}
/// Copies the dance from where it stands. True when that worked.
fn copy(g: &mut Game, touch: bool) -> bool { let r = round(g); for i in 0..long(g) { if !turn(g) || done(g) != i { return false; } let k = hop(g, i); strike(g, k, touch); } round(g) == r + 1 }
/// Plays the whole story the way a child would and says whether it can be finished.
pub fn try_it(g: &mut Game) -> bool {
    g.setup_tale(K, 30., -32.); g.walk_to(go(SHARD, 34., 0., -32.5), 1., 10.);
    // The crystals ring before Glint has asked, but nothing counts yet; and there is no bridge.
    strike(g, 2, true); if g.tale(K) != NEW || g.tales.got[K] != 0 { return false; }
    let meet = go(SHARD, 40.9, 0., -35.); g.walk_to(meet, 0.4, 6.); g.press_e(); if g.tale(K) != ASKED || !shows(g) || !watch(g) { return false; }
    if !copy(g, false) || !shows(g) || !watch(g) { return false; }
    // One right, then a wrong one: the crystals giggle, and the same dance is shown again.
    let n = g.tales.n[K]; let k = hop(g, 0); strike(g, k, true); if done(g) != 1 { return false; } let bad = (0..4).find(|q| *q != k && *q != hop(g, 1)).unwrap_or(0); strike(g, bad, false);
    if misses(g) != 1 || done(g) != 0 || round(g) != 1 || g.tales.n[K] != n || !watch(g) || !copy(g, true) || !watch(g) { return false; }
    // Twice wrong: the right one wiggles. Glint shows the dance again when asked.
    for _ in 0..2 { let bad = (hop(g, 0) + 1) % 4; strike(g, bad, false); if !watch(g) { return false; } } g.rest(3.); if help(g) != Some(hop(g, 0)) { return false; }
    g.walk_to(meet, 0.4, 6.); g.press_e(); if !shows(g) || !watch(g) || !copy(g, false) || g.tale(K) != READY { return false; }
    g.rest(FLIGHT + 0.5); if g.tale(K) != DONE { return false; } g.rest(GROW + 1.);
    // The crystals answer a note. Then up to the rim, and over the dell on foot.
    g.press_note(2); if !matches!(sound(g), Some((7, _))) { return false; }
    g.walk_to(go(SHARD, 35.5, 0., -33.2), 1., 12.); g.walk_to(go(SHARD, 30., 0., -33.6), 0.8, 12.); g.walk_to(WEST, 0.5, 8.); let mid = WEST.lerp(EAST, 0.5); if !g.walk_to(mid, 0.4, 12.) || g.pos.y < 3. || !g.grounded { return false; }
    // It has no edge to slip from: walking sideways goes nowhere, and only a jump leads down.
    for _ in 0..60 { let i = g.steer(mid.x, mid.z + 30.); g.update(1. / 30., &i); } if g.pos.y < 3. || !g.grounded { return false; }
    g.walk_to(EAST, 0.6, 12.) && g.tale(K) == DONE && g.healthy()
}
/// For the tireless player: the crystal to ring next, once the dance has been shown.
#[cfg(feature = "count")] pub(super) fn answer(g: &Game) -> Option<V3> { if turn(g) { Some(SING[hop(g, done(g))]) } else { None } }
#[cfg(feature = "count")] pub(super) fn strike_at(g: &mut Game) { if turn(g) { let k = hop(g, done(g)); strike(g, k, false); } }
