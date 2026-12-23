//! The cocoon: gathering thistle fluff, spinning it beside the lamp, the season that passes, and what is different on waking.
use super::*;

/// Where the tufts hang, in Thistledown.
pub const TUFT_AT: [V3; 3] = [v3(-39.5, 0., 47.5), v3(-29., 0., 36.5), v3(-41., 0., 37.)];
/// How long the sleep lasts, in seconds.
pub const SLEEP: f32 = 42.;
#[allow(dead_code)]
impl Game {
    /// The tufts still hanging are the last ones of the list.
    pub(super) fn tuft_next(&self) -> V3 { TUFT_AT[self.path.fluff.min(2) as usize] }
    pub(super) fn cocoon_step(&mut self, _dt: f32) {
        if !self.wants_cocoon() || self.path.fluff >= TUFTS || self.act != Act::Free { return; }
        let c = self.tuft_next(); if self.by(c, 1.) && self.path.soft { self.path.fluff += 1; self.dirty = true; let q = self.pos + v3(0., 1., 0.); self.burst(q, 18, rgb(0xffffff), 1.4); self.synth.play(Tone::Chime, SCALE[1 + self.path.fluff as usize], 0., 1., 0.2); self.tell(["", "Soft as a cloud! Two more tufts", "So fluffy! One more tuft", "Enough fluff! Now to the lamp"][self.path.fluff as usize]); }
    }
    pub(super) fn cocoon_start(&mut self) { self.set(Act::Cocoon); self.path.fluff = 0; self.path.lesson_n = 0.; self.fade = 0.6; self.tell("Round and round, soft and warm..."); }
    pub(super) fn cocooning(&mut self, dt: f32, any: bool) {
        self.day += dt * 0.09; if any { self.path.lesson_n += 1.; let q = v3(TOWER.x + 1.6, self.world.floor(TOWER.x + 1.6, TOWER.z + 1.6) + 0.8, TOWER.z + 1.6); let c = self.wing(); self.burst(q, 5, c, 1.2); self.synth.play(Tone::Chime, SCALE[self.path.lesson_n as usize % 5], 0., 0.6, 0.2); }
        if self.act_t < SLEEP { return; }
        self.stage = 3; self.days = (self.days + 7) % 21; self.gift = 0; self.grow = 0.; let p = self.pos; let n = (self.world.season + 1) & 3; self.world.set_season(n, p); self.day = 0.06; self.tummy = 0.6; self.joy = 1.; self.energy = 1.; self.dirty = true;
        self.set(Act::Dance); self.fade = 0.8; self.burst(p + v3(0., 0.8, 0.), 40, rgb(0xfff0b0), 2.6); self.say("Look at you! Look at your WINGS!", ""); self.msg_t = 5.; self.then("A whole season went by while you slept"); self.then("Now you are big enough for the wind");
    }
    pub(super) fn draw_cocoon(&self, _g: &mut Gfx) {}
}
