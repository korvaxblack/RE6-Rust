// probe_track_weight <lmt> <blk>[,blk...]: per-track bone/usage/buffer/joint_type/weight/reference.
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    for want in a[2].split(',').map(|s| s.parse::<usize>().unwrap()) {
        let Some(b) = l.blocks.iter().find(|b| b.id == want) else { println!("blk {want} missing"); continue };
        for t in &b.tracks {
            println!("blk {} bone {:3} usage {} buf {:2} jt {} weight {:.3} ref {:?} keys {}", b.id, t.bone_id, t.usage, t.buffer_type, t.joint_type, t.weight, t.reference, t.frames.len());
        }
    }
}
