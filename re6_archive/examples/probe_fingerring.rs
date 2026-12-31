//! Where do the grip-shaped right fingers sit relative to the LMT 252 attach frame (= weapon root
//! if mounted at 252 with GRIP=0)? FK the hand part model (pl0001, root = body bone 8) with the
//! DmA 219 finger rotations under the posed body, then express joint positions in the 252 frame.
//! `cargo run --release --features viewer --example probe_fingerring -- <weapon> [clip] [frame]`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let clip: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let f: f32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let body = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let hand = Model::parse(&std::fs::read(root.join("uPl00HandRightLeonUsa/data/chara/pl/pl0000/model/pl0001.mod")).unwrap()).unwrap();
    let dm = Lmt::parse(&std::fs::read(root.join("PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000DmA.lmt")).unwrap()).unwrap();
    let shape = dm.blocks.iter().find(|b| b.id == 219).unwrap();
    let rig = build_rig(&body.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let c = m.clip(BankSet::A, clip).unwrap();
    let pose = pose_at_opts(&c, &body, &rig.locals, &rig.parents, f, false, false);
    let g = globals(&pose, &rig.parents);
    let bi = |id: u8| body.bones.iter().position(|b| b.id == id).unwrap();
    let tr = |id: u8, u: u8| c.tracks.iter().find(|t| t.bone_id == id && t.usage == u).and_then(|t| t.sample(f));
    let (Some(TrackValue::Quat([qw, qx, qy, qz])), Some(TrackValue::Vec3(p))) = (tr(252, 0), tr(252, 1)) else { panic!("no 252") };
    let att = Mat4::from_rotation_translation(Quat::from_xyzw(qx, qy, qz, qw).normalize(), Vec3::from(p));
    let inv = att.inverse();
    // hand part FK
    let hr = build_rig(&hand.bones);
    let mut loc: Vec<Transform> = hr.locals.iter().map(|m| Transform::from_matrix(*m)).collect();
    for (i, b) in hand.bones.iter().enumerate() {
        if let Some(t) = shape.tracks.iter().find(|t| t.bone_id == b.id && t.usage == 0) {
            if let Some(TrackValue::Quat([w, x, y, z])) = t.sample(0.0) { loc[i].rotation = Quat::from_xyzw(x, y, z, w).normalize(); }
        }
    }
    let hg = globals(&loc, &hr.parents);
    let g8 = g[bi(8)];
    println!("bone 8 in 252 frame: {:.1?}  bone 9: {:.1?}", inv.transform_point3(g8.w_axis.truncate()), inv.transform_point3(g[bi(9)].w_axis.truncate()));
    let mut ring = Vec3::ZERO; let mut n = 0.0;
    for (i, b) in hand.bones.iter().enumerate() {
        let wp = g8 * hg[i];
        let q = inv.transform_point3(wp.w_axis.truncate());
        println!("  joint {:3} in 252: {:6.1?}", b.id, q);
        if [28, 29, 31, 32, 35, 36, 38, 39].contains(&b.id) { ring += q; n += 1.0; }
    }
    println!("finger ring centre (mid+tip of 4 fingers) in 252 frame: {:.1?}", ring / n);
}
