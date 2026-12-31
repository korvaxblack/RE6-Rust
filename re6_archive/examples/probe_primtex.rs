// Per primitive: index, part id, lod, vertex count, material slot and its BM texture (which
// mesh is the earpiece/necklace/undershirt). Usage: probe_primtex <mod> <mrl>
use re6_archive::{model::Model, mrl::Material};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let r = Material::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    for (i, p) in m.primitives.iter().enumerate() {
        let s = p.material_index() as usize;
        let tex = m.material_ids.get(s).and_then(|&id| r.mat_by_id(id))
            .and_then(|mt| r.mat_texture(mt, "_BM")).map_or("-".into(), |t| t.basename().to_string());
        let sh = m.material_ids.get(s).and_then(|&id| r.mat_by_id(id)).map(|mt| (mt.shader, mt.flags));
        println!("{i:3} id {:3} lod {:02x} vc {:5} slot {s} {tex} {sh:x?}", p.id, p.lod, p.vertex_count);
    }
}
