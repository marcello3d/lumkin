//! The test of everything golden bells can do: `shop [SAVES]`.
use crate::wake;
use lumkin_core::{Game, Input, SAVE_LEN};

/// Buys, wears, places and pays for everything through key presses, then saves, loads and starts over. `old` are real saves from before all this.
pub fn shop(old: &[(u32, [u8; SAVE_LEN])]) {
    use lumkin_core::{finds::FOLK, game::shop::*, homes::{MIRROR, PIECES}};
    let new = |s: Option<&[u8; SAVE_LEN]>| wake(7, s); let none = Input::default(); let st = 1. / 30.;
    let wait = |g: &mut Game, t: f32| for _ in 0..(t * 30.) as i32 { g.update(st, &none); assert!(g.healthy()); };
    let tap = |g: &mut Game, i: Input| { for _ in 0..3 { g.update(st, &i); } g.update(st, &none); g.update(st, &none); };
    let (e, right) = (Input { action: true, ..none }, Input { x: 1., ..none }); let down = Input { y: -1., ..none }; let bells = |g: &Game| g.progress().3 as i32;
    // Goes to a line of the open list, and takes it.
    let go = |g: &mut Game, k: usize| { for _ in 0..6 { if g.chosen() as usize == k { break; } tap(g, down); } assert_eq!(g.chosen() as usize, k, "cannot reach line {k}"); }; let take = |g: &mut Game, k: usize| { wait(g, 0.5); go(g, k); tap(g, e); };
    // Old saves: everything they held is still there, and nothing is bought.
    for (n, (_, s)) in old.iter().enumerate() {
        let g = new(Some(s)); assert_eq!(&g.owned()[..11], &[0u8; 11], "old save {n} owns something"); let now = g.image(); let i32_at = |b: &[u8], k: usize| i16::from_le_bytes([b[k], b[k + 1]]) as i32;
        // Bits that the story added when it came are masked; the place may differ by one step of a centimetre.
        for (what, k, mask) in [("name", 4usize, 255u8), ("name", 5, 255), ("name", 6, 255), ("name", 7, 255), ("name", 8, 255), ("name", 9, 255), ("name", 10, 255), ("name", 11, 255), ("stage", 12, 3), ("songs", 13, 31), ("moonseeds", 14, 127), ("season and lamp", 15, 7), ("bells", 17, 255), ("scarf", 18, 7), ("curios", 44, 15), ("favour", 45, 7), ("mission", 47, 7), ("step", 48, 3), ("days", 49, 31), ("surprise", 50, 3)] { assert_eq!(s[k] & mask, now[k] & mask, "old save {n}: {what}"); }
        for k in 20..40 { assert_eq!(s[k], now[k], "old save {n}: food, joy, rest, glow, time"); } for k in [51usize, 53] { assert!((i32_at(s, k) - i32_at(&now, k)).abs() <= 1, "old save {n}: place"); }
    }
    println!("everything new keeps {} bytes of memory", std::mem::size_of::<lumkin_core::game::shop::Goods>() + 4);
    println!("{} old saves: everything still there, nothing bought", old.len());
    let mut g = new(None); g.setup(3, 31, 0, 0.3, 3., 3.); g.setup_quest(0, 1, 0, 0, 250); g.setup_room(1); g.stand(1.7, 0.2); wait(&mut g, 0.5);
    // A food mission opens on the food page and is done by buying the food, as ever.
    // Pip has a word to say first, and his shelves wait for it.
    tap(&mut g, e); g.hear_out(); assert_eq!((g.owned()[11], g.owned()[12]), (0, 1), "the shop did not open on food"); tap(&mut g, Input { notes: 1, ..none }); assert_eq!((g.progress().1, bells(&g)), (1, 250), "a note key bought something"); take(&mut g, 0); assert_eq!((g.progress().0, g.progress().1, bells(&g), g.owned()[12]), (0, 2, 248, 0)); println!("bread mission: works, 2 bells");
    let mut spent = 2; g.setup_quest(6, 0, 0, 0, 250); wait(&mut g, 0.5); tap(&mut g, e); g.hear_out(); assert_eq!(g.owned()[11..], [0, 1]);
    for (page, list) in [(1u8, &HATS), (2, &WINGS)] {
        tap(&mut g, right); assert_eq!(g.owned()[11..], [page, 1]);
        for (k, (name, price, _)) in list.iter().enumerate() {
            g.setup_quest(6, 0, 0, 0, *price - 1); let was = g.image();
            // Choosing a line only tries it on: nothing is paid, owned, worn or saved, and going on, turning the page or leaving ends it. Without the bells it is not sold.
            wait(&mut g, 0.5); go(&mut g, k); assert_eq!((bells(&g), g.trying(), &g.image()[64..]), (*price as i32 - 1, k as u8 + 1, &was[64..]), "{name}: trying on is not free"); tap(&mut g, e); assert_eq!((bells(&g), &g.image()[64..]), (*price as i32 - 1, &was[64..]), "{name} was sold too cheaply");
            for _ in 0..3 { tap(&mut g, right); } assert_eq!((g.chosen(), g.owned()[11]), (0, page)); go(&mut g, k); assert_eq!(g.trying(), k as u8 + 1); go(&mut g, 5); assert_eq!(g.trying(), 0); tap(&mut g, e); assert_eq!((g.owned()[12], &g.image()[64..]), (0, &was[64..]), "{name}: walked away with it"); wait(&mut g, 0.3); tap(&mut g, e); g.hear_out(); for _ in 0..page { tap(&mut g, right); }
            g.setup_quest(6, 0, 0, 0, 250); take(&mut g, k); let o = g.owned();
            assert_eq!(250 - bells(&g), *price as i32, "{name}"); assert!(o[if page == 1 { 0 } else { 2 }] >> k & 1 == 1); let worn = |o: [u8; 13]| if page == 1 { o[1] } else if k < 3 { o[3] } else { o[4] + 3 }; assert_eq!(worn(o) as usize, k + 1, "{name} is not worn"); spent += *price as i32;
            tap(&mut g, e); assert_eq!(worn(g.owned()) as usize, if page == 2 && k > 2 { 3 } else { 0 }); tap(&mut g, e); assert_eq!((worn(g.owned()) as usize, bells(&g)), (k + 1, 250 - *price as i32)); println!("{name}: {price} bells, worn, taken off and put on again free");
        }
    }
    tap(&mut g, right); assert_eq!(g.owned()[11], 0); tap(&mut g, Input { back: true, ..none }); assert_eq!(g.owned()[12], 0, "could not walk away"); assert_eq!(g.owned()[..5], [31, 5, 31, 3, 2]);
    g.setup_room(2); g.setup_quest(6, 0, 0, 0, 250);
    for (k, p) in PIECES.iter().enumerate() {
        assert!(p.ask.contains(&p.price.to_string())); g.setup_quest(6, 0, 0, 0, 250); g.stand(p.near.x, p.near.z); wait(&mut g, 0.3); tap(&mut g, e); assert_eq!((g.owned()[5] >> k & 1, 250 - bells(&g)), (1, p.price as i32), "{}", p.name); spent += p.price as i32;
        wait(&mut g, 1.5); let was = bells(&g); for _ in 0..2 { g.stand(p.near.x, p.near.z); tap(&mut g, e); wait(&mut g, 0.8); } assert_eq!(bells(&g), was); println!("{}: {} bells, touched twice", p.name, p.price);
    }
    assert_eq!((g.owned()[6], g.owned()[7]), (2, 2), "plant and lamp"); wait(&mut g, 6.);
    // Every way through the house is still open: walk to the bed, the shelf and the door with everything in place.
    for (n, x, z) in [("bed", -3.0f32, -0.3f32), ("shelf", 3.3, -1.2), ("mirror", -1.75, -1.6), ("door", 0., 2.4)] { g.stand(0., 0.9); let mut left = 9f32; for _ in 0..150 { let (px, pz, _) = g.place(); let (dx, dz) = (x - px, z - pz); left = dx.hypot(dz); if left < 0.3 { break; } let a = (dx).atan2(dz) - std::f32::consts::PI; g.update(st, &Input { x: a.sin(), y: a.cos(), ..none }); if !(-4.4..4.4).contains(&g.place().0) || g.place().2 { break; } } assert!(left < 0.35, "cannot reach the {n}: {left:.2}"); }
    println!("bed, shelf, mirror and door can all be reached"); g.setup_room(2);
    g.stand(MIRROR.x, MIRROR.z + 0.2); wait(&mut g, 0.3); let was = bells(&g); tap(&mut g, e); assert_eq!(g.owned()[11..], [3, 1]); for k in [0usize, 1, 2] { take(&mut g, k); } assert_eq!(g.owned()[..5], [31, 0, 31, 0, 0]); for k in [0usize, 0, 0, 1, 1, 2] { take(&mut g, k); } assert_eq!((g.owned()[1], g.owned()[3], g.owned()[4], bells(&g)), (3, 2, 1, was)); take(&mut g, 5); assert_eq!(g.owned()[12], 0); println!("mirror: swaps everything for nothing");
    for (k, s) in SITES.iter().enumerate() {
        g.setup(3, 31, 0, 0.3, s.sign.x + 0.5, s.sign.z + 0.4); g.setup_quest(6, 0, 0, 0, 9); wait(&mut g, 0.3); tap(&mut g, e); assert_eq!((g.owned()[8 + k], bells(&g)), (0, 9)); let mut visits = 0;
        while g.owned()[8 + k] < s.steps { g.setup_quest(6, 0, 0, 0, 60); visits += 1; for _ in 0..6 { let (n, b) = (g.owned()[8 + k], bells(&g)); if n == s.steps { break; } tap(&mut g, e); assert_eq!((g.owned()[8 + k], bells(&g)), (n + 1, b - 10), "{}", s.name); spent += 10; } }
        assert_eq!(g.owned()[12], 5, "no dance for {}", s.name); wait(&mut g, 3.); println!("{}: {} bells in {visits} visits", s.name, s.steps as u32 * 10);
    }
    { let f = SITES[0].at; g.setup(3, 31, 0, 0.3, f.x, f.z + 2.2); } g.setup_quest(6, 0, 0, 0, 40); wait(&mut g, 0.4); tap(&mut g, e); assert_eq!(bells(&g), 40); let s = SITES[2].at; g.setup(3, 31, 0, 0.3, s.x + 0.5, s.z - 0.6); g.setup_quest(6, 0, 0, 0, 40); wait(&mut g, 0.4); tap(&mut g, e); assert_eq!(g.owned()[12], 11, "not on the swing");
    for _ in 0..8 { tap(&mut g, Input { jump: true, ..none }); wait(&mut g, 0.5); } tap(&mut g, e); assert_eq!(g.owned()[12], 0); wait(&mut g, 12.); assert!(g.place().2, "the swing threw her off the isle"); println!("splash and swing: free, and she lands safely");
    for n in 0..6 { g.setup(3, 31, 0, 0.3, ROCKETS.x + 0.9, ROCKETS.z + 0.5); g.setup_quest(6, 0, 0, 0, 40); wait(&mut g, 0.3); let b = bells(&g); tap(&mut g, e); tap(&mut g, e); assert_eq!(b - bells(&g), ROCKET_COST as i32, "rocket {n}"); wait(&mut g, 4.); spent += 5; } println!("sky rockets: 5 bells each");
    g.setup(3, 31, 0, 0.3, -0.5, 7.2); g.setup_quest(6, 0, 0, 0, 250); wait(&mut g, 0.3); assert_eq!(bells(&g), 250, "the purse overflowed"); g.setup(3, 31, 0, 0.3, 3., 3.); wait(&mut g, 0.3); let want = g.owned();
    let s = g.snapshot().unwrap(); let mut q = new(Some(&s)); assert_eq!((&q.owned()[..11], bells(&q)), (&want[..11], 250)); assert_eq!((q.image()[12..20].to_vec(), q.image()[64..].to_vec()), (s[12..20].to_vec(), s[64..].to_vec())); println!("saved and loaded: {:?}, 250 bells; {spent} bells spent in all", &want[..11]);
    wait(&mut q, 1.); tap(&mut q, Input { menu: true, ..none }); for _ in 0..110 { q.update(st, &Input { jump: true, ..none }); } assert_eq!((&q.owned()[..11], q.progress().3, q.stats().0), (&[0u8; 11][..], 0, 0), "starting over kept something"); println!("starting over clears it all");
    // On the Playdate the crank goes through the list, A buys and B leaves, on whatever line.
    #[cfg(feature = "mono")] {
        use lumkin_core::pad::{Pad, A, B, DOWN, UP}; let mut p = Pad::NEW; let mut g = new(None); g.setup(3, 31, 0, 0.3, 3., 3.); g.setup_quest(6, 0, 0, 0, 50); g.setup_room(1); g.stand(1.7, 0.2); wait(&mut g, 0.5); tap(&mut g, e); g.hear_out(); wait(&mut g, 0.5);
        let mut step = |g: &mut Game, crank: f32, held: u32| { let i = p.read(g, st, crank, held, 0); g.update(st, &i); };
        for (turn, n) in [(15f32, 6), (90., 1), (5., 18), (-15., 6), (-90., 1), (-5., 18)] { let was = g.chosen() as f32; for _ in 0..n { step(&mut g, turn, 0); } for _ in 0..20 { step(&mut g, 0., 0); } let lines = (g.chosen() as f32 - was).rem_euclid(6.); assert_eq!(lines, 3., "a quarter turn, {turn} degrees at a time"); }
        println!("a quarter turn of the crank moves three lines, fast or slow, both ways");
        for _ in 0..40 { step(&mut g, 0.3, 0); } let was = g.chosen(); for k in [DOWN, UP] { for h in [k, k, k, 0, 0] { step(&mut g, 0., h); } } assert_eq!(g.chosen(), was); while g.chosen() != 1 { step(&mut g, 0., DOWN); step(&mut g, 0., 0); }
        for h in [A, A, 0, 0] { step(&mut g, 0., h); } assert_eq!(bells(&g), 49, "A did not buy the apple"); assert_eq!(g.owned()[12], 1); for h in [B, B, 0, 0, 0, 0] { step(&mut g, 0., h); } assert_eq!((g.owned()[12], bells(&g)), (0, 49), "B did not leave, or the talk began again"); println!("Playdate: crank and D-pad choose, A buys, B leaves");
    }
    // A rocket cheers up a Mope without eating up a milestone: the fifth one cheered by a tune still brings its ten bells.
    { let mut g = new(None); g.setup(3, 31, 127, 0.3, ROCKETS.x + 0.9, ROCKETS.z + 0.5); g.setup_quest(6, 0, 0, 0, 40); wait(&mut g, 0.3); let c = g.fun_state().0; g.setup_mope(ROCKETS.x + 3., ROCKETS.z + 2., 1); tap(&mut g, e); wait(&mut g, 4.); assert_eq!(g.fun_state().0, c, "a rocket counted as a tune"); assert_eq!(bells(&g), 35); println!("rocket and Mope: it smiles, no milestone is used up"); }
    // Friends notice a hat once each, and again when it is another one.
    { let mut g = new(None); g.setup(3, 31, 127, 0.3, FOLK[1].x + 0.9, FOLK[1].z + 0.9); g.setup_quest(6, 0, 0, 0, 0); g.setup_owned([31, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0]); let heard = |g: &mut Game| { let mut n = 0; tap(g, e); let mut on = false; for _ in 0..40 { let s = g.said().contains("raining on YOU"); if s && !on { n += 1; } on = s; if !g.talking() { break; } tap(g, e); } n }; wait(&mut g, 1.); let (a, b) = (heard(&mut g), heard(&mut g)); assert_eq!((a, b), (1, 0), "Mr Moss and the hat: he said {:?}", g.said()); println!("friends notice a new hat, once each"); }
    let l = |k: usize| g.log.get(k); println!("log: food {} hats {} wings {} home {} signs {} rockets {} touched {} mirror {} played {} short {} pages {} worth {}", l(49), l(53), l(54), l(55), l(56), l(57), l(58), l(59), l(60), l(61), l(62), l(63));
}
