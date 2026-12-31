// Do the STORED LOCAL matrices carry real per-bone rest orientations, or are they identity-rotation
// pure translations? And do the ABSOLUTE (model-space bind) matrices carry real orientations?
// If locals are all identity-rot but absolutes are oriented, then build_rig threw away each bone's
// rest orientation -> applying a parent-relative anim quat on top of an unoriented rest frame warps
// the limb (the real distortion, independent of indices/weights/lengths).
use re6_archive::model::Model;
use re6_archive::bevy_bridge::bone_matrix;
fn main(){
    let md=std::env::args().nth(1).unwrap();
    let m=Model::parse(&std::fs::read(&md).unwrap()).unwrap();
    let (mut loc_nonident, mut abs_nonident)=(0,0);
    let (mut loc_ang_sum, mut abs_ang_sum)=(0.0f32,0.0f32);
    for b in &m.bones {
        let (_,rl,_)=bone_matrix(&b.local).to_scale_rotation_translation();
        let (_,ra,_)=bone_matrix(&b.absolute).to_scale_rotation_translation();
        let al=2.0*rl.normalize().w.abs().clamp(0.0,1.0).acos().to_degrees();
        let aa=2.0*ra.normalize().w.abs().clamp(0.0,1.0).acos().to_degrees();
        loc_ang_sum+=al; abs_ang_sum+=aa;
        if al>1.0 {loc_nonident+=1;}
        if aa>1.0 {abs_nonident+=1;}
    }
    let n=m.bones.len();
    println!("bones={n}");
    println!("LOCAL  matrices with non-identity rotation (>1deg): {loc_nonident}/{n}  mean rot angle={:.1}deg", loc_ang_sum/n as f32);
    println!("ABSOLUTE matrices with non-identity rotation(>1deg): {abs_nonident}/{n}  mean rot angle={:.1}deg", abs_ang_sum/n as f32);
    // Derive TRUE parent-relative rest rotation from absolutes: Rlocal = inv(Rabs[parent])*Rabs[child]
    let mut derived_nonident=0; let mut dsum=0.0f32; let mut cnt=0;
    for (i,b) in m.bones.iter().enumerate(){
        if b.parent==0xFF || b.parent as usize>=n {continue;}
        let ap=bone_matrix(&m.bones[b.parent as usize].absolute);
        let ac=bone_matrix(&b.absolute);
        let rel=ap.inverse()*ac;
        let (_,rr,_)=rel.to_scale_rotation_translation();
        let ar=2.0*rr.normalize().w.abs().clamp(0.0,1.0).acos().to_degrees();
        dsum+=ar; cnt+=1; if ar>1.0{derived_nonident+=1;}
        if i<10 {println!("  bone{i}: derived parent-rel rest rot = {:.1}deg", ar);}
    }
    println!("DERIVED parent-relative rest rot (from absolutes) non-identity: {derived_nonident}/{cnt}  mean={:.1}deg", dsum/cnt.max(1) as f32);
    println!("\nIf LOCAL~0deg everywhere but ABSOLUTE/DERIVED are large, stored locals dropped the");
    println!("rest orientation; the anim quat must be composed with the derived rest rot, not replace an identity.");
}
