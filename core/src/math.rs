use core::ops::{Add, Mul, Sub};
pub const PI: f32 = 3.14159265;
pub const TAU: f32 = 6.2831853;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; #[inline] fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; #[inline] fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; #[inline] fn mul(self, s: f32) -> V3 { v3(self.x * s, self.y * s, self.z * s) } }
impl V3 {
    #[inline] pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    #[inline] pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    #[inline] pub fn len(self) -> f32 { sqrt(self.dot(self)) }
    #[inline] pub fn norm(self) -> V3 { self * inv_sqrt(self.dot(self) + 1e-9) }
    #[inline] pub fn mulv(self, o: V3) -> V3 { v3(self.x * o.x, self.y * o.y, self.z * o.z) }
    #[inline] pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
}
/// Fast 1/x. The ESP32-S3 has no usable divide instruction, so hot code multiplies by this instead. The Playdate has one, and it is both quicker and shorter there.
#[inline(always)] pub fn recip(x: f32) -> f32 {
    if cfg!(feature = "mono") { return 1.0 / x; }
    let y = f32::from_bits(0x7EF3_11C7u32.wrapping_sub(x.to_bits()));
    let y = y * (2.0 - x * y); let y = y * (2.0 - x * y);
    y * (2.0 - x * y)
}
/// Unit circles for 3..=12 sided shapes, worked out at compile time.
pub static CIRCLE: [[(f32, f32); 12]; 13] = {
    let mut t = [[(0.0, 0.0); 12]; 13]; let mut n = 3;
    while n < 13 { let mut j = 0; while j < n { let a = j as f32 * TAU / n as f32; t[n][j] = (cos(a), sin(a)); j += 1; } n += 1; }
    t
};
/// Half circles (cos, sin) for ellipsoid rings.
pub static ARC: [[(f32, f32); 9]; 9] = {
    let mut t = [[(0.0, 0.0); 9]; 9]; let mut n = 2;
    while n < 9 { let mut j = 0; while j <= n { let a = j as f32 * PI / n as f32; t[n][j] = (cos(a), sin(a)); j += 1; } n += 1; }
    t
};
#[inline] pub fn inv_sqrt(x: f32) -> f32 {
    // The Playdate's chip has a square root of its own. The tiny number keeps the answer finite for 0, as it is below.
    #[cfg(all(feature = "mono", target_arch = "arm"))] { let y: f32; unsafe { core::arch::asm!("vsqrt.f32 {y}, {x}", y = lateout(sreg) y, x = in(sreg) x + 1e-37, options(pure, nomem, nostack, preserves_flags)); } return 1.0 / y; }
    #[cfg(not(all(feature = "mono", target_arch = "arm")))] {
    let y = f32::from_bits(0x5f37_59df - (x.to_bits() >> 1));
    let y = y * (1.5 - 0.5 * x * y * y);
    y * (1.5 - 0.5 * x * y * y) }
}
#[inline] pub fn sqrt(x: f32) -> f32 { if x <= 0.0 { 0.0 } else { x * inv_sqrt(x) } }
#[inline] pub const fn floor(x: f32) -> f32 { let i = x as i32 as f32; if i > x { i - 1.0 } else { i } }
#[inline] pub const fn abs(x: f32) -> f32 { f32::from_bits(x.to_bits() & 0x7fff_ffff) }
pub const fn sin(x: f32) -> f32 {
    let t = x * (1.0 / TAU);
    let t = t - floor(t + 0.5);
    let y = 8.0 * t - 16.0 * t * abs(t);
    y * (0.775 + 0.225 * abs(y))
}
pub const fn cos(x: f32) -> f32 { sin(x + PI * 0.5) }
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ax, ay) = (abs(x), abs(y));
    let (mn, mx) = if ax < ay { (ax, ay) } else { (ay, ax) };
    if mx < 1e-9 { return 0.0; }
    let a = mn * recip(mx);
    let s = a * a;
    let mut r = ((-0.046_496_475 * s + 0.159_314_22) * s - 0.327_622_76) * s * a + a;
    if ay > ax { r = PI * 0.5 - r; }
    if x < 0.0 { r = PI - r; }
    if y < 0.0 { -r } else { r }
}
#[inline] pub fn clamp(x: f32, a: f32, b: f32) -> f32 { if x < a { a } else if x > b { b } else { x } }
#[inline] pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = clamp((x - a) * recip(b - a), 0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// exp(-x) for x >= 0, good enough for easing and falloff.
pub fn expn(x: f32) -> f32 { let d = 1.0 + x * (1.0 + x * (0.5 + x * (0.1667 + x * 0.0417))); recip(d) }
pub fn wrap_angle(a: f32) -> f32 { a - TAU * floor(a * (1.0 / TAU) + 0.5) }

/// Affine transform: three basis columns and a translation.
#[derive(Clone, Copy)]
pub struct M { pub x: V3, pub y: V3, pub z: V3, pub t: V3 }
impl M {
    pub const ID: M = M { x: v3(1., 0., 0.), y: v3(0., 1., 0.), z: v3(0., 0., 1.), t: v3(0., 0., 0.) };
    #[inline] pub fn dir(&self, p: V3) -> V3 { self.x * p.x + self.y * p.y + self.z * p.z }
    #[inline] pub fn pt(&self, p: V3) -> V3 { self.dir(p) + self.t }
    pub fn at(self, p: V3) -> M { M { t: self.pt(p), ..self } }
    pub fn ry(self, a: f32) -> M { let (s, c) = (sin(a), cos(a)); M { x: self.x * c - self.z * s, z: self.x * s + self.z * c, ..self } }
    pub fn rx(self, a: f32) -> M { let (s, c) = (sin(a), cos(a)); M { y: self.y * c + self.z * s, z: self.z * c - self.y * s, ..self } }
    pub fn rz(self, a: f32) -> M { let (s, c) = (sin(a), cos(a)); M { x: self.x * c + self.y * s, y: self.y * c - self.x * s, ..self } }
    pub fn scale(self, s: V3) -> M { M { x: self.x * s.x, y: self.y * s.y, z: self.z * s.z, t: self.t } }
    pub fn trans(p: V3) -> M { M { t: p, ..M::ID } }
}

pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x }
    pub fn f(&mut self) -> f32 { (self.next() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
pub fn hash(i: u32) -> f32 { let mut r = Rng(i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995 | 1); r.next(); r.next(); r.f() }
