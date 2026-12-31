//! Player-start probe. Lists every `rStartPos` (`.stp`) entry for the given stages and checks each
//! against the stage's `h_scr` collision (floor directly below, height above it). Also scans the
//! stage's own `.lot` layouts for any player/start-like set-info classes (none found on s1200 —
//! starts live only in `Stp.arc`).
//!
//! Usage: `cargo run --release --example probe_spawns -- [ids… default s1200..s1219]`
//! Needs `Stp.arc` unpacked to `extracted_assets/Stp` (`unpack_arc.py`).
use re6_archive::{collision::CollisionWorld, lot::Layout, sbc::Sbc, stage::StageFiles, stp};
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let mut ids: Vec<String> = std::env::args().skip(1).collect();
    if ids.is_empty() { ids = (1200..=1219).map(|n| format!("s{n}")).collect() }
    for id in &ids {
        let f = StageFiles::discover(&root, id);
        let Some(p) = &f.start_pos else { println!("{id}: no .stp (unpack Stp.arc)"); continue };
        let starts = match stp::parse(&std::fs::read(p).unwrap()) {
            Ok(s) => s,
            Err(e) => { println!("{id}: FAIL {e:?}"); continue }
        };
        let world = f.collision.first().and_then(|c| Sbc::parse(&std::fs::read(c).ok()?).ok()).map(|s| CollisionWorld::from_sbc(&s));
        println!("{id}: {} starts{}", starts.len(), if world.is_some() { "" } else { " (no .sbc unpacked — floor not checked)" });
        for (i, s) in starts.iter().enumerate() {
            let floor = world.as_ref().map(|w| match w.ground(s.pos[0], s.pos[2], -1.0e9, s.pos[1] + 50.0) {
                Some(y) => format!("floor {y:7.1} (+{:.2})", s.pos[1] - y),
                None => "NO FLOOR".into(),
            }).unwrap_or_default();
            println!("  [{i}] pos {:8.1?} yaw {:7.1} deg cam {:2} {floor} {}", s.pos, s.ang.to_degrees(), s.cam_no, s.comment);
        }
        let mut lots = f.layouts.clone();
        lots.extend(f.soft_layouts.iter().cloned());
        for l in lots.iter().filter_map(|p| Layout::parse(&std::fs::read(p).ok()?).ok()) {
            for i in l.instances.iter().filter(|i| { let c = i.info_class.to_lowercase(); c.contains("start") || c.contains("setinfopl") }) {
                println!("  lot marker {} {} {:?}", i.info_class, i.name, i.position);
            }
        }
    }
}
