//! Dump a ready/base `.UNK#14EA8095` XFS: `cargo run --example probe_base_xfs -- <file>`.
fn main() {
    let p = std::env::args().nth(1).expect("path");
    let x = re6_archive::transforms::ReadyXfs::parse(&std::fs::read(&p).unwrap()).expect("parse");
    for (name, items) in &x.groups {
        println!("{name}:");
        for i in items {
            println!("  type {} order {} mode {} joint {} vec {:?}", i.kind, i.order, i.mode, i.joint_no, i.vector);
        }
    }
}
