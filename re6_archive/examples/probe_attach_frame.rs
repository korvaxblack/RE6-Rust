//! Which frame is the attach (252/253) usage-1 translation in? Upper attach clips are layered over
//! BhA idle 0 like the viewer; per sample prints distances from the IK-posed wrist to the attach
//! position read as model space vs. bone-3 frame, the shoulder reach, and the wrist usage-1 target.
//! `cargo run --release --features viewer --example probe_attach_frame -- <lmt> <block>...`
use bevy::prelude::*;
use re6_archive::bevy_bridge::{build_rig, globals, pose_layer};
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let m = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let base = Lmt::parse(&std::fs::read(root.join("PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000BhA.lmt")).unwrap()).unwrap();
    let idle = base.blocks.iter().find(|b| b.id == 0).unwrap();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let v3 = |b: &re6_archive::lmt::AnimBlock, id, u, f| b.tracks.iter().find(|t| t.bone_id == id && t.usage == u)
        .and_then(|t| t.sample(f)).and_then(|v| if let TrackValue::Vec3(v) = v { Some(Vec3::from_array(v)) } else { None });
    let b3 = m.resolve_lmt_bone(3).unwrap();
    for id in a[2..].iter().filter_map(|s| s.parse::<usize>().ok()) {
        let Some(b) = l.blocks.iter().find(|b| b.id == id && !b.tracks.is_empty()) else { continue };
        for k in 0..4 {
            let f = (b.frame_count * k / 4) as f32;
            let lower = pose_layer(idle, &m, &rig.locals, &rig.parents, f, false, true);
            let over: Vec<Mat4> = lower.iter().map(Transform::compute_matrix).collect();
            for ik in [false, true] {
                let pose = pose_layer(b, &m, &over, &rig.parents, f, false, ik);
                let g = globals(&pose, &rig.parents);
                for (tid, hid) in [(252u8, 8u8), (253, 13)] {
                    let (Some(p), Some(w)) = (v3(b, tid, 1, f), v3(b, tid, 2, f)) else { continue };
                    let h = m.resolve_lmt_bone(hid).unwrap();
                    let sh = rig.parents[rig.parents[h].unwrap()].unwrap();
                    let wp = g[h].w_axis.truncate();
                    let reach = (g[rig.parents[h].unwrap()].w_axis.truncate() - g[sh].w_axis.truncate()).length() + (wp - g[rig.parents[h].unwrap()].w_axis.truncate()).length();
                    let mut hyp = String::new();
                    for bid in [0u8, 1, 2, 3] {
                        let Some(i) = m.resolve_lmt_bone(bid) else { continue };
                        let full = g[i].transform_point3(p).distance(wp);
                        let tr = (g[i].w_axis.truncate() + p).distance(wp);
                        hyp += &format!(" b{bid} full {full:6.2} tr {tr:6.2} |");
                    }
                    if std::env::var("HYP").is_ok() { if ik { println!("blk {id:3} f{f:4.0} {tid} w {:.2} model {:6.2} |{hyp}", w.x, wp.distance(p)); } continue }
                    println!("blk {id:3} f{f:4.0} ik {ik:5} {tid} w {:.2} | model {:6.2} b3 {:6.2} | shoulder->model {:6.2} reach {:6.2} | wristtgt {:?} attach {:.1?} wrist {:.1?}",
                        w.x, wp.distance(p), wp.distance(g[b3].transform_point3(p)), g[sh].w_axis.truncate().distance(p), reach,
                        v3(b, hid, 1, f).map(|t| t.distance(p)), p, wp);
                }
            }
        }
    }
}
