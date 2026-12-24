//! What binds the seven lands to the village and to the riddle: the storyteller, and what the neighbors say about that night, about the wings and the hats,
//! on their way to the ending and by the fire after it. Their own stories are in their own files. See VOICES.md, part 2, for who may know what.
//!
//! The riddle, as it must hold when read twice. One winter night (snow, not a puff of wind: Wick) something small and round lay in the snow of Deepwood, and was gone
//! again without a footprint (Nana Burr). The whale had picked it up, and carried it low over the lake, slowly, like a full cup (Ollo). She asked the lamp a favor.
//! The lamp hummed, being happy (Crumb), and gave the egg all its light: it did not go out, it went in (Glint). It was the night the egg came (Oona Slow), and from
//! then on nobody said good night any more, so there were Mopes (Bulla). The Keeper looked everywhere, and stepped over the egg every evening.
use super::*;
// The words themselves are in `story/story.json`, under "lines", as story.NAME.
pub(in crate::game) use crate::story::said::story::{CLUE, AGAIN, AHEAD, AFTER, TWO_BUNS, ONE_BUN, GALE_BUN, KEEPER_BUN, CLIMB, CLIMB_AGAIN, GLIDE_AGAIN, COAT, COAT_FLUFF, LITTLE_WINGS, SNUGGLE, NO_BUN, GALE_WINGS, WOKE, NEEDS, FAR, STIRS, GIFTS, HATCHED, WINGS, HATS, GUEST};

/// The speaker who belongs to a land, by region number.
const HOST: [Who; LANDS] = [Who::Tale, Who::Wick, Who::Ollo, Who::Nana, Who::Oona, Who::Crumb, Who::Bulla, Who::Glint];

// ---- what each of them saw that night ----

// ---- after Crumb's story, and Nana Burr's ----

// ---- the storyteller ----

// ---- grown wings, seen for the first time ----

// ---- hats, by land and then as Pip sells them ----

// ---- guests by the fire, after the ending: two evenings each ----

impl Game {
    /// A land's story is over: its neighbor tells what they saw that night. Say the thanks in the box before this, not after: it waits for its turn.
    pub(in crate::game) fn clue_told(&mut self, k: usize) { self.speak_then(HOST[k], CLUE[k]); }
    /// Talking to a neighbor whose story is over: after their own words now and then something about that night, or about what happens next.
    pub(in crate::game) fn clue_again(&mut self, k: usize) {
        if k == THISTLE && !self.can(SUN) { self.speak_then(Who::Crumb, if self.gale_bun() { GALE_BUN } else { KEEPER_BUN }); return; }
        if self.may_end() && !self.can(ENDED) { self.speak_then(HOST[k], AHEAD[k]); return; }
        let n = self.path.asked[k]; self.path.asked[k] = (n + 1) % 4; if n & 1 == 0 { self.speak_then(HOST[k], if self.can(ENDED) { AFTER[k] } else { AGAIN[k][n as usize / 2 % 2] }); }
    }
    pub(in crate::game) fn buns_given(&mut self) { self.speak_then(Who::Crumb, if self.can(GALE) { ONE_BUN } else { TWO_BUNS }); }
    pub(in crate::game) fn climb_taught(&mut self) { self.speak_then(Who::Tuft, CLIMB); }
    pub(in crate::game) fn climb_again(&mut self) { self.speak_then(Who::Nana, CLIMB_AGAIN); }
    pub(in crate::game) fn glide_again(&mut self) { self.speak_then(Who::Wick, GLIDE_AGAIN); }
    pub(in crate::game) fn coat_knitted(&mut self) { self.speak(Who::Crumb, if self.can(TRIED) { COAT } else { COAT_FLUFF }); }
    /// One more far light, and whether the old lamp stirs.
    pub(in crate::game) fn far_told(&mut self) { let n = self.lights() as usize; if self.may_try() { self.speak_then(Who::Tale, STIRS); } else if n < 7 || self.may_end() { self.speak_then(Who::Tale, FAR[n.min(7)]); } }
    pub(in crate::game) fn little_wings(&mut self) { self.speak(Who::Tale, LITTLE_WINGS); }
    pub(in crate::game) fn gale_told(&mut self, friends: bool) { if friends { self.speak(Who::Tale, SNUGGLE); } else { self.chat(Who::Tale, &[(true, NO_BUN[0]), (true, NO_BUN[1]), (true, NO_BUN[2])]); } }
    pub(in crate::game) fn woke_told(&mut self) { self.speak(Who::Tale, WOKE); }
    /// What the cocoon still lacks: 0 fluff, 1 food, 2 sleep, 3 joy.
    pub(in crate::game) fn cocoon_needs(&mut self, k: usize) { self.speak(Who::Tale, NEEDS[k & 3]); }
    pub(in crate::game) fn gift_told(&mut self, w: usize) { self.speak(Who::Tale, GIFTS[w % 3]); }
    pub(in crate::game) fn egg_hatched(&mut self) { self.speak(Who::Tale, HATCHED); }
    /// The lamp has flared up and gone dark again, and one has seen enough of it.
    pub(in crate::game) fn lamp_went_out(&mut self) { let s = if self.path.early { keeper::TOO_EARLY } else if self.path.fluff < TUFTS { keeper::EARLY_AGAIN } else { keeper::EARLY_READY }; self.speak(Who::Keeper, s); }
    /// Grown wings, seen by `who` as `greet` counts them.
    pub(in crate::game) fn wings_seen(&mut self, who: u8) {
        let (w, s) = match who { 0 => (Who::Fern, fern::WINGS_SEEN), 1 => (Who::Moss, moss::WINGS_SEEN), 2 => (Who::Pip, pip::WINGS_SEEN), 3 => (Who::Keeper, keeper::WINGS_SEEN), 4 => (Who::Tale, GALE_WINGS), k => { let k = (k as usize - 5).min(5); ([Who::Crumb, Who::Mallow, Who::Thimble, Who::Bodkin, Who::Ollo, Who::Nana][k], WINGS[k]) } }; self.speak(w, s);
    }
    /// A new hat, seen by `who`: 0 to 3 the village, 10 and up a land.
    pub(in crate::game) fn hat_told(&mut self, who: usize, k: usize) {
        let k = k.min(4); let (w, s) = match who { 0 => (Who::Fern, fern::HATS_SEEN[k]), 1 => (Who::Moss, moss::HATS_SEEN[k]), 3 => (Who::Keeper, keeper::HATS_SEEN[k]), n => { let n = n.saturating_sub(10).min(7); (HOST[n], HATS[n][k]) } }; self.speak_then(w, s);
    }
    pub(in crate::game) fn guest_says(&mut self, k: usize) { self.speak(HOST[k], GUEST[k][self.days as usize / 7 % 2]); }
}
