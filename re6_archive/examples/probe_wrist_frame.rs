//! Is the wrist (8/13) usage-0 rotation parent-local (as pose_at assumes) or an IK-frame / model
//! rotation like the attach tracks 252/253? Per clip/frame, spread of inv(X)*attach for X =
//! FK global wrist, raw wrist quat (model space), bone-3-frame wrist quat, bone-2-frame, root-frame.
//! `cargo run --release --features viewer --example probe_wrist_frame -- <weapon>`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;

fn spread(qs: &[Quat]) -> (Quat, f32, f32) {
    let r = qs[0];
    let mut acc = Vec4::ZERO;
    for q in qs { let v = Vec4::from(*q); acc += if v.dot(Vec4::from(r)) < 0.0 { -v } else { v }; }
    let m = Quat::from_vec4(acc).normalize();
    let d: Vec<f32> = qs.iter().map(|q| m.angle_between(*q).to_degrees()).collect();
    (m, d.iter().sum::<f32>() / d.len() as f32, d.iter().cloned().fold(0.0, f32::max))
}
fn quat(v: Option<TrackValue>) -> Option<Quat> {
    match v { Some(TrackValue::Quat([w, x, y, z])) => Some(Quat::from_xyzw(x, y, z, w).normalize()), _ => None }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&model.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let idx = |bid: u8| model.bones.iter().position(|b| b.id == bid).unwrap();
    let names = ["FK global wrist", "raw q (model)", "b3 * raw q", "b2 * raw q", "b0 * raw q", "elbow*raw (=FK)"];
    for (lid, wid) in [(252u8, 8u8), (253, 13)] {
        let mut per: Vec<Vec<Quat>> = vec![Vec::new(); names.len()];
        for set in [BankSet::A, BankSet::B] {
            for id in (0..400).step_by(2) {
                let Some(c) = m.clip(set, id) else { continue };
                let banks = match set { BankSet::A => &m.a, BankSet::B => &m.b };
                let from_weapon = banks[1..].iter().any(|l| l.blocks.iter().any(|b| b.id == (id | 1) && !b.tracks.is_empty()));
                if std::env::var("WEAPON_ONLY").is_ok() && !from_weapon { continue }
                let Some(at) = c.tracks.iter().find(|t| t.bone_id == lid && t.usage == 0) else { continue };
                let Some(wt) = c.tracks.iter().find(|t| t.bone_id == wid && t.usage == 0) else { continue };
                let live = c.tracks.iter().any(|t| t.bone_id == wid && t.usage == 1 && !t.frames.is_empty()
                    && t.frames.iter().any(|k| matches!(&k.value, TrackValue::Vec3(v) if Vec3::from_array(*v).length() > 1e-3)));
                if std::env::var("NO_TARGET").is_ok() == live { continue }
                let n = c.frame_count.max(1);
                for k in 0..4 {
                    let f = (n * k / 4) as f32;
                    let (Some(q), Some(r)) = (quat(at.sample(f)), quat(wt.sample(f))) else { continue };
                    let pose = pose_at_opts(&c, &model, &rig.locals, &rig.parents, f, false, true);
                    let g = globals(&pose, &rig.parents);
                    let rot = |i: usize| g[i].to_scale_rotation_translation().1;
                    let wi = idx(wid);
                    let x = [rot(wi), r, rot(idx(3)) * r, rot(idx(2)) * r, rot(0) * r, rot(rig.parents[wi].unwrap()) * r];
                    for (p, xi) in per.iter_mut().zip(x) { p.push(xi.inverse() * q); }
                }
            }
        }
        println!("== attach {lid} vs wrist {wid}: {} samples", per[0].len());
        for (nm, qs) in names.iter().zip(&per) {
            if qs.is_empty() { continue }
            let (mq, mean, max) = spread(qs);
            let (ax, an) = mq.to_axis_angle();
            println!("  {nm:18} spread mean {mean:6.1}° max {max:6.1}° | offset {:6.1}° about {:5.2?}", an.to_degrees(), ax);
        }
    }
}
