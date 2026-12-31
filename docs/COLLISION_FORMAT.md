# Stage collision (`.sbc`)

> **Status:** [IMPLEMENTED] `.sbc` decoding and the viewer's static triangle queries are in `re6_archive/src/sbc.rs` and `collision.rs`; native collision-event/state behavior discussed elsewhere is [STATIC ANALYSIS ONLY].

`.sbc` = `rCollision` (type hash `0x51FC779F`). Static triangle soup in world space (cm), grouped,
with a per-group BVH. Code: `re6_archive/src/sbc.rs`. Validated: **all 278 `.sbc` files (633 MB,
6.43 M triangles) parse**; every normal is unit length and every index lies in its group's
vertex range (`examples/probe_sbc.rs`).

## Header (0x50 bytes)

| off | type | meaning |
|-----|------|---------|
| 0x00 | char[4] | `SBC\xFF` |
| 0x04 | u32 | `0x77CF8DF8` in every file |
| 0x10 | u16 | group count |
| 0x12 | u16 | trailing aux record count (not decoded) |
| 0x14 | u32 | BVH node count |
| 0x18 | u32 | triangle count |
| 0x1C | u32 | vertex count |
| 0x30 | vec4 | AABB min |
| 0x40 | vec4 | AABB max |

## Body

1. `group_count` × 80 B groups: `min vec4 @0, max vec4 @16, u32 runtime ptr @32, u32×2 0,
   node_start @44, node_count @48, tri_start @52, tri_count @56, vert_start @60, vert_count @64,
   u32 @68 (0xFFFFFFFF, rarely 0/1), u32×2 0`. Groups tile nodes/tris/verts exactly.
2. `node_count` × 10 B BVH nodes (not decoded; we rebuild our own acceleration).
3. `tri_count` × 32 B: `normal f32×3 @0, u16 i0,i1,i2 @12 (relative to group vert_start),
   u16 attr @18 (surface class, 0..37 seen), u32 0 @20, 8 B flags/adjacency @24`.
4. `vert_count` × 16 B: `f32 x,y,z, w=0`.
5. `aux_count` × 32 B **attribute records** (decoded 2026-11-06), indexed by the tri's `u16 attr @18`:
   `u32 word0 @0` = the surface word (`attr_flags`, the flags in the list below), `u32 word1 @4` = the
   player wall-probe's `+0x45c8` (bit `8` getting-over-able 77/78, `0x10` → sprint variant 78,
   `2` no dash traversal, `0x20` cancels the probe); 24 further bytes not decoded. `re6_archive`
   exposes both as `Sbc::attr_flags` / `Sbc::attr_flags2` (`surface_flags()` / `surface_flags2()`).

## Stage s0101

* `s0101h_scr.sbc` — 43 groups, 7,277 tris (1,202 with n.y > 0.7), 5,873 verts. Coarse hit
  hull: used for player/world collision.
* `s0101h_eff.sbc` — 66 groups, 37,749 tris. Finer mesh; likely effect/bullet hits.

Open: meaning of `attr` (material/surface → footstep, bullet decal?), the 8 flag bytes, BVH node
layout, aux records.

## Per-stage files and surface flags (review 2026-10-20k)
- Each stage has exactly two collision files: `<id>h_scr.sbc` (player/world movement **and** cover probes — the one the viewer loads) and `<id>h_eff.sbc` (bullets/effects/camera; 8–13× more triangles, different flag bits). `Etc` arcs hold byte-identical copies.
- Known flag meanings: `0x4000` full cover, `0x8000` low cover (`FUN_00a6d200` tests mask `0xc000`; `0x8000` set ⇒ low), `0x14000` full cover variant seen on s1202 walls, `0x1000000` observed on wall faces **above** low cover (≥120 cm).
- Player-read bits (Ghidra 2026-11-05, PLAYER_CONTROLLER.md "Sweep 93/94 resolved statically"): `0x200` climb-up, `0x400` step-down/drop, `0x800` front jump (69), `0x1000` action 454, `0x2000` fence/vault (62); `0x10000` / `0x20000` = dash-wall-stop variant (row 15 / 18, neither → 12). `0x200000` is read only by enemy AI (`uEm1000Intel` 4-way scan).
- Attribute record **word1** (`FUN_00a65330` → `+0x45c8`, 2026-11-06): `8` = getting-over-able (77/78
  prompt; both the A and dash group require it), `0x10` = the sprint variant 78 instead of 77, `2` =
  no dash traversal (rejects 74 and dash 77/78), `0x20` = the wall probe block is cleared, `1` =
  `+0x4ec4`. Census over `*h_scr.sbc` walls: `0x28000/0x8` and `0x28000/0x18` dominate, then
  `0x8000/0x8`, `0x100/0x18`, `0x400/0x2`, `0x400/0x20`, `0x2a001/0x1` (s1201), `0x14000/0x4`.
  `src/sbc.rs` reads it as `attr_flags2`, `src/collision.rs` as `CollisionWorld::surface2`
  (`with_flags2` / `wall_attr`).
- **Every other bit is unknown** (s1202 uses `0x100 0x400 0xa000 0x20000 0x24000 0x28000 0x10000 0x40000`; s1201 also `0x1 0x80000 0x100000 0x800000 0x2000000`; s0101 `0x400000 0x28200`). Do not assign "ledge", "climbable" or "no-cover" meanings without a trace. Census and probe commands: `AGENT_HANDOFF.md` Session 2026-10-20k.
- Not in `.sbc`: breakable crates (`cSetInfoSmWoodBox`) and ladders (`cSetInfoSmVLadder`) come from layout `.lot` files (see `LAYOUT_FORMAT.md`). Native code also has runtime object-shape query cases 5–8 (sphere, capsule, AABB, OBB; `FUN_00505290`), but no corresponding serialized stage-world shape file has been identified. Do not confuse these query primitives with the `.hit` `rHit` setinfo → `rHitGeometry` combat-volume path (`ANIMATION_FORMAT.md` §7.7) or `.ccl` sphere/capsule colliders for hair/jacket chain simulation (`re6_archive/src/ccl.rs`); neither establishes the player locomotion hull. See BI-017.

## Native player mover: `cPosAdjust` + `rPosAdjust` (Ghidra pass 2026-10-21) [STATIC ANALYSIS ONLY]

This is the game's own "move the body against the world" code. The viewer's step heights, 9-point
footprint, sweep heights and 40 cm clearance are **not** in it; port this instead of tuning those.

### Who owns it
- `cPosAdjust` (DTI `0x01811c70`, name `0x0150cb4c`, size 0x190, vtable `0x016ba130`) is embedded in the
  character base class (ctor `FUN_00635e00`, `lea ecx,[esi+0x2f70]` → ctor `FUN_00e12e60`) at
  **character+0x2f70**; used by `uPlayer` (ctor `FUN_00a75ba0`) and enemies. Per-frame update =
  vtable[6] **`FUN_00e131e0`** (16 KB). `setResource` `FUN_00e108d0` is called from the character
  resource dispatcher `FUN_0062fa60` when a resource of DTI `DAT_017d1170` is attached.
- Fields: +0x08 model (pos at model+0x50), +0x0c resource, +0x10 mScale, +0x20 mCenter, +0x30 mFakeGravity,
  +0x34 mCheckBelow, +0x38 mCheckFall, **+0x3c mFilter** (char+0x2fac), +0x40 mbFly, +0x41 mbFall,
  +0x42 mbCheckNarrow, +0x43 mbForceFakeGravity, +0x44 mbFit, +0x50 mGravity, +0x70 mWallFlag,
  +0x74 mGroundFlag, +0x80 mGroundPos, +0x90 mGroundPlane, +0xa0/+0xa4 mGroundPartsID/Old, +0xa8 mGroundAttr,
  +0xc0 previous position, +0xe1.. mSubAdjust* (secondary body), +0x16c mbSlopeCorrect, +0x170/+0x180 slope eff/aim.

### Body shape resource `rPosAdjust` (`.poa`, type hash `0x35BDD173`)
- Name `0x01525564`, extension `"poa"` (`0x01525560`), vtable `0x01525520`, runtime size 0xa0.
  Extracted (unknown-type name): `extracted_assets/PlayerBase/soft/chara/pl/pl0000/hit/pl00.UNK#35BDD173` (360 B XFS).
- Player values: **mType 0 (sphere), mHeight 180, mSoftRadius 50, mCenter (0,0,0)**, mSlopeDegree [10, 30],
  mSlopeOffset [5, 13], mQuality 2. Runtime offsets: +0x68 type, +0x6c height, +0x70 radius, +0x80 center,
  +0x90/0x94 slope degree, +0x98/0x9c slope offset.
- `mType 0` → sphere of radius `mSoftRadius × mScale`, swept with its centre at feet + r (= **50 cm sphere,
  centre 50 cm above the feet**). `mType 1` → capsule, segment length `mHeight − 2r` up from the sphere centre
  (enemies). Other characters have their own `.poa` beside their `.hit`.

### Update `FUN_00e131e0` (order)
1. `target = model pos + rotate(mCenter)`; unless mbFly (or falling with a wall contact) add fake gravity
   `mGravity × mFakeGravity` (1.0 normally; 10.0 written near `0x00ac87a8`).
2. **Sweep the sphere** from the previous position (+0xc0) to target: `FUN_00e10830` → `FUN_012588f0` →
   `FUN_01258270` → iterative collide-and-slide `FUN_01259dc0` against static `.sbc` (callback `FUN_012a6840`)
   and object colliders. Contacts are classed ground 1 / ceiling 2 / wall 4 / steep 8 by normal.y thresholds
   held at runtime (`FUN_00f103a0`, values not read yet); a slow move into a wall/steep contact has its
   horizontal part zeroed (no creeping up slopes). Result bits → mWallFlag.
3. **Ground snap**: one cast along gravity from the swept position, length mCheckFall (+0x38, 5 cm at init).
   Hit → mGroundPos/Plane/PartsID/Attr. With mbFit and not falling/flying, θ = angle(ground normal, up),
   lift = max(0, r / cosθ − r), target = groundPos + up·lift, accepted if the move is clear (`FUN_00e4e320`, 0.1).
   No hit while falling with a wall contact → narrow check `FUN_00e109e0`.
4. Write position − rotated mCenter back to model+0x50.

⇒ There is **no explicit step-up/step-down height** and no multi-point footprint: steps are climbed because
the 50 cm sphere rides over edges lower than its centre, and the ground is a single downward cast.

### Triangle filter (which `.sbc` triangles block the body)
- `sBioCollision` vtable `0x0151aa40` entry +0x28 = **`FUN_00504d60(mask, attrRecord)`**:
  `m = mask & 0x3fffffff; if (mask & 0x40000000) collide = (attr.flags & m) == 0; else collide = (attr.flags & m) != 0`.
  `attr.flags` = word 0 of the triangle's 32-byte attribute record (the "surface flags" the viewer already reads).
- Static traversal: `FUN_012a5670`/`FUN_012a5410` → `FUN_012813e0` → leaf `FUN_012a5350` → `FUN_012a5190`
  (filter) → `FUN_012a3820` (triangle contact).
- Player `mFilter` (char+0x2fac) values:

| writer | mask | effect |
|--------|------|--------|
| uPlayer init `0x00a75623` | `0x3dbfffff` | **default**: every flagged tri blocks except `0x400000` and `0x2000000` |
| `FUN_00a453d0` (event/gimmick reset, many callers) | `0x3dbff3ff` | also ignores `0x400` (ledge barrier) and `0x800` |
| `FUN_00aa3160` (vtable method) | `0x3fffffff` | everything |
| `FUN_00a55e40` (set-object actions `FUN_00dbf690`…`FUN_00dca1a6`) | `0x40001000` | inverted: everything except `0x1000` |

- Consequences for porting: (a) `0x400000` / `0x2000000` triangles never block the player (s1200 attr 11:
  136 elevated walls y 200–900, e.g. x 485..613 z 576..729) — the viewer currently treats them as walls;
  (b) the `0x400` ledge barrier blocks normal walking and is dropped by specific state changes, which is how
  authored ledge moves get through it; (c) a triangle with flags 0 would never block in mode 0 (none seen in s1200).
- Not yet resolved: the ground/wall/steep thresholds (runtime), `mSlopeDegree/mSlopeOffset` use (slope
  correction, +0x16c), which actions switch mFilter, and the secondary "sub adjust" body.

### Contact classification `FUN_00f103a0(shape, case, n.y)` (read 2026-10-30)
- Called from the collide-and-slide leaf (`FUN_01259dc0` @0x0125ad09), the sphere sweep
  (`FUN_01258e70` @0x01258fc0) and the object casters, with **three floats on the shape object**:
  `+0x38` floor cutoff, `+0x3c` wall cutoff, `+0x40` ceiling cutoff, plus `+0x44` = the case/shape
  type. They are **per-shape fields, not a global** — that is why no single runtime constant was
  found before; the values are installed with the shape descriptor, not read from a config table.
- `v` = `arg3` (contact/wall normal.y). `bVar2` = `v >= +0x38`, `bVar3` = `v <= +0x3c`,
  `bVar4` (v ≤ 0) = `v < +0x40`, else `v > +0x3c`.
- Case table (returned bits): **0** → `1` if `bVar2`; **1** → `4|8` if `bVar3` (ceiling side when
  `bVar4`, i.e. steep/backface) else `1`; **2** → `2` if `bVar2`; **3** → `4`, or `8`/`4` by `bVar3`
  and `bVar4`; **4** → always `16`; **5** → `1` if `bVar2`, else the `8`/`4` split.
  So bit `1` = ground-ish, `2` = hit-point (case 2), `4` = wall, `8` = steep, `16` = forced pass.
- Consequence for the port: the current single `FLOOR_MIN_NY = 0.5` is the wall/floor split only.
  Native has a *third* band (`+0x3c` … `+0x38`) that classifies as **steep (8)** and is exactly the
  case the mover handles by zeroing the horizontal part instead of climbing (no creeping up slopes).

### Map-interaction baseline (2026-11-05)
`cargo run --release --example probe_sbc_flags -- <h_scr.sbc>...` counts triangles per interaction bit.
Every extracted stage authors the same bits, so the flag-driven probes (`ledge_block`, `dash_wall_stop`,
`sprint_leap`, vault, cover) need no per-map data:

| stage | tris | 0x200 up | 0x400 down/barrier | 0x2000 vault | 0x4000 | 0x8000 low cover | 0x10000 | 0x20000 | 0x400000 |
|-------|------|----|-----|-----|------|-----|------|-----|------|
| s0101 | 7277 | 18 | 310 | 4 | 886 | 170 | 1564 | 138 | 2746 |
| s1200 | 4470 | 24 | 316 | 4 | 496 | 156 | 806 | 426 | 136 |
| s1201 | 3782 | 12 | 117 | 104 | 866 | 287 | 852 | 246 | 0 |
| s1202 | 5961 | 0 | 270 | 132 | 1098 | 887 | 806 | 599 | 0 |

Per-map gaps (not flag-driven): set objects come from `<stage>_k*.lot` `cSetInfo*` instances
(`probe_lotinfo`) — `cSetInfoSmVLadder` s1200 1 / s1201 11 / s1202 2. Ladders are now wired on every
Mercenaries map through `floor_checked_ladders` (top floor read from collision — s1200's prop sits 19 cm
above its platform, s1201/s1202's at it; bottom floor must match `top − mHeight` ±30 cm): 1 / 9 / 2 kept.
s1201 ladders at (−4072,14,6424) h400 and (−2014,936,4470) h450 miss their bottom floor by −100/+50 cm
and are skipped. s1202 ladders are unit `uSm9040`, whose `pl0000sm9040.lmt` has the same clips 0–11
(frame counts identical) as sm9000, so the sm9000 bank is reused. s0101 has `cSetInfoSmJumpArea`, `SmHit`, `SmWoodBox`,
`SmInvestigate` (none modelled). The 1 m step uses the viewer's floor-delta heuristic
(`surface_delta_at_reach`) next to the native `ledge_block`; prop colliders carry no attr word.
