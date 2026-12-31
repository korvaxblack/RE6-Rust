//! LOD0 vertex extents per bone of a .mod (model space), plus overall. Used to locate the pistol
//! grip / shotgun pump in weapon space and the palm in the hand part's (wrist-local) space.
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let d = std::fs::read(&p).unwrap();
        let m = Model::parse(&d).unwrap();
        let prims = m.decode(&d).unwrap();
        let mut ext: std::collections::BTreeMap<u8, ([f32; 3], [f32; 3], usize)> = Default::default();
        for (dp, mp) in prims.iter().zip(&m.primitives) {
            if !mp.in_lod0() || mp.is_shadow_shell() { continue }
            for v in &dp.vertices {
                let j = v.joints[v.weights.iter().enumerate().fold(0, |b, (i, w)| if *w > v.weights[b] { i } else { b })];
                for key in [m.bones.get(j as usize).map_or(255, |b| b.id), 254] {
                    let e = ext.entry(key).or_insert(([f32::MAX; 3], [f32::MIN; 3], 0));
                    for k in 0..3 { e.0[k] = e.0[k].min(v.position[k]); e.1[k] = e.1[k].max(v.position[k]); }
                    e.2 += 1;
                }
            }
        }
        println!("{p}");
        for (id, (lo, hi, n)) in ext { println!("  bone {:3}{} n {n:5} min {lo:6.1?} max {hi:6.1?}", id, if id == 254 { "(all)" } else { "" }) }
    }
}
