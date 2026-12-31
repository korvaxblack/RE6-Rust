//! Dump entry-level (non-key) fields of pl camera list entries: `probe_camlist <file> <idx>...`
use re6_archive::xfs::{Value, Xfs};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let x = Xfs::parse(&std::fs::read(&a[1]).unwrap()).unwrap();
    let arr = x.root.obj("mCameraList").unwrap().get("mpArray").unwrap();
    println!("entries {}", arr.len());
    for s in &a[2..] {
        let i: usize = s.parse().unwrap();
        let Value::Object(e) = &arr[i] else { continue };
        let f: Vec<String> = e
            .props
            .iter()
            .filter(|(_, v)| !matches!(v.first(), Some(Value::Object(_))))
            .map(|(n, v)| format!("{n}={:?}", v))
            .collect();
        println!("[{i}] {}", f.join(" "));
        if let Some(keys) = e.obj("mCameraInfo3List").and_then(|o| o.get("mpArray")) {
            for k in keys {
                let Value::Object(k) = k else { continue };
                let p = |n: &str| k.obj(n).map(|o| (o.vec3("mCameraPos"), o.vec3("mTargetPos"), (o.first("mFov").cloned(), o.first("mRoll").cloned())));
                println!("    t={:?} mid={:?} up={:?}", k.first("mTime"), p("mMiddle"), p("mUp"));
            }
        }
    }
}
