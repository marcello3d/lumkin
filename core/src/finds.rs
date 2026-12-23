//! Things to hunt for: buried curios, the lamp's lost sparks, and favours for the Keeper.
use crate::gfx::rgb;
use crate::math::*;

/// Buried curios, found in this order: place, name, two colours for its picture.
pub const CURIOS: [((f32, f32), &str, V3, V3); 8] = [
    ((-4.6, 1.6), "Tin Comet", rgb(0xb9c4d0), rgb(0xe08a4a)), ((3.2, 11.6), "Singing Shell", rgb(0xe8b9a8), rgb(0xf4e6d0)),
    ((14.8, 9.4), "Fog in a Jar", rgb(0x9fc6c8), rgb(0xe8f2f2)), ((-17.2, -0.6), "Clock Beetle", rgb(0x4f8f6a), rgb(0xd8b04a)),
    ((8.6, -12.4), "Pocket Moon", rgb(0xf0e8c0), rgb(0x8a94c8)), ((-6.2, 16.2), "Whale Button", rgb(0x4c7ca8), rgb(0xd0e4f0)),
    ((18.6, -2.4), "Cloud Compass", rgb(0xd8b04a), rgb(0xffffff)), ((-2.2, -14.6), "Giant's Marble", rgb(0x9a5fc0), rgb(0x7fe0d0)),
];
/// Middle of the search ring on the map: near the spot, but never on it.
pub fn ring(k: usize) -> (f32, f32) { let ((x, z), ..) = CURIOS[k]; let a = hash(k as u32 + 77) * TAU; (x + 1.9 * cos(a), z + 1.9 * sin(a)) }

/// Lost sparks: x, height above the ground, z. Every fourth hides the same way; see `HABITS`.
pub const SPARKS: [(f32, f32, f32); 20] = [
    (-3.0, 0.6, 1.0), (4.0, 0.5, 6.4), (1.0, 0.6, -5.0), (-1.8, 3.3, 5.4),
    (9.8, 0.6, 0.6), (-9.0, 0.5, 6.4), (12.0, 0.6, 10.6), (6.6, 3.0, 15.4),
    (-13.6, 0.6, 5.2), (-5.4, 0.5, -10.6), (-16.2, 0.6, 10.4), (14.6, 3.2, -8.6),
    (16.8, 0.6, 3.6), (0.0, 0.5, 14.4), (11.6, 0.6, -10.8), (-16.0, 3.0, -4.4),
    (-14.2, 0.6, -5.6), (6.0, 0.5, -16.8), (-8.6, 0.6, 15.0), (2.0, 3.2, -13.0),
];
/// 0 comes out at night, 1 when you keep still, 2 when it hears music, 3 stays up high.
pub const HABITS: [&str; 4] = ["glows at night", "likes you to sit still", "comes out for music", "floats up high"];

pub const FAVOURS: [&str; 7] = ["Ride Gale to the old stone ring", "Play Season Round until it snows!", "Grow flowers beside the big lake", "Can you catch 5 lost sparks?", "Climb on top of the lamp tower", "Dig up 3 buried curios for me", "Ride a sky whale and wave to me"];

/// Miss Fern teaches at the school, Mr Moss by the stone ring; Pip keeps the grocery. The Keeper is number 3.
/// Miss Fern and Pip are indoors, so theirs are the spots outside their doors.
pub const FOLK: [V3; 3] = [v3(-7.1, 0., 0.2), v3(7.6, 0., 11.0), v3(1.2, 0., -5.5)];
pub const FOODS: [(&str, u8, V3); 5] = [("Bread", 2, rgb(0xd09a54)), ("Apple", 1, rgb(0xd2483c)), ("Cheese", 3, rgb(0xf0c850)), ("Honey", 4, rgb(0xe08a28)), ("Milk", 2, rgb(0xf4f2ea))];

/// Six chests, one special coin and one gem in each. A chest stays empty until a new egg is started.
pub const CHESTS: [V3; 6] = [v3(-18.6, 0., 1.6), v3(16.4, 0., 9.6), v3(4.6, 0., -11.6), v3(-7.2, 0., -16.6), v3(-3.4, 0., 14.0), v3(18.4, 0., -8.6)];
pub const COINS: [(&str, &str, V3); 6] = [("Sun Coin", "ruby", rgb(0xe04a4a)), ("Rain Coin", "sapphire", rgb(0x4a78e0)), ("Leaf Coin", "emerald", rgb(0x3cb468)), ("Stone Coin", "topaz", rgb(0xf0a838)), ("Wind Coin", "amethyst", rgb(0xa060d8)), ("Star Coin", "DIAMOND", rgb(0xd8f4ff))];
#[derive(Clone, Copy, PartialEq)] pub enum Want { Food(u8), Meet(u8), Song }
/// Who gives the mission, what they need, how they ask, and what they tell you afterwards.
pub const QUESTS: [(u8, Want, &str, &str); 6] = [
    (0, Want::Food(0), "Class is hungry! Buy bread from Pip?", "Thanks! A chest is in the far west"),
    (1, Want::Food(2), "I need cheese for science. Ask Pip!", "Thanks! A chest is on the east side"),
    (2, Want::Meet(3), "Ask the Keeper where my old chest is", "Pip's chest? South, past the shop!"),
    (0, Want::Song, "Come and play my class any song!", "Lovely! Look south of the big lake"),
    (1, Want::Food(3), "Honey for my bee lesson, please!", "Thanks! A chest is on the north side"),
    (2, Want::Meet(0), "Miss Fern knows about the last chest", "The last one? Behind the windy hill"),
];
pub const FIND_THEM: [&str; 3] = ["Miss Fern needs help at the school", "Mr Moss needs help, near the ring", "Pip needs help at the grocery shop"];

/// A new surprise every seven game days: where it lies, and what it is.
pub const GIFTS: [V3; 3] = [v3(3.4, 0., -3.6), v3(-4.6, 0., 11.6), v3(9.6, 0., -5.8)];
pub const GIFT_IS: [&str; 3] = ["Magic seeds! Watch the vine grow", "A mystery egg! It follows you", "A secret hole! Where does it go?"];
/// Burrows open in a ring: each leads to the next.
pub const HOLES: [V3; 3] = [v3(9.6, 0., -5.8), v3(-12.0, 0., -7.4), v3(9.0, 0., 16.0)];
