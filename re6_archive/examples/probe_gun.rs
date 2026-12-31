//! Dump a weapon's shot data: `probe_gun <id> [outdir]` — gun-tool work sets and every SREQ
//! request, plus one WAV per gun-tool work set.
use re6_archive::sound::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let id: u16 = a[1].parse().unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let dir = root.join(format!("uWp{id}/sound/se/wp"));
    let (srq, banks) = load_srq(&root, &dir.join(format!("snd_wp{id}.srq"))).expect("srq");
    println!("banks: {:?}", srq.banks);
    let works = std::fs::read(dir.join(format!("snd_wp{id}.UNK#2F4E7041")))
        .map(|d| gun_tool(&d))
        .unwrap_or_default();
    for (w, layers) in works.iter().enumerate() {
        println!("work {w}:");
        for g in layers {
            println!(
                "  req {:3} vol {:7.2}dB att {:6.1}ms dec {:6.1}ms sus {:7.2}dB cents {:5} delay {:6.1}ms fx {:6.1}dB lfe {:6.1}dB",
                g.req, g.vol_db, g.attack_ms, g.decay_ms, g.sustain_db, g.pitch_cents, g.delay_ms,
                g.effect_send, g.lfe_send
            );
        }
    }
    println!("requests ({}):", srq.requests.len());
    for r in &srq.requests {
        let e = banks.get(r.bank).and_then(|b| b.as_ref()).and_then(|b| b.entry(r.prog, r.key));
        let wave = e.and_then(|e| banks[r.bank].as_ref().and_then(|b| b.waves.get(e.wave)));
        println!(
            "  no {:3} grp {:3}.{:2} kind {:x} cnt {:3} next {:?} prog {} key {} pan {:?} cents {:5} dB {:?} wave {:?}",
            r.no, r.group, r.index, r.kind, r.count, r.next, r.prog, r.key, r.pan, r.pitch_cents, r.vol_db,
            wave.map(|w| (w.rate, w.decode().len() as f32 / w.rate as f32))
        );
    }
    let outdir = a.get(2).cloned().unwrap_or_else(|| "/tmp/gun".into());
    std::fs::create_dir_all(&outdir).unwrap();
    for (w, layers) in works.iter().enumerate() {
        let root_req = layers.iter().find(|g| g.req < 10).map(|g| g.req).unwrap_or(0);
        let pcm = render_gun(&srq, &banks, root_req, layers);
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        let p = format!("{outdir}/wp{id}_work{w}_req{root_req}.wav");
        std::fs::write(&p, wav_bytes(&pcm, RATE)).unwrap();
        println!("{p}: {:.2}s peak {peak}", pcm.len() as f32 / 2.0 / RATE as f32);
    }
}
