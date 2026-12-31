// `probe_ledge x z0 z1 [stage]`: ground profile + walls along z at x (ledge geometry probe).
use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).take(3).map(|s| s.parse().unwrap()).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &std::env::args().nth(4).unwrap_or("s1200".into()));
    let s = Sbc::parse(&std::fs::read(&f.collision[0]).unwrap()).unwrap();
    let w = CollisionWorld::from_sbc(&s);
    let mut z = a[1];
    while z <= a[2] {
        let lo = w.ground(a[0], z, -30.0, 30.0);
        let hi = w.ground(a[0], z, 70.0, 130.0);
        let top = w.ground(a[0], z, -500.0, 500.0);
        println!("z {z:6.1} lo {lo:?} hi {hi:?} top {top:?}");
        z += 5.0;
    }
    for y in [10.0f32, 50.0, 90.0, 99.0, 101.0, 110.0, 150.0, 170.0, 220.0, 300.0, 500.0] {
        println!("wall y{y} +z {:?}", w.wall([a[0], y, a[1]], [a[0], y, a[2]]).map(|(t, n)| (a[1] + t * (a[2] - a[1]), n)));
        println!("flags y{y} {:?}", w.ray_flags([a[0], y, a[1]], [a[0], y, a[2]]).map(|(_, _, f)| format!("{f:#x}")));
        println!("wall y{y} -z {:?}", w.wall([a[0], y, a[2]], [a[0], y, a[1]]).map(|(t, n)| (a[2] - t * (a[2] - a[1]), n)));
    }
}
