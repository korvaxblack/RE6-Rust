//! Which player blocks carry the retarget-gate track (`FUN_00a56180`: track 251 usage 2, gain 0
//! when its 3rd component exceeds 0.9).
//! `cargo run --release --example probe_rt251 -- [character]`
use re6_archive::equipment::Moveset;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let chara = a.get(1).map_or("pl0000", |s| s.as_str());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, chara, None).unwrap();
    let mut hits = 0usize;
    for (name, banks) in [("A", &m.a), ("B", &m.b)] {
        for (k, l) in banks.iter().enumerate() {
            for b in &l.blocks {
                for t in b.tracks.iter().filter(|t| t.bone_id == 251) {
                    hits += 1;
                    println!(
                        "{name} bank{k} block {:3} {}f usage{} keys {} frames {:?}",
                        b.id,
                        b.frame_count,
                        t.usage,
                        t.frames.len(),
                        t.frames.first().map(|k| (k.time, &k.value))
                    );
                }
            }
        }
    }
    if hits == 0 {
        println!("{chara}: no track-251 tracks");
    }
    let mut ids: Vec<u8> = m.a.iter().flat_map(|l| l.blocks.iter()).flat_map(|b| b.tracks.iter().map(|t| t.bone_id)).collect();
    ids.sort_unstable();
    ids.dedup();
    println!("{chara} bone ids: {} .. {} ({} distinct)", ids[0], ids[ids.len() - 1], ids.len());
}
