//! The last good night: Lantern Lull from the top of the tower, each note answered by a land, and what the lamp did that night.
use super::*;

#[allow(dead_code)]
impl Game {
    pub(super) fn lull_start(&mut self) { self.set(Act::Lull); self.learn_i = 0; self.day = 0.66; self.fade = 0.8; self.say("Say good night with the lamp", ""); }
    pub(super) fn lull_note(&mut self, n: usize) {
        if self.learn_i < 6 { if SONGS[2][self.learn_i] as usize == n { self.learn_i += 1; if self.learn_i == 6 { self.say("One more. Hold any note you like", ""); } } else { self.say("Nearly! Listen once more", ""); } }
    }
    pub(super) fn lulling(&mut self, dt: f32, leave: bool) {
        if self.learn_i < 6 { if leave { self.set(Act::Free); } return; }
        if self.learn_i == 6 { if self.path.hum > 2. { self.learn_i = 7; self.act_t = 0.; self.say("And the whole land said good night", ""); } return; }
        let _ = dt; if self.act_t > 8. { self.path.can |= ENDED; self.dirty = true; self.day = 0.04; self.set(Act::Free); self.fade = 1.; }
    }
    /// Far lights: one over every land whose story is told.
    pub(super) fn draw_lights(&self, _g: &mut Gfx, _night: f32) {}
}
