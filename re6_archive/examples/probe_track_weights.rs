//! `probe_track_weights <lmt> <block>...` — per-track (bone, usage, joint_type, weight) of blocks.
//! Native `FUN_00fa99d0` copies TrackDef+4 (weight) into the layer's per-joint record (+0xc rot, +0x1c pos, +0x2c scale).
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    for id in &a[2..] {
        let id: usize = id.parse().unwrap();
        for b in l.blocks.iter().filter(|b| b.id == id) {
            println!("block {id} frames {}", b.frame_count);
            for t in &b.tracks {
                if t.weight != 1.0 || t.bone_id <= 2 || t.bone_id == 255 {
                    println!("  bone {:3} usage {} jt {} w {}", t.bone_id, t.usage, t.joint_type, t.weight);
                }
            }
            println!("  events0 {:?}", b.events0);
            let odd: Vec<_> = b.tracks.iter().filter(|t| t.weight != 1.0).map(|t| t.bone_id).collect();
            println!("  non-1.0 weights: {odd:?}");
        }
    }
}
