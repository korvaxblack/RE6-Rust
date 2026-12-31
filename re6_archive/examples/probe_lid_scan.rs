//! Scan LMTs for eyelid (bone 121/122, usage 1) tracks; print per-block y range. usage: probe_lid_scan <lmt>...
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    for p in std::env::args().skip(1) {
        let Ok(l) = std::fs::read(&p).map_err(|_| ()).and_then(|d| Lmt::parse(&d).map_err(|_| ())) else { continue };
        for b in &l.blocks {
            for t in b.tracks.iter().filter(|t| (t.bone_id == 121 || t.bone_id == 122) && t.usage == 1) {
                let ys: Vec<f32> = (0..b.frame_count).filter_map(|f| match t.sample(f as f32) { Some(TrackValue::Vec3(v)) => Some(v[1]), _ => None }).collect();
                let (lo, hi) = ys.iter().fold((f32::MAX, f32::MIN), |(a, c), &y| (a.min(y), c.max(y)));
                println!("{p} block {} frames {} bone {} keys {} y {lo:.2}..{hi:.2} dip {:.2}", b.id, b.frame_count, t.bone_id, t.frames.len(), hi - lo);
            }
        }
    }
}
