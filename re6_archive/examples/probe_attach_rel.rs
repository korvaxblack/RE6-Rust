//! Weapon attach frame (LMT 252 = right, 253 = left) expressed in the hand bone's frame (9 / 14),
//! across clips: if constant, the game's attach is `hand * const`; prints the rotation as weapon
//! axes in hand space and the translation offset.
//! `cargo run --release --features viewer --example probe_attach_rel -- <weapon> <clip ids...>`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a[1].parse().ok().and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&model.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let idx = |bid: u8| model.bones.iter().position(|b| b.id == bid).unwrap();
    for set in [BankSet::A, BankSet::B] {
        for id in a[2..].iter().filter_map(|s| s.parse::<usize>().ok()) {
            let Some(c) = m.clip(set, id) else { continue };
            for f in [0.0, (c.frame_count / 2) as f32] {
                let pose = pose_at_opts(&c, &model, &rig.locals, &rig.parents, f, false, false);
                let g = globals(&pose, &rig.parents);
                for (lid, hand) in [(252u8, 9u8), (253, 14)] {
                    let tr = |u| c.tracks.iter().find(|t| t.bone_id == lid && t.usage == u).and_then(|t| t.sample(f));
                    let (Some(TrackValue::Quat([qw, qx, qy, qz])), Some(TrackValue::Vec3(p))) = (tr(0), tr(1)) else { continue };
                    let wm = Mat4::from_rotation_translation(Quat::from_xyzw(qx, qy, qz, qw).normalize(), Vec3::from(p));
                    let rel = g[idx(hand)].inverse() * wm;
                    let (_, r, t) = rel.to_scale_rotation_translation();
                    let (ax, an) = r.to_axis_angle();
                    println!("{set:?} clip {id:3} f{f:5.1} {lid}→{hand}: t {:5.1?} rot {:6.1}° about {:5.2?} | wX {:5.2?} wZ {:5.2?}",
                        t, an.to_degrees(), ax, r * Vec3::X, r * Vec3::Z);
                }
            }
        }
    }
}
