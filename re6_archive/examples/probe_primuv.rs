// Per primitive: material slot, vertex count and how many vertices fall in a UV rect.
// Usage: probe_primuv <mod> <u0> <v0> <u1> <v1>
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let m = Model::parse(&d).unwrap();
    let r: Vec<f32> = a[2..6].iter().map(|x| x.parse().unwrap()).collect();
    for (i, (p, mp)) in m.decode(&d).unwrap().iter().zip(&m.primitives).enumerate() {
        let n = p.vertices.iter().filter(|v| (r[0]..r[2]).contains(&v.uv[0]) && (r[1]..r[3]).contains(&v.uv[1])).count();
        if n > 0 { println!("{i:3} slot {} id {} lod {:02x} vc {} in-rect {n}", p.material, mp.id, mp.lod, p.vertices.len()); }
    }
}
