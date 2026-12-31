//! Write the top mip of a BC1/BC3 `.tex` as a `.dds` (view/convert with ImageMagick):
//! `cargo run --example tex2dds -- in.tex out.dds`.
use re6_archive::tex::{TexFormat, Texture};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = Texture::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let (fourcc, bs) = match t.format { TexFormat::Bc1 { .. } => (*b"DXT1", 8), TexFormat::Bc3 { .. } => (*b"DXT5", 16), f => panic!("unsupported {f:?}") };
    let size = t.width.div_ceil(4) * t.height.div_ceil(4) * bs;
    let mut h: Vec<u8> = b"DDS ".to_vec();
    for v in [124u32, 0x81007, t.height, t.width, size, 0, 1] { h.extend(v.to_le_bytes()) }
    h.extend([0u8; 44]);
    for v in [32u32, 4] { h.extend(v.to_le_bytes()) }
    h.extend(fourcc);
    for v in [0u32, 0, 0, 0, 0, 0x1000, 0, 0, 0, 0] { h.extend(v.to_le_bytes()) }
    h.extend(&t.gpu_mip_chain().0[..size as usize]);
    std::fs::write(&a[2], h).unwrap();
}
