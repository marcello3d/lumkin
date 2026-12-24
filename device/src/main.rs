//! Lumkin on the Cardputer ADV. Core 0 plays and draws; core 1 paints what core 0 has planned and sends finished frames to the panel.
#![no_std]
#![no_main]
#![feature(asm_experimental_arch)] // for simd.rs
mod simd;
use board::{battery::Battery, imu::Imu, keys::{self, Keys}, lcd::{self, Lcd, PIXELS}, remote::{Cmd, Remote}, sound::{self, Sound}, store::Store};
use core::{fmt::Write, mem::MaybeUninit, ptr::addr_of_mut, sync::atomic::{AtomicU32, Ordering::Relaxed}};
use esp_hal::{clock::CpuClock, main, rng::Rng, rtc_cntl::reset_reason, system::{Cpu, CpuControl, Stack}, time::{Duration, Instant}, timer::timg::{MwdtStage, TimerGroup}};
use lumkin_core::{Game, Input, Queue};

esp_bootloader_esp_idf::esp_app_desc!();
const _: () = assert!(lumkin_core::W == lcd::W && lumkin_core::H == lcd::H && lumkin_core::SAVE_LEN == board::store::SAVE_LEN);

#[repr(align(16))] // for simd.rs
struct Frame([u16; PIXELS]);
static mut FRAMES: [Frame; 2] = [const { Frame([0; PIXELS]) }; 2];
static mut DEPTH: Frame = Frame([0; PIXELS]);
static QUEUE: Queue = Queue::new(cycles);
/// Cycles the second core has spent painting.
static PAINT: AtomicU32 = AtomicU32::new(0);
fn cycles() -> u32 { esp_hal::xtensa_lx::timer::get_cycle_count() }
static mut GAME: MaybeUninit<Game> = MaybeUninit::uninit();
static mut CORE1: Stack<6144> = Stack::new();

static mut GRID: lumkin_core::land::Grid = lumkin_core::land::Grid::ZERO;
#[inline(never)]
fn new_game(seed: u32, save: Option<&[u8; lumkin_core::SAVE_LEN]>) -> &'static mut Game { unsafe { Game::new_in(&mut *addr_of_mut!(GAME), &mut *addr_of_mut!(GRID), seed, save) } }

fn input(m: u32, ch: u8, shake: bool, tilt: [f32; 2]) -> Input {
    let on = |b| m & b != 0;
    let axis = |plus, minus| on(plus) as i32 as f32 - on(minus) as i32 as f32;
    Input {
        x: axis(keys::RIGHT, keys::LEFT), y: axis(keys::UP, keys::DOWN), jump: on(keys::JUMP), action: on(keys::ACTION), menu: on(keys::MENU), back: on(keys::BACK),
        cam: axis(keys::CAM_R, keys::CAM_L), notes: (m >> keys::NOTE) as u8, ch, shake: shake || on(keys::SHAKE), tilt,
    }
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::_240MHz));
    // Restarts the board if a frame never ends. Core 1 is covered too: `submit` waits for it every frame. This is a timer-group
    // watchdog because every reset stops it. The RTC one would run on into the ROM loader and could cut a flash short.
    let mut dog = TimerGroup::new(p.TIMG1).wdt;
    dog.set_timeout(MwdtStage::Stage0, Duration::from_secs(8)); // a panic needs 3 s to print and restart, a save or a screenshot step far less
    dog.enable();
    board::paint_stack();
    let quick = board::fetch::quick();
    let mut usb = Remote::new(p.USB_DEVICE, p.GPIO20, p.GPIO19);
    let _ = writeln!(usb, "lumkin {}, last reset {:?}", env!("CARGO_PKG_VERSION"), reset_reason(Cpu::ProCpu)); // CoreMwdt1 = the watchdog

    let _ = writeln!(usb, "flash: {}", if quick { "four wires" } else { "two wires" });
    let mut snd = Sound::new(p.I2S0, p.DMA_CH1, p.GPIO41, p.GPIO43, p.GPIO42);
    let mut bus = board::bus(p.I2C0, p.GPIO8, p.GPIO9);
    let codec = sound::codec(&mut bus);
    if let Err(e) = codec { let _ = writeln!(usb, "codec: {e:?}, no sound"); }
    let mut kb = Keys::new(&mut bus);
    if !kb.ok { let _ = writeln!(usb, "keyboard: no answer, will keep trying"); }
    let (mut imu, r) = Imu::new(&mut bus);
    if let Err(e) = r { let _ = writeln!(usb, "imu: {e:?}, no tilt or shake"); }
    let mut cell = Battery::new(p.ADC1, p.GPIO10);
    if cell.is_none() { let _ = writeln!(usb, "battery: no converter"); }
    let (mut store, save) = Store::new(p.FLASH);
    let _ = writeln!(usb, "save: partition {}, game {}", store.ok(), save.is_some());

    let panel = Lcd::new(p.SPI2, p.DMA_CH0, lcd::Pins { sck: p.GPIO36, mosi: p.GPIO35, dc: p.GPIO34, cs: p.GPIO37, rst: p.GPIO33 });
    let mut cpu = CpuControl::new(p.CPU_CTRL);
    let _core1 = cpu.start_app_core(unsafe { &mut *addr_of_mut!(CORE1) }, move || {
        simd::enable(); // painting uses floats, and nothing else switches them on for this core
        lcd::serve(panel, || { let t = cycles(); let did = QUEUE.work(); if did { PAINT.fetch_add(cycles().wrapping_sub(t), Relaxed); } did }, simd::swap)
    }).unwrap();

    let game = new_game(Rng::new().random(), save.as_ref());
    let had = store.log(&mut game.log.w); let _ = writeln!(usb, "play log: {had}");
    board::paint_stack(); // setting up is the deepest moment; measure play on its own
    game.clock = || esp_hal::xtensa_lx::timer::get_cycle_count();
    let mut light = Some((p.LEDC, p.GPIO38));
    let (mut now, mut n, mut avg, mut i) = (Instant::now(), 0u32, [0u32; 5], 0);
    loop {
        dog.feed();
        let us = now.elapsed().as_micros().max(1) as u32;
        now = Instant::now();
        let dt = (us as f32 * 1e-6).clamp(0.001, 0.1);

        let cmd = usb.poll();
        kb.poll(&mut bus, |_, ch| if let Some(ch) = ch { usb.push_char(ch); });
        let (shake, tilt) = imu.poll(&mut bus);
        let far = usb.held(); if far != 0 { game.log.on = false; } // a test over USB is not the player
        if let Some(c) = &mut cell { game.battery = c.poll(); }
        let input = input(kb.held() | far, usb.next_char(), shake, tilt);

        let t = Instant::now();
        game.update(dt, &input);
        let update = t.elapsed().as_micros() as u32;
        // Queue a little over two frames of sound: enough to ride out a slow frame, short enough for notes to feel live.
        let t = Instant::now();
        snd.service((dt * 2.2 * sound::RATE as f32) as usize + 256, |b| game.audio(b));
        let audio = t.elapsed().as_micros() as u32;
        let t = Instant::now(); PAINT.store(0, Relaxed);
        unsafe { game.render_on(&mut (*addr_of_mut!(FRAMES[i])).0, &mut (*addr_of_mut!(DEPTH)).0, Some(&QUEUE)) };
        let render = t.elapsed().as_micros() as u32;
        unsafe { lcd::submit(addr_of_mut!(FRAMES[i].0)) };
        for (a, v) in avg.iter_mut().zip([us, update, audio, render, lcd::send_us()]) { *a = if n < 8 { v } else { (*a * 15 + v) / 16 }; }
        n = n.wrapping_add(1);

        if n >= 2 { if let Some((l, pin)) = light.take() { while !lcd::idle() {} lcd::backlight(l, pin, 80); } }
        if let Some(d) = game.take_save() {
            snd.service(sound::MAX, |b| game.audio(b)); // the erase stops both cores
            while !lcd::idle() {}
            let t = Instant::now();
            let ok = store.save(&d, &game.log.w);
            game.saved(ok);
            let _ = writeln!(usb, "saved: {ok}, {} us", t.elapsed().as_micros());
        }
        match cmd {
            Cmd::Shot => {
                while !lcd::idle() {}
                let ok = usb.shot(unsafe { &(*addr_of_mut!(FRAMES[i])).0 }, || { dog.feed(); snd.service(1600, |b| game.audio(b)); });
                if !ok { let _ = writeln!(usb, "\nshot aborted"); }
            }
            Cmd::Stats => {
                let [f, u, a, r, s] = avg;
                let _ = writeln!(usb, "fps {}.{} frame {f} update {u} audio {a} render {r} send {s} us, tris {}, stack free {}, sound gaps {}, panel errors {}, up {} s",
                    1_000_000 / f, 10_000_000 / f % 10, game.tris, board::stack_free(), snd.gaps, lcd::errors(), Instant::now().duration_since_epoch().as_secs());
                let q = game.prof.map(|c| c / 240);
                let _ = writeln!(usb, "draw us: sky {} clouds {} land {} scenery {} creatures {} sparkles {} hud {} fade {}, helper paints {}, planner paints {} waits {}, split row {}", q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7], PAINT.load(Relaxed) / 240, QUEUE.own.load(Relaxed) / 240, QUEUE.wait.load(Relaxed) / 240, QUEUE.rows());
                let _ = writeln!(usb, "codec {} keyboard {} imu {} {:?} save {} battery {} mV raw {} level {}", codec.is_ok(), kb.ok, imu.ok, imu.raw, store.ok(),
                    cell.as_ref().map_or(0, |c| c.mv), cell.as_ref().map_or(0, |c| c.raw), game.battery); // level 255: unknown
            }
            Cmd::Log => {
                let _ = writeln!(usb, "LOG {}", game.log.w.len());
                for r in game.log.w.chunks(8) { for v in r { let _ = write!(usb, "{v:08x}"); } let _ = writeln!(usb); }
            }
            Cmd::None => {}
        }
        i ^= 1;
    }
}
