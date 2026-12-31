//! `rCnsTinyChain` (`.ctc`) — MT Framework secondary-motion ("jiggle") physics for bone chains.
//!
//! RE6 hair, ponytails, collars and belts have **no LMT animation tracks**; they sit in bind pose
//! unless a chain simulation drives them. The `.ctc` beside a model (`pl0003.ctc` for Leon's head,
//! `pl0000.ctc` for his body) declares which bones simulate, how they group into strands, and the
//! gravity / stiffness used. Companion `.ccl` (`rChainCol`) files add collision capsules; we parse
//! only the chain here and let [`crate::bevy_bridge`] integrate the motion.
//!
//! ## Layout (little-endian). Field meanings from the native loader `FUN_0120b2c0` (BH6.exe) and
//! the `uCnsTinyChain` solver; see `docs/ANIMATION_FORMAT.md` §4.5.
//! ```text
//! Header (0x3C bytes):
//!   0x00 'CTC\0'  0x04 u32 version (22)  0x08 u32 0  0x0C u32 1000
//!   0x10 u32 group_count   0x14 u32 node_count   0x18 u32 mAttr   0x1C f32 mStepTime (1/60)
//!   0x20 f32 mGravityScaling  0x24 mGlobalDamping  0x28 mGlobalTransForceCoef  0x2C mSpringScaling
//!   0x30 f32 mWindScaling     0x34 u8[6] solve counts (str, ang, mdl-col, self-col, scr-col, chain-col)
//! ChainGroup[group_count] — 80 bytes:
//!   0x00 u32 node count (nodes are stored sequentially, group by group)
//!   0x04 u32 flags: 0x100 angle constraint, 0x200 spring, 0x2000 speed clamp, 0x4000 mirror anchor,
//!                   0x10000 spring target = animated pose, 1/2/4/8 self/chain/model/screen collision
//!   0x20 f32[3] gravity (cm/s²)  0x30 damping  0x34 trans-force k  0x38 spring  0x3C wind
//!   0x40 max speed (cm/s)  0x44 friction  0x48 reflect
//! ChainNode[node_count] — 96 bytes:
//!   0x00 u8 bone id  0x01 u8 flags (bit0 no spring, bit1 no angle)  0x02 u8 type (0 free, 1 pinned)
//!   0x03 u8 keep-own-frame  0x04 u8 angle mode (0 none, 1 cone, 2 hinge)  0x06 u8 model-col shape
//!   0x08 f32 collision radius  0x10 f32[4][4] cone frame (row-major, rows = axes)
//!   0x50 f32 angle limit (rad, full cone angle)  0x54 f32 mass  0x58 f32 stretch stiffness
//! ```
//! Diagnostics: `examples/probe_chain.rs <mod> <ctc>`.

use crate::{f32_le, u32_le};

pub const CTC_MAGIC: [u8; 4] = *b"CTC\0";
const HEADER_SIZE: usize = 0x3C;
const GROUP_SIZE: usize = 80;
const NODE_SIZE: usize = 0x60;

/// Global solver parameters (header 0x18-0x39).
#[derive(Debug, Clone, Copy)]
pub struct ChainHeader {
    pub attr: u32,
    pub step_time: f32,
    pub gravity_scaling: f32,
    pub global_damping: f32,
    pub trans_force_coef: f32,
    pub spring_scaling: f32,
    pub wind_scaling: f32,
    /// Iteration counts: stretch, angle, model-col, self-col, screen-col, chain-col.
    pub solve: [u8; 6],
}

/// One strand (`uCnsTinyChain::cChainGroup`).
#[derive(Debug, Clone)]
pub struct ChainGroup {
    pub flags: u32,
    pub gravity: [f32; 3],
    pub damping: f32,
    /// Fraction of the pinned root's motion *not* carried rigidly (1 = full inertia).
    pub trans_force: f32,
    pub spring: f32,
    pub wind: f32,
    pub max_speed: f32,
    pub friction: f32,
    pub reflect: f32,
    pub nodes: Vec<ChainNode>,
}

/// One simulated bone (`uCnsTinyChain::cChainNode`).
#[derive(Debug, Clone, Copy)]
pub struct ChainNode {
    /// Skeleton bone *id*; resolve with [`crate::model::Model::resolve_lmt_bone`].
    pub bone_id: u8,
    pub flags: u8,
    /// 0 = free (simulated), non-zero = pinned to its animated bone.
    pub kind: u8,
    pub keep_frame: u8,
    /// 0 none, 1 cone, 2 planar hinge (cleared when `flags & 2`).
    pub angle_mode: u8,
    pub col_shape: u8,
    pub radius: f32,
    /// Cone frame rows (x = cone axis), relative to the propagated parent frame.
    pub frame: [[f32; 3]; 3],
    /// Full cone angle in radians; the solver clamps to half of it.
    pub angle_limit: f32,
    pub mass: f32,
    pub stiffness: f32,
}

impl ChainNode {
    pub fn pinned(&self) -> bool { self.kind != 0 }
}

/// A parsed `rCnsTinyChain` file.
#[derive(Debug, Clone)]
pub struct Ctc {
    pub version: u32,
    pub header: ChainHeader,
    pub groups: Vec<ChainGroup>,
}

#[derive(Debug)]
pub enum CtcError {
    BadMagic([u8; 4]),
    Truncated { need: usize, have: usize },
}

impl std::fmt::Display for CtcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CtcError::BadMagic(m) => write!(f, "bad CTC magic: {m:?}"),
            CtcError::Truncated { need, have } => write!(f, "truncated CTC: need {need}, have {have}"),
        }
    }
}
impl std::error::Error for CtcError {}

impl Ctc {
    pub fn parse(d: &[u8]) -> Result<Self, CtcError> {
        if d.len() < HEADER_SIZE {
            return Err(CtcError::Truncated { need: HEADER_SIZE, have: d.len() });
        }
        let magic = [d[0], d[1], d[2], d[3]];
        if magic != CTC_MAGIC {
            return Err(CtcError::BadMagic(magic));
        }
        let group_count = u32_le(d, 0x10) as usize;
        let node_count = u32_le(d, 0x14) as usize;
        let nodes_at = HEADER_SIZE + group_count * GROUP_SIZE;
        let end = nodes_at + node_count * NODE_SIZE;
        if d.len() < end {
            return Err(CtcError::Truncated { need: end, have: d.len() });
        }
        let header = ChainHeader {
            attr: u32_le(d, 0x18),
            step_time: f32_le(d, 0x1C),
            gravity_scaling: f32_le(d, 0x20),
            global_damping: f32_le(d, 0x24),
            trans_force_coef: f32_le(d, 0x28),
            spring_scaling: f32_le(d, 0x2C),
            wind_scaling: f32_le(d, 0x30),
            solve: [d[0x34], d[0x35], d[0x36], d[0x37], d[0x38], d[0x39]],
        };
        let node = |i: usize| {
            let o = nodes_at + i * NODE_SIZE;
            let row = |r: usize| [f32_le(d, o + 0x10 + r * 16), f32_le(d, o + 0x14 + r * 16), f32_le(d, o + 0x18 + r * 16)];
            let flags = d[o + 1];
            ChainNode {
                bone_id: d[o],
                flags,
                kind: d[o + 2],
                keep_frame: d[o + 3],
                angle_mode: if flags & 2 != 0 { 0 } else { d[o + 4] },
                col_shape: d[o + 6],
                radius: f32_le(d, o + 0x08),
                frame: [row(0), row(1), row(2)],
                angle_limit: f32_le(d, o + 0x50).min(std::f32::consts::TAU),
                mass: f32_le(d, o + 0x54),
                stiffness: f32_le(d, o + 0x58),
            }
        };
        let mut next = 0;
        let mut groups = Vec::with_capacity(group_count);
        for g in 0..group_count {
            let o = HEADER_SIZE + g * GROUP_SIZE;
            let n = (u32_le(d, o) as usize).min(node_count - next);
            groups.push(ChainGroup {
                flags: u32_le(d, o + 4),
                gravity: [f32_le(d, o + 0x20), f32_le(d, o + 0x24), f32_le(d, o + 0x28)],
                damping: f32_le(d, o + 0x30),
                trans_force: f32_le(d, o + 0x34),
                spring: f32_le(d, o + 0x38),
                wind: f32_le(d, o + 0x3C),
                max_speed: f32_le(d, o + 0x40),
                friction: f32_le(d, o + 0x44),
                reflect: f32_le(d, o + 0x48),
                nodes: (next..next + n).map(node).collect(),
            });
            next += n;
        }
        Ok(Ctc { version: u32_le(d, 0x04), header, groups })
    }

    /// All nodes in file order.
    pub fn nodes(&self) -> impl Iterator<Item = &ChainNode> { self.groups.iter().flat_map(|g| g.nodes.iter()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helena's necklace (pl0100 group 4, bones 170-172): cone-limited, no spring, mass 1.
    #[test]
    fn parse_helena_necklace() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/uPl01HelenaUsa/data/chara/pl/pl0100/model/pl0100.ctc");
        let Ok(d) = std::fs::read(p) else { return };
        let c = Ctc::parse(&d).unwrap();
        assert_eq!(c.groups.iter().map(|g| g.nodes.len()).collect::<Vec<_>>(), [3, 3, 2, 2, 3]);
        let g = &c.groups[4];
        assert_eq!(g.flags, 0x100);
        assert_eq!(g.nodes.iter().map(|n| n.bone_id).collect::<Vec<_>>(), [170, 171, 172]);
        assert!(g.nodes[0].pinned() && g.nodes[0].angle_mode == 1);
        assert!((g.nodes[0].angle_limit - 0.524).abs() < 1e-3 && g.nodes[1].mass == 1.0);
        assert_eq!(c.groups[0].flags, 0x300);
        assert!((c.groups[0].trans_force - 0.3).abs() < 1e-6 && (c.groups[0].max_speed - 100.0).abs() < 1e-3);
    }

    const HEAD_CTC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/uPl00HeadLeonUsa/data/chara/pl/pl0000/model/pl0003.ctc");
    const BODY_CTC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/uPl00LeonUsa/data/chara/pl/pl0000/model/pl0000.ctc");

    #[test]
    fn parse_head_chain() {
        let Ok(d) = std::fs::read(HEAD_CTC) else { return };
        let c = Ctc::parse(&d).expect("parse pl0003.ctc");
        assert_eq!(c.version, 22);
        assert_eq!(c.groups.len(), 7);
        assert_eq!(c.nodes().count(), 17);
        // Hair/collar bones 130-150.
        assert_eq!(c.nodes().next().unwrap().bone_id, 130);
        assert_eq!(c.nodes().last().unwrap().bone_id, 150);
        // Each group starts with its pinned root, and gravity points down.
        for g in &c.groups {
            assert!(g.nodes[0].pinned() && g.nodes[1..].iter().all(|n| !n.pinned()));
            assert!(g.gravity[1] < -1.0 && g.gravity[0] == 0.0, "gravity {:?}", g.gravity);
        }
        assert!((c.header.step_time - 1.0 / 60.0).abs() < 1e-4);
    }

    #[test]
    fn parse_body_chain() {
        let Ok(d) = std::fs::read(BODY_CTC) else { return };
        let c = Ctc::parse(&d).expect("parse pl0000.ctc");
        assert_eq!(c.groups.len(), 7);
        assert_eq!(c.nodes().count(), 14);
        // Body straps/holster bones 76-89.
        assert_eq!(c.nodes().next().unwrap().bone_id, 76);
        assert_eq!(c.nodes().last().unwrap().bone_id, 89);
    }
}
