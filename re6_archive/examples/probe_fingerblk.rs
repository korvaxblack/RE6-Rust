//! Lists blocks whose tracks are (mostly) finger joints 24..55: candidate hand-shape poses.
use re6_archive::lmt::Lmt;
fn main() {
    for p in std::env::args().skip(1) {
        let Ok(d) = std::fs::read(&p) else { continue };
        let Ok(l) = Lmt::parse(&d) else { continue };
        for b in &l.blocks {
            let n = b.tracks.len();
            let f = b.tracks.iter().filter(|t| (24..=55).contains(&t.bone_id)).count();
            if f > 0 && f * 2 >= n {
                println!("{p} blk {} tracks {n} finger {f} frames {}", b.id, b.frame_count);
            }
        }
    }
}
