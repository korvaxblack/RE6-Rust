//! Are LMT ids 252/253 (u0 rot + u1 pos, no skeleton bone) the right/left *hand* transforms in
//! model space? Compare with the posed globals of hand bones 8/9 (R) and 13/14 (L), IK off and on.
//! `cargo run --release --features bevy --example probe_attach -- <clip id> [weapon] [B]`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let id: usize = a[1].parse().unwrap();
    let w = a.get(2).and_then(|s| s.parse().ok()).and_then(weapon);
    let set = if a.get(3).is_some_and(|s| s == "B") { BankSet::B } else { BankSet::A };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&model.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let c = m.clip(set, id).unwrap();
    let idx = |bid: u8| model.bones.iter().position(|b| b.id == bid).unwrap();
    for f in [0.0, (c.frame_count / 2) as f32] {
        for ik in [false, true] {
            let pose = pose_at_opts(&c, &model, &rig.locals, &rig.parents, f, false, ik);
            let g = globals(&pose, &rig.parents);
            println!("frame {f} ik {ik}");
            for (lid, hand) in [(252u8, 9u8), (253, 14)] {
                let tr = |u| c.tracks.iter().find(|t| t.bone_id == lid && t.usage == u).and_then(|t| t.sample(f));
                let (Some(TrackValue::Quat([qw, qx, qy, qz])), Some(TrackValue::Vec3(p))) = (tr(0), tr(1)) else { println!("  {lid}: none"); continue };
                let q = Quat::from_xyzw(qx, qy, qz, qw).normalize();
                let (s, r, t) = g[idx(hand)].to_scale_rotation_translation();
                let _ = s;
                let ang = (q.inverse() * r).to_axis_angle();
                if lid == 252 {
                    let m = Mat4::from_rotation_translation(q, Vec3::from(p)).inverse();
                    let (_, _, l14) = g[idx(14)].to_scale_rotation_translation();
                    let (_, l13r, _) = g[idx(13)].to_scale_rotation_translation();
                    println!("  left socket 14 in weapon(252) frame: {:.1?}  left wrist X axis in weapon frame {:.2?}", m.transform_point3(l14), q.inverse() * (l13r * Vec3::X));
                }
                println!("  {lid} pos {:.1?} | bone {hand} pos {:.1?} dist {:.1} | rot diff {:.0} deg about {:.2?} | q*X {:.2?} boneR*X {:.2?}",
                    p, t, Vec3::from(p).distance(t), ang.1.to_degrees(), ang.0, q * Vec3::X, r * Vec3::X);
            }
        }
    }
}
