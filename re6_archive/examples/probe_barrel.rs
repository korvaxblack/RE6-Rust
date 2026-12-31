//! For every weapon-stance clip (f mid): posed right socket 9 axes in model space (character
//! forward = +Z, up = +Y). The weapon's barrel is its −X; in aim clips it should point ≈ +Z.
use bevy::prelude::*;
use re6_archive::bevy_bridge::{globals, pose_at_opts};
use re6_archive::equipment::{weapon, BankSet, Moveset};
use re6_archive::model::Model;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let w = a[1].parse().ok().and_then(weapon);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
    let model = Model::parse(&std::fs::read(root.join("uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap()).unwrap();
    let rig = re6_archive::bevy_bridge::build_rig(&model.bones);
    let parents: Vec<Option<usize>> = rig.parents.clone();
    let bind = rig.locals.clone();
    let s9 = model.bones.iter().position(|b| b.id == 9).unwrap();
    let (m, _) = Moveset::load(&root, "pl0000", w).unwrap();
    for set in [BankSet::A, BankSet::B] {
        for id in (0..400).step_by(2) {
            let Some(c) = m.clip(set, id) else { continue };
            if !c.tracks.iter().any(|t| t.bone_id == 252) { continue }
            let f = c.frame_count as f32 / 2.0;
            let pose = pose_at_opts(&c, &model, &bind, &parents, f, false, true);
            let g = globals(&pose, &parents);
            let (_, r, p) = g[s9].to_scale_rotation_translation();
            let bar = r * -Vec3::X;
            println!("{set:?}{id:3} f{f:5.1} wrist {:.0?} barrel(-X) {:.2?} upZ {:.2?} {}", p, bar, r * Vec3::Z, if bar.z > 0.9 { "<-- forward" } else { "" });
        }
    }
}
