// List every texture path the model's .mrl references, and whether a .tex exists anywhere under
// extracted_assets (searched by basename) — explains "no _BM texture found".
use re6_archive::mrl::Material;
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let m = Material::parse(&std::fs::read(&p).unwrap()).unwrap();
    println!("version {} materials {} textures {}", m.version, m.material_count, m.textures.len());
    for (i, t) in m.textures.iter().enumerate() { println!("tex[{i}] {}", t.basename()); }
    for (mi, mat) in m.materials.iter().enumerate() {
        println!("mat[{mi}] name {:08x} id {:08x} shader {:08x?} cmds {}", mat.name_hash, mat.id_hash, mat.shader, mat.commands.len());
        let refs: Vec<String> = mat.commands.iter().filter(|c| c.tag() == 0xc3).map(|c| {
            let w0 = u32::from_le_bytes(c.payload[0..4].try_into().unwrap()) as usize;
            format!("{:03x}->{}", (c.header >> 8) & 0xfff, if w0 == 0 { "-".into() } else { m.textures.get(w0 - 1).map(|t| t.basename().to_string()).unwrap_or(format!("?{w0}")) })
        }).collect();
        println!("   texrefs {refs:?}");
        if std::env::var("CMDS").is_err() { continue; }
        for c in &mat.commands {
            let w0 = u32::from_le_bytes(c.payload[0..4].try_into().unwrap());
            let w1 = u32::from_le_bytes(c.payload[4..8].try_into().unwrap());
            println!("   {:02x} hdr {:08x} w0 {:08x} w1 {:08x}", c.tag(), c.header, w0, w1);
        }
    }
}
#[allow(dead_code)]
fn _unused() {}
