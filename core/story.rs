//! Turns `story/story.json`, the one place where the story lives, into the game's own tables. Uses no outside files or crates.
//! The build stops with a plain message when something in there cannot be right: a line that is too long, a step that needs an unknown step, a circle.
use std::{collections::HashMap, fmt::Write, fs, path::Path};

pub enum J { S(String), N(i64), L(Vec<J>), O(HashMap<String, J>) }
impl J {
    fn at(&self, k: &str) -> &J { match self { J::O(m) => m.get(k).unwrap_or_else(|| panic!("story.json: \"{k}\" is missing")), _ => panic!("story.json: no \"{k}\" here") } }
    fn s(&self) -> &str { if let J::S(s) = self { s } else { panic!("story.json: words were expected") } }
    fn n(&self) -> i64 { if let J::N(n) = self { *n } else { panic!("story.json: a number was expected") } }
    fn l(&self) -> &[J] { if let J::L(l) = self { l } else { panic!("story.json: a list was expected") } }
}
fn space(b: &[u8], i: &mut usize) { while *i < b.len() && b[*i].is_ascii_whitespace() { *i += 1; } }
fn read(b: &[u8], i: &mut usize) -> J {
    space(b, i); let bad = |i: usize| -> ! { panic!("story.json: cannot read line {}", b[..i.min(b.len())].iter().filter(|c| **c == b'\n').count() + 1) };
    match b.get(*i) {
        Some(b'"') => { *i += 1; let mut o = vec![]; loop { match b.get(*i) { Some(b'"') => { *i += 1; return J::S(String::from_utf8(o).unwrap()); } Some(b'\\') => { match b.get(*i + 1) { Some(b'n') => o.push(b'\n'), Some(c @ (b'"' | b'\\' | b'/')) => o.push(*c), _ => bad(*i) } *i += 2; } Some(c) => { o.push(*c); *i += 1; } None => bad(*i) } } }
        Some(b'[') => { *i += 1; let mut o = vec![]; loop { space(b, i); match b.get(*i) { Some(b']') => { *i += 1; return J::L(o); } Some(b',') if !o.is_empty() => { *i += 1; o.push(read(b, i)); } Some(_) if o.is_empty() => o.push(read(b, i)), _ => bad(*i) } } }
        Some(b'{') => { *i += 1; let mut o = HashMap::new(); loop { space(b, i); match b.get(*i) { Some(b'}') => { *i += 1; return J::O(o); } Some(b',') if !o.is_empty() => *i += 1, Some(b'"') if o.is_empty() => {} _ => bad(*i) } let J::S(k) = read(b, i) else { bad(*i) }; space(b, i); if b.get(*i) != Some(&b':') { bad(*i); } *i += 1; let v = read(b, i); o.insert(k, v); } }
        Some(c) if c.is_ascii_digit() => { let mut n = 0; while let Some(c) = b.get(*i).filter(|c| c.is_ascii_digit()) { n = n * 10 + (c - b'0') as i64; *i += 1; } J::N(n) }
        _ => bad(*i),
    }
}
/// The longest line that fits the small bar at the top.
const LONG: usize = 40;
fn line(s: &str) -> String { assert!(s.is_ascii(), "story.json: \"{s}\" has a letter that the game's font lacks"); assert!(s.len() <= LONG, "story.json: \"{s}\" is {} letters long, and only {LONG} fit", s.len()); format!("{s:?}") }

pub fn build(from: &str, out: &Path) {
    let text = fs::read(from).unwrap_or_else(|e| panic!("{from}: {e}")); let d = read(&text, &mut 0); let mut o = String::from("// Made from story/story.json by core/story.rs. Do not edit.\n");
    let row = |name: &str, about: &str, v: Vec<String>| format!("/// {about}\npub const {name}: [&str; {}] = [{}];\n", v.len(), v.join(", ")); let words = |k: &str| d.at(k).l().iter().map(|s| line(s.s())).collect::<Vec<_>>();
    // Skills, as bits of `Path::can`.
    let bits: HashMap<&str, i64> = d.at("skills").l().iter().map(|s| (s.at("id").s(), s.at("bit").n())).collect();
    for s in d.at("skills").l() { writeln!(o, "/// {}\npub const {}: u16 = {};", s.at("name").s(), s.at("id").s(), s.at("bit").n()).unwrap(); } writeln!(o, "pub const ALL: u16 = {};", bits.values().sum::<i64>()).unwrap();
    // The seven lands, by number. Number 0 is the home isle.
    let mut lands: Vec<&J> = d.at("lands").l().iter().collect(); lands.sort_by_key(|l| l.at("number").n()); assert!(lands.iter().enumerate().all(|(i, l)| l.at("number").n() == i as i64 + 1), "story.json: the lands must be numbered from 1 without a gap");
    for (name, key, about) in [("CLUES", "clue", "What each neighbour saw on the night the lamp went dark."), ("BACK", "back", "What is said at a way in that is not open yet."), ("WAY", "arrow", "What the arrow says about each land."), ("GO", "go", "And once it is open.")] { o += &row(name, about, std::iter::once("\"\"".into()).chain(lands.iter().map(|l| line(l.at(key).s()))).collect()); }
    let need = |l: &J| l.at("way").l().iter().map(|w| *bits.get(w.s()).unwrap_or_else(|| panic!("story.json: no skill is called {}", w.s()))).sum::<i64>().to_string();
    writeln!(o, "/// The skills that open each land.\npub const KEYS: [u16; {}] = [0, {}];", lands.len() + 1, lands.iter().map(|l| need(l)).collect::<Vec<_>>().join(", ")).unwrap();
    for (name, key, about) in [("FAR", "far", "How many far lights are burning, said when one more is lit."), ("SINGS", "gate_notes", "The gate of Shard Hollow, and the key for its note."), ("FIND_THEM", "find_them", "Who needs help."), ("FAVOURS", "favors", "What the Keeper asks for."), ("HABITS", "sparks", "0 comes out at night, 1 when you keep still, 2 when it hears music, 3 stays up high."), ("GIFT_IS", "weekly", "The surprise of the week.")] { o += &row(name, about, words(key)); }
    // Songs and missions.
    let songs = d.at("songs").l(); o += &row("SONG_NAMES", "The five songs.", songs.iter().map(|s| line(s.at("name").s())).collect()); o += &row("SONG_HELP", "What each song does.", songs.iter().map(|s| line(s.at("help").s())).collect());
    writeln!(o, "pub const SONGS: [[u8; 6]; {}] = [{}];", songs.len(), songs.iter().map(|s| format!("{:?}", s.at("notes").l().iter().map(|n| n.n()).collect::<Vec<_>>())).collect::<Vec<_>>().join(", ")).unwrap();
    let who = |s: &str| ["fern", "moss", "pip", "keeper"].iter().position(|w| *w == s).unwrap_or_else(|| panic!("story.json: {s} gives no missions"));
    let want = |s: &str| match s.split_once(':') { Some(("food", n)) => format!("Want::Food({n})"), Some(("meet", w)) => format!("Want::Meet({})", who(w)), None if s == "song" => "Want::Song".into(), _ => panic!("story.json: a mission cannot want \"{s}\"") };
    let m = d.at("missions").l(); writeln!(o, "/// Who gives the mission, what they need, how they ask, and what they tell you afterwards.\npub const QUESTS: [(u8, Want, &str, &str); {}] = [{}];", m.len(), m.iter().map(|m| format!("({}, {}, {}, {})", who(m.at("from").s()), want(m.at("want").s()), line(m.at("ask").s()), line(m.at("clue").s()))).collect::<Vec<_>>().join(", ")).unwrap();
    // The order of the story: every step, and the steps it cannot do without. The automatic player checks this while it plays.
    let steps = d.at("steps").l(); let at: HashMap<&str, usize> = steps.iter().enumerate().map(|(i, s)| (s.at("id").s(), i)).collect(); assert!(at.len() == steps.len() && steps.len() <= 32, "story.json: two steps have the same name, or there are more than 32");
    let of = |s: &J, k: &str| s.at(k).l().iter().map(|n| *at.get(n.s()).unwrap_or_else(|| panic!("story.json: \"{}\" needs \"{}\", which is no step", s.at("id").s(), n.s()))).collect::<Vec<_>>();
    let any = |s: &J| if let J::O(m) = s { if m.contains_key("either") { of(s, "either") } else { vec![] } } else { vec![] };
    for (i, s) in steps.iter().enumerate() { let _ = of(s, "helps"); assert!(of(s, "needs").iter().chain(&any(s)).all(|n| *n < i), "story.json: \"{}\" must come after everything it needs", s.at("id").s()); }
    writeln!(o, "/// Every step of the story, which steps come before it, and of which one is enough, as bits.\npub const STEPS: [(&str, u32, u32); {}] = [{}];", steps.len(), steps.iter().map(|s| { let bits = |v: Vec<usize>| v.iter().fold(0u32, |a, n| a | 1 << n); format!("({:?}, {}, {})", s.at("id").s(), bits(of(s, "needs")), bits(any(s))) }).collect::<Vec<_>>().join(", ")).unwrap();
    fs::write(out.join("story.rs"), o).unwrap();
}
