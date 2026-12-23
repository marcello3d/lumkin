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
pub const BUSHES: [V3; 7] = [v3(2.2, 0., 4.8), v3(-3.6, 0., 7.8), v3(8.6, 0., -2.8), v3(-9.6, 0., -3.6), v3(6.0, 0., 15.4), v3(3.4, 0., -14.6), v3(-18.4, 0., -3.0)];
pub const HOMES: [V3; 3] = [v3(-9.2, 0., -0.5), v3(1.5, 0., -7.7), v3(0., 0., 0.)];
pub const TREES: [(f32, f32, f32); 22] = [(-1.8, 5.4, 1.0), (5.0, 7.6, 1.2), (-6.2, 8.6, 1.1), (11.4, 0.6, 0.9), (4.2, -5.4, 1.3), (7.4, -9.2, 1.0), (1.2, -10.4, 1.1), (-11.6, 2.6, 0.9), (-15.8, -6.6, 1.2), (3.0, -1.6, 0.8),
    // The grove.
    (-12.6, 6.4, 1.3), (-16.4, 6.0, 1.5), (-12.8, 10.6, 1.4), (-17.8, 8.4, 1.2), (-15.0, 12.4, 1.5), (-10.4, 13.4, 1.1), (-19.2, 4.2, 1.0),
    (0.6, 17.4, 1.2), (16.6, 6.2, 1.1), (18.0, 1.4, 1.3), (-3.6, -18.0, 1.3), (9.4, -16.0, 1.2)];
pub const PILLARS: usize = 7;
pub fn pillar(k: usize) -> V3 { let a = k as f32 * TAU / PILLARS as f32 + 0.35; v3(RING.x + 4.0 * cos(a), 0., RING.z + 4.0 * sin(a)) }

// ---- the regions ----
/// Name, centre, radius, and the colour of its name.
pub struct Region { pub name: &'static str, pub at: V3, pub r: f32, pub ink: u32 }
const fn region(name: &'static str, x: f32, z: f32, r: f32, ink: u32) -> Region { Region { name, at: v3(x, 0., z), r, ink } }
pub const CRAG: usize = 1; pub const GLASS: usize = 2; pub const WOOD: usize = 3; pub const DUNES: usize = 4; pub const THISTLE: usize = 5; pub const FEN: usize = 6; pub const SHARD: usize = 7;
/// Number 0 is the old isle, in the middle of it all.
pub const REGIONS: [Region; 8] = [
    region("Homelea", 0., 0., 20.5, 0xffe9b0), region("Highcrag", 8., 48., 17., 0xdfe9f8), region("Glassmere", 48., 8., 17., 0xa8dcf4), region("Deepwood", -48., 4., 17., 0xa6dc98),
    region("Amber Dunes", 8., -48., 17., 0xffd58a), region("Thistledown", -34., 42., 15., 0xe8c0f0), region("Croak Fen", -38., -36., 15., 0xb4e0c0), region("Shard Hollow", 42., -36., 14., 0xc8c0ff),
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
pub const BRIDGE: V3 = v3(29.9, 0., 5.4); pub const OUT: V3 = v3(-0.9898, 0., -0.1423); pub const WIDE_B: f32 = 1.5;
/// Round Highcrag stands a cliff: the height of its top, and the distances from the middle of its lip and of its foot in direction `a`.
pub const LEDGE: f32 = 4.35;
pub fn cliff(a: f32) -> (f32, f32) { let r = 17.55 + 0.3 * sin(a * 5.0 + 1.0) + 0.22 * sin(a * 13.0) + 0.1 * sin(a * 23.0 + 2.0); (r, r + 1.25) }
/// Round spots where nothing grows by chance, so that built things have room: x, z, radius. Add your own here.
pub const KEEP: &[(f32, f32, f32)] = &[
    (22.5, 4.4, 4.0), (30.6, 5.6, 3.6),   // The two ends of the bridge over the gap.
    (8., 48., 3.5),                       // Highcrag: the summit is a level round of radius 1.7.
    (-48., 4., 7.0),                      // Deepwood: a glade for the giant hollow tree.
    (6.6, -27.5, 4.5),                    // The canyon gate can be seen from the path.
    (8., -48., 8.0),                      // Amber Dunes: level sand for the ring of ruins.
    (-34., 42., 9.5), (-27., 48., 4.0),   // Thistledown: the village green, and a knoll for the windmill.
    (42., -36., 7.5),                     // Shard Hollow: the floor of the dell.
    (6.0, -26.6, 4.6), (26.2, -30.4, 3.6), // The rockfall and the crystal gate: nothing in front of them that would hide them.
];

// ---- water ----
/// Open water: centre, radius of the surface, then for the old two the size of the hollow that holds them, and for the others how far
/// from the shore the bed reaches its depth, and that depth. Every pool lies at the height `WATER`.
pub const POOLS: [(V3, f32, f32, f32); 10] = [(POND, 2.9, 2.5, 1.65), (LAKE, 4.5, 3.9, 2.0), (v3(48., 0., 8.), 13.0, 4.5, 1.9),
    (v3(-38., 0., -36.), 4.2, 2.0, 0.62), (v3(-45.4, 0., -32.6), 2.8, 1.5, 0.45), (v3(-44., 0., -41.), 3.3, 1.6, 0.5), (v3(-35.5, 0., -44.), 2.7, 1.4, 0.42),
    (v3(-30.2, 0., -37.6), 2.6, 1.4, 0.45), (v3(-34.2, 0., -28.8), 2.9, 1.5, 0.5), (v3(-41.6, 0., -27.6), 2.4, 1.3, 0.4)];
pub const MERE: usize = 2;
/// The wooded island in Glassmere, a little south-east of the middle, so that the middle itself can be swum to.
pub const ISLE: V3 = v3(50.4, 0., 5.4); pub const ISLE_R: f32 = 4.2;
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
    if x > 0. { return hit(MERE) && isle(x, z) < edge; }
    let (dx, dz) = (x + 38.6, z + 36.); dx * dx + dz * dz < 15. * 15. && (MERE + 1..POOLS.len()).any(hit)
}

/// Kinds of ground. The first four are the old isle's. The ground's flash words leave room for three more.
pub const GRASS: u32 = 0; pub const HIGH: u32 = 1; pub const SAND: u32 = 2; pub const PATH: u32 = 3; pub const SNOW: u32 = 4; pub const ROCK: u32 = 5; pub const DUNE: u32 = 6;
pub const MOSS: u32 = 7; pub const BARLEY: u32 = 8; pub const MUD: u32 = 9; pub const GEMS: u32 = 10; pub const BLOOM: u32 = 11; pub const COBBLE: u32 = 12; pub const KINDS: usize = 13;
/// From the old isle to every region, and one great ring that joins the regions.
pub const PATHS: &[&[(f32, f32)]] = &[
    &[(6.8, 20.6), (8.6, 25.4), (7.2, 29.8), (8.0, 33.4)],
    &[(20.6, 3.4), (22.2, 4.3), (29.9, 5.4), (33.4, 5.2)],
    &[(-21.6, 1.5), (-28.0, 0.0), (-34.0, 3.5), (-40.0, 1.5), (-43.6, 3.0)],
    &[(3.4, -21.4), (5.0, -28.0), (10.0, -35.0), (8.0, -45.0)],
    &[(-12.3, 17.9), (-17.0, 25.0), (-24.0, 31.0), (-29.0, 37.5), (-34.0, 42.0)],
    &[(-14.8, -15.8), (-21.0, -22.0), (-27.5, -25.0), (-29.0, -32.0), (-34.2, -33.2)],
    &[(13.6, -16.9), (18.0, -26.0), (27.0, -31.0), (34.0, -32.5), (42.0, -36.0)],
    // The great ring. It goes round the foot of Highcrag, along the gap, and past the gates of the canyon and the crystals, which only open there.
    &[(8.2, 26.2), (0.0, 27.2), (-7.4, 31.6), (-13.6, 38.4), (-20.0, 41.0), (-34.0, 42.0)],
    &[(-34.0, 42.0), (-38.0, 32.0), (-43.0, 22.0), (-46.5, 12.0), (-43.6, 3.0)],
    &[(-43.6, 3.0), (-47.0, -8.0), (-45.0, -18.0), (-37.0, -24.5), (-27.5, -25.0)],
    &[(-29.0, -32.0), (-24.0, -40.0), (-17.5, -42.0), (-13.6, -38.5), (-9.4, -33.4), (-3.0, -29.2), (5.0, -28.0)],
    &[(5.0, -28.0), (11.5, -26.0), (18.0, -26.0)],
    &[(18.0, -26.0), (26.5, -25.4), (33.2, -20.8), (40.5, -19.3), (47.5, -19.4), (53.5, -22.0)],
    &[(8.2, 26.2), (17.0, 27.2), (24.0, 29.6), (22.6, 22.0), (19.8, 14.0), (20.6, 7.4), (20.9, 3.6)],
    // Round the shore of Glassmere.
    &[(33.4, 5.2), (34.4, 0.6), (37.8, -4.2), (43.0, -7.2), (49.0, -7.8), (55.4, -5.6), (60.6, -1.4), (63.4, 5.0), (63.2, 12.0), (60.2, 18.2), (54.6, 22.4), (47.6, 23.8), (40.4, 21.8), (35.4, 17.2), (32.8, 11.2), (33.4, 5.2)],
];
/// Contact shade under the landmarks in `wide.rs`: x, z, radius, strength.
pub const SHADE: &[(f32, f32, f32, f32)] = &[(-48., 4., 3.2, 0.55), (-27., 48., 1.9, 0.5), (45.6, -39.6, 2.0, 0.5), (8., -48., 1.8, 0.3)];
