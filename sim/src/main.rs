//! Mac simulator: plays in a browser at http://localhost:7878, or renders scripted scenes to PNG with `shots`.
mod tour; mod ground; mod tune; mod shop; mod lines; mod rude;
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
        // path:CAN,OPEN,DONE (hex): what has been learned, which ways in are open, whose stories are told. up:Y puts the pet that high above the middle.
        if k == "path" { let q: Vec<u16> = v.split(',').map(|x| u16::from_str_radix(x, 16).unwrap()).collect(); g.setup_path(q[0], q[1] as u8, q[2] as u8); continue; }
        if k == "up" { g.setup_up(v.parse().unwrap()); continue; }
        if k == "mope" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_mope(q[0], q[1], q[2] as u8); continue; }
        // What has been learned, which lands are open, which stories are done; riding Gale; the crank; the camera somewhere else for one picture; how the pet stands.
        if k == "detail" { g.setup_detail(v.parse().unwrap()); continue; } if k == "ride" { g.setup_ride(v == "1"); continue; } if k == "crank" { g.setup_crank(); continue; } if k == "eye" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); let f = lumkin_core::math::v3; g.setup_eye(f(q[0], q[1], q[2]), f(q[3], q[4], q[5])); continue; }
        // Turn the pet and the camera to a point; walk (or ride) to one by the arrow keys, 12 seconds at most, holding `j` or `e` if given; the season.
        if k == "face" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_look(q[0], q[1]); g.update(0.033, &Input::default()); continue; } if k == "season" { g.setup_season(v.parse().unwrap()); continue; }
        if k.starts_with("go") { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); for _ in 0..(q.get(2).unwrap_or(&12.) * 30.) as u32 { let (x, z, _) = g.place(); if (x - q[0]).hypot(z - q[1]) < 0.7 { break; } let mut i = g.steer(q[0], q[1]); if k.contains('j') { i.jump = true; } if k.contains('e') { i.action = true; } g.update(1. / 30., &i); g.render(&mut fb, &mut zb); } continue; }
        if k == "tell" { println!("{v}: {:?} {:?} {} eye {:?} look {:?}", g.place(), g.path_state(), g.feet(), { let e = g.eye(); (e.x, e.y, e.z) }, { let e = g.eye_look(); (e.x, e.y, e.z) }); continue; }
        // Story states for pictures: `thru:LAND,SECONDS` a way in that has just opened, `back:LAND,SECONDS` one that has just turned us back,
        // `nut:1`, `shine:SECONDS`, `turn:YAW` the view, `eye:x,y,z,x,y,z` the camera and what it looks at (just before `shot`), `walk:x,z,SECONDS`, `season:N`.
        if matches!(k, "thru" | "back" | "nut" | "boom" | "shine" | "turn" | "walk") { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); let p = &mut g.path; match k {
            "thru" => { p.open |= 1 << q[0] as u8; p.thru = q[0] as u8; p.thru_t = q[1]; g.setup_thru(); } "back" => { p.back = q[0] as u8; p.back_t = q[1]; }
            "nut" => { p.nut = q[0] as u8; p.fuse = 2.4; } "boom" => g.setup_boom(q[0]), "shine" => p.shine = q[0], "turn" => g.setup_turn(q[0]),
            _ => { println!("walked there: {}", g.walk_to(lumkin_core::math::v3(q[0], 0., q[1]), 0.5, q[2])); } } continue; }
        // bush:N,DISTANCE,ANGLE,GROWN puts the pet so far from a berry bush, on that side, facing it, with all of them this ripe.
        if k == "bush" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_bush(q[0] as usize, q[1], q[2], q[3]); g.update(0.033, &Input::default()); continue; }
        // aim:N, right before `shot`: the camera as it is, but a little to the side and looking at bush N, so that the pet is not in front of it.
        if k == "aim" { let c = lumkin_core::lay::BUSHES[v.parse::<usize>().unwrap()]; let e = g.eye(); let d = lumkin_core::math::v3(c.x - e.x, 0., c.z - e.z).norm(); let f = lumkin_core::math::v3; g.setup_eye(f(e.x + d.x * 5.4 + d.z * 1.5, e.y, e.z + d.z * 5.4 - d.x * 1.5), f(c.x, g.world.floor(c.x, c.z) + 0.8, c.z)); continue; }
        // hungry:0.2 sets how full the pet is.
        if k == "hungry" { g.setup_hungry(v.parse().unwrap()); continue; }
        if k == "tutor" { println!("tutor: {:?}, songs {}, said '{}'", g.tutor_state(), g.stats().1, g.said()); continue; }
        // speech:N has somebody say something as long as a box can hold: 0 the Keeper, 1 Miss Fern, 2 Mr Moss, 3 Pip.
        if k == "speech" { let n = v.parse().unwrap(); g.setup_speech(n, &["What a peculiar evening! The meadow murmurs, the lamp is stubborn, and somebody has borrowed my best hat.", "Hold E, @, and listen. No? Then have a look at the map: TAB."]); continue; }
        // hear: E until nobody speaks any more.
        if k == "hear" { g.hear_out(); continue; }
        if k == "duel" { g.setup_duel(); continue; }
        // end:PART,SECONDS,DONE puts the story at its ending (see `setup_end`); film:NAME,FROM,STEP,COUNT saves one picture every STEP seconds of play.
        if k == "end" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_end(q[0] as u8, q[1], q.get(2).map_or(0xfe, |d| *d as u8)); g.update(0.01, &Input::default()); continue; }
        if k == "visit" { g.setup_visit(v.parse().unwrap()); g.update(0.01, &Input::default()); continue; }
        if k == "hold" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); for _ in 0..(q[1] * 30.) as u32 { g.update(1. / 30., &Input { notes: 1 << q[0] as u8, ..Default::default() }); } println!("held: {:?}", g.end_state()); continue; }
        if k == "film" { let q: Vec<&str> = v.split(',').collect(); let step: f32 = q[1].parse().unwrap(); for n in 0..q[2].parse::<u32>().unwrap() { g.render(&mut fb, &mut zb); worst = worst.max(g.tris); println!("{}{n:02}: {} triangles {:?}", q[0], g.tris, g.end_state()); png(&format!("{dir}/{}{n:02}.png", q[0]), &fb, if W > 240 { 1 } else { 3 }); for _ in 0..(step * 30.) as u32 { g.update(1. / 30., &Input::default()); } } continue; }
        if k == "answer" { for _ in 0..v.parse::<u32>().unwrap() { if let Some(n) = g.duel_answer() { g.update(0.033, &Input { notes: 1 << n, ..Default::default() }); } for _ in 0..4 { g.update(0.033, &Input::default()); } } println!("{:?}", g.fun_state()); continue; }
        if k == "snack" { println!("race {v}: ate, tummy grew, still racing, talked and still racing = {:?}", g.try_race_snack(v.parse().unwrap())); continue; }
        if k == "race" { let r = g.try_race(v.parse().unwrap()); println!("race {v}: {:.1} seconds, gate {} (99 is finished)", r.0, r.1); continue; }
        if k == "fluff" { g.setup_fluff(v.parse().unwrap()); continue; } if k == "told" { for x in g.tales.t.iter_mut() { *x = 100.; } continue; }
        if k == "grow" { g.setup_growing(v.parse().unwrap()); continue; }
        if k == "cocoon" { let to: f32 = v.parse().unwrap(); while (0. ..to).contains(&g.cocoon_time()) { g.update(1. / 30., &Input::default()); g.render(&mut fb, &mut zb); worst = worst.max(g.tris); } continue; }
        // own: hats, hat worn, wings and trails, colour worn, trail worn, for the house, plant, lamp, then tens of bells paid for fountain, lanterns, swing. stand:x,z in a room.
        if k == "own" { let q: Vec<u8> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.setup_owned(q.try_into().unwrap()); continue; }
        if k == "stand" { let q: Vec<f32> = v.split(',').map(|x| x.parse().unwrap()).collect(); g.stand(q[0], q[1]); g.update(0.033, &Input::default()); continue; }
        if k == "in" { g.setup_room(v.parse().unwrap()); continue; }
        // battery:PERCENT, as the Cardputer would set it; 255 is unknown.
        if k == "battery" { g.battery = v.parse().unwrap(); continue; }
        if k == "is" { println!("{v}: coins, step, surprise, bells = {:?}", g.progress()); continue; }
        let mut i = Input::default();
        for c in k.trim_start_matches("wait").chars() { match c { 'u' => i.y = 1., 'd' => i.y = -1., 'l' => i.x = -1., 'r' => i.x = 1., 'j' => i.jump = true, 'e' => i.action = true, 't' => i.menu = true, '1'..='5' => i.notes |= 1 << (c as u8 - b'1'), 'b' => i.notes |= 0x80, '[' => i.cam = -1., ']' => i.cam = 1., _ => {} } }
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
        use lumkin_core::game::shop::{LANTERNS, ROCKETS, SITES};
        for (k, s) in SITES.iter().enumerate() { see(format!("{} sign", s.name), s.sign.x, s.sign.z); if k == 1 { continue; } /* The lanterns are looked at one by one. */ for a in 0..8 { let t = a as f32 * 0.785; see(format!("{} side {a}", s.name), s.at.x + 1.5 * t.cos(), s.at.z + 1.5 * t.sin()); } }
        for (k, l) in LANTERNS.iter().enumerate() { see(format!("lantern {k}"), l.0, l.1); } see("rocket box".into(), ROCKETS.x, ROCKETS.z);
        println!("{bad} unreachable places");
        if a.get(2).is_some() { let mut v = vec![]; for i in -32..=32 { for j in -32..=32 { let (x, z) = (i as f32 * 0.5, j as f32 * 0.5); let (mut lo, mut hi, mut free) = (9f32, -9f32, true);
            for r in [0.6f32, 1.4, 2.2, 2.9] { for k in 0..12 { let t = k as f32 * 0.5236; let (px, pz) = (x + r * t.cos(), z + r * t.sin()); let mut p = v3(px, 0., pz); w.collide(&mut p); if (p.x - px).hypot(p.z - pz) > 0.01 || wet(px, pz, 0.3) || w.ground(px, pz).is_none() { free = false; } let y = w.floor(px, pz); if r < 2.3 { lo = lo.min(y); hi = hi.max(y); } } }
            for c in CURIOS { if (c.0.0 - x).hypot(c.0.1 - z) < 2.4 { free = false; } } for s in SPARKS { if (s.0 - x).hypot(s.2 - z) < 2.4 { free = false; } } for c in GIFTS.iter().chain(&HOLES).chain(&CHESTS) { if (c.x - x).hypot(c.z - z) < 2.8 { free = false; } }
            if free { v.push((hi - lo, x, z)); } } }
            v.sort_by(|a, b| a.0.total_cmp(&b.0)); for q in v.iter().take(30) { print!("({:.1},{:.1}) rise {:.2}  ", q.1, q.2, q.0); } println!(); for h in &lumkin_core::homes::HOUSES { let y = |a: f32, b: f32| w.floor(h.at.x + a, h.at.z + b); println!("house {:?}: {:.2} {:.2} {:.2} {:.2} centre {:.2}", (h.at.x, h.at.z), y(-1.5, -1.5), y(1.5, -1.5), y(-1.5, 1.5), y(1.5, 1.5), y(0., 0.)); } }
        return;
    }
    // steps: how many instructions `update` takes on this Mac in the Playdate's test scenes.
    if a.get(1).map(|s| s == "steps").unwrap_or(false) { for (hour, at, to) in [(0.3f32, [5.8f32, 2.4f32], [0f32, 0f32]), (0.3, [10., 8.], [-12., -2.]), (0.8, [-5.5, 0.8], [2.2, 11.4]), (0.3, [2.6, 9.6], [2.2, 11.4])] {
        let mut g = new_game(7); g.setup(3, 31, 5, hour, at[0], at[1]); g.setup_look(to[0], to[1]); let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); g.render(&mut fb, &mut zb); for _ in 0..40 { g.update(1. / 30., &Input::default()); }
        if a.get(2).is_some() { for _ in 0..30_000 { g.setup(3, 31, 5, hour, at[0], at[1]); g.setup_look(to[0], to[1]); for k in 0..240 { g.update(1. / 30., &Input { y: (k > 120) as u8 as f32, ..Default::default() }); } } }
        let a = tune::instructions(); for _ in 0..100 { g.update(1. / 30., &Input::default()); } let still = tune::instructions() - a; let a = tune::instructions(); for _ in 0..100 { g.update(1. / 30., &Input { y: 1., ..Default::default() }); } println!("at {at:?}: {} instructions standing, {} walking", still / 100, (tune::instructions() - a) / 100); } return; }
    // same: one number for minutes of sound, and one each for whole stories played (with their sound): any change to them shows. same sound: only the first.
    if a.get(1).map(|s| s == "same").unwrap_or(false) {
        println!("sound {:016x}", tune::hash()); if a.get(2).is_some() { return; } use lumkin_core::game::player::Player;
        let mut all = vec![]; for (s, mode) in [(1u32, "arrow"), (2, "child"), (3, "off"), (4, "spend"), (5, "child"), (6, "off")] { all.push(std::thread::Builder::new().stack_size(1 << 26).spawn(move || { let mut p = Player::new(s, wake); p.g.mute = false; if mode == "off" { p.power = std::env::var("CUT").ok().and_then(|v| v.parse().ok()).unwrap_or(900); } p.spender = mode == "spend"; p.hatch(); let ok = if mode == "arrow" { p.to_the_end(400.) } else { p.impatient(400.) }; for _ in 0..9000 { p.tick(Input::default()); } format!("story {s} {mode} {ok} {} {:016x}", p.frames, p.trace) }).unwrap()); }
        for t in all { println!("{}", t.join().unwrap()); } return;
    }
    if a.get(1).map(|s| s == "lines").unwrap_or(false) { lines::run(a.get(2).is_some_and(|s| s == "all"), |s| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), s, None))); return; }
    if a.get(1).map(|s| s == "rude").unwrap_or(false) { rude::run(a.get(2).is_some_and(|s| s == "all"), |s| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), s, None))); return; }
    if a.get(1).map(|s| s == "tune").unwrap_or(false) { tune::run(a.get(2).map(|s| s.as_str())); return; }
    // home [all]: what a frame costs at home and on the old isle, with nothing bought or with everything.
    if a.get(1).map(|s| s == "home").unwrap_or(false) { tour::home(|| new_game(7), |g| if a.get(2).is_some_and(|s| s == "all") { g.setup_owned([31, 5, 31, 3, 1, 63, 7, 1, 15, 10, 8]); }); return; }
    // The save key: says so only once the save is stored, everywhere but in a name, and never touches the game itself.
    if a.get(1).map(|s| s == "savekey").unwrap_or(false) {
        let mk = |b: Option<&[u8; lumkin_core::SAVE_LEN]>| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, b)); let dt = 1. / 30.; let mut bad = 0; let mut tell = |ok: bool, s: &str| { bad += !ok as u32; println!("{} {s}", if ok { "ok  " } else { "BAD " }); };
        let key = |g: &mut Game, ch: u8| { g.update(dt, &Input { ch, ..Default::default() }); g.update(dt, &Input::default()); }; let calm = |g: &mut Game| { for _ in 0..60 { g.update(dt, &Input::default()); g.take_save(); } };
        let mut g = mk(None); key(&mut g, b'k'); tell(g.take_save().is_none() && g.save_words() == "Nothing to save yet", "on the title without a pet: nothing to save");
        for (page, room) in [(0u8, 0u8), (1, 0), (2, 0), (5, 0), (0, 2)] { let mut g = mk(None); g.setup(3, 31, 5, 0.3, 5.8, 2.4); if room > 0 { g.setup_room(room - 1); } calm(&mut g); for _ in 0..8 { if g.page_is() == page { break; } g.update(dt, &Input { menu: true, ..Default::default() }); g.update(dt, &Input::default()); }
            let at = g.place(); g.update(dt, &Input { ch: b'k', ..Default::default() }); let early = g.save_words(); let s = g.take_save(); let wait = g.save_words(); let once = g.take_save().is_none(); g.saved(true); let said = g.save_words();
            let same = s.map_or(false, |s| { let q = mk(Some(&s)); let (a, b) = (q.stats(), g.stats()); (a.0, a.1, a.2) == (b.0, b.1, b.2) }); for _ in 0..170 { g.update(dt, &Input::default()); }
            tell(g.page_is() == page && early == "Saving..." && wait == "Saving..." && once && said == "Saved! OK to turn off" && same && g.save_words() == "" && { let p = g.place(); (p.0 - at.0).hypot(p.1 - at.1) < 0.05 }, &format!("page {page}, room {room}: stored once, then said so")); }
        let mut g = mk(None); g.setup(3, 31, 5, 0.3, 5.8, 2.4); calm(&mut g); key(&mut g, b'K'); g.take_save(); g.saved(false); tell(g.save_words() == "Not saved! Press K again", "a failed save is owned up to"); key(&mut g, b'k'); tell(g.take_save().is_some(), "and K tries again"); g.saved(true); calm(&mut g); g.saved(true); tell(g.save_words() != "Not saved! Press K again", "an ordinary save says nothing");
        println!("{bad} wrong"); return;
    }
    if a.get(1).map(|s| s == "tour").unwrap_or(false) { tour::run(|| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None))); return; }
    if a.get(1).map(|s| s == "stages").unwrap_or(false) { tour::stages(|| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None))); return; }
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
    if a.get(1).map(|s| s == "idle").unwrap_or(false) { for (x, z) in [(3., 3.), (-4., 8.), (8., 30.), (0., 24.), (-30., 34.), (30., -12.), (-20., -22.), (11.8, 50.8), (-12., 0.)] { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); let (x, z) = lumkin_core::lay::now(x, z).unwrap_or((x, z)); g.setup(3, 31, 127, 0.3, x, z); let mut o = vec![]; for _ in 0..5 { g.rest(3.); let p = g.place(); o.push(((p.0 - x).hypot(p.1 - z) * 100.).round() / 100.); } println!("standing still at {x},{z}: moved {o:?} m after 3, 6, 9, 12, 15 s"); } return; }
    // Every sight on the roads: can one walk up to it, is it dry and off the road, does it pay once, and is it remembered?
    if a.get(1).map(|s| s == "sights").unwrap_or(false) { use lumkin_core::lay::{to_road, SIGHTS}; let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); let mut bad = 0;
        for (k, c) in SIGHTS.iter().enumerate() { let ok = g.try_sight(k); let near = SIGHTS.iter().enumerate().filter(|(j, d)| *j != k && ((d.x - c.x).powi(2) + (d.z - c.z).powi(2)).sqrt() < 6.).count(); let wet = lumkin_core::world::wet(c.x, c.z, 0.9); if !ok || wet || near > 0 { bad += 1; } println!("sight {k:2} at {:6.1},{:6.1} faces {:?} {}{}{}", c.x, c.z, to_road(k), if ok { "ok" } else { "NOT FOUND OR NOT PAID ONCE" }, if wet { " WET" } else { "" }, if near > 0 { " CROWDED" } else { "" }); }
        println!("{bad} wrong"); std::process::exit((bad > 0) as i32); }
    if a.get(1).map(|s| s == "mope").unwrap_or(false) { let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); println!("mope (bells before, beside it, after its tune, came and sighed, pet moved m, gap m): {:?}", g.try_mope()); return; }
    // islet: who can reach the islet with the fifth song, by age and with or without Feather Air.
    if a.get(1).map(|s| s == "islet").unwrap_or(false) { use lumkin_core::game::player::Player; for stage in 1..=3 { for (songs, what) in [(7, "no Feather Air"), (15, "Feather Air")] { let n = (1..=4).filter(|k| Player::new(*k, wake).gets_to_islet(stage, songs)).count(); println!("stage {stage}, {what}: {n} of 4 got there"); } } return; }
    // story SEED [arrow|any|save|child|off] [MANY] [all|pics]: the tireless player goes from the egg to the end of the story. `arrow` follows the gold arrow alone and prints every line;
    // `any` does odd things first, a few or many, and then follows the arrow; `save` does so too, and saves and loads at every step;
    // `child` mixes odd things in to the very end; `off` does so too, and switches the game off and on at any moment, every half a minute or so (CUT=1800: every minute; in steps of a thirtieth of a second).
    if a.get(1).map(|s| s == "story" || s == "robot").unwrap_or(false) {
        use lumkin_core::game::player::Player; let seed: u32 = a.get(2).map_or(1, |s| s.parse().unwrap()); let mode = a.get(3).map_or("arrow", |s| s.as_str()); let many: u32 = a.get(4).map_or(1, |s| s.parse().unwrap()); let mut lost = 0; let mut bells: Vec<u32> = vec![]; let mut left: Vec<(u16, u8, u32, u32)> = vec![]; let t = std::time::Instant::now(); let (mut mins, mut helped) = (0., 0); let mut all = std::collections::BTreeMap::new(); let mut odd = std::collections::BTreeMap::new();
        for s in seed..seed + many {
            let mut p = Player::new(s, wake); p.say_all = many == 1; p.reload = mode == "save"; #[cfg(feature = "mono")] if std::env::var("PADS").is_ok() { p.pads = Some(lumkin_core::pad::Pad::NEW); } if mode == "off" { p.power = std::env::var("CUT").ok().and_then(|v| v.parse().ok()).unwrap_or(900); } if a.get(5).map_or(false, |s| s == "pics") { std::fs::create_dir_all("shots/story").unwrap(); p.eye = Some(look); } p.hatch(); if !matches!(mode, "arrow" | "child" | "spend") { for _ in 0..[0, 5, 15, 40, 100, 200][s as usize % 6] { p.any(); } } let from = p.minutes();
            p.spender = mode == "spend"; let ok = if mode == "child" || mode == "off" || mode == "spend" { p.impatient(400.) } else { p.to_the_end(400.) }; lost += !ok as u32; let o = p.g.owned(); if mode == "spend" { left.push((p.got, p.g.progress().3, o[0].count_ones() + o[2].count_ones() + o[5].count_ones(), o[8] as u32 + o[9] as u32 + o[10] as u32)); } mins += p.minutes() - from; for (k, n) in p.earned.iter().chain([&p.got]).enumerate() { if k == bells.len() { bells.push(0); } bells[k] += *n as u32; } helped += p.helped; for l in p.lines() { *all.entry(l.clone()).or_insert(0) += 1; } for c in &p.cut { *odd.entry(c.clone()).or_insert(0) += 1; }
            if many == 1 || !ok || !p.trouble.is_empty() { println!("seed {s}: {} after {:.0} minutes of play ({from:.0} of them odd ones), lifted {} times", if ok { "THE END" } else { "NOT FINISHED" }, p.minutes(), p.helped); for t in p.trouble.iter().take(4) { println!("    {t}"); } println!("    order: {}", p.order.join(" ")); }
        }
        println!("{} of {many} stories played to the end, {:.0} minutes each by the arrow, lifted {helped} times in all, in {:.0} s", many - lost, mins / many as f32, t.elapsed().as_secs_f32());
        if !left.is_empty() { println!("(bells earned, left, things bought of 16, tens of bells given of 33): {left:?}"); }
        if many == 1 { println!("bells earned after each 10 minutes: {bells:?}"); }
        if a.get(5).map_or(false, |s| s == "all") { for (l, n) in &all { println!("{n:5} {l}"); } } let mut v: Vec<_> = odd.iter().filter(|q| many == 1 || *q.1 > many as i32 / 4).collect(); v.sort_by_key(|q| -*q.1); for (l, n) in v.iter().take(40) { println!("{n:5} {l}"); }
        return;
    }
    // keep [FILES]: every bit of the story survives a save, a finished land comes back finished, and saves from before the story go on to the end.
    // Files are single saves of 96 bytes, or of 64 as they once were, or save areas of 8 KB with two slots.
    if a.get(1).map(|s| s == "keep").unwrap_or(false) {
        use lumkin_core::game::player::{self, Player}; let (n, lost) = player::try_bits(wake); println!("{n} saves with every bit set: {}", if lost.is_empty() { "all came back" } else { "SOME LOST" }); for l in &lost { println!("  {l}"); } let mut wrong = lost.len();
        let mut p = Player::new(5, wake); p.hatch(); if !p.to_the_end(400.) { println!("the story did not end"); wrong += 1; } let bad = p.try_after(); println!("after the end, switched off and on: {}", if bad.is_empty() { "all seven lands as they were" } else { "DIFFERENT" }); for b in &bad { println!("  {b}"); } wrong += bad.len();
        for f in &a[2..] {
            let all = std::fs::read(f).unwrap(); let name = f.rsplit('/').next().unwrap(); let saves: Vec<[u8; SAVE_LEN]> = saves_in(&all).into_iter().map(|s| s.1).collect(); assert!(!saves.is_empty(), "{name}: not a Lumkin save");
            for (k, b) in saves.iter().enumerate() { let (mut p, bad) = Player::old(b, wake); let first = p.state(); let ok = p.to_the_end(400.); wrong += (!ok || !bad.is_empty()) as usize; println!("{name} {k}: {}{}, {} after {:.0} minutes", if bad.is_empty() { "kept everything" } else { "LOST" }, bad, if ok { "went on to THE END" } else { "STUCK" }, p.minutes()); println!("    began with {}", first.split(" room").next().unwrap()); for t in p.trouble.iter().take(4) { println!("    {t}"); } }
        }
        let (t, what) = Player::try_parked(wake); println!("Gale steps aside from doors, stones and people within {t:.0} s (slowest: {what})"); wrong += (t > 20.) as usize;
        println!("{wrong} wrong"); return;
    }
    // Growing up, from the first tuft to the good mornings.
    if a.get(1).map(|s| s == "cocoon").unwrap_or(false) {
        use lumkin_core::{math::v3, game::{cocoon::*, path as p}}; let dt = 1. / 30.; let mut bad = 0; let mut say = |ok: bool, what: String| { bad += !ok as u32; println!("{} {what}", if ok { "ok  " } else { "BAD " }); };
        let can = p::SOFT | p::GALE | p::SUN | p::TRIED; let none = Input::default(); let fluff = |g: &Game| g.path_state().3; let stage = |g: &Game| g.path_state().4;
        // The tufts, one after another on foot: running must never get one, tiptoeing always.
        let mut g = new_game(5); g.setup(2, 31, 0, 0.3, -34., 42.); g.setup_path(can, 0x2c, 0x2c);
        for k in 0..3usize { let c = TUFT_AT[k]; let there = g.walk_to(c, 1., 25.); let mut ran = 0; for f in 0..150 { let mut i = g.steer(c.x, c.z); if f % 50 > 36 { i.x = -i.x; i.y = -i.y; } g.update(dt, &i); ran = ran.max(fluff(&g)); }
            say(there && ran as usize == k, format!("tuft {k}: running reaches the thistle and gets nothing (has {ran})")); let mut secs = 0.; while fluff(&g) as usize == k && secs < 25. { let (x, z, _) = g.place(); let mut i = if (x - c.x).hypot(z - c.z) > 0.6 { g.steer(c.x, c.z) } else { none }; i.action = true; g.update(dt, &i); secs += dt; }
            say(fluff(&g) as usize == k + 1, format!("tuft {k}: tiptoeing gathers it after {secs:.1} s: {}", g.said())); }
        // The places are free of trees, water and other things that E would do, and Gale does not bring one the fluff.
        for k in 0..3usize { let c = TUFT_AT[k]; let mut g = new_game(5); g.setup(2, 31, 0, 0.3, c.x, c.z); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(k as u8); let mut hint = 0; let mut push = 0f32; for i in 0..12 { let a = i as f32 * 0.5236; let (x, z) = (c.x + 1.3 * a.sin(), c.z + 1.3 * a.cos()); let mut q = v3(x, 0., z); g.world.collide(&mut q); push = push.max((q.x - x).hypot(q.z - z)); hint += g.busy_at(x, z) as u32; } say(push < 0.01 && hint == 0, format!("tuft {k}: free all round (pushed {push:.2}, {hint} of 12 spots have something else for E)"));
            let mut g = new_game(5); g.setup(2, 31, 0, 0.3, c.x + 3., c.z + 1.); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(k as u8); g.setup_ride(true); let near = g.walk_to(c, 1., 12.); for _ in 0..60 { g.update(dt, &none); } let rode = fluff(&g) as usize; g.press_e(); let mut secs = 0.; while fluff(&g) as usize == k && secs < 25. { let (x, z, _) = g.place(); let mut i = if (x - c.x).hypot(z - c.z) > 0.6 { g.steer(c.x, c.z) } else { none }; i.action = true; g.update(dt, &i); secs += dt; } say(near && rode == k && fluff(&g) as usize == k + 1, format!("tuft {k}: not on Gale's back, but after hopping off, in {secs:.1} s")); }
        // At the tower too soon: it says what is missing, and the tune only makes the lamp flicker once more.
        for (what, n, tummy, energy, want) in [("no fluff", 1u8, 1f32, 1f32, "nothing to spin"), ("hungry", 3, 0.3, 1., "stomach murmurs"), ("sleepy", 3, 1., 0.3, "eyes fall shut"), ("ready", 3, 1., 1., "Round")] {
            let mut g = new_game(6); g.setup(2, 31, 0, 0.3, -1.5, -3.2); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(n); g.setup_body(tummy, energy); let near = g.walk_to(lumkin_core::world::TOWER, 2.4, 8.); g.press_e(); let l = g.said().to_string(); say(near && l.contains(want), format!("at the tower, {what}: {l}"));
            if n == 1 { for q in lumkin_core::game::SONGS[2] { for _ in 0..4 { g.update(dt, &Input { notes: 1 << q, ..none }); } for _ in 0..3 { g.update(dt, &none); } } say(g.watched() && stage(&g) == 2 && fluff(&g) == 1, format!("the lamp's tune again: {}", g.said())); } }
        // TAB and the letters warm the cocoon as well, and never put the map in front of it.
        { let mut g = new_game(6); g.setup(2, 31, 0, 0.3, -1.5, -3.2); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(3); g.setup_growing(0); while g.cocoon_time() < 6. { g.update(dt, &none); } let mut ok = true; for n in 0..12 { let t = g.cocoon_time(); let i = match n % 4 { 0 => Input { menu: true, ..none }, 1 => Input { back: true, ..none }, 2 => Input { ch: b'q', ..none }, _ => Input { shake: true, ..none } }; g.update(dt, &i); ok &= g.cocoon_time() > t + dt + 0.05 && g.watched(); g.update(dt, &none); } say(ok, "TAB, back, a letter and a shake all warm it, no map".into()); }
        // The cocoon, left alone, pressed now and then, and mashed.
        for (what, every) in [("left alone", 0u32), ("a key every second", 30), ("keys mashed", 5)] {
            let mut g = new_game(6); g.setup(2, 31, 0, 0.62, -1.5, -3.2); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(3); let near = g.walk_to(lumkin_core::world::TOWER, 2.4, 8.); g.press_e(); let began = g.cocoon_time() >= 0.; let mut n = 0u32; let mut early = false;
            while g.cocoon_time() >= 0. && n < 3000 { let i = Input { jump: every > 0 && n % every == 0, ..none }; g.update(dt, &i); n += 1; early |= g.cocoon_time() < 40. && g.cocoon_time() >= 0. && stage(&g) == 3; }
            let secs = n as f32 * dt; for _ in 0..30 { g.update(dt, &none); } let y = g.height(); say(near && began && !early && (30. ..52.).contains(&secs) && stage(&g) == 3 && fluff(&g) == 0 && y.abs() < 0.1, format!("cocoon, {what}: {secs:.1} s, then grown, standing on the ground ({y:.2})")); }
        // Any keys at all, the map and the song book too; each moment is drawn twice, with one painter and with two, and must look the same.
        std::thread::spawn(|| loop { if !QUEUE.work() { std::thread::yield_now(); } });
        let (mut fb, mut zb, mut two, mut most) = (vec![0u16; W * H], vec![0u16; W * H], vec![0u16; W * H], 0); for seed in 0..6u32 { let mut r = lumkin_core::math::Rng(seed * 977 + 5); let mut g = new_game(seed); g.setup(2, 31, 0, r.f(), -1.5, -3.2); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(3); g.setup_growing(0); let (mut same, mut n) = (true, 0u32);
            while g.cocoon_time() >= 0. && n < 4000 { let b = r.next(); let i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [0., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 7 == 0, action: b >> 7 & 7 == 0, menu: b >> 10 & 63 == 0, back: b >> 16 & 63 == 0, shake: b >> 22 & 63 == 0, notes: if b >> 28 == 0 { 1 << (r.next() % 5) } else { 0 }, ..none }; g.update(r.range(0.01, 0.1), &i); n += 1;
                if n % 9 == 0 { g.render(&mut fb, &mut zb); most = most.max(g.tris); g.render_on(&mut two, &mut zb, Some(&QUEUE)); same &= fb == two; } }
            say(same && g.healthy() && stage(&g) == 3 && fluff(&g) == 0, format!("any keys, seed {seed}: grown after {n} steps, pictures the same {same}")); }
        println!("most triangles in a picture of the cocoon: {most}");
        // The power goes in the middle of it.
        for at in [2f32, 12., 24., 40., 43.] {
            let mut g = new_game(8); g.setup(2, 31, 0, 0.3, -1.5, -3.2); g.setup_path(can, 0x2c, 0x2c); g.setup_fluff(3); g.setup_growing(0); while g.cocoon_time() < at { g.update(dt, &none); }
            let s = g.snapshot().unwrap(); let mut q = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, Some(&s))); q.update(1., &none); for _ in 0..9 { q.update(0.1, &none); } q.update(0.1, &Input { jump: true, ..none }); q.update(0.1, &none);
            if at < 41.6 { let had = fluff(&q); let small = stage(&q) == 2 && had == 3; q.walk_to(lumkin_core::world::TOWER, 2.4, 12.); q.press_e(); say(small && q.cocoon_time() >= 0., format!("power gone at {at} s: still small, {had} tufts, and it can be started again")); } else { let near = q.walk_to(v3(-1.7, 0., -2.7), 1.7, 12.); for _ in 0..4 { q.update(dt, &none); } q.press_e(); say(near && stage(&q) == 3 && fluff(&q) == 0 && !q.wants_cocoon() && q.said().contains("big one"), format!("power gone at {at} s: already grown, and still greeted: {}  (there {near}, stage {}, fluff {}, wants {})", q.said(), stage(&q), fluff(&q), q.wants_cocoon())); }
        }
        // Grown before this story: no cocoon asked for.
        let mut g = new_game(9); g.setup(3, 31, 127, 0.3, 0., 3.); g.setup_path(p::GALE | p::GLIDE | p::FLY, 0, 0); g.update(dt, &none); say(!g.wants_cocoon() && !g.may_try(), "an old grown pet needs no cocoon".into());
        // A happy line from everyone, once each.
        let mut heard: Vec<String> = vec![]; for (who, room, x, z) in [("Miss Fern", 1u8, -9., 0.), ("Mr Moss", 0, 7.6, 11.), ("Pip", 2, 0., 0.), ("the Keeper", 0, -1.7, -2.7), ("Gale", 9, 0., 0.), ("Crumb", 0, -29.8, 46.8), ("Mallow", 0, -42.13, 39.56), ("Tuft", 0, -36.85, 50.11), ("Bodkin", 0, -33.2, 33.75), ("Ollo", 0, 34.2, 9.4), ("Nana Burr", 0, -44.9, 5.5)] { let (x, z) = lumkin_core::lay::now(x, z).unwrap();
            let mut g = new_game(10); g.setup(3, 31, 127, 0.3, x, z + 1.4); g.setup_path(can, 0x2c, 0x2c); g.setup_quest(6, 0, 1, 0, 5); g.setup_growing(2); let mut at = false;
            if room == 9 { g.setup_ride(false); at = true; } else if room > 0 { g.setup_room(room - 1); let c = if room == 1 { lumkin_core::homes::FERN } else { lumkin_core::homes::PIP }; for _ in 0..90 { let (px, pz, _) = g.place(); if (px - c.x).hypot(pz - c.z) < if room == 1 { 1.4 } else { 2.2 } { at = true; break; } let mut i = g.steer(c.x, c.z); i.action = false; g.update(dt, &i); } } else { at = g.walk_to(v3(x, 0., z), 1.7, 6.); }
            for _ in 0..4 { g.update(dt, &none); } g.press_e(); let l = g.said().to_string(); let new = !heard.contains(&l) && l.len() > 8; heard.push(l.clone()); for _ in 0..4 { g.update(dt, &none); } g.press_e(); say(at && new, format!("{who}: {l:42} then: {}", g.said())); }
        println!("{bad} wrong"); return;
    }
    // shop [OLD SAVES]: everything golden bells can do.
    if a.get(1).map(|s| s == "shop").unwrap_or(false) { let old: Vec<_> = a[2..].iter().flat_map(|f| saves_in(&std::fs::read(f).unwrap())).collect(); shop::shop(&old); return; }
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
    if a.get(1).map(|s| s == "ground").unwrap_or(false) { ground::run(new_game); return; }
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
    // `barge`: an impatient player at the five walls. Runs, jumps, flies and gallops at every side of them without the skill, then from inside tries every side to get out.
    if a.get(1).map(|s| s == "barge").unwrap_or(false) {
        use lumkin_core::{game::path::{self as p, GATE}, lay::REGIONS}; let mut bad = 0;
        let how = |f: u32, m: usize, i: &mut Input| match m { 1 => i.jump = f % 9 < 4, 2 => i.jump = f % 70 > 3, 3 => { i.action = f % 11 < 5; i.jump = f % 50 < 4; } 4 => i.jump = f % 40 < 20, 5 => i.notes = 1 << (f / 30 % 5), _ => {} };
        for k in [3usize, 4, 5, 6, 7] { let c = REGIONS[k].at; let r = REGIONS[k].r + p::RIM; let skill = [0, 0, 0, p::SUN, p::BOOM, p::SOFT, p::HUM, p::HUM][k];
            for (m, what) in ["running", "hopping", "flying", "mashing E", "galloping", "playing notes"].into_iter().enumerate() { let (mut got, mut tries, mut opened, mut lost) = (vec![], 0, 0, 0); let mut told = 0; for side in 0..48 { for dt in [1. / 30., 0.09f32] { let t = side as f32 * std::f32::consts::TAU / 48.; let (x, z) = (c.x + (r + 5.) * t.cos(), c.z + (r + 5.) * t.sin());
                let mut g = new_game(side + 100); g.drop_at(if m == 2 { 3 } else { 1 + (side % 3) as u8 }, 0.3, x, z); g.setup_path(0x7ff & !256 & !skill, 0, 0); if !g.place().2 { continue; } if m == 4 { g.setup_ride(true); } tries += 1; let mut inside = false;
                for f in 0..(16. / dt) as u32 { let q = g.place(); let d = (q.0 - c.x).hypot(q.1 - c.z); if d < r - 3. && q.2 && g.height() < 0.3 { inside = true; break; } let a = t + 0.35 * (f as f32 * dt * 0.6).sin(); let far = r - 12.; let mut i = g.steer(c.x + far * a.cos() * 0.2, c.z + far * a.sin() * 0.2); how(f, m, &mut i); g.update(dt, &i); if !g.healthy() { lost += 1; break; } }
                if inside { got.push((side, (dt * 100.) as u32)); } if !g.closed(k) { opened += 1; } told += (g.path.back as usize == k) as u32; } }
                bad += got.len() + opened + lost; println!("{:<13}{what:<14} {tries} tries from outside: got in {}, left open {opened}, broken {lost}, told why {told} {:?}", REGIONS[k].name, got.len(), &got[..got.len().min(8)]); }
            // Inside, with everything open: run at each side for a while, then go home through the gate.
            let (mut stuck, mut tries) = (vec![], 0); for side in 0..24 { for m in [0usize, 1, 4] { let t = side as f32 * std::f32::consts::TAU / 24.; let (x, z) = (c.x + (r - 5.) * t.cos(), c.z + (r - 5.) * t.sin()); let mut g = new_game(side + 200); g.drop_at(1 + (side % 3) as u8, 0.3, x, z); g.setup_path(0, 0xfe, 0); if !g.place().2 { continue; } if m == 4 { g.setup_ride(true); } tries += 1;
                for f in 0..200 { let mut i = g.steer(c.x + 60. * t.cos(), c.z + 60. * t.sin()); how(f, m, &mut i); if m == 0 { let q = g.place(); if (q.0 - c.x).hypot(q.1 - c.z) > r - 1.5 { i.x = 1.; } } g.update(1. / 30., &i); }
                let (gx, gz) = (GATE[k].x - c.x, GATE[k].z - c.z); let l = gx.hypot(gz); let to = |off: f32| lumkin_core::math::v3(c.x + gx / l * (r + off), 0., c.z + gz / l * (r + off)); let q = g.place(); let out = (q.0 - c.x).hypot(q.1 - c.z) > r; let ok = out || g.walk_to(to(-3.), 1.6, 40.) && g.walk_to(to(3.5), 1.5, 15.); if !ok { stuck.push((side, m, g.place())); } } }
            bad += stuck.len(); println!("{:<13}{tries} tries from inside: could not get out {} {:?}", REGIONS[k].name, stuck.len(), &stuck[..stuck.len().min(5)]); }
        println!("{bad} wrong"); return;
    }
    // `volume`: the keys, the silence, what is kept over a restart, and that no key skips a scene or gets lost in a name.
    if a.get(1).map(|s| s == "volume").unwrap_or(false) {
        let dt = 1. / 30.; let mut bad = 0; let mut tell = |ok: bool, s: String| { bad += !ok as u32; println!("{} {s}", if ok { "ok  " } else { "BAD " }); };
        let press = |g: &mut Game, c: u8| { g.update(dt, &Input { ch: c, ..Default::default() }); for _ in 0..4 { g.update(dt, &Input::default()); } };
        let peak = |g: &mut Game| { let mut b = [0i16; 1600]; for _ in 0..20 { g.audio(&mut b); } g.play_test(); let mut m = 0; for _ in 0..4 { g.audio(&mut b); m = m.max(b.iter().map(|v| v.unsigned_abs()).max().unwrap()); } m };
        let mut g = new_game(3); g.setup(2, 31, 127, 0.3, 3., 3.); for _ in 0..200 { g.update(dt, &Input::default()); } tell(g.mute && peak(&mut g) == 0, "silent to begin with".into());
        press(&mut g, b'='); tell(!g.mute && g.loud == 6, format!("louder turns it on, at {}", g.loud)); let mut last = 0; for _ in 0..9 { press(&mut g, b'-'); } tell(g.mute && peak(&mut g) == 0, "all the way down is off".into());
        let mut steps = vec![]; press(&mut g, b'='); steps.push(peak(&mut g)); for _ in 0..7 { press(&mut g, b'='); steps.push(peak(&mut g)); } tell(g.loud == 8 && steps.iter().all(|v| { let ok = *v > last; last = *v; ok }), format!("eight steps, each louder: {steps:?}"));
        press(&mut g, b'='); tell(g.loud == 8, "no further than 8".into()); press(&mut g, b'-'); press(&mut g, b'-'); press(&mut g, b'-'); press(&mut g, b'm'); let mut kept = None; for _ in 0..300 { g.update(dt, &Input::default()); if let Some(s) = g.take_save() { kept = Some(s); } }
        let mut q = Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, kept.as_ref()); tell(kept.is_some() && q.mute && q.loud == 5, format!("kept: off, at {}", q.loud)); press(&mut q, b'm'); tell(!q.mute && q.loud == 5, "M brings the same loudness back".into());
        for (old, mute) in [(0u8, true), (1, false)] { let mut s = kept.unwrap(); s[19] = old; let n = s[..60].iter().fold(0x811c_9dc5u32, |h, x| (h ^ *x as u32).wrapping_mul(0x0100_0193)); s[60..64].copy_from_slice(&n.to_le_bytes()); let q = Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, Some(&s)); tell(q.mute == mute && q.loud == 6, format!("a save from before, {old}: sound {} at {}", !q.mute, q.loud)); }
        println!("{bad} wrong"); return;
    }
    // The lamp and the ending: played through patiently, with keys mashed, left and begun again, saved, and drawn on one core and on two.
    if a.get(1).map(|s| s == "ending").unwrap_or(false) {
        std::thread::spawn(|| loop { if !QUEUE.work() { std::thread::yield_now(); } }); let dt = 1. / 30.; let mut bad = 0; let mut tell = |ok: bool, s: String| { bad += !ok as u32; println!("{} {s}", if ok { "ok  " } else { "BAD " }); };
        let one = |n: usize| Input { notes: 1 << n, ..Default::default() }; let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); let mut two = fb.clone(); let mut worst = 0; let mut differ = 0; let mut peak = String::new();
        for mash in [false, true] { for season in 0..4u8 {
            let mut g = new_game(5 + season as u32); g.setup_end(4, 0., 0xfe); g.setup_end_season(season); g.setup_path(g.can_bits() & !lumkin_core::game::path::ENDED, 0xfe, 0xfe); g.press_e(); let begun = g.end_state().1 == 0 && g.act_code_of().0 == 10;
            for _ in 0..40 { g.update(dt, &Input::default()); } for (k, n) in lumkin_core::game::SONGS[2].iter().enumerate() { if k == 2 { let wrong = (*n as usize + 1) % 5; g.update(dt, &one(wrong)); for _ in 0..20 { g.update(dt, &Input::default()); } } g.update(dt, &one(*n as usize)); for _ in 0..12 { g.update(dt, &Input::default()); } }
            let all = g.end_state().3 == 6; for _ in 0..60 { g.update(dt, &Input::default()); } let mut f = 0; while g.end_state().1 == 0 && f < 600 { g.update(dt, &one(3)); f += 1; }
            let mut seen = [0u32; 9]; let mut keys = lumkin_core::math::Rng(9); let mut frames = 0; let mut saved = None;
            while g.act_code_of().0 == 10 && frames < 6000 { let st = g.end_state(); let last = st.2 >= 99.; if st.2 < 100. && st.1 >= 3 { seen[st.1 as usize - 3] += 1; } let i = if mash || last { if frames % 2 == 0 { match keys.next() >> 9 & 3 { 0 => one(2), 1 => Input { jump: true, ..Default::default() }, 2 => Input { menu: true, back: true, ..Default::default() }, _ => Input { action: true, ch: b'e', ..Default::default() } } } else { Input::default() } } else { Input::default() }; g.update(dt, &i); frames += 1;
                if frames % 6 == 0 { g.render(&mut fb, &mut zb); if g.tris > worst { worst = g.tris; peak = format!("{:?}", g.end_state()); } g.render_on(&mut two, &mut zb, Some(&QUEUE)); differ += (fb != two) as u32; } if let Some(s) = g.take_save() { if s[15] & 3 != season { tell(false, "saved the wrong season".into()); } saved = Some(s); } }
            for _ in 0..300 { g.update(dt, &Input::default()); if let Some(s) = g.take_save() { saved = Some(s); } } let kept = saved.map_or(false, |s| { let q = Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 1, Some(&s)); q.healthy() && q.end_state().5 });
            let secs: Vec<String> = seen.iter().map(|s| format!("{:.1}", *s as f32 * dt)).collect(); let ok = begun && all && f < 600 && g.act_code_of().0 == 0 && g.healthy() && g.end_state().5 && kept && seen.iter().all(|s| *s as f32 * dt > 2.) && g.season_of() == season;
            tell(ok, format!("season {season} mashing {mash:<5}: last note {:.1} s, closing {:.1} s, shots {}, ended and kept {kept}", f as f32 * dt, frames as f32 * dt, secs.join(" "))); } }
        // Left in the middle, and begun again from the foot of the tower.
        let mut g = new_game(3); g.setup_end(0, 0., 0xfe); for _ in 0..40 { g.update(dt, &Input::default()); } g.update(dt, &one(4)); g.update(dt, &Input { back: true, ..Default::default() }); let out = g.act_code_of().0 == 0; for _ in 0..60 { g.update(dt, &Input::default()); } g.press_e(); let s = g.end_state(); tell(out && s.0 == 10 && s.3 == 0 && !s.5, format!("left and begun again: {s:?}"));
        // The lamp scene, patiently and with mashing, leads to the lesson; walking off from the lesson, it can be had again.
        for mash in [false, true] { let mut g = new_game(4); g.setup_end(1, 0., 0x0e); let mut f = 0; while g.end_state().1 == 1 && f < 3000 { let i = if mash && f % 2 == 0 { one(1) } else { Input::default() }; g.update(dt, &i); f += 1; if f % 9 == 0 { g.render(&mut fb, &mut zb); worst = worst.max(g.tris); g.render_on(&mut two, &mut zb, Some(&QUEUE)); differ += (fb != two) as u32; } }
            let lesson = g.end_state().1 == 2 && g.act_code_of().0 == 10; g.update(dt, &Input::default()); g.update(dt, &Input { back: true, ..Default::default() }); let held_on = g.act_code_of().0 == 10; for _ in 0..40 { g.update(dt, &Input::default()); } g.update(dt, &Input { back: true, ..Default::default() }); let out = held_on && g.act_code_of().0 == 0; for _ in 0..40 { g.update(dt, &Input::default()); } g.press_e(); let again = g.end_state().1 == 2 && g.act_code_of().0 == 10; for _ in 0..90 { g.update(dt, &one(0)); } for _ in 0..150 { g.update(dt, &Input::default()); } let hums = g.can_bits() & lumkin_core::game::path::HUM != 0;
            // Gale grazes about as she likes, and beside her E means riding. Here she is sent off first.
            g.setup_steed(12., 10.);
            g.press_e(); let third = g.end_state().1 == 2 && g.act_code_of().0 == 10; tell(lesson && out && again && hums && third && g.healthy(), format!("lamp scene mashing {mash:<5}: {:.1} s; lesson {lesson}, left {out}, had again {again}, learnt {hums}, once more {third}", f as f32 * dt)); }
        // Someone who only mashes the five notes, never reads and never holds, still gets there; someone who walks away finds everything as it was.
        for seed in 1..6u32 { let mut g = new_game(6); g.setup_end(0, 0., 0xfe); let mut r = lumkin_core::math::Rng(seed * 77 + 1); let mut f = 0; while g.end_state().1 == 0 && f < 9000 { let i = one((r.next() >> 9) as usize % 5); for _ in 0..4 { g.update(dt, &i); f += 1; } for _ in 0..2 { g.update(dt, &Input::default()); f += 1; } } tell(g.end_state().1 >= 3, format!("only mashing notes, seed {seed}: the last note after {:.0} s", f as f32 * dt)); }
        for part in [0u8, 2] { let mut g = new_game(6); g.setup_end(part, 0., 0xfe); for _ in 0..5600 { g.update(dt, &Input::default()); } let away = g.act_code_of().0 == 0; g.update(dt, &Input { ch: b'x', ..Default::default() }); for _ in 0..60 { g.update(dt, &Input::default()); } tell(away && g.act_code_of().0 == 0 && g.height() < 0.5 && g.healthy() && g.season_of() == 0, format!("left alone in part {part}: back on the grass {}", g.height() < 0.5)); }
        // The real way in: the duel is won, and the lamp scene begins.
        { let mut g = new_game(8); g.setup(3, 31, 127, 0.6, -3.9, -3.7); g.setup_duel(); let mut f = 0; while g.end_state().1 != 1 && f < 9000 { if let Some(n) = g.duel_answer() { g.update(dt, &one(n as usize)); } g.update(dt, &Input::default()); f += 1; } tell(g.end_state().1 == 1 && g.act_code_of().0 == 10, format!("the duel is won after {:.0} s and the lamp scene begins", f as f32 * dt)); }
        tell(differ == 0, format!("one core and two: {differ} pictures differ")); tell(worst < 1900, format!("most triangles {worst} at {peak}")); println!("{bad} wrong"); return;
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
        for (k, x, z, fx, fz) in [(1, 6.5, 47.4, 8.5, 49.5), (2, 36.5, 9.5, 39., 11.), (3, -44.9, 5.5, -42., 8.), (4, 8., -48., 8., -40.5), (5, -29.8, 46.8, -34., 43.), (6, -33.3, -34., -32., -31.), (7, 42., -36., 38., -33.)] { for done in [false, true] { for day in [0.3, 0.8] {
            let mut g = Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)); g.setup_tale(k, fx, fz); if done { g.tales.step = [3; 8]; g.tales.t = [100.; 8]; g.tales.got = [7; 8]; }
            let d = (fx - x).hypot(fz - z); let l = tour::leg_on(&mut g, lumkin_core::lay::REGIONS[k].name, day, &[(fx, fz), (x + (fx - x) / d * 1.5, z + (fz - z) / d * 1.5)], true, false); println!("{:<13}{:<7}{:<6}thousand instr. typical {:>5} busy {:>5} worst {:>5}", l.name, if done { "after" } else { "before" }, if day > 0.5 { "night" } else { "day" }, l.at(tour::INSTR, 0.5), l.at(tour::INSTR, 0.9), l.at(tour::INSTR, 1.)); } } }
        return;
    }
    // `rim`, or `rim 4` for one land: what the five walls round the lands add to a frame: beside the gate, further round, from a way off and from the middle, looking all round, closed, open and at rest.
    if a.get(1).map(|s| s == "rim").unwrap_or(false) {
        use lumkin_core::{game::{path::GATE, rings::OFF}, lay::REGIONS}; use std::sync::atomic::Ordering::Relaxed; let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]);
        for k in [3usize, 4, 5, 6, 7] { if a.get(2).is_some_and(|q| q.parse() != Ok(k)) { continue; } let c = REGIONS[k].at; let (dx, dz) = (GATE[k].x - c.x, GATE[k].z - c.z); let l = dx.hypot(dz); let (dx, dz) = (dx / l, dz / l); let r = REGIONS[k].r + 1.2;
            for (what, open, done) in [("closed", 0u8, 0u8), ("open", 0xfe, 0), ("at rest", 0xfe, 0xfe)] { for (place, turn, at) in [("gate", 0f32, r + 3.), ("round", 0.6, r + 2.5), ("inside", 0.3, r - 4.), ("far", 0.2, r + 22.), ("middle", 0., 5.)] {
                let mut l = [tour::Leg { name: String::new(), rows: vec![] }, tour::Leg { name: String::new(), rows: vec![] }];
                for off in [0usize, 1] { OFF.store(off == 1, Relaxed); let mut g = new_game(7); let (s, q) = turn.sin_cos(); let o = (dx * q - dz * s, dz * q + dx * s); let day = 0.7; g.setup(3, 31, 5, day, c.x + o.0 * at, c.z + o.1 * at); g.setup_path(0x7ff & !256, open, done); g.tales.t = [100.; 8]; g.setup_ride(false);
                    for _ in 0..10 { g.rest(0.033); g.render(&mut fb, &mut zb); } for _ in 0..90 { tour::frame(&mut g, &Input { cam: 1., ..Default::default() }, &mut fb, &mut zb, &mut l[off]); } }
                OFF.store(false, Relaxed); let mut more: Vec<i64> = (0..90).map(|f| l[0].rows[f][0] as i64 - l[1].rows[f][0] as i64).collect(); more.sort(); let mut cost: Vec<i64> = (0..90).map(|f| l[0].rows[f][tour::INSTR] as i64 - l[1].rows[f][tour::INSTR] as i64).collect(); cost.sort();
                let mut px = [0u32; 2]; for (n, k) in [7usize, 8].into_iter().enumerate() { px[n] = l[0].at(k, 0.5).saturating_sub(l[1].at(k, 0.5)); }
                println!("{:<13}{:<8}{:<7} pieces drawn typical {:>4} worst {:>4}   thousand instr. typical {:>4} worst {:>5}  (whole frame typical {:>5}, was {:>5}; worst {:>5}, was {:>5}) pixels {px:?}", REGIONS[k].name, what, place, more[45], more[89], cost[45], cost[89], l[0].at(tour::INSTR, 0.5), l[1].at(tour::INSTR, 0.5), l[0].at(tour::INSTR, 1.), l[1].at(tour::INSTR, 1.)); } } }
        return;
    }
    if a.get(1).map(|s| s == "paths").unwrap_or(false) { tour::paths(|| Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), 7, None)), a[2].parse().unwrap()); return; }
    // Loads real saves, walks a little, saves again, and shows what came through.
    if a.get(1).map(|s| s == "load").unwrap_or(false) {
        for f in &a[2..] { let raw = std::fs::read(f).unwrap();
            // A copy of the Cardputer's save area holds two numbered slots: take the newer one.
            let Some((_, b)) = saves_in(&raw).into_iter().max_by_key(|s| s.0) else { println!("{f}: not a Lumkin save"); continue };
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
        // Seeds that divide by three begin with a full purse, so that the shop is played with too.
        if a[2].parse::<u32>().unwrap() % 3 == 0 { g.setup_quest(0, 0, 0, 0, 250); }
        // `fuzz SEED FRAMES REGION` plays inside one region of the wide land, and brings the pet back when it strays.
        let land = a.get(4).map(|q| &lumkin_core::lay::REGIONS[q.parse::<usize>().unwrap()]); let (mut inside, mut most) = (0u32, 0u8);
        // The painter runs on its own thread here, as it does on the Cardputer's second core.
        std::thread::spawn(|| loop { if !QUEUE.work() { std::thread::yield_now(); } });
        let mut check = vec![0u16; W * H];
        for n in 0..a[3].parse::<u32>().unwrap() {
            if n % 7 == 0 { let b = r.next(); i = Input { x: [0., 1., -1., 0.][b as usize & 3], y: [1., 1., -1., 0.][b as usize >> 2 & 3], jump: b >> 4 & 3 == 0, action: b >> 6 & 7 == 0, menu: b >> 9 & 63 == 0, back: b >> 15 & 63 == 0, shake: b >> 21 & 63 == 0, cam: 0., notes: if b >> 27 & 7 == 0 { 1 << (r.next() & 7) } else { 0 }, ch: if n % 21 == 0 { [13, 8, b'a', 200, b'z', 0][r.next() as usize % 6] } else { 0 }, tilt: [0.; 2] }; }
            if r.next() % 900 == 0 { let s = lumkin_core::game::SONGS[r.next() as usize % 5]; for q in s { g.update(0.05, &Input { notes: 1 << q, ..Default::default() }); g.update(0.05, &Input::default()); } }
            if let Some(l) = land { let (x, z, _) = g.place(); let d = (x - l.at.x).hypot(z - l.at.z); inside += (d < l.r) as u32; if n == 0 || d > l.r + 6. || n % 1500 == 1499 { let (b, q) = (r.range(0., 6.28), l.r * r.range(0.1, 0.9)); g.drop_at(1 + (r.next() % 3) as u8, r.f(), l.at.x + b.sin() * q, l.at.z + b.cos() * q); } let k = lumkin_core::lay::REGIONS.iter().position(|m| m.name == l.name).unwrap(); most = most.max(g.tale(k)); }
            g.update(r.range(0.005, 0.1), &i); if n % 5 == 0 { g.render_on(&mut fb, &mut zb, Some(&QUEUE)); if n % 50 == 0 && !lumkin_core::gfx::MONO { check.copy_from_slice(&fb); g.render(&mut fb, &mut zb); if check != fb { let mut two = vec![0u16; W * H]; let mut one = vec![0u16; W * H]; let mut out = vec![]; for _ in 0..4 { g.render(&mut one, &mut zb); out.push(one.iter().zip(&fb).filter(|(p, q)| p != q).count()); g.render_on(&mut two, &mut zb, Some(&QUEUE)); out.push(two.iter().zip(&fb).filter(|(p, q)| p != q).count()); }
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
            let b: Option<Vec<u8>> = ((h.len() == SAVE_LEN * 2 || h.len() == 128) && h.is_ascii()).then(|| (0..h.len() / 2).filter_map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()).collect());
            if let Some(b) = b.filter(|b| b.len() * 2 == h.len()) { let _ = std::fs::write(&save, b); } ("text/plain", vec![]) }
        else if url == "/" || url.starts_with("/?") { ("text/html", include_str!("page.html").as_bytes().to_vec()) } else { ("text/plain", vec![]) };
        if s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{extra}\r\n", body.len()).as_bytes()).is_err() || s.write_all(&body).is_err() { return; }
    }
}

/// Every save in a file: one save of 96 bytes, one of 64 from before there was anything to buy, or a copy of the Cardputer's save area with two numbered slots,
/// where the first 64 bytes, their checksum and the 32 bytes added later follow each other (see device/src/store.rs).
fn saves_in(raw: &[u8]) -> Vec<(u32, [u8; SAVE_LEN])> {
    let mut b = [0u8; SAVE_LEN]; if raw.len() == 64 || raw.len() == SAVE_LEN { b[..raw.len()].copy_from_slice(raw); return vec![(0, b)]; }
    [0usize, 4096].iter().filter_map(|o| raw.get(*o..*o + 108)).filter(|s| s[..4] == [0x31, 0x4b, 0x4d, 0x4c]).map(|s| { let mut b = [0u8; SAVE_LEN]; b[..64].copy_from_slice(&s[8..72]); b[64..].copy_from_slice(&s[76..108]); (u32::from_le_bytes(s[4..8].try_into().unwrap()), b) }).collect()
}
fn new_game(seed: u32) -> Box<Game> { Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), seed, None)) }
fn wake(seed: u32, save: Option<&[u8; SAVE_LEN]>) -> Box<Game> { Box::new(Game::new(Box::leak(Box::new(lumkin_core::land::Grid::ZERO)), seed, save)) }
/// One picture for each new line of the story, in shots/story.
fn look(g: &mut Game, line: &str, n: u32) { let (mut fb, mut zb) = (vec![0u16; W * H], vec![0u16; W * H]); g.render(&mut fb, &mut zb); let s: String = line.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect(); #[cfg(feature = "mono")] dots(&format!("shots/story/{n:03}-{s}.pbm"), &fb, &zb); #[cfg(not(feature = "mono"))] png(&format!("shots/story/{n:03}-{s}.png"), &fb, 1); }
