// Parse every .sbc under the given dirs; report counts, attr histogram, failures.
use re6_archive::sbc::Sbc;
fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    if p.is_dir() { for e in std::fs::read_dir(p).unwrap().flatten() { walk(&e.path(), out) } }
    else if p.extension().is_some_and(|e| e == "sbc") { out.push(p.into()) }
}
fn main() {
    let mut files = vec![];
    for a in std::env::args().skip(1) { walk(a.as_ref(), &mut files) }
    files.sort();
    let (mut ok, mut bad, mut tris) = (0, 0, 0usize);
    let mut attrs = std::collections::BTreeMap::<u16, usize>::new();
    for f in &files {
        let d = std::fs::read(f).unwrap();
        match Sbc::parse(&d) {
            Ok(s) => { ok += 1; tris += s.tris.len();
                for t in &s.tris { *attrs.entry(t.attr).or_default() += 1 }
                if files.len() < 4 { println!("{}: groups {} tris {} verts {} aabb {:?}..{:?}", f.display(), s.groups.len(), s.tris.len(), s.vertices.len(), s.min, s.max) } }
            Err(e) => { bad += 1; println!("FAIL {} ({} B, hash {:02x?}): {e}", f.display(), d.len(), &d[4..8]) }
        }
    }
    println!("{ok} ok, {bad} failed, {tris} triangles");
    println!("attr histogram: {attrs:?}");
}
