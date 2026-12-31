// zz_tris stage x0 x1 z0 z1 [y0 y1] : dump h_scr tris overlapping box
use re6_archive::{sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &a[1]);
    let which = std::env::var("SBC").unwrap_or("h_scr".into());
    let p = f.collision.iter().find(|p| p.to_string_lossy().contains(&which)).unwrap();
    let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
    let v: Vec<f32> = a[2..].iter().map(|x| x.parse().unwrap()).collect();
    let (y0, y1) = if v.len() > 4 { (v[4], v[5]) } else { (-1e9, 1e9) };
    for (i, t) in s.tris.iter().enumerate() {
        let c = s.corners(t);
        let lo = |k: usize| c.iter().map(|p| p[k]).fold(f32::MAX, f32::min);
        let hi = |k: usize| c.iter().map(|p| p[k]).fold(f32::MIN, f32::max);
        if hi(0) < v[0] || lo(0) > v[1] || hi(2) < v[2] || lo(2) > v[3] || hi(1) < y0 || lo(1) > y1 { continue; }
        println!("#{i:5} attr {:2} fl {:#09x} n ({:5.2},{:5.2},{:5.2}) {:?} b{:?}", t.attr, s.surface_flags(t), t.normal[0], t.normal[1], t.normal[2],
            c.map(|p| [p[0].round() as i32, p[1].round() as i32, p[2].round() as i32]), t.flags);
    }
}
