use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::bevy_bridge::build_rig;
use bevy::math::{Mat4, Vec3};
use bevy::prelude::Transform;
fn main() {
    let md = std::env::args().nth(1).unwrap();
    let lm = std::env::args().nth(2).unwrap();
    let m = Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&lm).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    // bind world
    let mut bw = vec![Mat4::IDENTITY; rig.locals.len()];
    for j in 0..rig.locals.len(){ bw[j]=match rig.parents[j]{Some(p) if p<j=>bw[p]*rig.locals[j],_=>rig.locals[j]};}
    let binds: Vec<Transform> = rig.locals.iter().map(|x| Transform::from_matrix(*x)).collect();
    let block = lmt.blocks.iter().find(|b| !b.tracks.is_empty()).unwrap();

    for tr in &block.tracks {
        if tr.usage==1 {
            let i = m.resolve_lmt_bone(tr.bone_id).unwrap();
            let par = rig.parents[i];
            let pinv = par.map(|p| bw[p].inverse()).unwrap_or(Mat4::IDENTITY);
            println!("--- bone_id{} idx{} parent{:?} bind_local_trans={:?}", tr.bone_id, i, par, binds[i].translation);
            for f in [0.0f32,10.0,11.0,30.0,60.0] {
                if let Some(TrackValue::Vec3(v))=tr.sample(f) {
                    // interpret v as model-space, convert to parent-local via parent BIND world
                    let local = pinv.transform_point3(Vec3::from_array(v));
                    println!("  f={:4}: raw_v=({:+7.2},{:+7.2},{:+7.2})  as_modelspace->parentlocal=({:+7.2},{:+7.2},{:+7.2})",
                        f, v[0],v[1],v[2], local.x,local.y,local.z);
                }
            }
        }
    }
}
