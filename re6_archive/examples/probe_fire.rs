//! Dump the firing clips' motion on the bones that matter for recoil + weapon mount.
//! `cargo run --release --example probe_fire -- <weapon> [ids..]` (default ids 80 84 124 146 166);
//! `FRAMES=0,10,20` overrides the sampled frames.
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let ids: Vec<usize> = if a.len() > 2 { a[2..].iter().filter_map(|s| s.parse().ok()).collect() } else { vec![80, 84, 124, 146, 166] };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    for id in ids {
        let Some(c) = m.clip(BankSet::A, id) else { println!("clip {id}: none"); continue };
        println!("clip {id}: {} f loop {} tracks {}", c.frame_count, c.loop_frame, c.tracks.len());
        let mut animated: Vec<u8> = c.tracks.iter().filter(|t| t.frames.len() > 1).map(|t| t.bone_id).collect();
        animated.dedup();
        println!("  animated bones {:?}", animated);
        for t in c.tracks.iter().filter(|t| [0u8, 1, 2, 3, 8, 9, 13, 14, 250, 251, 252, 253, 255].contains(&t.bone_id)) {
            let n = c.frame_count as f32;
            let fr: Vec<f32> = match std::env::var("FRAMES") { Ok(v) => v.split(',').filter_map(|x| x.parse().ok()).collect(), _ => vec![0.0, 2.0, 4.0, 6.0, 10.0, 20.0, n] };
            let s: Vec<String> = fr.iter().map(|&f| match t.sample(f) {
                Some(TrackValue::Quat(q)) => format!("{:.0}°", 2.0 * q[0].abs().min(1.0).acos().to_degrees()),
                Some(TrackValue::Vec3(v)) => format!("{:.1?}", v),
                None => "-".into(),
            }).collect();
            println!("  bone {:3} u{} keys {:3} | f{:?} {}", t.bone_id, t.usage, t.frames.len(), fr, s.join(" "));
        }
    }
}
