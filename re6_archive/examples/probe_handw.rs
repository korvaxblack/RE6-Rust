//! `probe_handw <lmt|arc> <bank-substr> <block>...` — hand (8/13) usage-1 track metadata: weight,
//! buffer type, joint_type, key count, value range. Checks whether IK-active clips are flagged.
use re6_archive::lmt::TrackValue;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let want: Vec<usize> = a[3..].iter().filter_map(|s| s.parse().ok()).collect();
    for (name, lmt) in re6_archive::lmt::load_banks(std::path::Path::new(&a[1])).unwrap() {
        let Ok(lmt) = lmt else { continue };
        if !name.contains(&a[2]) { continue; }
        for b in lmt.blocks.iter().filter(|b| want.is_empty() || want.contains(&b.id)) {
            for t in b.tracks.iter().filter(|t| matches!(t.bone_id, 0..=254) && t.usage == 1 && (std::env::var("ALL").is_ok() || matches!(t.bone_id, 8 | 13))) {
                let vs: Vec<[f32; 3]> = t.frames.iter().filter_map(|k| if let TrackValue::Vec3(v) = k.value { Some(v) } else { None }).collect();
                let lo = (0..3).map(|i| vs.iter().map(|v| v[i]).fold(f32::MAX, f32::min)).collect::<Vec<_>>();
                let hi = (0..3).map(|i| vs.iter().map(|v| v[i]).fold(f32::MIN, f32::max)).collect::<Vec<_>>();
                println!("{name} block {:3} id{:2} w {:.3} buf {:2} jt {} keys {:3} first {:.1?} ref {:.1?} lo {:.1?} hi {:.1?}",
                    b.id, t.bone_id, t.weight, t.buffer_type, t.joint_type, t.frames.len(), vs.first(), &t.reference[..3], lo, hi);
            }
        }
    }
}
