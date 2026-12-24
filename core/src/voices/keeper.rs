//! What the Keeper says, and when. A child of about ten who minds the lamp, and writes everything down: see VOICES.md.
//! Two things are planted here and only bloom in the ending: where the Keeper looked (everywhere, and in both boots), and who has kept all the good nights said up the dark stairs.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as keeper.NAME.
pub(in crate::game) use crate::story::said::keeper::{FIRST, BUN, STILL_COLD, SUNRISE, FERNS, TOO_EARLY, EARLY_AGAIN, EARLY_READY, WINGS_SEEN, PIPS_CHEST, FAVOR, HOW, DONE, SCARVES, ENTRY, GOOD_NIGHT, POLISH, MY_WATCH, STAFF, LETTERS, LEANS, ATE_LOG, EVENING, SNOW, NOT_IN_BOOK, SNORES, WAITING, NOT_AT_ALL, SLEPT, ALL_SEVEN, BOOTS, MORNING, HATS_SEEN};

// ---- the beginning ----

// ---- a bun, and Little Sunrise ----

// ---- the lamp, tried too early ----

// ---- Pip's chest ----

// ---- favors, by number ----

// ---- nothing in particular ----

impl Game {
    /// E, next to the Keeper.
    pub(in crate::game) fn keeper_talks(&mut self) {
        if self.greet(3) || self.keeper_tells() { return; }
        let k = (self.favour as usize).min(6); let all = self.favour as usize >= FAVOURS.len();
        if self.quest < 6 && self.qs == 1 && QUESTS[self.quest as usize].1 == Want::Meet(3) { self.reveal(); }
        else if !self.hunting { self.hunting = true; self.dirty = true; self.speak(Who::Keeper, FIRST); self.chord(&[1, 2, 4], 1.); }
        else if self.done { self.done = false; self.fun.asked = false; self.favour += 1; self.earn(5); self.love(0.3, 5.); self.speak(Who::Keeper, DONE[k]); let q = self.pos + v3(0., 1., 0.); self.burst(q, 20, rgb(0xffe08a), 1.6); self.chord(&[2, 3, 4], 1.); }
        else if self.bells >= 10 && (self.fun.asked || all) { self.bells -= 10; self.scarf = self.scarf % 6 + 1; self.love(0.2, 3.); self.speak(Who::Keeper, SCARVES[self.scarf as usize % 3]); let q = self.pos + v3(0., 1., 0.); self.burst(q, 18, SCARF[self.scarf as usize - 1], 1.6); self.chord(&[2, 3, 4], 1.); }
        else {
            // What is wanted comes first. Asked again, the Keeper talks of something else, then says it once more in other words, and so on.
            let new = !self.fun.asked && !all; self.fun.asked = true; self.fun.chat = if new { 0 } else { self.fun.chat.wrapping_add(1) }; self.synth.play(Tone::Chime, 440., 0., 0.6, 0.2);
            if new { self.speak(Who::Keeper, FAVOR[k]); } else if !all && self.fun.chat & 1 == 0 { self.speak(Who::Keeper, HOW[k]); } else { self.keeper_chats(); }
            self.remind(3);
        }
    }
    fn keeper_chats(&mut self) {
        let night = self.day > 0.54 && self.day < 0.95; let dark = !self.lit; let ended = self.can(ENDED); let lit = self.lit && !ended;
        self.chat(Who::Keeper, &[(ended, BOOTS), (ended, NOT_AT_ALL), (lit, NOT_IN_BOOK), (dark && self.stage == 1, ENTRY), (dark, GOOD_NIGHT), (dark && night, EVENING), (dark && self.world.season == 3, SNOW), (lit, WAITING), (lit, SNORES), (dark, MY_WATCH),
            (ended, SLEPT), (self.can(GALE), ATE_LOG), (!self.done(DUNES), LETTERS), (ended && night, ALL_SEVEN), (dark, POLISH), (true, if self.fun.chat & 2 == 0 { LEANS } else { STAFF })]);
    }
    /// The Keeper's part of the story: a bun, and the lesson for which the Keeper is standing there with a cold lantern. True when something has been said.
    pub(in crate::game) fn keeper_teaches(&mut self, again: bool) { self.speak(Who::Keeper, if again { STILL_COLD } else { BUN }); }
    pub(in crate::game) fn keeper_ferns(&self) -> Speech { FERNS[(self.fun.chat >> 1 & 1) as usize] }
}
