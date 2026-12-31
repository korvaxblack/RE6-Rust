use re6_archive::{sbc::Sbc, stage::StageFiles};
// zz_flagbox <stage> <flagmask>: bounding boxes of tri clusters (by 400cm cell) having flags&mask
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &a[1]);
    let mask = u32::from_str_radix(a[2].trim_start_matches("0x"), 16).unwrap();
    let p = f.collision.iter().find(|p| p.to_string_lossy().contains("h_scr")).unwrap();
    let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
    let mut cells: std::collections::BTreeMap<(i32,i32), ([f32;3],[f32;3],usize,u32)> = Default::default();
    for t in &s.tris {
        let fl = s.surface_flags(t); if fl & mask == 0 { continue }
        let c = s.corners(t);
        let k = ((c[0][0]/400.0).floor() as i32, (c[0][2]/400.0).floor() as i32);
        let e = cells.entry(k).or_insert(([f32::MAX;3],[f32::MIN;3],0,0));
        for v in c { for i in 0..3 { e.0[i]=e.0[i].min(v[i]); e.1[i]=e.1[i].max(v[i]); } }
        e.2 += 1; e.3 |= fl;
    }
    for (_, (lo, hi, n, fl)) in cells { println!("n{n:3} flags {fl:#x} x {:.0}..{:.0} y {:.0}..{:.0} z {:.0}..{:.0}", lo[0],hi[0],lo[1],hi[1],lo[2],hi[2]); }
}
