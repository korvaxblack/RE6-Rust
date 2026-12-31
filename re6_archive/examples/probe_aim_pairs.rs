//! Which lower/upper siblings exist per bank for aim/sprint clips.
//! `cargo run --release --example probe_aim_pairs -- [weapon] ids...`
use re6_archive::equipment::{weapon, Moveset};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    for (name, banks) in [("A", &m.a), ("B", &m.b)] {
        for id in a[2..].iter().map(|s| s.parse::<usize>().unwrap()) {
            let mut line = format!("{name}{id:3}:");
            for (k, l) in banks.iter().enumerate() {
                for i in [id & !1, id | 1] {
                    let b = l.blocks.iter().find(|b| b.id == i);
                    match b {
                        Some(b) if !b.tracks.is_empty() => {
                            let mut bones: Vec<u8> = b.tracks.iter().map(|t| t.bone_id).collect(); bones.dedup();
                            line += &format!(" [bank{k} {i}: {}f {}tr bones {:?}]", b.frame_count, b.tracks.len(), &bones[..bones.len().min(40)]);
                        }
                        Some(_) => line += &format!(" [bank{k} {i}: empty]"),
                        None => {}
                    }
                }
            }
            println!("{line}");
        }
    }
}
