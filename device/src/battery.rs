//! The battery: one lithium cell, seen on GPIO10 through two equal resistors, so the pin has half its voltage. M5Stack's pin map for the ADV
//! names the pin, and M5Unified (`Power_Class.inl`, `board_M5CardputerADV`) the pin, the 11 dB range and the ratio of 2.
//! Nothing on this board tells whether it is charging: while the cable is in, the voltage simply reads higher.
use esp_hal::{Blocking, analog::adc::{Adc, AdcCalCurve, AdcCalScheme, AdcConfig, AdcPin, Attenuation}, peripherals::{ADC1, GPIO10}, time::{Duration, Instant}};

/// Millivolts of the cell while the game runs, and percent. A lithium cell stays near 3.8 V for most of its charge, then falls off
/// quickly. This is the usual resting curve, 40 mV lower for what screen and chip draw; that 40 is a guess, not a measurement.
const CURVE: [(u16, u8); 12] = [(3300, 0), (3570, 5), (3650, 10), (3690, 20), (3730, 30), (3760, 40), (3800, 50), (3830, 60), (3910, 70), (3980, 80), (4070, 90), (4150, 100)];
/// Readings in one measurement, one a frame, and the time from one measurement to the next.
const MANY: u32 = 16;
const EVERY: Duration = Duration::from_secs(2);

/// `mv` is the last measurement and `raw` the converter's number behind it (0 to 4095).
pub struct Battery { adc: Adc<'static, ADC1<'static>, Blocking>, pin: AdcPin<GPIO10<'static>, ADC1<'static>>, cal: Option<AdcCalCurve<ADC1<'static>>>, sum: u32, n: u32, next: Instant, smooth: u32, shown: u8, pub mv: u16, pub raw: u16 }

impl Battery {
    /// `None` if the converter cannot be set up. Without the factory's calibration the voltage would be a guess, so the level stays unknown.
    pub fn new(adc: ADC1<'static>, pin: GPIO10<'static>) -> Option<Battery> {
        let mut c = AdcConfig::new(); let pin = c.enable_pin(pin, Attenuation::_11dB);
        Some(Battery { adc: Adc::new(adc, c).ok()?, pin, cal: AdcCalCurve::new_cal(Attenuation::_11dB).ok(), sum: 0, n: 0, next: Instant::now(), smooth: 0, shown: 255, mv: 0, raw: 0 })
    }
    /// Call once a frame: the level in percent, 255 while unknown. It never waits for the converter. One frame starts a reading, the next one
    /// collects it, and between measurements this only looks at the clock.
    pub fn poll(&mut self) -> u8 {
        if self.n == 0 && Instant::now() < self.next { return self.shown; }
        let Ok(v) = self.adc.read_oneshot(&mut self.pin) else { self.n = self.n.max(1); return self.shown };
        self.sum += v as u32; self.n += 1;
        if self.n <= MANY { let _ = self.adc.read_oneshot(&mut self.pin); return self.shown; }
        self.raw = (self.sum / MANY) as u16; self.sum = 0; self.n = 0; self.next = Instant::now() + EVERY;
        let Some(cal) = &self.cal else { return self.shown };
        self.mv = cal.adc_val(self.raw).saturating_mul(2); self.shown = settle(&mut self.smooth, self.shown, self.mv);
        self.shown
    }
}
/// Eases towards each measurement over half a minute (`smooth` is in sixteenths of a millivolt), quicker when it is far off, as when the cable
/// goes in, then moves the level only for a real change of three percent, so that it never flickers. What no lithium cell can have means there is none to show.
fn settle(smooth: &mut u32, shown: u8, mv: u16) -> u8 {
    if !(2500..=4500).contains(&mv) { *smooth = 0; return 255; }
    let to = mv as u32 * 16; let k = if to.abs_diff(*smooth) > 60 * 16 { 4 } else { 16 }; *smooth = if *smooth == 0 { to } else { (*smooth * (k - 1) + to + k / 2) / k };
    let p = percent((*smooth / 16) as u16); if shown == 255 || p.abs_diff(shown) >= 3 { p } else { shown }
}
fn percent(mv: u16) -> u8 {
    if mv <= CURVE[0].0 { return 0; }
    for w in CURVE.windows(2) { let ((a, p), (b, q)) = (w[0], w[1]); if mv < b { return p + ((mv - a) as u32 * (q - p) as u32 / (b - a) as u32) as u8; } }
    100
}
