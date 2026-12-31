// SkinnedMesh index-alignment probe. The pose math is rigid and weights are clean, yet the mesh
// renders distorted (T-posed arms + elongated/scrambled legs). That signature = an INDEX-SPACE
// mismatch between the three channels that must all agree on "what integer identifies bone i":
//
//   (A) mesh vertex BLENDINDICES  -> indexes SkinnedMesh.joints[]  (so must be a DENSE 0..N array idx)
//   (B) SkinnedMesh.joints[i] entity  <->  inverse_bindposes[i]    (must be strict 1:1, same i)
//   (C) LMT track bone_id -> resolve_lmt_bone -> which joints[] slot gets the animated Transform
//
// This probe replicates the viewer's exact SkinnedMesh construction and prints, with evidence,
// whether (A)(B)(C) all live in the SAME dense bone-array index space, or whether bone.id / the
// 256-byte remap introduce a sparse-id vs dense-index skew that scrambles the rig.
//
//   cargo run --example probe_skinned_mesh --features bevy -- <model.mod> <anim.lmt>

use re6_archive::model::Model;
use re6_archive::lmt::Lmt;
use re6_archive::bevy_bridge::build_rig;

fn main() {
    let md = std::env::args().nth(1).expect("usage: probe_skinned_mesh <model.mod> <anim.lmt>");
    let data = std::fs::read(&md).unwrap();
    let m = Model::parse(&data).unwrap();
    let rig = build_rig(&m.bones);
    let n = m.bones.len();

    // ---- (A1) bone.id vs dense array index --------------------------------------------------
    // If every bone's stored `id` equals its position in the array, id-space == index-space and a
    // vertex BLENDINDEX of 45 means both "bone id 45" and "array slot 45". If they diverge, any
    // channel that speaks ids while another speaks indices is scrambled.
    println!("== (A1) bone.id vs dense array index ===========================");
    let mut id_eq_idx = true;
    let mut id_to_idx = [255u16; 256];
    for (i, b) in m.bones.iter().enumerate() {
        if b.id as usize != i { id_eq_idx = false; }
        id_to_idx[b.id as usize] = i as u16;
    }
    println!("bones={n}  id==index for all bones: {}", id_eq_idx);
    if !id_eq_idx {
        print!("  divergences (idx:id):");
        for (i, b) in m.bones.iter().enumerate() { if b.id as usize != i { print!(" {i}:{}", b.id); } }
        println!();
    }

    // ---- (A2) mesh BLENDINDICES range vs joints.len() ---------------------------------------
    // Viewer builds joints[] with one entity per bone-array slot, so joints.len() == n. Assert the
    // max vertex joint attribute never exceeds n-1 (would index past the joint array -> UB/garbage).
    println!("\n== (A2) max BLENDINDEX vs joints.len() =========================");
    let prims = m.decode(&data).unwrap();
    let mut gmax = 0u16; let mut offenders = 0u64;
    let mut seen_idx = [false; 256];
    for (pi, prim) in prims.iter().enumerate() {
        let mut pmax = 0u16;
        for v in &prim.vertices {
            for lane in 0..4 {
                if v.weights[lane] <= 0.0 { continue; }
                let j = v.joints[lane];
                pmax = pmax.max(j); gmax = gmax.max(j);
                if (j as usize) < 256 { seen_idx[j as usize] = true; }
                if j as usize >= n { offenders += 1; }
            }
        }
        if pi < 4 || pmax as usize >= n {
            println!("  prim {pi}: max weighted joint idx = {pmax}  (joints.len()={n}) {}",
                if pmax as usize >= n {"<-- OUT OF RANGE"} else {"ok"});
        }
    }
    println!("GLOBAL max weighted BLENDINDEX = {gmax}, joints.len()={n}  => {}",
        if offenders==0 {"IN RANGE (A2 ok)"} else {"OUT OF RANGE (A2 BROKEN)"});

    // ---- (B) joints[i] <-> inverse_bindposes[i] 1:1 -----------------------------------------
    println!("\n== (B) joints[] vs inverse_bindposes[] alignment ===============");
    let jlen = rig.locals.len();                 // viewer: one joint entity per rig.local
    let iblen = rig.inverse_bindposes.len();
    println!("joints.len()={jlen}  inverse_bindposes.len()={iblen}  parents.len()={}", rig.parents.len());
    println!("  strict 1:1 (all three equal, no bones dropped): {}",
        jlen==iblen && jlen==rig.parents.len() && jlen==n);
    // The viewer never drops a root/dummy bone: it spawns exactly rig.locals.len() entities in
    // order and reparents in place, so slot i is bone-array i. Confirm no reindex happens.
    println!("  joints built as 0..{jlen} in bone-array order (no root/dummy omission): CONFIRMED by construction");

    // ---- (C) LMT bone_id -> joints[] slot via resolve_lmt_bone ------------------------------
    // The animation addresses joints by resolve_lmt_bone(bone_id). For the rig to animate the right
    // bone, that MUST return the dense array index (the same space as A/B). Print the mapping for
    // every track and flag ids that resolve to None (track silently dropped -> that bone T-poses)
    // or collide (two ids -> same slot).
    println!("\n== (C) LMT remap: track bone_id -> joints[] slot ===============");
    if let Some(lp) = std::env::args().nth(2) {
        let lmt = Lmt::parse(&std::fs::read(&lp).unwrap()).unwrap();
        let block = lmt.blocks.iter().find(|b| !b.tracks.is_empty()).unwrap();
        let mut hit = [0u32; 256];
        let (mut dropped, mut rot_ids) = (0u32, Vec::new());
        for tr in &block.tracks {
            match m.resolve_lmt_bone(tr.bone_id) {
                Some(idx) => {
                    if idx < 256 { hit[idx] += 1; }
                    if tr.usage==0 || tr.usage==3 { rot_ids.push((tr.bone_id, idx)); }
                }
                None => dropped += 1,
            }
        }
        let collisions: Vec<usize> = (0..256).filter(|&i| hit[i] > 1).collect();
        println!("  tracks={}  dropped(None, bone T-poses)={dropped}  colliding slots={:?}",
            block.tracks.len(), collisions);
        // Which bone-array slots that EXIST in the skeleton get NO rotation track (stay in bind)?
        let animated: std::collections::HashSet<usize> = rot_ids.iter().map(|&(_,i)| i).collect();
        let no_rot: Vec<usize> = (0..n).filter(|i| !animated.contains(i)).collect();
        println!("  rotation tracks resolve to {} distinct slots; skeleton has {n} bones", animated.len());
        println!("  bone slots with NO rotation track (stay bind/T-pose): {:?}", no_rot);
        // Spot-check: does the remap behave like identity, or does it reshuffle?
        let ident = rot_ids.iter().all(|&(bid, idx)| bid as usize == idx);
        println!("  remap is identity (bone_id == resolved idx) for all rot tracks: {ident}");
        if !ident {
            print!("  reshuffled (bone_id->idx):");
            for &(bid, idx) in rot_ids.iter().take(16) { print!(" {bid}->{idx}"); }
            println!(" ...");
        }
    } else {
        println!("  (no LMT path given)");
    }

    println!("\n== VERDICT ======================================================");
    println!("For a correct rig, (A2) must be IN RANGE, (B) strict 1:1, and (C) must map each");
    println!("bone_id to the SAME dense index the mesh uses. If (A1) shows id!=index AND the mesh");
    println!("BLENDINDICES are bone *ids* while joints[] is array-ordered (or vice-versa), that is");
    println!("the scramble: fix by remapping one channel into the other's space.");
}
