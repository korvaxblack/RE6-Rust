// Dump pitch (deg about X, + = forward) of usage-0 tracks for given LMT joints:
// probe_lmt_pitch <lmt> <blk> <joint[,joint...]>
use re6_archive::lmt::{Lmt, TrackValue};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    if a[2] == "dump3" {
        let want: usize = a[3].parse().unwrap();
        for b in &l.blocks {
            if b.id != want { continue; }
            for tr in &b.tracks {
                if tr.bone_id != 255 { continue; }
                let Some(TrackValue::Quat([w, x, y, z])) = tr.frames.first().map(|k| k.value) else { continue };
                println!("blk {} bone {} usage {} pitch {:>7.1} yaw {:>7.1} roll {:>7.1}", b.id, tr.bone_id, tr.usage, 2.0*x.atan2(w).to_degrees(), 2.0*y.atan2(w).to_degrees(), 2.0*z.atan2(w).to_degrees());
            }
        }
        return;
    }
    if a[2] == "dumpall" {
        let want: usize = a[3].parse().unwrap();
        for b in &l.blocks {
            if b.id != want { continue; }
            for tr in &b.tracks {
                println!("blk {} bone {} usage {} keys {}", b.id, tr.bone_id, tr.usage, tr.frames.len());
            }
        }
        return;
    }
    if a[2] == "dump" {
        let want: usize = a[3].parse().unwrap();
        for b in &l.blocks {
            if b.id != want { continue; }
            for tr in &b.tracks {
                if tr.usage != 0 { continue; }
                let Some(TrackValue::Quat([w, x, y, z])) = tr.frames.first().map(|k| k.value) else { continue };
                println!(
                    "blk {} bone {} usage {} pitch {:>7.1} yaw {:>7.1} roll {:>7.1}",
                    b.id, tr.bone_id, tr.usage,
                    2.0 * x.atan2(w).to_degrees(),
                    2.0 * y.atan2(w).to_degrees(),
                    2.0 * z.atan2(w).to_degrees()
                );
            }
        }
        return;
    }
    if a[2] == "scan" {
        // scan: block id, frames, joint-1 pitch/yaw/roll at t=0 (only blocks that key joint 1).
        for b in &l.blocks {
            let Some(tr) = b.tracks.iter().find(|t| t.bone_id == 1 && t.usage == 0) else { continue };
            let Some(TrackValue::Quat([w, x, y, z])) = tr.frames.first().map(|k| k.value) else { continue };
            let mut ps: Vec<f32> = tr.frames.iter().filter_map(|k| match k.value {
                TrackValue::Quat([w, x, _, _]) => Some(2.0 * x.atan2(w).to_degrees()),
                _ => None,
            }).collect();
            ps.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!(
                "blk {:>4} frames {:>4} keys {:>3} pitch {:>7.1} [{:>7.1}..{:>7.1}] yaw {:>7.1} roll {:>7.1}",
                b.id, b.frame_count, tr.frames.len(),
                2.0 * x.atan2(w).to_degrees(), ps.first().copied().unwrap_or(0.0),
                ps.last().copied().unwrap_or(0.0),
                2.0 * y.atan2(w).to_degrees(), 2.0 * z.atan2(w).to_degrees()
            );
        }
        return;
    }
    let blk: usize = a[2].parse().unwrap();
    let joints: Vec<u8> = a[3].split(',').map(|s| s.parse().unwrap()).collect();
    let Some(b) = l.blocks.iter().find(|b| b.id == blk) else { return println!("blk {blk} missing") };
    println!("blk {blk} frames {}", b.frame_count);
    for &j in &joints {
        let Some(tr) = b.tracks.iter().find(|t| t.bone_id == j && t.usage == 0) else { continue };
        println!("--- joint {j} keys {}", tr.frames.len());
        for k in &tr.frames {
            if let TrackValue::Quat([w, x, y, z]) = k.value {
                let pitch = 2.0 * x.atan2(w).to_degrees();
                let roll = 2.0 * z.atan2(w).to_degrees();
                let yaw = 2.0 * y.atan2(w).to_degrees();
                println!("t {:>4} pitch {:>8.1} yaw {:>8.1} roll {:>8.1}", k.time, pitch, yaw, roll);
            }
        }
    }
}
