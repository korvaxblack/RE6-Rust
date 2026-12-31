//! Attach position 252/253 u1 vs the IK'd wrist (8/13) in model space, expressed in the attach
//! rotation frame (252/253 u0). Constant non-zero → the attach point (where the weapon root goes)
//! is offset from the wrist, i.e. a grip point. `probe_attach_pos <weapon>`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;
fn main() {
    let w = std::env::args().nth(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&model.bones);
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let idx = |bid: u8| model.bones.iter().position(|b| b.id == bid).unwrap();
    for (lid, wid) in [(252u8, 8u8), (253, 13)] {
        let mut ds = Vec::new();
        let mut reach: Vec<f32> = Vec::new();
        for set in [BankSet::A, BankSet::B] {
            for id in (0..400).step_by(2) {
                let Some(c) = m.clip(set, id) else { continue };
                let tr = |u: u8| c.tracks.iter().find(|t| t.bone_id == lid && t.usage == u);
                let (Some(aq), Some(ap), Some(az)) = (tr(0), tr(1), tr(2)) else { continue };
                let n = c.frame_count.max(1);
                for k in 0..4 {
                    let f = (n * k / 4) as f32;
                    let (Some(TrackValue::Quat([qw, qx, qy, qz])), Some(TrackValue::Vec3(p)), Some(TrackValue::Vec3(z))) = (aq.sample(f), ap.sample(f), az.sample(f)) else { continue };
                    if z[2] != 1.0 { continue }
                    let q = Quat::from_xyzw(qx, qy, qz, qw).normalize();
                    let pose = pose_at_opts(&c, &model, &rig.locals, &rig.parents, f, false, true);
                    let g = globals(&pose, &rig.parents);
                    let wp = g[idx(wid)].w_axis.truncate();
                    let d = q.inverse() * (Vec3::from_array(p) - wp);
                    if ds.len() < 6 { println!("  {lid} {set:?} clip {id} f{f}: wrist {wp:.1?} attach {p:.1?} -> d {d:.1?} (b0 {:.1?})", g[0].w_axis.truncate()) }
                    let sh = g[idx(if lid == 252 { 6 } else { 11 })].w_axis.truncate();
                    reach.push(sh.distance(Vec3::from_array(p)));
                    ds.push(d);
                }
            }
        }
        if ds.is_empty() { continue }
        let mean = ds.iter().copied().sum::<Vec3>() / ds.len() as f32;
        let max = ds.iter().map(|d| d.distance(mean)).fold(0.0, f32::max);
        reach.sort_by(|a, b| a.total_cmp(b));
        println!("   shoulder->attach reach p50 {:.1} p90 {:.1} p99 {:.1} max {:.1} (arm 53.2)", reach[reach.len()/2], reach[reach.len()*9/10], reach[reach.len()*99/100], reach[reach.len()-1]);
        println!("== {lid} vs wrist {wid}: {} samples, mean d (attach frame) {mean:.1?}, max dev {max:.1}", ds.len());
    }
}
