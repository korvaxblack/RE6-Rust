use re6_archive::equipment::{BankSet, Moveset};
use std::path::Path;
fn main(){
 let (m,_)=Moveset::load(Path::new("../extracted_assets"),"pl0000",None).unwrap();
 for set in [BankSet::A, BankSet::B] {
   let banks = match set { BankSet::A=>&m.a, BankSet::B=>&m.b };
   for l in banks { for b in &l.blocks { if (405..=460).contains(&b.id) && !b.tracks.is_empty() { println!("{:?} id {} frames {} cam {:?}", set, b.id, b.frame_count, b.camera.as_ref().map(|c|c.remap)); } } }
 }
}
