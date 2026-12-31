//! `probe_sbc_flags <h_scr.sbc>...` — per-file count of triangles carrying each traversal/
//! interaction surface bit (`Sbc::surface_flags`): the map-interaction baseline per stage.
use re6_archive::sbc::Sbc;
fn main() {
    let bits = [(0x200, "up"), (0x400, "down/barrier"), (0x2000, "vault"), (0x4000, "cover?"), (0x8000, "low cover"),
        (0x10000, "wallstop 15"), (0x20000, "wallstop 18"), (0x400000, "cam-ignored")];
    for p in std::env::args().skip(1) {
        let sbc = Sbc::parse(&std::fs::read(&p).unwrap()).unwrap();
        let counts: Vec<String> = bits.iter().map(|&(b, n)| {
            format!("{n} {:#x}={}", b, sbc.tris.iter().filter(|t| sbc.surface_flags(t) & b != 0).count())
        }).collect();
        println!("{p}: {} tris | {}", sbc.tris.len(), counts.join(", "));
    }
}
