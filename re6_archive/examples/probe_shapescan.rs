//! Scan LMTs for blocks whose track 250 usage 2 (hand shape select) picks given shape ids.
//! `probe_shapescan <shape,..> <lmt>...` — prints block, frame-0 selection, finger track counts.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let want: Vec<i32> = a[1].split(',').map(|s| s.parse().unwrap()).collect();
    for p in &a[2..] {
        let Ok(d) = std::fs::read(p) else { continue };
        let Ok(l) = Lmt::parse(&d) else { continue };
        for b in &l.blocks {
            let Some(t) = b.tracks.iter().find(|t| t.bone_id == 250 && t.usage == 2) else { continue };
            let vals: Vec<[i32; 2]> = t.frames.iter().filter_map(|f| match f.value { TrackValue::Vec3(v) => Some([v[0].round() as i32, v[1].round() as i32]), _ => None }).collect();
            if !want.contains(&-99) && !vals.iter().any(|v| want.contains(&v[0]) || want.contains(&v[1])) { continue }
            let r = b.tracks.iter().filter(|t| (24..=39).contains(&t.bone_id) && t.usage == 0).count();
            let lf = b.tracks.iter().filter(|t| (40..=55).contains(&t.bone_id) && t.usage == 0).count();
            let mut u = vals.clone(); u.dedup();
            println!("{p} blk {} sel {:?} fingers R{r} L{lf} frames {}", b.id, u, b.frame_count);
        }
    }
}
