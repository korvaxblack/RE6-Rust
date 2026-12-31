// Histogram of primitive material indices vs header.material_count (does `material` index the .mrl table?).
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let m = Model::parse(&std::fs::read(&p).unwrap()).unwrap();
        let mut h = std::collections::BTreeMap::new();
        for pr in &m.primitives { *h.entry(pr.material).or_insert(0) += pr.vertex_count as u32; }
        println!("{p}: material_count {} prims {} verts-by-material {h:?}", m.header.material_count, m.primitives.len());
    }
}
