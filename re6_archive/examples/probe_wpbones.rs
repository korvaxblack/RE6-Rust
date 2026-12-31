//! `probe_wpbones <mod>`: bone id, parent id, composed mesh-space bind position (build_rig).
use re6_archive::bevy_bridge::build_rig;
use re6_archive::model::Model;
fn main() {
    let m = Model::parse(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let r = build_rig(&m.bones);
    for (b, ib) in m.bones.iter().zip(&r.inverse_bindposes) {
        let g = ib.inverse();
        println!("bone {} parent {} pos {:.2?} rot {:.3?}", b.id, b.parent, g.w_axis.truncate(), g.to_scale_rotation_translation().1);
    }
}
