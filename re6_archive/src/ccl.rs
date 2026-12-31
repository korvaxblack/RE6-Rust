//! `rChainCol` (`.ccl`) — collision shapes the `.ctc` chain physics ([`crate::ctc`]) pushes
//! hair / jacket-hem nodes out of, so strands don't sink into the head or body.
//!
//! ## Layout (little-endian), verified on all 16 unique `.ccl` in the game archives
//! ```text
//! Header (0x10 bytes):
//!   0x00  magic 'CCL\0'
//!   0x04  u32 version (0x00080618 on every file)
//!   0x08  u32 count           (1-4)
//!   0x0C  u32 data_size       (= count * 64)
//! Collider[count] — 64 bytes each, from 0x10:
//!   0x00  u32 (0)
//!   0x04  i16 bone_a          (skeleton bone *id*, resolved via Model::resolve_lmt_bone)
//!   0x06  i16 bone_b          (capsule end bone; ignored/garbage for spheres, -1 typical)
//!   0x08  u8  shape           (0 = sphere on bone_a, 1 = capsule bone_a → bone_b)
//!   0x09  pad (0xCD)
//!   0x10  f32[3] offset_a     (bone_a-local)
//!   0x1C  f32 (0)
//!   0x20  f32[3] offset_b     (bone_b-local; capsule end, 0 for spheres)
//!   0x2C  f32 radius          (cm; Leon body sphere 13.0, head 6.0)
//!   0x30  f32[3] (0) , pad (0xCD)
//! ```
//! `bone_a == bone_b` capsules (e.g. `16 16`, offsets z -3 → -30) run along a single bone.
//! Leon: `pl0000.ccl` = sphere on bone id 15 (r 13); `pl0003.ccl` = sphere on head bone id 4
//! (r 6). Diagnostics: `examples/probe_chain.rs <mod> <ctc> [ccl]`.

use crate::{f32_le, u32_le};

pub const CCL_MAGIC: [u8; 4] = *b"CCL\0";
const HEADER_SIZE: usize = 0x10;
const ENTRY_SIZE: usize = 0x40;

/// One collision primitive. A sphere is a capsule whose two ends coincide.
#[derive(Debug, Clone, Copy)]
pub struct Collider {
    /// Skeleton bone *id* of the first end.
    pub bone_a: u8,
    /// Skeleton bone *id* of the second end (same as `bone_a` for spheres).
    pub bone_b: u8,
    /// `true` for capsules (shape 1), `false` for spheres (shape 0).
    pub capsule: bool,
    pub offset_a: [f32; 3],
    pub offset_b: [f32; 3],
    pub radius: f32,
}

#[derive(Debug, Clone)]
pub struct Ccl {
    pub version: u32,
    pub colliders: Vec<Collider>,
}

#[derive(Debug)]
pub enum CclError {
    BadMagic([u8; 4]),
    Truncated { need: usize, have: usize },
}

impl std::fmt::Display for CclError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CclError::BadMagic(m) => write!(f, "bad CCL magic: {m:?}"),
            CclError::Truncated { need, have } => write!(f, "truncated CCL: need {need}, have {have}"),
        }
    }
}
impl std::error::Error for CclError {}

impl Ccl {
    pub fn parse(d: &[u8]) -> Result<Self, CclError> {
        if d.len() < HEADER_SIZE {
            return Err(CclError::Truncated { need: HEADER_SIZE, have: d.len() });
        }
        let magic = [d[0], d[1], d[2], d[3]];
        if magic != CCL_MAGIC {
            return Err(CclError::BadMagic(magic));
        }
        let count = u32_le(d, 0x08) as usize;
        let end = HEADER_SIZE + count * ENTRY_SIZE;
        if d.len() < end {
            return Err(CclError::Truncated { need: end, have: d.len() });
        }
        let v3 = |o: usize| [f32_le(d, o), f32_le(d, o + 4), f32_le(d, o + 8)];
        let colliders = (0..count)
            .map(|i| {
                let o = HEADER_SIZE + i * ENTRY_SIZE;
                let bone_a = d[o + 4];
                let capsule = d[o + 8] == 1;
                Collider {
                    bone_a,
                    bone_b: if capsule { d[o + 6] } else { bone_a },
                    capsule,
                    offset_a: v3(o + 0x10),
                    offset_b: if capsule { v3(o + 0x20) } else { v3(o + 0x10) },
                    radius: f32_le(d, o + 0x2C),
                }
            })
            .collect();
        Ok(Ccl { version: u32_le(d, 0x04), colliders })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");

    #[test]
    fn parse_leon_colliders() {
        let (Ok(b), Ok(h)) = (std::fs::read(format!("{DIR}/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.ccl")),
            std::fs::read(format!("{DIR}/uPl00HeadLeonUsa/data/chara/pl/pl0000/model/pl0003.ccl"))) else { return };
        let body = Ccl::parse(&b).unwrap();
        assert_eq!(body.version, 0x0008_0618);
        assert_eq!(body.colliders.len(), 1);
        let c = body.colliders[0];
        assert!(!c.capsule && c.bone_a == 15 && c.bone_b == 15 && c.radius == 13.0);
        assert!((c.offset_a[1] - 3.1).abs() < 1e-4);
        let head = Ccl::parse(&h).unwrap().colliders[0];
        assert!(!head.capsule && head.bone_a == 4 && head.radius == 6.0);
    }
}
