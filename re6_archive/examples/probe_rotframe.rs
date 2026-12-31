// Is pose_at's "replace bind-local rotation with the track quaternion" valid? Only if the LMT
// rotation track is the FULL parent-relative local rotation in the SAME basis as the bind local.
// Test: at the clip's first frame, compare each animated bone's track quaternion to the rotation
// extracted from its bind LOCAL matrix. If they match (angle~0), replacement is correct and frame0
// == bind. If every bone is off by a similar large angle, the track is in a different basis (e.g.
// a delta, or relative to absolute/identity) -> that's the distortion, not any index issue.
use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::bevy_bridge::{build_rig, bone_matrix};
use bevy::math::Quat;
fn main(){
    let md=std::env::args().nth(1).unwrap(); let lp=std::env::args().nth(2).unwrap();
    let m=Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt=Lmt::parse(&std::fs::read(&lp).unwrap()).unwrap();
    let _rig=build_rig(&m.bones);
    let block=lmt.blocks.iter().find(|b|!b.tracks.is_empty()).unwrap();
    println!("bone_id idx | bindlocal_quat(wxyz)        track_f0_quat(wxyz)         angle_between(deg)");
    let mut angs=vec![];
    for tr in &block.tracks {
        if !(tr.usage==0||tr.usage==3){continue;}
        let Some(idx)=m.resolve_lmt_bone(tr.bone_id) else {continue};
        let bl=bone_matrix(&m.bones[idx].local);
        let (_,rb,_)=bl.to_scale_rotation_translation();
        let Some(TrackValue::Quat([w,x,y,z]))=tr.sample(0.0) else {continue};
        let qt=Quat::from_xyzw(x,y,z,w).normalize();
        // angle between bind rot and track rot
        let d=rb.normalize().dot(qt).abs().clamp(-1.0,1.0);
        let ang=2.0*d.acos().to_degrees();
        angs.push(ang);
        println!("{:7} {:3} | ({:+.3},{:+.3},{:+.3},{:+.3})  ({:+.3},{:+.3},{:+.3},{:+.3})  {:7.1}",
            tr.bone_id, idx, rb.w,rb.x,rb.y,rb.z, qt.w,qt.x,qt.y,qt.z, ang);
    }
    let mean=angs.iter().sum::<f32>()/angs.len().max(1) as f32;
    println!("\nmean angle(bind vs track@f0) = {:.1} deg over {} tracks", mean, angs.len());
    println!("~0 => track IS the bind local rotation (replacement correct, frame0==bind).");
    println!(">~30 uniformly => track is in a DIFFERENT basis; replacing bind rot warps the pose.");
}
