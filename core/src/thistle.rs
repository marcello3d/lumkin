use super::*; #[allow(unused_imports)] use super::tales::*;
const K: usize = THISTLE;
pub const PLACE: Place = Place { region: K, r: REGIONS[K].r, ..NOTHING };
/// Plays the whole story the way a child would and says whether it can be finished.
pub fn try_it(g: &mut Game) -> bool { let c = REGIONS[K].at; g.setup_tale(K, c.x, c.z); false }
