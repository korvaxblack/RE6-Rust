// Native three-bone leg IK reconstruction (uCnsLimbIK mType 0x1d, FUN_00642e60):
//   toe_global  = R(q_toe track)            (mEffBaseNo = 0xff -> model space)
//   toe_pos     = toe usage-1 target         (model space)
//   ankle_global= toe_global * R(q_ankle)    (ankle track rotation is relative to the TOE)
//   ankle_pos   = toe_pos - ankle_global * toe_bind_offset
// Compare with the viewer's current pose (FK foot + leg IK).
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, pose_layer};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn q_at(c: &re6_archive::lmt::AnimBlock, id: u8, u: u8, f: f32) -> Option<Quat> {
    let t = c.tracks.iter().find(|t| t.bone_id == id && t.usage == u)?;
    match t.sample(f)? { TrackValue::Quat([w,x,y,z]) => Some(Quat::from_xyzw(x,y,z,w).normalize()), _ => None }
}
fn v_at(c: &re6_archive::lmt::AnimBlock, id: u8, u: u8, f: f32) -> Option<Vec3> {
    let t = c.tracks.iter().find(|t| t.bone_id == id && t.usage == u)?;
    match t.sample(f)? { TrackValue::Vec3(p) => Some(Vec3::from_array(p)), _ => None }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let bi: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(78);
    let c = lmt.clip(bi).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    let ang = |a: Quat, b: Quat| a.angle_between(b).to_degrees();
    for (toe_id, ank_id, hip_id) in [(19u8, 18u8, 16u8), (23, 22, 20)] {
        let toe = m.resolve_lmt_bone(toe_id).unwrap(); let ank = m.resolve_lmt_bone(ank_id).unwrap();
        let hip = m.resolve_lmt_bone(hip_id).unwrap();
        let off = rig.locals[toe].w_axis.truncate();
        println!("leg toe {toe_id}: bind ankle local rot {:?} toe off {off:?}", Quat::from_mat4(&rig.locals[ank]));
        let (mut s_reach, mut s_dpos, mut s_drot, mut s_flexn, mut s_flexv, mut k) = (0f32,0f32,0f32,0f32,0f32,0);
        for f in (0..c.frame_count).step_by(3) {
            let ff = f as f32;
            let (Some(qt), Some(qa), Some(tp)) = (q_at(&c,toe_id,0,ff), q_at(&c,ank_id,0,ff), v_at(&c,toe_id,1,ff)) else { continue };
            let pose = pose_layer(&c, &m, &rig.locals, &rig.parents, ff, false, true);
            let mut g = vec![Mat4::IDENTITY; n];
            for i in 0..n { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
            let ag = qt * qa;
            let ap = tp - ag * off;
            let hp = g[hip].w_axis.truncate();
            let va = g[ank].w_axis.truncate();
            let vrot = Quat::from_mat4(&g[ank]).normalize();
            let vtoe = Quat::from_mat4(&g[toe]).normalize();
            let reach = hp.distance(ap);
            let flex_native = ang(qa, Quat::IDENTITY);
            let flex_view = ang(vtoe, vrot);
            println!("  f{f:2} reach {reach:6.1}/84.5  native-ankle vs viewer: dpos {:5.1} drot {:5.1}  toe-flex native {flex_native:5.1} viewer {flex_view:5.1}",
                ap.distance(va), ang(ag, vrot));
            s_reach += reach; s_dpos += ap.distance(va); s_drot += ang(ag, vrot); s_flexn += flex_native; s_flexv += flex_view; k += 1;
        }
        let k = k as f32;
        println!("  mean reach {:.1} dpos {:.1} drot {:.1} flex native {:.1} viewer {:.1}", s_reach/k, s_dpos/k, s_drot/k, s_flexn/k, s_flexv/k);
    }
}
