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
#[cfg(not(feature = "mono"))] #[no_mangle] pub extern "C" fn frame(dt: f32, x: f32, y: f32, b: u32, cam: f32, notes: u32, ch: u32) -> *const u32 {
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

/// The Playdate version: the same steps as `lk_frame` in playdate/src/lib.rs.
#[cfg(feature = "mono")] mod playdate {
    use super::*; use lumkin_core::{game::Scene, mono, pad::{Pad, A, STEP}};
    /// The ground is painted two pixels at a time, so each picture must start on a whole word.
    #[repr(C, align(32))] struct Page([u16; W * H]);
    static mut FB: Page = Page([0; W * H]); static mut ZB: Page = Page([0; W * H]);
    static mut BITS: [u8; mono::STRIDE * mono::PH] = [0; mono::STRIDE * mono::PH]; static mut SEEN: [u32; mono::PW * mono::PH] = [0; mono::PW * mono::PH];
    static mut PAD: Pad = Pad::NEW;
    /// The two colours of its screen, as a canvas wants them: ink and paper.
    const INK: u32 = 0xff28_2f31; const PAPER: u32 = 0xffa8_afb1;
    #[no_mangle] pub extern "C" fn screen_width() -> usize { mono::PW }
    #[no_mangle] pub extern "C" fn screen_height() -> usize { mono::PH }
    /// One frame: seconds since the last one, seconds of work that one took, degrees the crank was turned (clockwise is more), the buttons that are down
    /// (`pad::LEFT` and so on), and what the menu asked for: 1 the map, 4 a new egg, and from bit 8 the buttons pressed since the last frame.
    #[no_mangle] pub extern "C" fn pad_frame(dt: f32, work: f32, crank: f32, held: u32, extra: u32) -> *const u32 {
        let real = dt; let ok = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { lo.max(0.) }; let (dt, work, crank) = (ok(dt, 0.001, 0.5), ok(work, 0., 1.), ok(crank, -720., 720.));
        let g = &mut app().g;
        // Safety: a page calls in from one thread, one call at a time.
        let (p, fb, zb, bits, seen) = unsafe { (&mut *core::ptr::addr_of_mut!(PAD), &mut (*core::ptr::addr_of_mut!(FB)).0, &mut (*core::ptr::addr_of_mut!(ZB)).0, &mut *core::ptr::addr_of_mut!(BITS), &mut *core::ptr::addr_of_mut!(SEEN)) };
        let mut o = p.read(g, dt, crank, held, extra); if p.egg > 0. && g.scene == Scene::Play { g.to_title(); }
        // Longer than a second was no frame but another tab, or sleep.
        if real < 1. { g.frame_was(dt, work); }
        let twice = o.jump && p.again & A != 0; let n = ((dt / STEP + 0.98) as i32).max(if twice { 2 } else { 1 }); let (jump, hold) = (o.jump, p.hold); if twice { o.jump = false; }
        for _ in 0..n { g.update(dt / n as f32, &o); o.ch = 0; o.action = hold; o.back = false; o.menu = false; o.jump = jump; }
        g.render(fb, zb); mono::picture(fb, zb, bits);
        for (row, line) in seen.chunks_exact_mut(mono::PW).zip(bits.chunks_exact(mono::STRIDE)) { for (x, c) in row.iter_mut().enumerate() { *c = if line[x / 8] >> (7 - x % 8) & 1 == 1 { PAPER } else { INK }; } }
        seen.as_ptr()
    }
}
