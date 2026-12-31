//! Weapons and loadouts. Engine-agnostic (no Bevy); `examples/play.rs` drives it. See WEAPONS.md.
//!
//! A weapon is fully described by its own archive `uWpNNNN.arc`:
//! * `data/chara/wp/wpNNNN/model/wpNNNN.mod` — mesh/skeleton; bone 0 is the model origin, not necessarily the grip, mounted on
//!   the body's weapon socket (right hand id 9, child of wrist 8; left id 14 under wrist 13);
//! * `soft/chara/pl/pl0000/motsoft/pl0000<Xx>A/B.lmt` — the player motion banks it needs
//!   ("stance"). They are sparse **overlays** on the same block-id space as `PlayerBase`'s
//!   `BhA`/`BhB` (even id = lower body, odd = upper body): a weapon bank re-authors mostly the
//!   upper-body blocks (`HgA` = odd ids 1-77 → idle/walk/run arms holding a handgun; `ArA` the
//!   long-gun carry), and a model-specific bank adds its own actions (`SpA` pump, `MaA` magnum).
//!
//! Weapon data never names a character or costume, so any character can carry any weapon:
//! [`Loadout`] is just a list of weapon ids. The *default* list comes from the costume (as in the
//! game, where the Mercenaries loadout is fixed per character outfit) via [`costume_loadout`];
//! callers are free to ignore it and build a [`Loadout`] directly.

use crate::lmt::{AnimBlock, Lmt};
use std::path::{Path, PathBuf};

/// How a weapon rig hangs off the body skeleton — the exe's `mAttachJointNo` / `mAttachOffsetPos`
/// / `mAttachOffsetAng` triple (`FUN_00cda250`). The weapon root (bone 0) is placed at
/// `joint * T(offset_pos) * R(offset_ang) * S(scale)` — translation unscaled, scale on the outermost
/// side, so a female body (0.9) shrinks the weapon without pulling it off the hand. NATIVE, confirmed
/// numerically on trace `weapon-grip` 2026-10-26: `R_w = 0.9*R_parent` while
/// `R_parent^T*(t_w - t_parent)` is the raw table row (-12.587,-1.72,5.512), not that row × 0.9.
///
/// The clips put the WRIST at the weapon root (attach track 252 == posed socket 9, 0.03 cm,
/// `examples/probe_attach_pos.rs`; bone 9 has zero local offset from wrist 8), but gun-model roots
/// are not necessarily their grip centers. The per-weapon offset maps that model's grip point onto
/// the closed fist at socket (-9,-2,-0.5); for the pistol, magazine bone 3 is at (7,0,-5.7).
/// Native (trace `weapon-grip`, 2026-10-17): the held weapon's parent is joint 9 with identity local
/// rotation and a constant per-weapon offset (handgun (-13.968,-2.332,6.857), shotgun
/// (-33.69,-2.258,9.536)); the clip-driven LEFT hand then lands on the pump on its own.
/// Left hand = joint 14 (twin-gun `TgA`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponMount {
    /// LMT/skeleton bone id of the socket joint (9 right hand, 14 left hand).
    pub joint: u8,
    /// Socket-local translation (cm).
    pub offset_pos: [f32; 3],
    /// Socket-local Euler XYZ rotation (radians).
    pub offset_ang: [f32; 3],
    /// Female-body offset (weapon row set B, `+0x80`); `None` = same as `offset_pos`. NATIVE
    /// `FUN_00ccab90` (weapon vfunc +0x1c0, args row / hand `player+0x3b70` / female
    /// `player+0x3b6c`): pos = row[0x60 + 0x10*(left + 2*female)], and females also scale the
    /// weapon ×0.9 ([`FEMALE_WEAPON_SCALE`]) — the scale applies to the weapon only, never to this
    /// offset. `player+0x3b6c = 1` for Helena/Sherry/Ada (`FUN_00acedb0`).
    pub female_pos: Option<[f32; 3]>,
}

/// Weapon scale on female bodies (`0x1734744`, `FUN_00ccab90`; male = 1.0 `0x1510398`).
pub const FEMALE_WEAPON_SCALE: f32 = 0.9;

/// Bodies the exe flags female (`player+0x3b6c`): Helena, Sherry, Ada.
pub fn female_body(chara: &str) -> bool { matches!(chara, "pl0100" | "pl0500" | "pl0600") }

impl WeaponMount {
    pub const RIGHT_HAND: Self = Self { joint: 9, offset_pos: [0.0; 3], offset_ang: [0.0; 3], female_pos: None };
    pub const LEFT_HAND: Self = Self { joint: 14, offset_pos: [0.0; 3], offset_ang: [0.0; 3], female_pos: None };
    /// NATIVE row mount: set A (male) and set B (female) right-hand offsets.
    pub const fn native(male: [f32; 3], female: [f32; 3]) -> Self {
        Self { offset_pos: male, female_pos: Some(female), ..Self::RIGHT_HAND }
    }
    /// Offset and uniform scale for a male/female body.
    pub fn for_body(&self, female: bool) -> ([f32; 3], f32) {
        match (female, self.female_pos) {
            (true, Some(p)) => (p, FEMALE_WEAPON_SCALE),
            _ => (self.offset_pos, 1.0),
        }
    }
}

/// One weapon or held prop. `id` is the archive number (`1012` → `uWp1012`, `300` → `uIt0300`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponDef {
    pub id: u16,
    /// Display name (`mes_item_eng.gmd`).
    pub name: &'static str,
    /// Player bank prefixes stacked over `PlayerBase` `Bh`, lowest priority first (generic carry
    /// before model-specific). Only banks present in the weapon's own archive.
    pub stance: &'static [&'static str],
    /// Cell in `Game.arc` `data/id/cockpit/itemicon_BM_NOMIP.tex` (1024² BC3, 10×10 grid of
    /// 102.4 px). NATIVE: the exe's `FUN_009af7f0` weapon-kind UV table at `0x0175a778`
    /// (kind `0x101..` = `uWp1010..`, see `UI_SYSTEM.md` §HUD ring); herbs from table `0x0175a938`.
    pub icon: Option<u16>,
    /// Default hand shapes (right, left) while held — the ids LMT track 250 selects (`2`/`3`
    /// handgun grip/support, `12`/`13` long-gun grip/support, `6`/`7` Hydra, `16` grenade, `1`
    /// relaxed). Used when the playing clip says "keep" (`-2`). NATIVE: `FUN_00a66f10` reads
    /// pair table `0x176ca68` (8-byte (right, left) entries) at the weapon row's +0x54 hand type
    /// (`FUN_00e0f780` arg 22); see `WEAPONS.md` "Hand shapes".
    pub hands: [i8; 2],
    /// Socket joint + offset the weapon rig is attached with.
    pub mount: WeaponMount,
}

const HANDGUN_MOUNT: WeaponMount = WeaponMount::native([-13.968, -2.332, 6.857], [-12.587, -1.72, 5.512]);
const SHOTGUN_MOUNT: WeaponMount = WeaponMount::native([-33.69, -2.258, 9.536], [-30.677, -2.187, 8.456]);

/// Known weapons. Bank lists are read from each `uWp*.arc` (BH6 data); names from the archive
/// family + model renders. Extend as more archives are unpacked.
pub const WEAPONS: &[WeaponDef] = &[
    // Mounts: NATIVE weapon rows (0x180d0b0 + (kind&0xff)*400, built by FUN_014c0fe0, kind 0x101 =
    // 1010 ...), set A +0x60 / set B +0x80. 1012/1020 set A also matched trace weapon-grip
    // 2026-10-17 (Leon). Handgun-class rows share one pool entry, shotgun-class rows another.
    WeaponDef { id: 1010, name: "Nine-Oh-Nine", stance: &["Bh"], icon: Some(12), hands: [2, 3], mount: HANDGUN_MOUNT },
    WeaponDef { id: 1011, name: "Picador", stance: &["Hg"], icon: Some(13), hands: [2, 3], mount: HANDGUN_MOUNT },
    // Also carries `TgA/TgB` (twin-gun / dual-wield set) — not stacked by default.
    WeaponDef { id: 1012, name: "Wing Shooter", stance: &["Hg"], icon: Some(46), hands: [2, 3], mount: HANDGUN_MOUNT },
    WeaponDef { id: 1020, name: "Shotgun", stance: &["Ar", "Sp"], icon: Some(41), hands: [12, 13], mount: SHOTGUN_MOUNT },
    WeaponDef { id: 1021, name: "Assault Shotgun", stance: &["Ar", "Ss"], icon: Some(42), hands: [12, 13], mount: SHOTGUN_MOUNT },
    WeaponDef { id: 1022, name: "Hydra", stance: &["Ar", "Sh"], icon: Some(43), hands: [6, 7], mount: WeaponMount::native([-30.85, -2.072, 5.91], [-27.69, -1.73, 5.36]) },
    // 0x112 grenade launcher: row cooldown 1.0, hand type 6 → (12,13), mounts NATIVE (unicorn run of
    // FUN_014c0fe0, 2026 sweep).
    WeaponDef { id: 1080, name: "Grenade Launcher", stance: &["Ar", "Gl"], icon: Some(23), hands: [12, 13], mount: WeaponMount::native([-20.1, -2.2, 9.5], [-19.7, -2.2, 8.25]) },
    WeaponDef { id: 1030, name: "Lightning Hawk", stance: &["Hg", "Ma"], icon: Some(40), hands: [2, 3], mount: HANDGUN_MOUNT },
    WeaponDef { id: 1031, name: "Elephant Killer", stance: &["Hg", "Mr"], icon: Some(22), hands: [2, 3], mount: WeaponMount::native([-18.6, -2.0, 6.4], [-16.74, -1.8, 5.76]) },
    // 1090's local +Y axis maps to the hand's -X finger axis; align their bounds at the palm.
    WeaponDef {
        id: 1090, name: "Hand Grenade", stance: &["Bo"], icon: Some(27), hands: [16, 1],
        mount: WeaponMount {
            offset_pos: [-6.0, 0.0, 0.0],
            offset_ang: [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            ..WeaponMount::RIGHT_HAND
        },
    },
    // Held First Aid Spray (`uWp1173`). Its local +Y body axis aligns with the right-hand fingers
    // under the same +90° Z rotation; AABB-centering gives a provisional mount translation only.
    WeaponDef {
        id: 1173, name: "First Aid Spray", stance: &["Kn"], icon: Some(71), hands: [16, 1],
        mount: WeaponMount {
            offset_pos: [-5.8, 0.2, 0.0],
            offset_ang: [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            ..WeaponMount::RIGHT_HAND
        },
    },
    // Rigid pickup props (`uIt0300/uIt0301`) have no skeleton or stance bank. Place the base of
    // their long local +Y axis at the palm and align it with the fingers; offsets are estimates.
    WeaponDef {
        id: 300, name: "Green Herb", stance: &[], icon: Some(10), hands: [16, 1],
        mount: WeaponMount {
            offset_pos: [-9.0, -2.0, -0.5],
            offset_ang: [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            ..WeaponMount::RIGHT_HAND
        },
    },
    WeaponDef {
        id: 301, name: "Red Herb", stance: &[], icon: Some(11), hands: [16, 1],
        mount: WeaponMount {
            offset_pos: [-9.0, -2.0, -0.5],
            offset_ang: [0.0, 0.0, std::f32::consts::FRAC_PI_2],
            ..WeaponMount::RIGHT_HAND
        },
    },
];

/// Two-handed weapons whose support hand belongs on a separately skinned forend part:
/// `(weapon id, weapon bone id)`. The finger-grip solver aims the left (support, ids 40–55)
/// fingertips only at triangles skinned to that bone and the right hand at the rest
/// (`grip::GripMesh::zone`). Probe results (`examples/probe_forend.rs`): bone id 1 is the forend
/// on 1020 (358 tris), 1021 (278 tris), and 1022 (1720 tris); its extents lie forward of the
/// receiver in each weapon-root frame.
pub const FOREND_BONES: &[(u16, u16)] = &[(1020, 1), (1021, 1), (1022, 1)];

pub fn forend_bone(weapon_id: u16) -> Option<u16> {
    FOREND_BONES.iter().find(|(w, _)| *w == weapon_id).map(|(_, b)| *b)
}

/// Weapons whose hands use the game's native pre-posed hand-shape *meshes* instead of the
/// mesh-aware finger solver: `FUN_00a66f10` shows body part `0x176c908/0x176c960[shape]` and hides
/// the finger-boned hand (viewer: `HAND_SHAPE_PART` in `examples/play.rs`). Hydra (1022) shapes
/// (6, 7) → parts 40 / 43, at the native wrist (no `SUPPORT_GRIPS` refit). Never replace the
/// support hand with relaxed shape 1 (open, splayed — wrong), never use part 41 (left trigger
/// twin), see docs/WEAPONS.md "Hydra support hand — DO NOT". Override: `GRIP_IK_OFF=<ids|none>`.
pub const GRIP_IK_OFF: &[u16] = &[1022];

pub fn grip_ik_off(weapon_id: u16) -> bool {
    std::env::var("GRIP_IK_OFF").ok().map_or_else(
        || GRIP_IK_OFF.contains(&weapon_id),
        |v| v.split(',').filter_map(|s| s.trim().parse::<u16>().ok()).any(|x| x == weapon_id),
    )
}

/// How a held weapon's support (left) hand reaches its forend. Two layers, both optional, applied
/// after the motion layers are blended and before hand/weapon transforms are published:
///
/// 1. **Procedural anchor** (`anchor_offset`, ours): add this bone-3-frame offset (cm) to the
///    effective left wrist from the fully composed pose, then re-solve arm IK. This preserves the
///    current stance/action overlays and their fades instead of re-sampling a possibly stale clip.
/// 2. **Native attach** (`native_attach`, the game's): layer-2 track 253 (`uCnsLimbIK`, usage-2.x
///    weight) blends the hand onto the authored forend transform — off at weight 0 (all Bank A
///    stance clips), locked at weight 1 (e.g. BhB/ArB 83). Applied last, so where the data asks
///    for it the native transform wins over the anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupportGrip {
    pub native_attach: bool,
    pub anchor_offset: Option<[f32; 3]>,
}

impl SupportGrip {
    /// Unlisted weapons: native behaviour only.
    pub const NATIVE: Self = Self { native_attach: true, anchor_offset: None };
}

/// Per-weapon [`SupportGrip`] overrides (modding hook: add a row to refit a support hand).
///
/// Empty on purpose. 1022 Hydra used to pull the wrist `[-2.75, 0.25, 1.0]` so the finger solver
/// could wrap the forend; the game instead keeps the native wrist and swaps in pre-posed part 43,
/// which only fits at that wrist (with the refit it floats open beside the forend). 1020's old
/// `[0,-2,0]` anchor was cosmetic and was removed once the native mount was traced.
pub const SUPPORT_GRIPS: &[(u16, SupportGrip)] = &[];

/// Native `uCnsLimbIK` support-wrist local offset from `BH6.exe` (`FUN_00a73bb0` reading
/// `FUN_014c0fe0` weapon table row `+0x120` male / `+0x130` female into `player+0x3e90` left and
/// `(-x, y, z)` into `player+0x3cb0` right; applied in `FUN_0063dd80` as
/// `wrist_mat.transform_point3(offset * ramp)` with the 15-frame ramp `FUN_00648090` `+0x144 * 1/15`).
///
/// - `1022` Hydra (row 6 / `0x106`): male `[3.10, 4.90, 0.23]`, female `[2.80, 4.60, 0.17]` cm.
/// - `1010/1011/1012/1020/1021/1030/1031/1080`: zero in `FUN_014c0fe0`.
pub fn native_limb_ik_offset(weapon_id: u16, female: bool) -> Option<[f32; 3]> {
    match (weapon_id, female) {
        (1022, false) => Some([3.10, 4.90, 0.23]),
        (1022, true) => Some([2.80, 4.60, 0.17]),
        _ => None,
    }
}

/// Legacy traced j9-space hold (superseded by [`native_limb_ik_offset`] from `FUN_00a73bb0` /
/// `FUN_0063dd80`, kept for reference).
pub const NATIVE_SUPPORT_HOLDS: &[(u16, bool, [f32; 3], [f32; 4])] =
    &[(1022, true, [-35.98, -7.00, 0.91], [-0.3458, -0.4500, 0.7871, 0.2418])];

pub fn native_support_hold(weapon_id: u16, female: bool) -> Option<([f32; 3], [f32; 4])> {
    NATIVE_SUPPORT_HOLDS.iter().find(|r| r.0 == weapon_id && r.1 == female).map(|r| (r.2, r.3))
}

pub fn support_grip(weapon_id: u16) -> SupportGrip {
    SUPPORT_GRIPS.iter().find(|(w, _)| *w == weapon_id).map_or(SupportGrip::NATIVE, |(_, g)| *g)
}

pub fn weapon(id: u16) -> Option<&'static WeaponDef> {
    WEAPONS.iter().find(|w| w.id == id)
}

/// Native fire parameters from the static weapon table (`FUN_014c0fe0`, 400-byte rows at
/// 0x180d0b0, row = kind & 0xff): `(magazine, cooldown_s, tap_bypass)`.
/// - `cooldown_s` = row +0x18, set into player+0x4f4c per shot (`FUN_00a50f90`); 1012 0.5 s and
///   1020 ~1.2 s held-refire confirmed by traces gunfire 20261025-165956 / -172455. Hydra 0.6 s
///   read statically: the row-6 fill at `0x014c2c77` (`MOV ECX,0x180da10; CALL 0x00e0f780`) passes
///   arg6 from `0x01511320` = 0x3F19999A = 0.6f.
/// - `tap_bypass`: kind in `FUN_00ab6710`'s list (0x101/0x102/0x103/0x106/...) fires on a fresh
///   press (uPlIntel+0xf29) regardless of cooldown — kind 0x106 (Hydra) is in that list.
/// - `magazine` = live capacity, inventory +0x10 (`FUN_00d7f740`): 1012 = 18, 1020 = 8 per trace.
///   Others [INFERRED] from table row +0x04 (which is 36 for 1012, so not the capacity itself).
pub fn fire_stats(id: u16) -> Option<(u16, f32, bool)> {
    Some(match id {
        1010 => (15, 0.5, true),
        1011 => (16, 0.6, true),
        1012 => (18, 0.5, true),
        1020 => (8, 1.2, false),
        1021 => (7, 0.8, false),
        1022 => (3, 0.6, true),
        // Single-shot breech; 1.0 s = row +0x18.
        1080 => (1, 1.0, false),
        1030 => (7, 0.8, false),
        1031 => (5, 1.2, false),
        _ => return None,
    })
}

/// Reserve ammo item kind a firearm reloads from (native inventory stack +6, consumed by
/// `FUN_00a523d0`) and its starting count. Trace reload 20261025-174503 (Leon, Mercenaries):
/// 0x201 handgun rounds 50 (stack cap 150) feed 1012; 0x202 shells 8 (cap 40) feed 1020.
/// Kinds are NATIVE (`FUN_00574e90` weapon→ammo kind, Sweep 105): 1010/1011/1012 → 0x201,
/// 1020/1021 → 0x202, 1022 Hydra → 0x20e (its own shell stack), 1030 → 0x206, 1031 → 0x207.
/// Starting counts other than the traced two are [INFERRED]; magnum counts unknown -> `None`.
pub fn ammo_item(id: u16) -> Option<(u16, u16)> {
    match id {
        1010 | 1011 | 1012 => Some((0x201, 50)),
        1020 | 1021 => Some((0x202, 8)),
        // Hydra shells 30: Mercenaries kit table 0x1797530 (Helena row 2, item 0x20e count 0x1e).
        1022 => Some((0x20e, 30)),
        // Grenade Launcher explosive/acid rounds 12: Mercenaries kit table 0x1797530 (Helena row 2, 0x00c01112).
        1080 => Some((0x209, 12)),
        1030 => Some((0x206, 7)),
        1031 => Some((0x207, 10)),
        _ => None,
    }
}

impl WeaponDef {
    /// Unpacked archive directory under the extracted-assets root.
    pub fn arc_dir(&self, root: &Path) -> PathBuf {
        if self.id == 300 || self.id == 301 { root.join(format!("uIt{:04}", self.id)) }
        else { root.join(format!("uWp{}", self.id)) }
    }
    pub fn model_path(&self, root: &Path) -> PathBuf {
        if self.id == 300 || self.id == 301 {
            self.arc_dir(root).join(format!("data/chara/it/it{0:04}/model/it{0:04}.mod", self.id))
        } else {
            self.arc_dir(root).join(format!("data/chara/wp/wp{0}/model/wp{0}.mod", self.id))
        }
    }
    /// The weapon's own action bank `wp<id>AcA.lmt` (slide/hammer/pump/magazine motions; block 0 =
    /// ready/idle, 2 = fire — `cWpAction_wp_act_fire` init 0xe4b9f0 plays motion 2). Firearms only.
    /// Variants ship their family's bank (`uWp1011` Picador → `wp1010/motsoft/wp1010AcA.lmt`,
    /// like `ready1010`), so the own id is tried first, then any `wp*/motsoft/wp*AcA.lmt` in the archive.
    pub fn action_bank_path(&self, root: &Path) -> PathBuf {
        let own = self.arc_dir(root).join(format!("soft/chara/wp/wp{0}/motsoft/wp{0}AcA.lmt", self.id));
        if own.exists() {
            return own;
        }
        let mut v: Vec<PathBuf> = std::fs::read_dir(self.arc_dir(root).join("soft/chara/wp"))
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let dir = e.ok()?.file_name().into_string().ok()?;
                let p = self.arc_dir(root).join(format!("soft/chara/wp/{dir}/motsoft/{dir}AcA.lmt"));
                p.exists().then_some(p)
            })
            .collect();
        v.sort();
        v.into_iter().next().unwrap_or(own)
    }
    /// The weapon's ready resource (`soft/chara/pl/<chara>/readyNNNN.UNK#14EA8095`, joint
    /// constraint groups `normal-U`/`-D` etc. driven by aim pitch). Archives name it after the
    /// family (`uWp1020` ships `ready1010`), so the directory is scanned.
    pub fn ready_path(&self, root: &Path, chara: &str) -> Option<PathBuf> {
        let dir = self.arc_dir(root).join(format!("soft/chara/pl/{chara}"));
        let mut v: Vec<PathBuf> = std::fs::read_dir(dir).ok()?.filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("ready") && n.ends_with(".UNK#14EA8095")))
            .collect();
        v.sort();
        v.into_iter().next()
    }
    /// `pl0000<prefix><A|B>.lmt` inside the weapon archive (`chara` e.g. `pl0000`).
    pub fn bank_path(&self, root: &Path, chara: &str, prefix: &str, set: char) -> PathBuf {
        self.arc_dir(root).join(format!("soft/chara/pl/{chara}/motsoft/{chara}{prefix}{set}.lmt"))
    }
}

/// Native Mercenaries utility/consumable item kinds (`BH6.exe 0x1797450`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UtilityKind {
    /// `0x113` Hand Grenade (`itemicon` cell 27)
    HandGrenade,
    /// `0x114` Incendiary Grenade (`itemicon` cell 29)
    IncendiaryGrenade,
    /// `0x115` Flash Grenade (`itemicon` cell 28)
    FlashGrenade,
    /// `0x116` Remote Bomb (`itemicon` cell 30)
    RemoteBomb,
    /// `0x120` First Aid Spray (`itemicon` cell 71)
    FirstAidSpray,
}

impl UtilityKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::HandGrenade => "HAND GRENADE",
            Self::IncendiaryGrenade => "INCENDIARY",
            Self::FlashGrenade => "FLASH GRENADE",
            Self::RemoteBomb => "REMOTE BOMB",
            Self::FirstAidSpray => "FIRST AID SPRAY",
        }
    }
    pub const fn icon_cell(self) -> u16 {
        match self {
            Self::HandGrenade => 27,
            Self::IncendiaryGrenade => 29,
            Self::FlashGrenade => 28,
            Self::RemoteBomb => 30,
            Self::FirstAidSpray => 71,
        }
    }
}

/// Complete Mercenaries character/costume kit extracted from `BH6.exe 0x1797450` (0x70-byte
/// records keyed by `costume << 8 | chara`), plus clean support for custom loadouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MercenariesKit {
    pub char_id: u8,
    pub costume: u8,
    pub weapons: &'static [u16],
    pub tablets: u8,
    pub utilities: &'static [(UtilityKind, u8)],
}

/// Native default (`cos = 0`) Mercenaries kits verified directly from `BH6.exe 0x1797450`.
pub const MERCENARIES_KITS: &[MercenariesKit] = &[
    // Row 0 (`0x1797450`): Leon Default — Wing Shooter (18+50), Shotgun (8+8), 8 Tablets, 4 Remote Bombs.
    MercenariesKit {
        char_id: 0, costume: 0,
        weapons: &[1012, 1020],
        tablets: 8,
        utilities: &[(UtilityKind::RemoteBomb, 4)],
    },
    // Row 2 (`0x1797530`): Helena Default — Picador (16+50), Hydra (3+30), Grenade Launcher (1+12), 6 Tablets.
    MercenariesKit {
        char_id: 1, costume: 0,
        weapons: &[1011, 1022, 1080],
        tablets: 6,
        utilities: &[],
    },
    // Row 4 (`0x1797610`): Chris Default — Assault Rifle, Lightning Hawk, 3 Hand Grenades.
    MercenariesKit {
        char_id: 2, costume: 0,
        weapons: &[1030, 1010],
        tablets: 0,
        utilities: &[(UtilityKind::HandGrenade, 3)],
    },
    // Row 6 (`0x17976f0`): Piers Default — 1 First Aid Spray, 3 Remote Bombs.
    MercenariesKit {
        char_id: 3, costume: 0,
        weapons: &[1010, 1020],
        tablets: 0,
        utilities: &[(UtilityKind::FirstAidSpray, 1), (UtilityKind::RemoteBomb, 3)],
    },
    // Row 8 (`0x17977d0`): Jake Default — Nine-Oh-Nine, Elephant Killer, 10 Tablets, 2 Flash Grenades.
    MercenariesKit {
        char_id: 4, costume: 0,
        weapons: &[1010, 1031],
        tablets: 10,
        utilities: &[(UtilityKind::FlashGrenade, 2)],
    },
    // Row 10 (`0x17978b0`): Sherry Default — Lightning Hawk, 1 First Aid Spray, 2 Green+Green Herbs (6 tablets equiv).
    MercenariesKit {
        char_id: 5, costume: 0,
        weapons: &[1030, 1010],
        tablets: 6,
        utilities: &[(UtilityKind::FirstAidSpray, 1)],
    },
    // Row 12 (`0x1797990`): Ada Default — 8 Tablets, 3 Incendiary Grenades.
    MercenariesKit {
        char_id: 6, costume: 0,
        weapons: &[1011, 1020],
        tablets: 8,
        utilities: &[(UtilityKind::IncendiaryGrenade, 3)],
    },
    // Row 15 (`0x1797ae0`): Agent Default — Nine-Oh-Nine, 4 Tablets, 5 Remote Bombs, 2 First Aid Sprays.
    MercenariesKit {
        char_id: 7, costume: 0,
        weapons: &[1010, 1020],
        tablets: 4,
        utilities: &[(UtilityKind::RemoteBomb, 5), (UtilityKind::FirstAidSpray, 2)],
    },
];

/// Look up the native Mercenaries kit for `(char_id, costume)` (falls back to `costume = 0`, then Leon).
pub fn mercenaries_kit(char_id: u8, costume: u8) -> &'static MercenariesKit {
    MERCENARIES_KITS
        .iter()
        .find(|k| k.char_id == char_id && k.costume == costume)
        .or_else(|| MERCENARIES_KITS.iter().find(|k| k.char_id == char_id && k.costume == 0))
        .unwrap_or(&MERCENARIES_KITS[0])
}

/// Default weapon list per costume archive (`uPl00LeonUsa` → `("pl0000", "LeonUsa")`), main
/// weapons in selection order. NATIVE: Mercenaries kit table `0x1797450` (0x70-byte records keyed
/// `costume<<8 | chara`, 7 (kind, loaded) weapon slots; kind 0x101 = uWp1010 … 0x112 = uWp1080).
/// Leon 0x0000: 0x103, 0x104. Helena 0x0001: 0x102, 0x106, 0x1112 (GL; top nibble = round mode).
pub const COSTUME_LOADOUTS: &[(&str, &str, &[u16])] = &[
    ("pl0000", "LeonUsa", &[1012, 1020]),
    ("pl0100", "HelenaUsa", &[1011, 1022, 1080]),
];

/// The costume's default loadout (coupled, like the game). Unknown costume → Wing Shooter only.
pub fn costume_loadout(chara: &str, costume: &str) -> Loadout {
    let ids = COSTUME_LOADOUTS.iter().find(|(c, k, _)| *c == chara && *k == costume).map_or(&[1012u16][..], |e| e.2);
    Loadout::new(ids.to_vec())
}

/// The carried weapons and which one is in hand. RE6 has no holster slot: the selected main
/// weapon is always held (lowered when not aiming); hand-to-hand is not a selection.
#[derive(Debug, Clone, PartialEq)]
pub struct Loadout {
    pub weapons: Vec<u16>,
    pub current: usize,
    /// Slot 3 in the spec: hands empty even while weapons are carried. When set, [`active`]
    /// reports `None` so IK/stance/attach fall back to the unarmed base moveset.
    pub unarmed: bool,
}

impl Loadout {
    pub fn new(weapons: Vec<u16>) -> Loadout {
        Loadout { weapons, current: 0, unarmed: false }
    }
    /// Parse `"1012,1020"` / `"uWp1012 wp1020"`; `None` if no id parses.
    pub fn parse(s: &str) -> Option<Loadout> {
        let ids: Vec<u16> = s
            .split([',', ' ', ';'])
            .filter_map(|t| t.trim().trim_start_matches(|c: char| c.is_ascii_alphabetic()).parse().ok())
            .collect();
        (!ids.is_empty()).then(|| Loadout::new(ids))
    }
    pub fn active(&self) -> Option<u16> {
        if self.unarmed { return None }
        self.weapons.get(self.current).copied()
    }
    /// Select weapon slot `i` (clears unarmed). Returns true if it names a real weapon and the
    /// selection actually changed.
    pub fn select(&mut self, i: usize) -> bool {
        if i >= self.weapons.len() { return false }
        let changed = self.unarmed || self.current != i;
        self.current = i;
        self.unarmed = false;
        changed
    }
    /// Go to the unarmed slot (hands empty). Returns true if it changed anything.
    pub fn set_unarmed(&mut self) -> bool {
        let changed = !self.unarmed;
        self.unarmed = true;
        changed
    }
    /// `NEXT_WEAPON` / `PREV_WEAPON`: step the selection ring (wraps), clearing unarmed. Returns
    /// true if changed.
    pub fn cycle(&mut self, step: i32) -> bool {
        let n = self.weapons.len() as i32;
        if n == 0 { return false }
        if self.unarmed { self.unarmed = false; return true }
        if n < 2 { return false }
        self.current = (self.current as i32 + step).rem_euclid(n) as usize;
        true
    }
}

/// Which bank set: `A` (locomotion / loops) or `B` (transitions: dash start/stop/turn, …).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankSet { A, B }

/// Native motion id `(LMT slot << 8) | clip` as passed to uPlayer playMotion `FUN_00a57490`
/// (ANIMATION_FORMAT.md §7.6). Slot 0 = weapon stance bank A (falls back to `BhA`), slot 1 = bank B
/// (falls back to `BhB`); other slots are fixed banks (4 CoA, 5 AcA, 6 DmA, 7 InA, …). The quick-shot
/// table (`0x178e1a8[..] | 0x100`) is the proof: 466/468/470 = slot 1 clips 210/212/214, which exist
/// only in the `ArB`/`SpB` stance banks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MotionId(pub u16);

impl MotionId {
    pub const fn new(bank: BankSet, clip: u8) -> Self {
        MotionId(match bank { BankSet::A => 0, BankSet::B => 0x100 } | clip as u16)
    }
    pub const fn slot(self) -> u8 { ((self.0 >> 8) & 0xf) as u8 }
    pub const fn clip(self) -> usize { (self.0 & 0xff) as usize }
    /// Stance bank set for slots 0/1; `None` for the fixed banks.
    pub const fn bank(self) -> Option<BankSet> {
        match self.slot() { 0 => Some(BankSet::A), 1 => Some(BankSet::B), _ => None }
    }
}

impl std::fmt::Display for MotionId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.bank() {
            Some(b) => write!(f, "{b:?}{}", self.clip()),
            None => write!(f, "slot{}:{}", self.slot(), self.clip()),
        }
    }
}

/// A character's motion banks with a weapon's stance overlays stacked on top.
#[derive(Debug, Clone, Default)]
pub struct Moveset {
    /// Lowest priority first.
    pub a: Vec<Lmt>,
    pub b: Vec<Lmt>,
}

impl Moveset {
    /// Clip `id` (even id; its odd upper-body partner is merged): each half comes from the
    /// highest-priority bank that authors it, so a weapon bank re-poses the arms over base legs.
    pub fn clip(&self, set: BankSet, id: usize) -> Option<AnimBlock> {
        let banks = match set { BankSet::A => &self.a, BankSet::B => &self.b };
        let find = |id: usize| banks.iter().rev().find_map(|l| l.blocks.iter().find(|b| b.id == id && !b.tracks.is_empty()));
        let lower = find(id & !1);
        let upper = find(id | 1);
        let mut out = lower.or(upper)?.clone();
        out.id = id & !1;
        if let (Some(_), Some(up)) = (lower, upper) {
            let have: Vec<_> = out.tracks.iter().map(|t| (t.bone_id, t.usage)).collect();
            out.tracks.extend(up.tracks.iter().filter(|t| !have.contains(&(t.bone_id, t.usage))).cloned());
            out.bone_count += up.bone_count;
        }
        Some(out)
    }

    /// Upper-body sibling only, for native layer-2 actions over the current lower-body gait.
    ///
    /// Keeps the pelvis (LMT joint 1, usage 0): in the player banks only the ODD half authors it
    /// (lower halves key root translation + legs), so it is upper-layer data. Prone 165 keys it at
    /// ~-74° (lying on the back); stripping it bent the 428 scoot torso ~65° forward over an
    /// upright pelvis (native 428 = L0 174 + L2 165, trace 20261017-200257).
    pub fn upper_clip(&self, set: BankSet, id: usize) -> Option<AnimBlock> {
        let upper_id = id | 1;
        let banks = match set { BankSet::A => &self.a, BankSet::B => &self.b };
        let mut upper = banks
            .iter()
            .rev()
            .find_map(|l| l.blocks.iter().find(|b| b.id == upper_id && !b.tracks.is_empty()))
            .cloned()?;
        upper.tracks.retain(|t| t.bone_id != 255);
        Some(upper)
    }

    /// Upper-body (layer-2) block of a native motion id; `None` for non-stance slots.
    pub fn upper_motion(&self, m: MotionId) -> Option<AnimBlock> {
        self.upper_clip(m.bank()?, m.clip())
    }

    /// Block `id` exactly as authored, without the even/odd lower+upper merge of [`Self::clip`].
    /// The native weapon-change pose is one such lone odd block (215) played on layer 4 over the
    /// stance layers, so its tracks must not be mixed with block 214. Frame-less blocks are skipped:
    /// `pl0000HgA` authors a zero-frame 215 and `pl0000HgB` has none, which is why a swap to the
    /// handgun falls back to the base `BhA`/`BhB` copy (`FUN_00a459d0`'s slot-8/9 retry).
    pub fn raw_block(&self, set: BankSet, id: usize) -> Option<AnimBlock> {
        let banks = match set { BankSet::A => &self.a, BankSet::B => &self.b };
        banks
            .iter()
            .rev()
            .find_map(|l| l.blocks.iter().find(|b| b.id == id && b.frame_count > 1))
            .cloned()
    }

    /// Base banks (`PlayerBase/soft/chara/<chara>/motsoft/<chara>BhA/B.lmt`) plus `w`'s stance
    /// overlays. Missing overlay files are skipped (returned as warnings).
    pub fn load(root: &Path, chara: &str, w: Option<&WeaponDef>) -> Result<(Moveset, Vec<String>), String> {
        let read = |p: &Path| -> Result<Lmt, String> {
            Lmt::parse(&std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?).map_err(|e| format!("{}: {e:?}", p.display()))
        };
        let base = root.join(format!("PlayerBase/soft/chara/pl/{chara}/motsoft"));
        let mut m = Moveset { a: vec![read(&base.join(format!("{chara}BhA.lmt")))?], b: vec![read(&base.join(format!("{chara}BhB.lmt")))?] };
        let mut warn = Vec::new();
        for prefix in w.map_or(&[][..], |w| w.stance) {
            for (set, banks) in [('A', &mut m.a), ('B', &mut m.b)] {
                let p = w.unwrap().bank_path(root, chara, prefix, set);
                if !p.exists() {
                    if set == 'A' { warn.push(format!("missing {}", p.display())) }
                    // Keep `a`/`b` positionally aligned with `w.stance`: `upper_slot_bank` indexes
                    // them (slots 0/1 -> [1], 2/3 -> [2]) and `uWp1030` ships `MaA` with no `MaB`.
                    // An empty bank authors nothing, so slot resolution falls through `[s+2, s, s+8]`
                    // exactly like native `FUN_00a459d0`'s "does this bank author the clip" test.
                    banks.push(Lmt { version: 0, blocks: Vec::new() });
                    continue;
                }
                banks.push(read(&p)?);
            }
        }
        Ok((m, warn))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn female_mount_is_a_raw_table_row_not_a_scaled_one() {
        // The 0.9 female scale belongs to the weapon transform, not to the offset: guard against the
        // tempting wrong fix of pre-dividing `female_pos` by 0.9 to compensate a scaled translation.
        let (pos, scale) = HANDGUN_MOUNT.for_body(true);
        assert_eq!(pos, [-12.587, -1.72, 5.512]);
        assert_eq!(scale, FEMALE_WEAPON_SCALE);
        assert_eq!(HANDGUN_MOUNT.for_body(false), ([-13.968, -2.332, 6.857], 1.0));
    }

    #[test]
    fn raw_block_skips_empty_swap_clips_so_the_base_copy_wins() {
        // `pl0000HgA` block 215 is a zero-frame placeholder and `pl0000HgB` has none; the base BhA/BhB
        // copy is what the game plays (FUN_00a459d0 slot-8/9 retry). Guard the frame/track filter.
        let block = |id: usize, frames: u32, tracks: usize| crate::lmt::AnimBlock {
            id,
            bone_count: tracks as u32,
            frame_count: frames,
            loop_frame: -1,
            tracks: Vec::new(),
            camera: None,
            upper_camera: None,
            events0: Vec::new(),
        };
        let stance = Moveset {
            a: vec![crate::lmt::Lmt { version: 0, blocks: vec![block(215, 0, 0), block(214, 30, 3)] }],
            b: Vec::new(),
        };
        let base = Moveset {
            a: vec![crate::lmt::Lmt { version: 0, blocks: vec![block(215, 51, 4)] }],
            b: Vec::new(),
        };
        assert!(stance.raw_block(BankSet::A, 215).is_none(), "zero-frame 215 must not be used");
        assert_eq!(base.raw_block(BankSet::A, 215).map(|b| b.frame_count), Some(51));
        // 214 is a different animation and must never be mixed into 215.
        assert_eq!(stance.raw_block(BankSet::A, 214).map(|b| b.frame_count), Some(30));
    }

    #[test]
    fn upper_clip_keeps_the_pelvis_track_and_drops_root_motion() {
        // Joint 1 is authored only by odd (upper) blocks; prone 165 needs it to lie on its back.
        let track = |bone_id: u8, usage: u8| crate::lmt::Track {
            bone_id,
            usage,
            buffer_type: 0,
            joint_type: 0,
            weight: 1.0,
            reference: [1.0, 0.0, 0.0, 0.0],
            frames: Vec::new(),
        };
        let block = crate::lmt::AnimBlock {
            id: 165,
            bone_count: 5,
            frame_count: 81,
            loop_frame: -1,
            tracks: vec![track(1, 0), track(2, 0), track(5, 0), track(8, 1), track(255, 2)],
            camera: None,
            upper_camera: None,
            events0: Vec::new(),
        };
        let m = Moveset { a: vec![crate::lmt::Lmt { version: 0, blocks: vec![block] }], b: Vec::new() };
        let upper = m.upper_clip(BankSet::A, 164).expect("block 165 via 164");
        let kept: Vec<(u8, u8)> = upper.tracks.iter().map(|t| (t.bone_id, t.usage)).collect();
        assert_eq!(kept, vec![(1, 0), (2, 0), (5, 0), (8, 1)]);
    }

    #[test]
    fn motion_id_decodes_slot_and_clip() {
        assert_eq!(MotionId(88).bank(), Some(BankSet::A));
        assert_eq!(MotionId(88).clip(), 88);
        let q = MotionId(466); // quick shot, kinds 0x104/0x109/0x10b default
        assert_eq!((q.bank(), q.clip()), (Some(BankSet::B), 210));
        assert_eq!(MotionId::new(BankSet::B, 83), MotionId(0x153));
        assert_eq!(MotionId(0x500).bank(), None);
        assert_eq!(MotionId(0x153).to_string(), "B83");
    }

    #[test]
    fn loadout_cycle_and_parse() {
        let mut l = costume_loadout("pl0000", "LeonUsa");
        assert_eq!(l.active(), Some(1012));
        assert!(l.cycle(1));
        assert_eq!(l.active(), Some(1020));
        l.cycle(1);
        assert_eq!(l.active(), Some(1012));
        l.cycle(-1);
        assert_eq!(l.active(), Some(1020));
        assert_eq!(Loadout::parse("uWp1010, wp1030").unwrap().weapons, vec![1010, 1030]);
        assert!(Loadout::parse("x").is_none());
        assert!(!Loadout::new(vec![1012]).cycle(1));
    }

    #[test]
    fn loadout_select_and_unarmed() {
        let mut l = Loadout::new(vec![1012, 1020]);
        assert!(l.select(1));
        assert_eq!(l.active(), Some(1020));
        assert!(!l.select(1)); // no change
        assert!(!l.select(5)); // out of range, ignored
        assert_eq!(l.current, 1);
        // Unarmed: slot 3 empties the hands but keeps the carried list.
        assert!(l.set_unarmed());
        assert!(l.unarmed && l.active().is_none());
        assert!(!l.set_unarmed()); // already unarmed
        // select re-arms.
        assert!(l.select(0));
        assert_eq!(l.active(), Some(1012));
        // cycle out of unarmed re-arms the current slot without stepping.
        l.set_unarmed();
        assert!(l.cycle(1));
        assert!(!l.unarmed);
        assert_eq!(l.active(), Some(1012));
        // Empty loadout: nothing to cycle, but unarmed is still reachable.
        let mut e = Loadout::new(vec![]);
        assert!(!e.cycle(1));
        assert!(e.set_unarmed());
        assert!(e.active().is_none());
    }

    #[test]
    fn hydra_native_support_hold_is_traced_and_female_only() {
        // Traced: j14 in the j9 frame, 745 idle/walk frames of Helena + Hydra (sd <= 0.8 cm).
        let (p, q) = native_support_hold(1022, true).expect("Helena Hydra hold");
        assert!((p[2] - 0.91).abs() < 0.01, "native idle z = 0.91, not the +5.8 clip value: {p:?}");
        assert!((p[0] + 35.98).abs() < 0.01);
        let norm = q.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-3, "unit quaternion");
        // Untraced body variants stay native-only, and no other weapon gets a hold.
        assert_eq!(native_support_hold(1022, false), None, "Leon Hydra untraced");
        assert_eq!(native_support_hold(1080, true), None, "viewer already matches GL native");
        assert_eq!(native_support_hold(1011, true), None);
    }

    #[test]
    fn support_grip_defaults_native() {
        assert_eq!(support_grip(1012), SupportGrip::NATIVE);
        assert_eq!(support_grip(1020), SupportGrip::NATIVE);
    }

    #[test]
    fn hydra_support_wrist_is_native() {
        // Part 43 (native support shape 7) only fits at the native wrist; a refit floats it open.
        assert_eq!(support_grip(1022), SupportGrip::NATIVE);
        assert_eq!(support_grip(1021), SupportGrip::NATIVE);
        assert_eq!(support_grip(1080), SupportGrip::NATIVE);
    }

    #[test]
    fn shotgun_forends_use_bone_one() {
        for id in [1020, 1021, 1022] {
            assert_eq!(forend_bone(id), Some(1));
        }
        assert_eq!(forend_bone(1012), None);
    }

    #[test]
    fn hydra_uses_native_hand_shape_parts() {
        assert!(GRIP_IK_OFF.contains(&1022));
        assert_eq!(weapon(1022).unwrap().hands, [6, 7], "exe pair table 0x176ca68[3]");
        assert!(!GRIP_IK_OFF.contains(&1080), "leave Helena's grenade launcher dynamic grip alone");
        assert!(!GRIP_IK_OFF.contains(&1011), "leave Helena's pistol dynamic grip alone");
    }

    #[test]
    fn weapon_paths() {
        let w = weapon(1020).unwrap();
        let r = Path::new("/x");
        assert_eq!(w.model_path(r), Path::new("/x/uWp1020/data/chara/wp/wp1020/model/wp1020.mod"));
        assert_eq!(w.bank_path(r, "pl0000", "Sp", 'A'), Path::new("/x/uWp1020/soft/chara/pl/pl0000/motsoft/pl0000SpA.lmt"));
        assert_eq!(weapon(300).unwrap().model_path(r), Path::new("/x/uIt0300/data/chara/it/it0300/model/it0300.mod"));
        assert_eq!(weapon(301).unwrap().model_path(r), Path::new("/x/uIt0301/data/chara/it/it0301/model/it0301.mod"));
    }

    /// `upper_slot_bank` indexes `a`/`b` by position in `w.stance`, so a prefix that ships only one
    /// set must not shift the banks after it: `uWp1030` has `MaA` and no `MaB`.
    #[test]
    fn stance_banks_stay_positionally_aligned_with_the_stance_list() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        if !root.join("uWp1030").exists() || !root.join("PlayerBase").exists() { return }
        for id in [1010, 1020, 1022, 1030, 1031, 1080] {
            let w = weapon(id).unwrap();
            let (m, _) = Moveset::load(&root, "pl0000", Some(w)).unwrap();
            assert_eq!(m.a.len(), 1 + w.stance.len(), "{id} A banks");
            assert_eq!(m.b.len(), 1 + w.stance.len(), "{id} B banks");
        }
        let (m, warn) = Moveset::load(&root, "pl0000", weapon(1030)).unwrap();
        assert!(warn.is_empty(), "{warn:?}");
        assert!(m.a.get(2).is_some_and(|l| !l.blocks.is_empty()), "MaA is a real bank");
        assert!(m.b.get(2).is_some_and(|l| l.blocks.is_empty()), "MaB is the empty placeholder");
        // The placeholder must never be reached while a real bank fills the slot.
        let (m, _) = Moveset::load(&root, "pl0000", weapon(1080)).unwrap();
        assert_eq!(m.b.get(2).map(|l| l.blocks.is_empty()), Some(false), "GlB present");
    }

    /// `Moveset::upper_clip` searches the stance banks last-first, so the **second** stance prefix
    /// wins when it authors the clip — native `FUN_00a459d0` resolves `s+2` before `s`. The grenade
    /// launcher proves it: `ArA` authors fire block 85 at 31 frames, `GlA` at 61, and the viewer gets
    /// the 61. The Lightning Hawk is the reverse case (its `Hg` stance authors no fire clip at all).
    #[test]
    fn fire_clip_resolves_through_the_last_stance_bank() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        if !root.join("uWp1080").exists() || !root.join("PlayerBase").exists() { return }
        let frames = |l: &crate::lmt::Lmt, id: usize| l.blocks.iter().find(|b| b.id == id).map(|b| b.frame_count);
        let (m, _) = Moveset::load(&root, "pl0000", weapon(1080)).unwrap();
        assert_eq!((frames(&m.a[1], 85), frames(&m.a[2], 85)), (Some(31), Some(61)), "ArA/GlA fire 85");
        assert_eq!(m.upper_clip(BankSet::A, 84).map(|b| b.frame_count), Some(61), "GlA wins over ArA");
        let (lh, _) = Moveset::load(&root, "pl0000", weapon(1030)).unwrap();
        assert_eq!(frames(&lh.a[1], 85), None, "HgA authors no fire clip");
        assert_eq!(lh.upper_clip(BankSet::A, 84).map(|b| b.frame_count), Some(47), "MaA supplies it");
    }

    /// Overlay stacking against the real banks (skipped when assets are not unpacked).
    #[test]
    fn stance_overlay_replaces_upper_body() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extracted_assets");
        if !root.join("uWp1020").exists() || !root.join("PlayerBase").exists() { return }
        let (base, _) = Moveset::load(&root, "pl0000", None).unwrap();
        let (sg, warn) = Moveset::load(&root, "pl0000", weapon(1020)).unwrap();
        assert!(warn.is_empty(), "{warn:?}");
        let (b, s) = (base.clip(BankSet::A, 0).unwrap(), sg.clip(BankSet::A, 0).unwrap());
        assert_eq!(b.tracks.len(), s.tracks.len());
        // Legs (even block) identical, arms (odd) from ArA.
        let leg = |c: &AnimBlock| c.tracks.iter().find(|t| t.bone_id == 16).map(|t| t.sample(10.0));
        let arm = |c: &AnimBlock| c.tracks.iter().find(|t| t.bone_id == 7).map(|t| t.sample(10.0));
        assert_eq!(leg(&b), leg(&s));
        assert_ne!(arm(&b), arm(&s));
        let upper = sg.upper_clip(BankSet::A, 0).unwrap();
        assert!(upper.tracks.iter().any(|t| t.bone_id == 7));
        assert!(!upper.tracks.iter().any(|t| t.bone_id == 16));
        for id in [83, 85, 87, 89, 91, 93, 147] {
            assert!(sg.upper_clip(BankSet::A, id - 1).is_some(), "upper sibling {id}");
        }
        let low_ready_upper = sg.upper_clip(BankSet::A, 82).unwrap();
        assert_eq!(low_ready_upper.id, 83);
        assert!(
            !low_ready_upper.tracks.iter().any(|t| t.bone_id == 255),
            "layer-2 sibling must omit root motion"
        );
        assert!(sg.clip(BankSet::B, 18).is_some(), "BhB dash start");
    }
}
