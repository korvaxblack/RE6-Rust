# Enemy Weapon Attachment, Classification, and Locomotion Math (`BH6.exe`)

This document is the permanent, mathematically grounded specification for how Resident Evil 6 enemies hold weapons, how stage enemy loadouts are classified, and how enemies traverse stairs and crowds. Every address, struct offset, and constant below was verified directly against `../BH6.exe` (PE32 x86, image base `0x00400000`) and extracted MT Framework assets.

Use `scripts/audit_enemies.py` to audit any stage (`s1200`, `s1201`, `s1202`, …) before porting its enemies.

---

## 1. Mathematical Model of Enemy Weapon Attachment (`uEm1000`)

### 1.1 Native Code Path (`BH6.exe`)

| Function / Table | Address | Role |
|---|---|---|
| `uEm1000` mount table (`+0x3a74`) | `0x017497b0` | Array of `0x60`-byte rows terminated by `hi == -1` (installed in `uEm1000` ctor `0x006928db`). |
| `FUN_0094dd70(this, weapon_id)` | `0x0094dd70` | Linear search over `*(this + 0x3a74)` matching `(row[0] << 16) \| row[1] == weapon_id`. |
| `FUN_0094dca0(row, pos, rot, bone_id, mirror, owner)` | `0x0094dca0` | Instantiates weapon DTI `(row.lo \| 0x70000) << 8`, parents to `owner` at `bone_id` via `vt+0x44`, writes local translation `piVar2[0x14..0x16] = pos`, converts Euler radians `rot` via `FUN_00fa5880`, sets uniform scale `1.0`. |
| `FUN_00659440` / `FUN_00673580` | `0x00659440` / `0x00673580` | Calls `FUN_0094dd70`, applies left-hand mirroring when `*(owner + 0x3a68) != 0`, and attaches to right wrist **`bone_id = 8`** (left wrist **`0x0d = 13`**). |
| `FUN_00fa5880(this, euler_rad)` | `0x00fa5880` | Builds the local rotation matrix from Euler angles `(rx, ry, rz)` in **radians**. |

### 1.2 Row Struct Layout (`0x60` bytes at `0x017497b0 + i * 0x60`)

| Offset | Type | Meaning |
|---|---|---|
| `+0x00` | `i32` | `hi` (always `7` for `0x701xx`, `-1` sentinel ends the table) |
| `+0x04` | `i32` | `lo` (`weapon_id = (hi << 16) \| (lo & 0xffff)`) |
| `+0x10..+0x18` | `f32[3]` | Local translation $\mathbf{t} = (t_x, t_y, t_z)$ in centimeters relative to the wrist bone |
| `+0x20..+0x28` | `f32[3]` | Local Euler rotation $\mathbf{r} = (r_x, r_y, r_z)$ in **radians** |

### 1.3 Skeleton Coordinate Frame (`em1000.mod`)

In `em1000.mod` bind pose (right arm extends along $-X$):

- `idx 8` (`remap_id 7`): Right elbow (`local = [-26.4, 0, 0]`)
- `idx 9` (`remap_id 8`): **Right wrist** (`local = [-26.8, 0, 0]`) — **native attachment bone (`uVar3 = 8`)**
- `idx 10` (`remap_id 9`): Right weapon socket (`local = [0, 0, 0]`, identity in `em1000_gcca.lmt`)

In right-wrist local space (`idx 9`):
- **$-X$** points distally from the wrist through the palm and fingertips (the clenched fist center sits at $x \approx -10\text{ cm}$).
- **$-Y$** points into the palm (palm center at $y \approx -2\text{ to }-3\text{ cm}$).
- **$+Z$** points out the thumb side of the clenched fist.

Consequently, MT Framework enemy weapons follow two axis conventions:
1. **Firearms (`uWp1200`, `uWp1201`, `uWp1202`, `uWp1204`)**: barrel runs along **$-X$** (aligned with the pointing hand/forearm).
2. **One-handed melee blades/rods (`uWp1205`, `uWp1206`, `uWp1212`)**: handle/blade runs along **$+Z$** (perpendicular to the forearm, exiting the thumb side of the fist). Because `wp1206.mod` puts its grip wrap at $z \in [-33.1, -15.2]\text{ cm}$ and blade at $z \in [-15, +46.6]\text{ cm}$, the native mount offset $\mathbf{t} = (-10, -3, +24)\text{ cm}$ shifts the grip center ($z = -24\text{ cm}$) directly into the closed fist and projects the entire blade cleanly forward — without it, the blade skewers backward through the forearm.

### 1.4 Rotation Matrix & Left-Hand Mirror Equations

For `case 0` of `FUN_00fa5880` (row-vector DirectX convention $\mathbf{v}' = \mathbf{v} \mathbf{R}$, equivalent to Bevy column-vector $\mathbf{v}' = \mathbf{R}^T \mathbf{v}$):

$$\mathbf{R}_{\text{local}} = \mathbf{R}_x(r_x)\,\mathbf{R}_y(r_y)\,\mathbf{R}_z(r_z)$$

Specifically, for a pure Y rotation $(0, r_y, 0)$ (used by `uWp1205/1206/1207/1208`):
- $(0, 0, 1) \mapsto (\sin r_y, 0, \cos r_y)$, which matches Bevy `Quat::from_rotation_y(ry)` directly.

The world transform of an attached weapon is:

$$\mathbf{M}_{\text{weapon}}^{\text{world}} = \mathbf{M}_{\text{enemy}}^{\text{world}} \cdot \mathbf{M}_{\text{bone } 9}^{\text{model}}(t) \cdot \mathbf{T}(\mathbf{t}) \cdot \mathbf{R}_{\text{local}}(\mathbf{r})$$

When left-handed mirroring (`*(owner + 0x3a68) != 0`, `FUN_00659440`) is active, the parent bone switches from `8` (`idx 9`, right wrist) to `13` (`idx 15`, left wrist) and:

$$t_x' = -t_x, \qquad r_y' = -r_y, \qquad r_z' = \begin{cases} \pi & \text{if } r_z = 0 \\ -r_z & \text{otherwise} \end{cases}$$

### 1.5 Complete `uEm1000` Mount Table (`0x017497b0`)

| Row | `mWeaponId` | Class | Role | $\mathbf{t}$ (cm) | $\mathbf{r}$ (deg) | Native Bank 1 `.lmt` (inside `uWp*.arc`) |
|---:|---|---|---|---|---|---|
| 0 | `0x70100` | *(none)* | Unarmed / Brawler | `(  0.0,  0.0,  0.0)` | `( 0,  0,  0)` | `em1000_ghga.lmt` (Bank 2) |
| 1 | `0x70157` | `uWp1207` | Melee (Hatchet/Knife) | `( -7.5, -3.0, +9.0)` | `( 0, -7,  0)` | `em1000_gcca.lmt` |
| 2 | `0x70158` | `uWp1208` | Heavy Melee / Shield | `(-13.0, +3.0,  0.0)` | `( 0,+90,  0)` | `wp1208aca.lmt` |
| 3 | `0x70156` | `uWp1206` | **Sword / Machete** | `(-10.0, -3.0,+24.0)` | `( 0, -7,  0)` | `uWp1206/.../em1000_gcca.lmt` |
| 4 | `0x70155` | `uWp1205` | **Stun Rod** | `( -9.0, -2.0,+25.0)` | `( 0, -3,  0)` | `uWp1205/.../em1000_gcca.lmt` |
| 5 | `0x70101` | *(none)* | Unarmed variant | `(  0.0,  0.0,  0.0)` | `( 0,  0,  0)` | `em1000_ghga.lmt` (Bank 2) |
| 6 | `0x70150` | `uWp1200` | **SMG / Machine Pistol** | `(-10.5, -1.8, +7.5)` | `( 0,  0,  0)` | `uWp1200/.../em1000_ghga.lmt` |
| 7 | `0x70152` | `uWp1202` | **Assault Rifle / LMG** | `(  0.0, -2.0, +1.0)` | `( 0,  0,  0)` | `uWp1202/.../em1000_gmma.lmt` |
| 8 | `0x70151` | `uWp1201` | **Sniper Rifle** | `( -1.0, -2.0, +1.5)` | `( 0,  0,  0)` | `uWp1201/.../em1000_gsra.lmt` |
| 9 | `0x70154` | `uWp1204` | **Rocket Launcher (RPG)** | `( +3.5, -1.8,+10.5)` | `( 0,  0,  0)` | `uWp1204/.../em1000_grla.lmt` |
| 10–13 | `0x70179/7a/82/13` | Throwables | Grenades | `( -8.175,-2.087,+2.035)` | `(70,  0, 35)` | *(in-hand throw)* |

---

## 2. Native Motion Layering (`ghga` Lower + Bank 1 Upper)

In `cEm1000ActWalk` (`0x695a30`) and `cEm1000ActRun` (`0x696240`), unmutated `uEm1000` plays:
- **Layer 0 (lower body + bone-255 root motion)**: Bank 2 `em1000_ghga.lmt` (`0x200` Wait 111f, `0x202` Walk 67f, `0x204` Run 46f, `0x206` BackStep 65f).
- **Layer 1 (upper body + weapon pose)**: Bank 1 from the equipped weapon's `.arc` (`0x101/0x129` Wait 111f, `0x103` Walk 67f, `0x105` Run 46f, `0x107` BackStep 65f). Notice the frame counts match Bank 2 1:1.
- **Full-body melee attacks, combat roll, spot-alert, & firearm taunts (`zword`-verified `BH6.exe`):**
  - `cEm1000ActAtkOneHand` (`0x6a6260`): Bank 1 `em1000_gcca.lmt` slots `84` (141f) and `88` (151f) with `events0` hit flags `0x400`/`0xc00`, and blade taunt slot `114` (101f); `cEm1000ActAtkOneHandDash` (`0x6a6480`) uses `gcca` slot `98` (`0x162/0x163`).
  - `cEm1000ActRollF` (`0x699f80`), `RollL` (`0x69a080`), `RollR` (`0x69a410`): `ghga 16/17` (`0x210/0x211`, 106f + `gcca 17` blade upper), `ghga 18/19` (`0x212/0x213`, 86f), `ghga 20/21` (`0x214/0x215`, 86f) — triggered on nearby live grenades (`< 380 cm`) and agile aimed-at J'avo.
  - `cEm1000ActAtkOneHandGuard` (`0x6a6680`): `gcca 112/113` (81f) — blade J'avo guard stance deflecting frontal non-headshot/non-legshot gunfire (`×0.35` dmg, no stagger).
  - `cEm1000ActAtkMachineReload` (`0x6a8680`), `SniperReload` (`0x6aa1a0`), `RocketReload` (`0x6a9580`): `ghga 66+101` (SMG, 211f), `gmma 106/107` (AR, 266f), `gsra 100/101` (Sniper, 236f), `grla 100/101` (RPG, 261f) triggered after `mag_bursts` empties (`3/4/2/1`).
  - `cEm1000ActAtkMachineRunFire` (`0x6a84e0`): `ghga 4` lower + `ghga 95` (`0x25f`) upper — SMG Skirmisher run-and-gun 3-round burst (`340..760 cm`).
  - `cEm1000ActTurn` (`0x6977b0`, `ghga 8/9`) & `TurnL` (`0x697e80`, `ghga 58/59`) + per-weapon `9/59` upper overlays — 41f 180° quick-turns when flanked from behind (`|yaw_err| > 123°`).
  - `cEm1000ActDmgFlash` (`0x6baa20`), `DmgFire` (`0x6b9d60`), & directional knockdowns: `g00 132/133` (181f blinded stagger, Coup-de-Grâce eligible), `g00 126/127` (259f burning flail with DoT), `g00 86/87` front knockdown vs `g00 88/89` (`KnockdownBack`, 156f) rear knockdown.
  - `cEm1000ActFind` (`0x699340`): `ghga 52` (`0x234`, 31f) + per-weapon `53` (`ghga`/`gcca`/`gmma`/`gsra`/`grla`) — triggered when an unaware J'avo spots/hears the player from `Idle`.
  - `cEm1000ActIkakuMachine` (`0x6997e0`): native firearm intimidation taunts `ghga 116/117` (`0x274/0x275`, 341f) and `gmma 114/115` (51f for AR/LMG).
- **Native firearm aim-ready telegraph, shooting, gun-butt bash, & pitch tracking (`BH6.exe 0x6812a0`, `0x6822a0`, `0x683c00`, `0x6a8140`):**
  - `cEm1000ActAtkMachine` (`0x6812a0`, `0x70150` SMG): Bank 2 `em1000_ghga.lmt` `0x242/0x243` (`66/67`, aim-ready telegraph) → `0x254/0x255` (`84/85`, 40f SMG fire); close-quarters `cEm1000ActAtkGunBlow` (`0x6a8140`) uses `0x258/0x259` (`ghga 88/89`, 101f).
  - `cEm1000ActAtkMinimi` (`0x70152` AR/LMG): Bank 1 `em1000_gmma.lmt` (`1/3/5/7` upper locomotion merged over `ghga 0/2/4/6`, `66/67` aim-ready, `84/85` 40f AR fire, `88/89` 201f `GunBlow`).
  - `cEm1000ActAtkSniper` (`0x683c00`, `0x70151` Sniper): Bank 1 `em1000_gsra.lmt` (`1/3/5/7` upper locomotion, `ghga 66 + gsra 67` aim-ready, `84/85` 40f Sniper fire, `88/89` 146f `GunBlow`).
  - `cEm1000ActAtkRocket` (`0x6822a0`, `0x70154` RPG): Bank 1 `em1000_grla.lmt` (`1/3/5/7` shoulder-mounted RPG locomotion, `ghga 66 + grla 67` aim-ready, `84/85` 40f RPG fire, `88/89` 251f `GunBlow`).
  - All firearm shoot loops enter `EnemyAction::RangedAim` (`case 0..1` telegraph: `0.35s` SMG/AR, `0.65s` Sniper, `0.75s` RPG; cancels cleanly if LOS breaks or player rushes `< 220 cm`) before firing, and call `FUN_0094e120(&target_pos, &self_pos, pi/2)` to pitch the torso vertically (`play.rs` applies smoothed `aim_pitch` across spine `idx 1` + chest `idx 2` during both `RangedAim` and `RangedFire`).
- **Directional & leg-hit damage staggers (`BH6.exe 0x6b1010`, `0x6b1680`, `0x6b29f0`, `0x6b2cd0`):**
  - `cEm1000ActDmgHead` (`0x6b1010`): front `g00` `14/15` (198f), back `g00` `16/17` (138f, `DmgHeadBack`).
  - `cEm1000ActDmgBody` (`0x6b1680`): front `g00` `34/35` (158f), back `g00` `32/33` (201f, `DmgBodyBack`).
  - `cEm1000ActDmgLegL` (`0x6b29f0`): `g00` `22/23` (208f, `DmgLegL`); `cEm1000ActDmgLegR` (`0x6b2cd0`): `g00` `24/25` (183f, `DmgLegR`).

---

## 3. Stair Traversal (`cPosAdjust`) & Crowd Separation (`PRESS`)

### 3.1 `em1000.poa` (`em1000.UNK#35BDD173`) & `FUN_00e131e0`

- `mType = 0` (sphere), `mSoftRadius = 40.0 cm`, `mHeight = 180.0 cm`
- `mSlopeDegree = [30.0°, 30.0°]`, `mSlopeOffset = [10.0 cm, 10.0 cm]`
- `mFilter` (`+0x2fac`): `0x3fffffff` during normal locomotion; `0x3da7f3ff` during ledge drops (clears `0x400` edge barrier).

On a staircase of grade $g = \Delta y / \Delta x$ ($\cos\theta = 1/\sqrt{1+g^2}$, $\sin\theta = |g|\cos\theta$):
1. **3D stride conservation**: scale horizontal root motion by $\cos\theta$ so total 3D displacement $\Delta s = \Delta s_{xz}/\cos\theta$ equals the animation's authored stride without foot stretching.
2. **Step 3 `mbFit` ground snap**: a $40\text{ cm}$ sphere resting on a $35^\circ$ ramp sits at $y_{\text{center}} = y_{\text{ground}} + r/\cos\theta$, leaving $y_{\text{center}} - r$ floating by $+r(1/\cos\theta - 1) \approx +8.8\text{ cm}$. Casting straight down (`ground_within`) and settling $y \to y_{\text{ground}}$ eliminates stair floating; `recover_floor` prevents slipping under decks.
3. **`mSlopeOffset` pelvis sink**: lower `pose[0].translation.y` by $10.0 \cdot \min(1, \sin\theta / \sin 30^\circ)\text{ cm}$ on stairs so the trailing foot stays planted on the lower tread.

### 3.2 Crowd Separation (`em1000.hit` `PRESS`), 360° Encirclement, & Tactical Combat (`enemy_ai.rs`)

- `em1000.UNK#296BD0A6` Group `[0]` (`Comment = "PRESS"`, `Attribute = 4`): vertical capsule `Radius = 50.0`, `Ofs0 = (0, 40, 20)`, `Ofs1 = (0, 130, 20)`.
- To prevent ice-skating/sliding in crowds and give `uEm1000` J'avo authentic intelligent pack behavior:
  1. **Ally-aware steering (`enemy_chase`)**: enemies detect allies within `140 cm` in their forward cone (`dot > 0.45`), steer `target_yaw` smoothly around them (`±0.68 rad`), and yield pace (`Run → Walk → Idle`) when directly blocked (`< 72 cm`) or filing up/down stairs.
  2. **360° Angular Encirclement (`think_tactical`)**: non-token enemies inside the combat ring compute angular repulsion (`±0.85 rad`) from nearby allies around the player so packs fan out around flanks and rear instead of clumping on one side.
  3. **LOS-Gated Ranged Combat, Midrange Hold Band, & Weapon-Specific Bursts**: firearm J'avo (`0x70150` SMG 3-round burst, `0x70152` AR 3-round burst, `0x70151` Sniper heavy shot, `0x70154` RPG heavy shot) verify clear line-of-sight (`collision.wall_masked(..., BULLET_FILTER)`) before entering `RangedAim` → `RangedFire`, hold their `360..1150 * ring_scale` cm firing band between bursts (`BackStep` retreat at `220..360 cm`, `cEm1000ActAtkGunBlow` CQC `< 220 cm`), navigate around cover when blocked, fire with distance-attenuated gunshot SE (`audio.rs`) + brief barrel muzzle-flash point lights (`UtilityFlash(0.07)`), and trigger native player contact flinch (`ActionId(663)`), `buttobi` (`ActionId(581)`), or directional bullet-graze flinch.
  4. **Vulnerability Pressure, `Run` Bank, & Super-Armor Hit Recoil**: `EnemyAi::think_combat` suppresses idle `Taunt` pauses and sharpens token close-in (`185 cm` sprint threshold, `×0.75` stale-token handoff) while the player reloads, uses a utility, or is downed; chasing J'avo bank spine+chest (`±0.10 rad`) into `Run` turns and visibly flinch on super-armored bullet hits (`Enemy::hit_flinch`).
  4. **Combat Sidesteps (`StepL`/`StepR`), Kneel-Stun Finisher, Head Tracking, & Pack Rotation (`BH6.exe 0x73a240`):**
     - Aiming directly at a non-token J'avo (`±15°`, `210..720 cm`) triggers native lateral combat dodges (`cEm1000ActStepL` `ghga` clip `10` / `cEm1000ActStepR` `ghga` clip `12`) on a per-enemy cooldown (`evade_cd`), falling back to lateral flanking when on cooldown.
     - High-poise headshots (`poise >= 45%` of knockdown threshold) drop J'avo into native kneel-stun (`cEm1000ActDmgKneeDownFaceUp`, `g00` clip `76`), opening them up to a `×1.65` Coup-de-Grâce melee finisher bonus.
     - Mercenaries wave enemies spawn alerted (`ai.alert()`) so they immediately hunt the player; token holders sprint aggressively (`> 210 cm`), distant holders (`> 360 cm`) yield `AttackRights` quickly (`1.4 s` vs `3.2 s`) so closer pack members rotate in without stalling, `Taunt` cancels if rushed (`< 195 cm`), melee selects fast `Attack2` inside `125 cm` vs wider `Attack` lunge at `125..188 cm`, and 40% of melee swings peel off with `StepL`/`StepR`.
     - Flanking/circling/aiming J'avo apply smooth neck+head look-at (`em1000.mod` `idx 3` neck, `idx 4` head via `apply_head_look`) so they keep their gaze locked onto the player while strafing.
  5. **Tight hard-contact `PRESS` solver (`animate_enemies`)**: resolves only true body overlap (`< 72 cm`, clamped to `5.5 cm/frame`) *inside* `slide_sphere` so enemies never get shoved into walls or stair stringers.
  6. **Pace matching (`move_ratio`)**: damps locomotion playback rate (`0.35..1.0`) when blocked by an ally or wall so legs never moonwalk in place.

### 3.3 Native `uEm1000` Traversals, Ladders, & 3-Tier Anti-Stuck (`BH6.exe 0x65c3f0..0x65dd20`)

Every unmutated `uEm1000` traversal and map-interactable ladder clip lives in Bank 0 **`em1000_g00.lmt`** (mirrored for ladders in `uSm9000/.../em1000sm9000.lmt`):

| Native Class (`BH6.exe`) | Move VA | `em1000_g00.lmt` Slot | Frames | Authored Root Motion ($\Delta y, \Delta z$) | Viewer Trigger (`enemy_chase`) |
|---|---|---:|---:|---|---|
| `cEm1000ActUp1m` | `0x65c3f0` | `210` (`0x0d2/0x0d3`) | 91 | `+100.0 cm, +127.8 cm` | Rise `65..145 cm` (subway tracks → platform) |
| `cEm1000ActUp2m` | `0x65c8b0` | `214` (`0x0d6/0x0d7`) | 111 | `+200.0 cm, +128.9 cm` | Rise `145..240 cm` |
| `cEm1000ActUp3m` | `0x65cc40` | `216` (`0x0d8/0x0d9`) | 266 | `+299.9 cm, +115.3 cm` | Rise `240..345 cm` (platform → train roof) |
| `cEm1000ActDown1m` | `0x65cfb0` | `212` (`0x0d4/0x0d5`) | 91 | `-100.0 cm, +184.0 cm` | Drop `65..145 cm` (platform → tracks) |
| `cEm1000ActJumpDown` | `0x65d4a0` | `218` (`0x0da`) → `220` (`0x0dc`) | 171 / 51 | Freefall → land (`+30 cm`) | Drop `> 145 cm` (train roof / overpass → floor) |
| `cEm1000ActOver1m` | `0x65dd20` | `222` (`0x0de/0x0df`) | 101 | `+0.3 cm, +236.3 cm` | Low crate/barrier (`wall` @ +55 cm, clear @ +135 cm) |
| Ladder (`em1000sm9000`) | — | `230` → `244` loop → `248` | 69 / 43 / 139 | `+50` / `+50` / `+150, +126 cm` | `StageLadders` (`cSetInfoSmVLadder`) bottom within `95 cm` when target `> +150 cm` |

During authored traversals, `animate_enemies` applies 3D bone-255 root motion directly (bypassing `0x400` edge barriers, matching native `mFilter = 0x3da7f3ff`) and settles onto `collision.ground` at completion.

**3-Tier Subway Anti-Stuck Recovery (`enemy_chase`):**
1. **Tier 1 (`>= 0.7 s` wedged, `< 45 cm` progress while advancing):** Forces `NavMesh` repath + `0.65 s` tangential sidestep and enables blocked traversal probes (`Up1m..3m` / `Over1m`).
2. **Tier 2 (`>= 2.2 s` wedged):** Projects the enemy cleanly onto the nearest valid `NavMesh` polygon center (`nav.nearest_poly` + `collision.ground`) to escape subway train-bogie / pillar / railing pockets, then re-runs A*.
3. **Tier 3 (`>= 6.5 s` wedged & `> 900 cm` from player):** Releases `AttackRights` and recycles the enemy to a fresh valid `WaveDirector` spawn point near the player so Mercenaries waves never stall with a trapped J'avo.

---

## 4. Baseline Workflow for Porting Any Stage

Before implementing or debugging enemies on any stage (`s1200`, `s1201`, `s1202`, …):

1. **Audit the stage** from `BH6.exe` + `.lot` files:
   ```bash
   python3 scripts/audit_enemies.py --stage s1200 --mount-table
   ```
2. **Unpack every missing enemy & weapon `.arc`** reported with `extracted=NO` or `mod=N`:
   ```bash
   python3 tools/python/unpack_arc.py extracted_assets "tools/modding/Gibbed.MT/bin/projects/Dragon's Dogma/archive file types.cfg" ../nativePC/arc/DX9/<uWpXXXX>.arc
   ```
3. **Verify classification automatically** (no manual wave-hunting needed):
   - Unit test `enemy_weapon_tests::s1200_every_lot_weapon_id_is_classified_and_mounted` in `re6_archive/examples/play.rs` asserts every `mWeaponId` across all `s1200_em*.lot` files has an unpacked `.mod` and native `0x017497b0` mount offset.
   - Headless targeted-set visual check for any specific wave/weapon (e.g. `em00` swords, `em01` SMGs, `em10` RPGs, `em12` snipers/ARs):
     ```bash
     CHAR_ID=1 ENEMY_SET=em01 ENEMY_WAVES=0 SHOT=/tmp/t_s1200_em01_guns.png SHOT_FRAME=240 xvfb-run -a re6_archive/target/release/examples/play s1200
     ```
