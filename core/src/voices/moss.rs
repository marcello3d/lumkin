//! What Mr Moss says, and when: a scientist with singed cuffs who loves loud science. Question, method, result. See VOICES.md.
//! Two of his results are true and useful, though he does not know it: what hums is happy, and a lamp is no candle.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as moss.NAME.
pub(in crate::game) use crate::story::said::moss::{CHEESE, STILL_CHEESE, HONEY, STILL_HONEY, FOUND, CHEST, FERN_NEEDS, PIP_NEEDS, BOOMS, AGAIN, NOT_YET, WINGS_SEEN, CANDLE, POND, RAIN, LEVER, MINERAL, WATCH, STARS, SNOW, MILD, HUMS, THEREFORE, MOPES, VISITING, GOOD_BANG, HATS_SEEN};

// ---- his errands, 1 and 4 ----

// ---- boom-nuts ----

// ---- nothing in particular ----

impl Game {
    /// E, next to Mr Moss. His lesson and his surprise at the wings come before this.
    pub(in crate::game) fn moss_talks(&mut self) {
        let q = self.quest as usize;
        if q < 6 && self.qs == 2 && QUESTS[q].0 == 1 { self.reveal(); }
        else if q < 6 && self.qs < 2 && QUESTS[q].0 == 1 { let new = self.qs == 0; self.qs = 1; self.dirty = true; self.speak(Who::Moss, match (q, new) { (1, true) => CHEESE, (1, _) => STILL_CHEESE, (_, true) => HONEY, _ => STILL_HONEY }); }
        else if q < 6 && !(self.can(BOOM) && self.closed(DUNES)) && { self.fun.chat ^= 1; self.fun.chat & 1 == 1 } { self.speak(Who::Moss, if self.qs == 3 { CHEST[q] } else if QUESTS[q].0 == 0 { FERN_NEEDS } else { PIP_NEEDS }); }
        else if self.can(BOOM) && self.closed(DUNES) { self.fun.chat = self.fun.chat.wrapping_add(1); self.speak(Who::Moss, AGAIN[self.fun.chat as usize % 3]); }
        else {
            let night = self.day > 0.54 && self.day < 0.95; let ended = self.can(ENDED); let lit = self.lit && !ended;
            self.chat(Who::Moss, &[(ended, VISITING), (lit, HUMS), (self.done(DUNES), MILD), (night, STARS), (self.world.season == 3, SNOW), (self.stage < 3, NOT_YET), (!self.lit, CANDLE), (lit, THEREFORE), (ended, GOOD_BANG), (self.can(GALE), WATCH), (true, POND), (true, RAIN), (true, MINERAL), (true, LEVER), (!ended, MOPES)]);
        }
        self.see_hat(1);
    }
    pub(in crate::game) fn moss_explains(&mut self) { self.speak(Who::Moss, BOOMS); }
}
