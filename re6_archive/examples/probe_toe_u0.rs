//! Do any player blocks animate a toe (`uCnsLimbIK` effector 19/23) with a usage-0 rotation but
//! supply no usage-1 position target? `ANIMATION_FORMAT.md` §7.23 leaves that case open (viewer
//! applies the rotation parent-local; native treats it as model space). If no block does it, the
//! case cannot be reached and the viewer behaviour is moot.
//! `cargo run --release --example probe_toe_u0 -- [character]`
use re6_archive::equipment::Moveset;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let chara = a.get(1).map_or("pl0000", |s| s.as_str());
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, chara, None).unwrap();
    let (mut lonely, mut both, mut target_only) = (0usize, 0usize, 0usize);
    for (name, banks) in [("A", &m.a), ("B", &m.b)] {
        for (k, l) in banks.iter().enumerate() {
            for b in &l.blocks {
                for toe in [19u8, 23] {
                    let rot = b.tracks.iter().find(|t| t.bone_id == toe && matches!(t.usage, 0 | 3));
                    let tgt = b.tracks.iter().find(|t| t.bone_id == toe && t.usage == 1);
                    match (rot.is_some(), tgt.is_some()) {
                        (true, false) => {
                            lonely += 1;
                            let r = rot.unwrap();
                            println!(
                                "{name} bank{k} block {:3} {}f toe {toe}: rotation only, {} keys, \
                                 first {:?}",
                                b.id,
                                b.frame_count,
                                r.frames.len(),
                                r.frames.first().map(|k| (k.time, &k.value))
                            );
                        }
                        (true, true) => both += 1,
                        (false, true) => target_only += 1,
                        (false, false) => {}
                    }
                }
            }
        }
    }
    println!("{chara}: rotation-only {lonely}, rotation+target {both}, target-only {target_only}");
}
