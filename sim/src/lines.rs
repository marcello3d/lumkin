//! `lines`: lays out every speech and every short line in the game as this machine shows it, and fails on a word that is cut, a letter the font lacks,
//! a speech that needs more than its box, a hint of over 38 letters, or a key the machine does not have. Run it with both simulators.
//! `lines all` lists them too, with where each is from. It reads the sources themselves, so nobody has to remember to add a line anywhere.
use lumkin_core::game::talk::{lay, VOICES, WIDE}; use lumkin_core::{Game, Input};
/// Files with no words for the player in them.
const MUTE: [&str; 12] = ["player.rs", "cast.rs", "log.rs", "mono.rs", "audio.rs", "column.rs", "crisp.rs", "reel.rs", "font.rs", "gfx.rs", "math.rs", "lib.rs"];
/// Longest hint or goal, whose panel just fits, and longest line at the top, whose words do. The longest name a pet can have is put in for `@`.
const HINT: usize = 38; const SAID: usize = 39; const NAME: &[u8] = b"WWWWWWWW";
/// Shown on one of the machines only, so they may name its keys.
const KEYBOARD: [&str; 6] = ["now you! (M: sound on)", "Not saved! Press K again", "M: sound on", "- = volume  M: off", "watch... (M: hear it)", "K: save"]; const PLAYDATE: [&str; 2] = ["hold B", "MENU: map & songs, new egg"];
/// Said at the top although they stand in a table; to be struck off here once they are rewritten for the box.
const OLD: [&str; 1] = ["My nose always knows when they are done"];
#[derive(Clone, Copy, PartialEq, Debug)] enum Kind { Box, Small, Other }
struct Line { file: String, at: usize, kind: Kind, text: String }

/// The source with everything inside quotes and comments blanked out, and each string with where it began.
fn read(s: &str) -> (Vec<u8>, Vec<(usize, String)>) {
    let b = s.as_bytes(); let mut code = b.to_vec(); let mut found = vec![]; let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"//") { while i < b.len() && b[i] != b'\n' { code[i] = b' '; i += 1; } }
        else if b[i..].starts_with(b"/*") { while i < b.len() && !b[i..].starts_with(b"*/") { code[i] = b' '; i += 1; } }
        else if b[i] == b'\'' && (b.get(i + 2) == Some(&b'\'') || b.get(i + 1) == Some(&b'\\')) { let mut j = i + 1; if b[j] == b'\\' { j += 1; } j += 1; while j < b.len() && b[j] != b'\'' { j += 1; } for c in &mut code[i..=j] { *c = b' '; } i = j + 1; }
        else if b[i] == b'"' {
            let start = i; let bytes = i > 0 && b[i - 1] == b'b'; let mut t = vec![]; i += 1;
            while i < b.len() && b[i] != b'"' { if b[i] == b'\\' { i += 1; match b[i] { b'x' => { t.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap()); i += 2; } b'n' => t.push(b'\n'), b'"' | b'\\' => t.push(b[i]), _ => {} } } else { t.push(b[i]); } i += 1; }
            for c in &mut code[start..=i] { *c = b' '; } if !bytes { found.push((start, String::from_utf8_lossy(&t).to_string())); } i += 1;
        } else { i += 1; }
    }
    (code, found)
}
/// From an opening bracket, or the start of a `const`, to where it ends.
fn span(c: &[u8], from: usize, stop: u8) -> usize { let mut deep = 0; for i in from..c.len() { match c[i] { b'(' | b'[' | b'{' => deep += 1, b')' | b']' | b'}' => { deep -= 1; if deep == 0 && stop == b')' { return i; } } b';' if deep == 0 && stop == b';' => return i, _ => {} } } c.len() }
fn gather() -> Vec<Line> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../core/src"); let mut files = vec![]; for d in [root.to_string(), format!("{root}/voices")] { for f in std::fs::read_dir(d).unwrap() { let p = f.unwrap().path(); if p.extension().is_some_and(|e| e == "rs") { files.push(p); } } } files.sort();
    let mut all = vec![];
    for p in files {
        let file = p.strip_prefix(root).unwrap().to_string_lossy().to_string(); if MUTE.contains(&file.as_str()) { continue; }
        let s = std::fs::read_to_string(&p).unwrap(); let (code, found) = read(&s); let text = String::from_utf8_lossy(&code).to_string(); assert_eq!(text.len(), s.len(), "{file}: letters beyond plain ones outside of quotes");
        let mut spans = vec![];
        for (at, _) in text.match_indices("const ").chain(text.match_indices("static ")) { let end = span(&code, at, b';'); let head = &text[at..text[at..end].find('=').map_or(end, |k| at + k)]; if head.contains("Speech") { spans.push((at, end, Kind::Box)); } }
        for (word, kind) in [("speak(", Kind::Box), ("speak_then(", Kind::Box), ("chat(", Kind::Box), ("say(", Kind::Small), ("tell(", Kind::Small), ("then(", Kind::Small), ("say_n(", Kind::Small), ("tale_ask(", Kind::Small), ("tale_ready(", Kind::Small), ("tale_end(", Kind::Small)] {
            for (at, _) in text.match_indices(word) { if at > 0 && matches!(code[at - 1], b'.' | b' ') && !text[..at].ends_with("fn ") { let from = at + word.len() - 1; spans.push((from, span(&code, from, b')'), kind)); } } }
        for (at, t) in found { let kind = spans.iter().filter(|s| s.0 <= at && at < s.1).max_by_key(|s| s.0).map_or(Kind::Other, |s| s.2);
            if kind == Kind::Other && (!t.contains(' ') || !t.bytes().any(|c| c.is_ascii_alphabetic()) || t.contains(['{', '\n'])) || t.trim().is_empty() { continue; }
            all.push(Line { at: s[..at].matches('\n').count() + 1, file: file.clone(), kind, text: t }); }
    }
    // The speeches live in `story/story.json`; `at` is which text of the speech it is.
    let other = if cfg!(feature = "mono") { "Cardputer" } else { "Playdate" };
    for (id, only, say) in lumkin_core::story::EVERY { if *only != other { for (k, t) in say.iter().enumerate() { all.push(Line { at: k + 1, file: format!("story.json {id}"), kind: Kind::Box, text: t.to_string() }); } } }
    all
}
/// The line with this machine's names for the keys.
fn here(s: &str) -> String { #[cfg(feature = "mono")] { let mut room = [0; 64]; return String::from_utf8_lossy(lumkin_core::mono::button(s.as_bytes(), &mut room)).to_string(); } #[cfg(not(feature = "mono"))] s.to_string() }
/// What is wrong with it, if anything.
fn wrong(l: &Line) -> Vec<String> {
    let mut bad = vec![]; let arrows = cfg!(feature = "mono"); let odd = |c: &u8| !(*c == b' ' || arrows && (1..=4).contains(c) || (33..=122).contains(c) && lumkin_core::font::glyph(*c).iter().any(|x| *x != 0));
    let shown = if l.kind == Kind::Box {
        let mut shown = String::new(); let (mut from, mut boxes) = (0, 0);
        loop { let p = lay(&l.text, from, NAME); boxes += 1; if p.cut { bad.push(format!("a word of over {WIDE} letters is cut")); } for r in 0..p.n.len() { shown += p.row(r); shown.push(' '); } from = p.next as usize; if from == 0 || boxes > 9 { break; } }
        if boxes > 1 { bad.push(format!("needs {boxes} boxes: make it shorter, or two texts")); }
        // The same words come out as went in, so nothing got lost on the way.
        let (a, b) = (l.text.split_whitespace().count(), shown.split_whitespace().count()); if a != b { bad.push(format!("{a} words went in and {b} came out")); } shown
    } else { let s = here(&l.text); let most = if l.kind == Kind::Small || OLD.contains(&l.text.as_str()) { SAID } else { HINT }; if s.len() > most { bad.push(format!("{} letters, {most} fit", s.len())); } s };
    if let Some(c) = shown.bytes().find(odd) { bad.push(format!("the font has no '{}'", c as char)); }
    let words: Vec<&str> = shown.split(|c: char| !c.is_ascii_alphanumeric() && c != '\'' && c != '-').collect();
    let keys: &[&str] = if arrows { &["E", "Z", "TAB", "ENTER", "ESC", "ASDFG", "S", "D", "F", "G", "Q", "K", "M", "P", "arrows", "keyboard"] } else { &["MENU", "B", "D-pad"] }; let only = if arrows { &KEYBOARD[..] } else { &PLAYDATE[..] };
    // Notes have another name on each machine, so only the short lines, which have a table for it, may name them.
    if only.contains(&l.text.as_str()) { return bad; }
    if let Some(w) = words.iter().find(|w| keys.contains(w) || l.kind == Kind::Box && matches!(**w, "S" | "D" | "F" | "G" | "ASDFG" | "arrows" | "keys")) { bad.push(format!("there is no '{w}' here")); }
    bad
}
pub fn run(list: bool, new: fn(u32) -> Box<Game>) {
    let all = gather(); let mut n = 0; let count = |k: Kind| all.iter().filter(|l| l.kind == k).count();
    for l in &all { let bad = wrong(l); if list || !bad.is_empty() { println!("{}:{}\t{:?}\t{}{}", l.file, l.at, l.kind, l.text, if bad.is_empty() { String::new() } else { format!("\t<-- {}", bad.join("; ")) }); } n += bad.len(); }
    n += manners(list, new);
    for v in &VOICES { assert!(v.name.len() <= 20 && v.hz > 80.); }
    println!("lines: {} speeches in the box, {} short lines, {} hints and other words, {n} wrong", count(Kind::Box), count(Kind::Small), count(Kind::Other)); if n > 0 { std::process::exit(1); }
}
/// Does the box behave? It goes by itself, by E and by walking on, it does not vanish under a key that was already down, and Miss Fern does not repeat herself.
fn manners(list: bool, new: fn(u32) -> Box<Game>) -> usize {
    const DT: f32 = 1. / 30.; const SAY: &[&str] = &["What a peculiar evening! The meadow murmurs, the lamp is stubborn, and somebody has borrowed my best hat.", "Hold E, @, and listen. No? Then have a look at the map: TAB."]; let none = Input::default(); let e = Input { action: true, ..none }; let up = Input { y: 1., ..none };
    let mut bad = 0; let mut see = |what: &str, ok: bool, much: String| { println!("{} {what}: {much}", if ok { "ok  " } else { "BAD " }); bad += !ok as usize; };
    let open = || { let mut g = new(7); g.setup(3, 31, 5, 0.3, 3., 3.); for _ in 0..30 { g.update(DT, &none); } g.setup_speech(0, SAY); g };
    let secs = |g: &mut Game, i: Input| { let mut n = 0; while g.talking() && n < 3000 { g.update(DT, &i); n += 1; } n as f32 * DT };
    let mut g = open(); let t = secs(&mut g, none); see("goes by itself", (12. ..30.).contains(&t), format!("after {t:.1} s"));
    let mut g = open(); let t = secs(&mut g, up); see("walking on closes it", (0.3..0.8).contains(&t), format!("after {t:.1} s"));
    let mut g = new(7); g.setup(3, 31, 5, 0.3, 3., 3.); for _ in 0..30 { g.update(DT, &up); } g.setup_speech(0, SAY); let t = secs(&mut g, up); see("a key that was already down closes it once it can be read", (3. ..6.5).contains(&t), format!("after {t:.1} s"));
    let mut g = open(); let mut n = 0; while g.talking() && n < 20 { g.update(DT, &e); g.update(DT, &none); n += 1; } see("E shows it all, then goes on", n == 4, format!("{n} presses for {} texts", SAY.len()));
    let mut g = open(); for _ in 0..120 { g.update(DT, &e); } see("E held down is one press only", g.box_says().is_some_and(|b| SAY[0] == b.1 && b.2), format!("{:?}", g.box_says()));
    // In the school, all missions done, day and night: eight times E.
    let mut g = new(7); g.setup(3, 31, 127, 0.3, 3., 3.); g.setup_quest(6, 0, 0, 0, 40); g.setup_room(0); g.stand(0.4, -0.7); for _ in 0..30 { g.update(DT, &none); }
    let mut heard = vec![]; for _ in 0..8 { g.update(DT, &e); g.update(DT, &none); heard.extend(g.box_says().map(|b| b.1)); while g.talking() { g.update(DT, &e); g.update(DT, &none); } } let all = heard.len(); let twice = heard.windows(2).any(|w| w[0] == w[1]); let mut some = heard.clone(); some.sort(); some.dedup();
    see("Miss Fern has something new to say", all == 8 && some.len() >= 5 && !twice, format!("{} different ones in {all}", some.len()));
    // A land's story ends: the thanks, what the neighbor saw that night, what the next step needs, and the far light, in this order and with nothing lost.
    for (k, (x, z), can, had, stage, want) in [(5usize, (-28.7f32, 45.7f32), 1u16, 0u8, 1u8, &["happy sighs", "heard it hum", "Two buns", "a light comes on"][..]), (2, (33.2, 8.4), 0xff, 0x20, 2, &["Marigold", "whale flew low", "far light"]), (3, (-43.8, 5.5), 0x7, 0x24, 2, &["Titter, Glim", "small round thing", "climb", "old lamp ticks", "Perhaps now"]),
        (1, (7.4, 46.6), 0xfeff, 0x2c, 3, &["All three", "no wind blew", "far lights"]), (4, (4.5, -50.5), 0xfeff, 0x2e, 3, &["Golden hour", "your egg came", "far lights"]), (6, (-32.4, -33.2), 0xfeff, 0x3e, 3, &["fireflies", "nobody said", "far lights"])] {
        let (x, z) = lumkin_core::lay::now(x, z).unwrap(); let mut g = new(7); g.setup(stage, 31, 127, 0.3, x, z); g.setup_path(can, 0xfe, had); g.setup_ready(k); g.drop_off(x, z); for _ in 0..40 { g.update(DT, &none); } g.go_host(k);
        let mut heard: Vec<&str> = vec![]; for _ in 0..3 { if heard.is_empty() { g.update(DT, &e); for _ in 0..3000 { g.update(DT, &none); if let Some(b) = g.box_says() { if b.2 { if heard.last() != Some(&b.1) { heard.push(b.1); } } } } } }
        let mut at = 0; let ok = want.iter().all(|w| match heard[at..].iter().position(|h| h.contains(w)) { Some(n) => { at += n; true } None => false }); let mut one = heard.clone(); one.sort(); one.dedup();
        see(&format!("the end of story {k}"), ok && one.len() == heard.len(), if list { format!("\n      {}", heard.join("\n      ")) } else { format!("{} boxes", heard.len()) });
    }
    bad
}
