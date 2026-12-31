# RE6 `.lmt` Animation Format (Motion List, version 67)

> **Status key:** [IMPLEMENTED] parser/viewer functionality exists in `re6_archive/src/` or `re6_archive/examples/`; [PARTIAL] the viewer binds an approximation or leaves a native behavior unmodeled; [STATIC ANALYSIS ONLY] Ghidra action/evaluator/state/callback findings have no viewer port. `[C]`/`[P]` is evidence confidence only. Each Ghidra sweep heading is explicitly tagged; viewer coverage is separately identified in §7.11 and `AGENT_HANDOFF.md`.

Parser: `re6_archive/src/lmt.rs`. Authoritative reference: the MT Framework Blender importer
`lmt_format.py` / `lmt_import.py` (a port of the MaxScript "MT Framework (LMT, MOD).ms"). Native action-callback triage is documented in [ghidra-scripts.md](ghidra-scripts.md); the [Ghidra callback-sweep script](../scripts/ghidra/re6_animation_callback_sweep.py) finds evaluator candidates but does not identify LMT clip bindings.

An `.lmt` ("Motion List") packs **many animations** (moves / emotes) for one character into a
single file. Each animation is a **block** of per-bone **tracks**; each track is a stream of
quantized **keyframes** decoded by a `buffer_type`. The parser produces plain decoded keyframes
(quaternion rotations / vec3 positions & scales); applying them to the skeleton rig (§7 of
`MODEL_FORMAT.md`) is a separate step.

**Scope (RE6-PC, deliberately narrow):** version **67**, **32-bit pointers**, **little-endian**
only. The 10 buffer types that occur in Leon's `pl0000PeA.lmt` (body) and `pl0000FaA.lmt` (face)
are implemented (1, 2, 4, 5, 6, 7, 11, 12, 14, 15; 13 shares the 11/12 decoder). Big-endian (console) files, 64-bit pointers, `ver>90` header variants, and the legacy
`ver<=55` decoders (polar / quadratic / quat3) are **not** implemented — `decode_one` returns
`None` for any unhandled type rather than guessing. [C] = confirmed on real data, [P] = probable,
[?] = unverified.

Validated target: `extracted_assets/uPl00LeonUsa/soft/chara/pl/pl0000/motsoft/pl0000PeA.lmt`
(126,516 bytes, version 67, 256 header slots, **12 non-empty animation blocks**, 216 tracks total).

---

## 1. File layout

```
LMTHeader:
  0x00  u32   magic 'LMT\0'  = 0x00544D4C (LE)                       [C]
  0x04  u16   version        = 67                                    [C]
  0x06  u16   num_blocks     = 256 (slot count, most are empty/0)    [C]
  0x08  u32[num_blocks]  offset table: absolute file offset of each  [C]
                         block header; 0 = empty slot (skipped).
                         (ver>90 would insert one extra pointer here — N/A for RE6.)

BlockHeader (64 B, @ each non-zero offset; consecutive headers are 0x40 apart):
  0x00  u32   tracks_offset  absolute offset of the track-def array  [C]
  0x04  u32   bone_count     number of tracks in this block          [C]
  0x08  u32   frame_count    intended animation length in frames     [C]
  0x0C  i32   loop_frame     frame to loop to, or -1 for one-shot     [C] (§7.2)
  0x10  f32[4] end_pos       root end translation                    [P]
  0x20  f32[4] end_rot       root end rotation (quat)                [P]
  0x30  u32   flags                                                  [P]
  0x34  u32   events_offset  absolute offset of 4 event collections  [C] (§7.7)
  0x38  u32[2] (0)

TrackDef (36 B, bone_count of them @ tracks_offset):
  0x00  u8    buffer_type    keyframe encoding selector (§3)          [C]
  0x01  u8    usage          0/3 rotation, 1 local-pos, 4 world-pos, 2 scale  [C]
  0x02  u8    joint_type     (unused by us)                          [P]
  0x03  u8    bone_id        LMT bone id (resolve via remap, §5)      [C]
  0x04  f32   weight         blend weight (1.0 in all Leon tracks)    [C]
  0x08  u32   buffer_size    keyframe buffer length in bytes          [C]
  0x0C  u32   buffer_offset  absolute offset of keyframe buffer       [C]
  0x10  f32[4] reference     fallback single pose (x,y,z,w)           [C]
  0x20  u32   bounds_offset  absolute offset of de-quant Bounds, or 0 [C]

Bounds (32 B @ bounds_offset, when present):
  0x00  f32[4] addin         range span per component                 [C]
  0x10  f32[4] offset        range base per component                 [C]
```

Note: the `TrackDef` field order above is the RE6 little-endian, `56 < ver <= 90` layout. For
`ver>55` **big-endian** files the first four bytes are reordered (`bone_id, joint_type, usage,
buffer_type`) and `ver>90` promotes `bone_id` to a u32 and `buffer_size` to a dedicated u32 — none
of which apply to RE6-PC ver 67.

---

## 2. Decode walk

For each non-empty block, for each track:
- If `buffer_size == 0`: the track holds a **single reference-frame key** — `reference` becomes one
  keyframe at time 0 (`[w,x,y,z]` for rotation usages 0/3, `[x,y,z]` for position/scale).
- Else walk the buffer: repeatedly `decode_one` a key until `buffer_size` bytes are consumed. Each
  key yields `(value, relframe, bytes_consumed)`; the running `time` accumulates by `relframe`
  (frames until the *next* key). So `time[0]=0`, `time[i+1]=time[i]+relframe[i]`.

**De-quantization (`Bounds`):** quantized encodings store a normalized value that must be expanded:
- `lerp3(frac) = offset[i] + frac[i]*addin[i]`  (vec3)
- `lerpq(q)   = { w: offset[3]+q.w*addin[3], x: offset[0]+q.x*addin[0], y: …, z: … }`  (quat; note
  the w component uses index 3 of addin/offset, x/y/z use 0/1/2).

Value type follows **usage**, not encoding: usage 0/3 → quaternion `[w,x,y,z]`; usage 1/2/4 →
vec3 `[x,y,z]`.

---

## 3. Buffer types (keyframe encodings)

Implemented (present in `pl0000PeA.lmt`; counts are track totals across all 12 blocks):

| type | name | bytes/key | value | relframe | de-quant | count |
|------|------|-----------|-------|----------|----------|-------|
| 1  | `Vec3`          | 12 | vec3 f32 | implicit 1 | none | 27 |
| 2  | `Vec3Frame`     | 12 or 16 | vec3 f32 | u32 @12 when another key fits, else 0 | none | 19 |
| 3  | `LinearVector3` | 16 | vec3 f32 | u32 @12 (same layout as 2) | none | 0 (menu/cutscene/enemy positions) |
| 4  | `Quatized16Vec3`| 8  | 3×(u16/65535) | u16 @6 | `lerp3` | 35 |
| 5  | `Quatized8Vec3` | 4  | 3×(u8·1/255) | u8 @3 | `lerp3` | 12 |
| 6  | `QuatFramev14`  | 8  | 4×14-bit signed-centred ×0.000244156 across 2×u32 (w=iv1&0x3FFF, z=iv1>>14, y=iv1>>28 \| (iv2&0x3FF)<<4, x=iv2>>10) | iv2>>24 | none | FaA only |
| 7  | `Quatized32Quat`| 4  | 4×7-bit (w@0,z@7,y@14,x@21), (v−8)·0.0089285718 | iv>>28 | `lerpq` | FaA only |
| 11 | `XWQuat`        | 4  | packed axis-X + W, 14 bits each | top nibble | `lerpq` | 1 |
| 12 | `YWQuat`        | 4  | packed axis-Y + W | top nibble | `lerpq` | 14 |
| 13 | `ZWQuat`        | 4  | packed axis-Z + W | top nibble | `lerpq` | 0* |
| 14 | `Quatized11Quat`| 6  | 11 bits/component across 3×u16 | bits 12-15 of iv3 | `lerpq` | 67 |
| 15 | `Quatized9Quat` | 5  | 9 bits/component across 5 bytes | high nibble of iv5 | `lerpq` | 41 |

**Game-wide coverage (`examples/probe_all_lmts.rs`, §3.1)** confirms this is the complete set: no
other buffer type occurs anywhere in RE6 PC. Type 9 is also routed to the type-2 decoder, but it never
appears.

\*type 13 (`ZWQuat`) shares the axis+W decoder with 11/12 and is implemented for completeness, but
no track in Leon uses it.

**Bit packing details (all verified against Python ground truth on block 0):**

- **Axis+W quat (11/12/13),** `u32 iv`: `axis = iv & 0x3FFF`, `w = (iv>>14) & 0x3FFF`,
  `relframe = iv>>28`. With bounds: `axis*0.000061039`, `w*0.000061039`, then `lerpq` (the other two
  axes stay 0). Without bounds: `w*0.000244141`, sign-extend axis around `0x3FFF/2` then
  `*0.000122085`. RE6 tracks always carry bounds.
- **Quatized11 (14),** three `u16` iv1/iv2/iv3:
  `x = iv1 & 0x7FF`, `y = (iv2 & 0x3F) | ((iv1 & 0xF800)>>5)`, `z = (iv3 & 1) | ((iv2 & 0xFFC0)>>5)`,
  `w = (iv3 & (0x7FF<<1))>>1`, `relframe = (iv3 & 0xF000)>>12`. Scale each `*0.00048852`, then
  `lerpq`.
- **Quatized9 (15),** five bytes iv1..iv5:
  `x = (iv2 & 1) | (iv1<<1)`, `y = (iv3 & 3) | ((iv2 & 0xFE)<<1)`,
  `z = (iv4 & 7) | ((iv3 & 0xF8)<<1)`, `w = (iv5 & 0xF) | ((iv4 & 0xE0)<<1)`,
  `relframe = (iv5 & 0xF0)>>4`. Scale each `*0.00195695`, then `lerpq`.

**Spot check (block 0, bone 3, type 14 with bounds):** key0 decodes to quaternion
`[0.99635, 0.06707, -0.01744, 0.01976]` (|q|≈0.999, matching `reference=[0.065,-0.018,0.02,0.998]`),
relframe 4. Exactly reproduced by the Rust parser.

### 3.1 Whole-game scan **[C]**

`cargo run --release --example probe_all_lmts [dir ...]` walks `nativePC`, `nativePC_dlc` and
`extracted_assets` (or the given dirs). It parses every loose `.lmt` and every LMT **inside every
`.arc`** (entry type hash `0x76820D81`, read in memory, no unpacking) and prints a coverage matrix.
Panics are caught and counted as anomalies, as are tracks with no decoded keys and keys at or past
`frame_count`. `LIST=<substr>` prints matching LMT names (e.g. `LIST=pl0000`). A cold disk run takes
~4.5 min (I/O bound).

Result (3152 archives, 5482 LMTs, 732 MB, 60469 blocks, 2.5 M tracks):

| field | values (track counts) |
|-------|-----------------------|
| version | 67 only (every file) |
| buffer_type | 1:341k 2:711k **3:9.6k** 4:143k 5:446k 6:135k 7:78k 11:67k 12:70k 13:55k 14:240k 15:202k |
| usage | 0:1.53M 1:743k 2:152k 3:29k 4:44k **5:373** |
| joint_type | 0:2.48M 24:140 29:17k 30:620 31:132 |
| loop_frame ≥ 0 | 12448 / 60469 blocks |

- **Type 3 was the only gap.** It was the only anomaly class: 9636 usage-1 tracks decoded to zero keys
  (menu `model_sce_a.lmt`, enemy `em6510_sga/sgb`, cutscenes). The raw bytes are `f32[3] + u32
  relframe` per key (relframe 1, large world-space positions such as x≈−5054), the same as type 2.
  It is now decoded as `2 | 3 | 9`. Re-scan: **0 anomalies, 0 panics**.
- **Usage 5 = root (id 255) scale** (`examples/probe_usage5.rs`; 373 tracks, 231 after counting each
  LMT name once). Every usage-5 track is on **bone 255**, the character root/world node, alongside
  that block's usage 3 (root rotation) and usage 4 (root position). All values are **uniform vec3**
  (x = y = z). 229 are buffer type 1 single-key constants: 226 are `(1,1,1)`, the others `0.01`,
  `1.2`, `2.0`. Only 2 are animated: `sm5005s0301` blocks 2/3, buffer 5, 35 keys going 0.03→0.97,
  i.e. an object scaling up into view. Owners are props (`sm*`, 162), enemies (`em*`, 56), weapons
  (`wp*`, 10) and one `pl05` LMT. **No Leon bank uses it.** So it is not blend weights, morphs, a
  camera or a material toggle: it is the scale counterpart of root motion, applied to the whole
  object. `pose_at` ignores it because 255 has no skeleton bone. Applying it means setting the
  viewer root entity's `scale`; that is deferred until a prop/enemy viewer path needs it.
- Leon's banks: `nativePC/arc/DX9/PlayerBase.arc` holds `pl0000CoA` (common/locomotion, 121 clips),
  `AcA` (action, 79), `DmA` (damage, 74), `InA`, `BhA/BhB`, plus `em1000CoC`. Weapon archives
  (`uWp1031.arc` …) hold the weapon-specific banks `HgA/HgB` (handgun), `MrA/MrB`, `KnA/KnB`, `TgA/TgB`.
  Stage `s####Soft.arc` / `s####Demo.arc` hold per-stage and cutscene banks. Other characters share
  the `pl0000` motsoft folder (`pl0100PeA` Helena, `pl0600PeA` Ada …).

---

## 4. Usage → channel mapping (how the importer applies tracks)

From `lmt_import.py` (`apply_animation`), per bone, per frame. `R` = bone rest matrix relative to
its parent (root's parent is the MTFCormat Y-up frame baked at model-import time):

| usage | channel | application |
|-------|---------|-------------|
| 0, 3 | rotation | `pose.rotation_quaternion = R_rot⁻¹ · anim_quat` |
| 1 | local position | `pose.location = R_rot⁻¹ · (anim_pos − R.translation)` |
| 4 | world/root position | convert `MTFCormat · anim_pos` to parent-local, then as usage 1 |
| 2 | scale | `pose.scale = anim_scale` (set directly) |
| 5 | root scale (id 255 only, uniform) | object scale; ignored by `pose_at` (§3.1) |

**Bevy application (implemented).** Our rig is built from the model's **stored LOCAL**
(parent-relative) bind matrices — rigid (scale 1), in the model's real-unit space — **not** the
stored *absolute* matrices (whose uniform ~248× scale lives in a different convention and, if used
to derive locals, explodes the joints; see `MODEL_FORMAT.md` §9.1). The LMT tracks are authored in
that same parent-relative real-unit space (verified: e.g. bone 0 anim translation `[0.007,99.26,
-0.007]` ≈ its stored local `[0,110.59,0]`), so bind and anim are already consistent and we assign
the sampled value **directly** to each joint's parent-relative local `Transform`: usage 0/3 →
`rotation`, usage 1/4 → `translation`, usage 2 → `scale`. No rest-relative juggling, no coordinate
remap.

**Handedness.** Quats are stored `[w,x,y,z]` → `Quat::from_xyzw(x,y,z,w)`, normalized. The Blender
importer flags handedness as experimental (`_ANIM_QUAT_CONJUGATE`); `pose_at(..., conjugate)` exposes
the same knob (negates x,y,z). Default is **off** — flip it (viewer env `CONJ=1`) if rotations come
out mirrored/inside-out. usage-4 (root/world) is currently applied as a direct local translation
(`ponytail:` revisit if root motion drifts).

**Current `pose_at` rules (supersede the usage 1/4 row above for our rig):** rotation 0/3 → local
`rotation`; scale 2 → `scale`; usage 1/4 on the **root** → root translation; non-root usage 1 with
≥1 key and a non-zero value → **leg IK target** only for `LEG_IK_BONES = [19, 23]` (toes, below) or **hand IK target**
only for `HAND_IK_BONES = [8, 13]` (§4.2.1). Any other non-root usage-1 track is **ignored** (whitelist,
§4.2.2), e.g. hand children ids 9/14, whether constant 0 or keyed. Ids 252/253 (keyed in every bank)
are not in the `.mod` remap table at all, so they never resolve. Non-root positions are never written as joint translations (that stretches limbs,
`probe_len`).

### 4.1 Layer pairs — a motion is TWO blocks (upper body was frozen in T-pose)

Each motion is split across two adjacent slots that must play together (`examples/probe_blocks.rs`):

| slot | tracks | bone ids (rotation) |
|------|--------|---------------------|
| even (56, 68, 156, 168, 188, 254) | 12 | root 255 (u3) + 255 (u4 world pos), 0 (u1 hip height), pelvis 15, thighs 16/20, ankles 18/22, toes 19/23 + toe targets 19/23 (u1) |
| odd = even ^ 1 (57, 69, 157 …) | 20–26 | spine 1–4, clavicles 5/10, upper arm 6/11, forearm 7/12, hand 8/13, (9/14 const) + non-skeleton ids 60/61/251/252/253 (unresolved: attachments) |

Same `frame_count`, disjoint `(bone_id, usage)` sets. The viewer previously played only the even
slot → spine/arms had **no tracks at all** and stayed at bind (T-pose). `Lmt::clip(i)` returns the
block merged with its sibling `id ^ 1` (guarded: sibling must exist, same frame count, no shared
`(bone_id, usage)`); the viewer plays `clip(i)`. Test `lmt::tests::clip_merges_upper_and_lower_layers`.

### 4.2 Leg IK — knees have no tracks

**Single-key targets are held targets.** Every BhA idle (blocks 0–8) plants both toes with a
*one-key* constant (block 0: id 19 → (−22.3, 0, −17.0), id 23 → (12.7, 0.3, 43.7)); moving clips
key 43–45 frames. `pose_at` used to require ≥2 keys, so idles ran raw FK: straight knees, right
toe 17 cm off the floor and ~30 cm past its target ("legs extended outward"). Only empty / zero
tracks are skipped now (`examples/probe_moveset.rs` prints key counts).

The lower layer carries **no knee rotation** (ids 17/21 never appear). Instead ids 19/23 (toe,
bind y=0 i.e. the floor contact) carry keyed usage-1 values that are **model-space toe targets**
(`examples/probe_ik.rs`: y≈−0.5 while standing, |target−hip| ≤ hip→toe reach 98.5 at every frame;
with FK-only the straight leg left the toe 27–105 units off target → incoherent legs). `pose_at`
runs `solve_leg_ik` per target: chain hip(16)→knee(17)→ankle(18)→toe; knee is a hinge about the
bind +X axis carried by the thigh's animated rotation (Rx(φ)·(0,−1,0) has −z → shin bends back);
each of 4 passes puts the ankle at `target − (toe − ankle)` (keeps the animated foot orientation),
sets the knee angle by the law of cosines, then swings the thigh onto it. Result on clip 0/2: toe
error ≤1 unit inside reach (≤4.4 at full extension), knee bends 30–134° and always toward pelvis
forward (+Z). Test `bevy_bridge::rig_tests::clip_animates_arms_and_ik_reaches_toe_targets`.
Clip 0 reads as a forward dive to prone: root height 99→14, world (u4) translation 0→(25.7,0,97.8).

Still un-driven (no tracks anywhere): helper bones ids 62–93 (arm twist/roll, skirt/holster,
chest). They follow their animated parents rigidly. `ponytail:` add twist/constraint drivers only
if visible candy-wrapping at shoulders/elbows. World root motion (id 255 u3/u4) is applied
separately, after the IK step (§7.1).

### 4.2.1 Hand IK — targets live in the chest frame (bone id 3) **[C]**

The upper layer of clips 4/6/8/10 (blocks 156/168/188/254 + sibling) carries keyed usage-1 tracks on
hands ids 8/13. Read as model-space points (as the leg rule did) they sit 80–190 from the shoulder
while the arm reach is only 53.2 → arms were yanked straight toward impossible targets.
`examples/probe_handik.rs` searches every skeleton bone frame: in **bone id 3's frame** (the child of
spine id 2, i.e. upper spine/neck) the target equals the FK wrist position to a mean 0.26–0.44, max
0.63–1.5 units across every frame of every clip; every other frame is ≥8 off. So hand targets are
chest-relative (the arm follows the torso), and the animated arm rotations already almost hit them.
The IK is a small correction (keeps a hand planted when spine/arm keys disagree).

`pose_at` routes ids in `HAND_IK_BONES = [8, 13]` to `solve_arm_ik` with
`target = global(HAND_IK_FRAME_BONE = 3) · t`. Chain shoulder(6/11)→elbow(7/12)→wrist(8/13). The
elbow angle comes from the law of cosines, bending in the FK arm plane (normal `(e−s)×(h−e)`, so the
elbow keeps its animated pole). The upper arm then swings onto the target via `rotation_arc`. Legs still use the hinge `solve_leg_ik`.

**Effector rotation is in the same frame [C].** When a hand has a live usage-1 target, its usage-0
rotation (ids 8/13) is NOT parent-local either: it is the hand's orientation in bone-3's frame, so
`pose_at` sets `global(hand) = rot(global(3)) · q` after the position solve. Evidence
(`examples/probe_wrist_frame.rs`, weapon-stance clips): `rot(global(3)) · q8` vs the model-space
attach rotation 252 (and 13 vs 253) differs by a constant ≈0° with spread 0.5° mean / 1.9° max
(1012, 228 samples) and 2.0° mean (1020, 692 samples); read as local, the spread was 47–78° with a
108–234° mean offset — the "bent wrist" / weapon-off-hand bug the viewer had been hand-tuning. Test
`hand_ik_reaches_chest_frame_targets`: wrist <0.1 from target, elbow direction within 8° of FK,
hand orientation preserved.

### 4.2.2 Hand IK across banks + the effector whitelist **[C]**

`probe_handik.rs <mod> <lmt|arc> [bank]` now takes a whole `.arc` (`PlayerBase.arc`). It reports, per
hand track, the mean/max distance between the FK wrist and the target in the bone-3 frame (before the
solve). `probe_handik_solve.rs` reports the wrist error **after** `pose_at`, i.e. whether the elbow
solver reaches the target.

| bank | hand tracks | pre-solve mean / worst (bone-3 frame) | post-IK worst wrist error |
|------|-------------|---------------------------------------|---------------------------|
| PeA | 8 | 0.26–0.44 / 1.5 | <0.1 |
| AcA | 122 | 0.46 / 2.42 | 0.25 |
| DmA | 148 | 0.53 / 3.22 | 0.05 |
| InA | 92 | 0.28 / 1.19 | 0.04 |
| BhA | 228 | 0.36 / 2.41 | 2.09 (block 108 id 8, mean 1.82) |
| BhB | 106 | 0.38 / 1.66 | 0.03 |
| CoA | 219 | 1.90 / 48.9 | 5.10 (block 55 id 13: 51/73 frames beyond reach) |

**The bone-3 rule holds in every bank.** For most tracks the animated arm already lands within ~0.5
of the target, and the elbow solver closes the rest. In CoA, 26 tracks (blocks 39, 41, 45-57, 73, 74,
81-97) have targets 4–42 off the FK wrist. Bone 3 is still the best frame for them; these are clips
where the IK genuinely moves the hand (e.g. bracing on a wall). Block 55 asks for more than the
53.2 arm reach, so the solver straightens the arm toward the target (residual 5.1).

**Bug found + fixed: hand children were fed to the leg solver.** In PeA, ids 9/14 (zero-length
bones under the wrists) only had constant-0 usage-1 tracks, which were skipped. In AcA 6/46/48/92,
CoA 122 and BhA 116/210 they are **keyed and non-zero** (e.g. BhA 117 id 9 ≈ (32, −6, 52)). The
old catch-all sent every other live non-root usage-1 track to `solve_leg_ik`, which wrecked the arm:
post-IK wrist error was 70.9 (CoA 122), 82.6 (AcA 6) and ~38 (BhA). `probe_id9.rs` tries every
skeleton frame/effector pair: the live id 9 values match none of them (best means 1.7–16). They look
like a prop/weapon attach offset relative to the hand, not an IK target. `pose_at` now uses explicit
whitelists. Only `HAND_IK_BONES` go to `solve_arm_ik` and only `LEG_IK_BONES = [19, 23]` go to
`solve_leg_ik`; everything else is skipped. The keyed usage-1 ids across all Leon banks are exactly
8, 13, 19, 23, 252, 253 and (rarely) 14. `probe_handw.rs <lmt|arc> <bank> <blocks>` dumps the hand
tracks' weight/buffer/joint_type (always 1.0 / 4-5 / 0, so nothing in the metadata flags IK-active
clips).

### 4.3 Usage 1 is *either* a local translation *or* an IK target **[C]**

`joint_type` does not distinguish them (0 on every track in both files; only body ids 16/20 rot
carry 29 — `probe_jointtype.rs`). The data does: `probe_u1.rs` compares each usage-1 track's first
key with the bone's bind **local** offset. Face tracks (FaA ids 100-122, buffer 1/5) sit
0.00–1.05 from it — they are ordinary parent-local translations (jaw, lips, brows, cheeks, eyelids).
Body IK targets (PeA 8/13/19/23, buffer 4/5) sit 22–75 away. `pose_at` therefore applies a non-root
usage-1 track as `translation` when the first key is within `max(2, ¼·|bind offset|)` of the bind
offset (`is_local_translation`), and only the rest feed `solve_leg_ik`. Before this, every face
track was fed to the leg IK solver as a "target". Test
`bevy_bridge::rig_tests::face_lmt_animates_face_joints_locally` checks that every face joint stays
within 5 units of bind across all 13 blocks and that the face moves.

### 4.4 Face bank `pl0000FaA.lmt` **[C]**

Lives in the head package (`uPl00HeadLeonUsa/soft/chara/pl/pl0000/motsoft/`). It has 13
**standalone** blocks (ids 0-8, 100, 101, 102, 104; not lower/upper pairs, so play them by raw
index), 33 or 35 tracks each, 93-663 frames. The tracks are:
- rotations on 100-108: jaw/mouth 100-103 use buffer 6/7/11/15, 104-108 const or 11/13;
- eye rotations on 117/118 (35-track blocks only);
- usage-1 local translations on 100-122;
- one constant u4 on 255.

They resolve through the **head part's** remap (`pl0003.mod`, e.g. 100→12, 117→3). Bones 130-147
and 160-164 (hair / breast chains) have no tracks; they are presumably physics-driven (`.ctc`/`.ccl`
beside `pl0003.mod`). Block index 10 (id 101) is the most expressive (mouth opens, brows knit).

**Diagnostics:** `examples/probe_tracks.rs <mod> <lmt> [block]` prints every track of the merged
clip: bone_id → idx, region, parent, bind pos, usage, keys, key range°, how `pose_at` applies it
(rot / scale / rootpos / IK target / ignored / UNRESOLVED), and max deviation from bind; then
lists bones with no rotation track. `probe_weights.rs` dumps non-rotation track weights/refs.
`probe_face_blink.rs <lmt> <block> <bone_id>` prints a usage-1 track's y per frame (eyelid dips).

**Viewer playback [IMPLEMENTED]** (`re6_archive/src/face.rs`, `FaceLayer`):

- Each head part (`prig.socket.is_none()` parts) gets a `FaceLayer` built from the lmts in **its own**
  `motsoft/` dir whose stem ends in `FaA` — the same pairing the native head table encodes: one
  `…FaA` per head model (`pl0003`→`pl0000FaA`, `pl0103`→`pl0100FaA`, plus `_2`/`0193`/`0183`/`0173`
  variants), table at `BH6.exe` `0x015c3c90..0x015c42xx` (`{path, DTI 0x018710e8}` pairs). Other
  `motsoft` banks (e.g. `pl0100PeA.lmt`, personal/reaction faces) are **not** played: nothing shows
  the native per-state face selector picking them (its consumer code was not found).
- Default block = first non-empty block with `loop_frame >= 0`, else first non-empty (block 0).
  `FACE_BLOCK=<idx>` overrides, `NO_FACE=1` disables. Raw block index, 30 fps, `pose_at` with
  `loop_frame` wrap.
- Order in `play`: `animate_player` → `animate_face` → `animate_chains`, so face joints are posed
  before hair/necklace chains read them; `tick(0)` while the body is paused (`PAUSE`) so blinking
  stops with the rest of the animation. The viewer example (`examples/viewer.rs` `FaceAnim`) shares
  the same `FaceLayer`.
- Blinks live in the block-0 usage-1 tracks on eyelid joints 121/122, as a local `-y` dip of ≈0.25
  (Leon `pl0000FaA`: 7.65 → 7.39) / ≈0.5 (Helena `pl0100FaA`: 6.46 → 5.96) over ~8 frames:
  Leon 242–258 (min 245) and 530–537 (min 532); Helena 127–135 (min 130), 531–536, 547–553,
  583–588 (min 585).
- **Verification recipe (frame mapping matters).** Face blocks run at 30 fps while `play` updates at
  60 Hz, so `CAP_FRAME=N` samples face frame `N/2`: Leon's block-0 blinks are visible at
  `CAP_FRAME≈484–516` and `1060–1074`, **not** at 242–258. Front framing:
  `CAP_FRAME=496 CAM_FREE=-125,10,-33,155 ./scripts/re6cap.sh /tmp/blink.png s1200` — update 496 has
  both lids down, update 476 has the iris open. (An earlier note claimed a blink at
  `CAP_FRAME=247` vs `200`; that pair straddled face frames 123 vs 100 and differed only in the jaw,
  which is what made the eyelids look frozen.)
- **Which joint owns which region** — measured with `scripts/face_joint_sweep.sh <ids…>`, which
  translates one face joint 1.5 u downward and reports the changed pixels (frame 245, Leon head):
  100–108 jaw/lips/mouth corners (16–315 px), 109/110 cheeks (85/685), 111/112 lower lids
  (132/328), 113 outer lid corner (1), 114 brow outer (265), 115/116 brow inner (571/698),
  117/118 eyeballs (196/101), 119/120 brow outer (952/170), 121/122 upper lids (56/258). Binding
  reference: `probe_face_rig <head.mod>` prints each face joint's skeleton index, bind local and the
  bind-space centroid/extent of the vertices it dominates (eyeball 117 ≈ 2.8 u diameter, upper lid
  band ≈ 2.3 × 0.7 u).
- Amplitude: the authored lid dips are **partial** blinks — 0.25 u (Leon block 0), ≤0.62 u in any
  block of any `pl0*FaA` bank (`examples/probe_lid_scan.rs` census), sparse (≈1 per 10 s), while a
  1.0 u downward poke closes the eye completely. Played as-is the eyes never visibly close.
- **Blink overlay [INFERRED, `face.rs` `blink_env`]** — the native head class has **no**
  procedural blink: uPlHead (DTI `0x17ec3e4`) / head vtable `0x15c4c30` was walked function by
  function (vt+0x14 `FUN_00aabee0` update = joint constraints {2,3,4,5,10} + eye look-at
  `FUN_00d90f80(head,0x76,0x75)`; vt+0x24 `FUN_00aac6b0` = look-at registration, `mbMoveEye`
  `+0x31b8`, material param `0x1541922f` via `FUN_005c1770`; vt+0x3c/+0x88/+0xb4 cleanup/visibility)
  and no timer, random or lid write exists; `mBlink*` strings belong to `uBlinkPointLight` and
  `CloseEye` to an unrelated sm-object. Whatever drives native blinks lives in the (still
  unfound) face-motion selector. The viewer therefore adds an envelope on top of the authored
  pose: every 2–6 s (LCG, first at `BLINK_FIRST` = 2 s) lids 121/122 are blended toward
  `bind_y − BLINK_CLOSE` (1.0 u) with close/hold/open = 0.10/0.15/0.30 s; `min(0)` means an
  authored dip deeper than the target is never undone. `NO_BLINK=1` disables. Verify:
  `CAM_FREE=-125,10,-33,155 CAP_FRAME=126 ./scripts/re6cap.sh /tmp/closed.png s1200` (eyes shut;
  129/132 too) vs `CAP_FRAME=150` (open). Unit test `face::tests::default_face_block_animates`.
- **Lesson:** "the data has it" ≠ "the player sees it". When a feature looks broken, measure the
  amplitude that produces the visible effect (poke) and compare with the authored range before
  declaring the data sufficient.
- **Head look / head tracking (2026-10-29) [partly INFERRED].** RE6 keeps the character's head and
  eyes on a nearby threat while the body does something else — the clips alone do not, which is why
  a reload bows the head at the hands. Native pieces found: (a) the head class `uPlHead` registers a
  look-at target through `FUN_00aac6b0` (vt+0x24): `head+0x31b8` = `mbMoveEye` allow-flag,
  `head+0x31bc` = the *target object*, whose matrix at `+0xf0` is copied and pushed to the eye
  solver `FUN_00d88bc0(mode)` — mode 4 = "look at this", mode 2 = none; each mode change resets the
  eight target quats at `+0x30…+0xf0` to `DAT_0186dd80/84/88` (identity). (b) The update
  (vt+0x14 `FUN_00aabee0`) constrains joints `0x1769918 = {2,3,4,5,10}` — chest, neck, head, two
  more — which is where a head/neck turn lands. (c) The **player owns a `cPlAIEyeController`**
  (`cPlAIEyeController` string `0x16b9570`; registrar `0x014be2bd`: DTI `0x180adb8`, class size
  `0x40`, factory `0x14fc320`, record `0x16b75a4`) — the small per-player class that decides *what*
  to look at. Not found: the field names `mLookAttr` / `mLookActiveType` / `mLookJntNo` / `mLookType`
  / `mLookPos` are **not** player look params — they live in `soft/stage/stage_core.ahc`
  (`rAHCamera`/`rAreaHit` neighbours), i.e. stage camera/area-hit data. Viewer: `apply_head_look`
  (`src/bevy_bridge.rs`, bones 3 neck / 4 head, yaw 60° / pitch 35° clamp, 0.4/0.6 split, model-space
  target direction) called from `animate_player` with weight `upper_w` and target `Vec3::Z`, so the
  head stays level whenever an upper-body overlay owns it; F7 "Head look" (`Tuning::head_look`)
  toggles it, test `bevy_bridge::head_look_tests::*`. Ceiling: no second target source yet — when
  the viewer grows enemy actors, `cPlAIEyeController`'s job is to pick the target and nothing else in
  `apply_head_look` has to change.
- Note for future `pose_at` work: these eyelid tracks *are* usage-1 (position) on non-root bones,
  which `pose_at` normally drops (rigid-limb rule). They survive because part-only face joints are
  **roots** of the part skeleton, so the root branch applies them.
- Unresolved: the native **state → face block** mapping (idle/talk/damage/aim), blend weights,
  and eye-look targets (`mEye`/gaze). The viewer plays one looping block, so the face is alive
  (blinks, jaw idle) but does not react to gameplay.

---

## 4.5 Hair/accessory chain physics (`.ctc`) **[C — native solver ported from BH6.exe]**

Hair strands, ponytail, collar, belt and necklace bones have **no LMT tracks**. They are driven by
`uCnsTinyChain`, a Verlet chain solver whose data is the `.ctc` (`rCnsTinyChain`) beside the
model (Leon `pl0003.ctc` head / `pl0000.ctc` body; Helena `pl0103.ctc` head / `pl0100.ctc` body).
A companion `.ccl` (`rChainCol`) supplies collision shapes (§4.6). Layout and solver are taken
from the native code (loader `FUN_0120b2c0`, frame loop `FUN_0120fb70`); the earlier
"settings/is_root/weight" reading of this file was wrong and is retired.

```text
Header (0x3C): 0x00 'CTC\0'  0x04 u32 version(22)  0x10 u32 group_count  0x14 u32 node_count
   0x18 u32 attr  0x1C f32 step_time(1/60)  0x20 gravityScaling  0x24 globalDamping
   0x28 transForceCoef  0x2C springScaling  0x30 windScaling  0x34..0x39 u8 solve iteration
   counts: stretch, angle, model-col, self-col, scr-col, chain-col (all 1 in shipped files)
ChainGroup[group_count] — 80 B: one strand; nodes are consecutive across groups
   0x00 u32 node count   0x04 u32 flags (0x100 angle cones, 0x200 spring to rest, 0x2000 speed
   clamp, 1/2/4/8 self/chain/model/scr collision, 0x10000 spring target = animated pose)
   0x20 f32[3] gravity (cm/s²)  0x30 damping  0x34 trans-force k  0x38 spring  0x3C wind
   0x40 max speed  0x44 friction  0x48 reflect
ChainNode[node_count] — 96 B
   0x00 u8 bone_id  0x01 u8 flags (bit0 no spring, bit1 no cone)  0x02 u8 kind (1 pinned, 0 free)
   0x03 u8 keep_frame  0x04 u8 angle mode (0 none, 1 cone, 2 planar)  0x06 u8 col shape (1 sphere)
   0x08 f32 collision radius  0x10 f32[4][3] cone frame (x row = cone axis in parent frame)
   0x50 f32 angle limit (rad; cone HALF-angle = limit/2)  0x54 f32 mass  0x58 f32 stretch stiffness
```

`end = 0x3C + groups*80 + nodes*96` for every file. First node of each group is `kind 1` (pinned to
its animated bone); the group anchor frame is that bone's parent world rotation at the root's origin.

**Solver** (`bevy_bridge::ChainSim`, line-for-line port). Accumulate `min(dt, 0.05)`; in fixed
`step_time` substeps:
1. PRE (once per frame): pinned root = animated position; anchor frame from the parent bone.
2. Integrate free nodes: `v = (pos-prev)·(dt/prev_dt)·(1-damp)(1-globalDamp) + g·dt²
   [+ (rest_target-pos)·spring if flag 0x200]`; speed clamp `max_speed·dt` (flag 0x2000). Root motion
   is carried rigidly by `(1 - transForceCoef·k)` (k = 1 → full inertia, k = 0.3 → 70 % carried).
3. Stretch: per link, `f = L²/(|d|²+L²) - 0.5`, correction split by inverse mass (pinned end fixed).
4. Angle (flag 0x100): link direction clamped into the node's cone (axis = cone-frame x row in
   the running frame, half-angle `limit/2`), prev moved by `(1-reflect)` of the same delta; the
   running frame is rotated by the shortest arc from the bind rest direction to the solved link.
5. Model collision (flag 4) against the `.ccl`, with reflect/friction on `prev` (§4.6).
Writeback: each node's world rotation = running frame rotated by the shortest arc rest dir →
solved link; converted to parent-local rotations for FK.

### Helena necklace (2026-10-24) **[FIXED — native solver]**

`pl0100.ctc` group 4 is the necklace: bones 170→171→172 (parent bone 2), flags 0x100 (cones, **no
rest spring**), gravity -980, damping 0.1, k 1, cone limits 0.524/0.785/0.785. Groups 0–3 are hair
160–162 / 163–165 (spring 0.1, k 0.3) and the breasts 120–121 / 122–123 (gravity -300, see "Breasts are groups 2/3"). The old
stiff/hidden pendant came from the invented solver (spring toward bind on every chain, the parent
cap applied to the wrong segment, no cone frame), which forced a "keep root 170 static" workaround;
that workaround is removed. With the port, the necklace falls against its 15° cone and swings with
the torso. Capture `CHAR_ID=1 CAM_FREE=0,10,-80,135 CAP_FRAME=150` (scripts/re6cap.sh): pendant
visible and hanging on the chest, versus bind with `PHYS=0`. Test
`helena_necklace_sags_into_cone_and_swings` (sag 0.42 rad off axis; one Gauss-Seidel pass lets the
171→172 correction push past the 0.262 half-angle, as natively; swings under a torso slide).

`PHYS=0` disables all chain physics; `PHYS_MODEL=<stem>` filters by model; `PHYS_ROOT=<bone-id>[,...]`
keeps only groups whose root bone is listed; `COLL=0` disables CCL collision only.

### Breasts are groups 2/3 — not "collar flaps" (2026-10-28 corrected)

`pl0100.ctc` groups **2 and 3 are the breasts** (the earlier note called them collar flaps): bones
120→121 (left, mass 10/0) and 122→123 (right, mass 0/5), parent bone 2 (spine), flags `0x300`
(cones + rest spring), gravity -300, damping 0.2, `transForceCoef` 1.0, spring 0.1, cone limits
0.785 (~±22.5°), reflect 1 (left) / 0 (right). Node locals: 120 `(-7.127, 5.218, -6.255)`,
121 `(0, 0, 15)`, 122 `(+7.127, …)`, 123 `(0, 0, 15)`. With the file's `step_time` 1/60 the spring is
≈3 Hz at ζ≈0.32 — the small, well-damped bounce the game has; nothing else in BH6.exe jiggles a
body (string/semantic searches find only `uCnsTinyChain`). `Helena` body `attr = 0x0`, so native
runs the sim in **world space** with no model-motion carry (the `attr & 4` carry only applies on the
first substep of a frame), which is what the port does too.

Two viewer-only artifacts were fixed in the port rather than in the data:
1. **Render-time interpolation.** The native frame loop steps on a fixed `step_time` (1/60). On a
   display faster than 60 Hz the body would move smoothly while the free nodes only changed every
   2–3 frames (stair-step jitter). `ChainSim` now keeps `prev_frame` per node and slerps
   `prev_frame → frame` by `accum / step_time` for output only — the fixed-step feel is unchanged.
2. **Pose from the current frame.** `animate_chains` used to rebuild the skeleton pose from the
   *previous* frame's `GlobalTransform`s, i.e. one frame of lag behind the body. It now reads the
   current local `Transform`s (root mapped through `ChildOf`).

Interactive tuning: `F7` → **Character** (see `AGENT_HANDOFF.md`, Sweep 105) exposes gravity /
spring / damping / swing-limit multipliers for **Bust / Hair / Accessory** classes on top of the
shipped `.ctc` values (`ChainTune`, `ChainSim::tune`; 1.0× = the game's numbers).

**Diagnostics:** `examples/probe_chain.rs <mod> <ctc> [ccl]` prints header, groups and each node
(kind, angle mode/limit, mass, stiffness, radius, cone axis, resolved idx/parent). With a `.ccl`
it also prints colliders and node-to-surface distances.

## 4.6 Chain collision (`.ccl`, `rChainCol`) **[C]**

Fully reverse-engineered (`re6_archive::ccl`) and consistent across all 16 unique `.ccl` in the
game archives (1-4 shapes each). Little-endian:

```text
Header (0x10): 0x00 'CCL\0'  0x04 u32 version (0x00080618 everywhere)
               0x08 u32 count (1-4)  0x0C u32 data_size (= count*64)
Collider[count] — 64 B each from 0x10:
   0x00 u32 0
   0x04 i16 bone_a   (skeleton bone id → Model::resolve_lmt_bone)
   0x06 i16 bone_b   (capsule end bone; garbage for spheres: -1/0/15/2 seen)
   0x08 u8  shape    (0 = sphere on bone_a, 1 = capsule bone_a→bone_b)   0x09.. pad 0xCD
   0x10 f32[3] offset_a (bone_a-local)   0x1C f32 0
   0x20 f32[3] offset_b (bone_b-local; capsule end)
   0x2C f32 radius (cm)   0x30.. zero / 0xCD padding
```

`bone_a == bone_b` capsules (e.g. `16 16`, z -3 → -30) run along one bone. There is no RE6 code
path found through the `rChainCol` string (RTTI only); the consumer is `uCnsTinyChain` model
collision (`FUN_0120e7b0`, shape geometry `FUN_0120bc60`/`FUN_0120bdf0`). Leon's shapes resolve against the matching skeleton:

| file | shape | bone (idx) | bind centre | r | nearest nodes |
|---|---|---|---|---|---|
| `pl0000.ccl` | sphere | id 15 (41, chest) | (0, 113.7, 0.3) | 13 | hem 77/79 1.9 cm outside |
| `pl0003.ccl` | sphere | id 4 (2, head) | (0, 165.4, 4.9) | 6 | bang 132 **1.0 cm inside** at bind |

**Collision rule** (native `FUN_0120e7b0` → `FUN_01209530`): only groups with flag 4 collide. Each
free node sphere (CTC radius 0x08) is tested against every shape (sphere/capsule ends ride the
animated bones, `global · offset`); the push `normal·depth` is added to `pos`; `prev` gets the
reflect rule (normal velocity × `reflectScaling·group reflect`, 0 = killed) and friction (group 0x44).
Shapes act on the chain of the same model file only. Test `ccl_keeps_hair_outside_head`;
`capsule_push_depth` covers the closest-point math. Shape 2 (segment) and shape 3 are unused by
shipped data and not ported.

**Wind (native `FUN_012067d0`, decoded 2026-10-24) [STATIC ANALYSIS ONLY, not ported].** Applied in
the integrate step only when `windCoef = owner+0xa0·group+0x4c` (the group's CTC `0x3C` wind
value, scaled by header `0x30` mWindScaling) is non-zero:
- (a) if `owner+0x88 & 0x40`: scene query `FUN_00f07f70(scene, 8, nodeAABB(radius node+0x10),
  out, -1, -1)` returns up to 8 active wind-volume objects (global list `+0x70/+0x74` matched by DTI
  `DAT_01870b8c`, plus AABB-overlap list `+0x68/+0x6c` sorted by `FUN_01193310` priority; class
  `DAT_01870b6c` partitioned first); each contributes `obj->vtbl[0x58](&out, &nodePos)` ×
  `node+0x68` (per-node wind weight) × `windCoef` × dt².
- (b) a constant world wind vector `owner+0x240` (vec3) × `node+0x68` × `windCoef` × dt² × 0.5.
  The writer of `owner+0x240` was not found (literal searches too noisy).
Port: add `wind_vec · node_weight · group.wind · hdr.wind_scaling · dt² · 0.5` to the Verlet step
(`re6_archive/src/ctc.rs` already parses `wind_scaling` and group `wind`); stage wind volumes
(rain/fans) need the XFS/SDL wind objects, not yet identified.

---

## 5. Bone-id resolution (remap table)

`TrackDef.bone_id` is an LMT-space id; the importer maps it to a scene bone through the model's
remap table: `scene_idx = remaptable[bone_id]` (0-based; the MaxScript's `[id+1]` is a 1-based-array
artifact). A `scene_idx == 255` for a non-root id means that bone is not enabled in this skeleton
and the track is skipped. The root sentinel is `bone_id == 255` (Leon's two root tracks, usage 3/4).

**Table location (verified).** The 256-byte table sits **immediately after the bind matrices** at
`bones_offset + n*24 + n*128` (= `0x2090` for pl0000, n=54), *not* at the header's `bone_map_offset`
(0x28 = `0x2190`, which points at per-primitive remap *groups*). For pl0000 the first 54 entries are
valid (`remap[0..20] = [0,1,2,3,4,5,6,7,8,9,14,15,16,17,18,41,42,43,44,45]`), the rest `0xCD`/255
padding. `model.rs` parses this into `Model.bone_remap` and `Model::resolve_lmt_bone(bone_id)`
returns the skeleton array index (falls back to a direct 1:1 map when no table is present).
Cross-walk is **done** (test `resolve_lmt_bone_remap`).

---

## 6. Rust API (`re6_archive::lmt`)

```rust
Lmt::parse(&[u8]) -> Result<Lmt, LmtError>
struct Lmt      { version: u16, blocks: Vec<AnimBlock> }
struct AnimBlock{ id: usize, bone_count: u32, frame_count: u32, loop_frame: i32, tracks: Vec<Track> }
struct Track    { bone_id: u8, usage: u8, buffer_type: u8, weight: f32,
                  reference: [f32;4], frames: Vec<KeyFrame> }
struct KeyFrame { time: u32, value: TrackValue }
enum  TrackValue{ Quat([f32;4] /*w,x,y,z*/), Vec3([f32;3]) }

// Sampling & application (added for live playback):
Track::sample(&self, t: f32) -> Option<TrackValue>  // nlerp quat / lerp vec3 between the 2 bracketing keys (native), clamps ends
Model::resolve_lmt_bone(&self, bone_id: u8) -> Option<usize>  // remap → skeleton array index
Lmt::clip(&self, i) -> Option<AnimBlock>  // block i merged with its layer sibling id^1 (play this)
AnimBlock::play_time(&self, t: f32, looping: bool) -> f32  // wrap into [loop_frame, frame_count-1] (§7.2)
bevy_bridge::pose_at(block, model, bind_locals, parents, t, conjugate) -> Vec<Transform>  // one per joint, incl. leg IK
```

Tests (`cargo test --lib`): `parse_leon_lmt` (12 blocks, keys non-decreasing, quats ~unit, type
agreement); `sample_lerps_and_clamps` (vec3 interpolation & clamping); `sample_quat_nlerp_is_unit`
+ `sample_passes_through_every_key` (nlerp hits each key exactly and stays unit length);
`sample_is_per_segment_linear_with_no_smoothing` (mid-segment sample is the nlerp midpoint and a
flat neighbour cannot bend the segment past its endpoints); `resolve_lmt_bone_remap` (known id→index
entries, root 255 → None, all resolved indices in range).

---

## 7. Live playback (implemented) & open items

**Pipeline (done).** `pose_at` (§6) samples a block at frame time `t` and returns one parent-relative
`Transform` per joint; the viewer's `animate` system drives the §9.1 rig entities each frame. Run:

```
cargo run --example viewer --features viewer -- <model.mod> [bank ...]
#   bank = a loose .lmt, or a .arc (every LMT inside is loaded in memory), e.g.
#          ../nativePC/arc/DX9/PlayerBase.arc  → pl0000CoA AcA DmA InA BhA BhB em1000CoC
#   no bank argument → every `.lmt` in the model's own `<pkg>/soft/<x>/motsoft/` dir is loaded
#          (so `viewer pl0000.mod` plays pl0000PeA's clips instead of sitting in T-pose)
#   LMT_BANK=<substr>  start bank by name (e.g. AcA; default: first)
#   LMT_BLOCK=<i>  start on the clip containing lmt.blocks[i] (default: first clip)
#   LMT_FPS=<n>    playback rate (default 30)
#   CONJ=1         conjugate quats (handedness flip) if rotations look mirrored
#   FRAME=<n>      start paused on frame n (also the head's face-block frame, see §4.4)
```

**Interactive controls.** The `animate` system holds a playback `cursor` (in frames) in `AnimState`
and advances it by `delta_secs * fps` each frame. Keyboard: **Space** play/pause, **←/→** scrub ±1
frame (hold **Shift** for ±10, which also pauses so the frame holds), **L** loop toggle,
**↓ / ]** next clip, **↑ / [** previous clip (wraps; clips = `Lmt::clip_starts()`, one per layer pair),
**B / Shift+B** next/previous bank (resets to clip 1), **R** toggles world root motion vs in-place.
Banks that fail to parse or have no clips are skipped with a warning. A UI header (and the log on
every change) shows `bank b/B name  clip n/N  block A+B  T tracks (lower + upper)  F frames @ fps  frame k  [root motion|in place]`. The cursor goes
through `AnimBlock::play_time` (§7.2). When looping it wraps into the clip's loop region; otherwise
it holds the last key. The header suffix shows `loop@N` (file loop frame), `one-shot (forced loop)`
(`loop_frame = -1`, replayed from 0 for viewing), or `no-loop`. Defaults: playing, looping. The face
clip always loops via `play_time`.

**Skinning binding.** Each mesh entity carries a `SkinnedMesh { inverse_bindposes, joints }` built by
`build_rig` (`bevy_bridge.rs`): the bone tree is spawned as a parent-relative entity hierarchy, and
`ATTRIBUTE_JOINT_INDEX`/`ATTRIBUTE_JOINT_WEIGHT` from each `DecodedPrimitive` map straight onto the
Bevy mesh. `animate` writes only the joint entities' local `Transform`s; Bevy's skinning pass does
the vertex deform from those + the inverse bindposes (so the hierarchy composition in §9.1 of
`MODEL_FORMAT.md` is what actually drives the skin).

Verified end-to-end on `pl0000.mod` + `pl0000PeA.lmt`: `animating: block 0, 12 tracks, 105 frames @
30fps`, joints pose live with no panic. Visual handedness/axis sign is the remaining eyeball check
(toggle `CONJ`).

**Interpolation (native: per-segment linear, C0 — no smoothing).** `Track::sample` reads only the
two keys that bracket `t`: **nlerp** for rotation quaternions (short-arc sign flip, then normalized)
and **lerp** for position/scale vec3s. Verified in the binary, 2026-10-30:

- The key-list evaluator is `FUN_01213fa0(out, table, time)`; it looks the buffer type up in the
  record table at **`0x017adbe8`** (12-byte records `[keyStride, timeFn, evalFn]`) and calls
  `timeFn` for the bracketing pair, then `evalFn(out, keyA, keyB, u)`.
- Buffer type **14** (quaternion) → **`FUN_012161a0`** = nlerp with a hemisphere flip (`if dot < 0
  negate B`), renormalized. There is no `slerp`, no `squad`, no tangent term anywhere in the table.
- Buffer type **4** (vec3) → **`FUN_01214440`** = `a + (b - a) * u` on the 1/65536-scaled shorts.
- The motion blend node `FUN_00fad1c0` blends per-source samples with weights and **renormalizes**
  the accumulated quaternion (`1/SQRT(...)` on `local_610…local_604`) — the normalization lives in
  the blender, not in the key evaluator.
- Full record table (read 2026-10-30 at `0x017adbe8`, index = buffer type, 12-byte records): **3** →
  stride 16 / eval `FUN_01214360`; **4** → 8 / `FUN_01214440` (vec3 lerp); **5** → 4 /
  `FUN_01214620`; **6** → 8 / `FUN_01214800`; **7** → 4 / `FUN_012153b0`; **8** → 12 /
  `FUN_01214b70` with a **foreign time function `0x00c438d0`** (its own time accumulation, not the
  shared `FUN_012152xx` relframe reader); **9** → 16 / `FUN_01214c50`; **11/12/13** → 4 /
  `FUN_01215720` / `FUN_01215ac0` / `FUN_01215e30`; **14** → 6 / `FUN_012161a0` (quat nlerp); **15** →
  5 / `FUN_012165e0`; **17** → 4 with **no evaluator** (`0x00765790`, same stub as the unsupported
  types); **19** → 8 / `FUN_01214e30`; **20** → 4 / `FUN_01214e60`; **21** → 2 / `FUN_01214ee0`.
  Types 0/1/2/10/16/18 all resolve to `0x01214320`, the unsupported-type stub. `keyStride` is the
  evaluator's per-key record width, so it also pins the wire format: 14 → 6 bytes confirms the
  3×u16 packing the port already decodes, 21 → 2 and 15 → 5 are narrower formats the port does not
  see in player LMTs.

Consequence for the port: the curve is **C0 per segment**, so a key surrounded by unevenly spaced
neighbours produces a *velocity step* — exactly what retail does. This used to be uniform
Catmull-Rom (vec3) + squad (quat) here, which over-smoothed and could overshoot keys the game never
overshoots. Removed 2026-10-30; the `squad`/`quat_intermediate`/`slerp` helpers went with it.
(RE6's quantized encodings store **no on-disk bezier control points** — the legacy types 2/3/5
tangents exist only in the `ver<=55` MaxScript decoders we don't use.)

**Open:**

- **`joint_type`** (TrackDef 0x02, now `Track::joint_type`) semantics unconfirmed: 0 everywhere
  except body rot ids 16/20 (29). It does not mark IK targets (§4.3).
- **Hand IK** is done (§4.2.1) and verified on every Leon bank (§4.2.2). Open: CoA block 55 targets are
  out of reach, and ids 9/14 keyed offsets (probably weapon/prop attach) are not used.
- **Hair/collar chains**: native `uCnsTinyChain` port (§4.5/§4.6). Not ported: wind (formula now known, §4.6 end), self /
  chain-chain / scr collision (no shipped group sets those flags with data that matters here),
  CCL shape 3, and cross-model collision (head hair vs body chest sphere — native wiring unknown).
- **Other banks** — every LMT in the game now parses cleanly (§3.1). Not yet verified per bank: whether every bank uses the even/odd layer-pair split (CoA/AcA/DmA clip 0 do: 12 lower + 26 upper).

**Parts & reproducible shots.**
- The viewer auto-attaches sibling part models (head `pl0003`, hands `pl0001`/`pl0002`; see
  `MODEL_FORMAT.md` §3.3). Use `PARTS=0` for the bare body.
- `SHOT=<png>` saves one frame and exits, for regression screenshots without a window manager. It
  combines with:
  - `FRAME=<n>`: start paused on that frame;
  - `INPLACE=1`: start without root motion;
  - `YAW=<deg>`: fixed camera angle;
  - `ZOOM=<f>`: orbit-distance factor;
  - `LOOK_X`/`LOOK_Y`: aim point.

**Face animation.** When the head part's package has `soft/.../motsoft/*.lmt` (Leon:
`pl0000FaA.lmt`), a `FaceAnim` resource poses the head's 47 part-only joints with `pose_at` on the
head model/rig. Shared neck/head joints stay body-driven. The face loops at 30 fps and pauses with
the body.
- **F**: next face clip.
- `FACE_BLOCK=<i>`: start on a given block.
- `NO_FACE=1`: disable face animation.

Shot of the open-mouth clip: `FACE_BLOCK=10 FRAME=80 SHOT=f.png YAW=10 ZOOM=0.12 LOOK_Y=165`.

**Hair/collar/necklace physics.** In `examples/viewer.rs`, models with a sibling `.ctc` get a
`Chain` in `ChainPhys` (Leon body `pl0000.ctc` and head `pl0003.ctc`). In the Mercenaries viewer,
`examples/play.rs` now has a working-tree path that loads sibling CTC/CCL files for the body and
own-joint parts, then steps `ChainSim` after player posing. For Helena, the logs report
`pl0100.ctc` body 5 groups / 13 nodes and `pl0103.ctc` head 10 groups / 27 nodes. The solver reads
propagated `GlobalTransform` (one frame of lag), then writes back only driven bone rotations;
the necklace now hangs and swings natively (§4.5).
- `PHYS=0`: disable chain physics.
- `PHYS_MODEL=<stem>` / `PHYS_ROOT=<bone-id>`: isolate a model or CTC strand while debugging.
- `COLL=0`: keep physics but ignore the `.ccl` collision shapes. The log line reports the collider
  count per chain.

### 7.1 Root motion (bone id 255) **[C]**

Id 255 is not in the `.mod` remap table (it is the **character root / world node**, not a skeleton
bone). The lower-body layer carries its usage-3 rotation and **usage-4 world position** (clip 0: 60
keys, (0,0,0) → (25.7, 0, 97.8), i.e. the dive travels about 1 m forward).

- `root_motion_at(block, t, conjugate) -> Transform` samples those two tracks.
- `apply_root_motion(pose, parents, world)` premultiplies every root joint (`parents[i] == None`).
- This runs **after** `pose_at`, because the leg-IK targets (§4.2) are in character space and must
  be solved before the whole body is moved.
- The viewer's orbit camera follows the moved hip, so the character stays framed. **R** switches to
  in-place playback, which skips `apply_root_motion`.
- Test: `root_motion_moves_whole_skeleton` (the last frame of clip 0 ≈ (25.7, 0, 97.8)).
- Open: the game probably accumulates root motion across loops; the viewer resets it at each wrap.

### 7.2 Loop region (`loop_frame`) **[C]**

`examples/probe_loop.rs <lmt>...` prints each block's `frame_count`, last key time, `loop_frame`,
and the largest rotation-track angle between the loop frame and the last frame ("seam"):

- The **last key is always at `frame_count − 1`**, so the timeline ends there. The old
  `rem_euclid(frame_count)` wrap held the last pose for one extra frame and then popped.
- **`loop_frame = −1` is a one-shot.** All 12 PeA blocks are one-shots, with 0↔last seams of
  23–135° (dives, rolls, get-ups, not cycles). In FaA only ids 3 and 102 are one-shots.
- **`loop_frame ≥ 0` is the frame the clip wraps back to.** `[0, loop_frame)` is an intro that plays
  once, and `[loop_frame, end]` repeats. The pose at `loop_frame` matches the last frame better than
  frame 0 does: FaA id 4 (loop 103) has a 4.5° seam vs 14.2° to frame 0, id 2 (loop 43) 2.0° vs
  3.4°, id 6 (loop 29) 0.7° vs 1.1°. `loop_frame = 0` blocks are plain cycles with 0.1–8° seams.

`AnimBlock::play_time(t, looping)` maps an unbounded cursor onto the timeline:
`t ≤ end → t`. Past the end, a non-looping clip holds `end`, and a looping one returns
`start + (t − start) mod (end − start)`, where `start = loop_frame` (or 0 for a one-shot that is
being looped anyway). Test `lmt::tests::play_time_honors_loop_frame`. The merged clip (`Lmt::clip`)
keeps the even (lower) block's `loop_frame`. Both layers carry the same value on PeA.

### 7.3 Weapon firing chain (ready → fire → recoil) **[C]**

Player action classes come from BH6.exe RTTI (`cPlAction_pl_act_weapon_*`, DTI ctor found by name
string; vtable slot [6] = init, [7] = update):

| action | vtable | init | update | motion |
|---|---|---|---|---|
| `pl_act_weapon_ready_begin` | 0x16b3030 | 0xdc0c40 | 0xdc0e20 | state 0: layer 2 `0x59` + layer 0 `0x58`, or `0x57`/`0x56` (toggles `+0x1c` when `player+0x2f21`); kind-variant 0x1c8 |
| `pl_act_weapon_ready_loop` | 0x16b2610 | 0xdc1340 | 0xdc1510 | normal init explicitly sets layer 2 to `0x5b` (=91); posture flags only thereafter (0x126 = special/crouch branch) |
| `pl_act_weapon_ready_end` | 0x16b305c | 0xdc1960 | 0xdb34f0 | normal update sets layer 2 to `0x5d` (=93); LMT sibling 92 is lower-body data, not set by this call |
| `pl_act_weapon_fire` | 0x16b3088 | 0xdd5380* | 0xdd57c0 | `flags & 0x1c` dispatches action category; category 8: bit `0x800` clear selects `0x92` (=146), set selects `0x54` (=84); category 0 selects `0x54/0x55`, 4 selects 124, 0x10 selects 166/167, with kind variants 0x1c8–0x1d4; raycast `FUN_00472a20`, bullet spawn `FUN_00cfc8e0`, re-fire check `is_action_bit_set(this,0x1e,0,2)`, motion end `FUN_0048b0e0(2)` |
| `pl_act_weapon_reload` | 0x16b30b4 | | | |
| weapon `wp_act_fire` | 0x16bed24 | 0xe4b9f0 | 0xe49a90 | weapon motion 2 |
| weapon `wp_act_ready_loop` | 0x16becd4 | 0xe4b8a0 | | weapon `vtable+0x74` playMotion(0), or 0x16 for kind 0x117xx |

*The fire init pointer at 0x00dd5380 is not currently a Ghidra function start; the update at
0x00dd57c0 is valid. Do not treat the table's init address as a decompiled result.*

ready_begin state 2 runs aim IK (`FUN_00a5f0c0`), ready posture groups (`FUN_00a56180`), and
`FUN_00fa5600` `DAT_0178dd5c` times per frame until `FUN_00fa8180` reports motion end. On the normal
ready-begin path `pl_weapon_ready_begin_update` (0x00dc0e20) sets layer 2 to 89 and layer 0 to
88 (or layer 2=87 / layer 0=86 when the ready variant toggles); `pl_weapon_ready_loop_update`
(0x00dc1510) later sets layer 2=91, and `pl_weapon_ready_end_update` (0x00db34f0) sets layer 2=93. In fire category 8, `fire_action+0x10 & 0x800` is the strongest native aimed/no-Aim candidate (set selects motion 84; clear selects 146), but its setter and exact semantic meaning are not yet traced; clip 146 is therefore only a candidate no-Aim/hipfire motion. `set_paired_body_motion`
(0x00a458e0) dispatches a paired motion by calling actor vtable+0x200 for layer 0
with id `param_2`, then layer 2 with id `param_2+1`. Thus even ids are the lower-body slot and the
odd sibling is the upper-body slot. This is runtime layer selection, not a single merged full-body
motion call. The viewer now samples the odd sibling through `Moveset::upper_clip` as a separate
layer-2 overlay over the active locomotion pose; this keeps firing/aim tracks from replacing gait.

Clip data (`pl0000BhA`, identical in `uWp1012`; stance banks override, `examples/probe_fire.rs`,
`FRAMES=..` to pick sample frames). Wrist = bone 8 local u1 (chest frame):

| ids | frames | loop | role | evidence |
|---|---|---|---|---|
| 80/81 | 39 | −1 | raise from low | |
| 82/83 | 71 | 0 | low-ready loop candidate | even/lower 82 wrist [−15.8,−39.4,38.0]; root bone 255 usage-4 reaches z≈−150.7 cm by f70, so applying lower 82 as full-body motion walks backward; odd 83 is the upper sibling |
| 86/87, 88/89 | 24 | −1 | ready_begin (two variants) | end pose = 84 f0 (wrist [2.6,16.5,45.6]) |
| 90/91 | 81 | 0 | aim hold (ready_loop) | static, same pose |
| 84/85 | 43 | 0 | fire | f0 = end = aim pose; recoil peak f2–4 (wrist z 45.6 → 42.8); event SE 1235 @ f25 |
| 92/93 | 29 | −1 | ready_end | aim → low |

Stance overrides of 84/85: `SpA` (shotgun) 91 f with the pump (left wrist z 42.4 → 28.6 @ f20,
left IK target 253 pulls back f40–50, events SE 1215/1210 @ f40), `ArA` 31 f, `ShA` 61 f, `SsA` 57 f,
`MaA` 47 f, `MrA` 71 f, `BoA` 80 f (grenade), `KnA` 59 f.

**Weapon action bank** `uWp<id>/soft/chara/wp/wp<id>/motsoft/wp<id>AcA.lmt` (firearms only; none
for 1173/1090). Block 2 = fire, keyed on the weapon's own bones: 1012 bone id 1 (slide) translates
6.5 cm at f5 and returns by f9; 1020 bone id 1 (pump) 7.2 cm at f43–49 — in sync with the SpA hand
pull. Rotations are 0° on all bones (translation-only). Decoded with the same `pose_at_opts` path
(no conjugate, no hand IK).

**Native input and action evidence (BH6.exe):** `void __thiscall poll_keyboard_directinput(void *this,uint *action_bits)` (0x00f48410) polls keyboard (`GetAsyncKeyState`, pressed when bit `0x8000` is set) or DirectInput (0x100-byte device
state; mapped nonzero bytes become pressed bits); `update_input_bit_edges` (0x00f48680) tracks
previous/current bitsets and derives press/release edges. These
decompilations expose no analog trigger-byte threshold. `sPad::Map::MAP_LT` (0x0150ea94), `MAP_RT`
(0x0150ea6c), `MAP_LB`/`MAP_RB` and stick mappings exist; `load_default_pad_mapping` (0x00460260) reads
`default_mapping.ini`; `map_pad_control_binding` (0x0045ced0) and `compute_controller_axis_ranges` (0x0045be80) map configured controls/axes. The checked `default_mapping.ini` has six controller GUID sections, each assigning `LT=7`, `RT=8`
(`LB=5`, `RB=6`). `map_pad_control_binding` maps code 7 to mask `0x800` / code `0xC`, and code 8
to `0x34f` for device type `0x10000`; the DirectInput poll path treats mapped nonzero state bytes
as pressed. These mappings do not establish a hardware analog threshold or which internal action is
bound to LT/RT. Static
BH6.exe's normal import table shows `DINPUT8.dll` / `DirectInput8Create`, but no `XINPUT1_3.dll`
import descriptor or `XInputGetState` stub. Ghidra's namespace list includes `XINPUT1_3.DLL`, but
its symbol search found no XInput function/import stub; the `XINPUT1_3.dll` literal (0x017050c0) has
only a data xref from 0x017362d8, so dynamic loading remains unproven. Do not inspect the external
DLL. String/xref shortlist: `cPlAction_pl_act_weapon_ready_begin`
(0x016b4588), `_ready_loop` (0x016b45ac), `_ready_end` (0x016b45d0), `_fire` (0x016b45f4) name the
action classes; `TriggerR` (0x01525408) and `TriggerL` (0x01525414) have data xrefs only from field-registration
function `FUN_005ace10`; related `mTriggerL/R` metadata is registered by `FUN_00d9c150`. Neither is a
proven trigger reader. `mXInput` (0x016e6734) is referenced by reflection/registration
`FUN_00f45cb0`; `XInputDevice_%d` (0x015108fc) is formatted by `format_controller_device_name`
(0x0045d840) when controller descriptor byte `+3 > 3`, using index byte `+2`; the routine registers
that descriptor name but does not poll state. `controller_slot_descriptor` (0x00f44530) only returns
a slot record at `base + index*0x2d8 + 0x40`. This indicates a controller class/name, not proof of
XInput trigger polling. No literal `hipfire`, `R1`, or `L1` action label was found; shoulder labels are
`MAP_LB`/`MAP_RB`.
Fire update `pl_weapon_fire_update` (0x00dd57c0) also calls `is_action_bit_set(this,0x1e,0,2)`, an internal action-bitset test: `undefined4 __thiscall is_action_bit_set(void *this,byte input_bit,int bit_index,int action_index)` computes `action_index*0x50+bit_index` then tests `1<<(input_bit&0x1f)` at `this+0x4c0+4*(action_index*0x50+bit_index)`. Thus this call tests bit 30 at `this+0x740`. It is a contextual/re-fire action query after input has been mapped, not
the hardware poller or proof of which physical control supplies the bit. `map_actor_action_state` (0x00cc71a0) converts actor action codes to state masks (e.g. 0x113–0x115→0x1000, 0x116→0x2000); it likewise does not poll
a device.

> **Correction (Sweep 20):** `this+0x4c0` is the owner model's motion-layer event block — layer
> `L` at `model+0x3b0+L*0x140`, current LMT event bits at layer `+0x110`, one u32 per event
> collection (`+0x4c0+4*(L*0x50+coll)`). So `is_action_bit_set(player, bit, coll, layer)` tests an
> **LMT clip event bit** of the clip playing on layer `L`, not an input bitset (`0x1e,0,2` = layer-2
> coll-0 bit30). `FUN_005e1800` is the rising-edge variant. See §7.24.

**Decompiled function summaries (Ghidra):**

- `poll_keyboard_directinput` (0x00f48410; output parameter `action_bits`) builds the current input bitset:
  its keyboard path tests `GetAsyncKeyState`'s `0x8000` bit, while its DirectInput path reads 0x100
  state bytes and maps nonzero bytes. Neither branch exposes an LT/RT analog threshold.
- `void __fastcall update_input_bit_edges(int input_state)` (0x00f48680) calls the poller, moves current bits to the prior-state buffer, and derives edges; it does not decide Aim/Fire semantics.
- `map_pad_control_binding` (0x0045ced0), signature `void __thiscall map_pad_control_binding(void *this,int mapping_object,int *logical_control_code,int *mapped_button_codes,undefined4 *mapped_control_codes,undefined4 axis_config,undefined4 axis_mode)`, converts configured control numbers to device-specific input codes. The default `LT=7` enters case 7 (mask `0x800`, code 0xC); `RT=8` enters case 8 and yields code `0x34f` for device type `0x10000`. This mapping does not identify the corresponding gameplay actions or a trigger threshold; its mask
`0x800` is not proven to be the separate `fire_action+0x10` selector bit with the same numeric value.
The observed callers `FUN_005f0be0` and `FUN_005f1f10` use converted codes to build controller HUD/prompt
layout, so their xrefs do not establish the player Aim/Fire binding either. `find_controller_axis_slot`
(0x00f49510) scans 0x30-byte configured records and returns the first whose code masked with `0xfff`
matches the requested code; this is a lookup helper, not an axis-value/trigger poller.
- `void __fastcall pl_weapon_ready_begin_update(int ready_action)` (0x00dc0e20) uses state phase 0 to set layer2/layer0 to
  89/88 or 87/86; bit `0x02000000` selects a special 0x1c8 path. Ghidra parameter renamed
  `ready_action`.
- `void __fastcall pl_weapon_ready_loop_update(int ready_loop_action)` (0x00dc1510) normal phase 0 explicitly issues the layer2
  motion call for 91; its later work updates posture/aim state. Ghidra parameter renamed
  `ready_loop_action`.
- `void __fastcall pl_weapon_fire_update(int fire_action)` (0x00dd57c0) computes local `posture_flags =
  *(uint *)(fire_action+0x10)&0x1c`; for category 8, `(flags&0x800)==0` selects 146 and bit set
  selects 84. Ghidra parameter/local renamed `fire_action` / `posture_flags`; the bit's setter and
  semantic meaning remain unknown.

**What is and is not verified:** native `pl_act_weapon_ready_begin` selects lower/upper motion pairs
88/89 or 86/87; the normal ready-loop updater sets upper layer 91, and ready-end sets upper layer
93. In fire update `pl_weapon_fire_update`, `flags&0x1c==8` chooses 146 if action bit `0x800` is clear and 84
if set. No setter/xref yet proves `0x800` means Aim, and no native action function found so far
selects 80 or 82. Therefore 146 is a verified alternate fire-branch motion and only a provisional
hipfire candidate; 80/82 are low-ready asset clips, not a verified native hipfire chain. Native
Aim↔hipfire transition and trigger thresholds remain unresolved. `FUN_00dd5380` is an old init
address from the RTTI table, but Ghidra currently does not recognize a function starting there.

Viewer mapping in `examples/play.rs` (provisional): RMB / LT≥0.5 holds Aim; LMB / RT≥0.5 fires;
aimed route overlays upper siblings 87/89→91 and 85→91, no-Aim route overlays 147→83. Trigger
thresholds are viewer choices, not recovered BH6 values. RT/LMB may also be a contextual counter
prompt when a zombie begins an attack; counter action is not implemented. Layer-2 actions now advance
independently of locomotion, so gait changes do not cancel Aim/fire. Clip 82's even/lower sibling
contains root u4 displacement ≈−150.7 cm Z by f70. `upper_clip` strips root id255 from the action
overlay; only the locomotion layer contributes actor root motion, avoiding the former backwalk. This
does not prove native 82/83
as the hipfire follow-up. Camera XFS entry 1 remains an unlabeled, provisional Aim view
(`AIM_CAM_ENTRY`, default 1); no native action→camera mapping has been proven. The viewer uses a
procedural hipfire camera impulse only.

Aimed fire is accepted on 90 or after `FIRE_REFIRE` frames (12) into 84, only once the crossfade
has finished. The grip solver senses the support hand in the pump's bind frame (−Δpump), so left
fingers stay on the moving forend. Physical controller trigger thresholds have not been tested.

### 7.4 Ghidra pattern sweep: action table, fire categories, quick shot **[C] [STATIC ANALYSIS ONLY]**

> Supersedes the "setter of `0x800` unknown" and "146 = hipfire candidate" statements in §7.3.
> All addresses are BH6.exe (Steam, image base 0x400000).

**MtDTI pattern (replaces MSVC RTTI).** BH6.exe has no usable MSVC RTTI. Every class registers an
`MtDTI` descriptor from a static initializer: `MtDTI::MtDTI` = `0x00e67920`, called 8,344 times as
`push 0;push 0;push 0;push size;push parentDTI;push "name"; mov ecx,DTI; call 0xe67920;
mov [DTI],dtiVtable`. A DTI vtable is `[0x878f20, newInstance]`; `0x00e67c50(DTI)` returns the class
allocator (`alloc->vt+0x1c(size, 0x10, …)`). Each object's vtable slot 4 (`GetDTI`) returns its DTI
address. Parsing all ctor call sites gives the full class tree with object sizes. Examples:

| class | DTI | parent | size |
|---|---|---|---|
| `uPlayer` | 0x17e6b60 | `uCharacter` (0x3a50) ← `uBioModel` (0x2f20) ← `uModel` | 0x5180 |
| `uPl00Leon` | 0x17eaea0 | `uPlPlayer` (0x5220) | |
| `cPlAction` | 0x1809b58 | `cAction` | 0x1c |
| `cPlAction_pl_act_weapon_fire` | 0x18096f8 | `cPlAction` | 0x28 |
| `…_weapon_ready_begin` / `_ready_loop` / `_ready_end` | 0x180a018 / 0x1809c58 / 0x180a078 | | 0x2c / 0x24 / 0x1c |
| `…_weapon_reload` | 0x1809d58 | | 0x24 |
| `…_weapon_comn_quick_shot` | 0x1809838 | | 0x40 |
| `cPad` | 0x1808f38 | `MtObject` | 0x208 |
| `sPad` / `sPad::Pad` / `sPad::Map` | 0x186e8ec / 0x186e92c / 0x186e90c | `cSystem` / `MtObject` | 0x2e50 / 0x2d8 / 0x140 |

**cAction object / vtable (all player actions).** Factory e.g. fire `0x00dae390` allocates 0x28,
calls base ctor `0x00d02520` (zeroes +4..+0x14, +0x18 = 0), writes vtable `0x16b3088`.

```c
struct cAction {            // base of every cPlAction_*
  void**  vt;               // +0x00
  int     refcount;         // +0x04 (release = vt[9] 0xd02570)
  int     _08;
  int     param_a;          // +0x0c  setParam arg 1
  uint32  flags;            // +0x10  setParam arg 2 == static action-table flags (below)
  uint8   phase;            // +0x14  per-action state machine (fire: 0..4, jump table 0xdd7128)
  uPlayer* owner;           // +0x18
};
// vt slots: 0 dtor | 1 0xaf6e90 (ret 0) | 2 0x4493f0 (ret 1) | 3 0xee2a50 nop | 4 GetDTI
//           5 0xd02550 setParam(a,b){+0xc=a; +0x10=b} | 6 init | 7 update | 8 per-class
//           9 0xd02570 release | 10 0xe05250 (owner: 0xa45ec0(0x10000000, 0.0))
```

**Player action table — this is what sets `fire_action+0x10` (incl. `0x800`).** `uPlayer` vtable
`0x15ab678`: slot `+0x1c4` = `0x00a4f980` returns table `0x0176ab90`; slot `+0x1c8` = `0x00a4f990`
returns count `0x2cd` (717). Each entry is 8 bytes `{MtDTI* actionClass, uint32 flags}`. The flags
are static per entry and are copied into the instantiated action's `+0x10` via `setParam`. So the
"setter" of `0x800` is the choice of action-table index, not a runtime toggle.
`pl_act_weapon_fire` appears at many indices; the ones that matter:

| idx | flags | `flags&0x1c` | context (from neighbouring entries) | fire motion (lower/upper) |
|---|---|---|---|---|
| 36 | 0 | 0 | normal standing aim → fire (follows ready 33/34/35, reload 37) | upper-only 85 over locomotion; lower 84 only if layer 0 already 84 / standing |
| 104 / 105 / 119 | 5 / 6 / 4 | 4 | cover group A (peek L/R / blind) | 124/125 (+ variants 0x1ca/0x1cc/0x1d2) |
| 147 / 148 / 162 | 9 / 0xa / 8 | 8 | cover group B, crouched behind cover (peek L/R / blind) | **146/147** |
| 174, 286–288 | 0x808 | 8 | cover B **popped up over the top** (`cover_wall_weapon_ready_*` 0x808) | 84/85 (0x1c8 for kind 0x103 alt) |
| 197/198/212, 236/237/251 | 0x45/0x46/0x44, 0x49/0x4a/0x48 | 4 / 8 | second cover set (bit 0x40) | as cat 4 / 8 |
| 263, 302–304 | 0x848 | 8 | cover set 0x40 popped-up | 84/85 |
| 306/307, 315, 433/438 | 0x10 | 0x10 | lying-down / prone | 166/167 |
| 416 | 0x800010 | 0x10 | slide → fire | 166/167 |
| 423–426 | 0x2010/0x4010/0x8010/0x10010 | 0x10 | prone, directional | 166/167 |
| 497 | 0x1000000 | 0 | bike | |
| 658 | 0x100000 | – | ext weapon / damage-sticking (`0x100000` path: 0xa7/0x55) | |

Flag-bit semantics inferred from the table grouping: `0x1`/`0x2` peek side, `0x4` cover group A,
`0x8` cover group B, `0x40` alternate cover set, `0x10` prone, **`0x800` = standing up out of cover
("over the top")**, `0x1000` begin-from-other-state, `0x20000` hand-change, `0x80000`
getting-over-to-dash, `0x100000` ext weapon, `0x800000` sliding, `0x1000000` bike, `0x2000000` Piers
canon. Ready actions 33/34/35 and reload 37 have flags 0.

**Consequence:** motion **146/147 is the in-cover (crouched) fire clip**, not free-standing hipfire.
Bit `0x800` is "stand up from cover", not Aim. Free-standing aimed fire is idx 36 (flags 0 →
category 0) and is *upper-body only* (layer 2 = 85 via actor `vt+0x78`, layer 1 cleared with
0xffff); the lower body keeps running locomotion unless layer 0 is already 84 /
`FUN_00a459d0(0x5a)` / weapon kind 0x10b.

**Fire update category dispatch** (`pl_weapon_fire_update` 0x00dd57c0, `edi = flags & 0x1c`):
`flags & 0x100000` → ext-weapon path (0xa7/0x55, tests 0x10000 via 0xe05e30); cat 4 → 124 paired
(variants 0x1cc/0x1d2/0x1ca); cat 8 at 0xdd60b8 → bit 0x800 ? 84 : 146 (146 variants 0x1ce/0x1d4 for
kind 0x113–0x116 chosen by sign of `player+0x4ed0`; 0x1c8/0x1cc for kind 0x103 with
`player+0x46cc==1`); cat 0x10 → 0xdd5dd1 (166/167); cat 0 → upper-only 85. Phase reset
`FUN_00dc1a10` (when `0xa52240()>0`) sets `player+0x4f4c = 0xa50f90()`, `action+0x1c`, `+0x20 = 0`,
`+0x21 = 1`; for kind 0x126 with ammo (`+0xf10` s16) > 2 calls 0x591580.

**The true native un-aimed shot = `cPlAction_pl_act_weapon_comn_quick_shot`** (action-table idx 45–51,
flags 0,1,1,1,1,0,1). Object vtable `0x16b3164` = [dtor 0xdae660, …, GetDTI 0xda4040, setParam,
init `0x00dc3a20`, update `0x00dc4350`, 0xda5f70, …]; factory `0x00dae610` (size 0x40, `+0x2c = 0.0`).

```c
struct cPlAction_quick_shot : cAction {   // 0x40
  /* +0x1c..+0x1f */ ...
  float  target_pos[4];   // +0x20..+0x2c  (from target player+0x4e8c)
  int    dir_code;        // +0x30  0 none, 1/2 small left/right turn, 3 back (180), 4/5 special
  int    _34;             // = 1 in init
  int    _38;             // = 0 in init
};
```

- init: `player->vt+0x1cc(0)`; `0xa45ec0(0x800000,0)`, `(4,0)`; combo counter `player+0x4e4c`
  (byte) = 0 if `flags==0` else `++`; `player+0x46cc = combo & 1` (alternating hand); angle thresholds
  `DAT_01513034`, `0x151195c`, `0x1543bec`, `0x151299c`, `0x1511328` (π) decide `dir_code`; default
  kinds set `player+0x4de4 = 3`.
- update: dispatch on weapon-kind code (jump at 0xdc4b75, byte index 0xdc4e18, path table 0xdc4e40):
  - path 0 — kinds 0x101–0x103, and 0x10d/0x128 when `0xa628e0()==0`: id = `0x178e1a8[combo*5 + dir] | 0x100`

    | combo | dir 0 | 1 | 2 | 3 | 4 |
    |---|---|---|---|---|---|
    | 0 | 472 | 474 | 476 | 478 | 490 |
    | 1 | 480 | 482 | 484 | 486 | 490 |
    | 2 | 492 | 474 | 476 | 478 | 490 |
    | 3 | 480 | 482 | 484 | 486 | 490 |
    | 4 | 488 | 488 | 488 | 488 | 490 |

    combo clamps at 4; resets to 0 when `player->vt+0xe8` and `0xa52240() < 2`.
  - path 1 — kind 0x106: remaps the current layer-0 motion low byte (`player+0x3b4`) through table
    `0x178e028` (12 rows × 0x20; keys 0xc8,0xca,0xcc,0xd0,0xd2,0xe0,0xe2,0xd4,0xd6,0xd8,0xdc,0xde) and
    dir → 0x1c8/0x1cc/0x1d0/0x1d2/0x1e0/0x1e2.
  - paths 2/3 — kinds 0x104, 0x109, 0x10b, default: dir 1→0x1d4 (468), 2→0x1d6 (470), else 0x1d2 (466).
  - path 4 — kind 0x117: 0x1ca/0x1cc/else 0x1c8.
  - `player+0x2f21` set → dir 1↔2 swapped (mirrored stance).
  - final: `0xa506c0(0x15)` then `set_paired_body_motion(id, blend = DAT_017d0468+0x50, …, 4)`.
- **Quick-shot motions live in 456–492 (0x1c8–0x1ec), paired lower = even id, upper = id+1.** The
  fire-update kind variants 0x1c8–0x1d4 are quick-shot continuation clips.

**Weapon-kind code** (was mislabelled "posture" in §7.3): `FUN_00a44340(player)` →
`obj = player+0x46c8 (current weapon uWp*) ->vt+0x1c4(0); info = obj->vt+0x10();
return (info+0x18 >> 8) & 0xffff` (default 0x100). Range 0x101–0x128 (0x103 handgun-like with
alternating hand via `+0x46cc`, 0x106, 0x10b, 0x113–0x116, 0x117, 0x126 shell-ammo). `player+0x46c8`
is written at 0xa73d5d from `0xa501e0(player+0x46d8 slot)`; `0xa45610` sets `player+0x4aa0` and
toggles weapon visibility via `0x5e41e0`.

### 7.5 Action manager, instantiation, and per-action evaluators (Ghidra sweep 2) **[C] [STATIC ANALYSIS ONLY]**

- **`cActionManager`** (DTI 0x01805120, size 0x4c, vtable 0x016a3bd4 = [dtor 0xd03000, 0xe17210,
  0x4493f0, nop, GetDTI 0xd02a30, setAction 0xd02c80, 0xd02800, 0xd02730, 0xd02e00]) is embedded in
  every actor at **+0xf3c** (uPlayer). Layout: +4 owner, +0xc count, +0x10 capacity, +0x18 `cAction**`
  array, **+0x1c current/pending index** (0x80000000 = none; this is `player+0xf58`), +0x24 minimum
  priority, +0x28 byte (immediate-swap flag), +0x30 current `cAction*`, +0x34 default action,
  +0x3c/+0x40 network log, +0x44/+0x45 bytes. `cEventAct` DTI 0x01805100 (0x20, vt 0x016a3ba8).
- **Instantiator** `FUN_00d02b20(mgr, entry)` — for each 8-byte table entry `{MtDTI*, flags}`:
  `obj = entry->dti->vt[1](0)` (newInstance); `obj->vt[0x14](mgr->owner, entry->flags)` (setParam:
  +0xc owner, **+0x10 flags**); `obj+8 = owner`; `array[count++] = obj`. `setTable FUN_00d03070(mgr,
  table, count)` loops it; called from 223 actor constructors via `lea ecx,[esi+0xf3c]`. **All
  actions are instantiated once at spawn; flags never change at runtime.**
- **`setAction FUN_00d02c80(mgr, idx, p3, requester, priority)`**: rejects `idx == 0x80000000`
  and `idx == 0xffffffff`, then requires `idx < count && priority >= mgr+0x24`; if +0x28==1 swaps
  immediately (old vt+0x20 exit, `d02620` → vt+0x24 release, new vt+0x18 enter), else
  `d026c0(idx)` sets pending; `action+0xc = requester`; network sync `FUN_00526ec0`. Live Ghidra
  MCP decompilation confirmed both sentinel guards on 2026-10-14. `isCurrentKindOf(DTI)`
  `FUN_00d02f50` walks the DTI parent chain (DTI+4 id, DTI+0x10 parent).
- **`uPlayer::requestAction`** = vt+0xb8 `FUN_00a45ef0(this, idx, p3, p4, -1, blend)`: consults
  per-action param table `DAT_017d0468+0x1b8 + idx*0xc` (low nibble threshold, bits 0x10/0x20;
  idx < 0x2c1). When player vt+0xe8 enables the check, the low nibble is compared with vt+0x1f0;
  accepted non-deferred requests call vt+0x1ec(cost), then `this[0xf3c].vt[0x14](idx, …)`. The
  request builder also compares the same low nibble with vt+0x1f0; its meaning should not be
  assumed to be an independent priority value. `setAction` has a separate passed-priority threshold
  (`mgr+0x24`). Usual call `vt+0xb8(idx, 0, 0, 0xffffffff, 0)`.
- **Return stack:** `player+0x3a50[16]` (0x2cd = empty), count +0x3a90; push `FUN_00a42ee0(idx)`,
  pop/resume `FUN_00ab6820`; variant request `FUN_00a46050`.
- **Per-action input evaluators:** `0x01769db8[717]` parallel to the action table, dispatched by
  uPlIntel vt+0xb8 `FUN_00ab7310` on `player+0xf58` (skipped when `player+0xf64` set; special
  `player+0x4688==1` → `FUN_00a57e30`). See PLAYER_CONTROLLER.md "Pad → action requests".
- **Correction to §7.4/§7.3:** `player+0xf58` is the **current action index**, not a weapon-kind id;
  the fire init/update jump tables indexed by `+0xf58 − 0x10b` switch on the action index. Weapon
  kind is only `FUN_00a44340`.

### 7.6 Limb IK, attach tracks 252/253, and motion ids (Ghidra sweep 3) [STATIC ANALYSIS ONLY]

**Motion id encoding.** uPlayer vt+0x200 `FUN_00a57490` playMotion(layer, id): id `0xffff` is
special; otherwise `id' = FUN_00a459d0(id)` and final = `((id'>>8)&0xf)<<8 | (id'&0xff)` →
**motion id = (LMT slot << 8) | clip**. `FUN_00a459d0`: slot 0/1 → try slot 2/3 (same clip, if it
exists via `FUN_00fa86c0`), else keep, else fall back to slot 8/9. Leon resource table (VA
0x15ad038): slots 0–3 dynamic weapon stance banks, 4 CoA, 5 AcA, 6 DmA, 7 InA, 8 BhA, 9 BhB,
10 em1000CoC, 11 PeA (only clip 254). AcA holds all melee clips.
**Slot 15 = per-gimmick set-object bank (not in the VA 0x15ad038 table).** Installed at runtime by
`FUN_00ca42c0` from the interacting set object's slot-1 motion resource (ladders: RESWEEPS Sweeps
82/83/87). The lot entry (`sNNNNSoft/.../sNNNN_kNN.lot`, e.g. `cSetInfoSmVLadder`) names the
`uSmNNNN` arc; the bank is `nativePC/arc/DX9/uSmNNNN.arc` →
`soft/chara/pl/pl0000/motsoft*/pl0000smNNNN.lmt`. s1200 = uSm9000 (wired, `Player.ladder_bank`);
s1201 = 4× uSm9000 (not wired); s1202 = uSm9040 `motsoft2/pl0000sm9040.lmt` (not extracted, not
wired). Viewer rule: load slot 15 per lot gimmick, never as a global player bank.
Lookup in a fixed bank uses the **clip byte only**: `AnimBlock::id` is the 0-based header index
inside the LMT, so motion 0x500 (1280, slot 5 clip 0) → AcA block `clip | 1` = 1 (the layer-2
half of the even/odd pair). Searching for `motion | 1` (1281) never matches — that was the viewer's
`action-bank motion 1280 unavailable` warning. `play.rs::action_bank_block` does the slot strip;
slot 0/1 misses fall back to the stance moveset (`FUN_00a459d0` → slot 8/9 analogue), other misses
are ignored without starting the action.

**uCnsLimbIK** (DTI 0x17d2be4, `uConstraint`, size 0x1e0, vt 0x152eb10, ctor `FUN_00647c70`).
uPlayer embeds four at player+0x3b80 / +0x3d60 / +0x3f40 / +0x4120. Init in uPlPlayer vt+0x14
`FUN_00acedb0`: `FUN_0063ad00(ik, rootJointId, 1000)` (= vt+0x70(joint), vt+0x54(1000)) for ids
6 (R upper arm), 11 (L upper arm), 16, 20 (thighs). Arms: +0x80 = 0x18 (mode), +0x84 = 3,
+0xf4 = 1 (R) / 0 (L). Legs: +0x80 = 0x1d. Joint groups for hand ids 8/13 and head id 4 are
built with `FUN_00638810` (collects descendants; runtime joint record stride 0xa0, +0x91 parent
index, +0x93 joint id).

| Field | Meaning |
|---|---|
| +0x64 | model (vt+0x50(-1) → root matrix) |
| +0x71 | enabled |
| +0x80 | solve mode: 0x17–0x1c, 0x23–0x28 two-bone (end = root id + 2); 0x1d–0x22 three-bone (id + 3) |
| +0x88/+0x8c | end/mid joint ids; +0x90.., +0xb0.., +0xd0.. cached joint rest data |
| +0xf0 | mirror (swaps 252↔253, negates x / mirrors quat) |
| +0xf8 | attach-track override enabled |
| +0xfc | per-frame solve counter (solve once) |
| +0x100 u8 / +0x104 / +0x108 | explicit target: enable, mode, joint (`FUN_00a42d20`) |
| +0x110 vec3 / +0x120 vec3 | explicit target position / up(pole) vector |
| +0x130 vec3 × +0x144 int, +0x13c | pole vector passed to model vt+0x50 |

Solve: vt+0x58 `FUN_00648090` → `FUN_0063dd80` (two-bone) → **`FUN_0063ad50(ik, joint, mtx)`**:
track = 0xfc (**252**) if the end joint id is 8, else 0xfd (**253**) (swapped when +0xf0).
Requires the track (usage 2) to exist in the motion on **layer 2** (`FUN_005e18a0(track,2,model,2)`;
layer records at model+0x3b0 + layer×0x140, clip id at +0x3b4, frame +0x4c/+0x50, flag 0x800 =
integer frames). Samples `FUN_005e1a20(track, usage, out, model, 2, 1)`: usage 1 = translation,
usage 0 = rotation, usage 2 = vec whose **.x is the blend weight**. If weight > 1.19e-7:
target = rootMatrix × translation, and the hand joint matrix becomes
`slerp/lerp(IK result, target, weight)` (`FUN_005e0f70`). LMT track records are 0x24 bytes:
+0 buffer type, +1 usage, +3 bone id (lookup `FUN_005e1840`).

Earlier data check (`probe_handtracks`): bank A stance clips (1012/1020 clip 0/2) u2 = (0,0,1) for 252 and
(0,0,2) for 253 → weight 0, override off; bank B clips ramp u2.x (B 0/1: 0.03→1.03; B 2–5: 0.97→0;
B 32–35, 74/75 similar; 74/75 also ramp .y) and B 82/83 hold x = 1.0. A sibling `FUN_0063c870`
(called from the three-bone path `FUN_00642e60`) reads both u2.x and u2.y.

**Port (implemented, `re6_archive/src/bevy_bridge.rs`):** `pose_layer` = FK + leg IK + bone-3-frame
hand IK on 8/13 (unchanged); `sample_limb_attach(block, t, conjugate)` reads `LIMB_ATTACH_TRACKS`
`[(252, 8), (253, 13)]` → `LimbAttach { weight = clamp(u2.x, 0, 1), position = u1, rotation = u0 }`;
`apply_limb_attach` (only when `weight > LIMB_ATTACH_EPSILON` = 1.1920929e-7) solves the arm to
`lerp(IK wrist, target, w)` and sets the wrist to `slerp(IK rotation, target, w)` — like native it
blends **from** the IK result, it does not skip IK. `pose_at_opts` = `pose_layer` + attach when
`hand_ik`. In `play.rs` the attach is sampled per motion layer (layer 2 = upper action overrides
layer 0 per hand, both cross-faded with the layer fades via `LimbAttach::blend`) and applied once
on the final blended pose, before joints are written and `HandWeaponTransforms` is published.
For shotgun 1020, `SupportGrip.anchor_offset` is applied to the wrist position in that fully
composed pose before the native attach. A prior implementation re-sampled `pl.upper` or
`pl.cur.block` and skipped `pl.cur.upper_overlay`, so the procedural re-solve could target a stale
lower-layer wrist during idle or fades; `animate_player` now offsets the composed wrist in the
bone-3 frame and re-solves there. This correction is render-calibrated, not native attach data.

Data check (`examples/probe_attach_weight.rs`, all player/1020 banks): u2.x/y is non-zero **only on
upper (odd, layer-2) blocks**: ArB/BhB 1, 3, 5, 83 (83 holds x = 1.0, 21 f), BhB 33/35/75 (75: 252
y-only enable, 253 x 0.03→0.98), BhA 159/161/183/213/241, TgB 83. Every bank-A stance/aim/fire clip
(incl. A 82/83, 84, 88, 90) has weight 0, so native shotgun aim/fire/locomotion uses plain arm IK.
**Target space:** u1 is model-root space *for the clip's paired lower body*. BhB 1 over BhB 0 locks
within 2–6 cm (unit test `limb_attach_blends_hands_by_the_authored_weight`: frames 12/18/24 land on
the `1 − w` residual of the pre-attach gap, w = 0.958/0.940/0.923; the weight is the usage-2 `.x`
used directly as the blend fraction, gated on FLT_EPSILON — `FUN_0063ad50` @0x0063aecb vs
`0x015110a0` = `0x34000000` — and the track is authored 8-bit, so 1.0 never occurs);
BhB 83 over a standing idle leaves the target ≈58 cm under the wrist (83 is a crouched pose).
Bone 0/1/2/3 frames were tested as alternatives (`examples/probe_attach_frame.rs`, `HYP=1`) and
fit worse — model space is correct; mismatched layer pairs just give mismatched targets.

**Sweep 4 — `FUN_0063c870` (three-bone/leg variant) and usage-2 y/z [C].** Same `+0xf8` gate. Track
selection is by the limb's *end joint id* (`joint+0x93`): ids 18/19 → track **252**, anything else →
**253**; mirror (`+0xf0`) swaps (252 → source bone 0x13, 253 → 0x17). It requires the usage-2 track
on layer 2 (`FUN_005e18a0`), then samples **layer 0** usage 1 (translation) and usage 0 (rotation)
of the *end bone itself* — i.e. the target is the clip's own authored pose of that bone, re-expressed
through the model root matrix (model vt+0x50(-1)); with mirror the x translation is negated and the
rotation reflected via Euler round trip (`FUN_00e6f4d0`). Activation: **u2.x > ε OR u2.y > ε**
(`DAT_015110a0`). Blend: position = joint·(1−x) + target·x, rotation = slerp(joint, target, x)
(acos/sin path, linear when dot ≥ `DAT_0152ca20`) → `FUN_005e0f70`. So **u2.y is only an enable
flag** (keeps the override alive while x = 0, letting x ramp from 0 without a pop) and **u2.z is
never read** by either solver (the 1/2 values in bank-A stance clips are author side tags). The 252/253
weight curve is therefore shared per side between the arm (two-bone `FUN_0063ad50`) and leg
(three-bone `FUN_0063c870`) constraints; which limb reacts depends on which `uCnsLimbIK` has `+0xf8`.

### 7.7 Motion event collections and melee hitboxes (Ghidra sweep 4) **[C] [STATIC ANALYSIS ONLY]**

`BlockHeader+0x34` points at **4 event collections × 0x48 B**: `u16 remap[32]` (bit → id), `u32 count`,
`u32 offset` → `count × {u32 bits, u32 duration}` **run-length** records (durations sum to
`frame_count`). At runtime the motion layer (model+0x3b0 + layer×0x140) exposes per collection c the
current bits at layer+0x110+4c (`FUN_005e17d0(bit, c, layer)` tests them) and a second word at
layer+0x120+4c (`FUN_005e1800` = first & ~second, an edge test); layer+0x100 → collection-0 remap.

| coll | remap values | use |
|---|---|---|
| 0 | rHit **setinfo** indices (bits 0–7) + state bits | hitboxes + action state |
| 1 | SE ids (e.g. 1205, 1248) | sound/effect triggers |
| 2 | **bits 0/1: player camera entry numbers** (`pl0000.UNK#33046CD5` mCameraList index; e.g. slide BhA 200 → 32); bits 6/7/8 rumble | `FUN_00acb4d0`→`FUN_00611d40`; entry `mType`/`mPriority` then select/guard camera data. Viewer uses body yaw and authored roll for type 3 (PLAYER_CONTROLLER.md Sweep 77) |
| 3 | — | usually empty |

Collection-2 camera entries carry `mType`/`mPriority` in `mCameraList`; type 3 (lie/prone/slide entries, including 27/32/56) uses player-body yaw and authored `mRoll` in the viewer. Native request priority is `currentPriority <= mPriority || playState==1`; all inspected entries have priority 0.

Collection-0 state bits read by the action code: **bit 17 (0x11) = combo window** (attack_ex state 2
chains when set), **bit 31 (0x1f) = cancel/exit window** (evaluator `0xabdec0`: bit 31 && +0x4e78
bit14 → request action 1), bit 22 = recovery window (unverified), bit 18 = startup window (remap 180,
not a hit since bits ≥ 8 need the controller's extra mask).

**Hit controller** (unnamed class; owner model at +0x150c, rHit +0xc, rHitGeometry +0x10, rAttackParam
+0x14, motion layer +0x143c). Per frame `FUN_00d7d1b0` reads layer+0x120 of collection 0; for each set
bit 0–7: `setinfo = remap[bit]` (Mercenaries modes 0x32/0x3c with player +0x4e68 bit4: setinfo 0x18 →
3) → rHit setinfo → (HitGeometry group, AttackParam) → `FUN_00d7d140` → `FUN_00d7bcb0` builds the
shapes (group attr bit0 attack → `FUN_01227900` cb `0x00d7b440`, ≤8 at +0x1484; bit1 damage →
`FUN_012270d0`; bit2 press → cb `0x00d75e10`; bit3 → cb `0x00d75ce0`). Bits 8–31 only if enabled in
+0x1440. Manual hits are queued at +0x1248 (count +0x1438). Resources: `hit\pl00` = rHit (type hash
0x0253F147, DTI 0x017d0d6c), `pl00.UNK#296BD0A6` = rHitGeometry (36 groups of sphere/capsule/segment/
OBB shapes on joints), `pl00.UNK#6E45FABB` = rAttackParam (48 entries: Damage, Filter, Priority,
Attribute0–2, User, Timer, VibType). Type hash = `~crc32(name) & 0x7fffffff`.

**Leon AcA (`pl0000AcA.lmt`, slot 5) melee active frames** (collection 0; bits 0/1 = setinfo 55
`PRESS_TIN/PRESS` body push and 2 `DAMAGE/DAMAGE` hurtboxes, on for the whole clip):

| clip (motion) | action | frames | hit bit 2 → setinfo (geo / atk) | active | combo (b17) | exit (b31) |
|---|---|---|---|---|---|---|
| 0 (0x500) | 381 SIDE KICK | 89 | 6 Kick / ATTACK_U_S (dmg 100) | **24–25** | 50–87 | 66–87 |
| 4 (0x504) | 382 SIDE KICK2 | 84 | 46 Kick / ATTACK_F_M | 16–17 | 43–82 | 64–82 |
| 2 (0x502) | 383 STOCK HIT | 99 | 20 F_Punch / GUNATK_U_S | 30–31 | 48–97 | 80–97 |
| 6 (0x506) | 384 STOCK HIT2 | 101 | 47 F_Punch / GUNATK_D_M | 42–43 | 80–99 | — |
| 8 (0x508) | 387 TACKLE | 81 | 8 Large_ATTACK / ATTACK_F_tackle (250) | 28–33 | — | 67–79 |
| 16 (0x510) | 386 TURN KICK | 100 | 12 AllRange_ATTACK / OIUCHI | 23–34 | — | 79–98 |
| 80 (0x550) | 391 NO STAMINA | 171 | 21 Low_ATTACK / Tukarekick | 35–36 | — | 160–169 |
| 94 (0x55e) | 389 MALE BACK ATK | 97 | 15 F_Punch / ELBOW_F (150) | 32–33 | (b16 78–95) | 86–95 |
| 146 (0x592) | 400 LO KICK | 91 | 10 AllRange_ATTACK / OIUCHI | 27–34 | — | — |

Kick geometry (group 6): capsule r=45 on joint 0 from (0,10,35) to (0,10,80) (root-relative, cm).
The upper-body sibling (clip+1) carries no hit bits (its collection 0 only has bit 19).

**Viewer fix — kick legs were omitted:** Leon AcA block 0 (89 frames, 12 tracks) carries root id 255 and
leg rotations/targets for ids 15, 16, 18, 19, 20, 22, and 23; block 1 (89 frames, 26 tracks) carries
only torso/arm tracks and hand-attach ids 252/253. Block 0 is a one-shot (`loop=-1`) with root
motion Δ(-6.7, 0, 72.0) cm, so the viewer preserves its authored forward kick displacement. The
action-bank viewer path selected only odd block 1 for layer 2, leaving layer 0 on locomotion/idle and
never sampling the kick's lower leg IK tracks. It now pairs even block 0 on layer 0 with odd block 1
on layer 2 for action 381, locks the lower gait for the one-shot, and restores locomotion when the
lower clip ends.

**Viewer melee 1→2 chain:** Native `FUN_00a6e3e0` resolves Leon 381→382 and Helena/Ada 373→376;
`WEAPONS.md` maps those to motions `0x500/0x504` (AcA blocks 0/4) and `0x56c/0x570` (blocks
108/112). Probe of `pl0000AcA.lmt` v67 confirms all four lower blocks carry leg/root tracks and are
one-shots: block4=84f/12 tracks, 108=81f/12, 112=99f/12; upper siblings 5/109/113 have matching
frames and 26/42/42 torso-arm tracks. The viewer starts both halves as even L0 + odd L2 pairs:
`0/1`, `4/5`, `108/109`, `112/113`. A second tap during Leon's documented combo window (layer-2 frames 52–87) starts strike
2; native previous-action memory is retained for 1.6 seconds, so a tap after strike 1 has released
also selects strike 2. Strike 2 has no third-melee branch and returns through the existing neutral
body-action release path. The viewer uses the same 52–87 in-animation gate for Helena/Ada pending
per-action event-window data; their 373→376 route and clips are native, but this timing remains an
approximation. No new smoothing system was added.

### 7.8 Event bits, rumble collection, IK attach (Ghidra sweep 5) **[C] [STATIC ANALYSIS ONLY]**
- **Collection 0 bit 18 (0x12) = melee homing / auto-face.** `FUN_00dbdba0(player, target, joint)`:
  while the bit is set, the player yaw is turned toward the target (target pos +0xf0, or joint
  `+0x394[+0x398[3]]*0xa0` matrix when `joint != -1`), clamped per frame to
  `clipHeader+0x24 (u16 deg/s) × 0.0174533 × dt` (clip header = layer +0x4b0, dt = `0x186e1b4+0x10234`).
  Leon 381 side kick sets it frames 0–21 (startup), so the kick snaps toward the lock target.
- **Collection 0 bit 22 (0x16)** — used in melee-weapon action `FUN_00dc4350` (weapon DTI 0x18039a4):
  while set and player+0x3324 ≠ 0 → `FUN_00616170(handPos)` (spawn/trail effect at the hand; tentative).
  Same function: rising bits 0x1e/0x18/0x17 = "hit swing" counters (`FUN_00a62730` weapon durability /
  ammo-1, +0x4e74 |= 0x40, `FUN_00da3e60` attack spawn), 0x1c = out-of-stock abort motion, 0x1d chain
  motion table 0x178e210, collection 2 bit 0x1e = finish; held bit 0x11 sets +0x4e68 bit 29.
- **Collection 2 = controller rumble.** `FUN_00a640e0` scans all 8 layers (stride 0x140) for rising
  coll-2 bits 6/7/8 → `FUN_00a5ef60(id, 1)` vibration (human players only) with ids from clip data
  +0xc/+0xe/+0x10. Enemies additionally use coll-2 bits 0x10/0x11/0x1e and coll-3 bit 0x1e
  (0x93904a, 0x939107); collection 3 is empty on player clips.
- **uCnsLimbIK property names** (`FUN_0063a1a0`): +0x80 mType, +0x84 mEffBaseNo, +0xf0 mbSymmetry,
  +0xf4 mLR, **+0xf8 mbLerp**, +0xfc mCalcCounter, +0x100 mbAttach, +0x104 mpAttachModel,
  +0x108 mpAttachJointNo, +0x110/+0x120 mpAttachOffsetPos/Ang, +0x130 mEffOffset, +0x140 mbEffSlide,
  +0x148 mbSwing, +0x150 mSwingMat. **Correction to sweep 4:** +0xf8 is `mbLerp`, set to 1 by the ctor
  (0x647e5f) and never cleared → the 252/253 blend in `FUN_0063ad50` is active for **all four** player
  limb IKs. In practice only the arm IKs reach the 252/253 code path (two-bone end joints 8/13 and
  three-bone end joints 18/19 are hand ids); leg IKs (mType 0x1d) use foot ground targets.
- **mbAttach** (`FUN_0063c230`, setter `FUN_00a42d20(ik, on, model, joint, pos*, ang*)`) is only used for
  mounted guns (`uWpGunEmpRide` DTI 0x1803ba0: R/L arm → joint obj+0x35c4, offsets +0x35d0/+0x35e0,
  +0x35f0/+0x3600; `FUN_00db9c70`, 0xdba33d) and a coop partner grab (`FUN_00dd3260`: R arm → partner
  +0x4e10 joint 0xd). Two-handed rifles/shotguns never use it: the forend hand is purely track-driven.

### 7.9 Sweeps 6–7 — reaction selection, enemy action IDs, coll-0 bit 22 **[C] [STATIC ANALYSIS ONLY]**
- **Coll-0 bit 22 = camera focus request, not an effect.** In melee-weapon action `FUN_00dc4350`
  (also 0xdc46b1, 0xdc5834) while bit 22 is set: pos = joint 0xf world pos (`FUN_00475cd0(0xf)`),
  then `FUN_00616170(pos, priority 0, 0.0, 0.7)` on **player+0x3324+0x1570**. player+0x3324 is the
  player's `uCameraCtrl` (DTI 0x17d26f0, size 0x4b70, lazily created by `FUN_00a44ed0` →
  `FUN_0060cc20`). `FUN_00616170` stores a focus point (+0x1ac0), priority (+0x1ad0, lower wins,
  reset to 0xff), two floats (+0x1ad4/+0x1ad8) and sets flag +0x1a5c|=8; the camera (0x623557)
  copies it to its look target +0x1a20 with ±1.122 rad clamp. 28 call sites total (other cameras
  /actions use it too). Port: while bit 22 is set, bias the camera look-at toward that joint.
- **Player hit reactions** are action indices (not raw motion ids) chosen by `FUN_00acc690`; see
  PLAYER_CONTROLLER.md "Sweep 6". Light hits use an additive flinch on dedicated layer slots
  (player+0x51c8..+0x51f4) instead of an action.
- **Enemy reaction pattern (generic).** All `uEm*Intel` use the same shell: consume vt+0x84 →
  shared `FUN_009425f0` (applyDamage `FUN_0095cf00`) → reaction id from vt+0x9c (alive) / vt+0xa0
  (dead) → start via vt+0x58. Reaction ids are indices into the **enemy's own action table**. The
  inputs are the uCharacter last-hit snapshot (`FUN_005e6370`): **+0x2ac8 = Attr0**, +0x2acc = Attr1,
  +0x2af0 hit dir, +0x2b00/+0x2b04 damaged geo/shape. Common rules seen in every family:
  Attr0 bit19 → no reaction (**correction to sweep 5:** this is the hit's no-flinch bit, not enemy
  super armor); Attr0 bits 24–28 feed enemy-specific selectors, bits 12/13 are knockback/knockdown
  inputs. Direction uses `FUN_00655e40`'s yaw test and region is the damaged hurt-shape byte. The
  values below are enemy **action-table indices**, not shared LMT motion ids; dead reactions use vt+0xa0.

  | intel family | selector path | observed action IDs and decision details |
  |---|---|---|
  | uEm6000/6100/6200 | vt+0x9c base `0x94b570` → vt+0xd4; 6000 `FUN_0083ed70` → `FUN_0083e6e0` | No reaction while busy (+0x41d0, +0x3a90 bits 0/9/14/15, or own motion coll-0 bit31); +0x2a08 bit11 returns stagger **0x12**. Otherwise region 0 → **0x14/0x15** by front/back; 2/3 → **0x18**; 4 → **0x1a**; 5 → **0x1b**; other regions → front/back **0x16/0x17**. |
  | uEm1000 zombie | `FUN_006e1d50` dispatches standing `FUN_006d4f20` vs crawl `FUN_006ce6d0` (+0x3a88 bit18) | Standing selector is stateful; regular region groups include 1/2 → **0x179** family, 3/4 → **0x17e/0x17f**, 5/7 → **0x185**, 6/8 → **0x184**, 9–12 → **0x182**. Direction, limb-dismember state (`+0x3ce0`, `FUN_006ce8c0`) and active-action flags select paired alternates: examples include **0x17a/0x17c**, **0x183/0x192** (regions 1/2), **0x17e/0x191** (3/4), **0x185/0x194** (5/7), **0x184/0x193** (6/8); `0x3a68` mirror swaps left/right pairs (0x17e↔0x17f, 0x180↔0x181, 0x184↔0x185, 0x191–0x196). Heavy shortcuts include Attr0 bit25 → **0x1d4**, bit26 → **0x1da**, bit27 → **0x1db** (or paired **0x1dc** path); bit12 → **0x19e/0x19d** by direction. Dismember state can select **0x1bb**, **0x197–0x198**, or suppress an otherwise selected reaction. Selector also returns −1 for Attr0 bit19 and many action/state gates. |
  | uEm3000 J'avo | vt+0x9c `FUN_006f6720` → `FUN_006f5890`; shape/direction helper `FUN_006f3180` | Attr1 bit11, Attr0 bit19, or +0x301c bit18 suppresses. Attr0 family assignment order is bit26→5, bit24→2, bit27→4, bit25→3 (later matching assignments overwrite earlier); bit28+bit5 selects family1; bit13 can also request family1. `FUN_006f3180` selects from two 0x18-byte table rows (`param_2` 0/1); front/back yaw chooses row entries at `DAT_0153e644`/`+4` and `+8`/`+0xc`, while an extra state path uses `+0x10`/`+0x14` pairs. Sweep 7's raw-image read resolved the six row values: row 0 is `[0x12,0x13,0x1d,0x1e,0x4f,0x50]`, row 1 `[0x3d,0x3e,0x1f,0x20,0x1f,0x20]` (32-bit values at successive 4-byte offsets). A non−1 result is the selected action ID; when no table branch applies, row 1 can fall back to **0x3f/0x40** by direction, otherwise −1. If helper returns −1, fallback family1→**0x19**, 3→**0x4c**, 4→**0x4b**, 5→**0x47**; with family0, front/back baseline is **0x10/0x11**, or eligible dodge/step **0x33–0x35**. With no family and no bit12, light hit returns −1. |
  | uEm3100 | vt+0x9c `0x702540` → virtual vt+0xd0 | Shared wrapper is known, but the class-specific vt+0xd0 selector remains unresolved. |
  | uEm5000 / Light | `0x7e9390` → `FUN_007e6470` | Complex state/action gates plus hit flags. Verified outputs include light flinch **0x140**, family state actions **0x16f/0x171/0x173/0x177/0x17b/0x17f/0x182**, bit25 responses **0x1cc/0x1cd/0x1ce**, and additional knockback/limb branches; not a pure region lookup. |
  | uEm4100 | `0x726090` → `FUN_007258e0` | Attr0 bit19 suppresses. Knockback bit13 may choose **0x25/0x26/0x27**; ordinary/state responses include **0x21–0x29**, with part regions 0/8/9 → 0x21/0x23, 1 → 0x22, then baseline **0x24** (additional gates can return −1). |
  | uEm7000 | `0x8a0bc0` → `FUN_008a03a0` | Attr0 bit19, state 3, no-damage bit14 and busy state suppress. Knockback bit12 returns **0x36/0xc4** or linked-object **0x37/0x38** by front/back; normal path includes **0x34**, **0x37/0x38**, and timed interrupt **0x1c**. |

  These are selector outputs, not complete action→motion mappings. `intel vt+0x58` consumes the
  action index; exact per-archetype action-table entries and the resulting LMT clip/motion are still
  data-driven and are not interchangeable across enemy classes.

  **Bevy Port Notes — enemy reactions.** Preserve the per-target strongest-hit snapshot (Attr0/Attr1,
  direction, geo, shape), run damage/HP before selecting an alive/dead reaction, and implement each
  archetype as an ordered selector—not a shared “damage bit → one animation” table. `None`/−1 means
  no action reaction (not immunity); still apply damage/flash. Respect enemy busy/state gates, mirror
  left/right variants, and use `ActionId` in enemy-local tables. Do not interpret Attr0 bit19 as generic
  super armor or map these IDs directly to LMT motion ids.

### 7.10 Ready-resource aim pitch and joint transforms (targeted Ghidra raid) **[C] / [?] [STATIC ANALYSIS ONLY]**

No `uCnsSpinePitch`, `rItemGrip`, `rWpnModel`, `Wpn_Root`, or `Wpn_Sub` symbol/string was found in
this PC binary. The evidence for upper-body pitch is a data-driven ready-XFS pipeline, not a located
standalone spine constraint. The four `uCnsLimbIK` instances in `cPlPlayer` (+0x3b80, +0x3d60,
+0x3f40, +0x4120; initialized by `FUN_00acedb0`) are right/left arms and legs; none is shown to be a
spine solver.

- Ready selection: `FUN_00a57c10` chooses ready group index 1 by default or index 5 for selected
  multi-mode weapon kinds in mode 1; it copies the selected group arrays from resource offsets
  `+0xe04/+0xe08/+0xe0c/+0xe10 + index*4`, then calls `FUN_00d23710` and `FUN_00a56180`.
- Aim input driver: `FUN_00a56180` reads signed vertical aim elevation `theta = player+0x4ed0`. It
  selects the ready group pair in this priority: coverL when posture word `player+0x4e68` bit 13 is
  set; otherwise coverH for bit 12; otherwise lie for bit 4; otherwise normal. It zeros the other
  U/D parameter groups. Positive theta is written to the selected `*-D` scalar at group-entry `+8`;
  negative theta is written as `-theta` to `*-U` (the implementation clears the sign bit). In actions
  `0x1e6/0x1e7`, theta is forced to zero.
- Lie remap (uses original theta): let `a = *(float *)(DAT_017d0468+0xf4)`,
  `b = *(float *)(DAT_017d0468+0xf8)`, `c = *(float *)(DAT_017d0468+0xfc)`. If lie posture is active,
  `theta' = (c-b)*theta+b` for `theta >= 0`, else `theta' = b-(a-b)*theta`. Without lie posture,
  `theta'=theta`. The selected up/down group's runtime scalar receives `theta'` or `-theta'` as above.
  Independently, named `link` is animated by
  `link = clamp(m431c ± step, 0, m4318)/m4318`, where the sign of step is controlled by
  `player+0x4314`; when `m4318<=0`, the result is 0 or 1 according to that direction flag.
- XFS data layout: `FUN_0059ecd0` registers per-entry fields `Type +4`, `Order +8`, `Vector +0x10`,
  `JointNo +0x20`, `Mode +0x24`. `FUN_00d23710` creates a 0xb0 runtime item per entry; calls
  `FUN_0064fec0(model, JointNo, 1000)` and maps Type→item+0x7c, Vector xyz→+0x80/+0x84/+0x88,
  Mode→+0x90, Order→+0x94. It then dispatches the item vtable+0x5c (`FUN_00648600` via vtable
  `0x0152eba8`), which resolves/remaps the joint through model structures (joint records stride
  0xa0; model maps at `+0x394/+0x398`) and routes through joint/model callbacks ending at
  `FUN_012229a0`/`FUN_012228e0`.
- Confirmed authored values: `uWp1020/.../ready1010.UNK#14EA8095` has eight U/D/posture groups. In
  `normal-U`, Type0/Mode3 rows at JointNo 1,2,3,4,15 carry rotations −26.25°, −12.75°, −27°,
  +12°, −10.5°; `normal-D` carries +40.5°, +18.75°, +12.75°, −10.5°, +21°. JointNo 0 has a
  Type1/Mode1 translation (`[0,-0.219,1.879]` U; `[0,1.906,-10.375]` D). The rows prove authored
  per-joint angle/translation data and dispatch, not that these numeric IDs map specifically to
  `Spine_0/1/2`.

**Slide/down-aim foot clipping (viewer fix):** Native slide init `FUN_00dc9fc0` sets `player+0x4e68`
bit 4, so `FUN_00a56180` selects Lie aim groups during action 411 as well as prone actions 427–433.
The viewer previously cleared bit 4 for 411 and applied `normal-D` after leg IK. A probe of Leon's
`PlayerBase/.../pl0000BhA.lmt` block IDs 200 (slide, 109 frames) and 164 (prone, 81 frames), using
the `uWp1012` ready resource, found the unpitched source-pose crossfade itself keeps toe Ys stable
(L 11.355→11.355, R 16.604→16.612). On slide block 200, applying full down pitch with `normal-D`
put toes 19/23 at Y=(-17.741,-18.883) on frame 30 and (-25.976,-15.699) on frame 108; `lie-D`
kept them at (3.262,18.268) and (11.455,16.704). The viewer now retains low-posture bit 4 for
411 and uses Lie groups for 411 and 427–433. This isolates the cause to the wrong post-IK pitch
profile, not the slide→prone pose blend. Viewer/Xvfb visual confirmation remains outstanding.

**Unresolved math boundary:** Ghidra evidence above confirms pitch scalar selection, exact prone
remap, XFS field-to-runtime offsets, joint resolution, and callback dispatch. The Mode=3 callback
that turns each authored vector into a final joint rotation/matrix was not resolved; do not claim a
specific Euler order, radians conversion, matrix multiplication order, or equal/weighted pitch
formula across `Spine_0/1/2`. The available evidence points to resource-authored joint vectors, rather
than a binary-discovered standalone solver with a hard-coded distribution formula.

#### Body retarget: PlayerBase `base.XFS` (`player+0x3b6c`) **[C] / [?]**

- **Gate:** player init `FUN_00acedb0` sets `player+0x3b6c = 1` only for character ids **1, 5, 6**
  (Helena, Sherry, Ada). These bodies play the shared `pl0000` motion set; no `pl0100`-specific
  motsoft exists, and every costume arc places its bank under `soft/chara/pl/pl0000/motsoft/`.
- **Gains (`FUN_00a56180`):** when `+0x3b6c == 1`, gain = 1.0 (`DAT_01510398`). It drops to 0 when
  track **251** usage 2, sampled on layer 0 or 2, has a 3rd component > `DAT_01734744`. With the lie
  bit (`+0x4e68` bit 4) clear, `std-waist/effector/hand-trans/upv-rot` take the gain and `dwn-*` take
  0 (`water-effector` instead when `+0x4e6c` bits 29/30). With the lie bit set, the roles are
  reversed. The `link` group gain comes from `+0x431c/+0x4318`.
- **Authored items** (`soft/chara/pl/pl0000/base.UNK#14EA8095`, dumped by `examples/probe_base_xfs.rs`):

  | group | type/mode | joints | vector |
  |---|---|---|---|
  | std-waist-trans | T1 m0 | 0 | (0,-5.587,0) |
  | std-effector-trans | T4 m0 | 19, 23 (toe IK) | (0.95,1.1,0.95) |
  | std-hand-trans | T4 m1 | 8, 13 (wrist IK) | (0.92,0.95,0.97) |
  | std-upv-rot | T0 | 20/16 (∓6° m1), 22/18 (∓3.2° m0), 11/6 (±16° m1) | Y rotations |
  | dwn-effector / dwn-hand | T4 | | (0.95,0.8,0.95) / (0.92,0.95,0.92) |
  | waist-rot | T0 m3 | 1 | (0,90,0) |
  | link | T1 / T6 | 0 / 19,23 | (0,5.587,0) / (0,3.5,0) |
  | water-effector | T4 | | (0.95,0.95,0.95) |

- **Body match (`examples/probe_body_cmp.rs`):** pl0100 has the same LMT ids and parents as pl0000
  (51 vs 54 bones). Hips height 105.0 vs 110.6 (Δ = 5.6 ≈ waist trans). Arm chain 50.7 vs 53.2
  (×0.953 ≈ the hand scales).
- **Interpretation [?]:** Type 4 scales the joint's local translation. For 8/13/19/23 that is the
  usage-1 IK target (wrist in the bone-3 frame, toe in model space), so the viewer
  (`bevy_bridge::IkRetarget`, `pose_layer_rt`) scales the IK targets before the solvers. It also
  applies the waist shift after FK and before IK — **once per pose chain**: the shift is a constant
  root translation, so a *layer* sampled on top of an already-shifted base must not fold it in again
  (`IkRetarget::layer` empties the waist group for layer samplers; doing it twice put Helena 5.6 cm
  into the floor, see `WEAPONS.md` weapon-change section). **`std-upv-rot` is now modelled** (2026-10-31):
  the four mode-1 Y rolls — 11/6 ±16°, 20/16 ∓6°, 22/18 ∓3.2° — are applied to the base pose after
  the waist shift and before the IK solvers, which is why Helena's aim pose stopped pointing left
  (`BUG_INVESTIGATIONS.md` BI-027). A layer inherits them through its already-rolled base, so
  `IkRetarget::layer()` keeps `limb_rot` but `pose_layer_rt` skips it for `layered` samplers.
- **Lie set (`dwn-*`), implemented 2026-11-01.** `FUN_00a56180` swaps the whole group set, not just
  the waist, when the lie bit is set: every `std-*` group gets gain 0 and its `dwn-*` twin the group
  gain. `IkRetarget` now carries both sets (`from_base` builds them with one closure) and
  `IkRetarget::lie()` returns the `dwn-*` variant (`layer()` recurses into it, so a layer sampler
  still omits the waist). Selection is the same bit the aim-pitch groups use: `play.rs`
  `Player::low_posture()` (`body_action` is `combat::is_low_posture_action`) feeds
  `retarget_for_pose()` / `retarget_for_layer()` at the three retarget samplers. Authored deltas that
  show on a retargeted body (`examples/probe_base_xfs.rs`): `dwn-waist-trans` is **`(0,0,0)`** while
  `std-waist-trans` is `(0,-5.587,0)` — a body on the floor takes no 5.587 lift, so the prone/slide
  torso sits 5.587 cm higher than it did with the std groups (measured: `play` test
  `lie_posture_selects_dwn_retarget_groups`, hip Y 3.906 → 9.493 on BhA 164/Helena; the toe IK
  targets are authored model-space, so the feet stay planted while the body rises);
  `dwn-effector-trans` drops the toe target to `(0.95,0.8,0.95)` (Y 1.1 → 0.8) and
  `dwn-hand-trans` the wrist to `(0.92,0.95,0.92)` (Z 0.97 → 0.92); `dwn-upv-rot` is byte-identical to
  `std-upv-rot`, so the limb rolls carry over unchanged.
- **Track-251 gate: inert, measured 2026-11-01.** The doc's citation was also wrong — the compared
  literal is `0.9` against the 4th u32 of the `FUN_005e1a20(0xfb, 2, …)` record for layer slots 0/2,
  not `DAT_01734744` (that is the separate 0.9 exhausted-run playback multiplier).
  `examples/probe_rt251.rs` finds 167 track-251 tracks in `pl0000` and **every** usage-2 value is
  `(0.3, 0.7, 1e-12)`, so the 3rd component is 0 and the gain never drops. Not implemented (nothing to
  implement until a bank ships a non-zero value).
- Still unmodelled: **`link`** (gain ramps on `+0x431c ± DAT_0186e1b4+0x70` normalized by `+0x4318`,
  direction from char `+0x4314`; the writer of those cover-link fields is untraced, so there is no
  state to drive the ramp) and **`water-effector`** (`+0x4e6c` bits 29/30; the viewer has no water
  state at all).

### 7.11 Viewer locomotion/stop implementation status [IMPLEMENTED]

`re6_archive/examples/play.rs` now keeps even motion blocks as lower-body layers and samples their
odd siblings independently for upper layers; untracked joints retain the incoming pose, so no
synthetic joint-mask table is used. Locomotion rows preserve normalized phase when the primary clip
changes, and the secondary row has an independent root cursor aligned to that phase. Root deltas are
scaled to each clip's loop span and blended by row weight. Pose blending uses shortest-arc normalized
linear quaternion interpolation; shipped additive flag `0x40000` is treated as unused.

Camera-relative stop selection uses walk IDs `[42,38,34,36,40,42]` and run IDs
`[76,72,68,70,74,76]` (forward at offset 34/68, right at 36/70, left at 38/72, behind at 40/42 or
74/76). A quadrant change reselects the stop row at the current normalized phase with a one-frame
blend. Locomotion/aim interrupts are gated until stop progress reaches 50%. Stop completion samples
the paired upper clip's completion state rather than layer 0; one-shot starts hand off on their
native completion gate, not a percentage-based early skip.

**Run-start source:** neutral-to-run uses the authored BhA 54/55 start pair (54-frame family
entry; 50-frame one-shot, 185 cm root travel). Native 180° turn starts 56/58 remain separate. The
upper-body arm sweep is authored in block 55; bypassing BhA 54 would also discard its root travel
and is not used as a correction.

**Upper-pair bank selection (implemented).** `FUN_00a4a420` (pair 1, upper) remaps stance slot
0/1 → bare 8/9 (`BhA`/`BhB`) when `player+0x4e6f & 1` (= `+0x4e6c` bit 24, set per action by
`FUN_00dbf870` for handgun kinds 0x101–0x103, cleared on every action init), then uses slot 7 (`InA`)
when `player+0x2a08` bit 3 (stamina exhausted) and `0x700|clip` exists. `FUN_00a459d0` resolves
slot 0/1 as `s+2` → `s` → `s+8`. `FUN_00a5ce50` re-evaluates every frame and restarts the pair with
a **10-frame** blend (`DAT_0150c568`) when the bank changes (else `DAT_01510398` = 1.0). The viewer
simulates both words (`Player::action_flags_4e6c` / `status_2a08`; env `PL_4E6C`/`PL_2A08` hex,
keys F2/F3) — they are not read from native memory. Slot mapping onto the viewer `Moveset`
(`[Bh, stance0, stance1]`): 0/1 → first stance prefix, 2/3 → second, 8/9 → base, 7 → `InA`.

**Layer mirror (implemented).** Layer record `model+0x3b0+layer*0x140` `+0xc` bit `0x100` mirrors the
layer: attach joints swap via the counterpart index at runtime joint `+0x94` (= `.mod` bone info
byte 2, MODEL_FORMAT.md), hand attach ids 0xfc/0xfd swap (0x62efb0), and root-motion X is negated
(`FUN_00a51090` @ 0xa51214). The viewer reflects the composed pose with
`G'_i = M·G_c·B_c⁻¹·M·B_i` (M = diag(−1,1,1), B = model-space bind from the rig locals) and re-derives
locals through the parent chain; limb attaches swap hands and reflect X. The native pose-mirror
evaluator itself was not found (the reflection is a reconstruction).

**Native 0x100 writer = mirrored stance `player+0x2f21` (implemented).** The bit is a playMotion
*flags argument*, not a direct record write (the `or [x+0x3bc],0x1009` sites set bits 0/3/12 only).
The uPlayer playMotion override `0xa57490` (vtable slot `+0x78`, present in every player-class
vtable; no Ghidra function; `ret 0x1c`) does: motion `0xffff` → passthrough to base `0x62f120`; else
`FUN_00d7fb90(player+0x2f40)`, one-time `FUN_00a4c6a0` (`+0x3b60`), blend arg 0 when `+0x3b68==1`,
bank remap `FUN_00a459d0`, then **`0xa57521 cmp byte [esi+0x2f21],1` / `0xa5752d or [esp+0x20],0x100`**
and calls `0x62f120`. So every player motion on every layer (0, upper pair, layer 2 actions) is
mirrored while `+0x2f21 == 1`.
`+0x2f21` is written only by `FUN_00a73de0(player, value, idx)` (thiscall, `ret 8`):
`+0x3b70[idx] = value` (int[4]); for idx 0, unless the character type check (vt+0x10 → `+0x1c`,
`&0xffff00 == 0x300` and low byte 3) skips it, `+0x2f21 = +0x2f56 = (+0x3b70[0] == 1)`, then
`FUN_00d7fbc0(+0x2f40)` and `FUN_00a73bb0` (weapon re-attach: `FUN_00a66f10(0/1)` hand shapes,
weapon vt+0x1c0(table, `+0x3b70`, `+0x3b6c`), muzzle/offset vectors `+0x3e90`/`+0x3cb0`). Inlined
copies: 0xa75325–0xa7547f, `FUN_00a75ad0`. `+0x3b70[0]` is the weapon-hand side (0 right, 1 left).
Callers are scripted / paired actions, e.g. `0x6c2150` enemy grab: `a73de0(enemy+0x3a68 ? 1 : 0, 0)`
(the enemy's own mirror flag) and the side is passed to the enemy's paired action (vt+0x188);
`0x4c9320` resets idx 0..2 to 0. The +0x2f21 consumers (all with the same "+0x2f21 → mirrored
clip" logic):
- `FUN_00a5ce50` / `FUN_00a5d3b0` (locomotion / stop pair): `if +0x2f21 { row += 6 }` in 12-row ×
  4-int tables (`0x176c2b8` walk cols 0/1 + run cols 2/3, `0x176c4f8` stops, also `0x176c1f8`,
  `0x176c378`, `0x176c438`, `0x176c5b8`, `0x176c5d8`, `0x176c678`, `0x176c848`). Rows 6..11 are
  rows 0..5 with each clip replaced by its left/right partner (walk 12↔14, 16↔18; run 46↔48,
  50↔52; walk stop 36↔38, 40↔42; run stop 70↔72, 74↔76) — played X-mirrored they keep the
  travel direction. The sector angle `+0x5028` is not mirrored.
- 0xa49d79 idle turn: `0x5e + 2*(dir>0 ? 2f21!=0 : 2f21==0)` → 94/96 swap. 0xa4a1f6: dir 1↔2.
- Quick shot 0xdc4c0c: dir 1↔2 swap; 0xdaa2b4: index `^= 1` into byte table `0x178df00` (BhB).
- `FUN_00a66f10(hand)`: `if +0x2f21 == 1 { hand = !hand }` before `FUN_00a66dc0` (finger shapes
  per hand, tables `0x176c908`/`0x176c960`; default shapes `0x176ca68`/`0x176ca6c` swap).
- `pl_act_weapon_ready_begin` (0xdc0c40) toggles `+0x1c` for 0x57/0x56.

Viewer (`examples/play.rs`): `Player::{weapon_hand_3b70, stance_2f21}`, `set_weapon_hand`
(= `FUN_00a73de0` idx 0), `motion_flags` (= the 0xa57490 OR, applied to new layer-0 pairs in
`refresh_layer_pair` and to layer-2 actions in `switch_upper`); `WALK/RUN(_STOP)_ROWS_MIRRORED`
for the +6 rows; `quick_shot_direction`; layer-2 actions with 0x100 are layered on the mirrored
base and mirrored back (`mirror ∘ layer ∘ mirror`), and their attaches use `mirror_limb_x`;
finger shapes read the other hand's selection channel / weapon default, and clip finger keys are
reflected onto the counterpart finger joints (`HandMirror::mirror`); `sync_weapon_hand` reparents each weapon root to the counterpart of its
mount joint with `B_c⁻¹·M·B_r·L·M` (body-X reflection plus weapon-local-Y reflection; the bore is not reversed,
but the native left-hand table behind weapon vt+0x1c0 is not decoded); the procedural support anchor
and mesh-aware finger-grip solver now run in both stances: `grip_hand_roles(weapon_left)` swaps weapon /
support-hand roles and grip zones when mirrored. This remains a viewer approximation, not a traced
native left-hand placement or per-weapon finger pose. Native writers are scripted
actions the viewer doesn't run, so the side is still driven by `MIRROR=1` / F4 (now toggling
`+0x3b70[0]`, not the raw layer flag). Idle turn 94/96 **is** wired (`aim_turn_clip`, `FUN_00a49d79`
formula, rate |yaw°/s| / 100 and one-shot replay under the 10-frame blend); what is still viewer-only
is a mid-motion side change, which restarts the pair instead of continuing it.

Corrections 2026-11-02 — three entries of the retired FOR-LUNA "remaining approximations" list were
stale and are now guarded by tests rather than prose: `Moveset::b` **is** positionally aligned with
`w.stance` (`Moveset::load` pushes an empty bank for a missing `<prefix><set>.lmt`, so `uWp1030`'s
`MaA`-without-`MaB` cannot shift `b[1]`/`b[2]`; test
`stance_banks_stay_positionally_aligned_with_the_stance_list`); direct finger keys **are** mirrored
(above); and the grenade launcher's `Gl` stance bank **is** used by the fire animation —
`Moveset::upper_clip` searches the stance banks last-first, so `GlA`'s 61-frame block 85 wins over
`ArA`'s 31-frame one, matching native `FUN_00a459d0`'s `s+2` before `s` (test
`fire_clip_resolves_through_the_last_stance_bank`). Genuinely still open: the native left-hand weapon
placement table (weapon vt+0x1c0) and the pose-mirror evaluator itself are not located
(`FUN_00a432c0` = 0xA0-byte joint copy, `FUN_010e3270` returns `table+0x10+cp*0xA0`, neither mirrors).

Verified in the crate directory with `cargo check --features viewer --example play` and
`cargo test --features viewer --example play` (15 tests); `cargo test --lib model::` covers the
pl0000 counterpart table. No workspace-wide formatting was run.

### 7.12 Master locomotion FSM `FUN_00a68e30` and its clip tables (sweep 8) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** phase/start/loop/stop and yaw transitions are wired and tested; native gates and full mode semantics remain inferred.

`FUN_00a68e30(player)` (fastcall; runs only while `+0x4e68` bit 3) is the per-frame locomotion
state machine. State `+0x5048`, previous table mode `+0x504c`, intent from `FUN_00a57580()`
(1 walk-intent, 4/5 release, 6 run-intent, 0x10 dash, 0x1a–0x1d / 0x1f special families).
**[STATIC ANALYSIS ONLY]** With `+0x4e68` bits 12/13/19 clear and `+0x4e74` bit 0 clear,
`FUN_00a57580` maps current action 8 (`+0xf58`) to intent 0x10. `+0x4e68` bit 3 only enables this FSM; it is not the start
latch. From phase 0, intent 0x10 calls `FUN_00a5c6d0(0x11)` and enters phase 0xf. **Phase and
selector mode are distinct:** mode 0x11 selects the run columns of start table `0x176c378`; the
default forward row 2 has run entries 54/60, with final bank resolution performed by the virtual
motion loader. The initial request starts at frame 0. While phase 0xf still has intent 0x10,
`FUN_004738f0(0)` → `FUN_00fa8170` checks bit 2 of the motion-state byte at `+6`. If clear, the FSM
calls `FUN_00a5ce50(0x11)` on that same run-start table, passing each layer's current frame as the
requested start (`player+0xff` for layer 0; `player+0x19f` for layer 1); this branch does not
statically show a frame-0 restart. If set, the FSM calls
`FUN_00a5c6d0(0x12)` (dash table `0x176c5b8`) and advances to phase 0x10. Releasing sprint from
phase 0xf can instead start mode 0x17 / phase 0x11 (stop-exit, table `0x176c678`); sprint intent
returning during phase 0x11 issues mode 0x11 again, a genuine restart path. In the phase-0x11 release
path, `FUN_00a68e30` calls `FUN_00a5ce50(9)` when `FUN_0048b0e0(2)` is false, selecting the
post-stop directional table `0x176c4f8`. No `+0x4e68` / `+0x4e78` bit was found to be a universal
sprint-start latch. `FUN_00a49ad0` clears `+0x4e74` bit 0 and resets `+0x5048` to 0. The viewer stores
the raw phase in `Player::locomotion_phase: LocomotionPhase(u8)` and gates
transition eligibility by that phase; start phases hold until the `Playing::then` one-shot reaches
its final authored frame, then advance walk 1→2, run 6→7, turn 0xa→0xb / 0xc→0xd, and dash 0xf→0x10.
This is the viewer phase driver; its clip binding and transition behavior remain distinct from native.
Transitions start one-shots with `FUN_00a5c6d0(mode)`, loops with `FUN_00a5ce50(mode)`, stops with
`FUN_00a5d3b0(mode, 0, -1.0)`. Each clip load is `FUN_00a4a420(layer, clipA, clipB, blend,
start_frame, 1.0, flags, 1)` for layer 0 (lower pair) and layer 1 (upper = clip+1; skipped when
`+0x4e68` bit 6). Blend 10 frames (`DAT_0150c568`) on an upper-bank change, else 1; loops entered
from starts use 20 (`DAT_0154a67c`) or 15 (`DAT_01512858`).

| state | meaning | table (`FUN_00a5ce50` mode) |
|---|---|---|
| 0 | idle | `0x176c1f8` (mode 0) |
| 1 / 2 | walk start / loop | `0x176c378` / `0x176c2b8` |
| 3 / 4 | walk stop / release | `0x176c4f8` |
| 6 / 7 | run start / loop | `0x176c378` / `0x176c2b8` |
| 8 / 9 | run stop / release | `0x176c4f8` |
| 0xa / 0xb | walk 180° turn start / follow-through | `0x176c438` |
| 0xc / 0xd | run 180° turn start / follow-through | `0x176c438` |
| 0xf / 0x10 / 0x11 | dash-start phase / lean loop / stop-exit | mode 0x11→`0x176c378`, then mode 0x12→`0x176c5b8`; stop mode 0x17→`0x176c678`, phase 0x11 follow-up mode 9→`0x176c4f8` |
| 0x12 / 0x13 | alternate action-9/10 dash branch (special case) | mode 0x11 / mode 3 |
| 0x14–0x18 | special-action phases, not ordinary gait | intent 0x1a–0x1d |
| 0x19 / 0x1a | mode-0x21 family | `0x176c848` (BhB 62–70) |

**Captured stop handoff** (`/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/traces/re6-trace-sprint-start-20261017-210442.jsonl:1326-1348`): action 8 requests action 11. Mode 0x17 requests raw motion `0x50` on layers 0/1 and `0x51` on layers 2/3 at `a4=0`; phase 0x11 then requests mode-9 clips using the current layer frame. At line 1331 L0/L2 are both `1.6095456`; lines 1332–1335 request `0x44, 0x46, 0x45, 0x47` with that same `a4`. Later direction changes request `0x48, 0x44, 0x49, 0x45` at cursor `10.5951`, then `0x44, 0x46, 0x45, 0x47` at `15.5944`. In table `0x176c4f8`, row 2 is `34,36,68,70`, yielding lower pair 68/70 and upper 69/71; row 1 is `38,34,72,68`, yielding 72/68 and 73/69. Thus the phase-0x11 pair is sector-dependent and reuses the sampled cursor rather than restarting at zero. The same capture then records action 11 requesting action 1 at line 1368; lines 1375–1378 request mode-0 idle clips `0,2,1,3` from table `0x176c1f8` at start frame 0 (30-frame blend). So the 68/70-family clips are the stop/release pair, not literal idle; idle follows them.

The phase-0x11 exit is gated by layer-2 status, not only by input: `FUN_0048b0e0(2)` computes the layer record at player+`0x630`, then `FUN_00fa8180` tests its status byte at `+6` with mask `0x05`. If either bit is set, the FSM calls `FUN_00a49ad0`, which clears bit 0 at player+`0x4e74` and resets `+0x5048`; otherwise it reissues mode 9. The trace’s exit at clip frame 45 is consistent with this gate, though the bits’ exact names remain unknown.

**Bank caveat:** these are raw IDs logged at `FUN_00a57490`, before the resolver. `FUN_00a459d0` tests loaded group 2/3 for raw group 0/1, keeps 0/1 if that clip exists there, otherwise falls back to group 8/9. `FUN_00fa86c0` checks the player's group pointer at `+0xe04 + group*4` and resolves the clip through `FUN_0118cf80`. The trace does not capture `FUN_00a459d0`'s returned group, so raw IDs alone do not prove the effective bank. The asset probe gives a strong match for BhA: `pl0000BhA.lmt` has clips 68/70/72 at 46 frames (`loop=-1`), clip 80 at 39 frames, and idle clips 0/2 at 181 frames (`loop=0`); the captured stop exits at frame 45 and then idles. In contrast, `pl0000BhB.lmt` has clips 68/70 at 56 frames and clip 80 at 93 frames (its clips 0/2 are 48/36-frame one-shots). This supports Bank A for the observed stop/idle path, but is asset-based inference: the resolver's actual returned group remains unobserved.

Table contents (12 rows × 4 ints; rows 6–11 = mirrored stance; cols 0/1 walk, 2/3 run, picked by
`+0x4e78` bit 2 or `+0x4e68` bit 11):
- **Idle `0x176c1f8` is directional**: rows 0–5 = `8,4 / 4,0 / 0,2 / 2,6 / 6,0 / 0,8`, so BhA
  idles 0/2/4/6/8 are the same 6-sector family as walk 10–18 (0 fwd), not weapon-hold variants.
  Mirrored rows: `6,2 / 2,0 / 0,4 / 4,8 / 8,0 / 0,6`.
- Starts `0x176c378`: walk `32,28 / 28,20 / 20,26 / 26,30 / 30,20 / 20,32`, run
  `66,62 / 62,54 / 54,60 / 60,64 / 64,54 / 54,66`.
- 180° turn starts `0x176c438`: rows 0–5 walk `24,24,22,22,22,24` (run 58,58,56,56,56,58);
  mirrored rows swap. Root yaw (`probe_rootmotion`): **22 → +180°, 24 → −180°**, 38 frames,
  −68/−56 cm root travel (backwards in the start frame).
- Dash `0x176c5b8` (BhB = bank 0x100): `13c,13c / 13c,4e / 4e,13a / 13a,13a / 13a,13c /
  13a,13c` → BhB 60 (lean left) / BhA 78 (straight) / BhB 58 (lean right); `0x176c678` is BhA 80
  in every cell.

Start-frame remap on a walk↔run switch inside a start or into a loop: the new pair begins at the
old layer frame × `_DAT_015ab9d4` = **61/46** (→ walk) or `_DAT_015ab9d8` = **46/61** (→ run),
a hard-coded cycle ratio (pl0000 BhA walk loop is 77 frames, run 46 — so for Chris it is not exactly
phase preserving; the viewer keeps normalized phase instead).

Dash lean (state 0x10): `x = clamp(+0x4e98, −90, 90)`, dead zone `cfg+0x74` removed and rescaled
to ±90, `v = |x + 180|`, row `= int(v / 90)`, fraction (`v − row·90`) kept in `+0x503c` and
eased toward the target at `dt·180` with carry into `±1` rows — it is the blend weight between the
row's two lean clips.

Idle sector `FUN_00a5c430(player)`, read in full 2026-11-12 (action 1's state-2 per-frame tail, the
call at `0x00db1f34` before the `0x00da4700` pair replay): `+0x502c` is the body heading **relative
to the camera** in degrees. It is chased toward the target heading `+0x5028`, clamped to `dt·360`
deg/s (`DAT_0186e1b4+0x10234` × `DAT_015219e4` 360.0 = the 6°/frame step at 60 fps), wrapped, then
decomposed exactly like the dash lean: `v = |yaw + 180|`, `+0x5030 = int(v / 90)`,
`+0x503c = v − 90·sector` (degrees, `[0, 90)`), which is the pair weight `+0x503c / 90`
(`DAT_015ab65c` = 1/90).
`+0x5028` is **live**, not zero: `FUN_00a618e0` (the player per-frame update) rewrites it every frame
as `wrap180(camera yaw − body yaw)` in degrees — `FUN_00e4e3d0(FUN_00e4e370(cam yaw) −
FUN_00e4e370(body yaw)) · 57.295776` — and zeroes it only for special actor types and while
`*(char*)(+0xcc9 + 0x4a82) == 1`. The action-start helper `FUN_00a75530` (when `param_2 & 1 == 0`)
and every heading-mode branch of `FUN_00a5c6d0` copy `+0x502c = +0x5028` on entry, so a chase starts
from the live angle, not from 0; the memset in `FUN_00a74b90` and the idle-entry reset in
`FUN_00dc09f0` are the only zeros. `+0x502c` is therefore a *slewed* copy of a heading that keeps
changing: a camera flick sweeps the stance table at 360°/s (~6°/frame at 60 fps) instead of snapping,
and the ±180 seam handling is reachable whenever the relative angle crosses ±180 (a >180° spin). That
handling is a *representation* switch, not a pose change: `sector == 4` (exactly ±180) keeps the
previous `+0x5030`/`+0x503c`, `+0x5030 == 0` with `|yaw+180| > 340°` holds sector 0 at frac 0, and
`+0x5030 == 3` with `|yaw+180| < 20°` holds sector 3 at frac 90 — row 0's clip 8 (−180°) and row 3's
clip 6 (+180°) are the same facing, so the hold only stops the row flipping and re-blending across the
seam. The two pseudo-sectors 4/5 with direction `+0x5038` ∈ {1, 2} (frac driven to 90.0 / 0.0,
`+0x502c` snapped to −179.0 / 179.0, pending `+0x5034` request) are the seam-crossing turn, taken only
while the slewed heading passes ±180 during a transition. Every other sector change is immediate and
commits a new `+0x5034` request. `DAT_0176c1f8`'s companion dword `0x176c1fc` is dword 1 of the same 0x10-byte
record, i.e. the second clip of the row (`FUN_00da4700` plays `+0x18/+0x1c` as layers 0/1 and their
`+1` siblings as layers 2/3).

Asset check 2026-11-12 (`examples/probe_idle_sector.rs` on `pl0000BhA.lmt`): the five clips
`0/2/4/6/8` are all 181 frames, `loop_frame` 0, with a **single identity key on the root** (`bone 255`
usage 3 `q(0°)` and usage 4 `v(0,0,0)` in every block) and identical `bone 0` usage-1 translation
`(0, 102.4, 0)` — so the idle set carries **no root yaw and no root motion**, and nothing here needs an
actor-yaw offset. What differs is a static posture offset on the hips/torso/legs a few degrees wide
(e.g. `bone 20` usage 0 holds yaw 19° in clip 0, 13° in 2, 7° in 4, 12° in 6 and 8) over the same
15-frame-keyed 181-frame breathing loop. Read through the row table, the base facings come out as
clip 8 = −180°, 4 = −90°, 0 = 0°, 2 = +90°, 6 = +180° (rows 0–3 are `(8,4) (4,0) (0,2) (2,6)` and the
frac weights the second clip), i.e. the "4-direction idle" is a set of subtle stance variants for a
body that is already turning to camera-forward, not four full facings — a sector change is a small
weight shift, not a 90° snap.

Mode-table dispatcher `FUN_00a5c6d0(player, mode)`, read 2026-11-12 — the *other* pair family. Same
sector/frac decomposition of `+0x502c` (degrees, with the same flag-`+6` mirrored rows from `+0x2f21`),
but one table per locomotion mode, two motion pairs per row (`piVar8[0]/[1]` and `[2]/[3]`), and real
cross-fades instead of the idle's hard cut: `DAT_0176c378` for modes 0/1 (blend 10 frames) and 2 (15);
`DAT_0176c4f8` for 4/9 and `DAT_0176c678` for 0x17 (20); `DAT_0176c438` for 0xc/0xd and
`DAT_0176c848` for 0x21 (10, both pairs blended); `DAT_0176c5b8` for 0x12 (20); and `DAT_0176c2b8`
for 3/8/0xe/0xf (20, second-pair weight `local_48` = 15 for 0xe and 34 for 0xf, motion flags
`0x30000` instead of 4, the whole weight zeroed unless `+0xf5c` is 4 or 6). Modes 0xc/0xd (and 0x21)
take the heading from the camera basis via `FUN_00fa64d0`, mode 0x12 from the aimed strafe angle
`+0x4a18` rescaled past the `cfg+0x74` dead zone, the rest read `+0x502c` directly. The second of the
two passes adds `+1` to the clip ids (the odd/upper sibling) only when `+0x4e68 & 0x40` is clear;
modes 7/0x11 additionally require `+0xf58` ∈ {9, 10}. Commit: `+0x5030 = +0x5034 = sector`,
`+0x503c = frac`, `+0x504c = mode`.

Viewer: `idle_sector_frac` / `idle_sector_frac_seam` / `idle_pair_weight` / `idle_slew_step`
(`re6_archive/examples/play.rs`) keep the chased heading `idle_heading_502c` (`+0x502c`), seed it from
the live camera-relative angle `-yaw_delta` on the stop handoff, chase it at exactly `dt·360°` with
short-way wrapping on every idle frame, derive the sector/frac (with the ±180 hold above), replay the
row as native's hard cut on a sector change (`FUN_00da4700` `param_2 = 1`: blend 1.0, the held
`+0x67c` frame, gated by `is_walk_to_wait_idle_clip`) and drive the second clip's weight from
`+0x503c / 90` continuously (replacing the earlier frozen `PL_5030` sector and flat 0.5 weight).
`FUN_00a5c6d0`'s mode tables are not modeled — the viewer's own walk/run/dash direction tables cover
those paths — but their 10/15/20-frame blends are why only the idle change cuts in one frame.

Per-frame playback rate (all four layer rate fields `[0x103]/[0x153]/[0x1a3]/[0x1f3]`): states
0–4, 10, 11 `cfg+0xa4`; run states 6–9 (and 0x19/0x1a, 0xc/0xd on run intent) `cfg+0xa4`,
× 0.75 (`DAT_0151296c`) when vt+600 is true, × **0.9** (`DAT_01734744`) when exhausted
(`+0x2a08` bit 3); dash 0xf–0x13 `cfg+0xa8`. `DAT_017d0468` = sPlayer; `cfg+0xa4` = 1.0, `+0xa8` = 1.2 (compiled
cPlParam defaults, §7.16).
Yaw rules: PLAYER_CONTROLLER.md "Locomotion yaw and turn starts".

Viewer: `locomotion_yaw_step`, `locomotion_rate_scale` (exhausted run × 0.9), and
`turn_start_clip` are wired into the live path. During a selected one-shot turn start, the viewer
samples the bone-255 usage-3 quaternion root track and applies its wrap-aware yaw delta to the
actor transform alongside translation; ordinary locomotion retains bounded steering. `cargo test
--features viewer --example play` covers the clip table and root-track sampling.


### 7.13 Locomotion intent byte and dash look-bias steering (sweep 9) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** intent/look-bias controls are represented and tested; pad-latch production and native net-sync state are not modeled.

**Intent classifier `FUN_00a57580(player)`** — the value §7.12's FSM dispatches on (the "intent"
compared against 1 / 4 / 5 / 6 / 0x10 / 0x1a–0x1d / 0x1f). Fully decompiled:

```c
u8 intent(player) {
  u32 P = player+0x4e68, S = player+0x4e78;   // posture word, stick/intent word
  if (P & (1<<12 | 1<<13 | 1<<19)) r = 0x1f;  // cover-high / cover-low / bit19 family
  else if (player+0x4e74 & 1)                  // special locomotion family
       r = ((P & 0x10) ? 0x1c : 0x1a) | ((S >> 1) & 1);   // +1 while the stick is active
  else switch (player+0xf58) {                 // current action index
       case 5: case 0xb: r = 5;    break;      // walk(p1) / dash_stop → release
       case 8:           r = 0x10; break;      // dash
       default: r = (!(S & 4) || (P & 1<<18)) ? ((S & 2) ? 1 : 4) : 6;
  }
  slot = FUN_00591ce0(player+0x4e88 < 8 ? player+0x4e88 : 0);  // mgr+0x33e0 + i*0x1a0
  if (slot) FUN_00d99690(slot, r);             // online: slot+0xb5 = r, slot+0xb6 = S & 0xf,
  return r;                                    // FUN_00d98420(1, changed) marks netsync dirty
}
```

So the clip-table family is chosen by **two bits of `+0x4e78`** (bit 1 stick active, bit 2 run
magnitude) plus the action index; `+0x4e68` bit 18 forces walk even with run magnitude (posture
lock), and walk(p1)=5 / dash_stop=0xb map to the shared release intent 5 (the stop states of the
FSM). Intent 4 is "no stick" (idle / release), not a separate gait. The intent byte and the low
nibble of `+0x4e78` are the *only* locomotion state replicated per frame in co-op (`FUN_00d99690`
gates on `DAT_017cf454+0x878` online, slot owner == player, `player+0x4e90 != 2`, `FUN_005518c0()`):
remote players re-derive their FSM state from these 12 bits.

**Dash look-bias** (writer `FUN_00ac1c00` @ 0xac2869, details in PLAYER_CONTROLLER.md "Right
stick, option inversion and dash look-bias"): while the current action is 8 (dash), the move angle
`+0x4e98` fed to the dash lean (§7.12, state 0x10 rows) is `clamp(leftDir + lookDir, ±179°)`
whenever the option-corrected right-stick angle `|lookDir| ∈ [30°, 150°]`. Pushing the right stick
sideways mid-sprint therefore saturates the lean row (e.g. stick 0° + look 90° → lean 90°) and
yaws the dash at up to the 90°/s lean rate *without* moving the left stick.

Viewer: the pure, tested `locomotion_intent`, `look_stick_angle`, `dash_move_angle`, and
`dash_move_angle_local` helpers in
`re6_archive/examples/play.rs` are wired into the simplified `player_move` path: it calls
`locomotion_intent(0, stick, action, false)` to select gait and applies `dash_move_angle_local`
while sprinting. That adapter converts between the viewer's local XZ angle (+left) and native pad
angle (+right), preventing right-stick sprint steering from being direction-reversed. This is not
the native `FUN_00ac1c00` pad-snapshot/option/co-op path; the viewer synthesizes stick/action state
and does not reproduce the native pad latch or option getters. `cargo test --features viewer --example
play`: 21 tests (after sweep 10).

### 7.14 Cutscene-exit motion: action request + scripted pad macro (sweep 10) **[C] [STATIC ANALYSIS ONLY]**

Event exits do not play a dedicated "walk out" clip. `FUN_00e51910(player, code)` requests an
action through `cPlActionMgr` (player+0xf3c vt+0x14) and/or starts a **pad macro**
(`FUN_00a44970(idx, additive)` → `FUN_00ab6b30` on intel+0x480). The macro feeds fixed
StickDirL/PowL/On values into the normal `FUN_00ac1c00` input snapshot, so the motion is produced
by the ordinary locomotion FSM (§7.12) and intent byte (§7.13):
- codes 0x33/0x3d/0x48–0x4e request **action 8 (dash)** and macro 2/5/6–12 (PowL 0.95 at −10°,
  −170°, 150°…−150°): the FSM sees intent 0x10 and steers the dash toward the macro heading; the
  3 s macro then ends (or the player overrides it with
  any live input).
- macro 3 (PowL **0.475**, exactly half of 0.95) is the only walk-speed macro, which suggests the
  walk/run split `cfg+0x64` lies in (0.475, 0.95]; confirmed **0.7** in sweep 12 (§7.16) **[C]**.
- aim exits (0x34/0x37/0x44/0x47/0x4f) request a weapon-ready loop and an *additive* 2 s Aim hold
  (macro 1, On 0x400) so the upper-body ready pose survives the first frames without forcing the
  player to hold LT.
Step format, table `0x17699ac`, timing (`dt = DAT_0186e1b4+0x10234`) and the full code table:
PLAYER_CONTROLLER.md "Sweep 10". Viewer: `PAD_MACROS`, `pad_macro_step`, `pad_macro_merge` in
`examples/play.rs` (tested; F5/F6 exercise replacing macros in the viewer; cutscene dispatch is
still unavailable).
### 7.15 Minesweeper sweep 11: aim strafe, bank fallback, cover side, dash exits **[C] [PARTIAL]**

**Aim posture entry (`FUN_00a49b20`, head of FSM `FUN_00a68e30`).** While `+0x4e68` bit 2 (ready
posture) or action 0x23: rising edge of `+0x4e74` bit 0 → FSM state 0x14 (0x16 if lie bit 4); if
`+0x4e68` bit 6 is clear and layer 2 is not already `FUN_00a459d0(0x5b)`, layer 2 = **91 (0x5b,
aim hold)**, blend `cfg+0x50`. Falling edge → state 0. Intent 0x1a/0x1b (still/move), 0x1c/0x1d lie.
States 0x14 still → `FUN_00a49c10`, 0x15 move → `FUN_00a5d7e0`, 0x16/0x17 lie → `FUN_00a49e90` /
`FUN_00a5d9d0`, 0x18 (intent 0x1f, cover/hang) → `FUN_00a4a0e0`.

**Aim angles.** `FUN_00a45da0` copies the uPlIntel command each ready-loop tick: `+0x4ecc` = aim
**yaw delta** (deg/frame), `+0x4ed0` pitch (= §7.10 elevation θ), `+0x4ed4/+0x4ed8/+0x4edc`
aux. `FUN_00a6ba20` optionally time-blends them (rate/time pairs `+0x5134/+0x5138` yaw,
`+0x5140/+0x5144` pitch). Upper body never reads the stick: torso pitch is the ready-XFS sweep
(§7.10), torso yaw is **the root itself**.

**[PARTIAL — viewer wired] Aim strafe `FUN_00a5d7e0(force)` — why there is no 180° flip.**
```
dir    = FUN_00a4a6a0(0) ? (+0x4ea0 - rootYaw*57.2958) : +0x4e98   // move dir rel. to body, deg
w      = wrap180(dir) + 180          // 0..360, 0 = moving backward
sector = int(w / 90)  (0..3);  frac = w - 90*sector
row    = sector + (mirror +0x2f21 ? 6 : 0)      // table 0x176c738, {layer0, layer1}
if sector != +0x5030 || force: play layer0/layer1 rows, blend 10, frame = layer0 frame (0 if force)
+0x503c = frac; layer0 weight = 1.0; layer1 weight = |frac/90|
if +0x4ecc != 0: rootYaw = wrap(rootYaw + 0x4ecc°)           // FUN_00dace40 semantics
```
| row | layer0 | layer1 | | mirrored row | layer0 | layer1 |
|---|---|---|---|---|---|---|
| 0 | 104 | 102 | | 6 | 104 | 100 |
| 1 | 102 | 98 | | 7 | 100 | 98 |
| 2 | 98 | 100 | | 8 | 98 | 102 |
| 3 | 100 | 104 | | 9 | 102 | 104 |

Clips: **98 forward, 100 side (+90°), 104 backward, 102 side (−90°)**; mirroring swaps 100/102.
Root yaw is never steered toward the move direction while aiming — it only integrates the aim
yaw delta — so moving backward is clip 104 cross-faded with its neighbours; legs never turn
around and the upper layer 2 (91 / ready XFS) stays on top independently.
`FUN_00a5d9d0` (lie/slow) is identical with sector field `+0x5034`, table `0x176c798`
(rows 0 (172,178) 1 (178,174) 2 (174,176) 3 (176,172); mirrored 6 (172,176) 7 (176,174)
8 (174,178) 9 (178,172) ⇒ 174 fwd, 176 +90°, 172 back, 178 −90°) and turns the root at a constant
±30°/s·dt (sign of `+0x4ecc`) instead of snapping.

**Aim still `FUN_00a49c10`.** If `+0x4ecc ≠ 0`: layer 0 = turn-in-place `94` (yaw > 0) / `96`
(yaw ≤ 0), swapped when mirrored, blend `cfg+0x50`, flags 1; layer 1 cleared; rate
`+0x40c = |yaw / (dt·cfg+0x160)|`; root += yaw. Else layer 0 = lower-body partner of the current
layer-2 upper clip from table `0x1768970` (`{upper, lower, flags}`; 0x57→0x56, 0x59→0x58,
0x5b→0x5a, 0x5d→0x5c, 0x55→0x54, 0x1c9→0x1c8, 0x1cb→0x1ca, 0x1cf→0x1ce, 0x1d1→0x1d0,
0x1e7→0x1e6, 0x1e9→0x1e8; default **90 (0x5a)**), started at the layer-2 frame (`+0x67c`) so
legs stay phase-locked with the torso; layer 1 cleared. Matching uses the s+2→s→s+8 resolve.
`FUN_00a4a0e0` (state 0x18) does the same turn with table `0x1768a00[dir + 3*posture]`
(posture 0 coverH `+0x4e68` bit 12, else 1 + bit 16), and sets `+0x4e6c` bit 2 when the residual
angle exceeds `(90 − cfg+0x170)°`.

**[PARTIAL — viewer wired] Bank resolution and missing clips (slots ≥ 2, incl. action banks ≥ 0x500).**
- `FUN_00a4a420(pair, idA, idB, blend, frame, rate, flags, remap)` only remaps when
  `remap == 1 && pair == 1` (layers 2/3): slot 0/1 → 8/9 if `+0x4e6f & 1`; then slot 7 (InA) if
  `+0x2a08` bit 3 and `0x700|clip` exists. Plays via vt+0x78 (`0xa45890`) → vt+0x200 (`0xa57490`).
- `0xa57490` (player playMotion): `id == 0xffff` → clear layer; else one-time `FUN_00a4c6a0`
  attach init (`+0x3b60`), `+0x3b68 == 1` forces blend 0, `id = FUN_00a459d0(id)`, mirrored
  (`+0x2f21`) → `flags |= 0x100`, then `FUN_0062f120` → `FUN_00facf00` (cModel layer set).
- `FUN_00a459d0`: only slot 0/1 get `s+2 → s → s+8`; **every other slot is returned unchanged**.
  The same inline resolve is duplicated in `FUN_00a4dfe0` (attach offsets), `FUN_00a49c10`,
  `FUN_00a4a0e0`.
- `FUN_00facf00(layer, id, blend, frame, rate, flags)`: layer rec `model+0x3b0+layer*0x140`;
  writes blend (+0x40/+0x44), state `+6 = 0x102` (cross-fade from previous pose; layer 0 from an
  empty layer starts unblended), id +4, rate +0x5c, flags +0xc, weight +0x48 = 1. Clip lookup
  `rMotionList = model+0xe04 + bank*4`, `FUN_0118cf80`: `lmt+0x68`, `clip < u16 +6`,
  `*(+8+clip*4)`. **Missing list or clip → layer id = 0xffff, frame/end 0, return 0** — no
  secondary fallback, the layer just fades out to the layers below. Found → end frame =
  `frames-1`, frame clamped, flag 4 set if clip `+0xc < 0` (loop), `+0x20000` flags add frame to
  the current one.
- Port rule: missing action-bank (≥ 0x500) clips are a content gap, not a lookup bug; never
  substitute another bank. Clear (or, as the viewer does, keep) the upper layer.

**[STATIC ANALYSIS ONLY] Cover side; [PARTIAL] dash exits:** see PLAYER_CONTROLLER.md "Sweep 11". `FUN_00a73de0(value, idx)`
writes `+0x3b70[idx]` (0 weapon hand, 1 hand at cover entry / restore target, 2 cover-side
request); `FUN_00dac880(p, 0x19, frame, -1)` snaps to the straight dash row (BhA 78/79,
blend 0, lean 0, sector 2) in FSM state 0x10.

**Viewer note — strafe clips have no upper half.** Bank A 94/96/98/100/102/104 author only the
even (lower) block; their odd ids do not exist in any bank (B has only 91/95/99 upper). Layer 2
(91 / ready XFS) must therefore cover the upper body for the whole aim; any upper source that
re-derives "the layer-0 pair" from the *current* layer 0 during a fade lands on bind (T-pose).
A layer-2 takeover blends out the N+1 clip that was paired with the layer-0 motion live at
takeover (`set_paired_body_motion 0x00a458e0`); the viewer snapshots that motion
(`FadingUpper.pair`).

**Ready begin owns layer 0 (BH6.exe).** Action 33 init `0x00dc0c40` resets `+0x4e68` (FSM bit3
off) and `pl_weapon_ready_begin_update` `0x00dc0e20` plays **L2 89 + L0 88** (variant 0) or
**L2 87 + L0 86** (variant 1, wrap(target − yaw) ≥ −45°, mirror flips), blends 10 / 5 frames. The
aim strafe/turn clips (94–104) start only in ready loop 34 (init `0x00dc1340` sets bit3; update
`0x00dc1510` L2 = 91), entered when L2 frame ≥ 16.0 (`DAT_01514e50`, evaluator `0x00abd1d0`).
So a lower-only strafe clip is never on layer 0 without 87/89/91 on layer 2.

### 7.16 Runtime cfg, melee combo timing, viewer aim layers (sweep 12) **[C] [PARTIAL]**
- `DAT_017d0468` = sPlayer; cPlParam embedded at +0x4c with compiled defaults (no rPlParam):
  `cfg+0x50` = 10 (blend frames), `+0x64` = 0.7 (run threshold), `+0xa4` = 1.0 / `+0xa8` = 1.2
  (foot / dash layer rate), `+0x154` = 0.4 (minimum active stick-power gate; `FUN_00d9bec0` zeros ≤0.3), `+0x160` = 100 (aim-turn rate
  divisor ⇒ 94/96 play at 1.0× for 100°/s of camera yaw), `+0xe4` = 1.6 s (melee combo memory).
  Full table: PLAYER_CONTROLLER.md "Sweep 12".
- **Melee timing (Leon AcA, §7.7):** 381 follow-up opens at layer-2 frame **52** (evaluator
  `0xabdec0` literal `DAT_01512014`, inside event b17 50–87); cancel to locomotion needs event b31
  (66–87) plus a pending non-locomotion request, or motion end (`+0x4e68` bit 28). 382/387/391
  have no further melee branch. Combo memory `+0x3a94/+0x3a98` (1.6 s) is written at attack_ex
  start (`FUN_00dcb0d0` → `0xa44cf0`) so 381→382 alternation survives a cancel.
- **Viewer (`examples/play.rs`):** while aiming a firearm, `aim_locomotion` replaces the gait FSM
  for layer 0: strafe pairs `aim_strafe_pair` (sector rows above, layer-1 weight frac/90,
  10-frame cross-fade at the same frame on sector change), still aim 90 phase-locked to the upper
  layer, turn-in-place 94/96 with rate |yaw°/s|/100 (replayed under a 10-frame cross-fade if the
  one-shot ends while the camera keeps turning; 0.1 s settle back to 90). Body yaw follows camera
  yaw (bounded 600°/s); the turn clips' authored root yaw is never applied, so backward strafing
  does not flip. Layer 2 stays the aim action (91).
- **Viewer locomotion phase driver:** `Player::locomotion_phase` stores raw `+0x5048` phase values;
  `LocomotionPhase::wants_transition` makes phase state authoritative instead of detecting starts
  with successive gait comparisons. Start phases block a new transition until their `Playing::then`
  one-shot reaches the final authored frame, then advance walk 1→2, run 6→7, turns 0xa→0xb / 0xc→0xd,
  and dash 0xf→0x10. Dash stop 0x11 is distinct. Start clips are always used; no bypass toggle or
  percentage-based start skip is used. `ReadyPitch` scales remain separate from turn weights: valid pitch
  is clamped to the authored range, while missing/nonfinite input or a degenerate range holds the
  last valid gains
  during aim instead of momentarily substituting neutral zero. Exact mid-pitch remains neutral.
- **Root blending fix:** layer-1 root translation/yaw is now lerped over layer 0 by the row weight
  (matching the pose blend). The previous additive sum doubled speed at row edges (e.g. walk
  forward = 50/50 of 10/12 moved 1.5× and strafe 98+100 at the sector seam moved diagonally).
- **Damage-upper action607 [PARTIAL]:** at completion with context bits12/13 clear, the viewer wires
  req0 + explicit eligibility snapshot → action1, otherwise wait0. Cover-context return is excluded;
  StateOnly timing and event/request production remain placeholders.

### 7.17 Cover-side state dispatch and scene-driven pad macro (Ghidra sweep 14) **[C] [STATIC ANALYSIS ONLY]**
- Cover-side dispatch is encoded in the controller action state: `FUN_00a45d90(int intel)` extracts
  `(intel+0x2a08 >> 4) & 0x3f`; `FUN_00dad0e0(player)` switches on that value. Case `0x10` calls
  `FUN_00a75a20(0,1)` followed by `FUN_00a73de0(1,2)`, setting the requested side (`player+0x3b78`)
  to 1. `FUN_00dc22e0` reaches this handler when its action flags at `+0x10` contain `0x100000`.
  This confirms side choice is at least partly state-driven; the raw pad/geometry event that enters
  state `0x10` is still unknown. See PLAYER_CONTROLLER.md "Sweep 14" for the cover-hand mirror,
  peek-action, and exit implications.
- Scene object `FUN_0048a970` (data ref `0x01512934`) gates a replacing macro-0 handoff on stage
  progress 10–29: local intel slots 4 and 5 must both have type bytes `(1,2)` and a live command
  (`FUN_00a44910`), then it calls `FUN_00ab6b30(0,0)` for each and latches scene `+0xf95`; at stage
  progress ≥30 it closes the branch. `FUN_00ab6b30(cmd,index,additive)` is the direct `cmd+0xae4`
  writer: a nonnull table entry sets active `+0xae4`, mode `+0xae5`, the sequence pointer `+0xabc`,
  and copies the first 0x24-byte step into the command buffer. Thus scene interaction starts the same
  sequencer documented in §7.14 / PLAYER_CONTROLLER.md Sweep 10; `FUN_00ac1c00` later merges it with
  live input and the frame tick advances/releases it.
- The same stage updater has separate health-ratio/low-HP achievement checks after progress >49 and
  a 20-record object-key cleanup pass. Based on each primary object lookup/type and four fallback
  keys, matching secondary-type objects take vtable slot `+0x160`, then `FUN_00ad3f20` →
  `FUN_005968b0`, which asks the object manager to remove the encoded key and sets object `+0xa82`
  bit 31. Its `+0xf9a` branch also builds one-time event/listener records. Exact payload meanings
  and manager-side scheduling remain unresolved; controller-side details and guarded conditions are
  in PLAYER_CONTROLLER.md Sweep 14.
- **Sweep 13/14 resweep (2026-10-15):** Sweep 13's viewer-side phase correction has no independent
  native target; its Sweep 8 locomotion-FSM parent matched the existing record. Sweep 14's raw table
  read confirms 20 primary entries of type `0x14`; their fallback slots use type `0x01` and keys
  `0x0000`–`0x002f`, padded by `(0xff,0xffff)`. The dispatcher has 12 direct xrefs, seven resolving
  to named functions and five lacking Ghidra function boundaries. This does not identify the raw
  event entering state `0x10` or resolve object-name/type semantics; full key list and caller limits
  are in PLAYER_CONTROLLER.md Sweep 14. **[STATIC ANALYSIS ONLY]**

### 7.18 Contextual attack dispatch from the dying loop (Ghidra sweep 15) **[C] [STATIC ANALYSIS ONLY]**
- Action-table index **688** is `pl_act_dying_loop` (`FUN_00ab3fb0`). After higher-priority
  branches, with `FUN_00a532c0()==1` and `FUN_00a44550()==false`, a nonzero intel byte `+0x4a8`
  sends `FUN_00a6e3e0` the `0x4000000` flag. The resolver clears the saved target and queues index
  **392**, `pl_act_attack_ex` with tflags `0xb`.
- Index 392's evaluator `FUN_00ab4480` exits only when player `+0x4e68` bit 28 is set; it then
  requests index 688 through `FUN_00a49630`. Native control flow therefore forms a conditional
  **dying-loop → attack_ex variant 0xb → dying-loop** sequence whose return is motion-end-driven,
  not a fixed timer.
- This is a distinct action/animation path from ordinary melee index 381. It is a plausible
  contextual counter path, but Ghidra evidence does not identify the producer/meaning of `+0x4a8`,
  the EX_ATTACK row-11 clip, or the prompt/input; do not label it a confirmed zombie counter. The
  dying-loop evaluator also routes `+0x735/+0x736` through `FUN_00a49090` / `FUN_00a49110` to
  posture/movement actions (indices 428–432, 460–465, 689–690); meanings remain unresolved. See
  PLAYER_CONTROLLER.md Sweep 12 follow-up for request arbitration and conditions.

### 7.19 Request 381, stamina gate 391, and the unresolved contextual trigger (Ghidra sweep 16) **[C] [STATIC ANALYSIS ONLY]**
- `FUN_00ac1c00` writes request 381 (`0x17d`) when the Aim-off branch reaches `0x00ac5ad9` and
  logical Fire `Trg & 0x800` is set. It applies the per-action gate, then writes `cmd+0x181` at
  `0x00ac5b11` (`req[381]`, `uPlIntel+0x601`). `FUN_00ab5a30` later arbitrates this byte against
  earlier requests and only dispatches it while current action is not 37; the byte does not directly
  select a clip. See `PLAYER_CONTROLLER.md` Sweep 16 for the input mapping and exact gate.
- Index 391 (`pl_act_attack_ex`, variant flags `0xA`, evaluator `FUN_00ab8d90`) has a low-nibble
  value of 10. Generic `requestAction` (`FUN_00a45ef0`) rejects when its player vtable `+0xe8` check
  is enabled and current `+0x1f0` value is below 10; absent action flag `0x20`, it calls `+0x1ec(10)`
  before the action manager. No hard-coded 391 or current-action-ID branch exists in that function.
  This conflicts with the controller's “391 no-stamina” label if interpreted as an ordinary,
  stamina-checked request; the exact producer/override path is unresolved, not a new animation claim.
- The dying-loop gate remains: action 688 requires its other state predicates and nonzero
  `uPlIntel+0x4a8` before flag `0x4000000` makes `FUN_00a6e3e0` request 392 (variant `0xb`), which
  returns to 688 at motion end. Sweep16 found a separate `0x007...` writer candidate,
  `FUN_00736490`, that sets receiver `+0x4a8` and performs slot-10 event-predicate plus linked-object
  (`+0x54`) proximity/candidate selection against `FUN_007362d0()` positions. The receiver type has
  not been tied to the `uPlIntel` instance read by action 688; no enemy identity, QTE window, or
  hit-reaction frame is established. Treat the candidate as an unresolved lead and the counter
  interpretation as a hypothesis.

### 7.20 Sweep 17 corrections: 391 free, `+0x4a8` = fire request, reload cancels (Ghidra sweep 17) **[C] [STATIC ANALYSIS ONLY]**
- Action 391's `0xA` is its action-table variant (tflags), not a stamina cost; `cPlActParam[391]` is 0
  (static init `0x014beab0`, store `0x014bfef2`), so the request always passes. Producer:
  `FUN_00a57d90` (player `+0x2a08` bit3 exhausted) → requestAction 391, or 373 for the descriptor
  `(+0x1c & 0xffff00)==0x100`, low byte 2 case; called first in melee resolver `FUN_00a6e3e0`.
- `uPlIntel+0x4a8` is request byte req[36] `pl_act_weapon_fire` (request base `+0x484+id`). Written by
  `FUN_00ac1c00` at `0x00ac5a50` (Aim held + Fire held) or `0x00ac5c09` (`player+0x4e68` bit4 + Fire
  held). Dying loop 688 → 392 (`FUN_00ab4480` variant 0xb) is therefore “shoot while downed”, not a
  QTE/proximity counter. `FUN_00736490` belongs to `uEm4200Intel` (enemy AI) and is unrelated.
- Reload (37): dispatcher `FUN_00ab5a30` skips the locomotion/weapon-ready block (`0x00ab5fc5`) but
  still honours req[381] melee, req[483], req[42]; earlier high-priority requests (weapon change 38,
  tablet, cover, wireless/reaction) also apply. Fire req[36] is ignored by reload evaluator
  `FUN_00ab8250`. Clip-side: melee/391 can cut a reload clip mid-play. See PLAYER_CONTROLLER.md Sweep 17.

### 7.21 Sweep 18: action-state bits gating clip transitions (Ghidra sweep 18) **[C] [STATIC ANALYSIS ONLY]**
- `player+0x4e68` bit28 (`0x10000000`) = “action finished”; set in action update mostly when the
  driving motion layer reports end/loop (`FUN_00fa8180`: layer byte `+6 & 5`). Reload (37): after the
  layer-4 reload clip ends, a 1.0 blend counter falls by `Δ × 6` (≈ 1/6 s at Δ in seconds;
  mirrored into `player+0x8f8`) before bit28 fires, so the next clip starts after that blend.
- Bit2 (`0x4`) = weapon raised. Reload preserves it from the previous action, and at reload end
  bit2 + held aim request (req[34]) returns to `weapon_ready_loop` instead of idle.
- Bit4 (`0x10`) = low/downed posture; dying_loop 688 sets it on entry, enabling Fire-only shooting
  (688 → 392 variant 0xb → 688).
- Dying loop shoots only while HP == 1, `+0x2a08` bit15 clear and bleed-out timer `+0x3aac` > 0
  (`FUN_00a532c0()==1 && !FUN_00a44550()`). See PLAYER_CONTROLLER.md Sweep 18.

### 7.22 Sweep 19: dying-loop exits and critical state (Ghidra sweep 19) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** player-only 688–691 fire/aim/crawl/turn/exit priority is wired and tested; live event/request production, stage recovery exits, and animation timing remain unmodeled.
- 392 (`pl_act_attack_ex`) finished (`+0x4e68` bit28) → always back to **688** (`FUN_00ab4480`).
- 688 leaves to a get-up clip when not “dying-with-timer” (`FUN_00a532c0()!=1` or bleed-out `+0x3aac==0`):
  **446/447/448/449** `pl_act_gets_up` (HP ≥ 2 vs HP 1 × `+0x4e78` bit2), or **458/481**
  `pl_act_motion_ex` when `FUN_00a4a9e0(1)` fails (`+0x4f68 > 5.0` or `+0x301c` bit18).
- Bleed-out timer is in **seconds** (Δ = frames/60); at 0 the player **self-revives** (`FUN_00a63340`
  from `0xace86c`) into the 1-HP critical state (`+0x2a08` bit15, effect 0x230, slow HP regen) and
  688 plays the get-up. Death clips 693/601/695/696 come only from the damage reaction path.
- See PLAYER_CONTROLLER.md “Sweep 19”.

### 7.23 Sweep 20: native 3-bone leg IK — toe/foot reversed hierarchy (Ghidra sweep 20) **[C] [STATIC ANALYSIS ONLY]**
Fixes Leon's "front of the foot bends" during sprint (BhA 78) and every leg-IK clip.
- Legs use `uCnsLimbIK` mType **0x1d** (three-bone; created in `FUN_00acedb0` on joints 16/20),
  `mEffBaseNo` (+0x84) left at the ctor default **0xff** ⇒ effector data are **model space**. Arms
  use mType 0x18 (two-bone) with base joint 3 (that is why hand ids 8/13 are chest-relative).
- Solve `FUN_00648090` (vt+0x58): modes 0x1d–0x22 take end = joint id+3 (**toe 19/23**) and mid =
  id+2 (ankle 18/22), copying their *track* rotation (+0x60) and translation (+0x80); then
  `model vt+0x50(mEffBaseNo, id, mType)` gives the base matrix and `FUN_00642e60` solves.
- `FUN_00642e60(this, baseMtx, startId, mType)`:
  1. `toeWorld = R(q_toe) · base`, `toePos = t_toe · base` — **toe usage-0 rotation is the toe's
     model-space orientation** (with u1 = position target).
  2. `ankleWorld = R(q_ankle) · toeWorld` — **the ankle track rotation is relative to the toe**
     (reversed hierarchy: the foot hangs from the toe/ball), `anklePos = toePos − ankleWorld ·
     toeBindOffset` (joint +0x50).
  3. hip/knee two-bone law of cosines (acos clamp [−1,1], straight flag when reach ≥ l1+l2), pole
     from mType (0x1d +Z, 0x1e −Z, 0x1f/0x20 ±Y, 0x21/0x22 ±X), locals rebuilt via `FUN_005e0f70`
     (inverse) + `FUN_00639980`.
- Consequence: final local toe rotation = `q_ankle⁻¹`; final ankle global = `q_toe·q_ankle`.
  The viewer previously used `q_toe` as a *parent-local* toe rotation (up to 119° from bind) →
  toe flexed 45–49° mean, 120° peak, relative to the foot. Native flex = |q_ankle| ≈ 0.3–0.6° in
  swing, 28–38° only during push-off (BhA 78 L f3–6, R f24–27) — real toe dorsiflexion.
- Reach check (probe_toe3): hip→native ankle ≤ 83.5 cm for all frames (l1+l2 = 84.45), so no
  clamp is involved; the bug was purely the hierarchy interpretation, not bone indices.
- Viewer: `bevy_bridge.rs::solve_leg_ik` now does exactly this (`ankle_global = q_toe·q_ankle`,
  ankle target = toe target − ankle_global·toe_offset, then `ankle_local = g_knee⁻¹·ankle_global`,
  `toe_local = q_ankle⁻¹`). Test `sprint_toe_does_not_overflex`: toe 19 max 43.4° mean 4.3°, toe 23
  max 37.7° mean 3.8° (was mean 45–49°). **The "toe u0 without a u1 track" case cannot occur**: every
  toe rotation track in `pl0000` comes with its usage-1 target — `examples/probe_toe_u0.rs` over both
  A/B banks reports rotation-only 0, rotation+target 316, target-only 0, so the parent-local fallback
  is unreachable and was left alone. **Pole convention:** native picks the bend plane from a model-space
  pole (`mType 0x1d` = +Z, `FUN_00642e60`); the viewer instead hinges on the bind knee axis
  (`g_hip · bind_hip_rot⁻¹ · X`, `solve_leg_ik`), i.e. the pole as seen in the hip's bind frame. The two
  coincide while the pelvis keeps its bind yaw and diverge only for a rolled hip, which no measured
  clip needs (reach check: hip→native ankle ≤ 83.5 cm vs l1+l2 = 84.45).

### 7.24 Sweep 20: slide (`pl_act_sliding` 411–415/418) motion + event windows **[C] [PARTIAL]**
- Motions: 411/412 → `set_paired_body_motion(200, cfg+0x50, start 0 / 40.0 if variant 8, 1.0, 4)`
  (BhA 200/201, 109 fr); 413 (variant 0x20) → motion **190** blend **20.0** (BhA 190, 80 fr);
  415 `sliding_turn` → motion **300** (target moveset resolves to BhB clip **44** fallback, 78 fr);
  418 `sliding_to_stand` → motion **0xd0 = 208** (65 fr). All call `FUN_00a506c0(3)`
  (upper/lower paired body, layer set 3). The turn init `FUN_00dca570` sets low-posture / weapon-state
  flags via `FUN_00a45ec0(0x10,0)`, `FUN_00a55e40(1)`, `FUN_00a45ec0(4,0)`; it contains no direct
  yaw assignment. The evaluator's transition goes through `FUN_00a5ae90(...,0x20000)`, whose entry
  rule sets facing to current yaw under lock-on, otherwise to target yaw `+0x4e9c` minus
  `FUN_00a54170()` (weapon kind `0x116` retains current yaw). That is not evidence of a universal
  180° turn.
- Layer-0 coll-0 event bits drive the state (`is_action_bit_set(player, bit, 0, 0)`):
  | bit | meaning | clip 200 frames | 190 | BhB44 | 208 |
  |---|---|---|---|---|---|
  | 31 | cancel/exit window | 30–60 | 48–54 | 50+ | 33–64 |
  | 30 | fire allowed → `+0x4e68` bit29 | 30–108 | 52–79 | 40+ | — |
  | 29 | steering enabled (0x20 variant) / weapon swap edge | 30–108 | 0–79 | 30+ | — |
  | 28 | one-shot: `+0x3054=3`, `FUN_00a45240(0,0.7)` (ground impact) | 60 | 40 | — | — |
  | 17 | grenade-remote combo window | 66+ | 59+ | 55+ | — |
- Steering `FUN_00dbd490`: yaw += **±60°/s** (1.0472 rad/s, `DAT_01513034`) by sign of the aim yaw
  delta `+0x4ecc`; if 0 and stick active (`+0x4e78` bit1) uses stick angle `+0x4e98` clamped ±90°
  (0 if |a| ≥ 135°) minus dead zone `cfg+0x74`. Variant 0x20 steers only while bit29
  (`FUN_00dacf40`, same ±60°/s); sliding_turn steers by `+0x4ecc` only.
- **Reverse-input turnaround:** request producer `FUN_00ac1c00` sets `req[415]` when the stick direction
  class is nonzero and `|angle| >= cfg+0x60` (comparison at `0x00ac4cb4`); the numeric value of this
  particular `cfg+0x60` was not established. The 411/412/413 evaluator `FUN_00abf930` accepts that
  request only while layer-0/coll-0 event bit 31 is active: for clip 200 this is frames **30–60**.
  The `req[415]` branch has no additional `+0x4e68` / `+0x4e78` turn-specific bit test; higher-
  priority cover/get-up branches can still win. Otherwise it transitions through
  `FUN_00a5ae90(...,0x20000)` to distinct action **415** (`pl_act_sliding_turn`, evaluator
  `FUN_00abfb20`), whose motion 300 resolves to BhB clip 44 fallback. This is a separate action, not a
  sub-action code of 411. Entry yaw follows the target-yaw rule above, not a guaranteed 180° snap. The
  turn clip's authored 180° facing result and its root-translation delta relative to slide entry
  were not proven from the inspected init/evaluator; no dedicated player displacement/collision-offset
  register for this turnaround was identified. Do not infer a specific yaw write or offset register.
- See PLAYER_CONTROLLER.md "Sweep 20" for entry/exit rules.

### 7.25 Post-slide prone locomotion: lower-only scoots and encoded rolls [IMPLEMENTED] viewer family; [STATIC ANALYSIS ONLY] native request rules

- Ready427 = BhA164/165. Move428 (FSM0x17, `FUN_00a5d9d0`, update0x00da83b0) blends
  **lower-only** BhA172/174/176/178 with native layer-2 **165** (`164 | 1`; do not substitute the
  standing aim hold 90/91 — it snaps the chest upright on scoot entry, the 2026-11-12 regression).
  Do not demand175/177/179:
  they are absent in the actual base/weapon LMTs. Table0x0176c798 has normal rows
  `[(172,178),(178,174),(174,176),(176,172)]`, mirrored rows offset+6
  `[(172,176),(176,174),(174,178),(178,172)]`; wrap angle+180°, sector90°, fraction weight.
- Roll entry `FUN_00db7a30` table0x0178dfa0 contains action/normal/mirrored motion tuples:
  429→0x122/0x122 (**BhB34/35**),430→0x120/0x120 (**BhB32/33**),
  431→168/170,432→170/168 (**BhA168/169 or170/171**). Encoded bit0x100 selects BhB;
  it is not a literal BhA clip index. Facing uses player+0x4e78 bit1; lateral rate1.25.
- Prone fire433 = paired BhA166/167. The actual base pair has43 frames and `loop_frame=0`;
  the viewer overrides only the requested shot's lower playback instance to one-shot, maps the
  upper by clamped phase, then returns to427. Shared LMT metadata remains untouched. Standing
  weapon fire84/85 and hold91 are not valid substitutes for a prone torso.
- `FUN_00ac0070` request offsets+0x630–0x634 dispatch428–432; builder `FUN_00ac1c00`
  uses config70°/135° cones,0.4 movement gate,0.7 fresh-roll gate,0.1s cone-age window.430
  is a forward reversal of429, not a ready-loop forward evade. See COMBAT_MECHANICS.md and
  PLAYER_CONTROLLER.md for controls and deferred native event/pitch/retarget gaps.

### 7.26 Traversal animation exits: event windows and vault handoffs (Ghidra sweep 21) **[C] [STATIC ANALYSIS ONLY]**

Two new traversal-state findings from `ACTION_TABLE.md` entries 62–83 and their evaluators:

- **Traversal exits are authored-event aware.** Evaluator `FUN_00ab8d90`, used by actions 62
  (`fence`), 63 (`1m_up`), 65 (`2m_up`), 69 (`3m_front_jump`), and 83 (`getting_over_pupa`), checks
  layer-0/coll-0 clip event bit 31 (`is_action_bit_set(player,0x1f,0,0)`). If that event is set and
  `player+0x4e78` bit 14 is set, it immediately requests action 1 (`walk_to_wait`); otherwise it
  requests action 1 when `player+0x4e68` bit 28 (action finished) is set. Thus bit 31 is a conditional
  early exit, not an unconditional end marker. The meaning of `+0x4e78` bit 14 is not yet identified.
- **Fence / climb-up follow-up actions have a second event-gated route.** Evaluator `FUN_00ab47b0`
  covers actions 70–73 and 76 (same traversal classes with tflags `0x10`). On layer-0/coll-0 bit 31,
  if request byte `uPlIntel+0x488` (req[1]) is zero, it requests action 7 (`run_stop`) immediately.
  Otherwise it waits for bit 28; at motion end, nonzero `uPlIntel+0x48c` (req[2]) selects action 8
  (`dash`), while zero selects action 4 (`walk`). This is a distinct evaluator path from the basic
  traversal actions above; meanings of those request bytes in this state are not proven.
- **Dash-to-vault does not have a fixed landing action.** `FUN_00ab2d50` (actions 77/78) waits for
  bit 28, then selects action 178 (`getting_over_to_cover`) when `uPlIntel+0x536` is nonzero and
  `player+0x4e80` bit 2 is set. Otherwise, `player+0x4e78` bit 3 selects between actions 179/180;
  both are `getting_over_to_dash`, with tflags `0x80000`/0. This proves a native post-vault handoff
  into either cover or one of two dash-continuation variants, not a single fixed transition. The
  meanings of the gating fields and per-bit mapping of 179 vs 180 remain unknown.
- **Collateral:** evaluator `FUN_00ab4730` (actions 64, 66–68, 79–80) waits for bit 28 before
  requesting action 1. `FUN_00ab2c70` (actions 74–75) first sends action 7 when event bit 31 is set
  and `uPlIntel+0x488` is zero; otherwise, event bit 17 plus nonzero `uPlIntel+0x620` calls
  `FUN_00a5ae90` with the value returned by `FUN_00a45d60(8,0,0)`. If neither branch wins, bit 28
  routes to action 8 or 4 according to `uPlIntel+0x48c`. `FUN_00ab2df0` (action 81, sliding
  1m-down-to-cover) also waits for bit 28,
  then calls `FUN_00a48730` with the value returned by `FUN_00a45d60(8,0,0)`. Exact clip IDs,
  selector-field meanings and in-game frame timing were not established by this static Ghidra sweep.

### 7.27 Slide-turn camera follow and exhausted sprint comparison: [PARTIAL] viewer camera path; [STATIC ANALYSIS ONLY] native comparison
- Action 411→415 is gated by `FUN_00abf930` on coll-0 event31 during BhA clip200 frames30–60; action415 init `FUN_00dca570` sets low-posture/weapon-state bits without changing yaw. The 415 path in `FUN_00a5ae90` returns before its normal `FUN_00fa7f00` facing write; evaluator `FUN_00abfb20` has no camera update.
- Native camera follow is `FUN_0062c840`; it reads actor pose and camera orientation, uses `+0x4e68` bit2 / `+0x4edc` for vertical interpolation, and suppresses the extra `DAT_015163bc` vertical aim offset when low-posture bit4 is set. `FUN_00cc6d30` updates camera/profile parameters, and `FUN_00a54170` supplies camera yaw to relative heading code. These are context/follow paths, not an Action415 yaw snap; no action-specific pitch change was found.
- The native route requests action415 directly; no separate intermediate action ID was found. BhB44 itself contains the quick spin: its root yaw reaches about −180° by frame30. Viewer camera yaw now follows accumulated actor root yaw during action415 at a rate-limited 4.0 rad/s, using elapsed seconds rather than animation frames; it continues smoothly after exit until aligned. This reveals the turn without a snap, preserves camera-relative aim, and leaves pitch independent.
- Root-motion diagnosis: `pl0000BhB.lmt` clip44 is 78 frames, one-shot, root delta (−7.1, 0, +506.9) cm, yaw −0.1°→−179.9°. The quick spin completes by frame30; the rest of the body clip remains active. Rotating each translation delta by the actor's evolving yaw curls/cancels the authored +Z path, causing the wrong-way/near-stationary motion. `player_move` transforms translation by the 415-entry yaw, applies authored yaw to the actor, and rate-limits camera yaw throughout the turn. This is a viewer presentation/coordinate-frame correction, not a separate native turn action.
- Rebuilt-viewer headless capture (Xvfb, update150) reached `ActionId(415)`, `Idle` clip44 frame30/78, at 538 cm/s. The action/clip path is confirmed; the low camera framing crops much of the model, so a full-body visual review remains.
- Sprint hypothesis rejected on the inspected native paths: `FUN_00a68e30` common enable is `+0x4e68` bit3; `+0x5048` state0 with action8/intent `0x10` enters sprint-start phase `0xf`, whose held-input branch reselects mode `0x11`. `FUN_004738f0(0)` / `FUN_00fa8170` tests layer-0 motion-state byte `+6` bit2 for transition completion in the common FSM.
- Exhaustion status `+0x2a08` bit3 changes exhausted run bank/rate, not the sprint start gate. `FUN_00a57d90` requests exhausted melee action391 (or 373 for one descriptor); `FUN_00ab8d90` tests L0 event31 / `+0x4e78` bit14 or `+0x4e68` bit28, and `FUN_00a47840` exits to action1. `pl0000AcA.lmt` blocks80/81 are paired 171-frame one-shots: block80 carries root/leg tracks, block81 upper torso/arm tracks. Viewer pairs motion0x550 and holds body ownership until completion, then fades the transient action upper overlay before locomotion resumes. Exhausted locomotion's InA upper bank remains selected natively, so its tired hand pose can intentionally persist during sprint. This pairing fixes the frozen/paralyzed Action391 body and stale action pose; sprint jitter remains unresolved and no sprint gate was ported.

### 7.28 Prone reload and fire evaluators: posture exits and prioritized requests (Ghidra sweep 22) **[C] [PARTIAL]**
Request byte base is `uPlIntel+0x484`; action IDs below are action-table indices, not clip IDs.

- **Discovery 1 — prone reload 434 is a posture/recovery-aware evaluator.** Action-table callback table `0x01769db8` has entry `0x0176a480` (index 434), pointing to `FUN_00ab9180`; action 434 is `pl_act_weapon_reload` with flags `0x10`. The evaluator reads Aim at `uPlIntel+0x4a6` (`req[34]`). When Aim is absent, `FUN_00a532c0()==1 && !FUN_00a44550()` requests action **688** via `FUN_00a49630` (HP-1 critical state with nonzero bleed-out timer per Sweep 19); otherwise, when `FUN_00a4a9e0(1)` permits standing, `FUN_00a5ae10` selects get-up **446–449** from HP and `player+0x4e78` bit 2. Thus finishing/releasing Aim during prone reload can hand off directly to the dying loop or one of the get-up variants rather than always returning to prone-ready.
- If the HP-state result is not 1, `req[431]` (`uPlIntel+0x633`) and `req[432]` (`+0x634`) dispatch via `FUN_00a49110(0x8000/0x10000)` to prone turns **431/432**. When `player+0x4e68` bit 28 is set the evaluator calls `FUN_00ab6650`; before completion it calls `FUN_00a45da0` and `FUN_00a57ae0` to continue the action. These turn routes are suppressed in the HP-state-1 branch.

- **Discovery 2 — prone-fire evaluator arbitrates weapon and directional requests before fire.** `FUN_00ab8f70` is referenced by callback-table entries for actions **416, 423–426, and 433** (action 433 is prone weapon fire; 423–426 are directional prone-fire variants). Unless `FUN_00a4b320(0)==1` while Aim `req[34]` is clear, it examines inputs only when `FUN_00a532c0()!=1` and `FUN_00a4b320(1)==1`. Priority is: weapon-change `req[38]` (`+0x4aa`) → `FUN_00a59c10`; `req[41]` (`+0x4ad`) → `FUN_00a74270`; `req[42]` (`+0x4ae`) → `FUN_00a47ba0`; then prone requests **430, 429, 431, 432** in that order (`+0x632`, `+0x631`, `+0x633`, `+0x634`) through `FUN_00a49110` flags `0x2000`, `0x4000`, `0x8000`, `0x10000`. The helper maps these plain flags to the corresponding action IDs. If `FUN_00ab6710` passes and Fire `req[36]` (`+0x4a8`) is set, it calls `FUN_00a67f00`; bit 28 completes through `FUN_00ab6650`, while an unfinished action continues pose/aim maintenance via `FUN_00a45da0` / `FUN_00a57ae0`.
- **Collateral gates and handlers:** action 416 (slide fire) shares this evaluator. `FUN_00a4b320(1)` checks `player+0x4f48` against `DAT_01734740`; mode 0 additionally consults the object at `player+0x46c8`, action-state and event conditions (states `0x200/0x400` require event 31; other states except `2/0x20` test `player+0x4f4c<=0`). Threshold semantics remain unresolved. Weapon handlers inspect a 24-entry selection table beginning `player+0x46e0` with `0x1c`-byte records (byte `+5` participates in selection matching); active/pending selection words are at `player+0x46d8/+0x46dc`. `FUN_00a59c10` / `FUN_00a74270` emit category-specific transition actions; `FUN_00a47ba0` selects actions 42/43 or context variants 437/473 from computed flags. `FUN_00a45d60` returns the byte at `player+0x4e88` only when it is below 8; values ≥8 are returned as zero. Its bitfield meaning is unknown.
- `FUN_00a49110` also contains alternate flag branches (`0x20` and `0x4000000`) for other contexts, but the prone evaluator supplies the plain values above; do not infer those alternate paths apply here. Neither decompilation recovers authored fire-clip event frames or numeric direction labels beyond the action IDs.

Evidence is static BH6.exe Ghidra decompilation of `FUN_00ab9180`, `FUN_00ab8f70`, `FUN_00a49110`, `FUN_00a532c0`, `FUN_00a4a9e0`, `FUN_00a5ae10`, `FUN_00a4b320`, `FUN_00a59c10`, `FUN_00a74270`, `FUN_00a47ba0`, and `FUN_00a45d60`; see `PLAYER_CONTROLLER.md` Sweep 22 and `ACTION_TABLE.md` actions 416–434.

**[PARTIAL] Viewer status:** action434 recovery now selects 446–449 from HP and `+0x4e78` bit2; 423–426 movement/fire/completion routes are wired. Native eligibility/stand gates, req[38]/[41]/[42] handler outputs, weapon cadence, and live event production remain approximate or unmodeled.

### 7.29 Prone equipment, cover, and turn completion routes (Ghidra sweep 23) **[C] [PARTIAL]**
Action IDs are entries in `ACTION_TABLE.md`, not animation/clip IDs. Evaluator callback pointers are in table `0x01769db8`; motion-finished is `player+0x4e68` bit 28.

- **Discovery 1 — shared completion fork for low-posture equipment/fire actions 435–438.** Callback slots `0x0176a484`, `0x0176a488`, `0x0176a48c`, and `0x0176a490` all point to evaluator `FUN_00ab3320` (`weapon_change`, `wepmode_change`, `hand_type_change`, `weapon_fire`). Before bit 28, it calls `FUN_00a45da0` then `FUN_00a57ae0` to maintain pose/aim. On completion, `player+0x4e68` bit 5 routes through `FUN_00a49020` to action **456** (`pl_act_motion_ex`, tflags `0x2`); when bit 5 is clear, `FUN_00a49050` refreshes pose and requests **427** (`pl_act_lying_down_weapon_ready_loop`). The bit-5 semantic label remains unknown; both outcomes are static request paths, not confirmed visible poses.
- **Discovery 2 — prone/slide-to-cover completion resolves one of two cover-loop entries.** Actions **450/451** (`pl_act_lying_down_to_cover`) and **452/453** (`pl_act_sliding_to_cover`) use `FUN_00ab3410`; callback slots are `0x0176a4c0`–`0x0176a4cc`. At bit 28, the helper gets selector `player+0x4e88` via `FUN_00a45d60`, which returns the byte only if `<8` (otherwise zero). `FUN_00a48730` then sends action **87** (`pl_act_cover_wall_loop`, tflags `0x4`) when selector bit 2 is set; otherwise it sends action **129** (same class, tflags `0x8`). Its general `0x40` branch can route 184/222, but these are unreachable from this evaluator's sanitized 0–7 selector. `FUN_00a451b0(3)` samples `player+0x4e68` bits 19 and 12 ahead of the same helper; the checks choose calls with ignored immediates and do not change the observed 87/129 selector mapping. Do not assign a side/orientation meaning to `+0x4e88` bit 2 without further evidence.
- **Collateral — two prone-turn variants hand off through the prone-move resolver.** Actions **461–465** share `FUN_00ab3af0`, with callback slots `0x0176a4ec`–`0x0176a4fc`. On bit 28, current action 462 or 463 supplies the result of `FUN_00a45d60(0x20)` to `FUN_00a49090`; because the selector is sanitized to 0–7, `FUN_00a49090`'s `0x4000000` and `0x20` branches are impossible here. It calls `FUN_00a45da0` and requests action **428** (`pl_act_lying_down_weapon_ready_move`). Actions 461/464/465 instead request **456** directly. Incomplete actions retain pose/aim instead of taking these completion exits.

### Static evidence and limits
`FUN_00ab3320` checks the high completion bit and `player+0x4e68` bit 5, then branches to `FUN_00a49020` / `FUN_00a49050`. `FUN_00ab3410` checks completion and calls the selector chain `FUN_00a451b0(3)` → `FUN_00a45d60` → `FUN_00a48730`; `FUN_00a45d60` body is `MOV CL,[ECX+0x4e88]; CMP CL,8; SBB AL,AL; AND AL,CL; RET`, so invalid values are cleared. `FUN_00ab3af0` compares current action at `player+0xf58` to `0x1ce/0x1cf`, then calls `FUN_00a45d60(0x20)`; the immediate `0x20` is ignored by `FUN_00a45d60`, and its sanitized return value is passed to `FUN_00a49090`. This makes the helper's `0x20` branch unreachable in this call path, producing action 428. Selector semantics, exact animation clips/timing, and in-game cover orientation are unresolved.

**[PARTIAL] Viewer status:** Actions435–438 model/test the bit-28/bit-5 completion fork to456/427. Prone turn completions 462/463→428 and 461/464/465→456 are [IMPLEMENTED] and tested; StateOnly timing/visuals and equipment handlers remain partial. Cover450–453 is excluded.

### 7.30 Entry-state reset and completion-bit production (Ghidra sweep 24) **[C] [STATIC ANALYSIS ONLY]**
`FUN_00a75530` is called from player-action init and clears the three dwords at `player+0x4e68/+0x4e6c/+0x4e70`; action-specific setup then ORs context masks into `+0x4e68` via `FUN_00a45ec0`. Slide 411 init (`FUN_00dc9fc0`) and turn 415 init (`FUN_00dca570`) both set bits 4 and 2 (`0x10|0x4`), while their aim/fire mode differs (`FUN_00a55e40(0/1)`). Completion bit 28 (`0x10000000`) is not established by these init functions: action evaluator `FUN_00da4650` adds it only after `FUN_00fa8180()` reports finished and the action-local byte `+0x14` is clear, then marks that byte to prevent a repeat. The shared evaluators in §7.29 read this bit as the completion gate.

The cover/prone completion chain reads `player+0x4e88` via `FUN_00a45d60` (fixed machine-level `[ECX+0x4e88]` read, clamp to 0–7); this pass did not locate a writer in the inspected entry/reset/evaluator functions. Its value's producer and selector semantics remain unresolved. Do not infer that bit 2 encodes a specific cover side or that the field is an environmental collision register. `FUN_00a451b0(3)` additionally exposes selected bits from `+0x4e68` to the cover evaluator; see [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 24 for mapping and static evidence. Cross-reference: `PLAYER_CONTROLLER.md` Sweep 23; action definitions and tflags are in `ACTION_TABLE.md`.

### 7.31 Cover weapon-ready loop continuation and input arbitration (Ghidra sweep 25): [PARTIAL] viewer route; [STATIC ANALYSIS ONLY] evaluator **[C]**
Actions 172 (`pl_act_cover_wall_weapon_ready_loop`, tflags `0x808`) and 261 (same action class, tflags `0x848`) use evaluator `FUN_00abf570`; callback slots in `0x01769db8` are `0x0176a068` and `0x0176a1cc`.

- **Discovery 1 — Aim-release continuation depends on a stage-table value.** With Aim request 34 clear (`uPlIntel+0x4a6`), `FUN_00abf570` calls `FUN_00a47ae0`. The helper reads a stage-indexed value from the table rooted at `DAT_017cf49c` (index stride `0x3ce4`, field offset `0x412a4`): value `0x226` requests action 496; value `0x227` checks signed `player+0x4e84`, requesting action 35 when negative or action 504 otherwise; all other values request 35. The 504 branch also calls `FUN_00ab6d30`, which zeros player `+0x830/+0x834/+0x838/+0x83c/+0x848/+0x84c/+0x850` and writes `DAT_0180ba00` to `+0x85c`. Names/semantics of these fields and stage values are not established.
- **Discovery 2 — directional-dive requests preempt weapon actions in the cover loop.** The evaluator offers `req[420/421/422]` (`uPlIntel+0x628/+0x629/+0x62a`) to `FUN_00ab6360`; these are dive actions in the action table. Request 420 samples `FUN_00a451b0(3)`: selector mask `0x48` diverts through `FUN_00a48ca0` to action **131** (`pl_act_cover_wall_end_to_ready`); otherwise `FUN_00a48d80` gets flag `0x2` and normally requests **420**; its `FUN_004805e0` context result `0x119/0x11a` selects **270/268** instead. Requests 421/422 call `FUN_00a48d80` with flags `0x4/0x8`, requesting **421/422**. If none handles, it processes Fire 36 (`+0x4a8`) via `FUN_00ab9fd0`, weapon change 38 (`+0x4aa`) via `FUN_00a59c10`, request 41 (`+0x4ad`) via `FUN_00a74270`, reload 37 (`+0x4a9`) via `FUN_00a59870`, then request 56 (`+0x4bc`) via `FUN_00a5a350`. It returns on the first handled branch; when no branch transitions, it calls `FUN_00a45da0`/`FUN_00a57ae0` to maintain aim pose. This identifies control-flow priority, not physical input producers or clip/event timing.
- **Collateral:** the no-Aim path's `FUN_00a47ae0` also maps all non-`0x226/0x227` stage values to action 35. The held-Aim/context route calls `FUN_00a451b0(3)` and `FUN_00a45d60` before `FUN_00a48b60`; that resolver branches on selector bits (e.g. 145/146 if bit 2 is clear, 102/103 if set). The selector is `player+0x4e88` sanitized to 0–7; its meaning remains unknown.
- **Post-boundary follow-up (2026-10-15):** the user-created Ghidra boundary now decompiles rows419–422 as `FUN_00abf710` (`void __thiscall FUN_00abf710(int param_1,int param_2);`), with DATA xrefs at `0x0176a444/0x0176a448/0x0176a44c/0x0176a450`. It shares the event31 + clear req[34] + `FUN_00a4a9e0(1)` → `FUN_00a5ae10` recovery route with `FUN_00ab2f70` (rows430–432), and also contains bit29/Fire, event `0x11`, completion, and context branches. This establishes shared static control flow, not clip identity or same-runtime-instance aliasing; full branch evidence is in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 25.

Static evidence: named decompilation and xrefs are in `/tmp/re6-sweep25-26-boundary-followup.log`; the initial pre-boundary raw-only observation remains historical. No live animation verification was performed. Full branch/offset notes are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 25.

### 7.32 Damage-lying and damage-reaction animation handoffs (Ghidra sweep 26) [PARTIAL]

These findings map evaluator and event-bit control flow, not specific `.lmt` block identities, event-frame windows, or visible poses. The viewer now wires/tests the player-only routes from explicit state/request/event snapshots; native clip timing and live event production remain unmodeled.

- **Discovery 1 — actions 588/590 (`pl_act_damage_lying_loop`) do not have one fixed recovery exit.** `FUN_00ab45e0` branches on `player+0x4e68` bits 29/30/28, request bytes `uPlIntel+0x741`, `+0x488`, `+0x4a6`, `FUN_00a4a9e0(1)`, and bit 5. Destinations include 585/586 (`pl_act_buttobi_damage_to_lying`), 701/702 (`pl_act_motion_ex`), 591/592 (`pl_act_damage_gets_up`), 456 (`pl_act_motion_ex`), or 427 (`pl_act_lying_down_weapon_ready_loop`). Resweep raw instructions confirm the mode-1 predicate returns `AL=0` when `*(float *)(player+0x4f68)>5.0`, else `AL=1` iff bit 18 of `*(uint *)(player+0x301c)` is clear; callers test `AL`, so decompiler upper `in_EAX` bits are irrelevant. The fields' semantic names, request `+0x741`, and state bit 5 remain unknown. Full action-to-action matrix: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 26.
- **Discovery 2 — shared damage evaluators gate continuation requests on L0 motion event 31.** `FUN_00ab3030`, shared by 585/586 and numerous damage actions (including `damage_em3300` rows **643/644**, flags 0/1), first checks `is_action_bit_set(player,0x1f,0,0)`, which reads layer-0, collection-0 LMT event bit 31 (`player+0x4c0` bit 31 for this call). Requests and state bit 5 then select alternate continuation branches; after action-finished bit 28, fallback requests 587, 456, or 427. The event-bit gate is distinct from the completion gate, but the relevant clips/frame windows and bit-5 semantics remain unknown. The 643/644 rows were verified in the focused Sweep25/26 callback scan.

The viewer evaluator path is [PARTIAL]; do not infer animation clip bindings from action IDs. `Resident Evil 6/re6_archive/src/combat.rs::native_mode1_predicate_al` models/tests the mode-1 low byte, but is not live-wired because playback snapshots lack raw `player+0x4f68`/`+0x301c` and the nested source words. Read-only field-flow analysis found `FUN_00acb940` updating `+0x4f68` in the per-player update chain and traced the whole-word `+0x301c` writer through `FUN_0129b6b0`/`FUN_0129c340`; the branch selector is now mapped: high-byte bit 25 clear selects `+0x2e28`, otherwise bit 26 clear selects `+0x2e40`, else `+0x2e48`. Source-word meanings and same-runtime-instance aliasing across separate callback-table paths remain unknown. `+0x301e` had no literal-code-search hits. Details and caveats: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 26. Focused resweep: `scripts/re6_sweep.py 25-26`, `/tmp/re6-sweep25-26-recovery-gate-final.log`.

### 7.33 Get-up evaluator interrupts and exit variants (Ghidra sweep 27) [PARTIAL]
Actions 446/448 (`pl_act_gets_up`) use evaluator `FUN_00ab92a0` at callback slots `0x0176a4b0/0x0176a4b8`; actions 447/449 use `FUN_00ab9360` at `0x0176a4b4/0x0176a4bc` (callback table base `0x01769db8`).

- **New interrupt/reselection path:** `FUN_00ab92a0` checks `player+0x4e68` bit 29 and `player+0x4e78` bit 2 before other exits. If both are set, it reads the sanitized selector from `player+0x4e88` through `FUN_00a45d60`, then calls `FUN_00a5ae10` to reselect among get-up actions 446–449. The bit meanings and trigger semantics are not resolved.
- **New event/completion routing:** both evaluator families prioritize L0/coll-0 LMT event bit 31 plus `player+0x4e78` bit 14, which requests action 1 (`pl_act_walk_to_wait`) before checking completion bit 28. At bit 28, actions 446/448 request action 0 (`pl_act_wait`) via `FUN_00a47790`; actions 447/449 instead request action 4 (`pl_act_walk`) via `FUN_00a478f0`. `FUN_00a47840` is the shared action-1 request helper.
- Event timing, meanings of bit14/bit29, and non-449 LMT motion identities remain unresolved. Viewer status: [PARTIAL] reselection and 0/1/4 completion routes are wired/tested from snapshots; 446 uses B0xc6, 447 has three trace-backed direction-dependent L0/L1 + L2/L3 pairs (see §7.83), 448 remains StateOnly, and 449 retains its prior fixed clip. `PL_4E78`/`PL_4C0` are injected snapshots, not live event sources; rear-right blend and exact native update caller remain unverified.

See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 27 for full predicates, disassembly evidence, and implementation-status audit.

### 7.34 Post-vault and cover-ready continuation routing (Ghidra sweep 28) [STATIC ANALYSIS ONLY]
Actions 179/180 are both `pl_act_getting_over_to_dash`, but their callback slots (`0x0176a084/0x0176a088`, table base `0x01769db8`) resolve to distinct evaluators. Action 179's `FUN_00ab4770` waits for `player+0x4e68` bit 28, then requests walk action 4 through `FUN_00a478f0`; action 180's `FUN_00ab47b0` can first request run-stop action 7 when L0/coll0 event 31 is active and `uPlIntel+0x488` is zero, otherwise bit 28 chooses dash 8 if `uPlIntel+0x48c` is nonzero or walk 4 if zero. This is a native evaluator asymmetry, not a proven clip or input-label mapping; action 180's evaluator was already mapped on other traversal actions in Sweep 21, so its association with action 180 is recorded as collateral.

- **New cover-ready completion fan-out:** actions 131/175/224/264 (`pl_act_cover_wall_end_to_ready`) share `FUN_00ab3290` (callback slots `0x01769fc4/0x0176a074/0x0176a138/0x0176a1d8`). Before completion bit 28 it maintains cover pose via `FUN_00a45da0`/`FUN_00a57ae0`. On completion it prioritizes `player+0x4e68` bit 5 → action 456 (`pl_act_motion_ex`); else `player+0x4e74` bit 5 → flag-`0x10` path in `FUN_00a47c30` → action 308 (`pl_act_weapon_tame_loop`); otherwise action 427 (`pl_act_lying_down_weapon_ready_loop`). The bits' producers/semantics and LMT clips are unknown; these are evaluator destinations only.

Collateral: getting-over-to-cover action 178 (and row 181) uses `FUN_00ab2df0`; on bit 28 it routes the `player+0x4e88` selector (sanitized to 0–7 by `FUN_00a45d60`) through `FUN_00a48730`, selecting cover loop 87 when bit 2 is set, else 129. Full predicates, callback addresses, helper behavior, Ghidra disassembly ranges, and unknowns are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 28; action rows are cross-referenced in [ACTION_TABLE.md](ACTION_TABLE.md). These native callbacks are not wired in the viewer.

### 7.35 Critical dying-loop crawl/turn arbitration (Ghidra sweep 29) [PARTIAL]
The `uPlIntel` request array starts at `+0x484`, so offsets `+0x735/+0x736` are direct requests 689/690. In action **688** (`pl_act_dying_loop`), evaluator `FUN_00ab3fb0` enters its crawl/turn branch only for HP-state 1 with a nonzero bleed-out timer (`player+0x3aac`). Fire request 36 first uses `FUN_00a6e3e0` to request action 392; otherwise request 690 (`FUN_00a49110`) outranks request 689 (`FUN_00a49090`), and with neither the dying loop remains active. Aim request 34 takes a separate route to action 691 via `FUN_00a49660`; noncritical cases use a recovery selector. This maps a priority-ordered animation-action transition, not the clip names of actions 688–691.

Action **689** (`pl_act_creeping_move`, evaluator `FUN_00ab4120`) remains active only while the same HP/timer condition persists, request 689 is held, and Aim/turn request 34/690 are absent; it refreshes pose/context through `FUN_00a45da0` and `FUN_00a57ae0`. Request 690 hands off to action **690** (`pl_act_lying_down_weapon_ready_turn`); Aim, release of request 689, or leaving the critical condition returns to 688. Action 690 uses shared completion evaluator `FUN_00ab4480` (also actions 392/583), which returns to 688 when `player+0x4e68` bit 28 is set. Action 691's `FUN_00ab4210` similarly returns to action 427 on completion. Callback table base is `0x01769db8`; slots 688–691 are `0x0176a878`–`0x0176a884`.

Viewer status: [PARTIAL] the 688–691 player-only priority/exit branches are wired/tested from explicit snapshots; action IDs do not establish authored motion/LMT identities, live event windows, or visible poses. Water and tablet/object branches remain excluded/static. Full predicates/helper mappings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep29; action rows: [ACTION_TABLE.md](ACTION_TABLE.md).

### 7.36 Water-action event/timer transitions (Ghidra sweep 29) [STATIC ANALYSIS ONLY]
Actions 535 and 538 (`pl_act_water_action`) have distinct evaluators `FUN_00ab50c0` (`0x00ab50c0`–`0x00ab5145`) and `FUN_00ab51c0` (`0x00ab51c0`–`0x00ab5245`). Their callback slots are `0x0176a614` and `0x0176a620` in table `0x01769db8`.

- Both test L0/coll0 event31 plus request 538 at `uPlIntel+0x69e` (`+0x484 + 0x21a`). When both are set they request action 538; otherwise a `player+0x4f4c <= 0` float gate with request 535 (`uPlIntel+0x69b`) clear sends 535→537 (`0x219`) and 538→539 (`0x21b`).
- Actions 537/539 share `FUN_00ab5450` (slots `0x0176a61c/0x0176a624`): completion bit 28 at `player+0x4e68` returns to 535 when req[535] is asserted, else to 533. The same float offset `+0x4f4c` is documented as a fire lockout elsewhere; its meaning in this water evaluator is unresolved.

This maps event/request/timer-gate transitions only. Specific water clips, event frame numbers, and visible motion are unknown; no viewer binding is implied. Full Ghidra evidence and helper semantics: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 29; row metadata: [ACTION_TABLE.md](ACTION_TABLE.md).

Collateral adjacent to action688: req[59] at `uPlIntel+0x4bf` calls `FUN_00a5a350(0x10)`. Its noncritical branch requires either a signed-short comparison at player offsets `+0xf10/+0xf12` or a float comparison at `+0x3b00/+0x3b04`; then `player+0x4e68` bit5 selects tablet-take-out action475 or 440. A preceding linked-object condition at `player+0x46c8` may divert to `FUN_00a485d0`. These predicates' semantics remain unresolved; full evidence is in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 29.

### 7.37 Climb-action completion and scenario-gated handoffs (Ghidra sweep 30) [STATIC ANALYSIS ONLY]
The climb action family 556–568 is not a single completion path. Actions 558/559 call `FUN_00ac0000` (callback slots `0x0176a670/0x0176a674`): scenario helper `FUN_00ab9d80` may first request climb action 562; otherwise completion bit 28 routes 558→557 and 559→556. Actions 561/567 and cooperative-catch action 568 share `FUN_00ab56a0` (slots `0x0176a67c/0x0176a694/0x0176a698`), where completion bit 28 plus `player+0x4e68` bit14 chooses action 556 when set and 557 when clear. Collateral action evaluator `FUN_00ab5700` (rows 562/565/566) updates `player+0x4e74` bit12 from the sign of float `player+0x4f4c` and has additional conditional transitions to 560 or 557. The semantic names for these state/float gates and the authored clips/events are unverified. Addresses, predicates, and unresolved scenario checks: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 30; action names and callback table rows: [ACTION_TABLE.md](ACTION_TABLE.md). No viewer binding or clip mapping is claimed.

### 7.38 Water event-window routing and lightning-rod completion (Ghidra sweep 31) [STATIC ANALYSIS ONLY]
Actions 522/525/530/531 (`pl_act_water_action`) share evaluator `FUN_00ab4eb0` (`0x00ab4eb0`–`0x00ab4f7b`; callback slots `0x0176a5e0/0x0176a5ec/0x0176a600/0x0176a604`). It tests L0/coll0 event31 via `is_action_bit_set(param_2,0x1f,0,0)`. With event31 set, byte gates `uPlIntel+0x68c`, `+0x692`, and `+0x693` are checked in that order, requesting action 520 (`0x208`), 526 (`0x20e`), or 527 (`0x20f`) respectively through `FUN_00a45d60`/`FUN_00a47660`. If no event/flag branch requests a transition, `player+0x4e68` bit28 requests action 518 (`0x206`); otherwise the current action remains. The byte semantics, event timing, and water-action clip identities are unknown.

Action 551 (`pl_act_lightning_rod_action`) uses `FUN_00ab55d0` at callback slot `0x0176a654`; completion bit28 at `player+0x4e68` requests action 552 (`0x228`) via `FUN_00a45d60`/`FUN_00a47700`, with no input/event31 gate in this evaluator. Its successor's table entry points to `0x00ab54f0`, but Ghidra has no function there, so no continuation is inferred. Both discoveries are [STATIC ANALYSIS ONLY]: no searched viewer binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`, and no LMT/pose mapping is claimed. Full branches and callback evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 31; action rows: [ACTION_TABLE.md](ACTION_TABLE.md).

### 7.39 Damage-sticking and extended weapon-ready request routing (Ghidra sweep 32) [PARTIAL]
Actions 652 (`pl_act_damage_sticking_begin`) and 653 (`pl_act_damage_sticking_loop`) use `FUN_00ab94a0` / `FUN_00ab95d0` at callback slots `0x0176a7e8/0x0176a7ec`; action 656 (`pl_act_ext_weapon_ready_loop`) uses `FUN_00ab96c0` at `0x0176a7f8` (table base `0x01769db8`).

- **[PARTIAL] Discovery 1:** On action 652, L0/coll0 event31 gates follow-up checks. `FUN_00e05e30()` supplies mode flags; flag `0x1` plus `uPlIntel+0x4a5` enters the primary branch. `FUN_00a443e0()==1` holds the action; otherwise flag `0x200` selects action 656 (after `FUN_00a44910` / `FUN_00ab6db0`) and its clear case selects action 655. If the primary branch does not apply, flag `0x20` plus `uPlIntel+0x601` requests action 662. Motion-finished bit28 falls back to action 653. The 653 loop repeats the mode/input fork after `FUN_00ab6590` allows evaluation, but its callback does not test event31 and has no generic completion exit.
- **[PARTIAL] Discovery 2:** Action 656 is not an unconditional fire loop: after the same state guard, mode flag `0x2` + req[36] first attempts action 658 when `FUN_00a52240()>0`; otherwise helper/critical-state checks can request reload 659 or call `FUN_00ab6ce0`. The remaining ordered checks are flag `0x10` + req[37] → 659, flag `0x4` + req[38] → weapon-change helper `FUN_00a59c10` (may request action 660), then flag `0x8` + req[41] → mode-selection helper `FUN_00a74270` (may request action 661). Clear Aim req[34] requests 653; held Aim calls `FUN_00a45da0`/`FUN_00a57ae0` to retain pose/aim.
- **[STATIC ANALYSIS ONLY] Collateral state guard:** `FUN_00ab6590` routes to action 654 for mode indices 2–5 or 13–15 when `player+0x3aa8<=0`, or index 17 when `player+0x4e8c==0` / `FUN_005e4350()` is true. `FUN_00a45d90()` extracts the index `(player+0x2a08 >> 4) & 0x3f`; `FUN_00e05e30()` reads flags from `DAT_0178f228 + index*0x34`. The mode IDs, flags, `+0x4a5/+0x601` byte meanings, and helper predicates remain unresolved.

The viewer wires snapshot-based subsets of both discoveries in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`, with `PL_EVAL_*` values standing in for mode flags and opaque helper outputs. Live request producers, the full state-guard logic, and the `FUN_00ab6ce0` fallback remain unmodeled; the integrated evaluator scope is [PARTIAL]. Action rows do not establish LMT clip identity, authored frame timing, or visible pose. Full Ghidra addresses, branch predicates, and limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 32; action names/metadata: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay-facing note: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); tracking protocol/pass log: [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

### 7.40 Damage-contact movement and weapon-ready exits (Ghidra sweep 33) [PARTIAL]

- **[PARTIAL] Discovery 1:** Damage-contact actions 663–665 use `FUN_00ab48d0` (slots `0x0176a814/0x0176a818/0x0176a81c`). At completion bit28, with `player+0x4e68` bits 12/13 clear, req[0] plus `FUN_00a45a40()==1` requests walk-to-wait action 1; otherwise it requests walk action 4. If either context bit is set, the callback instead samples `FUN_00a451b0(3)` and delegates to `FUN_00a489e0` for context-specific routing. The selector-bit semantics remain unknown.
- **[STATIC ANALYSIS ONLY] Discovery 2:** Damage-contact weapon-ready action 667 uses `FUN_00ab4850` (slot `0x0176a824`); on completion `FUN_00a47a50` routes stage value `0x226` to weapon-ready action 495, value `0x227` to action 34 when signed `player+0x4e84 < 0` or bike weapon-ready action 503 otherwise, and other values to action 34. The stage/field semantics are unresolved.
- **[IMPLEMENTED] Collateral:** Damage-contact dash action 666 uses `FUN_00ab1110` (slot `0x0176a820`) and on completion requests dash action 8 through `FUN_00a47980`; the viewer route is wired/tested, with StateOnly timing still partial.

The clear-context completion mapping for663–665 and fixed action666→8 are [IMPLEMENTED] and tested with explicit predicate/state snapshots; context-dependent663–665 and stage-dependent667 remain excluded, and StateOnly visuals/timing keep the overall feature [PARTIAL]. No LMT motion, authored event frame, or visible pose is claimed. Full branch evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep33; rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay note: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); status tracking: [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

### 7.41 Evasive-down recovery and reaction-ex continuations (Ghidra sweep 34) [PARTIAL]
Action 669 (`pl_act_go_any_down`) uses `FUN_00ab3b70` at callback slot `0x0176a82c`; on motion-finished bit28 it passes a sanitized selector to `FUN_00a49020`. The helper's `FUN_00590b00` lookup selects object slot `+0x24+selector*4` (0–7), whose vtable `+0xb8` receives motion-ex action 456 (`0x1c8`): the selector selects the dispatch recipient, not the action ID. Reaction-ex actions 675/676 share `FUN_00ab7810` at `0x0176a844/0x0176a848`. Their common request resolver `FUN_00ab5a30` can preempt the completion path; otherwise, completion bit28 plus clear context bits12/13 selects walk-to-wait/walk (1/4), while either bit set delegates to a context-mask resolver selecting cover-wall weapon-ready actions. This records action transitions only: the clear-context completion mapping for675/676 (req0 plus explicit wait predicate→1, otherwise4) is [IMPLEMENTED] and tested with explicit snapshots; common request arbitration and cover/context routes remain [PARTIAL]/excluded, as do StateOnly visuals/timing. Action669's object-VTable dispatch remains excluded/static. Context-bit meaning, motion/clip identity, and authored timing are unresolved. Detailed predicates and context destinations: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 34; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); status protocol: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 34.

### 7.42 Stumble recovery and motion-ex completion routes (Ghidra sweep 35) [PARTIAL]
Stumble actions 670/671 share completion callback `FUN_00ab4770` (slots `0x0176a830/0x0176a834`) and dispatch action 4 (`pl_act_walk`); action 672 uses `FUN_00ab1110` (`0x0176a838`) and dispatches action 8 (`pl_act_dash`). Late motion-ex action 697 completes through `FUN_00a47a50`: stage-table `0x226` selects 495, `0x227` plus signed `player+0x4e84 >= 0` selects 503 (otherwise 34), and other table values select 34. Action 699 completes to 698; action 700 to wait action 0; collateral actions 701/702 to walk-to-wait action 1. The tested viewer mapping for stumble670/671→walk4 and672→dash8, plus 701/702→action1, is [IMPLEMENTED] at the evaluator level; StateOnly timing/visuals remain [PARTIAL]. Stage/context motion-ex routes are not included. Tflag/field semantics and clip identity remain unresolved. Full callback evidence/caveats: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep35; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); status and verification: [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

### 7.43 Tablet-ready arbitration and tablet-action completion validation (Ghidra sweep 36) [STATIC ANALYSIS ONLY]
Action 57 (`pl_act_tablet_ready_loop`, callback `FUN_00ab23c0`, slot `0x01769e9c`) handles requests in strict priority: req[38] → `FUN_00a59c10`; req[41] → `FUN_00a74270`; absent req[57], `FUN_00a48470` returns to a state-selected action; present req[57] allows req[37] → `FUN_00a59870`. Lower-priority request 85 (`+0x4d9`) and then 127 (`+0x503`) are considered only when `player+0x4e68 & 0x3010` is zero; they pass selector 4/8 to `FUN_00a684e0`, which can request cover-wall actions 85/86 or 127/128. Descriptor/state meanings and the helper's spatial threshold are unknown.

Actions 60/61 (`pl_act_tablet_eat/make`) share completion callback `FUN_00ab8bf0` at slots `0x01769ea8/0x01769eac`. Before completion bit 28, bit 2 triggers pose/aim maintenance. At completion, bit 5 selects motion-ex action 456. Otherwise the callback resolves an object through `FUN_00a43650(0)` and requires its returned record's `+0x18` word masked by `0xffff00` to equal `0x12000`; missing/mismatching data falls back to `FUN_00a48470`. Matching data routes by state: bits 12/13 use `FUN_00a451b0(3)` → `FUN_00a48730`, bit 4 uses `FUN_00ab6650`, else req[0] plus `FUN_00a45a40()` chooses action 1 versus action 4. The record field and state bits are unidentified. Full predicates and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 36; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); status/limits: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 36. No clip identity, event timing, visible pose, or viewer implementation is established.

### 7.44 Tablet ready-end arbitration and take-out continuations (Ghidra sweep 37) [STATIC ANALYSIS ONLY]
Ready-end actions 58/123/166/216/255/442/477 share callback `FUN_00abdfe0`. Before completion bit 28, req[33] under clear state bits 12/13/4 can enter `FUN_00a59740`; under the same clear state bits 12/13/4 gate, req[36] with bit 2 set is offered to `FUN_00ab9fd0`. Requests 38 and 41 then dispatch, in order, via `FUN_00a59c10` and `FUN_00a74270`, using a selector derived from bits 12/13/4. At completion, bits 12/13 delegate to `FUN_00a48730`; otherwise bit4/bit5 and req[0] choose the callback route to `FUN_00ab6650`, action 456, action 1, or action 4.

Take-out actions 56/59 share `FUN_00ab26a0`; bit 28 invokes `FUN_00a485d0` with the `FUN_00a45d60` selector. The helper examines the selected object's state word and dispatches actions 479/444 (bit4, with bit5 distinguishing), 218/125 (bit12, with bit19 distinguishing), 257/168 (bit13, with bit19 distinguishing), or 60 (fallback). These are native evaluator/action edges only: selector/state semantics, animation identity, event timing, and visible pose remain unresolved. Callback evidence and detailed predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 37; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); tracking record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 37. No corresponding viewer implementation was found; both discoveries remain [STATIC ANALYSIS ONLY].

### 7.45 Motion-ex action 84 evade arbitration (Ghidra sweep 38) [STATIC ANALYSIS ONLY]
Action 84 uses `FUN_00ab2700` at callback slot `0x01769f08`. When `FUN_00a443e0()` returns zero, req[411] (`uPlIntel+0x61f`) preempts all later evade requests; selector flag `0x80` through `FUN_00a5ae90` dispatches slide action 413 via the sanitized `player+0x4e88` recipient. If req[411] is absent, req[420], req[421], and req[422] are checked in that order and routed via `FUN_00a48d80` flags `0x2/0x4/0x8` to their corresponding dive actions; context values `0x119/0x11a` redirect request 420 to 270/268. Otherwise completion bit 28 dispatches walk-to-wait action 1. The external-object gate, request/state meanings, visual clips, and event timing are unknown. Both discoveries are [STATIC ANALYSIS ONLY], with no viewer binding; full conditions and Ghidra evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 38; action metadata: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 38.

### 7.46 Cover-peeping-loop arbitration and special fire routing (Ghidra sweep 39) [STATIC ANALYSIS ONLY]
Actions 96/97, 139/140, 189/190, and 228/229 share evaluator `FUN_00abef00`. Before ordinary request handling, `FUN_00ab9f00` may route through the sanitized cover selector and `FUN_00a48790`; if that gate does not handle the action, clearing Aim req[34] takes the same context/entry-state exit. With Aim held, a separate Fire req[36] branch requires actor action-state code `0x2000` and an enabled selected inventory record whose byte `+8` equals 1; `FUN_00a483c0` then selects among grenade-remote-control actions 474/439, 213/120, 252/163, or 55 from bits 4/5, 12/13, and 19 of `player+0x4e68`. This is evaluator routing only: DTI/object and bit meanings, request producers, motion identity, visible result, and event timing are unresolved. Both findings remain [STATIC ANALYSIS ONLY]; no matching viewer binding was found. Full predicates, callback slots, and Ghidra evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 39; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay note: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 39.

### 7.47 Damage-lying and cooperative-action continuations (Ghidra sweep 40) [STATIC ANALYSIS ONLY]
Damage-lying action 589 uses `FUN_00ab44c0`: Aim release routes to action 691; with `FUN_00a4a9e0(1)==1`, req[701] precedes req[1] and can dispatch actions 701/702 or 591/592 based on the selected object's bit 5. On bit-28 completion, the same predicate selects 591/592; otherwise current-state bit 5 chooses action 456 versus 427. Cooperative treatment/help actions 572–576 instead share `FUN_00ab4890`, which waits only for bit 28 and then resolves the sanitized selector to dispatch action 44 (`pl_act_weapon_change`). These action transitions reveal neither animation identity nor the meaning of the request/state fields; both findings are [STATIC ANALYSIS ONLY], and searches found no viewer binding. Detailed predicates, xrefs, and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 40; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 40.

### 7.48 Damage-fall and shared damage-sticking completion routing (Ghidra sweep 41) [STATIC ANALYSIS ONLY]
Damage-fall action 630 (`FUN_00ab9410`) waits for bit-28 completion, then dispatches action 601, 596, or 588 according to whether zero-extended `player+0xf10` is 0, 1, or ≥2. Separately, damage-griping action 649, extended-weapon-ready-end action 657, and motion-ex action 662 share completion evaluator `FUN_00ab3c60`, which selector-dispatches fixed action 653 (`pl_act_damage_sticking_loop`). These are action routes, not confirmed animation identities; the field/selector semantics, authored event timing, and visible motions remain unknown. No viewer binding was found; both discoveries remain [STATIC ANALYSIS ONLY]. Exact callback slots, helper flow, and destination rows: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 41 and [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 41.

### 7.49 Bike action and hand-type-change evaluator routes (Ghidra sweep 42) [STATIC ANALYSIS ONLY]
Bike action 500 uses `FUN_00ab9c40`; its linked-object class/flag gate can suppress transition, otherwise callback-context byte `+0x678 == 0` routes to bike-wait action 499. Bike hand-type-change actions 501/504 share `FUN_00ab4c20`: callback-context bytes `+0x4ae` and `+0x4a5` take priority over motion completion; if neither branch handles the update, bit 28 routes to 499, while incomplete motion refreshes pose and can request action 500 from byte `+0x678`. The first branch carries immediate `0x1f5` into the selector-routed action helper; the second calls `FUN_00a59740`. These action transitions do not identify clips, request semantics, or the linked object's meaning. Both discoveries remain [STATIC ANALYSIS ONLY]; no viewer implementation or authored timing is claimed. Exact predicates, callback slots, and Ghidra evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 42; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 42.

### 7.50 Shared weapon-fire gate and stage-dependent ready exits (Ghidra sweep 43) [STATIC ANALYSIS ONLY]
Weapon-fire actions 497 (`pl_act_weapon_fire`) and 505 (`pl_act_bike_weapon_fire`) share `FUN_00ab9cc0`. Fire req[36] enters the stage/action resolver only when `FUN_00ab6710` passes its helper-result, action-bit/type, callback-byte, and float-field checks; a rejected held Fire request preserves pose and bypasses Aim/completion exits. With Fire absent, clear Aim req[34] selects ready-end actions 496 (stage `0x226`) or 504 (`0x227`, unless signed `player+0x4e84 < 0`, then 35); held Aim waits for bit-28 completion and selects ready-loop actions 495/503 under the analogous stage/field split, otherwise 34. The Fire resolver also maps stage `0x226` to 497 and `0x227` to 505 or 36. These are native action edges, not proof of clips or firing effects; stage, field, and gate meanings remain unresolved. Both findings are [STATIC ANALYSIS ONLY]. Detailed predicates/xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 43; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 43.

### 7.51 Reaction-M and death-action completion routing (Ghidra sweep 44) [PARTIAL]
[PARTIAL] Reaction-M action 673 shares `FUN_00ab48d0` with damage-contact actions 663–665. On bit-28 completion, clear context bits 12/13 use req[0] plus `FUN_00a45a40()==1` to select action 1, otherwise action 4; either context bit set delegates to `FUN_00a489e0` with the sampled/sanitized selector. The viewer implements/tests the clear-context branch; the context-selector branch remains unimplemented. Separately, die actions 692/693, die-stage action 694, and die-zombie-gus actions 695/696 share completion callback `FUN_00ab4730`; bit 28 routes the sanitized-selector recipient to fixed action 1 (`pl_act_walk_to_wait`) through `FUN_00a47840`. These callback findings do not identify clips or visible poses, and the reasons for the action-class routes and context semantics remain unknown. The mixed findings are [PARTIAL]. Exact predicates, callback slots, and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 44; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 44.

### 7.52 Upper-reaction and helper/event completion routes (Ghidra sweep 46) [PARTIAL]
[IMPLEMENTED] Upper-reaction actions 680–685 share `FUN_00ab2810` (slots `0x0176a858`–`0x0176a86c`); bit-28 completion routes through `FUN_00a48730` to action 87 when state bit 2 is set, otherwise 129. The viewer transition is wired/tested in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`; StateOnly clips remain partial. Helper-position/event-action rows 650/651 share `FUN_00ab4730` (slots `0x0176a7e0/0x0176a7e4`) and have only a bit-28 exit to action 1; their selector-resolved dispatch target remains unresolved and unimplemented. Animation identity and helper semantics are unknown. Full static evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 46; row metadata: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); sweep record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 46.

### 7.53 Damage-motion event and completion arbitration (Ghidra sweep 47) [PARTIAL]
Damage-motion actions 686/687 share `FUN_00ab3030` (slots `0x0176a870/0x0176a874`). L0/coll0 event 31 enables a request-priority branch: request `uPlIntel+0x631` routes to 429 regardless of state bit 5; state bit 5 then selects request bytes `+0x651/+0x654/+0x655` → actions 461/464/465, or (bit clear) `+0x633/+0x634` → 431/432. At bit-28 completion, bit 5 selects action 456; otherwise clear `uPlIntel+0x4a6` plus `FUN_00a4a9e0(1)==0` selects 587, with action 427 as fallback. [IMPLEMENTED] The viewer's `damage_reaction_transition` is wired/tested from explicit event/request/state snapshots, including the independent 429 priority and all event/completion destinations. It does not model live event/request production or the exact mode-1 `FUN_00a4a9e0` AL predicate documented in Sweep26, so the complete runtime path remains [PARTIAL]. Underlying byte/state meanings, event timing, and clips remain unknown. Full branch predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 47; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 47.

### 7.54 Dash/stumble and weapon-ready completion routes (Ghidra sweep 48) [PARTIAL]
[IMPLEMENTED] Actions 666 (`pl_act_dmg_contact_dash`) and 672 (`pl_act_reaction_stumble`) share completion-only callback `FUN_00ab1110` and dispatch fixed action 8 at bit 28. Both viewer routes are wired/tested; the viewer expresses action 8 as a release to Sprint. Action 667 (`pl_act_dmg_contact_weapon_ready`) shares `FUN_00ab4850` with row697; its completion helper routes stage `0x226` to 495, stage `0x227` to 503 when signed `player+0x4e84 >= 0` or 34 otherwise, and all other stages to 34. Stage-aware action 667 remains unimplemented/excluded as map-dependent. These are action destinations only; motion identity and stage/field meanings remain unresolved. Full static predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 48; rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 48.

### 7.55 Water-action and gun-emplacement completion routes (Ghidra sweep 49) [STATIC ANALYSIS ONLY]
Water actions 526/527 share `FUN_00ab4e70` (slots `0x0176a5f0/0x0176a5f4`); bit-28 completion dispatches fixed wait action 0 through the recipient selected by sanitized `player+0x4e88`. Gun-emplacement reaction rows 488–490 and cover row 492 share `FUN_00ab49d0` (slots `0x0176a558/0x0176a55c/0x0176a560/0x0176a568`); completion dispatches fixed ready-loop action 486 through the same selector-resolved recipient. No request branch, clip identity, event timing, or state-field meaning is established. Both discoveries remain [STATIC ANALYSIS ONLY], with no viewer binding. Full predicates and xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 49; callback/action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 49.

### 7.56 Jake hand-state evaluators (Ghidra sweep 50) [STATIC ANALYSIS ONLY]
Cover-wall hand-ready loop rows 320/322/324/326/328/330 share `FUN_00ab1d10`: Aim/Fire request priority, context-dependent request pairs, and selector masks route to cover/dash helpers; sibling dash rows 321/323/325/327/329/331 use a bit-28 completion handler that selects action 332 or 337 from `player+0x4e8c`. Ready-attack rows 337/338 and quick-attack rows 339–346 share a separate event17/req[51] fork; otherwise their `player+0xf58` code gates request-driven routes to actions 413 or 353–355, with bit-28 fallback to action 1. These evaluator paths are [STATIC ANALYSIS ONLY]; no hand attachment, clip, visual behavior, or viewer implementation is inferred. Full conditions/xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 50; row metadata: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 50.

### 7.57 Water-action and Jake hand-ready dash evaluator routes (Ghidra sweep 51) [STATIC ANALYSIS ONLY]
Water-action row 546 (`FUN_00ab54b0`) dispatches action 519 on bit-28 completion. Jake hand-ready dash rows 332–336 share `FUN_00ab8860`: bit-28 completion or a query-result/angle-tolerance early-out uses `FUN_00a5a270` to choose action 338 or 337 from linked-object checks and a vertical-delta threshold. Remaining ordered request gates route to actions 7, 413, 353–355, or (under bit 29) 335/336. These are evaluator/action edges only; query, request, linked-object, and threshold meanings, animation identity, and visual behavior remain unknown. Both findings are [STATIC ANALYSIS ONLY], with no viewer coverage. Full conditions and xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 51; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 51.

### 7.58 Gun-emplacement ready/fire request arbitration (Ghidra sweep 52) [STATIC ANALYSIS ONLY]
Action 486's callback `FUN_00ab99f0` (slot `0x0176a550`) first uses a player-object DTI-parent match and opaque object byte `+0x32a4` to gate an early route; absent that bypass, `(player+0x4e74 bit 2) && !(player+0x4e78 bit 8)` dispatches action 485. Later, the object predicate `+0x3139 != 0 && (+0x313c & 1) != 0` arbitrates request index 487 (`uPlIntel+0x66b`) to action 487; a matched DTI object plus `uPlIntel+0x4d8` routes to 491, and one additional request/object combination invokes object vtable `+0x1b8`. Action 487's callback `FUN_00ab9b40` (slot `0x0176a554`) repeats the early gate; with request index 487 set and the object predicate false it only maintains pose, while other paths return to action 486. It does not test completion bit 28. These two evaluator discoveries are [STATIC ANALYSIS ONLY]; callback xrefs and helper dispatches were verified, but opaque field/request meanings, clips, timing, and viewer implementation are not established. Full predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 52; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) Sweep 52; pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 52.

### 7.59 Damage-spin and damage-common completion routes (Ghidra sweep 53) [STATIC ANALYSIS ONLY]
Actions 628/629 (`pl_act_buttobi_damage_spin`) share completion evaluator `FUN_00ab3c20` at callback slots `0x0176a788/0x0176a78c`; bit 28 at `player+0x4e68` routes to action 588 (`pl_act_damage_lying_loop`). Action 600 (`pl_act_damage_common`) uses `FUN_00ab3250` at slot `0x0176a718`; on bit-28 completion, `FUN_00a493a0` tests the selector-resolved recipient's `+0x4e68` bit 5 and dispatches action 597 or 596 (`pl_act_bound_damage_common`) accordingly. These completion routes are [STATIC ANALYSIS ONLY]; the bit's meaning, animation identity/timing, and viewer behavior are unknown. Full predicates and xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 53; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 53.

### 7.60 Climb base-state callback gates and status synchronization (Ghidra sweep 54) [STATIC ANALYSIS ONLY]
Actions 556/557 share callback-table target `0x00abffe0` (slots `0x0176a668/0x0176a66c`), which calls `FUN_00ab57f0` at `0x00abfff5`. The helper sets/clears `player+0x4e74` bit 12 according to whether `player+0x4f4c > 0.0`; it then checks the current action and callback-context byte gates: `player+0xf58 == 0x22c` plus `uPlIntel+0x6b2` requests action 558, while a non-`0x22c` current action plus `uPlIntel+0x6b3` requests action 559. Neither transition waits for bit-28 completion, and the `+0x6b3` check is skipped for current action 556. The caller body is not recognized as a Ghidra function; the float, status bit, bytes, clip identities, event timing, and climbing semantics remain unresolved. Both findings are [STATIC ANALYSIS ONLY], with no viewer binding or coverage claim. Full predicates/xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 54; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 54.

### 7.61 Cover-wall hand-type-change completion and context routes (Ghidra sweep 55) [STATIC ANALYSIS ONLY]
Cover-wall hand-type-change actions 90/91, 132/133, 187/188, and 225/226 share `FUN_00abe970` at callback slots `0x01769f20/0x01769f24`, `0x01769fc8/0x01769fcc`, `0x0176a0a4/0x0176a0a8`, and `0x0176a13c/0x0176a140`. `FUN_00ab9f00` can handle/exit before the callback's bit-28 completion gate. On completion, callback byte `+0x4a6` selects between two dispatch families: clear routes through `FUN_00a48790`, which compares selected-recipient fields `+0x3b70/+0x3b74` and samples context bits `0x4/0x40`; set routes through byte pairs `+0x4e0/+0x50a` or `+0x4e1/+0x50b` (selected by `player+0x3b70 == 1`) into cover-wall-walk actions 92/93/134/135, otherwise through `FUN_00a48730` into cover-wall-loop actions 87/129/184/222. Field/byte meanings, clip identity, timing, and visible result are unknown. Both findings remain [STATIC ANALYSIS ONLY], without a viewer-binding or coverage claim. Full predicates and helper mappings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 55; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 55.

### 7.62 Cover-wall weapon-ready-end stack resume routes (Ghidra sweep 56) [STATIC ANALYSIS ONLY]
Cover-wall weapon-ready-end rows 102/103, 145/146, 195/196, and 234/235 use `FUN_00ab8e10`; rows 173/262 use `FUN_00ab8e60`. Both invoke `FUN_00ab6820` before ordinary completion handling. With completion bit 28 set, a stack depth 1–16 and a non-sentinel top code (`0x2cd`) cause a pop and handler dispatch; the popped slot is reset to `0x2cd`. Code groups select `FUN_00a59870`, `FUN_00a59c10`, `FUN_00a5a350`, or `FUN_00a74270`, with unmatched values dispatching action 0. If no pop is handled, completion resolves differently by callback family: `FUN_00ab8e10` samples `FUN_00a451b0(3)` and calls `FUN_00a48940`, while `FUN_00ab8e60` samples `FUN_00a451b0(1)` and calls `FUN_00a48730`. Raw stack-code/state meanings, clip identity, timing, and viewer/runtime behavior are unknown. Both findings are [STATIC ANALYSIS ONLY], without a viewer-binding or coverage claim. Full predicates and code groups: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 56; callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 56.

### 7.63 Pending-action stack push, chaining, and consumed no-op paths (Ghidra sweep 57) [STATIC ANALYSIS ONLY]
`FUN_00a42ee0` only appends at depths 0–15 and silently declines invalid/full counts. Some stack-resume delegates (`FUN_00a59870`, `FUN_00a59c10`, `FUN_00a5a350`) can enqueue another code before requesting an intermediate variant, so a pop can initiate a chained continuation. Conversely, `FUN_00ab6820` returns handled after dispatch without checking whether the delegate scheduled a transition; its callers skip their normal completion fallback, including when a delegate early-returns. These are static control-flow findings, not evidence of a visible dropped transition or runtime frequency. Full paths and limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 57; affected callback rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 57.

### 7.64 Piers-canon completion and weapon-ready loop arbitration (Ghidra sweep 58) [STATIC ANALYSIS ONLY]
Actions 312/316 share `FUN_00ab1290`: a nonzero `FUN_00a43650(0)` result holds the action until bit 28, then bit 4 selects action 427 versus action 1; a zero lookup result routes to action 1 even before completion. Separately, action 318 (`FUN_00ab1b20`) immediately exits to motion-ex 319 when Aim req[34] clears. With Aim held and Fire req[36] clear, it accepts a selector-resolved record only when `(word & 0xffff00) == 0x10000`, then chooses 332/333/334 from bytes `+0x5d1/+0x5d2` (with `FUN_00a48340` redirecting to 337 when recipient `+0x4e8c` is zero). With Fire held, req[411] precedes req[420]/[421]/[422], routing to 413 then 353/354/355; absent these requests, pose/aim maintenance runs. Exact predicates and unresolved field meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 58; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 58. No clip identity, authored timing, semantic field labels, or viewer binding is established; both discoveries remain [STATIC ANALYSIS ONLY].

### 7.65 Cross-sweep evaluator linkages (xref investigation, sweep 59) [STATIC ANALYSIS ONLY]
This is a cross-reference synthesis of previously documented control flow, not a new native behavior claim. Ghidra xrefs show `FUN_00a5ae90` is shared by the action-84, Jake ready/quick-attack and dash, and action-318 evaluator families (Sweeps 38, 50, 51, 58); their req[411] paths use flag `0x80` for action 413, unlike the documented slide-turn use of flag `0x20000` for action 415 (Sweep 20). `FUN_00a48d80` also links these evaluator families: flags `0x2/0x4/0x8` resolve req[420/421/422] to 420/421/422 (with contextual 270/268 alternatives for req[420]), while `0x10/0x20/0x40` resolve those same request slots to 353/354/355. Thus request numbers do not define a single global successor; evaluator context and helper flags determine the route.

A second convergence is action 427 (`pl_act_lying_down_weapon_ready_loop`): xrefs to `FUN_00a49050` link Piers-canon 312/316, low-posture equipment/fire 435–438, damage-lying 588/590, and shared damage callbacks (Sweeps 26, 36, 40, 47, 58). Their completion/state gates differ; shared destination does not establish common gameplay semantics. Finally, `FUN_00ab6820`'s stack-token routes and evaluator callers converge on existing handlers `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; related callsites include tablet-ready `FUN_00ab23c0`, cover-peeping `FUN_00abef00`, and weapon-ready-loop `FUN_00abf570` (Sweeps 25, 36, 39, 56, 57). This is function-level reuse only, not evidence that stack tokens equal request bytes or yield identical visible results. Detailed links and xref evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 59; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 59. All conclusions remain [STATIC ANALYSIS ONLY]; no viewer binding or coverage change is claimed.

### 7.66 Weapon-tame-loop arbitration and completion fan-out (Ghidra sweep 60) [STATIC ANALYSIS ONLY]
Actions 279/285/289/295/301/305 share `FUN_00ab8540`. When Aim req[34] clears, it immediately dispatches through `FUN_00a48790`: the sanitized selector identifies a recipient, whose `+0x3b70/+0x3b74` comparison and player `+0x4e68` bits 12/19 select cover-wall-end variants 88/130/138/185/223/227 or action 1 (`pl_act_walk_to_wait`). This is an early exit independent of motion completion.

On the Aim-held path, directional request handling runs first. When local gates permit the completion branch, motion-finished bit 28 plus the `+0x4e78` bit11 / `+0x4e74` bit5 exception controls whether pose maintenance continues. Completion then selects cover-wall weapon-ready-begin actions 277/283/299 or fire variants 287/288/303/304 from `+0x4e68` bits 12/16/19; a timer comparison against `DAT_017d0468+0xd8` selects the member of each fire pair. Exact predicates and unresolved meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 60; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 60. These are evaluator destinations only: no clip, timing, runtime, or viewer binding is claimed.

### 7.67 Grenade-remocon action 53 evaluator (Ghidra sweep 61) [STATIC ANALYSIS ONLY]
Action 53 (`pl_act_grenade_remocon_action`, callback `FUN_00ab2240`, slot `0x01769e8c`) first prioritizes action-local byte `+0x61f` through `FUN_00a5ae90` selector `0x80` (action 413), then req[38] through `FUN_00a59c10`, before clear Aim req[34] exits to action 54. With Aim held, action-specific gates `+0x4d9` and `+0x503` call shared spatial helper `FUN_00a684e0` with selectors 4 and 8, respectively; the second is preceded by a write to record 0x16. The helper updates the selected recipient's position/orientation and selects cover actions 85/86 or 127/128 from selector bit 4 and a context comparison. Later `+0x4d8` requests action 84, then Fire req[36] reaches the previously documented grenade-remocon state-bit dispatcher `FUN_00a483c0` (Sweep 39). The new evidence is the action-53 branch ordering/gates and helper callsite, not new semantics for the shared dispatcher. Full predicates and limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 61; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 61. No clip identity, input producer, authored timing, or viewer binding is claimed.

### 7.68 Attack-ex / go-lying-down evaluator routes (Ghidra sweep 62) [STATIC ANALYSIS ONLY]
Rows 347–350 share `FUN_00ab21e0`: after recipient bit28, Aim req[34] selects the existing context route `FUN_00a47a50`, while Aim clear selects action 1 via `FUN_00a47840`. Rows 353–355 share `FUN_00ab2e30`: a gated event/Fire-clear/current-action-420–422 path uses the same context route; otherwise bit28 selects action318 (`pl_act_weapon_ready_loop`), with a linked-state refresh/helper path when bit28 is clear. This adds two callback-specific transition paths, not clip identities or animation semantics. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 62 for predicates and evidence; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 62. No viewer binding or coverage change is claimed.

### 7.69 Gadget callback state arbitration (Ghidra sweep 63) [STATIC ANALYSIS ONLY]
Actions 27 (`pl_act_look_gadget`) and 468 (`pl_act_gadget`) share `FUN_00ab7780` despite their different flags. With `player+0x4e68` bit 4 clear, the callback first gives `FUN_00ab5a30` a chance to handle a request and returns if it reports handled. Otherwise, `player+0x4e78` bit 10 selects the `FUN_00a45da0`/`FUN_00a57ae0` helper path; if clear, bit 4 set dispatches fixed action 456 (`pl_act_motion_ex`), while bit 4 clear reaches `FUN_00a47700` after selector sanitization. The destination of that latter call and meanings of the state fields are unresolved. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 63 for full branch order/evidence; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md). No clip identity, timing, or viewer binding is claimed.

### 7.70 Weapon-change callback arbitration (Ghidra original sweep 64) [STATIC ANALYSIS ONLY]
Callbacks `FUN_00ab2850` and `FUN_00ab2b40` serve 40 and 10 weapon-related player-action rows, respectively. The former waits for motion-finished bit 28 before calling the existing context resolver; the latter gives three context-mask/request-byte gates priority over its bit-28 completion route. This adds evaluator routing predicates, not action/clip semantics. Full row groups, offsets, and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 64; action rows: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); run record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 64. No viewer parity or coverage change is claimed.

### 7.71 Cover-wall ready-loop and lying-down turn callbacks (Ghidra original sweep 65) [STATIC ANALYSIS ONLY]
`FUN_00abf370` serves cover-wall weapon-ready-loop rows 100/101, 143/144, 193/194, and 232/233. After req[34] and `FUN_00ab6360`, its context-mask gates precede weapon-change, mode, reload, hand-type, then Fire requests; this differs from Sweep25's `FUN_00abf570`, which tests req[172] before its directional handler and Fire before weapon-change. `FUN_00ab2f70` serves lying-down weapon-ready-turn rows 430–432: event `0x1f`, clear req[34], and `FUN_00a4a9e0(1)` gate a get-up request; when `FUN_00a532c0()==1`, `player+0x3aac` must be zero. `FUN_00a5ae10` selects get-up rows 446–449 from HP and `player+0x4e78` bit 2; otherwise bit-28 completion returns to row 427. The viewer models the get-up selector and related prone actions, not these callback entry predicates. Full branches and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 65; action names: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay limits: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); run record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 65. No runtime or coverage claim is made.

## 7.72 Sweep 66 — damage-sticking-end and weapon-fire callbacks

The original Sweep66 audit adds the native callback bodies for action 654 (`FUN_00ab3ca0`) and action 658 (`FUN_00ab9890`), including their completion selectors, request/context gates, and maintenance branches. Sweep32’s action652/653/656 evaluators are upstream request paths, not these callback bodies. The viewer currently models routes into 654/658 but not these native predicates. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 66 for exact branches, [ACTION_TABLE.md](ACTION_TABLE.md) for row cross-references, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) for scope limits, and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) for the run record. Static analysis only; no coverage change.

## 7.73 Sweep 67 — cover-wall weapon-ready callbacks

Sweep67 connects three callback groups to two selector paths: ready-begin rows 98/99, 141/142, 191/192, 230/231 use `FUN_00a489e0`; rows 171/260 select that resolver or `FUN_00a47da0` using `+0x4e74` bit 5; ready-end rows 278/284/294/300 use `FUN_00a47da0`. The end resolver maps event flags to actions 273/279/285/289/301/305, with bit `0x10` taking priority for 308. Full branches and Sweep25/56/65 comparisons: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 67. The viewer already models only adjacent route requests, not these callback gates. Static analysis only; no coverage change.

## 7.74 Sweep 68 — shared weapon-fire and damage/bound-recovery callbacks [STATIC ANALYSIS ONLY]

`FUN_00ab78e0` serves 16 weapon-fire rows and arbitrates context/Aim, weapon and mode changes, Fire, dive/slide, and completion/maintenance routes; its Fire gate/resolver is shared with earlier but distinct handlers. `FUN_00ab4250` serves ten damage, get-up, bound, and damage-ex rows; in addition to Sweep26's bit29/30/28 recovery routes, it has an event-`0x11` 581/582 interrupt and a critical-state completion path to dying-loop 688. Exact gates, request offsets, helper selectors, and comparison limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 68. The viewer has no binding for either callback, so this adds static control-flow evidence only, not clip identity, timing, gameplay semantics, or coverage.

## 7.75 Sweep 69 — water-action continuation callbacks [C] [STATIC ANALYSIS ONLY]

Water-action rows 520/521 share callback `0x00ab4da0`; rows 523/524 share `0x00ab4e10`. The former prioritizes req[523]→action523, then checks the float at `player+0x4f4c` and clear req[520] before action522. The latter clears `player+0xf90` while req[523] is set, otherwise waits for that float to reach 0.5 before action525. Actions 522/525 enter the previously documented Sweep31 callback group; no new clip identity or water mechanic is established. These conclusions were initially based on table xrefs and bounded raw disassembly; the user has since run/saved the combined boundary script and direct decompilation succeeded. The full combined audit passed. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 69 for evidence and [ghidra-scripts.md](ghidra-scripts.md) for scripts/run status. Static only; no viewer coverage change.

## 7.76 Sweep 70 — water-action request dispatch [C] [STATIC ANALYSIS ONLY]

Rows 540/541 and 542/543 share callbacks that prioritize the opposite sibling action requests; when the current action's own request byte is clear they route to action 533, otherwise req[535] can route to action 535. The dispatch is request-byte based and uses the sanitized selected-recipient helper; no event/completion gate, clip identity, timing, or water mechanic is established. Evidence includes table xrefs, bounded raw disassembly, and direct decompilation after the user ran/saved the combined boundary script. The full combined callback audit passed. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 70 for exact branch order, [ACTION_TABLE.md](ACTION_TABLE.md) for row links, and [ghidra-scripts.md](ghidra-scripts.md) for scripts and run status. Static only; no viewer coverage change.

## 7.77 Sweep 71 — motion-ex and weapon-reload callbacks [C] [STATIC ANALYSIS ONLY]

`FUN_00ab7710` serves motion-ex/look-gadget/count rows 25/28/467/469: shared request handling through `FUN_00ab5a30` precedes a bit-28 completion route, with `+0x4e68` bit 4 selecting action 456 versus action 1. Weapon-reload rows 106/149/199/238 share `FUN_00ab8eb0`, now decompiled after the user ran/saved the combined boundary script. It prioritizes req[34], req[40], the req[420–422] helper called with mode 1, then bit-28 completion. Mode 1 adds selector flag `0x20000` in `FUN_00ab6360`. Request/state/selector semantics, clip identities, and authored timing remain unresolved. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 71 for exact branches, [ACTION_TABLE.md](ACTION_TABLE.md) for rows, and [ghidra-scripts.md](ghidra-scripts.md) for audit/boundary status. Both findings are static only; viewer coverage unchanged.

## 7.78 Sweep 72 — dash-wall-stop and climb routing [C] [STATIC ANALYSIS ONLY]

Dash-wall-stop rows12/15/18 share a callback where `COMISS` compares zero against `player+0x4f4c`: positive/unordered values bypass local req[16]/req[17], while ordinary finite values `<=0` check them in order and the first set request dispatches and returns. Only the positive/unordered path or both local requests clear reaches req[85]/req[127] via the known spatial selector, then bit-28 completion to action1. Climb rows560/563/564 split at a stage-table value `0x2be`: the special case requires completion to action557; otherwise `COMISS` positive/unordered returns, and ordinary finite `+0x4f4c<=0` routes to action561 without a completion check. These are callback-routing facts, not decoded clips or timing. After the user ran the boundary script, `0x00ab0ff0` decompiled as `void __thiscall FUN_00ab0ff0(int param_1,int param_2);` and `0x00ab5610` as `void FUN_00ab5610(int param_1);`. The combined full audit passed: 705 slots, all 13 Sweep67–72 groups, 54 signatures, and no errors. The Ghidra-hosted inventory remains to be run in Script Manager. No viewer binding or coverage change.

## 7.79 Sweep 73 — dash-turn hold and back-step exits [C] [PARTIAL]

Evidence: `python3 scripts/re6_sweep.py 73` (callback groups, full raw bodies pinned by bytes, helper needles). Both callbacks had no Ghidra function boundary; `scripts/ghidra/create_callback_functions.py` now lists them. uPlIntel request bytes are `req[id] = this+0x484+id`.

- **Dash turn 9/10 (`0x00ab0fb0`, slots `0x01769ddc/0x01769de0`) is input-held, not clip-timed.** Body: `if (req[9] || req[10]) return; FUN_00a47840(player, FUN_00a45d60(0,0,0))` → fixed action **1** (`pl_act_walk_to_wait`). There is no `+0x4e68` bit-28 completion test and no call to the shared request arbiter `FUN_00ab5a30`, so while the turn request is held nothing else (fire, cover, dodge…) can preempt it from this evaluator, and dropping the request ends the turn immediately — at any clip frame — into walk-to-wait, not back into dash 8. Entry is from the arbiter: req[9] (`+0x48d`) / req[10] (`+0x48e`) each invoke `FUN_00a45d60(player)` → `FUN_00a479b0`. The helper result is used as the recipient argument to `FUN_00590b00`; callsite constants 1/2 occupy the dispatcher's tested third argument, and both are nonzero. Under the decompiled prototype that would dispatch action10 in both cases, conflicting with a straightforward reading of the req/action guards. The actual call ABI/prototype and native 9/10 mapping remain unresolved.
- **Back-step 21–23 (`0x00ab76d0`, slots `0x01769e0c`–`0x01769e14`) is also completion-free and ungated.** Body: `if (FUN_00ab5a30(player)) return; if (req[0]) FUN_00a47840(...)` → action **1**. Compared with walk variant 5 (`FUN_00ab7620`: arbiter only when `FUN_00a45aa0()==1`, exit only when `FUN_00a45a40()==1`) and dash-stop 11 (`FUN_00ab7680`: same two gates, no req[0]), back-step always consults the arbiter and leaves on a bare wait request — neither the `+0x5048/+0x504c` mode gate nor the `+0x3fc/+0x404` ratio thresholds (<50 % / ≥20 %) apply.
- Viewer [PARTIAL]: `re6_archive/examples/play.rs` binds the dash turn to action 10 → BhB44 (`DASH_TURN_REQUEST`=10, Agent-Hunt-only — no campaign producer; the mirror side comes from the normal `+0x2f21` layer flag, the `dash_turn_mirrored` placeholder is deleted) and action 21 → BhA82 (`DASH_TURN_REQUEST`=10, `BACK_STEP_REQUEST`=21 only; test `sweep73_locomotion_actions_bind_and_exit_on_input_release`); back-step preemption goes through the modeled subset `combat::common_request_arbiter` (mirror of `FUN_00ab5a30`). Actions 22/23 remain cataloged but have no player-arbiter path found. Native call-frame evidence: `FUN_00a45d60` returns `player+0x4e88` if `<8`, else 0; the arbiter pushes that return and the player before calling `FUN_00a479b0`, while constants 1/2 remain in the third-argument slot. Since `FUN_00a479b0` tests that slot against zero, both visible callsites appear to choose action10 under its decompiled prototype. (Resolved: there is no conflict, `FUN_00590b00` is `ret 4`, so both sites do choose action 10.) Do not state that `+0x4e88` determines the action. The field writer/meaning remain unresolved. Native has **no separate mirror flag for 9 vs 10** — the two turn directions are the action pair itself (intel bits `0x400`→9 mirrored, `0x800`→10 unmirrored), so the port mirrors action 10 through ordinary `+0x2f21`. The 135° rear-entry cone is also unverified. In-game confirmation remains `scripts/run_trace.sh 73` (probes at the two `FUN_00a47840` exits log req bytes and `flags_4e68`; bit-28-clear exit confirms no-completion-gate behavior).

## 7.80 Sweep 74 — weapon-tame-loop and cover-wall ready-begin transition gates [STATIC ANALYSIS ONLY]

Read-only `python3 scripts/re6_sweep.py 74` passed against `/BH6.exe`; it checked exact callback groups, complete raw callback bytes, disassembly, table xrefs, and dispatch-helper decompilations. `0x00ab1310` serves weapon-tame-loop rows 276/282/292/298. With evaluator-context byte `+0x4a6` nonzero, its cover-ready completion handoff requires both `player+0x4e78` bit 11 and `player+0x4e74` bit 5; on bit-28 completion, `+0x4e68` bit 12 → action278, else bit19 → 300, else 284. If either eligibility bit is absent, the same priority bits select weapon-fire rows 274/296/280 without requiring completion. `0x00ab14e0` serves cover-wall weapon-ready-begin rows 277/283/293/299 and uses bit28 directly: before completion it maintains pose; at completion, bit12 → weapon-fire row275, else bit19 → 297, else281. Both callbacks have a separate `+0x4a6 == 0` route through the shared selector/recipient resolver. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep74 for branch evidence and uncertainty. No clip identity, bit producer/meaning, runtime trace, viewer binding, or coverage increase is established.

## 7.81 Sweep 75 — water hold arbiter and cover-wall walk loop [C] [STATIC ANALYSIS ONLY]

`python3 scripts/re6_sweep.py --binary /BH6.exe 75` PASS. Water rows 518/532/550 (`0x00ab4d00`) have no completion exit: they hold until req[520] > req[526] > req[527] selects actions 520/526/527; `FUN_00a47660` presets target yaw `+0x4ec0` = facing ±3.1241395 rad for 526/527, so those clips are ~180° turn animations whose root yaw should end at the preset heading. Cover-wall walk rows 92/93 (left/right, family `&4`) and 134/135 (family `&8`) loop while their own direction request is held; the opposite direction plays hand_type_change 91/133, release returns to cover_wall_loop 87/129. No bit28 gate, so walk clips must loop. Ready requests go through `FUN_00a5a8b0` with a 120° facing gate (→170/171, else 33/98/99/141/142). Details: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep75.

## 7.82 Sweep 76 — gadget hold and weapon-tame-loop fire pair [C] [STATIC ANALYSIS ONLY]

`python3 scripts/re6_sweep.py --binary /BH6.exe 76` PASS. Gadget rows 24/466 (`0x00ab1150`) loop for as long as req[24] is held and exit the frame it clears — to motion_ex 456 when `+0x4e68` bit4 is set, else motion_ex 25 — so the gadget clip's own length does not bound the action. Weapon-tame-loop rows 273/308 (`0x00ab15b0`) cannot hand off to fire before layer-2 frame `+0x67c` reaches 21.0 (`DAT_01518708`); from then on 273 → fire 271/272 and 308 → fire 306/307, the higher ID when `DAT_017d0468+0xd8 <= player+0x4f8c`. Pose maintenance runs every tick on that path; there is no bit28 end-of-clip exit. Clip identities, which clip frame 21.0 corresponds to, and in-game timing are not established; no viewer coverage.

## 7.83 Runtime follow-up — directional get-up 447 and stick power [PARTIAL]

The six get-ups in `traces/re6-trace-slide-flip-anim-20261018-150749.*` include three sprinted and three non-sprinted attempts. Their `play_motion FUN_00a57490` rows establish three L0/L1/L2/L3 clip tuples: 318/320/319/321 (`0x13e/0x140/0x13f/0x141`) for positive local sector; 322/318/323/319 (`0x142/0x13e/0x143/0x13f`) for negative-side sector; 326/322/327/323 (`0x146/0x142/0x147/0x143`) for rear. L1/L3 weights match and are consistent with a 90° fractional blend as direction/camera moves. The positive-rear sector was not captured, but asset probe `probe_rootyaw` shows BhB block68/clip0x144 reaches +180° and block69 is its upper sibling; by symmetry the inferred row is L0/L1/L2/L3 = 320/324/321/325 (`0x140/0x144/0x141/0x145`). The viewer uses the same wrap as `aim_strafe_pair`; exact ±π maps to the negative-rear row 326/322. Viewer `/re6_archive/examples/play.rs` uses all four rows, recomputes body-local angle from camera-transformed wish each frame, phase-locks L1/L3, and preserves phase on primary changes. This is a trace-backed three-sector port with an asset-inferred fourth row, not proof that native 447 directly calls `FUN_00a5d7e0` (its known xrefs are locomotion/AI). Verification: `cargo test --example play` passes 58/58; `git diff --check` passes.

Ad hoc decompilation via `python3 scripts/re6_sweep.py --binary /BH6.exe --decompile FUN_00d9bec0 FUN_00a5d7e0` through the local MCP endpoint found `FUN_00d9bec0` clamps stick axes and zeros angle/power at ≤0.3. `cfg+0x154=0.4` is a separate minimum active-power gate, while `cfg+0x64=0.7` is run threshold; do not label +0x154 the raw deadzone. Viewer uses .4 as its activation deadzone for left movement and right-camera input. See `PLAYER_CONTROLLER.md` get-up follow-up and `AGENT_HANDOFF.md` Session 2026-10-18h.
