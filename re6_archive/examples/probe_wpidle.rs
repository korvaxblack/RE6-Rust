//! `probe_wpidle <lmt> <block> [frame]`: every track's sampled value (bone, usage) at a frame.
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let id: usize = a[2].parse().unwrap();
    let f: f32 = a.get(3).map_or(0.0, |s| s.parse().unwrap());
    let b = l.blocks.iter().find(|b| b.id == id).unwrap();
    for t in &b.tracks { println!("bone {} usage {} {:?}", t.bone_id, t.usage, t.sample(f)); }
}
