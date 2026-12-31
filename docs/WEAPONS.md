# Weapons, loadouts & weapon HUD

> **Status:** [IMPLEMENTED] asset loading, viewer loadout, mount/grip, and selected aim/fire paths are present in `re6_archive/src/equipment.rs` and `re6_archive/examples/play.rs`; [PARTIAL] native weapon evaluator/cadence/selection behavior is not fully ported, and Ghidra-only branches remain static findings.

Code: `re6_archive/src/equipment.rs` (engine-agnostic), driven by `re6_archive/examples/play.rs`.

## Weapon archives (`nativePC/arc/DX9/uWpNNNN.arc`, 163 files)

Each weapon archive is self-contained and never names a character or costume:

| path inside the arc | what |
|---|---|
| `data/chara/wp/wpNNNN/model/wpNNNN.mod` + `.mrl` | mesh/skeleton; bone 0 is the identity model root, while grip points are model-specific |
| `soft/chara/wp/wpNNNN/motsoft/wpNNNNAcA.lmt` | the weapon's own animation (slide, pump, …); action motion 2 is played for firearm shots (block **id** 2 — 1022/Hydra is break-action and has none) |
| `soft/chara/pl/pl0000/motsoft/pl0000<Xx>A/B.lmt` | **player stance banks** this weapon needs |
| `soft/chara/pl/pl0000/readyNNNN` (XFS `0x14EA8095`) | per-posture/per-joint aim response groups (`normal-U/D`, `lie-U/D`, `coverH/L-U/D`); native updater writes signed elevation scalars into the selected group (see `ANIMATION_FORMAT.md` §7.10) |

Stance banks per archive (from the archive listings): 1010 `Bh` (= PlayerBase copies); 1011 `Hg`;
1012 `Bh,Hg,Tg`; 1020 `Ar,Sp`; 1021 `Ar,Ss`; 1022 `Ar,Sh`; 1030 `Hg,Ma,MrB`; 1031 `Hg,Mr`;
1040 `Ar,Rb`; 1041 `Ar,Rs`; 1050 `Ar,Rp`; 1051 `Pj`; 1060 `Pa`; 1061/1063 `Hg,Pb`; 1062 `Ar,Pc`;
1070 `Ar`; 1071 `Ag,Al,Ar`; 1072 `Ab,Ar`; 1080 `Ar,Gl`; 1090/1092/1094 `Bo`; 1096 `Kn,MiB`;
1100 `Ar,Bg`; 1110/1111 `Kn`; 1112 `Kn,Ks`; 1120 `Ar,Rl`; 1130 `OnA`; 0000 `Jr,Kn`.
So `Hg` = handgun carry, `Ar` = two-handed long-gun carry, plus a model-specific set (`Sp` pump
shotgun, `Ma` magnum, …).

### Stance banks are sparse overlays

Weapon banks use the **same block-id space** as PlayerBase `BhA`/`BhB` (even id = lower body,
odd id = upper body, `ANIMATION_FORMAT.md` §4.1) but only author some blocks: `HgA` = odd ids
1–77 (+83, 93, 211–229), i.e. the arms of idle/walk/run holding a handgun; `ArA` odd 1–93, 107…;
`SpA` a handful of pump actions. Legs are never re-authored for locomotion.

`Moveset` (`equipment.rs`) stacks `[Bh, <stance banks…>]` per set (A/B); `Moveset::clip(set, id)`
takes each half (lower `id&!1`, upper `id|1`) from the **topmost bank that has it** and merges
them. Test `stance_overlay_replaces_upper_body` (asset-gated): ArA idle keeps BhA leg rotations
and replaces the arm (bone 7).

## Loadout: coupled to costume, but not bound to it

* `WEAPONS` table: `WeaponDef { id, name, stance, icon }` — id = archive number.
* `COSTUME_LOADOUTS`: `(chara "pl0000", costume "LeonUsa", [1012, 1020])`,
  `(chara "pl0100", costume "HelenaUsa", [1011, 1022, 1080])` → `costume_loadout()`.
  As in the game, the costume decides the default kit, and it is now **read from BH6.exe**: the
  Mercenaries kit table sits at `0x1797450` (xref `0x1798410`), `0x70`-byte records keyed
  `costume<<8 | chara` (`0x0000` Leon default, `0x1000` Leon Omake00, `0x0001` Helena, `0x1001`, …);
  a duplicate/variant list follows at `0x1797b50`. Record layout: header
  `key 0384 0384 0000 00ff 0000 0000 0000`, four `(kind, loaded count)` weapon pairs (`0000`/`ffff`
  = empty), grenade/item rows (`0x11d`, `0x120`, `0x113`–`0x116`), then reserve-ammo items
  (`0x201`, `0x202`, …). Rows (`kind count`): Leon `0x0000` `0103`(1012) `0012`, `0104`(1020)
  `0008`; Leon Omake `0x1000` `0111`(1072) `001e`, `0109`(1040) `0006`, `1112`; **Helena `0x0001`
  `0102`(1011) `0010`, `0106`(1022) `0003`, `1112`(1080 grenade launcher) `00c0`**; Chris `0x0002`
  `010f 001e`, `0107 0007`, `0119`; Piers `0x0003` `010e 001e`, `010b 000a`; Jake `0x0004` `0101
  000f`, `0108 0005`, `0100`; Sherry `0x0005` `010d 0014`, `0107 0007`, `011a`; Ada `0x0006` `010c
  0032`, `0117 0001`; Agent `0x0007` `0101 000f`, `010a 0005`, `0118`. The `0x11xx` top nibble is the
  row's fire/ammo class, not part of the weapon id (kind `0x112` = the GL; cf. `FUN_00574e90`).
  Ammo items in the same record: Helena `0201 0032` (handgun), `020e 001e` (Hydra shells —
  `ammo_item(1022)` used to say 8, it is **30**); Leon default `0201 0032`, `0202 0008`. Helena's GL
  row has no reserve item, so `ammo_item(1080) = None` (self-contained rounds).
* The Mercenaries character/portrait table is at `0x1797302` (copy `0x1797398`), 5-byte entries
  `(chara, costumeKey, dispChara, slot, portrait#)`: `(00,00,00,00,00) (00,10,00,01,01)
  (00,11,00,02,01) (00,12,00,03,01) (01,00,01,00,02) (01,10,01,01,03) …` — so **Merc default =
  costume key 0 = the registered `LeonUsa` / `HelenaUsa` archives** (DTI ids `0x1000000` /
  `0x1000001` at `0x147d500`), and `Omake00..02` are the Merc alternates.
* `Loadout { weapons, current, unarmed }` is a plain id list: any character can be given any
  weapon (`Loadout::new` / `Loadout::parse`), which is what an inventory / selection UI will call.
  `select(i)` arms a specific slot, `set_unarmed()` is the spec's slot 3 (hands empty while the
  kit is still carried; `active()` returns `None` so IK/stance/attach fall back to the unarmed
  base `Bh` moveset), `cycle(step)` is the next/prev ring.
* play.rs overrides: `WEAPONS=1012,1020` (also `uWp1012` form), `WEAPON1=… WEAPON2=…`,
  `WEAPONS=none` = empty hands. Weapons whose archive is not unpacked are skipped with a warning.

Unpack a weapon: `python3 unpack_arc.py extracted_assets re6_type_map.cfg nativePC/arc/DX9/uWp1020.arc`.
The seven offset targets plus `PlayerBase.arc` and `uPl00LeonUsa.arc` have now been unpacked for inspection.

## Mounting

Leon's body `pl0000.mod`: right arm 5→6→7→8 (wrist)→**9** (zero-offset child = right weapon
socket), left 10→…→13→**14**. The weapon gets its own rig (its bone ids collide with body ids)
whose root is parented to body joint id 9 (`equipment::WeaponMount`, the exe's
`mAttachJointNo/OffsetPos/OffsetAng` shape; `MOUNT_<id>=x,y,z[,ax,ay,az]` test override). The socket
transform is measured as zero: with the hand-IK rotation read in bone-3's frame
(`ANIMATION_FORMAT.md` §4.2.1) the LMT attach track 252 equals posed socket 9 to 0.03 cm / 0.5°,
253 equals socket 14. Earlier viewer hacks (per-weapon wrist roll −105°, mesh `grip_point`
estimate, 252 re-mount) compensated for the mis-framed wrist and were removed. 252/253 usage-2 z
(1/2 in bank-A clips) is never read by the exe (sweep 4) — an authoring tag; the attach weight is
usage-2.x (see "Sweep 3" below). The 1012/1020/1022/1080 mount offsets are **native**, read from the
runtime weapon mount table (`FUN_00e0fc20` → `0x180d0b0 + (kind&0xff)*400`; see "Weapon mount table"
below), not archive parameters or render calibration. The seven other target archives contain `.mod`, LMT, ready-XFS posture, and
effect `.epv` files but no `.wep`/`.usr` mount table; `.epv` resources are effect providers. Recursive
scans of loose `nativePC/data` and `_OTHER/_UNCENSORED/nativePC/data` found no `.wep`/`.usr` files or
weapon parameter directory. Leon's `pl0000.mod` has zero local translation from wrist 8 to socket 9
and wrist 13 to socket 14. PlayerBase `base.UNK#14EA8095` `std-hand-trans` is a generic Type-4 scale
on joints 8/13, not a per-weapon socket translation. New `WeaponMount` values below are geometric
and render-calibrated, not extracted from native metadata. Source-baked no-override captures for all
seven IDs passed via `scripts/re6cap.sh`: `/tmp/re6-<id>-source.png`.

### Targeted native anchor trace (1020 shotgun) **[C]/[?]**

The positive structure is the player `.mod` skeleton plus generic model/joint attachment, not a
weapon-ID-indexed grip matrix found in `BH6.exe`:

- Player body `.mod` gives wrist `Hand_R` joint id 8 with zero-offset socket child id 9, and `Hand_L`
  id 13 with zero-offset socket child id 14. The viewer's weapon-root parent at id 9 is the
  corresponding right socket transform. Weapon `.mod` matrices are parent-relative within their own
  rig; id 0 is the model root. For `uWp1020`, bone id 1 is the animated pump/forend part—not a body
  attachment socket. A left support grip is therefore a hand pose against the independent weapon rig,
  not a second parent for the weapon root.
- Native arm attachment tracks are **252 → right wrist joint 8** and **253 → left wrist joint 13**.
  `FUN_0063ad50` samples layer-2 usage-1 translation, usage-0 rotation, usage-2.x weight; target is
  transformed by the player model-root matrix and blended from the arm-IK result. For 1020's A-bank
  stance/aim/fire clips these weights are zero, so the native game relies on arm IK plus clip/ready
  pose data. In the viewer, the 1020 support correction is applied to the fully composed wrist pose
  after stance/action overlays and fades, then finger wrapping runs. Generic `uCnsLimbIK` explicit target fields
  `mAttachJointNo`/`mAttachOffsetPos`/`mAttachOffsetAng` (+0x35c4/+0x35d0/+0x35f0) are registered by
  `FUN_00cda250`; setter `FUN_00a42d20` is used by mounted guns and a co-op grab, not by 1020.
- String and function sweeps found no `rItemGrip`, `rWpnModel`, `Wpn_Root`, or `Wpn_Sub` symbol and
  no evidence of a per-weapon-ID native offset table. The 1020 ready XFS
  `ready1010.UNK#14EA8095` contains posture-specific joint rows (including Type0/Mode3 angular
  entries) but no demonstrated pair of Hand_R→Wpn_Root / Hand_L→Wpn_Sub anchor matrices. It is
  evidence of authored pose data, not a static weapon mount table. The native operation that parents
  the weapon model instance to socket 9, including any per-asset runtime offsets beyond the body
  joint transform, was not resolved in this raid.

**Viewer mapping versus native proof:** root-at-socket-9, support grip at the 1020 pump (bone 1),
the 1020 mount `[-29,-2,6]` and its `[0,-2,0]` support anchor are asset/render-calibrated. They are not claimed as an exact
native offset matrix. The `.mod` relative hierarchy and zero local wrist→socket transforms are the
current exact data-backed linkage; the support-hand target remains IK/pose-driven.

**Bone scan (`probe_wpbones.rs`, local translations in cm).** RE6-PC `MODBoneInfo` stores numeric
id/parent-index/child fields and has no name string, so the hierarchy exposes numeric IDs only; the
rows below are `id (parent array index): local translation`, not inferred semantic names. The archive parser's local matrices
are retained, and these vectors are their translation components. Repeated ids 3/4 in 1010/1011/1030
sit at the same grip-area point as 1012's id 3, but their authored names/roles are not encoded.

| weapon | bone id (parent array index): local translation |
|---|---|
| 1010 | `0 (255): [0,0,0]`; `2 (0): [7.605,0,0.140]`; `101 (0): [-14.566,0,2.344]`; `100 (0): [-11.899,0,-4.050]`; `103 (3): [71.960,0,0]`; `1 (0): [-7.638,0,1.069]`; `102 (0): [-0.781,0,1.992]`; `3 (0): [6.978,0,-5.659]`; `4 (0): [6.978,0,-5.659]` |
| 1011 | `0 (255): [0,0,0]`; `101 (0): [-11.463,0,2.485]`; `100 (0): [-11.478,0,-2.845]`; `103 (2): [71.960,0,0]`; `1 (0): [-7.638,0,1.069]`; `102 (0): [0.372,0,2.992]`; `3 (0): [6.978,0,-5.659]`; `4 (0): [6.978,0,-5.659]`; `30 (0): [0.479,0,-0.657]` |
| 1021 | `0 (255): [0,0,0]`; `1 (0): [-16.547,0,-2.454]`; `2 (0): [10.517,0,-1.594]`; `100 (0): [-36.525,0,-1.945]`; `103 (3): [59.806,0,0]`; `102 (0): [10.487,2.233,1.790]`; `101 (0): [-44.989,0,1.573]` |
| 1022 | `0 (255): [0,0,0]`; `1 (0): [-3.195,0,-1.689]`; `101 (1): [-21.527,0,3.301]`; `4 (1): [6.938,-2.689,3.301]`; `102 (1): [8.153,-0.103,4.960]`; `103 (1): [108.537,0,-2.093]`; `2 (1): [6.938,2.689,3.301]`; `100 (1): [-18.701,0,-2.093]`; `3 (1): [6.938,0,3.301]` |
| 1030 | `0 (255): [0,0,0]`; `3 (0): [6.978,0,-5.659]`; `5 (0): [10.200,0,0.077]`; `2 (0): [-0.021,0,1.238]`; `1 (0): [2.001,0,-0.760]`; `4 (0): [6.978,0,-5.659]`; `101 (0): [-18.060,0,3.211]`; `102 (0): [2.768,-0.168,3.211]`; `100 (0): [-11.919,0,-2.915]`; `103 (0): [56.912,0,-2.915]` |
| 1031 | `0 (255): [0,0,0]`; `1 (0): [-3.611,0,-0.308]`; `2 (1): [5.067,0,2.782]`; `9 (2): [3.406,0.922,-1.256]`; `7 (2): [3.406,0,1.583]`; `8 (2): [3.406,1.492,0.499]`; `10 (2): [3.406,-0.922,-1.256]`; `11 (2): [3.406,-1.492,0.499]`; `6 (2): [3.406,0,1.583]`; `3 (2): [3.406,0,0]`; `4 (0): [6.625,0,3.312]`; `5 (0): [7.557,0,0.777]`; `103 (0): [48.454,0,4.057]`; `101 (0): [-30.979,0,4.057]`; `100 (0): [-30.979,0,4.057]`; `30 (0): [4.4,0,-0.9]` |
| 1090 | `0 (255): [0,0,0]`; `1 (0): [1.928,8.767,0]` |

Repeated id 3/4 positions are grip-area locator candidates for 1010/1011/1030, consistent with
1012's calibrated local point `[7,0,-5.7]`. `probe_wpbounds.rs` puts the lower grip regions at
approximately 1021 `[30,0,-8]` (vertices around x=28..35, z=−14..−4), 1022 `[25,0,-8]`
(x=25..32, z=−13..−5), and 1031 `[13,0,-8]` (x=10..17, z=−11..−6). These are geometric contact
center estimates, not named native locators. Using the empirically calibrated wrist-relative target
from 1012/1020, `equipment.rs` uses 1010/1011 = 1012's native mount `[-13.968,-2.332,6.857]` (same grip
pivot; the old `[-16,-2,6]` left the Picador ~2 cm forward of the hand, seen on Helena), 1030 `[-16,-2,6]`, 1021 `[-39,-2,8]`,
1022 `[-34,-2,8]`, and 1031 `[-22,-2,8]`. Grenade 1090 uses position `[-6,0,0]` cm and `+90°` Z:
its local +Y long axis maps to the right-hand part's −X finger axis. This is geometrically derived,
not a native locator: after that transform, the grenade AABB is `[-15.2,-4.2,-4.4]..[-0.2,3.5,3.5]`,
close to the Leon right-hand part (`pl0001.mod`) AABB center (within about 1 cm). Headless rotation/
position comparisons: `/tmp/re6-1090-rz90.png`, `/tmp/re6-1090-rzminus90.png`,
`/tmp/re6-1090-rz90-xminus3.png`, `/tmp/re6-1090-rz90-xminus4_5.png`,
`/tmp/re6-1090-rz90-xminus5_5.png`, and `/tmp/re6-1090-rz90-xminus6.png`; −6 cm best matches the
hand bounds and keeps the grenade visible in the palm. All candidate overrides ran through
`scripts/re6cap.sh`; source-baked capture `/tmp/re6-1090-oriented-final.png` confirms the final mount. Weapon-centered checks for 1012, 1020, 1021,
1022, 1031 at `/tmp/re6-{1012,1020,1021,1022,1031}-weaponview.png` show both hands on the 1021/1022
shotguns and the right hand on Elephant Killer 1031. Final source-baked, no-override captures for the
seven gun offsets are `/tmp/re6-<id>-source.png`. 1010/1011/1030 share the 1012 grip-area pivot.
These values are geometric/render-calibrated, not proven native transforms. Bone IDs are not
semantically named in the current parser. Do not search Ghidra for per-weapon numeric offsets absent
new evidence.
There are no `GRIP_<id>_*` or `WRIST_ROT_*` tuning environment overrides in the current viewer.
`HAND_IK=0` disables wrist IK and `GRIP_IK=0` disables mesh-aware finger wrapping; wrist-anchor
corrections are fixed in `equipment::SUPPORT_GRIPS`. Meshes of non-selected weapons are hidden — RE6
has no holster/back slot, unselected weapons are simply not shown, and "hand-to-hand" is not a
selection (empty loadout only).

Hand IK (usage-1 wrist targets) runs while a weapon is held. Finger grip selection is LMT track
250 (usage2 vec3 = right shape id, left shape id, flag): handgun stance `HgA` requests library
shape `[2,3]`, shotgun stance `ArA`/`ArB` requests `[12,13]`. `play.rs` now samples active-block
finger tracks per joint before the selected library shape, so keyed action clips (e.g. `SpA`
157/185/213 left forend, `TgA` 157/185/213 both hands, and `ShB` 201–231 left hand) override the
fallback on those joints. Other weapon clips do not necessarily key fingers.

The shape library is reconstructed from `PlayerBase`: `DmA` block 219 supplies the right grip /
long-gun shapes and support hand, `CoA` 203 left relaxed, `AcA` 101/99 left shapes 16/20. Archive
scan found `uWp1090` `BoA` (44 blocks) and `BoB` (26 blocks) select right shape 16 but have no finger
tracks; no native right-hand grenade pose was found. Current provisional right shape-16 fallback is
keyed `PlayerBase/CoA` block 39, not a confirmed grenade pose; its headless image is
`/tmp/re6-1090-coa39.png`. Do not describe this as an extracted weapon-specific pose. The `AcA` 59
alternative was rejected after its render left the fingers open. `scripts/re6cap.sh` was used for
all viewer captures; see `AGENT_HANDOFF.md` for the outstanding native-pose limitation.

> **Resolved (mount, 2026-10-26):** 1012/1020/1022/1080 offsets are no longer render-calibrated —
> they are the native runtime weapon-row values, see "Weapon mount table" below. The archives still
> contain no `.wep`/`.usr` file; the rows are built at load, not shipped as an asset.

### Weapon mount table — NATIVE runtime dump (2026-10-26)

`FUN_00e0fc20(kind, flag)` resolves a weapon param row: `0x180d0b0 + (kind & 0xff) * 400`, index
capped at `0x2f` (48 rows), with shared overrides when `flag != 0` — `0x103 → 0x18110c0` (row 41),
`0x10b → 0x1811250` (42), `0x10d`/`0x128 → 0x18113e0` (43), `0x10e → 0x1811570` (44), `0x110 →
0x1811700` (45), `0x116 → row 0x2f`, `0x117 → 0x1811890` (46). The whole region reads **zero in
`BH6.exe`** and none of the values exist in the extracted assets: the table is populated at load, so a
runtime read is the only source.

`scripts/run_trace.sh weapon-grip` therefore takes one read-only **19,200-byte dump** of it on the
first traced frame (`sweeps.py` `"dump"` step → `trace_gdb.py` `DumpProbe`), decoded with
`python3 scripts/mount_table.py <trace>.jsonl` (`--row N`, `--check` asserts the known rows are
present). Traces: `traces/re6-trace-weapon-grip-20261026-164914.jsonl` (Helena, female columns) and
`traces/re6-trace-weapon-grip-20261027-001852.jsonl` (Leon, male columns).

**Which column pair an actor uses — MEASURED (2026-10-29, Leon trace).** The mount setup's inputs are
visible at its entry: `FUN_00ccab90(row_ptr, hand, female)` — `[esp+4]` is the already-resolved row
pointer, `[esp+8]` the hand (0 right, 1 left; the handgun family is called twice, all long guns once)
and `[esp+12]` the **female** flag. Leon's run logs `arg1 = 0x180d560` (row 3) / `0x180d6f0` (row 4),
`arg2 = 0/1`, `arg3 = 0`. An earlier note had arg2/arg3 swapped; the observed `+0x60` positions settle
it. The column is `+0x60 + hand*0x10 + female*0x20`.

Cross-check against the measured weapon offsets (each weapon node's local position, `+0x50..+0x58`):

| trace | actor | `wp_sx` | handgun | long gun |
|---|---|---|---|---|
| `…20261026-164914` | Helena | 0.9 | (-12.587, -1.72, 5.512) = **R-female** | (Hydra) (-27.69, -1.73, 5.36) = **R-female** |
| `…20261027-001852` | Leon | 1.0 | (-13.968, -2.332, 6.857) = **R-male** | (-33.69, -2.258, 9.536) = **R-male** |

Every match in the Leon dump lands in the R-male column and **none** in R-female, so a male actor reads
`+0x60`/`+0x70` with scale 1.0 and a female actor reads `+0x80`/`+0x90` with scale 0.9 — the viewer's
`WeaponMount::for_body` / `female_body` split is correct, and `wp_sx == 1.0` vs `0.9` is the flag to
trust rather than any player field.

Row layout (`FUN_00ccab90`): position **+0x60 R-male, +0x70 L-male, +0x80 R-female, +0x90 L-female**;
those same four as **radians** at +0xa0/+0xb0/+0xc0/+0xd0. Left rows mirror the right ones (x negated,
z angle +π); every right-hand gun row has angles `(0,0,0)`. Only rows 12, 19, 20, 21, … carry non-trivial
angles (0.105 / 0.209 / 1.571 rad), so `offset_ang` only matters for those classes.

| row | kind | weapon | male R (cm) | female R (cm) |
|---|---|---|---|---|
| 1, 2, 3, 7, 13, 40, 41, 43 | 0x101–0x103, 0x10d | handgun class (1010/1011/1012) | (-13.968, -2.332, 6.857) | (-12.587, -1.72, 5.512) |
| 6 | 0x106 | 1022 Hydra | (-30.85, -2.072, 5.91) | (-27.69, -1.73, 5.36) |
| 8 | 0x108 | 1031 Elephant Killer | (-18.6, -2.0, 6.4) | (-16.74, -1.8, 5.76) |
| 18 | 0x112 | 1080 Grenade Launcher | (-20.1, -2.2, 9.5) | (-19.7, -2.2, 8.25) |
| 4, 5, 9, 10, 11, 14, 15, 23, 42, 44, 45, 46 | long-gun class (1020/1021) | — | (-33.69, -2.258, 9.536) | (-30.677, -2.187, 8.456) |

Rows 1/2/3/7, 13 and 40/41/43 are byte-identical, as are the twelve long-gun rows — the table is a
small set of authored classes, not one entry per weapon (rows 16/17 are the long-gun class with a
different height: female z 8.800 / 7.500). Kind = `0x100 + row` for the traced weapons (1012
→ 3, 1022 → 6, 1080 → `0x112` as `UI_SYSTEM.md` already predicted). Note `0x10d`/`0x128`'s shared
override (row 43) holds **handgun** values, so `0x10d` is a handgun-class kind, not Hydra's.

**Composition law** (why the viewer's female grips were ~1.4 cm short until 2026-10-26): the weapon's
world rotation is `R_w = 0.9 * R_parent` (det 0.729) but its translation is
`t_w = t_parent + R_parent * offset` — the offset is **never scaled**. Measured over all 134 frames of
the handgun trace: `R_parent^T * (t_w - t_parent)` reproduces the female row `(-12.587, -1.72, 5.512)`
to **0.00012 cm** max residual and `R_w - 0.9*R_parent` is exactly 0, while the `0.9 *` variant misses
by up to **1.385 cm**. So the socket-local matrix is `T(offset) * R(ang) * S(scale)`, not
`S * R * T(offset)`; a female body shrinks the weapon without pulling it toward the palm. Male bodies
(scale 1.0) hid the bug, which is why it only surfaced with Helena's three-gun loadout in the viewer.

## Cross-character: Helena + Hydra (1022)

> **Superseded (mount):** the mount is NOT shared. Weapon vfunc +0x1c0 `FUN_00ccab90(row, hand, female)`
> picks `row[(6 + left + 2*female)*0x10]` from weapon table `0x180d0b0 + (kind&0xff)*400`
> (+0x60 R male, +0x70 L male, +0x80 R female, +0x90 L female; angles at index 0xa+…) and sets the
> weapon scale to **0.9** (`0x1734744`) for female bodies, else 1.0. `player+0x3b6c` (female) = 1 for
> char ids 1/5/6 (Helena, Sherry, Ada; `FUN_00acedb0`). Hydra: male (−30.85,−2.072,5.91), female
> (−27.69,−1.73,5.36). Viewer: `WeaponMount::for_body` / `female_body` in `src/equipment.rs`.

- Weapon banks are character-agnostic: `uWp1022` and PlayerBase ship only `pl0000` motions, and every
  costume's personal bank lives under `soft/chara/pl/pl0000/motsoft/`. The mount, socket (joint 9)
  and support target (wrist IK in the bone-3 frame) are therefore shared by all bodies. The viewer
  uses one `MOUNTS` table for every character.
- Helena (char id 1) runs the PlayerBase `base.XFS` body retarget (`std-hand-trans` Type-4
  `(0.92,0.95,0.97)` on wrist IK targets 8/13; see ANIMATION_FORMAT.md §7 "Body retarget").
  Measured with 1022 at update 180: without the retarget, Helena's support hand in the weapon frame is
  identical to Leon's (`(-2.2,-5.4,-1.3)` idle, `(-4.7,-5.7,-6.6)` aim). With it the hand moves to
  `(-0.0,-4.3,-2.1)` / `(-3.0,-4.5,-7.0)` and aim finger penetration drops (worst -0.62 → -0.14 cm).
  Mount/IK behaviour generalizes; only the native hand scale changes the contact.
- Hydra uses the native male/female mount row above and the **traced native** support wrist
  (`equipment::NATIVE_SUPPORT_HOLDS`; no `SUPPORT_GRIPS` refit since 2026-10-27 — see "Hydra support
  hand — DO NOT"). Helena kit is
  `COSTUME_LOADOUTS ("pl0100","HelenaUsa",[1011,1022,1080])` — Picador, Hydra, **grenade
  launcher**, straight from the Mercenaries table ("Loadout" above; third slot `0x112` = `uWp1080`).
- **Hand shapes (fixed for good 2026-10-27):** Hydra's native default shapes are (6,7), not the
  shotgun (12,13): pair table `0x176ca68[row+0x54]` (`FUN_00a66f10`), Hydra hand type 3,
  `WeaponDef.hands = [6, 7]`. The game draws a shape as a **pre-posed body mesh part** and hides the
  finger-boned hand; the viewer now does exactly that for `GRIP_IK_OFF` weapons (Hydra) — see below.

### Hydra support hand — DO NOT (read before touching Helena's left hand)

Five agents in a row broke this. The native mechanism, confirmed in Ghidra (BH6.exe):

- `FUN_00a66f10(player, hand)`: `shape = player[hand + 0x113e]` (selector from track 250; `-1` →
  default pair `0x176ca68/0x176ca6c[type*8]`), physical hand swapped when `+0x2f21`. It calls
  `FUN_00a66dc0(hand)` (clears that hand's shape bits, **hides the finger-boned hand part**), then
  `part = table[shape]` and sets bit `part` in the part mask `player[(part>>5)+0x4d]` (`+0x134`).
- Tables are **0-indexed** `uint32[22]`: right `0x176c908` =
  `30 30 32 34 36 38 40 42 44 46 48 50 52 54 56 58 60 62 64 66 68 32`, left `0x176c960` =
  `31 31 33 35 37 39 41 43 45 47 49 51 53 55 57 59 61 63 65 67 69 33` (`HAND_SHAPE_PART` in
  `examples/play.rs`; alternate tables `0x176c9b8/0x176ca10` only for object type 7 subtype 2).
- So Hydra = right part **40**, left part **43**. Shotgun 12/13 → 52/55, handgun 2/3 → 32/35,
  relaxed 1 → 30/31. On Helena's `pl0100.mod` these are `lod 0x03` wrist-rigid parts (joint 8/13);
  `examples/probe_partlist.rs` lists them. 532-vert parts are grip/trigger shapes, 535-vert parts are
  support shapes — the support hand is always a 535-vert part.

What the viewer does (`examples/play.rs`, `HandShapeParts`, in `animate_player` after the selector):
for weapons in `equipment::GRIP_IK_OFF` (default `[1022]`), shape `1..=21` shows body part
`HAND_SHAPE_PART[h][shape]` and hides that hand's finger-boned mesh (pl0101/pl0102); selector 0 or
another weapon restores the finger-boned hand.

The wrist is held at the **traced native** transform, not at the clip's wrist-IK target:
`NATIVE_SUPPORT_HOLDS` (`src/equipment.rs`) = joint 14 in the joint-9 frame
`(-35.98, -7.00, 0.91)` cm, quat `(-0.3458, -0.4500, 0.7871, 0.2418)`, applied in `animate_player`
after the arm IK and blended out with the upper-body weight. Why: the shared idle/walk clips put the
support wrist-IK target ~5 cm further down the weapon than native (`rel (-34.03,-6.27,5.90)` idle vs
`(-35.98,-7.00,0.91)` traced; aim `(-36.98,-6.45,1.02)` was already right, so aim never needed the
hold). Part 43 is authored for the native wrist only — 5 cm forward makes the fingers float past the
forend, which is what every previous "fix" was really compensating for.
Result (`CHAR_ID=1 WEAPONS=1022 CAM_AT=hand1 CAM_FREE=30,5,-15,50 CAP_FRAME=180 scripts/re6cap.sh`,
also `AUTOAIM=1`, underside `CAM_FREE=15,-15,-5,40`): thumb on the near side of the forend, fingers
wrapping it from below, forend surface passing between them, no penetration — identical to
`SHOW_PART=40,43 GRIP_ANCHOR=0,0,0`. Measured in the viewer: `WEAPON_HAND_TRACE=1` prints
`hand_trace weapon ... rel -35.98 -7.00 0.91`, matching the trace mean to <0.1 cm.
Independent check: the user's own game confirmed the native hand does not penetrate the Hydra, so a
viewer pose that still shows finger tips cut off by the forend is the viewer being wrong, not the
native pose being wrong.

**DO NOT:**
1. **Do not use the relaxed shape 1 (or any open pose) for the Hydra support hand.** That was the
   2026-10-27 "visual compromise" — a splayed-open hand floating on the forend. 100 % wrong.
2. **Do not use part 41 for left shape 7.** 41 is `0x176c960[6]`, the left *trigger* twin of right
   part 40 (off-by-one / 1-indexed misreading). It buries the fingers in the forend. The old
   `HYDRA_LEFT_SHAPE7` finger fit targeted 41; it is now refitted to 43
   (`probe_handfit pl0100.mod pl0102.mod 43 pl0000DmA.lmt 219`, chamfer 0.94→0.40) and is only a
   fallback when a body lacks the part.
3. **Do not refit the support wrist** (`SUPPORT_GRIPS` 1022 `[-2.75,0.25,1.0]` was removed). Part 43
   fits only at the native wrist; with the refit it floats open beside the forend.
4. **Do not let clip finger keys override a shape > 0** (`FUN_00a66dc0` hides the keyed hand). The
   finger-pose precedence in `animate_player` is: shape (when the block has a 250 track and
   selector > 0) → clip finger keys → relaxed.
5. **Do not re-enable the finger solver on the Hydra** to "fix" penetration; the game never solves
   fingers. Remove 1022 from `GRIP_IK_OFF` only for A/B (`GRIP_IK_OFF=none`).
6. **Do not re-hold the wrist per weapon.** No `GRIP_ANCHOR`, no `SUPPORT_GRIPS` wrist offset, no
   "pull the hand back 5 cm" tweak: the native position is in `NATIVE_SUPPORT_HOLDS` and only the
   traced numbers belong there. A per-weapon *target*-space hold is what moved the hand along the
   weapon in the first place; the hold is in the **joint-9 socket frame**, which is where the trace
   measured it, so it survives a mount/scale change.
7. **Do not fit a hand part with `probe_handfit` and assume it is drawable where it was fitted.** The
   target part must be the one the shape table names (43), and the wrist must be the native one;
   fitting against 41 (or at a refit wrist) produces numbers that look plausible and bury the hand.
   The fitted `HYDRA_LEFT_SHAPE7`/`HYDRA_RIGHT_SHAPE6` constants in `examples/play.rs` are only the
   fallback for bodies without the pre-posed parts — never the live Hydra path.

Guards: `equipment::tests::hydra_uses_native_hand_shape_parts`,
`equipment::tests::hydra_support_wrist_is_native`,
`equipment::tests::hydra_native_support_hold_is_traced_and_female_only`, `play` test
`hydra_hand_shape_parts_are_native`, and `play` test `left_thumb_hinge_source_is_pinned` — that last
one guards a separate trap: `finger_hinges` derives the **shared** thumb flexion axis (joint 42) from
the clip shapes *plus* the fitted `HYDRA_LEFT_SHAPE7`, so refitting that constant re-aims the finger
solver's curl for every finger-solved weapon (2026-10-27 it visibly regressed the pistol 1011 and
grenade launcher 1080). A/B on the Picador/GL aim poses showed that removing the library vote instead
makes both hands worse (GL fingers splay apart), so the vote stays and the quaternion is pinned.

**Weapon change (action 38) — native schedule, traced 2026-10-29:** four standing swaps in
`traces/re6-trace-weapon-swap-20261026-233837.jsonl` (alternating handgun <-> Hydra) all play the same
schedule. Read it with `python3 scripts/swap_trace.py <jsonl> --check`; sweep is `weapon-swap`.

1. **stance layer sync** (only on the first swap of a weapon pair): layers 2/3/0/1 <- motions 9/5/8/4,
   blend 30 frames, start 0. On the later swaps of the same pair this block is absent.
2. **clear**: layers 1/3/4/5/6/7 <- id `0xffff`, blend 0 (playMotion's clear path `FUN_0062f120`).
3. **start the swap**: layer 0 <- 0, layer 2 <- 1, **layer 4 <- 215**, all blend 1 frame, start 0, speed 1.
4. **paired body**: `FUN_00a458e0(0, 1.0, 0, 1.0, 1)` — motion **0**, i.e. the pair is *released*, there is
   no lower-body swap clip of its own.
5. while the action runs, layers 0-3 are re-issued every ~4.3 frames with an advancing `start_frame`
   (4.4, 13.9, 18.3, 22.7, ...) alternating the two stance sets (0,2,1,3) and (4,0,5,1) — that is the
   destination stance being phase-synced under the swap, not part of the swap pose.

So the swap pose is **one motion: `215`** (`0xD7`, slot 0 clip 215) on **layer 4**, blend **1 frame**,
speed 1.0. Same clip and same schedule for both directions — swapping *back* to the handgun needs no
second animation. The documented ids `1, 5, 567, 573...` were the stance-sync ids and the walking-variant
stance clips (`+0x634` reads 567/573/559/575 while swapping on the move), never the swap pose.

### Swap length is entirely the clip — there is no end fade (checked 2026-10-30)

- The trace shows **no release/fade step for layer 4** when 215 ends: the next thing issued is the
  next swap's own schedule. So native swap timing = the destination bank's 215 length, nothing else.
  `BhA` 51 f = 0.85 s, `BhB` 68 f = 1.13 s (the two lengths the trace measured). For a swap *to* the
  handgun the fallback is `BhA`/`BhB`, so that direction is inherently the short one.
- The port's 10-frame `UPPER_BANK_BLEND_FRAMES` crossfade at clip end is therefore **not** in native.
  It is invisible when 215's last frame already equals the destination stance — which is what the
  clip is authored for — but it does compress the tail: a 51-frame `BhA` swap is only 0.85 s and the
  last 0.17 s of it gets blended, which reads as the animation "snapping" to the stance.
  Left as-is deliberately (removing it makes any authored tail overshoot visible); if it ever needs
  retuning it is that one constant, not the clip length.
- Timing check in the port: `SWAP_CLIP = 215` plays on `upper_overlay` with `then: None`, so nothing
  chains. `rate = 1.0` matches the traced speed 1.0.

Clip 215 per stance bank (frame counts): `BhA` 51, `BhB` 912, `ArA` 36, `ArB` 81, `MrA` 36, `MrB` 99,
`SpB` 117, `SsB` 89, `ShB` 47, `TgA` 34, `TgB` 43, `KnA` 34, `BoA` 34, `JrB` 39, `AcA` 141, `CoA` 180,
`DmA` 896 — but **`pl0000HgA` block 215 is 0 frames and `pl0000HgB` has no block 215**, so a swap
*to* the handgun cannot take the clip from Hg and rides the `FUN_00a459d0` slot-8/9 fallback to
`BhA`/`BhB` instead. The two directions also differ in length (0.90-0.94 s vs 1.13-1.14 s), consistent
with 215 resolving to a different bank per destination; the resolved id itself could not be read
(mid-function `$eax`/`$edi`/`$ecx` reads come back null under winedbg — read registers only at a
function entry).

Viewer recipe: keep the destination stance bank loaded, then on swap (1) clear animation layers
1,3,4-7, (2) release any paired lower-body motion, (3) play block **215** from the destination stance
bank — falling back to `BhA`/`BhB` when the bank's 215 is empty, as the handgun's is — on layer 4 with
a 1-frame blend at speed 1.0, and (4) hand over to the stance loop when the clip ends. Do not "fix"
any of it by offsetting the hand.

**Implemented in the viewer (2026-10-29).** `examples/play.rs::weapon_input` already does (1) and (2)
(`pl.upper = None; pl.upper_prev.clear(); pl.upper_fade = 1.0`); the missing step was (3).
`swap_pose(&pl.moves(), &pl.base_moves)` looks the clip up with `Moveset::raw_block`, the new
`src/equipment.rs` accessor that returns block 215 as authored — *not* `Moveset::clip`, whose even/odd
merge would mix block 214 in — and skips frame-less blocks so `HgA`'s zero-frame 215 loses to the base
`BhA`/`BhB` copy, which is `FUN_00a459d0`'s slot-8/9 retry. It is played through `pl.switch_upper(…, 1.0)`
with `upper_slot = UPPER_SLOT_FIXED` and retired by (4) in the per-frame upper advance
(`src == (BankSet::A, 215)` and `motion_finished`). The viewer's single `upper` overlay crossfades over
the whole skeleton from the stance pose, which is structurally the native layer-4-over-stance stack.
Step (4) hands over in 10 frames (`UPPER_BANK_BLEND_FRAMES`) instead of instantly; that crossfade is
viewer-only — native has no end fade — and it is the only knob if the swap handover ever looks off.
The stance itself now re-blends over **30** frames at a weapon change (`pl.switch(next, 30.0)`),
which is the traced step-1 blend; it used to be 20.
Verified headlessly (`AUTOSWAP=1.0 POSE_TRACE=1 CAP_FRAME=200 bash scripts/re6cap.sh /tmp/swap-215.png`):
`pose_trace … | upper Some((A, 215)) … fade 1.00` for 34 updates (loadout 1012 → 1020 resolving to
`ArA`, 36 frames → 1.13 s, i.e. the *long* native direction), then `upper None` and the pose returns
to the stance deviation. Unit check: `equipment::tests::raw_block_skips_empty_swap_clips_so_the_base_copy_wins`.

**Fixed 2026-10-29 (user report: the body dipped into the floor during a swap, then snapped back).**
Two bugs, both only visible on retargeted bodies (Helena/Sherry/Ada):

1. *Floor sink.* `bevy_bridge::pose_layer_rt` applies the `base.XFS` waist shift (`std-waist-trans`,
   a constant `(0, -5.587, 0)` root translation) on **every** sample. Layer poses are sampled over the
   already-shifted base pose, so every upper layer — including the always-on `pair_upper_over` odd
   sibling — folded the shift in twice and stood Helena 5.6 cm inside the floor; the swap pose, which
   authors no root track to overwrite it, added another 5.6 cm for its duration (measured `CHAR_ID=1`::
   pelvis 509.3 → 503.8 and both ankles 406.5 → 400.9 in one frame, with identical X/Z; Leon, whose
   character id is not in the retarget gate, never moved). Fix: `IkRetarget::layer()` (waist group
   empty, IK target scales kept) and `Player::retarget_layer`, passed by the layer samplers
   (`action_layer`/`layer`, `pair_upper_over`) while the base sampler keeps the full retarget. Helena
   now holds 514.9/412.0 through the whole swap, and her idle is 5.6 cm higher — the previous value was
   the double shift, so her feet had been slightly buried even standing still.
2. *Snap.* The clip was retired with `switch_upper(None, 1.0)`, dropping a mid-motion pose in one
   frame. It now uses `UPPER_BANK_BLEND_FRAMES` (10) and crossfades out (pose_trace shows the outgoing
   source at weight 1.0 fading 0.1 → 1.0), so the hand-over to the stance loop reads as the native
   layer clear rather than a cut.

Suites after the fix: `cargo test --release --lib` 131 passed, `cargo test --release --example play`
94 passed.
- Every weapon `.mod` carries one `marker 0xE6C8 / lod 0xFF` piece around the grip (wp1020 #21, wp1022
  #37, wp1010 #18, wp1011 #6, wp1012 #8, wp1021 #1, wp1030 #19, wp1031 #13; layout `a8fab018`, 1–2
  bones, z ≈ -13..+4). Its material has no albedo, so it was never drawn. The renderer now also skips
  it explicitly (`is_special_pass`), but `grip.rs` still includes it in the grip-surface samples, so
  the finger fits are unchanged. Whether it is native contact or collision geometry is open.

## Grenade launcher (1080) — Helena's third weapon (2026-10-28)

`uWp1080` (stance banks `Ar`/`Gl`, action bank `wp1080AcA`, ready clip `ready1010`, icon cell **23**
via the native UV table `0x0175a778`). Its weapon-table row (`0x180d0b0 + 0x112*400`, dumped by
emulating `FUN_014c0fe0`) gives: cooldown 1.0 s, mount male `(-20.1,-2.2,9.5)` / female
`(-19.7,-2.2,8.25)`, hand type **6** → the `0x176ca68` pair table yields shapes **(12,13)** (the same
pair the shotgun uses), row `+4` capacity 6. `WeaponDef` row: `id 1080, name "Grenade Launcher",
stance ["Ar","Gl"], icon Some(23), hands [12,13]`, `fire_stats(1080) = (1, 1.0, false)`.
`CHAR_ID=1 WEAPONS=1080 scripts/re6cap.sh` shows the launcher seated in the right palm with the left
hand on the foregrip — the native mount transfers to Helena unchanged (female offset, 0.9 scale).

## Grip zones (optional mesh-aware finger grip — OFF by default)

**Default (since 2026-12-24):** The procedural finger-grip solver (`src/grip.rs`,
`procedural_finger_grip` in `examples/play.rs`) is **OFF by default** (`Tuning::grip_enabled =
false`, opt-in via `GRIP_IK=1` or F7 `"Dynamic hand grip"`). All weapons and unarmed now use the
native `BH6.exe` pre-posed body hand-shape mesh parts (`FUN_00a66f10` / `HAND_SHAPE_PART`, parts
`30..69`) + track `250` layer priority, falling back to finger-boned hands (`pl0x01`/`pl0x02`) only
for shape `0` (direct finger keys).

When `GRIP_IK=1` / F7 dynamic grip is opted in, `equipment::FOREND_BONES` maps a two-handed weapon
to its separately skinned forend part, so the finger-grip solver aims left (support) fingertips only
at that part and right fingertips at the rest; penetration checks always use the whole weapon.

| Weapon | Forend bone id | Zone (weapon-root frame) | Source |
|---|---|---|---|
| 1020 Shotgun | 1 (pump slide) | 358 tris, x −25.6…11.8 cm | `examples/probe_forend.rs` |
| 1021 Shotgun | 1 (forend) | 278 tris, x −23.2…2.8 cm | `examples/probe_forend.rs` |
| 1022 Shotgun | 1 (forend) | 1720 tris, x −24.7…3.8 cm | `examples/probe_forend.rs` |

Weapons not listed use the whole mesh for both hands. To add one: `cargo run --release --features
bevy --example probe_forend -- <wpNNNN.mod>` lists bones and per-bone triangle extents; add `(id, bone)`.

## Firing (weapon action bank)

- Body: BhA 84/85 fire (43 f) with stance overrides (shotgun `SpA` 91 f incl. pump). Chain and
  Ghidra symbols: ANIMATION_FORMAT.md §7.3.
- Weapon: `wp<id>AcA.lmt` (`WeaponDef::action_bank_path`), block 2 = fire. 1012 slide (bone id 1,
  6.5 cm @ f5), 1020 pump (bone id 1 = `FOREND_BONES`, 7.2 cm @ f43–49). Items (1090/1173) have no
  AcA and no fire input.
- `play.rs` loads it into `WeaponAnim` (rig + bank) per slot and poses only non-root weapon joints,
  so the mount offset (root) is untouched.

## Aim, fire, and contextual counter controls

`examples/play.rs` viewer mapping: hold RMB / gamepad LT (digital ≥ 2/255; analog deadzone 0.30,
clamp 0.95) to aim; LMB / RT without aim requests melee action 381. Aimed fire maps to action 36;
LT+RT press edges 0.15–0.30 s apart select quick-shot actions 45–51 and the active moveset's
upper sibling for motion 456–492 (native motion id's low byte selects the LMT block). Melee uses the
character AcA upper sibling. Both overlay types strip root id255, preserving locomotion root motion.
Native fire evidence: in `pl_weapon_fire_update` (0x00dd57c0) `flags&0x1c==8` is the cover group;
`0x800` = popped-up-over-cover (84/85), clear = in-cover crouched fire (146/147). 146/147 is a
cover clip, not free-standing hipfire. No examined native action selects 80 or 82. See "Context →
fire/reload action index" below.
Even clip 82 has root u4 displacement ≈−150.7 cm Z per 71f loop; `upper_clip` strips root id255
from the odd action sibling, so the locomotion layer alone contributes actor root motion. Aimed
action uses upper siblings
87/89→91→85, release uses 93. Native `set_paired_body_motion` (0x00a458e0) dispatches motion N to layer 0 and N+1 to layer
2. `Moveset::upper_clip` and the separate `Player::upper` state preserve aim/fire while locomotion
changes. `default_mapping.ini` assigns LT=7 and RT=8 in its six checked controller sections; the
DirectInput path marks mapped nonzero state bytes pressed. Native digital thresholds were since
recovered (PLAYER_CONTROLLER.md "Native pad pipeline"): XInput trigger byte ≥ 2 (scaled ×0x80 vs
0x80) sets the pad bit; `cPad::mTriggerL/R` = byte/255 with dead zone 0.30 and clamp 0.95. ≥0.5 is
still only the viewer threshold. Aim camera entry 1 (`AIM_CAM_ENTRY`)
and the procedural camera impulse remain viewer hypotheses. RT/LMB may also be a contextual counter
prompt when a zombie begins an attack; this viewer routes it only to fire.

## Thrown items and consumables (asset scan)

- `uWp1092` shares the 1090 model's two-bone skeleton and bounds; `uWp1094` has that skeleton with an
  extra primitive. Their IDs are family clues, not proof of a shared authored mount; no native
  locator table was found. The 1090 transform is a candidate only for models with matching geometry.
- The `s1200_it00.lot` loadout references First Aid Spray `uWp1173` and herb items `uIt0300`/`uIt0301`.
  `wp1173.mod` has one identity root bone and AABB `[-3.646,-8.792,-3.619]..[3.540,14.084,3.619]`;
  its `KnA`/`KnB` banks (42/15 blocks) contain no player finger tracks. The local-Y long axis suggests
  +90° Z to align with the hand, but no named grip locator, hand target, or root-to-palm offset was
  found. Its held transform needs a separate headless render before reuse.
- Herb models are rigid, bone-free pickup assets; they do not establish a weapon-socket grip pattern.
  No dedicated herb-in-hand transform was found. Other `uIt0200`–`uIt0213` / `uIt0400`–`uIt0411`
  archive IDs remain unmapped to item names, so no transform is inferred from their IDs alone.

## Swapping (game-accurate)

BH6.exe key-config actions: `NEXT_WEAPON` (0x40800000), `NEXT_WEAPON_ALT`, `PREV_WEAPON`
(0x42000000), `NEXT_SUBWEAPON`/`PREV_SUBWEAPON` (grenades), `INVENTORY`, `USE_TABLET`; mouse
binds `MOUSE_SCROLL_UP/DOWN` exist. Player action `cPlAction_pl_act_weapon_change`. play.rs:

| input | action |
|---|---|
| mouse wheel up / pad **RB** / Tab (provisional) | `NEXT_WEAPON` (cycle, wraps) |
| mouse wheel down | `PREV_WEAPON` |
| key **1** / D-pad **Left** | select slot 1 (handgun) |
| key **2** / D-pad **Right** | select slot 2 (secondary) |
| key **3** / D-pad **Down** | slot 3 = unarmed (empty hands) |

On swap the current motion is re-fetched from the new moveset at the same frame and crossfaded, and the
native weapon-change pose (block 215, 1-frame blend) plays over it — see "Weapon change (action 38)"
above. Open: hold-RB selection ring behaviour, PC default key binds (bind table not located),
sub-weapons (grenades), `AUTOSWAP=<s>` fires once (`hud.swaps == 0` guard).

## Weapon HUD

`Game.arc` `data/id/cockpit/itemicon_BM_NOMIP.tex` (1024² BC3) = 10×10 grid of 102.4 px item
icons. Cells matched visually against rendered `.mod`s (**PROVISIONAL** until the exe's item→icon
table is found): 12 = wp1010, 13 = wp1012 Wing Shooter, 41 = wp1020 shotgun; also 22 revolver,
23 grenade launcher, 27–29 grenades, 38/39 knives, 10/11 herbs, 20/21/30/31 herb mixes.

play.rs draws a bottom-right panel: active weapon icon + name + character tag line in a
per-character accent colour (`CHAR_HUD`, Mercenaries slot order); after a swap a strip of all
carried weapons shows for 1.5 s with the active one highlighted. The real RE6 cockpit is a 3D
dog tag (`Core.arc` `data/id/cockpit/dogtag.mod`, `ckpt00_NOMIP_BM.tex` health ring / digits) —
next step for the HUD (`ROADMAP.md`). Under the name the panel shows `loaded / magazine` (red at 0)
from `Player::ammo` (loaded) / `Player::reserve` (`equipment::ammo_item` stack; shown as `loaded / reserve`) — see COMBAT_MECHANICS.md "Fire rate, refire gate and ammo".

Tools: `examples/probe_wpbones.rs` (bone ids/parents/local translations), `examples/probe_wpbounds.rs`
(LOD0 mesh bounds/profile), `examples/tex2dds.rs` (`.tex` → `.dds`), `examples/probe_moveset.rs`
(moveset vs `Lmt::clip`, lower-body tracks with key counts).

## Native weapon classes and fire selection (BH6.exe Ghidra sweep) **[C] [STATIC ANALYSIS ONLY]**

Recovered from the MtDTI runtime-type registry (`MtDTI::MtDTI` ctor 0x00e67920, 8344 static
registrations: `name, parentDTI, size`). Sizes are the native object sizes.

| class | size | concrete weapon ids |
|---|---|---|
| `uWeapon` (DTI 0x01803960) ← `uItem` | 0x31a0 | — |
| `uPlWeapon` (DTI 0x018039a0) | 0x31e0 | — |
| `uWpGun` | 0x4a00 | 1010, 1011, 1030, 1031, 1051 |
| `uWpHandGunx2` | 0x6230 | 1012 |
| `uWpShotGun` | 0x183d0 | 1020, 1021, 1022 |
| `uWpSniperRifle` | — | 1040, 1041, 1050 |
| `uWpMachine` | 0xaa80 | 1060–1063 |
| `uWpAssaultRifle` | 0xaa80 | 1070, 1071 |
| also `uWpKnife`, `uWpLauncher`, `uWpBow`, `uWpGunEmp` | | |

- **Current weapon:** `player+0x46c8` = equipped weapon object (written at 0x00a73d5d from
  `0xa501e0(player+0x46d8 slot)`). `FUN_00a44340(player)` = **weapon-kind code**:
  `obj = weapon->vt[+0x1c4](0); info = obj->vt[+0x10](); return (info+0x18 >> 8) & 0xffff`
  (default 0x100). Codes 0x101..0x128 drive every action jump table (fire, quick shot, ready). Known:
  0x101–0x103 / 0x10d / 0x128 handgun-like quick-shot path, 0x106 remap path, 0x10b, 0x113–0x116
  (variant by `player+0x4ed0` sign), 0x117, 0x126 (shell-ammo logic `+0xf10`). Weapon info struct
  copy `FUN_00464340` (vt 0x0163a98c), `+0x18` packed bits `0x7fffff` / `0x1f800000`.
- **Fire actions are table-driven.** The player action table (0x0176ab90, 717 `{DTI*, flags}`) holds
  many `pl_act_weapon_fire` entries; the static `flags` become `action+0x10`. Categories
  `flags & 0x1c` in fire update 0x00dd57c0:
  - 0 (idx 36, normal aim fire): **upper-only** layer 2 = 85 over locomotion; lower 84 only when
    already standing in 84 / kind 0x10b.
  - 4 (cover group A): 124/125. 8 (cover group B): `0x800` set → 84/85 (pop-up over cover), clear →
    146/147 (in-cover). 0x10 (prone): 166/167. `0x100000` (ext weapon / sticking): 0xa7/0x55.
- **True un-aimed shot = `pl_act_weapon_comn_quick_shot`** (table idx 45–51), motion range 456–492,
  per-weapon-kind and combo/turn-direction tables (ANIMATION_FORMAT.md §7.4).
- Weapon fire action init `0xe4b9f0` plays weapon motion 2 (AcA block **id** 2, looked up by id, not
  index). Blocks seen with `examples/probe_blkmot.rs` (per-bone peak rotation/translation): 1012 blk 2 =
  81-frame slide, 1020 blk 2 = 91-frame pump, 1022 has **no id 2** (only 0/4/6/8 = break-open and
  40–55 = shell handling), so a break-action gun legitimately plays no weapon-side fire motion — the
  viewer's `start_weapon_animation` returning None for 1022 is correct.

### Context → fire/reload action index (BH6.exe Ghidra sweep 2) **[C] [STATIC ANALYSIS ONLY]**

The static `0x800` table flag is selected at runtime by **which table index is requested**, and
that choice comes from the player's cover/prone state word `player+0x4e68`:
bit4 prone, bit12 cover group A, bit13 cover group B, bit14/15 peek left/right, **bit16 over the
top**, bit19 alternate cover set, bit29 quick-shot-from-ready allowed, bit2 blocks ready-aim.
`FUN_00a451b0(player, mask)` converts it to the action-flag vocabulary: (mask&1) bit12→0x4,
bit13→0x8, bit4→0x10; (mask&2) bit14→0x1, bit15→0x2, **bit16→0x800**; bit19→0x40.

**Fire request `FUN_00a67f00`** (after try-fire `FUN_00ab9fd0` checks ammo):

| state (`+0x4e68`) | idx (flags) |
|---|---|
| no cover | **36** (0) |
| prone (bit4) | 433 (0x1b1) |
| cover B (bit13), over-top bit16 | 174 (0xae, 0x808) |
| cover B, peek L / R | 147 / 148 |
| cover B + bit19: over-top / L / R | 263 / 236 / 237 |
| cover A (bit12): L / R | 104 / 105; with bit19 197 / 198 |
| sliding (current 0x19b/0x19f → 0x1a0; 0x1a3–0x1a6 → 0x1a7–0x1aa) | slide fire |
| special stage `DAT_017cf49c+0x20*0x3ce4+0x412a4` == 0x226 / 0x227 | 0x1f1 / 36 or 0x1f9 |

Weapon-specific redirects: `map_actor_action_state()==0x400` in cover (current not in
{0x111,0x115,0x116,0x11b,0x11c,0x121,0x125,0x126,299,300,0x131,0x134}) → `FUN_00a47c30`; `==0x4000`
→ `FUN_00a5a350` / `FUN_00a48520`; `==0x2000` → nothing. Try-fire `FUN_00ab9fd0(player, flags,
autoReload)`: kind 0x100 → melee `a48000`; 0x116 → none; 0x126 → `a47f20`; empty + autoReload →
reload; empty → dry fire `FUN_00ab6ce0`. Flag 0x800000 = sliding.

**Reload request `FUN_00a59870`:** none → 37; sliding → 0x1a1; prone → 0x1b2 (or 0x1c9); cover A
0x6a / 199 (peek 0x66/0x67, 0xc3/0xc4); cover B 0x95 / 0xee (0x91/0x92/0xad, 0xea/0xeb/0x106).

**Quick-shot request `FUN_00a6de60(player, idx, p3)`** (weapon-kind → table idx):
kinds 0x101/0x102/0x103/0x10d/0x128 → 45, chaining 45→46→47→48→49 while the current inventory slot's mode byte
`FUN_00a628e0()==1` (sweep 3: per-slot weapon flag, not a combo window); other gun kinds → 50 (51 if already in 50/51); kind 0x100 → melee chain
0x153..0x15a; 0x118/0x11a → 0x10b; 0x119 → 0x10d; p3==0x20 skips. Stores target `player+0x4e8c`
(from `uPlIntel+0xae8`) and distance/height `player+0x4ec0`. Motions per idx: ANIMATION_FORMAT §7.4.

**Controls (native, not the viewer):** LT hold = ready (33/34), LT+RT = fire (36 or cover
variant), **RT without LT = melee `attack_ex` 381**, LT+RT pressed within 0.30 s = quick shot.
Details: PLAYER_CONTROLLER.md "Pad → action requests".

### Sweep 3: two-handed grip, melee 381, quick shot (BH6.exe) [STATIC ANALYSIS ONLY] — viewer notes are separately called out below

**Left-hand forend / support hand.** No weapon-class anchor exists: the grip comes from the clips
via the uPlayer arm `uCnsLimbIK`s (player+0x3b80 R, +0x3d60 L) and attach tracks 252/253
(usage-2 .x = blend weight, layer 2). `bevy_bridge::apply_limb_attach` blends the wrist from its IK
result toward the model-root attach target by the weight (`sample_limb_attach`); `play.rs` samples it
per layer (layer 2 overrides) and applies it on the final pose before `HandWeaponTransforms`. Only
bank-B/BhA upper blocks have weight > 0 (BhB/ArB 1/3/5/83 …); bank-A shotgun clips 82/83/84/88/90
are 0, so the native pump grip there is arm IK plus authored pose data. The viewer adds the
optional per-weapon `equipment::SUPPORT_GRIPS` wrist correction (`SupportGrip { native_attach,
anchor_offset }`; currently **empty** — the old 1022 row is superseded, see "Hydra support hand — DO
NOT"). A
mount-shift alternative `[-28.0,-1.5,7.7]`
was tried and reverted because it moved the right-hand trigger reference). The mesh-aware finger grip
runs except for `GRIP_IK_OFF` weapons (Hydra 1022), which draw the native pre-posed hand parts.
See ANIMATION_FORMAT.md §7.6. Explicit IK targets (`FUN_00a42d20`) are only used by gun
emplacements and Sherry's last-shooting action.

#### Support hand on the Hydra (1022) — goal placement + wrist refit (2026-10-26) **[SUPERSEDED]**

> **Superseded 2026-10-27:** the Hydra no longer uses the finger solver or the wrist refit; it draws
> native part 43 at the native wrist ("Hydra support hand — DO NOT" above). The goal-placement fix (1)
> still applies to every other solved weapon; the refit (2) and its table are history.

The clip-driven left wrist already lands within ~0.1 cm of the native joint-14 target, but the
support phalanges sat **0.4–0.7 cm inside the barrels** when idle and **0.74 cm** while aiming.
Two separate causes, both fixed:

1. **Goal placement (`play.rs`, grip solve).** `grip::Hit.normal` is the authored outward normal of
   the closest triangle, which for a barrel bore / magazine well is an *interior* face pointing into
   the metal — the goal then lands inside the prop and the solver wraps the fingers through it. The
   goal is now pushed out along the tip's own side (`tip - hit.point`), adding the tip's depth when it
   is already inside (`contact - hit.dist.min(0.0)`); `out` falls back to `hit.normal` when the tip
   sits exactly on the point. Idle clearance improved −0.67 → −0.40 cm on its own.
2. **Wrist refit (`equipment::SUPPORT_GRIPS`, row 1022).** Not a tuning problem: `palm_max` was
   already pinned at its 0.20 cap (the solver was pushing the whole palm in, not the fingers) and
   sweeping pad height × palm cap never cleared the hand. The wrist is therefore pulled 2.75 cm
   toward the forend with a slight lift, hand-local, applied to the IK target only (not the mount):
   `SupportGrip { native_attach: true, anchor_offset: Some([-2.75, 0.25, 1.0]) }`. That lets the
   solver wrap from below.

| variant | idle | aim | walk |
|---|---|---|---|
| native (no refit, old goal) | −0.55 / −0.67 | — | — |
| new goal, no refit | −0.40 | −0.74 | −0.37 |
| `GRIP_ANCHOR=-2.5,0,1` | 0.00 | −0.56 | −0.37 |
| `GRIP_ANCHOR=-2.75,0.25,1` **(shipped)** | **+0.01** | **−0.08** | −0.38 |
| `GRIP_ANCHOR=-3,0.5,1` | −0.11 | −0.44 | −0.35 |

Cost: on this one weapon the wrist leaves the native clip target by ~2.8 cm (visible as a slightly
forward hand; the low-poly forend hides it). Walking keeps the old −0.38 cm because the walk clip
animates the hand away — unchanged from native behaviour. Controls unaffected: 1011/1020 keep the
native wrist and their clearances (the pistol's −0.50 cm right-hand figure is pre-existing, identical
with the old goal expression).

**How to measure.** `GRIP_TRACE=1` logs one line per solved chain after the solve
(`grip chain <ci> (<id>) w <w> want <want> goal-dist <d> theta <t> clear <cm> anim <cm>`) plus
`grip palm <local> |len| frozen <..>`; `clear` is the minimum bone-centre → mesh-field distance over
`grip::clearances`, `anim` the same for the animated pose, contact = `finger_radius 0.8 + pad 0.6`
= 1.4 cm, so positive = outside. Settled values are the last logged frames. Headless capture:
`CHAR_ID=1 WEAPONS=1022 CAM_FREE=0,-35,-75 GRIP_TRACE=1 CAP_FRAME=180 scripts/re6cap.sh /tmp/x.png
s1200` (Xvfb + lavapipe; also `CAM_AT=weapon|hand0|hand1`, `SHOT_CAM=1` ortho, `AUTOAIM=1`,
`AUTOMOVE=<fwd>,<turns>`, `WEAPONS=<ids>`, `GRIP_IK=0`). The scene is deterministic, so reruns
reproduce to the millimetre. `GRIP_ANCHOR=x,y,z` / `GRIP_PALM_MAX=<metres>` override without a
rebuild.

**Finger lanes and wrapping (`GRIP_LANE`, `GRIP_WRAP`).** Each chain used to ask
`GripMesh::closest` for the surface point nearest *its own* tip, so the four fingers of a hand
converged on one point and the middle/ring pair visibly crossed on the Hydra. `grip::GripParams.lane`
(default **0.6 cm**) now offsets every non-thumb probe along the weapon's long axis (+X = barrel) by
`(ordinal − 2.5) × lane`, ordinal counted within that hand; `GRIP_LANE=0` restores the crossing. 1.2 cm
separates the fingers a little more at idle but costs **−1.06 cm** in the aim pose (lane 0/0.6 stay at
−0.44), so 0.6 is the shipped default. `GRIP_WRAP=1` additionally retargets each fingertip at the prop's
*far* surface via `grip::far_contact` (signed-field march from the palm along the palm→tip ray) instead
of the nearest point — the idle pose reads as a real grip, but the far surface sits 7–11 cm away in aim
and costs 1.24 cm there, so it stays **off** until the goal is reachability-gated. Both are documented
with the measured numbers under BI-025.

**Melee 381 (RT without LT).** `cPlAction_pl_act_attack_ex` (DTI 0x18090b8, vt 0x16b2914; init
`FUN_00dcb0d0`, update `FUN_00dcb760`). Table "flags" of attack_ex actions = variant index:
381–410 → v0–0x1d, 347–352 → 0x1e–0x23, 361–380 → 0x24–0x37. `FUN_00e05df0(v)` returns
EX_ATTACK_STRUCT (DTI 0x180ba64, table 0x178e740, stride 0x30, 58 entries): +4 name, +8 motion id,
+0xc keepWeapon (0 → hide weapon, request 0x2c weapon_change at end), +0xd comboable, +0xe
warpToTarget, +0x10 vec3 offset, +0x20 warp time, +0x24/+0x28/+0x2c params (6.0, 45.0, 180.0).

| v | name | motion | v | name | motion |
|---|---|---|---|---|---|
| 0 | SIDE KICK (381) | 0x500 | 1 | SIDE KICK2 | 0x504 |
| 2 | STOCK HIT | 0x502 | 3 | STOCK HIT2 | 0x506 |
| 4 | UPPER | 0xbfe | 5 | TURN KICK | 0x510 |
| 6 | TACKLE | 0x508 | 8/9 | MALE/FEMALE BACK ATK | 0x55e/0x560 |
| 10 | NO STAMINA | 0x550 | 11 | LYING KICK | 0x568 |
| 12–18 | COUNTER variants | 0x594–0x5ba | 19 | LO KICK | 0x592 |
| 22–26 | PURSUIT variants | 0x52c,0x52e,0x530,0x1ee,0x590 | 27–29 | BOX BREAK | 0x4b2–0x4b6 |
| 30–33 | JAKE HAND ATK1–4 | 0x1dc,0x1de,0x1e8,0x520 | 36–38 | CHRIS HAND ATK1–3 | 0x562–0x566 |
| 39–44 | FINISH ATK (per char) | 0xbfe (PeA 254) | 45–47 | PIERS KICK/2/TURN | 0x572,0x574,0x524 |
| 48 | FEMALE ATTACK | 0x56c | 49/50 | SHERRY ATTACK/2 | 0x576/0x56e |
| 51 | HELENA ATTACK2 | 0x570 | 52 | ADA ATTACK3 | 0x522 |
| 53–55 | AK74 ATTACK1–3 | 0x58a–0x58e | 56/57 | JUMP KICK / JAKE DASH ATK | 0x50a/0x56a |

Resolver `FUN_00a6e3e0`: lying target flag 0x4000000 → 392; stamina exhausted (+0x2a08 bit3) →
391 NO STAMINA; Jake hand chain 347→348→349; combo memory (+0x3a98 > 0 uses previous +0x3a94);
dash (+0x4e68 bit11) with +0x5044 ≥ 0.5 → 387 TACKLE; |yaw to target − facing| ≥ 120° → 389/390
BACK ATK; long gun (`FUN_00cc7380()==1`) → AK74 378→379 else 383 STOCK HIT→384; else by
character: Leon 381→382, Helena/Ada 373→376, Chris 361→362, Piers 370→371, Jake 351→352,
Sherry 374→375. Update: state 0 plays motion (speed 1.25 for NO STAMINA, voice per variant);
state 1 waits for warp (`FUN_00638a60`, info+0x20 time); state 2 tracks target, combo when
motion-event bit 0x11 is set; motion end → keepWeapon ? +0x4e68 bit28 : request 0x2c.
Evaluator for 381 `0x00abdec0`: ≤0.1 s into the action + quick-shot request → quick shot (or dry
fire); frame ≥ 52 + melee request → next melee; event bit 0x1f / motion finished → exit.

**Stamina.** player+0x3b00 current, +0x3b04 max, +0x3b08 infinite timer, +0x3b0c usable flag,
+0x3b10 regen multiplier (per action, cPlActParam). vt+0x1e8 `FUN_00a63b90` add (crossing 300
jumps to 400); vt+0x1f0 `FUN_00acaa20` usable segments = (stamina−300)/100; vt+0x1ec
`FUN_00ace4c0` consume n×100 (≤300 → 0); vt+0x1f8 `FUN_00a63c50` regen. **Action cost gate** in
requestAction `FUN_00a45ef0`: `rec = sPlayer+0x1b8 + idx*0xc`; cost = rec&0xf segments, 0x10 = no
requirement check, 0x20 = deferred deduction (sweep 4). Values are compiled in (see "Sweep 4", ACTION_TABLE.md).

**Quick shot** `FUN_00a6de60`: kinds 0x101/0x102/0x103/0x10d/0x128 → 45 (chain 45→49 when
`FUN_00a628e0()==1`, a per-inventory-slot mode byte at slot entry +8), other guns → 50/51,
0x118/0x11a → 0x10b, 0x119 → 0x10d, Jake bare hand 0x100 → 339–342 (343–346 if target ≥100 cm
higher; downed → 342).

**Implementation notes (Bevy port).** RT without LT → resolve melee via the `FUN_00a6e3e0` rules
(Leon: 381 side kick, chain 382; stamina check first). LT+RT within 0.30 s (0.15 s second window)
with a target from the `FUN_00ac0340` cone → quick shot per kind (45-chain / 50/51). LT held → 33/34
ready, RT while ready → aimed fire 36 (174 in cover). Melee and quick shot both consume stamina via
the generic action cost gate, not inside their handlers.

### Sweep 4: melee hitboxes and the stamina cost table (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**

**Melee hitboxes are data-driven by motion events, not by `attack_ex`.** The attack_ex handler only
plays the clip; the hit controller (`FUN_00d7d1b0`, per frame) reads collection 0 of the playing
LMT block's event track and turns set bits 0–7 into rHit setinfos → rHitGeometry shapes + rAttackParam
damage (full chain: ANIMATION_FORMAT.md §7.7). Leon's side kick 381 (AcA clip 0, motion 0x500, 89 f):
hit **frames 24–25**, setinfo 6 = geometry "Kick" (capsule r 45 cm, joint 0, (0,10,35)→(0,10,80)) +
attack "ATTACK_U_S" (damage 100, filter 14, vib 401); combo window (event bit 17) frames 50–87;
cancel window (bit 31) 66–87. Chain 382 SIDE KICK2: frames 16–17, ATTACK_F_M. Stock hit 383:
30–31 GUNATK_U_S. Tackle 387: 28–33, ATTACK_F_tackle (250). Table for all Leon AcA melee clips in
ANIMATION_FORMAT.md §7.7; setinfo dump of `pl00.hit` (81 entries) and the 36 geometry / 48 attack
records are reproducible with the regex parser described there.

**Stamina numbers are compiled in, not in `rPlParam`.** `rPlParam` (DTI 0x17d114c, size 0x31d8,
type hash 0x0B52347D) is only a resource wrapper around `cPlParam` (+0x70; DTI 0x180ba04, size 0x3168,
vt 0x1523234, ctor `FUN_00e05930`), and no `.arc` in nativePC/nativePC_dlc ships one (all TOCs
scanned). The live copy is **embedded in sPlayer** (`*0x17d0468`, ctor `FUN_005934c0`: cPlParam at
sPlayer+0x4c). Its per-action array (705 × 0xc at cPlParam+0x168 → sPlayer+0x1b4) is filled from the
static initializer `0x014beab0` (705 × {u32 flags, f32 rate} at `0x0180ba88`). Full table with class,
evaluator, cost and rate per index: **ACTION_TABLE.md**.

- Cost flags: low nibble = segments; 0x10 = no request-time check; **0x20 = deferred charge**
  (`FUN_00a500a0`). Live Ghidra resweep (2026-10-14) refines bit21: for a current action other than
  sentinel `0x80000000`, the helper reads cPlActParam flags only when idx < `0x2c1`; without 0x20 it
  sets bit21 immediately (request-time charge, if any, is in `FUN_00a45ef0`), while 0x20 waits for
  `player+0x4f48 >= 0.30 s`, consumes `FUN_00a44780(idx)`, then sets bit21. It is a cost-processing
  completion latch, not proof a deduction occurred. Sweep 3's reading of 0x20 as "no deduction" was wrong.
- Non-zero costs: quick shot 45/46/50 = 1 (checked + immediate); weapon_fire 267/269 = 1; Jake hand
  quick attacks 339–346 = 1; lying_down_weapon_ready_turn 461 = 1; attack_ex 403–407 = 1; **melee
  chains 350/352/362–369/371/372/375–377/379/380/382/384–390, Jake ready attack 338 and sliding
  411/412 = 0x31** (1 segment, unchecked, charged 0.3 s in). **Opening melee 381 (and 361/370/373/374/
  378/383/391…) costs 0** — the first strike of every character is free; each follow-up costs one.
- Max stamina (`FUN_00559650`): segments × 100 with segments = 5 default, skills 0x5e → 6, 0x5f → 7,
  0x60 → 10 (`FUN_0054fd20(pidx, skill)` equipped-skill test); any game mode ≠ 0 forces 5, mode 0x3c → 6.
  Add `FUN_00a63b90`: crossing up through 300 snaps to 400. Regen `FUN_00a63c50`: dt × player+0x3b10
  (set with constants by each action) × mode multiplier (sPlayer+0x174 = 2.0 for modes 0x1e/0x28/0x32,
  +0x178 = 2.6 for 0x50) × `FUN_00550120` (skill 0x50 bonus while in cover bits 12/13).

**Implementation notes (Bevy port, sweep 4).** Melee 381: play AcA clip 0; enable the kick capsule
only on frames where collection-0 bit 2 is set (24–25), damage from rAttackParam; accept the next RT
as a combo while bit 17 is set (→ 382, cost 1 segment charged 0.3 s later); allow any action once bit
31 is set. Quick shot: cost 1 segment checked at request. Aimed fire 36: cost 0.

### Sweep 5: melee hit resolution — attacker to enemy reaction (BH6.exe) **[C] [STATIC ANALYSIS ONLY]**
1. **Contact** — collision callback `0x00d7b440(attackNode, damageNode)` (registered for attack nodes
   in sweep 4). Rejects same-owner cHit, needs filter overlap `atk+0x544 & dmg+0x544`, skips nodes
   with bit 0x100, same root model, or cHit+0x1448 ignore model; attack Attribute0 bit1 = once per
   target. Allocates a 0x40 hit record (vt 0x16adde4, ctor `FUN_00d72ad0`: +4 other node, +0x10 contact
   pos, +0x20 normal, +0x30 depth) and queues it (`FUN_00d73a80`, node+0xb8, 16 buckets).
2. **Resolve** — per frame `FUN_00d79080` (cHit update, called 0xd7bc99) walks cHit+0x1484 attack
   nodes: node+0x53c = rAttackParam entry {+4 Damage, +8 Filter, +0xc Priority, +0x10/14/18 Attr0-2},
   +0x548 priority, +0x54c remaining hit budget. `FUN_00d765f0` keeps ≤ 16 best contacts, one per
   target cHit, nearest wins, ties by rHitGeometry shape byte +0x36. Attr0 bit13/bit12 → hit effect
   0x4d/0x4c; spark + SE through 0x186e430 / 0x186e65c.
3. **Damage** = Damage × `FUN_005501d0` (difficulty/skill: mode 0 skills 0x55/0x56/0x57 ×1.1/1.2/1.3;
   mode 0x28 & attr bit3 ×0.5) × attacker mult: AI/partner `FUN_00a531a0` or human skill mult
   `FUN_00554790` (melee skills 4/5/6 ×1.1/1.2/1.5; 0x44 melee actions 0x189–0x192 ×1.25; 0x43 quick
   shot 0x2d–0x33 ×1.5; 0x45 HP<301 ×1.1; 0x4a out-of-view ×1.25; 0x4c ×3 …), plus coop ×0.5/0.8
   (`FUN_00551d00`) and ×0.75/×0.2222 (`FUN_00d76000`) modifiers.
4. **Write target damage info** (target node+0x540 = target cHit+0x1510; for uPlayer/uEnemy cHit is at
   +0xf90 so the struct is **owner+0x24a0**): +4 += damage (accumulated), +0x10/14/18 |= attributes; if
   damage > +0x20 or priority > +0x24 (strongest hit wins): +0x1c = 1 (hit flag, owner+0x24bc), +0x20
   damage, +0x24 priority, +8 attacker filter, +0x28 attacker model, +0x2c attacker DTI class id,
   +0x30 frame, +0x40 contact pos, +0x50 direction, +0x60 damaged geo id (part<<16), +0x64 shape index.
5. **Enemy consume** — `uEm*Intel` vt+0x84 `FUN_00942a80` → `FUN_009425f0(intel, enemy)`: picks largest
   damage among the main struct and up to 5 sub-part objects (enemy+0x3d0c[5], part idx adds idx*0x46 to
   +0x64) → `FUN_0095cf00` applyDamage: +0x3b31 hit; dmg = vt+0x1f8 `FUN_0095d290`, HP loss vt+0x200
   `FUN_0095d320` on short HP +0xf10 (max +0xf12, ±0x7fff clamp, min 1 if unkillable); HP ≤ 0 →
   +0x3b2f dead + kill credit `FUN_0056fde0`; damaged part timers +0x3b60[9] = 0.1 s (flash).
6. **Reaction** — if hit and not +0x3b33: id = intel vt+0x9c (alive; base `0x94b570` → −1 when
   hit Attr0 bit19 is set, else vt+0xd4) or vt+0xa0 (dead) → intel vt+0x58(id) starts it. Bit19 is a
   no-flinch hit flag, **not enemy super armor**. Family action IDs, flag priority, region/direction
   decisions, and known uEm5000/4100/7000 outputs are documented in ANIMATION_FORMAT.md §7.9. These
   are enemy-local action-table indices, not shared motion IDs.

#### Bevy Port Notes — melee hit resolution
- Model each attack window as `{shape(s), AttackParam, hit_budget, once_per_target}` active while the
  coll-0 hit bit is set; overlap test vs enemy hurt shapes with filter mask `atk.filter & hurt.filter`.
- Per frame per target keep only the strongest contact (max damage, then priority); accumulate total
  damage but record the strongest hit's part/shape/direction.
- Enemy: subtract `damage × mults` from i16 HP and flash the damaged part for 0.1 s, then run the
  class-specific ordered selector in ANIMATION_FORMAT.md §7.9 over Attr0/Attr1, shape region,
  front/back, mirror and busy/action state. A −1 result suppresses the action change only; it does not
  undo damage. Attr0 bit19 is the no-flinch hit flag, not enemy super armor.
- Keep action IDs enemy-local; don't use them as animation IDs. Melee kick 381 also needs the coll-0
  bit-18 homing turn (deg/s from clip header +0x24).

### Sweep 6: weapon mode / function swap (Y / Triangle while aiming) **[C] [STATIC ANALYSIS ONLY]**
Actions 40/41 = `cPlAction_pl_act_wepmode_change` (name 0x016b4654, DTI 0x1809d18 size 0x28, vtable
0x16b310c: init vt+0x18 `0x00dc2d20`, update vt+0x1c `0x00dc2fe0`). Cover/prone/ext variants: 113–118,
156–161, 206–211, 245–250, 436, 472, 661 (see ACTION_TABLE.md).

**Per-slot mode state.** Inventory at player+0x46e0, 24 entries × 0x1c: +4 present, +5 slot id,
+6 u16 weapon kind, **+8 mode byte**, +0xa i16 loaded[3] (per mode), +0x10 i16 capacity[3]. Current
slot index player+0x46d8; current weapon object player+0x46c8. Accessors: `FUN_00a628e0` (mode byte of
current slot), `FUN_00d7f5a0(mode)` loaded (only kinds 0x103/0x110/0x112/0x117 keep per-mode mags;
others always use index 0), `FUN_00d7f600` set, `FUN_00d7f660` add, `FUN_00d7f6d0` sub (clamp 0),
`FUN_00d7f740` capacity.

**Mode count** `FUN_00575010(kind)`: 3 for 0x112; 2 for 0x103, 0x10b, 0x10d, 0x10e, 0x110, 0x116,
0x117, 0x128; 1 otherwise. Kind → class (static registration table ~0x14aef00, `push 0x07KKKK00|var`):

| kind | class | mode meaning (code-confirmed parts; names in *italics* are game-knowledge guesses) |
|---|---|---|
| 0x103 | uWp1012 `uWpHandGunx2` (Leon Wing Shooter) | 0 = single, 1 = dual (left gun visible only when mode ≠ 0) |
| 0x112 | uWp1080 Launcher (grenade launcher) | 3 ammo types with separate mags (*explosive/acid/nitrogen*), cycle skips types with no ammo |
| 0x117 | uWp1100 Bow (Ada's Bow; not a crossbow) | 2 bolt modes with separate mags; exact bolt labels unconfirmed |
| 0x10b | uWp1050 sniper (DTI 0x1804e80) | 2 modes, instant, no action, SE 0x50/0x51; scope/thermal meaning unconfirmed |
| 0x110 | uWp1071 `AssaultRifle` | 2 modes with separate mags; Bear Commander rifle/shotgun identity is a game-knowledge hypothesis |
| 0x10d/0x10e/0x128 | uWp1061/1062/1063 `Machine` | 2 modes, shared mag; stock/fire-mode meanings not confirmed |
| 0x116 | uWp1096 `uPlWeapon` | `FUN_00575010` reports 2 modes, but `FUN_00a74270` has no 0x116 handler (mode swap here is a no-op) |

**Input** (uPlIntel cmd builder `FUN_00ac1c00`, logical PS bits): at 0xac43ae, `On & 0x400` (L1/LT aim
held) **and** `Trg & 0x1000` (Triangle/Y pressed) → player+0x46dc = −1 (cycle request) and gated
request 41 (`FUN_00ab6ee0`). Weapon HUD radial (`uIdWpSlot00`, player+0x49c0, DTI 0x17e6590): item
3..5 → `FUN_00a24880(mode)`: same slot → +0x388 = explicit mode, +0x384 = 1 → requests 40+41 with
player+0x46dc = mode; another slot → set its mode immediately (`FUN_00a50550`) without animation.
Request flags intel+0x4ac (40) / +0x4ad (41) are consumed by the active action's evaluator, which calls
**`FUN_00a74270(player, idx, flags)`**:
- returns if pending mode (+0x46dc) == current mode;
- kinds 0x103/0x10d/0x10e/0x110/0x128 → animated action by context: ext 0x100000 → 661; prone →
  472/436; cover A → 0xd0–0xd2 / 0x73–0x75 (peek L/R); cover B → 0xf7–0xfa / 0x9e–0xa1; aiming
  (0x1000) → **41**; else **40**;
- 0x10b → instant `FUN_00a50610(+1)` + refresh, no action;
- 0x112 → next mode with ammo (`FUN_00a5e250`); 0x117 → next mode; if the new mode has loaded ammo
  → same action selection (cover/prone variants chain a reload, `FUN_00a42ee0` + `FUN_00a46050`
  reload idx 0x66/0x67/0x91/0x92/0xad/0xc3/0xc4/0xea/0xeb/0x106, prone 0x1c9); empty → silent set;
  0x116 has no case in this dispatcher despite appearing as two-mode in `FUN_00575010`.
- other kinds: no-op.

**Action init `0x00dc2d20`:** posture bits (`FUN_00a45ec0`), lockout timer player+0x4f4c = [0x1734740]
(blocks fire/reload interrupts in evaluator 0xabd860); **if +0x46dc == −1 → `FUN_00a50610(slot,+1)`
(cycle with wrap) else `FUN_00a50550(slot, mode)` (explicit, ≥count → 0)**; refresh `FUN_00a740c0`;
`FUN_00a45610(1,1)`; +0x46dc = −1; kinds 0x112/0x117: action+0x20 = loaded of new mode, loaded set 0
(reloaded in phase 1); player+0x4aa0 = 0.

**Wing Shooter ammo transfer** (inside a50610/a50550, kind 0x103): → mode 0: `n = min(loaded[1],
cap[0])`, loaded[1] −= n, loaded[0] = n; → mode 1: loaded[1] += loaded[0], loaded[0] = 0 (lossless).

**Refresh `FUN_00a740c0`:** weapon vt+0x1c4(0); +0x46cc = 0; **weapon vt+0x1cc(modeByte) → weapon
+0x31c4** (base 0x8d2a80; HandGunx2 0xcce250 also writes the left gun +0x31e0's +0x31c4; getter
vt+0x1c8 0x8d2a70); non-0x10b/0x112/0x117 → `FUN_00a57c10(w,0)`, vt+0x1bc(1) (show; HandGunx2
0xcce140 shows the left gun only when mode ≠ 0); kind 0x103 → `FUN_00a45450` updates player+0x134
hand-type bits (bit5 dual-grip handgun stance, bit7 = Wing Shooter single); 0x10b → SE 0x51/0x50.

**Action update `0x00dc2fe0`:** phase 0 plays the swap motion — standing: paired motion 0 + layer-4
motion 0xd7 (aiming 0x1000: 0x5a + 0x155); cover A 0x6c+0x117 (aim 0x78+0x157); cover B 0x82+0x119
(aim 0x8e+0x159 / 0x5a+0x155); prone 0xa4/0x464 + 0x15b; ext 0x155/0x115; launcher/bow (0x112/0x117):
cover-group motions 0x6c/0x82/0xa4 + layer-4 0xd5/0x9d/0xb9 and `FUN_00dad090` (weapon reload anim);
aiming → `FUN_00a612c0` (keep aim). Phase 1 (0x112/0x117): refill mag of new mode from reserve items
(0x1d/0x1c/0x1b, else 0x1e) → `FUN_00a50300`, reload motion player[0x22d] on layer 4 + weapon vt+0x74;
wait motion end (`FUN_00fa8180`) → phase 2 timer → `FUN_00a45ec0(0x10000000,0)` ends the action.

#### Bevy Port Notes — weapon mode swap
- Store `mode: u8` and `loaded: [i16; 3]`, `cap: [i16; 3]` per inventory slot; `mode_count(kind)` from
  the table above.
- Trigger: `aim_held && y_pressed` → `pending = Cycle`; radial menu → `pending = Set(m)`.
- Store verified identity separately from mode semantics: kind 0x117 is `uWp1100` Bow; 0x110's class
  string is `AssaultRifle`; code proves two/three mode counts but does not name the exact 0x10b/10d/
  10e/110/116/128 weapon variant or launcher/bow ammo labels. Do not hard-code speculative item names.
- Per-mode reserves: launcher kind 0x112 has three modes and reload lookups use item types 0x1d/0x1c/
  0x1b (fallback 0x1e); bow kind 0x117 has two bolt modes and same reload family. The executable
  branch confirms separate mode pools, but does not yield human-readable ammo names. “Explosive/acid/
  nitrogen” and “normal/explosive bolts” remain unverified game-knowledge guesses.
- Resolve per kind: Wing Shooter mode0/1 = single/dual and transfers ammo losslessly; 0x10b changes
  instantly and plays SE 0x50/0x51; launcher cycles to an available loaded mode; bow switches mode and
  uses the action/reload path. The 0x116 two-mode count has no `FUN_00a74270` handler; don't assume it
  is a supported cycle without identifying its other caller.
- Lock fire/reload until the action's lockout timer expires.

### Reload (action 37) — native schedule, traced 2026-10-29

Action 37 (`pl_act_weapon_reload`) DTI `0x01809d58` (action table `0x0176AB90 + 37*8` = `0x589d8001`,
tflags 0), registrar `0x014b9ab0`, class vtable **`0x16b30b0`** (`+0x1c` init `0x00dc1af0`, `+0x20`
update `0x00dc1cf0` — neither has a Ghidra function boundary, read with `ghidra_disassemble`). The
update dispatches on `[action+0x14]` through `0xdc2298` (4 phases).

**Phase 0 = clip selection, keyed on the action-*table* flags `[action+0x10] & 0x1c`** (corrected
2026-11-13: the `0x10` row was misread as "standing hip"; the flags are the `ACTION_TABLE.md` tflags
of the `pl_act_weapon_reload` rows — 37 = `0`, 106/199 = `0x4`/`0x44`, 149/238 = `0x8`/`0x48`,
434 = `0x10`, 470 = `0x30` — which fit the cover rows exactly):

| flags `& 0x1c` | rows | context | player clips |
|---|---|---|---|
| `0x10` + bit `0x20` | 470 | low posture | layer 4 ← **0xd5 (213)** |
| `0x10` | 434 | **prone** (lying on the back) | layer 2 ← **0xa5 (165)** **and** layer 4 ← **0xb9 (185)** |
| `0x4` | 106, 199 | cover A | paired body 0x6c → layer 4 ← 0xd5 |
| `0x8` | 149, 238 | cover B | paired body 0x82 → layer 4 ← 0x9d |
| other | **37** | **standing, hip or aimed** | layer 4 ← 0xd5 |

165/185 belong to the BhA lying family 164–173/185 (`probe_lmt_pitch <BhA> scan`: joint 1 at
−72…−74° in every one) — 165 is the prone torso of 427/428, 185 the prone reload over it.

Call shape (`0x00dc1f12`): `playMotion(layer = 4, motion, blend = [0x017d0468]+0x50, start = 0,
speed = 1.0, flags)` through player vt+0x78; the pair (`FUN_00a458e0`) comes first for the cover rows.
Bone sets (`probe_blkids` on `pl0000BhA.lmt`): **213 = bones 2..14 (no bone 1)**, **165 and 185 =
bones 1..14** — the hip pair and the aimed clip differ only in the waist bone. All three carry the
usage-1 hand-IK tracks (8/13) and 250-253 finger tracks. `pl0000HgA.lmt` has **no** non-empty
165/185/213 (that is the `FUN_00a459d0` slot remap falling through to `BhA`/`BhB` again).

**Phase 1 = the ammo transfer + the two *resolved* motions.** The reserve count is taken from the
inventory item kinds 0x1d/0x1c/0x1b (`FUN_0062e420(player+0x8b0, 0, 0x1e)`), then at `0x00dc20c4`:
player `playMotion(layer 4, motion = word[player+0x8b4], blend = [0x0150c568], start = float(count),
speed 1.0, flags)`, and the weapon's own `vt+0x74` with `motion = word[weapon+0x3b4]` (handgun thunk
`0x007a0f50`, `RET 0x14`, 5 args → `0x00ccba60`). Phases 2/3 wait for the clip end (`FUN_005e17d0`)
then a 1-frame timer. The writers of `+0x8b4`/`+0x3b4` are *not* reachable by literal-offset search
(unrelated objects share the offset — do not repeat that hunt).

**Weapon-side clips** (`probe_wplmt` on `uWp1012/.../wp1012AcA.lmt`, starts `[0,2,4,6,8,10,…]`, 6
bones: 0 root, 1 slide, 2 const quat, 3+4 the magazine pair): clip 0 = 81 f ready/idle, clip 2 = 43 f
= fire (slide stroke, matches `WP_MOTION_FIRE = 2`), **clips 4 / 6 / 8 = 71 f each = the three magazine
variants** (bones 3/4 translate, usage-2 scale 0.973 = the mag leaving the grip and coming back). Clip
4 starts the mag 0.66 cm off rest (`(6.898,-0.663,-6.014)` vs `(6.978,0,-5.659)`) = the slide-locked
variant; 6 and 8 start at rest.

#### Implemented in the viewer (2026-10-29)
- **2026-11-13 correction:** standing action 37 plays `RELOAD_CLIP = 0xd5` for both variants (hip
  and aimed); the old hip binding to 0xb9 was the prone clip and caused Helena's back-arch. The
  pelvis strip below was removed from `start_moveset_action` — 213 keys no joint 1, so there is
  nothing to mask (native per-layer joint state `FUN_00fa99d0` copies each TrackDef weight, all 1.0
  in BhA, into a 0x34-byte per-joint record; there is no hidden joint-1 mask). Headless Helena hip
  reload: HUD `upper Some(213) action 37`, `JOINT_TRACE` j1 `up 0.99`. Test assertion in
  `native_combat_actions_keep_reload_and_downed_arbitration`. Prone 434 plays 185 on the upper slot (`RELOAD_CLIP_PRONE`; native also re-plays L2 165, already the prone torso) with the same event-driven refill and clip-end finish.
- *(superseded)* `RELOAD_CLIP_AIMED = 0xd5` / `RELOAD_CLIP_HIP = 0xb9`, bound as action-37
  variants 1 / 0; every request site (Digit3, pad X, empty-trigger pull) passes
  `variant: u8::from(pl.aim_held)`.
- *(superseded)* **The pelvis track of a single-slot upper ACTION clip is dropped** (`start_moveset_action`, `examples/play.rs`; moved out of `Moveset::upper_clip` on 2026-11-13 because the generic strip also removed prone 165's lying pelvis and bent the 428 scoot torso ~65° forward):
  165 and 185 both author **bone 1 at 75.6° about −X** (`probe_lmt_pitch <lmt> 185 1` → `pitch -72.5,
  yaw -24.3, roll 13.6` at every key; `probe_lmt_pitch <lmt> scan` lists the whole −73.7 family),
  identical in
  both halves of the pair, and 213 keys bones 2..14 only. Consumed as the only upper slot that value
  arched the torso ~74° **backwards** (user report "Helena's spine was bending backwards while
  reloading"): headless side view `SHOT_FRAME=100 CAM_FREE=243,60,-65,100 AUTORELOAD=1.0 CHAR_ID=1`
  and `JOINT_TRACE` j1 `up 0.26` hip reload
  vs `0.70` walking. Joints 2..14 still come from the clip; the pelvis stays with the lower body.
  `Moveset::upper_clip` itself now keeps joint 1 (`equipment::tests::upper_clip_keeps_the_pelvis_track_and_drops_root_motion`).
  Native almost certainly masks joint 1 per layer (hip reload is L4 0xb9 + L2 0xa5) — replace the
  strip with that mask once read in Ghidra (`ponytail:` note at the strip).
- `RELOAD_WEAPON_MOTIONS = [6, 4, 8]` + `start_weapon_reload` play the weapon's own magazine motion
  through the existing `wp_motion` path (`animate_weapon`); both clips are ~71 frames, so they finish
  together without rate scaling.
- **Grip off while reloading** (`reload_upper(pl)` = the upper source is 185 or 213): the finger
  wrapping early-outs and the support-anchor offset is dropped, because the support hand has to leave
  the gun for the magazine. F7 gained two toggles: **"Dynamic hand grip (fingers + support anchor)"**
  (`Tuning::grip_enabled`) and **"Head look"** (`Tuning::head_look`). `GRIP_IK=0` still overrides.
- Head: the reload clips bow the head at the hands (visible on Helena at the same frame, hip and
  aimed). Native does not rely on the clip alone — see `ANIMATION_FORMAT.md` §4.4 "head look". The
  viewer now applies `bevy_bridge::apply_head_look` (bones 3/4, clamped yaw 60° / pitch 35°) with
  weight `upper_w`, i.e. whenever an upper-body overlay owns the head, aimed at the body forward.
  Headless A/B (`CHAR_ID=1 AUTOAIM_AT=0.1-3 AUTOFIRE_AT=0.2-0.45 AUTORELOAD=1.2 CAP_FRAME=112`,
  `SHOT_CAM=0,130,110,0,120,0`): before = head bowed, hair over the face; after = head up, face
  readable, same clip 213 / same frame.
- Verification recipe: `AUTOFIRE_AT` alone never fires (the fire path needs **aim held**), so spend a
  round with `AUTOAIM_AT=0.1-0.6 AUTOFIRE_AT=0.2-0.45` and reload afterwards with `AUTORELOAD=1.2`
  (hip) or `AUTOAIM_AT=0.1-3.0` (aimed). Measured: mag 15 → 16, reserve 50 → 49, `upper Some((A,185))`
  / `Some((A,213))` for the full clip.


---

## Native Mercenaries Loadout Table (`BH6.exe 0x1797450`) & Custom Loadout Architecture

### How `BH6.exe` Determines Mercenaries Loadouts (`0x1797450`)

In retail RE6 Mercenaries, every character + costume pair loads a fixed `0x70`-byte kit record from the static table at **`0x1797450`** (36 records covering Standard + EX1/EX2 costumes, indexed by pointer table `0x1798410`):

| Offset | Layout | Meaning |
|---|---|---|
| `+0x00` | `u8 char_id, u8 costume, u16 max_hp` | Character (`0` Leon, `1` Helena, `2` Chris, `3` Piers, `4` Jake, `5` Sherry, `6` Ada, `7` Agent), costume (`0` Default, `16` EX1, `2` EX2), HP (`900` = 6 blocks) |
| `+0x10..+0x2b` | `7 × u32` (`kind \| (mode << 12) \| (loaded << 16)`) | Main weapon slots (`0xffff0000` = empty) |
| `+0x2c..+0x47` | `6 × u32` (`kind \| (count << 16)`) | Fixed utility slots: `+0x2c` Herb Tablets (`0x11d`), `+0x30` First Aid Spray (`0x120`), `+0x34` Hand Grenade (`0x113`), `+0x38` Incendiary (`0x114`), `+0x3c` Flash (`0x115`), `+0x40` Remote Bomb (`0x116`) |
| `+0x4c..+0x6f` | `9 × u32` (`kind \| (count << 16)`) | Starting inventory stacks: reserve ammo (`0x201` 9mm, `0x202` 12Ga, `0x203` 7.62, `0x204` 5.56, `0x206` .50 Mag, `0x209` Explosive, `0x20e` Hydra 10Ga) plus extra grenades/herbs/sprays |

### Verified Default (`cos = 0`) Mercenaries Kits (`0x1797450`)

| `CHAR_ID` | Character | Row VA | Main Weapons (loaded) | Reserve Ammo | Herb Tablets | Utilities / Throwables |
|---:|---|---|---|---|---:|---|
| `0` | **Leon** (USA) | `0x1797450` | Wing Shooter `1012` (18), Shotgun `1020` (8) | 9mm ×50, 12Ga ×8 | `8` | Remote Bomb ×4 |
| `1` | **Helena** (USA) | `0x1797530` | **Picador `1011` (16), Hydra `1022` (3), Grenade Launcher `1080` (1)** | 9mm ×50, Hydra 10Ga ×30, Explosive ×12 | **`6`** | *(none by default; EX1 row `0x17975a0` has Spray ×1 + Incendiary ×3)* |
| `2` | **Chris** (Default) | `0x1797610` | Assault Rifle Special, Lightning Hawk `1030` (7), Stun Rod | 5.56 ×60, .50 Mag ×7 | `0` | Hand Grenade ×3 |
| `3` | **Piers** (Default) | `0x17976f0` | Assault Rifle RN, Anti-Materiel Rifle | 9mm ×50, .50 AE ×20 | `0` | First Aid Spray ×1, Remote Bomb ×3 |
| `4` | **Jake** (Default) | `0x17977d0` | Nine-Oh-Nine `1010` (15), Elephant Killer `1031` (5), Hand-to-Hand | 9mm ×50, .50 Action ×10 | `10` | Flash Grenade ×2 |
| `5` | **Sherry** (Default) | `0x17978b0` | MP-AF, Lightning Hawk `1030` (7), Crossbow | 9mm ×30, .50 Mag ×10 | `6` (2× G+G) | First Aid Spray ×1 |
| `6` | **Ada** (Default) | `0x1797990` | Ammo Box 50, Crossbow/Knife | 9mm ×30, Arrows ×60/30 | `8` | Incendiary Grenade ×3 |
| `7` | **Agent** (Default) | `0x1797ae0` | Nine-Oh-Nine `1010` (15), Semi-Auto Sniper, Combat Knife | 9mm ×50, 7.62 ×20 | `4` | Remote Bomb ×5, First Aid Spray ×2 |

### Decoupled Custom Character & Custom Loadout Design (`src/equipment.rs`)

Because MT Framework weapon archives (`uWpNNNN.arc`) and base locomotion (`PlayerBase/pl0000BhA/B.lmt`) are **character-agnostic** (female bodies only apply `FEMALE_WEAPON_SCALE = 0.9` and female mount rows via `WeaponMount::for_body`), our recomp keeps **1:1 retail kits** (`equipment::MERCENARIES_KITS` / `mercenaries_kit(char_id, costume)`) completely decoupled from **custom characters and custom loadouts**:

- **Runtime overrides (already wired in `play.rs` & `play_fx/hud.rs`):**
  - `WEAPONS=1011,1022,1080` — arbitrary main weapon list for any character.
  - `TABLETS=6` — custom starting Herb Tablet count (`RB` / `H` heals `+25 HP`).
  - `UTILITIES=hand:3,flash:2,incendiary:2,remote:2,spray:1` — custom vertical-arm consumables & throwables (`G` or `RB` on vertical arm throws real ballistic grenades/bombs with AoE damage/knockdown/flash-stun, or applies First Aid Spray full heal).
- **Future custom humanoid character import:** Any imported humanoid skeleton mapped onto the `pl0000` bone/retarget contract (`docs/PLAYER_MODS.md`) can pair with any `MercenariesKit` or custom JSON/RON loadout profile without touching animation or weapon code.
