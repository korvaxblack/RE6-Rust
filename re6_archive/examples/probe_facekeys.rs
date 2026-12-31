//! Face LMT: per track of a block, key count, |q| range for rotations, value range for vec3.
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lmt = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let bi: usize = a.get(2).map_or(1, |s| s.parse().unwrap());
    let b = &lmt.blocks[bi];
    println!("block id {} frames {}", b.id, b.frame_count);
    for t in &b.tracks {
        let (mut lo, mut hi) = ([f32::MAX; 4], [f32::MIN; 4]);
        let mut nmin = f32::MAX; let mut nmax = f32::MIN;
        for k in &t.frames {
            let v: Vec<f32> = match k.value { TrackValue::Quat(q) => { let n = q.iter().map(|x| x*x).sum::<f32>().sqrt(); nmin = nmin.min(n); nmax = nmax.max(n); q.to_vec() } TrackValue::Vec3(v) => v.to_vec() };
            for i in 0..v.len() { lo[i] = lo[i].min(v[i]); hi[i] = hi[i].max(v[i]); }
        }
        let last = t.frames.last().map_or(0, |k| k.time);
        println!("id {:3} u{} b{:2} keys {:3} last_t {:4} |q| {:.3}..{:.3} lo {:?} hi {:?} ref {:?}", t.bone_id, t.usage, t.buffer_type, t.frames.len(), last, nmin, nmax,
            lo.map(|x| (x*100.0).round()/100.0), hi.map(|x| (x*100.0).round()/100.0), t.reference.map(|x| (x*100.0).round()/100.0));
    }
}
