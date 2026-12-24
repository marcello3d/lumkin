//! What Miss Fern says, and when. The worked example for all the others: see VOICES.md for how she should sound.
//! She teaches Tansy, who asks everything, and Quill, who says one word a day. She has never been off the isle, and would never say so.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as fern.NAME.
pub(in crate::game) use crate::story::said::fern::{HUNGRY, STILL_HUNGRY, MUSIC, STILL_MUSIC, FOUND, CHEST, MOSS_NEEDS, PIP_NEEDS, NAP, STILL_NAP, LEARNED, SOFT_FEET, WINGS_SEEN, HATS_SEEN, EVENING, SNOW, LEAVES, GALE_READS, HUMMED, ANSWERED, MOPES, COINS_SUM, CLOUD, LAMP, YAWNS, BLINKED, SEVEN, FAR_AWAY};

// ---- her errands ----

// ---- Soft Feet ----

// ---- the wings, and the hats ----

// ---- nothing in particular ----

impl Game {
    /// E, next to Miss Fern. Her lesson and her surprise at the wings come before this.
    pub(in crate::game) fn fern_talks(&mut self) {
        let q = self.quest as usize;
        if q < 6 {
            let (from, want, ..) = QUESTS[q];
            if self.qs == 1 && want == Want::Meet(0) || self.qs == 2 && from == 0 { self.reveal(); }
            else if from == 0 && self.qs < 2 { let new = self.qs == 0; self.qs = 1; self.dirty = true; self.speak(Who::Fern, match (q, new) { (0, true) => HUNGRY, (0, _) => STILL_HUNGRY, (_, true) => MUSIC, _ => STILL_MUSIC }); }
            else { self.speak(Who::Fern, if self.qs == 3 { CHEST[q] } else if from == 1 { MOSS_NEEDS } else { PIP_NEEDS }); }
        } else {
            let night = self.day > 0.54 && self.day < 0.95; let (dark, season) = (!self.lit, self.world.season); let ended = self.can(ENDED);
            self.chat(Who::Fern, &[(ended, SEVEN), (self.lit && !ended, LAMP), (self.lit && self.closed(FEN), YAWNS), (night, EVENING), (season == 3, SNOW), (season == 2, LEAVES), (dark && self.done(THISTLE), HUMMED), (self.can(GALE), GALE_READS),
                (dark, ANSWERED), (dark, MOPES), (self.lit, BLINKED), (true, COINS_SUM), (true, CLOUD), (self.lights() > 1, FAR_AWAY)]);
        }
        if self.can(SOFT) && !self.done(THISTLE) { self.speak_then(Who::Fern, SOFT_FEET); } else { self.see_hat(0); if q > 5 { self.class_adds(); } }
    }
    pub(in crate::game) fn fern_naps(&mut self, again: bool) { self.speak(Who::Fern, if again { STILL_NAP } else { NAP }); }
    pub(in crate::game) fn fern_learned(&mut self) { self.speak(Who::Fern, LEARNED); }
}
