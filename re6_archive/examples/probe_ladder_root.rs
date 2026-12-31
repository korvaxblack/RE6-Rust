// `probe_ladder_root`: root-motion (bone 255) translation of pl0000sm9000 ladder clips (even = lower).
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let d = std::fs::read(root.join("uSm9000/soft/chara/pl/pl0000/motsoft/pl0000sm9000.lmt")).unwrap();
    let l = Lmt::parse(&d).unwrap();
    for id in [0usize, 2, 4, 6, 8, 14, 16] {
        let Some(b) = l.clip(id) else { continue };
        for t in b.tracks.iter().filter(|t| t.bone_id == 255) {
            let n = b.frame_count as f32;
            let s: Vec<String> = [0.0, 1.0, 2.0, 3.0, 8.0, 16.0, n * 0.5, n - 1.0, n]
                .iter()
                .map(|&f| match t.sample(f) {
                    Some(TrackValue::Vec3(v)) => format!("f{f:.0}({:.1},{:.1},{:.1})", v[0], v[1], v[2]),
                    Some(TrackValue::Quat(q)) => format!("f{f:.0}q({:.2},{:.2},{:.2},{:.2})", q[0], q[1], q[2], q[3]),
                    None => "-".into(),
                })
                .collect();
            println!("clip {id:#x} n{} usage{} {}", b.frame_count, t.usage, s.join(" "));
        }
    }
}
