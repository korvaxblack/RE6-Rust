// Track weight / reference per (bone_id, usage) across all clips — which usage-1 tracks are live IK targets.
use re6_archive::lmt::Lmt;
fn main() {
    let l = Lmt::parse(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    for b in l.blocks.iter().take(4) { for t in &b.tracks { if t.usage != 0 {
        println!("blk {:3} id {:3} usage {} buf {:2} keys {:3} weight {:.3} ref {:.2?}", b.id, t.bone_id, t.usage, t.buffer_type, t.frames.len(), t.weight, t.reference);
    }}}
}
