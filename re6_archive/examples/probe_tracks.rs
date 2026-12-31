// Bone/usage list of LMT blocks: probe_tracks <lmt> <blk>..  (animated = >1 keyframe)
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    for id in &a[2..] {
        let id: usize = id.parse().unwrap();
        if let Some(b) = l.blocks.iter().find(|b| b.id == id) {
            let anim: Vec<String> = b.tracks.iter().filter(|t| t.frames.len() > 1)
                .map(|t| format!("{}u{}", t.bone_id, t.usage)).collect();
            let stat: Vec<String> = b.tracks.iter().filter(|t| t.frames.len() <= 1)
                .map(|t| format!("{}u{}", t.bone_id, t.usage)).collect();
            println!("blk {id} frames {} loop {} tracks {} anim [{}] static [{}]", b.frame_count, b.loop_frame, b.tracks.len(), anim.join(" "), stat.join(" "));
        } else { println!("blk {id} missing"); }
    }
}
