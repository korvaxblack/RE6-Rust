// Decisive diagnostic: a rigid bone's length (world distance to its parent) must stay ~constant
// across frames. Reconstruct posed world transforms under several interpretations of the LMT
// tracks and report leg-chain bone lengths vs the bind lengths.
//
//   cargo run --example probe_len --features bevy -- <model.mod> <anim.lmt>
use re6_archive::model::Model;
use re6_archive::lmt::{AnimBlock, Lmt, TrackValue};
use re6_archive::bevy_bridge::build_rig;
use bevy::math::{Mat4, Quat, Vec3};
use bevy::transform::components::Transform;

#[derive(Clone, Copy, PartialEq)]
enum RotSpace { Local, Model }
#[derive(Clone, Copy, PartialEq)]
enum PosMode { ModelReproject, BindLocal }

/// Build posed world matrices for all bones at frame `t` under the chosen interpretation.
fn pose_worlds(
    block: &AnimBlock, m: &Model, bind_locals: &[Mat4], parents: &[Option<usize>],
    t: f32, rot: RotSpace, pos: PosMode,
) -> Vec<Mat4> {
    let n = bind_locals.len();
    let mut out: Vec<Transform> = bind_locals.iter().map(|m| Transform::from_matrix(*m)).collect();
    let mut model_pos = vec![None; n];
    let mut model_rot = vec![None; n];
    for tr in &block.tracks {
        let Some(i) = m.resolve_lmt_bone(tr.bone_id) else { continue };
        if i >= n { continue; }
        let Some(v) = tr.sample(t) else { continue };
        match (tr.usage, v) {
            (0 | 3, TrackValue::Quat([w, x, y, z])) => model_rot[i] = Some(Quat::from_xyzw(x, y, z, w).normalize()),
            (1 | 4, TrackValue::Vec3(p)) => model_pos[i] = Some(Vec3::from_array(p)),
            (2, TrackValue::Vec3(s)) => out[i].scale = Vec3::from_array(s),
            _ => {}
        }
    }
    let mut world = vec![Mat4::IDENTITY; n];
    for i in 0..n {
        let pw = match parents[i] { Some(p) if p < i => world[p], _ => Mat4::IDENTITY };
        // rotation
        if let Some(q) = model_rot[i] {
            out[i].rotation = match rot {
                RotSpace::Local => q,
                RotSpace::Model => {
                    let pr = pw.to_scale_rotation_translation().1;
                    pr.inverse() * q
                }
            };
        }
        // position
        match (pos, model_pos[i]) {
            (PosMode::ModelReproject, Some(mp)) => out[i].translation = pw.inverse().transform_point3(mp),
            // BindLocal keeps bind translation, EXCEPT root (0) which is genuinely model-space.
            (PosMode::BindLocal, Some(mp)) if parents[i].is_none() => out[i].translation = pw.inverse().transform_point3(mp),
            _ => {}
        }
        world[i] = pw * out[i].compute_matrix();
    }
    world
}

fn len(w: &[Mat4], i: usize, p: usize) -> f32 {
    w[i].to_scale_rotation_translation().2.distance(w[p].to_scale_rotation_translation().2)
}

fn main() {
    let md = std::env::args().nth(1).unwrap();
    let lm = std::env::args().nth(2).unwrap();
    let m = Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt = Lmt::parse(&std::fs::read(&lm).unwrap()).unwrap();
    let rig = build_rig(&m.bones);
    let bl = &rig.locals;
    let pr = &rig.parents;
    let block = lmt.blocks.iter().find(|b| !b.tracks.is_empty()).unwrap();

    // Bind lengths for the two leg chains + spine.
    let mut bw = vec![Mat4::IDENTITY; bl.len()];
    for j in 0..bl.len() { bw[j] = match pr[j] { Some(p) if p < j => bw[p]*bl[j], _ => bl[j] }; }
    let edges: Vec<(usize, usize)> = (0..bl.len()).filter_map(|i| pr[i].map(|p| (i, p))).collect();
    let watch = [(42usize,41usize),(47,41),(44,43),(45,44),(49,48),(50,49),(41,0)];
    println!("bind lengths: {:?}", watch.iter().map(|&(i,p)| (i,p,(len(&bw,i,p)*10.0).round()/10.0)).collect::<Vec<_>>());

    let combos = [
        ("rot=LOCAL pos=ModelReproject (CURRENT)", RotSpace::Local, PosMode::ModelReproject),
        ("rot=LOCAL pos=BindLocal (pure FK)",      RotSpace::Local, PosMode::BindLocal),
        ("rot=MODEL pos=ModelReproject",           RotSpace::Model, PosMode::ModelReproject),
        ("rot=MODEL pos=BindLocal",                RotSpace::Model, PosMode::BindLocal),
    ];
    for (name, rs, pm) in combos {
        println!("\n=== {name} ===");
        for t in [0.0f32, 20.0, 40.0, 60.0] {
            let w = pose_worlds(block, &m, bl, pr, t, rs, pm);
            // max relative length error over ALL edges (rigidity violation).
            let mut maxerr = 0.0f32; let mut worst = (0usize,0usize,0.0f32,0.0f32);
            for &(i,p) in &edges {
                let bind = len(&bw,i,p); let now = len(&w,i,p);
                if bind > 1.0 { let e = (now-bind).abs()/bind; if e>maxerr { maxerr=e; worst=(i,p,bind,now); } }
            }
            let ws: Vec<String> = watch.iter().map(|&(i,p)| format!("{i}-{p}:{:.1}", len(&w,i,p))).collect();
            println!("  f={t:>4}: maxlenerr={:>6.1}% (bone {}-{} bind {:.1}->{:.1})  [{}]",
                maxerr*100.0, worst.0, worst.1, worst.2, worst.3, ws.join(" "));
        }
    }
}
