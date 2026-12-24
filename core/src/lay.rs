//! The plan of the whole land: heights, ground, paths, water, and what grows by chance. `build.rs` works all of it out once and
//! stores the result in flash (see `land.rs`); the game itself only uses the constants and the questions about water.
//! Everything nearer the middle than `OLD` is exactly as it was when the old isle was all there was.
use crate::math::*;

// ---- the old isle ----
pub const WATER: f32 = -0.32;
pub const POND: V3 = v3(5.8, 0., 2.4);
pub const LAKE: V3 = v3(-11.0, 0., -12.4);
pub const TOWER: V3 = v3(-4.2, 0., -6.2);
pub const NEST: V3 = v3(-6.6, 0., 3.6);
/// The old stone ring, and the windy hill where the giant kite is tied.
pub const RING: V3 = v3(10.6, 0., 12.6);
pub const HILL: V3 = v3(14.6, 0., -6.4);
/// The islet hangs in the middle of the Sky Well.
pub const ISLET: V3 = v3(23.8, 1.6, -13.4);
pub const ISLET_R: f32 = 2.5;
pub const STONES: [V3; 5] = [v3(8.9, 0., 5.6), v3(0.8, 0., 9.4), v3(-15.2, 0., 8.8), v3(10.6, 0., 12.6), v3(24.4, 0., -14.1)];
pub const BUSHES: [V3; 14] = [v3(2.2, 0., 4.8), v3(-3.6, 0., 7.8), v3(8.6, 0., -2.8), v3(-9.6, 0., -3.6), v3(6.0, 0., 15.4), v3(3.4, 0., -14.6), v3(-18.4, 0., -3.0),
    // One in each country, beside its signpost.
    beside(CRAG, 0.14, 5.6), beside(GLASS, 0.14, -5.6), beside(WOOD, 0.14, 5.6), beside(DUNES, 0.14, -5.6), beside(THISTLE, 0.14, 5.6), beside(FEN, 0.14, -5.6), beside(SHARD, 0.14, 5.6)];
pub const HOMES: [V3; 3] = [v3(-9.2, 0., -0.5), v3(1.5, 0., -7.7), v3(0., 0., 0.)];
pub const TREES: [(f32, f32, f32); 22] = [(-1.8, 5.4, 1.0), (5.0, 7.6, 1.2), (-6.2, 8.6, 1.1), (11.4, 0.6, 0.9), (4.2, -5.4, 1.3), (7.4, -9.2, 1.0), (1.2, -10.4, 1.1), (-11.6, 2.6, 0.9), (-15.8, -6.6, 1.2), (3.0, -1.6, 0.8),
    // The grove.
    (-12.6, 6.4, 1.3), (-16.4, 6.0, 1.5), (-12.8, 10.6, 1.4), (-17.8, 8.4, 1.2), (-15.0, 12.4, 1.5), (-10.4, 13.4, 1.1), (-19.2, 4.2, 1.0),
    (0.6, 17.4, 1.2), (16.6, 6.2, 1.1), (18.0, 1.4, 1.3), (-3.6, -18.0, 1.3), (9.4, -16.0, 1.2)];
pub const PILLARS: usize = 7;
pub fn pillar(k: usize) -> V3 { let a = k as f32 * TAU / PILLARS as f32 + 0.35; v3(RING.x + 4.0 * cos(a), 0., RING.z + 4.0 * sin(a)) }

// ---- the regions ----
/// Cells of half a metre along one side of the whole land, and metres from the middle to that side. Everything else that depends on the size of the land is worked out from these.
pub const SIDE: usize = 512; pub const MIDDLE: f32 = SIDE as f32 * 0.25;
/// Blocks of 8 m along one side.
pub const BLOCKS: usize = SIDE / 16;
/// How far each land has moved from its place on the old plan, by region number. Whole blocks of 8 m, so that its cells can be compared one by one. To bring a land nearer or farther, change its row here: everything in it comes along.
pub const SHIFT: [(f32, f32); 8] = [(0., 0.), (0., 48.), (40., 0.), (-40., 0.), (0., -48.), (-16., 16.), (-32., -32.), (32., -32.)];
/// From the old plan, on which every place in the lands is written down, to where it lies now.
pub const fn go(k: usize, x: f32, y: f32, z: f32) -> V3 { v3(x + SHIFT[k].0, y, z + SHIFT[k].1) }
/// Where a place on the old plan lies now, if it is on the home isle or in one of the lands; None for the meadows between them, which are new country.
/// Old saves are read with this, and the tests that name places.
pub fn now(x: f32, z: f32) -> Option<(f32, f32)> {
    if x * x + z * z < 29. * 29. { return Some((x, z)); }
    (1..REGIONS.len()).find(|k| { let (a, s) = (REGIONS[*k].at, SHIFT[*k]); let (dx, dz) = (x - a.x + s.0, z - a.z + s.1); let r = REGIONS[*k].r + 1.5; dx * dx + dz * dz < r * r }).map(|k| to(k, x, z))
}
const fn to(k: usize, x: f32, z: f32) -> (f32, f32) { (x + SHIFT[k].0, z + SHIFT[k].1) }
const fn round(k: usize, x: f32, z: f32, r: f32) -> (f32, f32, f32) { (x + SHIFT[k].0, z + SHIFT[k].1, r) }
/// Name, centre, radius, and the colour of its name.
pub struct Region { pub name: &'static str, pub at: V3, pub r: f32, pub ink: u32 }
const fn region(name: &'static str, k: usize, x: f32, z: f32, r: f32, ink: u32) -> Region { Region { name, at: go(k, x, 0., z), r, ink } }
pub const CRAG: usize = 1; pub const GLASS: usize = 2; pub const WOOD: usize = 3; pub const DUNES: usize = 4; pub const THISTLE: usize = 5; pub const FEN: usize = 6; pub const SHARD: usize = 7;
/// Number 0 is the old isle, in the middle of it all.
pub const REGIONS: [Region; 8] = [
    region("Homelea", 0, 0., 0., 20.5, 0xffe9b0), region("Highcrag", CRAG, 8., 48., 17., 0xdfe9f8), region("Glassmere", GLASS, 48., 8., 17., 0xa8dcf4), region("Deepwood", WOOD, -48., 4., 17., 0xa6dc98),
    region("Amber Dunes", DUNES, 8., -48., 17., 0xffd58a), region("Thistledown", THISTLE, -34., 42., 15., 0xe8c0f0), region("Croak Fen", FEN, -38., -36., 15., 0xb4e0c0), region("Shard Hollow", SHARD, 42., -36., 14., 0xc8c0ff),
];
/// Which region a point is in: the one it is deepest inside, or None on the meadows between.
pub fn region_at(x: f32, z: f32) -> Option<usize> {
    let mut best = (1.0f32, None);
    for (k, r) in REGIONS.iter().enumerate() { let (dx, dz) = (x - r.at.x, z - r.at.z); let d = (dx * dx + dz * dz) * recip(r.r * r.r); if d < best.0 { best = (d, Some(k)); } }
    best.1
}
/// Two ways in lie in the ground itself. Round Glassmere runs a gap down to the clouds: from this far out, and this wide.
pub const GAP_IN: f32 = 18.2; pub const MOAT: f32 = 8.;
/// Distances from the middle of Glassmere to the two lips of the gap, in direction `a`. The gap is never narrower than `MOAT`.
pub fn lips(a: f32) -> (f32, f32) { (GAP_IN - 0.2 + 0.2 * sin(a * 7.0 + 0.4), GAP_IN + MOAT + 0.25 + 0.25 * sin(a * 9.0 + 0.6)) }
/// Is this point in the gap?
pub fn chasm(x: f32, z: f32) -> bool { let c = REGIONS[GLASS].at; let (dx, dz) = (x - c.x, z - c.z); let d = dx * dx + dz * dz; d > 17.7 * 17.7 && d < 26.8 * 26.8 && { let (a, b) = lips(atan2(dz, dx)); d > a * a && d < b * b } }
/// The drawbridge over it: where it meets the inner lip, the way it points from there, and half its width.
pub const BRIDGE: V3 = go(GLASS, 29.9, 0., 5.4); pub const OUT: V3 = v3(-0.9898, 0., -0.1423); pub const WIDE_B: f32 = 1.5;
/// Round Highcrag stands a cliff: the height of its top, and the distances from the middle of its lip and of its foot in direction `a`.
pub const LEDGE: f32 = 4.35;
pub fn cliff(a: f32) -> (f32, f32) { let r = 17.55 + 0.3 * sin(a * 5.0 + 1.0) + 0.22 * sin(a * 13.0) + 0.1 * sin(a * 23.0 + 2.0); (r, r + 1.25) }
/// Round spots where nothing grows by chance, so that built things have room: x, z, radius. Add your own here.
pub const KEEP: &[(f32, f32, f32)] = &[
    round(GLASS, 22.5, 4.4, 4.0), round(GLASS, 30.6, 5.6, 3.6),   // The two ends of the bridge over the gap.
    round(CRAG, 8., 48., 3.5),                    // Highcrag: the summit is a level round of radius 1.7.
    round(WOOD, -48., 4., 7.0),                    // Deepwood: a glade for the giant hollow tree.
    round(DUNES, 6.6, -27.5, 4.5),                   // The canyon gate can be seen from the path.
    round(DUNES, 8., -48., 8.0),                   // Amber Dunes: level sand for the ring of ruins.
    round(THISTLE, -34., 42., 9.5), round(THISTLE, -27., 48., 4.0),   // Thistledown: the village green, and a knoll for the windmill.
    round(SHARD, 42., -36., 7.5),                  // Shard Hollow: the floor of the dell.
    round(DUNES, 6.0, -26.6, 4.6), round(SHARD, 26.2, -30.4, 3.6), // The rockfall and the crystal gate: nothing in front of them that would hide them.
];

// ---- water ----
/// Open water: centre, radius of the surface, then for the old two the size of the hollow that holds them, and for the others how far
/// from the shore the bed reaches its depth, and that depth. Every pool lies at the height `WATER`.
pub const POOLS: [(V3, f32, f32, f32); 10] = [(POND, 2.9, 2.5, 1.65), (LAKE, 4.5, 3.9, 2.0), (go(GLASS, 48., 0., 8.), 13.0, 4.5, 1.9),
    (go(FEN, -38., 0., -36.), 4.2, 2.0, 0.62), (go(FEN, -45.4, 0., -32.6), 2.8, 1.5, 0.45), (go(FEN, -44., 0., -41.), 3.3, 1.6, 0.5), (go(FEN, -35.5, 0., -44.), 2.7, 1.4, 0.42),
    (go(FEN, -30.2, 0., -37.6), 2.6, 1.4, 0.45), (go(FEN, -34.2, 0., -28.8), 2.9, 1.5, 0.5), (go(FEN, -41.6, 0., -27.6), 2.4, 1.3, 0.4)];
pub const MERE: usize = 2;
/// The wooded island in Glassmere, a little south-east of the middle, so that the middle itself can be swum to.
pub const ISLE: V3 = go(GLASS, 50.4, 0., 5.4); pub const ISLE_R: f32 = 4.2;
/// Radius of a pool's surface in direction `dx, dz`. The two old ones are round.
pub fn shore(k: usize, dx: f32, dz: f32) -> f32 { let r = POOLS[k].1; if k < 2 { r } else { let a = atan2(dz, dx); r * (0.93 + 0.045 * sin(a * 3.0 + r) + 0.02 * sin(a * 7.0 + r * 2.)) } }
/// How far inside the shore of the island a point is; negative out on the water.
pub fn isle(x: f32, z: f32) -> f32 { let (dx, dz) = (x - ISLE.x, z - ISLE.z); let d = dx * dx + dz * dz; if d > 49. { return -9.; } ISLE_R + 0.35 * sin(atan2(dz, dx) * 3.0) - sqrt(d) }
/// True within `edge` of open water.
pub fn wet(x: f32, z: f32, edge: f32) -> bool {
    let near = |k: usize, r: f32| { let c = POOLS[k].0; let (dx, dz) = (x - c.x, z - c.z); let d = dx * dx + dz * dz; if r > 0. && d < r * r { Some((dx, dz, d)) } else { None } };
    // Hardly anywhere is near more than one or two of them, so most are ruled out at once.
    if x * x + z * z < 625. { return near(0, 2.83 + edge).is_some() || near(1, 4.43 + edge).is_some(); }
    let hit = |k: usize| near(k, POOLS[k].1 - 0.07 + edge).is_some_and(|(dx, dz, d)| { let r = shore(k, dx, dz) - 0.07 + edge; r > 0. && d < r * r });
    // The mere lies by itself; the fen's pools lie together, all of them within 15 m of this place.
    if near(MERE, 20.).is_some() { return hit(MERE) && isle(x, z) < edge; }
    const FENS: V3 = go(FEN, -38.6, 0., -36.); let (dx, dz) = (x - FENS.x, z - FENS.z); dx * dx + dz * dz < 15. * 15. && (MERE + 1..POOLS.len()).any(hit)
}

/// Kinds of ground. The first four are the old isle's. The ground's flash words leave room for three more.
pub const GRASS: u32 = 0; pub const HIGH: u32 = 1; pub const SAND: u32 = 2; pub const PATH: u32 = 3; pub const SNOW: u32 = 4; pub const ROCK: u32 = 5; pub const DUNE: u32 = 6;
pub const MOSS: u32 = 7; pub const BARLEY: u32 = 8; pub const MUD: u32 = 9; pub const GEMS: u32 = 10; pub const BLOOM: u32 = 11; pub const COBBLE: u32 = 12; pub const KINDS: usize = 13;
/// A winding road from `a` to `b` in `N` points: the first and the second third of the way swing aside by these shares of its length (to the right, seen on the map, if positive).
const fn bend<const N: usize>(a: (f32, f32), b: (f32, f32), one: f32, two: f32) -> [(f32, f32); N] {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1); let p = (a.0 + dx / 3. - dz * one, a.1 + dz / 3. + dx * one); let q = (a.0 + dx * 2. / 3. - dz * two, a.1 + dz * 2. / 3. + dx * two);
    let mut out = [a; N]; let mut n = 1; while n < N { let t = n as f32 / (N - 1) as f32; let u = 1. - t; let (w0, w1, w2, w3) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t); out[n] = (a.0 * w0 + p.0 * w1 + q.0 * w2 + b.0 * w3, a.1 * w0 + p.1 * w1 + q.1 * w2 + b.1 * w3); n += 1; } out
}
// Through the open country. Both ends lie on roads that were there before, which cross the rims where they always did.
const TO_CRAG: [(f32, f32); 8] = bend((8.6, 25.4), to(CRAG, 8.6, 25.4), 0.20, -0.16);
const TO_GLASS: [(f32, f32); 7] = bend((22.2, 4.3), to(GLASS, 22.2, 4.3), 0.14, -0.10);
const TO_WOOD: [(f32, f32); 7] = bend((-21.6, 1.5), to(WOOD, -28., 0.), -0.18, 0.14);
const TO_DUNES: [(f32, f32); 8] = bend((3.4, -21.4), to(DUNES, 5., -28.), -0.17, 0.17);
const TO_THISTLE: [(f32, f32); 6] = bend((-12.3, 17.9), to(THISTLE, -20.5, 28.), 0.15, -0.10);
const TO_FEN: [(f32, f32); 9] = bend((-14.8, -15.8), to(FEN, -24.25, -23.5), 0.17, -0.18);
const TO_SHARD: [(f32, f32); 9] = bend((13.6, -16.9), to(SHARD, 23.4, -29.), -0.16, 0.15);
const CRAG_THISTLE: [(f32, f32); 7] = bend(to(CRAG, 8.2, 26.2), to(THISTLE, -15.2, 39.05), 0.10, -0.10);
const THISTLE_WOOD: [(f32, f32); 6] = bend(to(THISTLE, -42., 24.), to(WOOD, -43., 22.), -0.16, 0.10);
const WOOD_FEN: [(f32, f32); 6] = bend(to(WOOD, -45.6, -15.), to(FEN, -45., -18.), 0.12, -0.12);
const FEN_DUNES: [(f32, f32); 7] = bend(to(FEN, -19.5, -41.4), to(DUNES, -3., -29.2), 0.14, -0.08);
const DUNES_SHARD: [(f32, f32); 7] = bend(to(DUNES, 11.5, -26.), to(SHARD, 23.4, -29.), -0.12, 0.12);
const SHARD_GLASS: [(f32, f32); 6] = bend(to(SHARD, 47.5, -19.4), (68., -19.), 0.16, -0.05);
const CRAG_GLASS: [(f32, f32); 10] = bend(to(CRAG, 17., 27.2), to(GLASS, 19.8, 14.), -0.10, 0.12);
/// The road to each land, by its number, and the seven roads of the great ring.
pub const ROADS: [&[(f32, f32)]; 15] = [&TO_CRAG, &TO_CRAG, &TO_GLASS, &TO_WOOD, &TO_DUNES, &TO_THISTLE, &TO_FEN, &TO_SHARD, &CRAG_THISTLE, &THISTLE_WOOD, &WOOD_FEN, &FEN_DUNES, &DUNES_SHARD, &SHARD_GLASS, &CRAG_GLASS];
const fn root(v: f32) -> f32 { let mut r = if v > 1. { v } else { 1. }; let mut i = 0; while i < 24 { r = 0.5 * (r + v / r); i += 1; } r }
/// A place on road `k`, the share `t` of the way along it, and the way across it there, to the right.
const fn across(k: usize, t: f32) -> ((f32, f32), (f32, f32)) { let p = ROADS[k]; let u = t * (p.len() - 1) as f32; let i = u as usize; let (a, b) = (p[i], p[i + 1]); let u = u - i as f32; let (dx, dz) = (b.0 - a.0, b.1 - a.1); let l = root(dx * dx + dz * dz); ((a.0 + dx * u, a.1 + dz * u), (-dz / l, dx / l)) }
/// `off` metres beside that place.
const fn beside(k: usize, t: f32, off: f32) -> V3 { let ((x, z), (ox, oz)) = across(k, t); v3(x + ox * off, 0., z + oz * off) }
/// What there is to find along the roads (see `between.rs`): the road, how far along it, and how far beside it. First the signposts by land, then a large sight in each country, then a small one on every road.
pub const SIGHT_N: usize = 28; pub const HARP: f32 = 1.7;
const ALONG: [(usize, f32, f32); SIGHT_N] = [(1, 0.12, 2.5), (2, 0.12, -2.5), (3, 0.12, 2.5), (4, 0.12, -2.5), (5, 0.12, 2.5), (6, 0.12, -2.5), (7, 0.12, 2.5),
    (1, 0.52, 3.2), (2, 0.55, 4.6), (3, 0.5, -5.2), (4, 0.62, 4.6), (5, 0.55, -4.6), (6, 0.52, 5.0), (7, 0.62, -4.8),
    (1, 0.82, -3.2), (2, 0.34, 3.2), (3, 0.78, 3.4), (4, 0.36, 3.4), (5, 0.8, 3.2), (6, 0.8, -3.4), (7, 0.36, -3.4),
    (8, 0.5, 3.2), (9, 0.5, -3.2), (10, 0.5, 3.2), (11, 0.5, 3.4), (12, 0.45, -3.4), (13, 0.5, 3.4), (14, 0.5, 3.4)];
pub const SIGHTS: [V3; SIGHT_N] = { let mut s = [v3(0., 0., 0.); SIGHT_N]; let mut k = 0; while k < SIGHT_N { let (r, t, off) = ALONG[k]; s[k] = beside(r, t, off); k += 1; } s };
/// The way from a sight to its road.
pub const fn to_road(k: usize) -> (f32, f32) { let (r, t, off) = ALONG[k]; let (_, (x, z)) = across(r, t); if off > 0. { (-x, -z) } else { (x, z) } }
/// From the old isle to every region, and one great ring that joins the regions.
pub const PATHS: &[&[(f32, f32)]] = &[
    &[to(CRAG, 8.6, 25.4), to(CRAG, 7.2, 29.8), to(CRAG, 8.0, 33.4)], &[(6.8, 20.6), (8.6, 25.4)], &TO_CRAG,
    &[to(GLASS, 22.2, 4.3), to(GLASS, 29.9, 5.4), to(GLASS, 33.4, 5.2)], &[(20.6, 3.4), (22.2, 4.3)], &TO_GLASS,
    &TO_WOOD, &[to(WOOD, -28.0, 0.0), to(WOOD, -34.0, 3.5), to(WOOD, -40.0, 1.5), to(WOOD, -43.6, 3.0)],
    &TO_DUNES, &[to(DUNES, 5.0, -28.0), to(DUNES, 10.0, -35.0), to(DUNES, 8.0, -45.0)],
    &TO_THISTLE, &[to(THISTLE, -20.5, 28.0), to(THISTLE, -24.0, 31.0), to(THISTLE, -29.0, 37.5), to(THISTLE, -34.0, 42.0)],
    &TO_FEN, &[to(FEN, -24.25, -23.5), to(FEN, -27.5, -25.0), to(FEN, -29.0, -32.0), to(FEN, -34.2, -33.2)],
    &TO_SHARD, &[to(SHARD, 23.4, -29.0), to(SHARD, 27.0, -31.0), to(SHARD, 34.0, -32.5), to(SHARD, 42.0, -36.0)],
    // The great ring. It goes round the foot of Highcrag, along the gap, and past the gates of the canyon and the crystals, which only open there.
    &CRAG_THISTLE, &[to(THISTLE, -15.2, 39.05), to(THISTLE, -20.0, 41.0), to(THISTLE, -34.0, 42.0)],
    &[to(THISTLE, -34.0, 42.0), to(THISTLE, -38.0, 32.0), to(THISTLE, -42.0, 24.0)], &THISTLE_WOOD, &[to(WOOD, -43.0, 22.0), to(WOOD, -46.5, 12.0), to(WOOD, -43.6, 3.0)],
    &[to(WOOD, -43.6, 3.0), to(WOOD, -47.0, -8.0), to(WOOD, -45.6, -15.0)], &WOOD_FEN, &[to(FEN, -45.0, -18.0), to(FEN, -37.0, -24.5), to(FEN, -27.5, -25.0)],
    &[to(FEN, -29.0, -32.0), to(FEN, -24.0, -40.0), to(FEN, -19.5, -41.4)], &FEN_DUNES, &[to(DUNES, -3.0, -29.2), to(DUNES, 5.0, -28.0)],
    &[to(DUNES, 5.0, -28.0), to(DUNES, 11.5, -26.0)], &DUNES_SHARD,
    &[to(SHARD, 23.4, -29.0), to(SHARD, 26.5, -25.4), to(SHARD, 33.2, -20.8), to(SHARD, 40.5, -19.3), to(SHARD, 47.5, -19.4)], &SHARD_GLASS, &[(68., -19.), (61.5, -9.), (59.3, -1.), to(GLASS, 20.9, 3.6)],
    &[to(CRAG, 8.2, 26.2), to(CRAG, 17.0, 27.2)], &CRAG_GLASS, &[to(GLASS, 19.8, 14.0), to(GLASS, 20.6, 7.4), to(GLASS, 20.9, 3.6)],
    // Round the shore of Glassmere.
    &[to(GLASS, 33.4, 5.2), to(GLASS, 34.4, 0.6), to(GLASS, 37.8, -4.2), to(GLASS, 43.0, -7.2), to(GLASS, 49.0, -7.8), to(GLASS, 55.4, -5.6), to(GLASS, 60.6, -1.4), to(GLASS, 63.4, 5.0), to(GLASS, 63.2, 12.0), to(GLASS, 60.2, 18.2), to(GLASS, 54.6, 22.4), to(GLASS, 47.6, 23.8), to(GLASS, 40.4, 21.8), to(GLASS, 35.4, 17.2), to(GLASS, 32.8, 11.2), to(GLASS, 33.4, 5.2)],
];
/// The open country on the way to each land has a name and a character of its own.
pub const COUNTRY: [&str; 8] = ["The meadows", "Kite Heath", "Skyglass Meadows", "Fernfold", "The Warm Mile", "Hushgrass Down", "Lowmist", "The Chime Barrows"];
/// How a place lies to the road to land `k`: metres along the straight line from the middle of the isle, and metres aside from it.
pub fn along(k: usize, x: f32, z: f32) -> (f32, f32) { let a = REGIONS[k].at; let i = inv_sqrt(a.x * a.x + a.z * a.z); ((x * a.x + z * a.z) * i, (z * a.x - x * a.z) * i) }
/// Which country a place on the meadows belongs to: the one whose land lies most nearly in that direction.
pub fn country(x: f32, z: f32) -> usize { let mut best = (-1e9f32, 0); for k in 1..REGIONS.len() { let (t, _) = along(k, x, z); if t > best.0 { best = (t, k); } } best.1 }
/// Contact shade under the landmarks in `wide.rs`: x, z, radius, strength.
pub const SHADE: &[(f32, f32, f32, f32)] = &[shade(WOOD, -48., 4., 3.2, 0.55), shade(THISTLE, -27., 48., 1.9, 0.5), shade(SHARD, 45.6, -39.6, 2.0, 0.5), shade(DUNES, 8., -48., 1.8, 0.3)];
const fn shade(k: usize, x: f32, z: f32, r: f32, strength: f32) -> (f32, f32, f32, f32) { (x + SHIFT[k].0, z + SHIFT[k].1, r, strength) }
