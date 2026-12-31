//! Fits hand-part finger rotations to one of the body's pre-posed hand meshes.
//!
//! The exe shows hand shapes as body mesh *parts*: `FUN_00a66f10` maps shape id → part bit via
//! `0x176c908` (right) / `0x176c960` (left) and sets it in the player's part mask `+0x134`
//! (`FUN_00a66dc0` clears the others and hides the finger-boned hand part). The viewer animates the
//! hand parts (`pl0x01/pl0x02`) instead, so each shape needs finger rotations; this probe recovers
//! them from the part mesh (wrist-local, chamfer-distance coordinate descent).
//!
//! `probe_handfit <body.mod> <hand.mod> <part id> [lmt block]` — `lmt`/`block` seed the pose
//! (e.g. `pl0000DmA.lmt 219`); prints the bind/seed/fit error and the fitted locals as Rust.
use bevy::math::{Mat4, Quat, Vec3};
use re6_archive::bevy_bridge::{bone_matrix, build_rig};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let load = |p: &str| {
        let d = std::fs::read(p).unwrap();
        let m = Model::parse(&d).unwrap();
        let dec = m.decode(&d).unwrap();
        (m, dec)
    };
    let (body, bdec) = load(&a[1]);
    let (hand, hdec) = load(&a[2]);
    let part: u8 = a[3].parse().unwrap();
    let (pi, _) = body.primitives.iter().enumerate().find(|(_, p)| p.id == part).expect("part");
    let tv = &bdec[pi].vertices;
    let bj = tv[0].joints[0] as usize;
    let wrist = hand.bones[0].id;
    // Mesh-space binds come from the composed stored locals (`build_rig`), not `absolute`.
    let bbind: Vec<Mat4> = build_rig(&body.bones).inverse_bindposes.iter().map(|m| m.inverse()).collect();
    let hbind: Vec<Mat4> = build_rig(&hand.bones).inverse_bindposes.iter().map(|m| m.inverse()).collect();
    let (bw, hw) = (bbind[bj], hbind[0]);
    eprintln!("target part {part}: body joint idx {bj} id {} | hand wrist id {wrist}", body.bones[bj].id);
    // Target in the hand part's model space (wrist frames aligned).
    let to_hand = hw * bw.inverse();
    let target: Vec<Vec3> = tv.iter().map(|v| to_hand.transform_point3(Vec3::from(v.position))).collect();
    let hv = &hdec[0].vertices;
    let n = hand.bones.len();
    let parent: Vec<Option<usize>> = hand.bones.iter().map(|b| (b.parent != 0xff).then_some(b.parent as usize)).collect();
    let local: Vec<Mat4> = hand.bones.iter().map(|b| bone_matrix(&b.local)).collect();
    let inv_bind: Vec<Mat4> = hbind.iter().map(|m| m.inverse()).collect();
    let bind_rot: Vec<Quat> = local.iter().map(|m| m.to_scale_rotation_translation().1).collect();
    let skin = |rot: &[Quat]| -> Vec<Vec3> {
        let mut g = vec![Mat4::IDENTITY; n];
        for i in 0..n {
            let (s, _, t) = local[i].to_scale_rotation_translation();
            let l = Mat4::from_scale_rotation_translation(s, rot[i], t);
            g[i] = match parent[i] { Some(p) => g[p] * l, None => l };
        }
        let sk: Vec<Mat4> = (0..n).map(|i| g[i] * inv_bind[i]).collect();
        hv.iter()
            .map(|v| {
                let p = Vec3::from(v.position);
                (0..4).filter(|&k| v.weights[k] > 0.0).map(|k| sk[v.joints[k] as usize].transform_point3(p) * v.weights[k]).sum()
            })
            .collect()
    };
    let near = |a: &[Vec3], b: &[Vec3]| -> (f32, f32) {
        let d: Vec<f32> = a.iter().map(|x| b.iter().map(|y| x.distance_squared(*y)).fold(f32::MAX, f32::min).sqrt()).collect();
        (d.iter().sum::<f32>() / d.len() as f32, d.iter().copied().fold(0.0, f32::max))
    };
    let score = |rot: &[Quat]| {
        let s = skin(rot);
        let (m1, x1) = near(&s, &target);
        let (m2, x2) = near(&target, &s);
        (m1 + m2, x1.max(x2))
    };
    let mut rot = bind_rot.clone();
    eprintln!("bind: chamfer {:.3?}", score(&rot));
    if a.len() > 5 {
        let l = Lmt::parse(&std::fs::read(&a[4]).unwrap()).unwrap();
        let blk: usize = a[5].parse().unwrap();
        let b = l.blocks.iter().find(|b| b.id == blk).expect("block");
        for (i, hb) in hand.bones.iter().enumerate().skip(1) {
            if let Some(Some(TrackValue::Quat([w, x, y, z]))) = b.tracks.iter().find(|t| t.bone_id == hb.id && t.usage == 0).map(|t| t.sample(0.0)) {
                rot[i] = Quat::from_xyzw(x, y, z, w).normalize();
            }
        }
        eprintln!("seed {} {}: chamfer {:.3?}", a[4], blk, score(&rot));
    }
    let mut best = score(&rot).0;
    let steps: &[f32] = if std::env::var("NOFIT").is_ok() { &[] } else { &[0.2, 0.1, 0.05, 0.025, 0.0125] };
    for &step in steps {
        loop {
            let before = best;
            for i in 1..n {
                for ax in [Vec3::X, Vec3::Y, Vec3::Z] {
                    for sgn in [1.0, -1.0] {
                        let keep = rot[i];
                        rot[i] = (keep * Quat::from_axis_angle(ax, sgn * step)).normalize();
                        let s = score(&rot).0;
                        if s < best { best = s } else { rot[i] = keep }
                    }
                }
            }
            if before - best < 1e-4 { break }
        }
        eprintln!("step {step}: chamfer {:.3?}", score(&rot));
    }
    for (i, b) in hand.bones.iter().enumerate().skip(1) {
        let q = rot[i];
        println!("({}, Quat::from_xyzw({:.5}, {:.5}, {:.5}, {:.5})),", b.id, q.x, q.y, q.z, q.w);
    }
}
