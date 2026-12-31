//! Compare `Moveset::clip` against `Lmt::clip` and dump lower-body rotations of a clip.
//! `cargo run --release --example probe_moveset -- [id=0] [weapon]`
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let id: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let w = a.get(2).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let c = m.clip(BankSet::A, id).unwrap();
    let base = &m.a[0];
    let i = base.blocks.iter().position(|b| b.id == id).unwrap();
    let old = base.clip(i).unwrap();
    println!("moveset: {} tracks {} f loop {} | Lmt::clip: {} tracks {} f", c.tracks.len(), c.frame_count, c.loop_frame, old.tracks.len(), old.frame_count);
    for t in c.tracks.iter().filter(|t| t.bone_id >= 15 && t.bone_id <= 23 || t.bone_id == 0 || t.bone_id == 255) {
        let f = |tr: &re6_archive::lmt::Track, x| match tr.sample(x) { Some(TrackValue::Quat(q)) => format!("q{:.2?} ang {:.0}", q, 2.0 * q[0].abs().min(1.0).acos().to_degrees()), Some(TrackValue::Vec3(v)) => format!("v{:.1?}", v), _ => "-".into() };
        let o = old.tracks.iter().find(|o| o.bone_id == t.bone_id && o.usage == t.usage);
        println!("bone {:3} u{} bt{} keys {} f0 {}   old {}", t.bone_id, t.usage, t.buffer_type, t.frames.len(), f(t, 0.0), o.map_or("none".into(), |o| f(o, 0.0)));
    }
}
