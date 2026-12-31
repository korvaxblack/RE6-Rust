//! Finger bones of Leon: which LMT bone ids hang under the wrists (8/13), and which motion files
//! key them. `probe_fingers <lmt…>`
use re6_archive::{lmt::Lmt, model::Model};
fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let d = std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap();
    let m = Model::parse(&d).unwrap();
    // bone index -> lmt id
    let idx_of = |id: u8| m.resolve_lmt_bone(id);
    let mut under = std::collections::BTreeMap::<u8, Vec<u8>>::new();
    for w in [8u8, 13] {
        let wi = idx_of(w).unwrap();
        for b in 0..=254u8 {
            let Some(mut i) = idx_of(b) else { continue };
            if i == wi { continue }
            while m.bones[i].parent != 255 {
                i = m.bones[i].parent as usize;
                if i == wi { under.entry(w).or_default().push(b); break }
            }
        }
    }
    println!("finger lmt ids under wrist: {under:?}");
    for w in [8u8, 13] {
        let wi = idx_of(w).unwrap();
        let desc: Vec<(usize, u8)> = (0..m.bones.len()).filter(|&j| { let mut i = j; while m.bones[i].parent != 255 { i = m.bones[i].parent as usize; if i == wi { return true } } false }).map(|j| (j, m.bones[j].id)).collect();
        println!("wrist {w} (idx {wi}, bone.id {}) descendants (idx, bone.id): {desc:?}", m.bones[wi].id);
    }
    println!("bones {}, remap len {}", m.bones.len(), m.bone_remap.len());
    for part in ["uPl00HandRightLeonUsa/data/chara/pl/pl0000/model/pl0001.mod", "uPl00HandLeftLeonUsa/data/chara/pl/pl0000/model/pl0002.mod"] {
        if let Ok(d) = std::fs::read(root.join(part)) { let pm = Model::parse(&d).unwrap();
            println!("{part}: ids {:?} parents {:?}", pm.bones.iter().map(|b| b.id).collect::<Vec<_>>(), pm.bones.iter().map(|b| b.parent).collect::<Vec<_>>()); }
        else { println!("{part}: missing") }
    }
    let fingers: Vec<u8> = (24..=63).collect(); // hand-part finger ids (pl0001/pl0002: 24-39)
    for f in std::env::args().skip(1) {
        let l = Lmt::parse(&std::fs::read(&f).unwrap()).unwrap();
        let keyed: Vec<usize> = l.blocks.iter().filter(|b| b.tracks.iter().any(|t| fingers.contains(&t.bone_id) && t.usage == 0)).map(|b| b.id).collect();
        println!("{}: {} blocks, {} key ids 24-63: {:?}", f.rsplit('/').next().unwrap(), l.blocks.iter().filter(|b| !b.tracks.is_empty()).count(), keyed.len(), &keyed[..keyed.len().min(40)]);
        if let Some(b) = l.blocks.iter().find(|b| keyed.first() == Some(&b.id)) {
            let mut ids: Vec<u8> = b.tracks.iter().map(|t| t.bone_id).collect(); ids.sort(); ids.dedup();
            println!("    block {} ({} f) ids {:?}", b.id, b.frame_count, ids);
        }
    }
}
#[allow(dead_code)]
fn _x() {}
