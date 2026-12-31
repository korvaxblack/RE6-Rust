use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
// zz_camray <stage> x0 y0 z0 x1 y1 z1: hits per collision file (t, flags)
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &a[1]);
    let v: Vec<f32> = a[2..8].iter().map(|s| s.parse().unwrap()).collect();
    for p in &f.collision {
        let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
        let w = CollisionWorld::from_sbc(&s);
        println!("{} {:?}", p.file_name().unwrap().to_string_lossy(), w.ray_flags([v[0], v[1], v[2]], [v[3], v[4], v[5]]).map(|(t, n, fl)| (t, n, format!("{fl:#x}"))));
    }
}
