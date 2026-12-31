// Dump raw decoded keyframes for each rotation track: frame time, quat, norm, angle-from-identity.
// Looks for decode/timing pathologies the frame-0 snapshot can't show: denormalized quats (bounds
// wrong), keyframe times exceeding frame_count (relframe accumulation bug), or wild angle jumps
// between adjacent keys (quantization/interp blowup) -> the "random motion".
use re6_archive::model::Model;
use re6_archive::lmt::{Lmt, TrackValue};
fn main(){
    let md=std::env::args().nth(1).unwrap(); let lp=std::env::args().nth(2).unwrap();
    let m=Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let lmt=Lmt::parse(&std::fs::read(&lp).unwrap()).unwrap();
    let block=lmt.blocks.iter().find(|b|!b.tracks.is_empty()).unwrap();
    println!("block {} frame_count={} tracks={}", block.id, block.frame_count, block.tracks.len());
    for tr in &block.tracks {
        print!("\nbone_id={} usage={} buftype={} keys={} ", tr.bone_id, tr.usage, tr.buffer_type, tr.frames.len());
        let Some(idx)=m.resolve_lmt_bone(tr.bone_id) else { println!("(UNRESOLVED)"); continue };
        println!("-> idx{}", idx);
        if !(tr.usage==0||tr.usage==3){ println!("  (non-rotation; skipping detail)"); continue; }
        let mut prev_ang=f32::NAN;
        for (k,kf) in tr.frames.iter().enumerate(){
            if let TrackValue::Quat([w,x,y,z])=kf.value {
                let norm=(w*w+x*x+y*y+z*z).sqrt();
                let ang=2.0*(w/norm).abs().clamp(0.0,1.0).acos().to_degrees();
                let jump=if prev_ang.is_nan(){0.0}else{(ang-prev_ang).abs()};
                let flag=if norm<0.9||norm>1.1 {"  <-BADNORM"} else if jump>60.0 {"  <-BIGJUMP"} else {""};
                if k<6 || !flag.is_empty() {
                    println!("  key{:2} t={:3} q=({:+.3},{:+.3},{:+.3},{:+.3}) norm={:.3} ang={:5.1} {}",k,kf.time,w,x,y,z,norm,ang,flag);
                }
                prev_ang=ang;
            }
        }
        let last=tr.frames.last().unwrap().time;
        if last as f32 > block.frame_count as f32 { println!("  !! last key time {} > frame_count {}", last, block.frame_count); }
    }
}
