//! Survey: per LMT bank, the distinct values of id 250/251 usage-2 (hand-shape selector?) and how
//! many blocks key right (24-39) / left (40-55) finger joints.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    for p in std::env::args().skip(1) {
        let Ok(l) = Lmt::parse(&std::fs::read(&p).unwrap()) else { continue };
        let mut v250 = std::collections::BTreeMap::<String, Vec<usize>>::new();
        let (mut fr, mut fl) = (vec![], vec![]);
        for b in &l.blocks {
            for t in &b.tracks {
                if t.bone_id == 250 && t.usage == 2 { if let Some(TrackValue::Vec3(v)) = t.sample(0.0) { v250.entry(format!("{:?}", v)).or_default().push(b.id); } }
            }
            if b.tracks.iter().any(|t| (24..40).contains(&t.bone_id)) { fr.push(b.id) }
            if b.tracks.iter().any(|t| (40..56).contains(&t.bone_id)) { fl.push(b.id) }
        }
        let name = p.rsplit('/').next().unwrap();
        println!("{name}: {} blocks; fingersR {:?} fingersL {:?}", l.blocks.len(), &fr[..fr.len().min(12)], &fl[..fl.len().min(12)]);
        for (k, ids) in &v250 { println!("   250={k} x{} e.g. {:?}", ids.len(), &ids[..ids.len().min(8)]); }
    }
}
