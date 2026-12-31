// Dump any XFS file as an indented property tree: `probe_xfs <file> [max_array]`.
use re6_archive::xfs::{Object, Value, Xfs};
fn dump(o: &Object, ind: usize, max: usize) {
    for (n, vs) in &o.props {
        let pad = " ".repeat(ind);
        if vs.len() == 1 {
            match &vs[0] { Value::Object(c) => { println!("{pad}{n}: <{:08X}>", c.class_hash); dump(c, ind + 2, max) }
                v => println!("{pad}{n} = {v:?}") }
        } else {
            println!("{pad}{n} [{}]", vs.len());
            for (i, v) in vs.iter().take(max).enumerate() {
                match v { Value::Object(c) => { println!("{pad}  [{i}] <{:08X}>", c.class_hash); dump(c, ind + 4, max) }
                    v => println!("{pad}  [{i}] {v:?}") }
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let max = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1000);
    let x = Xfs::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    println!("root <{:08X}>", x.root.class_hash);
    dump(&x.root, 2, max);
}
