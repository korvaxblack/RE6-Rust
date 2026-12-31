//! `probe_wpslice <wp.mod> <mount x,y,z> <x0> <x1>`: y/z extents (j9 frame, scale 1) of the visible
//! weapon vertices whose x (j9 frame) lies in [x0, x1] — compares grip cross-sections across guns.
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let m = Model::parse(&d).unwrap();
    let dec = m.decode(&d).unwrap();
    let mt: Vec<f32> = a[2].split(',').map(|x| x.parse().unwrap()).collect();
    let (x0, x1): (f32, f32) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for (p, dp) in m.primitives.iter().zip(&dec) {
        if !p.in_lod0() || p.is_shadow_shell() || p.is_special_pass() { continue }
        for v in &dp.vertices {
            let q = [v.position[0] + mt[0], v.position[1] + mt[1], v.position[2] + mt[2]];
            if q[0] < x0 || q[0] > x1 { continue }
            for k in 0..3 { lo[k] = lo[k].min(q[k]); hi[k] = hi[k].max(q[k]); }
        }
    }
    println!("x [{x0},{x1}]: y {:.2}..{:.2} z {:.2}..{:.2}", lo[1], hi[1], lo[2], hi[2]);
}
