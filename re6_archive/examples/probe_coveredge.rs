// `probe_coveredge x y z radius [stage]`: find outer cover edges (full-cover wall that ends with
// free space past it) near a point, for headless cover edge-aim tests. Prints spot, into-wall dir,
// lateral dir and the wall-end distance.
use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).take(4).map(|s| s.parse().unwrap()).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &std::env::args().nth(5).unwrap_or("s1200".into()));
    let s = Sbc::parse(&std::fs::read(&f.collision[0]).unwrap()).unwrap();
    let w = CollisionWorld::from_sbc(&s);
    let (cx, y, cz, r) = (a[0], a[1], a[2], a[3]);
    let h = y + 60.0;
    let cover = |x: f32, z: f32, n: (f32, f32)| {
        w.ray_flags([x, h, z], [x + n.0 * 100.0, h, z + n.1 * 100.0])
            .filter(|(_, _, f)| f & 0x4000 != 0 && f & 0x8000 == 0)
            .map(|(t, _, _)| t * 100.0)
    };
    let mut n_out = 0;
    let mut x = cx - r;
    while x <= cx + r && n_out < 20 {
        let mut z = cz - r;
        while z <= cz + r && n_out < 20 {
            let floor = w.ground(x, z, y - 30.0, y + 30.0);
            if floor.is_some() {
                for n in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    if let Some(t0) = cover(x, z, n).filter(|t| (10.0..60.0).contains(t)) {
                        let lat = (n.1, -n.0);
                        for s in [1.0f32, -1.0] {
                            let l = (lat.0 * s, lat.1 * s);
                            let mut d = 0.0;
                            while d < 400.0 && cover(x + l.0 * d, z + l.1 * d, n).is_some() {
                                d += 10.0;
                            }
                            // Lateral march at several depths between the spot and the wall,
                            // knee and chest height: anything in the way = closed corner.
                            let blocked = [0.0f32, 0.5, 0.8].iter().any(|k| {
                                let (ox, oz) = (x + n.0 * t0 * k, z + n.1 * t0 * k);
                                [y + 30.0, h, y + 120.0].iter().any(|&hy| {
                                    w.ray_flags([ox, hy, oz], [ox + l.0 * (d + 120.0), hy, oz + l.1 * (d + 120.0)])
                                        .is_some()
                                })
                            });
                            if d >= 100.0 && d < 400.0 && !blocked {
                                println!("spot ({x:.0},{y:.0},{z:.0}) into {n:?} lateral {l:?} wall end {d:.0}");
                                n_out += 1;
                            }
                        }
                    }
                }
            }
            z += 50.0;
        }
        x += 50.0;
    }
}
