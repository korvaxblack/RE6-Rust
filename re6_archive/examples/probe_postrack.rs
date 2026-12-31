// The two foot bones (idx45,idx50) carry usage=1 LOCAL-POSITION tracks that pose_at drops. Are the
// values near the bind local translation (=> small anim around rest, SAFE to apply as replacement),
// or wildly different (=> different space/scale, the source of the old 140-668% stretch)? Compare
// each position key to the bone's bind local translation.
use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
use re6_archive::bevy_bridge::bone_matrix;
fn main(){
    let md=std::env::args().nth(1).unwrap(); let lp=std::env::args().nth(2).unwrap();
    let m=Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt=Lmt::parse(&std::fs::read(&lp).unwrap()).unwrap();
    let block=lmt.blocks.iter().find(|b|!b.tracks.is_empty()).unwrap();
    for tr in &block.tracks {
        if tr.usage!=1 && tr.usage!=4 {continue;}
        let Some(idx)=m.resolve_lmt_bone(tr.bone_id) else {continue};
        let bl=bone_matrix(&m.bones[idx].local);
        let bt=bl.w_axis; // translation column
        println!("\nbone_id={} usage={} idx={} buftype={} keys={}", tr.bone_id, tr.usage, idx, tr.buffer_type, tr.frames.len());
        println!("  BIND local translation = ({:+.3},{:+.3},{:+.3})  |len={:.3}", bt.x,bt.y,bt.z, bt.truncate().length());
        for (k,kf) in tr.frames.iter().enumerate(){
            if let TrackValue::Vec3([x,y,z])=kf.value{
                let d=((x-bt.x).powi(2)+(y-bt.y).powi(2)+(z-bt.z).powi(2)).sqrt();
                if k<8 { println!("  key{:2} t={:3} pos=({:+.3},{:+.3},{:+.3}) |len={:7.3}  dist-from-bind={:7.3}",k,kf.time,x,y,z,(x*x+y*y+z*z).sqrt(),d); }
            }
        }
    }
    // Also show the bind translations of ALL leg-chain bones for context.
    println!("\nLeg-chain bind local translations:");
    for idx in [41usize,42,43,44,45,47,48,49,50]{
        let t=bone_matrix(&m.bones[idx].local).w_axis;
        println!("  idx{:2} id{:2}: ({:+.3},{:+.3},{:+.3}) |len={:.3}", idx, m.bones[idx].id, t.x,t.y,t.z, t.truncate().length());
    }
}
