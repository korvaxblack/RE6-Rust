// Dump bones (id, parent, local matrix, inverse-bind ("absolute") matrix) of a .mod.
// `probe_weapon <mod> [ids,...]`: how a weapon is authored relative to its grip / hand socket.
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let only: Vec<u8> = a.get(2).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    println!("== {}: bones {} prims {}", a[1], m.bones.len(), m.primitives.len());
    for b in &m.bones {
        if !only.is_empty() && !only.contains(&b.id) { continue; }
        let r = |m: &[[f32; 3]; 4]| m.iter().map(|r| format!("[{:6.2} {:6.2} {:6.2}]", r[0], r[1], r[2])).collect::<Vec<_>>().join(" ");
        println!("  id {:3} parent {:3}\n    local {}\n    abs   {}", b.id, b.parent, r(&b.local), r(&b.absolute));
    }
}
