// `probe_ladder_251`: track 251 (usage 2) of pl0000sm9000 ladder clips — native retarget gate
// (FUN_00a56180: `.z > 0.9` on layer 0/2 zeroes Helena/Sherry/Ada `std-*` body retarget).
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let d = std::fs::read(root.join("uSm9000/soft/chara/pl/pl0000/motsoft/pl0000sm9000.lmt")).unwrap();
    let l = Lmt::parse(&d).unwrap();
    for id in 0..18usize {
        let Some(b) = l.clip(id) else { continue };
        for t in b.tracks.iter().filter(|t| (250..=253).contains(&t.bone_id) && t.usage == 2) {
            let n = b.frame_count as f32;
            let s: Vec<String> = [0.0, n * 0.25, n * 0.5, n * 0.75, n - 1.0]
                .iter()
                .map(|&f| match t.sample(f) {
                    Some(TrackValue::Vec3(v)) => format!("f{f:.0}({:.2},{:.2},{:.2})", v[0], v[1], v[2]),
                    Some(TrackValue::Quat(q)) => format!("f{f:.0}q({:.2},{:.2},{:.2},{:.2})", q[0], q[1], q[2], q[3]),
                    None => "-".into(),
                })
                .collect();
            println!("clip {id:#x} n{} b{} usage{} {}", b.frame_count, t.bone_id, t.usage, s.join(" "));
        }
    }
}
