//! `probe_rooty <lmt> <clip>...` — per-frame root (bone 255) position of each clip (traversal
//! climb/drop vertical profile vs native traces).
use re6_archive::lmt::{Lmt, TrackValue};

fn main() {
    let mut args = std::env::args().skip(1);
    let lmt = Lmt::parse(&std::fs::read(args.next().unwrap()).unwrap()).unwrap();
    for id in args.map(|a| a.parse::<usize>().unwrap()) {
        let i = lmt.blocks.iter().position(|b| b.id as usize == id && !b.tracks.is_empty()).unwrap();
        let b = lmt.clip(i).unwrap();
        println!("clip {id} frames {} loop {}", b.frame_count, b.loop_frame);
        for f in (0..b.frame_count).step_by(3) {
            for tr in b.tracks.iter().filter(|t| t.bone_id == 255 && matches!(t.usage, 1 | 4)) {
                if let Some(TrackValue::Vec3(v)) = tr.sample(f as f32) {
                    println!("  f{f:3} {:7.1} {:7.1} {:7.1}", v[0], v[1], v[2]);
                }
            }
        }
    }
}
