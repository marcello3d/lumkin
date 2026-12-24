//! Lumkin: an original pocket pet adventure. Portable, allocation-free game core.
#![no_std]
// On the Cardputer, code that runs seldom or does little is made small instead of fast: its storage is nearly full.
#![cfg_attr(target_arch = "xtensa", feature(optimize_attribute))]

#![cfg_attr(target_arch = "xtensa", feature(asm_experimental_arch))] // for column.rs
#[cfg(target_arch = "xtensa")] mod column;
pub mod audio;
pub mod bush;
pub mod font;
pub mod icons;
pub mod game;
pub mod gfx;
#[cfg(feature = "mono")] pub mod crisp;
pub mod math;
#[cfg(feature = "mono")] pub mod grey;
#[cfg(feature = "mono")] pub mod mono;
#[cfg(feature = "mono")] pub mod pad;
pub mod models;
#[cfg(feature = "mono")] pub mod reel;
pub mod music;
pub mod people;
pub mod sculpt;
pub mod spirits;
pub mod tex;
pub mod trees;
#[cfg(feature = "mono")] pub mod turf;
pub mod finds;
/// What `story/story.json` says, as tables. See `core/story.rs`.
pub mod story { use crate::finds::Want; include!(concat!(env!("OUT_DIR"), "/story.rs")); }
pub mod homes;
#[cfg(feature = "mono")] pub mod props;
pub mod land;
pub mod lay;
pub mod wide;
pub mod world;
pub use game::{Game, Input, SAVE_LEN};
pub use gfx::{Queue, H, W};
