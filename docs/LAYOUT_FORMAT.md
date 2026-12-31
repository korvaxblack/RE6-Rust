# Stage layout (`.lot`) and the XFS container

> **Status:** [IMPLEMENTED] the generic XFS and layout decoder (`re6_archive/src/xfs.rs`, `lot.rs`) parse/validate layouts; [STATIC ANALYSIS ONLY] native engine behavior inferred from these structures is not implied by parser support.

`.lot` = `rLayout` (type hash `0x15302EF4`). It is an MT Framework **XFS** file: a reflection-
serialised object graph with its own class schema. Code: `re6_archive/src/xfs.rs` (generic),
`re6_archive/src/lot.rs` (layout view). Validated: **all 2,799 `.lot` files in `nativePC/arc/DX9`
parse with exact per-object size checks** (`examples/probe_lot.rs`). The generic reader also handles
XFS `0x80` resource references found in v15.10 stage-light files; see [STAGE_LIGHTING.md](STAGE_LIGHTING.md).

## XFS header

| off | type | meaning |
|-----|------|---------|
| 0x00 | char[4] | `XFS\0` |
| 0x04 | u16, u16 | version 15, 5 |
| 0x08 | u32 | 0x29 (unknown) |
| 0x10 | u32 | class-def count |
| 0x14 | u32 | def-region size; object data begins at `0x18 + size` |
| 0x18 | u32[count] | offsets (relative to 0x18) of each class def |

Class def: `u32 class_hash, u32 prop_count`, then `prop_count` × 24 B
`{u32 name_off (rel 0x18), u8 type, u8 attr, u16 size, 16 B runtime zeros}`. `attr & 0x20` marks
arrays. Def 0 is the root class (`0x15302EF4` = rLayout itself).

## Object data (packed, no alignment)

```
object = u16 tag, u16 id, [u32 byte_size (includes itself)], props…
         tag = def_index << 1 | 1 ; tag bit0 == 0 → null reference (4-byte header only)
prop   = u32 count, then count values
```

Scalars also carry a count (always 1). Value sizes by type: 1/2 class/classref → nested object;
3 bool (1); 4/8 u8/s8; 5/9 u16/s16; 6/0xA u32/s32; 7/0xB 64-bit; 0xC f32; 0xD f64;
0xE/0xF NUL-terminated string; 0x10–0x16 vector/quaternion (`size` bytes, vec3 = 16 incl. pad);
0x80 resource reference = u8 tag followed by NUL-terminated resource-type and path strings.

## rLayout schema

```
rLayout { mQuality:u32, mSetInfos:classref[] }
  cSetInfoUnit (0x6195AF10) { mID:s32, mInfoClass:string, mUnitClass:string, mpInfo:classref }
    cSetInfo* (InsModel 0x2ECAC50E, Em5000, Item, SmCover, …)
      { mName, mOrder, mPosition:vec3, mAngle:vec3 (Euler, radians), mScale:vec3, mFSM,
        mUserPos[], mUserS32[], mSetInfoFreeS32[], mSetInfoFreeF32[], mSetEmStatus, mEmStatus,
        MotionCalcOff, mLightGroup, mOverwriteLightGroup, mDrawMode, mOverwriteDrawMode,
        mbArchiveOnly, …class-specific }
```

`mInfoClass` names the placement class (e.g. `cSetInfoInsModel`, `cSetInfoEm5000`,
`cSetInfoSmCover`, `cSetInfoSmVLadder`), `mUnitClass` the package/unit (`uSM`, `uSm9000`, `uEm…`).
For `uSM` props the instance name `idNNN_smXXXX` carries the model id → package `uSmXXXX`,
model `data/chara/sm/smXXXX/model/smXXXX.mod` (`stage::find_sm_model`).

### `mOrder` = Euler order of `mAngle` ✅ (exe-confirmed)

`mOrder` (u32 in XFS, stored as u16 at cSetInfo+0x80) selects the rotation order. Chain in BH6.exe:

* `FUN_00e1ef60` — cSetInfo base property registration: +0x50 `mPosition`, +0x60 `mAngle`,
  +0x70 `mScale`, +0x80 `mOrder`, +0x84 `mSetInfoFreeS32`, +0x94 `mSetInfoFreeF32`,
  +0xa4 `mSetEmStatus`, +0xa8 `mEmStatus`, +0xad `MotionCalcOff`.
* `FUN_00e1fba0` — cSetInfo apply-to-unit: `unit+0x48 (u16) = mOrder`, `unit+0x50 = mPosition`,
  `FUN_00fa5880(unit, &mAngle)` → quaternion at `unit+0x60`, `unit+0x70 = mScale`.
* `FUN_00fa5880` — Euler → matrix → quaternion; `switch (unit+0x48)` (jump table `0xfa64b4`),
  order > 5 → identity; result quaternion is negated if `w < 0`.

Verified by emulating `FUN_00fa5880` (unicorn, 20 random angles per order, error ≤ 1e-7).
Angle components are always `x = mAngle[0]`, `y = mAngle[1]`, `z = mAngle[2]` (radians):

| mOrder | applied first → last (extrinsic) | quaternion | glam |
|---|---|---|---|
| 0 | X, Y, Z | qz·qy·qx | `Quat::from_euler(EulerRot::ZYX, z, y, x)` |
| 1 | X, Z, Y | qy·qz·qx | `EulerRot::YZX, y, z, x` |
| 2 | Y, X, Z | qz·qx·qy | `EulerRot::ZXY, z, x, y` |
| 3 | Y, Z, X | qx·qz·qy | `EulerRot::XZY, x, z, y` |
| 4 | Z, X, Y | qy·qx·qz | `EulerRot::YXZ, y, x, z` |
| 5 | Z, Y, X | qx·qy·qz | `EulerRot::XYZ, x, y, z` |
| other | identity | | |

Data: across every extracted `.lot` (507 instances) `mOrder` is **4** (481) or **0** (26), so
the viewer's former YXZ guess was right for most props but wrong for order-0 ones. `src/lot.rs`
(`LotInstance`) now reads `mOrder` (default 4 when absent); `examples/play.rs::stage_lot_rotation`
uses the native-confirmed order table above when placing static Mercenaries `uSM` props.

## Where layouts live (stage s0101)

* `s0101.arc` → `data/stage/s0101/scr/scr00/s0101_m00.lot` — 10 `cSetInfoInsModel` props.
* `s0101Soft.arc` → `soft/stage/s0101/s0101_{em,it,k}NN.lot` — enemies, items, gimmicks.

**Scenery is not in the layout.** Stage scenery `.mod` (`s0101Scr.arc`, `data/stage/s0101/scr/
scr00/*.mod`) have `bone_count == 0` and world-space f32 vertices, so they render at identity.
Units are centimetres.

## Gimmick objects relevant to traversal (review 2026-10-20k)
- Dump any `.lot`: `cargo run --release --example probe_lotinfo -- <path.lot> [ClassSubstring]`.
- **Ladders** = `cSetInfoSmVLadder` (`uSm9000` generic, `uSm9040` wooden) in `sNNNNSoft/soft/stage/sNNNN/sNNNN_kNN.lot`: `mPosition`, `mAngle` (yaw), `mHeight` (550 on s1202), `mbHandle`. `mPosition.y` is the **top on some instances and the bottom on others** — check against floor heights. Instances: s1202 k03 ×2, s1200 k10 ×1, s1201 k00 ×4. Stage FSMs can switch them (`s1202 .../fsm/plan/fix/hasigo_off.fsm`, *hasigo* = ladder).
- **No ledge/drop-edge object exists.** The only jump-related gimmick is `cSetInfoSmJumpArea` (`uSm9003`, s0101: `mbNoJump`, `mbAda`, `mABIcon`).
- Breakable crates `cSetInfoSmWoodBox` (`uSm1491`) have no `.sbc` collision.
