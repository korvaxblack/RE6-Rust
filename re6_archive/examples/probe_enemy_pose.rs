//! Per-clip Em1000 pose metrics: root travel, end head/hand heights, hand forward reach.
use re6_archive::{bevy_bridge::{self, build_rig}, lmt::Lmt, model::Model};
use bevy::math::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let l = Lmt::parse(&std::fs::read(&a[2]).unwrap()).unwrap();
    let id = |lmt: u8| m.resolve_lmt_bone(lmt);
    let (root, head, hand_r, hand_l, pelvis) = (id(0), id(4), id(8), id(13), id(15));
    let want: Vec<usize> = std::env::var("SLOTS").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
    let mut any = false;
    for i in 0..l.blocks.len() {
        // allow probing odd slots too by matching slot id
        if !want.is_empty() && !want.contains(&l.blocks[i].id) { continue; }
        if l.blocks[i].tracks.is_empty() { continue; }
        any = true;
        let c = l.clip(i).unwrap();
        let sample = |f: f32| {
            let pose = bevy_bridge::pose_at(&c, &m, &rig.locals, &rig.parents, f, false);
            let mut global = vec![bevy::math::Mat4::IDENTITY; pose.len()];
            for k in 0..pose.len() {
                let local = pose[k].compute_matrix();
                global[k] = match rig.parents[k] { Some(p) if p < k => global[p] * local, _ => local };
            }
            let pos = |o: Option<usize>| o.map_or(Vec3::ZERO, |k| global[k].w_axis.truncate());
            (pos(root), pos(head), pos(hand_r), pos(hand_l), pos(pelvis))
        };
        let n = c.frame_count.saturating_sub(1).max(0) as f32;
        let (mut travel, mut min_head, mut max_hand_fwd, mut min_pelvis, mut max_hand_drop) = (0.0f32, 9e9f32, -9e9f32, 9e9f32, -9e9f32);
        let mut prev = sample(0.0);
        let mut frames = 8.min(c.frame_count.max(1));
        if frames < 2 { frames = 2; }
        for k in 0..=frames {
            let f = n * k as f32 / frames as f32;
            let s = sample(f);
            travel += ((s.0.x - prev.0.x).powi(2) + (s.0.z - prev.0.z).powi(2)).sqrt();
            prev = s;
            min_head = min_head.min(s.1.y);
            min_pelvis = min_pelvis.min(s.4.y);
            for h in [s.2, s.3] {
                max_hand_fwd = max_hand_fwd.max(h.z - s.0.z);
                max_hand_drop = max_hand_drop.max(h.y - s.0.y);
            }
        }
        let s0 = sample(0.0); let s1 = sample(n);
        let rm0 = bevy_bridge::root_motion_at(&c, 0.0, false).translation;
        let rm1 = bevy_bridge::root_motion_at(&c, n, false).translation;
        let rm_dist = ((rm1.x - rm0.x).powi(2) + (rm1.z - rm0.z).powi(2)).sqrt();
        println!("clip {:3} fr {:4} loop {:3} rm {:5.1} travel {:5.0} headY0 {:4.0} headY1 {:4.0} headYmin {:4.0} pelvisYmin {:4.0} handFwd {:4.0} handLow {:4.0} ev0 {:?}",
            c.id, c.frame_count, c.loop_frame, rm_dist, travel, s0.1.y, s1.1.y, min_head, min_pelvis, max_hand_fwd, max_hand_drop, c.events0);
    }
    if !any && !want.is_empty() { println!("no matching slots"); }
}
