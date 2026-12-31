// Root (bone 255) rotation yaw + translation per frame: probe_rootyaw <lmt> <blk> [step]
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let id: usize = a[2].parse().unwrap();
    let b = l.blocks.iter().find(|b| b.id == id).unwrap();
    for t in b.tracks.iter().filter(|t| t.bone_id == 255) {
        println!("usage {} keys {} ref {:?}", t.usage, t.frames.len(), t.reference);
        for k in t.frames.iter().step_by(a.get(3).map(|s| s.parse().unwrap()).unwrap_or(4)) { println!("  {:?}", k); }
    }
}
