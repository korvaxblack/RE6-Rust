use re6_archive::{collision::CollisionWorld, model::Model, stage::StageFiles};

fn main() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let files = StageFiles::discover(&root, "s1200");
    let path = files.scenery.iter().find(|p| p.file_name().is_some_and(|n| n == "s1200_a00komono.mod")).unwrap();
    let data = std::fs::read(path).unwrap();
    let model = Model::parse(&data).unwrap();
    let meshes = model.decode(&data).unwrap();
    let mesh = &meshes[42];
    let tris = mesh.indices.chunks_exact(3).map(|t| [
        mesh.vertices[t[0] as usize].position,
        mesh.vertices[t[1] as usize].position,
        mesh.vertices[t[2] as usize].position,
    ]).collect();
    let world = CollisionWorld::from_tris(tris);
    println!("prim42 wall triangles: {}", world.triangle_count());
    for (name, from, to) in [
        ("approach from -X", [560.0, 130.0, 1109.0], [660.0, 130.0, 1109.0]),
        ("exit toward +X from inside", [643.0, 130.0, 1109.0], [693.0, 130.0, 1109.0]),
        ("exit toward -X from inside", [643.0, 130.0, 1109.0], [593.0, 130.0, 1109.0]),
    ] {
        match world.wall(from, to) {
            Some((t, n)) => {
                let mv = [to[0] - from[0], 0.0, to[2] - from[2]];
                let projected = [mv[0] - n[0] * (mv[0] * n[0] + mv[2] * n[2]), 0.0,
                                 mv[2] - n[2] * (mv[0] * n[0] + mv[2] * n[2])];
                println!("{name}: hit t={t:.3} normal={n:?}, wall-slide projected move={projected:?}");
            }
            None => println!("{name}: no hit"),
        }
    }
}
