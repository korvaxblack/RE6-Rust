//! Cross-package resource lookup over an `extracted_assets/` tree.
//!
//! `unpack_arc.py` writes each `.arc` into its own package dir: `<root>/<package>/<virtual path>`
//! (e.g. `<root>/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod`). RE6 does **not** keep a
//! model's material and textures in the model's own arc: the player body arc ships an empty 28-byte
//! `pl0000.mrl` stub, while the real material `pl0000_<costume>.mrl` and its jacket/pants/shirt/hand
//! `.tex` live in costume texture packs `uPlTex0000_{0,1,2}.arc`; shared maps (`pl_Blood_BM`,
//! `pl_VTF`) live under `data/chara/textures` in yet other arcs. The game mounts all arcs into one
//! virtual filesystem, so lookups here are by *virtual path*, searched across every package.

use std::path::{Path, PathBuf};

use crate::mrl::{Material, TexRef};

/// Top-level virtual directories an arc's entries start with.
const VIRTUAL_ROOTS: [&str; 5] = ["data", "effect", "soft", "system", "sound"];

/// An unpacked file split into `<root>/<package>/<virtual>`.
#[derive(Debug, Clone)]
pub struct VirtualPath {
    pub root: PathBuf,
    pub package: String,
    pub virt: PathBuf,
}

impl VirtualPath {
    /// Split a path at the first virtual-root component that has a root + package before it.
    pub fn split(path: &Path) -> Option<Self> {
        let comps: Vec<_> = path.components().collect();
        let i = (2..comps.len())
            .find(|&i| VIRTUAL_ROOTS.iter().any(|r| comps[i].as_os_str() == *r))?;
        Some(VirtualPath {
            root: comps[..i - 1].iter().collect(),
            package: comps[i - 1].as_os_str().to_string_lossy().into_owned(),
            virt: comps[i..].iter().collect(),
        })
    }
}

/// Every existing `<root>/<package>/<virt>`, the `hint` package first, the rest in name order.
/// Installed mods ([`crate::mods`]) come first; a `root` that is a mod dir falls back to vanilla.
pub fn find_all(root: &Path, hint: &str, virt: &Path) -> Vec<PathBuf> {
    let reg = crate::mods::registry();
    let mut out = reg.map(|r| r.resolve_all(virt)).unwrap_or_default();
    let root = match (reg, crate::mods::vanilla_root()) {
        (Some(r), Some(v)) if r.is_mod_dir(root) => v,
        _ => root,
    };
    out.extend(find_vanilla(root, hint, virt));
    out
}

fn find_vanilla(root: &Path, hint: &str, virt: &Path) -> Vec<PathBuf> {
    let mut pkgs: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
    pkgs.sort();
    pkgs.sort_by_key(|p| p.file_name().is_none_or(|n| n != hint)); // stable: hint to the front
    pkgs.into_iter().map(|p| p.join(virt)).filter(|p| p.is_file()).collect()
}

/// Other `.mod` files in the same virtual directory as `model_path`, across every package, sorted
/// by file name and de-duplicated by name (first package wins). For Leon's body
/// (`data/chara/pl/pl0000/model/pl0000.mod`) this finds the separately packaged head `pl0003` and
/// hands `pl0001`/`pl0002`. Callers decide which ones attach (`bevy_bridge::build_part_rig`).
pub fn sibling_models(model_path: &Path) -> Vec<PathBuf> {
    let Some(vp) = VirtualPath::split(model_path) else { return vec![] };
    let dir = vp.virt.parent().unwrap_or(Path::new(""));
    let own = model_path.file_name();
    let mut by_name = std::collections::BTreeMap::new();
    // Costume packages (`uPl00HeadLeonUsa`, `uPl00HeadLeonAsia`, …) share virtual dirs; only the
    // body's own costume (package suffix after `uPlNN`, e.g. `LeonUsa`) contributes parts.
    let pkg_name = |p: &Path| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let body_pkg = model_path.strip_prefix(&vp.root).ok().and_then(|r| r.components().next()).map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
    let costume = body_pkg.strip_prefix("uPl").filter(|s| s.len() > 2 && s.is_char_boundary(2)).map(|s| s[2..].to_string());
    let mut pkgs: Vec<PathBuf> = std::fs::read_dir(&vp.root).into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.path()).collect();
    pkgs.retain(|p| {
        let n = pkg_name(p);
        match &costume {
            Some(c) if n.starts_with("uPl") && !n.starts_with("uPlTex") => n.ends_with(c.as_str()),
            _ => true,
        }
    });
    pkgs.sort();
    for pkg in pkgs {
        let Ok(rd) = std::fs::read_dir(pkg.join(dir)) else { continue };
        for p in rd.filter_map(|e| e.ok()).map(|e| e.path()) {
            if p.extension().is_some_and(|e| e == "mod") && p.file_name() != own {
                by_name.entry(p.file_name().unwrap().to_owned()).or_insert(p);
            }
        }
    }
    by_name.into_values().collect()
}

/// A model's material, wherever its package put it.
#[derive(Debug)]
pub struct ResolvedMaterial {
    pub path: PathBuf,
    pub material: Material,
}

impl ResolvedMaterial {
    /// Locate the material for `model_path`: `<stem>.mrl` in any package (own package first),
    /// skipping empty stubs, then the costume variant `<stem>_<costume>.mrl`.
    pub fn for_model(model_path: &Path, costume: u32) -> Option<Self> {
        let stem = model_path.file_stem()?.to_str()?;
        let parse = |p: PathBuf| {
            let m = Material::parse(&std::fs::read(&p).ok()?).ok()?;
            (!m.materials.is_empty()).then_some(ResolvedMaterial { path: p, material: m })
        };
        let Some(vp) = VirtualPath::split(model_path) else {
            return parse(model_path.with_extension("mrl"));
        };
        let dir = vp.virt.parent().unwrap_or(Path::new(""));
        [format!("{stem}.mrl"), format!("{stem}_{costume}.mrl")]
            .iter()
            .flat_map(|name| find_all(&vp.root, &vp.package, &dir.join(name)))
            .find_map(parse)
    }

    /// On-disk `.tex` for a texture reference: same package as the `.mrl` first, then any other.
    pub fn texture_path(&self, tex: &TexRef) -> Option<PathBuf> {
        let virt = PathBuf::from(format!("{}.tex", tex.path.replace('\\', "/")));
        match VirtualPath::split(&self.path) {
            Some(vp) => find_all(&vp.root, &vp.package, &virt).into_iter().next(),
            None => Some(self.path.with_file_name(format!("{}.tex", tex.basename()))).filter(|p| p.is_file()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");

    #[test]
    fn split_virtual_path() {
        let vp = VirtualPath::split(Path::new("/x/ea/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod")).unwrap();
        assert_eq!(vp.root, Path::new("/x/ea"));
        assert_eq!(vp.package, "uPl00LeonUsa");
        assert_eq!(vp.virt, Path::new("data/chara/pl/pl0000/model/pl0000.mod"));
    }

    /// Leon's head and hands ship in their own packages but share the body's virtual directory.
    #[test]
    fn leon_parts_are_siblings() {
        let model_path = PathBuf::from(format!("{BASE}/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod"));
        if !model_path.is_file() { return; }
        let names: Vec<String> = sibling_models(&model_path).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        for want in ["pl0001.mod", "pl0002.mod", "pl0003.mod"] {
            assert!(names.iter().any(|n| n == want), "{want} missing from {names:?}");
        }
        assert!(!names.iter().any(|n| n == "pl0000.mod"));
    }

    /// Leon's body `.mrl` beside the `.mod` is an empty stub; the real one is the costume pack's
    /// `pl0000_0.mrl`, and every `.mod` material id resolves to an `.mrl` material with a `_BM`.
    #[test]
    fn leon_body_material_resolves_across_packages() {
        let model_path = PathBuf::from(format!("{BASE}/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod"));
        let costume = PathBuf::from(format!("{BASE}/uPlTex0000_0"));
        let (Ok(d), true) = (std::fs::read(&model_path), costume.is_dir()) else { return };
        let model = crate::model::Model::parse(&d).unwrap();
        let rm = ResolvedMaterial::for_model(&model_path, 0).expect("material");
        assert!(rm.path.ends_with("uPlTex0000_0/data/chara/pl/pl0000/model/pl0000_0.mrl"), "{:?}", rm.path);
        assert_eq!(model.material_ids.len(), 5);
        for &id in &model.material_ids {
            let mat = rm.material.mat_by_id(id).unwrap_or_else(|| panic!("mod material {id:08x} not in mrl"));
            let bm = rm.material.mat_texture(mat, "_BM").expect("_BM");
            assert!(!bm.basename().starts_with("pl_Blood"), "{}", bm.basename());
            assert!(rm.texture_path(bm).is_some(), "{} missing on disk", bm.path);
        }
        // mod material 0 is the jacket (mrl material 1) — order differs, so binding is by hash.
        let m0 = rm.material.mat_by_id(model.material_ids[0]).unwrap();
        assert_eq!(rm.material.mat_texture(m0, "_BM").unwrap().basename(), "pl0000_00jacket_BM");
        assert!(model.decode(&d).unwrap().iter().all(|p| (p.material as usize) < model.material_ids.len()));
    }
}
