//! MT Framework `.mrl` material library reader (RE6 / `MRL\0`).
//!
//! An `.mrl` sits beside its `.mod` and names the textures (and shader parameters) the model
//! uses. We parse the header and the **texture table** — the authoritative list of textures a
//! model references, which lets the viewer bind real textures instead of globbing by filename.
//!
//! Layout (little-endian), validated across 40 extracted samples (357 texture records):
//! ```text
//! 0x00  char[4]  magic 'MRL\0'
//! 0x04  u32      version (0x21 = 33)
//! 0x08  u32      material_count
//! 0x0C  u32      texture_count
//! 0x10  u32      shader-table hash (const 0x6A5489B8 in corpus)
//! 0x14  u32      texture-table offset (always 0x1C)
//! 0x18  u32      material-table offset
//! ```
//! Texture record (stride 76 bytes, `texture_count` of them at the texture-table offset):
//! ```text
//! +0x00  u32      type hash (0x241F5DEB rTexture .tex, 0x7808EA10 rRenderTargetTexture .rtex)
//! +0x04  u32      0
//! +0x08  u32      0
//! +0x0C  char[64] virtual path, NUL-terminated (e.g. "effect\mod\001d\md001d_BM")
//! ```
//! The material table follows the texture table: `material_count` fixed **60-byte headers**
//! (name/id hashes + a 3-word shader id + flags), each pointing (abs file offset at +0x34) to a
//! variable-length **param block** = N 12-byte command records (`cX cd` tagged shader-constant
//! bindings, N = low byte of the +0x18 flags word) followed by the float constant buffer. Verified
//! on all 22 corpus samples (command count matches the flag byte; the last block ends exactly at
//! EOF). ponytail: structural decode only — per-param *constant semantics* need the MT Framework
//! shader-parameter name DB we don't have, so float payloads stay raw rather than guessed. C3
//! sampler slot keys and texture-table references are decoded separately by `Mat::texture_slots`.

use crate::u32_le;

/// MT Framework type hash for `.tex` resources.
pub const TYPE_TEX: u32 = 0x241F_5DEB;

#[derive(Debug, Clone)]
pub struct TexRef {
    /// Resource type hash (`TYPE_TEX` for ordinary textures).
    pub type_hash: u32,
    /// Virtual path as stored, backslash-separated, no extension (e.g. `effect\mod\001d\md001d_BM`).
    pub path: String,
}

impl TexRef {
    /// Final path component (e.g. `md001d_BM`) — what the loose `.tex` files are named on disk.
    pub fn basename(&self) -> &str {
        self.path.rsplit(['\\', '/']).next().unwrap_or(&self.path)
    }

    /// True if the basename carries the given role tag (e.g. `_BM`, `_NM`): either as a suffix
    /// (`dogtag_BM`) or as the infix of the stage-library convention `<set>_BM-<name>`
    /// (`s0023_BM-wall05`, `s0500_BM-ground00aa`), which most Lanshiang (s1202) scenery uses.
    pub fn has_suffix(&self, suffix: &str) -> bool {
        let b = self.basename();
        b.ends_with(suffix) || b.contains(&format!("{suffix}-"))
    }
}

#[derive(Debug)]
pub enum MrlError {
    BadMagic,
    Truncated { need: usize, have: usize },
}

impl std::fmt::Display for MrlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MrlError::BadMagic => write!(f, "not an MRL file (bad magic)"),
            MrlError::Truncated { need, have } => write!(f, "truncated: need {need}, have {have}"),
        }
    }
}
impl std::error::Error for MrlError {}

/// One shader-constant command inside a material param block (12 bytes on disk).
#[derive(Debug, Clone)]
pub struct MatCommand {
    /// Raw 4-byte command header (LE). Low byte is the tag (`0xc0`..`0xc3`); the upper 24 bits are
    /// a param-name id fragment (`0xcd` + 16-bit key). Kept whole since the id hashing is unknown.
    pub header: u32,
    /// 8-byte value payload (two 4-byte words; interpret as `[f32;2]`/`[u32;2]` per param type).
    pub payload: [u8; 8],
}

impl Mat {
    /// Texture bindings: every `c3` command is a sampler slot whose payload word 0 is a
    /// **1-based** index into `Material::textures` (0 = slot unbound). Yields
    /// `(slot_key, texture_index)`, slot key = `header >> 20` (e.g. `0x347` albedo, `0x34a` normal,
    /// `0x35a` `_MM`, `0x34b` detail) — verified on pl0000_0/pl0003_0/dogtag `.mrl`.
    pub fn texture_slots(&self) -> impl Iterator<Item = (u16, usize)> + '_ {
        self.commands.iter().filter(|c| c.tag() == 0xc3).filter_map(|c| {
            let w0 = u32::from_le_bytes(c.payload[0..4].try_into().unwrap()) as usize;
            (w0 > 0).then(|| ((c.header >> 20) as u16, w0 - 1))
        })
    }

    /// Blend state MFX id (header +0x0c, low 12 bits; every MRL reference is
    /// `jamcrc(name) & 0xFFFFF) << 12 | mfx_id`): `BS_SOLID`, `BS_BLEND_ALPHA`, `BS_ADD_ALPHA`, ...
    pub fn blend_state(&self) -> u16 {
        (self.shader[0] & 0xfff) as u16
    }

    /// `c0` feature selection: option MFX id chosen for `feature` (e.g. `FBRDF` → `FBRDFHair`).
    pub fn feature(&self, feature: u16) -> Option<u16> {
        self.commands.iter().filter(|c| c.tag() == 0xc0).find_map(|c| {
            let (w1, w2) = c.words();
            (w2 & 0xfff == feature as u32).then_some((w1 & 0xfff) as u16)
        })
    }

    /// `n` floats of `$Globals` starting at float `index` (offsets in `docs/MATERIAL_FORMAT.md` §3;
    /// `c1` w2 = CB id, w1 = byte offset from the param-block start, i.e. before the commands).
    pub fn globals(&self, index: usize, n: usize) -> Option<&[f32]> {
        self.cb(CB_GLOBALS, index, n)
    }

    /// `n` floats of constant buffer `cb` (MFX id, e.g. [`CB_MATERIAL`]) from float `index`.
    pub fn cb(&self, cb: u16, index: usize, n: usize) -> Option<&[f32]> {
        let off = self.commands.iter().filter(|c| c.tag() == 0xc1).find_map(|c| {
            let (w1, w2) = c.words();
            (w2 & 0xfff == cb as u32).then_some(w1 as usize)
        })?;
        let start = off.checked_sub(self.commands.len() * CMD_RECORD)? / 4 + index;
        self.constants.get(start..start + n)
    }
}

/// MFX object ids (`AppShaderPackage.mfx`, low 12 bits of an MRL reference).
pub const CB_GLOBALS: u16 = 0x14c;
pub const CB_MATERIAL: u16 = 0x1ea;
/// `CBMaterial` float offset of `fReflectiveColor` (3 floats).
pub const M_REFLECTIVE_COLOR: usize = 4;
pub const F_SPECULAR: u16 = 0x57f;
pub const F_SPECULAR_DISABLE: u16 = 0x581;
pub const F_REFLECT: u16 = 0x579;
pub const F_REFLECT_CUBE_MAP: u16 = 0x57a;
/// Texture slot keys (`Mat::texture_slots`).
pub const T_ENV_MAP: u16 = 0x356;
pub const T_SPECULAR_MAP: u16 = 0x35a;
pub const BS_SOLID: u16 = 0x163;
pub const BS_BLEND_ALPHA: u16 = 0x165;
pub const BS_ADD_ALPHA: u16 = 0x16b;
pub const F_BRDF: u16 = 0x528;
pub const F_BRDF_HAIR: u16 = 0x9f8;
/// `$Globals` float offsets.
pub const G_SPECULAR_COLOR: usize = 36;
pub const G_SHININESS: usize = 39;
pub const G_PRIMARY_SHIFT: usize = 12; // + fSecondaryShift @13
pub const G_PRIMARY_EXPO: usize = 44; // + fSecondaryExpo @45
pub const G_PRIMARY_COLOR: usize = 48;
pub const G_SECONDARY_COLOR: usize = 52;

impl MatCommand {
    /// Payload as `(w1, w2)`.
    pub fn words(&self) -> (u32, u32) {
        (
            u32::from_le_bytes(self.payload[0..4].try_into().unwrap()),
            u32::from_le_bytes(self.payload[4..8].try_into().unwrap()),
        )
    }
}

impl MatCommand {
    /// Command tag, `0xc0`..`0xc3`.
    pub fn tag(&self) -> u8 {
        (self.header & 0xff) as u8
    }
}

/// One material: identity + shader id + decoded param block (commands + float constant buffer).
#[derive(Debug, Clone)]
pub struct Mat {
    /// Shared/material-class name hash (`0x5fb0ebe4` is the common default across the corpus).
    pub name_hash: u32,
    /// Per-material unique id hash.
    pub id_hash: u32,
    /// Shader id triple at header +0x0c/+0x10/+0x14 (selects the MT Framework shader).
    pub shader: [u32; 3],
    /// Flags word at +0x18; its low byte is the command count.
    pub flags: u32,
    /// Shader-constant binding commands (`flags & 0xff` of them).
    pub commands: Vec<MatCommand>,
    /// Float constant buffer following the commands (the actual uniform values).
    pub constants: Vec<f32>,
}

/// A parsed `.mrl`: counts, the texture reference table, and the decoded material table.
#[derive(Debug, Clone)]
pub struct Material {
    pub version: u32,
    pub material_count: u32,
    pub textures: Vec<TexRef>,
    pub materials: Vec<Mat>,
}

const TEX_RECORD: usize = 76;
const MAT_HEADER: usize = 0x3c;
const CMD_RECORD: usize = 12;

impl Material {
    pub fn parse(d: &[u8]) -> Result<Self, MrlError> {
        if d.len() < 0x1C {
            return Err(MrlError::Truncated { need: 0x1C, have: d.len() });
        }
        if &d[0..4] != b"MRL\0" {
            return Err(MrlError::BadMagic);
        }
        let version = u32_le(d, 0x04);
        let material_count = u32_le(d, 0x08);
        let texture_count = u32_le(d, 0x0C) as usize;
        let tex_off = u32_le(d, 0x14) as usize;

        let need = tex_off + texture_count * TEX_RECORD;
        if d.len() < need {
            return Err(MrlError::Truncated { need, have: d.len() });
        }

        let mut textures = Vec::with_capacity(texture_count);
        for i in 0..texture_count {
            let base = tex_off + i * TEX_RECORD;
            let type_hash = u32_le(d, base);
            let name = &d[base + 12..base + 12 + 64];
            let nul = name.iter().position(|&c| c == 0).unwrap_or(64);
            let path = String::from_utf8_lossy(&name[..nul]).into_owned();
            textures.push(TexRef { type_hash, path });
        }

        // Material table: fixed 60-byte headers immediately after the texture table, each pointing
        // (abs file offset at +0x34, byte size at +0x08) to its variable-length param block.
        let mat_off = tex_off + texture_count * TEX_RECORD;
        let mut materials = Vec::with_capacity(material_count as usize);
        for i in 0..material_count as usize {
            let h = mat_off + i * MAT_HEADER;
            if d.len() < h + MAT_HEADER {
                return Err(MrlError::Truncated { need: h + MAT_HEADER, have: d.len() });
            }
            let flags = u32_le(d, h + 0x18);
            let cmd_count = (flags & 0xff) as usize;
            let blk_off = u32_le(d, h + 0x34) as usize;
            let blk_size = u32_le(d, h + 0x08) as usize;
            if d.len() < blk_off + blk_size {
                return Err(MrlError::Truncated { need: blk_off + blk_size, have: d.len() });
            }
            let mut commands = Vec::with_capacity(cmd_count);
            for c in 0..cmd_count {
                let b = blk_off + c * CMD_RECORD;
                let header = u32_le(d, b);
                let mut payload = [0u8; 8];
                payload.copy_from_slice(&d[b + 4..b + 12]);
                commands.push(MatCommand { header, payload });
            }
            // Remainder of the block is the float constant buffer.
            let cbuf = blk_off + cmd_count * CMD_RECORD;
            let constants = d[cbuf..blk_off + blk_size]
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            materials.push(Mat {
                name_hash: u32_le(d, h),
                id_hash: u32_le(d, h + 0x04),
                shader: [u32_le(d, h + 0x0c), u32_le(d, h + 0x10), u32_le(d, h + 0x14)],
                flags,
                commands,
                constants,
            });
        }

        Ok(Material { version, material_count, textures, materials })
    }

    /// Material whose `id_hash` matches a `.mod` material id (`Model::material_ids`).
    pub fn mat_by_id(&self, id: u32) -> Option<&Mat> {
        self.materials.iter().find(|m| m.id_hash == id)
    }

    /// Texture bound by material `mat` for role `suffix`: the first of its `c3` texture slots
    /// (in command order) whose basename ends with `suffix`. Command order puts the surface's own
    /// map (slot key `0x347` = `_BM`, `0x34a` = `_NM`) before shared overlays like `pl_Blood_BM`.
    pub fn mat_texture(&self, mat: &Mat, suffix: &str) -> Option<&TexRef> {
        mat.texture_slots().filter_map(|(_, i)| self.textures.get(i)).find(|t| t.has_suffix(suffix))
    }

    /// Texture bound to an exact C3 sampler slot (e.g. `0x347` base/albedo, `0x34a` normal).
    pub fn mat_texture_by_slot(&self, mat: &Mat, slot_key: u16) -> Option<&TexRef> {
        let index = mat
            .texture_slots()
            .find_map(|(key, index)| (key == slot_key).then_some(index))?;
        self.textures.get(index)
    }

    /// First referenced texture whose basename ends with `suffix` (e.g. `_BM` diffuse, `_NM` normal).
    pub fn texture_with_suffix(&self, suffix: &str) -> Option<&TexRef> {
        self.textures.iter().find(|t| t.has_suffix(suffix))
    }

    /// Best texture for a model whose file stem is `stem` and role `suffix`: prefer a basename
    /// that both starts with `stem` and ends with `suffix` (MT Framework's `<stem><suffix>`
    /// convention, e.g. `dogtag_BM`), else the first texture ending with `suffix`. This avoids
    /// grabbing an unrelated slot's map (a multi-material `.mrl` lists many `_BM` textures).
    pub fn texture_for(&self, stem: &str, suffix: &str) -> Option<&TexRef> {
        self.textures
            .iter()
            .find(|t| t.basename().starts_with(stem) && t.has_suffix(suffix))
            .or_else(|| self.texture_with_suffix(suffix))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");

    #[test]
    fn parse_md001d_mrl() {
        let path = format!("{BASE}/coreEff/effect/mod/001d/md001d.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).expect("parse md001d.mrl");
        assert_eq!(m.version, 0x21);
        assert_eq!(m.material_count, 1);
        assert_eq!(m.textures.len(), 1);
        let t = &m.textures[0];
        assert_eq!(t.type_hash, TYPE_TEX);
        assert_eq!(t.basename(), "md001d_BM");
        assert!(t.has_suffix("_BM"));
        assert!(m.texture_with_suffix("_BM").is_some());
        assert!(m.texture_with_suffix("_NM").is_none());
    }

    #[test]
    fn stage_library_infix_roles() {
        // s1202 buildings bind `s0023_BM-wall05`-style maps; suffix-only matching hid 300+ slots
        // (the "missing walls" of Urban Chaos).
        let path = format!("{BASE}/s1202Scr/data/stage/s1202/scr/scr00/y-haibill_00.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).expect("parse y-haibill_00.mrl");
        let t = m.textures.iter().find(|t| t.basename() == "s0023_BM-wall05").expect("wall05");
        assert!(t.has_suffix("_BM") && !t.has_suffix("_NM"));
        let with_bm = m.materials.iter().filter(|x| m.mat_texture(x, "_BM").is_some()).count();
        assert!(with_bm * 2 > m.materials.len(), "{with_bm}/{}", m.materials.len());
    }

    #[test]
    fn texture_for_prefers_stem_match() {
        // dogtag.mrl lists 11 textures incl. several `_BM` (ckpt00_NOMIP_BM first). For the
        // `dogtag` model we must pick `dogtag_BM`, not the first unrelated `_BM` slot.
        let path = format!("{BASE}/Core/data/id/cockpit/dogtag.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).expect("parse dogtag.mrl");
        assert_eq!(m.texture_with_suffix("_BM").unwrap().basename(), "ckpt00_NOMIP_BM");
        assert_eq!(m.texture_for("dogtag", "_BM").unwrap().basename(), "dogtag_BM");
        assert_eq!(m.texture_for("dogtag", "_NM").unwrap().basename(), "dogtag_NM");
    }

    #[test]
    fn decode_material_table() {
        // md001d: single material, command count must equal the flag byte, and the param block
        // (commands + float constants) must be fully accounted for.
        let path = format!("{BASE}/coreEff/effect/mod/001d/md001d.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).expect("parse md001d.mrl");
        assert_eq!(m.materials.len() as u32, m.material_count);
        let mat = &m.materials[0];
        assert_eq!(mat.commands.len(), (mat.flags & 0xff) as usize);
        for c in &mat.commands {
            assert!((0xc0..=0xc3).contains(&c.tag()), "command tag {:#x} out of range", c.tag());
        }
        assert!(!mat.constants.is_empty(), "material has a float constant buffer");
    }

    #[test]
    fn decode_dogtag_materials() {
        // Every material's command count matches its flag byte across a multi-material file.
        let path = format!("{BASE}/Core/data/id/cockpit/dogtag.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).expect("parse dogtag.mrl");
        assert_eq!(m.materials.len() as u32, m.material_count);
        for mat in &m.materials {
            assert_eq!(mat.commands.len(), (mat.flags & 0xff) as usize);
        }
        let mat = m.mat_by_id(0xebb9_9e49).expect("dogtag material");
        assert_eq!(
            m.mat_texture_by_slot(mat, 0x347).unwrap().basename(),
            "dogtag_BM"
        );
        assert_eq!(
            m.mat_texture_by_slot(mat, 0x34a).unwrap().basename(),
            "dogtag_NM"
        );
        assert_eq!(
            m.mat_texture_by_slot(mat, 0x35a).unwrap().basename(),
            "dogtag_MM"
        );
    }

    #[test]
    fn decode_leon_hair_shader_params() {
        // pl0003_0 mat 7 (front hair): BSBlendAlpha, FBRDF=FBRDFHair, fShininess 500,
        // fSpecularColor 1 (decoded with tools/shader/mrl3.py against AppShaderPackage.mfx).
        let path = format!("{BASE}/uPlTex0000_0/data/chara/pl/pl0000/model/pl0003_0.mrl");
        let Ok(d) = std::fs::read(&path) else { return };
        let m = Material::parse(&d).unwrap();
        let hair = m.mat_by_id(0xf63d_d994).expect("hair material");
        assert_eq!(hair.blend_state(), BS_BLEND_ALPHA);
        assert_eq!(hair.feature(F_BRDF), Some(F_BRDF_HAIR));
        assert_eq!(hair.globals(G_SHININESS, 1), Some(&[500.0][..]));
        assert_eq!(hair.globals(G_SPECULAR_COLOR, 3), Some(&[1.0, 1.0, 1.0][..]));
        assert_eq!(m.materials[4].globals(G_SHININESS, 1), Some(&[40.0][..]));
    }
}
