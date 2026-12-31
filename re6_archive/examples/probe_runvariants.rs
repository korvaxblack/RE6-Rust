//! `probe_runvariants <lmt> <clip> <clip>...` — max per-bone rotation difference (deg) between
//! clips at matching normalised phase, to tell apart same-speed locomotion variants.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let lmt = Lmt::parse(&std::fs::read(&a[0]).unwrap()).unwrap();
    let ids: Vec<usize> = a[1..].iter().map(|s| s.parse().unwrap()).collect();
    let base = lmt.clip(ids[0]).unwrap();
    let rot = |b: &re6_archive::lmt::AnimBlock, bone: u8, ph: f32| b.tracks.iter().find(|t| t.bone_id == bone && t.usage == 0)
        .and_then(|t| t.sample(ph * (b.frame_count - 1) as f32)).map(|v| match v { TrackValue::Quat(q) => q, _ => [1., 0., 0., 0.] });
    for &id in &ids[1..] {
        let b = lmt.clip(id).unwrap();
        let (mut worst, mut wb) = (0f32, 0u8);
        for t in &base.tracks { if t.usage != 0 { continue }
            for k in 0..20 { let ph = k as f32 / 20.0;
                if let (Some(p), Some(q)) = (rot(&base, t.bone_id, ph), rot(&b, t.bone_id, ph)) {
                    let d = (p[0]*q[0]+p[1]*q[1]+p[2]*q[2]+p[3]*q[3]).abs().min(1.0);
                    let deg = 2.0 * d.acos().to_degrees();
                    if deg > worst { worst = deg; wb = t.bone_id }
                } } }
        println!("clip {} vs {id}: frames {} vs {}, tracks {} vs {}, max rot diff {worst:.1} deg (bone {wb})", ids[0], base.frame_count, b.frame_count, base.tracks.len(), b.tracks.len());
    }
}
