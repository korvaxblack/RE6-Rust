//! `.lot` stage layouts (`rLayout`, type hash 0x15302EF4): an XFS object holding
//! `mSetInfos[]` → unit `{mID, mInfoClass, mUnitClass, mpInfo}` → `cSetInfo*`
//! `{mName, mPosition, mAngle (Euler radians), mScale, mOrder, …}`. See `LAYOUT_FORMAT.md`.

use crate::xfs::{Object, Value, Xfs, XfsError};

#[derive(Debug, Clone)]
pub struct LotInstance {
    pub id: i64,
    /// Placement class, e.g. `cSetInfoInsModel`, `cSetInfoEm5000`, `cSetInfoItem`.
    pub info_class: String,
    /// Unit/package class, e.g. `uSM` (set-model prop), `uEm…`.
    pub unit_class: String,
    /// Instance name, e.g. `id001_sm1002` (suffix = model id for `uSM`).
    pub name: String,
    pub position: [f32; 3],
    pub angle: [f32; 3],
    pub scale: [f32; 3],
    /// Euler order used to construct the placement rotation (0–5; invalid values are identity).
    pub order: u8,
    /// The full `cSetInfo*` object (class-specific fields).
    pub info: Object,
}

impl LotInstance {
    /// `sm1002` from `id001_sm1002`.
    pub fn model_id(&self) -> Option<&str> { self.name.split_once('_').map(|(_, m)| m) }
}

#[derive(Debug, Clone)]
pub struct Layout { pub instances: Vec<LotInstance> }

impl Layout {
    pub fn parse(d: &[u8]) -> Result<Self, XfsError> {
        let x = Xfs::parse(d)?;
        let mut instances = Vec::new();
        for v in x.root.get("mSetInfos").unwrap_or(&[]) {
            let Value::Object(u) = v else { continue };
            let Some(info) = u.obj("mpInfo") else { continue };
            let int = |o: &Object, n| match o.first(n) { Some(Value::Int(i)) => *i, _ => 0 };
            instances.push(LotInstance {
                id: int(u, "mID"),
                info_class: u.str("mInfoClass").unwrap_or_default().into(),
                unit_class: u.str("mUnitClass").unwrap_or_default().into(),
                name: info.str("mName").unwrap_or_default().into(),
                position: info.vec3("mPosition").unwrap_or([0.0; 3]),
                angle: info.vec3("mAngle").unwrap_or([0.0; 3]),
                scale: info.vec3("mScale").unwrap_or([1.0; 3]),
                order: match info.first("mOrder") { Some(Value::Int(n)) => u8::try_from(*n).unwrap_or(4), _ => 4 },
                info: info.clone(),
            });
        }
        Ok(Layout { instances })
    }
}
