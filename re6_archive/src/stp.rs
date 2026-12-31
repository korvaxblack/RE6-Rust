//! `.stp` player start positions (`rStartPos`, type hash `0x671F21DA`), one per stage in
//! `nativePC/arc/DX9/Stp.arc` → `soft/stage/<id>/<id>.stp` (plus `<id>hunt.stp` for Agent Hunt).
//! XFS object (see `xfs.rs`):
//!
//! ```text
//! rStartPos { InfoList: { mpArray[] of rStartPos::Info (0x6F5C7D88) } }
//! rStartPos::Info {
//!   Comment: string
//!   Pos: vector3        start position, cm, feet on the floor (+0.11 cm)
//!   Ang: f32            facing yaw, radians (same convention as our yaw: fwd = (sin, cos))
//!   OfsPos[7]: vector3  partner/extra-player offsets, local to Pos/Ang
//!   OfsAng[7]: f32
//!   CamAngElv[8], CamAngDir[8]: f32 (all -174.51547 on s1200 = unset sentinel)
//!   SceNo0, SceNo1, CamNo: s32
//! }
//! ```
//! Selected at runtime by index (`mTempData.mBase.mStartPosIdx`, `mStartPosNo` in the exe).

use crate::xfs::{Value, Xfs, XfsError};

#[derive(Debug, Clone, PartialEq)]
pub struct StartPos {
    pub comment: String,
    pub pos: [f32; 3],
    pub ang: f32,
    pub ofs_pos: Vec<[f32; 3]>,
    pub ofs_ang: Vec<f32>,
    pub cam_no: i64,
}

pub const RSTARTPOS_HASH: u32 = 0x671F21DA;

pub fn parse(d: &[u8]) -> Result<Vec<StartPos>, XfsError> {
    let x = Xfs::parse(d)?;
    if x.root.class_hash != RSTARTPOS_HASH {
        return Err(XfsError(format!("not rStartPos: {:#x}", x.root.class_hash)));
    }
    let list = x.root.obj("InfoList").and_then(|l| l.get("mpArray")).unwrap_or(&[]);
    let f = |v: &Value| match v { Value::F32(f) => *f, _ => 0.0 };
    let v3 = |v: &Value| match v { Value::Vec(v) if v.len() >= 3 => [v[0], v[1], v[2]], _ => [0.0; 3] };
    Ok(list.iter().filter_map(|v| match v { Value::Object(o) => Some(o), _ => None }).map(|o| StartPos {
        comment: o.str("Comment").unwrap_or("").into(),
        pos: o.vec3("Pos").unwrap_or([0.0; 3]),
        ang: o.first("Ang").map_or(0.0, f),
        ofs_pos: o.get("OfsPos").unwrap_or(&[]).iter().map(v3).collect(),
        ofs_ang: o.get("OfsAng").unwrap_or(&[]).iter().map(f).collect(),
        cam_no: match o.first("CamNo") { Some(Value::Int(i)) => *i, _ => -1 },
    }).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn s1200_start_positions() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets/Stp/soft/stage/s1200/s1200.stp");
        let Ok(d) = std::fs::read(&p) else { eprintln!("skip: {} missing", p.display()); return };
        let s = super::parse(&d).unwrap();
        assert_eq!(s.len(), 8);
        assert!((s[0].pos[0] - 2221.683).abs() < 0.01 && (s[0].ang + 1.82607).abs() < 1e-5);
        assert_eq!(s[0].ofs_pos.len(), 7);
    }
}
