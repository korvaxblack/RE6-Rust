use re6_archive::lmt::Lmt;
fn main() {
    for p in std::env::args().skip(1) {
        let l = Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
        let ids: Vec<_> = l.blocks.iter().filter(|b| !b.tracks.is_empty()).map(|b| b.id).collect();
        println!("{p}: {:?}", ids);
    }
}
