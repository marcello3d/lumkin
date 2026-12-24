//! What the pupils, the sky whale, the Mopes and the Great Mope say, and when: see VOICES.md.
//! The whale knows the answer to the whole riddle, and looks at the moon whenever it comes near it. The Mopes do not know what they are, until Bulla has said it.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as others.NAME.
pub(in crate::game) use crate::story::said::others::{CLASS, CLASS_LIT, ABOARD, HEAVIER, LOW, NEIGHBORS, CHEESE, CLOUDS, REMEMBERED, FLY_NOW, NOT_YET, SIGH, CHEERED, SAID, LEARNED, WHERE_TO, HOW, AGAIN, EGGS, SO_MANY, VIEW, WARM};

// ---- Tansy, who asks everything, and Quill, who says one word a day ----

// ---- the sky whale ----

// ---- the Mopes ----

// ---- the Great Mope ----

impl Game {
    /// After Miss Fern, now and then, the class has something to add.
    pub(in crate::game) fn class_adds(&mut self) { let r = self.rng.next() as usize >> 8; if r & 3 != 0 { return; } let r = r >> 2; self.speak_then(Who::Pupils, if self.lit && r & 1 == 1 { CLASS_LIT[r / 2 % 3] } else { CLASS[r / 2 % if self.lit { 3 } else { 6 }] }); }
    pub(in crate::game) fn whale_aboard(&mut self) {
        let grown = self.stage == 3; self.chat(Who::Whale, &[(self.can(ENDED), REMEMBERED), (true, ABOARD), (self.done(GLASS), LOW), (grown, HEAVIER), (true, CLOUDS), (!self.lit, NEIGHBORS), (true, CHEESE)]); self.then("Steer into the cloud puffs!");
    }
    pub(in crate::game) fn whale_teaches(&mut self, learned: bool) { self.speak(Who::Whale, if learned { FLY_NOW } else { NOT_YET }); if learned { self.then("Hold Z to fly!"); } }
    /// A Mope that comes close, as long as none has been cheered up, once a day of play; and the first that has been. All the others are too quick for a box.
    pub(in crate::game) fn mope_sighs(&mut self) { self.speak_then(Who::Mope, SIGH[self.days as usize % 3]); }
    pub(in crate::game) fn mope_laughs(&mut self) { self.speak(Who::Mope, if self.done(FEN) { SAID } else { CHEERED }); }
    /// The lesson in humming is over, for the first time or once more.
    pub(in crate::game) fn hum_learned(&mut self) {
        let shut = self.closed(FEN) || self.closed(SHARD); self.fun.chat = self.fun.chat.wrapping_add(1);
        if self.end.first && shut { self.speak(Who::GreatMope, LEARNED); self.speak_then(Who::GreatMope, WHERE_TO); self.speak_then(Who::GreatMope, HOW); }
        else if shut { self.speak(Who::GreatMope, AGAIN[self.fun.chat as usize & 1]); self.speak_then(Who::GreatMope, HOW); }
        else { self.chat(Who::GreatMope, &[(true, EGGS), (true, VIEW), (true, SO_MANY), (true, WARM)]); }
    }
}
