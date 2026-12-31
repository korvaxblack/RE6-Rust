// Per-primitive summary: marker, lod, material raw/index (+ material id hash), layout, stride, verts, bone_remap, bbox.
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let d = std::fs::read(&p).unwrap();
        let m = Model::parse(&d).unwrap();
        let dec = m.decode(&d).unwrap();
        println!("{p}: mats {} ids {:08x?} prims {} bones {}", m.header.material_count, m.material_ids, m.primitives.len(), m.bones.len());
        for (i, pr) in m.primitives.iter().enumerate() {
            let v = &dec[i].vertices;
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for x in v { for k in 0..3 { lo[k] = lo[k].min(x.position[k]); hi[k] = hi[k].max(x.position[k]); } }
            println!("{i:3} mk {:04x} lod {:02x} matw {:04x} mi {:2} lay {:08x} st {:2} v {:5} idx {:5} remap {:3} y {:6.1}..{:6.1} z {:6.1}..{:6.1}",
                pr.marker, pr.lod, pr.material, pr.material_index(), pr.vertex_layout_hash, pr.block_size, pr.vertex_count, pr.index_count, pr.bone_remap_id, lo[1], hi[1], lo[2], hi[2]);
        }
    }
}
