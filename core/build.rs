//! Grows the trees and paints them, once, while the game is being compiled. Uses no outside files.
//! Each tree is built in 3D (trunk, limbs, twigs, thousands of leaves), then painted from twelve sides at four sizes.
//! One byte per texel: the high half is leaf brightness (0 = no leaf), the low half is the wood behind it
//! (0 = none, 1..=10 = bark, 11..=13 = wood that carries snow in winter,
//! 14 and 15 = snow with nothing behind it, there only in winter).
// The land is shaped by the game's own arithmetic, so that the old isle comes out exactly as it always was.
#[allow(dead_code)] #[path = "src/math.rs"] mod math;
#[allow(dead_code)] #[path = "src/lay.rs"] mod lay;
mod shape;
mod story;
use std::{env, fs, path::Path};
type P = [f32; 3];
const VIEWS: usize = 12;
const BIG: usize = 512; // painted at four times the largest stored size
const SIZES: [usize; 4] = [128, 64, 32, 16];

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 { let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; (x >> 8) as f32 / 16_777_216.0 }
    fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    fn ball(&mut self) -> P { loop { let p = [self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)]; let d = dot(p, p); if d < 1.0 && d > 1e-3 { return p; } } }
}
fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn mul(a: P, k: f32) -> P { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: P) -> P { mul(a, 1.0 / dot(a, a).sqrt().max(1e-6)) }
fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// A length of wood, thinner at the far end. `id` keeps bark grain running from one length into the next.
struct Seg { a: P, b: P, ra: f32, rb: f32, id: f32 }
struct Leaf { p: P, n: P, r: f32, tone: f32 }
struct Tree { wood: Vec<Seg>, snow: Vec<(P, P, f32)>, tips: Vec<(P, f32)>, leaves: Vec<Leaf> }

impl Tree {
    /// A limb that wanders a little, then forks. Sunlight pulls the ends of long limbs upwards.
    fn limb(&mut self, r: &mut Rng, mut p: P, mut d: P, len: f32, rad: f32, depth: u32, lift: f32) {
        let steps = if depth > 2 { 4 } else { 3 }; let id = r.f(); let end = if depth == 0 { 0.35 } else { 0.68 };
        for k in 0..steps {
            let (f, g) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
            d = norm(add(add(d, mul(r.ball(), 0.24)), [0., lift, 0.])); let q = add(p, mul(d, len / steps as f32));
            self.wood.push(Seg { a: p, b: q, ra: rad * mix(1., end, f), rb: rad * mix(1., end, g), id });
            // Small shoots along the way.
            if depth > 0 && depth < 4 && k > 0 && r.f() < 0.5 { let s = norm(add(d, mul(norm(cross(d, r.ball())), 1.3))); self.limb(r, q, s, len * 0.5, rad * 0.4, 0, lift); }
            p = q;
        }
        if depth <= 1 { self.tips.push((p, if depth == 0 { 0.8 } else { 1.0 })); }
        if depth == 0 { return; }
        let n = if r.f() < 0.45 { 3 } else { 2 }; let turn = r.r(0., 6.283); let u = norm(cross(d, if d[1].abs() > 0.9 { [1., 0., 0.] } else { [0., 1., 0.] })); let w = cross(d, u);
        for k in 0..n {
            let a = turn + k as f32 * 6.283 / n as f32 + r.r(-0.4, 0.4); let open = r.r(0.55, 0.95);
            let s = norm(add(d, mul(add(mul(u, a.cos()), mul(w, a.sin())), open)));
            let l = len * r.r(0.68, 0.86); self.limb(r, p, s, l, rad * end * if n == 2 { 0.82 } else { 0.72 }, depth - 1, lift);
        }
    }
    fn grow(kind: usize) -> Tree {
        let mut r = Rng([0x2ff3008a, 0x747458aa][kind]); let mut t = Tree { wood: vec![], snow: vec![], tips: vec![], leaves: vec![] };
        // (fork height, trunk radius, limbs, how far they lean out)
        let (fork, rad, limbs, lean) = [(0.29, 0.040, 4, 1.45), (0.33, 0.034, 4, 0.85)][kind];
        let mut p = [0., 0., 0.]; let mut d = [0.05, 1., 0.03]; let n = 9; let id = r.f();
        let wide = |h: f32| rad * (1.0 - 0.9 * h) + 0.034 * (-h / 0.035).exp();
        for k in 0..n { let h = fork * k as f32 / n as f32; let h2 = fork * (k + 1) as f32 / n as f32; d = norm(add(d, mul(r.ball(), 0.13))); let q = add(p, mul(d, fork / n as f32)); t.wood.push(Seg { a: p, b: q, ra: wide(h), rb: wide(h2), id }); p = q; }
        // Roots gripping the ground.
        for k in 0..6 { let a = k as f32 * 1.047 + r.r(-0.3, 0.3); let l = r.r(0.075, 0.115); let o = [a.cos(), 0., a.sin()]; t.wood.push(Seg { a: add(mul(o, rad * 0.55), [0., 0.052, 0.]), b: add(mul(o, l), [0., 0.002, 0.]), ra: 0.021, rb: 0.007, id: r.f() }); }
        let turn = r.r(0., 6.283);
        for k in 0..limbs { let a = turn + k as f32 * 6.283 / limbs as f32 + r.r(-0.35, 0.35); let o = lean * r.r(0.75, 1.15); let l = 0.185 * r.r(0.85, 1.15); t.limb(&mut r, p, norm([a.cos() * o, 1., a.sin() * o]), l, rad * 0.60, 3, 0.03); }
        // One limb carries on up the middle.
        t.limb(&mut r, p, norm([0.12, 1., -0.1]), [0.17, 0.24][kind], rad * 0.66, 3 + (kind == 1) as u32, 0.07);
        // Fit the crown into the picture.
        let top = t.tips.iter().fold(0f32, |a, q| a.max(q.0[1])); let mut far: Vec<f32> = t.tips.iter().map(|q| q.0[0].hypot(q.0[2])).collect(); far.sort_by(|a, b| a.partial_cmp(b).unwrap()); let side = far[far.len() * 4 / 5] * 1.12;
        let blob = [0.082, 0.074][kind]; let (ky, kx) = ((0.985 - blob * 0.75 - fork) / (top - fork), ([0.485, 0.41][kind] - blob) / side);
        let fit = |q: P| { let h = q[1] - fork; if h > 0.0 { let f = (h * 6.0).min(1.0);
            // Limbs that reach much further than the others are drawn in.
            let d = q[0].hypot(q[2]) / side; let kx = kx * if d > 0.75 { (0.75 + 0.25 * ((d - 0.75) / 0.25).tanh()) / d } else { 1.0 };
            [q[0] * mix(1., kx, f), fork + h * ky * (1.0 - 0.34 * (d * d).min(1.2) * f), q[2] * mix(1., kx, f)] } else { q } };
        for s in &mut t.wood { s.a = fit(s.a); s.b = fit(s.b); } for q in &mut t.tips { q.0 = fit(q.0); }
        for w in &t.wood {
            let d = norm(add(w.b, mul(w.a, -1.))); let flat = 1.0 - d[1].abs(); if w.a[1] < 0.2 || flat < 0.10 + 0.3 * r.f() { continue; }
            let k = (w.ra + w.rb) * 0.5; let up = [0., k * 0.75 + 0.0015, 0.]; let (f, g) = (r.r(0., 0.2), r.r(0.7, 1.)); let v = add(w.b, mul(w.a, -1.)); t.snow.push((add(add(w.a, mul(v, f)), up), add(add(w.a, mul(v, g)), up), k * 0.62 + 0.0022));
        }
        for (q, _) in &t.tips { if r.f() < 0.55 { let o = mul(r.ball(), 0.012); t.snow.push((add(*q, o), add(*q, mul(o, -1.)), r.r(0.006, 0.011))); } }
        // Leaves gather in flattened, ragged tufts around the ends of the twigs.
        for (c, size) in std::mem::take(&mut t.tips) {
            let b = blob * size * r.r(0.75, 1.2); let tone = r.r(-0.05, 0.05);
            for _ in 0..([60.0, 46.0][kind] * size) as usize { let o = r.ball(); let l = dot(o, o).sqrt(); let o = mul(o, l.powf(-0.45)); let n = norm(add(add(mul(o, 1.0), mul(r.ball(), 0.75)), [0., 0.35, 0.]));
                t.leaves.push(Leaf { p: add(c, [o[0] * b, o[1] * b * 0.70, o[2] * b]), n, r: r.r(0.0085, 0.0135), tone: tone + r.r(-0.09, 0.09) }); }
        }
        t
    }
    /// How much light gets to `p` coming from direction `l`, through the leaves in between.
    fn light(dens: &[f32], p: P, l: P) -> f32 {
        let mut s = 0.0; let mut k = 1.2; while k < 16.0 { let q = add(p, mul(l, k / 40.0)); if let Some(i) = cell(q) { s += dens[i]; } k += 1.0; } (-s * 0.055).exp()
    }
    fn paint(&self, view: usize, out: &mut Vec<u8>) {
        let (s, c) = (view as f32 * std::f32::consts::TAU / VIEWS as f32).sin_cos();
        // Across, up, and towards the viewer.
        let turn = |p: P| [-p[0] * c + p[2] * s, p[1], p[0] * s + p[2] * c];
        let mut dens = vec![0f32; 40 * 40 * 40]; for l in &self.leaves { if let Some(i) = cell(l.p) { dens[i] += 1.0; } }
        let sun = norm([-0.25, 1.0, 0.45]); let back = [-sun[0] * c + sun[2] * s, sun[1], sun[0] * s + sun[2] * c]; // `turn` undoes itself
        let mut wood = vec![(-9f32, 0f32); BIG * BIG]; let mut leaf = vec![(-9f32, 0f32); BIG * BIG]; let mut snow = leaf.clone(); let big = BIG as f32;
        for w in &self.wood {
            let (a, b) = (turn(w.a), turn(w.b)); let (ax, ay, bx, by) = ((a[0] + 0.5) * big, (1.0 - a[1]) * big, (b[0] + 0.5) * big, (1.0 - b[1]) * big);
            let (ra, rb) = (w.ra.max(0.0034) * big, w.rb.max(0.0034) * big); let m = ra.max(rb); let (dx, dy) = (bx - ax, by - ay); let ll = (dx * dx + dy * dy).max(1e-3); let l = ll.sqrt();
            let shade = 0.45 + 0.55 * Tree::light(&dens, mul(add(w.a, w.b), 0.5), back); let flat = 1.0 - ((w.b[1] - w.a[1]) / dot(add(w.b, mul(w.a, -1.)), add(w.b, mul(w.a, -1.))).sqrt()).abs();
            for y in (ay.min(by) - m).max(0.) as usize..((ay.max(by) + m + 1.).max(0.) as usize).min(BIG) { for x in (ax.min(bx) - m).max(0.) as usize..((ax.max(bx) + m + 1.).max(0.) as usize).min(BIG) {
                let (px, py) = (x as f32 + 0.5 - ax, y as f32 + 0.5 - ay); let t = ((px * dx + py * dy) / ll).clamp(0., 1.); let (ex, ey) = (px - dx * t, py - dy * t); let r = mix(ra, rb, t);
                let q = (ex * ex + ey * ey) / (r * r); if q > 1.0 { continue; }
                let nz = (1.0 - q).sqrt(); let z = mix(a[2], b[2], t) + nz * r / big; let i = y * BIG + x; if z <= wood[i].0 { continue; }
                let n = [ex / r, -ey / r, nz]; let round = ((px * dy - py * dx) / l / r).clamp(-1., 1.).asin();
                // Bark: long ridges that follow the wood, with dark cracks between them.
                let g = noise(round * 3.4 + w.id * 50.0, (w.a[1] + (w.b[1] - w.a[1]) * t) * 26.0 + w.id * 9.0); let grain = if r > 5.0 { 1.0 - 0.75 * (1.0 - (g - 0.5).abs() * 5.0).max(0.) } else { 0.85 };
                let lum = (0.22 + 0.78 * dot(n, sun).max(0.)) * shade * grain + 0.06;
wood[i] = (z, lum); if n[1] > 0.30 + 0.5 * (1.0 - flat) + 0.25 * (g - 0.5) && flat > 0.12 { snow[i] = (z + 1e-5, 0.3 + 0.7 * dot(n, sun).max(0.)); }
            } }
        }
        // Snow lies along the top of every limb that is not too steep, and in little heaps on the twigs.
        for (a, b, r) in &self.snow {
            let (a, b) = (turn(*a), turn(*b)); let (ax, ay, bx, by, r) = ((a[0] + 0.5) * big, (1.0 - a[1]) * big, (b[0] + 0.5) * big, (1.0 - b[1]) * big, r * big); let (dx, dy) = (bx - ax, by - ay); let ll = (dx * dx + dy * dy).max(1e-3);
            for y in (ay.min(by) - r).max(0.) as usize..((ay.max(by) + r + 1.).max(0.) as usize).min(BIG) { for x in (ax.min(bx) - r).max(0.) as usize..((ax.max(bx) + r + 1.).max(0.) as usize).min(BIG) {
                let (px, py) = (x as f32 + 0.5 - ax, y as f32 + 0.5 - ay); let t = ((px * dx + py * dy) / ll).clamp(0., 1.); let (ex, ey) = (px - dx * t, (py - dy * t) * 1.25); let q = (ex * ex + ey * ey) / (r * r); if q > 1.0 { continue; }
                let nz = (1.0 - q).sqrt(); let z = mix(a[2], b[2], t) + nz * r / big; let i = y * BIG + x; if z > snow[i].0 { snow[i] = (z, 0.35 + 0.65 * dot([ex / r, -ey / r, nz], sun).max(0.)); }
            } }
        }
        for f in &self.leaves {
            let p = turn(f.p); let n = turn(f.n); let (cx, cy) = ((p[0] + 0.5) * big, (1.0 - p[1]) * big);
            let lit = Tree::light(&dens, f.p, back); let open = Tree::light(&dens, f.p, [0., 1., 0.]);
            let d = dot(n, sun); let lum = 0.10 + 0.72 * lit * (0.30 + 0.70 * d.max(0.)) + 0.16 * open + f.tone * (0.5 + lit) + 0.10 * (p[1] - 0.6);
            // A pointed oval, seen at a slant.
            let a = f.tone * 90.0 + p[0] * 300.0; let (sa, ca) = a.sin_cos(); let (lo, wi) = (f.r * big, f.r * big * mix(0.42, 0.75, n[2].abs()));
            for y in (cy - lo).max(0.) as usize..((cy + lo + 1.).max(0.) as usize).min(BIG) { for x in (cx - lo).max(0.) as usize..((cx + lo + 1.).max(0.) as usize).min(BIG) {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy); let (u, v) = ((dx * ca + dy * sa) / lo, (dy * ca - dx * sa) / wi); if u.abs() + v * v > 1.0 { continue; }
                let i = y * BIG + x; if p[2] > leaf[i].0 { leaf[i] = (p[2], lum + 0.05 * v); }
            } }
        }
        // Spread brightness over the whole range, ignoring the few darkest and brightest.
        let mut all: Vec<f32> = leaf.iter().zip(&wood).filter(|(l, w)| l.0 > w.0).map(|(l, _)| l.1).collect(); all.sort_by(|a, b| a.partial_cmp(b).unwrap()); let (lo, hi) = (all[all.len() / 40], all[all.len() * 39 / 40]);
        for size in SIZES {
            let k = BIG / size; let kk = (k * k) as f32; let mut ends = vec![];
            for y in 0..size { let (mut first, mut last) = (size, 0);
                for x in 0..size {
                    let (mut nl, mut nw, mut na, mut ns, mut np, mut ll, mut lw, mut lb) = (0., 0., 0., 0., 0., 0., 0., 0.);
                    for j in y * k..(y + 1) * k { for i in x * k..(x + 1) * k {
                        let (l, w, s) = (leaf[j * BIG + i], wood[j * BIG + i], snow[j * BIG + i]);
                        if s.0 + 0.004 > w.0 && s.0 > -5. { na += 1.; ns += 1.; lw += s.1; if w.0 < -5. { np += 1.; } } else if w.0 > -5. { na += 1.; lb += w.1; }
                        if l.0 > w.0 { nl += 1.; ll += l.1; } else if w.0 > -5. { nw += 1.; }
                    } }
                    let mut t = 0u8;
                    if nl > nw && nl + nw > kk * 0.40 { t |= ((((ll / nl - lo) / (hi - lo)) * 14.0 + 1.5).clamp(1., 15.) as u8) << 4; }
                    if na > kk * if k > 4 { 0.20 } else { 0.26 } { let snow = if ns > 0. { lw / ns } else { 0. };
                        t |= if na - np < kk * 0.16 { 14 + (snow > 0.62) as u8 } else if ns > na * 0.42 { 11 + (snow * 3.2).clamp(0., 2.) as u8 } else { 1 + ((lb / (na - ns)) * 11.0).clamp(0., 9.) as u8 }; }
                    if t > 0 { first = first.min(x); last = x + 1; }
                    out.push(t);
                }
                ends.extend([first.min(last) as u8, last as u8]);
            }
            out.extend(ends);
        }
    }
}
fn cell(p: P) -> Option<usize> { let f = |v: f32| { let i = (v * 40.0).floor(); if (0.0..40.0).contains(&i) { Some(i as usize) } else { None } }; Some(f(p[0] + 0.5)? + f(p[1])? * 40 + f(p[2] + 0.5)? * 1600) }
fn noise(x: f32, y: f32) -> f32 {
    let h = |x: f32, y: f32| { let mut h = (x as i32 as u32).wrapping_mul(0x9E37_79B9) ^ (y as i32 as u32).wrapping_mul(0x85EB_CA6B); h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 };
    let (fx, fy) = (x.floor(), y.floor()); let (tx, ty) = (x - fx, y - fy); let (tx, ty) = (tx * tx * (3. - 2. * tx), ty * ty * (3. - 2. * ty));
    mix(mix(h(fx, fy), h(fx + 1., fy), tx), mix(h(fx, fy + 1.), h(fx + 1., fy + 1.), tx), ty)
}
fn main() {
    for f in ["build.rs", "shape.rs", "src/lay.rs", "src/math.rs", "story.rs", "../story/story.json"] { println!("cargo:rerun-if-changed={f}"); }
    let out = env::var("OUT_DIR").unwrap(); let out = Path::new(&out); shape::build(out); story::build("../story/story.json", out);
    // The trees take longer, so they are kept from last time unless this file has changed. (The land changes often while it is being worked on.)
    let me = include_str!("build.rs"); let sum = me.bytes().fold(5381u64, |h, b| h.wrapping_mul(33) ^ b as u64).to_string();
    if fs::read_to_string(out.join("trees.sum")).is_ok_and(|s| s == sum) && out.join("trees4.bin").exists() { return; }
    let mut bin = vec![]; for kind in 0..2 { let t = Tree::grow(kind); for v in 0..VIEWS { t.paint(v, &mut bin); } }
    fs::write(out.join("trees4.bin"), small(&bin)).unwrap(); fs::write(out.join("trees.bin"), bin).unwrap(); fs::write(out.join("trees.sum"), sum).unwrap();
}
/// The same trees for the Playdate: half a byte to the texel, first the row ends of all sizes, then in leaf, then bare. Fetching them is most of the work of drawing one there.
/// In leaf: 0 nothing, 1..=10 leaves from dark to light, 11..=13 bark, 14 bark that could carry snow. Bare: the wood as it is.
fn small(bin: &[u8]) -> Vec<u8> {
    let mut out = vec![]; let mut at = 0;
    while at < bin.len() { for size in SIZES { let (tex, ends) = (&bin[at..at + size * size], &bin[at + size * size..at + size * size + 2 * size]); at += size * size + 2 * size; out.extend(ends);
        let leaf = |t: u8| if t > 15 { 1 + ((t >> 4) - 1) * 9 / 14 } else { match t { 0 | 14 | 15 => 0, 1..=10 => 11 + (t - 1) * 3 / 10, _ => 14 } };
        for p in tex.chunks(2) { out.push(leaf(p[0]) | leaf(p[1]) << 4); } for p in tex.chunks(2) { out.push(p[0] & 15 | p[1] << 4); } } }
    out
}
