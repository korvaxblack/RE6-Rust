//! Compare a part model's skeleton (head/hands) with the body skeleton.
//! For each part bone: its id, parent id, absolute bind position, and the body bone with the same
//! id (bind position delta). Also prints part mesh bounds and the dequant of both models.
//! Usage: probe_parts <body.mod> <part.mod>...
use re6_archive::model::Model;

fn pos(b: &re6_archive::model::ModBone) -> [f32; 3] {
    // `absolute` is the inverse bind (model->bone) in this crate's convention; invert via bevy-free math:
    // probe both readings so we can see which one matches.
    b.absolute[3]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let bd = std::fs::read(&a[0]).unwrap();
    let body = Model::parse(&bd).unwrap();
    println!("body: {} bones, dequant {:?}, bsphere {:?}", body.bones.len(), body.position_dequant(), body.header.bsphere);
    for p in &a[1..] {
        let d = std::fs::read(p).unwrap();
        let m = Model::parse(&d).unwrap();
        println!("\n== {p}\n{} bones, {} prims, dequant {:?}, bsphere {:?}, materials {:x?}",
            m.bones.len(), m.primitives.len(), m.position_dequant(), m.header.bsphere, m.material_ids);
        for (i, b) in m.bones.iter().enumerate() {
            let pid = if b.parent == 255 { 255 } else { m.bones[b.parent as usize].id };
            let body_match = body.bones.iter().position(|x| x.id == b.id);
            let delta = body_match.map(|j| {
                let (p0, p1) = (pos(b), pos(&body.bones[j]));
                ((p0[0]-p1[0]).powi(2)+(p0[1]-p1[1]).powi(2)+(p0[2]-p1[2]).powi(2)).sqrt()
            });
            let bparent = body_match.map(|j| { let bp = body.bones[j].parent; if bp == 255 {255} else {body.bones[bp as usize].id} });
            println!("  [{i:2}] id {:3} parent id {:3} abs.t {:?}  body idx {:?} body parent id {:?} |Δabs.t| {:?}",
                b.id, pid, pos(b).map(|x| (x*10.0).round()/10.0), body_match, bparent, delta.map(|x| (x*100.0).round()/100.0));
        }
        let remap: Vec<(usize, u8)> = m.bone_remap.iter().copied().enumerate().filter(|&(_, v)| v != 255 && v != 0xCD).collect();
        println!("  remap (lmt id -> idx): {:?}", &remap[..remap.len().min(40)]);
        let prims = m.decode(&d).unwrap();
        let mut lo = [f32::MAX; 3]; let mut hi = [f32::MIN; 3];
        let mut jmax = 0;
        for pr in &prims { for v in &pr.vertices { for k in 0..3 { lo[k]=lo[k].min(v.position[k]); hi[k]=hi[k].max(v.position[k]); } jmax = jmax.max(*v.joints.iter().max().unwrap()); } }
        println!("  mesh bounds {:?}..{:?}  max joint {}", lo.map(|x| x.round()), hi.map(|x| x.round()), jmax);
        for (pr, mp) in prims.iter().zip(&m.primitives) {
            println!("   prim marker {:04x} lod {:02x} mat {} layout {:08x} verts {}", mp.marker, mp.lod, mp.material_index(), mp.vertex_layout_hash, pr.vertices.len());
        }
    }
}
