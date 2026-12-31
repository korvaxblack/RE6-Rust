use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
// zz_camflags <stage> < "x0 y0 z0 x1 y1 z1" lines: for each segment, flags of every h_scr tri it crosses
// (head→native eye). Native eye beyond a tri of flag F ⇒ native camera ignores F.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &a[1]);
    let p = f.collision.iter().find(|p| p.to_string_lossy().contains("h_scr")).unwrap();
    let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
    let mut by: std::collections::BTreeMap<u32, Vec<([[f32; 3]; 3], u32)>> = Default::default();
    for t in &s.tris { by.entry(s.surface_flags(t)).or_default().push((s.corners(t), s.surface_flags(t))); }
    let worlds: Vec<(u32, CollisionWorld)> = by.into_iter().map(|(f, v)| (f, CollisionWorld::from_flagged(v))).collect();
    for line in std::io::stdin().lines() {
        let v: Vec<f32> = line.unwrap().split_whitespace().map(|s| s.parse().unwrap()).collect();
        let hits: Vec<String> = worlds.iter().filter_map(|(f, w)| w.ray_flags([v[0], v[1], v[2]], [v[3], v[4], v[5]]).map(|(t, _, _)| format!("{f:#x}@{t:.2}"))).collect();
        println!("{}", hits.join(" "));
    }
}
