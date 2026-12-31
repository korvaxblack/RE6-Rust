//! Idle-sector pose probe: `probe_idle_sector <lmt> [clip,...] [bone/usage]` dumps each clip's first
//! and last key per track (root = bone 255, body joints = bone 0 usage 1 and 15..23 usage 0), or one
//! track's full key list, so the 4-direction idle family in `DAT_0176c1f8` can be checked against the
//! assets without a game trace.
use re6_archive::lmt::{Lmt, TrackValue};

fn fmt(v: TrackValue) -> String {
    match v {
        TrackValue::Quat([w, x, y, z]) => format!(
            "q(yaw {:.0})",
            (2.0 * y.atan2(w)).to_degrees().rem_euclid(360.0).round()
        ),
        TrackValue::Vec3(v) => format!("v({:.1},{:.1},{:.1})", v[0], v[1], v[2]),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let ids: Vec<usize> = a
        .get(2)
        .map(|s| s.split(',').map(|v| v.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![0, 2, 4, 6, 8]);
    for id in ids {
        let Some(b) = l.blocks.iter().find(|b| b.id == id) else {
            println!("clip {id}: absent");
            continue;
        };
        if let Some(spec) = a.get(3) {
            let (bone, usage) = spec.split_once('/').unwrap();
            let (bone, usage): (u8, u8) = (bone.parse().unwrap(), usage.parse().unwrap());
            if let Some(t) = b.tracks.iter().find(|t| t.bone_id == bone && t.usage == usage) {
                let keys: Vec<String> = t
                    .frames
                    .iter()
                    .map(|k| format!("{}:{}", k.time, fmt(k.value)))
                    .collect();
                println!("  b{bone}u{usage}: {}", keys.join(" "));
            }
            continue;
        }
        let mut parts = Vec::new();
        for t in &b.tracks {
            let (Some(first), Some(last)) = (t.frames.first(), t.frames.last()) else {
                continue;
            };
            parts.push(format!(
                "b{}u{}({}k) {}..{}",
                t.bone_id,
                t.usage,
                t.frames.len(),
                fmt(first.value),
                fmt(last.value)
            ));
        }
        println!(
            "clip {id} frames {} loop {}: {}",
            b.frame_count,
            b.loop_frame,
            parts.join(" | ")
        );
    }
}
