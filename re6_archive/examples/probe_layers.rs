//! `probe_layers <lmt> <id>...` — raw (unmerged) track sets of block id and its odd partner:
//! which bones each layer keys and how much each rotation track moves (deg range).
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = Lmt::parse(&std::fs::read(&a[0]).unwrap()).unwrap();
    for id in a[1..].iter().map(|s| s.parse::<usize>().unwrap()) {
        for bid in [id, id | 1] {
            let Some(b) = l.blocks.iter().find(|b| b.id == bid) else { println!("block {bid}: none"); continue };
            let mut s = String::new();
            for t in &b.tracks {
                let mv = if t.usage == 0 { let q0 = match t.sample(0.0) { Some(TrackValue::Quat(q)) => q, _ => [1.,0.,0.,0.] };
                    (0..b.frame_count).map(|f| match t.sample(f as f32) { Some(TrackValue::Quat(q)) => 2.0*(q.iter().zip(q0).map(|(a,b)| a*b).sum::<f32>().abs().min(1.0)).acos().to_degrees(), _ => 0.0 }).fold(0f32, f32::max) } else { -1.0 };
                s += &format!(" {}u{}:{:.0}", t.bone_id, t.usage, mv);
            }
            println!("block {bid}: {} f, {} tracks:{s}", b.frame_count, b.tracks.len());
        }
    }
}
