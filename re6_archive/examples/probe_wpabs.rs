//! Weapon .mod bones: local vs stored absolute matrices (is the mesh offset from bone 0?).
use re6_archive::model::Model;
fn main() {
    for p in std::env::args().skip(1) {
        let d = std::fs::read(&p).unwrap();
        let m = Model::parse(&d).unwrap();
        println!("{p}");
        for b in &m.bones { println!("  id {:3} local {:?}\n         abs   {:?}", b.id, b.local, b.absolute); }
    }
}
