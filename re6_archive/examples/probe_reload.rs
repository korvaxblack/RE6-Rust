//! Reload clip 0xd5 (213, layer 4) per weapon: frame count + collection-0 events.
//! `cargo run --example probe_reload`
use re6_archive::equipment::{weapon, BankSet, Moveset};
fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    for id in [1012u16, 1020, 1022, 1031] {
        let (m, _) = Moveset::load(&root, "pl0000", weapon(id)).unwrap();
        let b = m.clip(BankSet::A, 213).unwrap();
        println!("{id} clip 213: {} f, events0 {:x?}", b.frame_count, b.events0);
        for l in m.a.iter() {
            for blk in l.blocks.iter().filter(|b| b.id == 212 || b.id == 213) {
                println!("   raw blk {} {} f ev {:x?}", blk.id, blk.frame_count, blk.events0);
            }
        }
    }
}
