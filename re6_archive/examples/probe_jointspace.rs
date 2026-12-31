// Decisive A/B: are vertex BLENDINDICES dense bone-ARRAY indices or raw RE6 bone IDs?
// For every weighted influence j, measure distance from the vertex to
//   (H_idx) bone array slot j                 -> joints[j]
//   (H_id)  bone whose stored `id == j`       -> joints[id_to_idx[j]]
// The correct hypothesis yields small distances and every value resolvable.
//   cargo run --example probe_jointspace --features bevy -- <model.mod>...
use bevy::math::{Mat4, Vec3};
use re6_archive::bevy_bridge::build_rig;
use re6_archive::model::Model;

fn main() {
    for md in std::env::args().skip(1) {
        let d = std::fs::read(&md).unwrap();
        let Ok(m) = Model::parse(&d) else { continue };
        let n = m.bones.len();
        if n == 0 { continue; }
        let rig = build_rig(&m.bones);
        let mut bw = vec![Mat4::IDENTITY; n];
        for j in 0..n { bw[j] = match rig.parents[j] { Some(p) if p < j => bw[p] * rig.locals[j], _ => rig.locals[j] }; }
        let bpos: Vec<Vec3> = bw.iter().map(|w| w.w_axis.truncate()).collect();
        let mut id_to_idx = [usize::MAX; 256];
        for (i, b) in m.bones.iter().enumerate() { id_to_idx[b.id as usize] = i; }
        let (mut si, mut ci, mut sd, mut cd, mut unres_id, mut unres_idx, mut tot) = (0f64, 0u64, 0f64, 0u64, 0u64, 0u64, 0u64);
        let mut maxj = 0u16; let mut per = vec![(0u64,0f64,0f64,Vec3::ZERO); 256];
        for p in m.decode(&d).unwrap() {
            for v in &p.vertices {
                for l in 0..4 {
                    if v.weights[l] <= 0.25 { continue; }
                    let j = v.joints[l]; maxj = maxj.max(j); tot += 1;
                    let pos = Vec3::from_array(v.position);
                    { let e=&mut per[j as usize]; e.0+=1; e.3+=pos; if (j as usize)<n { e.1+=pos.distance(bpos[j as usize]) as f64; } if id_to_idx[j as usize]!=usize::MAX { e.2+=pos.distance(bpos[id_to_idx[j as usize]]) as f64; } }
                    if (j as usize) < n { si += pos.distance(bpos[j as usize]) as f64; ci += 1; } else { unres_idx += 1; }
                    match id_to_idx.get(j as usize) { Some(&k) if k != usize::MAX => { sd += pos.distance(bpos[k]) as f64; cd += 1; } _ => unres_id += 1 }
                }
            }
        }
        let ids_eq = m.bones.iter().enumerate().all(|(i, b)| b.id as usize == i);
        println!("{md}\n  bones={n} id==idx:{ids_eq} maxBLENDINDEX={maxj} infl={tot}\n  H_idx mean={:.2} unresolved={unres_idx}\n  H_id  mean={:.2} unresolved={unres_id}",
            si / ci.max(1) as f64, sd / cd.max(1) as f64);
        if std::env::var("PER").is_ok() { for (j,e) in per.iter().enumerate() { if e.0==0 {continue;} let c=e.3/e.0 as f32; let k=id_to_idx[j]; println!("  j{j:3} n={:6} centroid=({:6.1},{:6.1},{:6.1}) idx: d={:6.1} bone={:?}  id: d={:6.1} bone={}", e.0,c.x,c.y,c.z,e.1/e.0 as f64, bpos.get(j).map(|p|(p.x as i32,p.y as i32,p.z as i32)), if k==usize::MAX {f64::NAN} else {e.2/e.0 as f64}, if k==usize::MAX {"-".into()} else {format!("{:?}",(k,bpos[k].x as i32,bpos[k].y as i32,bpos[k].z as i32))}); } }
    }
}
