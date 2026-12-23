//! Tiling 64x64 detail textures (0..=15 brightness), worked out at compile time and kept in flash.
use crate::math::{abs, cos, floor, sin, TAU};
pub const GRASS: u8 = 0; pub const STONE: u8 = 1; pub const LEAF: u8 = 2; pub const FUR: u8 = 3;
const fn rnd(x: u32, y: u32, s: u32) -> f32 { let mut h = x.wrapping_mul(0x9E37_79B9) ^ y.wrapping_mul(0x85EB_CA6B) ^ s.wrapping_mul(0xC2B2_AE35); h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 }
/// Smooth noise that repeats every `cx` by `cy` cells.
const fn noise(x: f32, y: f32, cx: u32, cy: u32, s: u32) -> f32 {
    let (fx, fy) = (floor(x), floor(y)); let (tx, ty) = (x - fx, y - fy); let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let (x0, y0) = (fx as u32 % cx, fy as u32 % cy); let (x1, y1) = ((x0 + 1) % cx, (y0 + 1) % cy);
    let a = rnd(x0, y0, s) * (1.0 - tx) + rnd(x1, y0, s) * tx; let b = rnd(x0, y1, s) * (1.0 - tx) + rnd(x1, y1, s) * tx;
    a * (1.0 - ty) + b * ty
}
const fn texel(k: usize, x: u32, y: u32) -> f32 {
    let (u, v) = (x as f32 / 64.0, y as f32 / 64.0);
    match k {
        // Short blades with worn patches.
        0 => 0.55 * noise(u * 32.0, v * 11.0, 32, 11, 1) + 0.25 * noise(u * 9.0, v * 9.0, 9, 9, 2) + 0.20 * noise(u * 64.0, v * 32.0, 64, 32, 3),
        // Weathered grain with thin dark cracks; also serves as bark.
        1 => { let c = abs(noise(u * 7.0, v * 4.0, 7, 4, 4) - 0.5) * 2.0; let c = if c < 0.16 { c / 0.16 } else { 1.0 }; (0.5 * noise(u * 22.0, v * 8.0, 22, 8, 5) + 0.3 * noise(u * 48.0, v * 40.0, 48, 40, 6) + 0.2) * (0.35 + 0.65 * c) }
        // Overlapping leaves: bright tips, deep gaps.
        2 => { let n = noise(u * 13.0, v * 13.0, 13, 13, 7); let m = noise(u * 27.0, v * 27.0, 27, 27, 8); let e = 0.62 * n + 0.38 * m; (e - 0.22) * 1.7 }
        // Fine hairs running down, slightly wavy.
        _ => 0.6 * noise(u * 32.0 + 0.6 * sin(v * TAU * 2.0) + 1.0, v * 7.0, 32, 7, 9) + 0.4 * noise(u * 64.0, v * 14.0 + 0.3 * cos(u * TAU) + 1.0, 64, 14, 10),
    }
}
pub const fn texture(k: usize) -> [u8; 4096] {
    let mut t = [0u8; 4096]; let mut i = 0;
    while i < 4096 { let v = texel(k, i as u32 % 64, i as u32 / 64) * 16.0; t[i] = if v < 0.0 { 0 } else if v > 15.0 { 15 } else { v as u8 }; i += 1; }
    t
}
pub static TEX: [[u8; 4096]; 4] = {
    let mut t = [[0u8; 4096]; 4]; let mut k = 0;
    while k < 4 { let mut i = 0; while i < 4096 { let v = texel(k, i as u32 % 64, i as u32 / 64) * 16.0; t[k][i] = if v < 0.0 { 0 } else if v > 15.0 { 15 } else { v as u8 }; i += 1; } k += 1; }
    t
};
/// How far each texture may brighten a pixel, in 0..=255 steps, up close.
pub const AMP: [i32; 4] = [52, 58, 74, 30];
/// Texture brightness as an offset in the renderer's packed colour format, for near, middle and far.
pub static RAMP: [[[u32; 16]; 3]; 4] = {
    let mut t = [[[0; 16]; 3]; 4]; let mut k = 0;
    while k < 4 { let mut f = 0; while f < 3 { let mut i = 0; while i < 16 {
        let o = (AMP[k] >> f) as u32 * i as u32 * 8 / 15; let b = o * if k == 0 { 5 } else { 8 } / 20;
        t[k][f][i] = o << 21 | o << 10 | b; i += 1; } f += 1; } k += 1; }
    t
};
