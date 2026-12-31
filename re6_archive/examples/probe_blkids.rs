//! List (bone_id,usage) for a block, highlighting finger ids 24-39 (R) / 40-55 (L).
use re6_archive::lmt::Lmt;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let id: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let l = Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
    let b = l.blocks.iter().find(|b| b.id == id).expect("no block");
    let r: Vec<_> = b.tracks.iter().filter(|t| (24..=39).contains(&t.bone_id) && t.usage==0).map(|t| t.bone_id).collect();
    let lf: Vec<_> = b.tracks.iter().filter(|t| (40..=55).contains(&t.bone_id) && t.usage==0).map(|t| t.bone_id).collect();
    println!("{p} blk {id}: {} tracks; R-finger ids(u0)={:?}; L-finger ids(u0)={:?}", b.tracks.len(), r, lf);
    let mut all: Vec<_> = b.tracks.iter().map(|t|(t.bone_id,t.usage)).collect(); all.sort();
    println!("  all: {all:?}");
}
