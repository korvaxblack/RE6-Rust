# Playable test space & player controller

> **Status key:** [IMPLEMENTED] viewer path verified in `re6_archive/src/` or `re6_archive/examples/play.rs`; [PARTIAL] executable subset with heuristic/environment/placeholder limitations; [STATIC ANALYSIS ONLY] Ghidra control flow or state mapping without that viewer path. `[C]`/`[P]` records evidence confidence, not port status. Evaluators remain static unless a feature-level status below or in `AGENT_HANDOFF.md` marks the viewer path.

Goal: walk Leon around a real stage with keyboard **and** gamepad, and make it feel 1:1 with the
original game. Movement constants that are not yet derived from `BH6.exe` are marked
**PROVISIONAL** in code (`examples/play.rs`, `struct Tuning`).

Static callback-evaluator triage tooling: [ghidra-scripts.md](ghidra-scripts.md) documents the Ghidra-hosted [callback sweep script](../scripts/ghidra/re6_animation_callback_sweep.py); its report is a candidate index, not proof of clip identity or viewer coverage.

```
cd re6_archive
cargo run --release --features viewer --example play -- [stage_id=s0101]
cargo run --release --features viewer --example play -- s1200   # Mercenaries map, see GAME_MODES.md
```

Needs `extracted_assets/` with `s0101`, `s0101Scr`, `uPl00LeonUsa` (+ `uPlTex0000_*` texture
packs) and `PlayerBase` unpacked (`unpack_arc.py`).

> **Frame rate**: LMT clip frames and camera `mInterFrame`s are 1/60 s. `play.rs` integrates
> root motion and camera interpolation at 60 fps (`game_fps()`, override `ANIM_FPS=30`). At 60 fps
> the walk clip (77 f/cycle) is 121 cm/s and the run (46 f) 424 cm/s; the earlier 30 fps halved
> these to roughly human-walk-is-a-crawl speeds.

| Input | Keyboard / mouse | Gamepad |
|-------|------------------|---------|
| Move (camera-relative) | WASD (full tilt) | left stick (analog) |
| Walk | hold Left Ctrl (half tilt) | partial stick tilt (< `run_threshold`) |
| Camera | mouse (click to grab, Esc releases) | right stick |
| Action (ladder, climb, vault) | E or Space | A (South) |
| Aim | hold RMB | hold LT (digital ≥ 2/255; analog deadzone 0.30, clamp 0.95) |
| Slide into prone-ready | sprint forward, then press/hold RMB | sprint forward, then press/hold LT |
| Prone scoot | hold Aim + Ctrl + WASD (half tilt); held full tilt also scoots | hold LT + stick ≥0.4 |
| Prone roll | fresh full-tilt A/D/S while prone + Aim; W reverses a back roll | fresh full-tilt lateral/back stick ≥0.7; forward reverses back roll |
| Aimed fire | LMB while aiming → 36 standing / 433 prone | RT while aiming → 36 standing / 433 prone |
| Quick shot | press LMB within 0.30 s of RMB, with a valid target | press RT within 0.30 s of LT → actions 45–51; currently no target actors are spawned/tagged in the viewer |
| Melee | LMB without aim → action 381 | RT without LT → action 381 |
| Collision wireframe | F1 | — |
| Next / prev weapon | mouse wheel, Tab | pad RB |
| Quick-swap slot 1 / 2 / unarmed | keys 1 / 2 / 3 | D-pad Left / Right / Down |
| Test replacing pad macro 3 / 4 | F5 / F6 | — (live left-stick, face-button, trigger, or action input cancels) |

Env: `SPAWN=x,y,z` (cm), `CAM_YAW`/`CAM_PITCH` (deg), `CAM_ENTRY=<i>` (player camera list index, default 0), `AIM_CAM_ENTRY=<i>` (default 1),
`PRONE_CAM_ENTRY=<i>` (default 3), `SHOW_COL=1`, `NOCULL=1`,
`AUTOMOVE=x,y` (constant stick, testing), `TRACE=1` (per-frame gait/intent/phase/bank/clip/cursor/`then` log),
`SHOT=<png>` + `SHOT_FRAME=n` (screenshot then exit).

**Character** (`src/manifest.rs`, `CharacterManifest`): `CHAR_ID=<0-7>` (alias `START`) picks the
Mercenaries roster slot; the pl model id, costume archive and body package are *derived* from the
slot (`uPl00LeonUsa` → `pl0000`), with per-field overrides `CHARA=pl0000`, `COSTUME=LeonUsa`,
`BODY_PKG=uPl00LeonUsa`, `BASE_BANK=Bh`. No character string is hardcoded in `play.rs` anymore —
swapping characters/costumes is a data change. (Only Leon's assets ship extracted today.)

**Weapons**: `WEAPONS=1012,1020` (or `WEAPON1=`/`WEAPON2=` paths, `WEAPONS=none` = empty hands)
override the costume's default loadout; `HAND_IK=0/1` disables/forces wrist IK (default: on while a
weapon is held); `GRIP_IK=0` disables mesh-aware finger wrapping;
`MOUNT_<id>=x,y,z[,ax,ay,az]` overrides that weapon's socket-local mount (cm, degrees). The wrist
anchor correction is fixed per weapon in `equipment::SUPPORT_GRIPS`; `GRIP_<id>_*` and `WRIST_ROT_*`
environment overrides are not implemented. See `WEAPONS.md` for the asset-first workflow for
resolving per-weapon mount offsets.

## Stage (s0101, Leon prologue subway)

* **Scenery**: 39 `bones=0` `.mod` from `s0101Scr`, vertices already in world space (cm) → drawn
  at identity, ~433k triangles. Use only `in_lod0()` primitives; do **not** use
  `scene::visible_meshes` (its planar/shell filters are character heuristics and drop floors).
* **Default spawn**: subway-car aisle `(-817, -1467, 45437)`. `s0101h_scr.sbc` group 2 is a
  6-triangle catch-all plane at y = -1600 under the whole stage, so "first floor under (x,z)" is
  not a usable spawn heuristic. Group 35 = car floor (y -1467); groups 22–25 = seat rows.
* **Player collision**: `<id>h_scr.sbc` (coarse hull, 7,277 tris). It omits the subway-car side
  shell — the player is held in by seat rows / car ends only.
* **Camera collision**: all stage `.sbc` merged (`h_scr` + finer `h_eff`, 45k tris), any-triangle
  line of sight (`CollisionWorld::ray`) from the head to the desired eye; pulled in 10 cm on hit.

## Player camera (data-driven, `pl0000.UNK#33046CD5`) [PARTIAL]

`PlayerBase/soft/chara/pl/pl0000/pl0000.UNK#33046CD5` is an XFS (`src/xfs.rs`;
dump with `examples/probe_xfs.rs <file> [max_array]`) holding the player camera list:

```
root 0x33046CD5 { mQuality, mCameraList.mpArray[166] of 0x04863698 {
  mCameraInfo3List.mpArray 0x66A4C74A { mUp, mMiddle, mDown : 0x59FCF204
      { mCameraPos vec4, mTargetPos vec4, mRoll, mFov }, mTime, mType },
  mInterFrame (blend frames), mPriority, mType, mNullType, mPadType, mPadLmtAng (120),
  mIsLoop, mIsNoEndInter, mIsSyncPlMot, mIsAgentHuntReady } }
```

Positions are **player-local cm** from the feet: x = −right (−45 = right shoulder), y up,
z forward along the camera yaw. `mFov` is vertical degrees. Entry 0 (default exploration,
mInterFrame 12):

| pose | eye | target | pitch |
|---|---|---|---|
| Up | (−45, 70, −150) | (−45, 250, 180) | +28.6° |
| Middle | (−40, 130, −140) | (−40, 140, 180) | +1.8° |
| Down | (−45, 230, −150) | (−45, 20, 160) | −34.1° |

`examples/play.rs` (`PlayerCamera`): camera pitch is clamped to [Down, Up] pitch; the pose is
lerped Middle→Up or Middle→Down by pitch fraction (eye, target, fov). This replaced the
provisional boom (170 cm / 150 cm / 45 cm, fov 50°). Other entries: 1 = closer (likely
ready/aim), 2 = Middle (−50, 100, −135); 4 and 42 equal 0 with mInterFrame 24/10. The
entry-index → player-state mapping is not yet known (`pl0000.UNK#1AADF7B7` is an sdl camera
schedule list; `base/ready.UNK#14EA8095` unexamined). The authored Up/Middle/Down blend curve
(linear here) is also unconfirmed. Entry 3 has a distinct low profile (middle eye `(-30,25,-110)`,
target `(-30,90,200)`, `mType=3`); the viewer provisionally uses it during slide 411 and the prone family 427–433 as a
prone camera, blends it over 12 frames, and casts camera collision rays from the blended camera eye height (25 cm for the low profile)
instead of a fixed standing-head point. The resulting slide framing remains close; the entry→prone
mapping is an asset-shape inference, not a verified native schedule. Override with
`PRONE_CAM_ENTRY=<i>`.

### Prone-ready aim in the viewer [IMPLEMENTED]

Holding Aim after slide 411 enters **427** (BhA 164/165); direction power ≥0.4 requests
**428**, the native 90°-sector scoot blend. Its lower-body row table at `0x0176c798` is
`[(172,178),(178,174),(174,176),(176,172)]`; mirrored rows (offset +6) are
`[(172,176),(176,174),(174,178),(178,172)]`. Sector/weight come from wrapped movement angle +180°,
then `/90` and fractional remainder. These are lower-only clips (175/177/179 are absent); the layer-2
torso is native **165** (`164 | 1`). Do not substitute the standing aim hold **90/91**: it snaps the
chest upright on scoot entry (the 2026-11-12 forward/back regression). The ~65° forward lean from
`upper_clip` stripping 165's pelvis is FIXED (2026-11-13): `Moveset::upper_clip` keeps joint 1 (only odd
upper blocks author it; 165 keys it at −73.7°, lying on the back); the later `start_moveset_action` strip was
removed too (2026-11-13): standing reload 37 plays 0xd5, which keys no joint 1; 185 is prone 434's.
Root-translation deltas use both blend clips and phase-compatible cursors. The actor follows camera
yaw at `AIM_TRACK_RATE`; move direction never changes the authored prone facing.

`ProneInput` in `src/combat.rs` tracks cone age even during slide/roll. Native defaults
(`FUN_00b25040` config offsets +0x5c/+0x60/+0x64/+0x68/+0x154) are **70°/135°/0.7/0.1s/0.4**.
Forward is strictly <70°, back strictly >135°; boundaries are lateral. Fresh lateral/back requests
select **431/432/429**, not Sprint+direction. **430** only reverses an active 429 on forward input.
Hold the direction to scoot after the roll; release and re-press for another roll. Rolls preserve
facing, low collision/camera posture, and paired body motions, returning to 427 on completion.

| Action | Layer-0 motion pair | Native selection |
|---|---|---|
| 427 | BhA 164/165 | ready loop |
| 428 | lower-only BhA 172/174/176/178 | directional scoot blend; layer-2 native 165 (`164 | 1`) |
| 429 | BhB 34/35 (`0x122`) | back roll |
| 430 | BhB 32/33 (`0x120`) | forward reversal |
| 431 | BhA 168/169; mirrored 170/171 | right roll, rate 1.25 |
| 432 | BhA 170/171; mirrored 168/169 | left roll, rate 1.25 |
| 433 | BhA 166/167 | one requested recoil pass, return to 427 |

Native roll lookup is `FUN_00db7a30` / `0x0178dfa0`, mirrored by player+0x4e78 bit1.
While 433 runs, scooting waits for its body clip but aim yaw still follows the camera; standing
fire/hold overlays 84/91 are not used. The playback instance overrides 166's authored loop metadata
to one-shot; subsequent trigger edges wait through roll/recoil until ready. Native weapon cadence
parameters are not modeled. Releasing Aim starts get-up 449; a roll first completes.
Weapon swaps reload the current body pair/secondary scoot blend and keep prone overlays rather than
installing a standing stance. `body_playback` rejects missing paired upper siblings (or a missing aim torso for lower-only scoots)
instead of T-posing.
Prone reload 434, directional fire variants, native roll-cancel event windows, and `dwn-*` retarget /
authored pitch aim curves remain follow-ups. Test under Xvfb only (see `AGENT_HANDOFF.md`).

## Collision (`src/collision.rs`, engine-agnostic)

`CollisionWorld::from_sbc` / `from_tris`; 200 cm XZ grid.

* `ground(x, z, y_min, y_max)` — highest floor (|n.y| ≥ 0.5) under the point, XZ barycentric.
* `wall(from, to)` — first steep-triangle hit, returns `t` and the horizontal normal facing
  `from` (wall slide).
* `ray(from, to)` — first hit against any triangle (camera).

Controller: wall-slide (2 passes) sweeps the center and eight points around the player radius at
20, 70, 120, and 170 cm above the feet. The endpoint extension preserves a 40 cm center clearance,
matching the native s1200 stop at z=445.1 against the z=405 face; ground support keeps its 30 cm
footprint radius. For s1200, LOD0 vertical triangles enter the wall world (not ground support)
only when their `*komono*.mod` material resolves to a BM/NUKI texture basename containing
`komono` or `gomi`; unrelated structural material surfaces are excluded. Traversal-vault requests
are suppressed near 5–70 cm floor changes at the same reach used by the traversal probe. The s1200
outside ramp has a 12.5 cm delta at x=3325,z=895 over 75 cm, which the previous 15 cm lower bound missed. Ground snap uses step-up 45 cm / step-down 60 cm while grounded. Outside that band (ledge)
Leon **falls**: gravity `Tuning.gravity = 980 cm/s²` (PROVISIONAL) onto the highest floor below
(`ground(x, z, -inf, y + step_up)`); no floor at all below (void) ⇒ stay put. Spawn snaps down
to the first floor at/below the start. `DROP=<cm>` spawns above the floor to test landing
(500 cm ⇒ lands after ~55 frames ≈ √(2·500/980) s).

### Native body solver found — `cPosAdjust` (2026-10-21) [STATIC ANALYSIS ONLY]

The native mover is `cPosAdjust` at character+0x2f70, update `FUN_00e131e0`; full write-up in
[COLLISION_FORMAT.md](COLLISION_FORMAT.md) "Native player mover". Summary for the controller:
* Body = **one sphere, radius 50 cm, centre 50 cm above the feet** (`pl00.poa`: mType 0, mSoftRadius 50,
  mHeight 180), swept from last position to target with iterative collide-and-slide.
* Ground = **one downward cast** (mCheckFall 5 cm) from the swept position, lifted by `r/cosθ − r` on slopes.
  No step-up/step-down constants, no 9-point footprint, no 20/70/120/170 cm ray heights, no 40 cm clearance:
  all of those viewer values are approximations of this sphere.
* Triangle filter: `FUN_00504d60` with player mask `0x3dbfffff` by default → `0x400000`/`0x2000000` tris
  never block the player; `0x400` barriers do, except in states that set `0x3dbff3ff`.

**Ported (2026-10-23).** Locomotion (everything except root-driven traversals 63/64/71/72/81 and the
ladder) now calls `CollisionWorld::slide_sphere(c0, c0 + mv_h − Y·down, PLAYER_SPHERE_RADIUS, PLAYER_FILTER)`
(`re6_archive/src/collision.rs`): substepped (≤ r/4) sphere depenetration, floor contacts push up (no slope
creep down), walls push horizontally (no creep up), ceilings along the normal; `0x3dbfffff` mask via
`filter_blocks` (unflagged prop tris always block). Grounded: `down = |mv_h| + 5` (native fake gravity +
5 cm mCheckFall); airborne: gravity 980. `grounded` = floor-class contact. No floor anywhere below ⇒ stay put.
Radius **40 cm** = poa 50 × runtime mScale (global `*(0x17d0468)+0x100`, unread; 0.8 inferred from the traced
s1200 stop z=445.1 against the z=405 face). `Tuning.radius/step_up/step_down`, `wall_slide_delta*` and
`ground_within` remain only for root traversals, ladder top snap and the traversal probes.
Checks: test `s1200_native_sphere_mover` (track edge z≈445, train side z≈430, inner stairs to (−1510,250,430),
outside both stringers stay y100 to z>1100); headless runs match (also stair descent, pillar stop x=−65).

### Native obstacle-query follow-up — Sweep 79 [STATIC ANALYSIS ONLY]

Ghidra decompilation shows `FUN_00ac8750` calls `FUN_00a6d200` from its player-update path when `param_1[0xe] == 1` and byte `player+0x39 == 2`. `FUN_00a6d200` casts forward from the player using `FUN_00506040`; reach is 100 cm by default, 75 cm under an object/context gate, or 120 cm when `player+0x4e68` bit 4 is set. It accepts a candidate hit only when returned surface flags intersect `0xc000`, then applies additional checks through `FUN_00a65c10`, nearby-object `FUN_00a45030`, and `FUN_00a66530` before recording the candidate hit/normal in player state (`+0x5074` onward). `FUN_00a65c10` itself combines static segment queries with nearby collider-shape dispatch through `FUN_00a45030` → `FUN_00505290`.

This is evidence for a contextual forward obstacle-probe pipeline, not a complete movement solver: the helper does not directly request a vault/traversal action, and the meanings of its status bits, object filters, and recorded state remain unresolved. Do not use these distances or flags as a replacement for traced action gates. The viewer still approximates body collision with 9 horizontal offsets × 4 ray heights and two wall-slide projections; `CollisionWorld::wall` uses double-sided segment casts and has no start-overlap/depenetration response (`re6_archive/src/collision.rs:143-188`, `re6_archive/examples/play.rs:2811-2851`). The native probe finding therefore does not cure BI-017's can penetration/sticking or establish the rare stair-vault cause. See [BUG_INVESTIGATIONS.md](BUG_INVESTIGATIONS.md) BI-017 and [RESWEEPS.md](RESWEEPS.md) Sweep 79. The staged `elevation-collision` native trace now samples raw obstacle-candidate state at caller return `0x00ac8809` (ESI still holds the player pointer); its four in-game trials remain unrun, and the sampled fields are not semantically decoded.

## Steering axis (fixed)

The stick → world mapping was `fwd·y − right·x`, so A / stick-left moved Leon right. Correct:
`dir = fwd·stick.y + right·stick.x` with `fwd = (sin yaw, 0, cos yaw)` and
`right = (−cos yaw, 0, sin yaw)`; `right` is Bevy's screen-right for that look direction
(`look × Y`). Verified by AUTOMOVE traces against the camera's right vector.

## Spawn

Mercenaries maps spawn at the authentic `rStartPos` entry for the character slot
(`CHAR_ID=<0-7>`, alias `START`, default 0 = Leon) with its yaw;
the camera starts behind Leon. See `GAME_MODES.md`.

## Locomotion (`pl0000BhA.lmt`, PlayerBase.arc) [PARTIAL]

`pl0000CoA.lmt` is **not** locomotion (mostly one-shot actions). Locomotion lives in
`PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000BhA.lmt`; classified with
`examples/probe_rootmotion.rs` (root-motion bone 255 displacement, 30 fps):

| Clips | Content | Frames | Root motion |
|-------|---------|--------|-------------|
| 0–8 | idle, 6-sector directional (0 fwd; table `0x176c1f8`) | 181, loop 0 | — |
| 10–18 | walk loop | 77 | 154 cm/cycle = **60.8 cm/s** |
| 20–32 | walk start (22/24 = 180° turn) | 79 | one-shot |
| 34–42 | walk stop | | one-shot |
| 44–52 | run loop | 46, loop 0 | 318 cm/cycle = **212 cm/s** |
| 54–66 | run start (56/58 = 180° turn) | 50 | 185 cm |
| 68–76 | run stop | | one-shot |
| 82 | back walk | | |
| 94/96 | idle turn ±90° (swapped when `+0x2f21`, 0xa49d79) | | |
| 98–104 | strafe 4-dir | | 51.6 cm/s |
| 172–178 | 4-dir slow | | 25.6 cm/s |

Variants within a group are directional sectors (same 6-row tables as walk/run, ANIMATION_FORMAT.md §7.12), not weapon-hold types.

Viewer neutral-to-run entry plays the authored BhA 54/55 start one-shot before its directional
run loop; 56/58 remain the separate 180° turn starts. Block 55's opening arm sweep is authored
motion, not a layer-pairing fault, and the start's 185 cm root travel is retained.

### Mirrored stance (`player+0x2f21`) **[C]**

`FUN_00a73de0(player, value, idx)` sets `+0x3b70[idx]`; idx 0 is the **weapon-hand side**
(0 right, 1 left) and caches `+0x2f21 = (+0x3b70[0] == 1)`, then re-attaches the weapon
(`FUN_00a73bb0`). Writers are scripted/paired actions (e.g. enemy grab `0x6c2150` follows the
enemy's mirror flag `+0x3a68`), not player input. While set, the playMotion override `0xa57490`
ORs layer flag **0x100** (X mirror) into every motion, and the locomotion selectors
(`FUN_00a5ce50`, `FUN_00a5d3b0`) read table row **+6**: the same row with left/right clip partners
swapped, so mirrored playback still travels toward the stick:

| row q (sector) | walk | walk mirrored | run | run mirrored |
|---|---|---|---|---|
| 0 back-left | 18,14 | 16,12 | 52,48 | 50,46 |
| 1 left | 14,10 | 12,10 | 48,44 | 46,44 |
| 2 forward | 10,12 | 10,14 | 44,46 | 44,48 |
| 3 right | 12,16 | 14,18 | 46,50 | 48,52 |
| 4 back-right | 16,10 | 18,10 | 50,44 | 52,44 |
| 5 back | 10,18 | 10,16 | 44,52 | 44,50 |

Stops (look quadrant 0..4): walk `42,38 38,34 34,36 36,40 40,42` → mirrored `40,36 36,34 34,38 38,42 42,40`;
run `76,72 72,68 68,70 70,74 74,76` → `74,70 70,68 68,72 72,76 76,74`. Also swapped: idle turn
94↔96, quick-shot direction 1↔2 (0xdc4c0c), finger-shape hand (`FUN_00a66f10`). Viewer:
`Player::{weapon_hand_3b70, stance_2f21}`, `MIRROR=1` / F4 toggles the side (weapon moves to the
left hand, see ANIMATION_FORMAT.md §7.11).

## Locomotion yaw and turn starts (`FUN_00a68e30`, sweep 8) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** yaw/turn and locomotion phase transitions are wired and tested in the viewer; native input/event gates and full phase semantics remain inferred.

The yaw tail of the master locomotion FSM (ANIMATION_FORMAT.md §7.12) turns the player each frame
by `clamp(wrap(target − facing), ±rate·dt)` (`FUN_00e4e370` wrap, `FUN_00fa7f00` set yaw,
dt = `DAT_0186e1b4+0x10234`), target = `+0x4ea0` (deg) × π/180.

| condition | rate | constant |
|---|---|---|
| walk / run (default) | **240°/s** | `DAT_015867b4` 4.18879 |
| turn-start follow-through (states 0xb / 0xd) | 150°/s | `DAT_015aba50` |
| `+0x4e68` bit 2 or action 0x23 (target `+0x4e9c`) | 600°/s | `DAT_015aba4c` |
| `+0x4e78` bit 3 and `FUN_00a4a6a0(0)` (target yaw from `+0x4998` when `+0x4e78` bit 10) | 180°/s | `DAT_01511328` |
| `+0x4e78` bit 3, action 8–10 (dash) | **lean/90° × 90°/s, signed** | `DAT_0151299c` π/2 |
| `+0x4e78` bit 3, other actions | 240°/s | `DAT_015867b4` |

Gating: start states 1/6 only turn when not (`+0x4e78` bit 3 and not bit 1); dash 0xf/0x12 only
with `+0x4e78` bit 1; 0x19 only in the last 6 frames; states 0, 3, 4, 8, 9, 10, 0xc never turn
(stops and 180° starts are root-motion only).

**Dash steering is a rate, not a target clamp**: the bound is `l = lean·π/2·dt` (lean =
deadzoned `+0x4e98` stick angle vs facing / 90°, signed). The clamp `max(d, −l)` then `min(l, ·)`
is a normal clamp for `l > 0`, but for `l < 0` it returns `l` for every `d`. Since the lean already
points at the stick, the dash yaws at ≈ lean rate either way: an exponential approach (τ ≈ 1 s,
max 90°/s) instead of the 240°/s on foot, which is why sprints carve wide arcs. Lean also blends the BhB 60 / BhA 78 / BhB 58 lean clips.

**180° turn starts**: from idle, intent 1 (walk) / 6 (run) compares stick yaw with facing via
`FUN_00655e40(target, facing, 135°)` (`DAT_01543bec` = 2.35619): within ±135° (or
`FUN_00a4ab50()`) → directional start (mode 2/7), else turn start mode 0xc/0xd → table
`0x176c438`: target on the left or behind → **24 / 58** (root yaw −180°), right → **22 / 56**
(+180°); mirrored stance swaps.

**Exhausted run**: the run states (6–9) play at × **0.9** while `+0x2a08` bit 3 is set (and × 0.75
when player vt+600 is true, predicate unidentified).

Viewer: `Tuning::turn_rate` = 240°/s (was a provisional 10 rad/s), `locomotion_yaw_step` (dash
lean steering), `locomotion_rate_scale` (exhausted run, F3), and `turn_start_clip` (selected from
the 135° gate). The live viewer now samples root-bone usage-3 quaternion tracks during those
one-shot turn starts and adds their wrap-aware yaw delta to the actor, rather than snapping to the
wish direction. Dash locomotion applies `dash_move_angle` to camera-relative movement using the
option-corrected right-stick `look_stick_angle` when its angle is in the native 30°–150° range.

## Locomotion tiers: walk / run / sprint (dash)

| Tier | Input | Clip | Root motion |
|------|-------|------|-------------|
| Walk | stick < `run_threshold` 0.7, or Ctrl | BhA 10 | 121.6 cm/s |
| Run | full push / WASD | BhA 44 | 424 cm/s |
| **Sprint** (`pl_act_dash`) | full push + **Shift** / pad **A** (South) or **L3** | BhA **78** × `sprint_rate` 1.2 (`cfg+0xa8`) | ~509 cm/s |

Finding the dash clip: no looping clip in any pl0000 bank (BhA/BhB/CoA/AcA/DmA/InA, `PeA` in
`uPl00LeonUsa`) moves faster than 212 cm/s — the exe's `cPlAction_pl_act_dash` must speed it up
in code. BhA 78 is the only BhA loop besides the 44–52 run family and is **identical to BhB
58/60**; BhB is the dash set (18 = 20 f start, 40 = 17 f stop, 44 = 180° dash turn). Its upper
body is a full sprint arm pump (upper-arm/wrist rotation range 153–179° vs 78–131° for run 44,
`examples/probe_layers.rs`; `probe_runvariants.rs` compares clips at matching phase). The
playback rate is **PROVISIONAL**. Ghidra confirms `mSpeedRun`/`mSpeedWalk`/`mSpeedBack` (struct
offsets +0x42ec/+0x42e4/+0x42e8, floats) and `mTurboRunRange` are **data-driven XFS fields** loaded
per-character, not literal constants in the exe — so empirical root motion played at 60 fps is the
authoritative 1:1 source, and the sprint multiplier is the one value still to be dialed in visually.
Walk/run directional row switches carry normalized phase. Sprint transition bindings are detailed
below; cross-fades use `tuning.blend_frames` (default 16 frames).
Overrides: `IDLE_CLIP/WALK_CLIP/RUN_CLIP/SPRINT_CLIP=<id>`, `AUTOSPRINT=1`.

### Sprint camera

`pl0000.UNK#33046CD5` holds 40 camera entries. Entry **12** is the only free-move entry shaped
like a dash camera: eye z −180 (vs −140), y 60 (vs 130, low), fov **50** (vs 37), `mType 1`,
`mIsLoop true`, `mInterFrame 40`. While sprinting the camera blends (smoothstep) from the normal
entry to entry 12 over 40 frames and back on release. Identification by shape = PROVISIONAL;
`SPRINT_CAM_ENTRY=<i>` to try others. Other wide entries: 13 (fov 60), 14/16/20/24 (fov 50),
32 (fov 55) — likely aim/cover/climb states.

### Dash transitions (viewer binding vs native selector)

**[PARTIAL] Viewer binding:** neutral-to-sprint uses BhA 54 before the BhA 78 loop; from a walk/run
loop it switches directly to BhA 78 at the carried phase. Sprint release now follows the captured
mode-`0x17` BhA 80 intro for one logic tick, then phase-`0x11` mode-9 directional stop pair (68/70,
with upper siblings 69/71), carrying the raw cursor across pair changes. On completion it starts the
mode-0 six-sector idle pair with a 30-frame blend. Releasing during phase `0x0f` also enters this
stop path. `pl0000BhA.lmt` lengths (clips 68/70 = 46 frames; idle 0/2 = 181-frame loops) match the captured frame-45 stop exit and persistent idle; BhB's corresponding clips are longer/one-shot. That supports Bank A for this path, though the resolver's returned group was not directly captured. See [ANIMATION_FORMAT §7.12](ANIMATION_FORMAT.md#712-master-locomotion-fsm-fun_00a68e30-and-its-clip-tables-sweep-8).

**[STATIC ANALYSIS ONLY]** In native `FUN_00a68e30`, action 8 maps to intent 0x10. From phase 0 it selects mode 0x11 and enters
phase 0xf. Phase numbers and selector modes are distinct: `FUN_00a5c6d0(0x11)` selects the run
columns of table `0x176c378` (forward row 2 run entries 54/60) at frame 0; exact bank resolution through
the virtual motion loader is not yet traced. While phase 0xf remains active and motion-state byte
`+6` bit 2 is clear, it calls `FUN_00a5ce50(0x11)` and passes each layer's current frame as the
requested start (`+0xff` lower, `+0x19f` upper); this branch does not statically show repeated
frame-0 playback. When bit 2 is set, it calls
`FUN_00a5c6d0(0x12)` for dash table `0x176c5b8` and enters phase 0x10. Releasing during phase 0xf
can start stop mode 0x17 / phase 0x11 (`0x176c678`); sprint intent returning during that stop
issues mode 0x11 again, so input-sensitive start re-entry is a separate plausible path. This is
static analysis only; the user's specific hand-motion report has not been traced in native runtime.

The viewer stores native phase values in `Player::locomotion_phase: LocomotionPhase(u8)` and allows
transitions from the phase, not by comparing successive gait requests. Start phases block re-entry
until the `Playing::then` one-shot reaches its last authored frame; then the driver advances 1→2,
6→7, 0xa→0xb / 0xc→0xd, or 0xf→0x10. Full raw `+0x5048` map: 0 idle; 1/2 walk start/loop; 3/4
walk stop/release; 6/7 run start/loop; 8/9 run stop/release; 0xa/0xb walk-turn start/follow;
0xc/0xd run-turn start/follow; 0xf/0x10/0x11 dash start/loop/stop; 0x12/0x13 alternate
action-9/10 dash path; 0x14–0x18 special-action phases; 0x19/0x1a mode-0x21 family.
`+0x4e68` bit 3 enables the native FSM; it is not a one-shot latch. `FUN_00a49ad0` resets `+0x5048`
and clears `+0x4e74` bit 0. Clips come from the active weapon's [moveset](WEAPONS.md), so a
weapon bank that re-authors them is used automatically.

## Idle legs ("legs extended outward" fix)

Not a weapon/stance issue: weapon banks (`HgA`, `ArA`, …) only re-author the **upper-body** (odd)
blocks; legs always come from BhA. BhA idles keep their toe IK targets as **single-key** tracks
and `pose_at` skipped those (it required ≥2 keys), so the idle legs were raw FK (straight knees,
splayed, right toe off the floor). Fixed in `bevy_bridge::pose_at_opts` — see
`ANIMATION_FORMAT.md` §4.2.

## Hands ("rigid hands" fix)

Root cause was **fingers, not hand IK**. Leon's body `pl0000.mod` has no finger bones; they live
in the hand part models (`uPl00HandRightLeonUsa/.../pl0001.mod` ids 24–39, `uPl00HandLeftLeonUsa/
.../pl0002.mod` ids 40–55). Locomotion clips key only body ids 0–23, so part-only finger joints
need a separate pose. Their relaxed fallback comes from `pl0000CoA` block 185, last frame (mean curl
R 21.1° / L 20.6°; `examples/probe_fingers*.rs`). `FINGERS=<lmt>:<block>:<frame>` overrides it
(`FINGERS=off` = old bind pose). Arms already swing with the clip (FK wrist swing 50–81 cm).

Weapon shape selection is LMT track 250 usage 2: right/left shape ids and a flag. `animate_player`
now samples active-block finger tracks first per joint, then the selected library shape, then the
relaxed fallback. This makes keyed weapon action poses apply even when track 250 selects a nonzero
shape. Hand IK (usage-1 targets on wrists 8/13) moves the wrist only ≤1.3 cm on idle/walk/run, so
it was never the finger issue; `play.rs` enables it while a weapon is held and disables it
empty-handed (`HAND_IK=0/1` forces it). `bevy_bridge::pose_at` keeps IK on for other callers. On
layer-2 action clips, attach tracks 252/253 can blend the right/left wrist toward their model-root
weapon sockets; usage-2.x is the 0–1 weight. The viewer applies that blend after normal arm IK, starting
from the IK result like native `FUN_0063ad50` (no IK skip), per motion layer (layer 2 overrides
layer 0, cross-faded), after action resolution and pose blending and before
`HandWeaponTransforms` is published (`AGENT_HANDOFF.md` "Limb attach / support grip").

Asset scan found `uWp1090`'s `BoA`/`BoB` blocks select right shape 16 but contain no finger tracks;
no native right-hand grenade pose was found. Current code uses PlayerBase `CoA` block 39 as a
provisional shape-16 substitute (not a verified grenade pose); headless preview is
`/tmp/re6-1090-coa39.png`. Several other weapon action clips do carry direct finger tracks; see
`WEAPONS.md` for the scan summary.

## Aim elevation and ready-XFS joint response (BH6.exe, targeted Ghidra raid) **[C]/[?] [STATIC ANALYSIS ONLY]**

No standalone `uCnsSpinePitch` class/function was identified. `FUN_00a56180` drives the ready-XFS
U/D scalar parameters from signed player elevation `theta = *(float *)(player+0x4ed0)`: positive
values go to `normal-D`/`lie-D`/`coverH-D`/`coverL-D`, negative magnitude to the matching `*-U`.
Action ids `0x1e6` and `0x1e7` force theta to zero. Posture selection prioritizes `player+0x4e68`
bit 13 (coverL), bit 12 (coverH), bit 4 (lie), then normal. It zeros all other pairs before writing
the selected pair.

For lie posture the scalar is remapped using floats `a=*(DAT_017d0468+0xf4)`,
`b=*(DAT_017d0468+0xf8)`, `c=*(DAT_017d0468+0xfc)`:

```
theta' = (c - b) * theta + b       if theta >= 0
theta' = b - (a - b) * theta       if theta < 0
```

`FUN_00a57c10` selects the ready XFS posture group (normally index 1; selected multi-mode guns use
index 5 in mode 1) and calls the group builder `FUN_00d23710`. The 1020 ready resource
`extracted_assets/uWp1020/soft/chara/pl/pl0000/ready1010.UNK#14EA8095` contains eight U/D and
posture groups. Its normal-U/normal-D rows include Type0/Mode3 rotations on JointNo 1,2,3,4,15;
these are per-joint authored values, e.g. JointNo 1 = −26.25° (U) / +40.5° (D), JointNo 2 =
−12.75° / +18.75°, JointNo 3 = −27° / +12.75°. `FUN_00d23710` maps each entry into runtime item
fields and resolves the XFS JointNo on the model. The actual Mode3 vector-to-matrix math is not
resolved, and numeric IDs have not been mapped to names `Spine_0/1/2`; therefore do not treat the
per-joint angle rows as a recovered equal-weight or proportional spine distribution formula. Full
pipeline and offsets: `ANIMATION_FORMAT.md` §7.10.

### Root motion → world space (verified, not a bug)

Report: "character trapped in a tiny fixed boundary". Checked: per-frame root-bone delta (bone 255)
is loop-wrap aware, rotated by the **character's facing yaw** (`Quat::from_rotation_y(pl.yaw) *
delta`, not the camera yaw — facing already turns toward the camera-relative stick, rotating by
camera yaw would make Leon slide sideways during turns), wall-slid, ground-snapped and **added to
`Transform::translation`** every frame. On `s1200` Leon covers 12 m in 10 s and goes down stairs.

The "boundary" on `s0101` is real geometry: the spawn is in an enclosed prologue subway-car section
of `s0101h_scr.sbc` (found with `examples/probe_wall.rs x y z dx dz [stage]`, which lists the
`.sbc` triangles a 50/120 cm-high segment hits):

| Blocker | Where | attr |
|---------|-------|------|
| car end wall | z ≈ 46043 | `0x4` |
| car end wall | z ≈ 45324 | `0x9` |
| seat block (255 cm tall) | x ≈ -801, z 45324–45453 | `0x4` |
| long diagonal wall | x -1028 … -669 | `0x0` |

Reachable box over 600 frames in 4 directions: x -894…-806, z 45356…46011. The `attr`-flagged
walls are probably event-gated in the game (doors/scripted car transitions) — not modelled yet.
(Falling at ledges added later; HUD shows `[falling]` while airborne.)

Playback: idle/walk/run loops chosen by stick magnitude; crossfade 8 frames (smoothstep pose
blend, linear root-motion blend); walk↔run keep normalized phase (foot sync); root-motion delta
per frame is loop-wrap aware and rotated by the facing yaw; facing turns toward the stick
direction at `turn_rate`.

Exception: action 415's authored root path is transformed by its captured entry yaw, not the actor's
per-frame turning yaw; its root rotation still updates the actor/camera. See Sweep 20 below.

**Phase of one-shot clips clamps (fixes forward drift).** `loop_phase` (`examples/play.rs`) wraps
only looping blocks; a one-shot (`loop_frame == -1`: walk/run stops 34–42 / 68–76, starts 20/54,
BhB 18/40) returns `clamp((cursor-start)/span, 0, 1)`. Before, a finished stop at `cursor == end`
wrapped to phase 0, so `advance()` re-seeded the directional partner at frame 0 every frame and
added `root_pos(df) - root_pos(0)` × weight forever — the character kept walking after the stick
was released; `layer2_complete` never saw phase 1 (`stop_motion` stuck), a quadrant shift
restarted the stop pair at phase 0, and the upper overlay snapped to frame 0 at clip end.

**Action start is transactional.** `action_manager` only calls `manager.start(action)` when the
layer-2 clip actually started (`start_*` helpers return `bool`); on failure it `finish()`es and
skips quick-shot combo bookkeeping. Previously a failed OneShot became `current`, its `finished`
test ran on the previous (looping aim) upper clip, and it blocked every lower-priority request —
the upper body froze.

## Native hand shapes & optional mesh-aware finger grip (held props)

**Default (native `BH6.exe` `FUN_00a66f10` / `FUN_00a66dc0`):** RE6 does **not** run a procedural
finger solver. For shapes `1..=21` (sampled from LMT track `250` in layer priority: weapon default
`DAT_0176ca68/0x176ca6c` → L0 → L0 upper overlay → L2/L4 `pl.upper`, with `-1` = weapon default and
`-2` = keep), the viewer shows the pre-posed body mesh part `HAND_SHAPE_PART[hand][shape]` (parts
`30..69`) and hides the finger-boned hand (`pl0x01`/`pl0x02`). For shape `0` (clips that key finger
bones directly), the finger-boned hand is shown and driven by the clip's finger tracks.

**Optional procedural finger grip (OFF by default):** `procedural_finger_grip` (`examples/play.rs`,
`src/grip.rs`) and `SupportGrip` anchor IK are retained intact behind `Tuning::grip_enabled`
(default **`false`**; opt-in via `GRIP_IK=1` or the F7 `"Dynamic hand grip"` trainer toggle). When
enabled, it curls finger hinges onto the held prop's load-time SDF (30 Hz rate-limited, ≈ 0.1
ms/frame; `GRIP_IK_OFF` weapons like Hydra still use native hand-shape parts). Env: `GRIP_IK=1`,
`GRIP_TRACE=1`, `GRIP_PROFILE=1`, `GRIP_PAD_MM`, `GRIP_ALPHA`, `GRIP_SOLVE_HZ`, `GRIP_FIELD_CELL`.
Support-hand forend zones: `WEAPONS.md` "Grip zones". Details/measurements: `AGENT_HANDOFF.md`.

## Open: 1:1 feel from BH6.exe

Ghidra MCP finding: locomotion speeds (`mSpeedRun`/`mSpeedWalk`/`mSpeedBack`), `mTurboRunRange`,
and the hand/attach transforms are all **data-driven XFS struct fields** (reflection registrars
`FUN_00713dc0`, `FUN_00e252a0`, `FUN_00e244a0` give offsets only, not values), loaded per-character
from data files — there are no literal speed constants to extract from the exe. Empirical root
motion at 60 fps is therefore the 1:1 source. Still to dial in visually:

* ~~dash speed multiplier~~ — **native since 2026-11-12**: `sprint_rate` = `cfg+0xa8` = **1.2**
  (dash states 0xf–0x13 play every layer at that rate), so the dash is ~509 cm/s, not the old
  provisional 550. The 180° dash turn (BhB 44) is **not** a missing feature: actions 9/10 are
  requested only by the Agent Hunt player-enemy intels, never by the campaign `uPlIntel` (checked
  2026-11-12 against all 41 request ids that builder emits), so a campaign player not pivoting in
  place is native.
* ~~stick dead zone, walk/run threshold, turn rates~~ — **native since 2026-11-12**: raw pad dead
  zone **0.3** (`FUN_00d9bec0`, decompiled), activation gate **`cfg+0x154` = 0.4**, run threshold
  `cfg+0x64` = **0.7** of the rescaled power (raw ≈ .785), turn rates 240/150/600/180 °/s and the
  135° turn-start gate (`NATIVE_TURN_RATE`, `TURN_FOLLOW_RATE`, `TURN_START_GATE`). See "Input
  gates: 0.3 zeroing vs 0.4 activation".
* start/stop clip selection: **native since 2026-11-12** — the start-cancel gate `FUN_00a45a40`
  (first 20 %) now enters action 1 `pl_act_walk_to_wait` (`start_walk_to_wait`, sector pair from
  `DAT_0176c1f8` at blend `cfg+0x58` = 30, then the 4/7-frame timer to idle) for walk, run and dash
  starts alike, matching `FUN_00a47840`. The `+0x5030` idle sector is native since 2026-11-12: the
  viewer seeds the chased heading `+0x502c` on the stop handoff and then slews it at `dt·360°` per
  idle frame (`idle_slew_step`), derives sector/frac from it (`idle_sector_frac_seam`, including the
  ±180 hold) and re-plays the row as `FUN_00da4700`'s hard cut on a sector change, with the second
  clip's weight at `+0x503c / 90` (see `ANIMATION_FORMAT.md` §7.12 "Idle sector `FUN_00a5c430`").
  The 5.0 s held timer is decoded too: action 1 state 1 refreshes `+0x1c` to `0x0150dbac` = 5.0
  whenever `+0x4e84` bit 8, the tablet item `FUN_00a4ab50` (kind `0x10002`), `+0x4f54 != 0` or the
  `+0x3af8` pool is live (stage `0x110` instead zeroes it unless `FUN_005109b0(0xf)`; stage `0x303`
  forces 5.0). The viewer has no tablet item and no 0x110/0x303 stage, so `idle_hold_remaining()`
  keeps the seeded 4/7 s unheld case; `WALK_HOLD=1` exercises the held refresh for tests.
  Remaining: the request-priority chain `FUN_00ab5a30` is modeled only for the locomotion/back-step
  slice (see its branch inventory below).
* camera: stick/mouse rates, entry-index → state mapping (aim, run, crouch), blend curve.
* keyboard mapping (PC default binds) and dash key.

Known visual loose ends: no game lighting (single directional + ambient). (Leon's blocky hair
pattern was fixed in Sweep90: two-sided drawing of authored front/back hair-card pairs; see `SHADER_PIPELINE.md`.)

## Native pad pipeline and LT/RT thresholds (BH6.exe, Ghidra sweep) **[C] [STATIC ANALYSIS ONLY]**

Supersedes earlier notes saying "no XInput polling / no analog threshold recovered". XInput *is*
handled (dynamically loaded, so no import descriptor); the trigger logic lives in `sPad` and `cPad`.

**Three layers:**

1. **`sPad` (cSystem, 0x2e50, singleton `DAT_0186e8e8`)** — hardware. Property list `FUN_00f45cb0`:
   `mXInput` +0x2dc4, `mDecideButton` +0x2dbc, `mCancelButton` +0x2dc0, `mSysRepeadStDefault` +0x34,
   `mSysRepeadNxDefault` +0x38, `mPad[16]` +0x3c (stride 0x2d8), `mActive` +0x21.
   `sPad::Map` property `TriggerType` at +0x13c (`FUN_00f45860`).
2. **Input manager (`DAT_017c1384`, per-frame `FUN_0045ea40`)** — per player port (2), `+0x364`
   device selector (`0x10000` = keyboard/mouse, else bit *i* = pad *i*). For a pad it copies
   `Pad+0x17c/0x180/0x174/0x178` → sticks `+0x534/+0x538/+0x53c/+0x540` and
   **LT byte `Pad+0x185` → `+0x634 + port*8`, RT byte `Pad+0x184` → `+0x638 + port*8`** (getters
   `0x004554f0` / `0x00455510`; buttons getter `0x004553d0` = `+0x3b4 + port*0x18`). For keyboard,
   LT = 0xff when a key bound to logical `0x400` is down, RT = 0xff for `0x800`.
3. **`cPad` (0x208, game-side, update `0x00d9cd00`)** — property list `FUN_00d9c150`.

```c
struct sPad_Pad {                // 0x2d8, sPad+0x3c + i*0x2d8
  /* +0x04 Be_flag?, +0x05 Rno, +0x06 Pad_no, +0x07 Kind, +0x08 Ability, +0x0c Input_attr,
     +0x10 Socket_no, +0x14 Press_free(s8), +0x15 Trigger_free(u8), +0x16 Analog_free(s16),
     +0x18 Analog_cross_free(s16) */
  uint32 On, Old, Trg, Rel, Chg, Rep;  // +0x15c..+0x170 logical button bits (+edges)
  int32  Rx, Ry, Lx, Ly;               // +0x174, +0x178, +0x17c, +0x180  (±0x7fff)
  uint8  RT;                           // +0x184  "Rz/RT" 0..255
  uint8  LT;                           // +0x185  "Lz/LT" 0..255
  /* +0x194: raw device block. DIJOYSTATE at +0x198 (lX..lRz +0x198..+0x1ac, POV +0x1b8..,
     buttons +0x1c8..). XINPUT_GAMEPAD at +0x2ac: wButtons +0x2ac, bLeftTrigger +0x2ae,
     bRightTrigger +0x2af, sThumbLX/LY/RX/RY +0x2b0/+0x2b2/+0x2b4/+0x2b6. */
  uint8  map[24];                      // +0x2b8 physical source code per logical slot
};
struct cPad {                    // 0x208
  uint8 mode /*+4*/, mode_old /*+5*/; int port /*+0xc*/;
  uint32 On /*+0x2c*/, Old /*+0x30*/, Trg /*+0x34*/, Rel /*+0x38*/, Rep /*+0x3c*/;
  float StickDirL /*+0x1c4*/, StickDirR /*+0x1c8*/, StickPowL /*+0x1cc*/, StickPowR /*+0x1d0*/;
  float mTriggerL /*+0x1d4*/, mTriggerR /*+0x1d8*/;
  uint32 remapped_on /*+0x1dc*/, _1e0, _1e4;
  float StickAbsDirL /*+0x1e8*/, StickAbsPowL /*+0x1ec*/, StickAbsDirR /*+0x1f0*/, StickAbsPowR /*+0x1f4*/;
};
```

**Logical slot → bit table `0x016e6528`** (`{map offset, mask}` × 24): slot 0→0x1000, 1→0x2000,
2→0x4000, 3→0x8000, 4→0x100(*slot 0xb*)… exact list: `(3,0x1000) (1,0x2000) (0,0x4000) (2,0x8000)
(0xb,0x100) (0xa,0x400) (0xe,0x2) (0xd,0x200) (0xc,0x800) (0xf,0x4) (8,0x8) (9,0x1) (6,0x10) (7,0x40)
(4,0x80) (5,0x20) (0x10,0x10000) (0x11,0x40000) (0x12,0x80000) (0x13,0x20000) (0x14,0x100000)
(0x15,0x400000) (0x16,0x800000) (0x17,0x200000)`. The analog trigger bytes come from map slot 0xa
(`+0x2c2` → LT, logical **0x400**) and slot 0xc (`+0x2c4` → RT, logical **0x800**). Map slot pairs
`+0x2c8/0x2c9`, `+0x2ca/0x2cb`, `+0x2cc/0x2cd`, `+0x2ce/0x2cf` are Ly±, Lx∓, Ry±, Rx∓.

**Source codes** (map bytes): `0xff` unbound; XInput: 0 LX, 4 LY, **8 = bLeftTrigger**, 0xc RX,
0x10 RY, **0x14 = bRightTrigger** (`FUN_00f44260`: trigger byte × 0x80 → 0..32640; bit 7 of the code
= negative direction); 0x31..0x3e → `wButtons` bit (code−0x31, +2 above 0x3a). DirectInput
(`FUN_00f44330`/`FUN_00f441b0`): 0/4/8/0xc/0x10/0x14 = lX/lY/lZ/lRx/lRy/lRz, 0x20..0x2c POV hats
(digital ranges 9000/27000/17999 centi-degrees), 0x30..0x4f = rgbButtons (pressed if byte > 0x20).

**Threshold logic (the answer for LT/RT):**

- XInput poll `FUN_00f44b70(pad)` (stdcall): per logical slot, threshold = **0x80 if code is 0x08
  or 0x14 (LT/RT)**, 8 for button codes 0x30–0x4f, else 0x3fff (half-stick). A slot is pressed if
  its digital bit is set or `analog > threshold`. With trigger × 0x80 scaling, **LT/RT register as a
  digital press at raw byte ≥ 2** (≈0.8 %), i.e. essentially no deadzone. `Pad.LT/RT` = raw byte
  (`value >> 7`), or 0x80 if only a digital source is mapped.
- DirectInput poll `FUN_00f44800(pad)`: threshold 0x3fff for axis codes ≤ 0x14, 0x56 for higher
  codes, 8 for buttons; LT/RT bytes come from `FUN_00f44260 >> 7`, or 0xff if digital.
- Both then compute `Old = On; On = new; Chg = new^old; Trg = Chg&new; Rel = Chg&~new; Rep = 0`
  and call `FUN_00f44120` (repeat).
- **`cPad::update` 0x00d9cd00**: `mTriggerL = LT * (1/255)` (`DAT_01528a9c` = 0.0039216),
  same for R; **if < 0.30 (`DAT_015985b0`) → 0.0; if > 0.95 (`DAT_01556648`) → clamped to 0.95**.
  Button bits are fetched from the input manager and the five bits `0x400, 0x800, 0x100, 0x200,
  0x8000` are remapped through a key-config table (masks `0x178db9c..0x178dbac`, selector indices
  `0x178dbb0..0x178dbc0` into `0x178db84 = [0x400,0x800,0x100,0x200,0x8000,0]`; default identity)
  with `On & 0xff70ff | remapped`. Then `Old/On/Trg(+0x34)=~old&new/Rel(+0x38)=~new&old`.
  Hold-repeat bits use timers `10.0` (`DAT_016b22ac`) first / `6.0` (`DAT_01734768`) next.

So, natively: **Aim/Fire actions use the digital LT/RT bits (0x400/0x800) which trip at raw
trigger ≥ 2**, while the analog `mTriggerL/R` float has a 0.30 deadzone and 0.95 ceiling. For a 1:1
port: treat a trigger as "pressed" at ≥ 2/255 for button logic, and expose an analog value with
`v<0.30 → 0`, `min(v, 0.95)`. The viewer implements this threshold and analog curve in
`examples/play.rs`; the bits are consumed by `uPlIntel` (next section): 0x400 = Aim,
0x800 = Fire, traced end-to-end into action requests.

## Pad → action requests: `uPlIntel` command builder (BH6.exe, Ghidra sweep 2) **[C] [STATIC ANALYSIS ONLY]**

Player control is a three-stage pipeline, run once per frame per player:

1. **Command build** — `uPlIntel` (DTI 0x017ece44 ← `uIntel` 0x017e6630 ← `cUnit`; size 0xfa0,
   vtable 0x015ccdc0; +0x40 owner `uPlayer*`). Its command sub-object at `uPlIntel+0x480` holds
   `req[1024]` bytes at cmd+0x4 (indexed **by action table index**) and a previous-frame copy at
   cmd+0x404. So `uPlIntel+0x484+idx` = "player wants action idx this frame". Builder
   `FUN_00ac1c00(cmd, player)` (thiscall; called from uPlIntel vt+0xac/+0xb0 = 0xac8610/0xac8650 via
   `lea ecx,[esi+0x480]`) starts with `prev = req; memset(req, 0, 0x400)` and then sets bytes from
   the pad. The `cPad` is embedded at cmd+0x860 (= uPlIntel+0xce0) and updated by `FUN_00d9cd00`;
   `On = cPad+0x2c`, `Trg = cPad+0x34`.
2. **Request eligibility gate** — guarded writes (inlined or helper
   `FUN_00ab6ee0(cmd, player, idx)`) use the per-action parameter table:
   `if ((FUN_00a447b0(idx) & 0x10) || player->vt[0x1f0]() >= FUN_00a44780(idx)) req[idx] = 1;`
   Both access `DAT_017d0468+0x1b8 + idx*0xc`; `FUN_00a44780` returns its low nibble and
   `FUN_00a447b0` its `0xf0` bits. Treat the low nibble as a shared action gate value, not a
   separately established request-priority field: `FUN_00a45ef0` also uses it as its stamina threshold.
3. **Per-action evaluator** — uPlIntel vt+0xb8 = `FUN_00ab7310` reads the **current** action index
   `player+0xf58` (cActionManager `player+0xf3c`, +0x1c) and calls
   `evaluator[idx](this, player)` from table **`0x01769db8[717]`** (NULL = no input handling, e.g.
   idx 6 run). Each evaluator reads `req[...]` and calls a cdecl request function
   (`fn(player, playerIdx, flags…)`) that resolves the context-specific table index and calls
   `uPlayer::requestAction` (vt+0xb8 = `FUN_00a45ef0`) → `cActionManager::setAction` 0x00d02c80.

### Hold timers and the Aim/Fire logic in `FUN_00ac1c00` [STATIC ANALYSIS ONLY]

Per-bit hold timers accumulate `dt` while the On bit is set, else reset to 0: cmd+0xa8c (0x10),
+0xa90 (0x40), +0xa94 (0x80), +0xa98 (0x20), **+0xa9c Aim (0x400)**, **+0xaa0 Fire (0x800)**.

| pad state | requests (action idx) |
|---|---|
| Aim held (`On & 0x400`) | 0x21 ready_begin (33), 0x22 ready_loop (34); in cover 0xaa/0xab/0xac (170–172), sliding 0x19c, 0xb2, tablet 0x39 |
| Aim held **and** Fire held (`On & 0x800`) | 0x24 weapon_fire (36) (prone branch at 0xac5c09) |
| Aim **not** held, Fire pressed (`Trg & 0x800`) | **0x17d = 381 `attack_ex` (melee)** — there is no un-aimed hipfire |
| Aim held + `Trg & 0x800`, quick-shot gate ok | 0x33 (51) |
| `0 < t_aim ≤ w && 0 < t_fire ≤ w` (both pressed within the window) | 0x32 (50) quick shot |

Quick-shot window `w = 0.30 s` (`DAT_015985b0`), or `0.15 s` (`DAT_01520ca8`) for weapon kind
0x100 (melee/bare) and 0x118–0x11a. I.e. **quick shot = LT + RT pressed together (within 0.3 s)**,
not "RT without LT". Weapon-kind specific branches also set `player+0x4e78 |= 0x800` and request
0x10b/0x10c via `ab6ee0` once a hold timer exceeds `param+0x68`.

**Quick-shot gate / target select `FUN_00ac0340(cmd, player)`** returns 1 when allowed:

- current action ∈ melee `attack_ex` set {0x55,0x56,0x15f,0x169,0x172,0x175,0x176,0x17a,0x17d,
  0x17f,0x185,0x186,0x193–0x19a} → always (chain from melee);
- kind 0x101/0x102/0x10d/0x128: only if current = 0x21 (ready_begin); kind 0x103 also inside the
  45–51 chain when the per-slot weapon mode byte `FUN_00a628e0()==1` (sweep-3 correction: not a combo window) (idx 0x30 needs ammo ≥ 2);
- kinds 0x104–0x10c, 0x10e, 0x10f, 0x111, 0x117: current 0x21 or 0x32/0x33; 0x110 not during combo
  window; 0x118–0x11a always (no targeting); kind 0x100: current 0x21/0x13d/0x151–0x159.
- Target scan: enemy list `DAT_017cf40c` (+0x30 count, +0x3c array), dist² ≤ **360000 (600 units)**
  (`DAT_0153cc5c`), "near" ≤ **202500 (450 units)** (`DAT_0153cc54`); angle class 0 if
  `|Δyaw·57.2958| < 25°` (`DAT_01513c60`), else 1; class 2 if enemy vt+0x1c0 (downed). Max 10
  candidates; best → cmd+0xae8 (actor) / +0xaec (dist²) / +0xaf0 (class), second → +0xaf4..+0xafc
  (swapped if closer in yaw). Versus mode (`DAT_017cf454+0xac == 0x32`) also scans other players
  (different team byte +0x4e95).

### Evaluators that act on the requests (table `0x01769db8`)

| idx | action | evaluator | behaviour |
|---|---|---|---|
| 0,1,4,5,11,21–23 | wait / walk / back … | `ab74e0`, `ab7550`, `ab7590`, `ab7620`, `ab7680`, `ab76d0` → common `FUN_00ab5a30` | `req[0x32] && ammo>0` → quick shot `FUN_00a6de60`; `req[0x21] && !(player+0x4e68 bit2)` → `FUN_00a59740` ready aim (→ 33, or 0x1ee/0x1f6 in special stages); `req[0x25]` → reload |
| 8 | dash | `ab0e30` | |
| 33 | weapon_ready_begin | `abd1d0` | bit29 + `req[0x32]` → quick shot; `req[0x22]==0` (aim released) → `FUN_00a47ae0` → 35 ready_end (or 0x1f8); `req[0x24]` → try fire `FUN_00ab9fd0(player,0,1)`; `req[0x25]` → reload `FUN_00a59870` |
| 34 | weapon_ready_loop | `abd540` | same pattern as 33 |
| 35 | ready_end | `ab11b0` | |
| 36 | weapon_fire | `ab78e0` | |
| 37 | reload | `ab8250` | |
| 45–51 | quick_shot | `ab8450` | chains |
| 85/86 | cover_wall | `abe2c0` | |
| 381 | attack_ex (Fire without Aim) | `abdec0` (raw code pointer; no Ghidra function boundary) | See melee combo tree below |
| 382+ | attack_ex variants | Varies by row; see `ACTION_TABLE.md` and melee combo tree | |
| 415 | sliding_turn | `abfb20` | |

Request functions (all `cdecl(player, playerIdx = player+0x4e88 byte, …)`; `FUN_00590b00(idx)` →
player): try fire `FUN_00ab9fd0` (melee kind 0x100 → `a48000`; 0x126 → `a47f20`; ammo
`FUN_00a52240()>0` → fire request `FUN_00a67f00`; else auto-reload `FUN_00a59870`; else dry fire
`FUN_00ab6ce0`), quick shot `FUN_00a6de60`, ready aim `FUN_00a59740`, ready end `FUN_00a47ae0`.
Index resolution by cover/prone state is in WEAPONS.md "Context → fire/reload action index".

**Port summary:** LT held → 33 → 34 loop; LT+RT held → 36; RT alone → melee 381; LT and RT
pressed within 0.30 s of each other (from 33/locomotion with a valid target state) → quick shot 50
→ per-kind 45–51 chain; LT released in 33/34 → 35.

## Sweep 3: `player+0x4e68` posture word, quick shot gate, stamina (BH6.exe) [STATIC ANALYSIS ONLY]

`player+0x4e68 / +0x4e6c / +0x4e70` are per-action state words, zeroed on every action init by
uPlayer vt+0x1cc `FUN_00a75530` resetActionState (also +0x3b10 regen = cPlActParam[idx]) and then
rebuilt: `FUN_00a55db0(player, tableFlags, b)` maps action-table flags → bits (0x4→0x1000,
0x8→0x2000, 0x40→0x80000, 0x1→0x4000, 0x2→0x8000, 0x800→0x10000, 0x10→0x10); setters
`FUN_00a45ec0` (|= +0x4e68), `FUN_00a45ed0` (+0x4e6c), `FUN_00a45ee0` (+0x4e70); `FUN_00a451a0`
clears bits 12–16; common init helper `FUN_00dad0e0`.
**+0x4e6c bit24** (byte `+0x4e6f` bit0) = upper locomotion pair uses bare `BhA`/`BhB` (slots 8/9);
only writer `FUN_00dbf870` (action vtable 0x16b2e4c) when weapon kind `FUN_00a44340` ∈ 0x101–0x103
and action subtype `+0x10` ∉ {0x1d,0x1e}. Consumers `FUN_00a4a420` / `FUN_00a5ce50`
(ANIMATION_FORMAT.md §7.11).

| bit | meaning / set by |
|---|---|
| 0x2 | vehicle / death (`FUN_00a542b0`) |
| 0x4 | upper body busy (ready, weapon change, grenade, tablet…) — blocks ready-aim |
| 0x8 | walk/dash/climb/fire/ready_end |
| 0x10 | low posture / downed (prone, lying, creeping, damage) — target "downed" test |
| 0x20 | weapon change, reload, damage, creeping |
| 0x40 | fire, ready loop/end, tame loop |
| 0x200 | last_shooting_* |
| 0x400 | grabbed by enemy (cEm*Catch *_PL actions; blocks health regen) |
| 0x800 | traversal (dash, fence, jumps) — melee resolver: dash → TACKLE |
| 0x1000/0x2000/0x4000/0x8000/0x10000 | cover/table flags (via `FUN_00a55db0`) |
| 0x20000/0x40000 | dmg_contact_* |
| 0x80000 | table flag 0x40 |
| 0x200000 | uPlayer vt+0x94 when +0x4f48 ≥ 0.30 |
| 0x400000/0x800000 | attack_ex / traversal / coop |
| 0x2000000 | rail/ladder/fall events |
| 0x4000000 | `FUN_00dad0e0` |
| 0x8000000 | coop Sm events |
| 0x10000000 | **motion finished** (base update `FUN_00da4650`) |
| 0x20000000 | quick shot from ready allowed |
| 0x40000000 | buttobi / damage lying |

Cover fire: cover_wall_weapon_ready (170, flags 0x1808) sets 0x2000/0x10000 → fire request → 174.

**Quick shot gate `FUN_00ac0340`** (re-verified): returns 1 for kinds 0x118–0x11a; otherwise scans
targets within 600 units (360000 squared; 450 → 202500) and a 25° cone, keeps the second-best by
yaw, versus scan skips players in grab/death actions; player team byte +0x4e95; downed = +0x4e68
bit4. LT+RT windows: 0.30 s (`DAT_015985b0`) and 0.15 s (`DAT_01520ca8`) hold timers in
`FUN_00ac1c00`.

**Stamina gate:** requests use uPlayer vt+0xb8 `FUN_00a45ef0`; when its virtual vt+0xe8 check is
true, it refuses if usable segments < the cost nibble of `cPlActParam[idx]`; any accepted request
charges unless flag 0x20 defers it. Usable segments = (stamina − 300)/100; exhausted (vt+0x1f0 < 1) sets +0x2a08 bit3
(also selects the `InA` upper bank, slot 7, §7.11 of ANIMATION_FORMAT.md) → the melee path is
associated with action 391 (“NO STAMINA”). Sweep 17 corrected Sweep 16: 391's `0xA` is the action-
table variant/tflags value, not its `cPlActParam` cost; static init `0x014beab0` stores 0 for 391, so
it is free and always passes. Its producer is `FUN_00a57d90` (exhausted-bit melee path, see Sweep 17). Health (not
stamina): +0xf10 HP, 150 per block, regen `FUN_00a53480`.

## Sweep 4: action table, cover-ready evaluators, stamina costs (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**

**Full action table → ACTION_TABLE.md** (all 717 indices: `cPlAction_*` class, table flags, uPlIntel
evaluator, stamina cost flags, per-action rate). Class names were resolved from the runtime-initialised
DTIs at `0x0176ab90` by finding each DTI's static constructor (`push "<name>"` + `mov ecx, DTI`).
Evaluators are `0x01769db8[idx]`, `this` = uPlIntel, request byte for action idx = uPlIntel+0x484+idx.

**`FUN_00a451a0` callers (cover bit 12–16 clear) attributed.** Both are uPlIntel evaluators:

| evaluator | actions (table flags) | logic |
|---|---|---|
| `FUN_00ab2890` | 89 `pl_act_cover_wall_end_to_ready` (0x4), 186 (0x44) | motion not finished → `FUN_00a45da0` + `FUN_00a57ae0` (keep cover pose); held item busy (`FUN_00a443e0()==1`: +0x46c8 vt+0x1c4, map action state ∈ {0x2000,0x4000} `FUN_00cc7360`) → `FUN_00a47840` request action 1; else charge held (+0x4e74 bit5) → `a451a0` + `FUN_00a47c30`; else `FUN_00a47a50` |
| `0x00ab2950` (no Ghidra function) | 170 `cover_wall_weapon_ready_begin` (0x1808), 259 (0x1848) | req[420] go_lying_down 0x2 → `FUN_00a48ca0(player, a45d60(0x20000))`; req[421]/[422] → `FUN_00a48d80` flags 4/8; then the same finished/charge/ready split as above |

`FUN_00a47c30(_, pidx, coverFlags)` picks the **weapon_tame (charge) loop** by cover flags: 0x10 → 308;
0x40: 0x800 → 305, 1/2 → 298; 4: 1/2 → 276; 8: 0x800 → 289, 1/2 → 282; none → 273.
`FUN_00a47a50` → ready loop 34 (stage 0x226 → 495, stage 0x227 with +0x4e84 ≥ 0 → 503 bike ready).
`FUN_00a47840` = `FUN_00590b00(pidx)` → vt+0xb8(1, 0, 0, −1, 0). Cover action names: 85 begin, 86/87
loop, 88 end, 89 end_to_ready, 90/91 hand_type_change, 92/93 walk, 96/97 peeping, 98–103 weapon ready
begin/loop/end, 104/105 fire; 127–175 group-B mirror; 182–219 alt set (0x44), 220–264 alt (0x48);
265 lying_down_to_cover, 266 sliding_to_cover, 419–422 go_lying_down.

**Stamina (corrects sweep 3; live Ghidra resweep 2026-10-14).** Cost flag 0x20 means deferred charge,
not "free". `FUN_00a500a0` checks current action `player+0xf58` (except sentinel `0x80000000`) and
bit21 at `player+0x4e68`; it reads cPlActParam flags only for indices `< 0x2c1` (705 entries). Without
0x20 it sets bit21 immediately (request-time charging, if any, is handled by `FUN_00a45ef0`); with 0x20
it waits until `player+0x4f48 >= 0.30 s`, consumes `FUN_00a44780(idx)` segments, then sets bit21.
Thus bit21 marks cost processing complete; it does not prove this helper deducted stamina. Opening
melee 381 costs 0, follow-ups 1; quick shot 1 (immediate). Max stamina 500 (skills 600/700/1000).
`rPlParam` is not shipped; values are compiled into BH6.exe. Details: WEAPONS.md "Sweep 4".

The same helper clears `player+0x2a08` bits 0 and 17 on entry; meanings and call cadence are unresolved.

**Implementation notes (Bevy port).** Native priority: the uPlIntel evaluator of the *current* action
decides transitions every frame from the request bytes; port this as `match current_action {…}` over
a request bitset rather than a global priority list. Melee 381 vs quick shot vs aimed fire:
RT alone → 381 (free) and RT once layer-2 frame ≥ **52** (evaluator `0xabdec0`, inside the event
bit-17 window 50–87) → 382 (1 segment, deferred; full tree in "Sweep 12");
LT+RT within 0.30 s and a target in the `FUN_00ac0340` cone → quick shot 45/50 (1 segment, refused
when fewer than 1 usable segment); LT held + RT → 36 (free). Hit volumes come from motion events
(ANIMATION_FORMAT.md §7.7).

## Sweep 5: per-action "rate" field, melee homing (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**
- **CORRECTED 2026-10-18 (trace exhausted-upper 20261018-112037):** the f32 *is* read: `FUN_00a75530` resetActionState loads `[0x17d0468] + (idx*3+0x6f)*4` (the cPlParam copy of the entry's f32) into `+0x3b10` on every action init (0 for idx ≥ 0x2c1). Traced `+0x3b10`: action 1 = 33.333, 4 = 16.667, 8 = 0, 381 = 0, exactly the table column; measured regen = 2.0 × `+0x3b10` per second (mode mult 2.0). The sweep-5 scan missed this read because it goes through `[0x17d0468]`, not sPlayer+0x1b8. Superseded original text: **The cPlActParam f32 (ACTION_TABLE.md "regen") has no runtime reader.** Exhaustive scan of
  `/tmp/re6/all.asm`: every `idx*0xc` access to sPlayer+0x1b8 reads only the flags dword (0xa44794,
  0xa447cc, 0xa45f21/3d/8d/a8, 0xa500e7); no load of +0x1bc/+0x1c0, no `lea` of an entry, no indexed
  read via cPlParam (+0x168) or rPlParam (+0x1dc). Stamina regen `FUN_00a63c50` = dt × player+0x3b10
  × mode mult (sPlayer+0x174 = 2.0 for modes 0x1e/0x28/0x32, +0x178 = 2.6 for 0x50) × skill 0x50 cover
  mult; +0x3b10 is written with literal constants inside individual actions (100, 50, 200, −10, −50,
  −100, 0.5, 1, 2…). **Conclusion:** the table f32 is dead/tool-side data (likely the designer's regen
  spec that was compiled into the actions as constants). Hypothesis "stamina regen rate" is plausible
  by value (100/3, 100/6, 100/12 units/s) but **refuted as a runtime input**.
- `FUN_00a45ef0` (requestAction stamina gate): flags&0x10 → skip; cost nibble × 100 vs vt+0x1f0
  current; else vt+0x1ec(cost) consume immediately unless 0x20 (deferred, see sweep 4).
- **Melee homing:** motion coll-0 bit 18 → `FUN_00dbdba0` turns player yaw toward the lock target at
  `clipHeader+0x24` deg/s (see ANIMATION_FORMAT.md §7.8).

### Bevy Port Notes — rate value
- (Superseded 2026-10-18: drive `+0x3b10` from the table f32; viewer `stamina_regen_3b10`.) Old note: Do **not** drive stamina from the table f32. Use a per-action `regen_mult` set on action enter
  (default 1.0 idle-ish, 0 during melee/sprint, negative for drain actions) × base regen × mode mult,
  matching the native +0x3b10 constant writes; the table values can seed those defaults if desired.

## Sweep 6: player incoming damage, hit reactions, invulnerability **[C] [STATIC ANALYSIS ONLY]**
Mirror of the enemy path (WEAPONS.md "Sweep 5"): attackers write the damage-info struct at
**player+0x24a0** (cHit +0xf90 → +0x1510; +4 dmg, +0x10 Attr0, +0x14 Attr1, +0x28 attacker model,
+0x2c attacker class, +0x40 pos, +0x50 dir, +0x60 geo id, +0x64 shape; hit flag +0x24bc). uPlPlayer
vtable 0x15aff50 (base 0x15ab678).

1. **Per-frame** vt+0x1c0 `FUN_00aca330`: forced death if +0x45e0 == 1 && HP > 0 → action 692; else
   if vt+0x1dc **canReceive `FUN_00a62b10`** → vt+0x1d4 **processHit `FUN_00acc1a0`**(hit or NULL).
   `FUN_005e64d0` later snapshots the hit for net sync; `FUN_005e6370` is the generic uCharacter
   "last hit" snapshot (+0x2ac0 flag, +0x2ac4 dmg, **+0x2ac8 Attr0**, +0x2acc Attr1, +0x2ad0 Attr2,
   +0x2ae0 pos, +0x2af0 dir, +0x2b00 geo, +0x2b04 shape, +0x2b08 attacker class, +0x2b0c model).
2. **canReceive** rejects: HP (+0xf10 i16) ≤ 0; +0x4e68 bit1; **+0x2a08 bit14 (no-damage)**; +0x3ab8
   == 1; +0x29d1 == 1; **+0x3ab4 > 0 (invincibility timer)**; cHit `FUN_00d73710(2)`; current action
   0x238 / 0x23c–0x23f. With no hit (or Attr0 bit19 = no-reaction hit): lying + +0x4f80 → 594, else
   enemy body-contact push actions 663/664/665/666 by move state (cover → 667), water 548.
   **Super armor** (hit ignored unless Attr1 bit8 "unblockable"): +0x4e6c bit14, +0x4e80 bit4,
   global `FUN_00592380(playerIdx)`, +0x2a08 bit17; damage_stage 634 / die_stage 694 likewise.
   Friendly-fire / co-op filters on attacker DTI (player 0x17e6b60, enemy 0x17e4f7c).
3. **Invincibility timer +0x3ab4** (float s): set by applyDamage flag 8 (`0xa633bc`) or vt+0x1e0
   (`0xa63491`), decremented by dt in update (`0xace737`), zeroed on action reset (`0xa75068`);
   `FUN_00a445a0` isInvincible = timer > 0 or (+0x2499 && cHit state 2).
4. **processHit `FUN_00acc1a0`**: NULL hit → 581; dmg = hit+4; regen delay +0x3ac8 = table 0x178e574
   [min(level,11)] = {2,2.5,3,3.5,4,5,6,7,8,9,9.5,10} s; mode scales (0x1e/0x50); **Attr0 bit0 =
   light hit** → +0x4e74 |= 0x200 and additive flinch `FUN_00acb0f0(dir)` (|yaw to hit dir| > 90° →
   back): two alternating additive slots per side (front +0x51d0/+0x51dc toggled by +0x51cc, back
   +0x51e8/+0x51f4 toggled by +0x51c8; slot = {active=1, time=[0x176aa7c], weight=1.0}); while
   dying (HP ≤ 1) light hits drain +0x3aec instead (unless Attr1 bit5). Reaction = vt+0x1d8
   `FUN_00acc690`(hit, &maxHP, &out) → applyDamage vt+0x1e4(dmg,0,0,1,1,1) → requestAction(reaction).
5. **applyDamage `0xa63570`** (dmg, flags, invulnTime, force, ?, noStats): flags 8 → set +0x3ab4;
   flags 0x10 → +0x3af8 pool; HP -= **block-quantised damage `FUN_00a53050`**: scaled =
   `FUN_00592e50(idx, dmg × difficulty)`; if `FUN_00d70330()` and raw ≥ 150 → at least 150; if HP is
   not on a 150 boundary (r = HP % 150 ≠ 0): scaled ≥ 150 → (scaled/150)·150 − 150 + r, else min
   (scaled, r) — **a hit < 150 never crosses into the next health block**. flags 2 & HP ≤ 0 → dead;
   flags 1 & HP ≤ 1 → dying; HP ≤ 1 → +0x3aac = −1 (dying timer). Versus mode 0x46 kind 0x700 var 2
   bypasses the quantiser.
6. **DoT `FUN_00a63760`** (poison/burn: period +0x3ae0, dmg +0x3ae4, type +0x3ae8; second channel
   +0x3acc): tick → vt+0x1e4; HP < 1 → 692 (601 lying); crossing a block → 582 (lying 0x248).
7. **Reaction select `FUN_00acc690`** (player+0x4e68 bit4 lying, bit5 prone; HP < 2 dying). Priority:
   - Attr0 bit8 lethal → dying 581/583 or die 693/601; Attr0 bit26+bit7 → none;
   - stage / special overrides (+0x4e6c bit11/12 → 630/694/634; stage ids; grab types via
     `FUN_00a45d90` → 583/600/649 griping …);
   - death: HP → 0 → 692 (+Attr0 bit12 → 693), lying 601/606; first time dying → 583 (lying 600),
     Attr0 bit10+bit6 → 652 sticking (drops weapon);
   - attacker-specific (em id `FUN_004805e0`): em1000/1100/1200/1400 + Attr1 bit24 → 642/581 by
     front/back; em7000–7500 Attr1 bits 28/26/27/24/25 → damage_ex 641/639/640/637/638 front (−0x3c..
     −0x38 back); em6300 bit27 → 636; em5500 → 635;
   - generic Attr0: bit12 → buttobi 580/581 (bit5 → 628 spin); bit16 → 579; bit10 → bit5 643 (em3300
     grab) / bit6 652; bit7|bit24 → **damage_upper 607**; bit25 → 611 ice; bit27 → 608; bit28 → 609;
     bit26 → 673 front / 613/612 back; bit17 block lost → 582; bit20 → 679/677; bit14 → 581
     knockdown; **light (bit0) + block lost → 582**; light in cover → none; standing bit18 → stumble
     670/671/672; bit6 → reaction_upper 680–685 (by cover/peek); bit5 → 674; non-light → **577**
     (578 with bit6); light → none (additive flinch only). Lying → 594 (or 0x248), prone 603/604;
     lying variants add +7/+14 to the damage_upper family (0x266–0x271).
8. **No guard/block action exists** in the player action table — protection comes from the
   invincibility timer, super-armor bits and evasive actions (go_any_down 668/669, sliding,
   counters/attack_ex).

### Bevy Port Notes — player hit reactions
- Hurt pipeline per frame: `if hp<=0 || no_damage || invuln_timer>0 || in_uninterruptible_action → skip`;
  super-armor flags ignore non-`unblockable` hits.
- HP in 150-point blocks: quantise damage so a sub-150 hit stops at the block boundary; start regen
  delay from the level table; dying state at HP ≤ 1 with its own pool.
- `Attr0 bit0` light hit → additive flinch layer (front/back by 90° yaw test), no action change unless
  it emptied a block (→ 582).
- Otherwise map attack attribute bits to reaction families (upper 607, ice 611, knockback 580/581,
  spin 628, stumble 670–672, generic 577/578, lying 594, death 692/601); front/back by yaw cone.
- After a reaction set a short invuln timer when the attacker passes flag 8.

#### Sweep 7 cross-reference — enemy reaction semantics and mode IDs
- Enemy reactions share the hit snapshot layout, but not the player's super-armor rules: enemy selector
  input Attr0 bit19 means **no flinch/action reaction**, while player armor gates live in player posture
  flags and permit Attr1 bit8 unblockable hits. Enemy family selectors and their local ActionIds are in
  ANIMATION_FORMAT.md §7.9; `None` suppresses the action change, not damage.
- The mode-cycle additions are in WEAPONS.md “Bevy Port Notes — weapon mode swap”: confirmed asset
  identity is kind 0x117 → `uWp1100` Bow; kind 0x116 is counted as two-mode but has no case in
  `FUN_00a74270`, so the port should not expose a cycle until its behavior is identified.

### Bevy Port Notes — input and action requests (priorities 1–2)
- `examples/play.rs::combat_input` is the device adapter: it records held/analog state, applies the
  2/255 digital trigger threshold and 0.30/0.95 analog curve from `ActionTable`, then emits
  `ActionRequest` events. It does not start animations. Aim begin/end, aimed fire, quick shot and
  melee 381 are semantic requests; held fire can re-request after the current one-shot returns to aim.
- `src/combat.rs` defines `ActionId`, Bevy `ActionRequest`, the data-driven `ActionCatalog`, and the
  `PlayerAction` component. The manager keeps the highest-priority pending request and uses each
  action's one-shot/looping and interrupt policy; animation cursors and transitions remain owned by
  `Player.upper` / `player_move`. `ActionTable::register_action` binds script/content-defined IDs,
  priorities, and animation variants without adding ID branches to input/playback systems.
- Quick shot requires both trigger timestamps within the configurable ≤0.30 s window and a candidate
  tagged `QuickShotTarget` within the configurable 600-unit scan range. Candidates are ranked by the
  25° front-cone class/downed state, then distance, and capped at 10; out-of-cone candidates remain a
  lower-priority class rather than being rejected. The combo restarts after the trigger window expires.
  No real target actors are spawned/tagged yet; `QUICKSHOT_TEST_TARGET=1` spawns an invisible test
  target, otherwise quick-shot requests fall back to aimed fire. The current eligibility subset allows
  manager states 33/34, quick-shot chain, or melee; exact weapon-kind state exceptions and targetless
  kinds 0x118–0x11a from `FUN_00ac0340` remain to be wired.
- The current table maps known action indices 33–36, 381 and 45–51 to upper/motion bindings. Melee
  381 pairs AcA block 0 (89-frame root/leg clip) on layer 0 with block 1 on layer 2 and holds the
  lower gait until the kick completes; this fixes the stationary-leg pose caused by the former
  upper-only route. Aim edges now cancel a queued opposite edge: 33 (ready begin) and 35 (ready end)
  are both priority 10, and `PlayerAction::queue` otherwise preserves the first equal-priority pending
  request. On release, the viewer cancels pending 33 and only requests 35 if ready is already
  active/raised; otherwise a deferred 33 could start after release and restore the ready loop.
  Native `FUN_00abd1d0` gates 33→34 on layer-2 frame 16 and
  `+0x4e78` bit 14; the stale queue was a viewer-side latch, not evidence of an extra native latch bit.
  The 0.15 s weapon-class exceptions from the native path are not yet mapped; data default is 0.30 s.
  Weapon-mode switching (#3), animation-event hitboxes (#4), and damage/reactions (#5) remain the
  next requested implementation phases after this input/action slice is validated.


## Sweep 9: intent byte and right-stick look-bias (BH6.exe) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** `player_move` calls `locomotion_intent(0, stick, action, false)` to select gait, and `locomotion_move_angle` applies `dash_move_angle` while sprinting (`re6_archive/examples/play.rs`). This wires the simplified helpers into movement, but not the native `FUN_00ac1c00` pad snapshot, option getters, native pad latch, or co-op replication; the viewer synthesizes stick/action state and does not claim native input parity.

### Left/right stick → `+0x4e78`, `+0x4e98`, `+0x4f40`, `+0x4f44` (`FUN_00ac1c00`)

After `cPad::update` (`cmd+0x860`, call @ 0xac1efc) the builder snapshots the cPad floats:
`cmd+0xa24` StickDirL, `+0xa28` StickDirR, `+0xa2c` StickPowL, `+0xa30` StickPowR, `+0xa34`/`+0xa38`
mTriggerL/R (also copied to `cmd+0x840/0x844`), `+0xa48/+0xa4c` StickAbsDir/PowL, `cmd+0x88c` On,
`cmd+0x894` Trg. Angles are degrees, 0 = up, + = right (matches the reflection maths below).

**Input latch** (@ 0xac1fc3): if `cmd+0xae4 == 1` then, with `cmd+0xae5` set, the latched button
words `cmd+0xadc/0xae0` are OR-ed into On/Trg; otherwise, if live StickPowL, LT, RT, On and Trg
are all zero (the right stick is *not* tested), the latched StickDirL/PowL/DirR/PowR
(`cmd+0xac4..0xad0`) and buttons replace the live pad for this frame; any live input instead calls
`FUN_00ab6ba0` (latch release). The latch is a scripted pad-macro player — see "Sweep 10" below. Button bit 0x2
aliases 0x4000 in both On and Trg.

**Right stick (look)** — pad: `dirR = StickDirR`, `powR = StickPowR`; keyboard/mouse port
(`FUN_00455770`, and not `cmd+0x804`, menu bit 23 of `DAT_0186e1b4+0x10464`, `+0x4e80` bit 11,
`FUN_00a5ddd0`, …): mouse vector from `FUN_00457d00` → `dirR = −atan2(..)·57.2958`, `powR = |v|`.
If `powR ≥ cfg+0x154` (minimum active-power gate; `FUN_00d9bec0` separately zeros power ≤0.3) or (KB/M and `powR > 0`):

| target | value | option getters (`DAT_017cf454`, per player i: `+i*0x90`) |
|---|---|---|
| `player+0x4f40` | `dirR`, `−dirR` if CamReverseLR; then if CamReverseUD: `d≥0 ? 180−d : −180−d` | `FUN_00554290` `+0x130`, `FUN_00554250` `+0x12c` |
| `player+0x4f44` | flags = AimReverseUD·1 + AimReverseLR·2: 0 `d`, 1 `−wrap(d+180)`, 2 `−d`, 3 `wrap(d+180)` | `FUN_00554310` `+0x138`, `FUN_00554350` `+0x13c` |
| `+0x4e78` | `|= 0x20000` (right stick active) | |

Option record layout (`mTempData.mOption`, property list @ 0xe46040, base = getter offset − 0xec):
`+0x40 mCamReverseUD`, `+0x44 mCamReverseLR`, `+0x48 mCamSpeed`, `+0x4c mAimReverseUD`,
`+0x50 mAimReverseLR`, `+0x54 mAimSpeed`, `+0x58 mAimDirection`, `+0x5c mDashCamReset` (getters
`FUN_00554250/290/2d0/310/350/390/3d0` read `+0x12c..+0x144`; mapping by contiguous order **[I]**).
`mAimDirection` (`FUN_005543d0`) == 1 sets `+0x4e78 |= 0x20` unless `player+0x3324` partner object
has `+0x2fdc` bit 0.

**Left stick (move)**: `StickPowL ≥ cfg+0x154` → `player+0x4e98 = StickDirL`, `+0x4e78 |= 1`.
**Dash look-bias** (@ 0xac2869): if `player+0xf58 == 8` (dash) and `30° ≤ |d_look| ≤ 150°`
(`DAT_015105c0` / `DAT_01511c10`, `d_look` = the `+0x4f40` value above; below the right-stick dead zone it is the raw
`StickDirR` with no inversion), `+0x4e98 = wrap(clamp(StickDirL + d_look, −179°, 179°))` (`DAT_0159a650` / `DAT_015163a8`).
The look-bias reaches dash yaw through the lean rate (see "Locomotion yaw and turn starts"); it is
why the right stick steers a sprint while the camera swings.

Later `+0x4e78` bits in the same function (@ 0xac7f6b–0xac82a4): `&= ~0x100000` on `+0x4e84`
bit 9; `0x100` if an unidentified builder local is set; **`0x200` when `req[0x24]` (weapon_fire) is set**
(and `Trg & 0x800` → `cmd+0xaa9 = 1`); `|= 2` / `|= 4` on stick power ≥ `cfg+0x154` / run
magnitude ≥ `cfg+0x64`; `|= 8` when `FUN_00a4a900()` (bit 1/2 cleared again when not bit 8,
`!FUN_00a4a6a0(0)` and mode 2); `0x80` when bit-0x4000 input is held and the stick is below the dead zone (or a
20° `DAT_0154a67c` gate fails, excluding actions 8/9/10/0x15/0x1bf, with `FUN_00a4a980`), cleared
again by bit 3 outside mode 2; on the `On & 0x100` branch `&= ~0x80, |= 0x400` (requests 0x1b
unless `FUN_00a4ab50` or versus) then `&= ~0xc` and `|= 2` again on stick; `0x4000` whenever any of `req[4,8,9,0xa,0x15,0x21,0x25,
0x26,0x38]` was requested (`cmd+8/0xc/0xd/0xe/0x19/0x25/0x29/0x2a/0x3c`) = "non-locomotion
request pending".

### Intent byte `FUN_00a57580` and co-op replication

See ANIMATION_FORMAT.md §7.13 for the decompiled classifier. Port rule: derive the FSM intent from
`(posture +0x4e68, stick +0x4e78 bits 1/2, action +0xf58, +0x4e74 bit 0)` only:
0x1f cover/hang → 0x1a/0x1c(+1 stick) special → 5 release (action 5/0xb) → 0x10 dash (action 8)
→ 6 run if bit 2 and not posture bit 18 → 1 walk if bit 1 → 4 idle. Online, the intent byte goes to
net slot `+0xb5` and `+0x4e78 & 0xf` to `+0xb6` each frame (dirty-flag on change).

Viewer: `locomotion_intent`, `look_stick_angle`, and `dash_move_angle` (examples/play.rs, tested).
`dash_move_angle_local` converts the viewer's local XZ heading (positive = left) into native pad-angle
space (positive = right) before applying the native sum, then converts the result back; omitting this
conversion reverses right-stick sprint steering. `player.look_angle` remains in native 0-up/+right
space, so the camera input path is unchanged.
Resolved (sweep 12): `cfg` = `DAT_017d0468` = **sPlayer**; `cfg+0x154` = **0.4** (minimum active stick-power gate),
`cfg+0x64` = **0.7** (walk/run threshold) — compiled cPlParam defaults. `FUN_00d9bec0` independently zeroes stick power at ≤0.3. The direct
`cmd+0xae4` writer is `FUN_00ab6b30` (Sweep 10); Sweep 14 identifies the scene object's macro-0
caller and its two-player gate.

## Sweep 10: scripted pad macros and post-event hand-off (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**

### Pad-macro player (`uPlIntel` cmd = intel+0x480, `cmd+0xabc..0xae5`)

The "input latch" above is a tiny virtual-pad sequencer that drives the player after cutscenes.

| fn | role |
|---|---|
| `FUN_00ab6b30(idx, additive)` (thiscall cmd, `ret 8`) | `idx < 13` and `DAT_017699ac[idx] != 0` → `+0xae4 = 1`, `+0xae5 = additive`, `+0xabc = step ptr`, copy step bytes 0..0x24 → `+0xac0..0xae0` |
| `FUN_00ab6be0` (per frame, from uPlIntel update `FUN_00abd0a0` @0xabd0c9, before the snapshot) | `+0xac0 -= dt` (`DAT_0186e1b4+0x10234`); at ≤ 0 advance `+0xabc += 0x24`; next step duration ≤ 0 → release, else copy it |
| `FUN_00ab6ba0` | release: zero `+0xae4`, `+0xabc`, `+0xac0..0xae0` |
| intel init/reset (@0xaba2cd) | zeroes the latch, then if `player+0x50fc ≥ 0` starts macro `player+0x50fc` with additive `player+0x5100` (deferred request) |
| `FUN_00a44970(idx, additive)` (thiscall player) | if intel `player+0x4e50` has `+0x38 == 1 && +0x39 == 2` (local pad intel **[I]**) start it now on intel+0x480; else store `player+0x50fc/+0x5100` for the next intel init. other writers: @0xa73a1e (`edi`, player init) and @0xff10c8 (0) |

Step record (0x24 bytes, cmd mirror in brackets): `+0x00` f32 seconds [`0xac0` timer],
`+0x04` StickDirL deg [`0xac4`], `+0x08` StickPowL [`0xac8`], `+0x0c` StickDirR [`0xacc`],
`+0x10` StickPowR [`0xad0`], `+0x14/+0x18` unused by the merge [`0xad4/0xad8`],
`+0x1c` On [`0xadc`], `+0x20` Trg [`0xae0`]. A list ends at a step with seconds ≤ 0 (all use −1.0).

Static table `0x17699ac` (13 pointers → `0x17699e0..0x1769d8c`):

| idx | steps (seconds: DirL°, PowL, On) | meaning |
|---|---|---|
| 0 | 0.1: neutral; 3.0: −170°, 0.95 | short pause, then run back-left |
| 1 | 2.0: On 0x400 | hold **Aim** 2 s (used additive) |
| 2 | 3.0: −10°, 0.95, On 0x4000 | run forward-left holding 0x4000 (the dash/run button bit, cf. `+0x4e78` 0x80) |
| 3 | 3.0: 0°, 0.475 | walk forward (PowL below the run threshold) |
| 4 | 3.0: 0°, 0.95 | run forward |
| 5–12 | 3.0: −170°, 150°, 160°, 170°, 180°, −170°, −160°, −150°; 0.95 | run in a fixed rear heading |

Merge (@0xac1fc3): additive → OR `On/Trg` only (live sticks untouched); replacing → any live
PowL/LT/RT/On/Trg cancels the macro immediately, else the macro's DirL/PowL/**DirR/PowR (= 0)** and
On/Trg overwrite the frame — so the right stick is silently suppressed while a replacing macro runs,
but it does not cancel it. Bit 0x2 → 0x4000 aliasing is applied after the merge.

### Post-event player hand-off (`FUN_00e525d0` → `FUN_00e51910`)

`FUN_00e525d0(this=record, player)` restores a player when an event/cutscene returns control
(callers also `FUN_00e51e50(playerIdx, code)`, `FUN_00b10550`, `FUN_00bc5920`, `FUN_00cac3c0`):
- record `+4` mode: ≠0 → request action 0 (`pl_act_wait`) twice via `cPlActionMgr` (player+0xf3c)
  vt+0x14 `(id, 1, 0, −1, 0)`; `+6` hand-off code → `FUN_00e51910`; mode 1 → vt+0x44(0,−1), position
  `player+0x50/54/58 = record+0x10/14/18` (`+0x5c = 0`), yaw `FUN_00fa7f00(record+0x20)`, vt+0xd4;
  mode 2 → `FUN_00591950(FUN_00a45d60(record+5,0), record+5, 0)`.
- **Dying auto-revive**: if `FUN_00a532c0` (HP `+0xf10` > 0, not `+0x4e68` bit1, not `+0x2a08` bit14;
  returns 3 healthy, 1/2 dying by `+0x2a08` bit15) is non-zero → `FUN_00a53030` (HP < 2: `+0x4e84 |=
  0x4000000`, `FUN_00a52f40` exit-dying reset: `+0x3aac = 0`, mode-specific timers `+0x3ac8`,
  `+0x4e80 &= 0x7fffffff`) and HP is topped up to **150 (one block)** via `FUN_00591520(p, 150 − HP)`.

`FUN_00e51910` code → action + macro (`M(i,a)` = `FUN_00a44970(i,a)`):

| code | effect |
|---|---|
| 0xa / 0xb / 0xc | M(2,0) run fwd-left w/ 0x4000 / M(1,1) hold Aim / M(5,0) run back-left |
| 0x32 | action 0 wait |
| 0x33, 0x3d, 0x48–0x4e | M(2/5/6..12, 0) + action **8 `pl_act_dash`** + `FUN_00dac880(p, 0x19, 0, DAT_01734774)` — exits straight into a sprint on a scripted heading |
| 0x34 / 0x37 / 0x44 | M(1,1) + action 0x22 `weapon_ready_loop` / 0x1ab `lying_down_weapon_ready_loop` / 0x290 `ext_weapon_ready_loop` |
| 0x35, 0x42 / 0x38, 0x41 | `FUN_00a73de0(0 / 1, 2)` (cover-side selection; semantics confirmed in Sweeps 11/14) + M(1,0); 0x35/0x38 → action 0x57, 0x41/0x42 → 0x81 (`cover_wall_loop` variants) |
| 0x36 / 0x3c / 0x3e / 0x3f / 0x40 | action 0x1c8 / 0x1e1 (`motion_ex`) / 0x239 `single_arm_action` / 0x22c / 0x22d `climb_action` |
| 0x39 | vt+0x214(`DAT_01813710`, p, 0, 0, 1) |
| 0x3a | M(1,1) + `FUN_00a74aa0(p, 10, 0x28d, 1)` (`damage_sticking_loop`) |
| 0x3b | `FUN_005939a0(p,1)`, `FUN_00a6c2e0(1)`, action 0x2b0 `dying_loop` |
| 0x43 / 0x45 | action 0x215 / 0x206 (`water_action`); then `FUN_00a63b50(*(p+0x3b04))` unless stage state `0x412a4` = 0xfa |
| 0x46 | `+0x4e84 |= 0x4000`, action 1 `walk_to_wait` |
| 0x47 / 0x4f | M(1,1) + aim-ready (0x1ab, or `FUN_00ab6db0` + `FUN_00a74aa0(p,10,0x290,1)`) + `FUN_00abc4c0(p, DAT_0159c830)`, `FUN_00a45da0` |

The `+0x4e84` bit-14 fast path in action 1's state 0 therefore fires on this scripted handoff (and any other code-0x46 caller), not on the cover loop; the viewer's cover exits release to `Gait::Idle`, so it has no equivalent path.

A second macro-0 caller (`FUN_0048a970` @0x48aa31, a scene object, vtable data ref 0x1512934): while
the stage counter `+0x412ac` is in [10, 30) it starts M(0,0) on both local players whose intel is
`(1,2)`; at ≥ 30 it sets `+0xf95 = 10`.

### Porting rules
- Model cutscene exits as `(action request, optional pad macro)`; run the macro through the same
  input path as the live pad so locomotion/dash steering (§7.12–7.13) produces the motion.
- Replacing macros yield to *any* live left-stick/trigger/button input; additive (Aim hold) never yields
  and ends by time only. `play.rs`: `PAD_MACROS`, `pad_macro_step`, `pad_macro_merge` (tested). In the live viewer F5
plays replacing Macro 3 (dash/run forward-left), F6 plays Macro 4 (walk forward); a live left
stick, face button, trigger, mouse action, or sprint/action key cancels either macro on the next
input tick.

## Sweep 11 — aim strafe, bank fallback, cover side, dash exits **[C] [PARTIAL]**

### Aiming while moving (backward) **[PARTIAL — viewer wired]**
- Torso yaw = root yaw. While aiming (`+0x4e74` bit 0, FSM states 0x14–0x18) root yaw only
  integrates the aim yaw delta `+0x4ecc` (deg) from uPlIntel; the move stick never rotates it.
- Legs: `FUN_00a5d7e0` picks sector `int((wrap180(moveDirRel)+180)/90)` from table `0x176c738`;
  clips **98 fwd / 100 +90° / 104 back / 102 −90°** (100↔102 when mirrored); the resweep's
  32-byte raw snapshot decodes to first-four-sector-pair `u32` entries `[104,102,102,98,98,100,100,104]`
  (mirrored rows are beyond this snapshot); layer 1 weight =
  sector fraction/90, sector change = 10-frame blend at the same frame. Backward = 104, never a
  180° body turn. Upper layer 2 = 91 aim hold / ready XFS (pitch §7.10).
- Standing aim with yaw input: 94 (yaw>0) / 96 (yaw≤0) turn-in-place, rate scaled by yaw speed;
  when a one-shot reaches its end while turning continues, the viewer replays it from frame 0 under
  the same 10-frame crossfade instead of snapping the paired upper pose. Otherwise the lower body is
  the even partner of the upper clip (table `0x1768970`, default 90), frame-locked. The resweep's
  32-byte slice reads raw `u32` words `[0x57,0x56,4,0x59,0x58,4,0x5b,0x5a]`: the first two complete
  `{upper,lower,flags}` rows plus the clip pair of the third, matching ANIMATION_FORMAT.md §7.15.
- Lie/slow variant: table `0x176c798` (174 fwd/176/172 back/178), root turns at ±30°/s; the
  resweep's 32-byte raw snapshot decodes to first-four-sector-pair `u32` entries
  `[172,178,178,174,174,176,176,172]` (mirrored rows are beyond this snapshot).
- Ready-XFS pitch remains independent of 94/96 yaw selection. A valid camera pitch maps to a
  clamped up/down gain; a missing/nonfinite pitch or degenerate authored span holds the last valid
  gain during aim rather than substituting 0 for one frame. Non-aim still fades gains normally.

### Upper bank fallback **[PARTIAL — viewer wired]**
- Only slots 0/1 fall back (`s+2 → s → s+8`, plus +0x4e6f→8/9 and exhausted→7). Slots ≥ 2,
  including action banks ≥ 0x500, are used as-is; a missing clip clears the layer (`FUN_00facf00`
  id 0xffff) and the previous pose blends out. Viewer: `select_upper_slot` (test asserts slot 5
  has no fallback); `start_action_bank_motion` keeps the old upper layer instead (logs a warning).

### Cover side (`FUN_00a73de0(value, idx)`, thiscall, `ret 8`) **[STATIC ANALYSIS ONLY — excluded]**
- `+0x3b70[idx] = value`; idx 1/2 also set idx 0. idx 2: if `FUN_005541d0(sGame, playerNo)`
  (per-player slot record field `+0x124+n*0x90`, valid when `+0x5a8` bit n and `+0x5b0[n]==0`) is 0
  → also writes idx 1. Then unless char type `0x300|3`: `+0x2f21 = +0x2f56 = (+0x3b70[0]==1)`,
  `FUN_00d7fbc0` layer mirror bit 0x100, `FUN_00a73bb0` weapon reattach + arm-IK targets.
- Meaning: idx 0 = weapon hand / mirror (0 right, 1 left); idx 1 `+0x3b74` = hand at cover entry
  (restore target, copied to `+0x3324` obj `+0x1884`, restored at 0xa7567d when !(arg&5)); idx 2
  `+0x3b78` = requested cover side.
- cover_wall_loop evaluator `0xabe360`: side-1 peek/ready (action 98) and walk 92 require
  `+0x3b70==1`, side-2 (99, 93) require `==0`; otherwise request hand_type_change (flags|0x20000,
  `FUN_00a48840`) first. coverH (`+0x4e68` bit 12) / coverL (bit 13) blocks share the rule.
- Exit selector `FUN_00a48790(flags)`: hand ≠ entry hand → ends that swap back
  (`flags&4` ? (0x40 ? 0xb9 : 0x58) : (0x40 ? 0xdf : 0x82)); equal → `flags&4` ? action 1
  walk_to_wait : (0x40 ? 0xe3 : 0x8a).
- Selector trace (new Sweep 14): `FUN_00a45d90(int intel)` extracts `(intel+0x2a08 >> 4) & 0x3f`;
  `FUN_00dad0e0(player)` dispatches this action-state code. Its case `0x10` calls
  `FUN_00a75a20(0,1)` and then `FUN_00a73de0(1,2)`, directly writing side request 1 through idx 2.
  `FUN_00dc22e0` reaches this dispatch on its `param+0x10 & 0x100000` path. This proves the live
  controller-side selector includes an action-state callback, not just the inferred stick/edge rule.
  The original raw pad edge/event that enters this state is still unmapped; do not infer that it is
  the selector. Existing hand-swap-before-peek and entry-hand restore behavior still applies.

### Dash exits (`FUN_00dac880(p, mode, frame, blend)`) **[PARTIAL — viewer wired]**
- `FUN_00a5d3b0(0x19, frame, -1)`: row `0x176c5d8 + (mirror?6:0)*0x10` = straight dash (BhA
  78/79), blend 0 (−1.0 = default), `+0x503c` lean = 0, sector `+0x5030 = +0x5034 = 2`,
  `+0x502c = 0`; then `+0x5048 = 0x10` (dash lean loop) and `+0x4e68 |= 8` (FSM on).
- Result: the player is mid-dash on frame 0; the macro heading then drives lean (state 0x10).
  From 0x10: intent 1 → walk loop (blend 20, frame×61/46|46/61), 4/5 → dash stop 0x17 (state
  0x11), 6 → run loop (blend 20), else lean update. State 0x11 (dash stop) → 135° gate turn or
  start, or idle when layer 2 ends. Full table: ANIMATION_FORMAT.md §7.15 / §7.12.

### Porting rules (sweep 11)
- Do not steer root yaw from the move stick while aiming; pick strafe clips by body-relative
  sector and weight by fraction.
- Never substitute banks for slots ≥ 2.
- Track weapon hand and cover-entry hand separately; side changes go through hand_type_change.
- Cutscene dash exits start directly in the dash loop with no blend.
- Layer-2 takeover blends out the upper half that was paired with the layer-0 motion live at
  takeover; never re-derive it from later layer-0 switches (aim strafe 94–104 have no upper
  half → T-pose). Viewer: `FadingUpper.pair`.
- Aim entry (BH6.exe): ready begin 33 (init `0x00dc0c40`, update `0x00dc0e20`) clears FSM bit3
  and plays paired L0 88/86 + L2 89/87; variant = wrap(target yaw − yaw) ≥ `cfg+0x94` (−45°,
  mirror-flipped), not alternation. 33 → 34 at L2 frame ≥ 16 (`0x00abd1d0`); 34 init `0x00dc1340`
  sets bit3 (aim strafe FSM) and L2 = 91. The locomotion ready request (`FUN_00ab5a30`) has no
  start/stop-motion progress gate. Weapon action banks may be family-shared (1011 →
  `wp1010AcA.lmt`).

## Sweep 12 — runtime cfg, melee combo tree, upper hit-reaction exits **[C] [PARTIAL]**

### `cfg` = `DAT_017d0468` = sPlayer (runtime values)
- Only two writers: ctor `FUN_005934c0` (`DAT_017d0468 = this`) and dtor `FUN_005924a0` (= 0).
  Vtable `0x1523248` ("sPlayer"). The ctor does `LEA ECX,[EDI+0x4c]; CALL 0x00e05930` →
  **cPlParam is embedded at sPlayer+0x4c**; its ctor writes compiled-in defaults. `rPlParam` is
  not shipped and no other writer exists, so **the defaults are the runtime values** (debug tools
  aside). Hence `cfg+X` = cPlParam+(X−0x4c).
- Input/locomotion: **+0x154 = 0.4** minimum active-power gate (`DAT_0151a960`; read by `FUN_00ac1c00` at
  0xac2161/0xac21af/0xac224b clamp, 0xac2671 right stick, 0xac2844 left stick → `+0x4e78 |= 1`);
  **+0x64 = 0.7** walk/run threshold (`DAT_015105bc`); +0x50 = 10 (layer blend frames); +0x54 = 20;
  +0x74 = 15 (dash lean dead zone, °); +0xa4 = 1.0 foot rate; +0xa8 = 1.2 dash rate; +0x160 = 100
  (aim-turn divisor: rate = |yaw °/s| / 100); +0x170 = 10; +0x174/+0x178 = 2.0/2.6 stamina mode
  mults; +0xf4/+0xf8/+0xfc = −0.6/0.3/1.0 lie remap; **+0xe4 = 1.6 s melee combo memory**.
- Other defaults (sPlayer offsets): 0x58 30, 0x5c 70, 0x60 135, 0x68 0.1, 0x6c 50, 0x70 150,
  0x78 1, 0x7c 1.3, 0x80 20, 0x84 0.3333, 0x88 300, 0x8c 0, 0x90 90, 0x94 −45, 0x98 0.1, 0x9c 50,
  0xa0 20, 0xac 40, 0xb0 40, 0xb4 100, 0xb8 140, 0xbc 12, 0xc0 0.3, 0xc4/0xc8/0xcc 100/200/150
  (int), 0xd0 15, 0xd4 500, 0xd8 1, 0xdc 1, 0xe0 50 (int), 0xe8 3, 0xec 2500, 0xf0 30, 0x100 0.8,
  0x104 3, 0x108 1, 0x10c 14, 0x110 300, 0x114 0.1, 0x118 2, 0x11c 20, 0x120 2, 0x124 1.2,
  0x128 15, 0x12c 3, 0x130 2, 0x134 1 (int), 0x138 0.5, 0x13c 1, 0x140 0.75, 0x144 1, 0x148 1.25,
  0x14c 1, 0x150 1.25, 0x158 0.1, 0x15c 100, 0x164 150, 0x168 80, 0x16c 10, 0x17c 10, 0x180 1.9,
  0x184 −8, 0x188..0x1b0 = 0.1, 0.2, 0.4 … 2.0 (table `0x178e518`); +0x1b4/+0x1b8 = per-action
  705×0xc array (`0x180ba88`; requestAction priority/cost flags).

### Melee combo tree (uPlIntel evaluators + resolver) [STATIC ANALYSIS ONLY]
- **381 evaluator `0xabdec0`** (no Ghidra function), in order:
  1. `player+0xf68 ≤ 0.1` (`DAT_01734740`) and req[50] (quick shot) → stamina segments
     `FUN_00a52240() > 0` ? quick-shot resolver `FUN_00a6de60` : `FUN_00ab6ce0`;
  2. layer-2 frame `+0x67c ≥ 52.0` (`DAT_01512014`) and req[381] → **melee resolver
     `FUN_00a6e3e0`** (the follow-up; Leon 381 combo event b17 spans 50–87, so frame 52 is the
     effective open);
  3. motion event bit 31 (`FUN_005e17d0(0x1f,0,0)`, cancel window f66–87) and `+0x4e78` bit 14
     (non-locomotion request pending) → `FUN_00a47840` (requestAction 1 = ready/locomotion);
  4. `+0x4e68` bit 28 (motion-end/keep flag) → `FUN_00a47840`.
- **Follow-ups (382, 387 tackle, 391 no-stamina, 577/578, most attack_ex) use `0xab8d90`**: only
  steps 3–4 above — the chain ends after the second hit.
- **Back attack 389/390 use `0xabfc40`**: quick-shot window (step 1) then steps 3–4; no melee chain.
- **Resolver `FUN_00a6e3e0(_, pidx, target, flags)`**: target = param or `FUN_00a6b490(350² =
  122500 (`DAT_0153e640`), 0, 1)` → `+0x4e8c`; target pos `+0x4eb0`; angle to target `+0x4ec0`.
  Order: flags & 0x4000000 → 392 (clears target); `FUN_00a57d90()` → none; prev = current
  `+0xf58`, 347→348, 348→349; **combo memory**: if `+0x3a98 > 0` (`DAT_01734748` = 0) prev =
  `+0x3a94`; `FUN_00a45af0()` → 387 tackle (+ effect `FUN_00483150`); |wrap(angleToTarget −
  facing `FUN_00a63d70`)| ≥ 120° (`DAT_01514b54` = 2.0944) → back attack 389 (390 if `+0x3b6c`
  == 1); long gun (`FUN_00a43650(0)`, `FUN_00cc7380()==1`): kind 0x111 → 378↔379, else 383↔384;
  else by character `FUN_004805e0`: 1/6 → 373 then 376; 2 → 361/362; 3/7 → 370/371; 4 → 351/352;
  5 → 374/375; default (Leon) → 381, or 382 when prev == 381.
- **Combo memory writer `0xa44cf0`(id)**: `+0x3a94 = id; +0x3a98 = cfg+0xe4 (1.6 s)`; called only
  from attack_ex start `FUN_00dcb0d0` (vtable `0x16b2914` slot +0x18) with the current action
  `+0xf58`. Decremented by dt in `0xace71e` (same block as the `+0x3ab4` invuln timer); zeroed on
  action reset `0xa734e1`. ⇒ pressing melee again within **1.6 s** of starting 381 yields 382 even
  after 381 was cancelled to locomotion **[I]** (locomotion evaluators route req[381] through the same
  resolver); after 382 the memory holds 382 → next press is 381 again.
- `FUN_00dcb0d0` (attack_ex start): variant `+0x10` → row `FUN_00e05df0` (EX_ATTACK table
  `0x178e740`, stride 0x30; +0xc/+0xd/+0xe flags, +0x10..+0x18 snap offset, +0x20 snap param);
  variants 0/1/0x23/0x25/0x32/0x33/0x36 clear `+0x4e68` bit 23; 6 → 0x39 (char 4) / 0x38 (+0x3b6c);
  8/9 `FUN_00a448a0(+0x4ec0 + π)` (`DAT_01511328`; face opposite the target); 0xb `FUN_00a55e40(1)`; variants 0x1e–0x20 lock request 6, else
  row+0xd → request 0xb lock; row+0xe → snap to target (`FUN_00638a60`).
- **Contextual attack from dying loop (Ghidra follow-up):** action 688 is `pl_act_dying_loop`
  (`FUN_00ab3fb0`). After its higher-priority branches, when `FUN_00a532c0()==1` and
  `FUN_00a44550()==false`, a nonzero intel byte `+0x4a8` calls `FUN_00a6e3e0` with flag
  `0x4000000`; that resolver clears the saved target and requests action 392 (`pl_act_attack_ex`,
  tflags `0xb`). Action 392's evaluator `FUN_00ab4480` waits for `+0x4e68` bit 28, then requests
  action 688 via `FUN_00a49630`. This is a conditional **688 → 392 → 688** motion-end loop. The
  producer/meaning of `+0x4a8`, EX_ATTACK row-11 clip identity, and whether this is the contextual
  zombie counter are unverified; treat “counter” as a hypothesis, not a confirmed label.
- **Common request arbitration:** shared player-input evaluator `FUN_00ab5a30` (used by wait/walk and
  other action evaluators) consumes action-381 request byte `intel+0x601` through `FUN_00a6e3e0`
  only after earlier-priority requests and inside its `currentAction != 0x25` guard. This shows the
  request is evaluator-dispatched, not a direct animation trigger; it does not establish that reload
  globally blocks melee, since action 37 has its own evaluator.
- **Collateral:** dying-loop evaluator bytes `+0x735/+0x736` select additional posture/movement
  requests through `FUN_00a49090` / `FUN_00a49110` (including action-table indices 428–432,
  460–465, 689–690); exact source semantics are not mapped.

### Upper-body hit-reaction exits (evaluators) [PARTIAL]
- [STATIC ANALYSIS ONLY — cover-dependent] reaction_upper **680–685 → `0xab2810`**: only exit = `+0x4e68` bit 28 (motion end) →
  `FUN_00a48730(a45d60(a451b0(3)))` (return to the cover/ready posture the reaction came from).
- damage_upper **607 → `0xab48d0`**: on bit 28: coverH/coverL (`+0x4e68` bits 12/13) →
  `FUN_00a489e0` (cover return); else req[0] && `FUN_00a45a40()` → `FUN_00a47840` (action 1),
  else `FUN_00a478f0` (wait). Viewer models only the clear-context 1/0 completion branch [PARTIAL]; cover-context is excluded.
- [STATIC ANALYSIS ONLY — generic/shared evaluator] generic 577/578 use `0xab8d90` (cancel bit 31 + pending request, or motion end).
- Invulnerability `+0x3ab4` writers in the player class: applyDamage `0xa633bc` / `0xa63491` /
  `0xa6361d`, init `0x957e71`, reset `0xa75068`, dt decrement `0xace748`. No reaction evaluator
  sets it; i-frames come only from the attacker's applyDamage flag 8 (see Sweep 6).

### Porting rules (sweep 12)
- Viewer applies the 0.4 active-power gate to left movement and right-camera sticks, after input selection and before transforms; native `FUN_00d9bec0` separately zeros power ≤0.3, and run threshold is 0.7.
- Melee: second hit when RT is pressed at L2 frame ≥ 52 of 381 *or* within 1.6 s of 381's start
  (combo memory); back attack when the target is ≥ 120° off facing; long guns use stock hits.
- Upper reactions are not interruptible by input; they exit at motion end only.

## Sweep 14 — cover-side state selector and scene macro/object lifecycle (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**

### Cover side is selected by an action-state callback
- `FUN_00a45d90(int intel)` returns `(intel+0x2a08 >> 4) & 0x3f`. `FUN_00dad0e0(player)` switches
  on this encoded state. Case `0x10` invokes `FUN_00a75a20(0,1)` then `FUN_00a73de0(1,2)`, explicitly
  requesting side value 1 via the idx-2 slot (`player+0x3b78`); setter side-effects and peek/exit
  requirements are described above. Other switch cases mostly adjust aim/stance flags; do not
  conflate them with the cover-side selector.
- Live caller path: `FUN_00dc22e0` calls `FUN_00dad0e0(player)` when its `param+0x10` has bit
  `0x100000`; this is a state/action callback path, not evidence of which physical button or stick
  edge sets the state. **Resolved:** state code `0x10` chooses side 1. **Still unknown:** the raw pad
  event or geometry-side test that enters that state, and whether additional runtime callers choose
  idx 2 with side 0.
- **Resweep call graph (2026-10-15):** `list_xrefs` reports 12 direct calls to `FUN_00dad0e0`.
  Seven call sites resolve to `FUN_00dc22e0`, `FUN_00dcdfb0`, `FUN_00dce180`, `FUN_00dced10`,
  `FUN_00dcef80`, `FUN_00dcf4c0`, and `FUN_00dbf8f0`; the other five addresses
  (`0x00dc1b57`, `0x00dc2d8a`, `0x00dce586`, `0x00dcf2bf`, `0x00dd5494`) lack Ghidra function
  boundaries. Only the `FUN_00dc22e0` gate above was traced to the `0x10` side-1 case, so the extra
  call references do not resolve the pad/geometry input or establish side-0 behavior.

### Scene object `FUN_0048a970`: macro-0 gate, achievement gates, object removal
- `FUN_0048a970` is referenced as scene-object data at `0x01512934`. Update returns early while
  `FUN_0053f980()!=0`. In the `FUN_005518c0()`-enabled stage path, stage counter is
  `*(game + playerSlot*0x3ce4 + 0x412ac)`:
  - With scene `+0xf95==0`, counter **10–29** visits local intel slots 4 and 5. For each, require
    intel bytes `+0x38==1,+0x39==2` and a nonnull command from `FUN_00a44910`; it starts
    `FUN_00ab6b30(0,0)` (macro 0, replacing). Only after **both** slots qualify does scene `+0xf95`
    increment, preventing subsequent re-trigger. At counter ≥30 it sets `+0xf95=10` to close this
    branch. This is the exact scene-to-pad-macro trigger path.
  - `FUN_00ab6b30(cmd,idx,additive)` is the direct `cmd+0xae4` latch writer: valid nonnull macro
    pointer for `idx<13` sets `+0xae4=1`, `+0xae5=additive`, stores the step-list pointer at `+0xabc`,
    and copies the first `0x24`-byte step across `+0xac0..+0xae0`. Thus this scene path writes a
    **replacing** macro (`idx 0`, additive 0); the existing Sweep 10 merge/tick/release behavior
    describes how it later yields to live input.
- Beyond counter 49 (`>0x31`), the update runs the `+0xf97`-guarded health-ratio/low-HP achievement
  checks (IDs `0x49`, `0x46`–`0x48`, and `0x14`) and iterates a 20-record object-key table at
  `0x0173c3a6`. Based on each primary lookup/type and its four fallback keys, matching objects of
  the secondary type take vtable slot `+0x160`, then `FUN_00ad3f20` → `FUN_005968b0`; that requests
  manager removal using the object's encoded key and sets object `+0xa82 |= 0x80000000`
  (pending/removal mark). Independently, the `+0xf9a` guard performs one-time stage-object/event
  setup. These are scene lifecycle paths, not part of the cover-side selector or pad macro.
- **Resweep raw table (2026-10-15):** the 20 records begin at `0x0173c3a4` (primary-key reference `0x0173c3a6`); each has primary type `0x14`
  and keys `[0x7e,0x6e,0x6d,0x6a,0x66,0x64,0x6c,0x68,0x67,0x6f,0x71,0x73,0x72,0x82,0x76,0x79,0x78,0x77,0x88,0x74]`.
  Their four fallback slots use type `0x01` with sequential keys `0x0000`–`0x002f`; unused slots
  are `(0xff,0xffff)`. This establishes the raw table layout/values, not object names or type
  semantics. `FUN_00a73de0` also has 306 direct call xrefs, but those callsites were not individually
  classified; do not interpret that count as 306 unique callers or side-0 requests.
- Exact event-record payload meanings, individual table-key names, `FUN_005541d0`'s per-player
  validity semantics, and the raw controller edge feeding action state `0x10` remain open.

## Player animation Sweep 16 — request 381, action 391, and dying-loop byte [C] [STATIC ANALYSIS ONLY]

### Request 381 is written from the un-aimed Fire edge
- In `FUN_00ac1c00`, the branch from `0x00ac4f80` reaches `0x00ac5ad9` when Aim is not held;
  `0x00ac5ad9` tests the command's `Trg & 0x800` (logical Fire). If set, it evaluates the parameter
  flags for action index `0x17d` (381). Bit `0x10` bypasses the request gate; otherwise it calls
  `FUN_00a44780(381)`, compares it against player vtable slot `+0x1f0`, and skips the write when the
  table value is greater than the getter. The allowed branch writes `cmd+0x181 = 1` at
  `0x00ac5b11`; with the command request array at `cmd+4`, this is `req[381]` = `uPlIntel+0x601`.
  Raw physical buttons are upstream of this code: the game consumes remappable logical Fire, not an
  immutable “R1/RT” or “Square/X” identifier.
- Shared evaluator `FUN_00ab5a30` consumes that byte only after earlier-priority requests and when
  `player+0xf58 != 0x25` (current action 37, weapon reload); it then calls `FUN_00a6e3e0`. This is
  an evaluator-specific current-action guard, not a global ban on melee during every reload path.
  The request byte is not itself a direct animation/clip selection.

### Action 391: generic requestAction threshold vs. “no-stamina” label
- Action-table index 391 (`0x187`, `pl_act_attack_ex`, evaluator `FUN_00ab8d90`) has parameter flags
  `0xA`: low nibble `10`, with neither bypass bit `0x10` nor deferred-charge bit `0x20` set.
  Generic `FUN_00a45ef0` calls player vtable `+0xe8`; when that returns nonzero, it rejects if
  `player->vt[0x1f0]() < 10`. If accepted, it calls vtable `+0x1ec(10)` before the action manager.
  Thus the literal requestAction comparison threshold is **10 table units**; using this doc's
  existing x100 stamina scale, the charge request represents 1,000 base units. The normal usable
  stamina range documented above tops out at 7 segments (including the 1,000-max skill case), so an
  enabled standard check cannot admit index 391.
- Important exception: when virtual `+0xe8` returns zero, `FUN_00a45ef0` skips the comparison but
  leaves its accept flag true; it still reaches the `+0x1ec(10)` charge call and action manager.
  This is not a free request, and the concrete `+0xe8` override/meaning for the no-stamina route is
  not identified. There is no hard-coded `idx==391` branch in `FUN_00a45ef0` and no direct
  current-action-ID test there. The existing “391 no-stamina” label is therefore not proof that
  ordinary `requestAction(391)` passes at zero stamina; its actual producer/override path remains an
  open trace.
- The generic manager `FUN_00d02c80` additionally rejects invalid/reserved action IDs, IDs at or
  above its count, and requests where manager `+0x24` exceeds the last forwarded argument. With
  manager `+0x28 == 1`, it ends the current action object before swapping. Because the charge call
  precedes this manager gate, a rejected manager request can follow a charge; no refund appears in
  `FUN_00a45ef0` (whether another layer restores it is unverified). No index-391-specific current-
  action comparison was found. Evaluator `FUN_00ab8d90` itself only handles its cancel condition and
  motion-end return to action 1.

### `+0x4a8` writer candidate is not yet tied to the dying-loop field
- Dying-loop evaluator `FUN_00ab3fb0` still uses nonzero `uPlIntel+0x4a8` (after its other gates) to
  call `FUN_00a6e3e0` with `0x4000000`, which requests action 392 and forms the documented
  688→392→688 motion-end sequence. A separate candidate writer, `FUN_00736490`, reached from
  `FUN_00737810` case 0 after an owner-state bit-2 check, sets its receiver's byte `+0x4a8` while
  incrementing selection counter `+0x4a4`. If `FUN_00594160(0)` is nonzero, it tests event slot 10
  via `FUN_0059d620(10)` / `FUN_00e185b0`; a true predicate clears the byte. When receiver `+0x54`
  is nonnull, it compares that object's position (`+0xf0/+0xf4/+0xf8`) with a candidate point from
  `FUN_007362d0`; squared distance below `DAT_015231a8` increments the counter and retries (up to
  three candidates), setting `+0x4a8` again.
- The receiver/type for `FUN_00736490` has not been proven to be the `uPlIntel`
  object read by `FUN_00ab3fb0`; treat this as a same-offset writer candidate, not the confirmed
  producer. Its observed checks look like event/target-proximity selection, but do not identify an
  enemy class, QTE window, or hit-reaction frame. Leave the contextual counter interpretation open.
- Collateral: the request-input gate and `requestAction` both consult the same low-nibble action
  parameter through different code paths; the action-391 `0xA` value exposes the conflict between a
  generic high threshold and the “no-stamina” label. Do not port a special 391 rule until its
  producer and `+0xe8` override are traced. Static Ghidra evidence only; no live animation was tested.

## Sweep 17: action 391 producer, `+0x4a8` = req[36], reload request filtering (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**
Static Ghidra/capstone pass; no source edits, no live tests.

### Action 391 needs no override (Sweep 16 correction)
- The `0xA` attributed to 391 is the action-table **variant/tflags** column (`0x0176ab90+idx*8`;
  attack_ex 390→9, 391→0xa, 392→0xb, 393→0xc), not the `cPlActParam` flags read by `FUN_00a45ef0`
  at `DAT_017d0468+0x1b8+idx*0xc` (ACTION_TABLE.md cost column for 391 is blank).
- Static initializer `0x014beab0` fills `cPlActParam` {flags,f32} (stride 8, base `0x0180ba88`).
  Index 391 flags are stored at `0x014bfef2 mov [0x0180c6c0], eax` with eax loaded from global
  `[0x0180b9f8]`, whose only xref is that read → 0. Likewise 0 for 37, 381, 392, 393, 688; 389/390
  get `0x31` from `[0x0178e4c8]` (matches the table).
- With flags 0: threshold 0, no bypass. vt+0x1f0 `0x00acaa20` returns x=stamina(`+0x3b00`)−300.0;
  x≤0→0, x<100→1, else (int)(x*0.01) — never negative, so 0≥0 always passes. vt+0xe8 `0x00a4f9b0`
  = `player+0x4e90 != 2`. vt+0x1ec `0x00ace4c0` returns immediately for arg 0 (no charge); otherwise
  subtracts arg*100 from `+0x3b00`, clamps to [0,`+0x3b04`], zeroes if ≤300.
- **Producer:** `FUN_00a57d90(player)`: returns 0 unless `player+0x2a08` bit3 (exhausted); else
  copies the vt+0x10 descriptor (`FUN_00464340`); if `(desc+0x1c & 0xffff00)==0x100` and low byte
  ==2 → requestAction(373 `0x175`), else requestAction(391,0,0,-1,0) at `0x00a57e10`; returns 1.
  Callers: `FUN_00a6e3e0` (`0x00a6e5c6`), `FUN_00a5ba80` (`0x00a5baee`), `FUN_00a5c2b0`
  (`0x00a5c2b6`), plus `0x00a58e6a`, `0x00a5903a`, `0x00a5bca7`, `0x00a5bd5e`.
- `FUN_00a6e3e0` (melee resolver for req[381]): if flags&`0x4000000` → clear target, request 392.
  Else if `FUN_00a57d90()==1` → done (391/373 exhausted melee). Else combo chain (cur 0x15b→0x15c,
  0x15c→0x15d), `FUN_00a45af0`→0x183, angle ≥`DAT_01514b54`→0x185/0x186, target-kind
  (`FUN_00a43650`/`FUN_00cc7380()==1`)→0x17f/0x180 or 0x17a/0x17b, else by `FUN_004805e0` kind:
  1/6→0x175/0x178, 2→0x169/0x16a, 3/7→0x172/0x173, 4→0x15f/0x160, 5→0x176/0x177, default→381/382.

### `+0x4a8` is request byte req[36] (pl_act_weapon_fire), not a dying counter
- Request bytes: in evaluators/dispatcher `this+0x484+id`; in `FUN_00ac1c00` `cmd+4+id`
  (cmd = `uPlIntel+0x480`). Proof pairs: gate `push 0x17d`→`[edi+0x181]` (381, `+0x601`);
  gate `push 0x24`→`[edi+0x28]` (36, `+0x4a8`); `+0x4aa`→`FUN_00a59c10` (38 weapon_change),
  `+0x4bf`→`FUN_00a5a350` (59 tablet_take_out) in both `FUN_00ab5a30` and `FUN_00ab3fb0`.
- Producer of req[36] in `FUN_00ac1c00`: `[esp+0x58]` = held(On, `[esp+0x24]`) `& 0x800` (logical
  Fire held) at `0x00ac49e8`; `[esp+0x40]` = On `& 0x400` (Aim held). Aim held + Fire held →
  gate(36) → `0x00ac5a50 mov [edi+0x28],1`. Second writer `0x00ac5c09`: `player+0x4e68` bit4 set +
  Fire held (meaning of bit4 not traced). Aim not held → Fire `Trg` → req[381] (`0x00ac5b11`).
- `FUN_00ab3fb0` (688 dying_loop) order: req[59] (`+0x4bf`)→`FUN_00a5a350`; req[34] (`+0x4a6`)→
  `FUN_00a49660`; if `FUN_00a532c0()!=1 || FUN_00a44550()` → `FUN_00a5ad60`/`FUN_00a5ae10`
  (by `FUN_00a4a9e0(1)`); else req[36] → `FUN_00a6e3e0(…,0x4000000)` → 392 (shoot from the ground,
  variant 0xb, evaluator `FUN_00ab4480`, same as 690 lying_down_weapon_ready_turn) → 688 on
  motion end; req[690]/req[689] (`+0x736`/`+0x735`)→`FUN_00a49110`/`FUN_00a49090`.
- **`FUN_00736490` rejected:** its sole caller `FUN_00737810` sits in vtable slot `0x01545940` of the
  class whose DTI registrar (`0x0145ea60`, DTI `0x017d7b48`, name string `uEm4200Intel` at
  `0x01545968`, ctor `0x00736660` allocates 0x4d0) is **`uEm4200Intel`** — an enemy AI. Its
  `+0x4a4/+0x4a8` are enemy-private fields; same-offset coincidence only.

### Reload (37) and the request queue
- `FUN_00ab5a30` (common dispatcher) at `0x00ab5fc5`: `cmp edi(cur),0x25; je 0x00ab6251` — during
  reload it **skips** req[21] back, req[50] quick_shot, req[52]/[53] remocon (target kind 0x2000),
  req[33] weapon_ready_begin, req[56], req[4] walk, req[37] reload, req[2] emotion, and **jumps
  straight to** req[381] (`+0x601`)→`FUN_00a6e3e0`, then req[483] (`+0x667`)→`FUN_00a49a90`,
  req[42] (`+0x4ae`)→`FUN_00a47ba0`. Sweep 16's “dispatched only while current ≠ 37” is wrong:
  melee **can** cancel reload. Checks before `0x00ab5fc5` (38, 61, 59, cover 127, 41, 27, 3, 26,
  29–32, 675/678/610/676, 9/10, 411, 85, 84) apply regardless of reload.
- Reload evaluator `FUN_00ab8250`: if `player+0x4e68` bit2 and `!FUN_00a4a8a0()`: req[38]→
  `FUN_00a59c10` / req[42]→`FUN_00a47ba0` (flag 0x1000). Then `FUN_00ab5a30`; if nothing taken:
  req[421]/[422] (`+0x629/+0x62a`) → go_lying_down `FUN_00a48d80`(4/8); if `+0x4e68` bit28: bits
  12|13→`FUN_00a489e0`, req[34]&&bit2→`FUN_00a47a50`, req[0]&&`FUN_00a45a40()`→`FUN_00a47840`, else
  `FUN_00a478f0`; else if bit2 → `FUN_00a45da0`;`FUN_00a57ae0`. req[36] fire is never consumed during
  reload (fire held does not interrupt). bit2/bit28 semantics (likely cancel window / motion end)
  unverified.

### Ready-aimed reload (498) and low-posture reload (470)

Row 498 (`pl_act_weapon_reload`, tflags `0x1000000`, regen 8.333) is the bare-upper-bank sibling of
row 37. Its evaluator `0x00ab4af0` has **no Ghidra function boundary** (gap between `FUN_00ab49d0`
and `FUN_00ab4c20`; read with `ghidra_disassemble`, bytes
`80 b9 a5 04 00 00 00 56 8b 74 24 08 74 32 …`). Body (`intel` = `ECX`, `player` = `[esp+4]`):
- `CMP byte [intel+0x4a5],0` = `req[33]` weapon_ready_begin. If set and `player+0x4e68` bit2 clear:
  `stage = FUN_00a45d60(player)` (sanitized `+0x4e88`, 0 when ≥8) → `FUN_00a59740(player, stage)`.
  That helper refreshes the pose (`FUN_00a45da0`), reads the stage id from
  `DAT_017cf49c + 0x20*0x3ce4 + 0x412a4` and requests via vtable `+0xb8`:
  `0x226`→`0x1ee` (**494** ready_begin); `0x227`→`0x1f6` (**502** bike_ready_begin) when
  `player+0x13a1 >= 0`, else `0x21` (**33**); any other stage → `0x21` (**33**).
- Otherwise (`req[33]` clear, or `player+0x4e68` bit2 set), if `player+0x4e68` bit28 (motion end) is
  set: `FUN_00a47a50(player, stage)` →
  `0x226`→`0x1ef` (**495** ready_loop); `0x227`→`0x22` (**34**) when signed `player+0x4e84 < 0`,
  else `0x1f7` (**503** bike_ready_loop); any other stage → `0x22` (**34**).
- Otherwise `FUN_00a45da0` + `FUN_00a57ae0` (pose maintenance only).

So 498 is the aimed/ready reload: it re-enters weapon-ready begin while the ready request is held and
falls back to the ready loop at clip end. `FUN_00ab4a10` (row 493 `motion_ex`) sends `req[37]` to
`FUN_00a59870`, which selects row **498 on stage `0x226`** and the state-mask route otherwise — the
posed/aimed reload is the 498 variant, the standing hip reload the 37 one.

Low-posture row 470 (`pl_act_weapon_reload`, tflags `0x30`, evaluator `0x00ab3b70`) tests only bit28
and calls `FUN_00a49020(player, FUN_00a45d60(0,0,0))`, which requests **456** (`pl_act_motion_ex`);
all other inputs are ignored. Row 499 is `pl_act_bike_wait`, not a reload.

Coverage: this closes the old top queue entry (row 498 was S/T/D/V = 0/0/0, 0/1); the `reload` sweep
group now pins `0xab4af0` and `0xab3b70` and decompiles the helpers. Viewer impact: none required —
498 and 37 resolve to the same default-row `0xd5` clip the viewer plays (0xb9 is prone 434's, see
WEAPONS.md reload table, corrected 2026-11-13); 470's exit action 456 is
the prone motion-ex the viewer also uses.

## Sweep 18: `player+0x4e68` bits 2 / 4 / 28 and the dying predicates (BH6.exe) [STATIC ANALYSIS ONLY]

Method: all 670 call sites of setter `FUN_00a45ec0` (`|= +0x4e68`) were classified by the immediate
mask and mapped to `cPlAction_*` classes via DTI registrars → factories (`mov [esi], vtable`) →
vtable slot. Slot 6 = init (`onBegin`), slot 7 = per-frame move/update, slot 8 = forced finish.
No `or [reg+0x4e68], 4/0x10/0x10000000` exists; the only direct bit2 write is the clear at
`0x00dbf979` (`pl_act_motion_ex` init, cleared when the weapon kind `FUN_004805e0(FUN_00a43650(0))`
is `0x120`). Every action init zeroes the word via vt+0x1cc `FUN_00a75530` first.

### Bit 2 (`0x4`) — weapon raised / upper body in a weapon pose
- Set in init (slot 6/7) of: weapon_ready_begin, ext/cover/bike/gunemp ready begin+loop,
  lying_down_weapon_ready_loop/move/turn, go_lying_down, weapon_fire, bike_weapon_fire,
  weapon_comn_quick_shot, weapon_tame_loop, weapon_change, hand_type_change, grenade_remocon_action,
  tablet_* (ready/take_out/eat/make), look_gadget, motion_ex, back, sliding(_turn),
  cover_wall_end_to_ready, damage_upper, last_shooting_jake/sherry, piers_canon_fire,
  jake_hand_quick_attack (58 sites total, 2 in non-player stage code).
- **Reload init `0x00dc1af0`** (vtable `0x016b30b4` slot 6) samples `+0x4e68` bit2 *before* the
  vt+0x1cc reset (`0x00dc1b04 shr eax,2; test al,1` → `[esp+4]=4`) and re-sets bit2 at `0x00dc1ca4`
  if it was set. So during reload bit2 = “reload was started from a raised weapon (aim)”; it is also
  set unconditionally for subtype `+0x10 & 0x10` (non-0x20) paths (`0x00dc1c3d push 4`). Init also
  always sets `0x100`, clears `+0x3c78/+0x3e58`, sets timer `this+0x1c = 1.0` (`0x01510398`) and
  `this+0x20 = FUN_00a50220(player+0x46d8, -1)`.
- Consumers: weapon_ready gate `req[0x21] && !bit2 → FUN_00a59740` (Sweep 3); reload evaluator
  `FUN_00ab8250`: bit2 && `!FUN_00a4a8a0()` lets req[38] weapon_change / req[42] hand_type_change
  cancel reload; at reload end (bit28) `req[34] && bit2 → FUN_00a47a50` (back to ready_loop, i.e.
  keep aiming), else idle/locomotion; while running, `bit2 → FUN_00a45da0` (keep the aim layer).

### Bit 4 (`0x10`) — low / downed posture (“fire without aim”)
- Set in init of: **dying_loop (688, `0x00dcfac0` – unconditional after the vt+0x1cc reset)**,
  go_lying_down, lying_down_weapon_ready_loop/move/turn, stand_to_creeping, creeping_move,
  sliding(_turn), damage_common/upper/ex/em3300, damage_lying_loop, buttobi_damage_* (common, spin,
  to_lying), damage_sticking_end, dmg_motion_ex, go_any_down, die, die_zombie_gus, attack_ex (392
  variant path `0x00dcb1c5`), weapon_fire (lying/dying branch `0x00dd5583`), cover_wall_end_to_ready,
  climb/single_arm/coop_*_rec, piers_canon_fire, tablet_*, weapon_change, weapon_ready_begin
  (move), remocon; plus posture restorer `FUN_00dad0e0` (7 cases, with `FUN_00a75a20`). 93 sites.
  Most bit4 setters are paired with `FUN_00a55e40(player,1)` (camera/aim-mode setup: `+0x2fac =
  0x40001000`, `+0x3054 = 2`, `+0x3051 = 1`).
- Consumers: `FUN_00ac1c00` second req[36] writer `0x00ac5c09` (bit4 + Fire held ⇒ fire with no
  Aim button) — this is how the dying loop and lying-down poses shoot; reaction select
  `FUN_00acc690` (lying); target “downed” tests.
- **Chain closed:** 688 init sets bit4 → Fire held writes req[36] (`uPlIntel+0x4a8`) →
  `FUN_00ab3fb0` → `FUN_00a6e3e0(…,0x4000000)` → 392 (variant 0xb) → back to 688 at motion end.

### Bit 28 (`0x10000000`) — action finished / may transition
- 171 setter sites: 107 in slot 7 (update), 6 in slot 6 (init: immediate finish), 4 in slot 8,
  2 in slot 10, 12 in stage/em code. 69 are directly gated by `FUN_00fa8180(player+0x3b0)` =
  `(*(byte*)(layer+6) & 5) != 0` (motion layer reached end / looped); others use timers
  (`FUN_00a43650`, `FUN_00a458e0`, `FUN_0048b0e0` = `FUN_00fa8180` thunk on a given layer).
- **Reload update `0x00dc1cf0`** (slot 7): no weapon (`FUN_00a43650(0)==0`) → set bit28 at once.
  Otherwise after the reload clip on layer 4 ends (`FUN_0048b0e0(4)`), blend-out timer `this+0x1c`
  (1.0) decreases by `Δ × 6.0` (`[0x186e1b4]+0x10234 × [0x01734768]`), mirrored to `player+0x8f8`;
  when ≤ 0 → set bit28 (`0x00dc2205`). Subtype `0x800000` also toggles bit29 by `FUN_005e17d0(0x1e)`.
- **Slot 8 `FUN_00da5aa0`** (forced finish): calls vt+0x28 (update) in a loop until bit28 is set,
  then `FUN_00a45980(4)`, `player+0x3c78 = +0x3e58 = 1`.
- Consumers: evaluators treat bit28 as “current action done” (`FUN_00ab8250` exit branch,
  `FUN_00ab4480` 392→688, WEAPONS.md motion-end). Before bit28, only explicit cancel requests run.

### Dying predicates in `FUN_00ab3fb0`
- **`FUN_00a532c0(player)`** (life state): returns 0 if HP `+0xf10` (i16) ≤ 0, `+0x4e68` bit1
  (vehicle/death) or `+0x2a08` bit14 (no-damage); **3 if HP ≥ 2**; if HP == 1 (dying) returns
  **1** when `+0x2a08` bit15 is clear, **2** when set (bit15 = revived-at-1-HP “critical” state;
  the enemy-code writers are on enemy objects sharing the base — see Sweep 19).
- **`FUN_00a44550(player)`** = `player+0x3aac == 0.0f` (`DAT_01734748`): **bleed-out timer expired**.
  `+0x3aac` producers: enter-dying `FUN_00a6c2e0` sets it to `FUN_00555050(charIdx +0x4e88)` —
  5 / 7 / 10 by game mode (`+0xac` 0x3c/0x32) and skill checks (`FUN_0054fd20` ids 0x4c/0x35/0x34),
  else global `[0x17d0468]+0xd0` — and sets `+0x3aec = 150`, `FUN_00a46400(3.0)`; per-frame
  `FUN_00ace590` (uPlayer update, `0xace7fe`; Sweep 18 mis-named it `FUN_00ace4c0`) decrements by Δ seconds (clamped at 0) unless `+0x4e6c` bit10 (pause, e.g. being helped);
  damage path `FUN_00a63570` sets −1.0 when HP ≤ 1 and the timer already is 0; exit-dying
  `FUN_00a52f40` and `FUN_00a6e940`/`FUN_00dbf4a0` reset/clamp it to 0.
- So 688 only shoots (req[36] → 392) while **HP == 1, not held (bit15 clear), and bleed-out timer
  > 0**. Otherwise `FUN_00a5ad60`/`FUN_00a5ae10` (by `FUN_00a4a9e0(1)`) leave the loop — these are
  **get-up** exits (446–449 / 458 / 481), not death; `+0x3aac` is in seconds (Sweep 19).

## Sweep 19 — critical bit15, bleed-out timer units, dying-loop exits (Ghidra sweep 19) [PARTIAL]

### `+0x2a08` bit15 = “critical” (revived at 1 HP) — not grab/QTE
- Only player-side setter: wrapper `FUN_005915e0(mgr [0x17d0468], player, bool)` (critical section)
  → `FUN_00a44710(player, b)`. `b==1`: if bit15 was clear, start effect/SE **0x230** via
  `FUN_0053be30(0x230, player, FUN_0062f250())`, then set bit15. `b==0`: `FUN_005367e0(0x230, …)`
  stops it and clears bit15.
- **Set** only by `FUN_00a52f40` (exit-dying reset: `+0x3aac = 0`, mode-specific critical-regen
  delay `+0x3ac8`, `+0x4e80 &= 0x7fffffff`), reached through revive `FUN_00a63340`
  (= `a52f40` + `+0x3a9c = 3.0` + stat record `FUN_0056a660(charIdx, 0x1f)`). Revive leaves HP at 1,
  so `FUN_00a532c0` then returns **2**. Revive call sites: partner help `0xdd48f4` (coop_help_rec,
  only if `a532c0()==1`), `0xdaadb7`, `0xdc8839`, `0xdc746c` (tablet), `0xc0cf73`, and the
  **bleed-out expiry** `0xace86c` (below).
- **Cleared** by: enter-dying `FUN_00a6c2e0`; damage `FUN_00a63570` flag-8 path (`0xa6363a`:
  HP := 1 via `FUN_005939a0(1)`, clear bit15, `+0x3aac = −1.0`); die selectors in reaction
  `FUN_00acc690` (`0xacc9f7` → 693/601 by `+0x4e68` bit4; `0xacd093` same; `0xacd1dc` → 695/696);
  `0xaca392`; coop_treat_rec `0xdd3794` (HP +150 then clear); add-HP `FUN_00a63ae0` (clamp 0..`+0xf12`;
  when HP > 1 stop 0x230 + clear at `0xa63b37`); player reset `FUN_00a74b90` (`0xa750a1`).
- Consumer: per-frame `~0xa6c4b0`: if `a532c0()==2` and `+0x3ac8 ≤ 0` → `FUN_00a53480(Δ)` HP regen
  (rate `[0x17d0468]+0x128 × FUN_00550120 × Δ`, fractional accumulator `+0x3ac4`, capped at the next
  150-HP block, ≤ 6 blocks) then `FUN_00a63b50`. Other `==2` readers: `0xa6c5d9/0xa6c5f8`,
  `0x53d9d4`, `0x9840fc`.
- The enemy-code bit15 writers from Sweep 18 (`0x76a4b0`, `0x777910`, `0x772be0`, `0x85f5a0`,
  `0x8870e0`, `0x8dfaf0`, `0x7d7b30`; `0x761760` uses bits 13–16 as a 4-bit counter) write their
  **own** `+0x2a08` (shared character base class) — unrelated to the player.

### Δ / bleed-out timer `+0x3aac` units = seconds
- Δ = sMain(`[0x186e1b4]`)`+0x10234`, written by `FUN_00511950`: `+0x70 = max(+0x70, 0.01)`;
  `Δ = +0x70 / +0x40` (fixed-step path `0x514de4`: `1.0 / +0x40`). `+0x40 = 60.0` (`[0x1599cec]`,
  ctor `0xef9480`).
- `+0x70` (`0xefa500–0xefa64f`): QPC tick delta × 60 (`fild; fmul [+0x40]`) accumulated in
  `+0x50`, `+0x70 = (+0x50 − +0x58) / QPC frequency` = elapsed **60 Hz frames**, clamped ≥ 0 and ≤ `+0x78`,
  then × `+0x7c` (game speed). Hence **Δ = elapsed seconds** (1/60 at 60 fps).
- So the bleed-out timer from `FUN_00555050` is **5 / 7 / 10 seconds** (or global `+0xd0`).
  Also consistent: reload counter 1.0 − Δ×6 (≈ 0.167 s), sMain `+0x104a0` accum vs 0.2.

### What happens at bleed-out timer 0 — **self-revive, not death**
`FUN_00ace590` right after the decrement (`0xace81f–0xace86c`):
```
if (vt+0xe8()  /* FUN_00a4f9b0: player+0x4e90 != 2 (not network proxy) */
    && a532c0() == 1 && a44550() /* +0x3aac == 0 */
    && player+0xf58 != 0x80000000 /* has a current action */) {
    FUN_005631c0(mgr [0x17cf49c], playerIdx);   // record/notify (0x20 if +0x4e80 bit31)
    FUN_00a63340(player);                       // revive: bit15 set, +0x3aac = 0
}
```
The player stays at HP 1 in the critical state (`a532c0()==2`). Note the damage flag-8 path writes
`+0x3aac = −1.0`; since the decrement only runs while > 0 and the test is `== 0`, **−1 disables
self-revive** (must be helped). `+0x4e6c` bit10 freezes the timer.

### Dying-loop / 392 exit priority (evaluators run after reaction/damage handling)
- **392 `pl_act_attack_ex` evaluator `FUN_00ab4480`** (shared with 690): only when `+0x4e68`
  bit28 (finished) → `FUN_00a49630` → **request 688 (`0x2b0`)**, unconditionally. No other exit;
  revive/death during 392 are handled by other paths, and the next 688 evaluation sorts it out.
- **688 `FUN_00ab3fb0`** priority:
  1. `uPlIntel+0x4bf` (req[59]) → `FUN_00a5a350` (flags 0x10).
  2. `+0x4a6` (req[34]) → `FUN_00a49660`.
  3. `a532c0() != 1 || a44550()` (revived / HP ≥ 2 / HP 0 / timer 0) → **get up**:
     - `FUN_00a4a9e0(1)` = `!(player+0x4f68 > 5.0) && !(player+0x301c bit18)`:
       - true → `FUN_00a5ae10`: HP < 2: `+0x4e78` bit2 ? **449** : **448**; HP ≥ 2: bit2 ? **447** : **446**
         (`pl_act_gets_up` variants 0x280000/0x200000/0x80000/0).
       - false → `FUN_00a5ad60`: if global stage id (`[0x17cf49c]+0x20*0x3ce4+0x412a4`) ∈ {400, 504,
         574, 701, 771, 901} and (`+0x4f68 > 1.0` or `+0x301c` bits 18 & 0) → **481** (`motion_ex` 0xb),
         else **458** (`motion_ex` 0x4).
  4. `+0x4a8` (req[36] fire) → `FUN_00a6e3e0(0x4000000)` → **392**.
  5. `+0x736` → `FUN_00a49110` (690 turn); else `+0x735` → `FUN_00a49090` (689 creep).
- **Death is never chosen by these evaluators.** It comes from the damage-reaction path
  (`FUN_00acc690`: 693 / 601 by `+0x4e68` bit4, 695/696 zombie) when the dying player is hit;
  `a532c0()==0` (HP 0) reaching step 3 is only a fallback.
- Same `a532c0()==1 && !a44550()` gate in the other dying-family evaluators: `0xab2f70`, `0xab34a0`,
  `0xab3830`, `0xab4120` (689 creeping_move), `0xab6650`, `0xab9180`, `0xac19c0`, `0xac1a90`.

**[PARTIAL] Viewer status:** critical dying actions 688–691 now route/test fire, aim, critical/timer, crawl/turn priority, cancellation, and completion using explicit viewer state/event snapshots. Live request/event production, stage-dependent recovery exits, tablet/object routing, and clip timing remain unmodeled or excluded.

### Still open after Sweep 19
- Exact meaning of `player+0x4f68` (float; > 5.0 blocks normal get-up, > 1.0 selects 481) and
  `+0x301c` bit18; `+0x4e78` bit2 (get-up variant); stage ids in `FUN_00a5ad60`.
- Effect id 0x230 (critical heartbeat SE/HUD?) asset mapping.
- Live verification of the self-revive timing in-game.


## Sweep 20: slide entry/exit, aim-dive quadrants, slide stamina (BH6.exe) **[C] [PARTIAL]**

**[PARTIAL] Viewer status:** slide 411/415/418 and prone-entry transitions are wired; native event windows are approximated and cover/directional-dive/environment routes remain excluded.
Request bytes below are `req[idx]` (`uPlIntel+0x484+idx`); action ids are table indices.

**Request production (`FUN_00ac1c00`):**
- **Sprint slide:** `req[411]` when the current action is **8 (dash)**, the run/dash bit
  `On & 0x4000` is held and stick magnitude ≥ `cfg+0x154` (0xac5965). I.e. press the dash button
  again while sprinting.
- **Aim-held directional evade** (aim `On & 0x400` held, or current action 84 `motion_ex`; blocked by
  `+0x4e68` bit12/13), with `On & 0x4000` and stick ≥ `cfg+0x154`, by stick angle (0xac6471):
  **(−45°,45°) → req[411]** (from the ready/fire states this dispatches the **413 forward dive**, see
  "Forward aim dive 413 — 2026-10-18k"; only the dash evaluator turns req[411] into the 411 slide), **|a| > 135° → 420**, **(45°,135°) → 421**, **(−135°,−45°) → 422**
  (`pl_act_go_lying_down` dives). Same mapping via an input-manager word (`0x17c1384`,
  `FUN_00455430`: bit30 + dir nibble 4→411, 8→420, 1→421, 2→422), also requesting 33/34/**412**
  (aim slide). Blocked by `+0x4e80` bit8/bit10, `+0x4e84` bit9.
- `req[415]` sliding_turn: stick-direction class ≠ 0 and |angle| ≥ `cfg+0x60` (comparison at
  0x00ac4cb4; this producer's threshold value is not yet resolved). This is the reverse/backward
  directional request; evaluator `FUN_00abf930` accepts it only during layer-0/coll-0 event bit 31.

**Entry `FUN_00a5ae90(player, idx, flags)`** (from dash evaluator `0xab0e30` on `req[411]`,
locomotion dispatcher `FUN_00ab5a30` 0xab5ead, ready/aim evaluators):
- flags 0x20000 → **415**; facing set instantly: lock-on (`FUN_00a4a6a0(0)`) → current yaw, else
  target yaw `+0x4e9c`° − `FUN_00a54170()`; weapon kind 0x116 keeps current yaw.
- weapon kind 0x120 and (`+0x4e68` bit11 clear or `+0x5044` < 0.5) → **413**; flags 0x80
  (dispatcher passes it when `+0x4e68 & 0x40000004 == 0x40000004`, i.e. weapon raised + bit30)
  → **413**; flags 8 → **412** (clip starts at frame 40); else **411**.
- Stamina: 411/412 `cPlActParam` = **0x31** → 1 segment (100), 0x10 skip request-time check,
  0x20 deferred charge (after `+0x4f48` ≥ 0.30 s). 413/414/415/418 cost 0. So a slide is never
  refused for stamina but drains 100 once it has run 0.3 s.

**Init** (`FUN_00dc9fc0`): `+0x4e68 |= 0x10` (low posture) and `|= 4` (weapon raised), aim mode 0,
fire lockout `+0x4f4c = 0.6 s`, flag 0x80 → yaw = `+0x4ec0 + π`. 415 init `0xdca570` likewise
(aim mode 1). 418 init `0xdca5c0` sets `+0x4e68 |= 0x800000`.

**Evaluator `FUN_00abf930`** (411/412/413 and 417 slide-reload), priority order:
1. `+0x4e68` bit29 (coll0 bit30 window) && `req[36]` fire → `FUN_00ab9fd0(0x800010)` → 416 slide fire.
2. current 411 && !`+0x4e68` bit8 && `req[37]` → slide reload (`FUN_00a59870` → `a522a0(1)`).
3. coll0 **bit31** window: `+0x5074==1` (cover available) → **452** sliding_to_cover; else if
   !`req[34]` (no aim) && `FUN_00a4a9e0(1)` (can stand) → `req[8]` (dash held) ? **418
   sliding_to_stand** : **449 gets_up**; else `req[415]` → **415** sliding_turn. For slide clip
   200, bit 31 is active at frames **30–60** (not from frame 0), making this the native turnaround
   acceptance window.
4. coll0 bit17 && `req[36]` && held item state 0x2000 → 474 (grenade remote).
5. not finished (`+0x4e68` bit28 clear) → copy aim (`a45da0`), keep pose (`a57ae0`).
6. finished: charge (+0x4e74 bit5, item state 0x400) → 308; else `FUN_00ab6650`:
   `req[34]` aim → **427 lying_down_weapon_ready_loop** (prone aim); dying-with-timer → 688;
   can stand → **449** gets_up; else **458** motion_ex.
- **415 evaluator `FUN_00abfb20`**: same as 1/3/4/5/6 without reload/turn.
- **418 evaluator `FUN_00ab3390`**: bit31 && !`req[4]` (stick released) → **7 run_stop**; finished
  → **8 dash** (sprint continues).
So: slide → (bit31 + dash held) 418 → sprint; (bit31, no dash) → stand up 449; (no input) clip ends
→ prone/ground (`ab6650`); aim held → prone aim 427. No direct slide→crouch exists.

**Reverse-slide turnaround (Ghidra follow-up):** reverse/backward stick direction produces `req[415]`
when its direction class is nonzero and `|angle| >= cfg+0x60` (producer comparison 0x00ac4cb4; the
threshold's numeric value remains unresolved). This is not a variant bit on action 411: the `req[415]`
branch has no additional `+0x4e68` / `+0x4e78` turn-specific bit test; it is gated by the 411/412/413
evaluator's layer-0/coll-0 event bit 31. `FUN_00abf930` transitions through
`FUN_00a5ae90(...,0x20000)` to distinct action **415** (`pl_act_sliding_turn`, evaluator
`FUN_00abfb20`), if higher-priority cover/get-up branches do not win. On clip 200, that acceptance
window is frames **30–60**. Action 415 selects motion **300**, resolving to target-moveset **BhB clip
44** fallback (78 frames); its initializer is `FUN_00dca570`. The initializer does not itself rotate
yaw. The entry helper keeps current yaw under lock-on, otherwise sets target yaw `+0x4e9c` −
`FUN_00a54170()`; weapon kind `0x116` keeps current yaw. BhB44 asset data confirms the clip itself
turns nearly 180° by frame 30; no separate intermediate action was found in the native route. The
inspected functions do not identify a separate displacement/collision-offset register; see
ANIMATION_FORMAT.md §7.24.

**Follow-up root-motion/camera fix:** decoded BhB44 travels +506.9 cm on local +Z while turning nearly −180°. Translation uses 415's entry yaw. Camera yaw follows the authored turn during action415, rate-limited to 4.0 rad/s using seconds (not animation frames), and smoothly consumes any remaining yaw after exit. This keeps the turn visible while avoiding snaps and restoring camera-relative aim; pitch stays independent.

**Down-aim foot contact:** `FUN_00dc9fc0` sets low-posture bit 4 on slide entry 411, selecting
Lie aim groups. The viewer had cleared that bit until 427, so `normal-D` rotated the pelvis after
leg IK and drove toes below the ground plane during the slide. It now keeps bit 4 and Lie groups
through 411→427; the raw toe-pose crossfade was measured and is not the cause. Probe values and
remaining visual check: [ANIMATION_FORMAT.md §7.10](ANIMATION_FORMAT.md).

**Lie neutral-pitch remap:** the runtime `cPlParam` defaults at `cfg+0xf4/+0xf8/+0xfc` are
`(-0.6, 0.3, 1.0)` (above). `ReadyPitch` previously used identity `(-1,0,1)`, incorrectly yielding
zero Lie-D gain at neutral aim. `examples/play.rs` now uses the native tuple; regression test checks
neutral Lie aim produces down gain `0.3`. Headless viewer after the fix is close to session1 native
at action415 frame≈13 for joints1–3 up-axis (`0.71/0.23/-0.11` vs native `0.74/0.25/-0.15`). The
first few blend frames still differ; do not retune their fade curve without identifying native
layer-blend weighting. No live-game visual verification after this correction yet.

## Sweep 21 — traversal/parkour animation handoffs (BH6.exe, Ghidra) **[C] [STATIC ANALYSIS ONLY]**

`is_action_bit_set(player, 0x1f, 0, 0)` is layer-0/coll-0 LMT event bit 31; bit 28 of `player+0x4e68`
is the motion/action-finished flag (see Sweeps 18/20). The action table entries and evaluator control
flow add two new transitions beyond the previously documented action names:

- Basic traversal actions 62/63/65/69/83 use `FUN_00ab8d90`: event 31 exits early to action 1
  (`walk_to_wait`) only when `player+0x4e78` bit 14 is set; otherwise action 1 is requested at bit 28.
- Follow-up traversal actions 70–73/76 use `FUN_00ab47b0`: event 31 with `req[1]==0` immediately
  requests action 7 (`run_stop`). At bit 28, `req[2]` selects action 8 (`dash`) vs action 4 (`walk`).
- Dash-to-getting-over 77/78 (`FUN_00ab2d50`) waits for bit 28, then routes to 178
  (`getting_over_to_cover`) if `uPlIntel+0x536!=0` and `player+0x4e80` bit 2 is set. Otherwise,
  `player+0x4e78` bit 3 selects between 179/180, both `getting_over_to_dash` (tflags `0x80000`/0).
  The route is state-selected rather than a fixed landing transition; exact per-bit mapping is unknown.
- Collateral: actions 64/66–68/79/80 use `FUN_00ab4730` and finish to action 1. Actions 74/75
  (`FUN_00ab2c70`) can exit on event 31 + `req[1]==0` to action 7, have a separate event-17 +
  `uPlIntel+0x620` call into `FUN_00a5ae90`, or at bit 28 choose action 8/4 by `req[2]`.
  Action 81's `FUN_00ab2df0` waits for bit 28 before calling `FUN_00a48730`.

Unknown: traversal clip IDs, bit14/bit3/bit2 semantics, `uPlIntel+0x536/+0x620` meanings, and the
actual event-frame windows were not recovered. Full evidence and selector helpers:
[ANIMATION_FORMAT.md §7.26](ANIMATION_FORMAT.md).

### User trace + viewer get-over correction (2026-10-23) [PARTIAL]

The native `cover` capture `traces/re6-trace-cover-20261023-191144.*` has five A+forward attempts
at the box. The user reported the first two were clean and the last three had zombies/other actors
interfering. All five captured the expected 77→179→4 action route; use the first two as the clean
reference. LMT root-motion probe for `PlayerBase/soft/chara/pl/pl0000/motsoft/pl0000BhB.lmt` gives
clip 76 (action 77) +205.3 cm Z/+100 cm Y over 33 frames, clip 48 (78) +303.3/+100 over 40,
and clip 46 (179) −75.1/−100 over 26. The viewer initially failed to classify 77/78/179 as root-driven
traversals. After enabling their authored root, a headless repro showed the elevated wall ray still
blocked the hop: it ignored the native `PLAYER_FILTER` and collided with an `0x400000` triangle
that the native player mask explicitly ignores. `re6_archive/examples/play.rs` now uses the
unblended authored root and an action-only collision set that filters low-cover `0x8000`,
player-mask-ignored surfaces (`!filter_blocks(PLAYER_FILTER, flags)`), and Prop shells while
preserving ordinary stage walls. It lets 77/78 rise with clip root and 179 settle to floor. Asset
check: `s1200h_scr.sbc` has 156 triangles with flag `0x8000`, all steep (`|normal.y| < 0.5`), so
the ordinary-world ground query cannot mistake those low-cover walls for landing floors. The
Regression `getting_over_root_motion_crosses_only_traversal_surfaces` and the full release viewer
example suite passed (86/86) after the mask-filter refinement. The headless `AUTOSPRINT_AT` repro
now runs action 78→179→idle at the first clean native start: it rises to y=500 cm, moves from
z=3269 to z=2965 during 78, then settles at y=400 and z=3041 on 179 completion, beyond the box.
Held forward input continues to z=2917 afterward. No interactive viewer retest has been done yet.
Refinement (2026-10-24): `getting_over_tris` previously added prop shells as `Prop` and the mover
then ignored that kind, so they were dead weight. The getting-over world now simply excludes props
(and low cover/player-mask-ignored tris) and the mover uses plain `wall_slide_delta`; behaviour is
unchanged (play suite 86/86).

### Camera follow-up: get-over and slide/drop-to-cover (2026-10-24) [PARTIAL]

The camera collision world in `re6_archive/examples/play.rs` now keeps collision flags and filters with `CAMERA_FILTER=0x3dbff3ff`, the native relaxed player mask (`FUN_00a453d0`). This removes the invisible `0x400000` crate-top boxes that native camera traces pass through, plus `0x400` ledge barriers by mask inference. On a clean s1200 sprint get-over (`CAP_FRAME=170 CAM_TRACE=1 SPAWN=-1106,400,3269 SPAWN_YAW=180 AUTOMOVE_AT=0,0,0,1.5,0,1 AUTOSPRINT_AT=1.6-99 scripts/re6cap.sh /tmp/getover.png s1200`), the camera records zero collision hits; 179 now moves forward in the actor's authored 180° root frame and its −100 cm clip descent no longer snaps the final ~46 cm to the floor in one update. Native reference is `traces/re6-trace-cover-20261023-191144.jsonl` (77→179→4, rows 64–74). Camera collision pulls in immediately and eases release at 5 cm per 60-fps frame, fitted to native obstruction traces 182742 rows 1025/1036. The viewer additionally floors the collision distance at 20 cm (`CAM_MIN_DIST`, default) so the eye cannot collapse onto the head pivot, and caps eye movement at 40 cm per 60-fps frame (`CAM_MAX_STEP`, 0 disables; entries 33/2 are 180°-opposed) so an entry switch pans instead of teleporting. While action 129 (low-cover loop) runs, the floor rises to 110 cm (`CAMERA_COVER_MIN_DIST`): native 129 cameras sit 117–221 cm from the root across 1598 rows of the cover traces (`re6-trace-cover-20261020-*`, p5 167 cm, median 175.5 cm), so pulling inside that is a viewer artifact. The floor is the trace minimum, not the median, so genuine wall pull-in stays possible. The same rows put the native 129 eye 96.5–110.6 cm above the root (median 103.1 cm). The authored low-cover entry sits at exactly 100 cm — the s1200 track-ledge top — so the obstruction ray grazed the `0x28200` face; while 129 runs the viewer lifts the eye to 103 cm (`CAMERA_LOW_COVER_EYE_Y`) before the ray is cast, which clears the ledge without ignoring any collision flags.
The slide-to-cover free yaw follows native through entry 33: the viewer's 81 body is BankSet **B**, whose camera entry is 33 (keyed local eye `[-30,175,−125]` → `[50,100,135]`), not entry 4. Entry 33's keys produce the native +147/−133 swing while `cam.yaw` is left alone; at the 81→129 handoff the yaw flips by π (`prev_body`, `cam.yaw += π`) because entry 33's last local pose and entry 2's first are exact negatives, so the eye/view stay continuous while the frame changes. Entry crossfades use `orbit_blend()` — eye/target offsets rotate around the player root instead of a Cartesian lerp, which used to pass through the player and make `target − want` collapse (the "upside-down clock" spin); `last_view` guards any residual degenerate view.

**Blend cautions (2026-11-12) — do not regress these:**
- `orbit_blend(new, old, root, t)`'s `t` is the **old** pose's weight, because the xfade timer counts down (`total → 0`). `t=1` must equal `old` and `t=0` must equal `new`. Flipping it holds the old camera through the whole fade and releases it at the hand-off (the slide read as a 78→103→88 cm bob). Regression guard: `orbit_blend_holds_old_pose_at_fade_start_and_new_at_end`.
- Do **not** ease `cam.yaw` while a keyed camera entry is playing. Entry 33's keys already swing 81 from +147 to −133 world z; an extra yaw chase double-rotates it and ends 180° out. The 81→129 handoff is a **frame-yaw +π flip** (`FollowCam::prev_body`), not a yaw chase.
- Never Cartesian-lerp opposed `CamPose`s. Use `orbit_blend`; a straight `lerp` crosses the player root, collapses `target − eye`, and `looking_to` produces a roll ("upside-down clock").
- `cam.last` is the **pre-smoothing** pose. If you add a second transition stage, blend the final (post-`smooth_camera`, post-collision) output instead of re-blending the pre-smooth pose; otherwise the smoother lags the fade and the eye overshoots.
- All camera floors are viewer-only: 20 cm base (`CAM_MIN_DIST`), 40 cm/frame step (`CAM_MAX_STEP`), 110 cm while 129, 103 cm low-cover eye lift. Native traces carry no pull-in minimum; do not present these as native constants.

**Native 81 is captured** (2026-11-12 15:23 `slide-81` run, `traces/re6-trace-slide-81-20261112-152354.jsonl`): three clean **411→81→129** sequences at the s1200 track ledge, root Y **100→0**. During 81 the eye stays **118–143 cm above the world ground** (above the 100 cm ledge top) while the actor crosses, then settles at **97.3 cm** above the root, **169–172 cm** behind; native 129 sits at **95–97 cm**, 169–172 cm. So native never collapses; the four viewer hits were the authored 100 cm height being coplanar with the ledge top. The 103 cm lift is 6 cm above this route's native 97 but is the safe side of the graze — retest before retuning. An earlier 15:15 run on the flat container yard captured **411→453→129** instead (root stayed y=400; 453 eye 37–98, 129 98/173), which is why row 81 `pl_act_sliding_1m_down_to_cover` needs the real 1 m drop. Entries 33 and 2 still meet with opposing 180°-rotated endpoint poses, so don't change yaw or ignore collision flags. `bash scripts/run_trace.sh slide-81` remains the repeat profile; the broader `camera-traversal`/`cover` profiles are unnecessary.

Validation: `cargo test --release --example play` passes 116/116 (2026-11-12); headless get-over reports zero `cam_hit` lines. The native 81 camera trace exists now (`re6-trace-slide-81-20261112-152354.jsonl`).

### s1200 reopened-square and subway drops (2026-10-24) [PATCHED; viewer retest pending]

The user's `drop-down` capture is `traces/re6-trace-drop-down-20261024-083123.{jsonl,pad.jsonl,timeline.txt}`. It records three 1 m action63 climbs, five action66 drops (three from y≈350 to y≈100 at the reopened square sections, followed by y≈700→350→100 at the second location), and three action74 runs across the same height band. The action74 samples move horizontally with near-constant y; they are not evidence for a vertical drop, so action74 is deliberately not added to root traversal. **Superseded 2026-11-05:** action74 is `pl_act_down` tflags 0x10, a sprint *leap* — see "Sprint gap leap (74)" below.

`re6_archive/examples/play.rs` adds a separate `prompted_drop_surface_delta` probe, called only on an A/interact press. It accepts supported, wide landings 135–400 cm below, checks the same edge/wall conditions as the 1 m probe, then dispatches the existing action66 root-motion/landing path. The 70–135 cm action64 probe and action63 climb remain unchanged. The new regression checks 250/350 cm drops, rejects an intervening non-traversal wall (`0x14000`), confirms no action without an interact press, and covers source-floor hold/lower-floor clamp. It does not add a special action74 implementation.

The focused probe test passes 1/1, and `cargo test --release --example play` passes 87/87. Headless action66 captures from native starts at y=350 and y=700 both landed grounded at the expected y=100 and y=350 floors, respectively (within about 10 cm of traced endpoints). Interactive retest remains pending for both prompted drop areas and sprint-over. The native drop trace has no camera fields; the 81→129 camera comparison still needs `bash scripts/run_trace.sh camera-traversal`. Do not claim the reopened-square sprint action is fixed from the drop trace alone.

### Track→platform step-up: alignment, edge suppression, traversal-end escape (2026-10-24) [PARTIAL]

User report: at the s1200 track→platform edge (100 cm face at z=405, `0x28200` + `0x400` barrier) the
viewer sometimes played the "slide over" hop instead of the `pl_act_1m_up` climb, clipped the legs on
the platform lip, and left the player stuck inside a wall-side box after hopping over it.

- **Climb alignment [PARTIAL].** CoA clip 2 (`0x402`) reaches its full 100 cm at f42 with root z 28.7
  (`probe_rooty`), and native tops out at the face (drop-down 083123: y 248→350 while z 428→401).
  The old fixed 47 cm start (`TRAVERSE_CLIMB` in `traversal_face_distance`) finished the vertical
  18–21 cm in front of the face: headless y reached 100 at z=384 with the face at 405, so the actor
  floated over the tracks and clipped the lip. `CLIMB_TOP_OUT_DISTANCE = 28.7` plus
  `traversal_start_offset` (a climb is never pulled *away* from the edge; drops keep the native
  two-way pull) puts the top-out at z=402.
- **Wrong-animation gate [PARTIAL].** The open-space walking+A get-over (77/78→179, the native T10
  bug the viewer reproduces) was suppressed only inside the 75 cm request reach, so a pad A press
  (A = sprint + interact) slightly farther out fell through to the hop. `traversal_surface_ahead`
  now checks ledge/prompted-drop/stair within `GET_OVER_SUPPRESS_REACH = 150`; the request probes
  keep 75/105/110 cm.
- **Traversal-end escape [PARTIAL, viewer-only].** The get-over world omits prop shells (a vaulted
  box would otherwise block the hop) and the swept-sphere mover cannot leave an overlap it starts
  in (BI-017). `prop_escape_delta` pushes the actor out through the nearest prop face when a
  root-driven traversal releases inside a closed prop. This is a continuity safeguard, not native
  depenetration parity.
- **Ghidra [STATIC ANALYSIS ONLY]:** the traversal request "callers" in the traces are the return
  sites inside per-action request thunks (`0x00a583a0` 63, `0x00a583c0` 64, `0x00a58460` 66,
  `0x00a58930`-family 71/72/81), referenced only from the action-table initializer `FUN_00ac8a70`;
  the surface-height decision predicate was unlocalized here — **resolved 2026-10-24, see
  "Traversal gate: prompt conditions, ledge block and height buckets" at the end of this file.**
- **Verification:** play example suite 91/91 (climb placement, edge suppression, face-penetration
  and prop-shell escape regressions), library 108 passed/1 ignored, `git diff --check` clean.
  Headless s1200 repo: `CAP_FRAME=200 PROBE_TRACE=1 TRACE=1 SPAWN=1000,0,380 SPAWN_YAW=0
  AUTOINTERACT_AT=1.0 scripts/re6cap.sh /tmp/x.png s1200` → request 63; sprint-up
  (`SPAWN=1000,0,340`, `AUTOSPRINT_AT=0.2-99`) → 71→A/44→A/236; sprint-down
  (`SPAWN=1000,100,430 SPAWN_YAW=180`) → 72→A/238→B/40; crate get-over unchanged
  (78→B/48→B/46).

#### Follow-up (same day): placement applied at entry + skeleton-vs-face clamp [PARTIAL]

User retest: the wrong-animation fix held, but step-up still clipped legs for Leon and Helena
(sprint) and for Leon's plain A mount. Two corrections:

1. **The 47 cm start was right** (native 63 stands ≈42–45 cm from the face and tops out ≈11 cm
   from it — drop-down 083123: actor z 435 → 401 with the face at 390). The 28.7 cm constant from
   the first pass measured only where CoA clip 2's vertical ends. `CLIMB_START_DISTANCE = 47.0`.
2. **The edge-aligned start is a placement, not a ramp.** Native jumps the actor onto the start
   before the clip runs (trace 083123: z 484 → 424 in ≈0.2 s). The viewer spread it over 0.25 s,
   so the clip's forward root outran it (sprint climb started 40 cm out instead of 105) and the
   authored reach played from the request position. `begin_traversal` now returns the offset and
   the caller applies it immediately; 81 keeps its slide-line `traversal_align`.
3. **`step_face_penetration` [PARTIAL, viewer-only]:** root traversals play their authored root
   regardless of geometry, so a limb authored to reach over the edge can poke through the vertical
   face. The posed skeleton (all `Player::joints`) is measured against the ledge plane recorded at
   entry (`Player::traversal_wall`) and the actor is pushed back by exactly the penetration
   (cap 20 cm/frame), counting only points >5 cm below the step top and ≤30 cm past the face. The
   deep-stride case is deliberately ignored (pushing for it ratcheted Helena off the ledge). Because
   it uses the posed bones, imported characters need no per-model numbers.
4. `prop_escape_delta` now requires all four axes to hit prop faces within `radius + 10 cm`.

Headless s1200 (`SPAWN=1000,0,340`, face z=405, platform y=100): `CHAR_ID=0/1` × stand/sprint all
finish grounded on the platform at (1000,100,445) / (1030,100,1107); zero frames with a toe inside
the step volume (`LEG_TRACE=1`). Crate get-over 78→B/48→B/46 and sprint drop 72→A/238→B/40
unchanged. Remaining known artifact: the clip's own deep stride dips a foot ≈10 cm under the deck
at the end of the climb — a pose/IK issue, not body collision (no foot IK in the viewer).

### Targeted verification: slide camera and exhausted-sprint differential (Ghidra)
- **2026-10-17 update [IMPLEMENTED, superseded by Sweep 77]:** slide (411) requests `mCameraList[32]`; the viewer now selects it from LMT collection 2 rather than a `SlideCamera` action-specific resource. Keyed Hermite and entry crossfade are implemented. Sweep 77 update below covers the recovered roll and 415 camera; 446/get-up remains unverified.
- `FUN_00abf930` permits 411→415 on layer-0/coll-0 event31 (clip 200, frames 30–60); 415 init `FUN_00dca570` sets posture/weapon bits, not yaw. `FUN_00a5ae90`'s 415 branch exits before normal `FUN_00fa7f00` yaw-setting, and neither it nor evaluator `FUN_00abfb20` performs a camera-yaw flip.
- Follow camera `FUN_0062c840` uses player `+0x4e68` bit2 / `+0x4edc` for vertical blend and removes `DAT_015163bc` when low-posture bit4 is set; `FUN_00cc6d30` supplies camera-profile parameters. `FUN_00a54170` returns current camera yaw for relative heading. The native follow is posture/profile-aware, but no discrete 415 yaw snap or pitch change was established.
- Ghidra found no action-specific camera yaw write in 415 init/evaluator or `FUN_0062c840` follow. Viewer `player_move` accumulates the authored root-yaw delta and advances camera yaw throughout action415 at 4.0 rad/s, then continues smoothly until aligned; this exposes the turn without snapping and restores camera-relative aim, with pitch unchanged.
- Sprint gate hypothesis is **false on inspected native paths**: `FUN_00a68e30` gates on `+0x4e68` bit3 and phase `+0x5048`; both exhausted and ordinary entry use state0/action8→intent `0x10`→phase `0xf`, with held intent selecting mode `0x11`. Exit waits on `FUN_004738f0(0)` / `FUN_00fa8170` layer-0 motion-state byte `+6` bit2. No exhaustion-only start-evaluator latch or event gate was found.
- `+0x2a08` bit3 changes exhausted run-bank/rate behavior, not the sprint phase gate. `FUN_00a57d90` routes to exhausted melee action391 (or 373 for one descriptor), not sprint. `FUN_00ab8d90` reads L0 event31 / `+0x4e78` bit14 or `+0x4e68` bit28; `FUN_00a47840` exits to action1. In `pl0000AcA.lmt`, blocks80/81 are paired 171-frame one-shots (L0 root/legs, upper torso/arms). Viewer now pairs motion0x550, holds body control until completion, and fades its upper overlay before locomotion resumes. Exhausted locomotion's InA upper bank is intentionally retained, so its authored tired hand pose may remain while stamina is depleted. Sprint jitter remains unresolved; no sprint gate was added.

## Sweep 22 — prone reload exits and prone-fire request arbitration (BH6.exe, Ghidra) **[C] [PARTIAL]**
Request bytes use `uPlIntel+0x484+index`; action IDs are action-table indices. Callback table `0x01769db8` stores evaluator pointers; action 434's slot is `0x0176a480`.

- **New discovery 1 — prone reload 434 has explicit recovery exits.** Its evaluator is `FUN_00ab9180`. With Aim `req[34]` (`uPlIntel+0x4a6`) clear, `FUN_00a532c0()==1 && !FUN_00a44550()` requests action **688** (`pl_act_dying_loop`) through `FUN_00a49630`; `FUN_00a44550` checks whether `player+0x3aac` equals zero, so the branch is the HP-1 critical state while the bleed-out timer is nonzero. Otherwise, if `FUN_00a4a9e0(1)` allows standing, `FUN_00a5ae10` selects get-up **446–449** using HP and `player+0x4e78` bit 2. This is a reload-specific route into dying/get-up, not just a return to prone-ready.
- When `FUN_00a532c0()!=1`, `req[431]` at `uPlIntel+0x633` and `req[432]` at `+0x634` route through `FUN_00a49110(0x8000/0x10000)` to actions 431/432. Action completion is `player+0x4e68` bit 28; while clear, the evaluator calls `FUN_00a45da0` and `FUN_00a57ae0` and remains active.
- **New discovery 2 — prone fire arbitrates weapon/selection requests and prone movement before shooting.** `FUN_00ab8f70` is the callback for action **416** and prone-fire actions **423–426/433**. Its normal request path requires `FUN_00a532c0()!=1` and `FUN_00a4b320(1)==1`; it processes weapon-change request 38 (`+0x4aa`), requests 41 (`+0x4ad`) and 42 (`+0x4ae`) first, then prone actions **430, 429, 431, 432** from bytes `+0x632,+0x631,+0x633,+0x634` in that order via `FUN_00a49110` flags `0x2000,0x4000,0x8000,0x10000`. The helper maps those plain flags directly to action IDs. If `FUN_00ab6710` permits and Fire `req[36]` (`+0x4a8`) is set, it invokes `FUN_00a67f00`. `player+0x4e68` bit 28 hands off to `FUN_00ab6650`; before completion, pose/aim maintenance uses `FUN_00a45da0` and `FUN_00a57ae0`.
- **Collateral:** action 416 (slide fire) shares `FUN_00ab8f70`. Gate `FUN_00a4b320(1)` requires `player+0x4f48 >= DAT_01734740`; mode 0 also checks `player+0x46c8`, actor state, and event conditions (including event 31 in states `0x200/0x400`). Weapon handlers scan a 24-entry table at `player+0x46e0` (record stride `0x1c`, byte `+5` participates in selection); selection words are at `player+0x46d8/+0x46dc`. `FUN_00a47ba0` emits action 42/43 or variants 437/473 from computed flags. `FUN_00a45d60` returns `player+0x4e88` only when its byte is below 8; values ≥8 are returned as zero. `FUN_00a49110` has alternate flag paths for other callers, but these prone calls use plain flags. Threshold/bitfield meanings, authored fire event windows, and direction-name semantics remain unknown.

Full static decompilation and limitations: [ANIMATION_FORMAT.md §7.28](ANIMATION_FORMAT.md). Action-table references: [ACTION_TABLE.md](ACTION_TABLE.md).

**[PARTIAL] Viewer status:** `combat.rs` and the `play` example wire action 434 recovery through the HP/`+0x4e78` get-up selector plus shared 423–426 movement, queued-fire replay, and completion. Native req-byte eligibility, exact stand gate, req[38]/[41]/[42] handler outputs, and weapon cadence remain unmodeled/approximate.

## Sweep 23 — prone equipment, cover, and turn handoffs (BH6.exe, Ghidra) **[C] [PARTIAL]**
Callback pointers are in table `0x01769db8`; action IDs are table indices, not animation IDs. Motion-finished is `player+0x4e68` bit 28.

- **Discovery 1 — low-posture equipment/fire actions share a completion selector.** Actions 435–438 (`weapon_change`, `wepmode_change`, `hand_type_change`, `weapon_fire`) share `FUN_00ab3320`; their callback entries are `0x0176a484`, `0x0176a488`, `0x0176a48c`, `0x0176a490`. Before bit 28, the evaluator maintains pose/aim through `FUN_00a45da0` and `FUN_00a57ae0`. At completion, `player+0x4e68` bit 5 set calls `FUN_00a49020` → action **456** (`pl_act_motion_ex`, tflags `0x2`); bit 5 clear calls `FUN_00a49050`, which refreshes pose then requests action **427** (`pl_act_lying_down_weapon_ready_loop`). This reveals a shared continuation-vs-return gate across four low-posture actions; bit-5 semantics remain unidentified.
- **Discovery 2 — prone/slide-to-cover completion chooses a cover-loop variant from `player+0x4e88`.** Actions 450/451 (`pl_act_lying_down_to_cover`) and 452/453 (`pl_act_sliding_to_cover`) share `FUN_00ab3410`; callback slots are `0x0176a4c0`–`0x0176a4cc`. Once bit 28 is set, `FUN_00a45d60` returns `player+0x4e88` only when its byte is `<8`, otherwise 0. `FUN_00a48730` then requests action **87** (`pl_act_cover_wall_loop`, tflags `0x4`) if selector bit 2 is set, else action **129** (same class, tflags `0x8`). The helper also contains routes 184/222 for selector bit `0x40`, but these cannot be reached from this evaluator because its selector is sanitized to 0–7. `FUN_00a451b0(3)` samples `player+0x4e68` bits 19 and 12 before the same selector helper; their semantics and the byte's side/orientation meaning are unresolved.
- **Collateral — prone-turn completion enters the prone-move resolver for two variants.** Actions 461–465 share `FUN_00ab3af0`; callback slots are `0x0176a4ec`–`0x0176a4fc`. At bit 28, only current action (`player+0xf58`) 462 or 463 calls `FUN_00a49090` with the result of `FUN_00a45d60(0x20)`. That helper sanitizes `player+0x4e88` to 0–7, so `FUN_00a49090`'s `0x4000000` and `0x20` branches cannot fire; it calls `FUN_00a45da0` and requests action **428** (`pl_act_lying_down_weapon_ready_move`). Other variants 461/464/465 go directly to action **456** (`pl_act_motion_ex`). Incomplete actions do not take these exits.

Evidence: Ghidra disassembly/decompilation of `FUN_00ab3320`, `FUN_00ab3410`, `FUN_00ab3af0`, `FUN_00a45d60`, `FUN_00a451b0`, `FUN_00a48730`, and `FUN_00a49090`; action names/tflags cross-checked in `ACTION_TABLE.md`.

**[PARTIAL] Viewer status:** Actions 435–438 route the modeled bit-28/bit-5 completion to 456 or 427; tested prone-turn completions 462/463→428 and 461/464/465→456 are also wired. Equipment handler outputs, native event production, and StateOnly motion timing remain unmodeled; cover routes are excluded.

## Sweep 24 — locomotion/prone state-word population before completion callbacks (BH6.exe, Ghidra) **[C] [STATIC ANALYSIS ONLY]**
Action IDs are table indices. This pass traces the `+0x4e68` completion lifecycle and the `+0x4e88` byte consumed by the prone/cover exits; it does not identify a writer for `+0x4e88`.

- **Per-action reset then init writes:** action initialization calls `FUN_00a75530` (`uPlayer` vtable `+0x1cc`), which clears the three dwords at player `+0x4e68/+0x4e6c/+0x4e70` (`param_1[0x139a..0x139c]`). The action init rebuilds `+0x4e68` via `FUN_00a45ec0` (ORs a mask); table flags can also map through `FUN_00a55db0`: flag masks `0x4/0x8/0x40/0x1/0x2/0x800/0x10` OR register bits `12/13/19/14/15/16/4`, respectively (it also writes `+0x2f80 = DAT_01511320` for flags `0x4/0x8` when `param_3==1`). Slide init `FUN_00dc9fc0` sets `+0x4e68` bits 4 (`0x10`, low posture) and 2 (`0x4`, raised weapon), then configures aim/fire state (`FUN_00a55e40(0)`, `+0x4f4c = DAT_01511320`). Turn init `FUN_00dca570` sets the same two bits and calls `FUN_00a55e40(1)`. Thus these state bits are rebuilt on action entry, not carried as an unqualified previous-action word.
- **Completion is a later runtime write:** `FUN_00da4650` calls `FUN_00fa8180`; when it reports finished and this action object's byte `+0x14` is still zero, it ORs `0x10000000` (bit 28) into `player+0x4e68` via `FUN_00a45ec0`, then marks the action byte nonzero. Evaluators such as `FUN_00ab3320`, `FUN_00ab3410`, and `FUN_00ab3af0` consume that bit as their completion gate. `FUN_00a45ec0(this, mask)` is simply `player+0x4e68 |= mask`.
- **Context gates before cover completion:** `FUN_00a451b0(3)` maps `player+0x4e68` bit 19 to result mask `0x40`, bit 12 to `0x4`, bits 13/4 to `0x8/0x10`, and bits 14/15/16 to `1/2/0x800`. `FUN_00ab3410` checks the `0x40` result first, then `0x4`; otherwise it reads the same context byte via `FUN_00a45d60` and dispatches through `FUN_00a48730`. The byte is clamped to 0–7 (`MOV CL,[ECX+0x4e88]; CMP CL,8; SBB AL,AL; AND AL,CL; RET`); observed cover actions are 87 when sanitized bit 2 is set and 129 otherwise. The helper's pseudo-arguments in decompiler output do not select an offset: the machine code reads the fixed `ECX+0x4e88` field.
- **Prone-turn collateral:** on bit 28, `FUN_00ab3af0` tests current action `+0xf58`; for 462/463, the sanitized `+0x4e88` value reaches `FUN_00a49090`. Since it is 0–7, the resolver's `0x20`/`0x4000000` tests cannot match; the observed path refreshes pose and requests 428. Other variants request 456. For actions 435–438, `FUN_00ab3320` separately branches on `+0x4e68` bit 5 at completion (456 vs 427); this pass did not establish that bit's writer/meaning.
- **Producer boundary / unresolved:** the inspected slide/turn initializers do not write `+0x4e88`; Ghidra evidence here establishes its fixed-offset read, `<8` sanitizer, and downstream use, but not how/when its byte is populated or what selector values 0–7 mean. Do not label its bit 2 as a specific cover side. No environmental collision-register write was demonstrated by these paths.

Static evidence: `FUN_00a75530`, `FUN_00a45ec0`, `FUN_00a55db0`, `FUN_00dc9fc0`, `FUN_00dca570`, `FUN_00da4650`, `FUN_00a451b0`, `FUN_00a45d60`, `FUN_00ab3320`, `FUN_00ab3410`, `FUN_00ab3af0`, `FUN_00a48730`, and `FUN_00a49090`. Exact transition/evaluator notes remain in Sweep 20 and Sweep 23.

## Sweep 25 — cover weapon-ready loop arbitration and stage exit (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
Action IDs are table indices; request bytes are at `uPlIntel+0x484+idx`. Ghidra callback table base is `0x01769db8`.

- **Discovery 1 — Aim release from the cover weapon-ready loop is stage-routed.** Actions **172** (`pl_act_cover_wall_weapon_ready_loop`, tflags `0x808`) and **261** (same class, tflags `0x848`) share `FUN_00abf570`; their callback slots are `0x0176a068` and `0x0176a1cc`. If Aim `req[34]` (`uPlIntel+0x4a6`) is clear, the evaluator calls `FUN_00a47ae0`. That helper loads a stage-table value at `DAT_017cf49c + 0x412a4 + *(int *)(DAT_017cf49c+0x20)*0x3ce4`: value `0x226` requests **496**; value `0x227` requests **35** (`pl_act_weapon_ready_end`) when signed `player+0x4e84 < 0`, otherwise **504** and `FUN_00ab6d30`; all other values request 35. `FUN_00ab6d30` clears player dwords `+0x830/+0x834/+0x838/+0x83c/+0x848/+0x84c/+0x850` and writes `DAT_0180ba00` to `+0x85c`; meanings of those fields and selector values are not inferred. This is a native stage/context continuation, not a universal cover-loop exit.
- **Discovery 2 — cover-loop directional-dive requests preempt weapon actions and resolve contextually.** `FUN_00ab6360` first checks `req[420/421/422]` at `uPlIntel+0x628/+0x629/+0x62a`; these are the table's directional-dive actions. For 420 it samples `FUN_00a451b0(3)`: mask `0x48` diverts via `FUN_00a48ca0` to action **131** (`pl_act_cover_wall_end_to_ready`); otherwise `FUN_00a48d80` receives selector flag `0x2` and normally requests **420**; its `FUN_004805e0` context result `0x119/0x11a` selects **270/268** instead. Requests 421 and 422 call `FUN_00a48d80` with flags `0x4/0x8`, which request **421/422**. The evaluator then returns on a handled dive request. Otherwise, Fire `req[36]` (`+0x4a8`) is evaluated through `FUN_00ab9fd0`; then weapon change `req[38]` (`+0x4aa`) → `FUN_00a59c10`, request 41 (`+0x4ad`) → `FUN_00a74270`, reload `req[37]` (`+0x4a9`) → `FUN_00a59870`, and request 56 (`+0x4bc`) → `FUN_00a5a350`. If none handles a transition, it calls `FUN_00a45da0` and `FUN_00a57ae0` to retain/update aim pose. This is state-specific short-circuit order; it does not identify the physical input producer or clip identity.
- **Collateral — context-based loop/cover routing:** if Aim remains held but request byte `+0x530` is zero, `FUN_00abf570` passes the result of `FUN_00a451b0(3)` and the sanitized selector from `FUN_00a45d60` to `FUN_00a48b60`. `FUN_00a451b0(3)` samples `player+0x4e68` bits 12, 13, 4, 14, 15, 16, and 19 into masks `0x4/0x8/0x10/0x1/0x2/0x800/0x40`; `FUN_00a45d60` reads `player+0x4e88` and zeros values ≥8. `FUN_00a48b60` dispatches based on selector bits: selector bit 2 clear selects 145/146 from bits 0/1, while bit 2 set selects 102/103; do not assign side/orientation semantics to the selector.
- **Pre-boundary focused resweep (2026-10-15):** the original live run found rows419–422 at `0x00abf710` but no Ghidra function symbol, so it captured raw disassembly through `RET 0x4` at `0x00abf928`, before `FUN_00abf930`.
- **Post-boundary follow-up (2026-10-15):** the user created the function in Ghidra Script Manager; the loaded `BH6.exe` now decompiles `FUN_00abf710` as `void __thiscall FUN_00abf710(int param_1,int param_2);`. Four DATA xrefs at `0x0176a444/0x0176a448/0x0176a44c/0x0176a450` map the callback to rows419–422. Its bit29+Fire req[36] early return precedes the shared event31 + clear req[34] + `FUN_00a4a9e0(1)` recovery path to `FUN_00a5ae10`; the callback also has event `0x11`, bit28, context/state branches through `FUN_00a47a50`/`FUN_00a47c30`, and `FUN_00ab6650` fallback. This confirms the same recovery selector is used by `FUN_00ab2f70` for rows430–432, but does not prove the independent callback-table paths receive the same runtime object or establish helper/field semantics.

Evidence: `Resident Evil 6/scripts/re6_sweep.py 25-26` now decompiles `FUN_00abf710`, records its xrefs, and verifies `c2 04 00` at `0x00abf928`; post-boundary log `/tmp/re6-sweep25-26-boundary-followup.log`. Static only; no live animation playback verification.

## Sweep 26 — damage-lying recovery and damage-reaction continuations (BH6.exe) [PARTIAL]
Action IDs are table indices; request bytes are at `uPlIntel+0x484+idx`. The callback table is `0x01769db8`. Native evaluator branches are now wired/tested from explicit viewer state, request, and event snapshots; clip identity/timing and live event production remain unresolved.

- **Discovery 1 — damage-lying loops have a branched recovery matrix, not one generic get-up.** Actions **588/590** (`pl_act_damage_lying_loop`, tflags `0x40/0x80`) share evaluator `FUN_00ab45e0`. In priority order: `player+0x4e68` bit 29 plus `uPlIntel+0x4a6` routes through `FUN_00a49300` to **585/586** (`pl_act_buttobi_damage_to_lying`, chosen by state bit 5); bit 30 plus `FUN_00a4a9e0(1)` allows request `uPlIntel+0x741` to route through `FUN_00a492b0` to **701/702**, or request `uPlIntel+0x488` through `FUN_00a49260` to **591/592** (`pl_act_damage_gets_up`, chosen by bit 5). Otherwise, bit 28 plus the same predicate routes to 591/592; if that predicate is false, bit 5 selects **456** (`pl_act_motion_ex`) versus **427** (`pl_act_lying_down_weapon_ready_loop`). The mode-1 predicate is now exact at the byte level: it returns `AL=0` when `*(float *)(player+0x4f68)>5.0`; otherwise `AL=1` iff bit 18 of `*(uint *)(player+0x301c)` is clear. Raw instructions show callers test `AL`; Ghidra's decompiler's upper `in_EAX` bits are not part of the result. The meanings of those fields, request `+0x741`, and state bit 5 remain unresolved; these are observed branches, not interpreted semantic names.
- **Discovery 2 — shared damage callbacks use an L0 motion-event gate and context-sensitive continuation priority.** `FUN_00ab3030` is assigned to damage/reaction actions including **585/586**, **593/594**, later `damage_common`, `damage_upper`, and `damage_ice` entries, and `damage_em3300` rows **643/644** (flags 0/1) as well as other later entries. Before its completion fallback, it requires `is_action_bit_set(player,0x1f,0,0)`: layer-0, collection-0 LMT event bit 31 (`player+0x4c0` bit 31 for this call). Within that gate, requests at `uPlIntel+0x631`, `+0x633`, or `+0x634` dispatch via `FUN_00a49110`; when `player+0x4e68` bit 5 is set, the alternative priority checks `+0x651`, `+0x654`, and `+0x655`. Once bit 28 is set, fallback also splits by bit 5 and `FUN_00a4a9e0(1)`: `FUN_00a49370` requests **587** (`pl_act_buttobi_damage_to_lying`), `FUN_00a49020` requests **456**, or `FUN_00a49050` requests **427**. The branch's state-bit semantics remain unresolved; event-frame timing for these damage actions is not established. This is a distinct callback/exit matrix from Discovery 1's 588/590 evaluator.

Evidence: `FUN_00ab45e0`, `FUN_00ab3030`, `FUN_00a49300`, `FUN_00a492b0`, `FUN_00a49260`, `FUN_00a49370`, `FUN_00a49020`, `FUN_00a49050`, and `FUN_00a49110` decompilations cross-checked against `ACTION_TABLE.md` entries 427, 456, 585–592, 593–594, 686/687, and 701–702. [PARTIAL] Viewer control flow is wired/tested. `Resident Evil 6/re6_archive/src/combat.rs::native_mode1_predicate_al` models and tests the exact low byte, but is not live-wired because playback snapshots do not expose `player+0x4f68`/`+0x301c`; `damage_lying_transition` still receives caller-supplied `can_stand`. StateOnly timing remains approximate.
- **Field-flow supplement (2026-10-15; read-only Ghidra search/decompilation):** the 50,877-function index returns four bodies containing `0x4f68`; `FUN_00acb940` updates that float and is called first by `FUN_00ace590`, which then invokes `FUN_00a68e30`. `0x301c` appears in 15 bodies; no literal `0x301e` hit was found. Whole-word writer `FUN_0129b6b0` is reached through `FUN_0129c340`, which `FUN_00fdadb0` and `FUN_00fdc680` call with their `param_2` state object; it copies one of the nested source words at `+0x2e28`, `+0x2e40`, or `+0x2e48` into `+0x301c` on flag-selected branches. In `FUN_0129c340`, high-byte bit 25 clear selects `+0x2e28`; otherwise bit 26 clear selects `+0x2e40`; otherwise `+0x2e48`. Thus bit18 is copied in the chosen whole word; source-word semantics and same-runtime-instance aliasing across the separate sync/recovery table paths remain unproven. `FUN_00530570` is a separate error-event writer; its xref at `0x0053122d` has no function owner and is not attributed to Player state. Search for `FUN_00a4a9e0` returns 18 code bodies and 28 xrefs, so the predicate is shared. This narrows field flow but still does not justify live-wiring `native_mode1_predicate_al` because the viewer snapshot lacks these raw source fields. Audit: `Resident Evil 6/scripts/re6_sweep.py 25-26`, `/tmp/re6-sweep25-26-recovery-gate-final.log`.

## Sweep 27 — get-up evaluator interrupts and completion routing (BH6.exe, Ghidra) [PARTIAL]
Action IDs are table indices. Callback pointer table base is `0x01769db8`; actions 446/448 use `FUN_00ab92a0` (slots `0x0176a4b0` / `0x0176a4b8`), while 447/449 use `FUN_00ab9360` (slots `0x0176a4b4` / `0x0176a4bc`). The action rows and tflags are in `ACTION_TABLE.md`.

- **Discovery 1 — get-up actions 446/448 have a higher-priority re-selection branch.** Before testing motion events or completion, `FUN_00ab92a0` checks `player+0x4e68` bit 29 **and** `player+0x4e78` bit 2. If both are set, it obtains the sanitized `player+0x4e88` byte through `FUN_00a45d60` and calls `FUN_00a5ae10` again, which selects a get-up action from HP and bit 2. This path can reselect the 446–449 family during the existing get-up action; meanings of bit 29 and the reason for re-selection are not established.
- **Discovery 2 — get-up completion has an authored-event early handoff and variant-specific fallback.** In both evaluator families, layer-0/collection-0 event bit 31 (`is_action_bit_set(player,0x1f,0,0)`) plus `player+0x4e78` bit 14 requests action **1** (`pl_act_walk_to_wait`) before motion-finished bit 28 is checked. If that event route is not taken, completion bit 28 sends 446/448 through `FUN_00a47790` to action **0** (`pl_act_wait`), but sends 447/449 through `FUN_00a478f0` to action **4** (`pl_act_walk`). Thus the two evaluator groups have distinct end-state continuations despite sharing the `pl_act_gets_up` class.
- **Collateral / limits:** `FUN_00a47840` is the shared early-event helper and requests action 1; `FUN_00a45d60` clamps `player+0x4e88` to 0–7 (invalid values become 0). Viewer status: [PARTIAL] tested HP/bit2 reselection and exit routes remain snapshot-driven; action446 uses B0xc6, action447 uses four L0/L1 + L2/L3 directional pairs (three trace-backed, positive-rear asset-inferred), action448 remains StateOnly, and 449 retains its prior fixed clip. The native blend caller and live event flags remain unresolved.

Evidence: Ghidra decompilation and disassembly of `FUN_00ab92a0` (0x00ab92a0), `FUN_00ab9360` (0x00ab9360), `FUN_00a5ae10`, `FUN_00a45d60`, `FUN_00a47790`, `FUN_00a47840`, and `FUN_00a478f0`; action IDs/names cross-checked against `ACTION_TABLE.md` 0–4 and 446–449. No LMT event-frame or native runtime playback claim is made.

## Sweep 28 — post-vault and cover-ready continuation routing (BH6.exe, Ghidra) [C] [STATIC ANALYSIS ONLY]
Action IDs are indices in `ACTION_TABLE.md`; request bytes are `uPlIntel+0x484+idx`, L0/coll0 event 31 is read by `is_action_bit_set(player,0x1f,0,0)`, and motion-finished is `player+0x4e68` bit 28 (`0x10000000`). This pass follows the 77/78 post-vault transition into actions 178–180; it does not establish clip identities or event timing.

- **Discovery 1 — post-vault variant 179 has a fixed walk completion, unlike variant 180.** Action 179 (`pl_act_getting_over_to_dash`, tflags `0x80000`) uses evaluator `FUN_00ab4770` at `0x00ab4770`; its callback slot is `0x0176a084` (`0x01769db8 + 179*4`). It does nothing until bit 28 is set, then reads the sanitized `player+0x4e88` selector through `FUN_00a45d60` and invokes `FUN_00a478f0`, which unconditionally requests action **4** (`pl_act_walk`). The selector does not alter the destination. No event-31 or request-byte branch occurs in this evaluator.
- **Discovery 2 — cover-wall-end-to-ready actions fan out to three distinct continuations on completion.** Actions 131, 175, 224, and 264 (`pl_act_cover_wall_end_to_ready`) share `FUN_00ab3290` at `0x00ab3290`, via callback slots `0x01769fc4`, `0x0176a074`, `0x0176a138`, and `0x0176a1d8` respectively (`0x01769db8 + idx*4`). Before completion bit 28, the evaluator calls `FUN_00a45da0`/`FUN_00a57ae0` to retain/update cover pose. On completion, priority is: `player+0x4e68` bit 5 → `FUN_00a49020` requests action **456** (`pl_act_motion_ex`); else `player+0x4e74` bit 5 → `FUN_00a47c30` with flag `0x10`, whose flag-0x10 branch requests action **308** (`pl_act_weapon_tame_loop`); else `FUN_00a49050` requests action **427** (`pl_act_lying_down_weapon_ready_loop`). The two state-word bits are tested in order; their semantic producers/meanings are not established. This cover-ready continuation fan-out is distinct from the cover-loop selector path and is newly mapped here.
- **Collateral — variant 180 supports an event-window run-stop interrupt and an input-selected completion.** Action 180 (same action class, tflags `0`) uses `FUN_00ab47b0` at `0x00ab47b0`; callback slot `0x0176a088`. Before checking bit 28, L0/coll0 event 31 combined with `uPlIntel+0x488` (`req[1]`) equal to zero requests action **7** (`pl_act_run_stop`) through `FUN_00a47950`. If that early branch does not fire, bit 28 completes the move: nonzero `uPlIntel+0x48c` (`req[2]`) requests action **8** (`pl_act_dash`) through `FUN_00a47980`; zero requests action **4** (`pl_act_walk`) through `FUN_00a478f0`. This evaluator’s conditions are already mapped for other traversal actions in Sweep 21; the new cross-reference is its use by action 180. `req[1]/req[2]` semantics are not inferred beyond these observed conditions.
- **Collateral — getting-over-to-cover completion shares the cover selector resolver.** Action 178 and table row 181 (class `count`) both point to `FUN_00ab2df0` (`0x00ab2df0`; action 178 callback slot `0x0176a080`). On bit 28, it reads `player+0x4e88` via `FUN_00a45d60` (values ≥8 become zero) and calls `FUN_00a48730`: selector bit 2 set requests **87**, otherwise **129**. These are `pl_act_cover_wall_loop` variants. This corroborates that the post-vault cover route is selector-resolved, rather than an unconditional action 178→cover-loop transition.

**Evidence and limits:** Decompilation/assembly of `FUN_00ab4770` (instructions `0x00ab4775–0x00ab479b`), `FUN_00ab47b0` (`0x00ab47b5–0x00ab4844`), `FUN_00ab2df0` (`0x00ab2df5–0x00ab2e20`), and `FUN_00ab3290` (`0x00ab3295–0x00ab3317`); helper checks of `FUN_00a47c30` (0x10 flag branch at `0x00a47c57–0x00a47c75`), `FUN_00a49020`, and `FUN_00a49050`; action rows cross-checked in `ACTION_TABLE.md`. Viewer inspection found no native evaluator bindings for actions 131/175/224/264 or 178–180 in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; findings remain [STATIC ANALYSIS ONLY]. LMT IDs, event-frame windows, bit/request semantics, and in-game timing remain unresolved.

## Sweep 29 — critical dying-loop crawl/turn arbitration (BH6.exe, Ghidra) [C] [PARTIAL]
Action IDs are table indices and request bytes are `uPlIntel+0x484+action_id`; callback table base is `0x01769db8`. `FUN_00a532c0()==1` is the HP-1 critical state; `FUN_00a44550()==0` means the bleed-out timer at `player+0x3aac` is nonzero. Viewer status: [PARTIAL] the player-only 688–691 priority/exit routes are wired/tested, but clips, timing, and live native event/request production remain unresolved.

- **Discovery 1 — dying-loop action 688 has a priority-ordered critical crawl/turn branch.** Its evaluator `FUN_00ab3fb0` is at `0x00ab3fb0` (callback slot `0x0176a878`). Earlier branches check request 59 at `uPlIntel+0x4bf` and Aim request 34 at `+0x4a6`; Aim uses `FUN_00a49660` to request action **691** (`pl_act_motion_ex`). Outside the critical condition, `FUN_00a4a9e0(1)` selects the existing recovery handlers `FUN_00a5ad60` / `FUN_00a5ae10`. Only while HP-state is 1 and bleed-out timer is nonzero does the hidden low-posture branch run: Fire request 36 (`+0x4a8`) first invokes `FUN_00a6e3e0` with flag `0x4000000`, whose flagged branch requests **392** (`pl_act_attack_ex`); otherwise request **690** (`+0x736`) goes through `FUN_00a49110`, then request **689** (`+0x735`) through `FUN_00a49090`; with neither request, action 688 remains active. The helper mappings are explicit: `FUN_00a49110(0x4000000)` submits action `0x2b2` (690), `FUN_00a49090(0x4000000)` submits `0x2b1` (689), and `FUN_00a49660` submits `0x2b3` (691). Thus native request arbitration prioritizes the lying-down turn over creeping movement, while fire preempts both.
- **Discovery 1 (continued) — creeping action 689 is a held critical-state loop with explicit turn and cancel exits.** Evaluator `FUN_00ab4120` at `0x00ab4120` occupies callback slot `0x0176a87c`. It remains in its maintenance path only while HP-state is 1, bleed-out timer is nonzero, request 690 (`uPlIntel+0x736`) is clear, Aim request 34 (`+0x4a6`) is clear, and request 689 (`+0x735`) remains asserted; that path calls `FUN_00a45da0` and `FUN_00a57ae0` to update aim/pose context. Request 690 takes priority and transitions to action 690; Aim, release of request 689, or leaving the critical/timer condition returns to action 688 via `FUN_00a49630`. The request-byte identity resolves the previously opaque `+0x735/+0x736` checks as `req[689]/req[690]`, not unidentified state flags.
- **Collateral — action 690 is a completion-bounded turn and shares its generic evaluator.** Action 690 is `pl_act_lying_down_weapon_ready_turn` (callback slot `0x0176a880`) and shares `FUN_00ab4480` with actions 392 and 583. When `player+0x4e68` bit 28 is set, the callback calls `FUN_00a49630`, which requests action 688; so the turn returns to the dying loop on completion rather than being proven to loop itself. The same callback therefore also returns actions 392/583 to 688 on bit-28 completion. A further adjacent route is action 691: its evaluator `FUN_00ab4210` returns through `FUN_00a49050` to action **427** on bit 28.
- **Collateral — request59 preempts the low-posture branch with tablet take-out actions.** Action688's earlier `uPlIntel+0x4bf` check (req[59]) calls `FUN_00a5a350` with flag `0x10`. Its normal route requires `FUN_00a532c0()!=1` and either `(short)player+0xf10 < (short)player+0xf12` or `*(float *)(player+0x3b00) < *(float *)(player+0x3b04)`; then `player+0x4e68` bit5 selects action475 (`0x1db`) versus 440 (`0x1b8`), both `pl_act_tablet_take_out`. These threshold fields' meanings remain unresolved; the helper also has a preceding linked-object test at `player+0x46c8` that can route to `FUN_00a485d0`.
- **Limits:** Request IDs and action names are cross-checked in `ACTION_TABLE.md`; bit 28 is the motion-finished gate. The req[59] comparison-field meanings, authored LMT clips/event windows for 688–691, and meanings of the fields tested by `FUN_00a4a9e0(1)` remain unresolved; the latter's AL-level mode-1 threshold/bit18 formula is recorded in Sweep26. Tablet/object req[59] and water routes remain static/out of scope; StateOnly visual timing is partial.
- **Discovery 2 — water actions 535/538 use an event/request fork plus distinct float-gate exits.** Callbacks `FUN_00ab50c0` (action535, slot `0x0176a614`, body `0x00ab50c0`–`0x00ab5145`) and `FUN_00ab51c0` (action538, slot `0x0176a620`, body `0x00ab51c0`–`0x00ab5245`) first test L0/coll0 event31 and request538 at `uPlIntel+0x69e`; when both are set, the vtable action request helper `FUN_00a47700` is given action `0x21a` (538). Otherwise, when `player+0x4f4c <= 0` and request535 at `uPlIntel+0x69b` is clear, action535 transitions to 537 (`0x219`) and action538 to 539 (`0x21b`). Their callback slots derive from table `0x01769db8`; action rows confirm each ID. Shared evaluator `FUN_00ab5450` (actions537/539) waits for completion bit28, then requests 535 if req[535] remains set, else 533. `player+0x4f4c` is a float gate here; its water-action semantics are unresolved (the offset is also used as a fire lockout elsewhere). This maps evaluator transitions, not water clip identities or animation timing.

Evidence: Ghidra decompilation and disassembly of `FUN_00ab3fb0` (`0x00ab3fb0`–`0x00ab4111`), `FUN_00ab4120` (`0x00ab4120`–`0x00ab420c`), `FUN_00ab4480` (`0x00ab4480`–`0x00ab44b4`), `FUN_00ab4210`, `FUN_00a49090`, `FUN_00a49110`, `FUN_00a49630`, `FUN_00a49660`, and the flagged path in `FUN_00a6e3e0`; action rows cross-checked against `ACTION_TABLE.md`.

## Sweep 30 — climb action completion, scenario gates, and variant handoffs (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
Action evaluator callback table base is `0x01769db8`; action IDs and class/tflags are cross-checked against `ACTION_TABLE.md` entries 556–568. `player+0x4e68` bit 28 is the motion-finished flag; this pass maps native action routing only and does not identify LMT clips or event frame times.

- **Discovery 1 — climb actions 558/559 can be diverted by a scenario-gated helper before their completion fallback.** Both use `FUN_00ac0000` (`0x00ac0000`; callback slots `0x0176a670/0x0176a674`). It first calls `FUN_00ab9d80` (`0x00ab9d80`). When that helper returns 1, it has already requested action **562** (`pl_act_climb_action`, tflags `0x232`) through `FUN_00a47730`, so the evaluator suppresses its normal completion route. The helper's common action-562 gate is `player+0x4e78` bit 19 clear and both `uPlIntel+0x6b1` and `+0x6b0` clear. It additionally recognizes global context values `0x228`, `0x2be`, and `0x3b6`; the latter two have height/time checks (`player+0x54` against `FUN_004b7680(...)+4` plus `DAT_01510a14`, and global `+0x412ac >= 0x3c`, respectively), and calls object/tag helpers `FUN_00449ff0` / `FUN_00fa1370`. If that helper does not take the branch, completion bit 28 maps action 558 (`0x22e`) to **557** (`0x22d`) and action 559 (`0x22f`) to **556** (`0x22c`). Meanings of the global context values, flag bytes, bit 19, and helper-return semantics beyond this observed routing remain unresolved.
- **Discovery 2 — climb actions 561/567 and cooperative catch 568 share a completion split controlled by `player+0x4e68` bit 14.** Their callback slots `0x0176a67c`, `0x0176a694`, and `0x0176a698` reference `FUN_00ab56a0` (`0x00ab56a0`). When bit 28 is set, bit 14 selects action **556** (`0x22c`) if set, otherwise action **557** (`0x22d`); before completion the evaluator leaves the action unchanged. This is a shared evaluator across regular climb variants and `pl_act_climb_coop_catch`, but does not establish which physical climb/catch direction the bit represents.
- **Collateral — actions 562/565/566 synchronize a status bit and have a conditional transition.** Their callback evaluator is `FUN_00ab5700` (`0x00ab5700`; table rows 562, 565, 566). Every evaluation sets or clears `player+0x4e74` bit 12 according to whether float `player+0x4f4c` is positive. A non-566 current action can request **560** (`0x230`) when `+0x4f4c <= 0` and `uPlIntel+0x6b4` is set. In context `0x2be`, a separate `FUN_004b7680` comparison can request 560; outside that context, completion bit 28 requests **557** (`0x22d`). Float/state semantics and context comparison meaning are unresolved.

**Evidence and limits:** Decompilation/disassembly of `FUN_00ac0000` (`0x00ac0000`–`0x00ac0068`), `FUN_00ab9d80` (`0x00ab9d80`–`0x00ab9ef4`), `FUN_00ab56a0` (`0x00ab56a0`–`0x00ab56fc`), and `FUN_00ab5700` (`0x00ab5700`–`0x00ab5887`); xrefs confirm callback slots above. Action IDs cross-checked against `ACTION_TABLE.md`. No corresponding climb action/evaluator binding was found in the searched `re6_archive/src/` and `re6_archive/examples/play.rs` paths; findings remain [STATIC ANALYSIS ONLY]. Ghidra action IDs do not prove animation identity, partner behavior, authored event timing, or visible pose.

## Sweep 31 — water-event routing and lightning-rod completion [STATIC ANALYSIS ONLY]
**Callback table base:** `0x01769db8`. Actions 522/525/530/531 (`pl_act_water_action`) reference `FUN_00ab4eb0` (`0x00ab4eb0`–`0x00ab4f7b`) at slots `0x0176a5e0`, `0x0176a5ec`, `0x0176a600`, and `0x0176a604`.

- **Discovery 1 — event-window flag priority selects among water-action continuations.** `FUN_00ab4eb0(int param_1,int param_2)` calls `is_action_bit_set(param_2,0x1f,0,0)` (L0/coll0 event31). If set, byte `param_1+0x68c` requests action 520 (`0x208`) first; otherwise byte `+0x692` requests 526 (`0x20e`); otherwise byte `+0x693` requests 527 (`0x20f`). Requests are formed through `FUN_00a45d60` and submitted with `FUN_00a47660`. If the event/flag fork does not request a transition, completion bit28 at `param_2+0x4e68` requests action 518 (`0x206`); if bit28 is clear, the current action remains. The `+0x68c/+0x692/+0x693` byte meanings, LMT clip identities, and event-frame timing are unresolved.
- **Discovery 2 — lightning-rod action 551 exits on motion completion only.** Action 551 (`pl_act_lightning_rod_action`, tflags `0x227`) points to `FUN_00ab55d0` at callback slot `0x0176a654`. When `player+0x4e68` bit28 is set, the evaluator passes `0x228` to `FUN_00a45d60` and submits it through `FUN_00a47700`, selecting action 552. No input or event31 test appears in this evaluator. The action-552 table pointer is `0x00ab54f0`, but Ghidra reports no function at that address; its continuation is unknown.
- **Status and limits:** both discoveries are [STATIC ANALYSIS ONLY]. Viewer searches found no matching action/evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; action metadata does not establish visible pose, interaction semantics, or clip identity. See [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.38, [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and the Sweep31 entry in [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

## Sweep 32 — damage-sticking and extended weapon-ready evaluator branches (BH6.exe, Ghidra) [PARTIAL]

Action IDs are indices in `ACTION_TABLE.md`; evaluator callback-table base is `0x01769db8`. Action 652's slot is `0x0176a7e8`, action 653's is `0x0176a7ec`, and action 656's is `0x0176a7f8`. `player+0x4e68` bit 28 is the action-finished gate; L0/coll0 event31 is tested using `is_action_bit_set(player,0x1f,0,0)`. This pass maps evaluator routes, not motion/clip identities or authored event-frame timing.

- **Discovery 1 — damage-sticking begin action 652 uses event31 plus mode/input gates to choose its next action [PARTIAL].** `FUN_00ab94a0` (`0x00ab94a0`–`0x00ab95c0`) first requires L0/coll0 event31. It obtains a mode-flag word from `FUN_00e05e30()`; if flag `0x1` and `uPlIntel+0x4a5` are both set, `FUN_00a443e0()==1` keeps the current action. Otherwise mode flag `0x200` selects a setup path (`FUN_00a44910`, `FUN_00ab6db0`) and then requests action **656** (`pl_act_ext_weapon_ready_loop`) through `FUN_00a49570`; with `0x200` clear it requests **655** (`pl_act_ext_weapon_ready_begin`) through `FUN_00a49510`. If that primary gate is absent, mode flag `0x20` plus `uPlIntel+0x601` requests action **662** (`pl_act_motion_ex`). If no event-driven branch handles, completion bit28 requests **653** (`pl_act_damage_sticking_loop`) through `FUN_00a494b0`.
- **Discovery 1 (loop continuation) — action 653 repeats the mode/input split without an event31 test, behind a state guard [PARTIAL].** `FUN_00ab95d0` (`0x00ab95d0`–`0x00ab96b6`) first calls `FUN_00ab6590`; when it returns 1, the evaluator exits. Otherwise it checks flag `0x1`/byte `+0x4a5` for the 655/656 follow-up, then flag `0x20`/byte `+0x601` for action 662. Unlike action 652, this callback does not test event31; it also has no generic completion-bit exit. Do not infer names for these mode flags, input bytes, `FUN_00a443e0`, or the guarded external state.
- **Discovery 2 — extended weapon-ready loop action 656 consumes a prioritized set of requests, not a generic fire request [PARTIAL].** `FUN_00ab96c0` (`0x00ab96c0`–`0x00ab9887`) first calls `FUN_00ab6590`; when that guard handles the context it returns immediately. Otherwise, mode flag `0x2` plus `req[36]` (`uPlIntel+0x4a8`) tries the fire branch: `FUN_00a52240()>0` requests **658** (`pl_act_weapon_fire`) through `FUN_00a495b0`; otherwise `FUN_00554210(FUN_00a45d60())==0`, `FUN_00a532c0()!=1`, and mode flag `0x10` can request **659** (`pl_act_weapon_reload`) through `FUN_00a5b1a0`, while the alternate checked path calls `FUN_00ab6ce0`. After this branch, priority continues with flag `0x10` + `req[37]` (`+0x4a9`) → 659; flag `0x4` + `req[38]` (`+0x4aa`) → `FUN_00a59c10` (weapon-change helper; may request **660**); flag `0x8` + `req[41]` (`+0x4ad`) → `FUN_00a74270` (mode-selection helper; may request **661**). With none handled, clear Aim `req[34]` (`+0x4a6`) requests action **653**; held Aim calls `FUN_00a45da0` and `FUN_00a57ae0` to maintain pose/aim.
- **Collateral — shared mode/state guard selects the sticking-end action [STATIC ANALYSIS ONLY].** `FUN_00ab6590` reads mode index `FUN_00a45d90()`, which is `(player+0x2a08 >> 4) & 0x3f`. For indices 2–5 or 13–15, `player+0x3aa8<=0` requests action **654**; index 17 requests 654 when `player+0x4e8c==0` or `FUN_005e4350()` is true. The helper returns 1 after requesting 654, suppressing the other per-frame paths. `FUN_00e05e30()` reads the mode flags from `DAT_0178f228 + index*0x34`; these raw mode IDs/flags and thresholds are not semantically identified.

**Evidence and status:** Ghidra decompilation/disassembly of `FUN_00ab94a0`, `FUN_00ab95d0`, `FUN_00ab96c0`, `FUN_00ab6590`, `FUN_00e05e30`, `FUN_00a45d90`, and request helpers `FUN_00a494b0`, `FUN_00a494e0`, `FUN_00a49510`, `FUN_00a49570`, `FUN_00a495b0`, `FUN_00a5b1a0`; action rows 652–662 cross-checked in `ACTION_TABLE.md`. The viewer now wires snapshot-based subsets in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`: action 652 event31/request/completion routes, 653 mode/request/guard routes, and action 656 fire/reload/change/Aim arbitration. Inputs are explicit `PL_EVAL_*` snapshots, including opaque helper results; live producers and fallback/helper internals are not modeled. These findings remain [PARTIAL], with no authored clip identity, event-frame timing, semantic mode labels, or native runtime animation claimed. Related summaries: [ANIMATION_FORMAT.md §7.39](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 32.

## Sweep 33 — damage-contact movement and weapon-ready exits (BH6.exe, Ghidra) [PARTIAL]

Action IDs index `ACTION_TABLE.md`; callback table base is `0x01769db8`. This sweep inspected the uncharted damage-contact family and adjacent dash continuation, distinct from the damage-sticking/evaluator routes in Sweep 32. Bit 28 of `player+0x4e68` is the motion-finished gate. No clip identity, event-frame timing, or player-facing meaning for the tested context bits is inferred.

- **Discovery 1 — damage-contact wait/move actions use a context-dependent completion fork [PARTIAL].** Actions **663** (`pl_act_dmg_contact_wait`), **664/665** (`pl_act_dmg_contact_move`) share `FUN_00ab48d0` at callback slots `0x0176a814`, `0x0176a818`, and `0x0176a81c`. The callback does nothing until bit 28 is set. On completion, if `player+0x4e68` bits 12 and 13 are both clear, it tests request byte `uPlIntel+0x484` (`req[0]`): when set and `FUN_00a45a40()==1`, `FUN_00a47840` submits action **1** (`pl_act_walk_to_wait`); otherwise `FUN_00a478f0` submits action **4** (`pl_act_walk`). If either bit 12 or 13 is set, this locomotion fork is skipped: `FUN_00a451b0(3)` samples the action-context mask and `FUN_00a489e0` selects a context-dependent continuation. Existing state-word mapping shows that sampler encodes `+0x4e68` bits 19/12/13/4/14/15/16 as masks `0x40/0x4/0x8/0x10/1/2/0x800`; do not assign selector semantics beyond those observed bits.
- **Discovery 2 — damage-contact weapon-ready completion can switch to the bike weapon-ready loop by stage [STATIC ANALYSIS ONLY].** Action **667** (`pl_act_dmg_contact_weapon_ready`) uses `FUN_00ab4850` at callback slot `0x0176a824`. On bit 28, it calls `FUN_00a47a50`; after its `FUN_00590b00` context check and pose refresh, that helper reads `*(int *)(DAT_017cf49c + 0x3ce4*(*(int *)(DAT_017cf49c + 0x20)) + 0x412a4)`. Value `0x226` requests action **495** (`pl_act_weapon_ready_loop`, tflags `0x1000000`); value `0x227` selects action **34** (`pl_act_weapon_ready_loop`) when signed `player+0x4e84 < 0`, or action **503** (`pl_act_bike_weapon_ready_loop`) otherwise. Other stage values request action 34. No event31/input predicate appears in this completion evaluator; stage/field semantics and the reason for the bike branch are unresolved.
- **Collateral — damage-contact dash has a completion-only sprint handoff [IMPLEMENTED].** Action **666** (`pl_act_dmg_contact_dash`) uses `FUN_00ab1110` at callback slot `0x0176a820`; bit 28 passes action **8** (`pl_act_dash`) to `FUN_00a47980`. The tested viewer route maps completion to dash; StateOnly timing remains approximate.

**Evidence and status:** Decompiled `FUN_00ab48d0` (`0x00ab48d0`), `FUN_00ab4850` (`0x00ab4850`), `FUN_00ab1110` (`0x00ab1110`), `FUN_00a47a50`, `FUN_00a47980`, `FUN_00a45a40`, `FUN_00a489e0`, and `FUN_00a451b0`; action rows663–667 cross-checked in `ACTION_TABLE.md`. The context-free completion mapping for663–665 and fixed666→8 are [IMPLEMENTED] and tested when supplied explicit predicate/state snapshots; StateOnly visuals/timing remain [PARTIAL], while context routes and stage-dependent667 remain excluded/static. No clip identity or visible animation is claimed. See [ANIMATION_FORMAT.md §7.40](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 33.

## Sweep 34 — evasive-down recovery and reaction-ex continuations (BH6.exe, Ghidra) [PARTIAL]

Action IDs index `ACTION_TABLE.md`; callback table base is `0x01769db8`. This pass followed the uncharted action 669 evaluator and the shared reaction-ex callback on 675/676. Bit 28 of `player+0x4e68` is the observed motion-finished gate; these native action routes do not identify authored clips or visible poses.

- **Discovery 1 — generic evasive-down action 669 completes into motion-ex action 456 [STATIC ANALYSIS ONLY].** Action **669** (`pl_act_go_any_down`, tflags `0x1`) points to `FUN_00ab3b70` at callback slot `0x0176a82c`. The callback has no event/input branch: when `player+0x4e68` bit 28 is set, it samples `player+0x4e88` via `FUN_00a45d60` (byte values below 8 pass through; values 8 or above become 0) and calls `FUN_00a49020`. That helper passes the selector to `FUN_00590b00`, which reads the indexed object at `param_1+0x24+selector*4` for selector values 0–7; the resolved object's vtable `+0xb8` method receives action **456** (`pl_act_motion_ex`, `0x1c8`). Thus the selector chooses the dispatch slot/recipient, not the destination action. Before bit 28, the callback leaves the action unchanged. The motion-ex content and why the generic down action selects it remain unknown.
- **Discovery 2 — reaction-ex actions 675/676 allow shared request arbitration before a context-routed completion [PARTIAL].** Both (`pl_act_reaction_ex`, tflags `0x2a3/0x2a4`) point to `FUN_00ab7810` at slots `0x0176a844/0x0176a848`. Each evaluator first calls `FUN_00ab5a30`; if that common player-request resolver handles a request, it preempts the completion route. Otherwise, bit 28 is required. With `player+0x4e68` bits 12 and 13 clear, `req[0]` (`uPlIntel+0x484`) plus `FUN_00a45a40()==1` requests action **1** (`pl_act_walk_to_wait`); every other case requests **4** (`pl_act_walk`). If bit 12 or 13 is set, `FUN_00a451b0(3)` samples context and `FUN_00a489e0` routes by the resulting mask instead: mask bit `0x4` selects cover-wall weapon-ready actions 100/101 (or 193/194 when mask bit `0x40` is also set); without `0x4`, mask bit `0x1`/`0x2` selects actions 143/144 (or 232/233 with `0x40`), while bit `0x800` selects 172 (or 261 with `0x40`). These action IDs/names are cross-checked in `ACTION_TABLE.md`. The meanings of the sampled state bits, selector conditions, and reaction subtype remain unresolved.

**Evidence and status:** Ghidra decompilation/disassembly of `FUN_00ab3b70` (`0x00ab3b70`–`0x00ab3ba4`), `FUN_00a49020`, `FUN_00590b00`, `FUN_00a45d60`, `FUN_00ab7810` (`0x00ab7810`–`0x00ab78d6`), `FUN_00ab5a30`, `FUN_00a451b0`, `FUN_00a489e0`, and `FUN_00a45a40`; callback xrefs and action rows669/675/676 cross-checked. Action669's object-VTable route remains [STATIC ANALYSIS ONLY]/excluded. The clear-context completion mapping for675/676 (req0 plus explicit wait predicate→1, otherwise4) is [IMPLEMENTED] and tested with supplied snapshots; common request/event production, context/cover routes, and StateOnly visuals/timing remain [PARTIAL]/unresolved/excluded. No clip identity or visible animation is claimed. See [ANIMATION_FORMAT.md §7.41](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 34.

## Sweep 35 — stumble recovery and motion-ex completion routes (BH6.exe, Ghidra) [PARTIAL]

Action IDs index `ACTION_TABLE.md`; callback slots use table base `0x01769db8`. Bit 28 of `player+0x4e68` is the observed motion-finished gate. This sweep follows the uncharted stumble callbacks and adjacent late motion-ex rows; action IDs are not evidence of clip identity or visible pose.

- **Discovery 1 — stumble actions 670–672 have variant-specific, completion-only recovery.** Actions 670/671 (`pl_act_reaction_stumble`, tflags `0`) share `FUN_00ab4770` at slots `0x0176a830/0x0176a834`; once bit 28 is set, `FUN_00a45d60` sanitizes `player+0x4e88` and `FUN_00a478f0` dispatches action **4** (`pl_act_walk`) through the indexed object. Action 672 (`pl_act_reaction_stumble`, tflags `1`) uses `FUN_00ab1110` at `0x0176a838`; the same completion gate and selector instead reach `FUN_00a47980`, which dispatches action **8** (`pl_act_dash`). No input/request branch was observed in these callbacks. The reason the tflag variants resume to walk versus dash is unknown.
- **Discovery 2 — late motion-ex actions use distinct completion destinations rather than one shared exit.** Action 697 (`pl_act_motion_ex`, tflags `0x11`; slot `0x0176a89c`) uses `FUN_00ab4850`; at bit-28 completion, `FUN_00a47a50` first refreshes player context, then branches on the current stage-table value: `0x226` requests action **495** (`pl_act_weapon_ready_loop`); `0x227` requests **503** (`pl_act_bike_weapon_ready_loop`) if signed `player+0x4e84 >= 0`, otherwise **34** (`pl_act_weapon_ready_loop`); every other value also requests 34. Actions 699 and 700 further show different fixed handoffs: `FUN_00ab59b0` (slot `0x0176a8a4`) routes action 699 to motion-ex action **698** on bit 28, while `FUN_00ab59f0` (slot `0x0176a8a8`) routes action 700 to wait action **0**. Collateral: actions 701/702 share `FUN_00ab4730` (slots `0x0176a8ac/0x0176a8b0`) and complete to walk-to-wait action **1** through `FUN_00a47840`.

**Evidence and status:** Decompiled/disassembled `FUN_00ab4770`, `FUN_00ab1110`, `FUN_00a478f0`, `FUN_00a47980`, `FUN_00ab4850`, `FUN_00a47a50`, `FUN_00ab59b0`, `FUN_00ab59f0`, `FUN_00ab4730`, and destination helpers; xrefs confirmed callback slots against action rows 670–672 and 697–702. Tested viewer transitions 670/671→walk4, 672→dash8, and 701/702→action1 are [IMPLEMENTED] at the evaluator level; StateOnly timing/visuals are partial. The action-table row for 698 points at `0x00ab5910`, but Ghidra has no function defined there, so only action699's destination to698—not action698's behavior—is claimed. Stage-table values, tflag purpose, later context routes, motion/clip identity, authored timing, and visible poses remain unresolved. See [ANIMATION_FORMAT.md §7.42](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 35.

## Sweep 36 — tablet-ready request arbitration and tablet-action completion gating (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index `ACTION_TABLE.md`; callback pointers use table base `0x01769db8`. Request byte `n` is at `uPlIntel+0x484+n`. The following are evaluator dispatch findings only; request meanings, action content, and visual results are not established.

- **Discovery 1 — action 57 (`pl_act_tablet_ready_loop`) is a prioritized request arbiter, not a single-purpose ready-loop exit.** `FUN_00ab23c0` is at callback slot `0x01769e9c`. It handles req[38] (`+0x4aa`) via `FUN_00a59c10`, then req[41] (`+0x4ad`) via `FUN_00a74270`, before checking req[57] (`+0x4bd`). If req[57] is clear it immediately invokes `FUN_00a48470` and returns; that helper dispatches actions 477/442, 216/123, or 255/166 according to bits 4/5, 12/19, or 13/19 of `player+0x4e68`, and otherwise action 58. With req[57] set, req[37] (`+0x4a9`) preempts the later branches through `FUN_00a59870`. Only when `player+0x4e68 & 0x3010` is zero does req[85] (`+0x4d9`) reach `FUN_00a684e0` with selector 4; absent that request, req[127] (`+0x503`) reaches the same helper with selector 8. The helper can request cover-wall actions 85/86 or 127/128 according to its selector, a context-derived distance/threshold comparison, and selector bit 2; exact world/context semantics are unresolved. Other lower-priority request checks follow, and bit 2 maintains pose/aim when no earlier request is dispatched.

- **Discovery 2 — tablet eat/make actions 60/61 share a finish-gated object-descriptor validator before selecting their continuation.** Both callback entries (`0x01769ea8/0x01769eac`) point to `FUN_00ab8bf0`. While `player+0x4e68` bit 28 is clear, the evaluator only performs pose/aim maintenance when bit 2 is set. At completion, bit 5 immediately dispatches action 456 through `FUN_00a49020`. Otherwise it resolves an object via `FUN_00a43650(0)` and its vtable `+0x10` method; the returned record's `+0x18` word must satisfy `(word & 0xffff00) == 0x12000`. A missing object or failed comparison falls through `FUN_00a48470` (the flag-dependent routes above). For a matching descriptor, bits 12/13 select the context path `FUN_00a451b0(3)` → `FUN_00a48730`; with those bits clear, bit 4 calls `FUN_00ab6650`, otherwise req[0] plus `FUN_00a45a40()==1` requests action 1, and the remaining case requests action 4. The descriptor field's meaning and the state bits' semantics remain unknown.

**Evidence and status:** Ghidra decompilation of `FUN_00ab23c0`, `FUN_00ab8bf0`, `FUN_00a684e0`, `FUN_00a48470`, `FUN_00a49020`, `FUN_00a43650`, and `FUN_00464340`; disassembly of `FUN_00ab8bf0`; callback xrefs and action rows 57/60/61 cross-checked. No viewer implementation, request labels, descriptor interpretation, animation clip identity, authored timing, or visible pose is claimed. These findings are [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.43](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 36.

## Sweep 37 — tablet-ready-end arbitration and tablet take-out completion routing (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index `ACTION_TABLE.md`; callback pointers use table base `0x01769db8`. Request byte `n` is at `uPlIntel+0x484+n`. These are evaluator dispatch findings only; request and state-bit semantics, action content, and visual results are not inferred.

- **Discovery 1 — ready-end actions 58/123/166/216/255/442/477 share an evaluator with pre-completion request arbitration.** Their callback xrefs point to `FUN_00abdfe0` (action 58 slot `0x01769ea0`). Before checking motion-finished bit 28, when bits 12/13/4 are clear, req[33] plus `FUN_00a443e0()==0` calls `FUN_00a59740`; under that same gate with bit 2 set, req[36] is passed to `FUN_00ab9fd0(player,0,1)`, and a handled result returns immediately. Next, req[38] dispatches through `FUN_00a59c10`, then req[41] through `FUN_00a74270`. For either request, bits 12/13 set supply `FUN_00a451b0(3)` as selector; otherwise bit 4 selects flag `0x10` versus `0`. If neither request is present, bit 28 gates completion: bits 12/13 set route through `FUN_00a48730`; with those clear, bit 4 plus bit 5 routes through `FUN_00a49020` (action 456), bit 4 alone calls `FUN_00ab6650`, and bit 4 clear chooses action 1 only when req[0] is set and `FUN_00a45a40()==1`, otherwise action 4. When neither earlier request path returned and bit 28 is clear, bit 2 triggers `FUN_00a45da0`/`FUN_00a57ae0` maintenance.

- **Discovery 2 — take-out actions 56/59 share a finish-gated, state-word continuation router.** Their callback slots `0x01769e98/0x01769ea4` reference `FUN_00ab26a0`. Before bit 28, only bit 2 triggers the pose/aim maintenance calls. At bit-28 completion, `FUN_00a45d60(0,0,0)` supplies a selector to `FUN_00a485d0`, which resolves a player/object through `FUN_00590b00` and tests `player+0x4e68` in priority order: bit 4 selects action 479 when bit 5 is also set, otherwise 444; absent bit 4, bit 12 selects 218 if bit 19 is set or 125 otherwise; absent bits 4/12, bit 13 selects 257 if bit 19 is set or 168 otherwise; with none set it selects action 60. This records the dispatch matrix only; the state bits' meanings and why the selector-resolved object receives these requests are unresolved.

**Evidence and status:** Decompiled `FUN_00abdfe0`, `FUN_00ab26a0`, `FUN_00a485d0`, and `FUN_00a59740`; disassembled `FUN_00abdfe0`; callback data xrefs were checked against action-table rows. Source searches found no matching tablet-action evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both discoveries are [STATIC ANALYSIS ONLY]; no implementation coverage changes. Animation identities, event timing, and visible poses remain unknown. See [ANIMATION_FORMAT.md §7.44](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 37.

## Sweep 38 — motion-ex action 84 evade arbitration (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action 84 (`pl_act_motion_ex`, tflags `0`) uses `FUN_00ab2700`; its callback slot is `0x01769f08` (`0x01769db8 + 84*4`). Request bytes are `uPlIntel+0x484+index`; `player+0x4e68` bit 28 is the completion gate. The evaluator first tests `FUN_00a443e0()` and only considers evade requests when it returns zero.

- **Discovery 1 — action 84 gives forward-slide request 411 first priority and dispatches slide action 413.** With `FUN_00a443e0()==0`, nonzero req[411] (`uPlIntel+0x61f`) returns immediately through `FUN_00a5ae90` with selector flag `0x80`. `FUN_00a45d60` supplies the sanitized `player+0x4e88` selector (values 8 or greater become 0); for a resolved selector object, the `0x80` flag dispatches action **413** (`0x19d`, `pl_act_sliding`) through vtable `+0xb8`. Thus req[411] preempts the subsequent directional-dive request checks. The linked-object gate and request producer semantics remain unidentified.
- **Discovery 2 — the same evaluator checks directional dives 420→421→422, then completes to walk action 1.** These branches are reached only if the gate returns zero and req[411] is absent. Req[420/421/422] (`+0x628/+0x629/+0x62a`) call `FUN_00a48d80` with flags `0x2/0x4/0x8`; its resolver normally requests the corresponding action **420/421/422**, except context results `0x119/0x11a` redirect the 420 path to **270/268**. Each handled request returns before lower-priority checks. If the gate suppresses request checks, or no request handles them, completion bit 28 calls `FUN_00a47840`, requesting action **1** (`pl_act_walk_to_wait`). Request/state meanings, event timing, and clip identities remain unknown.

**Evidence and status:** Decompiled/disassembled `FUN_00ab2700` and decompiled `FUN_00a443e0`, `FUN_00a45d60`, `FUN_00a5ae90`, `FUN_00a48d80`, and `FUN_00a47840`; callback slot/action metadata cross-checked against `ACTION_TABLE.md` row 84 and destination rows 1, 268, 270, 413, 420–422. Searches found no action-84 evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings are [STATIC ANALYSIS ONLY]; there is no viewer implementation or coverage increase. See [ANIMATION_FORMAT.md §7.45](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 38.

## Sweep 39 — cover-peeping-loop arbitration and special fire routing (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs are table indices; request byte `n` is `uPlIntel+0x484+n`, and callback table base is `0x01769db8`. Actions **96/97**, **139/140**, **189/190**, and **228/229** (`pl_act_cover_wall_peeping_loop`) share `FUN_00abef00` (`0x00abef00`); corresponding callback slots are `0x01769f38/0x01769f3c`, `0x01769fe4/0x01769fe8`, `0x0176a0ac/0x0176a0b0`, and `0x0176a148/0x0176a14c`.

- **Discovery 1 — a linked-object/cover-state gate can preempt every peeping-loop request and force the hand/cover exit resolver [STATIC ANALYSIS ONLY].** The evaluator first calls `FUN_00ab9f00(player)`. If `player+0x4e68` bit 19 is clear and `player+0x5074` is zero, the helper samples the state mask with `FUN_00a451b0(3)`, sanitizes the selector from `player+0x4e88` through `FUN_00a45d60`, calls `FUN_00a48790`, and returns handled. If bit 19 is set and `player+0x4e8c` is non-null, it walks that object's DTI parent chain for `DAT_017d5de8`; only a matching object whose byte at `+0x2a08` has bit 0 set bypasses this exit. Other non-null-object cases take the same `FUN_00a48790` path. If the gate does not handle the action, a clear Aim request `req[34]` (`uPlIntel+0x4a6`) independently invokes that same selector-routed helper and returns. `FUN_00a48790` compares `player+0x3b70` against `player+0x3b74` and routes using the sampled `0x4/0x40` context flags; this is the already documented hand/entry-state resolver (Sweep 11), newly shown to gate the shared peeping-loop family. DTI identity, object flag, and bit meanings remain unresolved.
- **Discovery 2 — Fire `req[36]` can select a grenade-remote-control action only through a specific actor-state and inventory-row gate [STATIC ANALYSIS ONLY].** With Aim still requested, `FUN_00ab62f0` checks for a resolved object from `FUN_00a43650(0)`, `map_actor_action_state()==0x2000`, and `FUN_00a628e0()==1`, as well as nonzero `req[36]` (`+0x4a8`). The inventory helper matches the current selection at `player+0x46d8` against byte `+5` in the 24 records at `player+0x46e0` (stride `0x1c`), requires record byte `+4` enabled, and returns byte `+8`; this branch requires the returned value to equal 1. It then calls `FUN_00a483c0`, whose `player+0x4e68` state tests select action **474** vs **439** when bit 4 is set (bit 5 distinguishes them), **213** vs **120** for bit 12 (bit 19 distinguishes), **252** vs **163** for bit 13 (bit 19 distinguishes), or **55** otherwise. All destinations are `pl_act_grenade_remocon_action` rows. These are observed action requests, not proof that the peeping motion itself fires a grenade or any identified input producer.

**Evidence, scope, and status:** Decompiled `FUN_00abef00`, `FUN_00ab9f00`, `FUN_00ab62f0`, `FUN_00a451b0`, `FUN_00a45d60`, `FUN_00a48790`, `FUN_00a483c0`, and `FUN_00a628e0`; callback data xrefs and destination action rows were cross-checked in [ACTION_TABLE.md](ACTION_TABLE.md). Searches found no matching peeping-loop evaluator/binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both discoveries are [STATIC ANALYSIS ONLY], do not change viewer coverage, and do not establish clip identity, event timing, request producers, or player-facing meanings for the state/DTI fields. See [ANIMATION_FORMAT.md §7.46](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 39.

## Sweep 40 — damage-lying and cooperative-action evaluator routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback data slots use base `0x01769db8`; request byte `n` is `uPlIntel+0x484+n`. These are native evaluator routes only, not animation/clip identities.

- **Discovery 1 — damage-lying action 589 has gated request arbitration and a distinct completion fork [STATIC ANALYSIS ONLY].** Its callback `FUN_00ab44c0` is at slot `0x0176a6ec`. Aim-release req[34] (`+0x4a6`) takes priority and selector-dispatches action **691** through `FUN_00a49660`. Otherwise, when `FUN_00a4a9e0(1)==1`, req[701] (`+0x741`) is checked before req[1] (`+0x488`): the former uses `FUN_00a492b0` to dispatch action **702** when the selector-resolved object's `+0x4e68` bit 5 is set, otherwise **701**; the latter uses `FUN_00a49260` to dispatch **592** when that bit is set, otherwise **591**. If no request branch returns, completion bit 28 gates the exit: the same predicate returning 1 selects **592/591** by the selector-resolved object's bit 5; otherwise current-actor bit 5 selects motion-ex action **456** when set or lying-down weapon-ready action **427** when clear. The mode-1 `FUN_00a4a9e0` AL-level threshold/bit18 condition is documented under Sweep26; request producers and the gameplay meanings of the tested state fields remain unknown.
- **Discovery 2 — cooperative treat/help actions 572–576 all finish by dispatching weapon-change action 44 [STATIC ANALYSIS ONLY].** Their callback slots `0x0176a6a8`–`0x0176a6b8` reference shared evaluator `FUN_00ab4890`. It has no request or state branch: when bit 28 of `player+0x4e68` is set, it sanitizes `player+0x4e88` with `FUN_00a45d60`, resolves that selector through `FUN_00590b00`, and dispatches fixed action **44** (`pl_act_weapon_change`, vtable `+0xb8`). The selector chooses the recipient, not the destination action. Why these cooperative action rows converge on action 44 is not established.

**Evidence, scope, and status:** Decompiled/disassembled `FUN_00ab44c0` and `FUN_00ab4890`; decompiled `FUN_00a4a9e0`, `FUN_00a49660`, `FUN_00a492b0`, `FUN_00a49260`, `FUN_00a49020`, `FUN_00a49050`, `FUN_00a45d60`, and `FUN_00a47c00`; callback xrefs and action rows were checked against [ACTION_TABLE.md](ACTION_TABLE.md). Searches found no corresponding evaluator/action binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings are [STATIC ANALYSIS ONLY]; viewer coverage is unchanged, and clip identity, authored event timing, request producers, and gameplay interpretation remain unresolved. Summaries: [ANIMATION_FORMAT.md §7.47](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 40.

## Sweep 41 — damage-fall and shared damage-sticking completion routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback data slots use base `0x01769db8`. These native evaluator edges do not identify animation clips or player-facing triggers.

- **Discovery 1 — damage-fall action 630 selects one of three action exits from a 16-bit field only at motion completion [STATIC ANALYSIS ONLY].** Its callback `FUN_00ab9410` is referenced at slot `0x0176a790`. Only when `player+0x4e68` bit 28 is set, it reads the zero-extended word at `player+0xf10`: value 0 selects action **601** (`0x259`, `pl_act_die`), value 1 selects **596** (`0x254`, `pl_act_bound_damage_common`), and values ≥2 select **588** (`0x24c`, `pl_act_damage_lying_loop`). `FUN_00a45d60` supplies the sanitized `player+0x4e88` recipient selector; `FUN_00a47700` dispatches the selected fixed action ID through the recipient's vtable `+0xb8`. The field's semantic name/purpose and the selector's target meaning remain unknown.
- **Discovery 2 — damage-griping, extended-weapon-ready-end, and motion-ex rows share a fixed completion handoff to action 653 [STATIC ANALYSIS ONLY].** Rows **649**, **657**, and **662** reference `FUN_00ab3c60` at callback slots `0x0176a7dc`, `0x0176a7fc`, and `0x0176a810`. Its only branch is completion bit 28; when set, it sanitizes the selector with `FUN_00a45d60` and calls `FUN_00a494b0`, which resolves the selected recipient and dispatches fixed action **653** (`0x28d`, `pl_act_damage_sticking_loop`) through vtable `+0xb8`. No route is observed before completion; why these action classes share the same destination is unresolved.

**Evidence, scope, and status:** Decompiled/disassembled `FUN_00ab9410` and `FUN_00ab3c60`; decompiled `FUN_00a45d60`, `FUN_00a47700`, and `FUN_00a494b0`; callback data xrefs and destination rows were cross-checked in [ACTION_TABLE.md](ACTION_TABLE.md). Searches found no corresponding binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings remain [STATIC ANALYSIS ONLY]; viewer coverage is unchanged, and `player+0xf10`, selector meaning, clip identity, authored event timing, and gameplay interpretation remain unresolved. Summaries: [ANIMATION_FORMAT.md §7.48](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 41.

## Sweep 42 — bike action and hand-type-change evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Actions are table indices; callback table base is `0x01769db8`. These are native action requests only; bike-motion identity, object/state semantics, and player-facing triggers are unresolved.

- **Discovery 1 — bike action 500 is held by a linked-object/class guard, otherwise returning to bike-wait action 499 [STATIC ANALYSIS ONLY].** Callback `FUN_00ab9c40` is referenced by action 500's slot `0x0176a588`. It reads the linked object at `player+0x40`, invokes its vtable `+0x10`, and searches that object's parent chain for `DAT_01803ba4`. A matching object with `piVar3[0xcfc]` bit 23 set returns without requesting a transition. In other cases, callback-context byte `+0x678 == 0` dispatches action **499** (`pl_act_bike_wait`) through `FUN_00a477f0`; if the byte is nonzero, this evaluator makes no transition. The DTI identity and flag's meaning are unknown.
- **Discovery 2 — bike hand-type-change actions 501/504 prioritize two action-local gates before completion, then can re-enter bike action 500 [STATIC ANALYSIS ONLY].** Both use `FUN_00ab4c20` (slots `0x0176a58c` and `0x0176a598`). In order, nonzero callback-context byte `+0x4ae` takes the selector-routed helper path carrying immediate `0x1f5` (501); otherwise byte `+0x4a5` calls shared ready-action handler `FUN_00a59740` (whose observed stage routes include actions 494, 502, and 33). If neither branch fires, completion bit 28 at `player+0x4e68` dispatches bike-wait action **499**. Before completion, it refreshes pose/aim with `FUN_00a45da0`/`FUN_00a57ae0`; callback-context byte `+0x678` then requests action **500**. The byte meanings and reason for the shared 501/504 evaluator remain unidentified.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab9c40` and `FUN_00ab4c20`; decompiled `FUN_00a477f0`, `FUN_00a59740`, and `FUN_00a45d60`; callback data xrefs and action rows were checked against [ACTION_TABLE.md](ACTION_TABLE.md). The action-ID/selector handling is recorded at the observed helper boundary; no bike clip, authored event window, field meaning, or runtime behavior is inferred. Both discoveries remain [STATIC ANALYSIS ONLY]; no executable implementation or coverage change is claimed. Cross-references: [ANIMATION_FORMAT.md §7.49](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 42.

## Sweep 43 — weapon-fire action gate and ready-state continuations (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback table base is `0x01769db8`; request byte `n` is `uPlIntel+0x484+n`. These evaluator routes do not identify animation clips or imply successful shots.

- **Discovery 1 — shared weapon-fire callback requires an additional helper predicate before honoring Fire, and a held but rejected Fire request suppresses other exits [STATIC ANALYSIS ONLY].** Actions **497** (`pl_act_weapon_fire`) and **505** (`pl_act_bike_weapon_fire`) share `FUN_00ab9cc0` at callback slots `0x0176a57c` and `0x0176a59c`. It first calls `FUN_00ab6710`; only when that returns true and callback-context byte `+0x4a8` (req[36]) is nonzero does it route through `FUN_00a67f00`. The predicate requires `FUN_00a43650(0) != 0` and `FUN_00a52240() > 0`; for actor action states `0x200`/`0x400`, it additionally requires action bit 31. In other states it can pass when one of object/type codes `0x101, 0x102, 0x103, 0x106, 0x10c, 0x10d, 0x10e, 0x128, 0x150` has callback-context byte `+0xf29` set, or when `FUN_00a441a0() == 0` and `player+0x4f4c <= 0`. If req[36] is nonzero while the predicate is false, the callback only runs `FUN_00a45da0`/`FUN_00a57ae0` pose maintenance and skips Aim/completion exits. On the accepted Fire path, `FUN_00a67f00` routes stage value `0x226` to action **497**; for `0x227`, signed `player+0x4e84 < 0` routes to **36**, otherwise **505**. Object/type, action-state, and helper semantics remain unresolved.
- **Discovery 2 — absent Fire, Aim release and motion completion select distinct weapon-ready endpoints, with a stage-gated bike branch [STATIC ANALYSIS ONLY].** When req[36] is zero, req[34] (`+0x4a6`) clear dispatches `FUN_00a47ae0` immediately: stage `0x226` selects general weapon-ready-end action **496**; stage `0x227` selects bike weapon-ready-end **504** if signed `player+0x4e84 >= 0`, otherwise action **35**; other stages select **35**. If req[34] remains set, the evaluator waits for `player+0x4e68` bit 28, then `FUN_00a47a50` selects general weapon-ready-loop **495** for `0x226`, or bike weapon-ready-loop **503** for `0x227` when signed `player+0x4e84 >= 0`; negative field/other stage selects **34**. Before bit-28 completion, it only refreshes pose/aim. The stage/field meanings are unknown.

**Evidence, scope, and status:** Decompiled/disassembled `FUN_00ab9cc0`; decompiled `FUN_00ab6710`, `FUN_00a67f00`, `FUN_00a47ae0`, `FUN_00a47a50`, `FUN_00a43650`, `FUN_00a52240`, `FUN_00a441a0`, and `FUN_00a45d60`; checked callback data references and action rows against [ACTION_TABLE.md](ACTION_TABLE.md). Searches found no direct action IDs 497/505 or `FUN_00ab9cc0` evaluator route in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs` (the latter does contain a general `start_weapon_fire` path). Both discoveries remain [STATIC ANALYSIS ONLY]; viewer coverage is unchanged, and no clip, authored timing, successful firing, or field semantics are claimed. Cross-references: [ANIMATION_FORMAT.md §7.50](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 43.

## Sweep 44 — reaction and death-action completion evaluators (BH6.exe, Ghidra) [PARTIAL]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback table base is `0x01769db8`. These evaluator edges do not establish animation clips, visual poses, or player-facing meanings.

- **Discovery 1 — reaction-M action 673 joins the shared context-sensitive damage-contact completion resolver [PARTIAL].** Ghidra's data xref at callback slot `0x0176a83c` maps `pl_act_reaction_m` action **673** to `FUN_00ab48d0`, previously mapped for damage-contact actions 663–665. At bit-28 completion, when `player+0x4e68` bits 12 and 13 are both clear, req[0] (`uPlIntel+0x484`) plus `FUN_00a45a40()==1` dispatches action **1** through `FUN_00a47840`; all other clear-context cases dispatch action **4** through `FUN_00a478f0`. If either context bit is set, it samples `FUN_00a451b0(3)`, sanitizes the selector with `FUN_00a45d60`, and routes to `FUN_00a489e0`. Before bit 28, this callback does not request a transition. The context resolver's semantics remain unresolved.
- **Discovery 2 — five die/die-stage/zombie-gus actions share a completion-only exit to walk-to-wait action 1 [STATIC ANALYSIS ONLY].** Actions **692/693** (`pl_act_die`), **694** (`pl_act_die_stage`), and **695/696** (`pl_act_die_zombie_gus`) reference `FUN_00ab4730` at slots `0x0176a888`, `0x0176a88c`, `0x0176a890`, `0x0176a894`, and `0x0176a898`. The callback checks only `player+0x4e68` bit 28; when set, it sanitizes `player+0x4e88` and calls `FUN_00a47840`, whose selector-resolved recipient receives fixed action **1** (`pl_act_walk_to_wait`) via vtable `+0xb8`. No request/state branch is observed before completion; action names do not establish why these rows return to action 1.

**Evidence, scope, and status:** Decompiled `FUN_00ab48d0`, `FUN_00ab4730`, `FUN_00a47840`, `FUN_00a478f0`, and `FUN_00a45d60`; checked callback data xrefs for `0x0176a83c` and `0x0176a888`–`0x0176a898` against action rows. `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs` now bind/test action 673's clear-context completion branch (req[0] plus wait predicate→1, otherwise 4). The context/selector route for action 673 and die actions 692–696 remain unimplemented/excluded; clip identity, event timing, selector/context meaning, and visible outcomes are unknown. This mixed sweep is [PARTIAL]. Summaries: [ANIMATION_FORMAT.md §7.51](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 44.

## Sweep 46 — upper-reaction and helper/event completion paths (BH6.exe, Ghidra) [PARTIAL]

- **Discovery 1 — upper-reaction actions 680–685 return to one of two cover-loop actions at motion completion [IMPLEMENTED].** Their callback slots `0x0176a858`–`0x0176a86c` reference `FUN_00ab2810`. On `player+0x4e68` bit 28, the sanitized `player+0x4e88` selector is passed to `FUN_00a48730`; state bit 2 selects action **87** when set or **129** when clear. Selector sanitization restricts the index to 0–7, so the helper’s `0x40` selector routes are unreachable here. The action labels and return destinations do not establish clip identity or cover semantics.
- **Discovery 2 — helper-position/event-action rows 650/651 have no event/request branch in their completion evaluator [STATIC ANALYSIS ONLY].** Both reference `FUN_00ab4730` at slots `0x0176a7e0/0x0176a7e4`; it waits for `player+0x4e68` bit 28, sanitizes `player+0x4e88`, then dispatches fixed action **1** (`pl_act_walk_to_wait`) through `FUN_00a47840`. No earlier request gate was observed.

**Evidence/status:** Decompiled `FUN_00ab2810`, `FUN_00a48730`, `FUN_00ab4730`, `FUN_00a47840`, and `FUN_00a45d60`; checked callback xrefs and action rows. The evaluator transition for actions 680–685 is wired/tested in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`, routing bit-28 completion to 87 when state bit 2 is set or 129 otherwise; StateOnly clips remain partial. Helper-position rows 650/651 are unimplemented and excluded because their selector-resolved dispatch target is unresolved. This mixed sweep is [PARTIAL]. Cross-references: [ANIMATION_FORMAT.md §7.52](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 46.

## Sweep 47 — damage-motion event and completion arbitration (BH6.exe, Ghidra) [PARTIAL]

- **Discovery 1 — event 31 selects a priority-ordered set of prone-turn continuations, with state-bit-5-specific request bytes [IMPLEMENTED].** Player actions **686/687** share `FUN_00ab3030` at callback slots `0x0176a870/0x0176a874` (also referenced by other player damage rows). Only L0/coll0 event 31 enters the request branch. Request byte `uPlIntel+0x631` has first priority regardless of bit 5 and sends action **429** via `FUN_00a49110`. Otherwise, when `player+0x4e68` bit 5 is set, request bytes `+0x651`, `+0x654`, and `+0x655` are tested in order and dispatch actions **461**, **464**, and **465**; when bit 5 is clear, `+0x633` then `+0x634` dispatch **431** or **432**. The helper’s masks distinguish destinations (including `0x8020`→464 and `0x10020`→465); request meanings and event timing are unknown.
- **Discovery 2 — the same evaluator has a separate bit-28 exit resolver with three distinct destinations [IMPLEMENTED].** If bit 28 is clear, it only runs `FUN_00a45da0`/`FUN_00a57ae0`. At completion, bit 5 set routes to action **456**; with bit 5 clear, request byte `uPlIntel+0x4a6` clear and `FUN_00a4a9e0(1)==0` route to action **587**; all remaining cases route to action **427**. No authored clip or user-input interpretation follows from these action IDs.

**Evidence/status:** Decompiled and disassembled `FUN_00ab3030`; decompiled `FUN_00a49110`, `FUN_00a49370`, `FUN_00a49020`, `FUN_00a49050`, and the called predicate/helper paths; verified callback slots against action rows. [IMPLEMENTED] `damage_reaction_transition` is wired/tested in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`, including req[0]/action 429 priority regardless of bit 5 and the remaining event/completion routes from explicit snapshots. Live event/request production and authored clip timing remain unmodeled, so the complete native runtime path is [PARTIAL]. Cross-references: [ANIMATION_FORMAT.md §7.53](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 47.

## Sweep 48 — damage-contact and weapon-ready completion routes (BH6.exe, Ghidra) [PARTIAL]

- **Discovery 1 — damage-contact dash and stumble rows share a completion-only fixed action-8 exit [IMPLEMENTED].** Action **666** (`pl_act_dmg_contact_dash`) references `FUN_00ab1110` at new callback slot `0x0176a820`; action **672** (`pl_act_reaction_stumble`) shares the callback at `0x0176a838` as a sibling row. The callback tests only `player+0x4e68` bit 28; when set, `FUN_00a45d60` sanitizes the selector and `FUN_00a47980` dispatches fixed action **8**. No earlier request/state branch is present.
- **Discovery 2 — damage-contact weapon-ready action 667 shares the stage-aware ready-loop completion evaluator [STATIC ANALYSIS ONLY].** Action **667** (`pl_act_dmg_contact_weapon_ready`) references `FUN_00ab4850` at slot `0x0176a824`, also used by action **697** at `0x0176a89c`. At bit-28 completion, `FUN_00a47a50` routes stage-table value `0x226` to action **495**; value `0x227` routes to **503** when signed `player+0x4e84 >= 0`, otherwise **34**; all other stage values route to **34**. No stage/field gameplay semantics or clip identity are inferred.

**Evidence/status:** Decompiled `FUN_00ab1110`, `FUN_00a47980`, `FUN_00ab4850`, `FUN_00a47a50`, and `FUN_00a45d60`; verified callback xrefs and action rows. Actions 666 and 672 both bind/test their completion route in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`; the viewer represents fixed action 8 as release to Sprint. Stage-aware action 667 remains unimplemented/excluded. Action-8, stage, and field meanings, clips, and timing remain unknown; this mixed sweep is [PARTIAL]. Cross-references: [ANIMATION_FORMAT.md §7.54](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 48.

## Sweep 49 — water-action and gun-emplacement completion evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback table base is `0x01769db8`. These evaluator branches establish action destinations only, not animation clips, poses, or player-facing semantics.

- **Discovery 1 — water actions 526/527 complete directly to wait action 0 [STATIC ANALYSIS ONLY].** Both `pl_act_water_action` rows (tflags `0x8/0x9`) reference `FUN_00ab4e70` at callback slots `0x0176a5f0/0x0176a5f4`. The evaluator checks only `player+0x4e68` bit 28. When set, it sanitizes `player+0x4e88` through `FUN_00a45d60`, then `FUN_00a47660` resolves the selector recipient via `FUN_00590b00` and dispatches fixed action **0** (`pl_act_wait`) through vtable `+0xb8`. No request/event branch was observed in this completion callback. The preceding Sweep 31 event-gated transitions to 526/527 do not establish their clip or trigger semantics.
- **Discovery 2 — gun-emplacement reaction/cover actions 488–490 and 492 share a completion-only return to ready-loop action 486 [STATIC ANALYSIS ONLY].** `FUN_00ab49d0` is referenced at slots `0x0176a558/0x0176a55c/0x0176a560/0x0176a568` by rows 488–490 (`pl_act_gunemp_reaction`, tflags `0/1/2`) and 492 (`pl_act_gunemp_cover`, tflag `1`). It checks only bit 28; on completion it sanitizes `player+0x4e88` and calls `FUN_00a46260`, which resolves the selector recipient and sends fixed action **486** (`pl_act_gunemp_ready_loop`) via vtable `+0xb8`. No earlier request/state branch is present; the reason the reaction and cover rows converge is unknown.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab4e70` (`0x00ab4e70`–`0x00ab4ea7`) and `FUN_00ab49d0` (`0x00ab49d0`–`0x00ab4a04`); decompiled `FUN_00a45d60`, `FUN_00590b00`, `FUN_00a47660`, and `FUN_00a46260`; verified callback data xrefs and destination rows in [ACTION_TABLE.md](ACTION_TABLE.md). Searches found no matching evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; numeric references elsewhere are not treated as evaluator coverage. Both discoveries remain [STATIC ANALYSIS ONLY]; no viewer coverage, clip identity, event timing, or field meaning is claimed. Cross-references: [ANIMATION_FORMAT.md §7.55](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 49.

## Sweep 50 — Jake hand-state evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Action IDs index [ACTION_TABLE.md](ACTION_TABLE.md); callback-table base is `0x01769db8`. This sweep maps native state/action routing only, not hand placement, skeleton attachments, clips, or visual behavior.

- **Discovery 1 — cover-wall Jake hand-ready loops prioritize aim/fire requests and choose a matching dash variant [STATIC ANALYSIS ONLY].** Actions **320/322/324/326/328/330** share `FUN_00ab1d10` (slots `0x0176a2b8/0x0176a2c0/0x0176a2c8/0x0176a2d0/0x0176a2d8/0x0176a2e0`). It checks Aim `req[34]` first; when clear it calls `FUN_00a48790`. Otherwise, clear Fire `req[36]` routes through `FUN_00a48240`, which selects one of dash actions **321/323/325/327/329/331** from the selector/context masks and player state bits 14/15. With Fire still set, the callback selects request pairs `req[92]/req[93]` when `FUN_00a451b0(3)&4` is set, or `req[134]/req[135]` otherwise; a matching state bit routes through `FUN_00a48840`. If those do not take a branch, `req[130]` calls `FUN_00a5a710`; otherwise pose maintenance calls `FUN_00a45da0`/`FUN_00a57ae0`. Request meanings beyond the mapped action-index bytes and mask semantics remain unknown.
- **Discovery 2 — Jake hand-ready/quick attacks share an event/request fork, then gate transitions by the current action code [STATIC ANALYSIS ONLY].** Actions **337/338** use `FUN_00ab1f40` (slots `0x0176a2fc/0x0176a300`); actions **339–346** use `FUN_00ab2090` (slots `0x0176a304`–`0x0176a320`). Both first test L0/coll0 event 17 plus `req[51]`, then call `FUN_00a6de60`. Otherwise, the ready-attack evaluator continues only when `player+0xf58 == 0x151`, and the quick-attack evaluator only for `0x153` or `0x154`: `req[411]` routes through `FUN_00a5ae90` with flag `0x80` to action **413**; `req[420]/[421]/[422]` route through `FUN_00a48d80` with flags `0x10/0x20/0x40` to actions **353/354/355** when that helper's linked-object guard permits. If no earlier branch applies, bit 28 routes to action **1** through `FUN_00a47840`. These are state transitions, not an identified hand-attack animation sequence.
- **Collateral — cover-wall hand-ready dash rows use a conditional completion destination [STATIC ANALYSIS ONLY].** Actions **321/323/325/327/329/331** share `FUN_00ab1f00`; on bit 28 it passes action **332** to `FUN_00a48340`. That helper dispatches **337** instead when `player+0x4e8c == 0`; otherwise it dispatches **332**. The meaning and producer of `player+0x4e8c` are unresolved.

**Evidence and limits:** Decompiled `FUN_00ab1d10`, `FUN_00ab1f00`, `FUN_00ab1f40`, `FUN_00ab2090`, `FUN_00a451b0`, `FUN_00a48240`, `FUN_00a48840`, `FUN_00a48340`, `FUN_00a5ae90`, `FUN_00a48d80`, and `FUN_00a47840`; disassembled the dash completion call and verified callback-table xrefs/action rows. Searches found no corresponding evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; no viewer implementation or coverage is claimed. Event/request producers, mask meanings, `player+0x4e8c`, clip identity, timing, and visual hand behavior remain unresolved. Cross-references: [ANIMATION_FORMAT.md §7.56](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 50.

## Player animation sweep 51 — water-action and Jake hand-ready dash evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — water action 546 completes to water action 519 [STATIC ANALYSIS ONLY].** Row 546 (`pl_act_water_action`, tflags `0x1a`) references `FUN_00ab54b0` at callback slot `0x0176a640`. On `player+0x4e68` bit 28, it sanitizes selector `0x207` through `FUN_00a45d60` and `FUN_00a47700` dispatches fixed action 519 to the resolved recipient. Action 519 is another `pl_act_water_action` row; no further identity or behavior is inferred.
- **Discovery 2 — Jake hand-ready dash rows 332–336 use a spatial/query early exit and linked-object-dependent destination [STATIC ANALYSIS ONLY].** These rows share `FUN_00ab8860` at callback slots `0x0176a2e8`–`0x0176a2f8`. Bit-28 completion calls `FUN_00a5a270`; independently, a `FUN_005064b0` result with bit `0x4` and normalized absolute angle difference `<= DAT_0151195c` takes the same exit. The helper resolves action **338** when the selector-resolved actor has a linked object at `+0x4e8c` that passes the observed DTI/type/state checks, or when linked-object `+0xf4` minus actor `+0xf4` is `>= DAT_01510a14`; otherwise it resolves action **337**. The DTI global, object tests, query, and thresholds have no established gameplay meaning.
- **Additional ordered gates in `FUN_00ab8860`:** after the two early exits, clear `req[34]` (`param_1+0x4a6`) routes to action **7**. If held, req[411] (`+0x61f`) calls `FUN_00a5ae90` with `0x80` (action 413); req[420]/[421]/[422] (`+0x628/+0x629/+0x62a`) call `FUN_00a48d80` with `0x10/0x20/0x40` (actions 353/354/355 subject to its guard). With `player+0x4e68` bit 29, req[335]/req[336] (`+0x5d3/+0x5d4`) route to actions 335/336; otherwise pose maintenance runs. Request producers and semantics remain unknown.

**Evidence and limits:** Decompiled `FUN_00ab8860`, `FUN_00a5a270`, `FUN_00a45d60`, `FUN_00a47700`, `FUN_00a5ae90`, and `FUN_00a48d80`; verified callback data xrefs at `0x0176a640` and `0x0176a2e8`–`0x0176a2f8`, plus destination rows. No matching evaluator binding was established in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. No clip identity, authored event meaning, visual behavior, or runtime coverage is claimed. Cross-references: [ANIMATION_FORMAT.md §7.57](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 51.

## Sweep 52 — gun-emplacement ready/fire request arbitration (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

- **Discovery 1 — ready-loop action 486 arbitrates an object/state gate, action-487 request, and a second request [STATIC ANALYSIS ONLY].** Callback slot `0x0176a550` references `FUN_00ab99f0`. It resolves the player object and walks its DTI parent chain for `DAT_01803ba4`; a matching object with nonzero byte `+0x32a4` bypasses an early route, while otherwise `(player+0x4e74 bit 2 set) && (player+0x4e78 bit 8 clear)` dispatches action **485**. The later object predicate is `object+0x3139 != 0 && (*(byte *)(object+0x313c) & 1) != 0`. The byte at `uPlIntel+0x66b` (request index 487) dispatches action **487** when that predicate is false; a matching DTI object plus `uPlIntel+0x4d8` dispatches action **491**. With the index-487 byte set, `uPlIntel+0xa6b` clear, and the predicate/object present, the evaluator calls the object's vtable `+0x1b8`; otherwise it maintains aim/pose via `FUN_00a45da0`/`FUN_00a57ae0`. The object fields and virtual call are unresolved; no gameplay semantics are assigned.
- **Discovery 2 — action 487 is request/object-gated but ordinarily returns directly to ready-loop 486 without a completion-bit test [STATIC ANALYSIS ONLY].** Callback slot `0x0176a554` references `FUN_00ab9b40`. It repeats the DTI/+0x32a4 early-route bypass and the bit-2/bit-8 route to 485, then evaluates the same object predicate. If the index-487 byte is set while the predicate is false, it only maintains aim/pose and returns; all other paths dispatch action **486** through `FUN_00a46260`. The callback never tests `player+0x4e68` bit 28, so this return is not shown to wait for animation completion.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab99f0` and `FUN_00ab9b40`; verified callback xrefs and action-table rows. `FUN_00a46210`, `FUN_00a46290`, `FUN_00a462c0`, and `FUN_00a46260` resolve the recipient and dispatch actions 485, 487, 491, and 486 respectively through vtable `+0xb8` (the action-485 helper also calls `FUN_00ab6d30`). No evaluator binding was found in the viewer. Opaque state/object fields, request producers, virtual-call semantics, clip identity, and timing remain unknown. Cross-references: [ANIMATION_FORMAT.md §7.58](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 52.

## Sweep 53 — damage-spin and damage-common completion routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

- **Discovery 1 — buttobi damage-spin actions 628/629 hand off to damage-lying action 588 on bit-28 completion [STATIC ANALYSIS ONLY].** Both `pl_act_buttobi_damage_spin` rows use `FUN_00ab3c20`, verified at callback slots `0x0176a788` and `0x0176a78c`. The evaluator tests only `player+0x4e68` bit 28; when set, its helper chain dispatches fixed action **588** (`pl_act_damage_lying_loop`, tflags `0x40`) to the selector-resolved recipient through vtable `+0xb8`. No event/request branch was observed.
- **Discovery 2 — damage-common action 600 chooses bound-damage action 596/597 from recipient bit 5 [STATIC ANALYSIS ONLY].** Callback `FUN_00ab3250` at slot `0x0176a718` waits only for `player+0x4e68` bit 28, then calls `FUN_00a493a0`. That helper resolves the recipient with `FUN_00590b00`, tests the resolved object's `+0x4e68` bit 5, and dispatches action **597** (`pl_act_bound_damage_common`, tflags `0x90`) when set or **596** (same action class, tflags `0x50`) when clear, via vtable `+0xb8`. The bit's meaning is unknown.

**Evidence and limits:** Decompiled `FUN_00ab3c20`, `FUN_00ab3250`, and `FUN_00a493a0`; verified callback data xrefs at `0x0176a788/0x0176a78c` and `0x0176a718`, plus destination rows. These are native action routes only; field/action names do not establish gameplay meaning, animation clips, timing, or viewer behavior. No engine implementation or coverage is claimed. Cross-references: [ANIMATION_FORMAT.md §7.59](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 53.

## Sweep 54 — climb base-state event gates and status synchronization (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Callback-table rows **556/557** (`pl_act_climb_action`, tflags `0x22c/0x22d`) both point to `0x00abffe0` (slots `0x0176a668/0x0176a66c`). A Ghidra call xref at `0x00abfff5` reaches `FUN_00ab57f0`; the callback body itself is not recognized as a function in the current database.

- **Discovery 1 — callback-context bytes gate different climb-action transitions by current action [STATIC ANALYSIS ONLY].** In `FUN_00ab57f0`, when `player+0xf58 == 0x22c` (action 556), a nonzero byte at `uPlIntel+0x6b2` requests action **558** (`0x22e`). For any other current action in this shared callback path, a nonzero byte at `uPlIntel+0x6b3` requests action **559** (`0x22f`). The `+0x6b3` gate is not checked in the action-556 branch; neither route is gated on motion-finished bit 28. These byte meanings and the request producers are unresolved.
- **Discovery 2 — climb callback synchronizes player status bit 12 from a float sign on every evaluation [STATIC ANALYSIS ONLY].** Before testing the action gates, `FUN_00ab57f0` sets `player+0x4e74` bit 12 when `player+0x4f4c > 0.0`, and clears it otherwise. This is observed for the shared callback at rows 556/557; no semantic meaning is assigned to the float or status bit.

**Evidence and limits:** Ghidra decompilation of `FUN_00ab57f0` (`0x00ab57f0`–`0x00ab5889`), its caller xref at `0x00abfff5`, and `ACTION_TABLE.md` rows 556/557. The unrecognized caller body prevents attributing any additional behavior to the full callback. No clip, authored event timing, climbing/partner semantics, viewer binding, or runtime coverage is established. Both discoveries remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.60](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 54.

## Sweep 55 — cover-wall hand-type-change evaluator exits (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Rows **90/91, 132/133, 187/188, and 225/226** (`pl_act_cover_wall_hand_type_change`) share `FUN_00abe970` at callback slots `0x01769f20/0x01769f24`, `0x01769fc8/0x01769fcc`, `0x0176a0a4/0x0176a0a8`, and `0x0176a13c/0x0176a140`.

- **Discovery 1 — the completion route changes according to callback byte `+0x4a6` and selected-recipient state [STATIC ANALYSIS ONLY].** `FUN_00abe970` first calls `FUN_00ab9f00`; a handled result exits before the callback's own completion check. Otherwise, only `player+0x4e68` bit 28 advances this evaluator. If callback-context byte `+0x4a6` is clear, it samples the `FUN_00a451b0(3)` context mask and calls `FUN_00a48790`. That helper resolves the selector recipient and compares its `+0x3b70` and `+0x3b74`: unequal values allow actions **88/130/185/223** according to mask bits `0x4/0x40`; equal values select **1**, **138**, or **227** from those bits. The compared fields and mask semantics are unknown.
- **Discovery 2 — setting `+0x4a6` enables a different, state-paired gate before the cover-context fallback [STATIC ANALYSIS ONLY].** If the byte is set and `player+0x4e68` bit 19 is clear, `player+0x3b70 == 1` selects callback bytes `+0x4e0/+0x50a`; otherwise it selects `+0x4e1/+0x50b`. A nonzero byte in the selected pair calls `FUN_00a488e0` with context mask bit `0x1` or `0x2`, which maps to cover-wall walk actions **92/93/134/135**. If no selected byte is set—or bit 19 is set—the evaluator calls `FUN_00a48730`, whose context mask bits `0x4/0x40` select cover-wall loop actions **87/129/184/222**. Byte meanings remain unresolved.

**Evidence and limits:** Decompiled/disassembled `FUN_00abe970` (`0x00abe970`–`0x00abea96`), `FUN_00ab9f00`, and dispatch helpers `FUN_00a48790`, `FUN_00a488e0`, and `FUN_00a48730`; verified callback data xrefs and action-table rows. These are native action transitions only; no hand/cover meaning, clip identity, event timing, viewer binding, or runtime coverage is established. Both discoveries remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.61](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 55.

## Sweep 56 — cover-wall weapon-ready-end stack continuation (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

Cover-wall weapon-ready-end rows **102/103, 145/146, 195/196, 234/235** share `FUN_00ab8e10` (callback slots `0x01769f50/0x01769f54`, `0x01769ffc/0x0176a000`, `0x0176a0c4/0x0176a0c8`, `0x0176a160/0x0176a164`). Rows **173/262** use sibling callback `FUN_00ab8e60` at `0x0176a06c/0x0176a1d0`.

- **Discovery 1 — a bounded pending-action stack resumes before the ordinary completion fallback [STATIC ANALYSIS ONLY].** Both callbacks first call `FUN_00ab6820`. It only consumes a stack entry when `player+0x4e68` bit 28 is set, stack count `player+0x3a90` is 1–16, and the top entry at `player+0x3a4c+count*4` is not sentinel `0x2cd`. It then decrements the count, writes `0x2cd` into the popped slot, and handles that entry; the callback returns without its normal completion route when the helper handles it. Out-of-range, empty/sentinel, or unfinished states leave the entry untouched and return 0.
- **Discovery 2 — popped action codes select distinct continuation handlers, with an explicit default action [STATIC ANALYSIS ONLY].** `FUN_00ab6820` maps `{0x6a,0x95,0xc7,0xee}` to `FUN_00a59870` with a selector sanitized from `FUN_00a451b0(3)`, and `0x1b2` to the same helper with selector sanitized from literal `0x10`. Codes `{0x6b,0x6c,0x6d,0x96,0x97,0x98,0xc8,0xc9,0xca,0xef,0xf0,0xf1}` use `FUN_00a59c10` after restoring a stored selector from `player+0x4990` (or `FUN_00a43620` when it is `-1`) into callback-context `+0xf34`. Codes `{0x79,0xa4,0xd6,0xfd}` use `FUN_00a5a350`; `{0x73,0x9e,0xd0,0xf7,0x1b4}` use `FUN_00a74270`; all other popped codes dispatch action **0** through `FUN_00a47840`. These raw codes and fields remain semantically unidentified.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab6820`, `FUN_00ab8e10`, and `FUN_00ab8e60`; verified callback xrefs for rows 102/103, 145/146, 173, 195/196, 234/235, and 262. If no stack route handles the frame, `FUN_00ab8e10` checks completion and routes through `FUN_00a48940` with `FUN_00a451b0(3)`, while `FUN_00ab8e60` uses `FUN_00a48730` with `FUN_00a451b0(1)`. No clip identity, authored timing, meaning of the stack codes, or viewer/runtime behavior is established. Both discoveries remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.62](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 56.

## Sweep 57 — pending-action stack bounds and chained resume behavior (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

- **Discovery 1 — stack pushes are bounded and silently dropped at capacity [STATIC ANALYSIS ONLY].** `FUN_00a42ee0` writes the supplied code to `player+0x3a50[count]` and increments `player+0x3a90` only when the old count is 0–15. It does not overwrite at depth 16, repair invalid counts, or filter code values; calls with negative or `>=16` counts return without changing the stack. This complements the pop-side depth 1–16 bound and `0x2cd` sentinel check from Sweep 56.
- **Discovery 2 — resuming a code can enqueue another continuation before requesting an intermediate variant [STATIC ANALYSIS ONLY].** `FUN_00ab6820` dispatches some popped groups into `FUN_00a59870`, `FUN_00a59c10`, or `FUN_00a5a350`; those helpers themselves call `FUN_00a42ee0` before selected `FUN_00a46050` requests. For example, the `FUN_00a59870` flag-`0x4` route can push `0x6a` (or `0xc7` under selector bit `0x40`) before requesting variant action `0x67` (or `0xc4`); its flag-`0x8` route similarly pushes `0x95`/`0xee` before variant requests. Thus a successful pop may leave a fresh pending code while scheduling another action; this is not a single-level restore in those branches.
- **Discovery 3 — a popped code is considered handled even if its delegate returns without scheduling an action [STATIC ANALYSIS ONLY].** After a recognized code is popped, `FUN_00ab6820` returns 1 unconditionally after invoking its delegate; `FUN_00ab8e10`/`FUN_00ab8e60` then skip their ordinary bit-28 completion resolver. The delegate can early-return: `FUN_00a59870` returns 0 when its actor lookup or `FUN_00a522a0(1)` gate fails, and `FUN_00a59c10` exits when its bounded 24-record selection scan finds no active record/object. The stack entry has already been removed, and the caller still takes the handled path; actual frequency and intent are unknown.

**Evidence and limits:** Decompiled `FUN_00a42ee0`, `FUN_00ab6820`, `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; checked push-helper and callback xrefs. These are native stack/control-flow facts only; no claim is made about producer frequency, player-visible loss, animation identity, or runtime coverage. All three discoveries remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.63](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 57.

## Sweep 58 — Piers-canon and weapon-ready-loop state evaluation (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]

- **Discovery 1 — Piers-canon fire actions 312/316 have a lookup-sensitive completion route [STATIC ANALYSIS ONLY].** Both rows use `FUN_00ab1290` at callback slots `0x0176a298/0x0176a2a8`. Each evaluation first calls `FUN_00a43650(0)`. A nonzero result leaves the current action untouched until `player+0x4e68` bit 28 is set; at completion, bit 4 sends the sanitized `player+0x4e88` selector through `FUN_00a49050` to action 427, while a clear bit 4 sends it through `FUN_00a47840` to action 1. If the initial lookup is zero, action 1 is requested through `FUN_00a47840` regardless of bit 28. The helpers still require a selector-resolved recipient; lookup/context meanings are unknown.
- **Discovery 2 — weapon-ready loop 318 arbitrates release, descriptor-gated variants, and Fire-side evade requests [STATIC ANALYSIS ONLY].** `FUN_00ab1b20` (slot `0x0176a2b0`) first checks Aim `req[34]` (`uPlIntel+0x4a6`): release routes to motion-ex action 319 via the sanitized selector, without waiting for completion. With Aim held and Fire `req[36]` clear, it requires a selector-resolved object whose vtable `+0x10` result, read by `FUN_00464340`, satisfies `(word & 0xffff00) == 0x10000`; then req[333] (`+0x5d1`) selects action 333, otherwise req[334] (`+0x5d2`) selects 334 versus 332. `FUN_00a48340` redirects any of 332–334 to action 337 when the recipient's `+0x4e8c` is zero; a missing object or descriptor match leaves the current action unchanged. With Fire held, priority is req[411] (`+0x61f`) → action 413, then req[420]/[421]/[422] (`+0x628/+0x629/+0x62a`) → actions 353/354/355; with none set, pose/aim maintenance runs. Request, descriptor, and byte semantics remain unresolved.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab1290` and `FUN_00ab1b20`, traced `FUN_00a43650`, `FUN_00a49050`, `FUN_00a47840`, `FUN_00a48340`, `FUN_00a48d80`, and `FUN_00a5ae90`, and checked callback-table xrefs for actions 312/316/318. These are native evaluator/action edges only; no cannon semantics, clip identity, authored timing, runtime frequency, or viewer behavior is established. Both discoveries remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.64](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 58.

## Sweep 59 — cross-sweep evaluator linkage audit [STATIC ANALYSIS ONLY]

This is a relevance pass over functions already documented in earlier sweeps, not a new evaluator discovery. Ghidra function xrefs were checked to confirm these overlaps; existing sweep evidence supplies the branch/action details.

- **Shared dispatch helpers are caller-flagged, not universal request mappings.** `FUN_00a5ae90` is called by `FUN_00ab2700` (action 84; Sweep 38), `FUN_00ab1f40`/`FUN_00ab2090` (Jake ready/quick attacks; Sweep 50), `FUN_00ab8860` (Jake dash; Sweep 51), and `FUN_00ab1b20` (action 318; Sweep 58). Their req[411] routes pass flag `0x80` to action 413. By contrast, Sweep 20 documents a distinct `FUN_00a5ae90(...,0x20000)` slide-turn route to action 415; the helper name alone does not identify a fixed destination. `FUN_00a48d80` is also shared by the action-84, cover-loop, Jake, and action-318 evaluators: flags `0x2/0x4/0x8` map req[420/421/422] to 420/421/422 (with req[420] context redirects to 270/268 in Sweeps 25/38), while flags `0x10/0x20/0x40` in Sweeps 50/51/58 map the same request slots to 353/354/355. The branch's caller and selector flags therefore matter; request producer/input semantics remain unresolved.
- **Action 427 is a shared completion destination across otherwise distinct evaluator families.** Ghidra xrefs for `FUN_00a49050` include `FUN_00ab1290` (Piers-canon 312/316; Sweep 58), `FUN_00ab3320` (low-posture equipment/fire 435–438; Sweep 36), `FUN_00ab45e0` (damage-lying 588/590; Sweep 26), and `FUN_00ab3030` (shared damage callbacks; Sweeps 40/47). The documented gates differ: lookup/completion/bit 4, completion/bit 5, and damage predicates/state bits. They converge on row 427 (`pl_act_lying_down_weapon_ready_loop`), but this does not establish one shared gameplay meaning or universal fallback.
- **Pending stack continuations and live evaluators converge on existing handler helpers.** `FUN_00ab6820` (Sweep 56/57) calls `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; xrefs also connect the first two to tablet-ready evaluator `FUN_00ab23c0` (Sweep 36), and `FUN_00a5a350` to cover-peeping `FUN_00abef00` (Sweep 39) and weapon-ready-loop `FUN_00abf570` (Sweep 25). Thus queued continuation dispatch reuses helpers also reached by evaluator paths. This is a call-graph overlap only: stack tokens are not equated with request bytes, and identical player-visible effects are not inferred.

**Evidence and limits:** Checked Ghidra function xrefs for `FUN_00a5ae90`, `FUN_00a48d80`, `FUN_00a49050`, `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; reused the previously documented evaluator predicates rather than expanding decompilation into new functions. No new action edge, gameplay interpretation, viewer binding, or coverage claim is added. See [ANIMATION_FORMAT.md §7.65](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 59.

## Sweep 60 — weapon-tame-loop dispatch and completion fan-out [STATIC ANALYSIS ONLY]

Actions **279/285/289/295/301/305** share evaluator `FUN_00ab8540`; Ghidra callback-table xrefs include slots `0x0176a214/0x0176a22c/0x0176a23c/0x0176a254/0x0176a26c/0x0176a27c`. Action 301 (`pl_act_weapon_tame_loop`, flags `0x48`) is the main row tracked here.

- **Discovery 1 — Aim release selects a cover-end/idle route from recipient state rather than waiting for motion completion.** When `req[34]` (`param_1+0x4a6`) is clear, `FUN_00ab8540` immediately sanitizes `player+0x4e88` and calls `FUN_00a48790`. That resolver compares the selected recipient's `+0x3b70` and `+0x3b74` fields and samples `player+0x4e68` bit 12 (mask `0x4`) and bit 19 (mask `0x40`). If the fields differ, `(bit12,bit19)` values `(0,0)/(0,1)/(1,0)/(1,1)` route to actions **130/223/88/185** respectively; if equal, bit12 set routes to **1**, otherwise bit19 selects **227** versus **138**. The action table identifies 1 as `pl_act_walk_to_wait` and the other destinations as `pl_act_cover_wall_end` variants. Field semantics beyond their use in this comparison remain unresolved. This clear-Aim early return is separate from the later completion path.
- **Discovery 2 — completed tame-loop variants fan out to cover-ready-begin or weapon-fire rows by context and elapsed-time threshold.** On the Aim-held path, `FUN_00ab6360` may first handle directional requests; action-local `+0x4dc/+0x506` gates may divert through `FUN_00a5a710`; separate state/byte-pair gates can call `FUN_00a48840` to hand-type-change actions **91** or **133**. Otherwise, when the evaluator reaches its completion branch, it keeps pose if motion-finished bit 28 is clear or if `player+0x4e78` bit 11 and `player+0x4e74` bit 5 are both set. With bit 28 set and that exception clear, `player+0x4e68` bit 12 routes to action **277**; otherwise bits 19/16 select **283** (both clear), **299** (19 set, 16 clear), or a timed fire pair: **287/288** when 19 is clear and **303/304** when 19 is set. For each pair, `DAT_017d0468+0xd8 <= player+0x4f8c` selects the higher action ID (288 or 304); otherwise it selects 287 or 303. Rows 277/283/299 are cover-wall weapon-ready-begin variants, while 287/288/303/304 are weapon-fire variants. The gates are preserved as native predicates; bit meanings and timer units are not inferred.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab8540`; traced `FUN_00a48790`, `FUN_00a48840`, `FUN_00a47700`, `FUN_00a451b0`, and `FUN_00a45d60`; checked callback slots and destination action rows. The existing viewer has no action-301 evaluator/transition binding; no clip identity, authored timing, request producer beyond the existing Aim mapping, or runtime behavior is claimed. Both findings remain [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.66](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 60.

## Sweep 61 — grenade-remocon action 53 evaluator [STATIC ANALYSIS ONLY]

Action **53** (`pl_act_grenade_remocon_action`, flags `0x200`) uses evaluator `FUN_00ab2240` at callback slot `0x01769e8c`.

- **Discovery 1 — action-local state and weapon change preempt the Aim-release exit.** In callback order, nonzero byte `+0x61f` first calls `FUN_00a5ae90` with selector `0x80` and returns; this helper's selector route requests action **413** (`pl_act_sliding`). Otherwise req[38] (`+0x4aa`) calls `FUN_00a59c10` with `FUN_00a451b0(3)` and returns. Only after both gates fail does clear Aim req[34] (`+0x4a6`) dispatch action **54**. Thus this row's special action-local gate and weapon-change request take priority over the same-class action54 exit; the meaning of `+0x61f` and the selector value is unresolved.
- **Discovery 2 — Aim-held action 53 has two gated spatial routes before its motion-ex/Fire exits.** Nonzero `+0x4d9` returns through `FUN_00a684e0` with selector bit 4. If clear, the callback marks record 0x16 using `FUN_00a4b220(0x16)` (sets byte `+6` on a non-null entry at `owner+0x461c+0x16*4`), then tests `+0x503`; if set, it calls the same helper with selector bit 8. The helper resolves the selected actor, runs world/path calculations, updates recipient position/orientation, and chooses among cover actions 85/86 or 127/128 using selector bit 4 and `DAT_0151299c < local_74`: selector bit 4 set yields 86 when true and 85 when false; clear yields 128 when true and 127 when false. Meanings of the local gates, record marker, comparator, and spatial fields remain unknown. After those gates, `+0x4d8` requests action **84**; only then does Fire req[36] (`+0x4a8`) call `FUN_00a483c0`. That shared helper's state-bit fan-out to grenade-remocon rows 474/439, 213/120, 252/163, or 55 was documented in Sweep 39; this trace adds action 53's caller and its distinct preceding gates, not new meanings for those bits.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab2240`; decompiled `FUN_00a684e0`, `FUN_00a483c0`, `FUN_00a47700`, `FUN_00a5ae90`, and `FUN_00a4b220`; checked the callback-table xref and destination rows. No matching action-53 evaluator binding was found in the viewer. No request producer, clip identity, authored timing, or runtime/player-facing meaning is established. Both findings are [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.67](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 61.

## Sweep 62 — attack-ex and go-lying-down callback routing [STATIC ANALYSIS ONLY]

- **Finding 1 — attack-ex rows 347–350 have a completion-gated Aim split.** Their shared callback `FUN_00ab21e0` (table xrefs `0x0176a324/0x0176a328/0x0176a32c/0x0176a330`; flags `0x1e`–`0x21`) waits for selected recipient `+0x4e68` bit 28. Once set, Aim req[34] (`owner+0x4a6`) set sanitizes `owner+0x4e88` with `FUN_00a45d60` and dispatches through the existing context helper `FUN_00a47a50`; req[34] clear calls `FUN_00a47840`, which dispatches action 1. The helper's already-documented contexts include `0x226`→495, `0x227`→503 when signed `player+0x4e84 >= 0` and otherwise 34, and other contexts→34. This adds the attack-ex callback's completion/Aim gate, not new meaning for the shared helper or action clips.
- **Finding 2 — go-lying-down rows 353–355 can return to the weapon-ready loop.** Their shared `FUN_00ab2e30` callback (xrefs `0x0176a33c/0x0176a340/0x0176a344`; flags `0x10/0x20/0x40`) first checks `FUN_005e1800(0x11)`, Fire req[36] clear (`owner+0x4a8 == 0`), a resolved object from `FUN_00a43650(0)`, its `map_actor_action_state() & 1`, and current action `player+0xf58` in 420–422. If all hold, it uses `FUN_00a47a50` for the context-dependent route above. Otherwise, selected-recipient `+0x4e68` bit 28 dispatches action 318 via `FUN_00a480b0`; without bit 28 it refreshes linked-state fields through `FUN_00a45da0` and calls `FUN_00a57ae0`. The event query, state bits, linked fields, and per-frame helper semantics remain unresolved.

**Evidence and limits:** Decompiled `FUN_00ab21e0`, `FUN_00ab2e30`, and the called dispatch helpers; checked callback-table xrefs and destination rows. Viewer source search found no binding for either callback/action family. No producer mapping, motion/clip identity, timing, or visual behavior is established. Both findings are [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.68](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 62.

## Sweep 63 — Gadget callback state arbitration [STATIC ANALYSIS ONLY]

- **Finding 1 — look-gadget and gadget rows share one callback.** Ghidra callback-table xrefs place `FUN_00ab7780` at action 27 (`pl_act_look_gadget`, flags `0x0`, slot `0x01769e24`) and action 468 (`pl_act_gadget`, flags `0x20`, slot `0x0176a508`). The callback does not branch on these row flags; its relevant gate is `player+0x4e68` bit 4. When that bit is clear, it first calls shared request evaluator `FUN_00ab5a30`; a nonzero return ends this callback immediately. Thus the shared evaluator can preempt the gadget callback's local exits in the bit-clear case; this does not establish the meaning of the handled request.
- **Finding 2 — the fallthrough splits between maintenance and motion dispatch.** If the request evaluator does not return early (or is skipped because bit 4 is set), `player+0x4e78` bit 10 takes a helper path through `FUN_00a45da0` and `FUN_00a57ae0`. Otherwise, bit 4 set calls `FUN_00a49020`, which dispatches fixed action 456 (`pl_act_motion_ex`); bit 4 clear sanitizes `player+0x4e88` via `FUN_00a45d60` and calls `FUN_00a47700`. The latter destination is not assigned here because its action result in this call path is unresolved. No meaning is assigned to either state bit or the maintenance helpers.

**Evidence and limits:** Decompiled/disassembled `FUN_00ab7780`, `FUN_00ab5a30`, `FUN_00a45d60`, `FUN_00a47700`, and `FUN_00a49020`; checked `FUN_00ab7780` xrefs, callback slots, and rows 27/468. Exact viewer search found no binding for action 27/468 or `FUN_00ab7780`. No request producers, motion clip identity, timing, or gameplay meaning is claimed. See [ANIMATION_FORMAT.md §7.69](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 63.

## Sweep 64 — weapon-change callback arbitration [STATIC ANALYSIS ONLY]

- **Discovery 1 — one completion-only callback is shared by 40 weapon-related rows.** `void FUN_00ab2850(int param_1)` is assigned to 26 weapon-change/mode-change rows (`107,108,113,114,116,117,150,151,156,157,159,160,161,200,201,206,207,209,210,239,240,245,246,248,249,250`) and 14 weapon-fire rows (`274,275,280,281,286,287,288,290,291,296,297,302,303,304`). It tests only `param_1+0x4e68` bit 28; if set, it samples `FUN_00a451b0(3)`, passes the result through `FUN_00a45d60`, then calls the existing context resolver `FUN_00a489e0`. No row-tflag branch appears in this callback.
- **Discovery 2 — a ten-row weapon-change callback prioritizes three context/request gates before completion.** `void __thiscall FUN_00ab2b40(int param_1,int param_2)` handles rows `110,111,153,154,155,203,204,242,243,244`. In order: mask bit `1` with `param_1+0x4e4` and `+0x50f` clear; bit `2` with `+0x4e5` and `+0x510` clear; bit `0x800` with `+0x530` clear. Each early branch sanitizes the current selector via `FUN_00a45d60`, calls `FUN_00a48b60`, and returns. Otherwise, if `param_2+0x4e68` bit 28 is set, it calls `FUN_00a489e0`. Relative to the previously identified request base `param_1+0x484`, the byte pairs correspond to req[96]/req[139], req[97]/req[140], and req[172]. The request-byte and state-bit meanings remain unknown. `FUN_00a489e0`/`FUN_00a48b60` destinations and mask construction were already documented in Sweeps 34/25; the new finding is this callback family's gate ordering and reuse.

**Evidence and limits:** Scanned 705 player callback slots at `0x01769db8`, verified both exact action groups, decompiled both callbacks and shared resolvers, and raw-disassembled both callback entries. The viewer has generic weapon-ready decisions (`re6_archive/src/combat.rs::extended_weapon_ready_transition`) and weapon-fire playback (`re6_archive/examples/play.rs::start_weapon_fire`), but no `ActionId` bindings for these native rows or implementation of these callback predicates. No producer mapping, action behavior, clip identity, or runtime parity is claimed. Both findings are [STATIC ANALYSIS ONLY]. See [ANIMATION_FORMAT.md §7.70](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 64. Run record: [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 65 — cover-wall ready-loop and lying-down turn callback arbitration [STATIC ANALYSIS ONLY]

- **Discovery 1 — eight cover-wall weapon-ready-loop rows use a distinct ordered evaluator.** `void __thiscall FUN_00abf370(int param_1,undefined4 param_2);` serves rows `100,101,143,144,193,194,232,233`. Clear req[34] (`+0x4a6`) immediately dispatches through `FUN_00a47ae0`; otherwise `FUN_00ab6360` runs first. Its fallthrough checks mask bits 1/2 against clear byte pairs `+0x4e4/+0x50f` and `+0x4e5/+0x510`, routing through `FUN_00a48b60`; then prioritizes req[38], req[41], req[37], req[56], and finally req[36]. This differs from Sweep 25's `FUN_00abf570` (rows 172/261), which checks req[172] before its directional handler and tests Fire before the weapon-change requests. The two callbacks share helpers but not this gate order.
- **Discovery 2 — three lying-down weapon-ready-turn rows can request one of four get-up actions.** `void __thiscall FUN_00ab2f70(int param_1,int param_2);` serves rows `430–432`. Its entry requires event `0x1f`, clear req[34], and `FUN_00a4a9e0(1)==1`. If `FUN_00a532c0()` returns 1, the callback continues only when `FUN_00a44550()` is nonzero; that predicate is exactly `player+0x3aac == 0.0`. It then calls `FUN_00a5ae10`, whose HP/`player+0x4e78` bit-2 selection maps to get-up actions 446–449 (`HP<2`: 448/449; otherwise 446/447; bit 2 selects the odd ID). If the entry gate fails, bit 28 completion calls `FUN_00a49050` (action 427); otherwise the callback takes the pose-maintenance path. Raw entry confirms `EDI=ECX` supplies the separate `+0x4a6` gate, while `ESI=[ESP+0x8]` is passed as `ECX` to `FUN_00a4a9e0(1)`, so the predicate reads the callback's second argument.

**Evidence and limits:** The combined audit scanned the 705 player callback slots, verified four exact groups (40/10 Sweep64 rows, 8 cover-loop rows, 3 lying-turn rows), and decompiled 14 callbacks/helpers, including the Sweep25 comparator and get-up selector helpers; no MCP/decompiler errors. `ACTION_TABLE.md` identifies 430–432 as `pl_act_lying_down_weapon_ready_turn`, 446–449 as `pl_act_gets_up`, and 427 as `pl_act_lying_down_weapon_ready_loop`. Viewer code already has `select_get_up_action` for 446–449 and prone action/motion handling, but does not bind these native callback predicates; no viewer behavior or coverage changed. All findings are [STATIC ANALYSIS ONLY]. Candidate output: `/tmp/re6-sweep65-candidate-scan.log`; final audit: `/tmp/re6-sweep64-65-action-audit.log`; see [ANIMATION_FORMAT.md §7.71](ANIMATION_FORMAT.md), [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 65.

## Sweep 66 — damage-sticking-end and weapon-fire callbacks [STATIC ANALYSIS ONLY]

- **Action 654 — `FUN_00ab3ca0`.** This callback is assigned to row 654 (`pl_act_damage_sticking_end`). With bit 28 set in `param_1+0x4e68`, it reads selector `((*(u32 *)(param_1+0x2a08)) >> 4) & 0x3f`: states 0, 1, 3, and 5 route through `FUN_00a49050` (action 427); state `0x11` calls `FUN_00a74aa0(param_1,10,0x28c,0)`; other states use `FUN_00a47840` (action 1). With bit 28 clear, bit 2 selects `FUN_00a45da0()` plus `FUN_00a57ae0()` maintenance.
- **Action 658 — `FUN_00ab9890`.** Row 658 (`pl_act_weapon_fire`) first requires flag bit 1 from `FUN_00e05e30(param_2)`, `FUN_00ab6710(param_2)`, and a nonzero byte at `param_1+0x4a8`. `FUN_00a52240()>0` selects `FUN_00a495b0`; otherwise the `FUN_00554210(FUN_00a45d60())`, `FUN_00a532c0()`, and flag-bit-4 gates select `FUN_00a5b1a0` or the context route `FUN_00ab6ce0`. On completion, bit 28 clear uses the maintenance pair above; bit 28 set routes selector states 2–5 to `FUN_00a494e0` (action 654) only when `FUN_00a44410()==0x200`, otherwise to `FUN_00a49570` (action 656).
- **Sweep32 cross-check.** Rows 652, 653, and 656 are upstream request evaluators (`FUN_00ab94a0`, `FUN_00ab95d0`, `FUN_00ab96c0`) with shared guard `FUN_00ab6590`; they are not the new row-654/658 callback bodies. The existing viewer models routes into actions 654/658, not these native callback predicates.

**Evidence and limits:** The live audit scanned 705 callback slots, verified rows 654/658, and decompiled 16 functions without errors. Audit script: [`scripts/re6_sweep.py 66`](../scripts/re6_sweep.py 66); report: `/tmp/re6-sweep66-player-action-audit-final.log`. This is static control-flow evidence only; no viewer behavior or coverage change is claimed. The scoped viewer-cluster metric remains 21/23.

## Sweep 67 — cover-wall weapon-ready callbacks [STATIC ANALYSIS ONLY]

- **Finding 1 — ready-begin variants.** `FUN_00ab2a60` handles rows 98/99, 141/142, 191/192, and 230/231. On `param_1+0x4e68` bit 28, it samples `FUN_00a451b0(3)`, normalizes through `FUN_00a45d60`, and routes via the existing `FUN_00a489e0` resolver; otherwise it uses `FUN_00a45da0()` and `FUN_00a57ae0()` maintenance. `FUN_00ab2ac0` handles rows 171/260 with the same completion gate, but `param_1+0x4e74` bit 5 chooses the ready-end resolver `FUN_00a47da0` versus ready-begin resolver `FUN_00a489e0`.
- **Finding 2 — ready-end resolver.** `FUN_00ab1480` handles rows 278/284/294/300. On motion completion (bit 28), it samples and normalizes the same event selector before calling `FUN_00a47da0`; otherwise it uses the maintenance pair. `FUN_00a47da0` routes flag bit `0x10` to action 308; the remaining mask combinations select 273, 279, 285, 289, 301, or 305. The shared ready-begin resolver `FUN_00a489e0` maps its masks to actions 100/101, 143/144, 172, 193/194, 232/233, or 261.
- **Related-script check.** The Sweep25 and Sweep65 ready-loop handlers and Sweep56 ready-end handlers were decompiled for comparison. Their richer input/stack-code gates are distinct. The shared `scripts/re6_sweep.py` decoder is reused; the Sweep64/65 fixed group assertions and the 705-player-row Ghidra Script Manager scanner remain separate because their scopes and runtimes differ; 717 is the total action-row count including enemy metadata. The unowned table pointer `0x00ab2950` was excluded (`Function or symbol '0x00ab2950' not found.`).

**Evidence and limits:** The final MCP run scanned 705 callback slots, verified all three groups, and decompiled 11 named targets without errors. Script: [`scripts/re6_sweep.py 67-72`](../scripts/re6_sweep.py 67-72); report: `/tmp/re6-sweep67-player-action-audit-final.log`. These are static callback/selector relationships only; no gameplay, clip, timing, or viewer-coverage change is claimed. The scoped viewer-cluster metric remains 21/23.

## Sweep 68 — shared weapon-fire and damage/bound-recovery callbacks [STATIC ANALYSIS ONLY]

Callback table base is `0x01769db8` (705 player rows); `uPlIntel` request bytes are indexed as `+0x484+action_id`. The live table scan verified `FUN_00ab78e0` for weapon-fire rows **36, 104, 105, 119, 147, 148, 162, 174, 197, 198, 212, 236, 237, 251, 263, 311**, and `FUN_00ab4250` for rows **580, 581, 582, 584, 591, 592, 596, 597, 637, 642**. All conclusions below are static; request/event/state semantics remain unresolved where noted.

- **Finding 1 [STATIC ANALYSIS ONLY] — shared weapon-fire callback is an ordered multi-request dispatcher.** `FUN_00ab78e0(int param_1,int param_2)` immediately requests action **1** through `FUN_00a47840` when `FUN_00a43650(0)==0`. Otherwise, global context `FUN_00cc71a0()==0x1000`, L0/coll2 event `0x1f`, and clear Aim req[34] (`param_1+0x4a6`) store `FUN_00a43620()` at `param_1+0xf34` and call `FUN_00a59c10` with `FUN_00a451b0(3)|0x1000`. Next, `FUN_00a4b320(0)==1` plus clear req[34] routes through `FUN_00a47ae0` (stage-dependent 496/504/35 path already documented in Sweep25). If `FUN_00a4a8a0()==0`, the callback prioritizes weapon-change req[38] (`+0x4aa`) → `FUN_00a59c10`, req[41] (`+0x4ad`) → `FUN_00a74270`, then req[42] (`+0x4ae`) → `FUN_00a47ba0`; the selector is `FUN_00a451b0(3)` when state bits 12/13 are set, otherwise `0x10` when bit 4 is set or `0x1000` when clear.
- **Finding 1 (continued) [STATIC ANALYSIS ONLY] — event/Fire and lower-priority routing.** When `FUN_00ab6710(param_2)==1`, action-local req[267] (`+0x58f`) routes via `FUN_00a6de00` selector `0x10b`, req[268] (`+0x590`) via `FUN_00a47700` selector `0x10c`, then Fire req[36] (`+0x4a8`) via `FUN_00a67f00` with selector `0x10` for bit4-only context, `0` when bits12/13/4 are all clear, or `FUN_00a451b0(3)` when bit12 or bit13 is set. A separate context-`0x400` branch tests Fire req[36] plus L0/coll2 event `0x11`; current action 267/268 calls `FUN_00a47c30(0)`, otherwise `player+0x4e78` bit11 gates the context-selector call. If bits12/13 are both clear and `FUN_00a4b320(1)==1`, the order is req[411] (`+0x61f`) → `FUN_00a5ae90(0x80)`; req[41] → `FUN_00a74270(0x1000)`; req[420/421/422] (`+0x628/+0x629/+0x62a`) → `FUN_00a48d80(0x2/0x4/0x8)`; then `FUN_00a4b220(0x16)`, req[127] (`+0x503`) → `FUN_00a684e0(0x8)`, and req[84] (`+0x4d8`) → `FUN_00a47700(0x54)`. The 420 path can resolve contextually to 270/268; caller flags distinguish these `FUN_00a48d80` uses from other sweeps. When bits12/13 are set, a context result `0x104/0x109/0x10b` plus L0/coll2 event `0x11`, or `player+0x4f4c<=0`, enables req[41] → `FUN_00a74270(FUN_00a451b0(3))`; if req[41] is clear and bytes `+0x4e4/+0x4e5/+0x510/+0x50f/+0x530` are all clear, it calls `FUN_00a48b60` with that selector.
- **Finding 1 (completion/maintenance) [STATIC ANALYSIS ONLY].** If `player+0x4e68` bit28 is clear, the callback calls `FUN_00a45da0()`/`FUN_00a57ae0()` and returns. On completion, clear req[34] uses `FUN_00a47ae0`; with req[34] set, clear state bits12/13 calls `FUN_00a47a50(0)`, otherwise `FUN_00a489e0(FUN_00a451b0(3))`. The context selector's semantic meaning, global-mode values, request producers, and animation/event timing are not established. This handler is a broader ordered dispatcher than the distinct action658 callback `FUN_00ab9890` (Sweep66), action497/505 handler `FUN_00ab9cc0` (Sweep43), and prone-fire handler `FUN_00ab8f70` (Sweep22); the common `FUN_00ab6710`/`FUN_00a67f00` Fire route is call-graph reuse, not proof of equivalent gameplay or clip behavior.
- **Finding 2 [STATIC ANALYSIS ONLY] — damage/bound callback shares Sweep26 recovery routes but has additional event and critical-state branches.** `FUN_00ab4250(int param_1,int *param_2)` reads current action from `param_2[0x3d6]` (`+0xf58`) and calls the object's virtual method at vtable offset `+600`; only when that result is zero, state bit29 is set, and req[34] (`param_1+0x4a6`) is nonzero does it call `FUN_00a49300` (which calls `FUN_00abc150` and requests **585/586** by state bit5). State bit30 plus `FUN_00a4a9e0(1)==1` next checks req[701] (`+0x741`) → `FUN_00a492b0` → **701/702**, then req[1] (`+0x488`) → `FUN_00a49260` → **591/592**. For current actions **581/582** only, L0/coll0 event `0x11`, the same mode-1 predicate, and req[632] or req[633] (`+0x6fc/+0x6fd`) route via `FUN_00a493f0` to **632/633**, selected by state bit5.
- **Finding 2 (completion) [STATIC ANALYSIS ONLY] — HP-critical exit precedes ordinary recovery.** With `player+0x4e68` bit28 set, `FUN_00a532c0()==1` routes to action **688** via `FUN_00a49630`; otherwise `FUN_00a4a9e0(1)==1` routes to action **1** via `FUN_00a47840`; if neither, state bit5 selects **456** via `FUN_00a49020`, else **427** via `FUN_00a49050`. With bit28 clear, this callback simply returns (unlike `FUN_00ab45e0`, rows588/590, which performs pose maintenance). The mode-1 predicate returns low byte zero when `*(float *)(player+0x4f68)>5.0`, otherwise returns 1 iff bit18 of `*(uint *)(player+0x301c)` is clear; meaning of these fields remains unresolved. `FUN_00a532c0()==1` is the Sweep29 HP-critical state and routes here to the 688 dying loop; no damage/bound animation identity or live event timing is established. The shared recovery branches are compared with `FUN_00ab45e0` (Sweep26) and `FUN_00ab3030` (damage-reaction continuations); those prior behaviors are cross-references, not new discoveries.

**Evidence and limits:** Final audit scanned all 705 callback slots and asserted both exact groups; it decompiled both new callbacks, the Sweep26/29/22/43/66 comparators, and eight destination/predicate helpers without errors. After the user confirmed saving the Ghidra project (m00388), direct local PyGhidra `list_xrefs` returned 16 DATA refs to `0x00ab78e0` and 10 to `0x00ab4250`, from callback slots `0x01769db8 + 4*action_id`, confirming the grouped row pointers. Reused routes are cross-referenced to Sweeps 22, 25, 26, 29, 32, 43, 66; action IDs/names are in [ACTION_TABLE.md](ACTION_TABLE.md). Viewer search in `re6_archive/src/combat.rs` and `re6_archive/examples/play.rs` found no binding for `FUN_00ab78e0` or `FUN_00ab4250`; existing get-up/mode-predicate helper code is not a callback binding. No viewer implementation or coverage changed; the scoped ratio remains 21/23. See [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.74, [ACTION_TABLE.md](ACTION_TABLE.md), [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [ghidra-scripts.md](ghidra-scripts.md) for summary and provenance.

## Sweep 69 — water-action continuation callbacks [C] [STATIC ANALYSIS ONLY]

The 705-row player callback table at `0x01769db8` maps rows 520/521 (`pl_act_water_action`, tflags `0x2/0x3`) to `0x00ab4da0`, and rows 523/524 (tflags `0x5/0x6`) to `0x00ab4e10`. Live DATA xrefs resolve to slots `0x0176a5d8/0x0176a5dc` and `0x0176a5e4/0x0176a5e8`, respectively. Targeted disassembly of each entry reaches its own `RET 4` (`0x00ab4e0a` and `0x00ab4e62`). The table rows are cross-referenced in [ACTION_TABLE.md](ACTION_TABLE.md).

- **Finding 1 [C] [STATIC ANALYSIS ONLY] — row 520/521 continuation is priority-ordered.** At `0x00ab4da0`, the first branch tests req[523] (`uPlIntel+0x68f`); if set, it dispatches action **523** via the selector/request-helper path (`FUN_00a45d60`/`FUN_00a47660`). Otherwise, positive `player+0x4f4c` returns without a request. If that float is non-positive and req[520] (`uPlIntel+0x68c`) is clear, it dispatches action **522** through the same helper path; a set req[520] falls through without dispatch. Thus req[523] has priority over the float/req[520] fallback.
- **Finding 2 [C] [STATIC ANALYSIS ONLY] — row 523/524 uses a reset-or-threshold gate.** At `0x00ab4e10`, set req[523] (`uPlIntel+0x68f`) clears the float at `player+0xf90` and returns. With req[523] clear, the callback compares `player+0xf90` against the literal at `0x015105b8` (`0x3f000000`, IEEE-754 **0.5**); values below 0.5 return, while values at/above 0.5 dispatch action **525** through `FUN_00a47700`. The field's meaning and units are unknown; describing it as a timer is only a hypothesis, not a finding.

**Novelty and limitations:** Sweep31's `FUN_00ab4eb0` (rows 522/525/530/531) and Sweep49's `FUN_00ab4e70` (rows 526/527) are adjacent destination handlers and comparison points; their previously documented behavior is not re-counted. The new evidence is the request/float transition logic in the two callbacks above, not a new water mechanic, clip identity, or timing claim. `FUN_00a45d60` returns the selector byte from `player+0x4e88` only when it is below 8; request helpers resolve the selected recipient and dispatch through vtable `+0xb8`. The user has since run/saved the metadata-only boundary script; both entries are now Ghidra Function entities and direct MCP decompilation succeeded. The combined full decompilation audit passed. Findings are supported by callback table/xrefs, bounded raw disassembly, and direct decompilation. No viewer binding was found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; implementation status remains [STATIC ANALYSIS ONLY], with no change to the scoped 21/23 viewer-cluster ratio. See [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.75, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [RESWEEPS.md](RESWEEPS.md), and [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 70 — water-action request-dispatch callbacks [C] [STATIC ANALYSIS ONLY]

Callback-table base `0x01769db8` maps `pl_act_water_action` rows **540/541** (tflags `0x14/0x15`) to `0x00ab5250`, and rows **542/543** (tflags `0x16/0x17`) to `0x00ab5350`. Live DATA xrefs confirm slots `0x0176a628/0x0176a62c` and `0x0176a630/0x0176a634`, respectively. Initial raw disassembly reaches `RET 4` at `0x00ab5341` and `0x00ab5441`; after the user ran/saved the boundary script, both callbacks decompiled directly as `void __thiscall FUN_00ab5250(int param_1,int param_2);` and `void __thiscall FUN_00ab5350(int param_1,int param_2);`. Request bytes use `uPlIntel+0x484+action_id`.

- **Finding 1 [C] [STATIC ANALYSIS ONLY] — rows 540/541 prioritize sibling requests before fallback transitions.** `0x00ab5250` first checks req[542] (`+0x6a2`) and req[543] (`+0x6a3`), dispatching actions **542** and **543** in that order through `FUN_00a47700`. If neither is set, `player+0xf58` (current action) selects the relevant own-request byte: current action 540 checks req[540] (`+0x6a0`), otherwise it checks req[541] (`+0x6a1`). A clear matching byte dispatches action **533**; if it is set, req[535] (`+0x69b`) instead dispatches action **535** when nonzero. Otherwise the callback returns without a dispatch.
- **Finding 2 [C] [STATIC ANALYSIS ONLY] — rows 542/543 mirror the request priority with the opposite sibling pair.** `0x00ab5350` first checks req[540] (`+0x6a0`) then req[541] (`+0x6a1`), dispatching actions **540** and **541** in that order. If neither is set, current action 542 selects req[542] (`+0x6a2`); otherwise the callback checks req[543] (`+0x6a3`). A clear matching byte dispatches action **533**; if set, req[535] (`+0x69b`) routes to action **535** when nonzero. No motion-completion or event-bit gate appears in either bounded body.

Both callbacks sanitize the selected-recipient byte from `player+0x4e88` via `FUN_00a45d60` (values ≥8 become 0), then pass the chosen action through `FUN_00a47700`; the helper resolves the recipient and invokes its vtable `+0xb8` action method. The destination actions 533 and 535 are `pl_act_water_action` rows. Sweep29's `FUN_00ab50c0`/`FUN_00ab51c0` and `FUN_00ab5450` already document separate 535/538/537/539 paths; Sweep31/49 rows522/525/526/527 are adjacent comparators/destinations, not these callback findings. The interaction's field meanings, clip identities, authored timing, and player-visible water behavior remain unknown.

**Evidence and limits:** the live callback table and DATA xrefs verified both row groups; raw disassembly and direct decompilation cover each callback. The user ran/saved the metadata-only boundary extension in `scripts/ghidra/create_callback_functions.py` (formerly under `re6_archive/scripts/Ghidra Scripts/`); the combined full audit passed. No water-action evaluator binding was found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; both findings remain static-only, with no change to the scoped 21/23 viewer-cluster ratio. See [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.76, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [RESWEEPS.md](RESWEEPS.md), and [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 71 — motion-ex/gadget completion and weapon-reload callback routing [C] [STATIC ANALYSIS ONLY]

Callback-table base `0x01769db8` maps rows **25** (`pl_act_motion_ex`, tflags `0x0c`), **28** (`pl_act_look_gadget_end`, `0`), **467/469** (`count`, `0`) to `FUN_00ab7710`; DATA slots are `0x01769e1c`, `0x01769e28`, `0x0176a504`, and `0x0176a50c`. Weapon-reload rows **106/149/199/238** (tflags `0x04/0x08/0x44/0x48`) map to `0x00ab8eb0`, slots `0x01769f60`, `0x0176a00c`, `0x0176a0d4`, and `0x0176a170`. Request bytes are indexed from `param_1+0x484`.

- **Finding 1 [C] [STATIC ANALYSIS ONLY] — helper-handled requests precede the completion exit.** `void FUN_00ab7710(int param_1);` calls `FUN_00ab5a30(param_1)` first and returns if it is nonzero. Only on helper fallthrough does `param_1+0x4e68` bit 28 gate completion routing: with bit 4 set, it normalizes selector `FUN_00a45d60(0,0,0)` and calls `FUN_00a49020` (action 456); with bit 4 clear, it calls `FUN_00a47840` (action 1). If bit 28 is clear, neither completion route runs. `FUN_00ab5a30` is the shared multi-request handler already documented in Sweep63; Sweep63's `FUN_00ab7780` is a comparator because its own gates and fallback order differ.
- **Finding 2 [C] [STATIC ANALYSIS ONLY] — weapon-reload rows prioritize req[34], req[40], directional requests, then completion.** After the user ran and saved the metadata boundary script, `0x00ab8eb0` decompiled as `void __thiscall FUN_00ab8eb0(int param_1,int param_2);`; this confirms the earlier raw disassembly, which ended in `RET 4` at `0x00ab8f64`. In order: clear req[34] (`+0x4a6`) samples `FUN_00a451b0(3)`, normalizes with `FUN_00a45d60`, and calls `FUN_00a48790`; otherwise set req[40] (`+0x4ac`) takes the same sample/normalization path to `FUN_00a74270`. When both request bytes are clear, it calls `FUN_00ab6360(param_2,1)` and returns if the helper handled a request. If the helper result is not `1` and state bit 28 is set, the callback takes a final sampled/normalized route through `FUN_00a48730`.

The helper signature is `undefined4 __thiscall FUN_00ab6360(int param_1,undefined4 param_2,char param_3);`. Here `param_3==1` adds `0x20000` to its selector. It checks req[420/421/422] (`+0x628/+0x629/+0x62a`) in order: req[420] additionally tests `FUN_00a451b0(3)&0x48`, which is set by `+0x4e68` bit13 or bit19 (their meanings remain unknown); when set it routes through `FUN_00a48ca0` (fixed action `0x83`/131), otherwise `FUN_00a48d80` with selector `0x20002` (action420). Req[421] and req[422] use selectors `0x20004`/`0x20008` (actions421/422). `FUN_00a48d80` also applies recipient/context guards before dispatch. Sweep65's `FUN_00abf370` and Sweep22's prone reload callback `FUN_00ab9180` are related but distinct comparators. These request bytes, masks, selectors, action destinations, and floats are recorded without assigning user-input, clip, or animation meanings.

**Evidence and limits:** live callback-table groups and DATA xrefs were verified; `FUN_00ab7710` and, after the user ran/saved the boundary script, `FUN_00ab8eb0` both decompile in the current Ghidra project. `FUN_00ab6360` was decompiled to confirm the request order and mode flag. No binding for either callback/action group was found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; the viewer has a generic reload role at `ActionId(37)` and a separate prone-reload path at `ActionId(434)`, but neither is linked here to native rows106/149/199/238. `play.rs:4423` mentions `FUN_00ab5a30` in a generic ready-request comment, not as a binding for rows25/28/467/469 or `FUN_00ab7710`. Both findings remain static-only, no Rust behavior or clip identity is claimed, and scoped viewer coverage stays 21/23. The combined metadata-only boundary script and full audit are indexed in [ghidra-scripts.md](ghidra-scripts.md); see also [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.77, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [RESWEEPS.md](RESWEEPS.md).

## Sweep 77 — camera entry selection is authored in the motion clips [C] [STATIC + DATA VERIFIED]

Two linked findings: the player never "chooses" a camera in code — **every clip carries its camera
entry number in LMT event collection 2**, and a single request API applies it with a priority rule.
This is why the camera tracks player animation so tightly.

**1. Camera request API `FUN_00611d40(uCameraQFPS* q, cameraNo, plMotBlendNo)`** (q = player camera
`[player+0x3324]+0x1570`). `entry = FUN_005aa510(q+0x1b0 list, cameraNo)` (`list+0x78` mpArray,
`+0x6c` count; null if out of range). Accepted iff list ≠ 0, entry ≠ 0 and
(`q+0x2d4 priority <= entry.mPriority` **or** `q+0x2d8 playState == 1`). On accept it writes
`mPlayDat`: cameraNo +0x2c0, priority +0x2d4 = mPriority, nullType +0x2c8 = mNullType, padType
+0x2cc = mPadType, padLmtAng +0x2d0 = mPadLmtAng·0.5·π/180 (half-angle, rad), plMotBlendNo +0x2e0 =
arg3, agentReady +0x2e4 = mIsAgentHuntReady, cameraState +0x2dc = mType (0..4, else 0).
Entry struct (runtime, matches XFS order): +0x1c mPriority, +0x20 mType, +0x24 mNullType,
+0x28 mPadType, +0x2c mPadLmtAng, +0x30 mIsLoop, +0x31 mIsNoEndInter, +0x32 mIsSyncPlMot,
+0x33 mIsAgentHuntReady. Callers: `0x5ffd3e` camera init (cameraNo param, 0); `0x89eeb8` (0,0
reset); `0x959eb4`; `FUN_00a54aa0` (per-frame pending override: if `player+0x4df8 >= 0` request
(`+0x4df8`, `+0x4df4`) then `+0x4df8 = -1`); `FUN_00aa3c00` (partner/AI follow camera, same layer
logic, +100 entry offset when the target flag `+0xa82*4` bit2 is set; extra `FUN_0094e220(3|4)`
override); **`FUN_00acb4d0` (player, every update)**.

**2. Camera number = LMT event collection 2, bits 0/1.** `FUN_00acb4d0` picks a motion layer
L = 0; 2 if `player+0x748 & 1`; 4 if `player+0x9c8 & 1`; (`+0x4e6e & 1` → 2 if `FUN_00a443a0(0x1000)`
else 0). Since layer = `model+0x3b0+L*0x140` with collection-c current bits at `+0x110+4c` and remap
pointer at `+0x100+4c` (ANIMATION_FORMAT.md §7.7), `+0x748`/`+0x9c8` are **layer 2 / layer 4
collection-2 bit 0**, and the request reads layer L's `+0x118` bits / `+0x108` remap:
bit 0 set → request `remap[0]`; else bit 1 set → request `remap[1]`; plMotBlendNo = L, stored at
`player+0x4df4`. Data check (`scripts/lmt_camera_events.py`, BhA/BhB/CoA/DmA/AcA): almost every clip runs bit 0
for its whole length; **BhA 200 (slide, action 411) → entry 32** — the same entry independently
fitted from the slide trace (2026-10-17, eye within ~3 cm), so the mapping is confirmed.
Other viewer-relevant clips: BhA 0–36 locomotion → 0; BhA 164/166/172–178/186/188 (prone
ready/move) → 27; BhA 208 (slide stand 418) → 12; BhA 198 (449) → 5; BhA 168/170 (prone roll) →
18; BhA 190/192/194/196 → 44/45(→6)/46/47(→6); BhB 44 (viewer's 415 stand-in) → 56; BhB 18
(dash start) → 12; BhB 32 → 17 then 6. Bit 1 is a **timed second camera**: e.g. AcA 44 `[42,4]`
bit0 f0–75 then bit1 f75–105 → camera switches 42→4 near the end of the clip; CoA 0 `[17,11]` at f50.
Both camera ids share the request priority gate (all inspected entries have mPriority 0).
Collection-2 bit 6 (`0x41` single frames, rumble) also appears in slide clip 200 at f28/38/48/58/68.

**Viewer [IMPLEMENTED 2026-10-17].** `re6_archive/src/lmt.rs` `CameraEvents` (parsed per block;
`AnimBlock.camera`, `.upper_camera` = merged odd sibling). `examples/play.rs` `requested_camera`
(layer 2 = `pl.upper` / stance overlay / pair odd sibling, else layer 0) → `CameraList`
(`PlayerCamera::load_list`, all 166 entries, `mIsLoop`, `mIsNoEndInter`) → `follow_camera`: on entry
change snapshot the last output and crossfade linearly over the new entry's `mInterFrame`; keyed
entries run their own timer. Replaces the per-action sprint(12)/aim(1)/prone(3)/slide(32) resources
and `SPRINT/AIM/PRONE/SLIDE_CAM_ENTRY` env vars (`CAM_ENTRY` now pins an entry). Data corrections
this brought: **aim = 65** (ready begin 87/89 → 64, same pose, inter 12; loop 91 → 65, inter 0),
not 1 (eye z −110 fov 37 vs native −95/y145 fov 33); prone 27 is pose-identical to the old 3;
sprint 12 confirmed, now linear over 40 frames instead of smoothstep. Remaining in the viewer: layer 4,
`playState==1` priority override, `mIsSyncPlMot` entries, mType dash/ready offset behavior, and partner +100 offset. Priority comparison, type3 body-yaw transform, and roll were added in the follow-up below.
Test `clip_camera_events_select_native_entries`.

**Follow-up [IMPLEMENTED/PARTIAL, 2026-10-17].** Viewer parses `mType` and `mPriority`; lower-priority entry changes are rejected unless forced by `CAM_ENTRY` (native `playState==1` override is not modeled; all inspected base-game entries have priority 0). `mType==3` rotates the authored pose by body yaw instead of free-camera yaw; `mRoll` is loaded/interpolated and applied to camera up (negative sign matches the view-matrix convention). This makes BhB 44 → entry 56 the 415 slide-turn camera: transforming by body yaw and crossfading in the output frame fits the measured trace at ≈3.3 cm RMS (`/tmp/sl/p415d.py`, `inter=25`, `timeScale=0.9`; measured entry metadata says `mInterFrame=20`, `mIsSyncPlMot=false`). Priority and 415 data are now reflected in the viewer. Remaining limits: layer 4 is not represented by viewer motion state; mType dash/ready offset blocks are not modeled. **`mIsSyncPlMot` modeled 2026-12-22:** `FUN_00624490` sets entry time `+8 = min(model layer L frame +0x3b0+L*0x140+0x50, entry end +0xc)`; `CameraEntry.sync_pl_mot`, `requested_camera` now returns `(entry, layer, cursor)`, and `camera_entry_time` follows that layer's cursor clamped to the last key. Shipped sync=true entries include 7–11, 14, 15, 17 (32/56 are false). Sweep 78 found no layer-4 request during reload; other action families remain unvalidated. The 446 trace's paired clip (BhA 198/199) selects entry 5; the remaining get-up discrepancy is pose/pitch timing, not entry identity. Sweep 78's reload run does not exercise layer 4 (bits remain zero), so its use by other action families is unverified. For a later trace, `bash scripts/run_trace.sh camera-layer4` now logs collection-2 bits/remaps at `FUN_00acb4d0` and the actual requested id/layer plus QFPS current state at `FUN_00611d40`.

**`FUN_00a4a6a0(player,param2)` static decode [STATIC ANALYSIS ONLY].** It gets camera `[player+0x3324]` and handles only `param2` 0/1 (else false). `FUN_00a43020/40/60` compare an ext-aware state (`+0x184c` or `+0x1874`, selected by `+0x18ad`) to 1/2/3. For `param2==0`, if either `FUN_005fd780`/`FUN_005fda80` is true and camera `+0x2fd4` bit0 is set, it checks `+0x2fd8` against a mask: first state-1 test → 1; if only the repeated state-1 test succeeds → 2; state 2 → 4; state 3 → 8; no match → 16. Remaining OR conditions return true for `(external-context && FUN_006120c0)`, `(!FUN_005fda80 && FUN_005fdb30(-1))`, or `FUN_005fd840`. For `param2==1`, `FUN_005fd780 && cam[+0x2fd4]&1 && !(cam[+0x2fdc]&1) && FUN_00a43000()==1` returns false; another branch returns true when `FUN_005fd780` and either `FUN_006120c0` or camera `+0x2fd4` bit0 hold while `+0x2fdc` bit0 is clear. The same `FUN_005fdb30(-1)` and final `FUN_005fd840` fallbacks follow. Helper flags/state semantics and viewer-equivalent action meaning remain unknown, so this is documented, not implemented.

### Get-up camera "−7.6 cm correction" = manager+0x380 exponential smoother lag (2026-10-17) [STATIC + TRACE; 0.8-vs-0.7 RESOLVED]
- **Component:** `FUN_0060d380` sets `manager+0x5d0 = QFPS_child+0x140` immediately before calling sub `+0x380` (vtable `0x0152cb90`, vt+0x54 = `FUN_00600c50`). `manager+0x5d0` is that sub's `+0x250`. [STATIC]
- **`FUN_00600c50` [STATIC]:** gate: compares output eye/target/up (`+0x50/+0x70/+0x60`) vs input (`+0x90/+0xa0/+0xb0`) and roll/fov (`+0xc4/+0xc8`, `+0x4c/+0xc0`) with `FUN_00e4e320`, tolerance `DAT_01747db0`=3.0 normally or `DAT_01747db4`=0.1 when `+0x1b2` (moving last frame); also forced by `+0x1b0`/`+0x1b1`. When active: `k = pow((double)+0x250, (double)param_2)` (`CALL 0x013f7d90` at `0x00600d80`, XMM0=`+0x250`, XMM1=`[EBP+8]` dt); `out = in + (out_prev - in) * k` for eye, target, roll, fov, up. `+0x1b3` set → eye/target are NOT blended with `+0x250`: they are moved into the local space of matrix `+0x200` (input) / previous `+0x1c0` (prev output), then `a = pow(0.98, param_2)` (double `0x3fef5c29_00000000` at `0x0152cbf0`, call `0x006028fe`), `+0x240 = (1−a)·0.7 + a·+0x240` (float 0.7 at `0x015105bc`), `f = pow(+0x240, param_2)` (call `0x0060293d`), `out_local = in_local + (prev_local − in_local)·f`, transformed back by `+0x200`. `+0x250` still drives roll/fov (`+0xc4/+0x4c`) and `+0x110`. `+0x240` is reset to 0.9 (`0x3f666666`) on the non-`+0x1b3` and gate-inactive paths. Init (`FUN_005fe380`): `+0x250 = 0.8`.
- **Persistence:** manager pre-shifts the smoother's previous output (`+0x3d0/+0x3f0`) by the target-follow delta before the call, so only camera motion relative to the followed actor lags. Downstream `+0x1360`(`FUN_0060c440`, distance-scaled curve offset via `FUN_00609f20`, only when its `+0x200` flag set)/`+0x1130`/`+0x5e0` contribute nothing measurable here.
- **QFPS base:** `FUN_0061a430` (called from QFPS update `FUN_00625320`, vt+0x54 of `0x0152d9e8`) writes child `+0x140 = 0.8` if child `+0x31a` else `0` (k=0 → no smoothing). [STATIC]
- **Trace fit [TRACE]:** per-sample `k = (stage−child)/(stage_prev−child)` is identical for eye and target and equals `0.7^(Δchild_timer)` to ±4e-6 (19/19 samples in `...-165931.jsonl`, 44/45 in `...-170107.jsonl`). Re-simulating `stage_n = child_n + (stage_{n-1} − child_n)·0.7^Δt` from t≥11 reproduces manager stage eye Y within 7e-5 cm (trial 1 earlier run) and 4e-5 cm (trial 2 complete run); the other complete trial has max 0.9 cm error from one outlier sample (k^(1/Δt)=0.299). Early t<11 samples are noisy (follow-delta/gate transients).
- **Meaning:** the late −7.6..−8.1 cm is NOT an offset; it is the steady-state lag `v·k/(1−k)` of a camera rising ~5.8 cm/sample with k≈0.575 (≈7.8 cm). It decays to zero after the rise stops. Target lags ~3 cm for the same reason. Absolute-pose variation across runs follows from varying frame dt.
- **Resolved [STATIC + TRACE] (`traces/re6-trace-getup-camera-smoother-20261017-173957.jsonl`, low fps ~30):** `FUN_00600c50` entry probe (986 calls, vtable `0x0152cb90`, two instances interleaved: one static at Y=200 with flags `0x00000100`, the camera one with `+0x1b0` dword `0x01000100`/`0x01010100` i.e. `+0x1b1`=1, `+0x1b3`=1) shows `+0x250 = 0.8` at runtime and `param_2 == Δchild_timer` exactly (median ratio 1.000 over 48 action-446 intervals; `param_2 / (wall_dt·60) = 0.998`). So there is no unit mismatch and no other writer: the 0.8 base is real but unused for eye/target because `+0x1b3` selects the matrix-local path whose rate `+0x240` converges to the hardcoded 0.7 (per-call fit of the camera instance: median base 0.700001; 169/209 non-trivial steps match `0.7^param_2` within 0.01 cm; misses coincide with reference-matrix motion / gate transients). Low frame rate only scales `param_2` (≈2.0–2.5 frames/call) and does not change the base.
- **Viewer guidance:** to reproduce, apply `out = in + (out_prev − in)·r^Δframes` (60 fps frames) to eye and target after QFPS, in the follow-reference local space, with `r` itself smoothed `r ← 0.7 + (r − 0.7)·0.98^Δframes` starting from 0.9 when the smoother path (re)activates (steady state 0.7). **[IMPLEMENTED — viewer `smooth_camera` in re6_archive/examples/play.rs, called in `follow_camera` after the QFPS crossfade]**. Reference frame resolved by trace `traces/re6-trace-getup-camera-smoother-frame-20261017-181259.jsonl`: smoother+0x200 translation == player +0x50..+0x58 and its rotation == player yaw quaternion +0x60..+0x6c (yaw identical to 0.1°, every action-446 sample); manager+0x80 follow target == player pointer; +0x1c0 == previous frame's +0x200 (100%). Replaying the decompiled +0x1b3 branch (eye and 100 cm aim point blended in player root frame by f=r^dt, distance blended separately, `r ← 0.7+(r−0.7)·0.98^dt`) reproduces the next output within 0.05 cm on 93% of action-446 steps (median 0.00015 cm, p95 0.115 cm) and 85% of all 918 camera-smoother steps; r recurrence exact (max err 6e-8). Flags dword +0x1b0 was 0x01000100/0x01010100 throughout (+0x1b1 force-update = 1, +0x1b3 = 1), so the viewer always updates (no tolerance gate). Roll/fov use plain 0.8^dt. **Residual [PARTIAL]:** outside action 446, bursts during camera/character turns and locomotion starts (e.g. t≈7.7–7.9 s, 18.4–19.9 s, 25–26.6 s, 30–31.4 s of that trace) show 0.5–20 cm misfits not explained by the decompiled branch (eye and target errors differ, so not a pure translation such as the manager's +0x3d0/+0x3f0 follow delta); cause unknown.

## Sweep 78 — live reload camera-layer selection [IMPLEMENTED/PARTIAL]

Trace: `traces/re6-trace-camera-layer4-20261017-143523.{jsonl,timeline.txt}`. User reported a controlled run from fresh spawn: no walking or damage; fired once, reloaded standing, then fired while aiming and reloaded while still aiming. At `FUN_00acb4d0`, the standing reload (action 37, ~82.13–83.46s) had selected layer 0, L0 coll-2 bits `1` with remap[0]=0, and L2/L4 bits 0. The aimed reload (~86.05–87.39s) selected layer 2; L2 bits `1` with remap[0]=65, L4 bits 0; aimed-ready/fire transitions use entries 64 then 65. During standing reload L4's remap pointer was non-null but its bits and first remap id were zero. Thus this common reload path has no layer-4 camera request; aimed reload inherits layer-2 entry 65. The trace does not prove layer 4 is unused by other action families.

**Probe correction:** the first profile read `+0x2c0/+0x2d4` through `player+0x3324`, yielding entry 0 and raw priority `0x3f800000`; this is the other camera-controller object, not the `FUN_00611d40` request object's `this`. `scripts/sweeps.py` now captures camera id/layer and current QFPS priority/playState at `FUN_00611d40` with ECX as `this`, alongside layer bits/remaps at `FUN_00acb4d0`. No rerun is needed to establish the reload result because the selected layer and remap id were directly logged.

## Sweep 76 — gadget request hold and weapon-tame-loop fire-pair selector [C] [STATIC ANALYSIS ONLY]

Live callback-table data at `0x01769db8` maps `pl_act_gadget` rows **24/466** (tflags `0x0/0x20`) to raw callback `0x00ab1150` (DATA slots `0x01769e18/0x0176a500`, `RET 4` at `0x00ab11a5`), and `pl_act_weapon_tame_loop` rows **273/308** (tflags `0x0/0x10`) to raw callback `0x00ab15b0` (slots `0x0176a1fc/0x0176a288`, `RET 4` at `0x00ab189e`; switch tables at `0x00ab18a4`/`0x00ab18c8`). Neither address has a Ghidra function boundary, so MCP `disassemble` skips `0x00ab15b0`; raw bytes were read with `read_bytes` and disassembled offline. `python3 scripts/re6_sweep.py --binary /BH6.exe 76` pins complete bodies, the switch tables and the float threshold, and decompiles the dispatch helpers.

- **Finding 1 — gadget is a pure request hold with an immediate, ungated exit.** `0x00ab1150` returns while req[24] (`uPlIntel+0x49c`) is nonzero. Once it clears, there is no bit28 completion gate: `player+0x4e68` bit4 set → `FUN_00a49020`, which resolves the recipient and issues vtable `+0xb8` command `0x1c8` = action **456** (`pl_act_motion_ex`); bit4 clear → `FUN_00a47700` with action **25** (`0x19`, `pl_act_motion_ex`). Both use the normalized `FUN_00a45d60` selector. No request arbiter or pose-maintenance call is made.
- **Finding 2 — weapon-tame-loop 273/308 chooses a timed weapon-fire pair by current action after a frame gate.** Order in `0x00ab15b0` (`ebx = player+0xf58` current action, `eax = player+0x4e68`):
  1. Byte `+0x4a6 == 0` (the Sweep 74 context byte): bits12|13 (`0x3000`) → `FUN_00a48790` with `FUN_00a451b0(player,3)`; else bit4 → `FUN_00a49050` (pose maintain, action **427**); else `FUN_00a47ae0` (stage value `0x226` → **496**, `0x227` → **504**/**35**, otherwise **35**). Each returns.
  2. Byte `+0x4a6 != 0` and none of bits 4/12/13: req[85] (`+0x4d9`) → `FUN_00a684e0` selector4; `FUN_00a4b220(0x16)`; req[127] (`+0x503`) → `FUN_00a684e0` selector8; req[411] (`+0x61f`) → `FUN_00a5ae90` flag `0x80`; req[421]/[422] (`+0x629/+0x62a`) → `FUN_00a48d80` flags 4/8. First hit returns. (Same helpers/flags as Sweeps 38/61/74 comparators.)
  3. Fire selection: requires layer-2 frame `player+0x67c >= 21.0` (`DAT_01518708`, `0x41a80000`) and **not** (`+0x4e78` bit11 **and** `+0x4e74` bit5). Then `hi = (DAT_017d0468+0xd8 <= player+0x4f8c)` and a switch on `player+0xf58 - 273` (0..35): 273 → **271/272** via `FUN_00a6de00` (also stores `FUN_00a6b490(...)` into recipient `+0x4e8c`); 278 → 274/275; 284 → 280/281; 289 → 287/288; 294 → 290/291; 300 → 296/297; 305 → 303/304; 308 → **306/307**; non-308 cases use `FUN_00a47700`. Only 273/308 are mapped to this callback in the table, so the other cases are shared-table entries not reached by these rows. `hi` picks the higher ID (same timer rule as the Sweep 74 / row 289/305 comparators).
  4. Every path reaching step 3 — dispatched or not (frame below 21.0, eligibility pair set, or no case) — finishes with pose maintenance `FUN_00a45da0`/`FUN_00a57ae0`. There is no bit28 completion test.

Unknown: producers of req[24] and the `+0x4a6` byte; semantics of bits 4/12/13 and of `+0x4f8c` vs `DAT_017d0468+0xd8`; exact clips and in-game timing. No viewer binding exists (V 0/2 for both groups). Both callbacks are listed in `scripts/ghidra/create_callback_functions.py` for metadata-only boundary creation. See [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.82, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [RESWEEPS.md](RESWEEPS.md), [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 75 — water request arbiter and cover-wall walk continuation [C] [STATIC ANALYSIS ONLY]

Live callback-table data at `0x01769db8` maps water rows **518/532/550** (tflags `0x0/0xc/0x1c`) to raw callback `0x00ab4d00` (DATA slots `0x0176a5d0/0x0176a608/0x0176a650`, `RET 4` at `0x00ab4d9d`), and `cover_wall_walk` rows **92/93/134/135** (tflags `5/6/9/0xa`) to raw callback `0x00abeaa0` (slots `0x01769f28/0x01769f2c/0x01769fd0/0x01769fd4`, `RET 4` at `0x00abeef2`). Neither had a Ghidra function boundary; both are now in `scripts/ghidra/create_callback_functions.py`. `python3 scripts/re6_sweep.py --binary /BH6.exe 75` PASS (`/tmp/s75_run.txt`): groups, complete bytes, raw disassembly, xrefs, and helper decompiles. `EDI`/`this` = uPlIntel (req[n] = `+0x484+n`), `ESI` = player, `EBX` = current action (`player+0xf58`).

- **Finding 1 — water rows are an ungated three-way request arbiter.** `0x00ab4d00` tests req[520] (`+0x68c`) → action **520** (`0x208`), else req[526] (`+0x692`) → **526** (`0x20e`), else req[527] (`+0x693`) → **527** (`0x20f`); each via `FUN_00a45d60(selector)` + `FUN_00a47660`. No request → return (stay). Unlike Sweep31 `FUN_00ab4eb0` (same triple but event31-gated, with bit28 completion → 518), there is **no event gate and no completion fallthrough**: these rows are pure hold states. New helper detail: `FUN_00a47660` writes the recipient's target yaw `+0x4ec0` (`piVar1[0x13b0]`) before vtable `+0xb8` dispatch — for `0x20e` `wrap(FUN_00fa64d0() + 3.1241395)`, for `0x20f` `wrap(… − 3.1241395)` (≈ ±179°). So 526/527 are left/right half-turn actions with a pre-set target heading. Sweep69 `0x00ab4da0` (rows 520/521) is the comparator.
- **Finding 2 — cover-wall walk is fully request-held; reversing goes through hand-change.** Order in `0x00abeaa0`:
  1. `FUN_00ab9f00(player)` handled → return (Sweep39 cover-exit gate).
  2. req[38] (`+0x4aa`) → `FUN_00a59c10`; req[40] (`+0x4ac`) → `FUN_00a74270`; req[37] (`+0x4a9`) → `FUN_00a59870` (reload); req[56] (`+0x4bc`) → `FUN_00a5a350`; each with `FUN_00a45d60(FUN_00a451b0(3))`.
  3. `FUN_00ab6360(player,1)` (dive req[420–422], Sweep71) handled → return.
  4. If `player+0x5074 != 0` and `FUN_00a45c10()==1` (bit19 ? `+0x4e68` bit12 : byte `+0x50a0`) → `FUN_00ab6450`: req[170] (`+0x52e`) with bit12 → `FUN_00a44ad0(0x500,0xf)` + `FUN_00a48730(a451b0(2)|8)`, else `a44ad0(0x50a,0xf)` + `a48730(…|4)`; return. Otherwise req[170] → `FUN_00a5a8b0(0x1808)`.
  5. `mask = FUN_00a451b0(3)`. **mask&4 (rows 92/93):** req[34] Aim (`+0x4a6`) clear → `FUN_00a48790`; req[88] → `FUN_00a5a710`; req[98] → `a5a8b0(5)`; req[99] → `a5a8b0(6)`; if `+0x4e68` bit19 clear && `+0x5074` && `a45c10()==0` → `FUN_00a488e0(a451b0(2)|8)` (walk re-request); req[92] (`+0x4e0`) && cur≠92 → `FUN_00a48840(0x20005)` = action **91** hand_type_change; req[93] && cur≠93 → `a48840(0x20006)` = 91; own-direction request → stay; no direction request → `FUN_00a48730(4)` = action **87** cover_wall_loop. **Else (rows 134/135):** same shape with req[130]→`a5a710`, req[171]→`a5a8b0(0x808)`, req[141]/[142]→`a5a8b0(9/0xa)`, req[134]/[135] opposite → action **133**, none → `a48730(8)` = action **129**.
  - **No bit28 completion check** anywhere: the walk loops as long as its direction request is held.
- **Helper decodes.** `FUN_00a48730(f)`: `f&4 ? (f&0x40 ? 0xb8 : 87) : (f&0x40 ? 0xde : 129)`. `FUN_00a48840` (with `0x20000`): `&4 ? (&0x40 ? 0xbc : 91) : (&0x40 ? 0xe2 : 133)`. `FUN_00a488e0`: `&4 ? (&1 ? 0x5c : 0x5d) : (&1 ? 0x86 : 0x87)`. **`FUN_00a5a8b0` (newly documented)**: resolves recipient; if its `+0x46c8` object is missing or `FUN_00cc71a0` state ∉ {1,0x2000,0x4000} → `FUN_00abc150(r,0)`, `FUN_00a45da0`, then: with `0x800` (no 4/0x40), `|wrap(r+0x4e9c·0.017453292 − FUN_00a45c40())| ≥ 2.0943952` (120°) → `0x1000 ? 170 : 171`, else `r+0x4e74` bit5 clear → action **33**, set → `FUN_00a47da0`. Without `0x800`: bit5 clear → `&1` 141 / `&2` 142, else `FUN_00a47da0`; `&4`: bit5 set → `a47da0`, else `&1` 98 / `&2` 99 (`0x40` variants `0xe6/0xe7`, `0xbf/0xc0`, `0x103/0x104`). Matched-state branch: `0x1000` → `FUN_00a48790`; no `0x800` → `FUN_00a48940` unless `r+0xf58 ∈ {0x60,0x61,0x8b,0x8c}`. `+0x4e74` bit5 is the same eligibility bit as Sweep74.

**Evidence and limits:** static only. Request producers (which stick directions set req[92]/[93]/[134]/[135]), the semantic meaning of `+0x5074`/`+0x50a0`, clips, and timing are not established. Comparators: `0x00abe360` cover_wall_loop (Sweep11–12), `0x00abef00` peeping (Sweep39), `0x00abe970` hand_type_change (Sweep55). Viewer: `re6_archive/src/combat.rs` already has cover helpers (`cover_ready_exit`, `cover_dive_request`, 87/129 returns) but no binding for rows 92/93/134/135 or the water rows. See [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.81, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 74 — weapon-tame-loop and cover-wall ready-begin continuation gates [C] [STATIC ANALYSIS ONLY]

Live callback-table data at base `0x01769db8` maps weapon-tame-loop rows **276/282/292/298** (tflags `0x04/0x08/0x44/0x48`) to raw callback `0x00ab1310`, with DATA slots `0x0176a208/0x0176a220/0x0176a248/0x0176a260`. Cover-wall weapon-ready-begin rows **277/283/293/299** (same tflags) map to `0x00ab14e0`, slots `0x0176a20c/0x0176a224/0x0176a24c/0x0176a264`. Neither callback had a Ghidra function boundary when inspected. `python3 scripts/re6_sweep.py 74` verifies exact row groups, complete bytes through each `RET 4`, raw disassembly, callback-slot xrefs, and the shared dispatch helpers.

- **Finding 1 — weapon-tame-loop has a two-bit eligibility gate before its completion fan-out.** In `0x00ab1310`, a nonzero evaluator-context byte at `+0x4a6` enters the native state path. It checks `player+0x4e78` bit 11 **and** `player+0x4e74` bit 5. When both are set, bit 28 of `player+0x4e68` gates the transition: if clear, the callback calls pose-maintenance helpers `FUN_00a45da0`/`FUN_00a57ae0`; if set, `player+0x4e68` bit 12 wins and requests action **278**, else bit 19 requests **300**, else **284**. These are cover-wall weapon-ready-end rows; `FUN_00a475f0` copies four player fields before dispatch. If either eligibility bit is absent, the bit-12/bit-19 priority branch runs without waiting for bit 28: bit 12 → weapon-fire action **274**, else bit 19 → **296**, else **280**, through the plain action dispatcher `FUN_00a47700`.
- **Finding 2 — cover-wall weapon-ready-begin uses the same priority bits but no eligibility pair.** In `0x00ab14e0`, the same nonzero `+0x4a6` route tests bit 28 directly. Before completion it updates pose and returns. At completion, bit 12 → weapon-fire action **275**; otherwise bit 19 → **297**; otherwise **281**. All three use `FUN_00a47700`. It does not test `+0x4e78` bit 11 or `+0x4e74` bit 5, unlike the weapon-tame-loop evaluator.
- In both callbacks, context byte `+0x4a6 == 0` bypasses these branches and calls `FUN_00a451b0(player,3)` → `FUN_00a48790`, a shared state/recipient resolver. The producers and semantic meanings of the state bits, exact clips, and their in-game timing are not established here.

The callback boundaries are listed in `scripts/ghidra/create_callback_functions.py` for later metadata creation. This is static control-flow evidence only; no in-game trace or viewer binding is claimed.

## Sweep 72 — dash-wall-stop and climb callback routing [C] [STATIC ANALYSIS ONLY]

The player callback table at `0x01769db8` maps `pl_act_dash_wall_stop` rows **12/15/18** (tflags `0x0/0x4/0x8`) to `0x00ab0ff0`, with DATA references at `0x01769de8/0x01769df4/0x01769e00`. `pl_act_climb_action` rows **560/563/564** (tflags `0x230/0x233/0x234`) map to `0x00ab5610`, with DATA references at `0x0176a678/0x0176a684/0x0176a688`. Raw bodies reach `RET 4` at `0x00ab110d` and `0x00ab5693`; after the user ran the metadata-only boundary script, direct decompilation now succeeds with signatures `void __thiscall FUN_00ab0ff0(int param_1,int param_2);` and `void FUN_00ab5610(int param_1);`.

- **Finding 1 [C] [STATIC ANALYSIS ONLY] — context requests precede spatial requests and completion.** `0x00ab0ff0` first compares zero against `player+0x4f4c` with `COMISS`: positive or unordered values bypass the local request bytes; for ordinary finite values, the other branch is `<=0`. There, req[16] (`+0x494`) and req[17] (`+0x495`) are tested in order; the first set request calls `FUN_00a596c0` and returns, with selector `(FUN_00a451b0(3)&0xc)|1` or `|2`. `FUN_00a451b0(3)&0xc` maps `player+0x4e68` bit12 to selector bit4 and bit13 to bit8. `FUN_00a596c0` resolves the recipient and emits vtable `+0xb8` command `0x10/0x11` for bit4, `0x13/0x14` for bit8, or `0x0d/0x0e` when neither context bit is set; the selector's low bit chooses each pair. Only the positive/unordered branch or the branch where both local requests are clear reaches req[85] (`+0x4d9`), which routes through the already documented spatial helper `FUN_00a684e0` with selector4. The callback then marks value `0x16` through `FUN_00a4b220`; req[127] (`+0x503`) can route through `FUN_00a684e0` with selector8. If those paths do not dispatch, completion bit28 routes via `FUN_00a47840` to action1; bit28 clear simply returns. `FUN_00a684e0`'s spatial selection among actions85/86 and127/128 is a Sweep61 comparator, not a new helper discovery.
- **Finding 2 [C] [STATIC ANALYSIS ONLY] — climb rows split a special table value from the ordinary float gate.** `0x00ab5610` reads the value at `DAT_017cf49c + 0x412a4 + *(int *)(DAT_017cf49c+0x20)*0x3ce4` and compares it with `0x2be`. If equal, only state bit28 (`player+0x4e68`) routes through `FUN_00a47730` to action557; otherwise it returns. If unequal, `COMISS` compares zero against `player+0x4f4c`: positive or unordered returns; for ordinary finite values, `<=0` routes through `FUN_00a47730` to action561 without a bit28 gate. The meaning of table value `0x2be` and the float are unresolved; related Sweep30/Sweep54 climb callbacks are comparators, not these rows.

**Evidence and limits:** normalized callback-address citation checking, live table rows/DATA xrefs, raw disassembly, and direct decompilation in the current `/BH6.exe` project support both findings. Initial MCP probes failed with missing-boundary errors; after the user ran the combined boundary script, both targets decompiled successfully. The combined full audit passed (705 callback slots, all 13 Sweep67–72 groups, 54 decompiler signatures, no errors); the Ghidra-hosted inventory remains a separate Script Manager run. No binding was found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; no runtime behavior, clip identity/timing, or viewer coverage change is claimed. Both findings remain static-only, and scoped coverage remains 21/23. See [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.78, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [RESWEEPS.md](RESWEEPS.md), and [ghidra-scripts.md](ghidra-scripts.md).

## Sweep 73 — dash-turn selector and back-step request routing [C] [PARTIAL]

The action table maps dash-turn rows **9/10** (tflags `1/2`, evaluator `0x00ab0fb0`, slots `0x01769ddc/0x01769de0`) and back-step rows **21/22/23** (evaluator `0x00ab76d0`, slots `0x01769e0c/0x01769e10/0x01769e14`). Request bytes are `uPlIntel + 0x484 + action_id`; e.g. req[9]/[10]/[21] are offsets `+0x48d/+0x48e/+0x499`.

- **Dash-turn evaluator `0x00ab0fb0`:** while req[9] or req[10] is set, it returns without an exit; after both clear, it dispatches action **1** through `FUN_00a47840`. It has no motion-completion bit28 gate and does not call `FUN_00ab5a30`. Entry is handled by the common arbiter: req[9] (`+0x48d`) and req[10] (`+0x48e`) each call `FUN_00a45d60(player)` and pass the returned selector to `FUN_00a479b0`.
- **Call-frame mismatch / unresolved 9–10 choice:** `byte __fastcall FUN_00a45d60(int param_1);` returns `player+0x4e88` when the byte is `<8`, otherwise 0: `return -(*(byte *)(param_1 + 0x4e88) < 8) & *(byte *)(param_1 + 0x4e88);`. `FUN_00a479b0(undefined4 param_1,undefined4 param_2,int param_3)` resolves `param_2` through `FUN_00590b00` and requests action **9** when `param_3==0`, else **10**. Raw caller disassembly at `0x00ab5e3f`–`0x00ab5e66` and `0x00ab5e76`–`0x00ab5e9d` shows the normalized helper return and player pushed above constants **1** (req[9]) / **2** (req[10]); with the decompiled stack prototype these constants are the tested third argument, so both paths appear to request action10. This conflicts with the req[9]/current≠9 and req[10]/current≠10 guards. Until the ABI/prototype discrepancy is resolved, do not claim `+0x4e88` chooses action9 vs10 or infer 1:1 req-byte mapping. Its writer/meaning and input-side rules are also unknown.
- **ABI resolved (2026-10-16 follow-up) [STATIC ANALYSIS ONLY]:** `FUN_00590b00` is callee-cleanup (`ret 0x4` at `0x00590b0b`), so `FUN_00a479b0`'s `cmp dword ptr [esp+0xc],0` at `0x00a479c6` reads the caller's third argument, the pushed constant 1 (req[9], `0x00ab5e58`) or 2 (req[10], `0x00ab5e8f`); both are nonzero, so **both arbiter paths request action 10**. There is no ABI mismatch: the decompiled prototype was right. The player arbiter never requests action 9 (its only two direct callers are those sites; other `vt+0xb8(9,…)` literals are in non-player FSMs `FUN_00c56xxx`/`FUN_00be0dc0`/`FUN_00b7e7d0`/`FUN_0092c670`). The constants 1/2 equal action rows 9/10's param column (`0x1`/`0x2`) but `FUN_00a479b0` does not forward them. Pinned: `re6_sweep.py 73` bytes steps. Still unknown: whether anything else enters action 9 for the player, and which side/clip action 10 plays.
- **Back-step evaluator `0x00ab76d0`:** always consults `FUN_00ab5a30`; if the arbiter handles a request, it returns. On arbiter fallthrough, req[0] dispatches action **1**. No bit28 exit gate. The player arbiter's req[21] (`+0x499`) branch routes to action **21** only; no route to 22/23 was found (the `+0x49a/+0x49b` references found are in non-player `FUN_00aa20b0`).
- **Viewer [PARTIAL]:** `re6_archive/examples/play.rs` binds the dash turn to action 10 → BhB44 (`DASH_TURN_REQUEST`=10; Agent-Hunt-only — the campaign player never requests 9/10), and action21 to BhA82; `common_request_arbiter` maps req[9] → action 10; `re6_archive/src/combat.rs` mirrors the modeled subset/order of the common arbiter. 22/23 remain cataloged but are not selected by the player binding. Root-motion measurements are in [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.79. The dash-turn clip side is no longer a placeholder: native has no mirror flag for this pair — 9 *is* the mirrored direction and 10 the unmirrored one (intel button bits `0x400`/`0x800`), so the port uses the ordinary `+0x2f21` layer flag (`Player::motion_flags`) and the dead always-false `dash_turn_mirror` field is gone. The 135° rear-entry cone remains an approximation, not a native-confirmed input rule.
- **Consumer side of 9/10 re-read (2026-11-12) [C]:** the two request sites are both inside `FUN_00ab5a30` (`0x00ab5e66` for `req[9]`, `0x00ab5e9d` for `req[10]`), gated only by "wants 9/10 and not already in it": `if (req[9] && action != 9) FUN_00a479b0(player, FUN_00a45d60(...)); if (req[10] && action != 10) …`, immediately before the `req[411]` slide branch. `FUN_00a479b0` disassembles to `cmp dword[esp+0xc], 0` *after* its own `push` — i.e. it tests **param_2, the actor index**, not a third argument: `index == 0 → request row 9, otherwise row 10`. Both call sites pass `FUN_00a45d60`'s value, so the mirrored/unmirrored pick is slot-derived, which is why the pair has no mirror flag; the decompiler's phantom `param_3` is the same slot. So a consumer for 9/10 exists for every player — only the **producer** is Agent-Hunt-only, which is what makes the move native-absent for campaign characters.
- **`FUN_00ab5a30` branch inventory, order verified 2026-11-12 [C]:** the chain is ordered, each test
  `req[id]`-gated and returning 1 on the first hit. Prefix (outside the `+0x503` gate): `req[38]`
  `FUN_00a59c10`, `req[61]` `FUN_00a48680`, `req[59]` `FUN_00a5a350`, side effect `FUN_00a4b220(0x16)`.
  Inside `+0x503 == 0` and `+0x4e68` bit 8 clear: `req[41]` `FUN_00a74270`, `req[27]`(≠27) `FUN_00a59560`,
  `req[3]`(≠3) `FUN_00a47700`, `req[26]`(∉26/27/21) `FUN_00a478c0`, `req[29]`/`[30]`/`[31]`/`[32]`
  (∉{self,27,21}) `FUN_00a47700`, `req[675]`(∉{675,27}), `req[678]`(∉{678,27}), `req[610]`(∉{610,269,27})
  → **`FUN_00a47700(0x269)` when `+0x4e68` bit 4, else `0x262`**. Then `req[676]`(∉{676,27}), `req[9]`(≠9)
  and `req[10]`(≠10) → `FUN_00a479b0`, `req[411]` → `FUN_00a5ae90` (bit 8/bit 10 of `+0x4e80` +
  `FUN_00455450` flag), `req[84]`(≠0x54) → `FUN_00a47700`, `req[85]` → `FUN_00a684e0`. Then
  `FUN_00a4b220(0x16)` again and a second `+0x503 == 0` block: `req[21]`(≠0x25, `FUN_00a4a980` gate) →
  `FUN_00a47a20`, `req[0x4b6]` → `FUN_00a6de60`, `req[0x4b8]`/`[0x4b9]` → `FUN_00a68460` (only when
  `FUN_00cc71a0() == 0x2000`), `req[0x4a5]`(`+0x4e68` bit 2 clear) → `FUN_00a59740`, `req[0x4bc]` →
  `FUN_00a5a350`, `req[8]`(≠8, ≠27) → `FUN_00a47980`, `req[4]` (long exclusion list incl. `req[0x48c]`/
  `req[0x499]` empty) → `FUN_00a478f0`, `req[0x4a9]` → `FUN_00a59870`, `req[6]` → `FUN_00a59500`,
  `req[0x601]` → `FUN_00a6e3e0`, `req[0x667]` → `FUN_00a49a90`, `req[0x4ae]` → `FUN_00a47ba0`, then an
  unconditional fallback `FUN_00a684e0`. **`requested()`/action ids are a caller contract:** every
  `FUN_00a45d60(a,0,0)` push is dead (it only reads `this`), so the branch's action id is whatever the
  requester function encodes — only trace-confirmed pairs may be mapped. `common_request_arbiter`
  models the locomotion/back-step slice (38,61,59 → 41,27,3,26,29,30,31,32,675,678,610 → 676,9,10,411,
  85,84 → 21,50,168/169,33,56,8,4,37,2 → 381,483,42); `req[50]`/`[168]`/`[169]` are returned as
  request markers (50 = quick shot, routed by `QuickShotTable`; 168/169 = the `0x2000` weapon-mode
  branch) gated by the caller's `quick_shot_ammo`/`grenade_mode` inputs. The cover/table moves
  (`req[85]`/`[84]`/`[59]`/`[56]`) have no viewer producer on the arbiter path. `req[84]` is a
  traversal trampoline, not a cover move: its evaluator `FUN_00ab2700` dispatches req[411] to
  `FUN_00a5ae90` (slide stage 0x80), req[420]/[421]/[422] to `FUN_00a48d80` stages 2/4/8, then
  walk_to_wait on bit 28. The viewer raises 411/415/453 directly from its slide paths, so 84 is
  behaviourally covered even though the request byte is absent. Native raises 85/127/86/128 from
  the `FUN_00a684e0` cover-edge probe (selector bit 4 chooses high vs low); the viewer's cover
  probe already raises its own 85/127/128 from `cover_wall_requested`, so those producers exist.
  The remaining block is 59/56: `pl_act_tablet_take_out` needs a real tablet item (item kind
  `0x10002`), which the viewer does not have — no uItem archive is extracted, the tablet clips'
  identities/events are unestablished (`ANIMATION_FORMAT.md` §7.43), and there is no tablet
  camera/UI. `FUN_00a485d0` sends the put-away to a context idle, but the take-out/loop motions
  still need a trace or LMT sweep before a faithful item can be built. `req[127]` (`+0x503`) is
  modeled: the native arbiter bypasses the whole chain and calls `FUN_00a684e0(8)`, so
  `common_request_arbiter` takes a `low_cover: Option<ActionId>` and returns
  it when req[127] is set (the viewer cover probe supplies 127/128; the current back-step caller
  passes `None`). Status stays **[PARTIAL]** only for the 59/56 tablet item.

- **In-game trace 2026-10-16 19:38/19:40 (`20-415` requestAction log; `traces/re6-trace-25-26_73_20-415-20261016-193846.jsonl`, `-194034.jsonl`) [C trace evidence] [no viewer change]:** marker = aim+shot (33 ready_begin → 34 ready_loop → 36 fire → 35 ready_end). **Stick back + L3 from standing (T1) and from a sprint (T3) request action 21 `pl_act_back`** via helper return `0x00a47a4a` (T3 sequence `4 walk → 8 dash → 11 dash_stop → 21 → 4`; T1 `35 → 4 → 21 → 4`, 21 lasting 0.02–0.35 s before the next request). T1 gave 21 in one run and only 4/1 in the other. **No action 9 or 10 (dash turn) was requested in either session** — sprint + flick-back routed through dash_stop 11 into 21, not 10. L3 first, then stick back (T2) gave only walk/idle. Control T4: `8 dash → 411` (`FUN_00a5ae90` from dash evaluator, return `0x00ab0e8e`, flags 0) → **415** (`FUN_00a5ae90` from slide evaluator `FUN_00abf930`, return `0x00abfa79` = call `0x00abfa74`+5, flags `0x20000`) → 427 → 446 → 0. With aim still held after the shot (19:38 T4) the slide entered **413** from fire 36 (`FUN_00ab78e0`, return `0x00ab7d81`, flags `0x80`) → 447. Requests only, not proof that 21 drives the camera spin; the visual pairing is the user's report.

- **req[21] producer found (static, objdump 2026-10-16) [STATIC ANALYSIS ONLY, trace pending: sweep `21-src`]:** the only store is `mov byte [edi+0x19],1` at **`0x00ac4c8a`** in `FUN_00ac1c00` (EDI = `uPlIntel+0x480`, so req[i] = `[edi+i+4]`; EBX = player). Condition: `[esp+0x24] & 0x4000` (logical dash/run button; logical `0x2` is folded into `0x4000` at `0x00ac20a5`, which matches A also giving 21 in the 19:59 run) **and** `FUN_00a4a6a0(0)==0` **and** stick sector `[esp+0x30]==2` (rear: `|stick angle [esp+0x90]| > cfg+0x60` = 135°, set at `0x00ac46cb`; sectors 1 = front `< cfg+0x5c`, 4/8 = sides; only when stick magnitude `[esp+0x50] >= cfg+0x154`) **and** the action gate `FUN_00a447b0(21)&0x10 || vt+0x1f0() >= FUN_00a44780(21)`. With the button but a non-rear sector the same block requests dash req[8] (`0x00ac4c43`). Right after, `|angle| >= cfg+0x60` also sets req[415] (`0x00ac4ce2`) whenever a sector is set — that is why 415 only appears from inside a slide. Whether `[esp+0x24]` is the press edge (Trg) or held (On) is unconfirmed.
- **Action 21 spin investigation, static pass (objdump `/tmp/bh6.dis`, 2026-10-16; plan `GHIDRA_PLAN_ACTION21_SPIN.md` steps 1–3) [STATIC ANALYSIS ONLY]:** First done from the objdump disassembly; then re-checked with the Ghidra project (local-mcp, `/BH6.exe`, MD5 `f97da648154c8cd8d29d57a12b8103a1` = local `BH6.exe`): `FUN_00db32d0` decompile matches; `re6_sweep.py --binary /BH6.exe --groups-only 21-src` PASS (probe PCs `0x00ac4c8a` `MOV byte ptr [EDI+0x19],1`, `0x00db33bc` `MOV ECX,[ESI+0x4e78]`, `0x00a45ef0` `PUSH EBX`).
  - *Input locals in `FUN_00ac1c00`* (snapshot at `0x00ac1f01` from the cPad command block): `[esp+0x24]` = `cmd+0x88c` **On (held)**, `[esp+0x20]` = `cmd+0x894` **Trg (edge)**; logical bit `0x2` ORs `0x4000` into both (`0x00ac2092`/`0x00ac20a5`). The req[21] test uses `[esp+0x38] = On & 0x4000` → **held** state, not the edge (corrects "unconfirmed" above). `[esp+0x90]` = `cmd+0xa24` StickDirL = raw pad angle `-atan2(x,y)·57.2958` (deadzone 0.3, `FUN_00d9bec0`), no camera/body yaw applied; `[esp+0x50]` = stick power (overwritten by `+0xa4c` abs power at `0x00ac1fa1`). Sector `[esp+0x30]` comes from the **raw (camera-relative) stick angle**, cfg `DAT_017d0468` (`+0x5c`=70, `+0x60`=135, `+0x154`=0.4): 1 front |a|<70, 2 rear |a|>135, 4/8 sides.
  - *Body-relative stick* `[esp+0x10]` = wrap(camYaw + StickDirL − playerYaw) (`0x00ac415b–0x00ac418c`). **req[415] (`0x00ac4ce2`) tests `|[esp+0x10]| >= cfg+0x60`** (stick ≥135° behind the *body*), not the raw angle.
  - *`FUN_00a4a6a0(0)` = camera-mode predicate [C, Ghidra decompile + DTI names]:* `player+0x3324` is the player camera object (sub-cameras built in ctor around `0x0060a7xx–0x0060a871`). Returns 1 if (a) the active controller `cam+0x1b0` has DTI **`uCameraQFPS`** (`FUN_005fd780`; DTI `0x17d2a00`, name `0x152e07c`) or is the embedded **`uCameraCallback`** `cam+0x44f0` in mode 2 (`FUN_005fda80`), and `cam+0x2fd4` bit0 and `cam+0x2fd8 & mode-bit` (mode from `FUN_00a43020/40/60`: `cam+0x184c`/`+0x1874`); or (b) same controllers and the embedded QFPS `cam+0x1570` flags `+0x1a5c` (`FUN_006120c0`); or (c) callback camera with any mode (`FUN_005fdb30(-1)`); or (d) active controller is the embedded **`uCameraAnimation`** `cam+0x30f0` (`FUN_005fd840`). So req[21] requires the camera **not** in QFPS/callback/animation mode. QFPS ↔ "aim" is plausible (19:59: aim held + stick down gave 420, not 21) but not proven; still do not call it an aim test.
  - *Facing transform [C, writer+reader]:* player quaternion `+0x60..+0x6c` (x,y,z,w), euler-order int at `+0x48`. `FUN_00fa64d0(this,&out)` = quat→euler (`out+4` = yaw rad); `FUN_00fa7f00(yaw)` = get euler, set Y, `FUN_00fa5880` euler→quat. Action updates call these with ECX = player.
  - *Camera yaw:* `player+0x4e9c` (degrees) written every frame at `0x00ac404d` = atan2 of the camera matrix of the `player+0x3324` object (vt+0x48); `FUN_00a57a40(arg)` returns it (or body yaw when `FUN_00a4a6a0(0)==1 && arg`). `player+0x4e98` = raw StickDirL latched at `0x00ac285a` when power ≥ 0.4.
  - *Action 21 class:* `cPlAction_pl_act_back` (string VA `0x16b4570`, DTI registered at `0x14b9970`), factory `0x00dae1c0` → vtable `0x16b3004`; start `+0x18` = `FUN_00dc0c20` (base `FUN_00dbf350` + player vt+0x1cc(0); **no yaw, no camera**); update `+0x1c` = `FUN_00db32d0`.
  - *`FUN_00db32d0` per frame:* frame 0 → `set_paired_body_motion` `FUN_00a458e0(player, 0x52, 20.0, 0.0, 1.0, 0)` = **motion 82 (L0) / 83 (L2)** → matches the viewer's BhA82. Then if `|player+0x4e98| < 170°` the yaw is steered by `sign(+0x4e98)·cfg+0x78(1)·30°/s·dt` via `FUN_00e4e370` + `FUN_00fa7f00`. Because entry needs |stick|>135°, steering only happens for 135–170° stick; a straight-back stick produces **no code yaw**. Camera: only the generic follow block shared by many action updates (`cam+0x188b=1`, `+0x188c = mDashCamReset option ? 1 : 3`, `+0x18a4=+0x18a8=0`, conditional `+0x189c`) — no 180° camera flip found.
  - *Interim verdict:* (e) unresolved, leaning (d): action 21 itself is a back step (motion 82) with at most a 30°/s steer and no code-driven 180° body or camera turn. Candidate sources of the perceived spin (unverified): the root motion of motion 82/83 itself, the follow action after 21 turning the body to the still-held rear stick, or camera follow. Runtime check: sweep `21-src` re-scoped (below).
  - *Sweep `21-src` re-scoped:* `trace_gdb.py` gained `"log": "every"`; probes = req[21] store (`0x00ac4c8a`, every hit, + body-relative stick, cam_yaw, euler order, quat), action-21 update sampler (`0x00db33bc`, ESI = player, after the steer; only hit while 21 runs), requestAction `FUN_00a45ef0` (every, + cam_yaw/quat). Prompt: quiet area, stand still, stick straight back + one L3 tap, ×3. `trace_timeline.py` prints `yaw=` (2·atan2(qy,qw), upright assumption) and `cam=`.
  - *Runtime result (`21-src` trace `traces/re6-trace-25-26_73_21-src_20-415-20261016-223732.*`, 2026-10-16, 3 trials, gunshot between each) [CONFIRMED runtime]:* user report: "the character does a walk spin, i dont think it's special animation, and yes, it spun the camera each time". All trials start in walk (action 4), stick held back (raw ~170–180°), L3 = Trg `0x4002` edge then On `0x00044002` held; req[21] is written every frame while held (~10–11 frames). **Trial 1:** request 21 fires after 11 writes (body-relative stick reached −125..−133); during the 7 action-21 frames body yaw stays 62.3° (no turn inside 21) while camera keeps swinging; 21→4 (walk) and body then turns ≈180° *in walk*. **Trials 2–3:** action 21 is **never requested**, yet body still turns ≈180° (−27.6→−115.9; 160.3→66.8) and camera swings ≈180° (~470°/s) and ends at body yaw. **Verdict: (c) both turn, but action 21 is not the cause** — the spin happens with or without 21. Body turn = walk locomotion `FUN_00a68e30` turn-around substates `player+0x5048` ∈ {10,12} (entered when `FUN_00655e40(target=player+0x4ea0, curYaw, 135°)` fails; motions 0xc/0xd; yaw clamp 240°/s, 150°/s in substates 0xb/0xd) — the same substates that block req[21] in `FUN_00a4a980`. Camera = swings back behind the player (looks like a camera reset/follow; the camera-side code is not located — `player+0x4e78` bit7 follow-enable is set at `0xa7cc6c/0xa7cca3/0xa7ccb6` + 10 other sites) [camera writer NOT FOUND]. Viewer implication: no special spin clip; BhA82 stays a plain back step.
  - *Camera writer [FOUND, runtime 2026-10-19 trace `dash-back-cam-20261019-122209`]:* the swing is the QFPS child recenter `FUN_0061a9c0` (store 0x61be7c; fields `mbRefresh` +0x31b, `mRefreshInit` +0x31c, target +0x328 = heading of +0x1e0): `yaw = (1−k)·target + k·yaw`, `k = 0.9^dt` (+0x32c, dt in 60 fps frames), shortest path, ends at |Δ|<0.01 rad. Active while dash A is held (stick not required — fires in idle too; not while aiming, trace -123312); target re-latched to body yaw each frame, last target completes after release. The setter of +0x31b/+0x31c is still unlocated (trigger inferred). Viewer: `cam_refresh_target` in `play.rs` `player_move`. See AGENT_HANDOFF.md Session 2026-10-19f.
- **req[9]/[10] producers found (static, objdump + Ghidra, 2026-10-16) [STATIC ANALYSIS ONLY]:** requests are set by the generic setter `FUN_00ab6ee0(this = uPlIntel+0x480, player, id)` (`ret 0x8`; store `mov byte [edi+ebx+0x4],1` at `0x00ab6f15` when `FUN_00a447b0(id)&0x10` or `FUN_00a44780(id) <= vt+0x1f0()`), or by direct `mov byte [edi+id+4],1` stores. Over all 185 `call 0xab6ee0` sites, ids 9/10 are pushed only at: `0x00a7ca1b`(9) `0x00a7ca83`(10) in `FUN_00a7bea0` = **uPlEm1000Intel**; `0x00a8cd4a`(9) in `FUN_00a8c660` = **uPlEm4700Intel** (DTI `0x17eb280`); `0x00a94ba0`(9) `0x00a94bf7`(10) in `FUN_00a944f0` = **uPlEm5000Intel / uPlEm5500Intel** (shared slot); `0x00a9a5cd`(9) `0x00a9a63c`(10) in `FUN_00a99ef0` = **uPlEm5600Intel**; `0x00a9d258`(9) `0x00a9d242`(10) in `FUN_00a9cbb0` = **uPlEm5700Intel**; `0x00aa13b9`(9) in `FUN_00aa0b90` = **uPlEm7600Intel** (class names from the vtable getDTI → DTI ctor name; only register-id call `0x00a9d17c` pushes 0/4/8). The campaign producer (`uPlIntel` vtable `0x15ccdb8` → `FUN_00ac8610` → `FUN_00ac1c00`) has no 9/10 call and no direct store to `[edi+0xd]`/`[edi+0xe]` (nor any `+0x48d`/`+0x48e` byte store anywhere in `0xa40000–0xae0000`). **So actions 9/10 (dash turn) are requested only for player-controlled enemies (Agent Hunt uPlEm*Intel), never for campaign characters.** Button masks feeding them differ per class (Em1000/5000: `&0x400`→9, `&0x800`→10; Em5600: `&0x400`→9, `&0x8000`→10; Em5700: `&0x8`→9, `&0x8000`→10; Em7600: `&0xa0`→9) — meaning of those intel bits not resolved. **Viewer implication (needs developer decision):** `re6_archive/examples/play.rs` `DASH_TURN_REQUEST = ActionId(10)` → BhB44 for the campaign player has no native producer; the campaign reverse-input turn that uses BhB44/45 is 415 (slide turn, `req[415]` at `0x00ac4ce2`).
**Still open:** ~~producer(s) for req[9]/[10]/[21]~~ (resolved above: 9/10 = uPlEm*Intel only; 21 = `0x00ac4c8a`); writer and semantics of `player+0x4e88`; any player entry to actions22/23; viewer equivalents for native camera/action gates; clean get-up→21 comparison (the sprint trace began from action411 sliding). See [ACTION_TABLE.md](ACTION_TABLE.md), [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.79, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), [AGENT_HANDOFF.md](AGENT_HANDOFF.md) “Sweep 73 follow-up”, and [ghidra-scripts.md](ghidra-scripts.md).

### Sweep 73 runtime / viewer follow-up — 2026-10-18 [TRACE; viewer PARTIAL]

- Trace `traces/re6-trace-slide-flip-anim-20261018-150749.*`: the clean backward/no-sprint get-up (427→447, motion 839) returned to action 4 without action21. A backward+sprint sequence later produced 446→1→21→4, but it began from action411 sliding, not prone; treat this as supporting the req[21] input path, not a clean get-up comparison. The accidental cover interruption was 411→453→129.
- Viewer `re6_archive/examples/play.rs`: raw left-stick axes are retained separately from camera-relative world wish. Action21 request uses held sprint plus raw stick power ≥0.4 and strict rear sector `abs(-atan2(x,y))>135°`; action21's held input tests the same raw rear-sector/power gate. This matches the known `FUN_00ac4c8a` stick/button conditions and avoids using player-relative `stick_local_angle_deg`.
- **Partial / unresolved:** the native request also requires `FUN_00a4a6a0(0)==0` (camera controller not in QFPS/callback/animation mode) and the action eligibility gate; the viewer currently does not model either. Do not treat aim release as an equivalent predicate. The action21 route is therefore [PARTIAL], not complete native parity. No plain no-sprint back request was added.
- Verification: `cargo test --example play sweep73_locomotion_actions_bind_and_exit_on_input_release` passed (1 passed). Repo-wide `cargo fmt -- --check` still reports existing formatting differences in `play.rs` and other files; no whole-workspace formatting was applied.

### Get-up direction and stick-power follow-up — trace 2026-10-18 [PARTIAL]

- Valid `traces/re6-trace-slide-flip-anim-20261018-150749.*` contains six action447 get-ups: t75.099, 82.648, 92.849, 102.860, 118.148, 131.711; A/sprint was held on the first, fifth and sixth, absent on the other three. Camera yaw changes during several trials, so a fixed-camera requirement is neither needed nor valid.
- `play_motion FUN_00a57490` reports four actual layers. Positive local sector: L0/L1/L2/L3 = 318/320/319/321 (`0x13e/0x140/0x13f/0x141`); negative side: 322/318/323/319 (`0x142/0x13e/0x143/0x13f`); rear: 326/322/327/323 (`0x146/0x142/0x147/0x143`). L1 and L3 weights match. Captured examples: local angle +7.4°, weight .088; +54.4°, .642; −58.1° trace stick angle, .275; near −180°, .005; later +44.2°, .453 and −54.6°, .385. Frame field `motion_634` is L2, not L0.
- The weight pattern is consistent with a 90° sector fraction. `FUN_00a5d7e0` independently computes wrapped-angle sectors/fraction for aim strafe, but its xrefs are locomotion/AI call sites, not a direct action447 call; using the same geometry in the viewer is an evidenced approximation, not proven native call parity. The viewer recalculates body-local direction from camera-transformed world wish each frame, phase-locks paired L1/L3, and crossfades primary changes. Three rows are trace-backed; positive-rear uses `(320,324)` by symmetry from BhB block68/69's authored +180° root yaw but lacks a runtime sample. See `play.rs` `get_up_direction_pair`.
- `FUN_00d9bec0` clamps stick axes, computes power, and zeroes angle/power when power ≤0.3. `cfg+0x154=0.4` is a separate minimum active-power gate, not the raw deadzone; run threshold remains `cfg+0x64=0.7`. The viewer applies the .4 activation threshold to both sticks before movement/camera transforms. Pad logger `dir=neutral` is a componentwise 0.5 classifier, not proof of centered hardware: some such vectors reach magnitude .67. If drift remains after this native-matched gate, collect a short stationary input sample for calibration; no new animation capture is needed for the observed sectors.

### Get-up root yaw, rear-dash 4e78 clear, run power — 2026-10-18i [PARTIAL]

- user reported ice-skating on right get-ups, no-sprint rear get-up running back, and sprint+rear get-up not walking back. Root causes: (1) 447 never set `turn_root_motion`, so authored row yaw (rear 326 ≈ -180°, side ±90°) was dropped while the clip-entry-frame translation still played → sideways slide. Native actor yaw 87.8 → -91.8 over L0 frames 4.6–33.8 at trace t102.86, with `stick_4e98` staying ≈ -180° throughout (rows follow the entry frame, not the turning actor). (2) `FUN_00ac1c00` tail (`0xac7f9b`): with dash held (`uVar15`), `FUN_00a4a900()`, bit 8 clear-check, `FUN_00a4a6a0(0)==0` and rear sector `iStack_350==2`, `+0x4e78 &= 0xfffffff9` → get-up selects 446 and req[21] walks back (trace t109.954: 4e78 = 0x4009). req[8] dash also excludes sector 2 (`0xac4c0e`), so dash+rear leaves 411 via 446 not 418. (3) Bit 2 uses rescaled run power `clamp((p - cfg+0x154)/(0.95 - cfg+0x154))` ≥ cfg+0x64 (`0xac4518`, also the prone roll gate `0xac5da5`), i.e. raw ≈ .785, not raw .7.
- **Viewer fix (`re6_archive/examples/play.rs`):** 447 start sets `turn_root_motion` + entry heading; full authored yaw applied (like rolls/415); translation rotated by entry heading; row updates use stick angle relative to the entry heading; dash/rear clears 4e78 bits 1/2 (same partial gate as req[21]: FUN_00a4a900 / bit 8 / FUN_00a4a6a0 unmodelled); `BodyInput.dash` excludes raw rear stick; new `run_power()` feeds 4e78 bit 2, locomotion gait bit, and `prone_locomotion_request`. Headless checks (re6cap): rear 429→447 turns yaw -104.6 → -284.5 (180°) then moves backward; right 428→447 turns -90° and moves along the new facing; sprint+rear 428→446→21 walk-back (A82) without turning. `cargo test --example play` 58/58, `git diff --check` clean. Native 446→1→21 idle step is collapsed (viewer goes 446→21 directly).

### Aim+dash evasive dives 420-422 — 2026-10-18j [PARTIAL]

- Trace `traces/re6-trace-side-dive-20261018-180831` (T1-T5 left/right standing, left/right from walk, back). Requests 34/33→421/422/420→427 prone ready→446 on aim release. A press → dive request within one frame (dash *edge*).
- **Request gate** `FUN_00ac1c00` `0xac6471`: (aim held `+0x88c&0x400` or action 0x54) && `+0x4e68` bits 12/13 clear && dash edge `+0x894&0x4000` && raw stick ≥ cfg+0x154 (.4). Fixed cones on stick angle (positive = left): |a|<45 → req[411] (→ 413 forward dive from ready/fire, see 2026-10-18k), |a|>135 → 420, 45..135 → 421, −135..−45 → 422, via `FUN_00ab6ee0` (req byte + cooldown cfg+0x1b8+id*0xc). Bits-12/13 and action-0x54 sector-timer branches unmodelled.
- **Consumers**: ready evaluators 33 `FUN_00abd1d0`, 34 `FUN_00abd540` read req 411 (`FUN_00a5ae90(0x80)`) and 420/421/422 → `FUN_00a48d80` flags 2/4/8 (switch: 1→419, 4→421, 8→422, 0x10/0x20/0x40→0x161-0x163, default 420, or 0x10e/0x10c for weapon 0x119/0x11a; flag 0x20000 → `+0x4ec0`=π). They never read req 21, so the dive wins over back-step.
- **Motions**: 420 L0 0xc0/L2 0xc1 (72 fr), 421 0xc2/0xc3, 422 0xc4/0xc5 (68 fr), blend 10, mirror 0, no L1/L3, yaw constant (actor already faces camera while aiming). Native displacement standing: 421 side +280/fwd 25, 422 side −273, 420 fwd −107 (collision-truncated; velocity → 0 at frame ~27).
- **Evaluator** `FUN_00abf710`: event31 (clip bit31: 192 [45,72), 194 [46,68), 196 [50,68)) && !req[34] && `FUN_00a4a9e0(1)` → `FUN_00a5ae10` get-up; bit28 end → `FUN_00ab6650` (aim → 427, else get-up). Bit29 + req[36] fire path (`FUN_00ab9fd0(0x10)`) unmodelled.
- **Viewer** (`re6_archive/examples/play.rs`, `src/combat.rs` `DIVE_ACTIONS`): `evade_dive_request`, `Player.sprint_pressed` edge, catalog 420-422, `body_action_step` dive branch, `dive_event31_window`. Headless: left 421 side 240 fwd 16, right 422 side −257, back 420 fwd −172, fwd 411; all → 427 → 446. Test `aim_dash_dives_follow_native_cones_and_evaluator`. Unverified in game feel; 419 never observed.

### Forward aim dive 413 — 2026-10-18k [PARTIAL]

- Trace `traces/re6-trace-side-dive-20261018-194830` (user: marker shot before each test, several forward dives, some with aim released right after the dash press, one zombie hit = action 578 at 95.38). Every forward aim+dash request was **413** `pl_act_sliding` (caller `0x00a5aff2` inside `FUN_00a5ae90`), never 411: from 33 ready_begin ×1, 36 fire ×7, 84 motion_ex ×1. The probe action filter did not include 413, so per-frame pose came from `re6-trace-slide-motion-20261017-103636` (36→413 @110.741).
- **Dispatch:** ready/fire/84 evaluators turn req[411] (`+0x61f`) into `FUN_00a5ae90(..., 0x80)` → `(char)flags < 0` → `0x19d` (413). Selector 8 → 412, 0 (dash evaluator) → 411, 0x20000 → 415. Before dispatch the facing is set to `+0x4e9c` (degrees) − `FUN_00a54170()` (attached-platform yaw, normally 0); while aiming `+0x4e9c` equals camera yaw, so no visible turn.
- **Motion:** L0 0xbe / L2 0xbf (BhA 190, 80 frames, end 79), blend **20**, a6=4. Native displacement ≈ 404 forward, yaw constant. Init leaves `+0x4e68` = `0x00200014` (low posture + weapon raised, aim mode 0); bit29 from frame ~54, bit28 at 79.
- **Clip events (BhA 190 coll-0):** bit31 only **[48, 54)**; bit30 [52, 79); bit17 [59, 79).
- **Evaluator `FUN_00abf930`** (same as 411): bit31 window && !req[34] && `FUN_00a4a9e0(1)` → get-up (446/447/448/449 via `FUN_00a5ae10`; req[8] → 418 sliding_to_stand); finished → `FUN_00ab6650` (aim → 427, else get-up). Trace timing, aim (LT) release frame vs result:

  | Released at | Next | at frame |
  |---|---|---|
  | 30.8 (before window) | 446 | 48.5 (window start) |
  | 48.0 / 49.9 (in window) | 446 | 51.6 / 53.0 |
  | after 79 (still aiming at end) ×6 | 427, then 446 on release | 79–80 |

  Release in (54, 79) is not in the trace; statically it waits for the clip end and gets up (no aim → `FUN_00ab6650` get-up).
- **Crosshair:** 413's init sets aim mode 0, so no reticle during the dive; the reticle comes back only with prone aim 427. A dive whose aim is released early never reaches 427, which is why the reticle never shows in that case. The viewer has no reticle.
- **Viewer** (`re6_archive/examples/play.rs`, `src/combat.rs` `FORWARD_DIVE`): `evade_dive_request` forward cone → 413; requests accepted from None/33/34/36; catalog 413 → BhA 0xbe blend 20; `body_action_step` shares the 411 branch with `FORWARD_DIVE_EXIT_WINDOW` (48, 54); 413 counts as low posture and as sliding for weapon-swap deferral; slide-turn request accepted in 413 like 411. Headless: aim held 413 (345 fwd, native 404) → 427 → 446; aim released at 2.6 s → 413 → 446 at frame 48. Sprint + aim still gives 411.
- Not modelled: 413 fire 416 (bit29 + req[36]), facing snap to `+0x4e9c`, 413 steering (411 steering `FUN_00dbd490` not applied to 413; unverified natively).

### Forward dive 413 frames, prone release, roll event31 — 2026-10-18l [PARTIAL]

- Trace `traces/re6-trace-side-dive-20261018-205104` (T1 steer, T2 ×2 half release, T3/T4 fire, T5 roll, T6/T7 crawl; two accidental quick shots 33→45). All 10 forward dives = 413 (9 from fire 36, 1 via 84).
- **413 frames:** L0 0xbe/L2 0xbf blend 20, clip end 79, held to 427 → fwd 383-401, side ≤ 8, yaw constant. **No steering:** stick left/right during the dive changes neither yaw nor path. Bit29 (fire gate) from l0 frame ≈54.
- **Get-up choice from dives:** release with the stick at run power → 447 (T1 61.559 413 → 447 at frame 49.8, `+0x4e78`=0x400f); neutral → 446. Viewer already uses `select_get_up_action`.
- **Prone release:** 428 crawl release → 447 within 50 ms (viewer matches); 431 roll (BhA 168, 103 fr) release at frame ~26 → 446 at frame 48.1. Rolls 430-432 evaluator `FUN_00ab2f70`: event31 && !req[34] (+0x4a6) && `FUN_00a4a9e0(1)` (and `FUN_00a532c0`/`FUN_00a44550` unknown) → `FUN_00a5ae10`; else bit28 → `FUN_00a49050`. BhA 168/170 bit31 runs [48,51) and [85,103); BhB 32 (430) / 34 (429, evaluator `0xab2ef0`) none.
- **Viewer:** `prone_roll_event31` in `body_action_step` roll branch; test extended. Headless 413→427→431, release → 446 at frame 48.8.
- **Not captured:** dive fire 416 — in T3/T4 aim was released before RT, and RT came before the bit29 window (frame ≈54 for 413, ≈56.6 for 421). Needs aim held and RT in the last third of the dive.

### Right-stick look integration (`FUN_00615c40`) — 2026-10-18m [STATIC ANALYSIS ONLY]

- Called from `FUN_00622890` (QFPS child update, `FUN_00625320`) as `__thiscall(child, player, dt, &elevation, &yaw, aim_mode_byte)`. Mode from `FUN_00611cb0`: 10 → no input; −1 → stick path; 0 adds scripted offsets child+0x2b0/+0x2b4 (flags child+0x2b8 bits 4/8; bits 1/2 = scripted +0x2a8/+0x2ac and suppress stick on that axis); 5 → clamp only.
- Stick read `FUN_00abc8d0(player, &x, &y, 0.3, 0.3, …)` (dead zones 0x3e99999a; invert-X/Y options `FUN_00554250/290/310/350`). Free look: `elev += table[DAT_0186e23c+0xd88+speed*4] * dt * y`, `yaw -= table[DAT_0186e23c+0xdb4+speed*4] * dt * x * child+0x348`, speed index = `FUN_005542d0` (camera-speed option). Aim mode (param byte set): rates child+0x340 (elev) / +0x344 (yaw). Elevation clamped to ±1, yaw wrapped by `FUN_00e4e370`.
- No acceleration/ramp seen in this function; the per-frame response is linear in dt. Rate table values and dt units are not yet read (trace `camera-jitter` logs dt, the in/out values and the child multipliers). Viewer: `camera_input` `stick_cam_rate` 2.5 rad/s is unsourced.

### Camera-jitter trace: look rates, shaping, smoother frame — 2026-10-18n [TRACE]

- Trace `traces/re6-trace-camera-jitter-20261018-231541` (camera-jitter profile; ~18 fps under GDB). The look probe's `look_dt` is in 60 fps frames.
- **Yaw:** Δq_yaw / look_dt = 0.0499 rad at full stick (free, `FUN_00622890` call site `0x00622f3e`); aim states 33/34 (call site `0x00622c85`) = 0.5× of that. The earlier "1.0 bin ≈ .52" oddity was these aim samples. Walking does not scale it.
- **Elevation:** 0.03955 per 60 fps frame per unit stick, fraction clamped to ±1 (it saturates during T6). Pad evdev y up (negative) → elevation +.
- **Shaping (`FUN_00abc8d0`, 0.3/0.3):** per axis, ≈ (|v| − 0.3)/0.7; axial samples fit within pad-timing noise; a perpendicular axis under 0.3 gives 0.
- **Smoother frame correction:** `FUN_00600c50` blends eye/aim relative to the follow target's root **position only**. Replay fit: 98.8% of steps within 0.05 cm translation-only vs p90 6.2 cm rotated (and 99.9% vs 86.1% on `re6-trace-getup-camera-smoother-frame-20261017-181259`). The earlier "85% overall, bursts during turns" residual was this rotation. The scripts were `/tmp/re6w/sm.py`/`sm2.py` (eye + 100 cm aim + distance model, `r_240^smooth_dt_arg`).
- **Viewer:** `look_stick_shape`, `stick_cam_rate` 3.0 (×0.5 aiming), `LOOK_ELEVATION_RATE`, `smooth_camera(…, Quat::IDENTITY, …)`. See BI-004.

### Keyboard/mouse look is a synthesized stick, not rad-per-pixel — 2026-10-31 [C]

- Native never feeds the mouse straight into camera radians. `FUN_0045ea40` synthesizes a right-stick
  axis from the raw mouse vector (`DAT_0186e974+0x3c/+0x40`): delta **×600**, clamped to the int16
  full-deflection **±32767**, so `powR = |v|`, `dirR = −atan2(·)·57.2958` in `FUN_00ac1c00` and every
  downstream stick stage applies unchanged — the `.3` shaping knee, `FUN_00d9bec0`'s power gate, the
  3 rad/s yaw cap (0.0499 rad/60 fps frame) and the aim ½ rate.
- Consequences the viewer was missing (it did `cam.yaw -= delta.x * 0.003`): a flick could out-turn
  the pad without limit, slow deltas turned at full proportionality instead of falling under the
  knee, and aim ½ never applied to the mouse. Full stick now equals 32767/600 ≈ **55 px of delta in
  one frame**.
- Viewer (`examples/play.rs`): `mouse_look_stick` + `MOUSE_AXIS_PER_PX` feed the existing stick path;
  `MOUSE_SENS=<gain>` (default 1.0 = native) scales the synthesized axis. The wider `.4` movement
  dead zone is applied to the pad only — on a synthesized mouse vector it would zero every delta
  under ~22 px/frame. Test: `mouse_look_is_synthesized_as_a_stick`. See BI-018 follow-up.
- **Exact synthesis site** (`FUN_0045ea40`, per pad slot `iVar21`): `+0x534/+0x538` = digital
  (keyboard/d-pad) axes, scaled by `32767.0` normally, `27851.951` when **both** axes are nonzero
  (×0.85 diagonal), `13434.47` (×0.41) when a modifier bit in the stick word is set — the aim/slow
  factor applies to the *input*, before any camera math; `+0x53c` = `mouseΔx × 600` and the next
  word = `mouseΔy × 600`, each clamped to ±0x7fff. So the mouse is literally the stick axis, and
  the camera path never sees a pixel delta. Device-switch debounce is `+0x358 = 2.0` seconds.
- **[TRACE 2026-12-23, resolved]** `scripts/run_auto_trace.sh camera_speed camera-speed` set
  main-menu OPTIONS → CAMERA SPEED to 0 and read the populated tables from the live `FUN_00615c40`
  entry (`sBioCamera` = `DAT_0186e23c`, 8-f32 arrays):
  - elevation `+0xd88`: `[0.015, 0.02, 0.025, 0.03, 0.035, 0.04, 0.045, 0.05]` rad/60fps-frame.
  - yaw `+0xdb4`: `[0.025, 0.03, 0.035, 0.04, 0.045, 0.05, 0.06, 0.07]` rad/60fps-frame.
  - Default index 5 gives elevation 0.04 / yaw 0.05 (matches the measured 0.03955 / 0.0499).
  - The selector is the OPTIONS slider, not an independent per-slot override: the live record at
    `sGameMan` (`DAT_017cf454`) had `+0x5a8 = 1`, `+0x5b0[0] = 0` (`+0x5b0[1..7] = 1`), camera speed
    at `+0x134` = the selected CAMERA SPEED value, and aim speed at `+0x140` = 5. `FUN_005542d0`
    therefore returns the selected speed index (fallback 5). The scene's `FUN_00615c40` record also
    showed aim rates `child+0x340 = 0.04`, `+0x344 = 0.05`, `+0x348 = 1.0`. The final default run
  (`camera_speed`, `RE6_CAM_SPEED` default 5) restored and verified `speed_slot0 = 5`,
  `aim_speed_slot0 = 5`, elevation table index 5 = 0.04, yaw index 5 = 0.05, and clean exit.

## Prone turn in 427: layer-0 turn clips — 2026-10-18p [PARTIAL]

- Trace `prone-turn-20261019-000912`. While aiming prone and turning with the right stick, the action stays 427. Layer 0 swaps 0xa4 → 0xbc (yaw decreasing) / 0xba (yaw increasing), blend 10, a6=1, via `FUN_00a45890` (caller `0x00a458d1`). The layer-2 0xa5 aim torso keeps running. Layer 0 returns to 0xa4 (blend 10) when `+0x4e78` bit 0x20000 clears.
- The turn-clip frame advances **0.6 frames per degree** of body yaw, at both slow and fast stick, so the playback is angle-driven. The clip's authored 45°/55-frame root yaw is not applied.
- The body follows the camera at about the camera rate. The cam−body lag is 5–9° at start/stop with a slow stick and 1–4° with a fast one, and the leftover is never re-centred. The start delay is 0.2–0.66 s after the stick goes on; the exact rule is undecoded. `FUN_00a45da0` only copies `+0x4ecc..+0x4edc`, a dead end.
- Viewer: a 6° band plus `AIM_TRACK_RATE` (`prone_turn_step`), with `update_prone_turn` driving the clip rate from the yaw step.

## Cover edge aim and slide-to-cover (traces cover-20261019-183825 / -220449) [VIEWER IMPLEMENTED]

- Clips (L0/L2): 96/97 peeping 126/127; 98/99 ready begin 118/119; 100/101 ready loop 120/121; 102/103 ready end 122/123; 104/105 fire 124/125; 129 slide-cover loop 130/131; 138 cover end 154/155; 411 slide 200/201; 453 slide-to-cover 206/207. Even = mirrored stance.
- Edge aim: walk into an outer wall end with the stick held → 99: yaw = camera yaw, actor steps 60 cm along the walk direction and 46 cm away from the wall; 101 trails camera yaw within ±11°; RT → 105 (one shot, ≈0.72 s); stick released → 103 returns to the cover spot/yaw → 97 peeping. Blocked end → 87.
- Slide to cover: 411 + aim held + full cover within ≈120 cm during frames 30–60 → 453 (rest 29.7 cm from the wall, yaw +180 from slide yaw) → 129 while LT → 138 (+10 cm) → 1. Otherwise 411 → 427 prone.
- A facing a wall while dashing → 12 `pl_act_dash_wall_stop`.

## Low cover and aim-over (trace cover-20261020-002522, T5/T6) [VIEWER IMPLEMENTED]
- Entry: LT held (33/34) + A near `0x8000` cover → 127 (clips 128/129, ≈0.32 s, back to wall, 30 cm out) → 129 crouched loop (130/131). Same native branch as high cover: `bl&4` → push 85 @0xa68ad3, else push 127 @0xa68ade.
- 129 is the **crouched cover loop for all cover heights** (also the target of 453 slide/dive-to-cover); 138 its end (LT up, 10 cm out); 131 (LT up + stick away) rolls out → 427 → 446.
- Aim over: stick toward wall → 171 (150/151, rate 1.3, yaw → camera, +19.5 cm) → 172 (90/91; body yaw trails camera with ≈9.5° band) → stick neutral → 173 (152/153) → 129. Body yaw ≈85–87° off the into-wall direction unlatches to 34 standing aim (`push 0x22` @0xda79f9; limits at `*(0x17d0468)+0x16c/+0x170`, unread). LT up in 172 → 35.
- 413 forward dive can also enter 453 (trace 0.83 s in). Viewer: `crouch_cover_body_step`, consts `LOW_*` in `re6_archive/examples/play.rs`. Open items: AGENT_HANDOFF.md Session 2026-10-20k step 5.

## Sweep 81 — Keyboard/mouse vs pad input-source switching [STATIC + RUNTIME TRACE; viewer arbitration tested]

- `FUN_00455770(int param_1,uint param_2)` returns true only when `param_2 < 2` and the input-manager selector at `param_1+0x364+4*param_2` is `0x10000` (K/M). `FUN_00457d00` reads raw mouse deltas at `DAT_0186e974+0x3c/+0x40` when source/window/focus gates permit; `FUN_00ac1c00` converts the resulting vector to `dirR = -dx*57.295776` and `powR = sqrt(dx²+dy²)`, then applies reverse/aim settings before storing player look fields. `FUN_0045ea40` reads both port selectors each update and maps configured keyboard keys to movement axes and mouse deltas ×600 (clamped ±32767) to synthesized right axes for selected K/M ports.
- Selector logic: `FUN_00455cd0` writes port0 (`+0x364`) from an available pad bit or `0x10000` for K/M; its only direct caller is `FUN_009f1c40` at `0x009f1c60`, a three-stage state routine that invokes the setter in its final stage. `FUN_004555b0`/`FUN_00455530` clear a selected selector on reset; they have 11 and 3 callers, respectively. `FUN_00457d90` is a separate activity-driven port1 (`+0x368`) switch candidate: pad activity may select a pad bit; otherwise a configured type-8 binding with pressed K/M input selects `0x10000`, setting `+0x354=1` and `DAT_0186e974+0x39=1`. Its only direct callers found are `FUN_00a0ee90` and `FUN_00a0ada0`. Static caller context does not establish ordinary gameplay use. Xref counts: `FUN_00455770` 67, `FUN_00457d00` 6 (player snapshot call at `0x00ac25d9`), `FUN_0045ea40` one data/vtable reference.
- Trace profile `input-source` in `scripts/sweeps.py` samples selectors, raw mouse/keyboard fields, both ports' synthesized axes, player look/movement/camera output each frame at `0x00ac28f2`, and hooks `FUN_00457d90`, `FUN_00455cd0`, `FUN_004555b0`, and `FUN_00455530` with caller/selector state. Verification: `python3 -m py_compile scripts/sweeps.py` PASS; `python3 scripts/re6_sweep.py --groups-only input-source` PASS for all five probes (`0x00ac28f2=8bc8`, `0x00457d90=5153568b35e8e88601`, setter/resetter entry bytes); `bash scripts/run_trace.sh --list` shows 5 probes.
- **Runtime captures:** First trace `traces/re6-trace-input-source-20261022-150630.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` used the original two-probe profile; it has 4,094 samples from 175.725–295.139 s and showed K/M→pad at the end, but no switch-back. Second trace `traces/re6-trace-input-source-20261022-152624.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` used all five probes; GDB exited cleanly with 649 frames from 58.956–77.160 s. Port0 changed pad bit `1`→K/M `0x10000` at 64.589 s on the same sample as raw mouse delta `(2,36)` and synthetic axes `(1200,21600)`, then returned to pad bit `1` at 69.881 s after right-stick axis activity began at ~69.715 s. Port1 stayed 0. Both keyboard state masks stayed zero and port0 K/M left axes were zero throughout the 649 frames; this run verifies mouse→K/M selection and stick→pad return, but not keyboard activation or W movement. During the mouse episode, `move_dir_4e98` stayed 0 while look/camera fields changed, isolating camera look from locomotion. The user says the two actions were separated by 2–3 s; last nonzero mouse was 64.908 s and first pad right-axis sample was 69.715 s (relative to GDB trace), a 4.807 s interval; no explicit trial markers were logged. Auto Input Switch option state was not recorded.
- **Unclassified intermediate capture:** `traces/re6-trace-input-source-20261022-163104.*` has 371 frames, mouse activity, and pad→K/M at 72.989 s; no W-axis evidence or explicit trial labels, so it is not the W-only run.
- **Third captured trace (W-only):** `traces/re6-trace-input-source-20261022-163244.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` completed with 352 frame samples from 68.872–78.718 s. Port0 began at pad bit `1`, changed to K/M `0x10000` at 73.784 s on the first sample with K/M left-Y `0x7fff` (W), and returned to action 4 at 73.815 s; the movement action returned to 1 at 78.369 s after W released. K/M left-Y remained full-scale for 135 frames (~3.76 s), matching the user's reported ~4 s hold. The keyboard masks `+0x48/+0x50` remained zero, so they are not the W/mapped-axis value. Selector returned to pad on the final sample at 78.718 s near trace exit; do not attribute that transition to an input without further evidence. `FUN_00455530` hit once at 8.092 s (caller `0x00472158`), `FUN_00455cd0` once at 13.244 s (caller `0x009f1c65`); `FUN_004555b0` and `FUN_00457d90` had zero hits. No instrumented candidate explains the live selector change.
- **Interpretation/next step:** native runtime evidence now confirms both mouse and W cause port0 to switch pad→K/M, and a right-stick tap switches back to pad. The actual port0 writer remains unidentified; static `FUN_00455cd0` assignment and the state-routine callers do not explain the live event. Viewer `camera_input` now has last-active source arbitration for camera/locomotion; review caught and fixed a possible lost simultaneous gamepad interaction by keeping actions dual-bound. Final `cargo test --release --features viewer --example play` passed 80/80 and `git diff --check` passed. Sprint/no-aim recenter remains a separate possible cause. Next: user-test viewer mouse look while standing, walking, and sprinting with the controller connected. No further native tracing is needed unless that test contradicts the observed source behavior.

## Sweep 82 — s1200 ladder drop [SUPERSEDED BY SWEEP83] (2026-10-22)

- User trace `traces/re6-trace-ladder-20261022-172638.{jsonl,gdb.txt,pad.jsonl,timeline.txt}` recorded repeated gunshot/up/down ladder cycles; zombies approached the ladder, were knocked away, and hit the player on the last two descents. It contains 1,608 frame, 690 `play_motion`, and 79 `requestAction` records.
- `s1200_k10.lot` has one handled `cSetInfoSmVLadder uSm9000`: top `(603.4682,619.1328,1.791701)`, yaw `−π/2`, height 600 cm. Captured top/bottom player endpoints are approximately `(650,600,0)` and `(559,20,−2)`, roughly ±50 cm along the ladder's yaw-normal.
- Four `requestAction 66` (`pl_act_down`) events descend about 580 cm. They use fixed-slot CoA clips 8/9 (`0x408/0x409`) for the fall, then clips 10/11 (`0x40A/0x40B`) for landing; the transition is near clip8 frame69 and release near clip10 frame42. `probe_rooty` confirms clip8's ≈619 cm down-root and clip10's near-zero vertical root. Action64 is a separate ≈100 cm `pl_act_1m_down`; the prior capture does not establish ascent behavior: reset request `0x80000000` from caller `0x00a68c50` at 104.493 s precedes action1 at 105.550 s and the top position at 105.641 s, but both `play_motion` and per-frame probes were filtered by `DROP_DOWN_ACTIONS`, excluding the sentinel. The absence of ascent frames/motions is inconclusive; `FUN_00a68b60` is generic, so climb-up semantics remain unknown.
- Viewer implementation in `re6_archive/examples/play.rs` is limited to handled ladders, currently tested against s1200: bottom interaction still snaps instantly to the measured top exit; the user rejected this as not a climb, so it is an unsupported approximation rather than a proper ascent; top interaction requests action66, plays CoA8→10, and follows root Y to the floor. It only keeps top support when collision geometry provides a floor within 20 cm of the measured exit, and the arrival lock also blocks sprint-traversal selection before consuming held movement; `re6_archive/src/combat.rs::is_player_evaluator_body_action` includes 66 so the evaluator does not drop the body action. This is a deliberate trace-limited approximation, not proof of native ladder parity. Enemy ladder climbing, knockback, and attacks are not modeled. `s1200_ladder_drop_matches_trace` checks the fixture, top support, CoA clips 8–11, action66 phases, and evaluator ownership; `ladder_interaction_routes_snap_and_root_drop` checks interaction gating, endpoint state updates, arrival-lock state, queued action66, root-floor clamp, collision bypass, and traversal cleanup. Reviewer `del_mvk837za_5icy` found a P2: SnapUp was not gated on validated top support. Runtime now requires real collision ground within 20 cm and snaps to that Y; without support the interaction is rejected. Latest targeted ladder tests passed 2/2; library tests passed 100, 0 failed, 1 ignored. Full viewer example suite `cargo test --release --features viewer --example play` passed **82/82**; focused reviewer `del_mvk8dapm_t0cs` found no findings. `git diff --check` is clean. User reported (m03767) the down-drop works but bottom→top snaps then falls back; the correction is not user-verified. Current tests validate the snap/drop approximation, not native climb-up. The ladder profile's motion/frame probes are now unfiltered; run `bash scripts/run_trace.sh ladder` for one clean ascent-only s1200 trial after `python3 scripts/re6_sweep.py --groups-only ladder` (bottom, tap prompt once, no other input, wait at top). Implement ascent only after identifying captured action/motion/root behavior.

## Sweep 83 — s1200 animated ascent source mapping [NATIVE BANK IDENTIFIED; VIEWER ASCENT IMPLEMENTED IN SWEEP 87] (2026-10-22)

- Unfiltered trace `traces/re6-trace-ladder-20261022-200741.jsonl` proves animated ascent under sentinel action `0x80000000`, 127.388–131.939 s, y≈20.11→619.13. Slot15 plays paired F00/F01, repeated F02/F03 and F04/F05 steps, then F06/F07. The earlier filtered Sweep82 missed these frames/motions.
- Follow-up trace `traces/re6-trace-ladder-20261022-205041.jsonl` identifies the native `cSmVLadderAct_Climb` path: `FUN_00ca42c0` copies the ladder object's slot1 bank into player slot15 (observed pointer `0x0bb47f30`), and `FUN_00ca3580` computes 50 cm step progression. Resource: `nativePC/arc/DX9/uSm9000.arc`, `soft\chara\pl\pl0000\motsoft\pl0000sm9000` / `pl0000sm9000.lmt` (v67). The 200741 and 205041 captures end with different pairs (F06/F07 versus F08/F09); derive the terminal branch from native state before selecting a viewer clip.
- The `esp+0x20` return candidate is inside generic `FUN_00ca2140`, not the high-level ladder state; do not treat it as the state caller. `FUN_008cebd0` is not the climb (it plays F32–F38). Action24 after Back is `pl_act_gadget`, not confirmed crouch, so the exit/crouch control remains unresolved. The 205041 capture had no gunshot marker.
- **Viewer status/next:** `re6_archive/examples/play.rs` still SnapUps bottom→top; top→bottom uses action66 / CoA8→10. Implement bank-backed vertical ascent, resolve the terminal-pair branch, and test clip order, height/root movement, interruption, landing, and missing-resource behavior. Support-gate validation passed 2/2 targeted ladder tests, 100 library tests (1 ignored), and 82/82 viewer example tests; those validate the snap/drop approximation, not ascent. User must retest both directions in-game. See `BUG_INVESTIGATIONS.md` BI-019 and `RESWEEPS.md` for the follow-up record.
- Sweep83's script checks remain: `python3 -m py_compile scripts/sweeps.py` and `python3 scripts/re6_sweep.py --groups-only ladder` pass from `Resident Evil 6`; these establish probe-profile validity, not native behavior.

## Sweep 87 — native ladder climb-up state machine → viewer `TRAVERSE_LADDER_CLIMB` [IMPLEMENTED; user in-game retest pending] (2026-10-23)

- **Ghidra (renamed in `/BH6.exe`):** `FUN_00ca3580` → `cSmVLadderAct_Climb_update`, `FUN_00ca1e80` → `cSmVLadder_stepCount`. Preflight `python3 scripts/re6_sweep.py --groups-only ladder` PASS; the ladder group in `scripts/sweeps.py` now byte-checks `0x00CA3580`, `0x00CA1E80`, `0x00CA42C0`.
- **State machine (`cSmVLadderAct_Climb_update`, state byte `+0x14`):** 0 = align (`FUN_00ad33f0`) + play `0xF00` (`0xF0A` when `+0x10==2`) via `FUN_00ca2140`; 1 = on clip end, `n=+0x30`: if `n < count` play `0xF02 + 2*(n&1)` and snap `y = ladder_top − (count−n−1)·50 − 200` (xz from a per-parity table), `n++`; else terminal `0xF06 + 2*(n&1)` (alt `0xF0E + 2*(n&1)` when `+0x2d ∈ {0,3,5..}` and `ladder+0x3055 == 0`; never seen in traces); 2 → 10 on end → mode `+0x2c==0` calls `FUN_00a68b60(1,-1,0)` = the traced REQ 0 from `0x00a68c50`.
- **Step count:** `cSmVLadder_stepCount` = `ROUND((mHeight@ladder+0x3050 − 200)·0.02 + 0.5)` → s1200 h600 = 8, s1202 h550 = 7. **Terminal-pair mystery solved:** it is just the parity of n — 200741 (8 steps, last F04) → F06; 205041 (7 steps, last F02) → F08. Note 205041 is the **s1202** ladder at (569,550,−6612.9), not s1200.
- **Clip roots (`pl0000sm9000.lmt`, probe `re6_archive/examples/probe_ladder_root.rs`):** lower blocks carry absolute root y: F00 0→50, F02 50→100, F04 100→150, F06 150→300 (+102 forward over the top), F08 100→250 (+104 forward). So per-frame root deltas alone reproduce native heights; no per-step snap needed. Native clip end frames: F00 32, F02 20, F04 19, F06 80, F08 75.
- **Pose geometry (traces):** climber xz = `prop.xz + 43·(sin yaw, cos yaw)`, player yaw = `ladder.yaw + π`, y from `prop.y − mHeight` to `prop.y` (prop y is the top for s1200/s1202).
- **Viewer (`re6_archive/examples/play.rs`):** `TRAVERSE_LADDER_CLIMB = ActionId(0x8000)` (viewer stand-in for native sentinel 0x80000000; added to `combat.rs::is_player_evaluator_body_action` and `is_root_traversal_action`). Bottom interaction → `LadderInteraction::Climb` (replaces rejected SnapUp): yaw snap, `traversal_align` xz onto the rung line over 10 frames, `traversal_y = (bottom, prop top)`. Slot-15 motions load `extracted_assets/uSm9000/soft/chara/pl/pl0000/motsoft/pl0000sm9000.lmt` into `Player.ladder_bank` (`start_action_bank_motion` slot 15, paired lower root like CoA slot 4, blend 10). `traversal_body_step` sequences F00 → F02/F04 alternation → F06 (after F00/F04) / F08 (after F02) → `Release(Idle)`; "no step left" = the evaluator's `landed` flag, which for upward traversals is `y >= top − 175`. Climb end is native prop top (619.1 on s1200); the viewer floor there is 600 so the actor settles 19 cm after release.
- **Headless proof:** `CAP_FRAME=840 TRACE=1 SPAWN=559,20,-2 AUTOINTERACT_AT=2 scripts/re6cap.sh /tmp/ladder_climb.png s1200` (new env hooks `SPAWN=x,y,z` and `AUTOINTERACT_AT=<s>[,<s>]`): y 19→69→119→…→469 (8 steps, F02/F04 alternating) → F06 → 619 at x 653 (= top exit), released Idle, grounded at 600. Test `ladder_climb_sequence_matches_traces` covers both ladders' clip order/count/height; `ladder_interaction_routes_climb_and_root_drop` covers the climb interaction. `cargo test --release --features viewer --example play` 83/83.
- **Visual check:** `CAP_FRAME=260 ... AUTOINTERACT_AT=2` shows Leon facing the rungs, hands on rungs, mid F04 (total climb 272 frames ≈ 4.5 s at 60 Hz, matching 200741's 4.55 s). Cosmetic gaps: the equipped pistol stays in hand (native weapon hide/holster during `0x80000000` not traced) and the HUD shows `[falling]` because `grounded` is false mid-climb.
- **Still open:** s1202/s1201 ladders not wired (`StageLadders` built only for s1200; s1202 uses `uSm9040` bank `motsoft2/pl0000sm9040.lmt` with identical F00–F0B frame counts); alt terminal F0E/F10 and start F0A unused; enemy ladder behaviour and `hasigo_off.fsm` unmodeled. User must retest in-game. (User m00252: native has no mid-ladder stop/descend, so climb is uninterruptible by design; the "exit crouch"/action24 after Back was only the user crouching to open the quit menu during tracing — not ladder behaviour, nothing to implement.)

## Sweep 88 — ladder top-out hand misalignment: native rung-line re-seat + unblended root [IMPLEMENTED; user in-game retest pending] (2026-10-23)

User report: step clips aligned, hands slid off the rail only during the terminal (F06/F08) top-out.

- **Ghidra:** `cSmVLadderAct_Climb_init` (`0x00CA4A00`, was `FUN_00ca4a00`, renamed) builds a per-parity rung-line table through `cSmVLadder_localToWorld` (`0x00AD3020`, was `FUN_00ad3020`; `world.x = o.x + cos(yaw+π)·lx + sin(yaw+π)·lz`, `world.z = o.z − sin·lx + cos·lz`). Player mode (`+0x2c==0`): table A `(−40, 0, 1.171)` @+0x40 for even n (F02), table B `(−41.997, 0, 1.171)` @+0x50 for odd n (F04). `cSmVLadderAct_Climb_update` case 1 re-seats actor xz from that table on **every step** (no drift accumulates); the terminal F06/F08 is **not** re-seated — it runs from wherever the last step left the actor. Other modes (partner/enemy `+0x2d` 1–4) use different tables (e.g. `+0x2d==2`: (−72.6,·,12.53)/(−46.58,·,2.386)). [STATIC ANALYSIS ONLY for non-player modes]
- **Trace check (200741):** F00 start x 563.5 = prop −40.0 (s1202 205041: prop +40.0) — the old viewer offset 43 was wrong. F06 actor moves 562.5 → 664.8 = +102.3 cm = the clip root total (+102.2) exactly ⇒ native xz root is **unblended** and not wall-collided.
- **Root cause in viewer:** (1) xz root delta was fade-weighted (`current_delta * w` + previous clip), losing each step's early back-sway → +3.5 cm/step creep toward the ladder; (2) the traversal wall-slide had been hiding that creep, then at F06 f41–43 ate ~9 cm of forward motion at the platform lip (end x 653 vs native 664.8) — the visible hand slip.
- **Viewer fix (`re6_archive/examples/play.rs`):** `LADDER_CLIMB_OFFSET = 40.0`, `LADDER_CLIMB_OFFSET_ODD = 41.997`; `fn ladder_step_snap(ladders, pos, motion)` re-seats xz when F02/F04 start (called from `action_manager` BodyStep::Motion for `TRAVERSE_LADDER_CLIMB`); ladder climb uses unblended `current_delta` xz and skips `wall_slide_delta_with_escape`. Headless s1200 now: steps at x 563/561 alternating, F06 562 → 664 (native 562.5 → 664.8), mid-F06 samples within ~2–4 cm of trace. Lateral 1.171 cm of the table is dropped (axis sign unverified; `ponytail:` note in code). Test `ladder_interaction_routes_climb_and_root_drop` asserts start prop−40 and the A/B re-seat. 83/83.
- `scripts/sweeps.py` ladder group: added bytes check `0x00CA4A00` `558bec83e4f081eca800`; preflight PASS.
- **Lesson for other traversal work:** when a native act re-seats the actor per phase, port the re-seat instead of relying on wall collision; and check whether native root is blended by comparing actor displacement to the clip root total.

## Sweep 89 — ladder top-out hands float above the rails: authentic native data; viewer-only clamp [IMPLEMENTED, NON-NATIVE] (2026-10-23)

User report (Helena, s1200 train-track ladder): during the final pull-up (F06) the hands float above the top rails, while every step clip grips its rung. **The user checked retail on console and confirmed the hands float there too**, then asked for a viewer-only fix.

- **Not Helena-specific:** Leon (CHAR_ID 0) and Helena (CHAR_ID 1) produce identical player-local hand traces, and the actor path matches native trace 200741 frame for frame (F06 469.1→619.1, xz 562.5→664.8).
- **Ghidra [STATIC ANALYSIS ONLY]:**
  - `FUN_0063ad50` (uCnsLimbIK attach) picks track 0xfc/0xfd from joint id 8 and the mirror flag, reads layer-2 usage 0/1/2, and gates on weight `.x > 1.19e-7`. Target = model world matrix (`vtable+0x50(-1)`) × translation, and the rotation slerps by weight. There is no ladder-specific offset, so the targets are plain actor-space clip data.
  - `FUN_00a56180` retarget gate: gain 0 only when track 251 usage2 `.z > 0.9`. All ladder clips have (0.30, 0.70, 0.00), so retarget stays on and is not the cause.
  - `cSmVLadderAct_Climb_update` frame thresholds only trigger SE/effects (`FUN_0053b880`); there is no hand logic.
- **Geometry:** the ladder mesh is `s1200_a00komono.mod`. Prim 0 holds the rungs at y 66+50k (x 605–610) plus the hex feet at 605–615. Prim 6 holds the rails at z ±30, which curve over to peak at **y≈627**, only +8 above the ladder top (619.1) and ~27 above the deck (600).
- **Authored F06 targets** (`above_top = target.y + (root.y − root0.y) − 150`; both terminal clips start at top−150 and root-rise 150):
  - Right hand: +5.8 at f0, then ~+27…+32 over f8–f36.
  - Left hand: −4 at f0, then ~+42…+48 over f20–f36.
  - Weight is 0.97–1.0 until ~f52, then fades out by f56–60.
  - F08 is similar (right hand up to ~+53).
  - So the animation grips a bar 20–40 cm taller than this ladder's rails. **Retail floats the same way.**
- **Viewer fix (`re6_archive/examples/play.rs`), deliberately non-native:**
  - `const LADDER_TOPOUT_HAND_CAP: f32 = 6.0`, carrying a `ponytail:` note.
  - In `animate_player`, just before `apply_limb_attach`, while `body_action == TRAVERSE_LADDER_CLIMB` and `cur.src ∈ (A, 6|8)`, each limb target's model-space y is clamped to `CAP + 150 − rise`, where `rise = root_motion_at(cur, cursor).y − root_motion_at(cur, 0).y`.
  - Headless result: both wrists hold at y≈625 (on the rail tops) over f2–f34, then follow the clip up as the body stands. Tests 83/83.
  - Applies only when native limb attach is active (`ik`, which means a weapon is held or `HAND_IK=1`).
- **Lesson:** before "fixing" a mismatch between the viewer and the world, check that the native path and data really differ. If the clip data and native actor path already match, ask the user to check retail; the bug may be authentic.
- **Repro:** `CHAR_ID=1 HAND_TRACE=1 CAM_FREE=0,5,70 CAM_AT=hand0 CAP_FRAME=335 SPAWN=559,20,-2 AUTOINTERACT_AT=2 scripts/re6cap.sh /tmp/x.png s1200`. `hand_world update N clip C fX root .. left .. right` lines (world wrist positions) now log during `TRAVERSE_LADDER_CLIMB`. F06 runs from about update 309 to 390.
- **Probe:** `re6_archive/examples/probe_ladder_251.rs` dumps usage-2 of tracks 250–253 for sm9000 clips.
- No new byte checks in `scripts/sweeps.py`: nothing native was ported.
- **Still open:** weapon stays in hand during the climb (native hide not traced); s1201/s1202 ladders not wired.


## Traversal gate: prompt conditions, ledge block and height buckets (2026-10-24) [STATIC ANALYSIS ONLY]

Resolves the "surface-height decision predicate" mystery above. Two layers: a **prompt registry**
(button prompt shown + request thunk) and **height-bucket state handlers** (which move is played).

### Prompt registry `FUN_00ac8a70`
Builds 27 (`0x1b`) 80-byte descriptors, each passed through `FUN_004e8370`→`FUN_004e82d0` and stored
at `param_1+0x461c[i]`. Descriptor: `+0x28` callback A = **execute** (the request thunk:
`player = FUN_00590b00(*0x017d0468, idx); FUN_00a4a5a0(player); player->vtbl[0xb8](action,0,0,-1,0)`),
`+0x38` callback B = **condition**, `+0x40` = 3.0f, `+0x14` small prompt id. Conditions
(player = `FUN_00590b00(...)`; common tail `byte[p+0x459c]==1 && dword[p+0x4550]!=0 && byte[p+0x459d]!=0`;
`F` = flag word read at `p+0x45c4` by the prompt conditions; the state handlers test the same bit values on contact flags `p+0x326c` — whether one is a copy of the other is unverified):

| action | thunk → cond | condition |
|---|---|---|
| 63 climb-up | `0x00a58380` → `0x00a46c90` | `byte[p+0x3240]` (ledge-up found) && `ledgeY − posY ≤ 110.0` (`0x0152e634`) && `F&0x200` |
| 64 step-down | `0x00a583c0` → `0x00a46d00` | `byte[p+0x3241]` && `posY − ledgeY ≤ 110` && `F&0x400` |
| 65 high climb | `0x00a58400` → `0x00a46d70` | `byte[p+0x3240]` && up-delta ≤ 210.0 (`0x01532ef4`) && `F&0x200` |
| 66 drop | `0x00a58440` → `0x00a46de0` | `byte[p+0x3241]` && `F&0x400` — **no height limit** |
| 62 | `0x00a58340` → `0x00a46c30` | `byte[p+0x3260]` && `f[p+0x3264] ≤ 110` && `F&0x2000` |
| 69 | `0x00a58300` → `0x00a46be0` | `F&0x800` |
| 82 | `0x00a58480` → `0x00a46e30` | `p+0x4e68` bits 4,5; if bit 11 then `f[p+0x5044] < c@0x015105b8`; `F&0x400`; no 459c test |
| 454 | `0x00a584c0` → `0x00a46ea0` | `F&0x1000` |

Other pairs (unclassified): `0x00a58820→0x00a46f40`, `0x00a58860→0x00a46fb0/0x00a47020`,
`0x00a588b0→0x00a47070`, `0x00a588f0→0x00a47100`, `0x00a58930→0x00a47190`,
`0x00a58970→0x00a47220`, `0x00a589b0→0x00a472b0`, `FUN_00a58a80→0x00a589f0`,
`FUN_00ad8ad0→0x00a47390`, `0x00a67810→0x00a673c0`, `0x00a46810→FUN_00a678c0`,
`0x00a46640→0x00a67170`, `FUN_00a46a90→FUN_00a67a30`; `0x00a58de0/FUN_00a473f0/0x00a58fb0/0x00a67e70→0x00a67bf0`.

### Player ledge/contact block
`p+0x54` = actor Y. `+0x3214` byte contact valid; `+0x3220` vec4 contact point; `+0x3230` vec4 wall
normal; `+0x3240` byte ledge-up found; `+0x3241` byte ledge-down found; `+0x3250` vec3 ledge top
(Y at `+0x3254`); `+0x3260` byte / `+0x3264` float (action-62 height); `+0x326c` flags:
`0x200` up-able, `0x400` down-able, `0x800`, `0x1000`, `0x2000`, `0x4000` (likely SBC face
attribute bits — unverified); `+0x3270/+0x3278` extra data. Writers of `+0x326c`: `FUN_00b6edd0`,
`FUN_00b61640` (init; sets `+0x3260=-1`), not yet inspected. Writer of `+0x3214..+0x326c`
(incl. `+0x3240/+0x3241`): **`FUN_006341f0`** — see "Ledge writer" below.
`+0x3bc0`/`+0x3bd0` = traversal target position / facing set by the state handlers.

### Ledge height probe `FUN_005066b0(this, pt, dir, up=340, fwd=100, mask)`
`yaw = atan2(dir)+π`; `FUN_005064b0` casts a **vertical downward segment** from
`pt + R(yaw)·(0, up, fwd)` to `pt + R(yaw)·(0, 0, fwd)` via `FUN_00506040` (filters
`FUN_00fe3200/fe3370/fe33b0`); returns `hitY − pt.y` (0 = no hit). I.e. probe 100 cm beyond the wall
contact, from 340 cm up. `FUN_00942210(pt, normal, flags, dist)` = clearance check (dist 40/150);
`FUN_00506230(n, pt, y, 50, 100)` = second probe.

### Height-bucket state handlers (the decision)
> **Correction (2026-11-05):** these are enemy-AI choosers (`FUN_00702d30` = uEm3100Intel,
> `FUN_007730f0` = uEm4700Intel), not the player — see "Sweep 93/94 resolved statically".

- **`FUN_00702d30` (stand/walk):** `F&0x2000` → state `0x27`/`0x16` (sweep `FUN_00504d90` 150 back,
  ±50); `F&0x800` → `0x17` (place 90 fwd); if `F&0x400` and `actorY − floorY ≤ −30`: down —
  `byte3241 && posY−ledgeY ≤ 110` → state **7**, else **0x15**, advance 70 cm; else up —
  `byte3240 && F&0x200`: delta ≤ 110 → state **5**, 110 < delta ≤ 210 → state **6**, > 210 → none;
  advance 100 cm along normal. `FUN_00498300` sets target pos, `FUN_006cae80` facing, `vtbl+0x58(state)`.
- **`FUN_007730f0` (run/sprint):** `0x2000`→`0x18` (70 cm); `0x800`→`0x1b` (80); up: >110 → `0x18`
  (70) else `0x17` (60); down: ≤110 → `0x19` else `0x1a` (50).
- **`FUN_00726120` (cover, states 9/0xc):** down ≤110 → `0x2d` (12.607 fwd) else `0x30` (7.33);
  `0x2000`: `f3264>110` → `0x2f` (92.175) else via `FUN_00506230(50,100)` `0x2e` (36.858) or `0x31`
  (32.0); up ≤110 → `0x2b` (84.947), ≤210 → `0x2c` (54.592), else `0x2f` (92.175).
- **`FUN_008ed7f0` (state 0x34, ladder/subway-type):** if `F&0x4000` and `posY < 13300`:
  `h = FUN_005066b0(contact, normal, 340, 100, 0x3fffffff)`; `h>0` → `byte3240=1`, ledge = contact+h;
  if `h ≤ 340` and `FUN_00942210(...,150)` → state `0x39`, advance 350.5 (397.763 if `+0x2a08` bit4);
  else `F&0x400` → `0x3a` (30 cm); state `0x62` with `0x400` → state 99 (44.5 cm).
- `FUN_0093f740`: `F&0xe00` requires facing within 0.349 rad (20°) of the target dir and distance ≤ 200.
- Other readers (uninspected): `FUN_00719750, 007103e0, 007031f0, 006f4fc0, 00786ab0, 006ce9e0,
  00744d00, 0077ba70, 007e0ed0, 007f9b50, 0070fe00, 008041a0, 007f15c0, 008d9d50, 008aff20, 008bd680, 006d3da0`.

**Viewer implications:** the native buckets are exactly **≤110 cm** (step/climb 63/64), **110–210 cm**
(high climb 65), **>210 cm** none; drops (66) have no height cap. Prompt also requires facing within
20° and ≤200 cm. The viewer's own probe distances (CLIMB_START_DISTANCE=47 etc.) can be checked
against the per-state advance constants above (100 cm walk-up, 60/70 cm sprint, 70 cm walk-down).

### Ledge writer `FUN_006341f0` (Sweep 92, 2026-10-24) [STATIC ANALYSIS ONLY]
`void __thiscall FUN_006341f0(sPlayer *this, vec4 *from, vec4 *to, LedgeBlock *out)`; the player
block is `out = this+0x3210` (same struct is also used on the stack). **Correction (2026-11-05):** for the
player there *is* one per-frame writer, `FUN_00638c10` (`0x00638dd6`), ray `(0,50,0)→(0,50,140)`; the
other callers below are enemy-AI code (see "Sweep 93/94 resolved statically"). Original text: there is **no single per-frame
writer**: every stand/move/cover chooser calls it while it runs (each frame of that state) —
`FUN_006d4f20`, `FUN_006d7f30`, `FUN_006d91f0`, `FUN_006e59f0`, `FUN_008eec90`, `FUN_007b28e0`,
`FUN_006cc410`, `FUN_006ccf50`, `FUN_006d3990/3b20`, `FUN_00638c10`, `FUN_0068cb50/d580`,
`FUN_00d01000/1220` (29 call sites). `FUN_006340b0` is the block constructor/clear.

1. Ray `this->vtbl[0x148](from, to, …, mask = this[0xc80] /* +0x3200 */)`; from/to are in the
   actor's local frame (callers pass e.g. `(0,50,0)→(0,50,−100)` and `(±100,50,0)` side probes from
   `FUN_006d4f20/FUN_006d7f30`, `(0,0,−10)→(0,0,100)` from `FUN_006cc410`, `(0,150,0)→(0/±400,150,±400)`
   4-way probes in `FUN_006d91f0` that only test attribute bit `0x200000`).
2. Clear `+4`, `+0x30/+0x31`, `+0x50`; copy the hit's attribute record (`+0x5c` flags … `+0x6c`).
3. On hit: `+4 = 1`, `+0x10` contact, `+0x20` normal. Then by the hit face's flags:
   - `0x2000` (vault/cover wall): `+0x50 = 1`, `+0x54 = 100`; second ray at local y = 200 — if it also
     hits a `0x2000` face, `+0x54 = 300`.
   - else `0x200`: `h = FUN_005066b0(contact, normal, up = 300, fwd = 100, mask)` — in the into-wall
     frame (`yaw = atan2(n)+π`) a vertical ray `(0,300,100)→(0,0,100)`; `h > 0` → **`+0x30` (= `+0x3240`)
     = 1**, ledge `+0x40` = contact + (0,h,0).
   - and `0x400`: `FUN_005064b0` ray `(0,0,95)→(0,−1500,95)` in the same frame → **`+0x31`
     (= `+0x3241`) = 1**, ledge = ground hit.

So `+0x3240` = "a 0x200 face with a top within 300 cm, 100 cm past the face" and `+0x3241` = "a 0x400
face with ground within 15 m, 95 cm past it". The 340 cm variant is `FUN_008ed7f0`'s own call.

**Viewer (implemented):** `native_ledge_probe` in `re6_archive/examples/play.rs` mirrors this (waist ray
50 cm up along the request direction for the viewer's reach; 0x2000 rejected; 0x200 → top probe; 0x400
→ drop probe). `one_meter_surface_delta` falls back to it when the floor-sample heuristic
(`surface_delta_at_reach`) finds nothing, limited to the 70–135 cm deltas the viewer has clips for.
Test `s1200_train_crease_and_stair_rails` checks it on the real track edge: from the platform
(500,100,480) facing −z → −100 (0x400 barrier); from the track (500,0,300) facing +z → +100 (0x28200
face); (500,0,250) → none (face beyond 110 cm). ponytail: the exact forward from/to of the chooser
that feeds `+0x3210` for the 63/64 prompts was not pinned down; 50 cm height is the `0x0154ee70`
constant those choosers load.

## Sweep 93 — the ledge block, implemented + the ray guard as a standing option (2026-10-25)

**Status:** the traversal gate is no longer heuristic in the viewer. `FUN_006341f0` is mirrored as
`ledge_block()` in `re6_archive/examples/play.rs` (~:413) and is the single permission source for
every traversal request. `native_ledge_probe` is now just `block.up_y.or(block.down_y)`.

### The face attribute word is the gate, and it is not remapped

`FUN_006341f0` writes the hit's attribute word to `out+0x5c` = player `+0x326c`, and every chooser
reads `+0x3214` (hit) / `+0x3240` (up) / `+0x3241` (down) / `+0x3254` (vault height). There is **no
table**: the word *is* the `.sbc` `attr_flags` value (`sbc.rs:122`). Tally over all shipped `.sbc`
data (face count per word):

| word | faces | meaning |
|---|---|---|
| `0x200` | 1376 | up-able → `FUN_005066b0(contact, n, 300, 100)` top probe |
| `0x400` | 1716 | down-able → ray `(0,0,95)→(0,−1500,95)` |
| `0x2000` | 4548 | vault/cover wall, `+0x3254` = 100 (300 if a +200 cm ray also hits `0x2000`) |
| `0x800` | 24 | rare, no traversal branch reads it |
| `0x4000` / `0x8000` | — | cover / low cover (camera cover, not the ledge block) |

Observed words: `0x1200`, `0x200`, `0x28200`, `0x14200` (up); `0x400` (down); `0x2000`, `0x3000`,
`0xa000`, `0x2a000`, `0x2a001`, `0x220000`, `0x2001` (vault). **No word carries both `0x200` and
`0x2000`**, which is exactly the native `if (flags & 0x2000) … else { 0x200 / 0x400 }` branch.

**Props carry no attribute word at all** (extracted from bones=0 `.mod` meshes), so nothing
native-legal can ever approve a vault over a prop. Scenery and props are therefore "cannot be
traversed" *by data*, not by a special case.

### The one angle test in the gate
> **Correction (2026-11-05):** enemy-only (uEm3100/uEm4700 intel); the player prompt has no angle
> test — see "Sweep 93/94 resolved statically".


`FUN_00e506b0(contact, player+0x104, yaw(normal)+π, 2.7924)` in `FUN_00702d30` / `FUN_007730f0`:
the bearing actor→contact must sit inside **±80°** of the into-wall direction, and it runs **only on
`0x2000` faces**. The up/down buckets have no angle test, and `0x2000` skips them entirely. In the
viewer: `ledge_vault_legal()` (dot ≥ `LEDGE_VAULT_COS` = cos 80°).

### The bug this closed

> **Update (2026-11-06):** superseded — 77/78 are now resolved from the native prompt conditions
> (`+0x45c8 & 8` on the wall probe's face). `getting_over_request` takes `(probe, dash)`; see the
> wall-probe section at the end of this file.

`getting_over_request` used to fall through to `GETTING_OVER_WALK` (77) when the cover probe found
*nothing* — absence of evidence read as permission. 77 carries the hop root, `getting_over_col` has
no props to push back on, so the actor rose onto whatever prop it had "vaulted". Now the fallback
requires a legal `0x2000` block (`vault: Option<f32>` = `+0x3254`), so no request can be built from
a miss. Regression assert in `traversal` tests near `play.rs:16107`. (2026-11-06: the `vault`
parameter is gone; a prop or a scenery face still cannot request a get-over because it has no
attribute record, so `word1 = 0` fails the native `& 8` gate.)

### The ray guard — keep this in the toolbox

Half the traversal heuristics are still not the native path (`surface_delta_at_reach` for authored
1 m edges, `prompted_drop_surface_delta`, `stair_step_ahead`). For any of those, the invariant is:

> **A forward ray, not a missing probe, decides whether geometry exists.** Any code path that turns
> "nothing detected" into an action is a bug waiting for the next map — one `col.wall_flags()` /
> `col.ray()` along the intended direction, gated on the same direction the action will move the
> actor, converts silent permission into a documented refusal.

It is not native fidelity and does not claim to be; it is the floor under heuristics that have no
statically-recovered writer yet. Prefer the real writer when it exists, use the guard when it does
not, and never let a heuristic *and* a miss both mean "yes".

### Sweep 93/94 resolved statically (Ghidra, 2026-11-05) [STATIC ANALYSIS; optional 1-min confirm traces]

The three "still open" items of this sweep are closed without a trace. The big correction first:

**Attribution fix — the "height-bucket state handlers" are enemy AI, not the player.**
`FUN_006d91f0` (the 4-way 150 cm / 400 cm `0x200000` scan the old trace 93 broke in, `0x006daed2`) is
called only from `0x006e7fbf` in slot 36 of vtable `0x0153cb48` = **`uEm1000Intel`**. `FUN_00702d30` is
**`uEm3100Intel`** (vtable `0x0153f8e8`), `FUN_007730f0` is **`uEm4700Intel`** (vtable `0x0154c100`).
So the states `5/6/7/0x15/0x16/0x17/0x27` and `0x17–0x1b` (`vtbl+0x58`) listed under "Height-bucket
state handlers" are enemy motion states, and the `±80°` `FUN_00e506b0` test is an enemy chooser's.
The old trace 93 could never have fired for Leon/Chris. Every `FUN_006341f0` caller except
`0x00638dd6` lives in enemy code (`0x0068c…–0x008ef…`, `0x00d010af/0x00d012d7` from `0x007eb…/0x008f6…`).
⚠ The viewer's `ledge_vault_legal()` (±80°) therefore mirrors an enemy test, not a player gate.

**Player ledge block (old item 2).** One writer per frame: `FUN_00638c10` (cCharacter update, called from
uPlayer at `0x00a435d8`) → `FUN_006341f0(this+0x31e0 from, this+0x31f0 to, this+0x3210 out)`.
cCharacter ctor (`0x00636056`) sets from `(0,50,0)` → to `(0,50,100)`, mask `+0x3200 = 0x3d3fffff`;
uPlayer ctor `0x00a75134` overrides to = `(0,50,+0x4f60)` = **(0,50,140)** (cfg `+0xb8` = 140.0).
The `0x2000` second ray is `(0,200,from.z)→(0,200,to.z)` = **200 cm up, 0→140 cm**, same span; a
`0x2000` hit there → `+0x3264 = 300`. (`0x00a80368`/`0x00aa0858` 200/200 values are uPlEm3000 /
uPlEm7600, the Agent-Hunt player-enemies.)

**Player prompt gate (replaces item 1 — no height→clip selector exists on the player).** The move is
chosen by *which prompt* the condition callbacks (`FUN_00ac8a70`, table above) allow. They read the
ledge block (`+0x3240/+0x3241/+0x3254/+0x3260/+0x3264`) **and** `F = +0x45c4` — the triangle flags of a
*different* ray, the wall probe `FUN_00a65330` (start `pos + 40·up − 40·fwd`, end `pos + 40·up +
140·fwd`, mask `0x3dbfffff`), not a copy of `+0x326c`. Common tail: `+0x459c` (horiz dist ≤
`+0x4f5c` = 100 cm), `+0x4550` hit, `+0x459d` (centre ray + one of the ±40 cm side rays hit the same
object/attr). Result: `F&0x200` up → 63 if `ledgeY − posY ≤ 110`, else 65 if ≤ 210; `F&0x400` → 64 if
`posY − ledgeY ≤ 110`, 66 any depth; `F&0x2000 && +0x3264 ≤ 110` (i.e. no `0x2000` at 200 cm) → 62;
`F&0x800` → 69; `F&0x1000` → 454. The clip is the row's own (`ACTION_TABLE.md`). No angle test: the
wall probe ray is cast straight along the facing, so the wall must be ahead within 100 cm.

**Dash wall bump (item 3) — selected by surface flags, not run speed or angle.** Requester =
`pl_act_dash` (row 8) update `FUN_00db28a0`, `0x00db2b44–0x00db2c72`: `+0x4e90 != 2` &&
`FUN_00a444b0(0) & 4` && `+0x459e` (all 3 wall rays hit, wall ≥ ~80 cm wide) && `+0x4598 ≤ 6400`
(≤ 80 cm) && `|wrap(atan2(n.x,n.z)+π − yaw)| ≤ 0.64577` rad (37°), `n = +0x4570`. Then `+0x4ec0` =
wall yaw and `+0x45c4 & 0x30000`: `0` → **12**, `0x10000` → **15**, `0x20000` → **18** (motions
`0x106`/`0xfa`/`0x100`). So the `.sbc` bits `0x10000`/`0x20000` (COLLISION_FORMAT.md "unknown") are
the dash-wall-stop variant. Stop init `0x00dc0b20`: tflags → `+0x4e68` (`4`→bit12, `8`→bit13),
`+0x4f4c = 0.2`; update `0x00da54a0` holds `+0x4f4c = 0` while motion frame `+0x3fc` ∈ [25,45]
(row 12) / [15,35] (15/18). Callback `0x00ab0ff0` in that window: req16 (`+0x494`) →
`FUN_00a596c0(flags = (+0x4e68 bits12/13 → 4/8) | 1)`, req17 (`+0x495`) → `| 2`; `FUN_00a596c0`:
`&4 ? (&1?16:17) : &8 ? (&1?19:20) : (&1?13:14)`. req16/17 are written in `FUN_00ac1c00`
(`0x00ac4e63`/`0x00ac4eab`) only while run is held (`On & 0x4000`), with
`a = wrap180(stickWorldDeg − (atan2(n.x,n.z)·57.2958 + 180))`: req16 if `30 ≤ a ≤ 120`, req17 if
`−120 ≤ a ≤ −30`. Sign → "left"/"right" is inferred from the stick convention (positive = left), not
traced. Else req85 → `FUN_00a684e0(4)`, req127 → `a684e0(8)`, bit 28 (motion end) → `FUN_00a47840`.
Leon/Chris use reach 140 / radius 100 (cfg `+0xb8`/`+0xb4`).

**Optional confirmation (≈1 min each, `run_trace.sh 93` / `94`):** 93 breaks on the six
`CALL EAX` sites inside the prompt thunks (69 `0x00a58332`, 62 `0x00a58372`, 63 `0x00a583b2`,
64 `0x00a583f2`, 65 `0x00a58432`, 66 `0x00a58472`; `esi` = player) — prompt: "use 3–5 traversal
prompts". 94 breaks at the stop selector `0x00db2c32` and the move selector `0x00a596de` — prompt:
"sprint into a wall, then push the stick along it, on 2–3 walls". Both fire only on the event, so no
per-frame stops.


**Applied to the viewer (`examples/play.rs`):** `ledge_vault_legal()` removed (the open-space 77 vault
now needs only a `0x2000` face on the 140 cm `LEDGE_BLOCK_REACH` ray); the 300 cm second ray starts at
the actor +200 cm, not the contact; `traversal_request` uses the 110 cm prompt split (64 ≤ 110 < 66,
63 ≤ 110, >110 up = 65 → no request, clip unbound); `dash_wall_stop()` requests 12/15/18 (motions
0x106/0xfa/0x100) from sprint with the 3-ray/80 cm/37° gate and snaps yaw to the wall. Not modelled:
62/69/454, `+0x4e90`/`FUN_00a444b0` predicates.

**Dash wall move 13–20 (2026-11-05, static) — the console "bump then sprint along the wall".**
Class `cPlAction_pl_act_dash_wall_move` (vtable `0x016b2fd0`: init `0x00dc0ba0`, update `0x00db2f20`,
exit `0x00db31c0`). Init sets `+0x4e68` 0x800000/0x800 and copies the wall yaw `+0x4ec0`. Update state 0:
target yaw = wall − π/2 for tflags&1 rows (13/16/19), wall + π/2 for &2 rows (14/17/20); motion from the
u32 table `0x0178df4c` = `{0xfc,0xfe}` (tflags&4, row 16/17), `{0x102,0x104}` (&8, 19/20),
`{0x108,0x10a}` (neither, 13/14), index `(row is &2) ^ (+0x2f21==1)`; `FUN_00a458e0(motion, 20.0, 0, 1.5, 4)`.
State 1: while motion frame ≤ 17, yaw += Δ·(60/17)·1.5·dt (the whole ±90° by frame 17), then snap. Motion
end → bit28 → callback `0xab1110` → locomotion; exit `FUN_00a5d3b0(0x19, start 0 or 22, −1)` = straight
into dash. The stop rows also play at **rate 1.5** (`0x00da54a0`: `FUN_00a458e0(0x106/0xfa/0x100,
cfg+0x50, 0, 1.5, 4)`). Viewer: `DASH_WALL_MOVE`, `dash_wall_move_request` (stop window + run held +
stick 30–120° either side → the row that turns *toward* the stick), `dash_wall_move_motion`,
`Player::dash_wall_yaw`; release to `Gait::Sprint`. Skipped: exit start frame 22, camera bits.

**Sign resolved statically (2026-11-06, no trace needed).** `a = wrap180(stickWorldDeg − wallYawDeg)`
against `+0x4ec0`, and the stop has already turned the actor onto the wall, so `a` *is* the viewer's
`stick_local_angle_deg`. Both conventions are positive-to-the-left (pinned by the evade traces:
"stick left → 421/422"), and the `tflags&2` rows turn `wall + π/2` = left, so positive `a` → the `.1`
row of `DASH_WALL_MOVE`. The earlier "run `run_trace.sh 94`" note is retired; `94` only remains useful
if the console ever looks mirrored.

Tests after this sweep: `cargo test --example play` 101/101, `cargo test --lib` 135 pass (1 ignored).

### Sprint gap leap (74) — s1200 roof squares (2026-11-05) [VIEWER REFINED; USER RETEST PENDING]

Symptom: sprinting at the reopened roof squares on s1200 played the dash wall stop (12) against the
hole's invisible `0x400` barrier instead of jumping over. Native (trace drop-down 083123, three
`request 74 pl_act_down <- 8 pl_act_dash caller=0x00a589e4` with A held): condition `0x00a472b0` =
dash (`+0x4e68` bit11) && stick `+0x5044 ≥ 0.5` && ledge-down found (`+0x3241`) && dash wall probe face
`+0x45c4 & 0x400` && `!(+0x45c8 & 2)` && `+0x459c == 1` && `+0x4550`/`+0x459d` set — **no height test**
(82 is the stick < 0.5 variant). Class vtable `0x016b33f8`: init `0x00dc84d0` places the actor at
`+0x4eb0` − 40·facing (yaw kept, `FUN_00638a60`), update `0x00db6300`: tflags 0x10 → motion 0 one frame →
`0xf2` (blend cfg+0x50) → wait grounded (`FUN_005e17d0(0x1e)`/`FUN_0048b0e0`) → `FUN_00a453d0` →
`0xf4` → motion end bit28; bit31 at 0xf4 f40.5 exits (run_stop 7 when A released). BhA 0xf2 root
(`probe_rooty`): y +33 cm by f18, back to start by f30, then an open fall to −2500; z 143 cm by f30. BhA
0xf4: flat, z 439 over 85 frames. Native requests happened 101–108 cm from the face (frames ≈112 cm out
had not requested), which the 2026-11-06 wall-probe port replaced with the native tail (`+0x459c` ≤ 100 cm
+ `+0x459d` side-ray agreement + `!(+0x45c8 & 2)`).

Viewer (`examples/play.rs`): `sprint_leap()` (dash ray 0x400 + `ledge_block` 0x400 with `down_y`,
≤ 100 cm via the native tail), `TRAVERSE_SPRINT_LEAP`; requested by the manager surface probe when no 1 m delta applies
(72 keeps 70–135 cm drops); `dash_wall_stop` is suppressed while a leap is available. Vertical: root
traversal with `traversal_y = (y+40, y−1500)` so the hop is free and the floor under the actor ends the
fall (`traversal_root_y`), placement ramps to face−40 over 0.1 s, landing = grounded past f20 → 0xf4,
which switches `traversal_y` flat so walls/barriers apply again; f40.5 → `Release(Sprint)` or `Run`.
Tests: `sweep74_sprint_leap_over_roof_hole`, `s1200_sprint_leap_at_traced_roof_holes` (all three traced
request frames → 101–108 cm leap; 20 cm earlier → none).

**Refinement (2026-11-05, user: "buggy on our viewer").** Headless s1200 run from the traced start
(−1563.8,350.1,182.4, yaw −86) fell through the hole to y 100 at 0xf2 f57, then ran 0xf4 on the track:
the floor ray under the actor centre saw only the hole bottom, and 0xf4 was gated at f20. Fixes, each from
083123 (all three leaps agree within ±2 cm):
- **Yaw/placement.** Native snaps yaw onto the face normal (−86→−90, −84.1→−83.3) and, from 0xf2 f9 on,
  actor normal distance + clip root z holds at 45–48 cm → `SPRINT_LEAP_FACE = 47` along the face
  normal over 0.1 s (`sprint_leap` now returns the wall yaw). The −40 in `0x00dc84d0` is relative to
  `+0x4eb0`, which is not the actor position.
- **Unblended xz root** for 74 (the sprint fade-out added ~30 cm momentum in the first frames).
- **Landing.** Native lands at 0xf2 f30–31 on the far hole's 10 cm rim (squares 120 cm, rim plate at
  y 360 ±10 cm around them) with the actor centre still ~30 cm over the hole: the 40 cm `cPosAdjust`
  sphere rides the rim. `sprint_leap_floor` samples the floor at −10…+40 cm along the facing (plain
  rays: `ground_within` drops samples behind the 0x400 barrier that the 74 mask `0x3dbff3ff` ignores).
- **0xf4 at f36.5** (native switches at f36.6/37.4/37.8, after riding the landing pose), then
  `traversal_y = None` and the 0xf4 floor follow eases 360→350 at 160 cm/s off the rim (native f4.8–7.5).

Headless result (viewer vs native, hole 1): apex y 383 at f18 (383.1 @ f19.4), land y 360 at x −2102
f28 (native 353→358 @ f30.5–32), 0xf4 start x −2144 (−2132), exit f41 x −2405 (−2386) → Sprint. Hole 2
and a 35° approach at hole 1 behave the same. Remaining: native y dips to ~353 on contact before the
rim lifts it; the viewer holds 360. (The 110 cm distance stand-in was retired 2026-11-06 — see the
wall-probe section at the end of this file.)

Same pass, other surface actions vs 083123: **66 drop** (y 350→100) also takes unblended xz root now —
native follows CoA 8's −11.6 cm back-sway (x −1974.6→−1962.9 by f12) then +104 to land at x −2067.6;
the blended walk momentum had landed the viewer at −2090 (23 cm long), now −2067. **63 climb** checked
unchanged: viewer z 431→408 at full height (native 427→401), y profile within ~5 cm.

## Native wall probe `FUN_00a65330` + `FUN_00a55380` — implemented, and the getting-over rule it unlocks (2026-11-06)

The prompt conditions of 77/78 (and of the dash group 70/71/72/73/74/76) all read the *player* wall
probe block `+0x4550`, not the ledge block. Both halves are now decoded and ported, which removes the
last stand-ins in the traversal prompts.

### `FUN_00a65330` (probe + hit)

`start = pos + 40·up − 40·fwd`, `end = pos + 40·up + 140·fwd` (cfg `+0x4f60` = 140), mask
`0x3dbfffff`, via `FUN_00506040`. Block layout after the call:

| off | meaning |
|---|---|
| `+0x4550` | hit code from `FUN_010bea60` (0 = miss; bit 2 read by the dash stop) |
| `+0x4570` | horizontal face normal `n`, facing the actor |
| `+0x4580` | hit point |
| `+0x45a0`/`+0x45b0` | the probe segment (stored for later re-tests) |
| `+0x45c4` | **word0** of the hit face's 32 B attribute record = `.sbc` `attr_flags` |
| `+0x45c8` | **word1** of that record (offset 4) — *not* zero, see below |

Tail of `FUN_00a65330`: when player vfunc `+0x140` is false and `+0x45c8 & 0x20` is set, the whole
block is cleared — a face carrying `0x20` in word1 cancels its own prompt.

### `FUN_00a55380` (side rays, placement, heights)

1. `+0x4590` = `hit.y + FUN_005066b0(hit, n, 200, 100)` — floor 100 cm past the face, probed from
   200 cm up (0 → `hit.y`). Only the dash 73 `2m_up` condition reads it.
2. `into = −n`, `dir = (sin(atan2(n)+π), cos(…))`, `side = (into.z, −into.x)`; two rays
   `hit − 40·into ± 40·side → hit + 40·into ± 40·side` (mask `0x3dbfffff`, same 80 cm span).
3. `+0x4560` (**placement**, `FUN_00a4a5a0` copies it to `+0x4eb0`): if centre code == both side
   codes **and** both words (`+0x45c4`, `+0x45c8`) match → midpoint of the two side hits, `+0x459d = 1`;
   else if one side matches → `hit ± 40·side`, `+0x459d = 1`; else the raw hit.
4. `+0x459e` = all three rays hit (the "≥ 80 cm wide wall" test).
5. `+0x4594` = `FUN_005067f0((hit.x, top+10, hit.z), −n, 300)`; `+0x4598` = horizontal `hit↔actor`
   distance²; `+0x459c` = `+0x4598 ≤ (+0x4f5c = 100)²`.

### Shared prompt tail and the two condition groups

`T = !(+0x45c8 & 2) && +0x459c && +0x4550 && +0x459d`; dash prefix `D` = `+0x4e68` bit 11 (dash) &&
stick `+0x5044 ≥ 0.5`.

- **dash group** (registry `+0x18 = 0x17`, `+0x1c = 0x79`, automatic while sprinting — no press):
  stage-specific thunk, then **77/78** (`0x00a46fb0`: `D && !(F&0x2200) && T && (+0x45c8 & 8)`), 70
  (`0x00a47070`: `D && +0x3260 && +0x3264 ≤ 110 && F&0x2000 && T`), 71 (`0x00a47100`: `D && +0x3240 &&
  (+0x3254 − posY) ≤ 110 && F&0x200 && T`), 72 (`0x00a47190`: `D && +0x3241 && (posY − +0x3254) ≤ 110 &&
  F&0x400 && T`), 73 (`0x00a47220`: `D && F&0x200 && !(45c8&2) && +0x4550 && 110 ≤ (+0x4590 − posY) ≤ 210
  && +0x459d`, no `+0x459c`), 74 (`0x00a472b0`), 76 (`0x00a46f40`: `D && F&0x800 && T`).
- **A-press group** (`+0x18 = 0x203`): 82, 62, 63, 64, 65, 66, 69, then **77/78** (`0x00a47020`: no `D`,
  `!(F&0x2200) && +0x459c && +0x4550 && +0x459d && (+0x45c8 & 8)`, no `&2` test), then 454. Order is
  priority: any `0x200`/`0x400`/`0x2000` face is claimed by 62–66 first, which is why the dash variant
  of 77/78 rejects `0x2200`.
- `FUN_00a4a5a0` runs in every thunk: `+0x4ec0` = wall yaw `atan2(n.x, n.z)`, `+0x4eb0` = placement,
  `+0x45c8 & 1` → `+0x4ec4 = 1`, `F&0xc000` → `+0x4e80 |= 4`. Thunk `0x00a58860` pushes **78 iff
  `+0x45c8 & 0x10`**, else 77.

### word1 (`+0x45c8`) semantics from the data

Survey over `extracted_assets/**/*scr.sbc` walls (record word0/word1): `0x28000/0x8` (most common
low-cover wall), `0x28000/0x18`, `0x100/0x18`, `0x8000/0x8`, `0x8000/0xc`, `0x400/0x2`,
`0x400/0x20`, `0x2a001/0x1`, `0x14000/0x4`. Working meaning: **bit 8 = getting-over-able** (both
groups require it), **bit 0x10 = sprint variant 78** (else 77), **bit 2 = no dash traversal**,
**bit 0x20 = probe cleared** (`FUN_00a65330` tail), bit 0 = `+0x4ec4`.

### Viewer (`re6_archive`)

- `src/sbc.rs`: `attr_flags2` (record offset 4) / `surface_flags2()`.
- `src/collision.rs`: `CollisionWorld::surface2` + `src` (input index per kept tri, so degenerate-tri
  filtering cannot shift words), `with_flags2()`, `wall_attr(from, to, mask)` → `(t, n, word0, word1)`
  for walls only, mask-filtered.
- `examples/play.rs`: `struct WallProbe` + `wall_probe()` (all five fields above; `+0x4590` skipped
  until dash 73 has a clip), `WallProbe::dash_tail()` = `T`, `:wall_yaw()`.
- `dash_wall_stop()` now gates on `+0x459e` + `+0x4598 ≤ 6400` + the 37° cone (as before) and pitches
  the row off word0 `& 0x30000`; `sprint_leap()` uses the native tail (≤ 100 cm, word1 `& 2` rejection,
  side-ray agreement) instead of the 110 cm stand-in; `getting_over_request(probe, dash)` is the native
  77/78 rule and the call site snaps yaw to `WallProbe::wall_yaw()`. The A-press path keeps
  `traversal_surface_ahead(GET_OVER_SUPPRESS_REACH)` as its ordering guard (this system runs before
  the manager, so without it 77 would steal a 62/63/64 face); the dash path needs none because the
  dash group lists 77/78 first. Props carry no attribute record, so `word1 = 0` and they can never
  request a get-over.
- `COVER_PROBE_HEIGHT` corrected 60 → **40** (`cPlParam[0x18] = 0x42200000`, stored by the ctor at
  `0x00e05ac4` into param `+0x60` = sPlayer `+0xac`; the old comment claiming it was runtime-only was
  wrong).
- Still unmodelled: `+0x4e90 != 2`, the `FUN_00a444b0(0) & 4` hit-code bit, dash 70/71/72/73/76, and
  the dash-group ordering above the manager's own probe. Tests: `wall_probe_side_rays_agree_and_place`,
  `dash_wall_stop_*`, `sprint_leap_*`, `s1200_sprint_leap_at_traced_roof_holes`, and the
  getting-over asserts in the `crouch` test (`play` 106/106, lib 135 + 1 ignored).

## Sweep 94 — aim-controller task object + the look warp `FUN_00dba740` (2026-11-09) **[C] [PARTIAL]**

Research only: no viewer code was changed for this sweep. Cross-links: BI-028 (the prone mouse-aim
failure this explains), Sweep 9 (`FUN_00ac1c00` pad snapshot — the field semantics used below are
that section's, not new).

### The aim controller is its own task object at `player+0x4e50`

- `FUN_00aa0840(player)` is the player-side init: `+0x4f5c = +0x4f60 = 200.0f`,
  `+0x31e0..+0x31fc` are the five stance-slot scalars (`+0x31e4/+0x31f4 = 50.0f`,
  `+0x31f8 = 200.0f`, rest 0), then `player+0x4e50 = FUN_00aa0b10(player)` and
  `FUN_00aa02a0(player)`.
- `FUN_00aa0b10` pool-allocates **0xff0 bytes** (`FUN_00e67c50(&DAT_017eb444)` →
  `vtable+0x1c(0xff0, 0x10, DAT_017eb460)`), runs the base ctor `FUN_00aa5720`
  (`*obj = &PTR_FUN_015b9738`, `obj[0x11d] = 0`, `obj[0x3f6] = 0`, `obj[0x3f7] = 1`), overrides
  `*obj = &PTR_FUN_015b9378`, clears `*(byte*)(obj+0xfe0)`, `obj[0x3f9] = 0`, sets
  `obj[4] |= 0x2000`, stores `obj[0x10] = player`, and registers it as a per-frame task with
  `FUN_00f136e0(4, obj, 0, 0)`. So the aim state is **not** a plain player field block: it is a
  pooled object with its own tick, and the player only holds the pointer.
- `FUN_00aa02a0(player)` fills `player+0x461c[0..5]` with five 20-dword slot descriptors through
  `FUN_004e8370(player, entry)` + `*(byte*)(entry+10) = 1`. Each descriptor carries
  `{1, 0, 0x27, 2, 0x203, motion-slot, 0, 0, 0, -1, callback, 0, 0, 0, callback2, 0, 3.0f, 0, -1}`
  with motion slots **5, 7, 7, 6, 4** and callback pairs
  `(0x00a9f020, 0x00a98280)`, `(0x00a9f0a0, 0x00a9eb00)`, `(0x00a9f120, 0x00a81b20)`,
  `(0x00a9f1a0, 0x00a90020)`, `(0x00a9f220, 0x00a9b640)`. The callbacks are mid-function `LAB_`
  entries in the `0x00a9xxxx` module — these are the five aim-stance state handlers, still unread.
- `FUN_00aa08e0(ctrl)` picks the aim target: it walks the 8 player slots (`FUN_00590f00(i)` alive →
  `FUN_00590b00(i)`), skips a slot whose `vtable+0x140` says "not targetable" or whose
  `player+0x4e68` (`piVar2[0x139a]`) bit 10 is set, then runs `FUN_00e506b0(self, target,
  *(ctrl+0x3d64), π)` as the cone/LOS test and keeps the nearest by 3D distance.
- `FUN_00aa5790(player, actor, vec3*, float *yaw)` is the aim-point setter: optional
  `FUN_00942210(..., 40.0f)` offset, then `player+0x4ec0 = wrap_angle(*yaw)` and
  `player+0x4eb0/+0x4eb4/+0x4eb8 = vec3`, `player+0x4ebc = 0`. **`+0x4ec0` is the aim yaw that the
  traversal yaw snaps use** (e.g. the wall-probe `at2(n.x,n.z)` path), i.e. aim and facing are
  separate values by design.

### `FUN_00dba740(camCtl, mode, reverseflag)` — the look warp

Decompiled in full. It reads the camera angle pair with `FUN_00fa64d0(&local_30)` (`local_30` =
elevation, `local_2c` = yaw) and writes them back with `FUN_00fa5880(&local_30)`; the yaw DBA branch
wraps through `FUN_00e4e370`. There is **no roll channel**.

- **Gate.** `player+0x4e78` (this frame's input word) bit **0** = movement input, bit **0x20000**
  (17) = look input. With bit17 clear and no seeded weight the function zeroes its weight and
  returns, so the warp only runs while the player is *inputting* a stick direction.
- **Driver.** `mode == 1` (aiming) uses `player+0x4f40` = right-stick look angle in degrees.
  `mode == 0` uses `+0x4f40` when bit17 is set, otherwise `player+0x4e98` = left-stick move angle.
- **Weight** `camCtl+0x24`, mirrored to `player+0x3aa8`: `+dWeight` while below 1.0 and
  `−dWeight·0.5` while above, snapped to exactly `0x3f800000` on crossing; seeded to `0x40000000`
  (0.5) when `mode == 0 && bit0 && weight == 0` — that is "moving without aiming starts the warp at
  half strength". `FUN_00455770(index)` selects the input port: one branch multiplies the pitch term
  by the weight, the other does not (which port is which is not established here; Sweep 9 treats the
  same helper as part of the K/M probe).
- **Yaw.** Let `t(d) = ABS(ABS(ABS(d) − 90) − 90)` (triangular: 0 at `d = 0`, max 90 at `|d| = 90`,
  0 at `|d| = 180`). Rate `= t/90 · (mode==1 ? 60 : 30)°/s`, `sign = −sign(d)`, added to the yaw.
  So a look direction **perpendicular** to the facing gets the maximum extra yaw and a direction
  straight ahead or straight behind gets none.
- **Pitch.** `mode == 1` only applies it when `|d| > 90`, as `(|d| − 90)/90 · 60°/s · 2` added to
  elevation (clamped to `±DAT_0178e4f8`); `mode == 0` uses the same shape at `30°/s` and also
  triggers when bit17 is set (driver then `+0x4f40`, else `+0x4e98`). So "look stick mostly
  backward" becomes camera pitch, not yaw.
- **Read.** This is a *direction-keyed* assist, not a magnitude ramp: it converts off-axis stick
  angle into camera yaw and past-90° angle into pitch. For the pad it is what makes RE6's camera
  feel like it leans into a turn.
- **K/M gotcha.** The keyboard/mouse port feeds the same variable from the mouse *stroke*:
  `dirR = −atan2(mouseVec)·57.2958`, `powR = |mouseVec|` (Sweep 9). The warp therefore reads the
  **direction of the current mouse delta**, so a vertical stroke gets zero yaw assist and a
  diagonal stroke gets partial yaw plus pitch. Do not port this function to the viewer's mouse path
  as a fidelity improvement; it is a pad affordance.

### The five stance handlers — read (2026-11-11) **[C]**

All five are `0x80`-byte `LAB_` stubs with **byte-identical bodies**; only one immediate differs per
slot. Full body (the slot index arrives on the stack at `[ESP+8]`):

```
CALL 0x00590b00            ; slot index -> actor, null-check
CALL 0x00a4a5a0            ; ECX = actor: shared placement / pose-yaw helper
CALL 0x00a45d60            ; EAX = sanitized session index (below)
CALL 0x00590b00            ; actor again, via the sanitized index
jz/end                     ; guard: actor != 0 and byte[actor+0xf64] != 1
PUSH 0; CALL 0x00aa3f20    ; target pick, mode 0
[actor+0x4e8c] = EAX       ; aim target object
[actor+0x46b8] = <const>   ; this slot's aim action id
vtable[0xb8](0x2cb, 0, 0, -1, 0)
```

| slot | motion slot | callback | `+0x46b8` | action row |
|------|-------------|----------|-----------|------------|
| 0 | 5 | `0x00a9f020` | `0xbd` = 189 | `pl_act_cover_wall_peeping_loop` |
| 1 | 7 | `0x00a9f0a0` | `0x2a` = 42 | `pl_act_hand_type_change` |
| 2 | 7 | `0x00a9f120` | `0x2b` = 43 | `pl_act_hand_type_change` |
| 3 | 6 | `0x00a9f1a0` | `0x2e` = 46 | `pl_act_weapon_comn_quick_shot` |
| 4 | 4 | `0x00a9f220` | `0x2f` = 47 | `pl_act_weapon_comn_quick_shot` |

- `FUN_00a45d60(player)` = `-(byte[player+0x4e88] < 8) & byte[player+0x4e88]` — the sanitized session
  index (`+0x4e88`) used as the `FUN_00590b00` argument, 0 when out of range.
- `byte[actor+0xf64] == 1` skips the hand-off for an actor in that state (same gate as `FUN_00a9bb00`).
- `FUN_00aa3f20(ctrl, mode)` is the target picker: loop the 8 player slots (`FUN_00590f00` alive →
  `FUN_00590b00`), reject `vtable+0x140` "not targetable", cone test
  `FUN_00e506b0(self, target, *(FUN_00fa64d0()+4), π)`, keep the nearest by 3D distance. **Mode 0
  accepts only `dist² < 250000` = 5 m** (modes 2/3 use `1.225e7` / `40000`; modes 4/5 reweight by
  `(sqrt(dist²)+1000)²` / `4e6`). Returns the actor, or 0. So the aim target — and with it
  `player+0x4e8c` — is "nearest targetable actor within 5 m inside a 180° cone".

### `+0x46b8` is the aim action id

- `FUN_00a9f2a0`, `FUN_00a9bb00` and `FUN_00a79950` all `switch(player+0x46b8)`, then finish with
  `*(player+0x5190) = id` and `vtable+0xb8(id, 0, 0, -1, 0)` — the same call shape the five stubs
  use. `FUN_00a79950` first remaps the id by weapon slot `player+0x46d8` ∈ {1,2,3,4}:
  `0x1c`→`0xc`/`0xd`/`0xe`/`0xeb`/`0x126`, `0x21`→`0xe8`, `0x22`→`0xe4`,
  `0x10f`→`0x11a`/`0xf6`/`0x1f7`/`0xe6`/`0xec`, `0x111`→`0x246`/`0x245`, `0x112`→`0x170`/`0x123`.
- **Aim distance per stance.** `FUN_00a9f2a0` puts the aim point N cm along the aim yaw `+0x4ec0`
  from `+0x4eb0`, with **N = 113 for `0x2a`/`0x2b`/`0x2c` (rows 42/43) and N = 100 for `0x2e`,
  `0x2f` and `0xbd` (rows 46/47/189)**, and always writes the aim object's yaw
  `aimObj+0x3bb0 = player+0x4ec0 + π`. Ids `0x18`/`0x1a`/`0x27`/`0x5a`/`0x1e`/`0x20`/`0x24`/`0x5d`/`0x62`
  also call `FUN_00a9ec20(scratch, target, radius, angle)` with 1200/800/1500 cm and 180°/360°; the
  plain cases use a 500/1000 cm offset along the camera yaw. All five stance ids also set
  `FUN_00a45ec0(0x800000, 0)`.
- `player+0x4e8c` is a target *handle*, not a raw pointer: `FUN_00d9ad90` serializes it through
  `FUN_00521180(player+0x4e8c)` as a 2-byte id, beside `+0x4eb0` (aim point) and
  `+0x4ec0·32768/180` (aim yaw as a short).

### Status

`[C]` for the decompilation above; `[PARTIAL]` for meaning. Unread: `FUN_00a4a5a0` (the shared
placement helper the stubs call), `ctrl+0x3d64` (the cone parameter), the five second callbacks
(`0x00a98280`, `0x00a9eb00`, `0x00a81b20`, `0x00a90020`, `0x00a9b640`), and the stubs' literal
`0x2cb` first argument (715 is `em7600_act`, an enemy row, so it is not the action row — `+0x46b8`
already carries that). Viewer: the stances are upper-body **action hand-offs with a stance-specific
aim distance**, not pose/lower-body clips — `aim_locomotion()` (`play.rs:11809`) has no aim point,
target or action-id concept, so nothing here changes which aim clips play. The one cross-reference:
`+0x4e8c` now has a known producer (the 5 m / π-cone target pick), which matters for every viewer
branch documented as depending on it. `play.rs:8524` is still a plain rate integrator with a `.5`
aiming factor, and the prone leg clips were gated on yaw residual instead of look input (BI-028).

**2026-11-10 update:** BI-028 look-input gate (`prone_look_hold`, 4 frames) and 1° band now implemented in `play.rs`; the viewer line above ("prone leg clips gated on yaw residual") is stale for 427.

## Locomotion start/stop — the start-cancel gate `FUN_00a45a40` (2026-11-12) **[C] [IMPLEMENTED]**

**Status:** implemented in `re6_archive/examples/play.rs` (start clips can now be cancelled into the
stop pair inside their first 20 %; before this the viewer could not cancel a walk/run start at all and
cancelled a dash start at *any* frame). Test: `start_cancel_gate_matches_fun_00a45a40`.

### The clip decision is a function call, not table data

Action row 4 (`pl_act_walk`, tflags `0x0`) points at `FUN_00ab7590`, row 5 (`pl_act_walk`, tflags
`0x1`) at `FUN_00ab7620`, row 6 (`pl_act_run`) at **`0x0`** — run is a state, never requested on its
own — and row 1 (`pl_act_walk_to_wait`) at `0xab7550`, which is *inside* the shared evaluator block
rather than a function of its own. So the walk/run-start/stop choice never lived in
`ACTION_TABLE.md`: the evaluators only test "wants action N" bits in the input-intel block and then
call one of three requesters.

`byte[intel+0x484+idx]` is "player wants action `idx` this frame" (`docs/PLAYER_CONTROLLER.md:595`),
which decodes every test in this family: `+0x489` → action 5, `+0x48b` → action 7,
`+0x4aa` → action 0x26, `+0x4c1` → action 0x3d, `+0x727` → action 0x2a3.

- `FUN_00a47840(intel, index)` → `vtable+0xb8(1, 0, 0, -1, 0)` = request **row 1 `pl_act_walk_to_wait`**.
- `FUN_00a47920(intel, index)` → requests **row 5** (`pl_act_walk`, tflags `0x1`).
- `FUN_00a479b0(intel, index, int)` → requests **row 9** when the third argument is 0, **row 10** otherwise.

`vtable+0xb8(row, 0, 0, -1, 0)` is therefore "request this action row" — the same call the aim-pose
drivers make with a remapped `+0x46b8` id (`0x00a79950`), which closes the meaning of that vcall for
the whole family. (The five aim-stance stubs still pass the literal `0x2cb` there; that remains open.)

### `FUN_00a45a40(player)` — may this start be cancelled?

```
u = +0x5048                                  // locomotion phase byte
return u == 0
    || (u ∈ {1 walk-start, 6 run-start, 0xf dash-start}
        && +0xf58 ∉ {5 walk, 7 run_stop}
        && (+0x3fc / +0x404) * 100 < 20)      // first 20 % of the motion, `+0x3fc` = frame
```

`+0x3fc` is a motion frame counter (`docs/PLAYER_CONTROLLER.md:2761`). `+0x404` is read as the same
motion's length in frames — inferred from the pairing and the `< 20` threshold, not decompiled on its
own. If a later read contradicts it, the gate is one constant in the viewer (`START_CANCEL_PERCENT`).

So a release only cancels a start while the start clip is still inside its first 20 %; past that the
start latches and the release is absorbed by the one-shot. `+0xf58` is the current action id, so the
guard is "never cancel into `walk_to_wait` while already walking or already in `run_stop`.

### `FUN_00a45aa0(player)` — may this start be *held*?

```
return +0x5048 == 0
    || (+0x504c ∈ {4 walk_stop_release, 9 run_stop_release, 0x17 dash_stop}
        && progress >= 50 %)
```

`+0x504c` holds the same phase codes as `+0x5048`, and the three values are exactly the viewer's
`WALK_STOP_RELEASE` / `RUN_STOP_RELEASE` / `DASH_STOP`. Used by row 5's evaluator as
`if (FUN_00a45aa0() && FUN_00ab5a30(intel, player)) return;` — a stop-release past half its clip
lets a higher-priority request win before the walk request is re-issued. Not ported: the viewer has no
priority-request queue to reorder.

### Viewer

- `START_CANCEL_PERCENT = 20.0` and `start_cancel_allowed(phase, cursor, frames)`: the native test in
  phase terms, `LocomotionPhase` codes being the `+0x5048` byte. Only `1 | 6 | 0x0f` qualify — the
  turn starts `0x0a`/`0x0c` are **not** cancellable, matching the native set.
- `LocomotionPhase::wants_transition` no longer special-cases `DASH_START`; it now returns `false` for
  every start phase and the call site ORs in `start_cancel`. One gate, one place.
- The cancel plays the existing stop pair (`WALK_STOP_ROWS` by `look_quadrant`) rather than row 1:
  row 1's motion is still unbound in the viewer (no `walk_to_wait` block). Native would use that
  clip, so **the clip family is still a stand-in** — the gate (the timing rule) is native.

## Input gates: 0.3 zeroing vs 0.4 activation (2026-11-12) **[C] [IMPLEMENTED]**

`FUN_00d9bec0(float *axes, float *angle_deg, float *power)` decompiled today (raw analogue path,
upstream of both sticks):

```
x = clamp(axes[0], ±1); y = clamp(axes[1], ±1)
angle = -x * 57.295776                       // degrees; y never enters the angle
power = sqrt(x² + y² + axes[2]²)             // 3-component magnitude, clamped to ≤ 1
if (power <= 1 && power <= 0.3) { angle = 0; power = 0 }
```

So there are **two different numbers** and they are not interchangeable:

| number | source | what it does |
|---|---|---|
| **0.3** | hard-coded in `FUN_00d9bec0` | zeroes the axis angle *and* power — the only true dead zone |
| **0.4** | `cfg+0x154` (cPlParam default) | activation gate: `FUN_00ac1c00` rescales power with it (`run_power`) and sets the `+0x4e78` movement-live bits |

A stick between them (0.3 < power ≤ 0.4) therefore *has* power and *no* active bit. The run threshold
`cfg+0x64` = 0.7 applies to the **rescaled** power, so a raw stick must reach
`0.4 + 0.7·(0.95 − 0.4) ≈ .785` to run. `power` also includes the third axis, which the viewer's 2D
`deadzone_stick` does not.

### Viewer

- `Tuning::stick_dead_zone = 0.3` (was one merged `dead_zone = 0.4`): applied at every raw-axis site
  (`deadzone_stick`, `pad_stick_moved`, `look_angle` gate, the pad-macro power).
- `Tuning::stick_gate = 0.4`: the `cfg+0x154` consumer, passed to `run_power`/`stick_bits_4e78`, the
  get-up reselection and the walk-stop test. Splitting the two means a half-tilted pad now walks
  (native) instead of standing still, without moving any of the gate-driven bits.
- `Tuning::sprint_rate` 1.3 → **1.2** (`cfg+0xa8`): dash playback is native, dash speed ~509 cm/s.
- Test `native_stick_deadzone_filters_drift_and_keeps_threshold_input` now asserts both constants.
