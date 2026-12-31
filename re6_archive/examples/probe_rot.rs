// Diagnostic: determine the coordinate space of LMT rotation (usage 0/3) and position (1/4) tracks
// by comparing the frame-0 animated value against each bone's BIND LOCAL vs BIND WORLD transform.
//
//   cargo run --example probe_rot --features bevy -- <model.mod> <anim.lmt>
//
// If frame-0 anim rotation ≈ bind LOCAL rotation  -> tracks are PARENT-RELATIVE.
// If frame-0 anim rotation ≈ bind WORLD rotation  -> tracks are MODEL/GLOBAL space.
use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::bevy_bridge::build_rig;
use bevy::math::{Mat4, Quat, Vec3};

fn qdist(a: Quat, b: Quat) -> f32 {
    // Orientation distance invariant to sign (q and -q are the same rotation).
    (a.dot(b)).abs().clamp(-1.0, 1.0).acos()
}

fn main() {
    let md = std::env::args().nth(1).expect("usage: <model.mod> <anim.lmt>");
    let lm = std::env::args().nth(2).expect("usage: <model.mod> <anim.lmt>");
    let m = Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&lm).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();

    // Bind world matrices.
    let mut bw = vec![Mat4::IDENTITY; n];
    for j in 0..n {
        bw[j] = match rig.parents[j] { Some(p) if p < j => bw[p] * rig.locals[j], _ => rig.locals[j] };
    }
    let bind_local_rot: Vec<Quat> = rig.locals.iter().map(|m| m.to_scale_rotation_translation().1).collect();
    let bind_world_rot: Vec<Quat> = bw.iter().map(|m| m.to_scale_rotation_translation().1).collect();
    let bind_world_pos: Vec<Vec3> = bw.iter().map(|m| m.to_scale_rotation_translation().2).collect();
    let bind_local_pos: Vec<Vec3> = rig.locals.iter().map(|m| m.to_scale_rotation_translation().2).collect();

    let block = lmt.blocks.iter().find(|b| !b.tracks.is_empty()).unwrap();
    println!("block {} tracks, {} frames", block.tracks.len(), block.frame_count);

    println!("\n=== ROTATION tracks (usage 0/3): frame-0 anim vs bind ===");
    println!("{:>4} {:>4} {:>6} | {:>8} {:>8} | verdict", "idx", "par", "usage", "d(local)", "d(world)");
    let (mut sum_local, mut sum_world, mut cnt) = (0.0f32, 0.0f32, 0u32);
    for tr in &block.tracks {
        if tr.usage != 0 && tr.usage != 3 { continue; }
        let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
        if i >= n { continue; }
        let Some(TrackValue::Quat([w, x, y, z])) = tr.sample(0.0) else { continue };
        let qa = Quat::from_xyzw(x, y, z, w).normalize();
        let dl = qdist(qa, bind_local_rot[i]);
        let dw = qdist(qa, bind_world_rot[i]);
        sum_local += dl; sum_world += dw; cnt += 1;
        let verdict = if dl < dw { "LOCAL" } else { "WORLD" };
        println!("{:>4} {:>4?} {:>6} | {:>8.4} {:>8.4} | {}", i, rig.parents[i], tr.usage, dl, dw, verdict);
    }
    if cnt > 0 {
        println!("AVG rotation dist: d(local)={:.4}  d(world)={:.4}  (smaller = that space)",
            sum_local / cnt as f32, sum_world / cnt as f32);
    }

    println!("\n=== POSITION tracks (usage 1/4): frame-0 anim vs bind ===");
    println!("{:>4} {:>4} {:>6} | {:>10} {:>10} | verdict", "idx", "par", "usage", "d(local)", "d(world)");
    let (mut psum_local, mut psum_world, mut pcnt) = (0.0f32, 0.0f32, 0u32);
    for tr in &block.tracks {
        if tr.usage != 1 && tr.usage != 4 { continue; }
        let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
        if i >= n { continue; }
        let Some(TrackValue::Vec3(v)) = tr.sample(0.0) else { continue };
        let pv = Vec3::from_array(v);
        let dl = pv.distance(bind_local_pos[i]);
        let dw = pv.distance(bind_world_pos[i]);
        psum_local += dl; psum_world += dw; pcnt += 1;
        let verdict = if dl < dw { "LOCAL" } else { "WORLD" };
        println!("{:>4} {:>4?} {:>6} | {:>10.3} {:>10.3} | {}  raw=({:+.2},{:+.2},{:+.2})",
            i, rig.parents[i], tr.usage, dl, dw, verdict, v[0], v[1], v[2]);
    }
    if pcnt > 0 {
        println!("AVG position dist: d(local)={:.3}  d(world)={:.3}  (smaller = that space)",
            psum_local / pcnt as f32, psum_world / pcnt as f32);
    }
}
