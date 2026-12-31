//! Per LMT: blocks keying right-hand fingers (ids 24-39) and left (40-55), with frame count and
//! mean finger curl (angle of the keyed rotation from identity, degrees) at frame 0 / mid / end.
use re6_archive::lmt::{AnimBlock, Lmt, TrackValue};
fn curl(b: &AnimBlock, r: std::ops::RangeInclusive<u8>, f: f32) -> f32 {
    let a: Vec<f32> = b.tracks.iter().filter(|t| r.contains(&t.bone_id) && t.usage == 0)
        .filter_map(|t| match t.sample(f) { Some(TrackValue::Quat([w, ..])) => Some(2.0 * w.abs().min(1.0).acos().to_degrees()), _ => None }).collect();
    a.iter().sum::<f32>() / a.len().max(1) as f32
}
fn main() {
    for f in std::env::args().skip(1) {
        let l = Lmt::parse(&std::fs::read(&f).unwrap()).unwrap();
        let has = |b: &AnimBlock, r: std::ops::RangeInclusive<u8>| b.tracks.iter().any(|t| r.contains(&t.bone_id) && t.usage == 0);
        for b in l.blocks.iter().filter(|b| has(b, 24..=39) || has(b, 40..=55)) {
            let n = b.frame_count as f32 - 1.0;
            println!("{} blk {:3} {:5} f  R curl {:5.1} {:5.1} {:5.1}  L curl {:5.1} {:5.1} {:5.1}", f.rsplit('/').next().unwrap(), b.id, b.frame_count,
                curl(b, 24..=39, 0.0), curl(b, 24..=39, n / 2.0), curl(b, 24..=39, n), curl(b, 40..=55, 0.0), curl(b, 40..=55, n / 2.0), curl(b, 40..=55, n));
        }
    }
}
