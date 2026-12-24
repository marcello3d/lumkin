// Shapes the land by itself, without the rest of the game: landtool OUT. For trying things out while working on the land.
#[allow(dead_code)] #[path = "src/math.rs"] mod math;
#[allow(dead_code)] #[path = "src/lay.rs"] mod lay;
mod shape;
fn main() { shape::build(std::path::Path::new(&std::env::args().nth(1).unwrap())); }
