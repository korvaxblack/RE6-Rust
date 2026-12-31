//! Pairwise mean angular distance (degrees) between finger poses keyed at frame 0 of selected
//! blocks, per hand — to cluster clip-baked finger poses into discrete hand shapes.
//! Args: <assets root>. Sources are hard-coded below (bank path suffix, block id).
use re6_archive::lmt::{Lmt, TrackValue};
fn main() {
    let root = std::env::args().nth(1).unwrap();
    let pb = "PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000";
    let src: &[(&str, String, usize)] = &[
        ("TgA157", format!("uWp1012/soft/chara/pl/pl0000/motsoft/pl0000TgA.lmt"), 157),
        ("DmA219", format!("{pb}DmA.lmt"), 219), ("DmA201", format!("{pb}DmA.lmt"), 201),
        ("CoA39", format!("{pb}CoA.lmt"), 39), ("CoA89", format!("{pb}CoA.lmt"), 89),
        ("CoA141", format!("{pb}CoA.lmt"), 141), ("CoA185", format!("{pb}CoA.lmt"), 185),
        ("AcA59", format!("{pb}AcA.lmt"), 59), ("AcA93", format!("{pb}AcA.lmt"), 93),
        ("AcA99", format!("{pb}AcA.lmt"), 99), ("AcA101", format!("{pb}AcA.lmt"), 101),
        ("CoA203", format!("{pb}CoA.lmt"), 203), ("CoA195", format!("{pb}CoA.lmt"), 195),
        ("CoA191", format!("{pb}CoA.lmt"), 191), ("SpA157", format!("uWp1020/soft/chara/pl/pl0000/motsoft/pl0000SpA.lmt"), 157),
        ("BhA215", format!("{pb}BhA.lmt"), 215),
    ];
    let mut poses = vec![];
    for (n, p, id) in src {
        let l = Lmt::parse(&std::fs::read(format!("{root}/{p}")).unwrap()).unwrap();
        let b = l.blocks.iter().find(|b| b.id == *id).unwrap();
        let q = |j: u8| b.tracks.iter().find(|t| t.bone_id == j && t.usage == 0).and_then(|t| match t.sample(0.0) { Some(TrackValue::Quat(q)) => Some(q), _ => None });
        poses.push((n, (24..40).map(q).collect::<Vec<_>>(), (40..56).map(q).collect::<Vec<_>>()));
    }
    let d = |a: &[Option<[f32; 4]>], b: &[Option<[f32; 4]>]| -> Option<f32> {
        let v: Vec<f32> = a.iter().zip(b).filter_map(|(x, y)| Some((*x)?.iter().zip(&(*y)?).map(|(p, q)| p * q).sum::<f32>().abs().min(1.0).acos().to_degrees() * 2.0)).collect();
        if v.len() < 8 { None } else { Some(v.iter().sum::<f32>() / v.len() as f32) }
    };
    for (hand, k) in [("R", 1), ("L", 2)] {
        println!("== {hand}");
        let ps: Vec<_> = poses.iter().filter(|p| if k == 1 { p.1.iter().flatten().count() > 8 } else { p.2.iter().flatten().count() > 8 }).collect();
        print!("{:8}", ""); for p in &ps { print!("{:>8}", p.0) } println!();
        for a in &ps { print!("{:8}", a.0); for b in &ps { let (x, y) = if k == 1 { (&a.1, &b.1) } else { (&a.2, &b.2) }; print!("{:>8}", d(x, y).map_or("-".into(), |v| format!("{v:.1}"))) } println!(); }
    }
}
