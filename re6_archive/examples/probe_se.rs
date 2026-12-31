//! Render an SRQ request group to WAV: `probe_se <file.srq> <request> [out.wav]` (prints layers).
use re6_archive::sound::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let srq_path = std::path::Path::new(&a[1]);
    let no: u32 = a[2].parse().unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let (srq, banks) = load_srq(&root, srq_path).expect("srq");
    for r in srq.group_of(no) {
        let e = banks.get(r.bank).and_then(|b| b.as_ref()).and_then(|b| b.entry(r.prog, r.key).copied());
        println!("req {} bank {} prog {} key {} pan {:?} cents {} dB {:?} -> {:?}", r.no, srq.banks[r.bank], r.prog, r.key, r.pan, r.pitch_cents, r.vol_db, e);
    }
    let pcm = render(&srq, &banks, no);
    let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
    println!("{:.2} s stereo, peak {peak}", pcm.len() as f32 / 2.0 / RATE as f32);
    if let Some(out) = a.get(3) {
        std::fs::write(out, wav_bytes(&pcm, RATE)).unwrap();
    }
}
