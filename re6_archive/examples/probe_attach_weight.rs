//! `probe_attach_weight <lmt>...` — per block, the usage-2 range of attach tracks 252/253 (x = native
//! uCnsLimbIK blend weight, y = enable flag) and whether the block is a lower (even) or upper (odd)
//! layer. Lists only blocks where the override is active (x or y > 0) unless `ALL=1`.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    for path in std::env::args().skip(1) {
        let lmt = Lmt::parse(&std::fs::read(&path).unwrap()).unwrap();
        for b in &lmt.blocks {
            for id in [252u8, 253] {
                let Some(t) = b.tracks.iter().find(|t| t.bone_id == id && t.usage == 2) else { continue };
                let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
                for f in 0..b.frame_count.max(1) {
                    if let Some(TrackValue::Vec3(v)) = t.sample(f as f32) {
                        for i in 0..3 { lo[i] = lo[i].min(v[i]); hi[i] = hi[i].max(v[i]); }
                    }
                }
                if std::env::var("ALL").is_err() && hi[0] <= 1e-6 && hi[1] <= 1e-6 { continue }
                let pos = b.tracks.iter().any(|t| t.bone_id == id && t.usage == 1);
                println!("{} block {:3} ({}) id {id} frames {:3} x {:.2}..{:.2} y {:.2}..{:.2} z {:.0}..{:.0} pos {pos}",
                    path.rsplit('/').next().unwrap(), b.id, if b.id % 2 == 1 { "upper" } else { "lower" }, b.frame_count,
                    lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]);
            }
        }
    }
}
