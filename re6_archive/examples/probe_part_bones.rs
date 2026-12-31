// Part (head) vs body bones: id, parent id, part bind pos, body bind pos for shared ids (mismatch = wrong binding).
use re6_archive::{bevy_bridge::build_rig, model::Model};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let load = |p: &str| Model::parse(&std::fs::read(p).unwrap()).unwrap();
    let (part, body) = (load(&a[0]), load(&a[1]));
    let (pr, br) = (build_rig(&part.bones), build_rig(&body.bones));
    let pos = |r: &re6_archive::bevy_bridge::BoneRig, i: usize| r.inverse_bindposes[i].inverse().w_axis.truncate();
    let rig = re6_archive::bevy_bridge::build_part_rig(&part.bones, &body.bones).expect("part rig");
    let shared: Vec<u8> = rig.joints.iter().zip(&part.bones).filter(|(j, _)| matches!(j, re6_archive::bevy_bridge::PartJoint::Body(_))).map(|(_, b)| b.id).collect();
    println!("shared with body: {shared:?} socket {:?}", rig.socket);
    if std::env::var("PARTS").is_ok() { return; }
    for (i, b) in part.bones.iter().enumerate() {
        let pid = pr.parents[i].map(|p| part.bones[p].id as i32).unwrap_or(-1);
        let bi = body.bones.iter().position(|x| x.id == b.id);
        let body_s = bi.map(|j| { let q = pos(&br, j); let bp = br.parents[j].map(|p| body.bones[p].id as i32).unwrap_or(-1);
            format!("BODY par {bp:3} {:6.1} {:6.1} {:6.1} d {:.2}", q.x, q.y, q.z, q.distance(pos(&pr, i))) }).unwrap_or_default();
        let p = pos(&pr, i);
        println!("{i:2} id {:3} par {pid:3} {:6.1} {:6.1} {:6.1} {body_s}", b.id, p.x, p.y, p.z);
    }
}
