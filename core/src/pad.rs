//! The Playdate's buttons and crank, turned into what the game understands. Here and not in the Playdate's own part so that the tireless player can use them too.
use crate::{game::Scene, Game, Input};

pub const LEFT: u32 = 1; pub const RIGHT: u32 = 2; pub const UP: u32 = 4; pub const DOWN: u32 = 8; pub const B: u32 = 16; pub const A: u32 = 32;
/// The longest step the game takes at once, in seconds.
pub const STEP: f32 = 0.1;
/// How far the crank turns for one line of a list, in degrees.
pub const LINE: f32 = 30.;
/// What the buttons were doing, and the name being spelled.
pub struct Pad { was: u32, b_used: bool, tap: u8, letter: u8, count: u8, wait: f32, turn: f32, pub egg: f32, queue: [u8; 2], /** "Map & songs" was picked: seconds it is still wanted. */ map: f32, /** Buttons let go and pressed again between two slow frames. */ pub again: u32,
    /** B is down and means "hold", as E does elsewhere: see `Game::holds_b`. */ pub hold: bool, /** How far the crank has been turned beside the bridge, in degrees. */ wound: f32, /** The crank has just gone one line up or down a list. */ click: bool }
impl Pad {
    pub const NEW: Pad = Pad { was: 0, b_used: false, tap: 0, letter: 0, count: 0, wait: 0., turn: 0., egg: 0., queue: [0; 2], map: 0., again: 0, hold: false, wound: 0., click: false };
    /// One frame: how long the last one took, how far the crank turned, the buttons that are down, and what the system menu asked for.
    pub fn read(&mut self, g: &Game, dt: f32, crank: f32, held: u32, extra: u32) -> Input { input(self, &In { dt, crank, held, extra }, g.scene, g.holds_b(), g.at_crank(), g.in_shop()) }
}
struct In { dt: f32, crank: f32, held: u32, extra: u32 }

/// D-pad: walk. A: jump and glide. B tapped: use, talk, close. B held: the D-pad and A are the five notes. Crank: look around, go through a list, and let the bridge down.
/// Where the story wants something held, B is that, and the D-pad goes on walking.
fn input(p: &mut Pad, i: &In, scene: Scene, holds: bool, bridge: bool, list: bool) -> Input {
    // Bits 8 to 13 of `extra`: pressed since the last frame. What was down then and is down now was let go in between.
    p.again = i.extra >> 8 & p.was & i.held; let (new, gone) = (i.held & !p.was | p.again, p.was & !i.held | p.again); p.was = i.held;
    let on = |b: u32| i.held & b != 0;
    let mut o = Input::default();
    if p.queue[0] != 0 { o.ch = p.queue[0]; p.queue = [p.queue[1], 0]; return o; }
    if i.extra & 1 != 0 { p.map = 2.; p.egg = 0.; } else if i.extra & 4 != 0 { p.egg = 4.; p.map = 0.; }
    // The frame after the menu lasted as long as the menu was open, which must not use up the wish.
    p.map = (p.map - i.dt.min(0.1)).max(0.); if !matches!(scene, Scene::Title | Scene::Play) { p.map = 0.; p.egg = 0.; }
    if scene == Scene::Name { return name(p, i, new); }
    if scene != Scene::Title { p.count = 0; } p.letter = 0;
    // "New egg" in the menu asks first, on the title screen: hold A, as it says. That takes no answer in its first moment.
    if scene == Scene::Title && p.egg > 0. { p.egg -= i.dt.min(0.1); if p.egg < 3.2 { p.egg = 0.; o.menu = true; } return o; }
    // The map from there wakes the pet first, by B: that also says no to a new egg.
    if p.map > 0. { if scene == Scene::Play { p.map = 0.; o.menu = true; } else { p.count ^= 1; o.action = p.count & 1 == 1; } return o; }
    // Once it has begun, holding goes on until B is let go, even if what it was for is done.
    if scene != Scene::Play || !on(B) { p.hold = false; } else if holds && !p.b_used { p.hold = true; }
    if on(B) && !p.hold {
        const NOTE: [(u32, u8); 5] = [(DOWN, 0), (LEFT, 1), (UP, 2), (RIGHT, 3), (A, 4)];
        o.notes = crate::game::tutor::HELD; for (b, n) in NOTE { if on(b) { p.b_used = true; o.notes |= 1 << n; } }
    } else {
        o.x = on(RIGHT) as i32 as f32 - on(LEFT) as i32 as f32; o.y = on(UP) as i32 as f32 - on(DOWN) as i32 as f32;
        o.jump = on(A);
    }
    if p.hold { p.b_used = true; o.action = true; o.back = true; }
    if gone & B != 0 { if !p.b_used { p.tap = 2; } p.b_used = false; }
    if p.tap > 0 { p.tap -= 1; o.action = true; o.back = true; if i.dt > STEP { p.tap = 0; } }
    // In the shop the crank goes through the list, a line for every twelfth of a turn, with a moment between two so that each one counts.
    if list {
        p.turn = (p.turn + i.crank).clamp(-120., 120.); let was = core::mem::replace(&mut p.click, false);
        if !was && o.x == 0. && o.y == 0. && crate::math::abs(p.turn) >= LINE { let d = if p.turn > 0. { 1. } else { -1. }; p.turn -= d * LINE; p.click = true; o.y = -d; } return o;
    }
    p.turn = 0.; p.click = false;
    // Beside the bridge the crank is the crank: most of a turn lets it down.
    if !bridge { p.wound = 0.; } else if i.crank != 0. { p.wound += crate::math::abs(i.crank); if p.wound > 240. { p.wound = 0.; o.action = true; } return o; }
    // A third of a turn of the crank turns the view about the same.
    if i.dt > 0. { o.cam = (i.crank / 57.3 / (i.dt * 2.2)).clamp(-3., 3.); }
    o
}
/// Spelling a name: up, down or the crank change the letter, right adds one, B rubs out, A is done.
fn name(p: &mut Pad, i: &In, new: u32) -> Input {
    let mut o = Input::default(); p.wait += i.dt; p.turn += i.crank;
    if p.wait < 1.4 { return o; }
    let mut by = 0i32; if new & UP != 0 { by -= 1; } if new & DOWN != 0 { by += 1; }
    if p.turn > 14. { by += 1; p.turn = 0.; } if p.turn < -14. { by -= 1; p.turn = 0.; }
    if new & A != 0 { o.ch = 13; p.wait = 0.; }
    else if new & B != 0 { if p.count > 0 { p.count -= 1; o.ch = 8; } }
    else if new & RIGHT != 0 && p.count < 8 || by != 0 && p.count == 0 { p.letter = 0; p.count += 1; o.ch = b'A'; }
    else if by != 0 { p.letter = (p.letter as i32 + by).rem_euclid(26) as u8; o.ch = 8; p.queue[0] = 0; p.queue[1] = b'A' + p.letter; p.queue.swap(0, 1); }
    o
}

