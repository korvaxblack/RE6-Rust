//! MT Framework `.tex` texture reader (RE6 PC / DX9).
//!
//! Layout (little-endian), validated across the 64 non-font sample textures:
//! ```text
//! 0x00  magic 'TEX\0'
//! 0x04  u32  a      : low 16 = version (0x9a); high 16 = layout flags (0x2000 normal)
//! 0x08  u32  b      : mipCount = b & 0x3F ; width = (b>>6)&0x1FFF ; height = (b>>19)&0x1FFF
//! 0x0C  u32  c      : format = (c>>8) & 0xFF   (see `TexFormat`)
//! 0x10  u32[mip]    : absolute byte offset of each mip level
//! ```
//! Layout `0x6000` (cube maps, `_CM`): `0x10` 27 × f32 (SH9 RGB irradiance of the cube, unused),
//! `0x7C` u32[6 × mip] face-major offsets (+X,−X,+Y,−Y,+Z,−Z, each face's full chain), pixels.
//! Pixel data is DX9 block-compressed (BC1/BC3/BC5) or raw RGBA8. We do **not** decode
//! blocks on the CPU — wgpu decodes BCn natively on the GPU (see `bevy_bridge`).
//!
//! RE6 PC lives in `nativePC/sa/DX9/`, so BC7 is impossible; every 16-byte-block format is
//! DXT3/DXT5. Format→role (by filename suffix) observed in the corpus:
//! `_BM/_CM` diffuse, `_NM` normal (DXT5nm = BC3, X in alpha, Y in green), `_MM/_AM` mask, `_PM` param, `_GM`, `_LIN` raw.

use crate::u32_le;

/// Surface pixel format, decoded from the `.tex` format byte `(c>>8)&0xFF`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexFormat {
    /// BC1 / DXT1, 8 bytes/block. sRGB diffuse when `srgb`, else linear mask.
    Bc1 { srgb: bool },
    /// BC3 / DXT5, 16 bytes/block. sRGB diffuse+alpha when `srgb`, else linear.
    Bc3 { srgb: bool },
    /// DXT5nm: a BC3 block whose alpha half carries normal X and whose BC1 colour half carries
    /// normal Y in green (red/blue endpoints are always 31 = 1.0). Tangent-space `_NM` maps.
    /// Earlier code read this as BC5 (two BC4 channels) — the colour half then decodes to noise,
    /// which was the jacket/scenery speckle. Proven on pl0000 jacket + s0101 `_NM`: every colour
    /// endpoint has R=B=31 and X(alpha)/Y(green) yields x²+y²≤1 for 100% of texels.
    Dxt5Nm,
    /// Uncompressed RGBA8 (the `_LIN` lookup textures), 4 bytes/texel.
    Rgba8,
    /// D3DFMT_A16B16G16R16F, 8 bytes/texel (HDR cube maps, s1200 `_CM_*`).
    Rgba16F,
}

impl TexFormat {
    /// Map the `.tex` format byte to a surface format. `None` for unmapped codes.
    pub fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0x02 => TexFormat::Rgba16F,             // CM HDR cube (s1200 `_CM_dresden_night-01`)
            0x14 => TexFormat::Bc1 { srgb: true },  // BM/CM diffuse
            0x18 => TexFormat::Bc3 { srgb: true },  // BM diffuse+alpha
            0x19 => TexFormat::Bc1 { srgb: false }, // MM/AM mask
            0x1f => TexFormat::Dxt5Nm,              // NM normal (DXT5nm)
            0x23 => TexFormat::Bc3 { srgb: false }, // LM lightmap (RGB baked light, A≈1)
            0x25 => TexFormat::Bc3 { srgb: false }, // PM param
            0x27 => TexFormat::Rgba8,               // LIN raw
            0x2f => TexFormat::Bc3 { srgb: false }, // GM
            _ => return None,
        })
    }

    /// `(block_dim, bytes_per_block)` for the compressed formats; `(1, 4)` for raw RGBA8.
    /// Lets one formula size any mip level: `blocks = ceil(w/bd)*ceil(h/bd)`, `bytes = blocks*bb`.
    pub fn block(self) -> (u32, u32) {
        match self {
            TexFormat::Bc1 { .. } => (4, 8),
            TexFormat::Bc3 { .. } | TexFormat::Dxt5Nm => (4, 16),
            TexFormat::Rgba8 => (1, 4),
            TexFormat::Rgba16F => (1, 8),
        }
    }
}

/// Byte size of one mip level at `(w, h)` for `fmt`.
fn level_bytes(w: u32, h: u32, fmt: TexFormat) -> usize {
    let (bd, bb) = fmt.block();
    (w.div_ceil(bd) * h.div_ceil(bd) * bb) as usize
}

/// Number of mip levels a full chain from `(w, h)` down to 1x1 contains (`1 + floor(log2(max)))`).
pub fn mip_level_count(w: u32, h: u32) -> u32 {
    let (mut w, mut h, mut n) = (w.max(1), h.max(1), 1u32);
    while w > 1 || h > 1 {
        w = (w / 2).max(1);
        h = (h / 2).max(1);
        n += 1;
    }
    n
}

#[derive(Debug)]
pub enum TexError {
    BadMagic,
    Truncated { need: usize, have: usize },
    UnknownFormat(u8),
    /// Variant layout without a usable offset table (e.g. the cubemap `tx0013_CM.tex`).
    UnsupportedLayout(u32),
}

impl std::fmt::Display for TexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TexError::BadMagic => write!(f, "not a TEX file (bad magic)"),
            TexError::Truncated { need, have } => write!(f, "truncated: need {need}, have {have}"),
            TexError::UnknownFormat(c) => write!(f, "unknown texture format byte: 0x{c:02X}"),
            TexError::UnsupportedLayout(a) => write!(f, "unsupported tex layout flags: 0x{a:08X}"),
        }
    }
}

impl std::error::Error for TexError {}

/// A parsed `.tex`: dimensions, format, and the raw (still block-compressed) pixel bytes.
#[derive(Debug, Clone)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub mip_count: u32,
    /// 1, or 6 for a cube map (layout `0x6000`); `mips` then holds the six chains back to back.
    pub faces: u32,
    pub format: TexFormat,
    /// Raw pixel bytes of mip level 0, exactly as stored (BCn blocks or RGBA8).
    pub mip0: Vec<u8>,
    /// The full stored mip chain (levels 0..mip_count-1, contiguous as on disk). Diffuse/mask
    /// uploads use this directly so the GPU has real downscaled levels to sample under minification
    /// — no CPU re-encode needed since MT Framework already authored the chain into the file.
    pub mips: Vec<u8>,
}

impl Texture {
    pub fn parse(d: &[u8]) -> Result<Self, TexError> {
        if d.len() < 0x14 {
            return Err(TexError::Truncated { need: 0x14, have: d.len() });
        }
        if &d[0..4] != b"TEX\0" {
            return Err(TexError::BadMagic);
        }
        let a = u32_le(d, 0x04);
        // 0x2000: 2D, offset table at 0x10. 0x6000: cube, SH prelude then a 6×mip table at 0x7C.
        let (faces, table) = match a >> 16 {
            0x2000 => (1, 0x10),
            0x6000 => (6, 0x7C),
            _ => return Err(TexError::UnsupportedLayout(a)),
        };
        if d.len() < table + 8 {
            return Err(TexError::Truncated { need: table + 8, have: d.len() });
        }
        let b = u32_le(d, 0x08);
        let c = u32_le(d, 0x0C);
        let mip_count = b & 0x3F;
        let width = (b >> 6) & 0x1FFF;
        let height = (b >> 19) & 0x1FFF;
        let code = ((c >> 8) & 0xFF) as u8;
        let format = TexFormat::from_code(code).ok_or(TexError::UnknownFormat(code))?;

        // Mip-0 spans [offset[0], offset[1]) (or EOF for a single-mip texture). The whole chain
        // (every stored level) runs contiguously from offset[0] to EOF.
        let off0 = u32_le(d, table) as usize;
        let off1 = if mip_count > 1 || faces > 1 { u32_le(d, table + 4) as usize } else { d.len() };
        if off1 > d.len() || off0 > off1 {
            return Err(TexError::Truncated { need: off1, have: d.len() });
        }
        Ok(Texture {
            width,
            height,
            mip_count,
            faces,
            format,
            mip0: d[off0..off1].to_vec(),
            mips: d[off0..].to_vec(),
        })
    }

    /// The stored mip chain and the number of complete levels it actually contains (≤ `mip_count`),
    /// with the slice length clamped to exactly the sum of those levels' sizes. wgpu panics if the
    /// declared `mip_level_count` disagrees with the data length, so a truncated/padded file is
    /// capped to whole levels rather than crashing on upload.
    pub fn gpu_mip_chain(&self) -> (&[u8], u32) {
        let (mut w, mut h) = (self.width, self.height);
        let (mut total, mut levels) = (0usize, 0u32);
        for _ in 0..self.mip_count.max(1) {
            let next = total + level_bytes(w, h, self.format);
            if next > self.mips.len() {
                break;
            }
            total = next;
            levels += 1;
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        // Cube: each face stores its chain back to back (wgpu's layer-major order), so keep the
        // levels that fit in every face.
        let faces = self.faces.max(1) as usize;
        while faces > 1 && total * faces > self.mips.len() && levels > 1 {
            levels -= 1;
            (w, h) = (self.width >> levels, self.height >> levels);
            total -= level_bytes(w.max(1), h.max(1), self.format);
        }
        (&self.mips[..total * faces], levels.max(1))
    }

    /// CPU-decode a DXT5nm (`_NM`) surface into a full RGBA8 tangent-space normal map: X from
    /// the alpha block, Y from the colour block's green, `z = sqrt(1-x²-y²)` rebuilt. Uploading
    /// the raw BC3 would put Y in G but X in A and leave R/B = 1, so the shader's `n*2-1` gives
    /// garbage; we re-pack as linear `(x, y, z, 1)`.
    ///
    /// Returns `(width, height, rgba8)` linear bytes, or `None` if this isn't a normal map.
    pub fn decode_normal_rgba8(&self) -> Option<(u32, u32, Vec<u8>)> {
        if self.format != TexFormat::Dxt5Nm {
            return None;
        }
        let (w, h) = (self.width as usize, self.height as usize);
        let bw = w.div_ceil(4);
        let bh = h.div_ceil(4);
        let mut out = vec![0u8; w * h * 4];
        for by in 0..bh {
            for bx in 0..bw {
                let blk = (by * bw + bx) * 16;
                let r = decode_bc4_block(&self.mip0[blk..blk + 8]);
                let g = decode_bc1_green(&self.mip0[blk + 8..blk + 16]);
                for t in 0..16 {
                    let (px, py) = (bx * 4 + t % 4, by * 4 + t / 4);
                    if px >= w || py >= h {
                        continue;
                    }
                    let x = r[t] as f32 / 127.5 - 1.0;
                    let y = g[t] as f32 / 127.5 - 1.0;
                    let z = (1.0 - x * x - y * y).max(0.0).sqrt();
                    let o = (py * w + px) * 4;
                    out[o] = r[t];
                    out[o + 1] = g[t];
                    out[o + 2] = ((z * 0.5 + 0.5) * 255.0).round() as u8;
                    out[o + 3] = 255;
                }
            }
        }
        Some((self.width, self.height, out))
    }

    /// Reconstructed normal map as a full mip chain (linear RGBA8), levels concatenated
    /// tightly for a single GPU upload. Returns `(width, height, data, mip_level_count)`.
    /// Mipmaps matter here: without them the high-frequency normals alias into specular
    /// speckle wherever the surface is minified (the dog-tag's grazing rim). Each level is a
    /// 2x2 box average of normal vectors, renormalized — averaging encoded bytes would bend
    /// normals toward flat.
    pub fn decode_normal_mips(&self) -> Option<(u32, u32, Vec<u8>, u32)> {
        let (w, h, base) = self.decode_normal_rgba8()?;
        let (mut cw, mut ch) = (w, h);
        let mut level = base;
        let mut data = level.clone();
        let mut levels = 1u32;
        while cw > 1 || ch > 1 {
            let (nw, nh) = (cw.div_ceil(2), ch.div_ceil(2));
            let mut next = vec![0u8; (nw * nh * 4) as usize];
            for y in 0..nh {
                for x in 0..nw {
                    let (mut sx, mut sy, mut sz) = (0f32, 0f32, 0f32);
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let px = (x * 2 + dx).min(cw - 1);
                            let py = (y * 2 + dy).min(ch - 1);
                            let o = ((py * cw + px) * 4) as usize;
                            sx += level[o] as f32 / 127.5 - 1.0;
                            sy += level[o + 1] as f32 / 127.5 - 1.0;
                            sz += level[o + 2] as f32 / 127.5 - 1.0;
                        }
                    }
                    let len = (sx * sx + sy * sy + sz * sz).sqrt().max(1e-6);
                    let o = ((y * nw + x) * 4) as usize;
                    next[o] = (((sx / len) * 0.5 + 0.5) * 255.0).round() as u8;
                    next[o + 1] = (((sy / len) * 0.5 + 0.5) * 255.0).round() as u8;
                    next[o + 2] = (((sz / len) * 0.5 + 0.5) * 255.0).round() as u8;
                    next[o + 3] = 255;
                }
            }
            data.extend_from_slice(&next);
            level = next;
            cw = nw;
            ch = nh;
            levels += 1;
        }
        Some((w, h, data, levels))
    }
}

/// Green channel (8-bit) of the 16 texels of one 8-byte BC1 colour block. BC3's colour half
/// is always 4-colour mode, but honour `c0 <= c1` (3-colour + black) like a real decoder.
fn decode_bc1_green(b: &[u8]) -> [u8; 16] {
    let c0 = u16::from_le_bytes([b[0], b[1]]);
    let c1 = u16::from_le_bytes([b[2], b[3]]);
    let g = |c: u16| (((c >> 5) & 63) as u32 * 255 + 31) / 63;
    let (g0, g1) = (g(c0), g(c1));
    let lut = if c0 > c1 { [g0, g1, (2 * g0 + g1) / 3, (g0 + 2 * g1) / 3] } else { [g0, g1, (g0 + g1) / 2, 0] };
    let bits = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
    std::array::from_fn(|t| lut[((bits >> (2 * t)) & 3) as usize] as u8)
}

/// Decode one 8-byte BC4 block into 16 single-channel texels (row-major within the 4×4 block).
fn decode_bc4_block(b: &[u8]) -> [u8; 16] {
    let (e0, e1) = (b[0] as u16, b[1] as u16);
    let mut lut = [0u16; 8];
    lut[0] = e0;
    lut[1] = e1;
    if e0 > e1 {
        for i in 1..=6 {
            lut[i + 1] = ((7 - i as u16) * e0 + i as u16 * e1) / 7;
        }
    } else {
        for i in 1..=4 {
            lut[i + 1] = ((5 - i as u16) * e0 + i as u16 * e1) / 5;
        }
        lut[6] = 0;
        lut[7] = 255;
    }
    // 48 bits of 3-bit indices, little-endian across bytes 2..8.
    let mut bits: u64 = 0;
    for (i, &byte) in b[2..8].iter().enumerate() {
        bits |= (byte as u64) << (8 * i);
    }
    let mut out = [0u8; 16];
    for t in 0..16 {
        out[t] = lut[((bits >> (3 * t)) & 0x7) as usize] as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");

    fn find(name: &str) -> Option<String> {
        fn walk(dir: &str, name: &str) -> Option<String> {
            for e in std::fs::read_dir(dir).ok()? {
                let p = e.ok()?.path();
                if p.is_dir() {
                    if let Some(f) = walk(p.to_str()?, name) {
                        return Some(f);
                    }
                } else if p.file_name()?.to_str()? == name {
                    return Some(p.to_str()?.to_string());
                }
            }
            None
        }
        walk(BASE, name)
    }

    #[test]
    fn parse_dogtag_textures() {
        // (file, w, h, format, mip0 byte length) — expected from the corpus survey.
        let cases = [
            ("dogtag_BM.tex", 512, 256, TexFormat::Bc1 { srgb: true }, 65536),
            ("dogtag_NM.tex", 256, 128, TexFormat::Dxt5Nm, 32768),
            ("dogtag_MM.tex", 64, 32, TexFormat::Bc1 { srgb: false }, 1024),
        ];
        for (name, w, h, fmt, mip0) in cases {
            let Some(path) = find(name) else { continue };
            let d = std::fs::read(&path).unwrap();
            let t = Texture::parse(&d).unwrap_or_else(|e| panic!("parse {name}: {e}"));
            assert_eq!((t.width, t.height), (w, h), "{name} dims");
            assert_eq!(t.format, fmt, "{name} format");
            assert_eq!(t.mip0.len(), mip0, "{name} mip0 size");
            // mip-0 block count must match the dimensions for a BCn surface.
            let block = match t.format {
                TexFormat::Bc1 { .. } => 8,
                TexFormat::Bc3 { .. } | TexFormat::Dxt5Nm => 16,
                TexFormat::Rgba8 | TexFormat::Rgba16F => 0,
            };
            if block > 0 {
                let blocks = ((w + 3) / 4) * ((h + 3) / 4);
                assert_eq!(t.mip0.len() as u32, blocks * block, "{name} block math");
            }
        }
    }

    #[test]
    fn normal_reconstructs_unit_z() {
        // A BC4 block with both endpoints equal decodes to a constant channel.
        let flat = decode_bc4_block(&[128, 128, 0, 0, 0, 0, 0, 0]);
        assert!(flat.iter().all(|&v| v == 128), "equal endpoints => constant");
        // e0>e1 selects the 8-value ramp; index 1 picks endpoint e1.
        let ramp = decode_bc4_block(&[200, 40, 0b00_001_001, 0, 0, 0, 0, 0]);
        assert_eq!(ramp[0], 40, "index 1 => e1");

        // Decoded dog-tag normals must be ~unit length once Z is reconstructed.
        let Some(path) = find("dogtag_NM.tex") else { return };
        let t = Texture::parse(&std::fs::read(&path).unwrap()).unwrap();
        let (w, h, rgba) = t.decode_normal_rgba8().unwrap();
        assert_eq!((w, h), (256, 128));
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        let mut checked = 0;
        for px in rgba.chunks_exact(4) {
            let n = [px[0], px[1], px[2]].map(|c| c as f32 / 127.5 - 1.0);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((0.8..=1.2).contains(&len), "normal not unit-ish: {len}");
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn dxt5nm_xy_inside_unit_disc() {
        let Some(path) = find("pl0000_00jacket_NM.tex") else { return };
        let t = Texture::parse(&std::fs::read(&path).unwrap()).unwrap();
        let (_, _, rgba) = t.decode_normal_rgba8().unwrap();
        let ok = rgba.chunks_exact(4).filter(|p| {
            let (x, y) = (p[0] as f32 / 127.5 - 1.0, p[1] as f32 / 127.5 - 1.0);
            x * x + y * y <= 1.05
        }).count();
        assert!(ok as f32 / (rgba.len() / 4) as f32 > 0.99, "XY outside unit disc => wrong channel layout");
    }

    #[test]
    fn normal_mip_chain_is_tightly_packed() {
        let Some(path) = find("dogtag_NM.tex") else { return };
        let t = Texture::parse(&std::fs::read(&path).unwrap()).unwrap();
        let (w, h, data, levels) = t.decode_normal_mips().unwrap();
        // Expected: full chain down to 1x1 = 9 levels for 256x128.
        let (mut cw, mut ch, mut want, mut n) = (w, h, 0usize, 0u32);
        loop {
            want += (cw * ch * 4) as usize;
            n += 1;
            if cw == 1 && ch == 1 { break; }
            cw = cw.div_ceil(2);
            ch = ch.div_ceil(2);
        }
        assert_eq!(levels, n, "level count");
        assert_eq!(data.len(), want, "concatenated mip byte length");
    }

    /// Layout 0x6000 cube maps: six face chains, BC1 (tx0013) and RGBA16F (s1200 `_CM_*`).
    #[test]
    fn parse_cube_maps() {
        for (name, fmt, levels) in [("tx0013_CM.tex", TexFormat::Bc1 { srgb: true }, 5), ("_CM_balkony_hor1.tex", TexFormat::Rgba16F, 1)] {
            let Some(p) = find(name) else { continue };
            let d = std::fs::read(&p).unwrap();
            let t = Texture::parse(&d).unwrap();
            assert_eq!((t.faces, t.width, t.height, t.format), (6, 32, 32, fmt), "{name}");
            let (data, n) = t.gpu_mip_chain();
            assert_eq!(n, levels, "{name}");
            assert_eq!(data.len() + u32_le(&d, 0x7C) as usize, d.len(), "{name}: six chains fill the file");
        }
    }

    #[test]
    fn mip_level_count_for_pow2_dims() {
        // 1 + floor(log2(max(w,h))); rectangular chains run until both reach 1.
        assert_eq!(mip_level_count(1, 1), 1);
        assert_eq!(mip_level_count(64, 64), 7);
        assert_eq!(mip_level_count(256, 256), 9);
        assert_eq!(mip_level_count(512, 256), 10);
        assert_eq!(mip_level_count(256, 128), 9);
    }

    #[test]
    fn gpu_mip_chain_counts_and_clamps() {
        // Synthetic full-chain BC1 512x256: data length is the sum of all level sizes.
        let full = mip_level_count(512, 256);
        let (mut w, mut h, mut total) = (512u32, 256u32, 0usize);
        for _ in 0..full {
            total += level_bytes(w, h, TexFormat::Bc1 { srgb: true });
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        let t = Texture {
            width: 512, height: 256, mip_count: full, faces: 1,
            format: TexFormat::Bc1 { srgb: true },
            mip0: vec![0u8; level_bytes(512, 256, TexFormat::Bc1 { srgb: true })],
            mips: vec![0u8; total],
        };
        let (data, levels) = t.gpu_mip_chain();
        assert_eq!(levels, full, "uploads every stored level");
        assert_eq!(data.len(), total, "slice is exactly the whole chain");

        // A truncated buffer (only the first 3 levels present) must clamp, never over-declare.
        let mut three = 0usize;
        let (mut w, mut h) = (512u32, 256u32);
        for _ in 0..3 {
            three += level_bytes(w, h, TexFormat::Bc1 { srgb: true });
            w /= 2; h /= 2;
        }
        let t2 = Texture { mips: vec![0u8; three], ..t.clone() };
        let (d2, l2) = t2.gpu_mip_chain();
        assert_eq!(l2, 3, "clamped to complete levels present");
        assert_eq!(d2.len(), three);
    }

    #[test]
    fn diffuse_uploads_full_stored_chain() {
        // dogtag_BM (512x256 BC1) ships its own mip chain; gpu_mip_chain must surface all of it.
        let Some(path) = find("dogtag_BM.tex") else { return };
        let t = Texture::parse(&std::fs::read(&path).unwrap()).unwrap();
        let (data, levels) = t.gpu_mip_chain();
        assert!(levels > 1, "a 512x256 diffuse should carry a real mip chain, got {levels}");
        assert_eq!(levels, t.mip_count, "all stored levels uploaded");
        // Byte length must equal the exact sum of the levels we claim to upload.
        let (mut w, mut h, mut want) = (t.width, t.height, 0usize);
        for _ in 0..levels {
            want += level_bytes(w, h, t.format);
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }
        assert_eq!(data.len(), want, "chain length matches declared level count");
    }
}
