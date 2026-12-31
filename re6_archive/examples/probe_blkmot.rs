//! Per-block motion summary: `probe_blkmot <lmt> [block id]` — for each bone, the peak rotation
//! (deg) and translation (cm) away from the block's first key, so recoil vs hinge swing is visible.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let only = a.get(2).and_then(|s| s.parse::<usize>().ok());
    for b in l.blocks.iter().filter(|b| only.is_none_or(|id| b.id == id)) {
        let mut parts = Vec::new();
        for t in &b.tracks {
            let Some(first) = t.frames.first() else { continue };
            match (t.usage, &first.value) {
                (0, TrackValue::Quat(k)) => {
                    let peak = t.frames.iter().fold(0.0f32, |m, f| match f.value {
                        TrackValue::Quat(q) => {
                            let d = (q[0] * k[0] + q[1] * k[1] + q[2] * k[2] + q[3] * k[3]).abs().min(1.0);
                            m.max(2.0 * d.acos().to_degrees())
                        }
                        _ => m,
                    });
                    parts.push(format!("b{}r{peak:.0}", t.bone_id));
                }
                (1, TrackValue::Vec3(k)) => {
                    let peak = t.frames.iter().fold(0.0f32, |m, f| match f.value {
                        TrackValue::Vec3(v) => m.max(
                            ((v[0] - k[0]).powi(2) + (v[1] - k[1]).powi(2) + (v[2] - k[2]).powi(2)).sqrt() * 100.0,
                        ),
                        _ => m,
                    });
                    parts.push(format!("b{}p{peak:.1}", t.bone_id));
                }
                _ => {}
            }
        }
        println!("blk {:3} {:4}f loop {:3} {}", b.id, b.frame_count, b.loop_frame, parts.join(" "));
    }
}
