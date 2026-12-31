//! `probe_loop <lmt>...` — per block: id, frame_count, loop_frame, and whether the pose at
//! loop_frame matches the last frame (seamless loop seam check) on rotation tracks.
use re6_archive::lmt::{Lmt, TrackValue};

fn main() {
    for path in std::env::args().skip(1) {
        let lmt = Lmt::parse(&std::fs::read(&path).unwrap()).unwrap();
        println!("== {path}");
        for b in lmt.blocks.iter().filter(|b| !b.tracks.is_empty()) {
            // Max quaternion angle between frame `loop_frame` and frame `frame_count` (seam).
            let seam = |a: f32, z: f32| {
                b.tracks.iter().filter_map(|t| match (t.sample(a), t.sample(z)) {
                    (Some(TrackValue::Quat(p)), Some(TrackValue::Quat(q))) => {
                        let d = (p[0]*q[0]+p[1]*q[1]+p[2]*q[2]+p[3]*q[3]).abs().min(1.0);
                        Some(2.0 * d.acos().to_degrees())
                    }
                    _ => None,
                }).fold(0.0f32, f32::max)
            };
            let fc = b.frame_count as f32;
            let lf = b.loop_frame;
            let s_loop = if lf >= 0 { format!("{:6.1}°", seam(lf as f32, fc - 1.0)) } else { "     -".into() };
            let lastkey = b.tracks.iter().filter_map(|t| t.frames.last().map(|k| k.time)).max().unwrap_or(0);
            println!("  id {:3} frames {:4} lastkey {:4} loop {:4}  seam(loop↔last) {}  seam(0↔last) {:6.1}°",
                b.id, b.frame_count, lastkey, lf, s_loop, seam(0.0, fc - 1.0));
        }
    }
}
