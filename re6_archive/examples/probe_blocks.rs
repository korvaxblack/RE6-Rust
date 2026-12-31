// Survey every block in an LMT: header bone_count vs parsed tracks, frame_count, and the set of
// bone ids that carry rotation tracks -> shows whether a block is full-body or a partial layer.
use re6_archive::lmt::Lmt;
fn main() {
    let l = Lmt::parse(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    println!("version {} blocks {}", l.version, l.blocks.len());
    for b in &l.blocks {
        let mut rot: Vec<u8> = b.tracks.iter().filter(|t| t.usage == 0 || t.usage == 3).map(|t| t.bone_id).collect();
        rot.sort();
        println!("blk {:3} hdr_bones={:3} tracks={:3} frames={:4} loop={:4} rot_ids={:?}", b.id, b.bone_count, b.tracks.len(), b.frame_count, b.loop_frame, rot);
    }
}
