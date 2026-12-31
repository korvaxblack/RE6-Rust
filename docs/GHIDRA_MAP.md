# BH6.exe Ghidra map (RE facts cheat sheet)

Binary: `../BH6.exe` (relative to the project root), PE32 x86, image base
`0x00400000`. Ghidra project contains `/BH6.exe`. All facts below came from
decompiles/disasm of that binary (Dec 2026); verify if something looks odd.

## How to query

```bash
# fast raw-PE queries (instant, no server):
python3 scripts/peek.py str em1000            # ASCII strings -> VA
python3 scripts/peek.py ptr 0x01530f10        # 32-bit pointer values -> ref VAs
python3 scripts/peek.py bytes 4a7d01dc        # raw byte pattern -> VAs
python3 scripts/peek.py read 0x01454c00 128   # hex + ascii dump
python3 scripts/peek.py off 0x00950ac0        # VA -> file offset (and `va <off>`)

# PyGhidra MCP (start server first: scripts/start-pyghidra-mcp.sh, port 8000):
python3 scripts/peek.py decompile 0x00950ac0
python3 scripts/peek.py disasm 0x00950ac0 60
python3 scripts/peek.py xref 0x01530f10
```

MCP pitfalls learned the hard way:
- `search_code` hangs / times out — never use it; grep raw bytes with `peek.py bytes`/`str`.
- `decompile(addr)` returns a dict; code is under `['code']` (the `Sweep.decompile`
  helper in `scripts/re6_sweep.py` returns `tool(...)["result"][0]`).
- `read_bytes` caps at 8192 bytes per call.
- Ghidra cross-references are sparse for this binary (many pointer tables live in
  .rdata and are not auto-analyzed) — raw `ptr` scans are often the reliable path.
- PE section mapping: `.text` rva 0x1000 ptr 0x400, `.rdata` rva 0x1102000 ptr
  0x1100600, `.data` rva 0x1338000 ptr 0x1336400, `.rsrc` rva 0x1479000 ptr
  0x13bee00. `peek.py` parses sections dynamically.

## Tables (global data)

| Item | Address |
|------|---------|
| Action table (`ACTION_COUNT=717`, rows 0–704 player; 705+ enemy metadata) | `0x0176AB90` |
| Action callback table | `0x01769DB8` |
| Parameter table (`PLAYER_ACTION_COUNT=705`) | `0x0180BA88` |
| Mercenaries combo tier table | `0x0179858C` |
| Mercenaries hit/score table (handoff open item) | `0x017984C0` |
| `uEm1000` weapon mount table (`+0x3a74`, `0x60` stride, lookup `FUN_0094dd70`, attach `FUN_0094dca0`, Euler `FUN_00fa5880`; full math in `ENEMY_WEAPONS_AND_AI.md`) | `0x017497B0` |

## Motion system (LMT playback)

- Motion ID encoding: `bank = motion >> 8` (0..15), `slot = motion & 0xff`.
  Decoded in `FUN_00950ac0`: bank table pointer at `entity + 0x3d28` (16 entries);
  bank entry has block table at `+0x68`, block count `u16[tbl+6]`, block pointers
  `tbl + 0xc + slot*4`.
- Bank table install: `FUN_0094e320(this, resource, bankIdx)` stores the resource
  at `*(this+0x3d28)+bankIdx*4`; resource handler `FUN_00959c80(entity, res,
  bankIdx)` allocates `0x40` table via `FUN_00e680d0` when the resource type chain
  matches `DAT_017c140c` (LMT).
- Play helpers: `FUN_0095c130(lower, upper, …)` and `FUN_0095c1d0(lower, upper, …)`
  (8 stack args, `ret 0x20`, ECX=this). Lower goes to layer 0, upper to layer 1 via
  `FUN_0094cf80(this, layer, motion, …)`, which skips if that layer already plays
  the motion. `FUN_0095c270` / `FUN_0095c300` = single/additive layer motion.
- Em1000 bank tables are populated from `uEm1000` resource lists (`0x1530f10`,
  33 8-byte `(path_ptr, dti_ptr)` entries; `0x1531020`, 15 entries):
  `FUN_005ebe90` walks `vtable+0x9c` (`0x6561c0`) with count `vtable+0xa0` (`33`);
  `FUN_0094f1b0` walks `vtable+0x210` (`0x6561d0`) with count `vtable+0x214` (`15`).
  Both increment the bank index for every LMT DTI entry (including null paths),
  giving the exact `uEm1000` bank table:
  - **Bank 0** = `em1000_g00.lmt` (common damage staggers, knockdowns, deaths)
  - **Bank 1** = `<NULL>` (runtime weapon/attachment from `+0x3a5c`, or `mot_tmp` `em1000_gcca`)
  - **Bank 2** = `em1000_ghga.lmt` (default unmutated Wait/Walk/Run/Kick locomotion!)
  - **Bank 4** = `em1000_gkama.lmt` (sickle/kama weapon attacks)
  - **Bank 11 (`0xb`)** = `em1000_gcob.lmt`
  - **Banks 5–10, 12–13** = `<NULL>`, populated by `FUN_0066db10` from mutated
    child-part objects (`+0x422c/+0x4230/+0x4234/+0x4238/+0x423c`, `uEm2200`-family).
    `0x8xx`/`0xdxx` motions are **only** for mutated variants; unmutated `uEm1000`
    uses Bank 2 (`0x2xx`) for locomotion/kicks and Bank 0 (`0x0xx`) for damage/deaths!

## uEm1000 action classes → motions (unmutated default branch verified)

uEm2200/uEm1000 class DTIs: `uEm1000 = 0x17d5084` (vtable `0x1532c18`, instance
ctor `0x6927d0`, res list `0x1530f10`, mot_tmp list `0x1531020`, res handler
`vt+0xa4 = 0x00ad06b0` → `FUN_00959c80`); `uEm2200 = 0x17d54a4` (vtable
`0x1535248`, res list `0x15318e0`, count `0x12`); `uEm2210 = 0x17d3b84`,
`uEm2220 = 0x17d3524`. Note: `uEm1000` is J'avo (`s1200` Mercenaries enemies);
`uEm5000` is the classic zombie class.

| Class | name VA | vtable / update | unmutated motions (bank -> LMT, slot) |
|-------|---------|-----------------|---------------------------------------|
| `cEm1000ActWait` | `0x0153a278` | `0x01535e50` / `0x695190` | `0x200/0x201` (Bank 2 `em1000_ghga`, slot 0, 111 f loop 0); mutated uses `0x800/0x500/0x600/0x400` |
| `cEm1000ActWalk` | `0x0153a288` | `0x01535e78` / `0x695a30` (`0x695f04`) | `0x202/0x203` (Bank 2 `em1000_ghga`, slot 2, 67 f loop 0, rm 165.4 cm, rate table `0x1530e20` = 0.9–1.05) |
| `cEm1000ActRun` | `0x0153a2ac` | `0x01535ec8` / `0x696240` (`0x696575`) | `0x204/0x205` (Bank 2 `em1000_ghga`, slot 4, 46 f loop 0, rm 318.0 cm, rate 0.90–0.95) |
| `cEm1000ActAtkKick` | `0x0153b54c` | `0x01537b4c` / `0x6a6ca0` (`0x6a6ddf`) | `0x25a/0x25b` (Bank 2 `em1000_ghga`, slot 90, 156 f, `events0` bit 30 track f0..30, bit 2 hit f55..66) |
| `cEm1000ActAtkKamaL` | `0x0153affc` | `0x015373bc` / `0x6a31a0` | `0x414/0x415` (Bank 4 `em1000_gkama`, slot 20) |
| `cEm1000ActAtkOneHand` | `0x0153b464` | `0x01537a0c` / `0x6a6260` | `0x154–0x159` (Bank 1 weapon attachment `+0x3a5c`) |
| `cEm1000ActDmgHead` | `0x0153bf70` | `0x01538a60` / `0x6b1010` | `0x00e/0x00f` front (Bank 0 `em1000_g00`, slot 14, 198 f), `0x010/0x011` back (slot 16, 138 f) |
| `cEm1000ActDmgBody` | `0x0153bf84` | `0x01538a88` / `0x6b1680` | `0x022/0x023` front (Bank 0 `em1000_g00`, slot 34, 158 f), `0x020/0x021` back (slot 32, 201 f) |
| `cEm1000ActDeadFaceDown` | `0x0153c560` | `0x01539430` / `0x6bc020` | `0x0c6/0x0c7` (Bank 0 `em1000_g00`, slot 198, 178 f) |
| `cEm1000ActDeadFaceUp` | `0x0153c548` | `0x01539408` / `0x6bbaf0` (`0x6bbc39`) | `0x0c8/0x0c9` (Bank 0 `em1000_g00`, slot 200, 168 f) |
| `cEm1000ActDeadKuzure` | `0x0153c578` | `0x01539458` / `0x6bc560` | `0x0ca/0x0cb` (Bank 0 `em1000_g00`, slot 202, 163 f) |

## LMT assets for em1000 (extracted)

`extracted_assets/uEm1000Base/soft/chara/em/em1000/motsoft/`:

| File | Bank | Verified role |
|------|------|---------------|
| `em1000_g00.lmt` | 0 | Damage staggers (`14/16` head, `32/34` body), knockdowns (`86`), deaths (`198` face down, `200` face up, `202` collapse). |
| `em1000_ghga.lmt` | 2 | Unmutated locomotion + kicks: `0/1` Wait (111 f loop 0), `2/3` Walk (67 f loop 0, rm 165.4 cm), `4/5` Run (46 f loop 0, rm 318.0 cm), `90/91` AtkKick (156 f). |
| `em1000_gkama.lmt` | 4 | Sickle/kama weapon motions (`20/21` AtkKamaL, etc.). |
| `em1000_gcob.lmt` | 11 | Coop/contextual motions (`0xbxx`). |

Native attack parameters (`extracted_assets/uEm1000Base/soft/chara/em/em1000/hit/em1000.UNK#6E45FABB`):
`em1000_S = 150`, `em1000_M = 300`, `em1000_L = 450` (on RE6's 1000-HP scale).
Mercenaries score table (`0x017984c0`): `uEm1000` normal = `300`, mutated-1 = `500`, mutated-2 = `600`.

Not extracted: `em1000_gcca`, `em1000_gkma`, `em1000_gkmb`, `em1000_gfla`,
`em1000_gria`, `em1000_gmta`, `em1000_gjub/gjua`, `em1000_gboa/gdea/gsta/gsha/gshb/gsna`
(plus em22xx/em23xx model/motion assets referenced by the child classes).

## Enemy state facts

- `uEm1000` reactions/action ids documented in `ANIMATION_FORMAT.md` §7.9
  (selector `FUN_006e1d50`, standing `FUN_006d4f20`, crawl `FUN_006ce6d0`).
- `em1000.rdd` (magic `RDD\0`, 6192 B) = ragdoll/collision-like records, not
  parsed; `em1000.jex`/UNK files = XFS joint/camera constraints.
- `em1000_g00` slot ids in `play.rs` are **slot ids** (`AnimBlock.id`); `Lmt::clip(i)`
  takes a Vec index — resolve with `lmt.blocks.iter().position(|b| b.id == id)`.

## Dead ends / avoid

- `search_code` MCP tool hangs.
- Full bank-id → LMT file mapping is a rabbit hole; the child-object copy
  machinery explains ghost banks, and the class motion table above gives the
  slot ids directly. Pose-probe + screenshot overrides are faster to confirm.
- `scripts/re6_sweep.py` sweeps are player-animation focused; use
  `scripts/peek.py` for ad-hoc enemy RE.
