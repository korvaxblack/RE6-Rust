//! `probe_handik_solve <mod> <lmt|arc> <bank-substr>` — after `pose_at` (with hand IK), how far is
//! each wrist from its bone-3-frame target? Per clip: mean/max post-solve error, and the fraction of
//! frames where the target is beyond arm reach from the shoulder.
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, pose_at, HAND_IK_BONES, HAND_IK_FRAME_BONE};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let f3 = m.resolve_lmt_bone(HAND_IK_FRAME_BONE).unwrap();
    for (name, lmt) in re6_archive::lmt::load_banks(std::path::Path::new(&a[2])).unwrap() {
        let Ok(lmt) = lmt else { continue };
        if !name.contains(&a[3]) { continue; }
        let (mut worst, mut n) = (0.0f32, 0);
        for &ci in &lmt.clip_starts() {
            let c = lmt.clip(ci).unwrap();
            for t in c.tracks.iter().filter(|t| HAND_IK_BONES.contains(&t.bone_id) && t.usage == 1 && t.frames.len() >= 2) {
                let h = m.resolve_lmt_bone(t.bone_id).unwrap();
                let (el, sh) = (rig.parents[h].unwrap(), rig.parents[rig.parents[h].unwrap()].unwrap());
                let (mut sum, mut mx, mut far) = (0.0f32, 0.0f32, 0);
                for f in 0..c.frame_count {
                    let pose = pose_at(&c, &m, &rig.locals, &rig.parents, f as f32, false);
                    let mut g = vec![Mat4::IDENTITY; pose.len()];
                    for i in 0..pose.len() { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
                    let Some(TrackValue::Vec3(v)) = t.sample(f as f32) else { continue };
                    let tg = g[f3].transform_point3(Vec3::from_array(v));
                    let p = |i: usize| g[i].w_axis.truncate();
                    let e = p(h).distance(tg);
                    sum += e; mx = mx.max(e);
                    far += (tg.distance(p(sh)) > p(sh).distance(p(el)) + p(el).distance(p(h)) + 0.01) as usize;
                }
                n += 1; worst = worst.max(mx);
                if mx > 1.0 || std::env::var("VERBOSE").is_ok() {
                    println!("{name} block {:3} id{:2}: post-IK mean {:.2} max {:.2}  unreachable {}/{} frames", c.id, t.bone_id, sum / c.frame_count as f32, mx, far, c.frame_count);
                }
            }
        }
        println!("{name}: {n} hand track(s), worst post-IK wrist error {worst:.2}");
    }
}
