//! Compare two player bodies' LMT-id → bone mapping, parent ids and local bind transforms.
//! `cargo run --example probe_body_cmp -- a.mod b.mod`
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let ms: Vec<Model> = a.iter().map(|p| Model::parse(&std::fs::read(p).unwrap()).unwrap()).collect();
    println!("bones {} / {}", ms[0].bones.len(), ms[1].bones.len());
    for id in 0u8..60 {
        let r: Vec<_> = ms.iter().map(|m| m.resolve_lmt_bone(id).map(|i| {
            let b = &m.bones[i];
            let pid = if b.parent == 0xFF { 255 } else { m.bones[b.parent as usize].id };
            let l = b.local;
            format!("i{:2} p{:3} t({:6.1},{:6.1},{:6.1}) r0({:5.2},{:5.2},{:5.2}) r1({:5.2},{:5.2},{:5.2})", i, pid, l[3][0], l[3][1], l[3][2], l[0][0], l[0][1], l[0][2], l[1][0], l[1][1], l[1][2])
        })).collect();
        if r.iter().any(|x| x.is_some()) { println!("id {id:2}: {:?}\n        {:?}", r[0], r[1]); }
    }
}
