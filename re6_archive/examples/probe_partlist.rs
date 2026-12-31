//! List primitives: index, part id, lod, vertex count, first joint id, bounds centre.
//! `probe_partlist <body.mod> [min id] [max id]`
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let m = Model::parse(&d).unwrap();
    let dec = m.decode(&d).unwrap();
    let lo: u8 = a.get(2).map_or(0, |s| s.parse().unwrap());
    let hi: u8 = a.get(3).map_or(255, |s| s.parse().unwrap());
    for (i, (p, meta)) in dec.iter().zip(&m.primitives).enumerate().filter(|(_, (_, m))| (lo..=hi).contains(&m.id)) {
        let n = p.vertices.len() as f32;
        let c = p.vertices.iter().fold([0.0f32; 3], |s, v| [s[0] + v.position[0] / n, s[1] + v.position[1] / n, s[2] + v.position[2] / n]);
        let j = m.bones.get(p.vertices[0].joints[0] as usize).map(|b| b.id);
        println!("prim {i:3} part {:3} lod {:#04x} verts {:5} joint {:?} centre {:.1?}", meta.id, meta.lod, p.vertices.len(), j, c);
    }
}
