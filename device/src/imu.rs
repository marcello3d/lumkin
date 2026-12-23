//! BMI270 accelerometer at 0x69 or 0x68, polled. It needs Bosch's 8 KB image after every reset (about 0.2 s).
use crate::{Bus, get, put};
use esp_hal::{delay::Delay, i2c::master::Error, time::{Duration, Instant}};

#[path = "bmi270_config.rs"]
mod image;

#[derive(Debug)]
pub enum Fault { Missing, Bus(Error), Image(u8) }
impl From<Error> for Fault { fn from(e: Error) -> Self { Fault::Bus(e) } }

pub struct Imu { addr: u8, pub ok: bool, fails: u8, smooth: [f32; 2], energy: f32, last: Instant, pub raw: [i16; 3] }

impl Imu {
    pub fn new(b: &mut Bus) -> (Imu, Result<(), Fault>) {
        let mut s = Imu { addr: 0, ok: false, fails: 0, smooth: [0.; 2], energy: 0., last: Instant::now(), raw: [0; 3] };
        let r = s.init(b);
        s.ok = r.is_ok();
        (s, r)
    }
    fn init(&mut self, b: &mut Bus) -> Result<(), Fault> {
        self.addr = [0x69, 0x68].into_iter().find(|a| get(b, *a, 0x00) == Ok(0x24)).ok_or(Fault::Missing)?;
        let (a, d) = (self.addr, Delay::new());
        put(b, a, 0x7E, 0xB6)?; d.delay_millis(3);
        put(b, a, 0x7C, 0x00)?; d.delay_micros(500);
        put(b, a, 0x59, 0x00)?;
        let mut m = [0x5E; 129];
        for (i, c) in image::CONFIG.chunks(128).enumerate() {
            let word = i * 64;
            b.write(a, &[0x5B, (word & 15) as u8, (word >> 4) as u8])?;
            m[1..].copy_from_slice(c);
            b.write(a, &m)?;
        }
        put(b, a, 0x59, 0x01)?;
        let mut st = 0;
        for _ in 0..15 { d.delay_millis(10); st = get(b, a, 0x21)? & 15; if st == 1 { break; } }
        if st != 1 { return Err(Fault::Image(st)); }
        put(b, a, 0x7D, 0x04)?; // accelerometer only: 100 Hz and +-8 g are the reset values
        Ok(())
    }
    /// Reads the sensor. Returns (shaken, tilt in g along the sensor's x and y).
    pub fn poll(&mut self, b: &mut Bus) -> (bool, [f32; 2]) {
        if !self.ok { return (false, [0.; 2]); }
        let mut r = [0u8; 6];
        if b.write_read(self.addr, &[0x0C], &mut r).is_err() {
            self.fails += 1;
            if self.fails > 5 { self.ok = false; }
            return (false, [0.; 2]);
        }
        self.fails = 0;
        self.raw = [0, 2, 4].map(|i| i16::from_le_bytes([r[i], r[i + 1]]));
        let [x, y, z] = self.raw.map(|v| v as f32 / 4096.);
        for (s, v) in self.smooth.iter_mut().zip([x, y]) { *s += (v.clamp(-1., 1.) - *s) * 0.25; }
        // Squared length is 1 at rest. A shake swings it far off for several readings.
        if self.last.elapsed() >= Duration::from_millis(15) {
            self.last = Instant::now();
            let off = x * x + y * y + z * z - 1.;
            let off = if off < 0. { -off } else { off };
            self.energy = self.energy * 0.85 + if off > 1.2 { off.min(6.) } else { 0. };
        }
        (self.energy > 5., self.smooth)
    }
}
