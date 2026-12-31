// Hypothesis: stored `absolute` bone matrices are inverse binds expressed against the NORMALIZED
// (raw int16 / 32767) vertex space, i.e. absolute[i] = bind[i]^-1 * D, where D is the single
// dequantization affine. Then world_from_locals[i] * absolute[i] must be the SAME matrix D for
// every bone. Print it per bone and the max deviation.
//   cargo run --example probe_dequant --features bevy -- <model.mod>...
use bevy::math::Mat4;
use re6_archive::bevy_bridge::{bone_matrix, build_rig};
use re6_archive::model::Model;
fn main() {
    for md in std::env::args().skip(1) {
        let d = std::fs::read(&md).unwrap();
        let m = Model::parse(&d).unwrap();
        let n = m.bones.len();
        if n == 0 { continue; }
        let rig = build_rig(&m.bones);
        let world: Vec<Mat4> = rig.inverse_bindposes.iter().map(|ib| ib.inverse()).collect();
        let d0 = world[0] * bone_matrix(&m.bones[0].absolute);
        let mut dev = 0f32;
        for i in 0..n {
            let di = world[i] * bone_matrix(&m.bones[i].absolute);
            let e = (di - d0).to_cols_array().iter().fold(0f32, |a, x| a.max(x.abs()));
            dev = dev.max(e);
        }
        println!("{md}\n  bones={n} D0={:?}\n  max |D_i - D_0| = {dev}", d0.to_cols_array());
        println!("  aabb_min={:?} aabb_max={:?}", m.header.aabb_min, m.header.aabb_max);
    }
}
