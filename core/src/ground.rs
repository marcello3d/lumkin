//! Two ways in that lie in the ground itself: the gap round Glassmere with its drawbridge, and the cliffs and the cold of Highcrag.
//! The shapes of the ground are planned in `lay.rs` (`lips`, `BRIDGE`, `cliff`) and carved by `shape.rs`; the rock faces of the gap are in `world.rs`.
use super::*;
use crate::{tex, wide::{Place, NOTHING}};

/// The crank clicks this long before the bridge lets go; then the seconds until it first touches the far lip, and until it lies still.
const CLICK: f32 = 0.75; const DROP: f32 = 1.25; const STILL: f32 = 2.3;
/// Metres a second straight up the cliff, and how steep the ground must be to count as cliff.
const UP: f32 = 1.05; const STEEP: f32 = 1.35;
const WOOD_A: V3 = rgb(0x9a7048); const WOOD_B: V3 = rgb(0x7c5738); const ROPE: V3 = rgb(0xcdb78c); const IRON: V3 = rgb(0x5a5866);

pub struct Ways {
    /// Sliding back down the cliff, for so many seconds more. How cold it is, 0 to 1. Carried out of Glassmere by the wind.
    pub slip: f32, pub cold: f32, carried: bool,
    /// In the air, and has been over the open gap: a lip is not caught from far below.
    pub over: bool,
}
impl Ways { pub const fn new() -> Ways { Ways { slip: 0., cold: 0., carried: false, over: false } } }

pub const BRIDGE_P: Place = Place { region: GLASS, r: GAP_IN + MOAT + 3., see: 95., collide: |w, p| posts(w, p), draw: |s, g, night| s.draw_gap(g, night), mark: |s, g, at, all| s.mark_bridge(g, at, all), ..NOTHING };
pub const CLIFF_P: Place = Place { region: CRAG, see: 72., draw: |s, g, _| { s.draw_cliff(g); s.draw_cold(g) }, ..NOTHING };

impl Game {
    /// Seconds since the bridge was let go; below zero while the crank still clicks.
    fn falling(&self) -> f32 { self.path.thru_t - CLICK }
    /// While it comes down, and nobody is walking, the eye turns to watch.
    pub(super) fn bridge_show(&self) -> Option<f32> { if self.path.thru != GLASS as u8 || self.falling() > STILL + 0.6 || self.speed > 0.3 || self.closed(GLASS) || !self.by(BRIDGE, 6.) { return None; } let d = BRIDGE + OUT * 5.5 - self.pos; Some(atan2(d.x, d.z)) }
    /// Where the falling bridge is: its angle above level.
    fn bridge_angle(&self) -> f32 {
        if self.closed(GLASS) { return 1.5 + 0.012 * sin(self.t * 0.9); }
        if self.path.thru != GLASS as u8 || self.falling() >= STILL { return 0.; }
        // It starts slowly, falls ever faster, then bounces twice, lower each time.
        let t = self.falling(); if t < 0. { return 1.5 - 0.02 * (1. + t / CLICK) + 0.008 * sin(t * 40.); } if t < DROP { let k = t / DROP; return 1.48 * (1. - k * k * (0.35 + 0.65 * k)); }
        let t = t - DROP; if t < 0.6 { 0.115 * sin(t * (PI / 0.6)) } else { 0.035 * sin((t - 0.6) * (PI / 0.45)).max(0.) }
    }
    pub(super) fn set_bridge(&mut self) { self.world.bridge = !self.closed(GLASS) && (self.path.thru != GLASS as u8 || self.falling() > DROP); }
    /// Each step outdoors, before anyone moves.
    pub(super) fn ground_step(&mut self, dt: f32) {
        let was = self.world.bridge; self.set_bridge();
        if self.path.thru == GLASS as u8 && self.falling() < 0. && (self.path.thru_t * 8.) as i32 != ((self.path.thru_t - dt) * 8.) as i32 { self.synth.play(Tone::Blip, 240. + 60. * self.path.thru_t, -90., 0.04, 0.2); }
        if !was && self.world.bridge && self.path.thru == GLASS as u8 && self.falling() < STILL {
            // It lands with a thump, in a puff of dust.
            self.synth.play(Tone::Blip, 95., -60., 0.35, 0.5); self.synth.play(Tone::Whale, 70., -30., 0.4, 0.35);
            for s in [-1.0f32, -0.5, 0., 0.5, 1.0] { let q = BRIDGE + OUT * (MOAT + 0.8) + v3(OUT.z, 0., -OUT.x) * (s * WIDE_B); let y = self.world.floor(q.x, q.z) + 0.15; self.burst(v3(q.x, y, q.z), 5, rgb(0xcdbb98), 0.9); }
        }
        // At the edge without a friend who could leap it: a word about the bridge, once nothing else is being said.
        if self.closed(GLASS) && !self.can(GALE) && self.grounded && self.act == Act::Free { let d = self.pos - REGIONS[GLASS].at; let d = d.x * d.x + d.z * d.z; let r = GAP_IN + MOAT; if d > r * r && d < (r + 2.6) * (r + 2.6) && (self.quiet() || self.path.back == GLASS as u8 && self.path.back_t < 6.) { self.back(GLASS); } }
        // Too small for the wind: whoever drops into Glassmere from high up before the bridge is down is set down outside.
        let d = self.pos - REGIONS[GLASS].at; let d2 = d.x * d.x + d.z * d.z; let high = !self.grounded && self.closed(GLASS) && !self.mount && !self.can(GLIDE) && self.act == Act::Free;
        if self.ways.carried && (!high || d2 > (GAP_IN + MOAT + 2.) * (GAP_IN + MOAT + 2.)) { self.ways.carried = false; }
        else if high && d2 < GAP_IN * GAP_IN && self.pos.y > self.world.floor(self.pos.x, self.pos.z) + 6.5 { self.ways.carried = true; }
        if self.ways.carried { self.adrift(d.x, d.z, dt); }
    }
    /// The wind takes someone in the air gently outwards.
    fn adrift(&mut self, dx: f32, dz: f32, dt: f32) { let o = v3(dx, 0., dz + 1e-3).norm(); self.vel.y = self.vel.y.max(-1.2); self.vel.x += (o.x * 7.5 - self.vel.x) * (dt * 4.).min(1.); self.vel.z += (o.z * 7.5 - self.vel.z) * (dt * 4.).min(1.); }
    /// In the gap the wind is wild, and a light heart alone does not carry a small one over.
    pub(super) fn gusty(&self) -> bool { !self.mount && !self.can(GLIDE) && self.closed(GLASS) && chasm(self.pos.x, self.pos.z) }
    /// How far below the ground feet may be and still find it.
    pub(super) fn reach(&mut self) -> f32 { if self.grounded { self.ways.over = false; } else if self.closed(GLASS) && chasm(self.pos.x, self.pos.z) { self.ways.over = true; } if !self.ways.over { 1.6 } else if self.mount && self.path.mane > 0. { 0.9 } else { 0.45 } }
    /// The ropes along the bridge keep walkers on it, and Gale too.
    pub(super) fn on_ropes(&mut self) {
        if !self.world.bridge { return; } let Some(y) = self.world.deck(self.pos.x, self.pos.z) else { return }; if abs(self.pos.y - y) > 0.5 { return; }
        let (dx, dz) = (self.pos.x - BRIDGE.x, self.pos.z - BRIDGE.z); let (a, s) = (dx * OUT.x + dz * OUT.z, dx * OUT.z - dz * OUT.x); if a < 0.2 || a > MOAT - 0.2 { return; }
        let most = WIDE_B - 0.4; if abs(s) > most { let by = s - clamp(s, -most, most); self.pos.x -= OUT.z * by; self.pos.z += OUT.x * by; let v = self.vel.x * OUT.z - self.vel.z * OUT.x; if v * s > 0. { self.vel.x -= OUT.z * v; self.vel.z += OUT.x * v; } }
    }
    /// On the bridge, the way straight off its side.
    pub(super) fn bridge_side(&self) -> Option<V3> { if !self.world.bridge { return None; } self.world.deck(self.pos.x, self.pos.z)?; let s = (self.pos.x - BRIDGE.x) * OUT.z - (self.pos.z - BRIDGE.z) * OUT.x; Some(v3(OUT.z, 0., -OUT.x) * if s < 0. { -1. } else { 1. }) }

    /// Which side to hop off Gale: the one with ground under it, and on the bridge along it.
    pub(super) fn hop_side(&self, s: V3) -> V3 { if self.bridge_side().is_some() { return OUT * 0.9; } let none = |k: f32| self.world.ground(self.pos.x + s.x * k, self.pos.z + s.z * k).is_none(); if none(1.6) && !none(-1.6) { s * -1. } else { s } }

    /// Highcrag: called after each move, before the feet find the ground. `from` is where the move began.
    pub(super) fn crag_step(&mut self, from: V3, dt: f32) {
        let w = &mut self.ways; w.slip = (w.slip - dt).max(0.); w.cold = (w.cold - dt * 0.5).max(0.);
        let c = REGIONS[CRAG].at; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); let d2 = dx * dx + dz * dz; if d2 > 22. * 22. || self.act == Act::Ride { self.ways.slip = 0.; return; }
        let d = sqrt(d2).max(0.01); let o = v3(dx, 0., dz) * recip(d); let shut = self.closed(CRAG); let able = self.stage == 3 && self.can(CLIMB | COAT); let may = !self.mount && (able || !shut);
        let y = self.world.floor(self.pos.x, self.pos.z); let (lip, foot) = cliff(atan2(dz, dx)); let base = self.world.floor(c.x + o.x * (foot + 0.5), c.z + o.z * (foot + 0.5));
        let part = clamp((y - base) / (LEDGE - base), 0., 1.); if d < foot && !self.can(COAT) { self.ways.cold = self.ways.cold.max(part); }
        if d > foot + 1.0 { return; }
        let at = |k: f32| self.world.floor(self.pos.x + o.x * k, self.pos.z + o.z * k); let steep = (at(-0.25) - at(0.25)) * 2.;
        if shut && (d < lip - 0.25 || !able && part > 0.7 && steep < STEEP) {
            // Up on the ledge. Deep inside, on firm ground, counts as having come in: nobody is ever shut in.
            if self.grounded && (able || d < 13.) { self.open_way(CRAG); }
            else if !able { if self.grounded { self.cold_wind(o); let v = self.vel.x * o.x + self.vel.z * o.z; if v < 2.8 { self.vel.x += o.x * (2.8 - v); self.vel.z += o.z * (2.8 - v); } } else { self.adrift(dx, dz, dt); } }
            return;
        }
        if d < lip - 0.6 { return; }
        // The face itself.
        let rise = y - from.y; let foothold = self.pos.y < y + 0.1; if !foothold { return; }
        let (px, pz) = (self.pos.x - from.x, self.pos.z - from.z); let inn = -(px * o.x + pz * o.z);
        let tries = !may && !self.mount && self.can(CLIMB); let most = if self.stage < 3 { 0.5 } else { 0.82 };
        // Nobody stands with their nose in the rock: there is a little room along the foot.
        let room = foot + if self.mount { 0.95 } else { 0.5 }; if part < 0.2 && d < room && !((may || tries && self.ways.slip <= 0.) && inn > 0.) {
            let by = (inn.max(0.) + dt * if self.ways.slip > 0. { 2.4 } else { 1.5 }).min(room - d); self.pos.x += o.x * by; self.pos.z += o.z * by; let v = self.vel.x * o.x + self.vel.z * o.z; if v < 0. { self.vel.x -= o.x * v; self.vel.z -= o.z * v; }
            if inn > 0. && !tries { self.back(CRAG); } return; }
        if steep < STEEP && !(rise > 0.35 && inn > 0.) { return; }
        if self.ways.slip <= 0. && (may || tries && part < most) {
            // Paw over paw. Whoever lets go of the keys just holds on.
            if rise > 0. && inn > 0. {
                let k = (UP * dt * recip(rise)).min(1.); self.pos.x = from.x + px * k; self.pos.z = from.z + pz * k;
                self.vel.x = px * k * recip(dt); self.vel.z = pz * k * recip(dt); self.vel.y = 0.; self.climbing(o, dt);
            } else if may && inn > -0.004 { if self.path.climb > 0. { self.path.climb = (self.path.climb + dt * 3.).min(1.); } }
            else if tries { self.ways.slip = 0.6; }
            return;
        }
        if tries && self.ways.slip <= 0. && inn > 0. {
            // Out of puff, or too cold: down again, slowly.
            self.ways.slip = 2.4; self.squash = 0.3; self.synth.play(Tone::Blip, 330., -170., 0.4, 0.2); if self.stage == 3 { self.cold_wind(o); } else { self.path.back_t = self.path.back_t.max(6.1); self.back(CRAG); }
            for k in 0..5 { let q = self.pos + v3(0., 0.8, 0.) + o * 0.3; let v = v3(o.x + 0.3 * sin(k as f32 * 2.), 0.5, o.z + 0.3 * cos(k as f32 * 2.)); self.part(q, v, rgb(0xf4f6ff), 0.7, 0.); }
        }
        // Not up here. Along the foot of the cliff is fine, and off the face one slides, gently.
        if rise > 0.01 && inn > 0. {
            self.pos.x += o.x * inn; self.pos.z += o.z * inn; let v = self.vel.x * o.x + self.vel.z * o.z; if v < 0. { self.vel.x -= o.x * v; self.vel.z -= o.z * v; }
            if self.world.floor(self.pos.x, self.pos.z) > from.y + 0.12 { self.pos.x = from.x; self.pos.z = from.z; }
            if !tries { self.back(CRAG); }
        }
        if steep > STEEP { let s = 1.5 * recip(steep) + 0.12; self.pos.x += o.x * s * dt; self.pos.z += o.z * s * dt; self.ways.slip = self.ways.slip.max(0.12);
            // Down on all fours, nose to the wall.
            if !self.mount { self.path.climb = (self.path.climb + dt * 9.).min(1.); let a = atan2(-o.x, -o.z); self.yaw += wrap_angle(a - self.yaw) * (dt * 14.).min(1.); self.vel.x *= 1. - (dt * 12.).min(1.); self.vel.z *= 1. - (dt * 12.).min(1.); }
            if self.rng.f() < dt * 9. { self.pebble(o); } }
    }
    fn pebble(&mut self, o: V3) { let s = self.rng.range(-0.4, 0.4); let q = self.pos + v3(o.z * s, self.rng.range(0.1, 0.7), -o.x * s) + o * 0.12; let v = o * self.rng.range(0.4, 1.1) + v3(0., 0.7, 0.); let c = [rgb(0x9a928c), rgb(0x7c7672), rgb(0xb4aca2)][(self.rng.f() * 2.99) as usize]; self.part(q, v, c, 0.85, 9.); }
    fn climbing(&mut self, o: V3, dt: f32) {
        self.path.climb = (self.path.climb + dt * 9.).min(1.); let was = self.walk; self.walk += dt * 5.2; let a = atan2(-o.x, -o.z); self.yaw += wrap_angle(a - self.yaw) * (dt * 10.).min(1.);
        // Each new hold: a small tap, and a few crumbs of stone.
        if floor(was * (1. / PI)) != floor(self.walk * (1. / PI)) { self.synth.play(Tone::Blip, 210. + 40. * self.rng.f(), -120., 0.05, 0.12); self.pebble(o); self.pebble(o); }
        if self.walk > TAU { self.walk -= TAU; }
    }
    /// Up here it bites: a shiver, a flurry, and a word about it.
    fn cold_wind(&mut self, o: V3) { if !self.can(COAT) { self.ways.cold = 1.; } if self.path.back != CRAG as u8 || self.path.back_t > 6. { for k in 0..14 { let a = k as f32 * 2.4; let q = self.pos + v3(cos(a), 0.4 + 0.08 * k as f32, sin(a)) - o * 1.2; self.part(q, o * 3.2 + v3(0.4 * sin(a), -0.2, 0.4 * cos(a)), rgb(0xffffff), 0.9, 0.); } } self.back(CRAG); }

    /// Beside the cliff the eye stays out of the rock, and so does the line from it to the pet.
    pub(super) fn cliff_eye(&self, eye: V3) -> V3 {
        let c = REGIONS[CRAG].at; let at = |p: V3| { let (x, z) = (p.x - c.x, p.z - c.z); let d = sqrt(x * x + z * z).max(0.01); (d, v3(x, 0., z) * recip(d)) }; let (p, _) = at(self.pos); if p > 26. || p < 17. || eye.y > LEDGE + 2.6 { return eye; }
        let ends = |o: V3| cliff(atan2(o.z, o.x)); let mut e = eye;
        for _ in 0..3 {
            let (d, o) = at(e); let (lip, foot) = ends(o); if d < lip - 0.4 || p < foot { return eye; } if d < foot + 1. { e = e + o * (foot + 1. - d); }
            let l = v3(e.x - self.pos.x, 0., e.z - self.pos.z); let t = clamp(((c.x - self.pos.x) * l.x + (c.z - self.pos.z) * l.z) * recip(l.dot(l).max(0.1)), 0., 1.); if t < 0.12 { continue; }
            let (r, o) = at(self.pos + l * t); let least = ends(o).1 + 0.6; if r < least { e = e + o * ((least - r) * recip(t)).min(2.); }
        }
        e
    }

    /// With the cliff right behind the pet the eye looks down over its lip. The picture cannot tilt far, so close to the rock the eye also steps aside.
    pub(super) fn cliff_over(&self, eye: V3) -> Option<V3> {
        let c = REGIONS[CRAG].at; let (px, pz) = (self.pos.x - c.x, self.pos.z - c.z); let p2 = px * px + pz * pz; if p2 > 26. * 26. || p2 < 18. * 18. || self.pos.y > LEDGE - 1.2 || self.act == Act::Ride { return None; }
        let l = v3(eye.x - self.pos.x, 0., eye.z - self.pos.z); let far = l.len(); if far < 0.5 { return None; } let mut l = l * recip(far); let (lip, foot) = cliff(atan2(pz, px)); if p2 < foot * foot { return None; }
        // Where the line backwards from the pet crosses the lip.
        let cross = |l: V3| { let b = px * l.x + pz * l.z; let q = b * b - p2 + lip * lip; if b > 0. || q < 0. { 99. } else { -b - sqrt(q) } }; let mut t = cross(l); if t > far - 0.3 { return None; }
        let high = LEDGE - self.pos.y - 0.1; let turn = if px * l.z - pz * l.x > 0. { -0.1f32 } else { 0.1 }; let (sn, cs) = (sin(turn), cos(turn)); let mut n = 0; while t * 1.25 < high && n < 14 { l = v3(l.x * cs - l.z * sn, 0., l.x * sn + l.z * cs); t = cross(l); n += 1; }
        let m = (high * recip(t)).max(0.5); let k = 5.6 * inv_sqrt(1. + m * m); let e = self.pos + l * k + v3(0., 0.5 + m * k, 0.); if n == 0 && e.y < eye.y { None } else { Some(e) }
    }

    // ---- looks ----
    /// How the pet is held: flat against the wall as it climbs, trembling in the cold. The drawing itself is left as it is.
    pub(super) fn held(&self, m: M, p: &mut Pose) -> M {
        if self.room > 0 || self.mount { return m; } let k = smooth(0., 1., self.path.climb); let mut m = m;
        if k > 0. {
            let f = v3(sin(self.yaw), 0., cos(self.yaw)); let up = clamp(self.world.climb(self.pos - f * 0.35, f).max(self.world.climb(self.pos + f * 0.15, f)), 0., 4.); let tilt = k * (PI * 0.5 - atan2(1., up));
            // The weight goes from side to side, and each reach pulls the body up a little.
            let reach = abs(cos(self.walk)); let s = sin(self.walk); m = m.at(v3(0.05 * s * k, 0.05 * k, -0.3 * k)).rx(-tilt * 0.84).at(v3(0., 0., 0.09 * reach * k)).ry(0.13 * s * k).rz(0.07 * s * k); p.speed = if self.ways.slip > 0. { 0.12 } else { p.speed.max(0.62 * k) }; p.air = 0.; p.look *= 1. - k;
        }
        let c = self.ways.cold; if c > 0.25 { m = m.at(v3(0.011 * sin(self.t * 47.) * c, 0., 0.006 * sin(self.t * 39.) * c)).rz(0.02 * c * sin(self.t * 43.)); p.squash = p.squash.max(0.14 * c); p.blink = p.blink.max(if c > 0.8 { 0.45 } else { 0. }); }
        m
    }
    /// The coat is worn wherever it is cold: all over Highcrag, and at the foot of its cliff.
    fn coat_on(&self) -> bool { if self.room > 0 || !self.can(COAT) { return false; } let c = REGIONS[CRAG].at; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); dx * dx + dz * dz < 21. * 21. }
    /// A knitted coat, snug round the body, with a pale hem, a band of moths' wings and a thick rolled collar. It follows the trunk in `models.rs`.
    #[inline(never)]
    pub(super) fn draw_coat(&self, g: &mut Gfx, base: M, p: &Pose) {
        if !self.coat_on() { return; } const K: [[f32; 4]; 3] = [[0.40, 0.72, 1.06, 0.72], [0.50, 0.88, 0.98, 1.0], [0.53, 1.0, 1.12, 1.12]];
        let k = stage_scale(p.stage) * 1.14; if !g.sees(base.t + v3(0., 0.7 * k, 0.), 1.3 * k) { return; } let [high, long, girth, neck] = K[(p.stage.max(1) as usize - 1).min(2)];
        let px = g.focal * g.detail * recip((base.t - g.eye).dot(g.fw).max(0.5)); let seg = if px > 34. { 10 } else if px > 20. { 8 } else { 6 };
        let sw = p.swim; let w = p.walk + sw * p.t * 5.; let v = lerp(p.speed, 0.22 + 0.2 * p.speed, sw); let nap = p.sleep; let sq = p.squash; let breath = sin(p.t * 2.4);
        let m = base.scale(v3(k * (1. + sq * 0.2), k * (1. - sq * 0.3), k * (1. + sq * 0.2))); let pitch = 0.08 * (1. - nap) + 0.1 * sw + 0.14 * v * v * sin(w + 0.4);
        let y = high + v * (0.022 * sin(2.0 * w) + 0.035 * v * sin(w - 0.9)) + 0.006 * breath - 0.3 * sq.max(-0.25) * high; let y = lerp(lerp(y, 0.215 * girth, nap), 0.2 * girth, p.ride); let fat = girth * (1. + 0.02 * breath + 0.08 * nap);
        const RED: V3 = rgb(0xc2454a); const DEEP: V3 = rgb(0x9c3440); const MILK: V3 = rgb(0xf1e4c9);
        // Along the back: place, rise, half-width, half-height, wool. Two rings close together make a clean stripe.
        const RINGS: [(f32, f32, f32, f32, u8); 9] = [(-0.352, 0.0, 0.190, 0.198, 1), (-0.335, 0.0, 0.215, 0.222, 1), (-0.262, 0.0, 0.226, 0.232, 1), (-0.25, 0.0, 0.226, 0.232, 0), (-0.06, 0.012, 0.206, 0.216, 0), (-0.05, 0.012, 0.206, 0.216, 1), (0.02, 0.014, 0.207, 0.22, 1), (0.03, 0.014, 0.207, 0.222, 0), (0.305, 0.022, 0.206, 0.246, 0)];
        const ALL_OF: [u8; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8]; const FEW: [u8; 6] = [1, 2, 3, 5, 7, 8];
        loft(g, FURRY, if px > 18. { &ALL_OF } else { &FEW }, seg, 0, &mut |i| { let (z, rise, rx, ry, c) = RINGS[i]; let bend = nap * (0.08 - 1.2 * z * z); let c = if c == 1 { MILK } else { RED };
            Ring { c: m.pt(v3(bend, y + z * pitch + rise, z * long)), x: m.x * (rx * fat), y: m.y * (ry * fat), top: c, low: if c.y > 150. { c * 0.9 } else { DEEP } } });
        // The collar, rolled over once, where the neck leaves the shoulders.
        let chest = v3(0., y + 0.29 * pitch + 0.05, 0.3 * long); let top = chest + v3(0., 0.2 * neck + 0.02 * v * sin(w - 1.6), 0.12 + 0.05 * v).lerp(v3(-0.1, -0.02, 0.2), nap); let dir = (top - chest).norm(); let side = v3(0., dir.z, -dir.y);
        if px > 11. { loft(g, FURRY, &[0, 1, 2], seg, 0, &mut |i| { let (t, r) = [(0.12, 0.17), (0.34, 0.232), (0.56, 0.165)][i]; Ring { c: m.pt(chest.lerp(top, t)), x: m.x * (r * lerp(fat, 1., 0.3)), y: m.dir(side) * (r * 1.1), top: rgb(0xd4585a), low: rgb(0xb8444c) } }); }
    }
    /// The cliff's skin of rock, over the plain slope of the ground: broken faces in ledges, darker at the foot, with snow wherever it can lie.
    fn draw_cliff(&self, g: &mut Gfx) {
        if !MONO { self.cliff_part(g, 0, 96, true); return; }
        // In twelve pieces, each filmed on its own, and only those that turn towards the eye.
        let c = REGIONS[CRAG].at; let (ex, ez) = (g.eye.x - c.x, g.eye.z - c.z); if ex * ex + ez * ez < 16.5 * 16.5 { return; }
        for k in 0..12 { let a = (k as f32 + 0.5) * (TAU / 12.); let o = v3(cos(a), 0., sin(a)); let r = cliff(a).0; let mid = v3(c.x + o.x * r, 2.4, c.z + o.z * r);
            if (g.eye - mid).dot(o) < -5. || !g.sees(mid, 6.) { continue; } show(g, 100 + k as u32, (self.dark() * 8.) as u32, 120, &M::trans(mid), &mut |g| self.cliff_part(g, k * 8, k * 8 + 8, false)); }
        self.cliff_part(g, 0, 0, true);
    }
    #[inline(never)]
    fn cliff_part(&self, g: &mut Gfx, from: usize, to: usize, holds: bool) {
        const N: usize = 96; const STEP: f32 = TAU / N as f32; let c = REGIONS[CRAG].at; let (ex, ez) = (g.eye.x - c.x, g.eye.z - c.z); if ex * ex + ez * ez < 16.5 * 16.5 { return; }
        // For each row: how far down the slope, how far up the face, how much it stands out, how much it wavers, and the stone above it.
        const ROW: [(f32, f32, f32, f32, V3); 5] = [(-0.16, -0.06, 0.06, 0.1, rgb(0x8d8078)), (0.27, 0.27, 0.10, 0.34, rgb(0xa99a8b)), (0.52, 0.56, 0.24, 0.36, rgb(0x9d958f)), (0.66, 0.80, 0.02, 0.26, rgb(0xb9aea3)), (0.93, 1.0, 0.16, 0.16, rgb(0xdfe7f0))];
        let gate = atan2(path::GATE[CRAG].z - c.z, path::GATE[CRAG].x - c.x); let snow = rgb(0xe4ebf3); let tan = rgb(0xc4aa86);
        let worn = |a: f32| smooth(1.5, 0.5, abs(wrap_angle(a - gate)) * 18.);
        let col = |i: usize, rough: bool| { let a = i as f32 * STEP; let (ox, oz) = (cos(a), sin(a)); let (lip, foot) = cliff(a); let y = |r: f32| self.world.floor(c.x + ox * r, c.z + oz * r); let (low, top) = (y(foot + 0.2), y(lip - 0.35)); let calm = 1. - 0.75 * worn(a);
            let mut out = [V3::default(); 6]; for (r, (t, h, o, w, _)) in ROW.iter().enumerate() { let n = |k: usize| (hash((r * 211 + i + k * 1000) as u32 + 5000) - 0.5) * calm; let mid = r > 0 && r < 4; let q = foot - 1.25 * t + o + 0.1 + (n(0) + 0.28 * calm) * w; let b = a + if mid { n(2) * 0.034 } else { 0. }; out[r] = v3(c.x + cos(b) * q, low + (top - low) * (h + if mid { n(1) * 0.17 } else { 0. }), c.z + sin(b) * q); }
            let q = lip - if rough { 1.6 } else { 0.8 }; out[5] = v3(c.x + ox * q, y(lip - 0.8) - if rough { 0.3 } else { 0.05 }, c.z + oz * q); out };
        // The glow of the wings falls softly on flat stone: each facet has one tone, and would flash like glass.
        let lamp = g.env.lamp; g.env.lamp = lamp * 0.3;
        let mut last: Option<(usize, [V3; 6])> = None; let mut i = from;
        while i < to {
            let a = (i as f32 + 0.5) * STEP; let r = cliff(a).0; let q = v3(c.x + r * cos(a), 2.4, c.z + r * sin(a)); let d = g.eye - q; let far = d.x * d.x + d.z * d.z; let rough = far > 30. * 30.; let step = if rough && i & 1 == 0 { 2 } else { 1 }; let (n, k) = (i, (i + step) % N); i += step;
            if (d.x * cos(a) + d.z * sin(a)) < -0.8 || far < 7. && g.eye.y > LEDGE + 0.5 || !g.sees(q, 2.9) { continue; }
            let p = match last { Some((j, p)) if j == n => p, _ => col(n, rough) }; let q = col(k, rough); let (w, mut j) = (worn(a), 0); let f = q;
            while j < 5 { let m = if rough && j < 4 { j + 2 } else { j + 1 };
                // Every facet has one tone. This side of the mountain never sees the sun, so the open sky models it.
                let mut facet = |a: V3, b: V3, e: V3, k: usize| { let u = (b - a).cross(e - a).norm(); if g.away(a, u) { return; } let sky = 0.74 + 0.34 * clamp(u.y, 0., 1.) + 0.2 * clamp(u.x * 0.8 - u.z * 0.3, -1., 1.) + 0.16 * hash((n * 31 + j * 7 + k) as u32 + 7000);
                    let ink = ROW[j].4.lerp(tan, 0.6 * w); let lies = if j == 4 { 1. - 0.7 * w } else { 0.55 * smooth(0.5, 0.75, u.y) * (1. - w) }; let bright = lerp(lerp(1.75, 1.0, smooth(-0.1, 0.45, u.dot(g.env.sun_dir))), 1.12, self.dark()); let l = g.shade((a + b + e) * (1. / 3.), u, ink.lerp(snow, lies) * (sky * bright).min(if j == 4 { 1. } else { 9. }));
                    let uv = |q: V3, x: i16| (x, (q.y * -340.) as i16); let v = [a, b, e].map(|q| { let near_p = { let (r, s) = (q - p[0], q - f[0]); r.x * r.x + r.z * r.z < s.x * s.x + s.z * s.z }; let (x, y) = uv(q, ((n * 5 % 16 + if near_p { 0 } else { 5 }) * 64) as i16); g.project(q, l).uv(x, y) });
                    #[cfg(feature = "mono")] if g.film { g.tri_mode(TEXTURED + tex::STONE, &v[0], &v[2], &v[1], true); return; }
                    g.tri_mode(TEXTURED + tex::STONE, &v[0], &v[1], &v[2], false); };
                if (n + j) & 1 == 0 { facet(p[j], p[m], q[m], 0); facet(p[j], q[m], q[j], 1); } else { facet(p[j], p[m], q[j], 0); facet(q[j], p[m], q[m], 1); }
                j = m; }
            last = Some((k, q));
        }
        g.env.lamp = lamp; if !holds { return; }
        // Where the path meets it, paws have worn holds into the stone, left and right.
        let o = v3(cos(gate), 0., sin(gate)); let s = v3(-o.z, 0., o.x); let (lip, foot) = cliff(gate); let d = path::GATE[CRAG] - g.eye; if d.x * d.x + d.z * d.z > 20. * 20. || d.x * o.x + d.z * o.z > 0. { return; }
        let (low, top) = (self.world.floor(c.x + o.x * (foot + 0.2), c.z + o.z * (foot + 0.2)), self.world.floor(c.x + o.x * (lip - 0.35), c.z + o.z * (lip - 0.35)));
        g.env.lamp = lamp * 0.25;
        for k in 0..7 { let h = 0.13 + 0.125 * k as f32; let side = if k & 1 == 0 { -0.29f32 } else { 0.29 } + 0.12 * (hash(k as u32 + 40) - 0.5);
            // On the skin of rock, so between the rows it is made of. A little ledge, worn smooth, with a dark hollow above it for the paw.
            let r = (0..3).find(|&r| h < ROW[r + 1].1).unwrap_or(3); let ((t0, h0, o0, w0, _), (t1, h1, o1, w1, _)) = (ROW[r], ROW[r + 1]); let u = (h - h0) * recip(h1 - h0); let out = foot - 1.25 * lerp(t0, t1, u) + lerp(o0, o1, u) + 0.13 + 0.07 * lerp(w0, w1, u);
            let p = v3(c.x + o.x * out, low + (top - low) * h, c.z + o.z * out) + s * side; let up = v3(0., 1., 0.) - o * 0.3; let v = |g: &Gfx, x: f32, y: f32, z: f32, n: V3, c: V3| g.vert(p + s * x + up * y + o * z, n, c); let fw = (o + up * 0.4).norm(); let (dark, pale, low) = (rgb(0xa88e78), rgb(0x9c8768), rgb(0xb49c7c) * 1.55);
            for (n, c, q) in [(fw, dark, [(-0.17, 0., 0.01), (0.17, 0., 0.01), (0.1, 0.13, 0.), (-0.1, 0.13, 0.)]), (up.norm(), pale, [(-0.21, 0., -0.1), (0.21, 0., -0.1), (0.16, -0.01, 0.13), (-0.16, -0.01, 0.13)]), (fw, low, [(-0.16, -0.01, 0.13), (0.16, -0.01, 0.13), (0.1, -0.15, -0.04), (-0.1, -0.15, -0.04)])] {
                let v = q.map(|(x, y, z)| v(g, x, y, z, n, c)); g.tri::<OPAQUE>(v[0], v[1], v[2], false); g.tri::<OPAQUE>(v[0], v[2], v[3], false); } }
        g.env.lamp = lamp;
    }
    fn dark(&self) -> f32 { let d = self.day; smooth(0.5, 0.58, d) * smooth(0.98, 0.9, d) }
    /// Snow blows over the edge of the cold land, thicker for those who have no coat.
    #[inline(never)]
    fn draw_cold(&self, g: &mut Gfx) {
        let c = REGIONS[CRAG].at; let (dx, dz) = (self.pos.x - c.x, self.pos.z - c.z); let d = sqrt(dx * dx + dz * dz); let bare = !self.can(COAT); let k = smooth(25., 17.5, d); if k <= 0. || self.room > 0 { return; }
        let o = v3(dx, 0., dz + 1e-3).norm(); let s = v3(o.z, 0., -o.x); let n = (if bare { 26. + 30. * self.ways.cold } else { 14. } * k) as u32; let white = rgb(0xffffff).mulv(g.env.sky_amb + g.env.sun * 0.6).lerp(rgb(0xffffff), 0.35);
        // Each flake runs over the lip, falls and is carried out, over and over.
        for i in 0..n { let (a, b, f) = (hash(i * 7 + 11), hash(i * 7 + 12), hash(i * 7 + 13)); let u = self.t * (0.32 + 0.25 * b) + f; let u = u - floor(u); let r = d.min(20.) - 3.4 + 7.5 * u; let q = c + o * r + s * ((a - 0.5) * 11. + 0.5 * sin(self.t * 1.3 + i as f32));
            let y = self.world.floor(q.x, q.z).max(self.pos.y - 0.4) + 0.3 + 2.8 * b + 0.3 * sin(self.t * 2. + i as f32 * 1.7) - 0.9 * u; let q = v3(q.x, y, q.z); if (q - g.eye).dot(g.fw) > 0.8 { g.speck(q, (1.0 + 0.9 * f) * SF * smooth(0., 0.15, u) * smooth(1., 0.8, u), white); } }
    }
    fn mark_bridge(&self, g: &mut Gfx, at: &dyn Fn(f32, f32) -> (i32, i32), all: bool) {
        let up = self.closed(GLASS); let n = if all { 7 } else { 14 }; let w = if all { 0 } else { 2 };
        for k in 0..=n { let a = (MOAT + 1.) * k as f32 / n as f32 - 0.5; if up && a > 1.6 { break; } for s in -w..=w { let s = s as f32 * 0.55; let (x, y) = at(BRIDGE.x + OUT.x * a + OUT.z * s, BRIDGE.z + OUT.z * a - OUT.x * s); g.rect(x, y, if all { 1 } else { 2 }, if all { 1 } else { 2 }, if k & 1 == 0 { rgb(0xc79a64) } else { rgb(0xa87c4c) }); } }
    }

    /// Mist in the gap, and the drawbridge.
    #[inline(never)]
    fn draw_gap(&self, g: &mut Gfx, night: f32) {
        let c = REGIONS[GLASS].at; let (ex, ez) = (g.eye.x - c.x, g.eye.z - c.z); let e = sqrt(ex * ex + ez * ez);
        if e < GAP_IN + MOAT + 14. {
            // A few slow puffs far down, near the eye only.
            let day = g.env.sun + g.env.sky_amb; let lit = v3(214., 218., 222.).mulv(day).lerp(g.env.horizon, 0.45); let a0 = atan2(ez, ex); let first = floor(a0 / 0.16) - 3.;
            for i in 0..8 { let n = first + i as f32; let h = (n as i32 + 400) as u32; let a = n * 0.16 + 0.05 * sin(self.t * 0.11 + n); let r = GAP_IN + MOAT * (0.3 + 0.4 * hash(h * 3)); let p = v3(c.x + r * cos(a), -4.6 + 1.1 * hash(h * 3 + 1) + 0.35 * sin(self.t * 0.23 + n * 1.9), c.z + r * sin(a));
                if !base_there(p) || !g.sees(p, 2.6) { continue; } let s = g.project(p, V3::default()); if s.w == 0. { continue; } let size = (2.0 + hash(h * 3 + 2)) * g.focal * s.w * (1. / (65000. * NEAR)); if s.x > -size && s.x < W as f32 + size && s.y < H as f32 + size { g.disc(s.x, s.y, size.min(38. * SF), lit * 0.92, 2, s.w as u16); } }
        }
        self.drawbridge(g, night);
    }
    fn drawbridge(&self, g: &mut Gfx, night: f32) {
        if !MONO { self.draw_bridge(g, night); return; } let far = BRIDGE - g.eye; let far = far.x * far.x + far.z * far.z; if far > 75. * 75. || !g.sees(BRIDGE + OUT * 3. + v3(0., 4.5, 0.), 8.) { return; }
        // It mostly stands still, up or down. The veil it turns to between the eye and the pet comes and goes, and is not filmed.
        let dusk = wide::dusk(g); let th = self.bridge_angle(); if th > 1. && far < 14. * 14. { self.draw_bridge(g, night); } else { show(g, 183, (th > 0.) as u32 * 128 + (th * 20.) as u32 * 2 + (far > 28. * 28.) as u32 + dusk(6), if th > 0. && !self.closed(GLASS) { 1 } else { 90 }, &M::trans(v3(BRIDGE.x, 1., BRIDGE.z)), &mut |g| self.draw_bridge(g, night)); }
        if far < 45. * 45. { let c = self.crank_at(); let c = v3(c.x, self.world.floor(c.x, c.z), c.z); if g.sees(c + v3(0., 0.8, 0.), 1.5) { let turning = !self.closed(GLASS) && self.path.thru == GLASS as u8 && self.falling() < STILL; show(g, 184, turning as u32 + dusk(7), if turning { 1 } else { 90 }, &M::trans(c), &mut |g| self.crank(g, &line)); } }
    }
    #[inline(never)]
    fn draw_bridge(&self, g: &mut Gfx, night: f32) {
        let far = BRIDGE - g.eye; let far = sqrt(far.x * far.x + far.z * far.z); if far > 75. || !g.sees(BRIDGE + OUT * 3. + v3(0., 4.5, 0.), 8.) { return; }
        let up = v3(0., 1., 0.); let side = v3(OUT.z, 0., -OUT.x); let y0 = self.world.deck_at(0.); let hinge = v3(BRIDGE.x, y0, BRIDGE.z); let th = self.bridge_angle(); let (s, co) = (sin(th), cos(th)); let (al, nr) = (OUT * co + up * s, up * co - OUT * s);
        let at = |a: f32, z: f32, h: f32| hinge + al * a + side * z + nr * (h + self.world.deck_at(a) - y0);
        // One lit face with its own outward side; hidden ones cost nothing.
        let face = |g: &mut Gfx, q: [V3; 4], n: V3, c: V3| { if if wide::filming(g) { g.away(q[0], n) } else { (g.eye - q[0]).dot(n) <= 0. } { return; } let mut v = q.map(|p| g.vert(p, n, c));
            // A film keeps faces that are only just turned away, so there each has to know its own front.
            let film = wide::filming(g); if film && (q[1] - q[0]).cross(q[2] - q[0]).dot(n) > 0. { v.swap(1, 3); } g.tri::<OPAQUE>(v[0], v[1], v[2], film); g.tri::<OPAQUE>(v[0], v[2], v[3], film); };
        let mut veil = false; let rough = far > 28.; let len = MOAT + 1.4; let n = if rough { 4 } else { 12 };
        // Standing between the eye and the pet it turns to a pale veil, as trees do.
        if th > 1. { let along = |p: V3| ((p.x - BRIDGE.x) * OUT.x + (p.z - BRIDGE.z) * OUT.z, (p.x - BRIDGE.x) * side.x + (p.z - BRIDGE.z) * side.z); let ((ea, es), (pa, ps)) = (along(g.eye), along(self.pos));
            if ea > 0.2 && pa < 0. && pa > -9. && abs(lerp(es, ps, ea / (ea - pa))) < WIDE_B + 0.7 { veil = true; } }
        // Beams below, planks across them.
        if veil { for t in [-1.0f32, 1.0] { let q = |a: f32, z: f32| g.vert(at(a, z, -0.05), nr * -1., WOOD_A); let v = [q(0., 0.03 * t), q(len, 0.03 * t), q(len, WIDE_B * t), q(0., WIDE_B * t)]; g.tri::<HALF>(v[0], v[1], v[2], false); g.tri::<HALF>(v[0], v[2], v[3], false); } }
        if !rough && !veil { for z in [-1.02f32, 1.02] { for k in 0..2 { let (a, b) = (-0.3 + len * 0.5 * k as f32, -0.3 + len * 0.5 * (k + 1) as f32); let p = |a: f32, z: f32, h: f32| at(a, z, h); face(g, [p(a, z - 0.13, -0.32), p(b, z - 0.13, -0.32), p(b, z + 0.13, -0.32), p(a, z + 0.13, -0.32)], nr * -1., WOOD_B * 0.9); for t in [-1.0f32, 1.0] { face(g, [p(a, z + 0.13 * t, -0.32), p(b, z + 0.13 * t, -0.32), p(b, z + 0.13 * t, -0.1), p(a, z + 0.13 * t, -0.1)], side * t, WOOD_B); } } } }
        if !veil { for k in 0..n { let step = len / n as f32; let (h, h2) = (hash(k as u32 + 700), hash(k as u32 + 740)); let (a, b) = (-0.45 + step * k as f32, -0.45 + step * (k + 1) as f32 - if rough { 0. } else { 0.05 }); let w = WIDE_B + 0.1 * (h - 0.5); let c = WOOD_A.lerp(WOOD_B, h2) * (0.92 + 0.22 * h);
            face(g, [at(a, -w, 0.), at(b, -w, 0.), at(b, w, 0.), at(a, w, 0.)], nr, c); face(g, [at(a, -w, -0.11), at(b, -w, -0.11), at(b, w, -0.11), at(a, w, -0.11)], nr * -1., c * 0.8);
            if far < 16. { for t in [-1.0f32, 1.0] { face(g, [at(a, w * t, -0.11), at(b, w * t, -0.11), at(b, w * t, 0.), at(a, w * t, 0.)], side * t, c * 0.75); } } } }
        if th > 0.02 { face(g, [at(len - 0.45, -WIDE_B, -0.11), at(len - 0.45, WIDE_B, -0.11), at(len - 0.45, WIDE_B, 0.), at(len - 0.45, -WIDE_B, 0.)], al, WOOD_B); }
        // On its underside, to be seen while it stands: a pale moon over the water, worn by the weather.
        if th > 0.3 && !veil && (g.eye - hinge).dot(nr) < 0. { let mid = at(2.75, 0., -0.36); let n = nr * -1.; let mut ring = |r: f32, dx: f32, dy: f32, lift: f32, c: V3| { let o = mid + side * dx + al * dy + n * lift; let v = g.vert(o, n, c); let mut last = g.vert(o + side * r, n, c); for j in 1..=10 { let a = j as f32 * TAU / 10.; let q = g.vert(o + side * (r * cos(a)) + al * (r * sin(a)), n, c); g.tri::<OPAQUE>(v, last, q, false); last = q; } };
            ring(0.98, 0., 0., 0., rgb(0xdfe6ea).lerp(rgb(0xfff0c0), night * 0.5)); ring(0.78, 0.38, 0.26, 0.02, WOOD_A * 0.82); }
        // The gate: two strong posts and a beam, on the far side.
        let foot = |a: f32, z: f32| { let q = BRIDGE + OUT * a + side * z; v3(q.x, self.world.floor(q.x, q.z) - 0.3, q.z) };
        let tall = 4.0; let posts = [-1.0f32, 1.0].map(|t| foot(-0.55, 1.95 * t)); let square = |p: V3| M::trans(p).ry(atan2(OUT.x, OUT.z) + PI * 0.25);
        for p in posts { prism(g, &square(p), 0.3, 0.22, tall + 0.3, 4, WOOD_B * 1.05, 0., tex::STONE); prism(g, &M::trans(p), 0.55, 0.42, 0.62, 6, rgb(0x8f8a88), 0., tex::STONE); }
        let (l, r) = (posts[0] + up * (tall - 0.05), posts[1] + up * (tall - 0.05)); let over = (r - l).norm() * 0.5;
        for (o, n) in [(OUT * 0.17, OUT), (OUT * -0.17, OUT * -1.)] { face(g, [l - over + o, r + over + o, r + over + o + up * 0.34, l - over + o + up * 0.34], n, WOOD_A); } for (h, n) in [(0., up * -1.), (0.34, up)] { face(g, [l - over - OUT * 0.17 + up * h, r + over - OUT * 0.17 + up * h, r + over + OUT * 0.17 + up * h, l - over + OUT * 0.17 + up * h], n, WOOD_A * 0.9); }
        // Ropes from the posts to the deck, and a hand rope along both sides that unfolds as the bridge comes down.
        for (i, p) in posts.iter().enumerate() { let t = if i == 0 { -1.0f32 } else { 1.0 }; let (a, b) = (*p + up * (tall - 0.2), at(5.6, 1.44 * t, 0.05)); let sag = (a + b) * 0.5 - up * (0.05 + 0.5 * co); line(g, a, sag, 0.035, ROPE); line(g, sag, b, 0.035, ROPE);
            if !rough { let k = 0.8 * clamp(co * 1.2, 0.12, 1.); let mut last = *p + up * 1.35; for a in [1.2f32, 3.6, 6.0, 8.3] { let (q, e) = (at(a, 1.42 * t, 0.), at(a, 1.42 * t, k)); line(g, q, e, 0.05, WOOD_B); let mid = (last + e) * 0.5 - nr * 0.14 * co; line(g, last, mid, 0.028, ROPE); line(g, mid, e, 0.028, ROPE); last = e; } } }
        // Two short posts wait for it on this side.
        for t in [-1.0f32, 1.0] { let p = foot(MOAT + 1.15, 1.9 * t); if !rough || night > 9. { prism(g, &square(p), 0.2, 0.16, 1.35, 4, WOOD_B, 0., tex::STONE); prism(g, &M::trans(p + up * 0.95), 0.2, 0.2, 0.16, 6, ROPE, 0., tex::STONE); } }
        if !MONO && far < 45. { self.crank(g, &line); }
    }
    /// The crank: a drum of rope between two posts, and a wheel with handles that spins while the bridge falls.
    #[inline(never)]
    fn crank(&self, g: &mut Gfx, line: &dyn Fn(&mut Gfx, V3, V3, f32, V3)) {
        let c = self.crank_at(); let c = v3(c.x, self.world.floor(c.x, c.z), c.z); if !g.sees(c + v3(0., 0.8, 0.), 1.5) { return; } let up = v3(0., 1., 0.); let side = v3(OUT.z, 0., -OUT.x); let turn = 9. * (1. - clamp(self.bridge_angle() / 1.48, 0., 1.)) + 0.4 + if self.closed(GLASS) || self.path.thru != GLASS as u8 { 0. } else { 1.6 * (self.path.thru_t / CLICK).min(1.) };
        for z in [-0.45f32, 0.45] { for a in [-0.28f32, 0.28] { line(g, c + side * z + OUT * a - up * 0.1, c + side * z + up * 0.98, 0.075, WOOD_B); } }
        let axle = c + up * 0.86; let m = M { x: OUT * cos(turn) + up * sin(turn), y: side, z: up * cos(turn) - OUT * sin(turn), t: axle - side * 0.36 }; prism(g, &m, 0.2, 0.2, 0.72, 8, ROPE * 0.95, 0., tex::STONE); prism(g, &M { t: axle - side * 0.5, ..m }, 0.07, 0.07, 1.25, 5, IRON, 0., tex::STONE);
        let hub = axle + side * 0.7; let mut last = hub + m.x * 0.52; for j in 1..=6 { let a = j as f32 * TAU / 6.; let q = hub + m.x * (0.52 * cos(a)) + m.z * (0.52 * sin(a)); line(g, last, q, 0.045, WOOD_A); line(g, hub, q + (q - hub) * 0.38, 0.034, WOOD_A * 1.05); last = q; }
        let post = BRIDGE - OUT * 0.55 + side * 1.95; let to = v3(post.x, self.world.floor(post.x, post.z) + 3.6, post.z); line(g, axle + up * 0.2, to, 0.03, ROPE);
    }
}
/// A length of rope or a thin pole, turned to the eye.
fn line(g: &mut Gfx, a: V3, b: V3, w: f32, c: V3) { let e = (g.eye - a).norm(); let x = (b - a).cross(e).norm() * w; let n = (e + v3(0., 0.7, 0.)).norm(); let v = [a - x, a + x, b + x, b - x].map(|p| g.vert(p, n, c)); g.tri::<OPAQUE>(v[0], v[1], v[2], false); g.tri::<OPAQUE>(v[0], v[2], v[3], false); }
/// The posts at both ends of the bridge, and the crank.
fn posts(w: &World, p: &mut V3) {
    let (dx, dz) = (p.x - BRIDGE.x, p.z - BRIDGE.z); let (a, s) = (dx * OUT.x + dz * OUT.z, dx * OUT.z - dz * OUT.x); if abs(s) > 4. || a < -4. || a > MOAT + 3. { return; }
    for (x, z, r, h) in [(-0.55, 1.95, 0.5, 4.), (-0.55, -1.95, 0.5, 4.), (MOAT + 1.15, 1.9, 0.3, 1.3), (MOAT + 1.15, -1.9, 0.3, 1.3), (-1.6, 1.9, 0.62, 1.2)] { let (u, v) = (a - x, s - z); let d = u * u + v * v; if d < r * r && d > 1e-6 && p.y < w.floor(p.x, p.z).max(0.) + h { let k = r * inv_sqrt(d) - 1.; p.x += (OUT.x * u + OUT.z * v) * k; p.z += (OUT.z * u - OUT.x * v) * k; } }
}
/// Test hooks.
impl Game {
    pub fn setup_air(&mut self, x: f32, y: f32, z: f32) { self.pos = v3(x, y, z); self.grounded = false; self.vel = V3::default(); }
    pub fn steed_at(&self) -> (V3, bool) { (self.steed, self.world.ground(self.steed.x, self.steed.z).is_some()) }
    pub fn setup_steed(&mut self, x: f32, z: f32) { self.mount = false; self.steed = v3(x, self.world.floor(x, z), z); self.steed_to = self.steed; }
    pub fn standing(&self) -> bool { self.grounded }
    pub fn sky_at(&self, x: f32, z: f32) -> bool { self.world.ground(x, z).is_none() }
    pub fn setup_look(&mut self, x: f32, z: f32) { let a = atan2(x - self.pos.x, z - self.pos.z); self.yaw = a; self.cam_yaw = a; self.cut = true; }
    pub fn setup_season(&mut self, s: u8) { self.world.set_season(s, self.pos); self.world.prev = s; self.world.wave = WAVE_MAX; self.world.refresh(); }
    pub fn floor_at(&self, x: f32, z: f32) -> f32 { self.world.floor(x, z) }
    pub fn act_now(&self) -> u8 { self.act_code() }
    /// Walks round the water of Glassmere, by the shorter way, to a point on its shore.
    pub fn walk_round(&mut self, x: f32, z: f32) -> bool {
        let c = REGIONS[GLASS].at; for _ in 0..12 { let (a, b) = (atan2(self.pos.z - c.z, self.pos.x - c.x), atan2(z - c.z, x - c.x)); let d = wrap_angle(b - a); if abs(d) < 0.4 { break; } let a = a + clamp(d, -0.45, 0.45); let q = v3(c.x + 15.2 * cos(a), 0., c.z + 15.2 * sin(a)); self.walk_to(q, 1., 6.); }
        self.walk_to(v3(x, 0., z), 0.9, 8.)
    }
    pub fn feather_on(&mut self) { self.feather = 45.; }
}
/// The gap is open sky here, not beyond the edge of the land.
fn base_there(p: V3) -> bool { p.x * p.x + p.z * p.z < 68. * 68. }
