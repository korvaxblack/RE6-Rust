// Per vertex-layout agreement of decoded normals vs triangle face normals across stage scenery.
use re6_archive::model::Model;
use std::collections::BTreeMap;
fn walk(p: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    if p.is_dir() { for e in std::fs::read_dir(p).unwrap().flatten() { walk(&e.path(), out) } }
    else if p.extension().is_some_and(|e| e == "mod") && p.to_string_lossy().contains("/stage/") { out.push(p.into()) }
}
fn main() {
    let mut files = vec![];
    walk(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets")), &mut files);
    let mut stats: BTreeMap<u32, (usize, usize, usize)> = BTreeMap::new();
    for f in files {
        let Ok(d) = std::fs::read(&f) else { continue };
        let Ok(m) = Model::parse(&d) else { continue };
        let Ok(prims) = m.decode(&d) else { continue };
        for (p, meta) in prims.iter().zip(&m.primitives) {
            let e = stats.entry(meta.vertex_layout_hash).or_default();
            for t in p.indices.chunks(3) {
                let v = |k: usize| p.vertices[t[k] as usize];
                let (a, b, c) = (v(0).position, v(1).position, v(2).position);
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if l < 1e-3 { continue }
                let vn = v(0).normal;
                let d = (n[0] * vn[0] + n[1] * vn[1] + n[2] * vn[2]) / l;
                e.2 += 1;
                if d.abs() > 0.7 { e.0 += 1 }
                if d < -0.7 { e.1 += 1 }
            }
        }
    }
    for (h, (ok, neg, tot)) in stats { println!("{h:08X} agree {ok}/{tot} (opposed {neg})") }
}
