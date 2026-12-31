//! For a part model (head/hand), test the hypothesis that its `absolute` matrices are
//! `bind⁻¹ · D` against the BODY's bind globals: D = body_global(id) · absolute(id) for every bone id
//! shared with the body should be one identical [scale·I | bias]. Also compares root locals.
use bevy::math::Mat4;
use re6_archive::{bevy_bridge::{bone_matrix, build_rig}, model::Model};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let bd = std::fs::read(&a[0]).unwrap();
    let body = Model::parse(&bd).unwrap();
    let rig = build_rig(&body.bones);
    let bglob: Vec<Mat4> = rig.inverse_bindposes.iter().map(|m| m.inverse()).collect();
    for p in &a[1..] {
        let d = std::fs::read(p).unwrap();
        let m = Model::parse(&d).unwrap();
        println!("== {p}\n header aabb {:?}..{:?} dequant {:?}", m.header.aabb_min, m.header.aabb_max, m.position_dequant());
        let prig = build_rig(&m.bones);
        let pglob: Vec<Mat4> = prig.inverse_bindposes.iter().map(|x| x.inverse()).collect();
        for (i, b) in m.bones.iter().enumerate() {
            let Some(j) = body.bones.iter().position(|x| x.id == b.id) else { continue };
            let dm = bglob[j] * bone_matrix(&b.absolute);
            let s = (dm.x_axis.x + dm.y_axis.y + dm.z_axis.z) / 3.0;
            let off = (dm.x_axis.y.abs() + dm.x_axis.z.abs() + dm.y_axis.x.abs()).max(0.0);
            let lsame = (bone_matrix(&b.local) - bone_matrix(&body.bones[j].local)).abs_diff_eq(Mat4::ZERO, 1e-3);
            println!("  id {:3}: D scale {s:.3} offdiag {off:.4} bias {:?} | local==body {lsame} | part-own global t {:?} body global t {:?}",
                b.id, dm.w_axis.truncate(), pglob[i].w_axis.truncate(), bglob[j].w_axis.truncate());
        }
    }
}
