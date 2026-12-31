//! `probe_usage5 [dir ...]` — inspect every usage-5 track in the game.
//!
//! Walks the dirs (default `../nativePC ../nativePC_dlc ../extracted_assets`) and loads every loose
//! `.lmt` plus every LMT inside `.arc`s (`lmt::load_banks`). For each usage-5 track it prints one line
//! with the LMT and block, bone id, buffer type, joint_type, weight, key count, reference, value
//! range, and the other usages present on the same bone id in that block. It ends with histograms
//! (bone id, buffer type, value kind, LMT owner) so the channel's meaning can be inferred.
//! `QUIET=1` prints only the histograms.
use re6_archive::lmt::{load_banks, TrackValue};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("lmt" | "arc")) {
            out.push(p);
        }
    }
}

fn main() {
    let mut dirs: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if dirs.is_empty() {
        dirs = ["../nativePC", "../nativePC_dlc", "../extracted_assets"].map(PathBuf::from).to_vec();
    }
    let mut paths = Vec::new();
    dirs.iter().for_each(|d| walk(d, &mut paths));
    let quiet = std::env::var("QUIET").is_ok();
    let (mut bones, mut bufs, mut kinds, mut owners, mut cousage) =
        (BTreeMap::<u8, usize>::new(), BTreeMap::<u8, usize>::new(), BTreeMap::<&str, usize>::new(), BTreeMap::<String, usize>::new(), BTreeMap::<String, usize>::new());
    let (mut total, mut seen) = (0, std::collections::HashSet::new());
    for p in &paths {
        let Ok(banks) = load_banks(p) else { continue };
        for (name, lmt) in banks {
            let Ok(lmt) = lmt else { continue };
            // The same LMT is often packed into several archives; count each name once.
            if !seen.insert(name.clone()) { continue; }
            for b in &lmt.blocks {
                for t in b.tracks.iter().filter(|t| t.usage == 5) {
                    total += 1;
                    *bones.entry(t.bone_id).or_default() += 1;
                    *bufs.entry(t.buffer_type).or_default() += 1;
                    let owner: String = name.chars().take_while(|c| !c.is_ascii_digit()).collect::<String>()
                        + &name.chars().skip_while(|c| !c.is_ascii_digit()).take(2).collect::<String>();
                    *owners.entry(owner).or_default() += 1;
                    let others: Vec<u8> = b.tracks.iter().filter(|o| o.bone_id == t.bone_id && o.usage != 5).map(|o| o.usage).collect();
                    *cousage.entry(format!("{others:?}")).or_default() += 1;
                    let (kind, lo, hi) = match t.frames.first().map(|k| &k.value) {
                        Some(TrackValue::Quat(_)) => {
                            let qs: Vec<[f32; 4]> = t.frames.iter().filter_map(|k| if let TrackValue::Quat(q) = k.value { Some(q) } else { None }).collect();
                            let ang = |q: &[f32; 4]| 2.0 * q[0].abs().min(1.0).acos().to_degrees();
                            ("quat", qs.iter().map(ang).fold(f32::MAX, f32::min), qs.iter().map(ang).fold(f32::MIN, f32::max))
                        }
                        Some(TrackValue::Vec3(_)) => {
                            let vs: Vec<f32> = t.frames.iter().filter_map(|k| if let TrackValue::Vec3(v) = k.value { Some(v.iter().map(|x| x * x).sum::<f32>().sqrt()) } else { None }).collect();
                            ("vec3", vs.iter().copied().fold(f32::MAX, f32::min), vs.iter().copied().fold(f32::MIN, f32::max))
                        }
                        None => ("none", 0.0, 0.0),
                    };
                    *kinds.entry(kind).or_default() += 1;
                    if !quiet {
                        let first = t.frames.first().map(|k| format!("{:.3?}", k.value)).unwrap_or_default();
                        println!(
                            "{name} blk {:3} bone {:3} buf {:2} jt {:2} w {:.2} keys {:3} ref {:.3?} {kind} |v|/deg [{lo:.3}, {hi:.3}] first {first} other-usages {others:?}",
                            b.id, t.bone_id, t.buffer_type, t.joint_type, t.weight, t.frames.len(), t.reference
                        );
                    }
                }
            }
        }
    }
    println!("\nusage-5 tracks (unique LMT names): {total}");
    println!("bone_id: {bones:?}\nbuffer_type: {bufs:?}\nvalue kind: {kinds:?}\nowner: {owners:?}\nother usages on same bone: {cousage:?}");
}
