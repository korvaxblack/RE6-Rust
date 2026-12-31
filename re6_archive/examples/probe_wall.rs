// Which h_scr triangles block a horizontal segment? `probe_wall x y z dx dz [stage]`
use re6_archive::{sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).take(5).map(|s| s.parse().unwrap()).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &std::env::args().nth(6).unwrap_or("s0101".into()));
    for c in &f.collision {
        let s = Sbc::parse(&std::fs::read(c).unwrap()).unwrap();
        for h in [40.0, 50.0, 120.0] {
            let o = [a[0], a[1] + h, a[2]]; let d = [a[3], 0.0, a[4]];
            for t in &s.tris {
                let k = s.corners(t);
                if let Some(u) = hit(o, d, &k) { println!("{} h{h} t={u:.2} attr {} fl {:#x}/{:#x} n {:.2?} corners {:.0?}", c.file_name().unwrap().to_string_lossy(), t.attr, s.surface_flags(t), s.surface_flags2(t), t.normal, k); }
            }
        }
    }
}
fn hit(o: [f32;3], d: [f32;3], k: &[[f32;3];3]) -> Option<f32> {
    let s = |a: [f32;3], b: [f32;3]| [a[0]-b[0], a[1]-b[1], a[2]-b[2]];
    let x = |a: [f32;3], b: [f32;3]| [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
    let dt = |a: [f32;3], b: [f32;3]| a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
    let (e1, e2) = (s(k[1], k[0]), s(k[2], k[0]));
    let p = x(d, e2); let det = dt(e1, p); if det.abs() < 1e-9 { return None }
    let tv = s(o, k[0]); let u = dt(tv, p) / det; if !(0.0..=1.0).contains(&u) { return None }
    let q = x(tv, e1); let v = dt(d, q) / det; if v < 0.0 || u + v > 1.0 { return None }
    let t = dt(e2, q) / det; (0.0..=1.0).contains(&t).then_some(t)
}
