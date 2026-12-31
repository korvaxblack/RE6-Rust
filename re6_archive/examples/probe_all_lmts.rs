//! `probe_all_lmts [dir ...]` — bulk LMT coverage scan.
//!
//! Walks the given dirs (default: `../nativePC ../nativePC_dlc ../extracted_assets`) and parses
//! every loose `.lmt` **and** every LMT entry inside `.arc` archives (type hash 0x76820D81, read
//! in memory, so nothing has to be unpacked). Prints a summary matrix: file and block counts,
//! buffer types (unknown ones flagged), usage and joint_type histograms, LMT versions, and
//! anomalies (parse errors, panics, tracks that decoded no keys, keys past `frame_count`).
//! `VERBOSE=1` lists every anomaly instead of the first 20. `LIST=<substr>` prints each LMT whose
//! name contains `substr` (e.g. `LIST=pl0000` finds the archive holding every Leon bank).
use re6_archive::lmt::Lmt;
use re6_archive::Arc;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const LMT_HASH: u32 = 0x7682_0D81;
const KNOWN: [u8; 13] = [1, 2, 3, 4, 5, 6, 7, 9, 11, 12, 13, 14, 15];

#[derive(Default)]
struct Stats {
    files: usize,
    bytes: usize,
    blocks: usize,
    tracks: usize,
    versions: BTreeMap<u16, usize>,
    buffer: BTreeMap<u8, usize>,
    usage: BTreeMap<u8, usize>,
    joint: BTreeMap<u8, usize>,
    loops: usize,
    /// bank suffix (e.g. `PeA`, `MoA`) → file count
    banks: BTreeMap<String, usize>,
    anomalies: Vec<String>,
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("lmt" | "arc")) {
            out.push(p);
        }
    }
}

/// `pl0000PeA` → `PeA`: the trailing letters after the last digit.
fn bank_suffix(name: &str) -> String {
    let stem = name.rsplit(['/', '\\']).next().unwrap_or(name).trim_end_matches(".lmt");
    let tail = stem.trim_start_matches(|c: char| !c.is_ascii_digit());
    tail.trim_start_matches(|c: char| c.is_ascii_digit()).to_string()
}

fn scan(name: &str, bytes: &[u8], s: &mut Stats) {
    if std::env::var("LIST").is_ok_and(|f| name.contains(&f)) {
        println!("  {name} ({} B)", bytes.len());
    }
    s.files += 1;
    s.bytes += bytes.len();
    *s.banks.entry(bank_suffix(name)).or_default() += 1;
    let lmt = match std::panic::catch_unwind(|| Lmt::parse(bytes)) {
        Ok(Ok(l)) => l,
        Ok(Err(e)) => return s.anomalies.push(format!("{name}: parse error: {e}")),
        Err(_) => return s.anomalies.push(format!("{name}: PANIC in Lmt::parse")),
    };
    *s.versions.entry(lmt.version).or_default() += 1;
    for b in &lmt.blocks {
        s.blocks += 1;
        s.loops += (b.loop_frame >= 0) as usize;
        for t in &b.tracks {
            s.tracks += 1;
            *s.buffer.entry(t.buffer_type).or_default() += 1;
            *s.usage.entry(t.usage).or_default() += 1;
            *s.joint.entry(t.joint_type).or_default() += 1;
            let tag = format!("{name} block {} bone {} usage {} buf {}", b.id, t.bone_id, t.usage, t.buffer_type);
            match t.frames.last() {
                None => s.anomalies.push(format!("{tag}: no keys decoded")),
                Some(k) if b.frame_count > 0 && k.time >= b.frame_count => {
                    s.anomalies.push(format!("{tag}: last key {} >= frame_count {}", k.time, b.frame_count))
                }
                _ => {}
            }
        }
    }
}

fn main() {
    let mut dirs: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if dirs.is_empty() {
        dirs = ["../nativePC", "../nativePC_dlc", "../extracted_assets"].map(PathBuf::from).to_vec();
    }
    let mut paths = Vec::new();
    dirs.iter().for_each(|d| walk(d, &mut paths));
    // A panic is recorded as an anomaly; keep the default hook from spamming stderr.
    std::panic::set_hook(Box::new(|_| {}));

    let mut s = Stats::default();
    let mut arcs = 0;
    for p in &paths {
        let Ok(data) = std::fs::read(p) else { continue };
        if p.extension().is_some_and(|x| x == "lmt") {
            scan(&p.display().to_string(), &data, &mut s);
            continue;
        }
        let Ok(arc) = Arc::parse(&data) else { continue };
        arcs += 1;
        for e in arc.entries.iter().filter(|e| e.type_hash.0 == LMT_HASH) {
            let name = format!("{}:{}", p.file_name().unwrap().to_string_lossy(), e.name);
            match arc.read_entry(e) {
                Ok(bytes) => scan(&name, &bytes, &mut s),
                Err(err) => s.anomalies.push(format!("{name}: arc read error: {err}")),
            }
        }
    }

    let hist = |m: &BTreeMap<u8, usize>| m.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join("  ");
    println!("scanned {} archive(s) + loose files → {} LMT file(s), {:.1} MB", arcs, s.files, s.bytes as f64 / 1e6);
    println!("blocks {}  (looping {})   tracks {}", s.blocks, s.loops, s.tracks);
    println!("versions    {:?}", s.versions);
    println!("buffer_type {}", hist(&s.buffer));
    let unknown: Vec<_> = s.buffer.keys().filter(|b| !KNOWN.contains(b)).collect();
    println!("  unknown buffer types: {}", if unknown.is_empty() { "none".into() } else { format!("{unknown:?}") });
    println!("usage       {}", hist(&s.usage));
    println!("joint_type  {}", hist(&s.joint));
    let mut banks: Vec<_> = s.banks.iter().collect();
    banks.sort_by(|a, b| b.1.cmp(a.1));
    println!("bank suffixes ({} distinct, top 25) {}", banks.len(),
        banks.iter().take(25).map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join("  "));
    println!("anomalies   {}", s.anomalies.len());
    let verbose = std::env::var("VERBOSE").is_ok();
    for a in s.anomalies.iter().take(if verbose { usize::MAX } else { 20 }) {
        println!("  {a}");
    }
}
