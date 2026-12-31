//! `probe_rootmotion <lmt>` — per clip: frames, loop frame, root-motion (bone 255) displacement
//! over the loop region, speed in cm/s at 60 fps (LMT frame rate), and yaw change. Used to classify locomotion
//! clips (idle / walk / run / turn / start / stop) in pl0000CoA.
use re6_archive::lmt::{Lmt, TrackValue};

fn main() {
    let path = std::env::args().nth(1).expect("usage: probe_rootmotion <lmt>");
    let lmt = Lmt::parse(&std::fs::read(&path).unwrap()).unwrap();
    for i in lmt.clip_starts() {
        let b = lmt.clip(i).unwrap();
        let root = |t: f32| {
            let (mut p, mut q) = ([0f32; 3], [1f32, 0., 0., 0.]);
            for tr in b.tracks.iter().filter(|t| t.bone_id == 255) {
                match (tr.usage, tr.sample(t)) {
                    (1 | 4, Some(TrackValue::Vec3(v))) => p = v,
                    (0 | 3, Some(TrackValue::Quat(v))) => q = v,
                    _ => {}
                }
            }
            (p, q)
        };
        let end = b.frame_count.saturating_sub(1) as f32;
        let start = if b.loop_frame >= 0 && (b.loop_frame as f32) < end { b.loop_frame as f32 } else { 0.0 };
        let (p0, q0) = root(start);
        let (p1, q1) = root(end);
        let (pa, _) = root(0.0);
        let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let dist = (d[0] * d[0] + d[2] * d[2]).sqrt();
        let secs = (end - start).max(1.0) / 60.0;
        // yaw from quaternion [w,x,y,z]
        let yaw = |q: [f32; 4]| (2.0 * (q[0] * q[2] + q[1] * q[3])).atan2(1.0 - 2.0 * (q[2] * q[2] + q[1] * q[1])).to_degrees();
        let total = [p1[0] - pa[0], p1[2] - pa[2]];
        println!(
            "clip {:3} frames {:4} loop {:4}  loopΔ({:7.1},{:6.1},{:7.1}) speed {:6.1} cm/s  totalΔxz({:7.1},{:7.1})  yaw {:7.1}→{:7.1}",
            b.id, b.frame_count, b.loop_frame, d[0], d[1], d[2], dist / secs, total[0], total[1], yaw(q0), yaw(q1)
        );
        if std::env::var("ABS").is_ok() {
            println!("    abs root p0 {:?} p_end {:?}", pa, p1);
        }
    }
}
