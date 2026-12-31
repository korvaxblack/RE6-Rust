// Nearest full-height cover walls (sbc attr 0x4000 w/o 0x8000) around a point.
// `probe_cover x y z [stage]`
use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).take(3).map(|s| s.parse().unwrap()).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &std::env::args().nth(4).unwrap_or("s1200".into()));
    let s = Sbc::parse(&std::fs::read(&f.collision[0]).unwrap()).unwrap();
    let w = CollisionWorld::from_sbc(&s);
    for r in [0.0f32, 200.0, 400.0, 600.0] {
        for i in 0..16 {
            let th = i as f32 * std::f32::consts::TAU / 16.0;
            let o = [a[0] + r * th.cos(), a[1] + 60.0, a[2] + r * th.sin()];
            for j in 0..8 {
                let y = j as f32 * std::f32::consts::TAU / 8.0;
                let to = [o[0] + 100.0 * y.sin(), o[1], o[2] + 100.0 * y.cos()];
                if let Some((t, n, fl)) = w.ray_flags(o, to) {
                    if fl & 0xc000 == 0x4000 && t > 0.3 {
                        println!("from {:.0?} yaw {:.0} t {t:.2} n {n:.2?} flags {fl:#x}", o, y.to_degrees());
                    }
                }
            }
        }
    }
}
