//! The photo booth: every character alone on a plain ground, for character sheets and for measuring what each one costs.
use super::*;
/// Name, height in metres that fills the picture, and how far the feet are below the middle of it.
pub const CAST: [(&str, f32); 29] = [("Lumkin, baby", 1.15), ("Lumkin, young", 1.6), ("Lumkin, grown", 2.0), ("Gale", 2.5), ("The Keeper", 1.6), ("Miss Fern", 1.75), ("Mr Moss", 1.75), ("Pip", 1.75), ("Mope", 1.3), ("Mope, cheered up", 1.3), ("Tiny friend", 0.7), ("Sky whale", 7.5),
    ("Wick", 1.7), ("Ollo", 1.7), ("Nana Burr", 1.6), ("Nib: Titter", 0.85), ("Nib: Glim", 0.85), ("Nib: Tuft", 0.95), ("Oona Slow", 1.9), ("Crumb", 1.75), ("Neighbour 1", 1.6), ("Neighbour 2", 1.6), ("Neighbour 3", 1.6), ("Bulla", 1.8), ("Singers", 1.4), ("Glint", 1.6), ("Riding, baby", 2.6), ("Riding, young", 2.6), ("Riding, grown", 2.6)];
impl Game {
    /// Draws character `k` seen from `turn` (0 is from the front) at time `t`. `near` 0 fills the picture; otherwise it is the camera's distance in play.
    /// Returns triangles drawn.
    pub fn portrait(&mut self, fb: &mut [u16], zb: &mut [u16], k: usize, turn: f32, near: f32, t: f32, wave: f32, night: bool) -> u32 {
        let (env, dark) = daylight(if night { 0.75 } else { 0.25 }, 1); let mut env = env; env.fog0 = 60.; env.sun_dir = v3(0.35, 0.72, 0.6).norm(); env.sun_dir = { let (s, c) = (sin(turn), cos(turn)); let d = env.sun_dir; v3(d.x * c + d.z * s, d.y, d.z * c - d.x * s) };
        self.t = t; self.pos = v3(0., 0., 3.4); let tall = CAST[k].1; let mut g = Gfx::new(fb, zb, env, None);
        let far = if near > 0. { near } else { tall * 3.2 }; if near <= 0. { g.focal = 135. * SF * 3.2 / 1.08; }
        let mid = v3(0., tall * if near > 0. { 0.42 } else { 0.47 }, 0.); let up = if near > 0. { 0.32 } else { 0.16 }; g.look(mid + v3(sin(turn), up, cos(turn)) * far, mid);
        let (sky, floor) = if night { (rgb(0x2a3148), rgb(0x343b52)) } else { (rgb(0xa9b3b4), rgb(0x8f998f)) };
        (g.env.zenith, g.env.horizon, g.env.abyss) = (sky, sky, sky); g.sky(); let c = floor; let r = tall * 1.1; if k != 11 { let v = |g: &Gfx, a: f32| g.project(v3(r * cos(a), -0.01, r * sin(a)), c); let o = g.project(v3(0., -0.01, 0.), c); for j in 0..24 { let (a, b) = (v(&g, j as f32 * TAU / 24.), v(&g, (j + 1) as f32 * TAU / 24.)); g.tri::<OPAQUE>(o, a, b, false); } shadow(&mut g, v3(0., 0.02, 0.), tall * 0.3, 0.8); }
        let m = M::trans(v3(0., 0., 0.)); let d = if near > 0. { near * near } else { 6. }; let z = v3(0., 0., 0.); let n = dark; self.tris = 0; let was = g.tris;
        g.who();
        match k {
            0..=2 => { let mut p = self.pose(n); p.stage = k as u8 + 1; p.speed = 0.; p.walk = 0.; p.sleep = 0.; p.blink = 0.; p.squash = 0.; p.ride = 0.; p.air = 0.; p.swim = 0.; p.chew = 0.; p.flap = 0.; p.happy = 0.; p.look = 0.; p.crown = false; p.scarf = (k == 2) as u8; p.wing = rgb(0x7fc4c0); p.t = t; lumkin(&mut g, m, &p); }
            3 => steed(&mut g, m, 0., 0., false, true, t),
            4 => keeper(&mut g, m, t, wave, n),
            5..=7 => { let i = k - 5; let (coat, hair, skin) = [(rgb(0x5a8a6a), rgb(0x3a2a24), rgb(0x9a6a48)), (rgb(0x6a5a8a), rgb(0xb8b0a8), rgb(0xd8a882)), (rgb(0xb06a3c), rgb(0x7a3a20), rgb(0xb88058))][i]; person(&mut g, m, t, wave, coat, hair, skin, i as u8) }
            8 | 9 => mope(&mut g, m.at(v3(0., 0.62, 0.)), 0.55, NOTE_COL[2], (k == 9) as u8 as f32, 0., t),
            10 => pal(&mut g, m.at(v3(0., 0.34, 0.)), t),
            11 => whale(&mut g, m.at(v3(0., 3.4, 0.)), t),
            12 => crag::wick(&mut g, m.scale(v3(1.22, 1.22, 1.22)), t, wave, d),
            13 => glass::ollo(self, &mut g, z, d, n),
            14 => wood::nana(&mut g, m.scale(v3(1.2, 1.2, 1.2)), t, wave, d),
            15..=17 => wood::puff(&mut g, m.scale(v3(1.3, 1.3, 1.3)), k - 15, t, d),
            18 => dunes::oona(&mut g, m.scale(v3(1.25, 1.25, 1.25)), t, d, 0., 0.15 * wave, 0.6, true, n),
            19 => thistle::crumb(self, &mut g, z, d, n),
            20..=22 => thistle::folk(&mut g, &m, k - 20, d, wave, false, n, t),
            23 => fen::bulla(self, &mut g, z, d, 0., n),
            24 => for i in 0..3 { fen::singer(&mut g, &m.at(v3([-0.75, 0., 0.75][i], 0., 0.)), i, d, wave, 0., n, t + i as f32 * 1.9); },
            26.. => { let mut p = self.pose(n); p.stage = k as u8 - 25; p.speed = 0.; p.walk = 0.; p.sleep = 0.; p.blink = 0.; p.squash = 0.; p.ride = 1.; p.air = 0.; p.swim = 0.; p.chew = 0.; p.flap = 0.; p.happy = 0.; p.look = 0.; p.crown = false; p.scarf = (k == 28) as u8; p.wing = rgb(0x7fc4c0); p.t = t; steed(&mut g, m, 1.2, wave, wave > 0., true, t); rider(&mut g, m, &p, 1.2, wave, wave); }
            _ => shard::glint(&mut g, m.scale(v3(1.12, 1.12, 1.12)), t, wave, d, 1., n),
        }
        g.who_end(); g.finish(); g.tris - was
    }
}
