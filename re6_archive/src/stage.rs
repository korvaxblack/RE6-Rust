//! Stage file discovery over `extracted_assets/` (packages unpacked by `unpack_arc.py`).
//!
//! A stage `sNNNN` ships as several packages: `sNNNN` (layout `.lot`, collision `.sbc`, nav/zone,
//! effects), `sNNNNScr` (scenery `.mod`/`.mrl`/`.tex`) and `sNNNNSoft` (enemy/item layouts).
//! Scenery models have no bones and world-space vertices, so they render at identity.
//! Units are centimetres (Leon's `pl0000.mod` AABB is ~162 tall).

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct StageFiles {
    pub id: String,
    /// Scenery `.mod` from `<id>Scr/data/stage/<id>/scr/`.
    /// Only models the stage schedule (`scr/<id>_00.sdl`) draws; see `sdl.rs`.
    pub scenery: Vec<PathBuf>,
    /// Scenery the schedule keeps hidden (`mDrawMode` bit 0 clear: closed doors, env/shadow casters).
    pub hidden_scenery: Vec<PathBuf>,
    /// Scenery placement layouts (`data/stage/<id>/scr/**.lot`).
    pub layouts: Vec<PathBuf>,
    /// Hit collision `<id>h_scr.sbc` first (player/world), then the rest (`h_eff` = effect/bullet).
    pub collision: Vec<PathBuf>,
    /// Gameplay set layouts from `<id>Soft/soft/stage/<id>/*.lot` (enemies `_emNN`, items
    /// `_itNN`, props `_kNN`).
    pub soft_layouts: Vec<PathBuf>,
    /// Wave/encounter scripts from `<id>Soft/soft/stage/<id>/fsm/**/*.fsm` (`rAIFSM`).
    pub fsm: Vec<PathBuf>,
    /// Player start positions `Stp/soft/stage/<id>/<id>.stp` (from `Stp.arc`), see `stp.rs`.
    pub start_pos: Option<PathBuf>,
    /// Light set `<id>/data/stage/<id>/light/<id>.UNK#4B92D51A`, see `stage_light.rs`.
    pub light: Option<PathBuf>,
}

fn walk(p: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        for e in std::fs::read_dir(p).into_iter().flatten().flatten() { walk(&e.path(), ext, out) }
    } else if p.extension().is_some_and(|e| e == ext) {
        out.push(p.into())
    }
}

impl StageFiles {
    pub fn discover(assets_root: &Path, id: &str) -> Self {
        let scr = |pkg: &str| assets_root.join(pkg).join("data/stage").join(id).join("scr");
        let mut s = StageFiles { id: id.into(), ..Default::default() };
        walk(&scr(&format!("{id}Scr")), "mod", &mut s.scenery);
        walk(&scr(id), "lot", &mut s.layouts);
        walk(&scr(id), "sbc", &mut s.collision);
        let soft = assets_root.join(format!("{id}Soft")).join("soft/stage").join(id);
        walk(&soft, "lot", &mut s.soft_layouts);
        walk(&soft, "fsm", &mut s.fsm);
        let stp = assets_root.join("Stp/soft/stage").join(id).join(format!("{id}.stp"));
        s.start_pos = stp.is_file().then_some(stp);
        s.light = [id.to_owned(), format!("{id}Etc")]
            .iter()
            .map(|pkg| assets_root.join(pkg).join("data/stage").join(id).join("light").join(format!("{id}.UNK#4B92D51A")))
            .find(|p| p.is_file());
        s.scenery.sort();
        let sdl = [format!("{id}Scr"), id.to_owned()]
            .iter()
            .find_map(|pkg| std::fs::read(scr(pkg).join(format!("{id}_00.sdl"))).ok())
            .map(|d| crate::sdl::draw_modes(&d))
            .unwrap_or_default();
        let (drawn, hidden) = std::mem::take(&mut s.scenery).into_iter().partition(|p: &PathBuf| {
            let stem = p.file_stem().and_then(|n| n.to_str()).unwrap_or_default();
            sdl.get(stem).is_none_or(|&m| crate::sdl::is_drawn(m))
        });
        (s.scenery, s.hidden_scenery) = (drawn, hidden);
        s.soft_layouts.sort();
        s.fsm.sort();
        s.layouts.sort();
        s.collision.sort_by_key(|p| (!p.to_string_lossy().ends_with("h_scr.sbc"), p.clone()));
        s
    }
}

/// Locate a prop model `smNNNN.mod` (`uSmNNNN/data/chara/sm/smNNNN/model/smNNNN.mod`).
pub fn find_sm_model(assets_root: &Path, model_id: &str) -> Option<PathBuf> {
    let stem = model_id.strip_prefix("sm")?;
    let base = stem.split('_').next()?;
    let name = format!("sm{stem}");
    let dir = assets_root.join(format!("uSm{base}")).join("data/chara/sm").join(format!("sm{base}")).join("model");
    let exact = dir.join(format!("{name}.mod"));
    let p = if exact.is_file() { exact } else { dir.join(format!("sm{base}.mod")) };
    p.is_file().then_some(p)
}

#[cfg(test)]
mod tests {
    #[test]
    fn s1200_scenery_follows_schedule() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets"));
        let f = super::StageFiles::discover(root, "s1200");
        if f.scenery.is_empty() { return }
        let names = |v: &[std::path::PathBuf]| v.iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(names(&f.hidden_scenery), ["s1200_ustanak"]);
        assert!(names(&f.scenery).contains(&"s1200_train2".into()));
    }
}
