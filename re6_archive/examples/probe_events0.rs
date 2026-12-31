// Print event collection 0 runs `(end_frame_exclusive, bits)` of LMT blocks: probe_events0 <lmt> <blk>..
use re6_archive::lmt::Lmt;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let l = Lmt::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    for id in &a[2..] {
        let id: usize = id.parse().unwrap();
        if let Some(b) = l.blocks.iter().find(|b| b.id == id) {
            println!("blk {id} frames {} events0 {:x?}", b.frame_count, b.events0);
        }
    }
}
