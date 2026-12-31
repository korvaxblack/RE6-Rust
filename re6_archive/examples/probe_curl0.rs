//! Per-hand mean angular difference between finger poses of (lmt:block:frame) sources.
//! `probe_curl0 a.lmt:219:0 b.lmt:185:0 ...` — prints pairwise R/L differences (deg).
use re6_archive::lmt::{Lmt, TrackValue};
use std::collections::HashMap;
fn main() {
    let srcs: Vec<(String, HashMap<u8, [f32; 4]>)> = std::env::args().skip(1).map(|s| {
        let v: Vec<&str> = s.split(':').collect();
        let l = Lmt::parse(&std::fs::read(v[0]).unwrap()).unwrap();
        let b = l.blocks.iter().find(|b| b.id == v[1].parse::<usize>().unwrap()).expect("block");
        let mut f: f32 = v[2].parse().unwrap();
        if f < 0.0 { f = b.frame_count as f32 - 1.0 }
        let m = b.tracks.iter().filter(|t| (24..56).contains(&t.bone_id) && t.usage == 0)
            .filter_map(|t| match t.sample(f) { Some(TrackValue::Quat(q)) => Some((t.bone_id, q)), _ => None }).collect();
        (format!("{}:{}:{}", v[0].rsplit('/').next().unwrap(), v[1], v[2]), m)
    }).collect();
    let ang = |a: [f32; 4], b: [f32; 4]| { let d = (a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3]).abs().min(1.0); 2.0 * d.acos().to_degrees() };
    for i in 0..srcs.len() { for j in i + 1..srcs.len() {
        let diff = |r: std::ops::Range<u8>| {
            let v: Vec<f32> = r.filter_map(|id| Some(ang(*srcs[i].1.get(&id)?, *srcs[j].1.get(&id)?))).collect();
            if v.is_empty() { None } else { Some((v.iter().sum::<f32>() / v.len() as f32).round()) }
        };
        println!("{:28} vs {:28} R {:?} L {:?}", srcs[i].0, srcs[j].0, diff(24..40), diff(40..56));
    }}
}
