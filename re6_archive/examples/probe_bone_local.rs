//! Print bind local matrices for bone ids: `probe_bone_local <mod> <id,...>`.
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = Model::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    for id in a[2].split(',').map(|s| s.parse::<u8>().unwrap()) {
        let i = m.resolve_lmt_bone(id).unwrap();
        println!("id {id} idx {i} parent {} local {:?}", m.bones[i].parent, m.bones[i].local);
    }
}
