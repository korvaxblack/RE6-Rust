// IK hypothesis test: the lower layer has no knee (id 17/21) rotation tracks but carries usage-1
// position tracks on ids 19/23. Compare that value to the FK-posed leg chain each frame: if it is a
// model-space foot target, |target - hip| must stay <= thigh+shin and track the posed foot.
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, pose_at};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let bi: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
    let c = lmt.clip(bi).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    let idx = |id: u8| m.resolve_lmt_bone(id).unwrap();
    for (side, ids) in [("L", [16u8, 17, 18, 19]), ("R", [20, 21, 22, 23])] {
        let [hip, knee, ank, toe] = ids.map(idx);
        let tgt = c.tracks.iter().find(|t| t.bone_id == ids[3] && t.usage == 1).unwrap();
        let bind_g = |i: usize| { let mut g = rig.locals[i]; let mut p = rig.parents[i]; while let Some(q) = p { g = rig.locals[q] * g; p = rig.parents[q]; } g.w_axis.truncate() };
        let (l1, l2) = (bind_g(hip).distance(bind_g(knee)), bind_g(knee).distance(bind_g(ank)));
        println!("{side}: thigh {l1:.1} shin {l2:.1} reach {:.1}; bind ank {:?} toe {:?}", l1 + l2, bind_g(ank), bind_g(toe));
        for f in (0..=c.frame_count).step_by(15) {
            let pose = pose_at(&c, &m, &rig.locals, &rig.parents, f as f32, false);
            let mut g = vec![Mat4::IDENTITY; n];
            for i in 0..n { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
            let p = |i: usize| g[i].w_axis.truncate();
            let Some(TrackValue::Vec3(t)) = tgt.sample(f as f32) else { continue };
            let t = Vec3::from_array(t);
            let root_inv = g[0].inverse();
            // Knee direction: offset of the knee from the hip-ankle line vs pelvis forward (+Z bind).
            let (h, k, an) = (p(hip), p(knee), p(ank));
            let ax = (an - h).normalize(); let off = (k - h) - ax * (k - h).dot(ax);
            let fwd = Quat::from_mat4(&g[idx(15)]).normalize() * Vec3::Z;
            println!("        knee bend {:5.1}° offset {:5.1} fwd·off {:+.2}", 180.0 - (h - k).angle_between(an - k).to_degrees(), off.length(), fwd.dot(off.normalize_or_zero()));
            println!("  f{f:3} tgt {:5.1?} | hip {:5.1?} ank {:5.1?} toe {:5.1?} | |tgt-hip|={:5.1} |toe-hip|={:5.1} |tgt-toe|={:5.1}  tgt_in_root={:5.1?}",
                t.to_array(), p(hip).to_array(), p(ank).to_array(), p(toe).to_array(), t.distance(p(hip)), p(toe).distance(p(hip)), t.distance(p(toe)), root_inv.transform_point3(t).to_array());
        }
    }
    let root = c.tracks.iter().filter(|t| t.bone_id == 0 || t.bone_id == 255).map(|t| (t.bone_id, t.usage, t.frames.len(), t.sample(0.0), t.sample(c.frame_count as f32))).collect::<Vec<_>>();
    println!("root tracks: {root:?}");
}
