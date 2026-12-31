# Game modes

> **Status:** [IMPLEMENTED] `game_mode.rs` implements the Mercenaries stage/start-data, wave-script loading, and exe-derived round rules used by the viewer; [STATIC ANALYSIS ONLY] exe-derived values not explicitly marked as implemented remain research.

Code: `re6_archive/src/game_mode.rs` (engine-agnostic — no Bevy; the frontend `examples/play.rs`
drives it). Strategy and ordering: `ROADMAP.md`.

```rust
pub enum GameMode { Mercenaries }               // campaign etc. later
GameMode::for_stage("s1200") == Some(Mercenaries) // s1200..=s1219
MercenariesStage::load(assets_root, "s1200")      // files + .stp starts + enemy sets + items + props + parsed fsm wave scripts
stage.spawn_point(i) -> ([x, y, z], yaw)          // rStartPos entry i (wraps), else derived
MercenariesRound { time_left, score, kills, combo, combo_timer, combo_bonus_pending, combo_bonus_timer } // tick / kill / kill_scored / add_time / apply_combo_bonus / is_over
```

## Mercenaries

Timed arcade survival on a standalone map: the player starts instantly on the map, kills waves for
score, extends the clock with time bonuses and combos. It is the MVP target because it needs one
map, one character, enemies and a clock — no cutscenes, story scripting or level streaming.

### Stage ids and packages (`nativePC/arc/DX9`)

| Ids | Packages | Content |
|-----|----------|---------|
| `s1200`–`s1209` | `sNNNN`, `sNNNNScr`, `sNNNNSoft`, `sNNNNEtc` | the 10 Mercenaries maps (full geometry) |
| `s1210`–`s1219` | `sNNNNSoft` only | alternate Soft layout sets on the same maps (no Scr/collision; not separate maps; mode **unconfirmed**) |
| `s13xx`–`s16xx` | Soft only | unknown (other modes?) |
| `Merce.arc` | — | Mercenaries UI (menu panels, portraits, `st00..09` stage thumbs — see `UI_SYSTEM.md` §4/§5) |

### Mercenaries appearance: the same archives, minus the campaign props (2026-10-28)

Mercenaries characters are the **`Usa` costume archives** (kit table `0x1797450` key `0x0000` =
Leon, `0x0001` = Helena; character/portrait table `0x1797302` maps costume key 0 → `LeonUsa` /
`HelenaUsa`, `Omake00..02` = the Merc alternates — see `WEAPONS.md` "Loadout"). No Merc stage arc
(`s1200*`–`s1219*`, `Merce*.arc`) carries a player `.mod`; the maps' own `pl0000`/`pl0100` copies
(in `s0207`) are byte-identical to the costume archives.

In game the Mercenary body is still the campaign `.mod`, but three campaign-only props are **not
drawn**, even though the front-end portrait (which uses the campaign pose/textures) still shows
them — this is why Helena's portrait has the green-jewelled necklace while her in-game model has
none:

| Character | Hidden | Where |
|---|---|---|
| Leon | comms **earpiece** | head `pl0003.mod` part id **6** (material slot 1, `pl0000_00_earLight`) |
| Leon | **undershirt** panel | body `pl0000.mod` material slot **2** (`pl0000_00shats`, the orange V under the jacket; hiding it reveals the bare chest the game shows) |
| Helena | **necklace** | body `pl0100.mod` material slots **0** and **6** (`pl0100_25_acs`, prims 0 and 39 at LOD0) |

No native "Mercenaries parts disp" flag was found: the `PartsDisp` bits (`+0x134`/`+0x138`, 0x80
entries) are set only for limbs/hands (`FUN_00876a30`, `FUN_00817400`, `FUN_007bc290`, …), and no
string/code path ties a costume to them. The viewer therefore hard-codes the table above:
`visible_meshes(..., hidden_parts, hidden_slots)` filters them when the stage is a Mercenaries map
and the costume is the `Usa` default (`MERC_HIDE=0` disables it for A/B captures). Test
`scene::tests::merc_hide_drops_necklace_and_earpiece`.

Map names per id are **not all confirmed**. `s1200` is a station/train map (models `kaisatu`
(ticket gate), `train`, `ustanak`; reuses `s0204` textures). **Urban Chaos content match: `s1202` is the
best-fit city-street Mercenaries map**: `s1202Scr.arc` contains street/market assets `mati_bill`, `yatai`,
`gaitou`, `sinngouki`, and reused road model `s0500_douuro`; the extracted `st02` thumbnail depicts a
neon city street. This strongly matches the requested map, but the official localized title-to-ID table
is not decoded, so this remains content-based identification. `s1201` instead has underground/rubble
assets (`s1201chika`, `s1201gareki`) and a mine-like lower spawn.

The `s1202`, `s1202Scr`, `s1202Soft`, and `s1202Etc` packages are unpacked under `extracted_assets/`.
`probe_stage s1202` loads 48 scenery models, 1 base layout, both collision files, 17 enemy sets and 8
starts. Viewer status (2026-10-19): `play.rs` draws all 48 world-space scenery models plus **94/94**
base-layout `cSetInfoInsModel` placements (416 mesh instances across 17 unique `uSM` models), honoring
`mOrder` rotation. To launch: `cargo run --release --features viewer --example play -- s1202` (set
`CHAR_ID=1` for Helena). Headless capture `/tmp/s1202-complete-static.png` visibly includes the city
storefronts, vehicles, road barriers, and street props; the prior rail/platform-only appearance was
because the `.lot`-placed set models were not being drawn.

**2026-10-19i correction — s1202 is the playable Urban Chaos map, and the "missing walls" were a material
bug.** s1202 has no `Demo`/`Stq` (cutscene) arcs; its Soft package carries the Mercenaries FSM, enemy sets,
time/combo bonuses and 8 starts, and it is the only s120N with a city street (per-ID contents:
1200 station/train, 1201 underground rubble, 1202 Lanshiang tram street, 1203 ice cave, 1204 carrier,
1206 Edonia s0301, 1207 rooftop/heliport, 1208 undersea, 1209 tank/pipes). The title list in
`mes_file_eng.gmd` is not in s120N order. Facades/road strips were invisible because their `.mrl` maps
use the infix role convention `s0023_BM-wall05` (`<set>_BM-<name>`, also `_NM-`, `_MM-`, `_NUKI-`) and
the viewer hid any slot without a recognized `_BM` (327 slots → 16 after the fix in
`re6_archive/src/mrl.rs::TexRef::has_suffix`). Checklist for a new stage: `grep -c "no _BM" /tmp/re6cap.log`
after a capture should be small (s1200: 3, s1201: 6). See AGENT_HANDOFF "Quirks & Pitfalls".

Name glossary for Lanshiang (s1202 / s0500 set) assets — romaji: `mati_bill` town building, `y-…bill`
coloured buildings (`hai` grey, `midori` green, `tya` brown, `kado` corner, `kousou` high-rise, `haikei`
background), `yatai` food stall, `gaitou` street lamp, `sinngouki` traffic light, `tyoutin` paper lantern,
`kanban` signboard, `koukoku` advert, `hasi`/`hasisaku` bridge/railing, `majan…` mahjong parlour,
`misekabe` shop wall, `reji` register, `syoumeimado` lit window, `douuro` road, `men` surface,
`rikkyou` overpass, `yakei` night skyline, `kibaco` wooden crate. Texture tags: `_BM` base colour, `_NM`
normal, `_MM` mask/specular, `_NUKI` cut-out (alpha) albedo, `_LM` lightmap (`Rm_*_LM`).

Collision assets were never absent: player collision is `s1202h_scr.sbc` (5,961 triangles), while
camera collision also includes `s1202h_eff.sbc` (47,101 triangles). The collision overlay aligns with
the street geometry, and all 8 `.stp` starts resolve to an `h_scr` floor within 0.11 cm. This verifies
asset loading and start-floor placement, **not** native gameplay parity; player wall/ground handling is
still the viewer's simplified collision controller. Mercenaries `Soft` gameplay layouts (enemy/item/
interactive `kNN` props) are parsed but not all instantiated as visible objects; wave scripts
(`fsm/*.fsm`) are parsed into `MercenariesStage::wave_scripts` via `fsm.rs` (execution/AI still pending).

Unpack (packages are gitignored under `extracted_assets/`):

```
python3 unpack_arc.py /tmp/merc re6_type_map.cfg <DX9>/s1200.arc <DX9>/s1200Scr.arc <DX9>/s1200Soft.arc <DX9>/s1200Etc.arc
mv /tmp/merc/* extracted_assets/
```

### Stage porting pipeline

| Data | File | Parser | Use |
|------|------|--------|-----|
| scenery geometry | `<id>Scr/data/stage/<id>/scr/**.mod` (+ `.mrl`, `.tex`) | `model.rs`, `mrl.rs`, `tex.rs` | world-space, drawn at identity |
| scenery placement | `<id>/data/stage/<id>/scr/<id>_m00.lot` | `lot.rs` (`LAYOUT_FORMAT.md`) | `uSM` props at transforms |
| player collision | `<id>h_scr.sbc` | `sbc.rs` → `collision.rs` | floor snap + wall slide |
| camera collision | all `<id>*.sbc` (`h_scr` + `h_eff`) | same | camera line of sight |
| enemy sets | `<id>Soft/soft/stage/<id>/<id>_emNN.lot` | `lot.rs` | `cSetInfoEmNNNN` spawn points per wave |
| pickups | `<id>_itNN.lot` | `lot.rs` | `cSetInfoItem` / `uItem` (name = item id, e.g. `uWp1093`, `uIt0300`) |
| interactive props | `<id>_kNN.lot` | `lot.rs` | cover, item boxes, time/combo bonus, ladders |
| wave script | `<id>Soft` fsm (`Attack_Control_0-20..121-150`, `EmSet1200`, `em_add_check`, `RankUp`, `SecretEnemy_Pop`) | `fsm.rs` | parsed into `MercenariesStage::wave_scripts`; execution/AI pending |

`StageFiles::discover` collects `scenery`, `layouts`, `collision`, `soft_layouts` and `fsm`;
`MercenariesStage::load` classifies `soft_layouts` by stem suffix (`em*` / `it*` / `k*`) and parses every `.fsm` into `wave_scripts`.

Probe: `cargo run --release --example probe_stage -- s1200`

```
scenery: 25 models, 0 failed, 240579 triangles, albedo resolved 298/330
layout s1200_m00.lot — 3 instances (sm1069)
collision s1200h_scr.sbc — 22 groups, 4470 tris (888 walkable), bounds [-7304,-200,-2525]..[4800,1600,4300]
collision s1200h_eff.sbc — 41 groups, 15345 tris (2040 walkable)
mercenaries s1200: 25 soft .lot, 18 enemy sets, 25 items, 35 props, 8 starts, spawn[0] ([2222, 100, 895], -1.83 rad)
  s1200_em00..em17  cSetInfoEm1000 × 2–15 each   (em06, em18, em19 absent)
  s1200_em20        cSetInfoEm4300 × 1            (boss / special — Em4300 unidentified)
  props: SmCover/uSmCover 19, SmWoodBox/uSm1078 6, SmTimeBonus/uSm5923 6,
         SmComboBonus/uSm5924 3, SmVLadder/uSm9000 1
```

### Player starts — `rStartPos` (`.stp`, type `0x671F21DA`) ✅

Starts are **not** in the stage packages (`.sce` = scene trigger zones, `.smh`/`UNK#15155F8A` =
`mHideArea` occlusion, `UNK#4B92D51A` = lights (see [STAGE_LIGHTING.md](STAGE_LIGHTING.md)), `.sdl` = model schedule). Found via exe strings
`rStartPos`, `cStartPos`, `mStartPosNo`, `mTempData.mBase.mStartPosIdx`,
`cFSMOrder::SYSTYPE_START_POS`; the type hash maps to extension `.stp`.

* **All stages' starts ship in one archive: `nativePC/arc/DX9/Stp.arc`** →
  `Stp/soft/stage/<id>/<id>.stp` (140 stages; `<id>hunt` variants for Agent Hunt). DLC maps
  (s13xx–s16xx) carry theirs in `sNNNNSoft.arc`.
* XFS `rStartPos` → `InfoList.mpArray[]` of `rStartPos::Info` (`0x6F5C7D88`):

| field | type | meaning |
|-------|------|---------|
| `Comment` | string | empty on s1200 |
| `Pos` | vec3 | feet position, cm — **0.11 cm above** the `h_scr` floor on every s1200 start |
| `Ang` | f32 | yaw, radians, same convention as `play.rs` (forward = (sin a, 0, cos a)) |
| `OfsPos[7]` / `OfsAng[7]` | vec3 / f32 | partner / co-op offsets relative to `Pos` |
| `CamAngElv[8]` / `CamAngDir[8]` | f32 | all `-174.51547` on s1200 = unset |
| `SceNo0`, `SceNo1`, `CamNo` | s32 | scene ids; `CamNo = -1` |

Code: `src/stp.rs` (`stp::parse -> Vec<StartPos>`, test `s1200_start_positions`),
`StageFiles.start_pos`, `MercenariesStage::spawn_point(i)`. Probe:
`cargo run --release --example probe_spawns -- [ids]` (default `s1200`–`s1219`; checks each
start against `h_scr` when the stage `.sbc` is unpacked):

```
s1200: 8 starts
  [0] pos [ 2221.7, 100.1,   895.3] yaw -104.6   floor 100.0 (+0.11)   ← platform, faces the tracks
  [1] pos [ -828.4, 400.1,  3514.8] yaw -165.4   floor 400.0 (+0.11)
  [2] pos [-4503.8, 100.1,  1551.3] yaw   94.5   floor 100.0 (+0.11)
  [3] pos [-2107.2, 100.1,  -834.8] yaw   91.2   floor 100.0 (+0.11)
  [4] pos [ 2769.3, 350.1, -2024.2] yaw    7.1   floor 350.0 (+0.11)
  [5] pos [  796.2, 600.1,  2597.5] yaw -177.2   floor 600.0 (+0.11)
  [6] pos [-1475.0, 700.1, -1023.0] yaw    3.3   floor 700.0 (+0.11)
  [7] pos [  676.8, 600.1,  -479.2] yaw  -73.8   floor 600.0 (+0.11)
s1201..s1209, s1210, s1212, s1213, s1215, s1217: 8 starts   s1211/14/16/18/19: 2 starts
```

`s1210` starts are identical to `s1200` (variant of the same map). The 8 entries are **per
character slot** (external research; not yet confirmed against `mStartPosIdx` in the exe):
`MercenariesStage::spawn_point(char_id)` returns entry `char_id` (wrapping; 2-entry maps carry
slots 0/1 only), names in `game_mode::MERCENARIES_CHARACTERS` = Leon, Helena, Chris, Piers, Jake,
Sherry, Ada, Agent (order after slot 2 assumed). `play.rs`: `CHAR_ID=<0-7>` (alias `START`).
Test: `game_mode::tests::character_slots_pick_stp_entries`.
Fallback if no `.stp`: the old derived spawn (nearest-to-centre open floor; `derived_spawn`).

### Round rules ✅ (exe)

Implemented in `MercenariesRound` from `FUN_00551180`, `FUN_0055cbf0`, `FUN_0055a610`,
`FUN_0055c110`, `FUN_00553470`, `FUN_00553590`, `FUN_0055d1f0` and `FUN_0055ce60`:

* **Start clock 120 s** solo/duo (`0x017972f8`/`0x017972fc` both 120.0f; mode `0x1e`/`0x50`).
* **Combo window 15 s** (`DAT_017984a8`, set by `FUN_00553470`). Native adds +2 s per active skill
  `0x3e` when the clock is ≤ 30 s (not modeled).
* **Kill score** is the base value added immediately (`FUN_0055c110`): 24-row table at
  `0x017984c0` keyed by enemy type + hit-category bits (`param_4` bit 0 required; popcount bits
  2..15 → 0/1/2), default 300; optional ×2 flag; cap 9,999,999. No direct per-kill combo
  multiplier in the formula.
* **Combo bonus** is a separate table at `0x0179858c` indexed by the current combo chain kill
  count and score-row `bonus_type` 0/1: `(min_kills → type0/type1)` = 1→0/0, 2→40/750, 3→100/1500,
  4→200/2250, 5→400/3000, 10→1000/6750, 20→1200/7500, 50→2000/10500, 100→6000/30000,
  150→60000/150000. It accumulates in pending `+0x4280` and is committed to score when the combo
  timer expires (`FUN_0055ce60`).
* **Combo-bonus pickup** (`FUN_005586e0`): duration `DAT_017984ac` = 30 s (+10 s skill `0x40`
  native). While active, each kill's combo bonus is floored at 1000 (`apply_combo_bonus`).
* **Time-up bonus**: `floor(remaining_s * 200 / 100) * 100` (`0x017986b4` = 200; No Mercy uses
  `0x017987a8` = 300); native adds `rng % 9 + 1` (`time_bonus()` implements the deterministic part).
* Native also ends the round early when `+0xa34 >= 150` (Merc) / 300 (No Mercy) (`FUN_00552c10`) so
  the remaining-time bonus is awarded (**implemented** in `MercenariesRound::KILL_QUOTA` / `cleared`).
  No scoring after time-up; time-up commits any remaining `combo_bonus_pending` into `score`
  (`FUN_0055afd0`), and `MercenariesRank` implements the `0x017987ac` solo/duo rank thresholds and
  `0x0179880c` skill-point awards.

Tests: `game_mode::tests::{stage_ids_map_to_mercenaries, kill_quota_clears_round_and_awards_time_and_combo_bonus,
rank_thresholds_skill_points_and_time_up_combo_commit, s1200_loads_wave_scripts,
character_slots_pick_stp_entries, s1200_pickups_cover_time_combo_and_items,
s1200_enemy_sets_parse_placements, round_combo_and_clock, combo_bonus_buff_floor_and_tiers}`.

### Results: score cap, rank thresholds, bonus pickups ✅ (exe)

`FUN_0055afd0` (Mercenaries round result, `param_1` = mode/session object):

* Final score `+0x4284` (u32) += pending `+0x3fdc`, **capped at 9,999,999**.
* Solo vs duo row: duo when mode `+0xac` is `0x1e` or `0x50` and `+0x3e48 != 0`. `0x50` also
  selects alternate tables (`0x179739c` vs `0x1797304`, counts `0x1797448`/`0x1797444`).
* Rank = first index whose threshold `≤ score` in `int[6]` rows at `0x017987ac` (stride 0x18);
  index stored at `+0x4288` (0 = SS … 5 = D):

| row | SS | S | A | B | C | D |
|-----|----|---|---|---|---|---|
| 0 solo | 140000 | 100000 | 80000 | 60000 | 40000 | 0 |
| 1 duo | 220000 | 180000 | 120000 | 90000 | 60000 | 0 |
| 2 (not reached by this function) | 150000 | 100000 | 70000 | 50000 | 30000 | 0 |
| 3 (not reached by this function) | 170000 | 120000 | 90000 | 60000 | 40000 | 0 |

* Per-rank award `int[6]` at `0x0179880c` = 5000, 3000, 1500, 1000, 600, 200 → `+0x428c`
  (probably skill points; meaning not confirmed).
* It walks all units (`DAT_017d0518` list) for `uSmTimeBonus` (DTI `0x01801bf0`) and
  `uSmComboBonus` (DTI `0x017f164c`). If at least one exists and every one returns false from
  `vt+0x15c` (presumably "still available", so all were used), it fires event `0x22` (time) / `0x24`
  (combo) via `FUN_0056a780(player, id)`. These are probably the use-all-bonuses awards.
* Best scores are written per stage/character into save data (`DAT_017cf49c + 0x2108 + slot*0xfdd8`).

Bonus pickups (`_kNN.lot`):

* `cSetInfoSmTimeBonus` (DTI size 0xc0) adds one property, **`mBonus` f32 at +0xb0 = seconds**
  (prop func `FUN_00e3ab20`). Its apply override `FUN_00e3abd0` copies it to `uSmTimeBonus+0x3070`.
  s1200 `k05`: 6 "Time UP" pickups, three at **60 s** and three at **90 s**.
* `cSetInfoSmComboBonus` (DTI size 0xb0 = bare cSetInfo) has **no parameters**. 3 "Combo UP"
  on s1200 `k06`; effect is hard-coded in `FUN_005586e0`/`FUN_00553400`: 30 s buff, kill combo
  bonus floored at 1000, separate timer at `+0x4278`.
* Correction: the strings `init act` / `rest time` / `spark time` next to
  `cSetInfoSmComboBonus` belong to **`cSetInfoSmCondenser`** (`FUN_00e32390`, offsets 0xb0–0xb8,
  class size 0xc0).

In `play.rs`, Mercenaries ids start a round (`Round` resource, ticked each frame) and the HUD
shows `MERCENARIES time m:ss score combo` (`— TIME UP` at zero; combo buff/pending shown when active).
`play.rs` spawns the stage's `cSetInfoSmTimeBonus`/`cSetInfoSmComboBonus` effects, wood boxes
(`uSm1078`) and item models (`cSetInfoItem` static proxy models); walking over a time/combo pickup
applies `add_time(mBonus)` / `apply_combo_bonus()` and removes it. Item pickups are visual only until
the inventory/equipment pickup path exists.

Enemy sets (`emNN.lot`, `cSetInfoEm*`) are exposed by `MercenariesStage::enemies()` and `play.rs`
spawns every placement by default (`ENEMY_SET=emNN` restricts to one set) with the unpacked
`uEm1000` skinned model (idle bind pose). While the native wave driver is unwired, four extra Em1000
spawn around the player start so they are visible immediately (`ENEMY_DEMO=0` disables). A temporary
straight-line `enemy_chase` system walks roots toward the player with collision/wall sliding and
floor snapping. `gunfire.rs` ray-sphere tests enemy bodies and applies placeholder body damage;
death despawns the model and calls `MercenariesRound::kill_scored(base, bonus_type)` so score/kills/
combo update in the HUD (`ENEMY_SET=none` disables enemies). Enemy motion banks, FSM wave execution
and real AI are still missing. `examples/probe_fsm.rs <file.fsm>` dumps parsed node/process graphs.

### Open

* Map id → name table; confirm slot order 3–7 of the start table; FSM execution semantics/AI
  (parsing is done); native end-of-round kill-quota trigger (`+0xa34` ≥ 150/300) and rng roll for
  time-up bonus; meaning of rank-award table and rank rows 2/3.
* Enemy motion/AI: play `uEm1000Base` idle/chase/attack/death banks, execute `EmSet1200` `EnemyAdd`
  waves, and replace the placeholder 350/700 body damage with the native hit tables.
* `s1210`–`s1219` meaning.
