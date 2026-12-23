//! What the seven ways in look like: fluff, mist, ferns, wind, sand, yawning pools and ringing crystals, closed, opening and at rest.
use super::*;

#[allow(dead_code)]
impl Game {
    pub(super) fn draw_rings(&self, g: &mut Gfx, _night: f32) {
        for k in 1..LANDS { if !self.closed(k) { continue; } let c = REGIONS[k].at; let r = REGIONS[k].r + path::RIM - 0.6; let ink = rgb(REGIONS[k].ink);
            for i in 0..90 { let a = i as f32 * TAU / 90.; let p = v3(c.x + r * cos(a), 0., c.z + r * sin(a)); let d = p - g.eye; if d.x * d.x + d.z * d.z > 700. { continue; } let y = self.world.floor(p.x, p.z) + 0.7 + 0.5 * sin(self.t * 1.7 + i as f32 * 2.3); g.speck(v3(p.x, y, p.z), 5. * SF, ink); } }
        if self.path.shine > 0. { let p = self.pos + v3(0., 0.7, 0.); g.glow(p, 3.2 * smooth(0., 2., self.path.shine), self.wing() * 0.5); }
    }
}
