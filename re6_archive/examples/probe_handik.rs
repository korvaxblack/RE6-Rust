// Hand IK probe: PeA usage-1 tracks on hand ids 8/13 (live, ≥2 keys). For each clip that has them,
// compare the target with the FK hand (wrist) position *before* any IK, the shoulder distance vs
// arm reach, and which space the target lives in (model vs pelvis/root-relative).
// Usage: probe_handik <mod> <lmt|arc> [bank-substr]   (e.g. PlayerBase.arc AcA)
// Default output: one summary line per hand track. VERBOSE=1 adds the frame search + per-frame dump.
use bevy::prelude::*;
use re6_archive::bevy_bridge::build_rig;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
const VERBOSE_ENV: &str = "VERBOSE";
fn fk_pose(m: &Model, rig: &re6_archive::bevy_bridge::BoneRig, c: &re6_archive::lmt::AnimBlock, f: f32) -> Vec<Mat4> {
    let n = rig.locals.len();
    let mut pose: Vec<Transform> = rig.locals.iter().map(|m| Transform::from_matrix(*m)).collect();
    for tr in &c.tracks {
        let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
        match (tr.usage, tr.sample(f)) {
            (0 | 3, Some(TrackValue::Quat([w, x, y, z]))) => pose[i].rotation = Quat::from_xyzw(x, y, z, w).normalize(),
            (1 | 4, Some(TrackValue::Vec3(p))) if rig.parents[i].is_none() => pose[i].translation = Vec3::from_array(p),
            _ => {}
        }
    }
    let mut g = vec![Mat4::IDENTITY; n];
    for i in 0..n { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
    g
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let filter = a.get(3).cloned().unwrap_or_default();
    for (name, lmt) in re6_archive::lmt::load_banks(std::path::Path::new(&a[2])).unwrap() {
        let Ok(lmt) = lmt else { continue };
        if !name.contains(&filter) { continue; }
        println!("== bank {name}");
        bank(&m, &lmt);
    }
}

fn bank(m: &Model, lmt: &Lmt) {
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    let idx = |id: u8| m.resolve_lmt_bone(id).unwrap();
    let fk = |c: &re6_archive::lmt::AnimBlock, f: f32| fk_pose(m, &rig, c, f);
    let verbose = std::env::var(VERBOSE_ENV).is_ok();
    let (mut sum, mut cnt, mut worst) = (0.0f32, 0usize, 0.0f32);
    for id in [5u8, 6, 7, 8, 9, 10, 11, 12, 13, 14].into_iter().filter(|_| verbose) {
        let i = idx(id);
        println!("bone id {id} idx {i} parent idx {:?} (id {:?}) local t {:.1?}", rig.parents[i], rig.parents[i].map(|p| m.bones[p].id), rig.locals[i].w_axis.truncate());
    }
    for &ci in &lmt.clip_starts() {
        let Some(c) = lmt.clip(ci) else { continue };
        let hands: Vec<_> = c.tracks.iter().filter(|t| (t.bone_id == 8 || t.bone_id == 13) && t.usage == 1 && t.frames.len() >= 2).collect();
        let all: Vec<_> = c.tracks.iter().filter(|t| matches!(t.bone_id, 5..=14)).map(|t| (t.bone_id, t.usage, t.frames.len())).collect();
        if verbose { println!("\nclip {ci} (block {}) frames {} arm tracks {all:?}", c.id, c.frame_count); }
        for t in &hands {
            // Frame search: in which bone's frame (full / translation-only) does target ≈ FK hand?
            let hd = idx(t.bone_id);
            let mut errs: Vec<(f32, f32, usize)> = (0..n).map(|b| (0.0, 0.0, b)).collect();
            for f in 0..c.frame_count {
                let g = fk(&c, f as f32);
                let Some(TrackValue::Vec3(v)) = t.sample(f as f32) else { continue };
                let tg = Vec3::from_array(v);
                let h = g[hd].w_axis.truncate();
                for b in 0..n {
                    errs[b].0 += (g[b].inverse().transform_point3(h) - tg).length();
                    errs[b].1 += ((h - g[b].w_axis.truncate()) - tg).length();
                }
            }
            let k = c.frame_count as f32;
            let f3 = idx(3);
            let mx = (0..c.frame_count).filter_map(|f| {
                let g = fk(&c, f as f32);
                let Some(TrackValue::Vec3(v)) = t.sample(f as f32) else { return None };
                Some((g[f3].inverse().transform_point3(g[hd].w_axis.truncate()) - Vec3::from_array(v)).length())
            }).fold(0.0f32, f32::max);
            let mut full = errs.clone(); full.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut off = errs.clone(); off.sort_by(|a, b| a.1.total_cmp(&b.1));
            let mean3 = errs[f3].0 / k;
            sum += mean3; cnt += 1; worst = worst.max(mx);
            println!("  clip block {:3} id{:2}: bone-3 frame mean {mean3:5.2} max {mx:5.2} | best frame bone id {} ({:.2}), runner-up id {} ({:.2})",
                c.id, t.bone_id, m.bones[full[0].2].id, full[0].0 / k, m.bones[full[1].2].id, full[1].0 / k);
            if !verbose { continue; }
            println!("  id{} best full-frame: {:?}", t.bone_id, full[..4].iter().map(|e| (m.bones[e.2].id, e.0 / k)).collect::<Vec<_>>());
            println!("  id{} best offset-only: {:?}", t.bone_id, off[..4].iter().map(|e| (m.bones[e.2].id, e.1 / k)).collect::<Vec<_>>());
        }
        if !verbose { continue; }
        for t in hands {
            let [cl, sh, el, hd] = if t.bone_id == 8 { [5u8, 6, 7, 8] } else { [10, 11, 12, 13] }.map(idx);
            for f in (0..c.frame_count).step_by(10) {
                // FK only: rotations + root translation, no IK.
                let mut pose: Vec<Transform> = rig.locals.iter().map(|m| Transform::from_matrix(*m)).collect();
                for tr in &c.tracks {
                    let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
                    match (tr.usage, tr.sample(f as f32)) {
                        (0 | 3, Some(TrackValue::Quat([w, x, y, z]))) => pose[i].rotation = Quat::from_xyzw(x, y, z, w).normalize(),
                        (1 | 4, Some(TrackValue::Vec3(p))) if rig.parents[i].is_none() => pose[i].translation = Vec3::from_array(p),
                        _ => {}
                    }
                }
                let mut g = vec![Mat4::IDENTITY; n];
                for i in 0..n { let l = pose[i].compute_matrix(); g[i] = rig.parents[i].map_or(l, |p| g[p] * l); }
                let p = |i: usize| g[i].w_axis.truncate();
                let Some(TrackValue::Vec3(v)) = t.sample(f as f32) else { continue };
                let tg = Vec3::from_array(v);
                let reach = p(sh).distance(p(el)) + p(el).distance(p(hd));
                println!("  id{} f{f:3} tgt {:6.1?} fkhand {:6.1?} |tgt-fk| {:5.1} |tgt-sh| {:5.1}/reach {:5.1} elbow {:5.1}° tgt_in_clav {:6.1?} tgt_in_root {:6.1?}",
                    t.bone_id, tg.to_array(), p(hd).to_array(), tg.distance(p(hd)), tg.distance(p(sh)), reach,
                    180.0 - (p(sh) - p(el)).angle_between(p(hd) - p(el)).to_degrees(),
                    g[cl].inverse().transform_point3(tg).to_array(), g[0].inverse().transform_point3(tg).to_array());
            }
        }
    }
    if cnt > 0 {
        println!("  SUMMARY {cnt} hand track(s): bone-3 frame mean {:.2}, worst frame {worst:.2}", sum / cnt as f32);
    } else {
        println!("  SUMMARY no keyed hand (8/13) usage-1 tracks");
    }
}
