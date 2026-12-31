//! Which skeleton bones own the head's eye/lid vertices, and where are they?
//! `probe_face_rig <head.mod>` — for LMT face ids 100-122 (via `Model::resolve_lmt_bone`) prints
//! the skeleton index, bind local position, and the bind-space centroid/extent of every vertex
//! whose dominant influence is that bone. Answers "is 121/122 really the upper eyelid, and how far
//! does it sit from the eye joint (117/118)?" without rendering.
use re6_archive::model::Model;
use std::collections::BTreeMap;

fn main() {
    let p = std::env::args().nth(1).unwrap();
    let m = Model::parse(&std::fs::read(&p).unwrap()).unwrap();
    let mut acc: BTreeMap<u16, (Vec<[f32; 3]>, f32)> = BTreeMap::new();
    let data = std::fs::read(&p).unwrap();
    for d in m.decode(&data).unwrap() {
        for v in &d.vertices {
            let (bi, mut best) = (v.joints[0], v.weights[0]);
            for k in 1..4 {
                if v.weights[k] > best {
                    best = v.weights[k];
                }
            }
            let dom = (0..4).find(|&k| v.weights[k] == best).map(|k| v.joints[k]).unwrap_or(bi);
            if best < 0.5 {
                continue;
            }
            let e = acc.entry(dom).or_default();
            e.0.push(v.position);
            e.1 += best;
        }
    }
    for id in 100u8..=122 {
        let Some(idx) = m.resolve_lmt_bone(id) else { continue };
        let b = &m.bones[idx];
        let t = [b.local[3][0], b.local[3][1], b.local[3][2]];
        let Some((ps, _w)) = acc.get(&(idx as u16)) else {
            println!("lmt {id:3} -> skel {idx:3} bind {t:?} : NO dominant verts");
            continue;
        };
        let n = ps.len();
        let c = ps.iter().fold([0.0f32; 3], |mut a, p| { for k in 0..3 { a[k] += p[k] } a });
        let c = [c[0] / n as f32, c[1] / n as f32, c[2] / n as f32];
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in ps {
            for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); }
        }
        println!(
            "lmt {id:3} -> skel {idx:3} bind [{:.2},{:.2},{:.2}] verts {n:4} centroid [{:.2},{:.2},{:.2}] extent [{:.2},{:.2},{:.2}]",
            t[0], t[1], t[2],
            c[0], c[1], c[2], hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]
        );
    }
}
