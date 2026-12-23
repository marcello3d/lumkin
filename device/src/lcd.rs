//! ST7789V2, 240x135, on SPI2 with DMA. Pins: SCK 36, MOSI 35, DC 34, CS 37, RST 33, backlight 38.
use core::{ptr::null_mut, sync::atomic::{AtomicPtr, AtomicU32, Ordering::*}};
use esp_hal::{Blocking, delay::Delay, dma::{DmaDescriptor, DmaTxBuf, aligned::{DmaAlignedMut, InternalMemory}}, dma_rx_buffer, dma_tx_buffer, gpio::{DriveMode, Level, Output, OutputConfig}, peripherals::*, ram, time::{Instant, Rate}};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed, channel::{self, ChannelIFace}, timer::{self, TimerIFace}};
use esp_hal::spi::{Mode, master::{Config, Spi, SpiDma, SpiDmaTransfer}};

pub const W: usize = 240;
pub const H: usize = 135;
pub const PIXELS: usize = W * H;
/// 40 MHz is what M5Stack ships (13 ms a frame). 80 MHz is the next step up and is untested on this board.
const MHZ: u32 = 40;
/// One DMA transfer carries at most 32,736 bytes, so a frame goes out in two halves.
const HALF: usize = PIXELS;
const LINKS: usize = HALF.div_ceil(4095); // a DMA descriptor covers up to 4095 bytes
const _: () = assert!(HALF <= 32_736 && HALF % 16 == 0);
/// Landscape. The red/blue bit (0x08) belongs with LCMCTRL 0x0C below: both copy M5GFX, so change them together.
const MADCTL: u8 = 0x6C;

pub struct Pins { pub sck: GPIO36<'static>, pub mosi: GPIO35<'static>, pub dc: GPIO34<'static>, pub cs: GPIO37<'static>, pub rst: GPIO33<'static> }
type Links = DmaAlignedMut<'static, [DmaDescriptor]>;
/// `idle` holds the bus and the spare descriptors, `run` holds both while pixels are on their way: always exactly one of the two.
pub struct Lcd {
    idle: Option<(SpiDma<'static, Blocking>, Links)>, run: Option<SpiDmaTransfer<'static, Blocking, DmaTxBuf>>, rest: *mut u8,
    dc: Output<'static>, cs: Output<'static>, _rst: Output<'static>,
}
// Safety: `rest` points into the frame that `start` was given, which belongs to whoever holds the Lcd until `poll` returns false.
unsafe impl Send for Lcd {}

impl Lcd {
    pub fn new(spi: SPI2<'static>, dma: DMA_CH0<'static>, p: Pins) -> Lcd {
        let cs = Output::new(p.cs, Level::High, OutputConfig::default());
        let dc = Output::new(p.dc, Level::High, OutputConfig::default());
        let mut rst = Output::new(p.rst, Level::Low, OutputConfig::default());
        let spi = Spi::new(spi, Config::default().with_frequency(Rate::from_mhz(MHZ)).with_mode(Mode::_0)).unwrap().with_sck(p.sck).with_mosi(p.mosi)
            .with_dma(dma).with_buffers(dma_rx_buffer!(32).unwrap(), dma_tx_buffer!(32).unwrap()); // DMA cannot read flash: constants are copied here first
        let d = Delay::new();
        d.delay_millis(8); rst.set_high(); d.delay_millis(120);
        static mut LINK: InternalMemory<[DmaDescriptor; LINKS]> = InternalMemory::new([DmaDescriptor::EMPTY; LINKS]);
        let links = unsafe { (*(&raw mut LINK)).get_mut() }.unsize(); // the only use: SPI2 can be handed over once
        let mut l = Lcd { idle: Some((spi, links)), run: None, rest: null_mut(), dc, cs, _rst: rst };
        for (c, a) in [
            (0xB7, &[0x35][..]), (0xBB, &[0x28]), (0xC0, &[0x0C]), (0xC2, &[0x01, 0xFF]), (0xC3, &[0x10]), (0xC4, &[0x20]), (0xD0, &[0xA4, 0xA1]), (0xB0, &[0x00, 0xC0]),
            (0xE0, &[0xD0, 0, 2, 7, 0x0A, 0x28, 0x32, 0x44, 0x42, 6, 0x0E, 0x12, 0x14, 0x17]),
            (0xE1, &[0xD0, 0, 2, 7, 0x0A, 0x28, 0x31, 0x54, 0x47, 0x0E, 0x1C, 0x17, 0x1B, 0x1E]),
            (0x11, &[]),
        ] { l.cmd(c, a); }
        d.delay_millis(130);
        for (c, a) in [(0x36, &[MADCTL][..]), (0x3A, &[0x55]), (0x21, &[]), (0x38, &[]), (0x29, &[])] { l.cmd(c, a); }
        l
    }
    /// Sends and waits. Only while no frame is on its way.
    fn send(&mut self, b: &[u8]) { if !self.idle.as_mut().is_some_and(|(spi, _)| spi.write(b).is_ok()) { ERRORS.fetch_add(1, Relaxed); } }
    fn cmd(&mut self, c: u8, args: &[u8]) {
        self.cs.set_low(); self.dc.set_low(); self.send(&[c]); self.dc.set_high();
        if !args.is_empty() { self.send(args); }
        self.cs.set_high();
    }
    /// Selects the whole screen and opens the panel for pixels. CS stays low.
    fn open(&mut self) {
        self.cmd(0x2A, &[0, 40, 1, 23]); // columns 40..=279
        self.cmd(0x2B, &[0, 53, 0, 187]); // rows 53..=187
        self.cs.set_low(); self.dc.set_low(); self.send(&[0x2C]); self.dc.set_high();
    }
    /// Sends one frame of byte-swapped pixels (see [`swap`]) and returns when it is out.
    pub fn frame(&mut self, px: &[u16; PIXELS]) {
        self.open();
        self.send(unsafe { core::slice::from_raw_parts(px.as_ptr().cast(), PIXELS * 2) });
        self.cs.set_high();
    }
    /// Starts sending a frame of byte-swapped pixels and returns at once. Call [`Lcd::poll`] until it returns false.
    /// # Safety
    /// `px` must be in internal RAM, 4-byte aligned, and left alone until then. No frame may be on its way.
    pub unsafe fn start(&mut self, px: *mut [u16; PIXELS]) {
        self.open();
        self.half(px.cast());
        self.rest = unsafe { px.cast::<u8>().add(HALF) };
    }
    fn half(&mut self, p: *mut u8) {
        let Some((spi, links)) = self.idle.take() else { return };
        let b = DmaAlignedMut::new(unsafe { core::slice::from_raw_parts_mut(p, HALF) });
        let buf = DmaTxBuf::new(links, b.unwrap()).unwrap(); // fails only for a misplaced frame, so on the very first one
        match spi.write_buffer(HALF, buf) {
            Ok(run) => self.run = Some(run),
            Err((_, spi, buf)) => { ERRORS.fetch_add(1, Relaxed); self.idle = Some((spi, buf.split().0)); }
        }
    }
    /// Moves a frame along without waiting: starts the second half when the first is out. False when the panel has it all.
    pub fn poll(&mut self) -> bool {
        if self.run.as_ref().is_some_and(|r| !r.is_done()) { return true; }
        if let Some(r) = self.run.take() { let (spi, buf) = r.wait(); self.idle = Some((spi, buf.split().0)); }
        let p = core::mem::replace(&mut self.rest, null_mut());
        if p.is_null() { self.cs.set_high(); return false; }
        self.half(p);
        true
    }
}

/// The panel wants the high byte first. Works on two pixels at a time.
#[ram]
pub fn swap(px: &mut [u16; PIXELS]) {
    let (a, w, b) = unsafe { px.align_to_mut::<u32>() };
    for v in w { *v = (*v & 0x00FF_00FF) << 8 | *v >> 8 & 0x00FF_00FF; }
    for v in a.iter_mut().chain(b) { *v = v.swap_bytes(); }
}

/// Backlight PWM, left running for good. 256 Hz is the rate M5Stack uses with this load switch.
pub fn backlight(ledc: LEDC<'static>, pin: GPIO38<'static>, percent: u8) {
    let mut l = Ledc::new(ledc);
    l.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let mut t = l.timer::<LowSpeed>(timer::Number::Timer0);
    let ok = t.configure(timer::config::Config { duty: timer::config::Duty::Duty9Bit, clock_source: timer::LSClockSource::APBClk, frequency: Rate::from_hz(256) });
    let mut c = l.channel(channel::Number::Channel0, pin);
    let ok2 = c.configure(channel::config::Config { timer: &t, duty_pct: percent, drive_mode: DriveMode::PushPull });
    assert!(ok.is_ok() && ok2.is_ok(), "backlight");
    core::mem::forget(c); core::mem::forget(t); core::mem::forget(l);
}

static PENDING: AtomicPtr<[u16; PIXELS]> = AtomicPtr::new(null_mut());
static SEND_US: AtomicU32 = AtomicU32::new(0);
static ERRORS: AtomicU32 = AtomicU32::new(0);

/// Waits a moment without touching memory, so an idle core does not slow the busy one.
#[inline(always)]
fn doze() { esp_hal::xtensa_lx::timer::delay(240) }
/// Runs on the second core: paints with `work` (one short job a call, false if there was none), and between jobs swaps and
/// sends each frame handed over by [`submit`]. Nothing here waits for the panel, so painting goes on while pixels go out.
#[ram]
pub fn serve(mut lcd: Lcd, work: impl Fn() -> bool, swap: fn(&mut [u16; PIXELS])) -> ! {
    let mut since = None;
    loop {
        let busy = work();
        if let Some(t) = since {
            if !lcd.poll() {
                since = None;
                SEND_US.store(Instant::elapsed(&t).as_micros() as u32, Relaxed);
                PENDING.store(null_mut(), Release); // last: from here on core 0 may stop this core for a flash write
            }
        } else {
            let p = PENDING.load(Acquire);
            if !p.is_null() {
                since = Some(Instant::now());
                unsafe { swap(&mut *p); lcd.start(p); } // `submit` gave us the only access until PENDING is null again
                continue;
            }
        }
        if !busy { doze(); }
    }
}
/// True when the second core has finished with the last frame.
pub fn idle() -> bool { PENDING.load(Acquire).is_null() }
pub fn send_us() -> u32 { SEND_US.load(Relaxed) }
/// SPI transfers that failed since the start. Should stay 0.
pub fn errors() -> u32 { ERRORS.load(Relaxed) }
/// Waits for the previous frame, then hands this one to the second core.
/// # Safety
/// `px` must be in internal RAM and 4-byte aligned. Leave it alone until [`idle`] is true. It is byte-swapped in place.
pub unsafe fn submit(px: *mut [u16; PIXELS]) { while !idle() { doze(); } PENDING.store(px, Release); }
