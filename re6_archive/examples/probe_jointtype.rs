//! Histogram of (usage, buffer_type, joint_type) per bone id over every block of an LMT.
use re6_archive::lmt::Lmt;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
    let mut h = std::collections::BTreeMap::<(u8, u8, u8, u8), usize>::new();
    for b in &lmt.blocks { for t in &b.tracks { *h.entry((t.usage, t.joint_type, t.buffer_type, t.bone_id)).or_default() += 1; } }
    let mut last = (255, 255);
    for ((u, j, bt, id), n) in h {
        if (u, j) != last { print!("\nusage {u} joint_type {j}: "); last = (u, j); }
        print!("{id}(b{bt})x{n} ");
    }
    println!();
}
