//! Which frame is the LMT attach rotation (252 right / 253 left) expressed in? For every clip/frame
//! of a weapon moveset, compares the attach quaternion against the posed hand socket (9 / 14) under
//! several hypotheses and prints the spread of `inv(hand) * attach` (0° spread = a constant
//! hand→weapon offset, i.e. the hypothesis explains the data).
//! `cargo run --release --features viewer --example probe_attach_fit -- <weapon>`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;

fn spread(qs: &[Quat]) -> (Quat, f32, f32) {
    // Sign-aligned average, then mean/max angular distance to it.
    let r = qs[0];
    let mut acc = Vec4::ZERO;
    for q in qs { let v = Vec4::from(*q); acc += if v.dot(Vec4::from(r)) < 0.0 { -v } else { v }; }
    let m = Quat::from_vec4(acc).normalize();
    let d: Vec<f32> = qs.iter().map(|q| m.angle_between(*q).to_degrees()).collect();
    (m, d.iter().sum::<f32>() / d.len() as f32, d.iter().cloned().fold(0.0, f32::max))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&model.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let idx = |bid: u8| model.bones.iter().position(|b| b.id == bid).unwrap();
    let names = ["inv(hand)*q", "inv(hand)*conj(q)", "inv(hand)*(b3*q)", "inv(forearm)*q", "q vs hand LOCAL"];
    for (lid, hand) in [(252u8, 9u8), (253, 14)] {
        let mut per: Vec<Vec<Quat>> = vec![Vec::new(); names.len()];
        let mut clips = 0;
        for set in [BankSet::A, BankSet::B] {
            for id in (0..400).step_by(2) {
                let Some(c) = m.clip(set, id) else { continue };
                // WEAPON_ONLY=1: only clips whose upper layer comes from a weapon stance bank.
                let banks = match set { BankSet::A => &m.a, BankSet::B => &m.b };
                let from_weapon = banks[1..].iter().any(|l| l.blocks.iter().any(|b| b.id == (id | 1) && !b.tracks.is_empty()));
                if std::env::var("WEAPON_ONLY").is_ok() && !from_weapon { continue }
                let Some(rt) = c.tracks.iter().find(|t| t.bone_id == lid && t.usage == 0) else { continue };
                clips += 1;
                let n = c.frame_count.max(1);
                for k in 0..4 {
                    let f = (n * k / 4) as f32;
                    let Some(TrackValue::Quat([qw, qx, qy, qz])) = rt.sample(f) else { continue };
                    let q = Quat::from_xyzw(qx, qy, qz, qw).normalize();
                    let pose = pose_at_opts(&c, &model, &rig.locals, &rig.parents, f, false, true);
                    let g = globals(&pose, &rig.parents);
                    let rot = |i: usize| g[i].to_scale_rotation_translation().1;
                    let h = rot(idx(hand));
                    per[0].push(h.inverse() * q);
                    per[1].push(h.inverse() * q.inverse());
                    per[2].push(h.inverse() * rot(idx(3)) * q);
                    per[3].push(rot(idx(hand - 2)).inverse() * q);
                    per[4].push(pose[idx(hand - 1)].rotation.inverse() * q);
                }
            }
        }
        println!("== {lid} vs socket {hand}: {clips} clips, {} samples", per[0].len());
        for (nm, qs) in names.iter().zip(&per) {
            if qs.is_empty() { continue }
            let (mq, mean, max) = spread(qs);
            let (ax, an) = mq.to_axis_angle();
            println!("  {nm:22} spread mean {mean:6.1}° max {max:6.1}° | mean offset {:6.1}° about {:5.2?}", an.to_degrees(), ax);
        }
    }
}
