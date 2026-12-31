# RE6 UI system — engine baseline (Sweep 101)

Status: **[STATIC ANALYSIS ONLY]** for front-end menus (`uIdMenu`); **in-game 3D HUD (`uIdLife00` + `uIdArmSelector00`, `Gadget00..03`) is [IMPLEMENTED] in `re6_archive/examples/play_fx/hud.rs` — see [`HUD_SYSTEM.md`](HUD_SYSTEM.md)**. Evidence tags: **[C]** = read directly from code/data (disasm, decompile, XFS parse),
**[P]** = plausible inference, not yet confirmed, **[T]** = observed in a live gdb trace
(`scripts/run_trace.sh`, see §11). All addresses are BH6.exe VAs (image base 0x00400000). Tooling for
re-deriving every table below lives in `scripts/ui_re/` (§9).

**Sweep 107** ran the trace: the **front-end page map is confirmed live** (§11) — row labels, row →
handler pairing, and the page each row leaves in `uIdMenu+0x220`: `0x01` PLAY GAME, `0x29` GRAPHIC
SETTINGS, `0x0c` OPTIONS, `−1` CREDITS/RECORDS, `0x12` SPECIAL FEATURES, `0x2a` QUIT, and STEAM STORE
is a greyed row that never dispatches. It also killed the `[P]` "row 1 = SKILLS" guess (the row is
**DOG TAGS**) and corrected `0x29`–`0x2c` from "OPTIONS sub-pages" to "main-menu sibling screens".
The scheduled second pass (Sweep 108: sub-screen pages — GRAPHIC SETTINGS rows, OPTIONS sub-screens,
DOG TAGS, EXTRA CONTENT) is **POSTPONED per user request (2026-10-27)**; the sweep is wired and
validated, status in §8.8 / §11.

**Sweep 106** closed the page map: **vtable slot 5 = the screen's "enter" method = the `setMenuPage`
caller**, so the 96 static call sites of `0x00560460` resolve directly to `uIdStartUpNN` /
`uIdOptionNN` class names (§10.1). Same sweep decoded the **sId menu-mode state machine** (§10.2),
found the **main-menu row → action jump table** `0x00d293d4` (§4) and closed the text-pool lifetime
(header = slot count `n`, records are one block freed by record 0's dtor — §10.4). Runtime confirmation
of the row map is pre-wired as `scripts/run_trace.sh rowmap` (Sweep 106 in `scripts/sweeps.py`).

**Sweep 103** closed the text pipeline (the `SetMessageSource` allocator, the full 0xa0 record, and the
per-class resource roots incl. the `extra`/`extra_dlc` switch) — see `UI_TEXT_MODEL.md` §8.

**Sweep 102** decoded the text/menu-item layer (how a label becomes a quad, the `.gmd` message
format, the row model, the cursor effect, the asset slot map) — see **[`UI_TEXT_MODEL.md`](UI_TEXT_MODEL.md)**.
It answers §8 #1 (partly), #2 and #3 below.

Goal this doc serves: a 1:1 but easily modifiable port of the native front end + in-game HUD.
Next milestone (not started): **PLAY GAME → EXTRA CONTENT → MERCENARIES / NO MERCY → stage select →
character select → launch**. §4 is the full native path for that milestone.

---

## 1. Architecture in one paragraph

RE6 does **not** use MT Framework's rGUI for menus/HUD (only `Core.arc` ships `.gui`/`.gfd`, for
the font filter and message window). Every screen is an **"Id" unit**: a `uIdBase`-derived MT unit
(`uIdBase` 0x160 bytes, DTI 0x017e517c; `uIdCBase` 0x220, ctor 0x0097d330, vt 0x01598db8) that owns

* a **UI mesh** `data\id\…\<name>.mod` (+ `.mrl`, `_BM_NOMIP.tex` atlases). The **bones of the mod are
  the UI parts**; prims are the quads/strips that draw them. (`menu360.mod`: 311 parts / 18 prims;
  `extra360.mod` 85 / 41; `merce.mod` 24 / 2; `title.mod` 9 / 1.) Header: u16@8 = part count,
  u16@10 = prim count. [C]
* an **rIdAnim** `soft\id\…\<name>` (ext hash `0x3B5C7FD3` = `~crc32("rIdAnim") & 0x7fffffff`), an
  XFS v15 blob that already parses with `re6_archive/src/xfs.rs` (`probe_xfs`). [C]

`rIdAnim` tree [C]: `mQuality`, `mAnimArray{ mpArray[N] cIdAnim }`; `cIdAnim` (0x7AF5E8A9) =
`mMaxFrame, mIsLoop, mLoopFrame, mAnimFlag, mOfstFlag, mValidFrameFlag` + key arrays
`mAnimDisp / mAnimPos / mAnimRot / mAnimScale / mAnimColor / mAnimAlpha / mAnimUV`. Key classes:
`cIdAnimVector3` 0x6FD31ECA `{frame,x,y,z,ease}`, `cIdAnimColor` 0x69962487 `{frame,r,g,b,ease}`,
`cIdAnimAlpha` 0x5F205504 `{frame,a,ease}`, `cIdAnimUV` 0x14D04ACF, `cIdAnimDisp`. Example:
`menu.rIdAnim` = 18 anims; anim 0 = 20 frames, scale.x 0→7.5→0, colour white→(0,117,255), alpha
0→255→0 (cursor flash). Which anim index drives which part is chosen by code (per-unit tables, not
yet decoded — §8).

**Logic vs visual split** [C]: the *logic* screens (`uIdStartUpNN`, `uIdOptionNN`, …) hold cursor,
item counts, and results; the *visual* is one long-lived **`uIdMenu`** (0x4f0, ctor 0x009c2700,
vt 0x0159ca58) owned by **`sId`** (Id manager singleton, `DAT_017cf478`, size 0x4620, ctor
0x0055feb0). Logic screens talk to it only through sId thunks (§3). A port can therefore keep a
pure-data menu state machine (like `front_end.rs::advance`) and a separate renderer.

Path language: exe strings say `jpn`; runtime substitutes the language dir (`eng`, `fre`, …) and
loads `<Arc>_<lang>.arc`. [C]

## 2. Global singletons used by UI

| Global | Class | Notes |
|---|---|---|
| `DAT_017cf454` | sGameMan (0x4934, ctor 0x005593b0) | all menu selections land here (§4 table) |
| `DAT_017cf478` | sId | `+0x4550` = uIdMenu*, `+0x459c` fade/transition state, `+0x45b0/+0x45b4` fade units |
| `DAT_017cf49c` | sInfoMan (0x4eca0) | per-player stride 0xfdd8, cur idx `+0x20`; stage-unlock bits `[p+0x9a8]` |
| `DAT_017d0564` | sBioStorage (vt 0x01520f28) | rich presence `setRichPresenceState` 0x00598ec0. **Correction to Sweep 96:** vt 0x01520f28 is sBioStorage, not a menu object |
| `DAT_01877840` | (save/profile obj) | `FUN_00529830(slot<8, char)` → byte `[this+0xbe0+slot]` = character per player slot |
| `DAT_0186e5f4` | unit manager | add unit: `FUN_00f13790(line, unit, 0, 0)`; UI uses move line **0x12** (HUD dir: 0x13) |
| `DAT_0186e974` | input/mouse | `FUN_00f48fb0()` = mouse active → hit-test path |

Unit lifecycle [C]: spawn = `FUN_<class>(size, 0x10)` alloc + ctor; `unit+0x10 |= 0x2000` then
`FUN_00f13790(0x12, unit)`; kill = `unit+0x10 &= ~0x2000; vtbl[0x3c]()`. Result protocol of every
logic screen: byte `+0x42` = done, `+0x41` = cancelled (back), `+0x43` = abort (→ -2).
Drivers map that to `1 / -1 / -2`.

## 3. Logic-screen ↔ uIdMenu protocol [C]

Called from a screen's enter (vt slot 5) / move:

| sId thunk | → uIdMenu | Effect |
|---|---|---|
| `0x00560460(page, -1)` setMenuPage | `0x009bfce0` setPage | selects page layout + 3D scene (below) |
| `0x0055f240(n)` | `0x009c01d0` | item count `+0x228` (clamped < 0xd), dirty `+0x235=1` |
| `0x0055f2a0(idx, flag)` | `0x009c0270` | cursor `+0x22c`, prev `+0x230`, changed `+0x234`; resets anim timers `+0x39c/+0x484` |
| `0x0055f390()` | `0x009b9ac0` | mouse hit-test → item idx or -1 |
| `0x0055f560(-1, 9)` / `0x0055f640` / `0x0055fbb0` / `0x0055fc80` | — | sId fade / transition (`+0x459c` state; 0x55fbb0 maps state → mode 0x1e/0x32/…) |

Common uIdBase input helpers used by every screen move: `0x973c30(0)`, `0x973c60(0)` (stick/dpad),
`0x974040(1,-1)` (vertical cursor wrap), `0x9748d0` / `0x9747c0` (2-D grid cursor), `0x975200/10/20/30`
(SE: move/confirm/back/error), `0x973f10` (confirm pressed), `0x973db0/0x973df0` (close).
Exact semantics per helper = [P] from call context.

**uIdMenu::setPage 0x009bfce0** also loads a per-page 3D backdrop via `FUN_009b98b0(slot,path)` from
tables: cameras 0x0175bb30 (`data\id\menu\camera_00/01/brilliance_control`, `cam_sce_000..024`),
models 0x0175bb1c (`model_sce_l/c/j/a/t`), select-scene lights/scr/models 0x0175bcd0/0x0175bce0/0x0175bcf0
(`model_sel_{l_l,l_h,c_c,c_p,j_j,j_s,a_a,a_h}`), plus `scenario_select_main`, `light_sce`,
`effect\sdl\menu\menu_05`, `effect\sdl\s2000\s2000_00` (menu background stage **s2000** in Menu.arc).
For pages **0x20..0x28** it creates child **uIdExtra** (0x2d0, spawn 0x0098c6a0, ctor 0x0098c6d0,
vt 0x015996d8) at `uIdMenu+0x4d0` with `Extra+0x280` = panel type:
page 0x20→0, 0x25→(sGameMan+0x48 ≤ 2 ? 1 : 4), 0x26→2, 0x27→3, 0x28→5. uIdExtra assets:
`data\id\jpn\extra\extra360(_dlc)`, `soft\id\jpn\extra\extra(_dlc)`, `extra\merce_title`,
`hyper_merce_title`, `extra_sur\sur_title`, `extra_ons\ons_title`, `extra_pre\pre_title`,
`extra_sie\sie_title`, format `'(%d%%)'`.
Stage thumbnails: uIdMenu `0x9c0390` (at 0x9c0621) loads `data\id\jpn\st%02d_BM_NOMIP` (0x0159c9fc)
using display-order table **0x0175d0c8 = [2,6,3,0,4,5,1,9,7,8]** (menu slot → st index; max 10).

## 4. Front-end flow (cDemo state machine) [C]

`cDemo*` vtables at 0x016a80c0..: cDemoSignIn, cDemoWaitSignOut, **cDemoStartUp** (vt 0x016a8104,
move 0x00d29400), cDemoTitle (vt 0x016a813c, move 0x00d2f900).
`cDemoStartUp::move` 0x00d29400: byte `this+4` = phase (0→0xd275a0, 1→**0xd29050 main menu**,
3→sGameMan+0x2c=7, 4→rich 1 + `+0x2c=3` back to title); byte `this+8` = next phase, applied when
`DAT_01806c0c == 1`.

```
MAIN MENU 0x00d29050  spawns uIdStartUp00 (page 0); result → sGameMan+0x38
 ├ 0 PLAY GAME 0xd28eb0      uIdStartUp01 (page 1); zero +0x87c/+0x880; result → sGameMan+0x40
 │   ├ 0 CAMPAIGN 0xd28d80 → 0xd26660 (StartUp1x)
 │   ├ 1 DOG TAGS 0xd26a70 → 0xd26950 (uIdCustomize10 0xd269f2 / uIdSkillSet10 0xd26a00)  [label C-live, Sweep 107]
 │   └ 2 EXTRA CONTENT 0xd28a50  (substate byte this+7)
 │        0xd26ae0 spawns uIdStartUp02 (page 0x15); result → sGameMan+0x48
 │        ├ 0 AGENT HUNT 0xd29910 (rich 0xa; StartUp20/28; Leaderboard20)
 │        ├ 1 MERCENARIES  0xd2b120(0)
 │        ├ 2 NO MERCY     0xd2b120(1)
 │        ├ 3 SURVIVORS 0xd2e160 · 4 ONSLAUGHT 0xd2d1c0 · 5 PREDATOR 0xd2f100 · 6 SIEGE 0xd2c170
 │        └ back (<0) → rich 2, sGameMan+0xac = 0
 ├ 1 GRAPHIC SETTINGS 0xd26520 (uIdOption16, page 0x29)
 ├ 2 OPTIONS 0xd26be0 (uIdOption10-15,18,19; page 0x0c)
 ├ 3 CREDITS 0xd26dc0 (page −1 — own text, not the uIdMenu pool)
 ├ 4 RECORDS 0xd26f00 (uIdRecord00; page −1)
 ├ 5 SPECIAL FEATURES 0xd28bb0 (uIdSpecial00; page 0x12)
 ├ 6 STEAM STORE 0xd272a0 (greyed out — never dispatched, see §11)
 └ 7 QUIT 0xd27360 (uIdOption17, page 0x2a)
```

The row labels and the three page numbers above are **live-confirmed** in the Sweep 107 trace (§11); the
class → row assignments were already [C] from the jump table.
Main-menu index→action is a **plain 8-entry jump table** [C]: `0x00d292c6` does
`eax = sGameMan[0x38]; if (eax > 7) return; jmp [0x00d293d4 + eax*4]` and the table is
`0xd292db 0xd292ed 0xd292e4 0xd292f6 0xd292ff 0xd29308 0xd29311 0xd2931a`, each an 8-byte stub that
`pop`s and tail-jumps to the handler named in the tree above. So rows 0..7 are exactly
`0xd28eb0 PLAY GAME, 0xd26520 uIdOption16, 0xd26be0 OPTIONS, 0xd26dc0 CREDITS, 0xd26f00 RECORDS,
0xd28bb0 SPECIAL CONTENT, 0xd272a0 (no spawn), 0xd27360 uIdOption17` — the tree above is confirmed, not
inferred, and what is left [P] is only the *label order on screen* vs. these indices.

Main-menu rows are **built at runtime, not fixed at 8** [C]: `uIdStartUp00`'s setup `0x00a032a0` fills a
row array at `this+0x17c` (**stride 0x44**, row = kind `+0` / bitmask `+4` / 0x44 bytes total) with a
count at `this+0x170` capped at **10**, from the entries of `sGameMan+0x1008`
(count `FUN_00550fd0`/`FUN_00551020`, kinds 1/2/3; kind 3 copies a 0xf-dword / 60-byte row from a
table pointer — `0x01766ea0` is one source) and
gates rows on a bitmask accumulated from each entry's `[eax]`/`[eax+4]`. So the 8 rows seen with a
fresh profile are the *result* of that loop — a profile with more unlocked content produces more rows,
and the jump table above only bounds the index. `sGameMan+0x5c` = return reason (1/3 re-enter, 4
special, 5..0x12 resume a sub-flow). Confirm the live row → handler pairing with
`scripts/run_trace.sh rowmap` (Sweep 106 probes, logs `sGameMan+0x38/+0x40/+0x48/+0x50/+0xac`, the
uIdMenu page and each handler hit).

### 4.1 Mercenaries driver `0x00d2b120(this, char noMercy)` [C]
byte `this+0x10` = state:
* **0**: `sGameMan+0xac = noMercy ? 0x50 : 0x1e` (mode ids confirmed; 0x32 = versus),
  `FUN_00d29b20` (Merc config setup), rich 0xd (0x12 No Mercy).
* **1**: `0xd2a370(0)` → **uIdStartUp30** (Merc top menu, page 0x20) → `sGameMan+0x50`.
* **2** switch `sGameMan+0x50`: 0 **SOLO** 0xd2a4e0 · 1 DUO 0xd2aa50(0) · 2 0xd2aa50(1) [P online]
  · 3 SPLIT SCREEN 0xd2af10 · 4 SKILLS 0xd2c650 (uIdSkillSet10) · 5 LEADERBOARDS 0xd29dd0 (Leaderboard30).
* **0xa**: back → rich 2.

`0xd2a370(idx)` spawn table: 0 StartUp30, 1 **StartUp31**, 2 **StartUp32**, 3 StartUp33, 4 StartUp34,
5 StartUp36, 6 StartUp37, 7 StartUp38.

### 4.2 SOLO `0x00d2a4e0` — the milestone path [C]
bytes: `this+0x11` state, `+0x12` substate, `+0x18` result (1 / -1 / -2), `+0xc` current unit.
1. state 0: `FUN_00d29b20()`, `sGameMan+0x3e48 = 0`; state 1: zero `+0x3f20/24/28` → **0x14**.
2. **0x14 STAGE SELECT** = `0xd2a370(1)` → **uIdStartUp31** (page 0x25). enter 0xa12430, move 0xa124c0:
   reads unlock mask `FUN_00563a00(sInfoMan)` (twice), writes **`sGameMan+0x3e50` = stage**. OK → 0x15; back → leave driver.
3. **0x15 CHARACTER SELECT** = `0xd2a370(2)` → **uIdStartUp32** (page 0x26, 0x320 bytes). enter 0xa10090,
   move 0xa10270: 2-D grid cursor (`0x9748d0`, rows table `this+0x178`, cols `+0x1e0`), cursor `+0x170`,
   on confirm (`0x973f10`) if `this+0x44` (locked?) → state 0x5a, else
   `FUN_00529830(this+0x60 slot, sGameMan+0x87c)` → state 0x50. **`sGameMan+0x87c` = chosen character.**
   Driver then repeats `FUN_00529830(0, +0x87c)` → **0x1e**; back → 0x14.
4. **0x1e LAUNCH**: `sGameMan+0x3efc = 2`, `FUN_00d29ea0()` (game setup), rich 0xf (0x14 if +0xac==0x50),
   `FUN_00540570()` (start), `cDemoStartUp+8 = 3`, `DAT_01806c0c = 1`.

Alternate states 2..0xc (StartUp36/38/37/33/34, gated by `sGameMan+0x3e4c` and `+0x70`) are the
Duo/online lobby path; `0xd2aa50` spawns the same 36/38/37/33/34. Roles [P]: 33 (page 0x21, enter
0xa10680, move 0xa12b10 writes block `+0x3e50..+0x3f38`) host stage-select; 34 (page 0x27/0x28)
per-player char-select; 36 page 0x22; 37 page 0x23 (uses unlock mask); 38 page 0x24.

### 4.3 Stage unlock / order [C]
`FUN_00563a00`: bits of `[sInfoMan.player + 0x9a8]`; base mask **7** (3 stages always open),
bit3 → 0xf, bit4.. → |0x10, |0x20 …; No Mercy uses `mask >> 10`. Display order 0x0175d0c8 (§3).
Stage ids s1200–s1209 (GAME_MODES.md). Character slot order: GAME_MODES.md `MERCENARIES_CHARACTERS`.

### 4.4 sGameMan fields written by the menu [C]
| Offset | Meaning |
|---|---|
| +0x38 | main-menu item |
| +0x40 | PLAY GAME item (0 campaign, 1 skills?, 2 extra) |
| +0x48 | Extra Content mode (0..6 above) |
| +0x50 | Mercenaries top-menu item |
| +0xac | game mode (0x1e Merc, 0x50 No Mercy, 0x32 versus, 0 campaign) |
| +0x87c / +0x880 | P1 / P2 character |
| +0x3e50 | selected Merc stage (display slot → stage via §4.3) |
| +0x3e48, +0x3e4c, +0x3efc, +0x3f20..28 | Merc session flags (launch sets +0x3efc=2) |
| +0x5c | menu return reason |

## 5. Front-end assets [C]

| Arc | Contents |
|---|---|
| Title(+_eng) | `data\id\title\title_bh/re/titlepre_*.{mod,mrl,sdl}`, `title_signin.sdl`; eng `title.{mod,mrl}` + atlas; rIdAnim `soft\id\jpn\title\title` |
| Menu | `data\id\menu\back00-02_BM`, `camera_*.sdl`, `scenario_select_main.sdl`; `data\id\jpn\{bg,chap0000-4,rank,s,session,thumb00-05}`; backdrop stage `data\stage\s2000\scr\scr00\*`; `effect\sdl\menu\menu_00..12`; rIdAnim `soft\id\common\menu` (18 anims), `jpn\leader\leader` |
| Menu_eng | `data\id\eng\menu360.{mod,mrl}` (311 parts), `menups3_dlc.mod`, `leader\leader.mod`, `menutext02(_dlc)/menutext360/menutextps3/texteffect*/common*/brightness` atlases |
| MenuLeon/Chris/Jake/Ada | campaign char-select 3D scene (`cam_sel_l_000..008.sdl`, `light_sel_l`, `model_sel_l_*.sdl`, `pl0000(_face).lmt`, `chap*`) |
| Merce | `data\id\jpn\extra\characters00-29,40-43` (portraits), `itemicon`, `skicon`, `merce_title00/01`, **`st00..st09`** (stage thumbs), `rank`; rIdAnim `soft\id\jpn\extra\extra` (39 anims) |
| Merce_eng | `data\id\eng\extra\extra360.{mod,mrl}` (85 parts / 41 prims), `extraps3`, `merce_title.*`, `hyper_merce_title.*`, `costumes/names/extra/common02360` atlases |
| MerceUI(+_eng) | in-game Merc HUD: rIdAnim `soft\id\jpn\mercenaries\merce`; eng `merce.{mod,mrl}` + atlas |
| Load, Result, Record, Collection, Custom | loading / result / records / collection / customize screens |
| Msg_eng | 19 `.gmd` message files (labels; mes_file_eng.gmd holds Merc stage titles, not in s120N order) |

Unpack: `python3 tools/python/unpack_arc.py <out> tools/python/re6_type_map.cfg <arc>`.

## 6. In-game HUD ("cockpit") [C]

**Builder `FUN_00a4b4c0(player)`**, called once from `0x00acedb0` = **uPlayer-family vtable slot 5**
(shared by every `uPlNN…` vtable, e.g. uPl00LeonUsa 0x15b7c58, uPl01HelenaAsia 0x15aff50). Agent
Hunt has its own builder `FUN_00aa48d0` (uPlEm1000A slot 5: uIdLifeHunt, uIdArmSelectorHunt,
uIdGadget04, ItemGet, Scope). The builder early-outs unless `FUN_005526a0(slot)` is true **or**
mode is 0x1e/0x50 (so Mercenaries always gets a HUD). Unit pointers stored on the player:
`+0x49a4` Dying, `+0x4994` Goal, `+0x4998` Direction (campaign only, `+0xac == 0`), `+0x49b8` Gadget,
`+0x49c4` Life, … Each unit gets `unit+0x20c = player`.

**HUD variant** `v = FUN_0054f9f0(scenario, playerSlot)` (scenario = `(id >> 8) & 0xffff` of the
player's stage/scenario record; switch 0x54fa70) [C]:
scenario 0,1 → 0 · 2,3 → 1 · 4 → (slot 0/3 → 2, else 3) · 5 → (slot 0/3 → 0, slot 1 → 3, else
`stage==0x259 ? 3 : 0`) · 6,7 → 3 · 8 → 4. Variant → assets in **`GadgetNN.arc`** (identified by
the arc's emblem texture) [C]:

| v | Arc | Emblem | Campaign [P from emblem] |
|---|---|---|---|
| 0 | Gadget00 | `agent00` | Leon / Helena |
| 1 | Gadget01 | `bsaa` | Chris / Piers |
| 2 | Gadget02 | `jake` | Jake / Sherry |
| 3 | Gadget03 | `neo` | Ada (Neo-Umbrella) |
| 4 | Gadget04 | `hunt`, `hunticon` | Agent Hunt |

Every GadgetNN.arc: `data\id\cockpit\{itslot_NN, os_360_NN, vital_NN}.{mod,mrl}`, `itemicon`,
`etcicon`, `menuicon_360` atlases, rIdAnims `soft\id\cockpit\{itslot_NN, os_NN, vital_NN}`, effect
`ui0000_00..03.efl`, `cock_00.sdl`, SE `snd_id_gj00`.

HUD units, spawn order, and the asset each loads (string xref inside the spawner/ctor) [C]:

| Unit | Size | Spawner / ctor | Asset |
|---|---|---|---|
| uIdDying | 0x230 | 0x9837d0 / 0x983800 | `gutling` @0x983a21 (gatling-turret sequence? [P]); `dying_00.sdl` in Game.arc |
| uIdScope | 0x250 | 0x9ef290 / 0x9ef2c0 | `cockpit\scope` @0x9ef351 |
| uIdGoal | 0x500 | 0x9a0a70 / 0x9a1500 | — |
| uIdDirection | 0xf50 | 0x987c30 / 0x988200 | `soft\id\cockpit\arrow` (line 0x13) |
| **uIdGadget0v** | 0x610 | 0x996700.. / 0x996730, 0x997c60, 0x999c40, 0x99af10 | `os_360_0v` + `os_0v` — the in-game **PDA / options device**, NOT ammo (§6.1) [C] |
| **uIdLife0v** | 0x3b0–0x400 | 0x9b0eb0.. / 0x9b1f90, 0x9b39c0, 0x9b4f80, 0x9b6e60 (variant 4 → Life01) | `vital_0v` (health/stamina) |
| uIdEmotion | 0x250 | / 0x98bfc0 | `soft\id\cockpit\emotion` |
| **uIdArmSelector0v** | 0x390–0x3d0 | 0x96d590.. / 0x96e650, 0x96fc30, 0x970fb0, 0x9726b0 | `data\id\cockpit\itslot_0v` (mesh) |
| **uIdWpSlot0v** | 0x4e0–0x500 | 0xa26f50.. / 0xa282f0, 0xa2ca30, 0xa30be0, 0xa346e0 | `soft\id\cockpit\itslot_0v` (anim) |
| uIdItemGet | 0x240 | 0x9a6c30 / 0x9a6c60 | `cockpit\itemget_360` |
| uIdBomb, uIdOxygen (0xa4bca1, `oxygen_00/03` in s0250Etc/s1003), uIdSearchMap (0xa4bd06, `searchmap` in s0400) | | | stage-specific |

Other HUD/inventory units: **uIdKeyItem** (0x11e0, ctor 0x9aa890) = 3D key-item viewer, held at
`owner+0x22c`, spawned by 4 wrappers 0x9a72d0/0x9a73e0/0x9a74c0/0x9a7570 (callers 0x47fe80,
0xb57d20, 0x567c60, 0x568ee0, 0x591730 — item pickup/examine paths). **uIdDogTag** (0x2c0, ctor
0x0098ab70, `data\id\cockpit\dogtag` in Core.arc) = dog-tag cockpit; **uIdDogTagMenu** (pause/status
menu [P]) spawned from 0x984d30, 0xa173b0, 0xa1b2a0. uIdDropItem (0x579377, 0xad6747), uIdMark
(sId 0x55f507), `mission_radio` (0x9d7d61), `map0` (0x9f6211/0x9b8311), vehicle/harrier/submarine.
The real-time inventory = **ArmSelector (item-slot ring mesh) + WpSlot (its animation/logic)** [P
from shared `itslot` asset; confirm by decompiling 0xa282f0's vtable move].

**Mode HUDs** are spawned at stage start by `FUN_0046ee80` (called from `FUN_00471e00` @0x471f6b —
Sweep 96's "title-family dispatcher" is actually the in-game stage-start path): **uIdMerceUI**
(0x630, spawn 0x009c6da0 @0x46f66a, vt 0x0159cd40; loads `data\id\jpn\mercenaries\merce` @0x9c607d,
`soft\id\jpn\mercenaries\merce` @0x9c60b7), uIdSurvivorsUI, uIdPredatorUI, uIdSiegeUI.

### 6.1 Sweep 105 — HUD units decoded [C] (Ghidra decompile)

**Shared text-pool helpers (uIdCBase)**, `this` = unit, last arg = slot: `FUN_0097c0b0(vis)`,
`FUN_0097c1e0(pos*)`, `FUN_0097c320(scale*)`, `FUN_0097c360(color*)`, `FUN_0097c440(alpha)`,
`FUN_0097c540(u,v)` UV offset, `FUN_0097c680(animKind,param)`, `FUN_0097c760(n)` = digit count.
**`FUN_0097c7a0(value, maxDigits≤9, firstSlot, uvStep, color*, padZeros, hideIfZero, ?, glyphOffset,
setColor)` = digit renderer**: one slot per digit, least-significant first, UV x-shift
`(digit+glyphOffset)*uvStep`. Font = `agent00_BM_NOMIP.tex` (1024×256): glyph 0 blank, 1..10 =
'0'..'9', 11 = '∞', step 36/1024 (uvStep 0x3d100000). Callers: ArmSelector (3/2 digits), 0xa23310
(4), 0x9b8750 (4 digits of `+0x244/100` clamped 0..9999, 30 px pitch, y +80 or −118 by `+0x248`
— points/score counter [P]), 0x9a215c, 0x9c486d/0x9f2e76 (7), 0x9bca93 (8).

**uIdGadget00** (vt 0x01599b20; slot 20 GetTextSlotCount = 179; slot 19 mod `os_360_00`, 21 anim
`os_00`): slot 5 enter binds msgIds→slots; slot 8 move = `FUN_0097c0e0` + FSM `FUN_00996360` (+0x38:
0 open → timer +0x344 = 0.25 s, 1 fade, 10 idle, 11 close; SE 0xd2 via `FUN_00975420` when +0x88==3)
+ draw `FUN_00997ba0`. `FUN_009938e0(load/store)` reads/writes option pages (+0x274 = 5 controls,
6 camera/aim (8 values), 7/8/9 = per-save fields `DAT_017cf49c[+0x20]*0xfdd8 + 0x9c..0xc8`, 100 =
`FUN_0054fc40` value); per-row value caps at +0x314.. (2, 0xb, 0x29, 0x21, 0x65 …); label base
table `DAT_017597e8` (19 (row, msg) byte pairs). `FUN_00994a90` sets sub-state +0x52c (1/2 confirm,
3 cancel, 4). Draw parts: `FUN_00996b90` header, `FUN_00996ea0` ≤3 icons 30 px apart (slots 4-6),
`FUN_009979d0` ≤8-row list (+0x4fc count, +0x4f8 selected, slots 10+4i, highlight slot 0xae),
`FUN_00997710` gauge +0x5b0 + 3-digit value +0x524 (slots 0xa9-0xab), `FUN_00996920` 3D placement
(tables 0x01759d00/0x01759d20, aspect fix `(1.7778/(w/h) − 1)·250`). Icon UVs `FUN_00992d30`:
`DAT_01759938`, 91 (u,v) pairs, 110 px cells in `menuicon_360` (512²).

**uIdArmSelector00 = the real weapon/item ring (ammo counts live here).** Weapons `FUN_0096d930`,
items `FUN_0096e020`.
- Weapon carousel: list +0x260, count +0x258, selected kind +0x2ac, scroll +0x298 (−1..1), active
  carousel +0x2b4 (0 weapons, 1 items). 9 slots per entry from slot 2: +0 frame, +1 highlight,
  +3 icon, +5..7 count digits, +8 ammo-type badge. Items: list +0x27c, count +0x25c, sel +0x2b0,
  scroll +0x29c, slots 0x54+9i, 2 digits.
- X positions `0x015a71ac` = −94, −70.5, −47, −23.5, 0, 23.5, 47, 70.5, 94 (pitch 23.5, index
  `(4 − n/2) + i`, lerped by `ease(|scroll|)` `FUN_00511700`); items vertical `0x015a71d0`
  (70.5, 47, 23.5, 0, …).
- Selected: scale `1.3 − 0.3|s|`, y += `(1−|s|)·6`, colour white with orange `0xffff7d00` pulse
  (`FUN_0096d500`); others white, icon tint `DAT_0179e69c`; edge entries fade by scroll; whole ring
  alpha `1 − 0.7·fade(+0x2a0)`.
- **Count = loaded `FUN_00d7f5a0(entry,−1)` + reserve `FUN_00a43c70(player, ammoKind)`** (sum of
  +0xa over the 0x18×0x1c inventory at player+0x46e0 matching kind), digit pitch 4.8 (6.24
  selected), centred. Hidden when `FUN_00574ce0(kind,mode) == 0` (0x100, 0x118–0x11a,
  0x301–0x307, 0x116 mode 1).
- **Weapon → ammo kind `FUN_00574e90`**: 0x101/102/103/10c/10d/10e/128 → 0x201; 0x104/105 → 0x202;
  0x106 (Hydra) → **0x20e**; 0x107 → 0x206; 0x108 → 0x207; 0x109/10a → 0x203; 0x10b → 0x205;
  0x10f/0x111/0x110(mode≠1) → 0x204; 0x110 m1, 0x112 m0 → 0x208; 0x112 m1 → 0x209, m2 → 0x20a;
  0x117 → 0x20c (m1 0x20d); 0x11b → 0x20b; 0x11d → 0x307/0x306/0x305/0x303.
- **Icon cell `FUN_009af7f0(kind)`** (atlas `itemicon_BM_NOMIP` 1024², 10×10 cells of 102.4 px;
  UV tables 0x100–0x128 @0x0175a778, 0x200–0x20e @0x0175a8c0, 0x300–0x307 @0x0175a938, 0x400–0x411
  @0x0175a978, 0x500–0x527 @0x0175aa08). Weapons: 0x101→12, 0x102→13, 0x103→46, 0x104→41, 0x105→42,
  0x106→43, 0x107→40, 0x108→22, 0x109→37, 0x10a→32, 0x10b→44, 0x10c→33, 0x10d→34, 0x10e→35,
  0x10f→36, 0x110→45, 0x111→14, 0x112→23, 0x113→27, 0x114→29, 0x115→28, 0x116→47, 0x117→26,
  0x118→38, 0x119→39, 0x11a→24, 0x11b→15, 0x11d→60, 0x120→71, 0x127→25, 0x128→34. Ammo 0x201→0 …
  0x20a→9, 0x20b→19, 0x20c→16, 0x20d→17, 0x20e→18. Recovery 0x301→10, 0x302→11.
- Ammo badge `FUN_009afda0(kind,mode)` → index via `0x0159ae48`; UV `FUN_00a25370`:
  `u = (idx%9)·0.109375`, `v = idx>8 ? 0.890625 : 0`.

**Item kind ↔ class** (registration ~0x14ae000, `push 0x07KKKK00|var`): 0x101 uWp1010, 0x102 1011,
0x103 1012, 0x104 1020, 0x105 1021, 0x106 1022, 0x107 1030, 0x108 1031, 0x109 1040, 0x10a 1041,
0x10b 1050, 0x126 1051, 0x10c 1060, 0x10d 1061, 0x10e 1062, 0x128 1063, 0x10f 1070, 0x110 1071,
0x111 1072, 0x112 1080, 0x113 1090/1091, 0x114 1092/1093, 0x115 1094/1095, 0x116 1096/1097, 0x117
1100, 0x118–0x11a 1110–1112, 0x11b 1120, 0x127 1130, 0x11c 1150, 0x11e 1151–1153, 0x11d 1160,
0x11f 1161–1167, 0x120 1173, 0x121 uWpTurret, 0x150+ uWp1200…

**Port (Sweep 105 → Pass 32):** `equipment.rs` icons NATIVE from the table above; `play_fx/hud.rs`
now renders the actual unpacked `Gadget00..03` 3D HUD meshes (`vital_00.mod` + `itslot_00.mod`) and
per-character atlases (`agent00`/`bsaa`/`jake`/`neo_BM_NOMIP.tex`, `itemicon_BM_NOMIP.tex`,
`etcicon_BM_NOMIP.tex`) on a dedicated HDR overlay `Camera3d` (`RenderLayers::layer(1)`, `order: 1`,
`ClearColorConfig::None`, `Tonemapping::None`, `IsDefaultUiCamera`) with native UV-wipe health blocks
(`pitch 12.8`, `du = (1-fill)*0.0625`), stamina segments (`pitch 9.7`, `du = (1-fill)*0.041016`),
`agent00` `36/1024` digits, Herb Tablet + RB prompt (`RB` / `H` heals `+25 HP`), `uIdArmSelector00`
horizontal weapons (`0..6`) / vertical sub-weapons (`8..12`: Hand/Flash/Incendiary Grenades, First Aid
Spray) cross-selector timers (`scroll 5.0/s`, `axis_switch 4.0/s`, `z_pushback -2.0`, `hold 1.0 s`,
`fade 9.0/s`), camera-sway inertia (`0x009afe20`), and `snd_id_gj00.spc` UI sound effects. `uIdWpSlot00`
(`0x00a266ef`) was confirmed to be the full `Y`/Triangle slot/combine inventory screen (not the D-pad
cross).

## 7. Port design notes (for the implementation session)

* Keep the **cDemoStartUp-style state machine as pure data** (extend `front_end.rs::advance`): screens
  = `{class, page, item_count, result_field}`; drivers write the same sGameMan-equivalent fields
  (§4.4) so game launch reads one struct.
* Renderer = **generic Id-unit player**: load `.mod` (parts = bones, already parsed by
  `model.rs`), `.mrl`, atlases, and `rIdAnim` (already parsed by `xfs.rs`); evaluate key tracks per
  part. One player serves menu, Merc panels, and HUD → mods only swap files.
* Milestone minimal set: `Menu.arc`+`Menu_eng.arc` (uIdMenu pages 0, 1, 0x15), `Merce.arc`+
  `Merce_eng.arc` (uIdExtra pages 0x20, 0x25, 0x26), text from `Msg_eng` gmd. 3D backdrop (s2000)
  can be deferred.

## 8. Open questions (next sweeps)

1. uIdMenu page → part/anim map: **page ↔ screen is now fully mapped and live-confirmed (Sweep 106
   §10.1, Sweep 107 §11 — every page constant resolved to a class via vtable slot 5, and the front-end
   pages were observed live).** `0x009bfce0` page switch is also mapped (asset slots + camera:
   UI_TEXT_MODEL.md §6), and `FUN_009b9240` turned out to be the **cursor effect spawner**, not a part
   map (UI_TEXT_MODEL.md §5) — so the remaining half is only *which bone/anim each page plays*, i.e.
   the uIdMenu draw. Highest value for the milestone. Front-end screen routing itself is solved
   (two static tables, UI_TEXT_MODEL.md §7.2).
2. ~~Text: how parts bind to gmd message ids~~ **ANSWERED (Sweep 102, UI_TEXT_MODEL.md §1–§2).**
   Text is not a part: `FUN_0097d5e0(this, msgId, slot)` writes `{msgId, resolvedIndex}` into a
   0xa0-byte record in a per-screen pool (`+0x1f8` count / `+0x214` base); `FUN_0097c1e0(this, xyz, slot)`
   positions it (`rec+5 |= 1` marks a code-set position). `FUN_00f49510(msgId)` resolves id→index.
   Message files are positional: `.gmd` = header + `count` pool offsets, **id = index + 1**.
   Tool: `scripts/ui_re/gmd.py`. **Completeness (Sweep 103):** one inherited method
   `uIdCBase::SetMessageSource` `0x0097ca40` (method slot 18) binds the source (`+0x208`, pointer —
   NOT a flag) and allocates `slotCount*0xa0` sized by the class's virtual `GetTextSlotCount`
   (slot 20): uIdMenu **813**, uIdExtra **188**, uIdCBase 0. Record = vtable + flags + msgId +
   colour `+0x0c` + scale `+0x40` + 4×4 matrix `+0x50` + two positions. See UI_TEXT_MODEL.md §8.1–§8.2.
3. ~~Main-menu index labels 1, 6, 7~~ **ANSWERED (Sweep 102, UI_TEXT_MODEL.md §3–§4).** Page 0 = 8
   rows from the byte table `0x01766e38` (`00..07`); a row is greyed (state 2) when its bit in
   `uIdStartUp00+0x50` is clear, and **row 6 is Steam-gated** (`FUN_00528d90` = Steam running &&
   logged on). ~~Remaining: the row → action map~~ **row → action map ANSWERED (Sweep 106 §4 static,
   Sweep 107 §11 live)**: jump table `0x00d293d4`, rows 0..7 = PLAY GAME, GRAPHIC SETTINGS, OPTIONS,
   CREDITS, RECORDS, SPECIAL FEATURES, STEAM STORE (never dispatched — greyed row is filtered *before*
   `0x00d292c6`), QUIT. Labels read off the running game; the badge ticker `0x00a01ee0` stays.
   Remaining here: nothing for the main menu itself — sub-rows of PLAY GAME / EXTRA CONTENT still need
   the second trace pass (§11, last paragraph).
4. StartUp32 character grid: rows/cols tables `this+0x178/+0x1e0` → MERCENARIES_CHARACTERS slot ↔ portrait `charactersNN` mapping, lock flag `+0x44`.
5. StartUp31 stage grid ↔ `st%02d` + order table 0x0175d0c8 ↔ s120N ids (verify with mes titles).
6. HUD: ArmSelector ammo/icon binding and Gadget ("os" = PDA/options, not ammo) DONE Sweep 105 (§6.1). Remaining: uIdLife0v health/stamina binding, uIdWpSlot0v role (anim driver of itslot?), owner of digit fn 0x9b8750 (points), ring mesh `itslot_00.mod` part layout.
7. Resource roots are now known per class (UI_TEXT_MODEL.md §8.3): uIdMenu `soft\id\common\menu` /
   `data\id\jpn\menu360`; uIdExtra `soft\id\jpn\extra\extra` **or** `…\extra_dlc` selected by
   `sGameMan+0x48 > 2` (`data\id\jpn\extra\extra360_dlc`). Verify which arcs actually ship each
   variant, and whether the `jpn` folder is locale-independent in the PC build.
8. Runtime trace (gdb, `scripts/run_trace.sh`) on 0x00d2a4e0 / 0x00a124c0 / 0x00a10270 to confirm all [C] fields with live values.
   **Done for the front end:** `scripts/run_trace.sh rowmap` was run (Sweep 107, results in §11). The
   sweep was then extended for a second pass (Sweep 108): 16 probes, including a per-frame page sampler
   at the label pass `0x009c4db0`, and an in-game prompt that walks GRAPHIC SETTINGS' ten rows, OPTIONS'
   nine rows and five sub-screens, both bindings screens, DOG TAGS, EXTRA CONTENT's three entries and
   both SPECIAL FEATURES rows — i.e. every front-end page reachable without starting gameplay.
   **POSTPONED (2026-10-27, user request): the second pass has not been run.** It is wired, `PASS`es
   `re6_sweep.py rowmap --groups-only`, and nothing is blocked on it — resume whenever;
   `scripts/run_trace.sh --list` prints the prompt.

## 9. Tooling (`scripts/ui_re/`)

Standalone (pefile + capstone, read BH6.exe directly — works for code Ghidra left undefined):
`re6dis.py d <va> [n]` disasm / `w <va> n` dwords / `s <va>` string · `dti.py` → `dti_all.json`
(3372 MT classes: name, dti, size, parent, dtivt, ctor, vtable, newinst; scans the
`push size; push parent; push name; mov ecx,DTI; call 0x00e67920` pattern) · `spawners.py [regex]`
(spawn-by-DTI functions + callers → `spawners.json`) · `calls.py <va>…` (calls with pushed args,
class names resolved) · `callers.py <va>` · `fstart.py <va>` (function start by CC padding) ·
`sref.py <substr>` (string → code/data xrefs) · `strs.py <va>` (strings referenced by a function) ·
`gm.py <va>` (sGameMan offsets touched) · `gmd.py <file.gmd> [ids…]` (message-file reader, `--self`
self-check — see UI_TEXT_MODEL.md §2).

---

## 10. Sweep 106 — page map closed, and the sId menu-mode state machine

### 10.1 METHOD (reusable): vtable slot 5 ≡ the page a screen opens

Every `uIdBase`-derived logic screen implements "enter" as **method slot 5**, and that method's first
act is `sId::setMenuPage(page, flag)` (thunk `0x00560460` → impl `0x009bfce0`; the page is the **last**
`push` before the call, the `-1` pushed earlier is the "derive/keep" flag). So the mapping needs no
guessing: take the 96 static callers of `0x00560460`, take each caller's containing function start
(`fstart.py`), and look up which class in `dti_all.json` has that address in its **vtable slot 5**.

```python
# page = last push imm before the call; name = dti_all.json[vtable+20] == caller function start
```

Confirmed on all six options screens at once (`uIdOption10` vt `0x0159d488` slot5 `0x009dc820`, …
`uIdOption15` vt `0x0159d348` slot5 `0x009dd700`), then applied to the whole binary. This replaces the
older two-table route (UI_TEXT_MODEL.md §7.2) with a single authoritative table.

| page | enter fn | class | note |
|---|---|---|---|
| 0x00 | 0x00a04f60 | **uIdStartUp00** | main menu; also `uIdStartUp1a`/`1aHome` 0xa06920, `uIdTrial10` 0xa21120, 0xa0545f |
| 0x01 | 0x00a03dc0 | **uIdStartUp01** | PLAY GAME; also `uIdTrial11` 0xa21580 |
| 0x02 | 0x00a07140 | uIdStartUp10 | |
| 0x03 | 0x00a09570 | uIdStartUp1c | |
| 0x05 | 0x00a20960 | uIdTrial14 | + 0xa229e0 (unnamed) |
| 0x09 | 0x00a07b70 | uIdStartUp14 | |
| 0x0a | 0x00a08140 | uIdStartUp16 | |
| 0x0b | 0x00a08661 | (unnamed) | |
| **0x0c–0x11** | 0x9dc820 / 0x9dc900 / 0x9dcbf0 / 0x9dcfe0 / 0x9dd380 / 0x9dd700 | **uIdOption10…15** | the six OPTIONS pages |
| 0x12 | 0x009f6890 | uIdSpecial00 | |
| 0x14 | 0x00a067b0 | uIdStartUp19 | + `uIdStartUp28` 0xa0ba10, `uIdTrial15` 0xa209a0 |
| 0x18 | 0x00a05e30 | uIdStartUp13 | |
| 0x19 | 0x00a20960 | uIdTrial14 | |
| 0x1b | 0x00a020f0 | (unnamed) | |
| 0x1c | 0x009fcf00 | uIdSpecial06 | |
| 0x1d | 0x009fefee | (unnamed; `uIdSpecial07/08` most likely [P]) | same enter fn as 0x1c's page-0x1d sibling |
| 0x1e | 0x009ab7a0 | **uIdLeaderboard10…70** | + `uIdSkillSet10` 0x9f3ed0 |
| 0x1f | 0x00a0ca09 | (unnamed) | |
| 0x20 | 0x00a154d0 | **uIdStartUp40** | + `50` 0xa19bd0, `60` 0xa1c6c0, `70` 0xa1d740 |
| 0x21 | 0x00a10680 | **uIdStartUp33** | + `43` 0xa157e0 |
| 0x22 | 0x00a117c0 | uIdStartUp36 | + `46` 0xa16210 |
| 0x23 | 0x00a11ba0 | uIdStartUp37 | + `57` 0xa1a940 |
| 0x24 | 0x00a0f730 | uIdStartUp38 | shared by `48/58/68/78` |
| 0x25 | 0x00a12430 | **uIdStartUp31** | stage grid |
| 0x26 | 0x00a10090 | **uIdStartUp32** | character grid |
| 0x27 | 0x00a10a70 | uIdStartUp34 | + `44` 0xa173b0, 0xa11320 |
| 0x28 | 0x00a1b2a0 | uIdStartUp54 | |
| **0x29–0x2c** | 0x9db730 / 0x9dc280 / 0x9de4f0 / 0x9df3c0 | **uIdOption16…19** | beyond the label dispatcher's 0x27 max (see 0x009c4e54) |
| −1 | 23 sites | — | "derive/keep": `uIdCredit00` 0x984850, `uIdCustomize10` 0x984d30, `uIdRecord00` 0x9e3870, `uIdStartUp18` 0xa06610, `uIdTrial16` 0xa20c10, … |
| computed | 20 sites | — | page in a register: `uIdStartUp02` 0xa04150 (**0x15**), `uIdStartUp30` 0xa0f9d0, `1e/1d/15/12/47/53/63/73`, `uIdTrial12/13` |

Two structural facts fall out [C]:

* **Screen families are contiguous classes**: `uIdStartUp30…38` = campaign-arc pages, `40…48`,
  `50…58`, `60…70`, `70…78` = the next four arcs, and they **share the same page numbers**
  (0x21/0x22/0x23/0x24/0x27). The page is a *layout slot owned by the screen family*, not by the
  campaign — one `uIdMenu` layout serves all five arcs. That is why 0x24 has five classes on it
  (`38/48/58/68/78`): chapter list, campaign-specific data, identical layout.
* The page set actually in use is `{0,1,2,3,5,9,0xa,0xb,0xc…0x12,0x14,0x18,0x19,0x1b,0x1c,0x1d,
  0x1e,0x1f,0x20…0x2c}` — pages `0x04,0x06,0x07,0x08,0x13,0x15(only computed),0x16,0x17,0x1a` are
  never passed to `setMenuPage` at all, so they are either dead layout slots or reserved.

### 10.2 The sId menu-mode state machine (new; the missing half of §3)

`sId` = `DAT_017cf478`. Besides the `uIdMenu*` at `+0x4550` it keeps a complete "menu shell" state:

| off | type | meaning |
|---|---|---|
| +0x4550 | unit* | the long-lived `uIdMenu` (0x4f0) |
| +0x4598 | float | fade/alpha accumulator, cleared on reset |
| +0x459c | int | **menu mode 0…9** (0 = none) — written only by `0x0055f560` |
| +0x45a0 | int | sub-state, `0xff` = none; the mode's scheduled job advances it |
| +0x45a4 | float | mode timer, reset on mode change |
| +0x45a8 | int | mode flag (arg 2 of `setMenuMode`: −1 / 0 / 1 / 7) |
| +0x45b0/4/8 | unit* ×3 | released on every mode change (hints/buttons/logo) |
| +0x45bc/0/c4 | ptr ×3 | per-mode back textures (loaded from the mode's job) |
| +0x45c8, +0x45cc | int | +0x45cc initialised to `0xff` |
| +0x45d0 | int | sub-state counter, 0 on reset |
| +0x45d4 | byte | **bit0 "animate"** = `mode != 2 && mode < 7`; word form `0x100` on reset |
| +0x45d8, +0x45dc | ptr | scene-texture units (loaded 0x560780) |
| +0x45e0, +0x45e4 | ptr | 2 filter units (freed in the reset loop) |
| +0x45e8 + 4i | ptr ×7 | menu background effects `menu_00_m0/m1/m2`, `menu_04_m0/m1`, `menu_05_m` |

**`FUN_0055f560(mode, flag)` = `sId::setMenuMode`** [C], `ret 8`:

```
release +0x45b0 / +0x45b4 / +0x45b8 (call vt[0x3c] on each, NULL them)
+0x459c = mode;  +0x45a0 = 0;  +0x45a4 = 0.0f
+0x45d4 = (mode == 2) ? 0 : (mode < 7)
+0x45a8 = flag
id = (int16)0x01741fc0[mode]
if (id >= 0) FUN_0053bc70(DAT_0186e65c, id, sId)      // schedule the mode's job/timer
```

`0x01741fc0` = `int16[10]` **mode → scheduled job id**:
`mode 0 → −1 (none), 1→160, 2→165, 3→150, 4→155, 5→170, 6→175, 7→190, 8→190, 9→−1`.
`DAT_0186e65c` is the job/timer manager (same `FUN_0053bc70` family used elsewhere); the job drives
`+0x45a0` from 0 upward — cf. the gate `FUN_0055f640`: `return !(mode == 9 && sId[0x45a0] >= 2)`,
i.e. mode 9 stays "busy" for two ticks.

**`FUN_0055f0e0` = `sId::resetMenu`** [C], no args: releases the `uIdMenu` at `+0x4550`, then
`+0x4598 = 0.0f`, `mode = 0`, `sub = 0xff`, `timer = 0.0f`, `flag = -1`, releases `+0x45b0/4/8`,
`+0x45d0 = 0`, `word[+0x45d4] = 0x100`, then frees the two units at `+0x45e0`.

**mode → background-effect slot** (switch in `FUN_0055fbb0`, jump table `0x0055fc64`, indexed
`mode−1`, valid for mode 1…6) [C]:

| mode | effect unit | note |
|---|---|---|
| 1 | slot0 `menu_00_m0` | 50-frame limit |
| 2 | slot0 `menu_00_m0` | 30-frame limit, `+0x45d4 = 0` → static |
| 3 | slot1 `menu_00_m1` | |
| 4 | slot2 `menu_00_m2` | |
| 5 | slot3 `menu_04_m0` | |
| 6 | slot4 `menu_04_m1`, **or slot6 `menu_05_m`** when `sGameMan+0xac` ∈ {0x1e Mercenaries, 0x50 No Mercy} | the only mode that forks on game mode |
| 0, 7, 8, 9 | none (jump-table default) | |

Reading: **modes 1–6 are the animated menu shells** (title → main menu → extra content → merc/versus),
**modes 7 and 9 are the plain list/detail layouts** that essentially every logic screen uses — 43 of
the 90 `setMenuMode` call sites pass 9, 9 pass 7, and `+0x45d4` is what switches the shell animation
off for them. Mode 2 is the one explicitly non-animated of the animated set (splash).

### 10.3 uIdMenu slot 19 is *input*, not output

`0x009b9150` (slot 19 of vt `0x0159ca58`) polls `FUN_00599810(DAT_017d0564, 0xb | 0xc | 0xd | 0xe, 0)`
and then calls `FUN_0056de70(DAT_017cf49c, 0x0159c73c)`: it is the **page-tab button probe**
(L1/L2/R1/R2-class input) that tells the menu to move forward/back a page. It does not set a page;
`0x009bfce0` (via thunk `0x00560460`) is the only page writer. Useful for the port: this is exactly
the "shoulder-tab between pages" check to reproduce.

### 10.4 The text-pool block header is the slot count `n` (and the record dtor frees the block)

Confirmed from `0x0097ca40`'s allocation path [C] (`esi` = the class's `GetTextSlotCount`):

```
0097cabd  [this+0x1f8] = n                      ; slot count
0097cac5  if (n == 0)  block = DAT_0181433c->vt[0x20](0x10)      ; header-only 16-byte block
0097cada  else         block = FUN_00d7d5b0(n*0xa0 + 0x10)
0097cb05  *block = n                            ; ← the dword at base−0x10 is the COUNT
0097cb08  pool = block + 0x10
0097cb0e  for (i = 0; i < n; i++) FUN_00d7d600(pool + i*0xa0)    ; construct each 0xa0 record
0097cb21  [this+0x214] = pool
```

So `pool−0x10` **is** the element count (Sweep 103 was right), and the release branch reads it as
"were the records ever constructed?": `if (pool−0x10 != 0)` → call **the first record's** vtable slot 0
with arg `3` (`((void(**)(int))pool)[0](3)`), i.e. a deleting dtor on record 0 which frees the whole
block and its header; `else` (n == 0, nothing constructed) → hand the raw 16-byte block to the allocator
`DAT_0181433c->vt[0x24]`. Consequence for the port: the 0xa0 records are **one contiguous allocated
block owned by record 0's dtor**, not individually owned — and `uIdCBase` (n = 0) still allocates a
16-byte header, which is why the header test can never be skipped.

## 11. Sweep 107 — the live front-end page map (trace-confirmed)

One run of `scripts/run_trace.sh rowmap` (Sweep 106 probes, real game, real input) settled the last
runtime question — log of record: `traces/re6-trace-rowmap-20261027-150607.jsonl` (+ `.timeline.txt`,
`.gdb.txt`). It fixed the row labels, the row → handler pairing and **the page number each front-end
row leaves in `uIdMenu+0x220`**. Every row was entered once and backed out.

| row | label on screen | handler | page after entry | spawned |
|---|---|---|---|---|
| 0 | PLAY GAME | `0xd28eb0` | **0x01** | `uIdStartUp01` |
| 1 | GRAPHIC SETTINGS | `0xd26520` | **0x29** | `uIdOption16` |
| 2 | OPTIONS | `0xd26be0` | **0x0c** | `uIdOption10-15,18,19` |
| 3 | CREDITS | `0xd26dc0` | **−1 (0xffffffff)** | credits renderer, no uIdMenu text |
| 4 | RECORDS | `0xd26f00` | **−1** | `uIdRecord00` (own pool) |
| 5 | SPECIAL FEATURES | `0xd28bb0` | **0x12** | `uIdSpecial00` |
| 6 | STEAM STORE | `0xd272a0` | *(never)* | none — row is greyed out and **not dispatched** |
| 7 | QUIT | `0xd27360` | **0x2a** | `uIdOption17` |

Findings that only the live run could give [C]:

1. **`page = −1` is the "this screen does not use the uIdMenu text pool" marker.** CREDITS and RECORDS
   both leave `+0x220 = 0xffffffff`; they draw their own text (RECORDS through `uIdRecord00`'s pool).
   So `page < 0` is a legal, meaningful state — a port must not clamp it to 0.
2. **A greyed-out row never reaches its handler.** The cursor stops on STEAM STORE, but the jump table
   dispatch at `0x00d292c6` is not entered at all — the unselectable test happens *before* it, so
   `0xd272a0`'s "no spawn" body is effectively dead code on a non-Steam install. The earlier [C] note
   "row 6 spawns nothing" was right for the wrong reason.
3. **Page numbers are assigned per row, not per family** — `uIdOption16` (GRAPHIC SETTINGS) is a
   *sibling* of OPTIONS in the menu yet appears at page `0x29`, above the label dispatcher's `0x27`
   maximum (§10.1), and QUIT (`uIdOption17`) at `0x2a`. The `0x29..0x2c` band therefore is **not**
   "OPTIONS sub-pages" — it is the main menu's own two `uIdOption1x` screens plus two more slots.
   `UI_TEXT_MODEL.md` §11 item 1 is corrected accordingly.
4. Row order on screen matches the jump table index exactly, so the on-screen label order is now known:
   PLAY GAME, GRAPHIC SETTINGS, OPTIONS, CREDITS, RECORDS, SPECIAL FEATURES, STEAM STORE, QUIT.
5. Timing from the run: the front end is reachable ~85 s after process start (splash → save load →
   auto-save notice → movie → title); the menu itself is cheap, the CREDITS screen alone ran 623 s.

Observed sub-lists (labels only, not yet traced — the handlers in §4 are still the [C] map):

- PLAY GAME: `CAMPAIGN`, `DOG TAGS`, `EXTRA CONTENT` (3 rows — so the [P] "SKILLS" guess for
  `0xd26a70` is dead: the row is **DOG TAGS**).
- GRAPHIC SETTINGS (`uIdOption16`, PC-only screen): SCREEN RESOLUTION, FULL SCREEN, DISPLAY FREQUENCY,
  VERTICAL SYNC, FRAME RATE, ANTI-ALIASING, MOTION BLUR, SHADOW QUALITY, TEXTURE QUALITY,
  SCREEN QUALITY — 10 rows, all `[P]` until traced.
- OPTIONS root: CONTROLS, CAMERA, GAME SETTINGS, DISPLAY, AUDIO, AUTO DATA UPLOAD (greyed out,
  unselectable — same pre-dispatch skip as STEAM STORE), KEYBOARD BINDINGS, CONTROLLER BINDINGS,
  DEFAULT — 9 rows.
- RECORDS: horizontal tabs PROFILE, WEAPONS, ENEMIES, MEDALS, EXTRAS (left/right, not up/down — the
  only horizontally-navigated front-end screen).
- SPECIAL FEATURES: COLLECTIONS, CUTSCENES (2 rows).

Still untraced: the five PLAY GAME / EXTRA CONTENT handlers (`0xd28d80`, `0xd26a70`, `0xd28a20`,
`0xd26ae0`, `0xd29910`, `0xd2b120`) plus the innards of every option screen. **Sweep 108 extended the
`rowmap` sweep for this** (16 probes now): the old 15 handler probes plus one probe at the per-frame
label pass `FUN_009c4db0`, which samples `uIdMenu+0x220` on *every* screen that owns a text pool — so a
sub-screen whose row handler is still unnamed gives up its page anyway. The in-game prompt now walks
the ten GRAPHIC SETTINGS rows (without changing values), the nine OPTIONS rows, the five OPTIONS
sub-screens (CONTROLS / CAMERA / GAME SETTINGS / DISPLAY / AUDIO) and both bindings screens, DOG TAGS,
EXTRA CONTENT's AGENT HUNT / MERCENARIES / NO MERCY, and COLLECTIONS / CUTSCENES. CAMPAIGN is skipped
(it starts gameplay). Same command: `scripts/run_trace.sh rowmap`.

> **Status: POSTPONED.** The user asked to defer this run on 2026-10-27. The sweep is validated
> (`re6_sweep.py rowmap --groups-only` → PASS) and the prompt is stored, so it can be picked up at any
> time with no code work; nothing in §4/§10/§11 depends on it. Everything above this note is already
> confirmed live (Sweep 107); only the *sub-screen* pages remain unverified, and §10.1 still carries them
> statically.
