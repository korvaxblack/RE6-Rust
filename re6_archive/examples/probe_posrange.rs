// Decoded vertex extents vs header AABB, and raw int16 range per axis (position dequant check).
//   cargo run --example probe_posrange --features bevy -- <model.mod>
use re6_archive::model::Model;
fn main() {
    let md = std::env::args().nth(1).unwrap();
    let d = std::fs::read(&md).unwrap();
    let m = Model::parse(&d).unwrap();
    println!("aabb min {:?}\naabb max {:?}", m.header.aabb_min, m.header.aabb_max);
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in m.decode(&d).unwrap() { for v in &p.vertices { for a in 0..3 { lo[a] = lo[a].min(v.position[a]); hi[a] = hi[a].max(v.position[a]); } } }
    println!("decoded min {lo:?}\ndecoded max {hi:?}");
}
