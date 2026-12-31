//! Dump a .mod's primitives (part id, material, lod, vertex/index counts) and header bounds.
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let d = std::fs::read(&p).unwrap();
        let m = Model::parse(&d).unwrap();
        println!("{p}: bones {} prims {} aabb {:?}..{:?}", m.bones.len(), m.primitives.len(), m.header.aabb_min, m.header.aabb_max);
        for pr in &m.primitives {
            println!("  marker {:04x} id {} mat {} lod {:02x} verts {} idx {}", pr.marker, pr.id, pr.material >> 4, pr.lod, pr.vertex_count, pr.index_count);
        }
    }
}
