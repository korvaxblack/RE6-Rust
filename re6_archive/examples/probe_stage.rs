//! Stage loader probe: discover a stage's scenery/layout/collision in `extracted_assets/`,
//! decode every scenery `.mod`, resolve its materials, parse layouts and collision.
//! For Mercenaries maps (`s1200`–`s1219`) also loads `game_mode::MercenariesStage` (enemy sets,
//! items, props from `<id>Soft`, derived player spawn).
//! Usage: `cargo run --example probe_stage -- [stage_id=s0101] [assets_root=../extracted_assets]`
//! (`s1200`: unpack `s1200`, `s1200Scr`, `s1200Soft` from `nativePC/arc/DX9` first.)
use re6_archive::game_mode::{GameMode, MercenariesStage};
use re6_archive::{assets::ResolvedMaterial, lot::Layout, model::Model, sbc::Sbc, stage::{find_sm_model, StageFiles}};
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let id = args.next().unwrap_or("s0101".into());
    let root = PathBuf::from(args.next().unwrap_or("../extracted_assets".into()));
    let st = StageFiles::discover(&root, &id);
    println!("stage {id}: {} scenery .mod, {} .lot, {} .sbc", st.scenery.len(), st.layouts.len(), st.collision.len());

    let (mut tris, mut fails, mut tex_ok, mut tex_miss) = (0usize, 0, 0, 0);
    let (mut mn, mut mx) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &st.scenery {
        let d = std::fs::read(p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy();
        let r = Model::parse(&d).and_then(|m| m.decode(&d).map(|prims| (m, prims)));
        let Ok((m, prims)) = r else { fails += 1; println!("  FAIL {name}: {:?}", r.err()); continue };
        let t: usize = prims.iter().map(|p| p.indices.len() / 3).sum();
        tris += t;
        for k in 0..3 { mn[k] = mn[k].min(m.header.aabb_min[k]); mx[k] = mx[k].max(m.header.aabb_max[k]) }
        let rm = ResolvedMaterial::for_model(p, 0);
        let (mut ok, mut miss) = (0, 0);
        if let Some(rm) = &rm {
            for &id in &m.material_ids {
                let bm = rm.material.mat_by_id(id).and_then(|mt| rm.material.mat_texture(mt, "_BM")).and_then(|t| rm.texture_path(t));
                if bm.is_some() { ok += 1 } else { miss += 1 }
            }
        }
        tex_ok += ok; tex_miss += miss;
        println!("  {name:28} bones {:2} prims {:3} tris {:6} mats {:2} (albedo {ok}/{}) {}", m.header.bone_count, prims.len(), t,
            m.material_ids.len(), ok + miss, if rm.is_some() { "" } else { "NO .mrl" });
    }
    println!("scenery: {} models, {fails} failed, {tris} triangles, albedo resolved {tex_ok}/{}", st.scenery.len(), tex_ok + tex_miss);
    println!("scenery bounds {mn:.0?} .. {mx:.0?} (cm)");

    for p in &st.layouts {
        let l = Layout::parse(&std::fs::read(p).unwrap()).unwrap();
        println!("layout {} — {} instances", p.file_name().unwrap().to_string_lossy(), l.instances.len());
        for i in &l.instances {
            let model = i.model_id().and_then(|m| find_sm_model(&root, m));
            println!("  {:16} {:18} pos {:8.1?} ang {:6.3?} model {}", i.name, i.info_class, i.position, i.angle,
                model.map_or("MISSING".into(), |m| m.strip_prefix(&root).unwrap_or(&m).display().to_string()));
        }
    }
    for p in &st.collision {
        let s = Sbc::parse(&std::fs::read(p).unwrap()).unwrap();
        let walkable = s.tris.iter().filter(|t| t.normal[1] > 0.7).count();
        println!("collision {} — {} groups, {} tris ({walkable} walkable, n.y>0.7), {} verts, bounds {:.0?}..{:.0?}",
            p.file_name().unwrap().to_string_lossy(), s.groups.len(), s.tris.len(), s.vertices.len(), s.min, s.max);
    }

    if GameMode::for_stage(&id) == Some(GameMode::Mercenaries) {
        match MercenariesStage::load(&root, &id) {
            Err(e) => println!("MERCENARIES load FAILED: {e}"),
            Ok(m) => {
                println!("mercenaries {id}: {} soft .lot, {} enemy sets, {} items, {} props, {} starts, spawn[0] {:.0?}",
                    m.files.soft_layouts.len(), m.enemy_sets.len(), m.items.len(), m.props.len(), m.starts.len(), m.spawn_point(0));
                for (name, l) in &m.enemy_sets {
                    let mut by = std::collections::BTreeMap::<&str, usize>::new();
                    for i in &l.instances { *by.entry(i.info_class.as_str()).or_default() += 1 }
                    println!("  {name:14} {by:?}");
                }
                let mut by = std::collections::BTreeMap::<String, usize>::new();
                for i in m.items.iter().chain(&m.props) { *by.entry(format!("{}/{}", i.info_class, i.unit_class)).or_default() += 1 }
                println!("  items+props by class: {by:?}");
            }
        }
    }
}
