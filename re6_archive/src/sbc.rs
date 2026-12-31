//! `.sbc` stage collision (`rCollision`, type hash 0x51FC779F). See `COLLISION_FORMAT.md`.
//!
//! Layout (little-endian, reversed from `s0101h_scr.sbc` / `s0101h_eff.sbc`):
//! ```text
//! 0x00 "SBC\xFF"  0x04 u32 hash (0x77CF8DF8 in all samples)
//! 0x10 u16 group_count  0x12 u16 aux_count
//! 0x14 u32 node_count   0x18 u32 tri_count   0x1C u32 vert_count
//! 0x30 AABB min vec4    0x40 AABB max vec4
//! 0x50 group_count × 80B groups:
//!      +0 min vec4 +16 max vec4 +32 u32 runtime ptr +36 u32×2 0
//!      +44 node_start +48 node_count +52 tri_start +56 tri_count +60 vert_start +64 vert_count
//!      +68 u32 (0xFFFFFFFF, rarely 0/1) +72 u32×2 0
//! then node_count × 10B BVH nodes (not decoded; we rebuild acceleration ourselves)
//! then tri_count × 32B: normal f32×3, u16 i0,i1,i2 (relative to the group's vert_start),
//!      u16 attr (surface/material class), u32 0, 8B flags/adjacency
//! then vert_count × 16B: f32 x,y,z,w(=0) — world space, same units as scenery `.mod`
//! then aux_count × 32B surface-attribute records (tri `attr` indexes them): u32 flags @0,
//!      24B zero, u32 0x635c3a44 @28. Flags 0x4000 = full-height cover wall, 0x8000 = low cover
//!      (BH6 `FUN_00a6d200` cover probe requires `flags & 0xc000`; +0x50a0 = !(flags & 0x8000)).
//! ```
//! Validation: group ranges tile node/tri/vert counts exactly; every normal is unit length;
//! every index is inside its group's vertex range.

use std::fmt;

pub const SBC_MAGIC: [u8; 4] = *b"SBC\xFF";

#[derive(Debug)]
pub enum SbcError {
    BadMagic,
    Truncated,
    BadRange(&'static str),
}
impl fmt::Display for SbcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for SbcError {}

#[derive(Debug, Clone)]
pub struct SbcGroup {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub node_start: u32,
    pub node_count: u32,
    pub tri_start: u32,
    pub tri_count: u32,
    pub vert_start: u32,
    pub vert_count: u32,
    pub flag: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct SbcTri {
    pub normal: [f32; 3],
    /// Absolute indices into `Sbc::vertices` (group base already applied).
    pub idx: [u32; 3],
    pub attr: u16,
    pub flags: [u8; 8],
}

#[derive(Debug, Clone)]
pub struct Sbc {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub groups: Vec<SbcGroup>,
    pub tris: Vec<SbcTri>,
    pub vertices: Vec<[f32; 3]>,
    /// Surface flags per attribute record (indexed by `SbcTri::attr`).
    pub attr_flags: Vec<u32>,
    /// Second attribute word (record offset 4) — native wall-probe `+0x45c8` (8 = getting-over-able,
    /// 0x10 → dash variant 78, 2 = no dash traversal, 0x20 = probe cleared).
    pub attr_flags2: Vec<u32>,
}

fn u16_at(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
fn u32_at(d: &[u8], o: usize) -> u32 { u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
fn f32_at(d: &[u8], o: usize) -> f32 { f32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
fn v3(d: &[u8], o: usize) -> [f32; 3] { [f32_at(d, o), f32_at(d, o + 4), f32_at(d, o + 8)] }

impl Sbc {
    pub fn parse(d: &[u8]) -> Result<Self, SbcError> {
        if d.len() < 0x50 { return Err(SbcError::Truncated) }
        if d[..4] != SBC_MAGIC { return Err(SbcError::BadMagic) }
        let ng = u16_at(d, 0x10) as usize;
        let na = u16_at(d, 0x12) as usize;
        let (nn, nt, nv) = (u32_at(d, 0x14) as usize, u32_at(d, 0x18) as usize, u32_at(d, 0x1C) as usize);
        let to = 0x50 + ng * 80 + nn * 10;
        let vo = to + nt * 32;
        if vo + nv * 16 > d.len() { return Err(SbcError::Truncated) }
        let groups: Vec<SbcGroup> = (0..ng).map(|i| {
            let g = 0x50 + i * 80;
            SbcGroup {
                min: v3(d, g), max: v3(d, g + 16),
                node_start: u32_at(d, g + 44), node_count: u32_at(d, g + 48),
                tri_start: u32_at(d, g + 52), tri_count: u32_at(d, g + 56),
                vert_start: u32_at(d, g + 60), vert_count: u32_at(d, g + 64),
                flag: u32_at(d, g + 68),
            }
        }).collect();
        let ao = vo + nv * 16;
        let attr_flags = (0..na).map(|i| ao + i * 32).take_while(|&o| o + 4 <= d.len()).map(|o| u32_at(d, o)).collect();
        let attr_flags2 = (0..na).map(|i| ao + i * 32 + 4).take_while(|&o| o + 4 <= d.len()).map(|o| u32_at(d, o)).collect();
        let vertices = (0..nv).map(|i| v3(d, vo + i * 16)).collect();
        let mut tris = Vec::with_capacity(nt);
        for g in &groups {
            let (ts, tc) = (g.tri_start as usize, g.tri_count as usize);
            if ts + tc > nt || (g.vert_start + g.vert_count) as usize > nv {
                return Err(SbcError::BadRange("group range exceeds counts"));
            }
            for t in ts..ts + tc {
                let o = to + t * 32;
                let mut idx = [0u32; 3];
                for k in 0..3 {
                    let r = u16_at(d, o + 12 + 2 * k) as u32;
                    if r >= g.vert_count { return Err(SbcError::BadRange("tri index outside group")) }
                    idx[k] = g.vert_start + r;
                }
                tris.push(SbcTri { normal: v3(d, o), idx, attr: u16_at(d, o + 18), flags: d[o + 24..o + 32].try_into().unwrap() });
            }
        }
        if tris.len() != nt { return Err(SbcError::BadRange("groups do not tile triangles")) }
        Ok(Sbc { min: v3(d, 0x30), max: v3(d, 0x40), groups, tris, vertices, attr_flags, attr_flags2 })
    }

    /// Surface flags of a triangle's attribute record (0 when out of range).
    pub fn surface_flags(&self, t: &SbcTri) -> u32 { self.attr_flags.get(t.attr as usize).copied().unwrap_or(0) }

    /// Second attribute word of a triangle's record (0 when out of range).
    pub fn surface_flags2(&self, t: &SbcTri) -> u32 { self.attr_flags2.get(t.attr as usize).copied().unwrap_or(0) }

    /// Triangle corners in world space.
    pub fn corners(&self, t: &SbcTri) -> [[f32; 3]; 3] { t.idx.map(|i| self.vertices[i as usize]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn s0101_scr() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/s0101/data/stage/s0101/scr/scr00/s0101h_scr.sbc");
        let Ok(d) = std::fs::read(p) else { return };
        let s = Sbc::parse(&d).unwrap();
        assert_eq!((s.groups.len(), s.tris.len(), s.vertices.len()), (43, 7277, 5873));
        assert_eq!(s.attr_flags[..3], [0x14000, 0x28200, 0x28000]);
        for t in &s.tris {
            let l = t.normal.iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((l - 1.0).abs() < 1e-2);
        }
    }
}
