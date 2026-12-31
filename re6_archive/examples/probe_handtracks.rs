//! Dump hand-chain / attach tracks (7,8,9,12,13,14,250-253) of a merged moveset clip.
//! `cargo run --release --features viewer --example probe_handtracks -- <weapon> <A|B> <clip>`
use re6_archive::equipment::{weapon, BankSet, Moveset};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a[1].parse().ok().and_then(weapon);
    let set = if a[2] == "B" { BankSet::B } else { BankSet::A };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let c = m.clip(set, a[3].parse().unwrap()).unwrap();
    println!("frames {}", c.frame_count);
    for t in c.tracks.iter().filter(|t| std::env::var("ALL").is_ok() || [7, 8, 9, 12, 13, 14, 250, 251, 252, 253].contains(&t.bone_id)) {
        let s = |f: f32| t.sample(f).map(|v| format!("{v:.3?}")).unwrap_or_default();
        println!("id {:3} u{} bt{:2} jt{} w{:.2} keys {:3} | f0 {} | mid {}", t.bone_id, t.usage, t.buffer_type, t.joint_type, t.weight, t.frames.len(), s(0.0), s(c.frame_count as f32 / 2.0));
    }
}
