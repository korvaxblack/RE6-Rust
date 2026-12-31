use re6_archive::{model::Model, mrl::Material, stage::StageFiles};

fn main() {
    let (x, z, stage) = (645.0_f32, 1110.0_f32, "s1200");
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let files = StageFiles::discover(&root, stage);
    for path in &files.scenery {
        let data = std::fs::read(path).unwrap();
        let model = Model::parse(&data).unwrap();
        let mrl_path = path.with_extension("mrl");
        let material = Material::parse(&std::fs::read(mrl_path).unwrap()).unwrap();
        let decoded = model.decode(&data).unwrap();
        for (i, (primitive, mesh)) in model.primitives.iter().zip(&decoded).enumerate() {
            if !primitive.in_lod0() { continue; }
            let slot = model.material_ids.get(mesh.material as usize).copied().unwrap_or(0);
            let mat = material.materials.iter().find(|m| m.id_hash == slot);
            let tex: Vec<String> = mat.into_iter().flat_map(|m| m.texture_slots().filter_map(|(_, ti)| material.textures.get(ti))).map(|t| t.basename().to_owned()).collect();
            let selected = tex.iter().any(|t| { let t = t.to_ascii_lowercase(); t.contains("komono") || t.contains("gomi") });
            let (mut n, mut miny, mut maxy) = (0, f32::INFINITY, f32::NEG_INFINITY);
            for tri in mesh.indices.chunks_exact(3) {
                let v = [mesh.vertices[tri[0] as usize].position, mesh.vertices[tri[1] as usize].position, mesh.vertices[tri[2] as usize].position];
                let minx = v.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
                let maxx = v.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max);
                let minz = v.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
                let maxz = v.iter().map(|p| p[2]).fold(f32::NEG_INFINITY, f32::max);
                if minx > x + 45.0 || maxx < x - 45.0 || minz > z + 45.0 || maxz < z - 45.0 { continue; }
                let (ax, ay, az) = (v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]);
                let (bx, by, bz) = (v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]);
                let (nx, ny, nz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
                let norm = (nx * nx + ny * ny + nz * nz).sqrt();
                if norm == 0.0 || ny.abs() / norm >= 0.5 { continue; }
                n += 1;
                for p in v { miny = miny.min(p[1]); maxy = maxy.max(p[1]); }
            }
            if n > 0 { println!("{} prim {i} slot {} selected={selected} tris={n} y={miny:.1}..{maxy:.1} textures={tex:?}", path.file_name().unwrap().to_string_lossy(), mesh.material); }
        }
    }
}
