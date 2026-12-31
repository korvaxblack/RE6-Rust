// Is the toe (19/23) usage-0 rotation parent-local or model-space? Compare per frame:
//  A = angle(q_track, posed ankle_global * bindlocal_toe_rot)  (track read as model space vs. "no toe flex")
//  B = angle of the toe's local flex when q_track is used as the parent-local rotation (current viewer)
//  C = angle(q_track_as_global, ankle_global) -> implied toe flex if q is model space.
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, pose_layer};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let bi: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(78);
    let c = lmt.clip(bi).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    for (toe_id, ank_id) in [(19u8, 18u8), (23, 22)] {
        let toe = m.resolve_lmt_bone(toe_id).unwrap(); let ank = m.resolve_lmt_bone(ank_id).unwrap();
        let bind_toe = Quat::from_mat4(&rig.locals[toe]).normalize();
        let Some(tr) = c.tracks.iter().find(|t| t.bone_id == toe_id && t.usage == 0) else { continue };
        println!("toe {toe_id}: bind local rot {:?}", bind_toe);
        let (mut sa, mut sc, mut cnt) = (0.0f32, 0.0f32, 0);
        for f in (0..c.frame_count).step_by(3) {
            let pose = pose_layer(&c, &m, &rig.locals, &rig.parents, f as f32, false, true);
            let mut g = vec![Mat4::IDENTITY; n];
            for i in 0..n { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
            let ga = Quat::from_mat4(&g[ank]).normalize();
            let g0 = Quat::from_mat4(&g[0]).normalize();
            let gp = Quat::from_mat4(&g[m.resolve_lmt_bone(15).unwrap()]).normalize();
            let Some(TrackValue::Quat([w,x,y,z])) = tr.sample(f as f32) else { continue };
            let q = Quat::from_xyzw(x,y,z,w).normalize();
            let ang = |a: Quat, b: Quat| a.angle_between(b).to_degrees();
            let a_ = ang(q, ga * bind_toe);
            let b_ = ang(q, bind_toe);
            let in_root = ang(g0 * q, ga * bind_toe);
            let in_pelvis = ang(gp * q, ga * bind_toe);
            println!("  f{f:2} model-space-vs-noflex {a_:6.1}  local-flex-now {b_:6.1}  root-frame {in_root:6.1} pelvis-frame {in_pelvis:6.1}  ankle-global-pitch {:6.1}", ang(ga, Quat::from_mat4(&rig.locals[ank])));
            sa += a_; sc += b_; cnt += 1;
        }
        println!("  mean model-space residual {:.1}, mean local flex {:.1}", sa / cnt as f32, sc / cnt as f32);
    }
}
