//! Left wrist (253) expressed in the right attach frame (252), over every clip/frame where both
//! attach tracks are "on" (usage-2 z == 1). The off-hand is an independent witness of where the
//! weapon sits relative to the right hand. Prints mean/spread + histogram of u2.z values.
//! `cargo run --release --features viewer --example probe_offhand -- <weapon>`
use bevy::prelude::*;
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::lmt::{AnimBlock, TrackValue};
use re6_archive::model::Model;

fn at(b: &AnimBlock, id: u8, t: f32) -> Option<(Transform, f32)> {
    let s = |u: u8| b.tracks.iter().find(|x| x.bone_id == id && x.usage == u).and_then(|x| x.sample(t));
    let (Some(TrackValue::Quat([w, x, y, z])), Some(TrackValue::Vec3(p))) = (s(0), s(1)) else { return None };
    let flag = match s(2) { Some(TrackValue::Vec3(v)) => v[2], _ => -1.0 };
    Some((Transform { translation: Vec3::from(p), rotation: Quat::from_xyzw(x, y, z, w).normalize(), scale: Vec3::ONE }, flag))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a.get(1).and_then(|s| s.parse().ok()).and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let _model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    let mut hist = std::collections::BTreeMap::new();
    let mut pts: Vec<(Vec3, Quat, String)> = Vec::new();
    for set in [BankSet::A, BankSet::B] {
        for id in (0..400).step_by(2) {
            let Some(c) = m.clip(set, id) else { continue };
            let n = c.frame_count.max(1);
            for k in 0..4 {
                let f = (n * k / 4) as f32;
                let (Some((r, fr)), Some((l, fl))) = (at(&c, 252, f), at(&c, 253, f)) else { continue };
                *hist.entry(format!("{fr}/{fl}")).or_insert(0) += 1;
                if fr == 1.0 && fl == 1.0 {
                    pts.push((r.rotation.inverse() * (l.translation - r.translation), r.rotation.inverse() * l.rotation, format!("{set:?}{id}f{f}")));
                }
            }
        }
    }
    println!("u2.z right/left histogram: {hist:?}");
    if pts.is_empty() { return }
    let mean = pts.iter().map(|p| p.0).sum::<Vec3>() / pts.len() as f32;
    let sd = (pts.iter().map(|p| (p.0 - mean).length_squared()).sum::<f32>() / pts.len() as f32).sqrt();
    println!("{} both-on samples: left wrist in right frame mean {mean:.1?} |{:.1}| rms spread {sd:.1}", pts.len(), mean.length());
    for p in pts.iter().step_by((pts.len() / 12).max(1)) { println!("  {:10} {:.1?} |{:.1}|", p.2, p.0, p.0.length()) }
}
