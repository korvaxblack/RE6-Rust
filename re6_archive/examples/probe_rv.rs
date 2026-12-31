//! Dump a stage reverb zone file (`<stage>/sound/se/scr/<stage>/snd_<stage>_rv.zon`) as text.
//! usage: `cargo run --release --example probe_rv -- s1200 [max_depth]`
use re6_archive::xfs::{Object, Value};

fn show(o: &Object, depth: usize, max: usize) {
    let pad = "  ".repeat(depth);
    for (name, vs) in &o.props {
        for v in vs {
            match v {
                Value::Object(n) if depth < max => {
                    println!("{pad}{name} {{");
                    show(n, depth + 1, max);
                    println!("{pad}}}");
                }
                Value::Object(_) => println!("{pad}{name} {{…}}"),
                Value::Vec(v) => println!("{pad}{name} = {v:?}"),
                Value::Raw(v) => println!("{pad}{name} = raw({}B)", v.len()),
                Value::ResourceRef { resource_type, path, .. } => println!("{pad}{name} = ref {resource_type}:{path}"),
                Value::Str(s) => println!("{pad}{name} = \"{s}\""),
                other => println!("{pad}{name} = {other:?}"),
            }
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let stage = args.next().unwrap_or_else(|| "s1200".into());
    let max: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(6);
    let path = format!("{}/../extracted_assets/{stage}/sound/se/scr/{stage}/snd_{stage}_rv.zon", env!("CARGO_MANIFEST_DIR"));
    let d = std::fs::read(&path).expect("read zon");
    // `.zon` header: u32 magic "zon\0", u32 hash, u32 name_len, name, u32 class_hash, u32 ?;
    // header size = 12 + name_len + 8 (verified 31/32/34/29 across s1200's four zon files).
    let off = d.windows(4).position(|w| w == b"XFS\0").expect("XFS payload");
    let name_len = u32::from_le_bytes(d[8..12].try_into().unwrap()) as usize;
    println!("{path} ({} bytes, header {} = 12+{}+8?) {}", d.len(), off, name_len, String::from_utf8_lossy(&d[12..12 + name_len]));
    let x = re6_archive::xfs::Xfs::parse(&d[off..]).expect("parse zon");
    show(&x.root, 0, max);
}
