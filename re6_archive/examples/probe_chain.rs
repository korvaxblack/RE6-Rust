//! Dump a `.ctc` chain and cross-reference it against a skeleton.
//!
//! Usage: `cargo run --release --example probe_chain -- <mod> <ctc> [ccl]`
//! With a `.ccl`, also prints each collider in bind model space and every chain node's distance to
//! its surface (negative = node starts inside the collider).

use re6_archive::ccl::Ccl;
use re6_archive::ctc::Ctc;
use re6_archive::model::Model;

fn main() {
    let mut args = std::env::args().skip(1);
    let mod_path = args.next().expect("usage: probe_chain <mod> <ctc>");
    let ctc_path = args.next().expect("usage: probe_chain <mod> <ctc>");

    let model = Model::parse(&std::fs::read(&mod_path).unwrap()).unwrap();
    let ctc = Ctc::parse(&std::fs::read(&ctc_path).unwrap()).unwrap();

    let h = &ctc.header;
    println!("version {}  groups {}  nodes {}  attr {:#x} step {:.4} solve {:?}", ctc.version, ctc.groups.len(), ctc.nodes().count(),
        h.attr, h.step_time, h.solve);
    println!("  scaling: gravity {} damping {} trans {} spring {} wind {}", h.gravity_scaling, h.global_damping,
        h.trans_force_coef, h.spring_scaling, h.wind_scaling);
    for (gi, g) in ctc.groups.iter().enumerate() {
        println!(
            "\ngroup[{gi}] flags {:#x} gravity {:?} damping {:.3} trans {:.3} spring {:.3} wind {:.3} maxspd {} friction {} reflect {}",
            g.flags, g.gravity, g.damping, g.trans_force, g.spring, g.wind, g.max_speed, g.friction, g.reflect
        );
        for n in &g.nodes {
            let resolved = match model.resolve_lmt_bone(n.bone_id) {
                Some(i) => format!("idx {i:3} parent {}", model.bones[i].parent),
                None => "UNRESOLVED (not in this skeleton)".into(),
            };
            println!(
                "  {} bone {:3}  angle {} limit {:.3}  mass {:.2} stiff {:.2} r {:.2} col {}  axis {:.3?}  {resolved}",
                if n.pinned() { "PIN " } else { "    " }, n.bone_id, n.angle_mode, n.angle_limit, n.mass, n.stiffness, n.radius,
                n.col_shape, n.frame[0]
            );
        }
    }

    let Some(ccl_path) = args.next() else { return };
    let ccl = Ccl::parse(&std::fs::read(&ccl_path).unwrap()).unwrap();
    // Bind model space: compose stored row-major locals (row-vector convention: W = L * W_parent).
    let mul = |a: &[[f32; 4]; 4], b: &[[f32; 4]; 4]| {
        let mut r = [[0.0f32; 4]; 4];
        for i in 0..4 { for j in 0..4 { r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum(); } }
        r
    };
    let mut world: Vec<[[f32; 4]; 4]> = Vec::new();
    for b in &model.bones {
        let l = b.local;
        let m = [[l[0][0], l[0][1], l[0][2], 0.0], [l[1][0], l[1][1], l[1][2], 0.0], [l[2][0], l[2][1], l[2][2], 0.0], [l[3][0], l[3][1], l[3][2], 1.0]];
        let w = if b.parent != 0xFF && (b.parent as usize) < world.len() { mul(&m, &world[b.parent as usize]) } else { m };
        world.push(w);
    }
    let xf = |i: usize, p: [f32; 3]| {
        let w = &world[i];
        [0, 1, 2].map(|j| p[0] * w[0][j] + p[1] * w[1][j] + p[2] * w[2][j] + w[3][j])
    };
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    println!("\ncolliders ({ccl_path}, version {:#x}):", ccl.version);
    for c in &ccl.colliders {
        let (Some(ia), Some(ib)) = (model.resolve_lmt_bone(c.bone_a), model.resolve_lmt_bone(c.bone_b)) else {
            println!("  bone {} / {} UNRESOLVED", c.bone_a, c.bone_b);
            continue;
        };
        let (a, b) = (xf(ia, c.offset_a), xf(ib, c.offset_b));
        println!("  {} bones {}->{} (idx {ia}->{ib})  r {:.1}  A {:.1?}  B {:.1?}", if c.capsule { "capsule" } else { "sphere " },
            c.bone_a, c.bone_b, c.radius, a, b);
        for n in ctc.nodes() {
            let Some(i) = model.resolve_lmt_bone(n.bone_id) else { continue };
            let p = xf(i, [0.0; 3]);
            let ab = sub(b, a);
            let t = if dot(ab, ab) > 0.0 { (dot(sub(p, a), ab) / dot(ab, ab)).clamp(0.0, 1.0) } else { 0.0 };
            let q = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
            let d = dot(sub(p, q), sub(p, q)).sqrt() - c.radius;
            println!("      node bone {:3} at {:.1?}  surface dist {d:6.1}", n.bone_id, p);
        }
    }
}
