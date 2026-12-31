//! List Em1000 LMT clips with resolved bone counts (via the model's bone remap) and motion size.
use re6_archive::{lmt::Lmt, model::Model};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    println!("bones {} remap_len {}", m.bones.len(), m.bone_remap.len());
    let mapped: Vec<(u8, usize)> = (0..=255u8).filter_map(|id| m.resolve_lmt_bone(id).map(|i| (id, i))).collect();
    println!("lmt ids mapped: {:?}", mapped.iter().map(|(id, i)| format!("{id}->{i}")).collect::<Vec<_>>());
    let l = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    for i in l.clip_starts() {
        let c = l.clip(i).unwrap();
        let resolved: Vec<u8> = c.tracks.iter().filter(|t| m.resolve_lmt_bone(t.bone_id).is_some()).map(|t| t.bone_id).collect();
        let mut uniq = resolved.clone(); uniq.sort(); uniq.dedup();
        let rots = c.tracks.iter().filter(|t| t.usage == 0 || t.usage == 3).count();
        let pos = c.tracks.iter().filter(|t| t.usage == 1 || t.usage == 4).count();
        println!("clip {:3} frames {:4} loop {:3} tracks {:2} mapped_uniq {:2} rots {:2} pos {:2} ids {:?}",
            c.id, c.frame_count, c.loop_frame, c.tracks.len(), uniq.len(), rots, pos, uniq);
    }
}
