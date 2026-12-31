//! Dump each weapon's own action bank (`wpNNNN AcA`) block ids + frame counts.
use re6_archive::equipment::weapon;
fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    for id in [1010u16, 1011, 1012, 1020, 1021, 1022, 1030, 1031] {
        let p = weapon(id).unwrap().action_bank_path(&root);
        let Ok(d) = std::fs::read(&p) else { println!("{id}: missing {}", p.display()); continue };
        let lmt = re6_archive::lmt::Lmt::parse(&d);
        let lmt = match lmt { Ok(l) => l, Err(_) => { println!("{id}: parse fail"); continue } };
        let mut v: Vec<String> = Vec::new();
        for (i, b) in lmt.blocks.iter().enumerate() {
            v.push(format!("#{i}:id{}:{}f:{}t", b.id, b.frame_count, b.tracks.len()));
        }
        println!("{id}: {v:?}");
    }
}
