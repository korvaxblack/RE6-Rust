//! Player mods: an overlay on the virtual filesystem (`docs/PLAYER_MODS.md`).
//!
//! The game mounts every `.arc` into one virtual tree and later arcs shadow earlier ones; the viewer
//! does the same over `extracted_assets/<package>/<virtual path>` (see [`crate::assets`]). A mod is
//! just more virtual paths, searched *before* the vanilla packages. Accepted under `mods/`:
//! * `mods/<name>/` — loose files (`data/…`, `soft/…`) and/or RE6 `.arc` files anywhere inside;
//! * `mods/<name>.zip` — the same, zipped (stored or deflate);
//! * `mods/<name>.arc` — a bare native arc (existing RE6 PC mods are arc replacements).
//!
//! Every mod may carry a `manifest.json` ([`ModManifest`]); without one it is a plain file
//! override. A broken manifest disables that mod only (logged in [`ModRegistry::errors`]) — vanilla
//! assets keep working. Zips and arcs are unpacked once into `mods/.cache/<name>/`.

use serde::Deserialize;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

/// `manifest.json`. Unknown fields are ignored so newer mods still load on older viewers; every
/// list is optional. `schema` bumps only on breaking changes.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ModManifest {
    pub schema: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    /// Higher wins when two mods ship the same virtual path. Ties: name order.
    pub priority: i32,
    #[serde(default = "yes")]
    pub enabled: bool,
    pub shaders: Vec<ShaderEntry>,
    pub costumes: Vec<CostumeEntry>,
    pub weapons: Vec<WeaponEntry>,
    pub stages: Vec<StageEntry>,
}

fn yes() -> bool {
    true
}

/// A render feature toggle / WGSL override (`feature` names: [`crate::mods::SHADER_FEATURES`]).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct ShaderEntry {
    pub feature: String,
    /// Mod-relative `.wgsl` replacing the built-in one; `None` = only toggle.
    pub file: Option<String>,
    #[serde(default = "yes")]
    pub enabled: bool,
}

/// An outfit offered for a character. Adds a selectable entry; it does not replace a slot unless
/// it reuses a vanilla virtual path.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct CostumeEntry {
    /// Roster name (`"Leon"`) or pl id (`"pl0000"`).
    pub character: String,
    pub name: String,
    /// Virtual path of the body `.mod`, e.g. `data/chara/pl/pl0000/model/pl0000.mod`.
    pub body: String,
    /// Optional `.mrl` costume index (`pl0000_<n>.mrl`), as in the vanilla costume packs.
    pub costume: u32,
    /// Optional menu card image (virtual path, `.tex`/`.png`).
    pub icon: Option<String>,
    /// Default weapon ids for this outfit (`wp0000`…), like the Mercenaries per-costume loadout.
    pub loadout: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct WeaponEntry {
    /// Weapon id `wpNNNN`; a new id adds a weapon, a vanilla id overrides it.
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct StageEntry {
    /// Stage id `sNNNN`.
    pub id: String,
    pub name: String,
}

/// Built-in render features a shader pack may toggle or override.
pub const SHADER_FEATURES: [&str; 4] = ["hair", "color_correct", "spec_mask", "env_map"];

#[derive(Debug, Clone)]
pub struct Mod {
    pub manifest: ModManifest,
    /// Directories holding the mod's virtual tree (the mod dir and/or its unpack cache).
    pub roots: Vec<PathBuf>,
}

#[derive(Debug, Default)]
pub struct ModRegistry {
    /// Enabled mods, highest priority first.
    pub mods: Vec<Mod>,
    /// One line per mod that failed to load (bad zip, bad manifest, …).
    pub errors: Vec<String>,
}

impl ModRegistry {
    /// Scan `mods_dir`. Never fails: a missing dir is an empty registry.
    pub fn scan(mods_dir: &Path) -> Self {
        let mut reg = ModRegistry::default();
        let cache = mods_dir.join(".cache");
        let mut entries: Vec<PathBuf> = std::fs::read_dir(mods_dir)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
            .collect();
        entries.sort();
        for p in entries {
            let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
            let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
            let out = cache.join(&stem);
            let mounted = match ext.as_deref() {
                _ if p.is_dir() => mount_dir(&p, &out),
                Some("zip") => fresh(&p, &out, |o| unzip(&p, o).and_then(|_| unpack_arcs_in(o, o))).map(|_| vec![out.clone()]),
                Some("arc") => fresh(&p, &out, |o| unpack_arc(&p, o)).map(|_| vec![out.clone()]),
                _ => continue,
            };
            match mounted.and_then(|roots| load_manifest(&roots, &stem).map(|m| (roots, m))) {
                Ok((_, m)) if !m.enabled => {}
                Ok((roots, manifest)) => reg.mods.push(Mod { manifest, roots }),
                Err(e) => reg.errors.push(format!("{}: {e}", p.display())),
            }
        }
        reg.mods.sort_by(|a, b| b.manifest.priority.cmp(&a.manifest.priority));
        reg
    }

    /// Every mod copy of `virt` (a path like `data/chara/…/x.tex`), highest priority first.
    pub fn resolve_all(&self, virt: &Path) -> Vec<PathBuf> {
        let virt = norm(virt);
        self.mods.iter().flat_map(|m| &m.roots).map(|r| r.join(&virt)).filter(|p| p.is_file()).collect()
    }

    /// Whether `dir` holds mod roots (so package scans there must fall back to vanilla).
    pub fn is_mod_dir(&self, dir: &Path) -> bool {
        self.mods.iter().flat_map(|m| &m.roots).any(|r| r.parent() == Some(dir))
    }

    /// Outfits registered for a character (roster name or pl id, case-insensitive).
    pub fn costumes_for<'a>(&'a self, who: &'a str) -> impl Iterator<Item = (&'a Mod, &'a CostumeEntry)> + 'a {
        self.mods.iter().flat_map(|m| m.manifest.costumes.iter().map(move |c| (m, c))).filter(move |(_, c)| c.character.eq_ignore_ascii_case(who))
    }

    /// The winning shader entry for a feature: `Some(false)`-style toggles and WGSL overrides.
    pub fn shader(&self, feature: &str) -> Option<(&Mod, &ShaderEntry)> {
        self.mods.iter().find_map(|m| m.manifest.shaders.iter().find(|s| s.feature == feature).map(|s| (m, s)))
    }
}

static REGISTRY: OnceLock<ModRegistry> = OnceLock::new();
static VANILLA: OnceLock<PathBuf> = OnceLock::new();

/// Install the process-wide registry (once, at startup) with the vanilla `extracted_assets` root.
// ponytail: process global, the viewer has exactly one asset tree; pass it explicitly if that changes.
pub fn install(reg: ModRegistry, vanilla_root: &Path) -> &'static ModRegistry {
    let _ = VANILLA.set(vanilla_root.to_path_buf());
    REGISTRY.get_or_init(|| reg)
}

pub fn registry() -> Option<&'static ModRegistry> {
    REGISTRY.get()
}

pub fn vanilla_root() -> Option<&'static Path> {
    VANILLA.get().map(PathBuf::as_path)
}

/// Mod override for an on-disk `<root>/<package>/<virt>` path, or the path itself.
pub fn overlay(path: PathBuf) -> PathBuf {
    let hit = registry().zip(crate::assets::VirtualPath::split(&path)).and_then(|(r, vp)| r.resolve_all(&vp.virt).into_iter().next());
    hit.unwrap_or(path)
}

/// Unpack only when the cache is missing or older than the source.
fn fresh(src: &Path, out: &Path, unpack: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let stamp = out.join(".stamp");
    let newer = |a: &Path, b: &Path| -> bool {
        let t = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        matches!((t(a), t(b)), (Some(a), Some(b)) if a <= b)
    };
    if newer(src, &stamp) {
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    unpack(out)?;
    std::fs::write(stamp, b"").map_err(|e| e.to_string())
}

/// A mod dir is mounted as-is; any `.arc` inside is also unpacked into `cache`.
fn mount_dir(dir: &Path, cache: &Path) -> Result<Vec<PathBuf>, String> {
    let arcs = arcs_in(dir);
    let Some(newest) = arcs.iter().max_by_key(|a| std::fs::metadata(a).and_then(|m| m.modified()).ok()) else {
        return Ok(vec![dir.to_path_buf()]);
    };
    fresh(newest, cache, |o| unpack_arcs_in(dir, o))?;
    Ok(vec![dir.to_path_buf(), cache.to_path_buf()])
}

fn arcs_in(dir: &Path) -> Vec<PathBuf> {
    let mut arcs = vec![];
    walk(dir, &mut |p| {
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("arc")) {
            arcs.push(p.to_path_buf())
        }
    });
    arcs
}

fn unpack_arcs_in(dir: &Path, out: &Path) -> Result<(), String> {
    arcs_in(dir).iter().try_for_each(|a| unpack_arc(a, out))
}

fn walk(dir: &Path, f: &mut dyn FnMut(&Path)) {
    for p in std::fs::read_dir(dir).into_iter().flatten().filter_map(|e| e.ok().map(|e| e.path())) {
        if p.is_dir() { walk(&p, f) } else { f(&p) }
    }
}

fn load_manifest(roots: &[PathBuf], stem: &str) -> Result<ModManifest, String> {
    let mut m = match roots.iter().map(|r| r.join("manifest.json")).find(|p| p.is_file()) {
        Some(p) => {
            let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
            serde_json::from_str::<ModManifest>(&text).map_err(|e| format!("manifest.json: {e}"))?
        }
        None => ModManifest { enabled: true, ..Default::default() },
    };
    if m.id.is_empty() {
        m.id = stem.to_string();
    }
    if m.name.is_empty() {
        m.name = m.id.clone();
    }
    Ok(m)
}

/// Lower-cased, `/`-separated, relative-only; `None` for anything escaping the mod (zip-slip).
fn safe_rel(name: &str) -> Option<PathBuf> {
    let p = PathBuf::from(name.replace('\\', "/"));
    p.components().all(|c| matches!(c, Component::Normal(_))).then_some(p)
}

/// Mods may ship `nativePC/…` or `data/…`; vanilla lookups use the latter.
fn norm(virt: &Path) -> PathBuf {
    virt.components().skip_while(|c| c.as_os_str() == "nativePC").collect()
}

fn write_file(out: &Path, rel: &Path, data: &[u8]) -> Result<(), String> {
    let p = out.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(&p, data).map_err(|e| format!("{}: {e}", p.display()))
}

/// Minimal zip reader (central directory; stored + deflate). No zip64 / encryption.
// ponytail: hand-rolled to keep the crate dep-light; swap for the `zip` crate if mods need zip64.
pub fn unzip(src: &Path, out: &Path) -> Result<(), String> {
    let b = std::fs::read(src).map_err(|e| e.to_string())?;
    let u16_ = |o: usize| b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize).ok_or("truncated zip");
    let u32_ = |o: usize| b.get(o..o + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()) as usize).ok_or("truncated zip");
    let eocd = (0..b.len().saturating_sub(21)).rev().find(|&i| b[i..i + 4] == [0x50, 0x4b, 5, 6]).ok_or("not a zip")?;
    let (count, mut cd) = (u16_(eocd + 10)?, u32_(eocd + 16)?);
    for _ in 0..count {
        if u32_(cd)? != 0x0201_4b50 {
            return Err("bad central directory".into());
        }
        let (method, csize, nlen, xlen, clen, lho) = (u16_(cd + 10)?, u32_(cd + 20)?, u16_(cd + 28)?, u16_(cd + 30)?, u16_(cd + 32)?, u32_(cd + 42)?);
        let name = String::from_utf8_lossy(b.get(cd + 46..cd + 46 + nlen).ok_or("truncated zip")?).into_owned();
        cd += 46 + nlen + xlen + clen;
        if name.ends_with('/') {
            continue;
        }
        let rel = safe_rel(&name).ok_or_else(|| format!("unsafe path in zip: {name}"))?;
        let data_at = lho + 30 + u16_(lho + 26)? + u16_(lho + 28)?;
        let raw = b.get(data_at..data_at + csize).ok_or("truncated zip")?;
        let data = match method {
            0 => raw.to_vec(),
            8 => {
                let mut v = vec![];
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut v).map_err(|e| format!("{name}: {e}"))?;
                v
            }
            m => return Err(format!("{name}: unsupported zip method {m}")),
        };
        write_file(out, &rel, &data)?;
    }
    Ok(())
}

/// Unpack a native RE6 `.arc` into virtual paths (`name + ext`, same naming as `unpack_arc.py`).
pub fn unpack_arc(src: &Path, out: &Path) -> Result<(), String> {
    let data = std::fs::read(src).map_err(|e| e.to_string())?;
    let arc = crate::Arc::parse(&data).map_err(|e| format!("{}: {e}", src.display()))?;
    for e in &arc.entries {
        let name = format!("{}{}", e.name, type_ext(e.type_hash.0));
        let rel = safe_rel(&name).ok_or_else(|| format!("unsafe path in arc: {name}"))?;
        write_file(out, &rel, &arc.read_entry(e).map_err(|e| e.to_string())?)?;
    }
    Ok(())
}

/// Extension for an arc type hash (`tools/python/re6_type_map.cfg`), else `.UNK#XXXXXXXX`.
pub fn type_ext(hash: u32) -> String {
    const MAP: &str = include_str!("../../tools/python/re6_type_map.cfg");
    MAP.lines()
        .filter_map(|l| l.split_whitespace().collect::<Vec<_>>().get(..2).map(|v| (v[0].to_owned(), v[1].to_owned())))
        .find(|(h, _)| u32::from_str_radix(h, 16) == Ok(hash))
        .map_or(format!(".UNK#{hash:08X}"), |(_, e)| e)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("re6_mods_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Stored-entry zip writer for the test (local header + central dir + EOCD).
    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut out, mut cd) = (vec![], vec![]);
        for (name, data) in files {
            let crc = !crc32(data);
            let lho = out.len() as u32;
            let hdr = |sig: u32, central: bool| {
                let mut h = sig.to_le_bytes().to_vec();
                if central { h.extend([20, 0]); }
                h.extend([20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
                h.extend(crc.to_le_bytes());
                h.extend((data.len() as u32).to_le_bytes());
                h.extend((data.len() as u32).to_le_bytes());
                h.extend((name.len() as u16).to_le_bytes());
                h.extend([0, 0]);
                if central { h.extend([0; 6]); h.extend([0; 4]); h.extend(lho.to_le_bytes()); }
                h.extend(name.as_bytes());
                h
            };
            out.extend(hdr(0x0403_4b50, false));
            out.extend(*data);
            cd.extend(hdr(0x0201_4b50, true));
        }
        let at = out.len() as u32;
        out.extend(&cd);
        out.extend([0x50, 0x4b, 5, 6, 0, 0, 0, 0]);
        out.extend((files.len() as u16).to_le_bytes());
        out.extend((files.len() as u16).to_le_bytes());
        out.extend((cd.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    fn crc32(d: &[u8]) -> u32 {
        let mut c = !0u32;
        for &b in d {
            c ^= b as u32;
            for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }; }
        }
        c
    }

    #[test]
    fn zip_dir_and_priority_overlay() {
        let mods = tmp("overlay");
        let tex = "data/chara/pl/pl0000/model/x.tex";
        let manifest = br#"{"name":"Hi","priority":5,"costumes":[{"character":"Leon","name":"Tux","body":"data/chara/pl/pl0000/model/pl0000.mod","loadout":["wp0000"]}],"shaders":[{"feature":"hair","enabled":false}],"future_field":1}"#;
        std::fs::write(mods.join("a.zip"), zip(&[("manifest.json", manifest), (tex, b"zip")])).unwrap();
        std::fs::create_dir_all(mods.join("b/data/chara/pl/pl0000/model")).unwrap();
        std::fs::write(mods.join("b").join(tex), b"dir").unwrap();
        std::fs::create_dir_all(mods.join("broken")).unwrap();
        std::fs::write(mods.join("broken/manifest.json"), b"{not json").unwrap();
        std::fs::write(mods.join("evil.zip"), zip(&[("../escape.txt", b"x")])).unwrap();

        let reg = ModRegistry::scan(&mods);
        assert_eq!(reg.mods.iter().map(|m| m.manifest.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(reg.errors.len(), 2, "{:?}", reg.errors); // broken manifest + zip-slip, both skipped
        assert!(!mods.parent().unwrap().join("escape.txt").exists());
        let hits = reg.resolve_all(Path::new(tex));
        assert_eq!(std::fs::read(&hits[0]).unwrap(), b"zip"); // priority 5 beats 0
        assert_eq!(hits.len(), 2);
        assert_eq!(reg.resolve_all(&Path::new("nativePC").join(tex)).len(), 2);
        let (_, c) = reg.costumes_for("leon").next().unwrap();
        assert_eq!((c.name.as_str(), c.loadout.as_slice()), ("Tux", &["wp0000".to_string()][..]));
        assert_eq!(reg.shader("hair").map(|(_, s)| s.enabled), Some(false));
        assert!(reg.is_mod_dir(&mods.join(".cache")) && reg.is_mod_dir(&mods));
        // Second scan reuses the cache.
        assert_eq!(ModRegistry::scan(&mods).mods.len(), 2);
        let _ = std::fs::remove_dir_all(&mods);
    }

    #[test]
    fn bare_arc_mod_unpacks_to_virtual_paths() {
        let arc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nativePC/arc/DX9/Custom.arc");
        if !arc.is_file() {
            return;
        }
        let mods = tmp("arc");
        std::fs::copy(&arc, mods.join("Custom.arc")).unwrap();
        let reg = ModRegistry::scan(&mods);
        assert!(reg.errors.is_empty(), "{:?}", reg.errors);
        let data = std::fs::read(&arc).unwrap();
        let e = &crate::Arc::parse(&data).unwrap().entries[0];
        let virt = format!("{}{}", e.name.replace('\\', "/"), type_ext(e.type_hash.0));
        assert_eq!(reg.resolve_all(Path::new(&virt)).len(), 1, "{virt}");
        let _ = std::fs::remove_dir_all(&mods);
    }
}
