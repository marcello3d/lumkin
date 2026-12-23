//! Mac simulator: plays in a browser at http://localhost:7878, or renders scripted scenes to PNG with `shots`.
mod tour;
use lumkin_core::{Game, Input, H, SAVE_LEN, W};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;

fn png(path: &str, fb: &[u16], sc: usize) {
    fn crc(b: &[u8]) -> u32 { let mut c = !0u32; for x in b { c ^= *x as u32; for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } } !c }
    let (w, h) = (W * sc, H * sc);
    let mut raw = Vec::new();
    for y in 0..h { raw.push(0); for x in 0..w { let p = fb[y / sc * W + x / sc]; let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31); raw.extend([(r << 3 | r >> 2) as u8, (g << 2 | g >> 4) as u8, (b << 3 | b >> 2) as u8]); } }
    let mut z = vec![0x78, 1];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() { z.push((i + 1 == n) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(c); }
    let (mut a, mut b) = (1u32, 0u32); for x in &raw { a = (a + *x as u32) % 65521; b = (b + a) % 65521; } z.extend((b << 16 | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut hd = Vec::new(); hd.extend((w as u32).to_be_bytes()); hd.extend((h as u32).to_be_bytes()); hd.extend([8, 2, 0, 0, 0]);
    for (t, d) in [(b"IHDR", &hd), (b"IDAT", &z), (b"IEND", &vec![])] { o.extend((d.len() as u32).to_be_bytes()); let mut c = t.to_vec(); c.extend(d); o.extend(&c); o.extend(crc(&c).to_be_bytes()); }
    std::fs::write(path, o).unwrap();
}
/// The picture as the Playdate shows it.
#[cfg(feature = "mono")] fn dots(path: &str, fb: &[u16], zb: &[u16]) {
    let mut o = vec![0u8; 52 * 240]; for _ in 0..24 { lumkin_core::mono::picture(fb, zb, &mut o); }
    let mut f = b"P4\n400 240\n".to_vec(); for r in o.chunks(52) { f.extend(r[..50].iter().map(|b| !b)); } std::fs::write(path, f).unwrap();
}
/// Runs a script: "key:seconds" steps, "shot:name" saves a picture, "say:word" types.
fn script(g: &mut Game, dir: &str, s: &str) {
    let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]);
    let mut worst = 0;
    for step in s.split_whitespace() {
        let (k, v) = step.split_once(':').unwrap_or((step, "0.1"));
        if k == "shot" { g.render(&mut fb, &mut zb); println!("{v}: {} triangles", g.tris); 
            #[cfg(feature = "mono")] { dots(&format!("{dir}/{v}.pbm"), &fb, &zb); continue; }
            #[cfg(not(feature = "mono"))] { png(&format!("{dir}/{v}.png"), &fb, if W > 240 { 1 } else { 3 }); continue; } }
        if k == "say" { for c in v.bytes() { g.update(0.033, &Input { ch: if c == b'!' { 13 } else { c }, ..Default::default() }); g.update(0.033, &Input::default()); } continue; }
        if k == "play" { for c in v.bytes() { let n = b"asdfg".iter().position(|x| *x == c).unwrap(); for _ in 0..5 { g.update(0.033, &Input { notes: 1 << n, ..Default::default() }); } for _ in 0..3 { g.update(0.033, &Input::default()); } } continue; }
        if k == "set" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup(q[0] as u8, q[1] as u8, q[2] as u8, q[3], q[4], q[5]); continue; }
        if k == "q" { let q: Vec<u8> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_quest(q[0], q[1], q[2], q[3], q[4]); continue; }
        if k == "at" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); let s = g.stats(); g.setup(s.0, s.1, s.2, 0.2, q[0], q[1]); g.update(0.033, &Input::default()); continue; }
        if k == "mope" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_mope(q[0], q[1], q[2] as u8); continue; }
        if k == "duel" { g.setup_duel(); continue; }
        if k == "answer" { for _ in 0..v.parse::<u32>().unwrap() { if let Some(n) = g.duel_answer() { g.update(0.033, &Input { notes: 1 << n, ..Default::default() }); } for _ in 0..4 { g.update(0.033, &Input::default()); } } println!("{:?}", g.fun_state()); continue; }
        if k == "race" { let r = g.try_race(v.parse().unwrap()); println!("race {v}: {:.1} seconds, gate {} (99 is finished)", r.0, r.1); continue; }
        if k == "in" { g.setup_room(v.parse().unwrap()); continue; }
        if k == "is" { println!("{v}: coins, step, surprise, bells = {:?}", g.progress()); continue; }
        let mut i = Input::default();
        for c in k.trim_start_matches("wait").chars() { match c { 'u' => i.y = 1., 'd' => i.y = -1., 'l' => i.x = -1., 'r' => i.x = 1., 'j' => i.jump = true, 'e' => i.action = true, 't' => i.menu = true, '[' => i.cam = -1., ']' => i.cam = 1., _ => {} } }
        let n = (v.parse::<f32>().unwrap() * 30.) as i32;
        for _ in 0..n.max(1) { g.update(1. / 30., &i); g.render(&mut fb, &mut zb); worst = worst.max(g.tris); }
        g.update(1. / 30., &Input::default());
    }
    println!("most triangles in a frame: {worst}");
}
static QUEUE: lumkin_core::Queue = lumkin_core::Queue::new(|| { static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); (T.get_or_init(std::time::Instant::now).elapsed().as_nanos() / 4) as u32 });
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(|x| x == "places").unwrap_or(false) {
        use lumkin_core::{finds::*, math::v3, world::{wet, World}};
        let w = World::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO))); let mut bad = 0;
        let mut see = |what: String, x: f32, z: f32| { let mut p = v3(x, 0., z); let g = w.ground(x, z); w.collide(&mut p); let moved = (p.x - x).hypot(p.z - z); if g.is_none() || wet(x, z, 0.1) || moved > 0.01 { bad += 1; println!("BAD {what}: ground {g:?} wet {} pushed {moved:.2}", wet(x, z, 0.1)); } };
        for c in CURIOS { see(c.1.to_string(), c.0.0, c.0.1); }
        for (k, s) in SPARKS.iter().enumerate() { if k & 3 != 3 { see(format!("spark {k}"), s.0, s.2); } }
        for (k, c) in CHESTS.iter().enumerate() { see(format!("chest {k}"), c.x, c.z); }
        for (k, c) in FOLK.iter().enumerate() { see(format!("person {k}"), c.x, c.z); }
        for (k, c) in GIFTS.iter().chain(&HOLES).enumerate() { see(format!("surprise {k}"), c.x, c.z); }
        for (k, h) in lumkin_core::homes::HOUSES.iter().enumerate() { let d = h.door(); see(format!("door {k}"), d.x, d.z); let f = h.dir(); for a in [-2.1f32, 0., 2.1] { for b in [-1.8f32, 1.8] { see(format!("wall {k} {a} {b}"), h.at.x + f.z * a + f.x * b, h.at.z - f.x * a + f.z * b); } } }
        use lumkin_core::game::fun::{CAPS, RIDE};
        for (k, c) in CAPS.iter().enumerate() { see(format!("springcap {k}"), c.x, c.z); }
        for (k, c) in RIDE.iter().enumerate() { see(format!("gate {k}"), c.x, c.z); for a in 0..8 { let t = a as f32 * 0.785; see(format!("gate {k} side {a}"), c.x + 1.2 * t.cos(), c.z + 1.2 * t.sin()); } }
        println!("{bad} unreachable places");
        if a.get(2).is_some() { let mut v = vec![]; for i in -32..=32 { for j in -32..=32 { let (x, z) = (i as f32 * 0.5, j as f32 * 0.5); let (mut lo, mut hi, mut free) = (9f32, -9f32, true);
            for r in [0.6f32, 1.4, 2.2, 2.9] { for k in 0..12 { let t = k as f32 * 0.5236; let (px, pz) = (x + r * t.cos(), z + r * t.sin()); let mut p = v3(px, 0., pz); w.collide(&mut p); if (p.x - px).hypot(p.z - pz) > 0.01 || wet(px, pz, 0.3) || w.ground(px, pz).is_none() { free = false; } let y = w.floor(px, pz); if r < 2.3 { lo = lo.min(y); hi = hi.max(y); } } }
            for c in CURIOS { if (c.0.0 - x).hypot(c.0.1 - z) < 2.4 { free = false; } } for s in SPARKS { if (s.0 - x).hypot(s.2 - z) < 2.4 { free = false; } } for c in GIFTS.iter().chain(&HOLES).chain(&CHESTS) { if (c.x - x).hypot(c.z - z) < 2.8 { free = false; } }
            if free { v.push((hi - lo, x, z)); } } }
            v.sort_by(|a, b| a.0.total_cmp(&b.0)); for q in v.iter().take(30) { print!("({:.1},{:.1}) rise {:.2}  ", q.1, q.2, q.0); } println!(); for h in &lumkin_core::homes::HOUSES { let y = |a: f32, b: f32| w.floor(h.at.x + a, h.at.z + b); println!("house {:?}: {:.2} {:.2} {:.2} {:.2} centre {:.2}", (h.at.x, h.at.z), y(-1.5, -1.5), y(1.5, -1.5), y(-1.5, 1.5), y(1.5, 1.5), y(0., 0.)); } }
        return;
    }
    if a.get(1).map(|s| s == "tour").unwrap_or(false) { tour::run(|| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None))); return; }
    if a.get(1).map(|s| s == "shots").unwrap_or(false) {
        std::fs::create_dir_all(&a[2]).unwrap();
        let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None));
        script(&mut g, &a[2], &a[3]); return;
    }
    // cast DIR [NAME]: every character from the front, three quarters, the side and behind, then waving, at play distance and at night.
    if a.get(1).map(|s| s == "cast").unwrap_or(false) {
        std::fs::create_dir_all(&a[2]).unwrap(); let only: Option<Vec<usize>> = a.get(3).map(|s| s.split(',').map(|x| x.parse().unwrap()).collect());
        let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); g.drop_at(3, 0.25, 0., 3.4); let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]);
        for (k, (name, _)) in lumkin_core::game::cast::CAST.iter().enumerate() {
            if only.as_ref().map_or(false, |o| !o.contains(&k)) { continue; } let mut n = 0;
            for (i, (turn, near, wave, night)) in [(0., 0., 0., false), (0.7, 0., 0., false), (1.571, 0., 0., false), (2.7, 0., 0., false), (-0.5, 0., 1., false), (0.45, if k == 11 { 18. } else { 4.6 }, 0., false), (0.45, 0., 0., true)].iter().enumerate() {
                let q = g.portrait(&mut fb, &mut zb, k, *turn, *near, 1.3, *wave, *night); if i == 5 { n = q; } #[cfg(feature = "mono")] dots(&format!("{}/{k:02}-{i}.pbm", a[2]), &fb, &zb); #[cfg(not(feature = "mono"))] png(&format!("{}/{k:02}-{i}.png", a[2]), &fb, 1);
            }
            println!("{k:2} {name:<18} {n} triangles at play distance");
        }
        return;
    }
    if a.get(1).map(|s| s == "bench").unwrap_or(false) {
        let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]);
        let t = std::time::Instant::now(); for _ in 0..600 { g.update(0.033, &Input::default()); g.render(&mut fb, &mut zb); } println!("{:?} per frame on this Mac", t.elapsed() / 600); return;
    }
    // robot SEED: plays from the egg to the lit lamp, following only the gold arrow.
    if a.get(1).map(|s| s == "idle").unwrap_or(false) { for (x, z) in [(3., 3.), (-4., 8.), (8., 30.), (0., 24.), (-30., 34.), (30., -12.), (-20., -22.), (11.8, 50.8), (-12., 0.)] { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); g.setup_tale(1, x, z); let mut o = vec![]; for _ in 0..5 { g.rest(3.); let p = g.place(); o.push(((p.0 - x).hypot(p.1 - z) * 100.).round() / 100.); } println!("standing still at {x},{z}: moved {o:?} m after 3, 6, 9, 12, 15 s"); } return; }
    if a.get(1).map(|s| s == "mope").unwrap_or(false) { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); println!("mope (bells before, beside it, after its tune, came and sighed, pet moved m, gap m): {:?}", g.try_mope()); return; }
    if a.get(1).map(|s| s == "robot").unwrap_or(false) {
        let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), a[2].parse().unwrap(), None)); let st = 1. / 30.; let mut lifts = 0;
        for _ in 0..40 { g.update(st, &Input::default()); } for k in 0..80 { g.update(st, &Input { jump: k & 1 == 0, ..Default::default() }); }
        for _ in 0..40 { g.update(st, &Input::default()); } g.update(st, &Input { ch: 13, ..Default::default() });
        let (mut last, mut since, mut stuck, mut was) = (g.robot_note(), 0u32, 0f32, lumkin_core::math::v3(0., 0., 0.));
        for f in 0..60_000u32 {
            let i = g.robot(f, &mut stuck, &mut was); g.update(st, &i); let n = g.robot_note(); since += 1;
            if n.0 != last.0 || n.1 != last.1 || n.4 != last.4 { println!("{:5.1} min  songs {} coins {} stage {} seeds {}  -> {}", f as f32 / 1800., n.1.count_ones(), n.2, n.3, n.4.count_ones(), n.0); since = 0; }
            if n.5 { println!("LAMP LIT after {:.1} minutes, helped into the air {lifts} times", f as f32 / 1800.); println!("LOG {}", g.log.w.len()); for r in g.log.w.chunks(8) { for v in r { print!("{v:08x}"); } println!(); } return; } last = n;
            // It cannot fly, so it is lifted to the islet and to seeds in the air.
            if since > 1500 && (n.0.contains("islet") || n.0.contains("moonseed")) { g.lift_to(n.0.contains("islet")); lifts += 1; since = 0; }
            if since > 4500 { println!("STUCK for 2.5 minutes at {:?}: {}", (n.6.x, n.6.y, n.6.z), n.0); return; }
        }
        println!("ran out of time"); return;
    }
    // naps: fall asleep every way there is with each direction held, and measure any sliding.
    if a.get(1).map(|s| s == "naps").unwrap_or(false) {
        let mut bad = 0;
        for how in 0..6u8 { for run in [0usize, 2, 6, 15] { let mut worst = (0f32, 0f32, 0f32); let mut slept = 0;
            for (x, y) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
                let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); let r = g.try_nap(how, x, y, run);
                if r.0 { slept += 1; worst = (worst.0.max(r.1), worst.1.max(r.2), worst.2.max(r.3)); if r.1 > 0.05 { bad += 1; } }
            }
            println!("{:<12} after {run:>2} steps: asleep {slept}/8, slid {:.2} m asleep, slept {:.1} s, moved {:.2} m just after", ["nest", "bed", "song", "song by nest", "riding", "mid-air"][how as usize], worst.0, worst.1, worst.2);
        } }
        println!("{bad} naps slid"); return;
    }
    if a.get(1).map(|s| s == "whale").unwrap_or(false) { for s in 1..5 { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), s, None)); println!("whale: (puffs of 12, landed) {:?}", g.try_whale()); } return; }
    // fuzz SEED FRAMES: mash random keys, checking for crashes, bad numbers and save round trips.
    // Plays the stories of the wide land by themselves: `tale` for all, or `tale 3` for one.
    // Every way in: does it hold without its skill, and open with it? Walks straight at each gate from outside.
    if a.get(1).map(|s| s == "ways").unwrap_or(false) {
        use lumkin_core::game::path::{self as p, GATE}; use lumkin_core::world::REGIONS; let dt = 1. / 30.; let mut bad = 0;
        // What to do at each: 0 only walk, 1 tiptoe, 2 shine first, 3 hum, 4 gallop and leap, 5 boom-nut.
        let cases: [(usize, u8, u16, u8, u8, bool, &str); 17] = [(5, 1, 0, 0, 0, false, "no skill"), (5, 1, p::SOFT, 0, 0, false, "running"), (5, 1, p::SOFT, 1, 0, true, "tiptoe"), (3, 2, p::SOFT, 0, 0, false, "no skill"), (3, 2, p::SUN, 2, 0, true, "shining"),
            (2, 2, p::SOFT, 0, 0, false, "on foot"), (2, 2, p::GALE, 4, 0, true, "leaping on Gale"), (1, 2, p::CLIMB | p::COAT, 0, 0, false, "small"), (1, 3, p::CLIMB, 0, 0, false, "no coat"), (1, 3, p::CLIMB | p::COAT, 0, 0, true, "coat and claws"),
            (4, 3, p::SOFT, 0, 0, false, "no nut"), (4, 3, p::BOOM, 5, 0, true, "boom-nut"), (6, 3, p::FLY, 0, 0, false, "silent"), (6, 3, p::HUM, 3, 0, true, "humming"), (7, 3, p::FLY, 0, 0, false, "silent"), (7, 3, p::HUM, 3, 1, false, "wrong note"), (7, 3, p::HUM, 3, 0, true, "right note")];
        for (k, stage, can, how, off, want, what) in cases {
            let mut g = new_game(77); let c = REGIONS[k].at; let (mut ox, mut oz) = (GATE[k].x - c.x, GATE[k].z - c.z); let l = (ox * ox + oz * oz).sqrt(); ox /= l; oz /= l; let start = if how == 4 { 14. } else { 6. };
            g.setup(stage, 7, 0, 0.3, GATE[k].x + ox * start, GATE[k].z + oz * start); g.setup_path(can, 0, 0); if how == 4 { g.setup_ride(true); }
            if how == 2 { for _ in 0..45 { g.update(dt, &Input { action: true, ..Default::default() }); } }
            if how == 5 { let ok = g.fetch_nut(); if !ok { println!("could not pick up a nut"); } g.walk_to(lumkin_core::math::v3(GATE[k].x + ox * 2.2, 0., GATE[k].z + oz * 2.2), 0.6, 20.); let i = g.steer(GATE[k].x, GATE[k].z); g.update(dt, &i); g.update(dt, &i); g.press_e(); for _ in 0..90 { let mut i = g.steer(GATE[k].x + ox * 12., GATE[k].z + oz * 12.); i.jump = false; g.update(dt, &i); } }
            let mut least = 99f32; let mut inside = false;
            for f in 0..600 { let (x, z, _) = g.place(); let d = ((x - c.x).powi(2) + (z - c.z).powi(2)).sqrt(); least = least.min(d); if d < REGIONS[k].r - 1. { inside = true; break; }
                let mut i = g.steer(c.x, c.z); if how == 1 { i.action = true; } if how == 3 { i.notes = 1 << ((g.shard_note() + off) % 5); } if how == 4 { let q = ((x - GATE[k].x).powi(2) + (z - GATE[k].z).powi(2)).sqrt(); i.jump = q < 1.2 + p::MOAT || d < REGIONS[k].r + 1.; } else if how == 0 { i.jump = f % 40 < 14; } g.update(dt, &i); }
            let ok = inside == want; bad += !ok as u32; println!("{} {:13} {:16} {} nearest {:.1} of {:.0}", if ok { "ok  " } else { "BAD " }, REGIONS[k].name, what, if inside { "got in  " } else { "kept out" }, least, REGIONS[k].r);
        }
        println!("{bad} wrong"); return;
    }
    if a.get(1).map(|s| s == "tale").unwrap_or(false) {
        use lumkin_core::{game::{crag, dunes, fen, glass, shard, thistle, wood}, lay::REGIONS};
        let all: [fn(&mut Game) -> bool; 7] = [crag::try_it, glass::try_it, wood::try_it, dunes::try_it, thistle::try_it, fen::try_it, shard::try_it]; let mut told = 0;
        for (k, f) in all.iter().enumerate() { if a.get(2).is_some_and(|q| q.parse() != Ok(k + 1)) { continue; } let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None));
            let ok = f(&mut g); let end = g.tale(k + 1) == 3; told += (ok && end) as u32; println!("{:<14} {} (step {}, healthy {}, {:.0} s of play)", REGIONS[k + 1].name, if ok && end { "story finished" } else { "NOT FINISHED" }, g.tale(k + 1), g.healthy(), g.played()); }
        // Every hidden chest can be stood beside and opened.
        for k in 1..8 { if a.get(2).is_some_and(|q| q.parse() != Ok(k)) { continue; } let c = lumkin_core::game::tales::KEEPS[k].0; let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); let to = REGIONS[k].at; let d = ((to.x - c.x).powi(2) + (to.z - c.z).powi(2)).sqrt(); g.setup_tale(k, c.x + (to.x - c.x) / d * 3., c.z + (to.z - c.z) / d * 3.); let there = g.walk_to(c, 1.2, 20.); g.press_e(); println!("chest {k}: reached {there}, opened {}, at {:?}", g.tales.chests >> k & 1 == 1, g.place()); }
        println!("{told} stories finished");
        // A hungry, tired pet must be able to finish every story too.
        if a.get(2).is_none() { for j in 0..7 { let mut bad = 0; for n in 0..10 { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 300 + n, None)); g.worn_out(); bad += !all[j](&mut g) as u32; } println!("{} hungry and tired: failed {bad} of 10", REGIONS[j + 1].name); } }
        // Which story, told first, upsets which other.
        if a.get(2).is_none() { for i in 0..7 { for j in 0..7 { let mut bad = 0; for n in 0..4 { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7 + n, None)); all[i](&mut g); bad += !all[j](&mut g) as u32; } if bad > 0 { println!("{} after {}: failed {bad} of 4", REGIONS[j + 1].name, REGIONS[i + 1].name); } } }
            for j in 0..7 { let mut bad = vec![]; for n in 0..40 { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 100 + n, None)); if !all[j](&mut g) { bad.push(100 + n); } } println!("{} alone: failed {} of 40 {bad:?}", REGIONS[j + 1].name, bad.len()); } }
        // All seven in one game, in several orders. With the lamp lit the feast must come with the seventh and not before; without it, not at all, and the good night waits for the lamp.
        if a.get(2).is_none() { let mut r = lumkin_core::math::Rng(77); for turn in 0..60 { let mut o = [0usize, 1, 2, 3, 4, 5, 6]; for i in (1..7).rev() { o.swap(i, r.next() as usize % (i + 1)); }
            let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7 + turn, None)); let lamp = turn % 2 == 0; if lamp { g.light_lamp(); } let mut feast = vec![]; for k in o { if !all[k](&mut g) { println!("{} not finished in order {o:?}: step {} got {} n {} t {} u {} chest {} place {:?} act {:?} stats {:?} played {} healthy {}", REGIONS[k + 1].name, g.tale(k + 1), g.tales.got[k + 1], g.tales.n[k + 1], g.tales.t[k + 1], g.tales.u[k + 1], g.tales.chests, g.place(), g.act_code_of(), g.stats(), g.played(), g.healthy()); } feast.push(g.tales.feast != 0.); }
            assert!(feast == [false, false, false, false, false, false, lamp], "feast at the wrong time: {feast:?}"); assert!(g.may_end() == lamp); g.light_lamp(); assert!(g.may_end(), "all told and the lamp lit, but no good night"); assert!((1..8).all(|k| g.tale(k) == 3) && g.healthy()); } println!("60 orders: all seven told, and the good night came only once the lamp was lit too"); }
        return;
    }
    // `near`: what a frame costs beside each neighbour of the wide land, before and after the story, looking all round.
    if a.get(1).map(|s| s == "near").unwrap_or(false) {
        for (k, x, z, fx, fz) in [(1, 6.5, 47.4, 8.5, 49.5), (2, 34.2, 9.4, 30., 11.), (3, -44.9, 5.5, -42., 8.), (4, 8., -48., 8., -40.5), (5, -29.8, 46.8, -34., 43.), (6, -33.3, -34., -32., -31.), (7, 42., -36., 38., -33.)] { for done in [false, true] { for day in [0.3, 0.8] {
            let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); g.setup_tale(k, fx, fz); if done { g.tales.step = [3; 8]; g.tales.t = [100.; 8]; g.tales.got = [7; 8]; }
            let d = (fx - x).hypot(fz - z); let l = tour::leg_on(&mut g, lumkin_core::lay::REGIONS[k].name, day, &[(fx, fz), (x + (fx - x) / d * 1.5, z + (fz - z) / d * 1.5)], true, false); println!("{:<13}{:<7}{:<6}thousand instr. typical {:>5} busy {:>5} worst {:>5}", l.name, if done { "after" } else { "before" }, if day > 0.5 { "night" } else { "day" }, l.at(tour::INSTR, 0.5), l.at(tour::INSTR, 0.9), l.at(tour::INSTR, 1.)); } } }
        return;
    }
    if a.get(1).map(|s| s == "paths").unwrap_or(false) { tour::paths(|| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)), a[2].parse().unwrap()); return; }
    // Loads real saves, walks a little, saves again, and shows what came through.
    if a.get(1).map(|s| s == "load").unwrap_or(false) {
        for f in &a[2..] { let raw = std::fs::read(f).unwrap(); let n = lumkin_core::SAVE_LEN;
            // A copy of the Cardputer's save area holds two numbered slots: take the newer one.
            let slot = |o: usize| raw.get(o..o + 8 + n).filter(|s| s[..4] == [0x31, 0x4b, 0x4d, 0x4c]).map(|s| (u32::from_le_bytes(s[4..8].try_into().unwrap()), s[8..].to_vec()));
            let b = if raw.len() == n { Some(raw.clone()) } else { [slot(0), slot(0x1000)].into_iter().flatten().max_by_key(|s| s.0).map(|s| s.1) };
            let Some(b) = b else { println!("{f}: not a Lumkin save"); continue }; let b: [u8; lumkin_core::SAVE_LEN] = b.try_into().unwrap();
            let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 5, Some(&b))); let mut now = None; for n in 0..80 { g.update(0.05, &Input { action: n % 8 == 7, ch: if n % 8 == 7 { b'e' } else { 0 }, ..Default::default() }); now = g.snapshot(); if now.is_some() { break; } } let Some(now) = now else { println!("{f}: never got past the title"); continue }; let same = b.iter().zip(&now).enumerate().filter(|(_, (x, y))| x != y).map(|(k, _)| k).collect::<Vec<_>>();
            g.update(1., &Input::default()); for _ in 0..9 { g.update(0.1, &Input::default()); } g.update(0.1, &Input { jump: true, ..Default::default() }); for _ in 0..60 { g.update(0.05, &Input { y: 1., ..Default::default() }); }
            let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); g.render(&mut fb, &mut zb); println!("{:<46} bytes changed by loading: {same:?}; then at {:?}, healthy {}, skills and ways {:?}, stage {}, ready for the good night {}", f.rsplit('/').next().unwrap(), g.place(), g.healthy(), g.path_state(), g.stats().0, g.may_end()); }
        return;
    }
    // Draws the same moment again and again, on one thread and on two, and counts the pixels that change each time.
    if a.get(1).map(|s| s == "twice").unwrap_or(false) {
        std::thread::spawn(|| loop { if !QUEUE.work() { std::thread::yield_now(); } });
        for (x, z) in [(3., 3.), (8., 30.), (-38., 4.), (34., -28.)] {
            let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 5, None)); g.setup(3, 31, 0, 0.3, x, z); g.update(0.03, &Input::default());
            let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut old = fb.clone(); let mut out = vec![];
            for n in 0..10 { let two = n >= 7; g.render_on(&mut fb, &mut zb, if two { Some(&QUEUE) } else { None }); out.push(fb.iter().zip(&old).filter(|(a, b)| a != b).count()); if n > 1 && n < 7 { let q: Vec<(usize, usize)> = (0..W * H).filter(|&k| fb[k] != old[k]).map(|k| (k % W, k / W)).collect(); if !q.is_empty() { print!(" x{}-{} y{}-{};", q.iter().map(|p| p.0).min().unwrap(), q.iter().map(|p| p.0).max().unwrap(), q.iter().map(|p| p.1).min().unwrap(), q.iter().map(|p| p.1).max().unwrap()); } } old.copy_from_slice(&fb); }
            println!("at {x},{z}: pixels changed, one thread {:?}, then two {:?}", &out[1..7], &out[7..]);
        }
        return;
    }
    if a.get(1).map(|s| s == "fuzz").unwrap_or(false) {
        let mut r = lumkin_core::math::Rng(a[2].parse::<u32>().unwrap() * 7919 + 1); let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), r.next(), None));
        let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut au = vec![0i16; 533]; let mut i = Input::default(); let mut saves = 0;
        if r.0 & 1 == 1 { g.setup(3, 31, 0, r.f(), r.range(-9., 9.), r.range(-9., 9.)); }
        // `fuzz SEED FRAMES REGION` plays inside one region of the wide land, and brings the pet back when it strays.
        let land = a.get(4).map(|q| &lumkin_core::lay::REGIONS[q.parse::<usize>().unwrap()]); let (mut inside, mut most) = (0u32, 0u8);
        // The painter runs on its own thread here, as it does on the Cardputer's second core.
        std::thread::spawn(|| loop { if !QUEUE.work() { std::thread::yield_now(); } });
        let mut check = vec![0u16; W * H];
        for n in 0..a[3].parse::<u32>().unwrap() {
            if n % 7 == 0 { let b = r.next(); i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [1., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 3 == 0, action: b >> 6 & 7 == 0, menu: b >> 9 & 63 == 0, back: b >> 15 & 63 == 0, shake: b >> 21 & 63 == 0, cam: 0., notes: if b >> 27 & 7 == 0 { 1 << (r.next() & 7) } else { 0 }, ch: if n % 21 == 0 { [13, 8, b'a', 200, b'z', 0][r.next() as usize % 6] } else { 0 }, tilt: [0.; 2] }; }
            if r.next() % 900 == 0 { let s = lumkin_core::game::SONGS[r.next() as usize % 5]; for q in s { g.update(0.05, &Input { notes: 1 << q, ..Default::default() }); g.update(0.05, &Input::default()); } }
            if let Some(l) = land { let (x, z, _) = g.place(); let d = (x - l.at.x).hypot(z - l.at.z); inside += (d < l.r) as u32; if n == 0 || d > l.r + 6. || n % 1500 == 1499 { let (b, q) = (r.range(0., 6.28), l.r * r.range(0.1, 0.9)); g.drop_at(1 + (r.next() % 3) as u8, r.f(), l.at.x + b.sin() * q, l.at.z + b.cos() * q); } let k = lumkin_core::lay::REGIONS.iter().position(|m| m.name == l.name).unwrap(); most = most.max(g.tale(k)); }
            g.update(r.range(0.005, 0.1), &i); if n % 5 == 0 { g.render_on(&mut fb, &mut zb, Some(&QUEUE)); if n % 50 == 0 { check.copy_from_slice(&fb); g.render(&mut fb, &mut zb); if check != fb { let mut two = vec![0u16; W * H]; let mut one = vec![0u16; W * H]; let mut out = vec![]; for _ in 0..4 { g.render(&mut one, &mut zb); out.push(one.iter().zip(&fb).filter(|(p, q)| p != q).count()); g.render_on(&mut two, &mut zb, Some(&QUEUE)); out.push(two.iter().zip(&fb).filter(|(p, q)| p != q).count()); }
                let q: Vec<_> = check.iter().zip(&fb).enumerate().filter(|(_, (p, q))| p != q).map(|(i, (p, q))| (i % W, i / W, *p, *q)).collect(); eprintln!("place {:?}, {} pixels differ: {:?}; drawn again, one thread and two in turn: {out:?}", g.place(), q.len(), &q[..q.len().min(12)]); for (n, b) in [("one", &fb), ("two", &check)] { std::fs::write(format!("../out/fuzz/{n}.raw"), b.iter().flat_map(|p| p.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); } }
                assert!(check == fb, "two-core picture differs at frame {n}"); } } g.audio(&mut au);
            assert!(g.healthy(), "bad numbers at frame {n}");
            if let Some(s) = g.take_save() { saves += 1; let mut q = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, Some(&s))); q.update(1., &Input::default()); for _ in 0..9 { q.update(0.1, &Input::default()); } q.update(0.1, &Input { jump: true, ..Default::default() }); assert_eq!((q.stats().0, q.stats().1, q.stats().2), (g.stats().0, g.stats().1, g.stats().2)); let p = Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, Some(&s)); assert!(p.healthy(), "bad place after loading at frame {n}"); let ((ax, az, open), (bx, bz, _)) = (g.place(), p.place()); assert!(!open || (ax - bx).hypot(az - bz) < if land.is_some() || g.height() > 0.3 { 1.2 } else { 0.05 }, "woke up elsewhere at frame {n}: {ax} {az} became {bx} {bz}, {} m up", g.height()); }
        }
        if let Some(l) = land { println!("{}: {}% of the time inside, story got to step {most}", l.name, inside * 100 / a[3].parse::<u32>().unwrap()); } println!("seed {} ok, {saves} saves, stats {:?}", a[2], g.stats()); return;
    }
    let dir = Arc::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf());
    // Always serves this Mac; `serve ADDRESS` also serves one more address, such as a private Tailscale one.
    let mut addrs = vec!["127.0.0.1".to_string()]; if a.get(1).map(|s| s == "serve").unwrap_or(false) { addrs.extend(a.get(2).cloned()); }
    let mut hs = vec![];
    for ad in addrs {
        let l = TcpListener::bind((ad.as_str(), 7878)).expect("cannot listen on port 7878"); println!("Lumkin simulator: http://{ad}:7878"); let dir = dir.clone();
        hs.push(std::thread::spawn(move || for s in l.incoming().flatten() { let dir = dir.clone(); std::thread::spawn(move || client(s, &dir)); }));
    }
    for h in hs { let _ = h.join(); }
}
fn client(mut s: std::net::TcpStream, dir: &std::path::Path) {
    let _ = s.set_nodelay(true); let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(20)));
    let mut buf = [0u8; 4096];
    loop {
        // Requests have no body, so one ends at the blank line.
        let mut n = 0;
        while !buf[..n].windows(4).any(|w| w == b"\r\n\r\n") { if n == buf.len() { return; } match s.read(&mut buf[n..]) { Ok(k) if k > 0 => n += k, _ => return } }
        let r = String::from_utf8_lossy(&buf[..n]).to_string();
        let url = r.split_whitespace().nth(1).unwrap_or("/").to_string();
        // The phone or browser runs the game by itself. This only hands out the page, the game, and a spare copy of the save.
        let save = dir.join("saves/lumkin.sav"); let mut extra = "";
        let (ty, body) = if url == "/game1.wasm" || url == "/game2.wasm" || url == "/game3.wasm" { extra = "Content-Encoding: gzip\r\n"; ("application/wasm", std::fs::read(dir.join(format!("target/lumkin{}.wasm.gz", &url[5..6]))).unwrap_or_default()) }
        else if url == "/save" { ("application/octet-stream", std::fs::read(&save).unwrap_or_default()) }
        else if let Some(h) = url.strip_prefix("/keep?") {
            let b: Option<Vec<u8>> = (h.len() == SAVE_LEN * 2 && h.is_ascii()).then(|| (0..SAVE_LEN).filter_map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()).collect());
            if let Some(b) = b.filter(|b| b.len() == SAVE_LEN) { let _ = std::fs::write(&save, b); } ("text/plain", vec![]) }
        else if url == "/" || url.starts_with("/?") { ("text/html", include_str!("page.html").as_bytes().to_vec()) } else { ("text/plain", vec![]) };
        if s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{extra}\r\n", body.len()).as_bytes()).is_err() || s.write_all(&body).is_err() { return; }
    }
}

fn new_game(seed: u32) -> Box<Game> { Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), seed, None)) }
