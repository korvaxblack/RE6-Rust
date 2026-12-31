//! Dump `mFilter.mBloom` / `mColorFog` / `mBokeh` from a stage light XFS.
//! `cargo run --release --example probe_bloom -- <file.UNK#4B92D51A>`
use re6_archive::xfs::{Object, Value};

fn fmt(v: &Value) -> String {
    match v {
        Value::F32(x) => format!("{x}"),
        Value::F64(x) => format!("{x}"),
        Value::Int(x) => format!("{x}"),
        Value::Bool(x) => format!("{x}"),
        Value::Vec(v) => format!("{v:?}"),
        Value::Str(s) => format!("{s:?}"),
        _ => "?".into(),
    }
}

fn dump(o: &Object, indent: &str) {
    for (name, vals) in &o.props {
        for v in vals {
            match v {
                Value::Object(c) if c.props.is_empty() => println!("{indent}{name} {{}}"),
                Value::Object(c) => {
                    println!("{indent}{name} {{");
                    dump(c, &format!("{indent}  "));
                    println!("{indent}}}");
                }
                other => println!("{indent}{name} = {}", fmt(other)),
            }
        }
    }
}

fn main() {
    let p = std::env::args().nth(1).expect("path");
    let x = re6_archive::xfs::Xfs::parse(&std::fs::read(&p).unwrap()).expect("parse");
    let mut n = 0;
    let mut hit = |o: &Object, what: &str| {
        n += 1;
        println!("---- {what} #{} ({})", n, o.props.first().map(|(k, _)| k.as_str()).unwrap_or(""));
        dump(o, "  ");
    };
    x.root.walk(&mut |o| {
        for (what, key) in [("mFilter", "mFilter"), ("area", "mColorFog")] {
            if let Some(c) = o.obj(key) {
                if what == "mFilter" {
                    for sub in ["mBloom", "mBokeh"] {
                        if let Some(s) = c.obj(sub) {
                            hit(s, sub);
                        }
                    }
                } else {
                    hit(c, what);
                }
            }
        }
    });
    println!("objects: {n}");
}
