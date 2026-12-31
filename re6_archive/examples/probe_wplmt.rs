//! Dump every clip of a weapon's own LMT (`wp*AcA.lmt`): tracks and f0 values.
fn main() {
    for p in std::env::args().skip(1) {
        let l = re6_archive::lmt::Lmt::parse(&std::fs::read(&p).unwrap()).unwrap();
        let starts = l.clip_starts();
        println!("{p}: {} clips {:?}", starts.len(), starts);
        for i in starts {
            let Some(c) = l.clip(i) else { continue };
            println!("clip {i} frames {}", c.frame_count);
            for t in &c.tracks {
                let s = |f: f32| t.sample(f).map(|v| format!("{v:.3?}")).unwrap_or_default();
                println!("  id {:3} u{} bt{:2} keys {:3} | f0 {} | end {}", t.bone_id, t.usage, t.buffer_type, t.frames.len(), s(0.0), s(c.frame_count as f32));
            }
        }
    }
}
