//! Does the game's pre-posed hand part sit on the weapon where the clip puts the wrist?
//!
//! `probe_partpen <body.mod> <part id> <weapon.mod> <mount x,y,z> <scale> <rel16>`
//! `rel16` = the posed part joint in the j9 (weapon socket) frame, column-major, from
//! `WEAPON_HAND_TRACE=1` (`hand_trace part_joint`). Places the part on the posed wrist and the
//! weapon at its mount, then reports how deep part vertices sit behind the nearest weapon surface
//! (nearest-vertex normal test), and the best wrist shift on a ±4 cm grid.
use bevy::math::{Mat4, Vec3};
use re6_archive::bevy_bridge::build_rig;
use re6_archive::model::Model;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let load = |p: &str| {
        let d = std::fs::read(p).unwrap();
        let m = Model::parse(&d).unwrap();
        let dec = m.decode(&d).unwrap();
        (m, dec)
    };
    let f = |s: &str| s.split(',').map(|x| x.trim().parse::<f32>().unwrap()).collect::<Vec<_>>();
    let (body, bdec) = load(&a[1]);
    let part: u8 = a[2].parse().unwrap();
    let (wm, wdec) = load(&a[3]);
    let mount = Vec3::from_slice(&f(&a[4]));
    let scale: f32 = a[5].parse().unwrap();
    let rel = Mat4::from_cols_slice(&f(&a[6]));
    let pi = body.primitives.iter().position(|p| p.id == part && p.marker == 0xfdf7).expect("part");
    let pv = &bdec[pi].vertices;
    let bj = pv[0].joints[0] as usize;
    let bind = build_rig(&body.bones).inverse_bindposes[bj];
    let hand: Vec<Vec3> = pv.iter().map(|v| (rel * bind).transform_point3(Vec3::from(v.position))).collect();
    let wd = std::fs::read(&a[3]).unwrap();
    let mesh = re6_archive::grip::GripMesh::from_model(&wm, &wd).unwrap();
    let _ = &wdec;
    let field = re6_archive::grip::DistanceField::build(&mesh, 0.25, 6.0);
    // j9 -> weapon-root frame (viewer: root local = scale * T(mount)).
    let to_w = (Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_translation(mount)).inverse();
    let eval = |off: Vec3| {
        let (mut n, mut worst, mut sum, mut near) = (0, 0.0f32, 0.0f32, 0);
        for &h in &hand {
            let d = field.sample(to_w.transform_point3(h + off)) * scale;
            if d < -0.1 { n += 1; worst = worst.min(d); sum += d }
            if d.abs() < 0.5 { near += 1 }
        }
        (n, worst, sum, near)
    };
    let (n, w, s, g) = eval(Vec3::ZERO);
    println!("part {part} on joint idx {bj}: {} verts, inside {n}, deepest {w:.2} cm, sum {s:.1}, contact {g}", hand.len());
    let mut best = (f32::MAX, Vec3::ZERO);
    for x in -12..=12 { for y in -12..=12 { for z in -12..=12 {
        let off = Vec3::new(x as f32, y as f32, z as f32) * 0.5;
        let (n, _, _, g) = eval(off);
        if n > 2 || g < 25 { continue }
        if off.length() < best.0 { best = (off.length(), off) }
    }}}
    let (n, w, s, g) = eval(best.1);
    println!("smallest clean shift (j9 frame) {:.1?}: inside {n}, deepest {w:.2}, sum {s:.1}, contact {g}", best.1);
}
