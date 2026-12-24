//! Lumkin on the Playdate. main.c calls in here: buttons and crank go in, a black and white picture and sound come out.
#![no_std]
use core::{mem::MaybeUninit, ptr::{addr_of, addr_of_mut}, sync::atomic::{AtomicU32, Ordering::*}};
use lumkin_core::{audio::BLOCK, game::Scene, land::Grid, mono, Game, H, SAVE_LEN, W};

#[repr(C)] pub struct In { dt: f32, x: f32, y: f32, crank: f32, held: u32, extra: u32 }
use lumkin_core::pad::{Pad, A};
#[no_mangle] pub static lk_save_len: i32 = SAVE_LEN as i32;

static mut PAD: Pad = Pad::NEW;
static mut GRID: Grid = Grid::ZERO;
static mut GAME: MaybeUninit<Game> = MaybeUninit::uninit();
/// The ground is painted two pixels at a time, so each picture must start on a whole word.
#[repr(C, align(32))] struct Page([u16; W * H]);
use lumkin_core::gfx::FB as FB_LEN;
#[repr(C, align(32))] struct Half([u16; FB_LEN]);
static mut FB: Half = Half([0; FB_LEN]);
static mut ZB: Page = Page([0; W * H]);

/// Sound made by the game between frames, waiting to be played: up to two seconds. The update thread writes, the sound thread reads.
const RING: usize = 32768;
static mut SOUND: [i16; RING] = [0; RING];
static MADE: AtomicU32 = AtomicU32::new(0);
static PLAYED: AtomicU32 = AtomicU32::new(0);
/// What the speaker has asked for since the start, and how much of that was not there, both at its own 44,100 a second.
static ASKED: AtomicU32 = AtomicU32::new(0);
static MISSED: AtomicU32 = AtomicU32::new(0);
/// How far the game's sound moves on for each sample of the speaker's: 16,000 / 44,100, times 65536.
const PACE: u32 = 23777;
/// The longest the game lately took between two visits to the ring, in its own samples. A guess of half a second to begin with.
static mut WAIT: u32 = 8000; static mut SEEN: u32 = 0;
/// At least this much is kept ready, half a second and a little, so that even one slow frame among quick ones is not heard. That only makes the band follow
/// a change of place a little later: the player's notes and all chimes do not wait for it, see `notes_now`.
const LEAST: u32 = 8704;
/// The last samples before the ring is empty fade away: 8 ms.
const FADE: u32 = 128; const FULL: i32 = 4096;

/// Safety: called once, first, from the update thread. `save` is null or holds `lk_save_len` bytes.
#[no_mangle] pub unsafe extern "C" fn lk_start(seed: u32, save: *const u8) {
    let s = if save.is_null() { None } else { let mut b = [0u8; SAVE_LEN]; core::ptr::copy_nonoverlapping(save, b.as_mut_ptr(), SAVE_LEN); Some(b) };
    // In place: putting it together on the stack took 18 KB, far more than the Playdate allows (about 10), and it froze.
    Game::new_in(&mut *addr_of_mut!(GAME), &mut *addr_of_mut!(GRID), seed | 1, s.as_ref()); let g = (*addr_of_mut!(GAME)).assume_init_mut(); g.clock = || clock(); sound_ahead(g);
}

/// The longest step the game may take at once, in seconds: longer ones could pass through things. A slow frame takes several, so the pet walks as fast as ever.
const STEP: f32 = 0.1;
/// Safety: called from the update thread after `lk_start`. `frame` is the Playdate's 52 by 240 byte picture.
#[no_mangle] pub unsafe extern "C" fn lk_frame(i: *const In, frame: *mut u8) {
    let (g, i) = ((*addr_of_mut!(GAME)).assume_init_mut(), &*i); let (fb, zb) = (&mut (*addr_of_mut!(FB)).0, &mut (*addr_of_mut!(ZB)).0);
    let p = &mut *addr_of_mut!(PAD); let mut o = p.read(g, i.dt, i.crank, i.held, i.extra); if p.egg > 0. && g.scene == Scene::Play { g.to_title(); }
    let now = || lk_now(); let t = &mut *addr_of_mut!(SPENT); let t0 = now();
    // Longer than a second was no frame but the menu, or sleep.
    if i.dt < 1. { g.frame_was(i.dt.max(0.001), *addr_of_mut!(WORK)); }
    else { SEEN = ASKED.load(Relaxed); }
    let dt = i.dt.clamp(0.001, 0.5); let twice = o.jump && p.again & A != 0; let n = ((dt / STEP + 0.98) as i32).max(if twice { 2 } else { 1 }); let jump = o.jump; let hold = p.hold; if twice { o.jump = false; }
    for _ in 0..n { g.update(dt / n as f32, &o); o.ch = 0; o.action = hold; o.back = false; o.menu = false; o.jump = jump; }
    let t1 = now(); #[cfg(not(feature = "bench"))] { notes_now(g); sound_ahead(g); } let t2 = now(); g.render(fb, zb); let t3 = now();
    mono::picture(fb, zb, core::slice::from_raw_parts_mut(frame, mono::STRIDE * mono::PH)); let t4 = now();
    for k in 0..8 { t[k] += g.prof[k]; } t[8] += t1.wrapping_sub(t0); t[9] += t3.wrapping_sub(t2); t[10] += t4.wrapping_sub(t3); t[12] += g.tris;
    sound_ahead(g); let t5 = now(); t[11] += t5.wrapping_sub(t4).wrapping_add(t2.wrapping_sub(t1)); *addr_of_mut!(WORK) = t5 as f32 * 1e-6;
}
/// Seconds the last frame kept the chip busy.
static mut WORK: f32 = 0.;
/// Makes as much sound as will be needed before the next visit, and some more. On its own so its buffer is gone again before the deep drawing calls. Safety: update thread only.
#[inline(never)] unsafe fn sound_ahead(g: &mut Game) {
    let asked = ASKED.load(Relaxed); let gap = ((asked.wrapping_sub(SEEN) as u64 * PACE as u64) >> 16).min(24_000) as u32; SEEN = asked;
    // A longer wait counts at once, and is forgotten over some eight seconds of shorter ones.
    let w = WAIT; WAIT = if gap > w { gap } else { w - (w - gap) * gap / 131_072 };
    let (mut at, played) = (MADE.load(Relaxed), PLAYED.load(Acquire)); let mut buf = [0i16; 256];
    let want = (WAIT + WAIT / 4 + 2 * FADE).clamp(LEAST, RING as u32 - 256); let mut left = if cfg!(feature = "bench") { 8 } else { want.saturating_sub(at.wrapping_sub(played)).div_ceil(256) };
    while left > 0 { left -= 1;
        g.audio(&mut buf); let from = at as usize % RING; (&mut *addr_of_mut!(SOUND))[from..from + 256].copy_from_slice(&buf); at = at.wrapping_add(256);
        MADE.store(at, Release);
    }
}
/// Notes and chimes of this very moment are laid over the sound that is already waiting, so they are heard within 16 ms however much that is. Safety: update thread only.
#[inline(never)] unsafe fn notes_now(g: &mut Game) {
    let made = MADE.load(Relaxed); let left = made.wrapping_sub(PLAYED.load(Acquire)); let n = left.saturating_sub(256) as usize / BLOCK; let from = made.wrapping_sub((n * BLOCK) as u32) as usize; let ring = &mut *addr_of_mut!(SOUND);
    g.synth.late(n, |k, m| for (o, m) in ring[(from + k * BLOCK) % RING..][..BLOCK].iter_mut().zip(m) { *o = (*o as i32 + ((*m).clamp(-(1 << 23), 1 << 23) >> 8) * 30_000 / 16_384).clamp(-32_000, 32_000) as i16; });
}
/// The game makes 16,000 samples a second and the Playdate plays 44,100. Safety: `out` holds `n` samples; called from the sound thread only.
#[no_mangle] pub unsafe extern "C" fn lk_sound(out: *mut i16, n: i32) -> i32 {
    static mut PART: u32 = 0; static mut LOUD: i32 = 0;
    let n = n.max(0) as usize; let out = core::slice::from_raw_parts_mut(out, n); let made = MADE.load(Acquire); let mut at = PLAYED.load(Relaxed); let (mut part, mut loud) = (PART, LOUD);
    let ring = &*addr_of!(SOUND); let s = |k: u32| ring[k as usize % RING] as i32; ASKED.store(ASKED.load(Relaxed).wrapping_add(n as u32), Relaxed);
    if loud == FULL && made.wrapping_sub(at) > (n as u32 * PACE >> 16) + FADE + 4 {
        let (mut a, mut b) = (s(at), s(at.wrapping_add(1)));
        for o in out { *o = (a + ((b - a) * (part >> 4) as i32 >> 12)) as i16; part += PACE; if part >= 65536 { part -= 65536; at = at.wrapping_add(1); a = b; b = s(at.wrapping_add(1)); } }
    } else {
        // Nearly empty, or just filled again: down to nothing by the last sample, and up over 12 ms. Never a jump, which would click.
        let mut missed = 0;
        for o in out {
            let left = made.wrapping_sub(at); if left < 2 { *o = 0; loud = 0; missed += 1; continue; }
            loud = ((left - 2) * (FULL as u32 / FADE)).min(FULL as u32).min(loud as u32 + 8) as i32; let (a, b) = (s(at), s(at.wrapping_add(1)));
            *o = ((a + ((b - a) * (part >> 4) as i32 >> 12)) * loud >> 12) as i16; part += PACE; if part >= 65536 { part -= 65536; at = at.wrapping_add(1); }
        }
        MISSED.store(MISSED.load(Relaxed).wrapping_add(missed), Relaxed);
    }
    PART = part; LOUD = loud; PLAYED.store(at, Release); 1
}
/// For the tests: how many samples of the speaker's found nothing so far, and how much sound is waiting now, in milliseconds.
#[no_mangle] pub extern "C" fn lk_missed(waiting: *mut u32) -> u32 { if !waiting.is_null() { unsafe { *waiting = MADE.load(Relaxed).wrapping_sub(PLAYED.load(Relaxed)) / 16; } } MISSED.load(Relaxed) }
/// Fills `out` and returns 1 when there is something to keep. `now` asks for the game as it stands.
/// Safety: `out` holds `lk_save_len` bytes; called from the update thread.
#[no_mangle] pub unsafe extern "C" fn lk_save(out: *mut u8, now: i32) -> i32 {
    let g = (*addr_of_mut!(GAME)).assume_init_mut();
    let s = if now != 0 { let _ = g.take_save(); g.snapshot() } else { g.take_save() };
    match s { Some(s) => { core::ptr::copy_nonoverlapping(s.as_ptr(), out, SAVE_LEN); 1 } None => 0 }
}
// Microseconds since this frame began, from main.c.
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
#[cfg(feature = "bench")] const SCENES: [(f32, [f32; 2], [f32; 2]); 7] = [(0.3, [0., 0.], [0., 0.]), (0.3, [5.8, 2.4], [0., 0.]), (0.3, [10., 8.], [-12., -2.]), (0.8, [-5.5, 0.8], [2.2, 11.4]), (0.3, [2.6, 9.6], [2.2, 11.4]), (0.3, [5.8, 2.4], [0., 0.]), (0.3, [-28., -30.], [-40., -40.])];
/// From the sixth on the pet runs and the view turns, as in play: then things have to be worked out anew all the time.
#[cfg(feature = "bench")] static mut MOVES: bool = false;
/// Gets scene `k` ready; false when there are no more. Then `lk_bench_frame` draws it, always the same way.
#[cfg(feature = "bench")] #[no_mangle] pub unsafe extern "C" fn lk_bench(k: u32) -> i32 {
    let g = (*addr_of_mut!(GAME)).assume_init_mut();
    // After those outdoors the three rooms: the school, the shop and home.
    if (7..10).contains(&k) { MOVES = false; g.setup(3, 31, 5, 0.3, 0., 0.); g.setup_room(k as u8 - 7); g.setup_detail(0.55); for _ in 0..40 { g.update(1. / 30., &lumkin_core::Input::default()); } return 1; }
    let Some((hour, at, to)) = SCENES.get(k as usize) else { return 0 }; MOVES = k > 4;
    if k > 0 { g.setup(3, 31, 5, *hour, at[0], at[1]); g.setup_look(to[0], to[1]); } g.setup_detail(0.55);
    for _ in 0..40 { g.update(1. / 30., &lumkin_core::Input::default()); } 1
}
/// How many of `n` tries the assembly of the synth gets wrong: none, or it is broken.
#[cfg(feature = "bench")] #[no_mangle] pub extern "C" fn lk_osc_differs(n: u32) -> u32 { lumkin_core::audio::osc_differs(n) }
#[cfg(feature = "bench")] #[no_mangle] pub unsafe extern "C" fn lk_bench_frame(frame: *mut u8) { let i = In { dt: 1. / 30., x: 0., y: 0., crank: if MOVES { 3. } else { 0. }, held: if MOVES { lumkin_core::pad::UP } else { 0 }, extra: 0 }; lk_frame(&i, frame) }
