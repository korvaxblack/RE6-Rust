//! Right hand part (pl0001, root id 8 = wrist = socket 9 frame) posed with hand shape 2 (handgun
//! grip, reconstructed from `pl0000DmA` block 219 frame 0 like play.rs). Prints finger joint
//! positions and per-segment skinned vertex extents in the socket frame — where the gun grip must go.
use bevy::prelude::*;
use re6_archive::bevy_bridge::build_rig;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let block: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(219);
    let bank = std::env::args().nth(2).unwrap_or("DmA".into());
    let p = root.join("uPl00HandRightLeonUsa/data/chara/pl/pl0000/model/pl0001.mod");
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    let rig = build_rig(&m.bones);
    let lmt = Lmt::parse(&std::fs::read(root.join(format!("PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000{bank}.lmt"))).unwrap()).unwrap();
    let b = lmt.blocks.iter().find(|b| b.id == block).unwrap();
    let mut locals = rig.locals.clone();
    for (i, bone) in m.bones.iter().enumerate() {
        if i == 0 { locals[i] = Mat4::IDENTITY; continue }
        if let Some(t) = b.tracks.iter().find(|t| t.bone_id == bone.id && t.usage == 0) {
            if let Some(TrackValue::Quat([w, x, y, z])) = t.sample(0.0) {
                let (s, _, tr) = locals[i].to_scale_rotation_translation();
                locals[i] = Mat4::from_scale_rotation_translation(s, Quat::from_xyzw(x, y, z, w).normalize(), tr);
            }
        }
    }
    let mut g = vec![Mat4::IDENTITY; locals.len()];
    for i in 0..locals.len() { g[i] = match rig.parents[i] { Some(p) => g[p] * locals[i], None => locals[i] } }
    for (i, bone) in m.bones.iter().enumerate() { println!("joint id {:2} at {:6.1?}", bone.id, g[i].w_axis.truncate()) }
    let prims = m.decode(&d).unwrap();
    let mut ext: std::collections::BTreeMap<u8, ([f32; 3], [f32; 3])> = Default::default();
    for (dp, mp) in prims.iter().zip(&m.primitives) {
        if !mp.in_lod0() || mp.is_shadow_shell() { continue }
        for v in &dp.vertices {
            let mut pos = Vec3::ZERO;
            for k in 0..4 { let j = v.joints[k] as usize; pos += v.weights[k] * (g[j] * rig.inverse_bindposes[j]).transform_point3(Vec3::from(v.position)); }
            let j = v.joints[v.weights.iter().enumerate().fold(0, |b, (i, w)| if *w > v.weights[b] { i } else { b })] as usize;
            let e = ext.entry(m.bones[j].id).or_insert(([f32::MAX; 3], [f32::MIN; 3]));
            for k in 0..3 { e.0[k] = e.0[k].min(pos[k]); e.1[k] = e.1[k].max(pos[k]); }
        }
    }
    for (id, (lo, hi)) in ext { println!("seg {id:2} min {lo:6.1?} max {hi:6.1?}") }
}
