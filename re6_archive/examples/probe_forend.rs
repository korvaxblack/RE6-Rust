//! Held-prop grip-zone probe: bones, and per-dominant-bone triangle counts / extents in the
//! weapon-root frame (the finger-grip solver's frame) via `grip::GripMesh`, plus distance-field
//! build cost. Use it to pick a weapon's forend bone for `equipment::FOREND_BONES`.
//!
//! `cargo run --release --features bevy --example probe_forend -- path/to/wpNNNN.mod`
use bevy::prelude::*;
use re6_archive::bevy_bridge::build_rig;
use re6_archive::grip::{DistanceField, GripMesh, GripParams};
use re6_archive::model::Model;

fn main() {
    let p = std::env::args().nth(1).expect("path to wpNNNN.mod");
    let d = std::fs::read(&p).unwrap();
    let m = Model::parse(&d).unwrap();
    let rig = build_rig(&m.bones);
    let inv = rig.locals.first().map_or(Mat4::IDENTITY, |r| r.inverse());
    let mut g = vec![Mat4::IDENTITY; rig.locals.len()];
    for i in 0..g.len() { g[i] = match rig.parents[i] { Some(p) => g[p] * rig.locals[i], None => rig.locals[i] } }
    for (i, b) in m.bones.iter().enumerate() { println!("bone {i} id {} parent {:?} at {:.1?}", b.id, rig.parents[i], (inv * g[i]).w_axis.truncate()) }
    let mesh = GripMesh::from_model(&m, &d).unwrap();
    let mut ext: std::collections::BTreeMap<u16, (usize, Vec3, Vec3)> = Default::default();
    for (t, b) in mesh.triangles.iter().zip(&mesh.bones) {
        let e = ext.entry(*b).or_insert((0, Vec3::MAX, Vec3::MIN));
        e.0 += 1;
        for v in t { e.1 = e.1.min(*v); e.2 = e.2.max(*v) }
    }
    for (b, (c, lo, hi)) in ext { println!("zone bone id {b}: {c} tris  {lo:.1?} .. {hi:.1?}") }
    let gp = GripParams::default();
    let t0 = std::time::Instant::now();
    let f = DistanceField::build(&mesh, gp.field_cell, gp.field_band);
    println!("distance field: {} tris, {:.1} ms, {} KiB", mesh.triangles.len(), t0.elapsed().as_secs_f64() * 1e3, f.memory_bytes() / 1024);
}
