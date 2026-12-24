//! `rude`: plays the way an impatient child does while somebody is speaking, and looks whether the box behaves: whom it covers, whether one can always get away from it,
//! and whether anything important is lost. `rude all` lists every case.
use lumkin_core::{Game, Input, H, W};
const DT: f32 = 1. / 30.; const NONE: Input = Input { x: 0., y: 0., jump: false, action: false, menu: false, back: false, shake: false, cam: 0., notes: 0, ch: 0, tilt: [0.; 2] };
/// Who can be spoken to: a name, the region (0: the isle), where they stand.
const PEOPLE: [(&str, usize, f32, f32); 16] = [("Keeper", 0, -1.7, -2.7), ("Moss", 0, 7.6, 11.0), ("Wick", 1, 6.5, 47.4), ("Ollo", 2, 34.2, 9.4), ("Nana", 3, -44.9, 5.5), ("Oona", 4, 8., -48.), ("Crumb", 5, -29.8, 46.8), ("Bulla", 6, -33.3, -34.), ("Glint", 7, 42., -36.),
    ("Mallow", 5, -42.13, 39.56), ("Thimble", 5, -36.85, 50.11), ("Bodkin", 5, -33.2, 33.75), ("Nib", 6, -38.44, -33.49), ("Dumple", 6, -40.54, -36.27), ("Loo", 6, -37.21, -38.43), ("Fern", 9, 0.4, -0.7)];
/// Stories ready to be told: the region, where the pet begins, what it can do, whose stories are over, its size.
const ENDS: [(usize, (f32, f32), u16, u8, u8); 6] = [(5, (-28.7, 45.7), 1, 0, 1), (2, (33.2, 8.4), 0xff, 0x20, 2), (3, (-43.8, 5.5), 0x7, 0x24, 2), (1, (7.4, 46.6), 0xfeff, 0x2c, 3), (4, (4.5, -50.5), 0xfeff, 0x2e, 3), (6, (-32.4, -33.2), 0xfeff, 0x3e, 3)];
struct Eye { fb: Vec<u16>, zb: Vec<u16> }
fn e() -> Input { Input { action: true, ..NONE } }
fn tap(g: &mut Game, i: Input) { g.update(DT, &i); g.update(DT, &NONE); }
/// The pet beside somebody, facing them, `turn` of the way round.
fn beside(new: fn(u32) -> Box<Game>, k: usize, stage: u8, hour: f32, turn: f32, r: f32, step: u8, season: u8) -> Box<Game> {
    let (_, land, x, z) = PEOPLE[k]; let (x, z) = lumkin_core::lay::now(x, z).unwrap(); let mut g = new(7 + k as u32); let done = if stage == 1 { 0x20 } else { 0xfe }; let (px, pz) = (x + r * turn.sin(), z + r * turn.cos());
    g.setup(stage, 31, 127, hour, px, pz); g.setup_quest(6, 0, 0, 0, 40); g.setup_path(if stage == 3 { 0x6ff } else { 0x17 }, 0xfe, done); if land > 0 && land < 8 { match step { 0 => g.tales.step[land] = 0, 2 => g.setup_ready(land), _ => {} } }
    g.fun_quiet(); if season > 0 { g.setup_season(season); } if land == 9 { g.setup_room(0); g.stand(x, z); } else { g.drop_off(px, pz); g.setup_look(x, z); }
    for _ in 0..45 { g.update(DT, &NONE); } g
}
pub fn run(list: bool, new: fn(u32) -> Box<Game>) {
    let mut eye = Eye { fb: vec![0; W * H], zb: vec![0; W * H] }; let mut bad = 0; let mut n = 0; let mut tops = 0;
    // ---- does the box cover anybody? From eight sides, three sizes of pet, near and a little further, with a new story and an old one ----
    let mut worst: std::collections::BTreeMap<String, (u32, u32, u32, f32, f32, String)> = Default::default();
    for k in 0..PEOPLE.len() { for stage in 1..4u8 { for side in 0..8 { for r in [1.1f32, 1.8] { for step in [0u8, 3] {
        let mut g = beside(new, k, stage, 0.3, side as f32 * 0.785, r, step, 0); tap(&mut g, e()); if g.box_says().is_none() { continue; }
        for f in 0..150 { g.update(DT, &NONE); if f % 5 == 0 { g.render(&mut eye.fb, &mut eye.zb); } } if g.box_says().is_none() { continue; }
        n += 1; let (hid, top, _) = g.box_hides(); tops += top as u32; let who = format!("{} says it", g.box_says().unwrap().0); let w = worst.entry(format!("{:8} {who}", PEOPLE[k].0)).or_default(); w.0 += 1; w.1 += (hid[0] > 6.) as u32; w.2 += (hid[1] > 12.) as u32;
        if hid[0] + hid[1] > w.3 + w.4 { (w.3, w.4) = (hid[0], hid[1]); w.5 = format!("stage {stage} side {side} r {r} step {step}"); }
    } } } } }
    for (k, w) in &worst { println!("{k:34} {:3} times: pet covered {:2}, speaker {:2}; worst {:.0} and {:.0} points, {}", w.0, w.1, w.2, w.3, w.4, w.5); }
    // ---- all the ways to be rude, at everybody, with each story just begun, ready to be told, and over ----
    let up = Input { y: 1., ..NONE }; let menu = Input { menu: true, ..NONE };
    for k in 0..PEOPLE.len() { for step in [0u8, 2, 3] { for stage in [1u8, 3] { /* Glint sends the spark off first, and speaks later by itself. */ if step == 2 && PEOPLE[k].0 == "Glint" { continue; }
        let name = format!("{} stage {stage} step {step}", PEOPLE[k].0); let fresh = || { let mut g = beside(new, k, stage, 0.75, 1.0, 1.4, step, 0); tap(&mut g, e()); g }; if fresh().box_says().is_none() { if list { println!("     {name}: says nothing in the box"); } continue; }
        let mut see = |ok: bool, what: String| { if !ok || list { println!("{} {name}: {what}", if ok { "ok  " } else { "BAD " }); } bad += !ok as usize; };
        // Mashing E gets through the first talk; how many presses until it is quiet once.
        let mut g = fresh(); let mut p = 0; while g.talking() && p < 60 { tap(&mut g, e()); p += 1; } see(p < 24, format!("{p} presses until it is quiet"));
        // Held down, E must neither skip nor begin anything new.
        let mut g = fresh(); let first = g.box_says().map(|b| b.1); for _ in 0..90 { g.update(DT, &e()); } see(g.box_says().map(|b| b.1) == first, "E held down for three seconds".into());
        // Away in the middle of a sentence, in four directions: it closes, and the pet is somewhere else.
        for a in 0..4 { let mut g = fresh(); let said = g.box_says().map(|b| b.0); for _ in 0..20 { g.update(DT, &NONE); } let from = g.place(); let i = Input { x: (a as f32 * 1.571).sin(), y: (a as f32 * 1.571).cos(), ..NONE }; for _ in 0..90 { g.update(DT, &i); } let to = g.place(); see(!g.talking() || step == 2 || g.box_says().map(|b| b.0) != said, format!("walked off {a}: {:.1} m, still {:?}", (from.0 - to.0).hypot(from.1 - to.1), g.box_says())); }
        // The map over it: what waits is still there afterwards, E behind the map begins nothing, and walking about under the map ends it.
        let mut g = fresh(); for _ in 0..20 { g.update(DT, &NONE); } let was = (g.box_says().map(|b| b.1), g.box_hides().2); g.update(DT, &menu); g.update(DT, &NONE); let page = g.page_is(); tap(&mut g, e()); let now = (g.box_says().map(|b| b.1), g.box_hides().2);
        see((page > 0 || step == 2) && g.page_is() == 0 && now == was, format!("E behind page {page}: {was:?} became {now:?}"));
        let mut g = fresh(); for _ in 0..20 { g.update(DT, &NONE); } g.update(DT, &menu); g.update(DT, &NONE); let from = g.place(); for _ in 0..120 { g.update(DT, &up); } let to = g.place(); see(!g.talking() || (from.0 - to.0).hypot(from.1 - to.1) < 2., format!("walked {:.1} m under the map, box still open: {}", (from.0 - to.0).hypot(from.1 - to.1), g.talking()));
    } } }
    // ---- the end of a story, for a child who leans on a key or plays along: the thanks can still be read ----
    for (k, (x, z), can, had, stage) in ENDS { let (x, z) = lumkin_core::lay::now(x, z).unwrap(); let ready = || { let mut g = new(7); g.setup(stage, 31, 127, 0.3, x, z); g.setup_path(can, 0xfe, had); g.setup_ready(k); g.drop_off(x, z); for _ in 0..40 { g.update(DT, &NONE); } g.go_host(k); g };
        for lean in [true, false] { if lean == (k == 6) { continue; } let mut g = ready(); let mut full: Vec<&str> = vec![]; let i = if lean { Input { y: 1., ..NONE } } else { NONE }; g.update(DT, &Input { action: true, ..i });
            for f in 0..1500 { let i = if lean { i } else { Input { notes: if f % 9 < 3 { 1 << (f / 9 % 5) } else { 0 }, ..NONE } }; g.update(DT, &i); if let Some(b) = g.box_says() { if b.2 && !full.contains(&b.1) { full.push(b.1); } } }
            // Whoever walks away hears the first box; whoever plays along hears it all.
            let want = if lean { 1 } else { 4 }; let ok = full.len() >= want; if !ok || list { println!("{} story {k}, {}: read {full:?}", if ok { "ok  " } else { "BAD " }, if lean { "leaning on a key" } else { "playing along" }); } bad += !ok as usize; } }
    // ---- a minute of anything at all, beside everybody: nothing breaks, no box stays for ever, and nobody goes on talking from far away ----
    let mut long = (0, String::new()); for k in 0..PEOPLE.len() { for seed in 0..if list { 40 } else { 8 } { let mut r = lumkin_core::math::Rng(seed * 7919 + k as u32 + 1); let mut g = beside(new, k, [1u8, 2, 3][seed as usize % 3], [0.3, 0.75][seed as usize / 3 % 2], r.range(0., 6.28), 1.4, [0u8, 2, 3][seed as usize / 2 % 3], (seed & 3) as u8);
        let (mut i, mut same, mut was, mut at) = (NONE, 0u32, "", (0f32, 0f32)); for f in 0..1800 { if f % 5 == 0 { let b = r.next() >> 3; let still = b >> 20 & 3 != 0; i = Input { x: if still { 0. } else { [0., 1., -1., 0.][b as usize & 3] }, y: if still { 0. } else { [1., 1., -1., 0.][b as usize >> 2 & 3] }, jump: b >> 4 & 7 == 0, action: b >> 7 & 3 == 0, menu: b >> 10 & 63 == 0, back: b >> 16 & 31 == 0, notes: if b >> 22 & 15 == 0 { 1 << (b >> 26 & 3) } else { 0 }, ..NONE }; }
            g.update(DT, &i); assert!(g.healthy(), "bad numbers beside {}", PEOPLE[k].0); let p = g.place(); if f % 15 == 0 { g.render(&mut eye.fb, &mut eye.zb); }
            match g.box_says() { Some(b) => { if b.1 != was { was = b.1; same = 0; at = (p.0, p.1); } else if g.page_is() == 0 { same += 1; } if same > long.0 { long = (same, format!("{}: {}", b.0, b.1)); } let far = (p.0 - at.0).hypot(p.1 - at.1); if far > 14. && g.act_code_of().0 != 7 { bad += 1; was = ""; println!("BAD  {} still says {:?} after {far:.0} m, page {}, act {}", b.0, b.1, g.page_is(), g.act_code_of().0); } } None => { was = ""; same = 0; } } } } }
    let ok = long.0 < 450; bad += !ok as usize; println!("{} the longest box stayed {:.1} s, {}", if ok { "ok  " } else { "BAD " }, long.0 as f32 * DT, long.1);
    println!("rude: {n} boxes looked at, {tops} at the top, {bad} wrong"); if bad > 0 { std::process::exit(1); }
}
