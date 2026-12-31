//! Which face tracks move inside a frame window vs outside? usage: probe_face_window <lmt> <block> <f0> <f1>
use re6_archive::lmt::{Lmt, TrackValue};
fn v(t: &re6_archive::lmt::Track, f: f32) -> Vec<f32> { match t.sample(f) { Some(TrackValue::Vec3(v)) => v.to_vec(), Some(TrackValue::Quat(q)) => q.to_vec(), None => vec![] } }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let b = &l.blocks[a[2].parse::<usize>().unwrap()];
    let (f0, f1): (u32, u32) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    for t in &b.tracks {
        let base = v(t, f0 as f32);
        let mut m = 0f32;
        for f in f0..=f1 { for (x, y) in v(t, f as f32).iter().zip(&base) { m = m.max((x - y).abs()); } }
        if m > 0.01 { println!("bone {:3} u{} maxdelta {:.3} at f0 {:?} mid {:?}", t.bone_id, t.usage, m, base.iter().map(|x| (x*1000.).round()/1000.).collect::<Vec<_>>(), v(t, ((f0+f1)/2) as f32).iter().map(|x| (x*1000.).round()/1000.).collect::<Vec<_>>()); }
    }
}
