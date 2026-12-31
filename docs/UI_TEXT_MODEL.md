# UI text + menu-item model (Sweeps 102–103)

Companion to `docs/UI_SYSTEM.md` (Sweep 101 = engine/screen baseline; this file = **how a row of
text becomes pixels**, i.e. answers §8 #1–#3 there). Evidence tags: **[C]** = read from BH6.exe code
or data (Ghidra decompile / PE read), **[P]** = inference. All VAs are BH6.exe (image base 0x00400000).

Status: **[STATIC ANALYSIS ONLY]** — nothing here is implemented in the viewer yet.

### What this doc established (short version)

1. A label = `(slot, message id, xyz)` written into a per-screen **pool of 0xa0-byte records**; the
   renderer walks the pool (§1).
2. `.gmd` message files are positional: header + `count` pool offsets, **message id = index + 1** (§2).
3. A menu row is `{label id, icon id, state 0/1/2}` — data, max 13 rows, no geometry (§3).
4. The main menu is uIdMenu **page 0 with 8 rows**, greyed by an enable mask, row 6 Steam-gated (§4).
5. The selection highlight is an `e2d` effect spawned at `table[page].y − cursor*5.1439` (§5).
6. A page's assets live in 17 fixed uIdMenu slots `+0x400…+0x440` (§6).
7. The front-end screen router is **two static tables** (`0x00d29354`/`0x00d2932c`) (§7.2).
8. One inherited method, `SetMessageSource` (`0x0097ca40`, method slot 18), binds a gmd source and
   allocates the pool sized by the class's own `GetTextSlotCount` (slot 20): uIdMenu 813, uIdExtra
   188, uIdCBase 0 (§8.1).
9. The 0xa0 record is fully mapped: colour `+0x0c`, scale `+0x40`, 4×4 transform `+0x50`, two
   positions `+0x20`/`+0x30` (§8.2).
10. Per-class resource roots: `soft\id\common\menu` + `data\id\jpn\menu360` (+ the 5.1439/5.1
    row pitches), and `soft\id\jpn\extra\extra` **or** `extra_dlc` picked by `sGameMan+0x48 > 2`
    for uIdExtra (§8.3).
11. uIdMenu overrides only **9 of 24** method slots — the rest is inherited base behaviour (§8.4).

---

## 1. Text is a pool of records, not a bone

Every `uIdCBase`-derived screen (so every `uIdMenu`, `uIdExtra`, HUD panel) owns a **text-item pool**:

| field | meaning |
|---|---|
| `+0x1f8` (u32) | pool **count** (= slots) |
| `+0x214` (ptr) | pool **base pointer** |
| `+0x208` (ptr) | message source (`.gmd` manager); null = no text at all |
| record | `base + slot*0xa0`, 0xa0 = 160 bytes — full layout in §8.2 |

Record layout [C]:

| offset | size | meaning |
|---|---|---|
| `+0x05` | u8 | flags; **bit 0 = "position was set by code"** |
| `+0x08` | i16 | **message id** (raw, as given by the screen) |
| `+0x0a` | u16 | resolved message index (`FUN_00f49510(msgId)`), 0 = not found |
| `+0x0c` | u32 | **colour**, RGB init `0x00FFFFFF` (`DAT_0179e69c`) |
| `+0x18` | u32 | quantised scale / line height, init **0x100** (=1.0 in 8.8) |
| `+0x20/24/28` | 3×f32 | position A (current) (x,y,z) |
| `+0x2c` | f32 | w of position A, zeroed by `FUN_0097c1e0` |
| `+0x30/34/38` | 3×f32 | position B (move start, for lerping) |
| `+0x40/44/48` | 3×f32 | scale, init (1,1,1) |
| `+0x50..+0x8f` | 4×4 | transform matrix, init identity |

Two setters do all the work [C]:

* `FUN_0097d5e0(this, short msgId, uint slot)` — `slot < count` → `rec+8 = msgId`,
  `rec+0xa = FUN_00f49510(msgId)`. **This is the gmd text binding** (UI_SYSTEM.md §8 #2).
* `FUN_0097c1e0(this, float* xyz, uint slot)` — same guard, then `rec+5 |= 1`,
  `rec+0x20/24/28 = xyz`, `rec+0x2c = 0`.

`FUN_00f49510(msgId)` [C] walks the loaded message table at `this+0x78` (entry stride **0x30**,
count at `this+0x7c`) and returns the entry index where `(entry & 0xfff) == msgId`; **not found
returns 0**. So a screen never draws a string directly — it says "slot 0x226 shows message 0x41 at
(x,y,z)" and the text renderer walks the pool.

Consequences for the port:

* Text slots are **stable per screen** and independent of page: e.g. uIdMenu's five list rows reuse
  `0x226/0x227` every frame — a page change re-binds the same slots to different message ids.
* Any slot with `+0x05 & 1` set and no message id still draws (empty/atlas placeholders) — that is
  how background labels keep their position after a page switch.
* Because the pool is a base-class feature, `uIdExtra`/HUD panels use the identical mechanism —
  one text renderer serves menu and HUD.

## 2. Message files (`.gmd`) — format decoded

`Msg_eng.arc` → `soft\message\mes_*.gmd`, 19 files. Verified layout [C]:

```
0x00 char[4] 'GMD\0'
0x04 u32     version 0x00010202
0x08 u32     language (1 = English)
0x0C u32     per-file hash (mes_system 0x31dcea3a, mes_file 0x31eaaa21)  [P: file id]
0x10 u32     0
0x14 u32     count
0x18 u32     0
0x1C u32[count]  offset into pool; 0xFFFFFFFF = unused id
pool = 0x1C + 4*count: NUL-separated UTF-8 strings
```

**Message id = index + 1** (index 0 = pool offset 0, which is the string returned on lookup miss:
`Yes` in mes_system). There is no separate id table — ids are positional, gaps are `0xFFFFFFFF`.

Spot checks (mes_system_eng): 15 `Chapter`, 16 `Leon`, 17 `Chris`, 18 `Jake`, 19 `Ada`,
20 `Prelude`, 21–28 `Leon/Helena/Chris/Piers/Jake/Sherry/Ada/Agent`, 29–32 `Coach/Nick/Ellis/
Rochelle` (L4D2), 155 `<ICON BTN_A>`, 156 `<ICON BTN_B>`; 2511… `Leon - Costume 2 … can now be
used with the extra content.` mes_file_eng: 64 `Combo Bonus +`, 65 `Limit Breaker`, 550
`Default dog tag.`, 551 `Awarded for clearing Leon's campaign, Chapter 1.`

Inline markup the renderer must handle [C]: `<COL RRGGBBAA>text<COL FFFFFFFF>` (colour span),
`<ICON BTN_A>` (button glyph substitution), `\r\n` (hard line break), and ★/▲/＞ fullwidth glyphs
in the pool. Icons come from the atlas, not the font.

Tool: `scripts/ui_re/gmd.py <file.gmd> [ids…]` (`--self` = built-in check). Counts: mes_system 2814
ids / 1643 used, mes_file 4748 / 4734 used, mes_stage05 11799 (= the largest id space).

Open detail [P]: ids exceed 0xfff in several files, so the `& 0xfff` mask in `FUN_00f49510` cannot be
the whole id — either the loaded manager is a per-context subset (one message file at a time) or
the entry stores a file-local id plus flags. Resolve with a runtime dump of `this+0x78`.

## 3. The row model: `uIdMenu::setItemEntry`

`FUN_009c0210(this, index, labelId, iconId, alt, state)` [C] — behind the sId thunk
`FUN_0055f260` (which forwards to the live menu object in `DAT_017cf478`, guard `+0x4550 != 0`).

* guard: page (`+0x220`) ≥ 0 and `index < 0xd` → **max 13 rows** (matches `setItemCount` clamp 0xd
  in `FUN_009c01d0`).
* row record = `this + index*0x18 + 0x264`:
  `+0x264 labelId`, `+0x268 state`, `+0x26c iconId`, `+0x270 altId` (overlaps the same 0x18 stride
  — one 4-dword row).
* `state` is clamped to **0 / 1 / 2** — 0 = normal, 2 = greyed/disabled (the caller passes 2 for
  locked rows). `-1` as `altId` = leave unchanged.

So a menu row is data, not geometry: `{label, state, icon}` per index, and the 5-row list layout
that `FUN_009bb030` writes (x = −24.516, z = −110.999, y = 20 / 34.76 / 45.0 / 55.24 / 65.47,
slots 0x226/0x227) is just the on-screen projection of rows 0–4.

## 4. Main menu = uIdMenu page 0, **8 items** (UI_SYSTEM.md §8 #3)

`uIdStartUp00` (size 0x5e8, vt 0x015a56d8) [C]:

* `0x00a04f60` (its enter/attach): `+0x48 = sGameMan+0x38` (remembered cursor), **`+0x4c = 8`**
  (item count), `+0x54 = 0`, `+0x5e1 = 0`; then the three sId thunks —
  `0x00560460(page 0)`, `0x0055f240(count 8)`, `0x0055f2a0(cursor)`; tail-call `0x00a01e60`.
* `FUN_00a01e60` (label setter, runs while `+0x174 == 0`): for `i < +0x4c`:
  `state = (mask & 1<<i) ? 0 : 2`, then
  `setItemEntry(i, byte[0x01766e38 + i], -1, -1, state)`.
  `byte[0x01766e38 …]` = `00 01 02 03 04 05 06 07` — **row kind ids 0…7 in menu order** (the byte
  table continues into unrelated u16 data after the 8th byte, so only these 8 bytes are the menu).
* extra condition: if `FUN_00528d90()` ≠ 0 the state of **item 6** is forced to 2.
  `FUN_00528d90` = `SteamAPI_IsSteamRunning() && SteamUser()->LoggedOn()` negated → **item 6 is
  the online-only entry (greyed/dimmed whenever Steam is offline)**. On a port without Steam it
  must be permanently disabled, exactly like the native game.
* per-item enable mask lives at `uIdStartUp00+0x50` (bit i ↔ row i), so "labels 1, 6, 7 were
  missing" is not an id bug: rows disappear because their mask bit is clear (progression/unlock)
  or because row 6 is Steam-gated.

`0x00a01ee0` = the same screen's state machine (jump table on `+0x39`, 0xa states) — the item→action
mapping for the 8 rows is still open (§7).

## 5. Cursor highlight = an e2d effect, not a part animation

`uIdMenu::setCursor` `FUN_009c0270` → `FUN_009b9240(this, style)` [C] (this is also the answer to
"what animates the selected row"):

* per-page anchor table **`0x0175c0c0`**, stride 0x10 = `{f32 x, f32 y, f32 z, u32 0}`, z is
  always −80.0.
* `y = table[page].y − cursor*5.1439` → **row pitch 5.1439** (page 0 anchor y = 4.874,
  x = 12.4457; page 0x20 → x = −36.0, y = 5.4; page 0x25 → x = −56.3, y = 22.6).
* overrides: page 0x26 when `sGameMan+0xac == 0x50` and `sGameMan+0xb4 & 1` → pitch 5.1 offset by
  5.1; page 0x1f adds `DAT_0159becc[cursor]`.
* spawns 2 e2d instances per update from `effect\e2d\009f\rt009f_00..03` (styles 0/1) or
  `rt009f_06/07` (styles 2/3, page 0x26 only), keeps the first, destroys the previous pair at
  `+0x4c4/+0x4c8`, sets `+0x50/54/58 = x/y/z−31`, `+0x5c = 0`, `+0x100 |= 0x200`.
* gated by `DAT_0159be18[page] >= 0` — that per-page int table is the **"does this page have a
  cursor"** table (`-1` = no cursor, e.g. pages 4, 0x14, 0x16…). Values are *styles*, so a page's
  cursor look is a single byte in a static table — trivially data-driven in the port.

## 6. uIdMenu asset slots (what a page actually loads)

`FUN_009c5110` (cleanup) releasing every slot reveals the full slot map [C]:

* `+0x400 + 4*k`, k = 0…16 (17 slots: backdrop `.mod`, camera, `scr_sel_l_*`, `light_sel_l_*`,
  `model_sel_*` pair, `model_sce_*` set, `s2000`, `scenario_select_main`, `menu_05`…)
* effect handles `+0x4c4`, `+0x4c8` (cursor), `+0x4cc`, `+0x4d0` (uIdExtra child)
* every loaded asset object carries a life state at `asset+0x10 & 7`; **1 or 2 = still alive**, any
  other value ⇒ the slot is nulled. The port can reuse this as an asset-handle table verbatim.

## 7. Two adjacent machines (decoded while chasing the row→action map)

### 7.1 `FUN_00a01ee0` = unlock-notification reveal, **not** the row dispatch

State `+0x39` (0…10) → dword jump table `0x00a020c0` = {0xa01ef9, 0xa01f08, 0xa01f82,
0xa01fd7, 0xa02016, 0xa02072, 0xa01fd3 ×4, 0xa020ab} [C]. The state-1 block walks a
**16-bit reveal mask `+0x3d8`** (`mov eax,1; shl eax,cl; test [esi+0x3d8],eax`, scanning bits
0…15 at `0xa01f20`), revealing the set entries one at a time with two timers `+0x3e0` / `+0x3e4`,
frame delta from `DAT_0186e1b4 + 0x10234`, thresholds **0.1** (`0x01734740`), **60.0**
(`0x01599cec`), **1.0** (`0x01510398`), and `+0x3d4` = "reveal active" flag. Calls
`FUN_009756b0` / `FUN_00975380` / `FUN_009756c0` and `FUN_00974040(this, -1, 1)`; state 10 returns
"done" in AL. So **this is the badge/"new content unlocked" ticker** that plays over the main menu —
it is the consumer of the 16-bit unlock mask, not the item→action map.

`FUN_00a032a0` (called at the top of `0x00a04f60`) is the matching **reset**: it zeroes
`+0x160, +0x164, +0x168, +0x16c, +0x170, +0x174, +0x178, +0x3d4, +0x3d8` and then walks the
cDemoStartUp list (`DAT_017cf454+0x1008` entries via `0x00551020`, keeping the ones whose first
dword == 1) to rebuild that same mask.

### 7.2 cDemoStartUp = the real front-end dispatcher (10 handlers for 0x5c states)

`cDemoStartUp::move` `0x00d29050` [C]: state byte at **`+0x5`**, range 0…0x5b, mapped through the
byte table `0x00d29354` (0x5c bytes) onto a **10-entry** dword table `0x00d2932c`:

| group | handler | covered states (`+0x5`) |
|---|---|---|
| 0 | `0x00d29073` | 0, 2 |
| 1 | `0x00d29176` | 1 |
| 2 | `0x00d291b4` | 3 |
| 3 | `0x00d292c6` | 4 |
| 4 | `0x00d2922b` | 5 |
| 5 | `0x00d29232` | 10 |
| 6 | `0x00d2923b` | 30 |
| 7 | `0x00d290c9` | 90 |
| 8 | `0x00d2924c` | 91 |
| 9 | `0x00d29327` | everything else (return) |

The group-0 handler then does a **second** dispatch on `DAT_017cf454 + 0x5c` (1…0x12) through byte
table `0x00d293c0` = `00 01 00 02 03 03 03 03 03 03 03 03 03 03 03 03 03 03` onto
dword table `0x00d293b0` = {`0x00d290c5`, `0x00d29090`, `0x00d290fd`, `0x00d29153`} — i.e. sub-state
1 and 3…0x12 share `0x00d29153`, sub-state 2 hits `0x00d29090` (which just clears `+0x5c = 0`).
That is the **top-level screen router**: one byte in `sGameMan`=DAT_017cf454 selects the front-end
screen, which makes the port's own screen enum a direct transcription of two small tables.

## 8. Sweep 103 — pool allocator, record layout, per-class resource roots

### 8.1 `SetMessageSource` is the whole text setup, in one inherited method

`FUN_0097ca40` = method slot **18** of *every* Id class (its address is the 19th dword of 82
different class tables, so no caller ever hard-codes it) [C]:

```
uIdCBase::SetMessageSource(msgSrc):
  if (this+0x208) release(this+0x208);  this+0x208 = 0
  if (!msgSrc) return
  this+0x208 = msgSrc;  addref(msgSrc)                      // message manager, NOT a flag
  release(this+0x214)                                       // old text pool
  this+0x1fc = *(int*)(msgSrc + 0x7c)                       // #messages in this source
  n = (*(int (__thiscall**)(void*))(*(int*)this + 0x50))(this)   // virtual slot 20
  this+0x1f8 = n                                            // #text slots
  blk = alloc(n == 0 ? 0x10 : n*0xa0 + 0x10)                // header dword = n at blk[-0x10]
  base = blk + 0x10
  for (i = n-1; i >= 0; --i) ctor(base + i*0xa0)             // FUN_00d7d600
  this+0x214 = base
```

So **slot 20 = `GetTextSlotCount()`**, and it is per class [C]:

| class | slot 20 | text slots |
|---|---|---|
| `uIdCBase` | `0x00bd2e30` (`return 0`) | 0 — a unit with no text |
| `uIdMenu` | `0x009c2630` (`return 0x32d`) | **813** |
| `uIdExtra` | `0x0098c730` (`return 0xbc`) | **188** |

Corrections to Sweep 102: `+0x208` is a *pointer* to the message manager (released with
`FUN_00f34b60`, addref `FUN_00f34b50`), `+0x1fc` = message count, `+0x218` = a second allocation
freed by the destructor, and the pool array is a **refcounted MT object** whose element count lives
at `base-0x10` — which is why the dtor tests `[ecx-0x10]` before releasing.

### 8.2 The 0xa0-byte text record, fully

From the record constructor `FUN_00d7d600` [C] (record vtable `0x016ae184`):

| off | type | init | meaning |
|---|---|---|---|
| `+0x00` | ptr | `0x016ae184` | record vtable (own small class) |
| `+0x04` | u32 | 0 | flags (bit 0 = "position set by code", written by `FUN_0097c1e0`) |
| `+0x08` | u16 | 0 | **message id** |
| `+0x0a` | u16 | 0 | resolved message index (`FUN_00f49510`) |
| `+0x0c` | u32 | `DAT_0179e69c` = **0x00FFFFFF** | **colour (RGB, white)** |
| `+0x18` | u32 | **0x100** | quantised scale/line-height (256 = 1.0 in 8.8) |
| `+0x20/24/28` | 3×f32 | `DAT_0186dd80/84/88` = (0,0,0) | position A (current) |
| `+0x30/34/38` | 3×f32 | same | position B (start of a move, for lerping) |
| `+0x40/44/48` | 3×f32 | `DAT_017a6930..38` = **(1,1,1)** | scale |
| `+0x50..+0x8f` | 4×4 | `DAT_017a69e0..` = identity | **transform matrix** |
| `+0x90` | u8 | 0 | trailing flag |

That is everything a text renderer needs: colour, scale, matrix, and two positions (so a label can
animate without touching the string). `+0x0c = 0x00FFFFFF` also explains `<COL RRGGBBAA>` in the
gmd strings — the markup multiplies into this field.

### 8.3 Per-class resource roots (slot 19 / slot 21)

Slot 21 returns a pointer to a **class constants block** = string + floats; slot 19 returns the
"hard" (`data\id\…`) root used for `.mod`/`.mrl` loads [C]:

| class | slot 21 (`soft\…` root) | block that follows | slot 19 |
|---|---|---|---|
| `uIdMenu` | `soft\id\common\menu` | `0.4603, 29.5, −48.5, −41.0`, then `effect\sdl\menu\menu_12` | `data\id\jpn\menu360` + **5.1439, 5.1** |
| `uIdExtra` | `soft\id\jpn\extra\extra` — or `…\extra_dlc` when `sGameMan+0x48 > 2` | — | `data\id\jpn\extra\extra360_dlc` |

Two consequences:

* The **5.1439 / 5.1** used by the cursor effect (Sweep 102 §5) are literals stored next to the
  `menu360` path — the row pitch is a per-class constant, not something derived from the layout.
* `uIdExtra` has an **`extra` vs `extra_dlc` switch** driven by the front-end menu id
  (`sGameMan+0x48 > 2`): the Mercenaries / No Mercy panels after that point come from the DLC set.
  The port must load `extra360(_dlc)` accordingly instead of assuming one panel atlas.

### 8.4 uIdMenu overrides only **9 of its 24 method slots**

Diffing the uIdMenu table `0x0159ca58` against `uIdCBase` `0x01598db8` [C]:

| slot | uIdMenu | meaning |
|---|---|---|
| 0 | `0x009c2930` | destructor |
| 4 | `0x009c2620` | GetDTI → `0x017e57d4` |
| 5 | `0x009c0a70` | move/update (Sweep 102 §5) |
| 8 | `0x009c5110` | cleanup: release 17 asset slots + 4 handles |
| 15 | `0x009b8bf0` | **ReleasePageAssets** — for each of `+0x400…+0x440`: `asset+0x10 &= ~0x2000`, call `asset->vtbl[0x3c]` (release), null the slot |
| 17 | `0x009c0390` | stage thumbnails (Sweep 101) |
| 19 | `0x009b9150` | fade/hide gate on `DAT_017d0564` + `data\id\jpn\menu360` |
| 20 | `0x009c2630` | `GetTextSlotCount` = 0x32d |
| 21 | `0x009c2640` | `soft\id\common\menu` root |

Everything else (input, layout, text drawing, transform) is **inherited** — so a port of the whole
menu system is 9 behaviours plus the base text renderer, not a per-screen rewrite.

### 8.5 Correction: the 5-row list runs along **X**

`FUN_009bb030` re-read from disassembly [C]: the accumulator starts at **20.0** (x), steps
+14.7628 once then +10.2354 → x = 20.0 / 34.76 / 45.0 / 55.24 / 65.47, with **y = −24.5159**
(`0x159c858`) and **z = −110.999** (`0x159c854`) fixed. Slot 0 sits at (0, 0, −648.2406); slot
`0x263` follows the live cursor position `DAT_0186dd80/84/88` with z − 31.0.

Also: the loop writes **the same slots** `0x226` (msg `0x41`) and `0x227` (msg `0x40`) five times,
changing only the position, so only the last write survives. Either this function is vestigial in
the shipping build (uIdMenu never sets `+0x208`… now known to be the message source, so it is set
only if a source is bound) or the five rows come from somewhere else. [P] Treat the geometry as
good, the slot assignment as *not* the per-row binding.

### 8.6 `uIdBase` state block (from `FUN_0097d330`)

Ctor writes two **identity 4×4 matrices** at `+0x170` and `+0x1b0` (`DAT_017a69e0..`), `+0x160 =
0x100`, `+0x204 = 1.0`, `+0x58 = 0`, `+0x1f5 = 1`, `+0x1f1 = 0`, `+0x38 = 0`, plus a self-registration
`FUN_00f12370(DAT_0186e5f4, this, 0, 0)`. The two matrices are the local/world transform pair —
the same "record transform" idea as the text record, one level up.

## 9. Open questions (Sweep 104+)

**Status (Sweep 106):** #2 narrowed to ~50 functions (`UI_SYSTEM.md` §10.1 + §11 below: every page now
has a named class and the label pass has a page → handler table), #5 half-answered (block layout and
lifetime now exact, §11.2 — one contiguous block, records freed by record 0's dtor). **#1 is solved
statically** — see §11.3 below; the only runtime item left is the on-screen label order, traced by
`scripts/run_trace.sh rowmap`. #3, #4, #6 remain open.

1. Row → action: not in `FUN_00a01ee0` (see §7.1). Chase it through the group-1/2/3 handlers
   (`0x00d29176`, `0x00d291b4`, `0x00d292c6`) which run while the main menu is up, and the uIdMenu
   cursor field `+0x22c` / result field `+0x228`.
2. Where the *other* pages bind their labels: `FUN_009bb030` only covers the shared 5-row list
   (slots 0x226/0x227, messages 0x41/0x40). Find the per-screen setters for StartUp01/02/30/31/32
   (expect `FUN_0097d5e0` calls with page-specific slots; `code\callers.py 0x0097d5e0` is 1.2 MB of
   xrefs — filter by caller VA range 0x009a0000–0x00a30000 first).
3. `FUN_00f49510`: dump `this+0x78` at runtime to settle the `& 0xfff` id-space question (§2).
4. Confirm what `msg 0x40/0x41` mean in the menu context: they are unused in mes_system but
   `Combo Bonus +` / `Limit Breaker` in mes_file → tells which gmd the Mercenaries pages load.
5. Text renderer itself: who consumes the pool (find the draw that walks `+0x214` records, applies
   `<COL>`/`<ICON>` spans, and picks glyph quads from the `_BM_NOMIP` atlas). The record is now fully
   known (§8.2) and the record class has its own vtable `0x016ae184` — start from that table's slots
   and from refcount users of the pool object, since `0x0097d5e0`/`0x0097c1e0` only *write*.
6. Which of `data\id\jpn\extra\extra360` vs `extra360_dlc` ships in `Extra.arc`/`Extra_DLC.arc`,
   and whether `jpn` is locale-independent on PC (needed to hardcode the port's paths safely).

## 10. Tooling

* `scripts/ui_re/gmd.py` — GMD reader/lookup (§2), `--self` self-check.
* Tables re-dumped here: `DAT_0175c0c0` (cursor anchors), `DAT_0159be18` (cursor style/page gate),
  `0x01766e38` (main-menu row kinds), main-menu state machine `0x00a020c0`, front-end router
  `0x00d29354`/`0x00d2932c`/`0x00d293c0`/`0x00d293b0`, uIdStartUp00 table `0x015a56d8`,
  uIdMenu `0x0159ca58`, uIdExtra `0x015996d8`, uIdCBase `0x01598db8`, text-record class `0x016ae184`.
* Handy dumps used repeatedly (no script needed): `python3 -c` over `re6dis.rd(va,n)` for floats —
  `0x159c850/0x159c84c/0x159c854/0x159c858` (list layout), `0x159c73c`/`0x1599774`/`0x159978c`
  (resource-root blocks), `0x186dd80` (spawn position base).

---

## 11. Sweep 106 — page constants closed; text-pool block layout confirmed

The full **page → screen-class table** now lives in `UI_SYSTEM.md` §10.1 (method: vtable **slot 5** is
the screen's *enter* method, and *that* method is the `setMenuPage` caller, so all 96 static callers of
thunk `0x00560460` resolve to class names). Three consequences for the text layer:

1. **The OPTIONS-family pages are `0x0c`–`0x11` (uIdOption10…15) and `0x29`–`0x2c` (uIdOption16…19).**
   Ten pages, not six. Pages `0x29`–`0x2c` are **above the label dispatcher's `0x27` maximum**, which is
   why the per-frame label pass `FUN_009c4db0` sent them to the default handler and why the special
   case at `0x009c4e54` (`page == 0x29 || 0x2b || 0x2c` → slot `0x263`, message `0xbc`) exists.
   **Correction from the live run (Sweep 107, §11.4):** `0x29` and `0x2a` are *not* OPTIONS sub-pages —
   they are the main menu's own rows **GRAPHIC SETTINGS** (`uIdOption16`) and **QUIT** (`uIdOption17`),
   siblings of OPTIONS in the same 8-row list. Only `0x0c`–`0x11` are reached from inside OPTIONS.
2. **Per-page labels (§9 #2) now have a finite search space**: for each page in the §10.1 table, the
   setter is inside the enter/update methods of the *named* class, not in a global dispatcher. Start
   from vtable slot 5 (enter) and slot 12 (update) of the specific class and look for
   `FUN_0097d5e0(this, msgId, slot)` calls — that is ~50 functions instead of 1.2 MB of xrefs.
3. **Pages `0x04, 0x06, 0x07, 0x08, 0x13, 0x16, 0x17, 0x1a` are never passed to `setMenuPage`**, so no
   label set can ever be dispatched for them; their rows in the label dispatcher's switch are dead
   (page `0x04` even has a dedicated label handler — a live check at runtime is worth one pass).

### 11.1 The label pass: page → handler table

`FUN_009c4db0` = uIdMenu's per-frame label pass. Page space is `3…0x27` (37 entries, byte table
`0x009c50e8`), dispatched through 13 stubs (jump table `0x009c50b4`, `0x009c4f47 + 9i`):

| page | handler | page | handler |
|---|---|---|---|
| 0x03 | 0x009c42a0 | 0x1f | 0x009c46d0 |
| 0x04 | 0x009c0e50 | 0x21, 0x23 | 0x009c4950 |
| 0x07, 0x08 | 0x009c44a0 | 0x24 | 0x009bee60 |
| 0x14 | 0x009bd220 | 0x25 | 0x009c4ac0 |
| 0x18 | 0x009be100 | 0x27 | 0x009bf8d0 |
| 0x19 | 0x009be530 | default (all other pages) | 0x009c3d10 |
| 0x1b | 0x009c1cf0 | | |

Raw dispatch data (so the table is self-checkable): `0x009c50e8[37]` =
`00 01 0c 0c 02 02 0c 0c 0c 0c 0c 0c 0c 0c 0c 0c 0c 03 0c 0c 0c 04 05 0c 06 0c 0c 0c 07 0c 08 0c 08 09 0a 0c 0b`
(index = page − 3, value = handler slot, `0x0c` = default), jump table `0x009c50b4[13]` = `0x009c4f47 + 9i`.
Note the correlation with §10.1 of `UI_SYSTEM.md`: the pages that get a bespoke handler are exactly the
ones that carry custom text (`0x14` extra content, `0x18/0x19` records, `0x1b` special, `0x24/0x25/0x27`
select grids). Pages `0x0c`–`0x11` (the six OPTIONS screens) deliberately fall to the **default**
handler, i.e. they are plain 5-row lists **[P]** — which would mean their labels come from the shared
`0x226`/`0x227` slot pair rather than page-specific setters, and only the *value* strings (which gmd)
differ per page. [C] for the handler routing, [P] for that label conclusion.

### 11.2 The pool block header is the slot count `n` — and record 0's dtor frees the block

From `0x0097ca40`'s allocation path [C] (`esi` = virtual slot 20, `GetTextSlotCount`):

```
0097cabd  [this+0x1f8] = n                     ; n slots
0097cac5  if (n == 0)  block = DAT_0181433c->vt[0x20](0x10)     ; header-only, uIdCBase case
0097cada  else         block = FUN_00d7d5b0(n*0xa0 + 0x10)
0097cb05  *block = n                           ; header dword at base−0x10 = COUNT
0097cb08  pool = block + 0x10
0097cb0e  for (i = 0; i < n; i++) FUN_00d7d600(pool + i*0xa0)   ; construct n records of 0xa0
0097cb21  [this+0x214] = pool                 ; base points at record 0
```

So §8.1 was right and this sweep only adds the *lifetime* mechanic: the pool is **one block**
(`n*0xa0 + 0x10`) whose header stores `n`, and the release path branches on that header not because of a
refcount but because it doubles as the "were the records constructed?" test —
`if (pool−0x10 != 0) ((void(**)(int))pool)[0](3)` runs a **deleting dtor on record 0**, which frees the
whole block (header included); the `else` path (n == 0, i.e. uIdCBase) frees the bare 16-byte block via
`DAT_0181433c->vt[0x24]`. Two consequences: the 0xa0 records are never freed individually, and the text
renderer (§9 #5) can walk every record from one base pointer + index — there is no per-record allocation
table to chase.

### 11.3 Row → action, answered (Sweep 106)

`sGameMan+0x38` is the selected main-menu row and `0x00d292c6` (inside the group-1 handler of
`cDemoStartUp::move`, `0x00d29050`) is a plain bounds-checked dispatch on it:

```
00d292c6  mov edx,[0x017cf454]      ; sGameMan
00d292cc  mov eax,[edx+0x38]        ; row
00d292cf  cmp eax,7
00d292d2  ja  0x00d29323            ; out of range -> no action
00d292d4  jmp [eax*4+0x00d293d4]    ; table: 0xd292db 0xd292ed 0xd292e4 0xd292f6
                                    ;        0xd292ff 0xd29308 0xd29311 0xd2931a
```

Each stub pops and tail-jumps to a group handler, which settles the map (§4 of `UI_SYSTEM.md`):

| row | handler | what it opens |
|---|---|---|
| 0 | 0xd28eb0 | PLAY GAME → `sGameMan+0x40` |
| 1 | 0xd26520 | `uIdOption16` |
| 2 | 0xd26be0 | OPTIONS (`uIdOption10-15,18,19`) |
| 3 | 0xd26dc0 | CREDITS |
| 4 | 0xd26f00 | RECORDS (`uIdRecord00`) |
| 5 | 0xd28bb0 | SPECIAL CONTENT (`uIdSpecial00`) |
| 6 | 0xd272a0 | nothing spawned (Steam-gated row, §3) |
| 7 | 0xd27360 | `uIdOption17` |

Why it was hard to find earlier: the row list is **built at runtime**. `uIdStartUp00`'s setup
`0x00a032a0` fills rows at `this+0x17c` (stride `0x44`, kind at `+0`, unlock bitmask at `+4`) with the
count at `this+0x170`, capped at 10, driven by the `sGameMan+0x1008` entry list — so the index space is
dynamic while the dispatch table is static and only 8 wide. Consequence for the port: **read the row
count from the row array, never assume 8**, and treat the row *kind* byte (1/2/3) as the row flavour.

Live confirmation (optional, one run): `scripts/run_trace.sh rowmap` — Sweep 106 probes at the dispatch
plus all 14 handler entries, logging `sGameMan+0x38/0x40/0x48/0x50/0xac`, the current uIdMenu page and
the handler hit, with the in-game prompt printed by `run_trace.sh --list`.

### 11.4 The live page map (Sweep 107) — and `page = −1`

The `rowmap` trace was run against the real game: each main-menu row entered once, backed out, with
`uIdMenu+0x220` sampled at the dispatch and at the handler. Result (`UI_SYSTEM.md` §11 has the full
table): `0x01` PLAY GAME, `0x0c` OPTIONS, `0x12` SPECIAL FEATURES, `0x29` GRAPHIC SETTINGS
(`uIdOption16`), `0x2a` QUIT (`uIdOption17`), and **`0xffffffff` for CREDITS and RECORDS**.

That last one matters for the text layer: **`page = −1` is the documented way to say "this screen does
not use the uIdMenu text pool at all"**. CREDITS and RECORDS thus never run the per-frame label pass
`FUN_009c4db0`'s switch — RECORDS has its own pool in `uIdRecord00` and CREDITS draws from its own
records. So the label pass is entered only when `0 <= page <= 0x27` *and* the screen forwarded a pool;
a port that treats `page` as unsigned will send these two screens through the default label handler and
overwrite their text.

Consequences checked against §10.1: the page → class rows for `0x29`/`0x2a` (`0x9db730` /
`0x9dc280`) are right, but their *reachability* is via main-menu rows 1 and 7, not via OPTIONS. The
AUTO DATA UPLOAD and STEAM STORE rows are greyed out and, like any unselectable row in this front end,
are skipped before `0x00d292c6` dispatches — they spawn nothing and set no page, which is why the
OPTIONS 9-row list maps onto only 6 live pages plus the bindings entry points.

**Status of the second trace pass:** the Sweep 108 run that would page-map these sub-screens is
**POSTPONED (2026-10-27, user request)** — the sweep is wired and `PASS`es validation, but nothing here
is blocked by it: every statement above is either static [C] or confirmed in the Sweep 107 run. Resume
with `scripts/run_trace.sh rowmap`; see `UI_SYSTEM.md` §11 for what to walk.
