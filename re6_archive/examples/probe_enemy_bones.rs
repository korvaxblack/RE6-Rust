use re6_archive::{bevy_bridge::build_rig, model::Model};
fn main() {
    let m = Model::parse(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    for (i, b) in m.bones.iter().enumerate() {
        let t = rig.locals[i].to_cols_array_2d();
        println!("bone {i:2} parent {:?} ty {:.1} remap_ids {:?}", rig.parents[i], t[3][1],
            (0..=255u8).filter(|&id| m.resolve_lmt_bone(id) == Some(i)).collect::<Vec<_>>());
    }
}
