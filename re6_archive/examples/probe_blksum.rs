//! List an LMT bank's blocks: `probe_blksum <lmt> [block id]` — id, frame count, loop frame,
//! unique bone ids per usage.
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let only = a.get(2).and_then(|s| s.parse::<usize>().ok());
    for b in l.blocks.iter().filter(|b| only.is_none_or(|id| b.id == id)) {
        let mut u0: Vec<u8> = b.tracks.iter().filter(|t| t.usage == 0).map(|t| t.bone_id).collect();
        u0.sort();
        u0.dedup();
        let mut u9: Vec<u8> = b.tracks.iter().filter(|t| t.usage == 9).map(|t| t.bone_id).collect();
        u9.sort();
        u9.dedup();
        println!("blk {:3} frames {:4} loop {:4} tracks {:3} u0 {:?} u9 {:?}", b.id, b.frame_count, b.loop_frame, b.tracks.len(), u0, u9);
    }
}
