//! `probe_id9 <mod> <lmt|arc> <bank-substr>` — what does a keyed usage-1 track on id 9 / 14 (the
//! zero-length child of each hand) mean? For each such track, search (frame bone, effector bone) for
//! where `inverse(global[frame]) * fk_pos(effector)` matches the key, using pure FK.
use bevy::prelude::*;
use re6_archive::bevy_bridge::build_rig;
use re6_archive::lmt::TrackValue;
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    for (name, lmt) in re6_archive::lmt::load_banks(std::path::Path::new(&a[2])).unwrap() {
        let Ok(lmt) = lmt else { continue };
        if !name.contains(&a[3]) { continue; }
        let mut tally: std::collections::BTreeMap<(u8, u8), usize> = Default::default();
        for &ci in &lmt.clip_starts() {
            let c = lmt.clip(ci).unwrap();
            for t in c.tracks.iter().filter(|t| matches!(t.bone_id, 9 | 14) && t.usage == 1 && t.frames.len() >= 2) {
                let mut err = vec![vec![0.0f32; n]; n]; // [frame][effector]
                for f in 0..c.frame_count {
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
                    let Some(TrackValue::Vec3(v)) = t.sample(f as f32) else { continue };
                    let tg = Vec3::from_array(v);
                    for b in 0..n { let inv = g[b].inverse(); for e in 0..n.min(30) { err[b][e] += (inv.transform_point3(g[e].w_axis.truncate()) - tg).length(); } }
                }
                let k = c.frame_count as f32;
                let mut best: Vec<(f32, usize, usize)> = (0..n).flat_map(|b| (0..n.min(30)).map(move |e| (0.0, b, e))).map(|(_, b, e)| (err[b][e] / k, b, e)).collect();
                best.sort_by(|x, y| x.0.total_cmp(&y.0));
                let (e0, b0, f0) = best[0];
                *tally.entry((m.bones[b0].id, m.bones[f0].id)).or_default() += 1;
                println!("{name} block {:3} id{:2}: best frame id {} effector id {} mean {:.2}; next {:?}", c.id, t.bone_id, m.bones[b0].id, m.bones[f0].id, e0,
                    best[1..3].iter().map(|x| (m.bones[x.1].id, m.bones[x.2].id, (x.0 * 100.0).round() / 100.0)).collect::<Vec<_>>());
            }
        }
        println!("{name}: (frame, effector) tally {tally:?}");
    }
}
