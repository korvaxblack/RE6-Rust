//! Weapon mesh layout: per LOD0 primitive, material + bounds in model (bind) space, plus bone
//! bind positions — to see where grip / forend / muzzle sit relative to root bone 0.
//! `cargo run --release --example probe_wpbounds -- <wpNNNN.mod>`
use re6_archive::model::Model;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    for b in &m.bones { println!("bone {:3} parent {:3} abs-from-root {:.1?}", b.id, b.parent, b.local[3]); }
    for (i, (pr, mp)) in m.decode(&d).unwrap().iter().zip(&m.primitives).enumerate() {
        if !mp.in_lod0() || mp.is_shadow_shell() { continue; }
        let mut lo = [f32::MAX; 3]; let mut hi = [f32::MIN; 3];
        for v in &pr.vertices { for k in 0..3 { lo[k] = lo[k].min(v.position[k]); hi[k] = hi[k].max(v.position[k]); } }
        let mut ids: Vec<u8> = pr.vertices.iter().flat_map(|v| (0..4).filter(|&k| v.weights[k] > 0.0).map(|k| m.bones[v.joints[k] as usize].id).collect::<Vec<_>>()).collect();
        ids.sort(); ids.dedup();
        let low: Vec<f32> = pr.vertices.iter().filter(|v| v.position[2] < lo[2] + 4.0).map(|v| v.position[0]).collect();
        let lx = (low.iter().cloned().fold(f32::MAX, f32::min), low.iter().cloned().fold(f32::MIN, f32::max));
        let mut prof = String::new();
        for x in (lo[0] as i32 / 5 * 5..=hi[0] as i32).step_by(5) {
            let zs: Vec<f32> = pr.vertices.iter().filter(|v| (v.position[0] - x as f32).abs() < 2.5).map(|v| v.position[2]).collect();
            if !zs.is_empty() { prof += &format!(" {x}:{:.0}/{:.0}", zs.iter().cloned().fold(f32::MAX, f32::min), zs.iter().cloned().fold(f32::MIN, f32::max)); }
        }
        println!("   z profile (x:zmin/zmax){prof}");
        println!("   lowest-4cm verts x {:.1?}", lx);
        println!("prim {i:2} mat {:2} verts {:4} x {:6.1}..{:6.1} y {:5.1}..{:5.1} z {:6.1}..{:6.1} bones {ids:?}", pr.material, pr.vertices.len(), lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]);
    }
}
