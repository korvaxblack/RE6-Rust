// Decode every scenery .mod in a directory; report primitive/vertex counts, decoded bbox vs header AABB.
use re6_archive::model::Model;
fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut v: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "mod")).collect();
    v.sort();
    for p in v {
        let d = std::fs::read(&p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let m = match Model::parse(&d) { Ok(m) => m, Err(e) => { println!("{name:32} PARSE ERR {e:?}"); continue } };
        match m.decode(&d) {
            Err(e) => {
                println!("{name:32} DECODE ERR {e:?}");
                for p in &m.primitives {
                    println!("  layout {:08x} stride {} verts {} indices {} offset {:#x}", p.vertex_layout_hash, p.block_size, p.vertex_count, p.index_count, p.vertex_offset);
                }
            },
            Ok(prims) => {
                let (mut mn, mut mx) = ([f32::MAX; 3], [f32::MIN; 3]);
                let mut nv = 0; let mut ni = 0;
                for pr in &prims { nv += pr.vertices.len(); ni += pr.indices.len();
                    for vx in &pr.vertices { for k in 0..3 { mn[k] = mn[k].min(vx.position[k]); mx[k] = mx[k].max(vx.position[k]); } } }
                let hashes: std::collections::BTreeSet<_> = m.primitives.iter().map(|p| format!("{:08x}/{}", p.vertex_layout_hash, p.block_size)).collect();
                println!("{name:32} prims {:3} v {:6} i {:7} dec [{:.0} {:.0} {:.0}]..[{:.0} {:.0} {:.0}] hdr [{:.0} {:.0} {:.0}]..[{:.0} {:.0} {:.0}] {:?}",
                    prims.len(), nv, ni, mn[0],mn[1],mn[2],mx[0],mx[1],mx[2],
                    m.header.aabb_min[0],m.header.aabb_min[1],m.header.aabb_min[2],m.header.aabb_max[0],m.header.aabb_max[1],m.header.aabb_max[2], hashes);
            }
        }
    }
}
