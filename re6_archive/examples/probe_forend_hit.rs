//! Where does a j9-frame support-wrist position land on the Hydra? Converts a j9-frame point into
//! the weapon-root frame with the mount row, then queries the forend zone (weapon bone 1) for the
//! nearest surface point / distance. Usage: probe_forend_hit <wp.mod> <mount x y z> <scale> <j9 x y z>
use bevy::prelude::*;
use re6_archive::grip::GripMesh;
use re6_archive::model::Model;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let f = |i: usize| a[i].parse::<f32>().unwrap();
    let d = std::fs::read(&a[0]).unwrap();
    let m = Model::parse(&d).unwrap();
    let mesh = GripMesh::from_model(&m, &d).unwrap();
    let mount = Vec3::new(f(1), f(2), f(3));
    let scale = f(4);
    let p = (Vec3::new(f(5), f(6), f(7)) - mount) / scale;
    let forend = mesh.triangles.iter().zip(&mesh.bones).filter(|(_, b)| **b == 1).flat_map(|(t, _)| t.iter().copied()).collect::<Vec<_>>();
    let (mut best, mut bd) = (Vec3::ZERO, f32::MAX);
    for v in &forend {
        let d = v.distance(p);
        if d < bd { bd = d; best = *v }
    }
    println!("j9 {:?} -> weapon local {p:.2?}; nearest forend VERTEX {best:.2?} at {bd:.2} cm", p);
}
