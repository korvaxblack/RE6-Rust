// Parse every .lot under the given dirs; report instance counts by class and failures.
use re6_archive::lot::Layout;
fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    if p.is_dir() { for e in std::fs::read_dir(p).unwrap().flatten() { walk(&e.path(), out) } }
    else if p.extension().is_some_and(|e| e == "lot") { out.push(p.into()) }
}
fn main() {
    let mut files = vec![];
    for a in std::env::args().skip(1) { walk(a.as_ref(), &mut files) }
    files.sort();
    let verbose = files.len() == 1;
    let (mut ok, mut bad) = (0, 0);
    let mut classes = std::collections::BTreeMap::<String, usize>::new();
    for f in &files {
        match Layout::parse(&std::fs::read(f).unwrap()) {
            Ok(l) => { ok += 1;
                for i in &l.instances {
                    *classes.entry(format!("{} / {}", i.info_class, i.unit_class)).or_default() += 1;
                    if verbose { println!("{:3} {:20} {:6} {:16} pos {:8.1?} ang {:6.3?} scl {:4.2?}", i.id, i.info_class, i.unit_class, i.name, i.position, i.angle, i.scale) }
                } }
            Err(e) => { bad += 1; println!("FAIL {}: {e}", f.display()) }
        }
    }
    println!("{ok} ok, {bad} failed");
    for (c, n) in classes { println!("  {n:5}  {c}") }
}
