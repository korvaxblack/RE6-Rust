//! Weapon-attach channels in a stance bank: bone ids 250-253 (no skeleton bone) are keyed in every
//! weapon-bank block. Dump them (frame 0 / mid / last) for the given blocks.
//! `cargo run --release --example probe_grip -- <lmt> [block ids,...]`
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let only: Vec<usize> = a.get(2).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let mut hist = std::collections::BTreeMap::<(u8, u8), usize>::new();
    for b in &l.blocks { for t in &b.tracks { *hist.entry((t.bone_id, t.usage)).or_default() += 1; } }
    println!("{}: {} blocks, (bone,usage)->blocks {:?}", a[1], l.blocks.len(), hist);
    for b in &l.blocks {
        if !only.is_empty() && !only.contains(&b.id) { continue; }
        println!("block {} f{} loop {}", b.id, b.frame_count, b.loop_frame);
        for t in b.tracks.iter().filter(|t| t.bone_id >= 250 && t.bone_id < 255) {
            let f = |x: f32| match t.sample(x) {
                Some(TrackValue::Quat([w, x, y, z])) => { let q = bevy::math::Quat::from_xyzw(x, y, z, w); let (ax, an) = q.to_axis_angle(); format!("q[{w:.3},{x:.3},{y:.3},{z:.3}] {:.0}deg about {:.2?}", an.to_degrees(), ax) }
                Some(TrackValue::Vec3(v)) => format!("v{:.2?}", v), _ => "-".into() };
            let last = b.frame_count.saturating_sub(1) as f32;
            println!("   {} u{} k{} | {} | {} | {}", t.bone_id, t.usage, t.frames.len(), f(0.0), f(last / 2.0), f(last));
        }
    }
}
