// Top-down h_scr map: zz_map stage x0 x1 z0 z1 step
use re6_archive::{collision::CollisionWorld, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &a[1]);
    let p = f.collision.iter().find(|p| p.to_string_lossy().contains("h_scr")).unwrap();
    let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
    println!("{} bounds {:?} {:?}", p.display(), s.min, s.max);
    let w = CollisionWorld::from_sbc(&s);
    let v: Vec<f32> = a[2..7].iter().map(|x| x.parse().unwrap()).collect();
    let (x0, x1, z0, z1, st) = (v[0], v[1], v[2], v[3], v[4]);
    let mut z = z1;
    while z >= z0 {
        let mut line = format!("{:6.0} ", z);
        let mut x = x0;
        while x <= x1 {
            let g = w.ground(x, z, -1e4, std::env::var("YMAX").map_or(1e4, |v| v.parse().unwrap()));
            line.push(match g { None => ' ', Some(y) => { let k = ((y + 50.0) / 25.0).floor() as i32; if k < 0 { '-' } else if k < 10 { char::from(b'0' + k as u8) } else { char::from(b'a' + (k - 10).min(25) as u8) } } });
            x += st;
        }
        println!("{line}");
        z -= st;
    }
}
