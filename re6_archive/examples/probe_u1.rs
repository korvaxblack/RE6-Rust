//! Every usage-1 track across all blocks: reference + first key vs the bone's bind LOCAL
//! translation and bind GLOBAL position — tells parent-local translations from model-space IK targets.
use re6_archive::{bevy_bridge::build_rig, lmt::{Lmt, TrackValue}, model::Model};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let glob: Vec<_> = rig.inverse_bindposes.iter().map(|x| x.inverse().w_axis.truncate()).collect();
    let mut seen = std::collections::BTreeMap::new();
    for b in &lmt.blocks { for t in &b.tracks {
        if t.usage != 1 { continue }
        let Some(i) = m.resolve_lmt_bone(t.bone_id) else { continue };
        let TrackValue::Vec3(v) = t.frames[0].value else { continue };
        let v = bevy::math::Vec3::from(v);
        let loc = rig.locals[i].w_axis.truncate();
        let e = seen.entry(t.bone_id).or_insert((f32::MAX, f32::MIN, f32::MAX, f32::MIN, 0, loc.length()));
        let (dl, dg) = (v.distance(loc), v.distance(glob[i]));
        e.0 = e.0.min(dl); e.1 = e.1.max(dl); e.2 = e.2.min(dg); e.3 = e.3.max(dg); e.4 += 1;
    }}
    for (id, (a, b, c, d, n, len)) in seen { println!("id {id:3} n {n:2} |local| {len:6.2}  d_local {a:6.2}..{b:6.2}  d_global {c:6.2}..{d:6.2}"); }
}
