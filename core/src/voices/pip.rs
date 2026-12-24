//! What Pip says, and when: a young grocer who praises a thing, and then honestly admits the flaw. See VOICES.md.
//! His shelves wait until he has finished, so on an ordinary visit he says one thing only.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as pip.NAME.
pub(in crate::game) use crate::story::said::pip::{MY_CHEST, STILL_MINE, LAST, STILL_LAST, BREAD, CHEESE, HONEY, NO_BELLS, WINGS_SEEN, HATS, TRAILS, ROCKETS, HOUSE, TOMORROW, WHALE, PIPS, CRUMB, HAGGLE, MOSS, LAMP, ASLEEP, RICH, SNOW};

// ---- his errands, 2 and 5 ----

// ---- when the shop opens ----

impl Game {
    /// E, next to Pip: his errand first, or a word about the shelves. True if the shop stays shut this once.
    pub(in crate::game) fn pip_asks(&mut self) -> bool {
        if self.quest < 6 && self.qs == 0 && QUESTS[self.quest as usize].0 == 2 { self.qs = 1; self.dirty = true; self.speak(Who::Pip, if self.quest == 2 { MY_CHEST } else { LAST }); return true; } false
    }
    pub(in crate::game) fn pip_says(&mut self) {
        self.goods.page = 0; let g = &self.goods; let (hats, wings, home) = (g.hats != 31, g.wings != 31, g.cosy.own != 63);
        if self.quest < 6 && self.qs == 1 { match QUESTS[self.quest as usize].1 {
            Want::Food(n) => { self.speak(Who::Pip, if self.bells < FOODS[n as usize % 5].1 { NO_BELLS } else { match n { 0 => BREAD, 2 => CHEESE, _ => HONEY } }); return; }
            // His own errand he mentions every other time.
            Want::Meet(k) => { self.fun.chat ^= 1; if self.fun.chat & 1 == 1 { self.speak(Who::Pip, if k == 3 { STILL_MINE } else { STILL_LAST }); return; } } _ => {} } }
        self.chat(Who::Pip, &[(hats, HATS), (self.can(ENDED), ASLEEP), (self.lit && !self.can(ENDED), LAMP), (wings, TRAILS), (self.bells > 99, RICH), (self.world.season == 3, SNOW), (home, HOUSE), (true, WHALE), (self.quest > 1, ROCKETS), (self.done(THISTLE), CRUMB), (self.can(BOOM), MOSS), (true, TOMORROW), (self.quest > 2, PIPS), (true, HAGGLE)]);
    }
}
