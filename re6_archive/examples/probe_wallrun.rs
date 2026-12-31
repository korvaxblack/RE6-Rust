// `probe_wallrun x y z dx dz nx nz len [stage]`: march along (dx,dz) from (x,z), casting 100 cm
// rays along (nx,nz) at +60 cm; prints hit distance and cover flags per 20 cm step, and the
// first blocking hit along the march direction (used to find outer cover edges for headless tests).
use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).take(8).map(|s| s.parse().unwrap()).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &std::env::args().nth(9).unwrap_or("s1200".into()));
    let s = Sbc::parse(&std::fs::read(&f.collision[0]).unwrap()).unwrap();
    let w = CollisionWorld::from_sbc(&s);
    let (x, y, z, dx, dz, nx, nz, len) = (a[0], a[1] + 60.0, a[2], a[3], a[4], a[5], a[6], a[7]);
    let fwd = w.ray_flags([x, y, z], [x + dx * len, y, z + dz * len]);
    println!("march blocked: {:?}", fwd.map(|(t, _, f)| (t * len, format!("{f:#x}"))));
    let mut d = 0.0;
    while d <= len {
        let (px, pz) = (x + dx * d, z + dz * d);
        let h = w.ray_flags([px, y, pz], [px + nx * 100.0, y, pz + nz * 100.0]);
        println!("{d:6.0} ({px:.0},{pz:.0}) {:?}", h.map(|(t, _, f)| (t * 100.0, format!("{f:#x}"))));
        d += 20.0;
    }
}
