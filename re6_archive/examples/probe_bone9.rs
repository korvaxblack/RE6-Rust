//! Per clip: IK target (8/13 u1) vs attach (252/253 u0/u1/u2) at f0 — is the attach point the
//! wrist, or offset from it (a grip point)? `probe_bone9 <lmt>...`
fn main() {
    for p in std::env::args().skip(1) {
        let l = re6_archive::lmt::Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
        for i in l.clip_starts() {
            let c = l.clip(i).unwrap();
            let v = |id: u8, u: u8| c.tracks.iter().find(|t| t.bone_id == id && t.usage == u).and_then(|t| t.sample(0.0)).map(|v| format!("{v:.1?}")).unwrap_or("-".into());
            if v(252, 1) == "-" { continue }
            println!("clip {i:3} b{:3} | 8u1 {} 252u1 {} 252u2 {} | 13u1 {} 253u1 {} 253u2 {}", c.id, v(8, 1), v(252, 1), v(252, 2), v(13, 1), v(253, 1), v(253, 2));
        }
    }
}
