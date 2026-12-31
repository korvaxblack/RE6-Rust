// Deductive test of the "vertex joints are local palette offsets vs direct global bone indices"
// hypothesis. A skinned vertex is bound to bones that are physically NEAR it. So interpret each
// vertex's heaviest joint index as a DIRECT global bone index, look up that bone's bind-pose world
// position, and measure the distance to the vertex. If direct indexing is correct, distances are
// small (bones sit inside the flesh they drive). If the indices were really palette offsets, many
// vertices (e.g. feet) would resolve to bone 0/1 and land far away -> huge distances.
//
//   cargo run --example probe_skin --features bevy -- <model.mod>
use re6_archive::model::Model;
use re6_archive::bevy_bridge::build_rig;
use bevy::math::{Mat4, Vec3};

fn main() {
    let md = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&md).unwrap();
    let m = Model::parse(&d).unwrap();
    let rig = build_rig(&m.bones);
    let n = rig.locals.len();
    let mut bw = vec![Mat4::IDENTITY; n];
    for j in 0..n { bw[j] = match rig.parents[j] { Some(p) if p < j => bw[p]*rig.locals[j], _ => rig.locals[j] }; }
    let bpos: Vec<Vec3> = bw.iter().map(|mm| mm.to_scale_rotation_translation().2).collect();

    // model AABB diagonal, to express distances as a fraction of model size.
    let diag = (Vec3::from_array([m.header.aabb_max[0],m.header.aabb_max[1],m.header.aabb_max[2]])
              - Vec3::from_array([m.header.aabb_min[0],m.header.aabb_min[1],m.header.aabb_min[2]])).length();
    println!("bones={n}  model diag={diag:.1}");

    let prims = m.decode(&d).unwrap();
    println!("{:>4} {:>6} {:>9} {:>5} {:>5} | {:>8} {:>8} | sample joints[heavy]->bonepos dist", "prim","verts","remapId","jmin","jmax","meanDist","%diag");
    let mut g_sum = 0.0f64; let mut g_cnt = 0u64; let mut g_max = 0.0f32;
    for (pi, (prim, raw)) in prims.iter().zip(&m.primitives).enumerate() {
        // skip unskinned (all joints 0, weight [1,0,0,0]) effect/rigid meshes
        let skinned = prim.vertices.iter().any(|v| v.joints != [0;4] || v.weights[1] != 0.0);
        if !skinned { continue; }
        let (mut jmin, mut jmax) = (u16::MAX, 0u16);
        let mut sum = 0.0f64; let mut cnt = 0u64; let mut pmax = 0.0f32;
        for v in &prim.vertices {
            // heaviest influence
            let hi = (0..4).max_by(|&a,&b| v.weights[a].total_cmp(&v.weights[b])).unwrap();
            let j = v.joints[hi];
            jmin = jmin.min(j); jmax = jmax.max(j);
            if (j as usize) < n {
                let dd = Vec3::from_array(v.position).distance(bpos[j as usize]);
                sum += dd as f64; cnt += 1; pmax = pmax.max(dd);
            }
        }
        let mean = if cnt>0 { sum/cnt as f64 } else { 0.0 };
        g_sum += sum; g_cnt += cnt; g_max = g_max.max(pmax);
        let sample: Vec<String> = prim.vertices.iter().take(3).map(|v| {
            let hi=(0..4).max_by(|&a,&b| v.weights[a].total_cmp(&v.weights[b])).unwrap();
            format!("j{}@({:.0},{:.0},{:.0})->b({:.0},{:.0},{:.0})", v.joints[hi],
                v.position[0],v.position[1],v.position[2],
                bpos.get(v.joints[hi] as usize).map(|p|p.x).unwrap_or(0.0),
                bpos.get(v.joints[hi] as usize).map(|p|p.y).unwrap_or(0.0),
                bpos.get(v.joints[hi] as usize).map(|p|p.z).unwrap_or(0.0))
        }).collect();
        println!("{:>4} {:>6} {:>9} {:>5} {:>5} | {:>8.1} {:>7.1}% | {}",
            pi, prim.vertices.len(), raw.bone_remap_id, jmin, jmax, mean, mean/diag as f64*100.0, sample.join("  "));
    }
    let gm = if g_cnt>0 { g_sum/g_cnt as f64 } else {0.0};
    println!("\nGLOBAL mean heavy-bone distance = {:.2} ({:.1}% of diag), max = {:.1}", gm, gm/diag as f64*100.0, g_max);

    // Semantic-coherence statistics: if indices are DIRECT global, left flesh binds to left bones
    // and foot flesh binds to foot bones. A palette-offset misread would scramble both ~randomly.
    let (mut lat_ok, mut lat_tot) = (0u64, 0u64);
    let (mut foot_ok, mut foot_tot) = (0u64, 0u64);
    for prim in &prims {
        let skinned = prim.vertices.iter().any(|v| v.joints != [0;4] || v.weights[1] != 0.0);
        if !skinned { continue; }
        for v in &prim.vertices {
            let hi = (0..4).max_by(|&a,&b| v.weights[a].total_cmp(&v.weights[b])).unwrap();
            let j = v.joints[hi] as usize; if j >= n { continue; }
            let bp = bpos[j];
            // laterality: only count vertices clearly off-center (|x|>5% diag)
            if v.position[0].abs() > 0.05*diag && bp.x.abs() > 1.0 {
                lat_tot += 1;
                if v.position[0].signum() == bp.x.signum() { lat_ok += 1; }
            }
            // foot region: low-Y vertices should bind to low-Y bones
            if v.position[1] < 0.10*diag {
                foot_tot += 1;
                if bp.y < 0.15*diag { foot_ok += 1; }
            }
        }
    }
    println!("laterality match (off-center verts): {}/{} = {:.1}%", lat_ok, lat_tot, 100.0*lat_ok as f64/lat_tot.max(1) as f64);
    println!("foot-region verts -> low bones:      {}/{} = {:.1}%", foot_ok, foot_tot, 100.0*foot_ok as f64/foot_tot.max(1) as f64);
    println!("Interpretation: ~100% coherence => DIRECT global indices correct (laterality+feet preserved).");
    println!("                ~50% (random) + feet->root => palette-offset indirection needed.");
}
