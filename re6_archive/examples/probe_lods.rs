// Per-primitive: LOD mask, layout, marker, material, and how much of its geometry coincides with
// textured (UV-carrying) primitives — UV-less meshes that sit on textured ones are shadow/proxy shells.
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    let dec = m.decode(&d).unwrap();
    let has_uv = |i: usize| { let v = &dec[i].vertices; v.iter().any(|x| x.uv != v[0].uv) && v.iter().all(|x| x.uv.iter().all(|f| f.is_finite())) };
    let key = |q: [f32; 3]| [(q[0] / 2.0).round() as i32, (q[1] / 2.0).round() as i32, (q[2] / 2.0).round() as i32];
    let mut grid = std::collections::HashSet::new();
    for i in 0..dec.len() { if has_uv(i) && m.primitives[i].lod & 1 == 1 { for v in &dec[i].vertices { grid.insert(key(v.position)); } } }
    for (i, pr) in m.primitives.iter().enumerate() {
        let on = dec[i].vertices.iter().filter(|v| grid.contains(&key(v.position))).count() as f32 / dec[i].vertices.len() as f32;
        println!("prim {i:3} lod {:02x} marker {:04x} layout {:08x} mat {} verts {:5} uv {} on_lod0_textured {:.2} tail {:02x?}",
            pr.lod, pr.marker, pr.vertex_layout_hash, pr.material_index(), pr.vertex_count, has_uv(i), on, &pr._tail[..8]);
    }
}
