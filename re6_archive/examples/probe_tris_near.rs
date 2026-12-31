//! `probe_tris_near <sbc> x y z r [flagmask]`: list triangles with a corner within r of the point.
use re6_archive::sbc::Sbc;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sbc = Sbc::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let p: Vec<f32> = a[2..5].iter().map(|s| s.parse().unwrap()).collect();
    let r: f32 = a[5].parse().unwrap();
    let mask = a.get(6).map_or(u32::MAX, |s| u32::from_str_radix(s.trim_start_matches("0x"), 16).unwrap());
    for t in &sbc.tris {
        let c = sbc.corners(t);
        let f = sbc.surface_flags(t);
        if f & mask == 0 && mask != u32::MAX { continue }
        let near = c.iter().any(|v| ((v[0]-p[0]).powi(2)+(v[1]-p[1]).powi(2)+(v[2]-p[2]).powi(2)).sqrt() < r);
        if !near { continue }
        let e1 = [c[1][0]-c[0][0], c[1][1]-c[0][1], c[1][2]-c[0][2]];
        let e2 = [c[2][0]-c[0][0], c[2][1]-c[0][1], c[2][2]-c[0][2]];
        let n = [e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0]];
        let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt().max(1e-9);
        println!("flags {f:#08x} n ({:.2},{:.2},{:.2}) {:?}", n[0]/l, n[1]/l, n[2]/l, c.map(|v| v.map(|x| x.round())));
    }
}
