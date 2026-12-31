//! `probe_bank_b <lmt> [ids..]` — summary of blocks: frames, loop, root-motion (bone 255) travel /
//! yaw, and the track-253 weight curve (u2.x every 6 frames). Used to pick layer-2 bank-B clips.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let mut a = std::env::args().skip(1);
    let lmt = Lmt::parse(&std::fs::read(a.next().unwrap()).unwrap()).unwrap();
    let ids: Vec<usize> = a.filter_map(|s| s.parse().ok()).collect();
    for b in lmt.blocks.iter().filter(|b| !b.tracks.is_empty() && (ids.is_empty() || ids.contains(&b.id))) {
        let v3 = |bone: u8, u: u8, f: f32| b.tracks.iter().find(|t| t.bone_id == bone && t.usage == u).and_then(|t| t.sample(f)).and_then(|v| if let TrackValue::Vec3(v) = v { Some(v) } else { None });
        let last = b.frame_count.saturating_sub(1) as f32;
        let travel = v3(255, 1, 0.0).zip(v3(255, 1, last)).map(|(p, q)| [q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
        let w: Vec<String> = (0..b.frame_count).step_by(6).map(|f| v3(253, 2, f as f32).map_or("-".into(), |v| format!("{:.2}", v[0]))).collect();
        println!("block {:3} frames {:3} loop {:3} tracks {:3} root travel {:?} w253 {}", b.id, b.frame_count, b.loop_frame, b.tracks.len(), travel.map(|t| t.map(|x| x.round())), w.join(" "));
    }
}
