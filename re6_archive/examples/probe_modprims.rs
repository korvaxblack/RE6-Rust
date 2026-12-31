//! Lists primitives (part id, marker, material, lod, verts, bbox, skin joints) of .mod files.
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let d = std::fs::read(&p).unwrap();
        let m = Model::parse(&d).unwrap();
        let dec = m.decode(&d).unwrap();
        println!("{p}: {} prims {} bones", m.primitives.len(), m.bones.len());
        for (q, dp) in m.primitives.iter().zip(&dec) {
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            let mut js = std::collections::BTreeSet::new();
            for v in &dp.vertices { for k in 0..3 { lo[k] = lo[k].min(v.position[k]); hi[k] = hi[k].max(v.position[k]); }
                for k in 0..4 { if v.weights[k] > 0.0 { js.insert(v.joints[k]); } } }
            println!("  id {} marker {:04x} mat {} lod {:02x} verts {} remap {} lo {:.1?} hi {:.1?} joints {:?}", q.id, q.marker, q.material >> 4, q.lod, q.vertex_count, q.bone_remap_id, lo, hi, js);
        }
    }
}
