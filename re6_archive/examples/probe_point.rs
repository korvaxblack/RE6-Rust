// What scenery primitives / collision triangles cover a world XZ point? `probe_point x z [stage]`
use re6_archive::{model::Model, sbc::Sbc, stage::StageFiles};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, z): (f32, f32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, a.get(3).map_or("s0101", |s| s));
    for p in &f.scenery {
        let d = std::fs::read(p).unwrap();
        let m = Model::parse(&d).unwrap();
        for (i, (pr, mp)) in m.decode(&d).unwrap().iter().zip(&m.primitives).enumerate() {
            for t in pr.indices.chunks(3) {
                let c: Vec<[f32; 3]> = t.iter().map(|&k| pr.vertices[k as usize].position).collect();
                if inside(x, z, &c) {
                    let y = (c[0][1] + c[1][1] + c[2][1]) / 3.0;
                    println!("mod {} prim {i} lod0={} y~{y:.0}", p.file_name().unwrap().to_string_lossy(), mp.in_lod0());
                }
            }
        }
    }
    for c in &f.collision {
        let s = Sbc::parse(&std::fs::read(c).unwrap()).unwrap();
        for t in &s.tris {
            let k = s.corners(t);
            if inside(x, z, &k) { println!("sbc {} attr {} n.y {:.2} y~{:.0}", c.file_name().unwrap().to_string_lossy(), t.attr, t.normal[1], (k[0][1]+k[1][1]+k[2][1])/3.0); }
        }
    }
}
fn inside(x: f32, z: f32, c: &[[f32; 3]]) -> bool {
    let s = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (z - a[2]) - (b[2] - a[2]) * (x - a[0]);
    let (d1, d2, d3) = (s(c[0], c[1]), s(c[1], c[2]), s(c[2], c[0]));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}
