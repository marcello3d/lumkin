//! Lumkin: an original pocket pet adventure. Portable, allocation-free game core.
#![no_std]
pub mod audio;
pub mod font;
pub mod game;
pub mod gfx;
pub mod math;
pub mod models;
pub mod tex;
pub mod trees;
pub mod finds;
pub mod homes;
pub mod land;
pub mod lay;
pub mod wide;
pub mod world;
pub use game::{Game, Input, SAVE_LEN};
pub use gfx::{Queue, H, W};
