// Which primitives fail Bevy tangent generation, and why (triangle / degenerate / UV stats).
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    for (i, (pr, raw)) in m.decode(&d).unwrap().iter().zip(&m.primitives).enumerate() {
        let tris = pr.indices.len() / 3;
        let degen = pr.indices.chunks(3).filter(|t| t.len() < 3 || t[0] == t[1] || t[1] == t[2] || t[0] == t[2]).count();
        let uv0 = pr.vertices.iter().all(|v| v.uv == pr.vertices[0].uv);
        let nan = pr.vertices.iter().any(|v| v.position.iter().chain(&v.normal).chain(&v.uv).any(|f| !f.is_finite()));
        let ok = pr.to_bevy_mesh().with_generated_tangents().is_ok();
        if !ok || std::env::var("ALL").is_ok() {
            println!("prim {i:3} mat {} verts {:5} idx {:5} tris {tris:5} degen {degen:5} uv_const {uv0} nan {nan} tangents_ok {ok} layout {:08x} lod {:02x}",
                pr.material, pr.vertices.len(), pr.indices.len(), raw.vertex_layout_hash, raw.lod);
        }
    }
}
