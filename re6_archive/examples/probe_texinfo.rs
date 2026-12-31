//! Print format / size / mips of .tex files.
use re6_archive::tex::Texture;
fn main() {
    for p in std::env::args().skip(1) {
        match Texture::parse(&std::fs::read(&p).unwrap()) {
            Ok(t) => println!("{:?} {}x{} mips {} {}", t.format, t.width, t.height, t.mip_count, p.rsplit('/').next().unwrap()),
            Err(e) => println!("ERR {e} {p}"),
        }
    }
}
