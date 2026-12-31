//! Simple transform snapshots for systems and mods that do not need rig/IK internals.

use bevy::prelude::{Component, Quat, Vec3};

/// Readable world-space pose value (`position` in X/Y/Z centimeters, `rotation` as quaternion x/y/z/w).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseTransform {
    pub position: Vec3,
    pub rotation: Quat,
}

/// Final world-space transforms, published on an actor after Bevy transform propagation.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct HandWeaponTransforms {
    /// Right wrist (RE6 LMT bone 8).
    pub right_hand: Option<PoseTransform>,
    /// Left wrist (RE6 LMT bone 13).
    pub left_hand: Option<PoseTransform>,
    /// Active mounted weapon root; `None` while unarmed.
    pub weapon: Option<PoseTransform>,
}

// ---------------------------------------------------------------------------------------------
// Ready-XFS joint constraints (`ready*.UNK#14EA8095`) — native `FUN_00648730`.
// ---------------------------------------------------------------------------------------------

use bevy::prelude::{Mat3, Mat4, Transform};

/// One `rJointInfo` entry (class `25254418`): `Type`, `Order`, `Vector`, `JointNo`, `Mode`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct XfsJointItem {
    /// 0 rotate (Euler degrees), 1 translate, 2 scale, 3 bone-offset stretch, 4 offset scale, 6 offset add.
    pub kind: u32,
    /// Euler order 0..5 (see [`euler_quat`]).
    pub order: u32,
    pub vector: Vec3,
    /// LMT joint number (resolved through the model's bone remap, like `model+0x398`).
    pub joint_no: u8,
    /// 0 joint frame, 1 parent frame, 2 local, 3 character-root axes about the joint pivot.
    pub mode: u32,
}

/// A parsed ready resource: named groups (`normal-U`, `lie-D`, `coverH-U`, ...).
#[derive(Clone, Debug, Default)]
pub struct ReadyXfs {
    pub groups: Vec<(String, Vec<XfsJointItem>)>,
}

impl ReadyXfs {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        use crate::xfs::{Value, Xfs};
        let x = Xfs::parse(bytes).ok()?;
        let int = |o: &crate::xfs::Object, n: &str| match o.first(n) {
            Some(Value::Int(i)) => *i,
            _ => 0,
        };
        let mut groups = Vec::new();
        for g in x.root.obj("mGroupArray")?.get("mpArray")? {
            let Value::Object(g) = g else { continue };
            let items = g
                .obj("mInfoArray")
                .and_then(|a| a.get("mpArray"))
                .unwrap_or(&[])
                .iter()
                .filter_map(|v| match v {
                    Value::Object(o) => Some(o),
                    _ => None,
                })
                .map(|o| XfsJointItem {
                    kind: int(o, "Type") as u32,
                    order: int(o, "Order") as u32,
                    vector: Vec3::from(o.vec3("Vector").unwrap_or_default()),
                    joint_no: int(o, "JointNo") as u8,
                    mode: int(o, "Mode") as u32,
                })
                .collect();
            groups.push((g.str("Comment").unwrap_or_default().to_owned(), items));
        }
        Some(Self { groups })
    }
    pub fn group(&self, name: &str) -> Option<&[XfsJointItem]> {
        self.groups
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_slice())
    }
}

/// Aim posture selected from `player+0x4e68` (`FUN_00a56180`): bit13 coverL, bit12 coverH, bit4 lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ReadyPosture {
    #[default]
    Normal,
    Lie,
    CoverH,
    CoverL,
}

impl ReadyPosture {
    pub fn from_bits(bits: u32) -> Self {
        if bits & (1 << 13) != 0 {
            Self::CoverL
        } else if bits & (1 << 12) != 0 {
            Self::CoverH
        } else if bits & (1 << 4) != 0 {
            Self::Lie
        } else {
            Self::Normal
        }
    }
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Lie => "lie",
            Self::CoverH => "coverH",
            Self::CoverL => "coverL",
        }
    }
}

/// Runtime group gains (`group+8`, copied into every item's `mGain` each update by vtable slot 6
/// at `0x00d22f40`). Mirrors the tail of `FUN_00a56180`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReadyPitch {
    pub posture: ReadyPosture,
    pub up: f32,
    pub down: f32,
}

impl ReadyPitch {
    /// Per-game-frame fade while not aiming (`DAT_01734744`).
    pub const FADE: f32 = 0.9;

    /// One native update (`frames` = elapsed game frames; the fade is per 30 Hz frame). `theta` = `player+0x4ed0` ∈ [-1, 1] (+ = look down). `lie` = remap
    /// `(a, b, c)` from `DAT_017d0468+0xf4/0xf8/0xfc`; identity is `(-1, 0, 1)`.
    pub fn update(
        &mut self,
        frames: f32,
        aiming: bool,
        posture: ReadyPosture,
        theta: f32,
        lie: (f32, f32, f32),
    ) {
        self.posture = posture;
        if !aiming {
            let k = Self::FADE.powf(frames);
            self.up *= k;
            self.down *= k;
            return;
        }
        let mut t = theta;
        if posture == ReadyPosture::Lie {
            let (a, b, c) = lie;
            t = if t >= 0.0 {
                (c - b) * t + b
            } else {
                b - (a - b) * t
            };
        }
        (self.up, self.down) = if t >= 0.0 { (0.0, t) } else { (-t, 0.0) };
    }

    /// Apply the selected `<posture>-U` / `<posture>-D` groups to a parent-relative pose.
    pub fn apply(
        &self,
        ready: &ReadyXfs,
        locals: &mut [Transform],
        parents: &[Option<usize>],
        resolve: impl Fn(u8) -> Option<usize>,
    ) {
        let p = self.posture.prefix();
        for (suffix, gain) in [("U", self.up), ("D", self.down)] {
            if gain.abs() < 1e-5 {
                continue;
            }
            if let Some(items) = ready.group(&format!("{p}-{suffix}")) {
                apply_xfs_items(items, gain, locals, parents, &resolve);
            }
        }
    }
}

/// Native Euler builder (`FUN_00648730` Type 0 `Order` switch), as a glam (column-vector)
/// rotation. The native row-vector products are 0 Rx·Ry·Rz, 1 Rx·Rz·Ry, 2 Ry·Rx·Rz,
/// 3 Ry·Rz·Rx, 4 Rz·Rx·Ry, 5 Rz·Ry·Rx; reversing them gives the column order below.
pub fn euler_quat(order: u32, a: Vec3) -> Quat {
    let (x, y, z) = (
        Quat::from_rotation_x(a.x),
        Quat::from_rotation_y(a.y),
        Quat::from_rotation_z(a.z),
    );
    match order {
        0 => z * y * x,
        1 => y * z * x,
        2 => z * x * y,
        3 => x * z * y,
        4 => y * x * z,
        _ => x * y * z,
    }
}

/// Evaluate constraint items with group gain `gain` (`FUN_00648730`, base weight 1.0) on a pose
/// in model space. Each item edits its joint's model-space matrix; descendants inherit.
pub fn apply_xfs_items(
    items: &[XfsJointItem],
    gain: f32,
    locals: &mut [Transform],
    parents: &[Option<usize>],
    resolve: &impl Fn(u8) -> Option<usize>,
) {
    for it in items {
        let Some(j) = resolve(it.joint_no).filter(|&j| j < locals.len()) else {
            continue;
        };
        let lerp1 = |v: Vec3| Vec3::ONE + (v - Vec3::ONE) * gain.abs();
        let m = match it.kind {
            // 0.0174533 (DAT_0151131c) × gain.
            0 => Mat4::from_quat(euler_quat(it.order, it.vector * 0.017_453_3 * gain)),
            1 => Mat4::from_translation(it.vector * gain),
            2 => Mat4::from_scale(lerp1(it.vector)),
            3 => Mat4::from_translation((lerp1(it.vector) - Vec3::ONE) * locals[j].translation),
            4 => {
                locals[j].translation *= lerp1(it.vector);
                continue;
            }
            6 => {
                locals[j].translation += it.vector * gain;
                continue;
            }
            _ => continue, // 9 (look-at) not used by ready resources
        };
        let g = crate::bevy_bridge::globals(locals, parents);
        let parent = parents[j].map_or(Mat4::IDENTITY, |p| g[p]);
        let gj = g[j];
        let new = match it.mode {
            // Row J' = M·J  →  column g·M (joint frame).
            0 => gj * m,
            // Row J' = J·P⁻¹·M·P  →  column P·M·P⁻¹·g (parent frame; root parent = model root).
            1 => parent * m * parent.inverse() * gj,
            // Local quat/offset rebuild: local' = M·local.
            2 => parent * m * parent.inverse() * gj,
            // Rows 0–2 = J·W⁻¹·M·W, row 3 kept: rotate in character-root axes about the pivot.
            3 => {
                let lin = Mat3::from_mat4(m) * Mat3::from_mat4(gj);
                Mat4::from_cols(
                    lin.x_axis.extend(0.0),
                    lin.y_axis.extend(0.0),
                    lin.z_axis.extend(0.0),
                    gj.w_axis,
                )
            }
            _ => continue,
        };
        locals[j] = Transform::from_matrix(parent.inverse() * new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euler_order0_matches_native_rows() {
        // Native order 0 row0 = [cy cz, cy sz, -sy] → glam column 0 of the rotation.
        let a = Vec3::new(0.3, -0.4, 0.5);
        let m = Mat3::from_quat(euler_quat(0, a));
        let (cy, sy, cz, sz) = (a.y.cos(), a.y.sin(), a.z.cos(), a.z.sin());
        assert!((m.x_axis - Vec3::new(cy * cz, cy * sz, -sy)).length() < 1e-5);
    }

    #[test]
    fn mode3_rotates_about_pivot_and_children_follow() {
        // root -> spine (at y=100) -> chest (y+20)
        let parents = vec![None, Some(0), Some(1)];
        let mut l = vec![
            Transform::IDENTITY,
            Transform::from_xyz(0.0, 100.0, 0.0),
            Transform::from_xyz(0.0, 20.0, 0.0),
        ];
        let it = XfsJointItem {
            kind: 0,
            order: 4,
            vector: Vec3::new(90.0, 0.0, 0.0),
            joint_no: 1,
            mode: 3,
        };
        apply_xfs_items(&[it], 1.0, &mut l, &parents, &|n| Some(n as usize));
        let g = crate::bevy_bridge::globals(&l, &parents);
        assert!((g[1].w_axis.truncate() - Vec3::new(0.0, 100.0, 0.0)).length() < 1e-3);
        assert!((g[2].w_axis.truncate() - Vec3::new(0.0, 100.0, 20.0)).length() < 1e-3);
    }

    #[test]
    fn pitch_gains_and_fade() {
        let mut p = ReadyPitch::default();
        p.update(1.0, true, ReadyPosture::Normal, -0.5, (-1.0, 0.0, 1.0));
        assert_eq!((p.up, p.down), (0.5, 0.0));
        p.update(1.0, false, ReadyPosture::Lie, 0.0, (-1.0, 0.0, 1.0));
        assert!((p.up - 0.45).abs() < 1e-6);
        assert_eq!(p.posture, ReadyPosture::Lie);
        p.update(1.0, false, ReadyPosture::Normal, 0.0, (-1.0, 0.0, 1.0));
        assert_eq!(p.posture, ReadyPosture::Normal);
        assert_eq!(
            ReadyPosture::from_bits(1 << 12 | 1 << 4),
            ReadyPosture::CoverH
        );
    }

    #[test]
    fn parses_shotgun_ready() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extracted_assets/uWp1020/soft/chara/pl/pl0000/ready1010.UNK#14EA8095"
        );
        let Ok(b) = std::fs::read(path) else { return };
        let r = ReadyXfs::parse(&b).unwrap();
        let u = r.group("normal-U").unwrap();
        assert_eq!(u.len(), 6);
        assert_eq!(
            (u[1].kind, u[1].order, u[1].joint_no, u[1].mode),
            (0, 4, 1, 3)
        );
        assert_eq!(u[1].vector.x, -26.25);
    }
}
