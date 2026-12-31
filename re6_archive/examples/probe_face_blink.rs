//! Face LMT: per-frame value of one usage-1 (local translation) track, e.g. eyelid 121 → blink frames.
//! usage: probe_face_blink <FaA.lmt> [block_idx=0] [bone_id=121]
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let b = &l.blocks[a.get(2).map_or(0, |s| s.parse().unwrap())];
    let id: u8 = a.get(3).map_or(121, |s| s.parse().unwrap());
    let t = b.tracks.iter().find(|t| t.bone_id == id && t.usage == 1).expect("track");
    for f in 0..b.frame_count {
        if let Some(TrackValue::Vec3(v)) = t.sample(f as f32) { println!("{f} {:.3}", v[1]); }
    }
}
