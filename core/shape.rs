//! Shapes the land while the game is being compiled, and packs it for flash. The plan it follows is in `src/lay.rs`.
//!
//! coast.bin: how far out the coast lies, in 256 directions, in centimetres.
//! cells.bin: one word for each half metre, in blocks four wide and two deep, so that a block fills one line of the flash cache.
//!   bits 0-9 height (0 is open sky), 10-13 kind, 14-16 chance, 17-19 openness, 20-25 and 26-31 slope across and along.
//! far.bin: every two metres, a height in a byte, then a word: two kinds, how much of the second, brightness, slopes.
//! blocks.bin: for every 8 m, the greatest height nearby and how rugged it is. things.bin, start.bin: what grows, by 8 m blocks.
//! rim.bin: the edge of the land and of the Sky Well, for drawing the rock below.
use crate::{lay::*, math::*};
use std::{fs, path::Path};

const N: usize = SIDE; const CELL: f32 = 0.5; const LOW: f32 = -2.6; const UNIT: f32 = 8.4 / 255.0;
const F: usize = N / 4; const B: usize = BLOCKS;
/// Cells between the corner of the old map and that of this one. Whatever is dealt by chance goes by the old numbers, so that the isle and the lands keep every tuft.
const PAD: i32 = (N as i32 - 288) / 2;
/// Out to here the old isle is left alone; the rest of the land has eased in by `NEW`.
const OLD: f32 = 20.5; const NEW: f32 = 29.0;
const RIMS: usize = 192; const WELLS: usize = 24; const GAPS: usize = 64;
fn spot(i: usize) -> f32 { (i as f32 - (N / 2) as f32) * CELL }
fn far(x: f32, z: f32, c: V3) -> f32 { let (dx, dz) = (x - c.x, z - c.z); sqrt(dx * dx + dz * dz) }
fn near_line(x: f32, z: f32, a: V3, b: V3, w: f32) -> bool { let (ex, ez) = (b.x - a.x, b.z - a.z); let k = clamp(((x - a.x) * ex + (z - a.z) * ez) / (ex * ex + ez * ez), 0., 1.); let (dx, dz) = (x - a.x - ex * k, z - a.z - ez * k); dx * dx + dz * dz < w * w }
fn gauss(x: f32, z: f32, c: V3, r: f32) -> f32 { let (dx, dz) = (x - c.x, z - c.z); if dx * dx + dz * dz > 9.0 * r * r { return 0.0; } expn((dx * dx + dz * dz) / (r * r)) }

// ---- the old isle ----
fn old_height(x: f32, z: f32) -> f32 {
    let mut h = 0.22 * sin(x * 0.7 + 1.0) * cos(z * 0.6) + 0.12 * sin(x * 1.3 - z * 1.1) + 0.25;
    h += 2.7 * gauss(x, z, TOWER, 3.4) + 4.2 * gauss(x, z, HILL, 4.6);
    h += 0.5 * gauss(x, z, v3(-9.5, 0., 4.0), 2.2) + 0.9 * gauss(x, z, v3(-14.4, 0., 8.4), 6.0) + 0.7 * gauss(x, z, v3(2.0, 0., -17.0), 3.5);
    // The ring stands on ground that was levelled long ago.
    h = lerp(h, 0.75, 0.9 * gauss(x, z, RING, 4.2));
    for &(c, _, r, d) in &POOLS[..2] { h -= d * gauss(x, z, c, r); }
    h
}
fn old_kind(x: f32, z: f32, y: f32) -> u32 {
    let mut pd = 0.0f32; for &(c, _, r, _) in &POOLS[..2] { pd = pd.max(gauss(x, z, c, r)); }
    // Paths run between the nest, the ring and the windy hill.
    let path = (abs(z - 0.9 * sin(x * 0.45) - 1.2) < 0.7 && x > -7.5 && x < 3.2) || near_line(x, z, v3(3.0, 0., 2.0), v3(2.0, 0., 8.6), 0.7) || near_line(x, z, v3(2.0, 0., 8.6), RING, 0.75) || near_line(x, z, v3(3.0, 0., 2.0), v3(11.0, 0., -3.6), 0.7);
    if pd > 0.24 { SAND } else if path { PATH } else if y > 1.5 { HIGH } else { GRASS }
}
/// The coast of the old isle. It still shows where the Sky Well bites into it.
fn old_edge(a: f32) -> f32 { 21.6 + 1.0 * sin(a * 3.0 + 1.0) + 0.7 * sin(a * 5.0) + 0.35 * sin(a * 11.0) }
fn on_old(x: f32, z: f32) -> bool { let r = x * x + z * z; r < 300. || r < 600. && { let e = old_edge(atan2(z, x)); r < e * e } }

// ---- the shape of it all ----
/// Distance from the middle to the coast, in direction `a`: a little outside every land, further in between them, and never quite smooth.
fn shape_of_coast(a: f32) -> f32 {
    let turn = |k: usize| { let c = REGIONS[k].at; (atan2(c.z, c.x), sqrt(c.x * c.x + c.z * c.z) + REGIONS[k].r + 6.) }; let wrap = |v: f32| v - TAU * floor(v / TAU);
    let (mut lo, mut hi) = ((99f32, 0f32), (99f32, 0f32)); for k in 1..REGIONS.len() { let (b, r) = turn(k); let (d, e) = (wrap(a - b), wrap(b - a)); if d < lo.0 { lo = (d, r); } if e < hi.0 { hi = (e, r); } }
    let t = if lo.0 + hi.0 > 1e-4 { lo.0 / (lo.0 + hi.0) } else { 0. }; let bay = sin(t * PI); let s = t * t * (3. - 2. * t);
    lerp(lo.1, hi.1, s) - 6. * bay * bay + 0.85 * sin(a * 3.0 + 0.6) + 0.6 * sin(a * 5.0 + 2.0) + 0.35 * sin(a * 9.0) + 0.3 * sin(a * 17.0) + bay * bay * (2.6 * sin(a * 13.0 + 1.0) + 1.5 * sin(a * 23.0 + 0.5))
}
/// The coast as the game knows it too (`land::coast`): 256 directions, in centimetres, and straight lines between.
fn coasts() -> &'static [u16; 256] { static T: std::sync::OnceLock<[u16; 256]> = std::sync::OnceLock::new(); T.get_or_init(|| core::array::from_fn(|k| (shape_of_coast(k as f32 * TAU / 256.) * 100.) as u16)) }
fn edge(a: f32) -> f32 { let t = coasts(); let v = a * (256. / TAU); let v = v - 256. * floor(v / 256.); let k = v as usize & 255; lerp(t[k] as f32, t[k + 1 & 255] as f32, v - k as f32) * 0.01 }

// ---- where the lands lie ----
/// The land a place belongs to, how much (1 from its middle to a few metres outside its rim, then easing out into the open country), and where the place lay on the old plan.
/// One rule keeps everything where it belongs: distances are measured here and now, but waves and chance are asked about the old place.
#[derive(Clone, Copy)] struct Zone { k: usize, w: f32, x: f32, z: f32 }
fn out(k: usize) -> f32 { if k == GLASS { 30. } else { REGIONS[k].r + 6. } }
fn zone(x: f32, z: f32) -> Zone { for k in 1..REGIONS.len() { let d = far(x, z, REGIONS[k].at); if d < out(k) + 7. { return Zone { k, w: smooth(out(k) + 7., out(k), d), x: x - SHIFT[k].0, z: z - SHIFT[k].1 }; } } Zone { k: 0, w: 0., x, z } }
/// Is this place dealt out by the old plan: the isle, and the lands with a little ground around them?
fn known(x: f32, z: f32) -> bool { x * x + z * z < 29. * 29. || zone(x, z).w >= 1. }
/// Long hills across the roads and between the lands: on the way to which land, metres along that road, metres aside, height, and how far they reach along and across the road.
/// None is steeper than one in two, so that nobody gets tired; the last one stands some 27 m before the land, which comes into sight from its top.
const HILLS: &[(usize, f32, f32, f32, f32, f32)] = &[
    (CRAG, 38., -9., 3.0, 6.4, 15.), (CRAG, 54., 6., 4.4, 8.4, 19.), (GLASS, 37., 10., 2.4, 6.6, 13.), (WOOD, 36., 8., 2.8, 6.2, 12.), (WOOD, 47., -5., 3.6, 7.2, 17.),
    (DUNES, 37., 10., 2.6, 6., 13.), (DUNES, 53., -5., 3.9, 8., 18.), (THISTLE, 38., 2., 3.1, 6.6, 16.), (FEN, 39., -8., 2.8, 6.4, 13.), (FEN, 57., 5., 3.5, 7., 17.), (SHARD, 60., 0., 3.4, 7.2, 17.),
    // Between the lands, round the great ring.
    (CRAG, 74., -42., 3.8, 13., 7.4), (CRAG, 66., -62., 3.2, 12., 6.8), (GLASS, 74., -43., 3.4, 13., 7.), (DUNES, 82., -36., 3.6, 13., 7.2), (DUNES, 80., 41., 3.6, 13., 7.2), (WOOD, 78., -34., 3.3, 12., 7.), (WOOD, 70., 33., 3.2, 12., 6.6), (CRAG, 76., 31., 3.4, 12., 7.)];
/// The barrows on the way to Shard Hollow: along, aside, height, radius.
const BARROWS: &[(f32, f32, f32, f32)] = &[(33., 8., 1.7, 3.5), (39., -8.5, 2.0, 4.0), (46., 9., 2.2, 4.3), (50., -6., 1.4, 3.0), (70., 10., 1.8, 3.7), (72., -9., 2.1, 4.2), (44., 20., 2.0, 4.), (58., 22., 1.7, 3.6), (48., -20., 2.2, 4.4)];
/// How near the top of a barrow a place is, from 0 to 1.
fn barrow(x: f32, z: f32) -> f32 { let (a, b) = along(SHARD, x, z); BARROWS.iter().map(|&(t, s, _, r)| { let q = ((a - t) * (a - t) + (b - s) * (b - s)) / (r * r); if q < 9. { expn(q) } else { 0. } }).fold(0., f32::max) }
/// How much the open country at a place is that of the road to land `k`, from 0 to 1.
fn share(k: usize, x: f32, z: f32) -> f32 { let (t, s) = along(k, x, z); if t < 0. { 0. } else { smooth(30., 15., abs(s)) } }
/// Broad swells, with the same small bumps as on the old isle.
fn swell(x: f32, z: f32) -> f32 { 0.95 + 0.55 * sin(x * 0.105 + 1.3) * cos(z * 0.093 - 0.4) + 0.35 * sin(x * 0.19 - z * 0.16 + 2.0) + 0.13 * sin(x * 0.7 + 1.0) * cos(z * 0.6) + 0.07 * sin(x * 1.3 - z * 1.1) }
/// The ground of the open country.
fn open(x: f32, z: f32) -> f32 {
    let mut h = swell(x, z);
    // Skyglass lies nearly flat, Lowmist in hollows, and on the Warm Mile the first small dunes lie down across the grass.
    let w = share(GLASS, x, z); if w > 0. { h = lerp(h, 0.5 + 0.4 * (h - 0.95), w); }
    let w = share(FEN, x, z); if w > 0. { h = lerp(h, 0.55 + 0.42 * sin(x * 0.33 + 0.4) * sin(z * 0.29) + 0.1 * sin(x * 0.9) * sin(z * 0.8), w); }
    let w = share(DUNES, x, z); if w > 0. { let s = abs(sin((z * 0.85 + x * 0.3 + 1.6 * sin(x * 0.16) + 0.8) * 0.33)); h += w * smooth(34., 60., -z) * (1.0 - s) * (1.0 - s) * 1.3; }
    for &(k, t, s, tall, lo, wide) in HILLS { let (a, b) = along(k, x, z); let (a, b) = ((a - t) / lo, (b - s + 0.0) / wide); let q = a * a + b * b; if q < 9. { h += tall * expn(q) * (1. + 0.12 * sin(x * 0.31 + z * 0.23)); } }
    for &(t, s, tall, r) in BARROWS { let (a, b) = along(SHARD, x, z); let (a, b) = (a - t, b - s); let q = (a * a + b * b) / (r * r); if q < 9. { h += tall * expn(q); } }
    h
}
/// Radius of the Sky Well in direction `a` from the islet that floats in it.
fn well(a: f32) -> f32 { 6.9 + 0.3 * sin(a * 3.0 + 1.0) + 0.15 * sin(a * 7.0) }
fn well_wall(a: f32) -> f32 { let mut r = well(a); while r > 3. && on_old(ISLET.x + r * cos(a), ISLET.z + r * sin(a)) { r -= 0.1; } r }
/// Is there land here at all?
fn solid(x: f32, z: f32) -> bool { base(x, z) && !chasm(x, z) }
/// The same without the gap round Glassmere.
fn base(x: f32, z: f32) -> bool {
    if on_old(x, z) { return true; }
    let r = x * x + z * z; if r > 84. * 84. { let e = edge(atan2(z, x)); if r > e * e { return false; } }
    let (dx, dz) = (x - ISLET.x, z - ISLET.z); let d = dx * dx + dz * dz; d > 60. || { let w = well(atan2(dz, dx)); d > w * w }
}
/// The trail winds this many times round Highcrag, from `FOOT` metres out up to the summit.
const TURNS: f32 = 2.25; const FOOT: f32 = 14.8; const TOP: f32 = 1.7;
/// Height of the bare cone at `q` metres from its middle.
fn cone(q: f32) -> f32 { let u = 1.0 - clamp(q.max(TOP) / 16.4, 0., 1.); if u <= 0. { 0. } else { 17.4 * u * (0.25 + 0.75 * sqrt(u)) + 0.35 * smooth(0., 0.1, u) } }
/// Height of the mountain, and distance from the middle of its trail. `x` and `z` are the old place, as in `land`.
fn crag(nx: f32, nz: f32, x: f32, z: f32) -> (f32, f32) {
    let c = REGIONS[CRAG].at; let (dx, dz) = (nx - c.x, nz - c.z); let q = sqrt(dx * dx + dz * dz); if q > 17.5 { return (0., 99.); }
    // Angle along the trail, which starts in the south, where the path from the old isle arrives.
    let a = atan2(dz, dx) + PI * 0.5; let a = a - TAU * floor(a / TAU); let mut best = (99.0f32, 0.0f32);
    for n in 0..3 { let f = (a + TAU * n as f32) / (TAU * TURNS); if f > 1.0 { break; } let r = FOOT + (TOP - FOOT) * f; let d = abs(q - r); if d < best.0 { best = (d, r); } }
    // The top of the trail runs on into the level summit.
    if q < TOP + 0.4 { best = (best.0.min((q - TOP).max(0.)), if q < TOP { TOP } else { best.1.min(q) }); }
    let crags = (0.55 * sin(x * 1.25 + 0.6) * sin(z * 1.45) + 0.45 * sin(a * 5.0 + q * 0.5)) * smooth(16.0, 10.0, q) * smooth(2.5, 5.0, q);
    let k = 1.0 - smooth(0.95, 2.1, best.0);
    (lerp(cone(q) + crags, cone(best.1), k), best.0)
}
fn height(x: f32, z: f32) -> f32 {
    let r = sqrt(x * x + z * z); let old = old_height(x, z); if r <= OLD { return old; }
    let q = zone(x, z); let mut h = if q.w >= 1. { land(q, x, z) } else if q.w <= 0. { open(x, z) } else { lerp(open(x, z), land(q, x, z), q.w) };
    h = lerp(h, 0.28, smooth(13., 9., far(x, z, ISLET)));
    water_bed(x, z, lerp(old, h.min(18.), smooth(OLD, NEW, r)))
}
/// The ground of a land. `x` and `z` are the old place, for the waves; distances are taken from `nx` and `nz`, the place now.
fn land(q: Zone, nx: f32, nz: f32) -> f32 {
    let Zone { k: me, x, z, .. } = q; let mut h = swell(x, z);
    let near = |n: usize, out: f32, full: f32| { if n != me { return (99., 0.); } let d = far(nx, nz, REGIONS[n].at); (d, if d > out { 0. } else { smooth(out, full, d) }) };
    let (d, w) = near(CRAG, 20., 15.); if d < 23. { h = lerp(h, 0.9, smooth(23., 19.5, d)); }
    if d < 20. { h = lerp(h, 0.5, w) + crag(nx, nz, x, z).0; let c = REGIONS[CRAG].at; let (lip, foot) = cliff(atan2(nz - c.z, nx - c.x));
        // A cliff all round, and a level ledge on top of it, out of which the old mountain rises.
        if d < foot { let top = LEDGE + 0.16 * sin(x * 0.9 + 1.0) * sin(z * 0.8) + 0.1 * sin(x * 2.1 - z * 1.7); let k = clamp(0.5 + (h - top) / 1.2, 0., 1.); let up = lerp(top, h, k) + 0.6 * k * (1. - k); let t = (foot - d) / (foot - lip); h = lerp(h, up.max(h), if t > 1. { 1. } else { t * t * (3. - 2. * t) }); } }
    let (d, w) = near(WOOD, 20., 14.); if w > 0. { h += w * (0.55 * sin(x * 0.42 + 0.5) * sin(z * 0.38) + 0.3); h = lerp(h, 1.1, smooth(7.5, 4.5, d)); }
    let (d, w) = near(DUNES, 20., 14.); if w > 0. {
        // Long dunes with sharp crests, marching north.
        let s = abs(sin((z * 0.85 + x * 0.3 + 1.6 * sin(x * 0.16) + 0.8) * 0.33)); let dune = (1.0 - s) * (1.0 - s) * 2.7 * (0.75 + 0.25 * sin(x * 0.3)) + 0.25 * sin(x * 0.23 + z * 0.1);
        h = lerp(h, 0.45 + dune, w); h = lerp(h, 0.55 + 0.05 * sin(x * 1.1) * sin(z * 0.9), smooth(9., 5.5, d)); }
    if me == THISTLE { let (_, w) = near(THISTLE, 15., 9.); h = lerp(h, 0.8, w); h += 2.2 * gauss(nx, nz, go(THISTLE, -27., 0., 48.), 3.6); }
    let (_, w) = near(FEN, 18., 12.); h = lerp(h, 0.12 + 0.12 * sin(x * 0.9) * sin(z * 0.8), w);
    let (d, _) = near(SHARD, 1., 0.); if d < 18. { h = lerp(h, 1.1, smooth(18., 12., d)) + 0.5 * smooth(14., 11., d) * smooth(7.5, 10., d); h = lerp(h, -1.95 + 0.1 * sin(x * 1.4) * sin(z * 1.2), smooth(10.6, 5.2, d)); }
    h
}
/// Digs the new pools: each meets the water exactly at its shore.
fn water_bed(x: f32, z: f32, mut h: f32) -> f32 {
    for k in 2..POOLS.len() {
        let (c, r, ease, deep) = POOLS[k]; let (dx, dz) = (x - c.x, z - c.z); let d = dx * dx + dz * dz; if d > (r + 5.) * (r + 5.) { continue; }
        let mut out = sqrt(d) - shore(k, dx, dz); if k == MERE { out = out.max(isle(x, z)); }
        if out < 0. { h = h.min(WATER - deep * smooth(0., ease, -out)); } else if h > WATER { h = lerp(WATER + 0.42 * out, h, smooth(0., 4., out)); }
    }
    h
}

/// Fields around the village, on the old plan: middle, turn, half width, half length, crop.
const FIELDS: &[(f32, f32, f32, f32, f32, u32)] = &[(-44.5, 40.5, 0.35, 4.6, 5.6, BARLEY), (-37.0, 53.0, 0.35, 5.2, 3.6, BARLEY), (-24.5, 40.5, 0.35, 2.8, 4.6, BLOOM), (-41.0, 31.5, 0.35, 3.0, 3.4, BLOOM), (-30.0, 31.5, 0.35, 3.4, 2.4, BARLEY)];
/// The number a cell had on the old map, in the land `k` or, for 0, on the isle and in the open.
fn old_cell(i: usize, j: usize, k: usize) -> (i32, i32) { (i as i32 - PAD - (SHIFT[k].0 * 2.) as i32, j as i32 - PAD - (SHIFT[k].1 * 2.) as i32) }
/// What the ground of each country is made of, where it is not plain meadow.
fn open_kind(x: f32, z: f32, y: f32, slope: f32, n: f32) -> Option<u32> {
    let k = country(x, z); let w = share(k, x, z); if w < 0.35 + 0.1 * n { return None; } let (t, _) = along(k, x, z); let near = clamp((t - 30.) / (sqrt(REGIONS[k].at.x * REGIONS[k].at.x + REGIONS[k].at.z * REGIONS[k].at.z) - REGIONS[k].r - 30.), 0., 1.);
    let p = sin(x * 0.17 + 0.9 * sin(z * 0.11) + 1.0) * sin(z * 0.19 + 0.8 * sin(x * 0.09)) + 0.16 * n;
    match k { CRAG => if y > 2.6 && slope > 0.36 && p > 0.05 { Some(ROCK) } else if y > 1.7 || p > -0.1 { Some(HIGH) } else { None }, GLASS => (p > 0.12).then_some(BLOOM), WOOD => (p > lerp(0.45, -0.35, near)).then_some(MOSS), DUNES => (p > lerp(0.75, -0.75, near)).then_some(DUNE),
        THISTLE => if p > -0.25 { Some(HIGH) } else { (p < -0.55).then_some(BLOOM) }, FEN => if y < 0.42 && p > lerp(0.4, -0.3, near) { Some(MUD) } else { (p < -0.45).then_some(MOSS) }, _ => if barrow(x, z) > 0.45 + 0.08 * n { Some(GEMS) } else if y > 1.4 { Some(HIGH) } else { (p > 0.5).then_some(BLOOM) } }
}
struct Map { h: Vec<u32>, kind: Vec<u32>, ao: Vec<f32> }
impl Map {
    fn at(&self, i: usize, j: usize) -> f32 { LOW + self.h[j * N + i] as f32 * UNIT }
    /// Which kind of ground a cell has, apart from paths.
    fn pick(&self, i: usize, j: usize, x: f32, z: f32) -> u32 {
        let y = self.at(i, j); let r = sqrt(x * x + z * z); if r < OLD { return old_kind(x, z, old_height(x, z)); }
        let slope = { let q = |i: usize, j: usize| if self.h[j * N + i] == 0 { y } else { self.at(i, j) }; let (a, b) = (q(i + 1, j) - q(i - 1, j), q(i, j + 1) - q(i, j - 1)); sqrt(a * a + b * b) };
        let q = zone(x, z); let me = if q.w >= 1. { q.k } else { 0 }; let (ox, oz) = if me > 0 { (q.x, q.z) } else { (x, z) }; let (oi, oj) = old_cell(i, j, me);
        let n = 1.6 * sin(ox * 0.55 + 0.7) * sin(oz * 0.61 + 0.2) + 1.1 * hash((oi * 401 + oj * 7) as u32) - 0.55; let d = |k: usize| if k == me { far(x, z, REGIONS[k].at) + n } else { 99. };
        for k in 2..POOLS.len() { let (dx, dz) = (x - POOLS[k].0.x, z - POOLS[k].0.z); if dx * dx + dz * dz < 260. { let out = sqrt(dx * dx + dz * dz) - shore(k, dx, dz); if k == MERE { if out < 1.0 + 0.3 * n && y < 0.12 { return SAND; } } else if out < 0.6 { return MUD; } } }
        // Bare rock along the rim and round the Sky Well says: mind the edge.
        if r > 84. && r > edge(atan2(z, x)) - 1.1 - 0.4 * n || far(x, z, ISLET) < 7.9 + 0.3 * n || { let g = far(x, z, REGIONS[GLASS].at); g > GAP_IN - 0.9 - 0.35 * n && g < GAP_IN + MOAT + 1.0 + 0.35 * n } { return ROCK; }
        let q = far(x, z, REGIONS[CRAG].at); if q < 20. { let c = REGIONS[CRAG].at; let (lip, foot) = cliff(atan2(z - c.z, x - c.x)); if q > lip + 0.05 && q < foot + 0.35 { return ROCK; }
            // Up on the ledge it is cold: snow lies between the stones.
            if q <= lip + 0.05 && y < LEDGE + 0.5 && crag(x, z, ox, oz).1 > 1.0 { return if n > 0.75 && q > lip - 1.6 { ROCK } else { SNOW }; } }
        if q < 17.4 {
            if far(x, z, REGIONS[CRAG].at) < TOP + 0.7 { return SNOW; } if crag(x, z, ox, oz).1 < if y > 10. { 0.75 } else { 1.0 } { return PATH; }
            if y > 10.2 + 0.7 * n { return if slope > 2.1 { ROCK } else { SNOW }; }
            if slope > 1.15 || y > 7.5 + n { return ROCK; }
        }
        if d(WOOD) < 17. { return MOSS; } if d(DUNES) < 18. { return DUNE; } if d(FEN) < 15. { return MUD; }
        if d(SHARD) < 11.5 { return if slope > 0.95 && y < 0.9 { ROCK } else { GEMS }; }
        if me == THISTLE { if far(x, z, REGIONS[THISTLE].at) < 4.2 + 0.3 * n { return COBBLE; }
        for &(fx, fz, a, w, l, what) in FIELDS { let (dx, dz) = (ox - fx, oz - fz); let (s, c) = (sin(a), cos(a)); if abs(dx * c + dz * s) < w && abs(dz * c - dx * s) < l { return what; } } }
        if r > 31. && (me == 0 || far(x, z, REGIONS[me].at) > REGIONS[me].r + 3.5 && me != GLASS) { if let Some(k) = open_kind(x, z, y, slope, n) { return k; } }
        if y > 1.55 || sin(ox * 0.21 + 2.0) * sin(oz * 0.17) + 0.12 * n > 0.55 { HIGH } else if sin(ox * 0.13 - 1.0) * cos(oz * 0.15 + 0.6) + 0.1 * n > 0.62 { BLOOM } else { GRASS }
    }
    /// Marks the ground within `w` of a line as path, bending it a little so that nobody could have drawn it with a ruler.
    fn stroke(&mut self, a: V3, b: V3, w: f32) {
        for j in 1..N - 1 { for i in 1..N - 1 { let (x, z) = (spot(i), spot(j)); if x < a.x.min(b.x) - 2.4 || x > a.x.max(b.x) + 2.4 || z < a.z.min(b.z) - 2.4 || z > a.z.max(b.z) + 2.4 || x * x + z * z < 19.2 * 19.2 { continue; }
            let bent = |x: f32, z: f32| (0.7 * sin(z * 0.42), 0.7 * sin(x * 0.37 + 1.0)); let q = zone(x, z); let (p, o) = (bent(x, z), bent(q.x, q.z));
            if near_line(x + lerp(p.0, o.0, q.w), z + lerp(p.1, o.1, q.w), a, b, w) && !wet(x, z, 0.3) { self.kind[j * N + i] = PATH; } } }
    }
    /// Darkens the ground around something that stands on it.
    fn under(&mut self, c: V3, r: f32, k: f32, new: bool) {
        let cell = |v: f32| clamp(v / CELL + (N / 2) as f32, 0., (N - 1) as f32) as usize; let m = 3. * r + 0.5;
        for j in cell(c.z - m)..=cell(c.z + m) { for i in cell(c.x - m)..=cell(c.x + m) { let (x, z) = (spot(i), spot(j)); if new && x * x + z * z < OLD * OLD { continue; } self.ao[j * N + i] *= 1.0 - k * gauss(x, z, c, r); } }
    }
}
/// A slope in height steps, squeezed into six bits: exact when gentle, coarser when steep.
fn slope6(d: f32) -> u32 { let a = abs(d); let q = if a < 16. { a + 0.5 } else { 16. + (a - 16.) / 4. + 0.5 }.min(31.) as i32; ((if d < 0. { -q } else { q }) & 63) as u32 }

/// A tree, bush, boulder or scrub: place, size, what it is, and a number that decides how it looks.
struct Thing { x: f32, z: f32, s: f32, what: u32, look: u32 }

pub fn build(out: &Path) {
    let mut m = Map { h: vec![0; N * N], kind: vec![GRASS; N * N], ao: vec![1.0; N * N] };
    let inner = |i: usize, j: usize| i > 0 && j > 0 && i < N - 1 && j < N - 1;
    for j in 0..N { for i in 0..N { let (x, z) = (spot(i), spot(j)); if inner(i, j) && solid(x, z) { m.h[j * N + i] = clamp((height(x, z) - LOW) * (1.0 / UNIT) + 0.5, 1., 1023.) as u32; } } }
    for j in 1..N - 1 { for i in 1..N - 1 { if m.h[j * N + i] > 0 { m.kind[j * N + i] = m.pick(i, j, spot(i), spot(j)); } } }
    for p in PATHS { for k in 1..p.len() { m.stroke(v3(p[k - 1].0, 0., p[k - 1].1), v3(p[k].0, 0., p[k].1), 0.95); } }
    // The road round the old isle, open where the Sky Well is.
    let ring = |k: usize| { let a = (-9.0 + 317.0 * k as f32 / 48.0) * (PI / 180.); let r = 21.7 + 0.35 * sin(a * 5.0) - 1.1 * expn((a - 0.19) * (a - 0.19) * 9.0);  // It keeps clear of the gap.
        v3(r * cos(a), 0., r * sin(a)) };
    for k in 0..48 { m.stroke(ring(k), ring(k + 1), 0.8); }
    // Contact shade under anything that stands on the ground.
    for t in TREES { m.under(v3(t.0, 0., t.1), 1.3 * t.2, 0.5, false); } for s in STONES { m.under(s, 0.8, 0.45, false); } for h in HOMES { m.under(h, 2.5, 0.5, false); } for b in BUSHES { m.under(b, 1.0, 0.45, false); } for k in 0..PILLARS { m.under(pillar(k), 0.8, 0.45, false); }
    for c in SIGHTS { m.under(c, 0.9, 0.4, false); }
    m.under(TOWER, 1.9, 0.5, false); m.under(NEST, 1.6, 0.5, false); m.under(v3(-14.4, 0., 8.4), 5.5, 0.30, false);
    for &(x, z, r, k) in SHADE { m.under(v3(x, 0., z), r, k, true); } m.under(REGIONS[WOOD].at, 13.0, 0.22, true);
    for j in 0..N { for i in 0..N { let (x, z) = (spot(i), spot(j)); let c = REGIONS[CRAG].at; let q = far(x, z, c); if q < 17. || q > 20.4 { continue; } let (_, foot) = cliff(atan2(z - c.z, x - c.x)); m.ao[j * N + i] *= 1.0 - 0.3 * smooth(foot + 1.1, foot - 0.2, q) * smooth(foot - 1.1, foot - 0.5, q); } }
    // Trees and bushes: a loose grid over the land, thinned out by what sort of place it is.
    let mut things: Vec<Thing> = TREES.iter().enumerate().map(|(n, t)| Thing { x: t.0, z: t.1, s: t.2, what: 0, look: n as u32 }).collect();
    const STEP: f32 = 2.2; const ROW: u32 = 65; const ALL: u32 = 114;
    // On the isle and in every land the old grid, moved with it; in the open country one of its own.
    let mut spots: Vec<(u32, usize, f32, f32, f32, f32)> = vec![];
    for k in 0..REGIONS.len() { for n in 0..ROW * ROW { let h = |k: u32| hash(n * 8 + k + 9000); let (ox, oz) = ((n % ROW) as f32 * STEP - 71.5 + 1.7 * h(0), (n / ROW) as f32 * STEP - 71.5 + 1.7 * h(1)); let (x, z) = (ox + SHIFT[k].0, oz + SHIFT[k].1);
        if if k == 0 { x * x + z * z < 29. * 29. } else { let q = zone(x, z); q.k == k && q.w >= 1. } { spots.push((n * 8 + 9000, k, x, z, ox, oz)); } } }
    for n in 0..ALL * ALL { let s = n * 8 + 90_000; let (x, z) = ((n % ALL) as f32 * STEP - 125. + 1.7 * hash(s), (n / ALL) as f32 * STEP - 125. + 1.7 * hash(s + 1)); if !known(x, z) { spots.push((s, 8, x, z, x, z)); } }
    for (seed, land, x, z, ox, oz) in spots {
        let h = |k: u32| hash(seed + k); let r = sqrt(x * x + z * z); if r < 23.4 || r > 84. && r > edge(atan2(z, x)) - 2.2 || far(x, z, ISLET) < 9.0 || { let g = far(x, z, REGIONS[GLASS].at); g > GAP_IN - 1.7 && g < GAP_IN + MOAT + 1.9 } || { let g = far(x, z, REGIONS[CRAG].at); g > 15.8 && g < 20.6 } || KEEP.iter().any(|k| far(x, z, v3(k.0, 0., k.1)) < k.2) || wet(x, z, 0.9) || SIGHTS.iter().any(|c| far(x, z, *c) < 3.0) || BUSHES[7..].iter().any(|c| far(x, z, *c) < 2.4) || far(x, z, v3(SIGHTS[10].x + 4.2, 0., SIGHTS[10].z + 1.6)) < 2. { continue; }
        // The canyon wall and the ring of crystals (see `rings.rs`) stand here, 1.2 metres outside those lands.
        if [DUNES, SHARD].iter().any(|k| abs(far(x, z, REGIONS[*k].at) - REGIONS[*k].r - 1.2) < 1.3) { continue; }
        let wood = isle(x, z) > 0.8;
        let (i, j) = ((x / CELL + (N / 2) as f32 + 0.5) as usize, (z / CELL + (N / 2) as f32 + 0.5) as usize);
        if [(-2, -2), (2, -2), (-2, 2), (2, 2), (0, 0)].iter().any(|q| m.kind[((j as i32 + q.1) as usize) * N + (i as i32 + q.0) as usize] == PATH) { continue; }
        let kd = m.kind[j * N + i]; let y = m.at(i, j); let steep = abs(m.at(i + 1, j) - m.at(i - 1, j)).max(abs(m.at(i, j + 1) - m.at(i, j - 1)));
        // The chance of a tree, its size, and the chance of something small instead: 1 a bush, 2 a boulder, 3 dry scrub.
        let (tree, size, small, what) = match kd { MOSS => (0.62, 1.5, 0.35, 1), DUNE => (0., 0., 0.10, 3), MUD => (0.09, 0.85, 0.20, 1), ROCK | SNOW => (0., 0., 0.13, 2), GEMS => (0., 0., 0.10, 2), BARLEY | COBBLE => (0., 0., 0., 0), BLOOM => (0.03, 1.0, 0.14, 1), SAND => (if wood { 0.4 } else { 0. }, 1.0, 0., 1),
            _ => (if wood { 0.8 } else if y > 6. || steep > 1.1 { 0. } else { 0.05 + 0.24 * smooth(0.1, 0.7, sin(ox * 0.17 + 0.4) * sin(oz * 0.15 + 1.1)) }, 1.15, 0.16, if h(5) > 0.88 { 2 } else { 1 }) };
        // The open country: belts of trees in Fernfold, hardly any on the heath, and none that would hide the road ahead.
        let (tree, small) = if land < 8 { (tree, small) } else { let c = country(x, z); let w = share(c, x, z); let grove = smooth(0.05, 0.55, sin(x * 0.13 + 2.) * sin(z * 0.12 + 0.3)); match c { WOOD => (tree * 0.5 + 0.42 * w * grove, small * 0.6), CRAG => (tree * lerp(0.8, 0.12, w), small * 0.7), DUNES => (tree * lerp(0.8, 0.35, w), small * 0.8), GLASS => (tree * lerp(0.8, 0.4, w), small * 0.5), _ => (tree * 0.7, small * 0.6) } };
        let look = 22 + (h(7) * 41.99) as u32;
        if h(2) < tree { let s = size * (0.8 + 0.45 * h(3)); m.under(v3(x, 0., z), 1.3 * s, 0.5, true); things.push(Thing { x, z, s, what: 0, look }); }
        else if h(4) < small { let s = 0.7 + 0.6 * h(6); m.under(v3(x, 0., z), 0.95 * s, 0.4, true); things.push(Thing { x, z, s, what, look }); }
    }
    // Pack the cells. Just past the edge, a cell still carries the looks of its neighbour on land, because the painter blends it in.
    let mut words = vec![0u32; N * N]; let mut tilt = vec![(0f32, 0f32); N * N];
    for j in 1..N - 1 { for i in 1..N - 1 { let k = j * N + i; if m.h[k] == 0 { continue; } let h = |k: usize| m.h[k] as f32;
        if m.h[k - 1] > 0 && m.h[k + 1] > 0 && m.h[k - N] > 0 && m.h[k + N] > 0 { tilt[k] = (h(k - 1) - h(k + 1), h(k - N) - h(k + N)); }
        let q = zone(spot(i), spot(j)); let (oi, oj) = old_cell(i, j, if q.w >= 1. { q.k } else { 0 }); let (a, b) = (oi - 96, oj - 96); let v = (hash(if (0..96).contains(&a) && (0..96).contains(&b) { (a * 128 + b) as u32 } else { (oi * 512 + oj + 40_000) as u32 }) * 7.99) as u32;
        words[k] = m.h[k] | m.kind[k] << 10 | v << 14 | (clamp((m.ao[k] - 0.3) * 11.4, 0., 7.) as u32) << 17 | slope6(tilt[k].0) << 20 | slope6(tilt[k].1) << 26; } }
    // The Playdate's painter does water too: cells under it, and those round the shore, get a kind of their own there.
    let mono = std::env::var("CARGO_FEATURE_MONO").is_ok(); if mono { for j in 0..N { for i in 0..N { let w = &mut words[j * N + i]; if *w & 1023 != 0 && LOW + (*w & 1023) as f32 * UNIT < WATER + 0.25 && wet(spot(i), spot(j), 0.8) { *w = *w & !(15 << 10) | 13 << 10; } } } }
    for _ in 0..2 { let was = words.clone(); for j in 1..N - 1 { for i in 1..N - 1 { let k = j * N + i; if was[k] == 0 { for q in [k + 1, k - 1, k + N, k - N, k + N + 1, k - N - 1, k + N - 1, k - N + 1] { if was[q] != 0 { words[k] = was[q] & !1023; break; } } } } } }
    // The Playdate has room for one plain table. In flash, only the blocks of 8 m that hold land are kept, one after another, with a list of where each one is (0: open sky).
    if !mono { let (mut bin, mut list) = (vec![], vec![0u16; B * B]); for q in 0..B { for p in 0..B { let at = |i: usize, j: usize| words[(q * 16 + j) * N + p * 16 + i]; if (0..256).all(|n| at(n & 15, n >> 4) == 0) { continue; }
            list[q * B + p] = (bin.len() / 1024 + 1) as u16; for j in 0..8 { for i in 0..4 { for b in 0..2 { for a in 0..4 { bin.extend(at(i * 4 + a, j * 2 + b).to_le_bytes()); } } } } } }
        fs::write(out.join("cells.bin"), bin).unwrap(); fs::write(out.join("list.bin"), list.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
    let row = N / 4 + 1; let mut bin = vec![0u8; if mono { row * N * 16 } else { 0 }]; if mono { for j in 0..N { for i in 0..N { let k = ((j >> 1) * row + (i >> 2)) * 8 + (j & 1) * 4 + (i & 3); bin[k * 4..k * 4 + 4].copy_from_slice(&words[j * N + i].to_le_bytes()); } }
    fs::write(out.join("cells.bin"), bin).unwrap(); fs::write(out.join("list.bin"), [0u8; 0]).unwrap(); }
    fs::write(out.join("coast.bin"), coasts().iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();

    // The coarse map: heights fitted so that straight lines between them come as close to the real ground as they can.
    let mut land = vec![false; F * F]; let mut c = vec![0f32; F * F];
    for q in 0..F { for p in 0..F { let (mut on, mut all) = (0., 0.); for b in -3i32..4 { for a in -3i32..4 { let (i, j) = (p as i32 * 4 + a, q as i32 * 4 + b); let w = ((4 - a.abs()) * (4 - b.abs())) as f32; all += w; if i >= 0 && j >= 0 && i < N as i32 && j < N as i32 && m.h[j as usize * N + i as usize] > 0 { on += w; c[q * F + p] += w * m.at(i as usize, j as usize); } } } land[q * F + p] = on > all * 0.5 && p > 0 && q > 0; c[q * F + p] /= f32::max(on, 1.); } }
    for _ in 0..40 { let (mut sum, mut all) = (vec![0f32; F * F], vec![1e-3f32; F * F]);
        for j in 0..N - 4 { for i in 0..N - 4 { if m.h[j * N + i] == 0 { continue; } let (p, q, u, v) = (i / 4, j / 4, (i & 3) as f32 / 4., (j & 3) as f32 / 4.); let w = [((p, q), (1. - u) * (1. - v)), ((p + 1, q), u * (1. - v)), ((p, q + 1), (1. - u) * v), ((p + 1, q + 1), u * v)];
            if w.iter().any(|w| !land[w.0.1 * F + w.0.0]) { continue; } let e = m.at(i, j) - w.iter().map(|w| c[w.0.1 * F + w.0.0] * w.1).sum::<f32>(); for w in w { sum[w.0.1 * F + w.0.0] += e * w.1; all[w.0.1 * F + w.0.0] += w.1; } } }
        for k in 0..F * F { c[k] += sum[k] / all[k]; } }
    let mut bin = vec![0u8; F * F]; let mut looks = vec![0u32; F * F]; let row = F + mono as usize;
    for q in 0..F { for p in 0..F {
        if land[q * F + p] { bin[q * F + p] = clamp((c[q * F + p] - LOW) / (UNIT * 2.5) + 0.5, 1., 255.) as u8; }
        let (mut share, mut tone, mut lean, mut all) = ([0f32; KINDS + 1], 0f32, (0f32, 0f32), 0f32);
        for b in -3i32..4 { for a in -3i32..4 { let (i, j) = (p as i32 * 4 + a, q as i32 * 4 + b); if i < 0 || j < 0 || i >= N as i32 || j >= N as i32 { continue; } let k = j as usize * N + i as usize; if words[k] == 0 { continue; } let w = ((4 - a.abs()) * (4 - b.abs())) as f32; let v = words[k];
            all += w; share[(v >> 10 & 15) as usize] += w; tone += w * (0.88 + 0.034 * (v >> 14 & 7) as f32) * (0.3 + 0.1 * (v >> 17 & 7) as f32); lean.0 += w * tilt[k].0; lean.1 += w * tilt[k].1; } }
        if all == 0. { continue; } let mut order: Vec<usize> = (0..KINDS + 1).collect(); order.sort_by(|a, b| share[*b].total_cmp(&share[*a])); let (a, b) = (order[0], order[1]);
        looks[q * F + p] = a as u32 | (b as u32) << 4 | ((share[b] / (share[a] + share[b]) * 30.) as u32).min(15) << 8 | (clamp(tone / all * 200., 1., 255.) as u32) << 12 | slope6(lean.0 / all) << 20 | slope6(lean.1 / all) << 26;
    } }
    // Past the coarse edge too, colours carry on for one more cell.
    let was = looks.clone(); for q in 1..F - 1 { for p in 1..F - 1 { let k = q * F + p; if was[k] == 0 { for n in [k + 1, k - 1, k + F, k - F] { if was[n] != 0 { looks[k] = was[n]; break; } } } } }
    // A row of the Playdate's has one square to spare, as with the cells: see `land::FR`.
    let mut all = vec![0u8; row * F]; for q in 0..F { all[q * row..q * row + F].copy_from_slice(&bin[q * F..q * F + F]); } for q in 0..F { for p in 0..row { all.extend(if p < F { looks[q * F + p] } else { 0 }.to_le_bytes()); } } fs::write(out.join("far.bin"), all).unwrap();
    // The whale's round: how far out it flies, in half metres, and how high the cloud puffs hang, in tenths, in 64 directions. High above whatever lies below.
    let ring: Vec<(f32, f32)> = (0..64).map(|k| { let a = k as f32 * TAU / 64.; let r = (-2..=2).map(|d| edge(a + d as f32 * 0.05)).sum::<f32>() / 5. - 30.; let mut top = 0f32; for j in -8i32..=8 { for i in -8i32..=8 { let (x, z) = (r * cos(a) + i as f32, r * sin(a) + j as f32); let k = ((z / CELL) as i32 + N as i32 / 2) as usize * N + ((x / CELL) as i32 + N as i32 / 2) as usize; if m.h[k] > 0 { top = top.max(LOW + m.h[k] as f32 * UNIT); } } } (r, (top + 6.).max(9.)) }).collect();
    let wide: Vec<f32> = (0..64).map(|k| (63..66).map(|d| ring[(k + d) % 64].1).fold(0f32, f32::max)).collect();
    fs::write(out.join("whale.bin"), (0..64).flat_map(|k| [(ring[k].0 * 2.) as u8, ((63..66).map(|d| wide[(k + d) % 64]).sum::<f32>() / 3. * 10.) as u8]).collect::<Vec<u8>>()).unwrap();

    // Every 8 m: how high the land gets nearby, and how much a straight line of 4 m would miss of it.
    let mut bin = vec![0u8; B * B * 2];
    for q in 0..B { for p in 0..B { let (mut top, mut rough) = (0u32, 0f32); let span = |k: usize| (k * 16).saturating_sub(11)..((k + 1) * 16 + 11).min(N);
        for j in span(q) { for i in span(p) { let k = j * N + i; if m.h[k] == 0 { continue; } top = top.max(m.h[k]); if i < 4 || j < 4 || i >= N - 4 || j >= N - 4 { continue; }
            for d in [4, 4 * N, 4 * N + 4, 4 * N - 4] { let (a, b) = (m.h[k - d], m.h[k + d]); if a > 0 && b > 0 { rough = rough.max((m.h[k] as f32 - (a + b) as f32 * 0.5) * UNIT); } } } }
        let c = v3(spot(q * 0 + p * 16 + 8), 0., spot(q * 16 + 8)); if far(c.x, c.z, ISLET) < 12. { rough = rough.max(0.6); } if abs(far(c.x, c.z, REGIONS[GLASS].at) - GAP_IN - MOAT * 0.5) < MOAT * 0.5 + 5. { rough = rough.max(0.6); }
        bin[(q * B + p) * 2] = ((top as f32 / 2.5).ceil() as u32 + (top > 0) as u32).min(255) as u8; bin[(q * B + p) * 2 + 1] = clamp(rough * 50., 0., 255.) as u8; } }
    fs::write(out.join("blocks.bin"), bin).unwrap();

    // What grows, sorted by block. Eight bytes each: place in centimetres, height in height steps, size in fiftieths, kind and look.
    let block = |t: &Thing| ((t.z + MIDDLE) / 8.) as usize * B + ((t.x + MIDDLE) / 8.) as usize; things.sort_by_key(block);
    let (mut bin, mut start) = (vec![], vec![0u16; B * B + 1]); let ground = |x: f32, z: f32| { let (u, v) = (x * 2. + 2. * MIDDLE, z * 2. + 2. * MIDDLE); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let h = |i: usize, j: usize| m.h[j * N + i] as f32; (h(i, j) * (1. - a) + h(i + 1, j) * a) * (1. - b) + (h(i, j + 1) * (1. - a) + h(i + 1, j + 1) * a) * b };
    for t in &things { start[block(t) + 1] += 1; bin.extend(((t.x * 100.).round() as i16).to_le_bytes()); bin.extend(((t.z * 100.).round() as i16).to_le_bytes()); bin.extend(((ground(t.x, t.z) * 64.) as u16).to_le_bytes()); bin.push((t.s * 50.).round() as u8); bin.push((t.what | t.look << 2) as u8); }
    for k in 0..B * B { start[k + 1] += start[k]; } let many = things.len();
    fs::write(out.join("things.bin"), bin).unwrap(); fs::write(out.join("start.bin"), start.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    // The edges, a little way in so that the ground hides their top.
    let mut bin: Vec<u8> = vec![]; let put = |bin: &mut Vec<u8>, x: f32, z: f32| for v in [x, height(x, z), z] { bin.extend(v.to_le_bytes()); };
    // Where the gap round Glassmere has bitten the edge away, or runs into the well, there is no wall. A point just past such a place
    // is moved to the lip, so that the walls meet. Points without a wall are marked by a height far below.
    let mut wall = |many: usize, at: &dyn Fn(f32) -> (f32, f32), there: &dyn Fn(f32, f32) -> bool| for k in 0..many { let f = |k: f32| at(k * TAU / many as f32); let k = k as f32; let (mut x, mut z) = f(k); let mut on = there(x, z);
        if !on { for s in [-1.0f32, 1.0] { let (qx, qz) = f(k + s); if there(qx, qz) { let (mut a, mut b) = (0f32, 1f32); for _ in 0..12 { let m = (a + b) * 0.5; let (px, pz) = f(k + s * m); if there(px, pz) { b = m } else { a = m } } (x, z) = f(k + s * b); on = true; break; } } }
        put(&mut bin, x, z); if !on { let n = bin.len(); bin[n - 8..n - 4].copy_from_slice(&(-99f32).to_le_bytes()); } };
    wall(RIMS, &|a| { let r = edge(a) - 0.25; (r * cos(a), r * sin(a)) }, &|x, z| !chasm(x, z) && far(x, z, REGIONS[GLASS].at) > GAP_IN);
    wall(WELLS, &|a| { let r = well_wall(a) + 0.3; (ISLET.x + r * cos(a), ISLET.z + r * sin(a)) }, &|x, z| !chasm(x, z));
    let g = REGIONS[GLASS].at; let on = |x: f32, z: f32| base(x, z);
    wall(GAPS, &|a| { let mut r = lips(a).0 - 0.25; while !base(g.x + r * cos(a), g.z + r * sin(a)) { r -= 0.1; } (g.x + r * cos(a), g.z + r * sin(a)) }, &on);
    wall(GAPS, &|a| { let r = lips(a).1 + 0.25; (g.x + r * cos(a), g.z + r * sin(a)) }, &on);
    fs::write(out.join("rim.bin"), bin).unwrap();
    fs::write(out.join("sizes.rs"), format!("pub const THINGS: usize = {many}; pub const RIMS: usize = {RIMS}; pub const WELLS: usize = {WELLS}; pub const GAPS: usize = {GAPS}; /** The coast comes no nearer to the middle than this. */ pub const COAST_MIN: f32 = {:?};", *coasts().iter().min().unwrap() as f32 / 100.)).unwrap();
}
