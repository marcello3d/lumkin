//! The whole game as WebAssembly, so a phone runs it by itself. The page shares memory with it through a few buffers.
use lumkin_core::{land::Grid, Game, Input, H, SAVE_LEN, W};
struct App { g: Box<Game>, fb: Vec<u16>, zb: Vec<u16>, rgba: Vec<u32>, au: Vec<i16>, save: [u8; SAVE_LEN] }
static mut APP: Option<App> = None;
static mut SAVED: [u8; SAVE_LEN] = [0; SAVE_LEN];
// Safety: a page calls in from one thread, one call at a time.
fn app() -> &'static mut App { unsafe { (*core::ptr::addr_of_mut!(APP)).as_mut().expect("start first") } }

/// Where to put a saved game before `start`.
#[no_mangle] pub extern "C" fn save_in() -> *mut u8 { core::ptr::addr_of_mut!(SAVED) as *mut u8 }
#[no_mangle] pub extern "C" fn width() -> usize { W }
#[no_mangle] pub extern "C" fn height() -> usize { H }
#[no_mangle] pub extern "C" fn save_len() -> usize { SAVE_LEN }
#[no_mangle] pub extern "C" fn start(seed: u32, has_save: u32) {
    let s = unsafe { *core::ptr::addr_of!(SAVED) };
    let g = Box::new(Game::new(Box::leak(Box::new(Grid::ZERO)), seed | 1, (has_save > 0).then_some(&s)));
    unsafe { *core::ptr::addr_of_mut!(APP) = Some(App { g, fb: vec![0; W * H], zb: vec![0; W * H], rgba: vec![0; W * H], au: vec![0; 4096], save: s }); }
}
/// One frame. Returns the picture, W * H pixels ready for a canvas.
#[no_mangle] pub extern "C" fn frame(dt: f32, x: f32, y: f32, b: u32, cam: f32, notes: u32, ch: u32) -> *const u32 {
    let a = app(); let c = |v: f32| if v.is_finite() { v.clamp(-1., 1.) } else { 0. };
    let i = Input { x: c(x), y: c(y), jump: b & 1 > 0, action: b & 2 > 0, menu: b & 4 > 0, back: b & 8 > 0, shake: b & 16 > 0, cam: c(cam), notes: notes as u8, ch: ch as u8, tilt: [0.; 2] };
    a.g.update(if dt.is_finite() { dt.clamp(0.001, 0.1) } else { 0.016 }, &i); a.g.render(&mut a.fb, &mut a.zb);
    for (o, p) in a.rgba.iter_mut().zip(&a.fb) { let p = *p as u32; let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31); *o = 0xff00_0000 | (b << 3 | b >> 2) << 16 | (g << 2 | g >> 4) << 8 | (r << 3 | r >> 2); }
    a.rgba.as_ptr()
}
/// The next `n` samples of sound, at most 4096.
#[no_mangle] pub extern "C" fn sound(n: usize) -> *const i16 { let a = app(); let n = n.min(a.au.len()); a.g.audio(&mut a.au[..n]); a.au.as_ptr() }
/// The game as it is right now, or null when there is no pet yet.
#[no_mangle] pub extern "C" fn snapshot() -> *const u8 { let a = app(); match a.g.snapshot() { Some(s) => { a.save = s; a.save.as_ptr() } None => core::ptr::null() } }
/// A new save if the game made one since the last call, otherwise null.
#[no_mangle] pub extern "C" fn take_save() -> *const u8 { let a = app(); match a.g.take_save() { Some(s) => { a.g.saved(true); a.save = s; a.save.as_ptr() } None => core::ptr::null() } }
