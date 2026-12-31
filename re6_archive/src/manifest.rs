//! Data-driven character loading parameters, decoupling the player viewer from hardcoded Leon
//! strings. A [`CharacterManifest`] is built from a Mercenaries roster slot (0-7) plus optional
//! env overrides, then hands out the asset paths play.rs needs (body model, camera data, and the
//! locomotion `motsoft` banks) so models, costumes, and anim banks swap without touching code.
//!
//! Dependency-light by design: no serde. The crate stays dep-light (see Cargo.toml), so the
//! "runtime options" path from the spec (roster table + env) is used instead of a config file.

use std::path::{Path, PathBuf};

/// Built-in Mercenaries roster: `(display name, default costume suffix)`. The pl model id and the
/// body package are derived (`pl{slot:02}00`, `uPl{slot:02}{costume}`) from the exe's package
/// naming (`uPl00LeonUsa` → `pl0000`; `uPl01HelenaUsa` → `pl0100`; …). Non-Leon costume suffixes
/// are the canon default and can be overridden with `COSTUME=`. Only Leon's assets ship extracted
/// today; the rest are here so a swap is a data change, not a code change.
pub const ROSTER: [(&str, &str); 8] = [
    ("Leon", "LeonUsa"),
    ("Helena", "HelenaUsa"),
    ("Chris", "ChrisEurope"),
    ("Piers", "PiersCanon"),
    ("Jake", "JakeEurope"),
    ("Sherry", "SherryEurope"),
    ("Ada", "AdaA"),
    ("Agent", "Helper"),
];

/// Everything needed to load a playable character: which pl model, costume archive, and which
/// locomotion bank family. Paths are derived on demand so nothing is baked into call sites.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterManifest {
    /// Roster slot 0-7 (0 = Leon). Picks the `.stp` start and the HUD identity in play.rs.
    pub slot: usize,
    /// Display name, e.g. `"Leon"`.
    pub name: &'static str,
    /// Model id, e.g. `"pl0000"` / `"pl0100"` (body `.mod`).
    pub chara: String,
    /// Motion/data id: every costume archive puts its personal bank under
    /// `soft/chara/pl/pl0000/motsoft/` (`pl0100PeA`, `pl0500PeA`, ...), and `PlayerBase.arc`, the
    /// weapon archives and the player camera only carry `pl0000` — one shared player motion set,
    /// retargeted per body (see [`crate::bevy_bridge::IkRetarget`]). Env `MOTION_CHARA`.
    pub motion: String,
    /// Costume archive suffix, e.g. `"LeonUsa"`.
    pub costume: String,
    /// Body package directory, e.g. `"uPl00LeonUsa"`.
    pub body_pkg: String,
    /// Locomotion bank family under `motsoft`, e.g. `"Bh"` (`pl0000BhA.lmt` / `BhB`).
    pub base_bank: String,
    /// Virtual body path chosen in the mod menu ([`crate::profile::Profile::outfit`]); `None` =
    /// the body derived from `body_pkg`/`chara`. Mods shadow vanilla, so one path covers both.
    pub body_override: Option<String>,
}

impl CharacterManifest {
    /// Roster defaults for `slot`, then env overrides: `CHARA=pl0000`, `COSTUME=LeonUsa`,
    /// `BODY_PKG=uPl00LeonUsa`, `BASE_BANK=Bh`. Out-of-range slots wrap into the roster.
    pub fn for_slot(slot: usize) -> Self {
        let slot = slot % ROSTER.len();
        let (name, default_costume) = ROSTER[slot];
        let chara = std::env::var("CHARA").unwrap_or_else(|_| format!("pl{:02}00", slot));
        let costume = std::env::var("COSTUME").unwrap_or_else(|_| default_costume.to_string());
        let body_pkg = std::env::var("BODY_PKG").unwrap_or_else(|_| format!("uPl{:02}{}", slot, costume));
        let base_bank = std::env::var("BASE_BANK").unwrap_or_else(|_| "Bh".into());
        let motion = std::env::var("MOTION_CHARA").unwrap_or_else(|_| "pl0000".into());
        Self { slot, name, chara, motion, costume, body_pkg, base_bank, body_override: None }
    }

    /// Native body-retarget flag `player+0x3b6c` (`FUN_00acedb0`: character id 1 or 5..=6 —
    /// Helena, Sherry, Ada). Gates the PlayerBase `base.XFS` `std-*` groups (`FUN_00a56180`).
    pub fn body_retarget(&self) -> bool {
        std::env::var("RETARGET").map_or(matches!(self.slot, 1 | 5 | 6), |v| v != "0")
    }

    /// `{root}/{body_pkg}/data/chara/pl/{chara}/model/{chara}.mod`, or the `body_override`
    /// virtual path when the profile names one (mod copies win over vanilla).
    pub fn body_model(&self, root: &Path) -> PathBuf {
        if let Some(v) = &self.body_override {
            let virt = PathBuf::from(v);
            if let Some(hit) = crate::assets::find_all(root, "", &virt).into_iter().next() {
                return hit;
            }
        }
        let dir = root.join(&self.body_pkg).join(format!("data/chara/pl/{}/model", self.chara));
        let own = dir.join(format!("{}.mod", self.chara));
        // Non-default costumes name the body by costume digit (`uPl00LeonAsia` → `pl0010.mod`).
        let body = if own.is_file() {
            own
        } else {
            std::fs::read_dir(&dir).into_iter().flatten().filter_map(|e| e.ok().map(|e| e.path())).find(|p| p.extension().is_some_and(|e| e == "mod")).unwrap_or(own)
        };
        crate::mods::overlay(body)
    }

    /// `{root}/PlayerBase/soft/chara/pl/{chara}/{chara}.UNK#33046CD5` (player camera data).
    pub fn camera_file(&self, root: &Path) -> PathBuf {
        crate::mods::overlay(root.join(format!("PlayerBase/soft/chara/pl/{c}/{c}.UNK#33046CD5", c = self.motion)))
    }

    /// `{root}/PlayerBase/soft/chara/pl/{chara}/motsoft/{chara}{bank}.lmt` for a bank like `"CoA"`
    /// or `"BhA"`. Pass the full bank suffix (family + variant).
    pub fn motsoft(&self, root: &Path, bank: &str) -> PathBuf {
        crate::mods::overlay(root.join(format!("PlayerBase/soft/chara/pl/{c}/motsoft/{c}{bank}.lmt", c = self.motion)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helena_body_uses_shared_motion_set() {
        let m = CharacterManifest::for_slot(1);
        assert_eq!((m.chara.as_str(), m.motion.as_str(), m.body_pkg.as_str()), ("pl0100", "pl0000", "uPl01HelenaUsa"));
        let root = Path::new("/x");
        assert_eq!(m.body_model(root), Path::new("/x/uPl01HelenaUsa/data/chara/pl/pl0100/model/pl0100.mod"));
        assert_eq!(m.motsoft(root, "BhA"), Path::new("/x/PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000BhA.lmt"));
        assert!(m.body_retarget() && !CharacterManifest::for_slot(0).body_retarget());
    }

    #[test]
    fn leon_slot_0_matches_legacy_hardcoded_paths() {
        let m = CharacterManifest::for_slot(0);
        assert_eq!(m.chara, "pl0000");
        assert_eq!(m.costume, "LeonUsa");
        assert_eq!(m.body_pkg, "uPl00LeonUsa");
        let root = Path::new("/x");
        assert_eq!(m.body_model(root), Path::new("/x/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod"));
        assert_eq!(m.camera_file(root), Path::new("/x/PlayerBase/soft/chara/pl/pl0000/pl0000.UNK#33046CD5"));
        assert_eq!(m.motsoft(root, "CoA"), Path::new("/x/PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000CoA.lmt"));
    }

    #[test]
    fn derives_pl_id_and_package_per_slot() {
        let h = CharacterManifest::for_slot(1);
        assert_eq!(h.chara, "pl0100");
        assert_eq!(h.name, "Helena");
        assert_eq!(h.body_pkg, "uPl01HelenaUsa");
        assert_eq!(CharacterManifest::for_slot(2).chara, "pl0200");
        // Out-of-range wraps.
        assert_eq!(CharacterManifest::for_slot(8).slot, 0);
    }
}
