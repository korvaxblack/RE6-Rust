//! The player's selection: which character, outfit, stage and loadout the viewer starts with
//! (`docs/PLAYER_MODS.md`). Written by the in-game mod menu (`examples/play.rs`, F8), read at
//! startup. Kept out of the mods themselves so a mod update never clobbers a selection, and out of
//! env vars so a selection survives a restart without a wrapper script.
//!
//! Everything here is *data*: `outfit` is a virtual body path served by [`crate::mods::overlay`],
//! so choosing a modded outfit is the same code path as choosing a vanilla one.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// `mods/profile.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Roster display name, e.g. `"Leon"`.
    pub character: String,
    /// Virtual path of the chosen body `.mod`, e.g.
    /// `data/chara/pl/pl0000/model/pl0000.mod`. `None` = the character's vanilla body.
    pub outfit: Option<String>,
    /// Costume index of the chosen outfit (`pl0000_<n>.mrl` selection), when the mod declares one.
    pub costume: Option<u32>,
    /// Stage id the viewer starts in, e.g. `"s1200"`.
    pub stage: String,
    /// Weapon ids (`wp0000`…) the outfit starts with.
    pub loadout: Vec<String>,
}

impl Profile {
    /// `<mods_dir>/profile.json`.
    pub fn path(mods_dir: &Path) -> PathBuf {
        mods_dir.join("profile.json")
    }

    /// Missing or unreadable file = defaults; a broken file is not fatal (a menu can rewrite it).
    pub fn load(mods_dir: &Path) -> Self {
        let p = Self::path(mods_dir);
        std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| match serde_json::from_str(&s) {
                Ok(v) => Some(v),
                Err(e) => {
                    eprintln!("profile ignored: {}: {e}", p.display());
                    None
                }
            })
            .unwrap_or_default()
    }

    /// Writes the file atomically enough for a menu: temp file, then rename.
    pub fn save(&self, mods_dir: &Path) -> std::io::Result<()> {
        let p = Self::path(mods_dir);
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, &p)
    }

    /// Manifest for this selection: the character's roster entry (rebuilt, so `chara`/`body_pkg`
    /// follow the name) plus the chosen body.
    pub fn manifest(&self, fallback_slot: usize) -> crate::manifest::CharacterManifest {
        let slot = crate::manifest::ROSTER
            .iter()
            .position(|(n, _)| *n == self.character)
            .unwrap_or(fallback_slot);
        let mut man = crate::manifest::CharacterManifest::for_slot(slot);
        man.body_override = self.outfit.clone();
        man
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_roundtrips_and_overrides_the_body() {
        let dir = std::env::temp_dir().join(format!("re6_profile_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = Profile {
            character: "Leon".into(),
            outfit: Some("data/chara/pl/pl0000/model/pl0000.mod".into()),
            costume: Some(3),
            stage: "s0101".into(),
            loadout: vec!["wp0000".into()],
        };
        p.save(&dir).unwrap();
        assert_eq!(Profile::load(&dir), p);
        let man = p.manifest(1);
        assert_eq!(man.slot, 0, "roster name wins over the slot");
        assert_eq!(man.chara, "pl0000");
        let b = man.body_model(Path::new("/root"));
        assert!(b.ends_with("pl0000/model/pl0000.mod"), "{b:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The override is a *virtual* path: the first package on disk that has it wins, so the same
    /// string works for a vanilla costume package and for a mod that ships the same path.
    #[test]
    fn body_override_resolves_through_the_package_scan() {
        let dir = std::env::temp_dir().join(format!("re6_profile_scan_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let virt = "data/chara/pl/pl0000/model/pl0000.mod";
        let pkg = dir.join("uPl01Alt").join(virt);
        std::fs::create_dir_all(pkg.parent().unwrap()).unwrap();
        std::fs::write(&pkg, b"x").unwrap();
        let profile = Profile { character: "Leon".into(), outfit: Some(virt.into()), ..Default::default() };
        let man = profile.manifest(0);
        assert_eq!(man.body_model(&dir), pkg);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
