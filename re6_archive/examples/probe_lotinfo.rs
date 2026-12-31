// `probe_lotinfo <lot> [class-substring]`: dump every field of the `cSetInfo*` objects (optionally
// only classes containing the substring). Used to read ladder/gimmick parameters (cSetInfoSmVLadder).
use re6_archive::{lot::Layout, xfs::{Object, Value}};
fn show(o: &Object, depth: usize) {
    for (n, vs) in &o.props {
        for v in vs {
            match v {
                Value::Object(c) => { println!("{:w$}{n}: <{:08x}>", "", c.class_hash, w = depth * 2); show(c, depth + 1) }
                Value::Str(s) => println!("{:w$}{n}: {:?}", "", s.chars().filter(|c| c.is_ascii()).collect::<String>(), w = depth * 2),
                Value::Raw(r) => println!("{:w$}{n}: raw {} B {:02x?}", "", r.len(), &r[..r.len().min(16)], w = depth * 2),
                v => println!("{:w$}{n}: {v:?}", "", w = depth * 2),
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = Layout::parse(&std::fs::read(&a[0]).unwrap()).unwrap();
    for i in l.instances.iter().filter(|i| a.get(1).is_none_or(|f| i.info_class.contains(f.as_str()))) {
        println!("== {} {} {}", i.id, i.info_class, i.unit_class);
        show(&i.info, 1);
    }
}
