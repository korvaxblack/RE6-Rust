//! `probe_partcmp <mod>`: symmetric max nearest-vertex distance between same-side hand-pose
//! primitives (part id >= 30): tells which pre-posed hand meshes are the same shape.
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    let dec = m.decode(&d).unwrap();
    let v: Vec<_> = m.primitives.iter().zip(&dec).filter(|(q, _)| q.id >= 30).collect();
    let near = |a: &[re6_archive::model::Vertex], b: &[re6_archive::model::Vertex]| a.iter().map(|x| b.iter().map(|y| (0..3).map(|k| (x.position[k] - y.position[k]).powi(2)).sum::<f32>()).fold(f32::MAX, f32::min).sqrt()).fold(0.0f32, f32::max);
    for (i, (a, da)) in v.iter().enumerate() {
        for (b, db) in &v[i + 1..] {
            if da.vertices[0].position[0].signum() != db.vertices[0].position[0].signum() { continue }
            let mx = near(&da.vertices, &db.vertices).max(near(&db.vertices, &da.vertices));
            println!("{} ~ {} hausdorff {:.3}", a.id, b.id, mx);
        }
    }
}
