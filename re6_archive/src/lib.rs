//! MT Framework `.arc` archive reader (RE6 PC).
//!
//! Format (little-endian), mirrors `unpack_arc.py` / `RESOURCE_PIPELINE.md`:
//! ```text
//! ArcHeader:  magic 'ARC\0' (4) | version u16 | count u16
//! ArcEntry (80 bytes, count of them):
//!   name[64] asciiz | type_hash u32 | compressed_size u32 | flags u32 | offset u32
//!   uncompressed_size = flags & 0x1FFF_FFFF ; quality = (flags >> 29) & 7
//! ```
//! Blocks are zlib (windowBits=15: 2-byte header + Adler-32, 32K window), stored raw
//! when compressed_size == uncompressed_size. Engine uses zlib 1.2.1 inflateInit2_(15);
//! flate2's `ZlibDecoder` is the matching default-wbits reader.

use std::io::Read;

pub mod model;
pub mod mrl;
pub mod nav;
pub mod tex;
pub mod lmt;
pub mod ctc;
pub mod enemy_ai;
pub mod ccl;
pub mod assets;
pub mod xfs;
pub mod fsm;
pub mod stage_light;
pub mod lot;
pub mod sbc;
pub mod stage;
pub mod sdl;
pub mod collision;
pub mod game_mode;
pub mod stp;
pub mod equipment;
pub mod manifest;
pub mod mods;
pub mod profile;
pub mod sound;

#[cfg(feature = "bevy")]
pub mod bevy_bridge;

#[cfg(feature = "bevy")]
pub mod face;

#[cfg(feature = "bevy")]
pub mod combat;

#[cfg(feature = "bevy")]
pub mod transforms;

#[cfg(feature = "bevy")]
pub mod grip;

#[cfg(feature = "viewer")]
pub mod scene;

#[cfg(feature = "viewer")]
pub mod shaders;

#[cfg(feature = "viewer")]
pub mod bridge;
#[cfg(feature = "viewer")]
pub mod frame;
#[cfg(feature = "viewer")]
pub mod color_correct;
#[cfg(feature = "viewer")]
pub mod front_end;

pub const ARC_MAGIC: [u8; 4] = *b"ARC\0";
const ENTRY_SIZE: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileTypeHash(pub u32);

#[derive(Debug, Clone, Copy)]
pub struct ArcHeader {
    pub magic: [u8; 4],
    pub version: u16,
    pub count: u16,
}

#[derive(Debug, Clone)]
pub struct ArcEntry {
    pub name: String,
    pub type_hash: FileTypeHash,
    pub compressed_size: u32,
    pub flags: u32,
    pub offset: u32,
}

impl ArcEntry {
    pub fn uncompressed_size(&self) -> u32 {
        self.flags & 0x1FFF_FFFF
    }
    pub fn quality(&self) -> u8 {
        ((self.flags >> 29) & 7) as u8
    }
    pub fn is_stored(&self) -> bool {
        self.compressed_size == self.uncompressed_size()
    }
}

#[derive(Debug)]
pub enum ArcError {
    BadMagic([u8; 4]),
    Truncated { need: usize, have: usize },
    Inflate(std::io::Error),
}

impl std::fmt::Display for ArcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArcError::BadMagic(m) => write!(f, "bad magic: {m:?}"),
            ArcError::Truncated { need, have } => {
                write!(f, "truncated: need {need} bytes, have {have}")
            }
            ArcError::Inflate(e) => write!(f, "inflate error: {e}"),
        }
    }
}
impl std::error::Error for ArcError {}

pub(crate) fn u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}
pub(crate) fn u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
pub(crate) fn f32_le(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

pub struct Arc<'a> {
    pub header: ArcHeader,
    pub entries: Vec<ArcEntry>,
    data: &'a [u8],
}

impl<'a> Arc<'a> {
    /// Parse header + entry table from an in-memory `.arc` image.
    pub fn parse(data: &'a [u8]) -> Result<Self, ArcError> {
        if data.len() < 8 {
            return Err(ArcError::Truncated { need: 8, have: data.len() });
        }
        let magic = [data[0], data[1], data[2], data[3]];
        if magic != ARC_MAGIC {
            return Err(ArcError::BadMagic(magic));
        }
        let version = u16_le(data, 4);
        let count = u16_le(data, 6);

        let table_end = 8 + count as usize * ENTRY_SIZE;
        if data.len() < table_end {
            return Err(ArcError::Truncated { need: table_end, have: data.len() });
        }

        let mut entries = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let base = 8 + i * ENTRY_SIZE;
            let name_bytes = &data[base..base + 64];
            let nul = name_bytes.iter().position(|&c| c == 0).unwrap_or(64);
            let name = String::from_utf8_lossy(&name_bytes[..nul]).into_owned();
            entries.push(ArcEntry {
                name,
                type_hash: FileTypeHash(u32_le(data, base + 64)),
                compressed_size: u32_le(data, base + 68),
                flags: u32_le(data, base + 72),
                offset: u32_le(data, base + 76),
            });
        }
        Ok(Arc { header: ArcHeader { magic, version, count }, entries, data })
    }

    /// Decompress one entry's payload (zlib windowBits=15, or raw when stored).
    pub fn read_entry(&self, entry: &ArcEntry) -> Result<Vec<u8>, ArcError> {
        let start = entry.offset as usize;
        let end = start + entry.compressed_size as usize;
        if self.data.len() < end {
            return Err(ArcError::Truncated { need: end, have: self.data.len() });
        }
        let blob = &self.data[start..end];
        if entry.is_stored() {
            return Ok(blob.to_vec());
        }
        let mut out = Vec::with_capacity(entry.uncompressed_size() as usize);
        flate2::read::ZlibDecoder::new(blob)
            .read_to_end(&mut out)
            .map_err(ArcError::Inflate)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Custom.arc: 11 entries per CATALOGUE.md.
    const CUSTOM_ARC: &str =
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../nativePC/arc/DX9/Custom.arc");

    #[test]
    fn parse_custom_arc_entry_count() {
        let data = std::fs::read(CUSTOM_ARC).expect("read Custom.arc");
        let arc = Arc::parse(&data).expect("parse");
        assert_eq!(&arc.header.magic, b"ARC\0");
        assert_eq!(arc.header.version, 7, "RE6 arcs are ARC v7");
        assert_eq!(arc.header.count, 11, "CATALOGUE.md: Custom.arc = 11 entries");
        assert_eq!(arc.entries.len(), 11);

        // Every entry must decompress to its declared uncompressed size.
        for e in &arc.entries {
            let out = arc.read_entry(e).expect("decompress entry");
            assert_eq!(out.len() as u32, e.uncompressed_size(), "size mismatch: {}", e.name);
        }
    }
}
