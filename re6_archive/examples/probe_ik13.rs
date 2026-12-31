//! Print the usage-1 left/right wrist IK targets (LMT 13/8, bone-3 frame) at t=0 for every block
//! of each LMT that has them. Usage: probe_ik13 <a.lmt> [b.lmt ...]
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    for p in std::env::args().skip(1) {
        let l = Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
        for b in &l.blocks {
            let s = |id| b.tracks.iter().find(|t| t.bone_id == id && t.usage == 1).and_then(|t| t.sample(0.0));
            if let (Some(TrackValue::Vec3(l13)), r8) = (s(13), s(8)) {
                println!("{} blk {:3} L13 {:7.2?} R8 {:?}", p.rsplit('/').next().unwrap(), b.id, l13, r8);
            }
        }
    }
}
