// Deductive diagnostic for the "mesh stretching while posed" symptom. The bone-palette hypothesis
// was already disproven (direct global indices; probe_skin). Bones are rigid (bind lengths exact).
// So remaining stretch causes are: (1) bad blend weights, (2) quaternion handedness/conjugation,
// (3) a per-primitive/scale transform we fail to apply. This probe tests all three on real data.
//
//   cargo run --example probe_distort --features bevy -- <model.mod> <anim.lmt>
//
// KEY FACT this probe demonstrates: under the current pure-FK pose (non-root translations pinned to
// bind), quaternion conjugation can only MIRROR/INVERT rotations — it CANNOT change bone lengths.
// So if the symptom is *stretching* (not mirroring), conjugation is not the cause; a non-unit SCALE
// track is, because Bevy's scale-inheriting transform graph propagates it down the whole subtree.

use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::bevy_bridge::{build_rig, pose_at};
use bevy::math::{Mat4, Vec3};
use bevy::prelude::Transform;

fn compose_world(locals: &[Transform], parents: &[Option<usize>]) -> Vec<Mat4> {
    let mut w = vec![Mat4::IDENTITY; locals.len()];
    for i in 0..locals.len() {
        let l = locals[i].compute_matrix();
        w[i] = match parents[i] { Some(p) if p < i => w[p] * l, _ => l };
    }
    w
}

fn main() {
    let md = std::env::args().nth(1).expect("usage: probe_distort <model.mod> <anim.lmt>");
    let lm = std::env::args().nth(2).expect("usage: probe_distort <model.mod> <anim.lmt>");
    let m = Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&lm).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();

    // Bind-pose world matrices + bind bone lengths (distance child->parent).
    let bind_locals: Vec<Transform> = rig.locals.iter().map(|x| Transform::from_matrix(*x)).collect();
    let bind_world = compose_world(&bind_locals, &rig.parents);
    let bpos: Vec<Vec3> = bind_world.iter().map(|w| w.to_scale_rotation_translation().2).collect();
    let bind_len: Vec<f32> = (0..n).map(|i| match rig.parents[i] {
        Some(p) => (bpos[i] - bpos[p]).length(), None => 0.0,
    }).collect();
    let diag = {
        let (lo, hi) = (m.header.aabb_min, m.header.aabb_max);
        ((hi[0]-lo[0]).powi(2)+(hi[1]-lo[1]).powi(2)+(hi[2]-lo[2]).powi(2)).sqrt()
    };

    // ---- AREA 1: blend weights on LEG vertices (bones that sit in the lower body) -------------
    // Identify leg bones as those whose bind position is in the lower ~25% of the model height.
    let y_lo = m.header.aabb_min[1]; let y_hi = m.header.aabb_max[1];
    let leg: Vec<bool> = (0..n).map(|i| bpos[i].y < y_lo + 0.25*(y_hi-y_lo)).collect();
    let leg_ids: Vec<usize> = (0..n).filter(|&i| leg[i]).collect();
    println!("== AREA 1: blend weights =========================================");
    println!("leg bones (low 25% of height): {:?}", leg_ids);
    let prims = m.decode(&std::fs::read(&md).unwrap()).unwrap();
    let (mut v_total, mut v_leg, mut bad_sum, mut neg, mut gt1) = (0u64,0u64,0u64,0u64,0u64);
    let (mut smin, mut smax) = (f32::MAX, f32::MIN);
    for prim in &prims {
        for v in &prim.vertices {
            v_total += 1;
            let s: f32 = v.weights.iter().sum();
            smin = smin.min(s); smax = smax.max(s);
            if (s-1.0).abs() > 0.02 { bad_sum += 1; }
            if v.weights.iter().any(|&w| w < -1e-4) { neg += 1; }
            if v.weights.iter().any(|&w| w > 1.0001) { gt1 += 1; }
            // is this a leg vertex? heaviest bone is a leg bone
            let hi = (0..4).max_by(|&a,&b| v.weights[a].total_cmp(&v.weights[b])).unwrap();
            let j = v.joints[hi] as usize;
            if j < n && leg[j] {
                v_leg += 1;
                if v_leg <= 6 {
                    println!("  leg vert: joints={:?} weights=[{:.3},{:.3},{:.3},{:.3}] sum={:.4}",
                        v.joints, v.weights[0],v.weights[1],v.weights[2],v.weights[3], s);
                }
            }
        }
    }
    println!("verts={v_total} leg-verts={v_leg} | weight-sum range=[{smin:.4},{smax:.4}]");
    println!("anomalies: sum!=1: {bad_sum}  negative: {neg}  >1: {gt1}  => {}",
        if bad_sum+neg+gt1==0 {"WEIGHTS CLEAN"} else {"WEIGHTS SUSPECT"});

    // ---- AREA 3: scale tracks (the real FK stretch candidate) ---------------------------------
    let block = lmt.blocks.iter().find(|b| !b.tracks.is_empty()).unwrap();
    let fc = block.frame_count.max(1) as f32;
    println!("\n== AREA 3: scale (usage 2) & non-root position (usage 1) tracks ==");
    let mut any_scale = false;
    for tr in &block.tracks {
        let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
        if tr.usage == 2 {
            any_scale = true;
            let mut lo = Vec3::splat(f32::MAX); let mut hi = Vec3::splat(f32::MIN);
            for f in 0..block.frame_count { if let Some(TrackValue::Vec3(s))=tr.sample(f as f32){
                lo = lo.min(Vec3::from_array(s)); hi = hi.max(Vec3::from_array(s)); } }
            let unit = (lo-Vec3::ONE).abs().max_element()<0.01 && (hi-Vec3::ONE).abs().max_element()<0.01;
            println!("  SCALE bone_id{} idx{}: min={:?} max={:?} {}",
                tr.bone_id, i, lo, hi, if unit {"(~unit, harmless)"} else {"<-- NON-UNIT: stretches subtree!"});
        }
    }
    if !any_scale { println!("  no scale tracks present."); }

    // ---- AREA 2: quaternion conjugate toggle -> bone-length preservation ----------------------
    // Pose the whole skeleton at several frames with conjugate=false and =true, and for every bone
    // measure world-space child->parent distance vs the bind length. Under FK both settings MUST
    // preserve lengths (conjugation only reorients). Any length blow-up is scale/position, not quat.
    println!("\n== AREA 2: quaternion conjugate toggle (length preservation) ====");
    for conj in [false, true] {
        let (mut max_err, mut max_bone, mut max_f) = (0.0f32, 0usize, 0.0f32);
        for k in 0..=8 { let t = fc * k as f32 / 8.0;
            let posed = pose_at(block, &m, &rig.locals, &rig.parents, t, conj);
            let w = compose_world(&posed, &rig.parents);
            let p: Vec<Vec3> = w.iter().map(|m| m.to_scale_rotation_translation().2).collect();
            for i in 0..n { if let Some(par)=rig.parents[i] { if bind_len[i] > 1e-3 {
                let err = ((p[i]-p[par]).length() - bind_len[i]).abs() / bind_len[i];
                if err > max_err { max_err=err; max_bone=i; max_f=t; }
            }}}
        }
        println!("  conjugate={:<5} max bone-length error = {:.1}% (bone {}, frame {:.0}) {}",
            conj, max_err*100.0, max_bone, max_f,
            if max_err<0.02 {"=> lengths preserved (quat cannot stretch under FK)"} else {"=> SOMETHING stretches"});
    }
    println!("\nmodel diag={diag:.1}. If AREA2 shows ~0% both ways but limbs still stretch on screen,");
    println!("the culprit is a NON-UNIT SCALE track (AREA 3). If the pose looks MIRRORED/inside-out,");
    println!("flip conjugate (CONJ=1 in viewer). Weights (AREA 1) are ruled in/out above.");
}
