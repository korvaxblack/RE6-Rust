use re6_archive::{sbc::Sbc, stage::StageFiles};
fn main() {
    let stage = std::env::args().nth(1).unwrap_or("s1200".into());
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let f = StageFiles::discover(&root, &stage);
    for p in &f.collision {
        let d = std::fs::read(p).unwrap();
        let s = Sbc::parse(&d).unwrap();
        println!("{} tris {} attrs {}", p.display(), s.tris.len(), s.attr_flags.len());
        let ng = u16::from_le_bytes([d[0x10], d[0x11]]) as usize;
        let nn = u32::from_le_bytes(d[0x14..0x18].try_into().unwrap()) as usize;
        let nt = s.tris.len(); let nv = s.vertices.len();
        let ao = 0x50 + ng * 80 + nn * 10 + nt * 32 + nv * 16;
        for (i, _) in s.attr_flags.iter().enumerate() {
            let r = &d[ao + i * 32..ao + i * 32 + 32];
            let ws: Vec<String> = r.chunks(4).map(|c| format!("{:08x}", u32::from_le_bytes(c.try_into().unwrap()))).collect();
            let (mut fl, mut wa) = (0, 0);
            for t in s.tris.iter().filter(|t| t.attr as usize == i) { if t.normal[1].abs() >= 0.5 { fl += 1 } else { wa += 1 } }
            println!("  attr {i:2}: {} floor {fl} wall {wa}", ws.join(" "));
        }
        println!("  trailing bytes after attrs: {}", d.len() as isize - (ao + s.attr_flags.len() * 32) as isize);
    }
}
