//! `tour`: rides Gale along set ways, counts the work in every frame, and holds it against what the old, small isle cost.
use lumkin_core::{gfx::count, Game, Input, H, W};
use std::sync::atomic::Ordering::Relaxed;

/// Instructions this program has run so far. Unlike time, it does not care how busy the Mac is.
#[cfg(target_os = "macos")]
fn instructions() -> u64 { extern "C" { fn proc_pid_rusage(pid: i32, flavor: i32, buf: *mut u64) -> i32; } let mut b = [0u64; 64]; unsafe { proc_pid_rusage(std::process::id() as i32, 4, b.as_mut_ptr()); } b[31] }
#[cfg(not(target_os = "macos"))]
fn instructions() -> u64 { 0 }

/// Which column of a leg holds the instructions.
pub const INSTR: usize = 9;
pub const WHAT: [&str; 11] = ["triangles", "commands", "ground samples", "flash reads", "cells lit or moved", "ground pixels", "tree pixels", "triangle pixels", "disc pixels", "thousand instr.", "all pixels"];
pub struct Leg { pub name: String, pub rows: Vec<[u32; 11]> }
impl Leg {
    /// The value that a share `q` of all frames stays below.
    pub fn at(&self, k: usize, q: f32) -> u32 { let mut v: Vec<u32> = self.rows.iter().map(|r| r[k]).collect(); v.sort(); v[((v.len() - 1) as f32 * q) as usize] }
}
pub fn frame(g: &mut Game, i: &Input, fb: &mut [u16], zb: &mut [u16], leg: &mut Leg) {
    for c in &count::N { c.store(0, Relaxed); }
    g.update(1. / 30., i); let t = instructions(); g.render(fb, zb); let t = instructions() - t; let n = |k: usize| count::N[k].load(Relaxed);
    leg.rows.push([g.tris, n(count::CMDS), n(count::SAMPLES), n(count::FLASH), n(count::BAKED), n(count::GROUND), n(count::CARDS), n(count::TRIS), n(count::DISCS), (t / 1000) as u32, n(count::GROUND) + n(count::CARDS) + n(count::TRIS) + n(count::DISCS)]);
}
/// Rides through all the points in turn, then stands still and looks all the way round.
pub fn leg(g: &mut Game, name: &str, day: f32, way: &[(f32, f32)], spin: bool) -> Leg { leg_on(g, name, day, way, spin, true) }
pub fn leg_on(g: &mut Game, name: &str, day: f32, way: &[(f32, f32)], spin: bool, ride: bool) -> Leg {
    let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut l = Leg { name: name.to_string(), rows: vec![] };
    g.setup(3, 31, 5, day, way[0].0, way[0].1); g.setup_ride(ride); for _ in 0..20 { g.update(1. / 30., &Input::default()); g.render(&mut fb, &mut zb); }
    for &(x, z) in &way[1..] { for _ in 0..900 { let p = g.place(); if (p.0 - x).hypot(p.1 - z) < 1.6 { break; } let i = g.steer(x, z); frame(g, &i, &mut fb, &mut zb, &mut l); } let p = g.place(); if (p.0 - x).hypot(p.1 - z) > 1.7 { println!("BAD: {name} never got to {x} {z}, stuck at {p:?}"); } }
    if spin { for _ in 0..90 { frame(g, &Input { cam: 1., ..Default::default() }, &mut fb, &mut zb, &mut l); } }
    l
}
pub fn print(l: &Leg) { println!("{:<22}{} frames", l.name, l.rows.len()); for (k, n) in WHAT.iter().enumerate() { println!("    {n:<20} typical {:>7}  busy {:>7}  worst {:>7}", l.at(k, 0.5), l.at(k, 0.95), l.at(k, 1.)); } }
pub const ROUND: [(f32, f32); 13] = [(2., 9.), (4.6, 10.6), (13.0, 8.0), (16.4, 0.6), (12.4, -9.0), (5.0, -13.6), (-3.4, -14.2), (-15.9, -9.0), (-15.4, 2.6), (-10.9, 13.1), (-2.0, 12.4), (0.5, 3.5), (-3.0, 1.5)];
pub fn run(mut new: impl FnMut() -> Box<Game>) {
    let mut all = vec![]; for (n, d) in [("old isle by day", 0.3), ("old isle by night", 0.7)] { let l = leg(&mut new(), n, d, &ROUND, true); print(&l); all.extend(l.rows); }
    print(&Leg { name: "both".into(), rows: all });
}

/// Follows every path in the land, one share of them per process: `paths 0` to `paths 3`.
pub fn paths(mut new: impl FnMut() -> Box<Game>, share: usize) {
    let mut all = vec![]; let mut n = 0;
    for (k, p) in lumkin_core::lay::PATHS.iter().enumerate() { if k % 4 != share { continue; } for ride in [true, false] { for back in [false, true] {
        if ride && k == 0 { continue; }  // Up the cliff of Highcrag: paws only.
        let mut w = p.to_vec(); if back { w.reverse(); } let l = leg_on(&mut new(), &format!("path {k}{}{}", if back { " back" } else { "" }, if ride { " on Gale" } else { " on foot" }), 0.3, &w, false, ride); n += 1; all.extend(l.rows);
    } } }
    let l = Leg { name: String::new(), rows: all }; println!("share {share}: {n} trips done; ground samples {} / {} / {}, thousand instr. {} / {} / {} (typical, busy, worst)", l.at(2, 0.5), l.at(2, 0.95), l.at(2, 1.), l.at(9, 0.5), l.at(9, 0.95), l.at(9, 1.));
}

/// What a frame costs at home and round the old isle, by day and by night, with nothing bought or with everything. The numbers to compare after a change.
pub fn home(mut new: impl FnMut() -> Box<Game>, ready: impl Fn(&mut Game)) {
    let say = |l: &Leg| println!("{:<26}{:>5} frames   thousand instr. typical {:>5} busy {:>5} worst {:>5}   triangles typical {:>4} worst {:>4}", l.name, l.rows.len(), l.at(INSTR, 0.5), l.at(INSTR, 0.95), l.at(INSTR, 1.), l.at(0, 0.5), l.at(0, 1.));
    for (what, d) in [("day", 0.3f32), ("night", 0.72)] {
        let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut g = new(); g.setup(3, 31, 5, d, 3., 3.); ready(&mut g); g.setup_room(2); for _ in 0..20 { g.update(1. / 30., &Input::default()); }
        let mut l = Leg { name: format!("inside home, {what}"), rows: vec![] }; for n in 0..300 { let t = n as f32 * 0.05; frame(&mut g, &Input { x: t.sin(), y: if n < 60 { 1. } else { (t * 1.3).cos() }, ..Default::default() }, &mut fb, &mut zb, &mut l); } say(&l);
        let mut g = new(); ready(&mut g); say(&leg_on(&mut g, &format!("by the house, {what}"), d, &[(3., 3.), (3.2, 2.2), (2., 3.4)], true, false));
        for (n, ride) in [("on foot", false), ("on Gale", true)] { let mut g = new(); ready(&mut g); say(&leg_on(&mut g, &format!("round the isle {n}, {what}"), d, &ROUND, true, ride)); }
    }
}

/// `stages`: which part of the picture takes the work, on the same ride round the old isle. Thousand instructions, average of all frames.
pub fn stages(mut new: impl FnMut() -> Box<Game>) {
    const PART: [&str; 8] = ["sky", "sun, stars, clouds", "ground, water", "trees, plants", "creatures, houses", "sparkles", "words, icons", "last fade"];
    for (name, day, ride, fine) in [("day, on Gale", 0.3, true, 1.), ("the same, least detail", 0.3, true, 0.55), ("night, on foot", 0.7, false, 1.), ("the same, least detail", 0.7, false, 0.55)] {
        let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut g = new(); g.clock = || instructions() as u32; let mut sum = [0u64; 8]; let (mut n, mut tris) = (0u64, 0u64);
        g.setup(3, 31, 5, day, ROUND[0].0, ROUND[0].1); g.setup_ride(ride); g.setup_detail(fine); for _ in 0..20 { g.update(1. / 30., &Input::default()); }
        for &(x, z) in &ROUND[1..] { for _ in 0..500 { let p = g.place(); if (p.0 - x).hypot(p.1 - z) < 1.6 { break; } let i = g.steer(x, z); g.update(1. / 30., &i); g.render(&mut fb, &mut zb); n += 1; tris += g.tris as u64; for k in 0..8 { sum[k] += g.prof[k] as u64; } } }
        println!("{name}: {n} frames, {} triangles", tris / n); for k in 0..8 { println!("    {:<22}{:>6}", PART[k], sum[k] / n / 1000); }
    }
}
