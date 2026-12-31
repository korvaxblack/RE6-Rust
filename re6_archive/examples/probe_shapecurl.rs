//! Per block: id 250 hand-shape selector (R, L, flag) at frame 0 next to the mean finger curl
//! (degrees from identity) for right (24-39) / left (40-55) fingers — to pair shape ids with poses.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    for p in std::env::args().skip(1) {
        let l = Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
        let name = p.rsplit('/').next().unwrap().to_string();
        for b in &l.blocks {
            let s = b.tracks.iter().find(|t| t.bone_id == 250 && t.usage == 2).and_then(|t| t.sample(0.0));
            let curl = |r: std::ops::Range<u8>| {
                let a: Vec<f32> = b.tracks.iter().filter(|t| r.contains(&t.bone_id) && t.usage == 0)
                    .filter_map(|t| match t.sample(0.0) { Some(TrackValue::Quat(q)) => Some(2.0 * q[3].abs().min(1.0).acos().to_degrees()), _ => None }).collect();
                if a.is_empty() { None } else { Some(a.iter().sum::<f32>() / a.len() as f32) }
            };
            let (r, lf) = (curl(24..40), curl(40..56));
            if r.is_some() || lf.is_some() {
                println!("{name} blk {:3} 250={:?} R {:?} L {:?}", b.id, s.map(|v| match v { TrackValue::Vec3(v) => v, _ => [0.0; 3] }), r.map(|x| x.round()), lf.map(|x| x.round()));
            }
        }
    }
}
