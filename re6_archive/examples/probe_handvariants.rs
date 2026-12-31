//! Body hand-variant meshes: for each skin-material primitive print bounds centre, the set of
//! bone ids it is weighted to, and a geometry hash so pose variants can be told apart.
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let mat: u16 = std::env::args().nth(2).map_or(4, |s| s.parse().unwrap());
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    for (i, (pr, mp)) in m.decode(&d).unwrap().iter().zip(&m.primitives).enumerate() {
        if pr.material != mat || mp.is_shadow_shell() { continue; }
        let n = pr.vertices.len() as f32;
        let c = (0..3).map(|k| pr.vertices.iter().map(|v| v.position[k]).sum::<f32>() / n).map(|x| x.round()).collect::<Vec<_>>();
        let mut ids: Vec<u8> = pr.vertices.iter().flat_map(|v| (0..4).filter(|&k| v.weights[k] > 0.0).map(|k| m.bones[v.joints[k] as usize].id).collect::<Vec<_>>()).collect();
        ids.sort(); ids.dedup();
        let h = pr.vertices.iter().fold(0u64, |h, v| v.position.iter().fold(h, |h, x| h.wrapping_mul(31).wrapping_add(x.to_bits() as u64)));
        println!("prim {i:3} lod {:02x} id {:3} verts {:4} centre {c:?} bone ids {ids:?} hash {h:016x}", mp.lod, mp.id, pr.vertices.len());
    }
}
