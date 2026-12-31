//! Histogram of (bone_id, usage) across a weapon moveset's merged clips: which bones carry
//! usage-3 (absolute?) rotations. `cargo run --release --features viewer --example probe_usage_hist -- <weapon>`
use re6_archive::equipment::{weapon, BankSet, Moveset};
use std::collections::BTreeMap;
fn main() {
    let w = std::env::args().nth(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let mut h: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for set in [BankSet::A, BankSet::B] { for id in (0..400).step_by(2) {
        let Some(c) = m.clip(set, id) else { continue };
        for t in &c.tracks { *h.entry((t.usage, t.bone_id)).or_default() += 1; }
    } }
    for ((u, b), n) in h { if u != 1 && u != 4 || b > 200 { print!("u{u}:b{b}={n} ") } }
    println!();
}
