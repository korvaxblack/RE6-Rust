// Toe (ids 19/23) investigation: list bone hierarchy for the leg, which tracks a clip keys on the
// leg ids, and the toe local rotation (angle from bind) per frame, sampled from the clip.
use bevy::prelude::*;
use re6_archive::bevy_bridge::build_rig;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let bi: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(78);
    let rig = build_rig(&m.bones);
    let id_of = |i: usize| (0..=255u8).find(|&id| m.resolve_lmt_bone(id) == Some(i));
    for i in 0..m.bones.len() {
        let par = rig.parents[i];
        let chain: Vec<_> = { let mut v = vec![]; let mut p = Some(i); while let Some(q) = p { v.push(id_of(q)); p = rig.parents[q]; } v };
        let t = rig.locals[i].w_axis.truncate();
        println!("idx {i:2} id {:?} parent {:?} local_t {:6.2?} chain {:?}", id_of(i), par, t.to_array(), chain);
    }
    let c = lmt.clip(bi).unwrap();
    println!("clip {bi}: frames {}", c.frame_count);
    for t in &c.tracks {
        if [16u8,17,18,19,20,21,22,23].contains(&t.bone_id) || t.bone_id > 23 && t.bone_id < 60 {
            let s0 = t.sample(0.0);
            println!("  track id {} usage {} keys {} f0 {:?}", t.bone_id, t.usage, t.frames.len(), s0);
        }
    }
    for id in [19u8, 23, 18, 22] {
        let Some(idx) = m.resolve_lmt_bone(id) else { continue };
        let bq = Quat::from_mat4(&rig.locals[idx]).normalize();
        let Some(tr) = c.tracks.iter().find(|t| t.bone_id == id && matches!(t.usage, 0|3)) else { println!("id {id}: no rot"); continue };
        let mut line = format!("id {id} rot-from-bind deg:");
        for f in (0..c.frame_count).step_by(2) {
            if let Some(TrackValue::Quat([w,x,y,z])) = tr.sample(f as f32) {
                let q = Quat::from_xyzw(x,y,z,w).normalize();
                let d = bq.inverse() * q; let (ax, an) = d.to_axis_angle();
                line += &format!(" f{f}:{:.0}({:.1},{:.1},{:.1})", an.to_degrees(), ax.x, ax.y, ax.z);
            }
        }
        println!("{line}");
    }
}
