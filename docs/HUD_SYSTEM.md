# Resident Evil 6 In-Game HUD System (`uIdLife0v`, `uIdArmSelector0v`, `uIdWpSlot0v`)

Status: **Implemented & headlessly verified in `re6_archive/examples/play_fx/hud.rs` (Pass 35 — 100% authored `.mod` primitives, additive holographic glow/glass/frames, bullet-strip ammo bar, per-campaign `vital_00..03` / `itslot_00..03`)**.  
Companion docs: [`UI_SYSTEM.md`](UI_SYSTEM.md) (front-end menus & engine baseline), [`AUDIO_SYSTEM.md`](AUDIO_SYSTEM.md) (player/enemy/UI SE).

---

## 1. Per-Character HUD Archives (`Gadget00..03.arc`)

In `BH6.exe`, `FUN_0054f9f0(scenario, playerSlot)` selects one of four campaign HUD variants (plus `Gadget04` for Agent Hunt). Each archive unpacks under `extracted_assets/Gadget0N/Gadget0N/data/id/cockpit/`:

| Variant | Archive | Characters (`CHAR_ID`) | Emblem / Atlas (`1024×256`) | Cockpit Models | Accent Style |
|---|---|---|---|---|---|
| 0 | `Gadget00.arc` | Leon (`0`), Helena (`1`) | `agent00_BM_NOMIP.tex` | `vital_00`, `itslot_00`, `os_360_00` | Glass smartphone, ice-blue/cyan |
| 1 | `Gadget01.arc` | Chris (`2`), Piers (`3`) | `bsaa_BM_NOMIP.tex` | `vital_01`, `itslot_01`, `os_360_01` | Tactical BSAA crest, emerald green |
| 2 | `Gadget02.arc` | Jake (`4`), Sherry (`5`) | `jake_BM_NOMIP.tex` | `vital_02`, `itslot_02`, `os_360_02` | Rugged industrial LED bars, amber/gold |
| 3 | `Gadget03.arc` | Ada (`6`, `7`) | `neo_BM_NOMIP.tex` | `vital_03`, `itslot_03`, `os_360_03` | Neo-Umbrella holographic cube, crimson/cyan |

Shared cockpit atlases shipped inside every `Gadget0N.arc`:
- `itemicon_BM_NOMIP.tex` (`1024×1024`, 10×10 grid of `102.4 px` cells — weapons, ammo, herbs, grenades, First Aid Spray `cell 71`).
- `etcicon_BM_NOMIP.tex` (`512×512` — bullet strips per weapon caliber, fire-mode badges, Y/Triangle ammo-swap prompt).
- `menuicon_360_BM_NOMIP.tex` (`512×512` — PDA/options icons for `uIdGadget0v` / `os_360_0v`).
- `sound/se/sys/id/snd_id_gj00.{srq,spc}` & `snd_id_cmn.spc` — native UI cursor, axis-switch, heal, and error sound effects.

---

## 2. Exact MRL Material-to-Texture Bindings (`.mod` + `.mrl`)

MT Framework HUD `.mod` meshes have **0 bones** (`bones = 0`). Each primitive's `id` is a UI part driven by `uIdCBase` slot helpers (`0x97c0b0` vis, `0x97c1e0` pos, `0x97c320` scale, `0x97c360` color, `0x97c540` UV offset, `0x97c7a0` digit renderer).

**Important MRL rule:** `prim.material` indexes `model.material_ids[p.material]`, which matches `mrl.materials[k].id` **by hash** (not linear index!).

### `vital_00.mod` (53 prims) + `vital_00.mrl`
| Mod slot | MRL texture | Key primitive IDs |
|---|---|---|
| `0, 1, 3` | `agent00_BM_NOMIP.tex` | `0..7, 9` cell-phone bezel/glass/status bar, `10/11` health blocks (`x=[-49.3,-34.8]`, pitch `12.8`), `15/16` health glow, `40/42/43` stamina segments (`pitch 9.7`), `30` herb tablet count digit, `31` herb leaf icon, `55` reserve ammo digit (`x=[42.7,48.0]`, step `-5.6`), `61/69` weapon icon frame/highlight, `70..72` `RB` prompt badge |
| `2` | `etcicon_BM_NOMIP.tex` | `57` bullet-strip loaded rounds, `58` bullet-strip empty capacity, `67` bullet-strip backing (`x=[-48.1,24.0], y=[34.4,41.8]`, base UV `u=[0.5034,1.0]`), `73, 76..78` fire-mode/ammo-type badges |
| `4` | `itemicon_BM_NOMIP.tex` | `74` authored 3D weapon icon (`x=[29.8,49.6], y=[27.8,47.6]`, base UV `[0..0.1]`) |

### `itslot_00.mod` (44 prims) + `itslot_00.mrl`
| Mod slot | MRL shader / texture | Key primitive IDs |
|---|---|---|
| `0` | `b8139196` → `itemicon_BM_NOMIP.tex` | `1, 31` weapon/item icon quads |
| `1` | `a967c199` → `agent00_BM_NOMIP.tex` *(via hash `0x8889648f`)* | `21..24` horizontal cross rails, `25..28` vertical cross rails, `4` center selection reticle, `2, 3` count digits, `30, 32..34, 60` glow/frames |
| `2` | `b8139196` → `etcicon_BM_NOMIP.tex` | `15, 16, 17, 53` ammo/mode badges |
| `3, 4` | `b8139196` → `agent00_BM_NOMIP.tex` | `0, 14, 41, 44, 52, 61, 62` outer cross accents |

---

## 3. Native `BH6.exe` Math & State Machines

### `uIdLife00` (`vt 0x0159b020`, `move 0x009b26a0`, `draw 0x009b25e0`)
- **3D placement (`0x009b16b0`)**: single-player `[0]` table `0x0175ac00` = `(140, -121, -310)`, rotation `0x0175ac40` = `(-1.1519, -1.0996, 0.6632)` rad, plus camera-delta hologram sway (`0x009afe20`).
- **Health (`0x009b2030`)**: 6 blocks (`150` native HP/block = `900` max; `25` HP/block = `150` max in viewer), X pitch `12.8` (`0x0159b0c8`), smooth partial-block UV x-wipe `(1.0 - fill) * 0.0625` (`0x015998a4`).
- **Stamina (`0x009b18e0`)**: 6 segments, X pitch `9.7` (`0x0159b0b8`), smooth UV x-wipe `(1.0 - fill) * 0.041016` (`0x0159b0bc`).
- **Bullet-strip ammo bar (`0x009b2330`, `0x009af9b0`)**: `prim 58` (empty magazine capacity) and `prim 57` (loaded rounds) sample `etcicon_BM_NOMIP.tex` (`512×512`, rows spaced every `25/512`). Base UV starts in the empty right half `u=[0.5034, 1.0]`; shifting `u` negatively by `count * u_step` reveals `count` shells/bullets (`-14/512` row 0 handgun, `-7/512` row 1 SMG, `-12/512` row 2 AR, `-32/512` row 5 shotgun, `-37/512` row 6 magnum, `-25/512` row 9 sniper, `-43/512` row 10 grenade launcher).
- **Digits (`0x0097c7a0`)**: `agent00_BM_NOMIP.tex` top row, glyph `0` blank, `1..10` = `'0'..'9'`, `11` = `'∞'`, UV x-step `36 / 1024 = 0.03515625` (`0x015987c0`). Authored primitives: `prim 55` (reserve ammo, right-aligned under weapon icon), `prim 30` (herb tablet count).
- **Herb Tablets (`0x009b1e90`)**: Authored `prim 31` (leaf icon), `prim 70` (`RB` prompt badge), and `prim 30` (2-digit count) at the upper-right of `uIdLife00` (NOT on the D-pad cross). Consumed with `RB` (`GamepadButton::RightTrigger`) or `H` to heal `+25 HP` (1 block).

### `uIdArmSelector00` (`vt 0x01598740`, `move 0x0096e800`, `draw 0x0096e6f0`)
- **3D placement (`0x0096d6f0`)**: `[0x01767d40]` = `(-18, 27, -265)`, rotation `[0x01767d80]` = `(-0.2443, -0.3142, 0.0349)` rad.
- **Horizontal arm (`axis = 0`, `0x0096d140` slots `0..6`)**: Player's equipped weapons (`Picador`, `Hydra`, `Grenade Launcher`, etc.), X pitch `23.5` (`0x015a71ac`).
- **Vertical arm (`axis = 1`, `0x0096d140` slots `8..12`)**: Sub-weapons & recovery (`Hand Grenade` cell `27`, `Flash Grenade` cell `28`, `Incendiary Grenade` cell `29`, `First Aid Spray` cell `71`), Y pitch `23.5` (`0x015a71d0`).
- **D-pad state machine (`0x0096cf00`, `0x0096d330`)**:
  - First press on the inactive axis switches `active_axis` (`axis_switch = 4.0/s`, `0.25 s` cross-fade) without skipping an item.
  - Subsequent presses on the active axis cycle `-1` / `+1` with `scroll` decaying at `5.0/s` (`0x0150dbac`, `0.20 s`).
  - Inactive arm dims by `70%` and shifts Z by `-2.0` (`0x0151870c`, `0x00970200`).
  - Selected center icon scales to `1.3 - 0.3|scroll|`, lifts `y += (1 - |scroll|) * 6`, and pulses white↔orange (`0xffff7d00`).
  - Holds for `1.0 s` (`+0x24c`), then fades out at `9.0/s` (`0x01515584`, `0.111 s`).

### `uIdWpSlot00` (`vt 0x015a71f8`, `move 0x00a2b0f0`, `logic 0x00a266ef`)
- Full pause-free inventory/combine/discard overlay opened with `Y`/Triangle (`mask 0x1000`, SE `0x32` open / `0x33` close). Deferred for a future pass.

---

## 4. Bevy Viewer Implementation Notes (`play_fx/hud.rs`)

- **Overlay Camera**: Dedicated `Camera3d` with `RenderLayers::layer(1)`, `Camera { order: 1, hdr: true, clear_color: ClearColorConfig::None }`, `Tonemapping::None`, and `IsDefaultUiCamera` (sharing the HDR target with the main camera and preventing double-drawn 2D UI).
- **0-bone `.mod` meshes**: Strips `Mesh::ATTRIBUTE_JOINT_INDEX` and `Mesh::ATTRIBUTE_JOINT_WEIGHT` before uploading so Bevy binds the unskinned PBR pipeline instead of `skinned_motion_mesh_layout`.
- **Additive holographic layering**: Dark glass/chassis primitives (`prim 0, 1, 4, 9, 67`) render with `AlphaMode::Blend`, while luminous bezel trims, glass grid/scanlines, glow halos, parallax back-pads (`prim 2, 3, 5..7, 11, 15..18, 22, 35, 36, 43, 61, 65, 69, 71, 80, 90` on `vital_0N`; `prim 4, 21..28, 30, 60..62` on `itslot_0N`) render with `AlphaMode::Add` for authentic RE6 holographic depth.
- **Zero-alloc UV shifts**: Health drain, stamina drain, weapon/item icon cells, bullet-strip ammo bars, and digit glyphs all update `StandardMaterial::uv_transform` in-place every frame.
