//! Lumkin on the Playdate. main.c calls in here: buttons and crank go in, a black and white picture and sound come out.
#![no_std]
use core::{mem::MaybeUninit, ptr::addr_of_mut, sync::atomic::{AtomicU32, Ordering::*}};
use lumkin_core::{game::Scene, land::Grid, mono, Game, Input, H, SAVE_LEN, W};

#[repr(C)] pub struct In { dt: f32, x: f32, y: f32, crank: f32, held: u32, extra: u32 }
const LEFT: u32 = 1; const RIGHT: u32 = 2; const UP: u32 = 4; const DOWN: u32 = 8; const B: u32 = 16; const A: u32 = 32;
#[no_mangle] pub static lk_save_len: i32 = SAVE_LEN as i32;

/// What the buttons were doing, and the name being spelled.
struct Pad { was: u32, b_used: bool, tap: u8, letter: u8, count: u8, wait: f32, turn: f32, egg: f32, queue: [u8; 2] }
static mut PAD: Pad = Pad { was: 0, b_used: false, tap: 0, letter: 0, count: 0, wait: 0., turn: 0., egg: 0., queue: [0; 2] };
static mut GRID: Grid = Grid::ZERO;
static mut GAME: MaybeUninit<Game> = MaybeUninit::uninit();
/// The ground is painted two pixels at a time, so each picture must start on a whole word.
#[repr(C, align(32))] struct Page([u16; W * H]);
static mut FB: Page = Page([0; W * H]);
static mut ZB: Page = Page([0; W * H]);

/// Sound made by the game between frames, waiting to be played. One side writes, the other reads.
const RING: usize = 4096;
static mut SOUND: [i16; RING] = [0; RING];
static MADE: AtomicU32 = AtomicU32::new(0);
static PLAYED: AtomicU32 = AtomicU32::new(0);

/// Safety: called once, first, from the update thread. `save` is null or holds `lk_save_len` bytes.
#[no_mangle] pub unsafe extern "C" fn lk_start(seed: u32, save: *const u8) {
    let s = if save.is_null() { None } else { let mut b = [0u8; SAVE_LEN]; core::ptr::copy_nonoverlapping(save, b.as_mut_ptr(), SAVE_LEN); Some(b) };
    // In place: putting it together on the stack took 18 KB, far more than the Playdate allows (about 10), and it froze.
    Game::new_in(&mut *addr_of_mut!(GAME), &mut *addr_of_mut!(GRID), seed | 1, s.as_ref()).clock = || clock();
}

/// D-pad: walk. A: jump and glide. B tapped: use, talk, close. B held: the D-pad and A are the five notes. Crank: look around.
fn input(p: &mut Pad, i: &In, scene: Scene) -> Input {
    let (new, gone) = (i.held & !p.was, p.was & !i.held); p.was = i.held;
    let on = |b: u32| i.held & b != 0;
    let mut o = Input::default();
    if p.queue[0] != 0 { o.ch = p.queue[0]; p.queue = [p.queue[1], 0]; return o; }
    if i.extra & 1 != 0 { o.menu = true; } else if i.extra & 2 != 0 { o.ch = b'm'; } else if i.extra & 4 != 0 { p.egg = 4.; }
    if scene == Scene::Name { return name(p, i, new); }
    p.count = 0; p.letter = 0;
    // "New egg" in the menu asks first: hold A, as the screen says.
    if scene == Scene::Title && p.egg > 0. { p.egg = 0.; o.menu = true; return o; }
    if on(B) {
        const NOTE: [(u32, u8); 5] = [(DOWN, 0), (LEFT, 1), (UP, 2), (RIGHT, 3), (A, 4)];
        for (b, n) in NOTE { if on(b) { p.b_used = true; o.notes |= 1 << n; } }
    } else {
        o.x = on(RIGHT) as i32 as f32 - on(LEFT) as i32 as f32; o.y = on(UP) as i32 as f32 - on(DOWN) as i32 as f32;
        o.jump = on(A);
    }
    if gone & B != 0 { if !p.b_used { p.tap = 2; } p.b_used = false; }
    if p.tap > 0 { p.tap -= 1; o.action = true; o.back = true; }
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

/// Safety: called from the update thread after `lk_start`. `frame` is the Playdate's 52 by 240 byte picture.
#[no_mangle] pub unsafe extern "C" fn lk_frame(i: *const In, frame: *mut u8) {
    let (g, i) = ((*addr_of_mut!(GAME)).assume_init_mut(), &*i); let (fb, zb) = (&mut (*addr_of_mut!(FB)).0, &mut (*addr_of_mut!(ZB)).0);
    let o = input(&mut *addr_of_mut!(PAD), i, g.scene);
    let now = || lk_now(); let t = &mut *addr_of_mut!(SPENT); let t0 = now();
    g.update(i.dt.clamp(0.001, 0.1), &o); let t1 = now(); g.render(fb, zb); let t2 = now();
    mono::picture(fb, zb, core::slice::from_raw_parts_mut(frame, mono::STRIDE * mono::PH)); let t3 = now();
    for k in 0..8 { t[k] += g.prof[k]; } t[8] += t1.wrapping_sub(t0); t[9] += t2.wrapping_sub(t1); t[10] += t3.wrapping_sub(t2); t[12] += g.tris;
    let t4 = now(); sound_ahead(g); t[11] += now().wrapping_sub(t4);
}
/// On its own so its buffer is gone again before the deep drawing calls. Safety: update thread only.
#[inline(never)] unsafe fn sound_ahead(g: &mut Game) {
    // Keep about an eighth of a second of sound ahead.
    let (mut at, played) = (MADE.load(Relaxed), PLAYED.load(Acquire)); let mut buf = [0i16; 256];
    while at.wrapping_sub(played) < 2048 {
        g.audio(&mut buf); for v in buf { (*addr_of_mut!(SOUND))[at as usize % RING] = v; at = at.wrapping_add(1); }
        MADE.store(at, Release);
    }
}
/// The game makes 16,000 samples a second and the Playdate plays 44,100. Safety: `out` holds `n` samples; called from the sound thread only.
#[no_mangle] pub unsafe extern "C" fn lk_sound(out: *mut i16, n: i32) -> i32 {
    static mut PART: u32 = 0;
    let out = core::slice::from_raw_parts_mut(out, n.max(0) as usize); let made = MADE.load(Acquire); let mut at = PLAYED.load(Relaxed); let mut part = PART;
    for o in out {
        if made.wrapping_sub(at) < 2 { *o = 0; continue; }
        let s = |k: u32| (*addr_of_mut!(SOUND))[k as usize % RING] as i32; let (a, b) = (s(at), s(at.wrapping_add(1)));
        *o = (a + ((b - a) * (part >> 4) as i32 >> 12)) as i16;
        part += 23777; if part >= 65536 { part -= 65536; at = at.wrapping_add(1); }
    }
    PART = part; PLAYED.store(at, Release); 1
}
/// Fills `out` and returns 1 when there is something to keep. `now` asks for the game as it stands.
/// Safety: `out` holds `lk_save_len` bytes; called from the update thread.
#[no_mangle] pub unsafe extern "C" fn lk_save(out: *mut u8, now: i32) -> i32 {
    let g = (*addr_of_mut!(GAME)).assume_init_mut();
    let s = if now != 0 { let _ = g.take_save(); g.snapshot() } else { g.take_save() };
    match s { Some(s) => { core::ptr::copy_nonoverlapping(s.as_ptr(), out, SAVE_LEN); 1 } None => 0 }
}
/// Microseconds since this frame began, from main.c.
extern "C" { fn lk_now() -> u32; }
extern "C" fn clock() -> u32 { unsafe { lk_now() } }
/// Where the time went since main.c last cleared it: the game's eight drawing steps, then update, all drawing, the dots, sound; last, triangles.
#[no_mangle] pub static mut lk_spent: [u32; 13] = [0; 13]; use lk_spent as SPENT;
extern "C" { fn lk_fail(msg: *const u8, line: u32) -> !; }
/// An internal error: main.c shows the file and line on the screen and stops the game.
#[panic_handler] fn panic(i: &core::panic::PanicInfo) -> ! {
    let mut b = [0u8; 48]; let mut line = 0;
    if let Some(l) = i.location() { line = l.line(); let f = l.file().as_bytes(); let f = &f[f.len().saturating_sub(47)..]; b[..f.len()].copy_from_slice(f); }
    unsafe { lk_fail(b.as_ptr(), line) }
}

/// The speed test's scenes: the hour, where the pet stands and what it looks at. The first is the title.
#[cfg(feature = "bench")] const SCENES: [(f32, [f32; 2], [f32; 2]); 5] = [(0.3, [0., 0.], [0., 0.]), (0.3, [5.8, 2.4], [0., 0.]), (0.3, [10., 8.], [-12., -2.]), (0.8, [-5.5, 0.8], [2.2, 11.4]), (0.3, [2.6, 9.6], [2.2, 11.4])];
/// Gets scene `k` ready; false when there are no more. Then `lk_bench_frame` draws it, always the same way.
#[cfg(feature = "bench")] #[no_mangle] pub unsafe extern "C" fn lk_bench(k: u32) -> i32 {
    let Some((hour, at, to)) = SCENES.get(k as usize) else { return 0 }; let g = (*addr_of_mut!(GAME)).assume_init_mut();
    if k > 0 { g.setup(3, 31, 5, *hour, at[0], at[1]); g.setup_look(to[0], to[1]); } g.setup_detail(0.55);
    for _ in 0..40 { g.update(1. / 30., &Input::default()); } g.mute = false; 1
}
#[cfg(feature = "bench")] #[no_mangle] pub unsafe extern "C" fn lk_bench_frame(frame: *mut u8) { let i = In { dt: 1. / 30., x: 0., y: 0., crank: 0., held: 0, extra: 0 }; PLAYED.store(MADE.load(Relaxed).wrapping_sub(1515), Relaxed); lk_frame(&i, frame) }
