// Histogram the endpoints of BC5 normal maps: unorm normals cluster around 128, snorm around 0/255.
fn main() {
    for p in std::env::args().skip(1) {
        let t = re6_archive::tex::Texture::parse(&std::fs::read(&p).unwrap()).unwrap();
        let mut h = [[0u32; 8]; 2];
        for (i, b) in t.mip0.chunks(8).enumerate() { h[i % 2][(b[0] / 32) as usize] += 1; h[i % 2][(b[1] / 32) as usize] += 1; }
        println!("{p}: {:?}\n  R {:?}\n  G {:?}", t.format, h[0], h[1]);
    }
}
