use re6_archive::model::Model;
fn main(){
    let md = std::env::args().nth(1).unwrap();
    let m = Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    // id -> array index map
    let mut id2idx = [255u16;256];
    for (i,b) in m.bones.iter().enumerate(){ id2idx[b.id as usize]=i as u16; }
    println!("idx  id  parent  child  | parent_as_idx_valid  parent_as_id->idx");
    let mut par_is_id_ok=0; let mut par_is_idx_ok=0;
    for (i,b) in m.bones.iter().enumerate(){
        let as_idx = if b.parent==0xFF {None} else if (b.parent as usize)<m.bones.len(){Some(b.parent as usize)}else{None};
        let as_id  = if b.parent==0xFF {None} else { let v=id2idx[b.parent as usize]; if v!=255 {Some(v as usize)} else {None} };
        // "valid" = parent index < i (topological) for a sane forward-composable tree
        if b.parent==0xFF || as_idx.map_or(false,|p|p<i){par_is_idx_ok+=1;}
        if b.parent==0xFF || as_id.map_or(false,|p|p<i){par_is_id_ok+=1;}
        println!("{:3} {:3} {:6} {:5}  | idx={:?}  id->{:?}", i, b.id, b.parent, b.child, as_idx, as_id);
    }
    println!("\ntopologically-valid (parent<child) count out of {}:", m.bones.len());
    println!("  interpret parent AS ARRAY INDEX: {}", par_is_idx_ok);
    println!("  interpret parent AS BONE ID    : {}", par_is_id_ok);
}
