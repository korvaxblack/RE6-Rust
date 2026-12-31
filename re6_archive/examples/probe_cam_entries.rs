//! Dump body-clip camera events: `probe_cam_entries <assets_root> <clip>...`
use re6_archive::equipment::Moveset;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (m, _) = Moveset::load(Path::new(&a[1]), "pl0000", None).unwrap();
    for s in &a[2..] {
        let id: usize = s.parse().unwrap();
        let set = if m.clip(re6_archive::equipment::BankSet::A, id).is_some() {
            re6_archive::equipment::BankSet::A
        } else {
            re6_archive::equipment::BankSet::B
        };
        let Some(b) = m.clip(set, id) else {
            println!("{id}: missing");
            continue;
        };
        let ev = b.camera.as_ref();
        let up = m.upper_clip(set, id);
        println!(
            "{id}: frames {} remap {:?} runs {:?} | upper remap {:?} runs {:?}",
            b.frame_count,
            ev.map(|e| e.remap),
            ev.map(|e| e.runs.clone()),
            up.as_ref().and_then(|u| u.camera.as_ref()).map(|e| e.remap),
            up.as_ref().and_then(|u| u.camera.as_ref()).map(|e| e.runs.clone())
        );
    }
}
