//! Hand-IK vs FK on locomotion: for each clip, the wrist (ids 8/13) displacement that hand IK
//! applies on top of the clip's own arm rotations, and the FK wrist swing range.
//! `probe_arms <lmt> <clip ids…>`
use re6_archive::bevy_bridge::{build_rig, globals, pose_at_opts};
use re6_archive::{lmt::Lmt, model::Model};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let d = std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap();
    let m = Model::parse(&d).unwrap();
    let rig = build_rig(&m.bones);
    let l = Lmt::parse(&std::fs::read(&a[0]).unwrap()).unwrap();
    let wr: Vec<usize> = [8u8, 13].iter().filter_map(|&b| m.resolve_lmt_bone(b)).collect();
    for id in a[1..].iter().map(|s| s.parse::<usize>().unwrap()) {
        let Some(i) = l.blocks.iter().position(|b| b.id == id) else { println!("clip {id}: missing"); continue };
        let b = l.clip(i).unwrap();
        let (mut ik_max, mut ik_sum, mut n) = (0f32, 0f32, 0);
        let (mut lo, mut hi) = ([bevy::math::Vec3::MAX; 2], [bevy::math::Vec3::MIN; 2]);
        for f in 0..b.frame_count {
            let fk = globals(&pose_at_opts(&b, &m, &rig.locals, &rig.parents, f as f32, false, false), &rig.parents);
            let ik = globals(&pose_at_opts(&b, &m, &rig.locals, &rig.parents, f as f32, false, true), &rig.parents);
            for (k, &w) in wr.iter().enumerate() {
                let (p, q) = (fk[w].w_axis.truncate(), ik[w].w_axis.truncate());
                let e = p.distance(q); ik_max = ik_max.max(e); ik_sum += e; n += 1;
                lo[k] = lo[k].min(p); hi[k] = hi[k].max(p);
            }
        }
        let root = b.tracks.iter().find(|t| t.bone_id == 255 && t.usage == 4).map(|t| t.frames.len()).unwrap_or(0);
        println!("clip {id:3}: {:3} f loop {:3}  IK moves wrist mean {:5.1} max {:5.1} cm | FK wrist swing L {:.0?} R {:.0?} | root keys {root}",
            b.frame_count, b.loop_frame, ik_sum / n.max(1) as f32, ik_max, hi[0] - lo[0], hi[1] - lo[1]);
    }
}
