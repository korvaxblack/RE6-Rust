//! RE6 `.mod` (rModel) parser — MT Framework version 211. See `MODEL_FORMAT.md`.
//!
//! Layout derived empirically and validated by arithmetic closure across the sample
//! models. Fields are little-endian; the file is parsed from an in-memory buffer.

use crate::{f32_le, u16_le, u32_le};

pub const MOD_MAGIC: [u8; 4] = *b"MOD\0";
pub const MOD_VERSION: u16 = 211;
pub const HEADER_SIZE: usize = 0x80;
pub const PRIMITIVE_SIZE: usize = 48;
pub const BONE_INFO_SIZE: usize = 24;
pub const BONE_MATRIX_SIZE: usize = 64; // 4 rows x (vec3 + 4-byte pad)

/// 128-byte `.mod` header (`#[repr(C)]` mirrors the on-disk layout).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ModHeader {
    pub magic: [u8; 4],
    pub version: u16,
    pub bone_count: u16,     // 0x06 number of bones (0 == rigid)
    pub mesh_count: u16,     // 0x08 primitive/sub-mesh count (authoritative table length)
    pub material_count: u16, // 0x0A entries in the sibling `.mrl`
    pub vertex_count: u32,
    pub index_count: u32, // == 3 * face_count
    pub face_count: u32,
    pub vertex_buffer_size: u32,
    pub _r0: u32,
    pub bone_count2: u32,          // 0x20 bone_map row count
    pub bones_offset: u32,         // 0x24 ptr_bone (bone info + matrix tables)
    pub bone_map_offset: u32,      // 0x28 ptr_bone_map (256B remap rows)
    pub groups_offset: u32,        // 0x2C material-id table: `material_count` u32 hashes (== `.mrl` `Mat::id_hash`)
    pub mesh_table_offset: u32,    // 0x30
    pub vertex_buffer_offset: u32, // 0x34
    pub index_buffer_offset: u32,  // 0x38
    pub index_buffer_end: u32,     // 0x3C (== fileSize - 4)
    pub bsphere: [f32; 4],
    pub aabb_min: [f32; 4],
    pub aabb_max: [f32; 4],
    pub lod_lo: u32,
    pub lod_hi: u32,
    pub flags: u32,
    pub _fill: u32,
}

/// 48-byte primitive (sub-mesh) descriptor. Field map confirmed against the MT Framework
/// Blender importer's `MODMeshPartv2` (RE6 ver211): see `MODEL_FORMAT.md`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ModPrimitive {
    pub marker: u16,     // +0x00 group/flag word (NOT a sentinel: varies FFFF/FDF7/1020)
    pub vertex_count: u16, // +0x02
    pub id: u8,          // +0x04 sequential part id (NOT the material)
    pub material: u16,   // +0x05 raw word; `material >> 4` indexes `Model::material_ids` (see `material_index`)
    pub lod: u8,         // +0x07 LOD mask (0xFF == all levels)
    pub _f0: [u8; 2],    // +0x08
    pub block_size: u8,  // +0x0A vertex stride in bytes (authoritative; see decode)
    pub _pad: u8,        // +0x0B
    pub vertex_sub: u32,    // +0x0C vertex sub-index (base += stride * vertex_sub)
    pub vertex_offset: u32, // +0x10 byte offset into the vertex buffer for this primitive
    pub vertex_layout_hash: u32, // +0x14
    pub index_start: u32,        // +0x18
    pub index_count: u32,        // +0x1C index count (NOT triangle count)
    pub bone_remap_id: u8,       // +0x25 index into the skeleton's bone remap table
    pub _tail: [u8; 16],         // +0x20
}

impl ModPrimitive {
    /// Material slot: the +0x05 word holds the index in its upper 12 bits (observed values are
    /// multiples of 16: 0,16,..,64 for pl0000's 5 materials; 0..272 for dogtag's 18).
    pub fn material_index(&self) -> u16 {
        self.material >> 4
    }

    /// True if the primitive belongs to the highest-detail LOD (`lod` is a level bitmask:
    /// 0x01 LOD0, 0x02 LOD1, 0xFC LOD2+, 0xFF all levels).
    pub fn in_lod0(&self) -> bool {
        self.lod & 1 != 0
    }

    /// True for the UV-less shadow/proxy shells (marker 0x1020 / 0x0000) that exactly overlap
    /// the textured body on pl0000. They have no UVs, so drawing them z-fights the real skin.
    /// Every other model in the corpus uses marker 0xFFFF; pl0000's visible parts use FDF7/E6C8.
    pub fn is_shadow_shell(&self) -> bool {
        matches!(self.marker, 0x1020 | 0x0000)
    }

    /// True for marker `0xE6C8` primitives tagged for every LOD (`lod == 0xFF`): a separate render
    /// pass, not colour geometry. Every character model has one whole-body shell (layout
    /// `14d40020`, ~40 bones: pl0000 #51, pl0100 #38; heads pl0003 #10, pl0103 #183) plus a
    /// both-hands mesh rigid on the wrists (`a8fab018`, T-pose shoulder height: pl0000 #50,
    /// pl0100 #11; already dropped by the hand-socket filter); every weapon has one small piece
    /// around the grip (wp1020 #21, wp1022 #37, …) whose material has no albedo. Drawn with their
    /// slot's texture the shells sit under the clothes: Leon's is nearly covered (a pants-textured
    /// patch at the collar), Helena's body shell pokes through her shirt as black patches and her
    /// head shell (`earLight`) blotches the face.
    /// ponytail: hidden until the pass (outline / rim light / wet?) is identified.
    pub fn is_special_pass(&self) -> bool {
        self.marker == 0xE6C8 && self.lod == 0xFF
    }
}

#[derive(Debug)]
pub enum ModError {
    BadMagic([u8; 4]),
    BadVersion(u16),
    Truncated { need: usize, have: usize },
    UnknownLayout(u32),
}

impl std::fmt::Display for ModError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModError::BadMagic(m) => write!(f, "bad magic: {m:?}"),
            ModError::BadVersion(v) => write!(f, "unsupported version: {v} (expected 211)"),
            ModError::Truncated { need, have } => {
                write!(f, "truncated: need {need} bytes, have {have}")
            }
            ModError::UnknownLayout(h) => write!(f, "unknown vertex layout hash: 0x{h:08X}"),
        }
    }
}
impl std::error::Error for ModError {}

#[derive(Debug)]
pub struct Model {
    pub header: ModHeader,
    pub primitives: Vec<ModPrimitive>,
    pub bones: Vec<ModBone>,
    /// 256-byte LMT bone-id -> skeleton-bone-index remap table (stored right after the bind
    /// matrices). `255` means "this LMT bone is not present in this skeleton". Empty if absent.
    pub bone_remap: Vec<u8>,
    /// Material identity hashes (`header.material_count` u32s at `header.groups_offset`). Each is a
    /// `.mrl` `Mat::id_hash`; the `.mrl` lists materials in a *different* order, so primitives must
    /// be bound by hash, never by position (pl0000: mod mat 0 = `6390b116` = mrl mat 1 / jacket).
    pub material_ids: Vec<u32>,
    pub file_size: usize,
}

impl ModHeader {
    fn parse(d: &[u8]) -> Result<Self, ModError> {
        if d.len() < HEADER_SIZE {
            return Err(ModError::Truncated { need: HEADER_SIZE, have: d.len() });
        }
        let magic = [d[0], d[1], d[2], d[3]];
        if magic != MOD_MAGIC {
            return Err(ModError::BadMagic(magic));
        }
        let version = u16_le(d, 0x04);
        if version != MOD_VERSION {
            return Err(ModError::BadVersion(version));
        }
        let f4 = |o: usize| [f32_le(d, o), f32_le(d, o + 4), f32_le(d, o + 8), f32_le(d, o + 12)];
        Ok(ModHeader {
            magic,
            version,
            bone_count: u16_le(d, 0x06),
            mesh_count: u16_le(d, 0x08),
            material_count: u16_le(d, 0x0A),
            vertex_count: u32_le(d, 0x0C),
            index_count: u32_le(d, 0x10),
            face_count: u32_le(d, 0x14),
            vertex_buffer_size: u32_le(d, 0x18),
            _r0: u32_le(d, 0x1C),
            bone_count2: u32_le(d, 0x20),
            bones_offset: u32_le(d, 0x24),
            bone_map_offset: u32_le(d, 0x28),
            groups_offset: u32_le(d, 0x2C),
            mesh_table_offset: u32_le(d, 0x30),
            vertex_buffer_offset: u32_le(d, 0x34),
            index_buffer_offset: u32_le(d, 0x38),
            index_buffer_end: u32_le(d, 0x3C),
            bsphere: f4(0x40),
            aabb_min: f4(0x50),
            aabb_max: f4(0x60),
            lod_lo: u32_le(d, 0x70),
            lod_hi: u32_le(d, 0x74),
            flags: u32_le(d, 0x78),
            _fill: u32_le(d, 0x7C),
        })
    }
}

impl Model {
    /// Parse header + primitive table from an in-memory `.mod` image.
    pub fn parse(d: &[u8]) -> Result<Self, ModError> {
        let header = ModHeader::parse(d)?;

        // Primitive table: exactly `mesh_count` 48-byte descriptors. The +0x00 word is a
        // group/flag value, NOT a 0xFFFF terminator (it varies per model), so the count is the
        // only reliable bound — a marker-terminated loop stops early on character models.
        let mut primitives = Vec::with_capacity(header.mesh_count as usize);
        let mut off = header.mesh_table_offset as usize;
        for _ in 0..header.mesh_count {
            if off + PRIMITIVE_SIZE > d.len() {
                return Err(ModError::Truncated { need: off + PRIMITIVE_SIZE, have: d.len() });
            }
            primitives.push(ModPrimitive {
                marker: u16_le(d, off),
                vertex_count: u16_le(d, off + 0x02),
                id: d[off + 0x04],
                material: u16_le(d, off + 0x05),
                lod: d[off + 0x07],
                _f0: d[off + 0x08..off + 0x0A].try_into().unwrap(),
                block_size: d[off + 0x0A],
                _pad: d[off + 0x0B],
                vertex_sub: u32_le(d, off + 0x0C),
                vertex_offset: u32_le(d, off + 0x10),
                vertex_layout_hash: u32_le(d, off + 0x14),
                index_start: u32_le(d, off + 0x18),
                index_count: u32_le(d, off + 0x1C),
                bone_remap_id: d[off + 0x25],
                _tail: d[off + 0x20..off + 0x30].try_into().unwrap(),
            });
            off += PRIMITIVE_SIZE;
        }
        let bones = ModBone::parse_all(d, &header);
        let bone_remap = ModBone::parse_remap(d, &header);
        let mid = header.groups_offset as usize;
        let material_ids = (0..header.material_count as usize)
            .map(|k| mid + k * 4)
            .take_while(|&o| mid != 0 && o + 4 <= d.len())
            .map(|o| u32_le(d, o))
            .collect();
        Ok(Model { header, primitives, bones, bone_remap, material_ids, file_size: d.len() })
    }

    /// The int16-SNORM position dequantization `pos = snorm * scale + bias` (uniform `scale`).
    ///
    /// RE6 quantizes positions with a single **uniform** scale (the AABB's max extent on most
    /// models), not a per-axis `aabb_max - aabb_min`. The authoritative value is baked into the
    /// skeleton: every stored `absolute` matrix is `bind⁻¹ · D` against the *normalized* vertex
    /// space, so `local_root · absolute_root` recovers `D = [scale·I | aabb_min]` exactly
    /// (probe_dequant: identical for all 54 pl0000 bones to 2e-6, scale 248.677 while the
    /// per-axis extents are 173.5 / 162.2 / 40.5). The old per-axis rescale squashed the mesh
    /// (x·0.70, y·0.65, z·0.16) away from the bones, so animated joints rotated flesh around
    /// pivots metres off — the "eldritch" stretch. Boneless models fall back to max extent.
    pub fn position_dequant(&self) -> (f32, [f32; 3]) {
        let [mnx, mny, mnz, _] = self.header.aabb_min;
        let [mxx, mxy, mxz, _] = self.header.aabb_max;
        let fallback = ((mxx - mnx).max(mxy - mny).max(mxz - mnz), [mnx, mny, mnz]);
        let Some(root) = self.bones.iter().find(|b| b.parent == 0xFF) else { return fallback };
        // Row-vector convention: D_row = absolute_row · local_row (3x4 affine, implicit 0,0,0,1).
        let (a, l) = (&root.absolute, &root.local);
        let lin = |r: usize, c: usize| (0..3).map(|k| a[r][k] * l[k][c]).sum::<f32>();
        let scale = (lin(0, 0) + lin(1, 1) + lin(2, 2)) / 3.0;
        let bias = [0, 1, 2].map(|c| lin(3, c) + l[3][c]);
        if scale.is_finite() && scale > 0.0 { (scale, bias) } else { fallback }
    }

    /// Resolve an LMT track `bone_id` to a skeleton bone array index (index into `self.bones`),
    /// or `None` if the bone isn't in this skeleton. Mirrors the MT Framework importer:
    /// `idx = bone_remap[bone_id]`, where `255` (and the root sentinel `bone_id == 255`) means
    /// "not present". Falls back to using `bone_id` directly when no remap table was parsed.
    pub fn resolve_lmt_bone(&self, bone_id: u8) -> Option<usize> {
        let idx = match self.bone_remap.get(bone_id as usize) {
            Some(&i) => i,
            None => bone_id, // no remap table: direct 1:1
        };
        (idx != 255 && (idx as usize) < self.bones.len()).then_some(idx as usize)
    }

    /// Per-primitive `vertex_count` must sum to the header total.
    pub fn vertex_count_sum(&self) -> u32 {
        self.primitives.iter().map(|p| p.vertex_count as u32).sum()
    }

    /// Highest `index_start + index_count` across primitives (== header index_count).
    pub fn max_index_end(&self) -> u32 {
        self.primitives.iter().map(|p| p.index_start + p.index_count).max().unwrap_or(0)
    }

    /// Decode every primitive into self-contained (vertices, 0-based indices) meshes.
    ///
    /// The vertex buffer concatenates each primitive's vertices at that primitive's own stride;
    /// each primitive's base is `vertex_buffer_offset + vertex_offset + stride*vertex_sub` (the
    /// reference importer's seek). Index values are primitive-local; since `(max-min) ==
    /// vertex_count-1` holds for every sampled primitive, rebasing `raw - min` yields clean
    /// 0-based indices into the primitive's own vertices.
    ///
    /// Errors with `UnknownLayout` if any primitive uses an unmapped hash. (All layout hashes in
    /// the current corpus are mapped.)
    pub fn decode(&self, d: &[u8]) -> Result<Vec<DecodedPrimitive>, ModError> {
        let ibo = self.header.index_buffer_offset as usize;
        let vbo = self.header.vertex_buffer_offset as usize;
        // Compressed-position formats store int16 SNORM positions dequantized by ONE uniform
        // scale + the AABB-min origin (see `position_dequant`). f32 formats ignore scale/bias.
        let (s, bias) = self.position_dequant();
        let scale = [s; 3];
        let mut out = Vec::with_capacity(self.primitives.len());
        for p in &self.primitives {
            // Stride is the primitive's `block_size` (+0x0A), the reference importer's
            // authoritative value; the hash only supplies the attribute offsets.
            let layout = VertexLayout::for_hash(p.vertex_layout_hash)
                .ok_or(ModError::UnknownLayout(p.vertex_layout_hash))?;
            let stride = p.block_size as usize;
            // Explicit base (matches the reference importer): vbo + vertexOffset + stride*vertexSub.
            // Equals the running cursor for contiguous buffers but is robust to shared/padded ones.
            let base = vbo + p.vertex_offset as usize + stride * p.vertex_sub as usize;
            let mut vertices = Vec::with_capacity(p.vertex_count as usize);
            for i in 0..p.vertex_count as usize {
                let v = base + i * stride;
                if v + stride > d.len() {
                    return Err(ModError::Truncated { need: v + stride, have: d.len() });
                }
                vertices.push(layout.read_vertex(d, v, scale, bias));
            }

            let raw: Vec<u16> = (0..p.index_count as usize)
                .map(|k| u16_le(d, ibo + (p.index_start as usize + k) * 2))
                .collect();
            let min = raw.iter().copied().min().unwrap_or(0);
            let indices = raw.iter().map(|&x| (x - min) as u32).collect();

            out.push(DecodedPrimitive { material: p.material_index(), vertices, indices });
        }
        Ok(out)
    }
}

/// One decoded sub-mesh: its own vertices and 0-based triangle-list indices.
#[derive(Debug, Clone)]
pub struct DecodedPrimitive {
    /// Material slot (`ModPrimitive::material_index`), index into `Model::material_ids`.
    pub material: u16,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl DecodedPrimitive {
    /// True if every vertex is coplanar on some axis (degenerate bbox, extent < `eps`).
    /// RE6 dog-tag text/decal surfaces are zero-thickness quads laid *on* the solid body; they
    /// carry a runtime `rRenderTargetTexture` (stamped text generated at runtime), so a static
    /// viewer that paints them with the opaque diffuse gets a stretched plane that also z-fights
    /// the body face it sits on. Callers skip these rather than mis-rendering them.
    pub fn is_planar(&self, eps: f32) -> bool {
        if self.vertices.is_empty() {
            return false;
        }
        for axis in 0..3 {
            let mut lo = f32::INFINITY;
            let mut hi = f32::NEG_INFINITY;
            for v in &self.vertices {
                lo = lo.min(v.position[axis]);
                hi = hi.max(v.position[axis]);
            }
            if hi - lo < eps {
                return true;
            }
        }
        false
    }
}

/// Clean, engine-agnostic decoded vertex (position/normal/UV + skin).
///
/// `joints`/`weights` are the 4-influence GPU-skinning channel. Unskinned formats leave
/// `joints = [0;4]` and `weights = [1,0,0,0]` (bound rigidly to joint 0). Joint indices are
/// 0-based into the model's bone array (RE6's per-vertex indices are already small direct
/// bone references, max 49 < 54 bones on Leon — not remap-table slots).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Lightmap UV (`half2`), only on lightmapped scenery layouts.
    pub uv2: Option<[f32; 2]>,
    pub joints: [u16; 4],
    pub weights: [f32; 4],
}

/// Attribute layout within one vertex for a given `vertex_layout_hash`. RE6 has TWO position
/// encodings (decode **by hash**, not stride): `f32×3` at offset 0 (effect/dogtag formats), or
/// int16 SNORM×3 rescaled by the model AABB (character formats, `pos_snorm == true`). Normal is
/// `ubyte4` (xyz renormalized); uv is `half2` when present (`uv_off == None` for position-only
/// character formats). See `MODEL_FORMAT.md` §4.
#[derive(Debug, Clone, Copy)]
pub struct VertexLayout {
    pub stride: usize,
    pub pos_snorm: bool,
    pub normal_off: Option<usize>,
    pub uv_off: Option<usize>,
    pub uv2_off: Option<usize>,
    pub skin: Skin,
}

/// Per-vertex blend-weight/index encoding (offsets within the vertex record). Decodes match the
/// RE6-PC Code-X importer's FVF contract. `half` fields use [`half_to_f32`]; weights that store
/// only the leading lanes derive the final lane as `1 - sum(rest)`. See `MODEL_FORMAT.md` §9.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Skin {
    /// No skinning channel (effect meshes, rigid parts).
    None,
    /// 1 influence: bone = `u8@6`, weight 1.0. (`single_6`)
    Single6,
    /// 2 influences: `w1 = i16@6 / 32767`; bones = `half@20`,`half@22` rounded to int; weights
    /// `[w1, 1-w1]`. (`two_c31`)
    TwoC31,
    /// 4 influences: `w1 = i16@6 / 32767`; bones = `u8x4@16`; `w2 = half@24`, `w3 = half@26`,
    /// `w4 = 1-(w1+w2+w3)`; then normalized to sum 1. (`legacy4`)
    Legacy4,
}

impl VertexLayout {
    pub fn for_hash(hash: u32) -> Option<Self> {
        // (stride, pos_snorm, normal_off, uv_off, skin).
        let (stride, pos_snorm, normal_off, uv_off, skin) = match hash {
            // f32 position formats (effect / dogtag). No skinning channel.
            0xA7D7D036 => (20, false, Some(12), Some(16), Skin::None),
            0xD8297028 => (24, false, Some(12), Some(20), Skin::None),
            0x207D6037 => (24, false, Some(12), Some(16), Skin::None), // dogtag decal/text plane
            0x5E7F202C => (28, false, Some(12), Some(20), Skin::None),
            0xA14E003C => (28, false, Some(12), Some(16), Skin::None),
            0x49B4F029 => (28, false, Some(12), Some(20), Skin::None), // dogtag decal/text plane
            0x926FD02E => (32, false, Some(12), Some(20), Skin::None),
            // Static scenery formats (stage `.mod`, bones=0, world-space f32 positions). Code-X FVF.
            0xD1A47038 | 0xC66FA03A => (24, false, Some(12), Some(16), Skin::None),
            0xB86DE02A | 0x747D1031 | 0x9399C033 | 0x12553032 => (32, false, Some(12), Some(20), Skin::None),
            0x63B6C02F => (36, false, Some(12), Some(20), Skin::None), // uv@20(=@24), lightmap uv@28
            // int16 SNORM position formats (character/prop meshes, rescaled by AABB). Offsets and
            // standard skin kinds from Code-X; the prop-only hashes are locally observed.
            0xDB7DA014 => (16, true, Some(8), Some(12), Skin::None),
            0xCBF6C01A => (24, true, Some(8), Some(16), Skin::None), // prop tangent/color field not yet resolved
            0xB0983013 => (12, true, Some(8), None, Skin::Single6), // no uv (normal occupies Code-X's uv@8)
            0x0CB68015 => (20, true, Some(8), Some(16), Skin::Single6),
            0xA8FAB018 => (20, true, Some(8), Some(16), Skin::Single6),
            0xD877801B => (32, true, Some(8), Some(16), Skin::Single6), // uv2@24 ignored
            0xC31F201C => (24, true, Some(8), Some(16), Skin::TwoC31),
            0x14D40020 => (28, true, Some(8), Some(20), Skin::Legacy4),
            0xA013501E => (28, true, Some(8), Some(20), Skin::None), // prop field not yet resolved
            0x64593023 => (40, true, Some(8), Some(20), Skin::Legacy4), // uv2@32 ignored
            _ => return None,
        };
        // Lightmap UV: `Rm_<model>_00_LM` is sampled with this channel (s1200 `a00`/`a00GL`).
        let uv2_off = (hash == 0x63B6C02F).then_some(28);
        Some(VertexLayout { stride, pos_snorm, normal_off, uv_off, uv2_off, skin })
    }

    fn read_vertex(&self, d: &[u8], v: usize, scale: [f32; 3], bias: [f32; 3]) -> Vertex {
        let position = if self.pos_snorm {
            let s = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]) as f32 / 32767.0;
            [
                s(v) * scale[0] + bias[0],
                s(v + 2) * scale[1] + bias[1],
                s(v + 4) * scale[2] + bias[2],
            ]
        } else {
            [f32_le(d, v), f32_le(d, v + 4), f32_le(d, v + 8)]
        };
        let normal = match self.normal_off {
            Some(off) => {
                let n = v + off;
                let mut nrm = [
                    d[n] as f32 / 255.0 * 2.0 - 1.0,
                    d[n + 1] as f32 / 255.0 * 2.0 - 1.0,
                    d[n + 2] as f32 / 255.0 * 2.0 - 1.0,
                ];
                let len = (nrm[0] * nrm[0] + nrm[1] * nrm[1] + nrm[2] * nrm[2]).sqrt();
                if len > 1e-6 {
                    nrm = [nrm[0] / len, nrm[1] / len, nrm[2] / len];
                }
                nrm
            }
            None => [0.0, 1.0, 0.0],
        };
        let uv = match self.uv_off {
            Some(off) => {
                let u = v + off;
                [half_to_f32(u16_le(d, u)), half_to_f32(u16_le(d, u + 2))]
            }
            None => [0.0, 0.0],
        };
        let uv2 = self
            .uv2_off
            .map(|off| [half_to_f32(u16_le(d, v + off)), half_to_f32(u16_le(d, v + off + 2))]);
        let (joints, weights) = self.read_skin(d, v);
        Vertex { position, normal, uv, uv2, joints, weights }
    }

    /// Decode the blend indices/weights for this layout's [`Skin`] kind. Indices are 0-based bone
    /// references; weights are normalized to sum 1. Unskinned formats bind rigidly to joint 0.
    fn read_skin(&self, d: &[u8], v: usize) -> ([u16; 4], [f32; 4]) {
        let u8_at = |o: usize| d[v + o] as u16;
        let i16n = |o: usize| i16::from_le_bytes([d[v + o], d[v + o + 1]]) as f32 / 32767.0;
        let half_i = |o: usize| half_to_f32(u16_le(d, v + o)).round() as u16;
        match self.skin {
            Skin::None => ([0; 4], [1.0, 0.0, 0.0, 0.0]),
            Skin::Single6 => ([u8_at(6), 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
            Skin::TwoC31 => {
                let w1 = i16n(6);
                ([half_i(20), half_i(22), 0, 0], [w1, 1.0 - w1, 0.0, 0.0])
            }
            Skin::Legacy4 => {
                let w1 = i16n(6);
                let w2 = half_to_f32(u16_le(d, v + 24));
                let w3 = half_to_f32(u16_le(d, v + 26));
                let w4 = 1.0 - (w1 + w2 + w3);
                let joints = [u8_at(16), u8_at(17), u8_at(18), u8_at(19)];
                let mut w = [w1, w2, w3, w4];
                let sum: f32 = w.iter().sum();
                if sum > 1e-6 {
                    for x in &mut w {
                        *x /= sum;
                    }
                }
                (joints, w)
            }
        }
    }
}

/// One skeleton bone (MT Framework `MODBoneInfo` + bind matrices, ver211 LE). RE6 characters store
/// a flat bone array at `ptr_bone` (header 0x24): `bone_count` x 24-byte info records, then
/// `bone_count` x 64-byte LOCAL (parent-relative) matrices, then `bone_count` x 64-byte ABSOLUTE
/// (model-space bind) matrices, then a 256-byte bone-map/remap table. Each matrix is a full
/// row-major 4x4 of f32 (16 floats); the 4th element of every row is the homogeneous column and is
/// always (0,0,0,1), so we keep only the vec3 part of each row (`[[f32;3];4]`) and re-append
/// (0,0,0,1) when reconstructing a `Mat4`. The absolute matrix is the bind-pose transform; its
/// inverse is the inverse-bind needed for GPU skinning. Verified on pl0000 (54 bones) + sm1710.
#[derive(Debug, Clone, Copy)]
pub struct ModBone {
    pub id: u8,
    pub parent: u8,  // 0xFF == root
    /// Raw info byte 2. Historically named `child`; it is actually the symmetry/counterpart
    /// joint *index* (see [`ModBone::counterpart`]). Kept as the unvalidated on-disk byte.
    pub child: u8,
    /// Mirror counterpart joint *array index* (info byte 2), or `0xFF` for none / out of range.
    /// The native loader `FUN_00fb9f50` copies this byte to runtime joint record `+0x94`
    /// (joint table at model `+0x394`, stride `0xA0`; `+0x93` = id, `+0x91` = parent). Mirrored
    /// consumers (`FUN_00cb5da0`, `FUN_00cfacb0`, `FUN_010e3270`) read
    /// `table[joint[+0x94]]`. Centre joints point at themselves; L/R joints at their pair
    /// (pl0000: 5<->14, 23<->25, 42<->47, 52<->53).
    pub counterpart: u8,
    /// Local (parent-relative) bind transform, row-major 3x4 (12 floats).
    pub local: [[f32; 3]; 4],
    /// Absolute (model-space) bind transform, row-major 3x4 (12 floats).
    pub absolute: [[f32; 3]; 4],
}

impl ModBone {
    fn parse_all(d: &[u8], h: &ModHeader) -> Vec<ModBone> {
        let n = h.bone_count as usize;
        let info_at = h.bones_offset as usize;
        let local_at = info_at + n * BONE_INFO_SIZE;
        let abs_at = local_at + n * BONE_MATRIX_SIZE;
        let end = abs_at + n * BONE_MATRIX_SIZE;
        if n == 0 || end > d.len() {
            return Vec::new();
        }
        // Row-major 3x4: 4 rows, each (vec3 f32 + 4 pad bytes) = 16 bytes.
        let mat = |base: usize| {
            let mut m = [[0.0f32; 3]; 4];
            for (r, row) in m.iter_mut().enumerate() {
                let o = base + r * 16;
                *row = [f32_le(d, o), f32_le(d, o + 4), f32_le(d, o + 8)];
            }
            m
        };
        (0..n)
            .map(|i| ModBone {
                id: d[info_at + i * BONE_INFO_SIZE],
                parent: d[info_at + i * BONE_INFO_SIZE + 1],
                child: d[info_at + i * BONE_INFO_SIZE + 2],
                counterpart: match d[info_at + i * BONE_INFO_SIZE + 2] {
                    c if (c as usize) < n => c,
                    _ => 0xFF,
                },
                local: mat(local_at + i * BONE_MATRIX_SIZE),
                absolute: mat(abs_at + i * BONE_MATRIX_SIZE),
            })
            .collect()
    }

    /// The 256-byte bone remap table sits immediately after the absolute bind matrices
    /// (`bones_offset + n*24 + n*128`). The header's `bone_map_offset` (0x28) points instead at
    /// the per-primitive remap *groups*, not this table. Trailing entries are `0xCD`/`255`
    /// padding. Returns empty if the model is boneless or the table is truncated.
    fn parse_remap(d: &[u8], h: &ModHeader) -> Vec<u8> {
        let n = h.bone_count as usize;
        if n == 0 {
            return Vec::new();
        }
        let at = h.bones_offset as usize + n * BONE_INFO_SIZE + n * BONE_MATRIX_SIZE * 2;
        d.get(at..at + 256).map(<[u8]>::to_vec).unwrap_or_default()
    }
}

/// IEEE-754 binary16

/// IEEE-754 binary16 → f32 (RE6 UVs are stored as half2; std has no `f16`).
pub fn half_to_f32(h: u16) -> f32 {
    let sign = (h >> 15) & 1;
    let exp = (h >> 10) & 0x1f;
    let mant = h & 0x3ff;
    let f = match exp {
        0 => mant as f32 / 1024.0 * 2f32.powi(-14), // subnormal (0 when mant==0)
        0x1f => {
            if mant == 0 { f32::INFINITY } else { f32::NAN }
        }
        _ => (1.0 + mant as f32 / 1024.0) * 2f32.powi(exp as i32 - 15),
    };
    if sign == 1 { -f } else { f }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(path: &str) -> Vec<u8> {
        std::fs::read(path).unwrap_or_else(|e| panic!("read {path}: {e}"))
    }

    const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");

    #[test]
    fn pl0000_counterpart_is_symmetric_joint_index() {
        let path = format!("{BASE}/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.mod");
        if !std::path::Path::new(&path).exists() {
            return;
        }
        let m = Model::parse(&sample(&path)).expect("parse pl0000");
        let b = &m.bones;
        assert_eq!(b.len(), 54);
        for (i, bone) in b.iter().enumerate() {
            let c = bone.counterpart as usize;
            assert!(c < b.len(), "joint {i} counterpart out of range");
            assert_eq!(b[c].counterpart as usize, i, "counterpart is an involution");
        }
        for (l, r) in [(0, 0), (5, 14), (23, 25), (42, 47), (52, 53)] {
            assert_eq!(b[l].counterpart, r as u8);
        }
    }

    #[test]
    fn spray_vertex_layout_is_known() {
        assert_eq!(VertexLayout::for_hash(0xD877801B).map(|l| (l.stride, l.pos_snorm, l.normal_off, l.uv_off, l.skin)),
            Some((32, true, Some(8), Some(16), Skin::Single6)));
    }

    #[test]
    fn urban_chaos_sm1127_vertex_layouts_match_header_bounds() {
        let path = format!("{BASE}/uSm1127/data/chara/sm/sm1127/model/sm1127.mod");
        if !std::path::Path::new(&path).exists() {
            return;
        }
        let data = sample(&path);
        let model = Model::parse(&data).expect("parse sm1127");
        let decoded = model.decode(&data).expect("decode sm1127 layouts");
        for primitive in decoded {
            for vertex in primitive.vertices {
                for axis in 0..3 {
                    let p = vertex.position[axis];
                    assert!(p.is_finite(), "non-finite position {p}");
                    assert!(p >= model.header.aabb_min[axis] - 0.05);
                    assert!(p <= model.header.aabb_max[axis] + 0.05);
                }
            }
        }
    }

    #[test]
    fn parse_md0000_closure_invariants() {
        let d = sample(&format!("{BASE}/coreEff/effect/mod/0000/md0000.mod"));
        let m = Model::parse(&d).expect("parse md0000");
        let h = &m.header;

        assert_eq!(&h.magic, b"MOD\0");
        assert_eq!(h.version, 211);

        // Closure invariants from MODEL_FORMAT.md:
        assert_eq!(
            h.vertex_buffer_offset + h.vertex_buffer_size,
            h.index_buffer_offset,
            "vertexOffset + vertexBufferSize == indexOffset"
        );
        assert_eq!(
            h.index_buffer_offset as usize + h.index_count as usize * 2,
            m.file_size - 4,
            "indexOffset + indexCount*2 == EOF - 4"
        );
        assert_eq!(h.index_count, 3 * h.face_count, "indexCount == 3 * faceCount");

        // Primitive-table closure:
        assert_eq!(m.vertex_count_sum(), h.vertex_count, "sum(prim.vertex_count) == vertexCount");
        assert_eq!(m.max_index_end(), h.index_count, "max(indexStart+indexCount) == indexCount");
        assert_eq!(m.primitives.len(), 3, "md0000 has 3 primitives");
    }

    #[test]
    fn closure_invariants_across_samples() {
        // Models with varying bone/primitive/layout counts (see MODEL_FORMAT.md §3).
        for rel in [
            "coreEff/effect/mod/0000/md0000.mod",
            "md0009.mod",
            "md0026_00.mod",
            "md001e_00.mod",
            "md001f_02.mod",
            "Core/data/id/cockpit/dogtag.mod",
        ] {
            // Locate the file (some live in subdirs).
            let direct = format!("{BASE}/{rel}");
            let path = if std::path::Path::new(&direct).exists() {
                direct
            } else {
                let name = rel.rsplit('/').next().unwrap();
                walk_find(BASE, name).unwrap_or_else(|| panic!("not found: {name}"))
            };
            let d = sample(&path);
            let m = Model::parse(&d).unwrap_or_else(|e| panic!("parse {path}: {e}"));
            let h = &m.header;
            assert_eq!(h.vertex_buffer_offset + h.vertex_buffer_size, h.index_buffer_offset, "{path}");
            // index_buffer_end is the last section offset and equals EOF-4 in every sample.
            assert_eq!(h.index_buffer_end as usize, m.file_size - 4, "{path} end==EOF-4");
            // Indices fit inside [indexOffset, index_buffer_end), 4-byte aligned (0..=3 pad bytes).
            let idx_bytes_end = h.index_buffer_offset as usize + h.index_count as usize * 2;
            let pad = h.index_buffer_end as usize - idx_bytes_end;
            assert!(pad <= 3, "{path}: index pad {pad} > 3");
            assert_eq!(h.index_count, 3 * h.face_count, "{path}");
            assert_eq!(m.vertex_count_sum(), h.vertex_count, "{path}");
            assert_eq!(m.max_index_end(), h.index_count, "{path}");
        }
    }

    #[test]
    fn decode_md0009_vertices_and_indices() {
        let path = walk_find(BASE, "md0009.mod").expect("find md0009");
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse md0009");
        let prims = m.decode(&d).expect("decode md0009");
        assert!(!prims.is_empty());
        for p in &prims {
            // Rebased indices must address this primitive's own vertex array.
            let n = p.vertices.len() as u32;
            assert!(p.indices.iter().all(|&i| i < n), "index out of range in {path}");
            assert_eq!(p.indices.iter().copied().max().unwrap(), n - 1, "max index == vc-1");
            // Packed normals decode to (near) unit length.
            for v in &p.vertices {
                let len = (v.normal[0].powi(2) + v.normal[1].powi(2) + v.normal[2].powi(2)).sqrt();
                assert!((0.9..=1.01).contains(&len), "non-unit normal {len} in {path}");
                assert!(v.uv.iter().all(|c| c.is_finite()), "non-finite uv in {path}");
            }
        }
    }

    #[test]
    fn decode_dogtag_full() {
        // dogtag.mod exercises both micro-primitive layout hashes (0x207D6037, 0x49B4F029),
        // solved via the vertex-buffer-size closure (9*24 + 4*28 == 328 remaining bytes).
        let path = walk_find(BASE, "dogtag.mod").expect("find dogtag");
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse dogtag");
        let prims = m.decode(&d).expect("dogtag now decodes fully");
        assert_eq!(prims.len(), m.primitives.len());
        let [amnx, amny, amnz, _] = m.header.aabb_min;
        let [amxx, amxy, amxz, _] = m.header.aabb_max;
        for p in &prims {
            let n = p.vertices.len() as u32;
            assert!(p.indices.iter().all(|&i| i < n), "index out of range in {path}");
            for v in &p.vertices {
                let [x, y, z] = v.position;
                assert!(x >= amnx - 0.5 && x <= amxx + 0.5, "x {x} outside AABB in {path}");
                assert!(y >= amny - 0.5 && y <= amxy + 0.5, "y {y} outside AABB in {path}");
                assert!(z >= amnz - 0.5 && z <= amxz + 0.5, "z {z} outside AABB in {path}");
                assert!(v.uv.iter().all(|c| c.is_finite()), "non-finite uv in {path}");
            }
        }
    }

    fn walk_find(dir: &str, name: &str) -> Option<String> {
        for e in std::fs::read_dir(dir).ok()? {
            let p = e.ok()?.path();
            if p.is_dir() {
                if let Some(f) = walk_find(p.to_str()?, name) {
                    return Some(f);
                }
            } else if p.file_name()?.to_str()? == name {
                return Some(p.to_str()?.to_string());
            }
        }
        None
    }

    #[test]
    fn decode_sm1710_character_model() {
        // Character mesh: mesh_count-driven primitive table (marker is NOT 0xFFFF here) and the
        // two int16-SNORM compressed-position layouts (0xA8FAB018 stride 20, 0xB0983013 stride 12).
        let Some(path) = walk_find(BASE, "sm1710.mod") else { return };
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse sm1710");
        assert_eq!(m.header.mesh_count as usize, m.primitives.len(), "all primitives parsed");
        assert_eq!(m.primitives.len(), 30, "sm1710 has 30 primitives");
        assert_eq!(m.vertex_count_sum(), m.header.vertex_count, "vertex-count closure");
        assert_eq!(m.max_index_end(), m.header.index_count, "index closure");
        let prims = m.decode(&d).expect("decode sm1710");
        let [amnx, amny, amnz, _] = m.header.aabb_min;
        let [amxx, amxy, amxz, _] = m.header.aabb_max;
        for p in &prims {
            let n = p.vertices.len() as u32;
            assert!(p.indices.iter().all(|&i| i < n), "index out of range in {path}");
            assert_eq!(p.indices.iter().copied().max().unwrap(), n - 1, "max index == vc-1");
            for v in &p.vertices {
                let [x, y, z] = v.position;
                assert!(x >= amnx - 0.5 && x <= amxx + 0.5, "x {x} outside AABB");
                assert!(y >= amny - 0.5 && y <= amxy + 0.5, "y {y} outside AABB");
                assert!(z >= amnz - 0.5 && z <= amxz + 0.5, "z {z} outside AABB");
                let len = (v.normal[0].powi(2) + v.normal[1].powi(2) + v.normal[2].powi(2)).sqrt();
                assert!((0.9..=1.01).contains(&len), "non-unit normal {len}");
                assert!(v.uv.iter().all(|c| c.is_finite()), "non-finite uv");
            }
        }
    }

    #[test]
    fn parse_sm1710_skeleton() {
        let Some(path) = walk_find(BASE, "sm1710.mod") else { return };
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse sm1710");
        // sm1710 is effectively rigid: 1 bone, no skinning channel in its vertex formats.
        assert_eq!(m.header.bone_count, 1, "sm1710 bone_count");
        assert_eq!(m.bones.len(), m.header.bone_count as usize, "all bones parsed");
        for b in &m.bones {
            for row in b.absolute.iter().chain(b.local.iter()) {
                assert!(row.iter().all(|c| c.is_finite()), "non-finite bind matrix");
            }
        }
    }

    #[test]
    fn decode_leon_skinned_model() {
        // Skinned player model: exercises all three character skin decoders (Single6, TwoC31,
        // Legacy4) and the full seven int16-SNORM layouts. Verifies joints are in-range and
        // weights are a valid partition of unity.
        let Some(path) = walk_find(BASE, "pl0000.mod") else { return };
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse pl0000");
        assert_eq!(m.header.mesh_count as usize, m.primitives.len(), "all primitives parsed");
        assert_eq!(m.vertex_count_sum(), m.header.vertex_count, "vertex-count closure");
        assert_eq!(m.max_index_end(), m.header.index_count, "index closure");
        let bones = m.header.bone_count;
        assert!(bones > 1, "Leon is skinned (multi-bone), got {bones}");

        let prims = m.decode(&d).expect("decode pl0000");
        let mut any_multi_weight = false;
        for p in &prims {
            for v in &p.vertices {
                for &j in &v.joints {
                    assert!(j < bones, "joint {j} >= bone_count {bones}");
                }
                assert!(v.weights.iter().all(|w| w.is_finite()), "non-finite weight");
                let sum: f32 = v.weights.iter().sum();
                assert!((0.99..=1.01).contains(&sum), "weights sum {sum} != 1");
                if v.weights[1] > 1e-4 {
                    any_multi_weight = true;
                }
            }
        }
        assert!(any_multi_weight, "expected some multi-influence vertices on a skinned model");
    }

    #[test]
    fn resolve_lmt_bone_remap() {
        let Some(path) = walk_find(BASE, "pl0000.mod") else { return };
        let d = sample(&path);
        let m = Model::parse(&d).expect("parse pl0000");
        // The remap table follows the bind matrices; 54 valid entries then 0xCD padding.
        assert_eq!(m.bone_remap.len(), 256, "256-byte remap table parsed");
        // Known entries probed from the table: id->array-index.
        assert_eq!(m.resolve_lmt_bone(0), Some(0));
        assert_eq!(m.resolve_lmt_bone(15), Some(41));
        assert_eq!(m.resolve_lmt_bone(16), Some(42));
        // Root sentinel (255) resolves to nothing.
        assert_eq!(m.resolve_lmt_bone(255), None);
        // Every resolved index must be a valid bone array slot.
        for id in 0u8..=254 {
            if let Some(i) = m.resolve_lmt_bone(id) {
                assert!(i < m.bones.len(), "resolved idx {i} out of range for id {id}");
            }
        }
    }
}

#[cfg(test)]
mod uv2_tests {
    use super::*;
    #[test]
    fn s1200_shell_lightmap_uv_in_unit_square() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/s1200Scr/data/stage/s1200/scr/scr00/s1200_a00.mod");
        let Ok(d) = std::fs::read(p) else { return };
        let m = Model::parse(&d).unwrap();
        let prims = m.decode(&d).unwrap();
        let uv2: Vec<[f32; 2]> = prims.iter().flat_map(|p| p.vertices.iter().filter_map(|v| v.uv2)).collect();
        assert!(!uv2.is_empty());
        let (lo, hi) = uv2.iter().fold((f32::MAX, f32::MIN), |(lo, hi), u| (lo.min(u[0]).min(u[1]), hi.max(u[0]).max(u[1])));
        assert!(lo >= -0.01 && hi <= 1.01, "uv2 range {lo}..{hi}");
        // Decoded normals must agree with the triangle winding/face normal on most faces.
        let (mut agree, mut total) = (0, 0);
        for p in &prims {
            for t in p.indices.chunks(3) {
                let v = |k: usize| p.vertices[t[k] as usize];
                let (a, b, c) = (v(0).position, v(1).position, v(2).position);
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let n = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if l < 1e-3 { continue }
                let vn = v(0).normal;
                let d = (n[0] * vn[0] + n[1] * vn[1] + n[2] * vn[2]) / l;
                total += 1;
                if d.abs() > 0.7 { agree += 1 }
            }
        }
        assert!(agree * 10 > total * 9, "normal agreement {agree}/{total}");
    }
}
