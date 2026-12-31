# RE6 player action table (BH6.exe, Ghidra sweep 4) [STATIC ANALYSIS ONLY]

> **Port status:** The 717-row table is extracted native metadata (action names, evaluator pointers, flags, and costs), not a viewer implementation list. Viewer-covered IDs and limits are indexed in `AGENT_HANDOFF.md`; absent that explicit viewer status, evaluator/callback rows are static findings only. `[C]` confidence tags do not imply a port.

Generated from BH6.exe static data; see PLAYER_CONTROLLER.md "Sweep 4". Columns:

- **idx** — action index passed to uPlayer vt+0xb8 requestAction `FUN_00a45ef0` (`cPlActionMgr` at player+0xf3c).
- **class** — `cPlAction_*` DTI name of the table entry at `0x0176ab90 + idx*8` ({DTI*, flags}).
- **tflags** — second dword of that table entry (attack_ex: variant index; cover actions: cover-side flags 0x4/0x8/0x40…).
- **eval** — uPlIntel evaluator `0x01769db8[idx]` (`this` = uPlIntel, request bytes at +0x484+idx).
- **cost** — `cPlActParam` flags (static init `0x014beab0` → 705 × {u32 flags, f32 regen} at `0x0180ba88`, copied by
  `cPlParam` ctor `FUN_00e05930` into sPlayer+0x4c+0x168 = sPlayer+0x1b4, stride 0xc; read as `sPlayer+0x1b8+idx*0xc`).
  Low nibble = stamina segments (1 segment = 100 units); 0x10 = skip the request-time segment check;
  0x20 = deferred charge (`FUN_00a500a0` waits for +0x4f48 ≥ 0.30 s, consumes, then sets +0x4e68 bit21).
  Without 0x20, the helper sets bit21 immediately; it is a cost-processing latch, not proof of a debit.
  Any immediate cost is taken by `FUN_00a45ef0`. Live Ghidra recheck: 2026-10-14. `read_bytes` samples the
  pre-initialization image (sampled source values are zero); disassembly of initializer `0x014beab0` shows
  writes to those addresses. Do not treat raw zero bytes as effective runtime costs; register-fed values
  were not independently recovered in this audit.
- **regen** — the entry's f32 (`+8`). Values 100 / 33.33 / 25 / 16.67 / 8.333 (= 100/1, /3, /4, /6, /12) and
  −0.01667 (idx 533–549); idle/wait = 33.33, walking/aiming ≈ 16.67–25, firing/tame loops 8.333, melee/run 0.
  **CORRECTED 2026-10-18:** this is the live `+0x3b10` regen multiplier — `FUN_00a75530` copies it on action init via `[0x17d0468]+(idx*3+0x6f)*4`; trace exhausted-upper 20261018-112037 matched actions 1/4/8/381; regen/s = 2.0 × value. Old (wrong) text: Pattern fits a per-action stamina regen rate (units/s), but **sweep 5 proved the field has no runtime reader**
  (only the flags dword is ever indexed); player+0x3b10 (regen multiplier used by `FUN_00a63c50`) is written
  with literal constants by individual actions. Treat the column as designer/dead data (see PLAYER_CONTROLLER.md "Sweep 5").

Indices ≥ 705 (0x2c1) have no param entry (treated as flags 0x10, cost 0).

For automated evaluator-callback grouping and candidate decompilation, see [ghidra-scripts.md](ghidra-scripts.md) and the [Ghidra callback-sweep script](../scripts/ghidra/re6_animation_callback_sweep.py). Its action-row scan is a triage aid; it does not establish clip bindings or implementation status.

**Master locomotion FSM (Ghidra sweep 8) [PARTIAL]:** viewer phase driver wires idle/walk/run/dash start-loop-stop and turn transitions; live input/event/state writers remain approximate. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep8, [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.12, and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep8.

**Slide/turn movement [PARTIAL]:** Viewer routes 411/415/418 and their fixed slide exits; event windows are frame approximations and cover/directional-dive branches are excluded. Action **415** is a distinct `pl_act_sliding_turn` entry (not a 411 sub-action); reverse-direction requests/motion are documented in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep20 and [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.24.

**Aim-strafe/upper-bank motion (Ghidra sweep 11) [PARTIAL]:** viewer wires the body-relative aim clips, camera-yaw turn, slot0/1 fallback, and dash heading; cover-side selector/context and native option/event production remain static or approximate. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep11, [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.15, and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep11.

**Damage-upper action607 completion (Ghidra sweep 12) [PARTIAL]:** the clear-context req0/eligibility→1, otherwise0 mapping is [IMPLEMENTED] and tested with explicit snapshots; live event/request production and cover-context return remain unmodeled. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep12, [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.16, and [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md).

**Traversal exit notes (Ghidra sweeps 21/28):** entries 62–83 have evaluator-specific event-bit and
motion-end handoffs, including conditional `walk_to_wait`/`run_stop`/dash routes. Post-vault actions
179/180 (same `pl_act_getting_over_to_dash` class, different tflags/evaluators at `0x00ab4770` /
`0x00ab47b0`, callback slots `0x0176a084` / `0x0176a088`) differ: 179 completes to walk 4 only;
180 can event31-interrupt to run_stop 7 and on completion chooses dash 8 vs walk 4 from `req[2]`.
Action 178 uses the cover-selector completion path to cover loop 87/129. Newly mapped cover-ready actions
131/175/224/264 share evaluator `0xab3290`, whose completion selects 456 (`+0x4e68` bit5), 308
(`+0x4e74` bit5), or 427 (fallback). Action 180's `0xab47b0` traversal behavior is an existing
Sweep 21 evaluator newly cross-referenced to that action, not a wholly novel evaluator. Details and
unresolved fields: [ANIMATION_FORMAT.md §7.26/§7.34](ANIMATION_FORMAT.md) and
[PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) (Sweeps 21/28).

**Damage-contact exits (Ghidra sweep 33) [PARTIAL]:** actions 663–665 share completion evaluator `0xab48d0` (callback slots `0x0176a814/0x0176a818/0x0176a81c`), which chooses walk-to-wait/walk or context-based routing; action 667 uses `0xab4850` (slot `0x0176a824`) for a stage-dependent weapon-ready continuation (actions 495/34/503); collateral action 666 uses `0xab1110` (slot `0x0176a820`) to return to dash 8 on completion. The clear-context completion mapping for663–665 and fixed action666→dash8 are [IMPLEMENTED] and tested with explicit predicate/state snapshots; context/stage routes remain excluded, and StateOnly visuals/timing keep the overall feature [PARTIAL]. No clip mapping is claimed. Full predicates and unknowns: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 33, [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.40, [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md), and [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 33.

**Prone animation exits (Ghidra sweep 23) [PARTIAL]:** actions 435–438 share completion evaluator `0xab3320` (bit5 selects action 456 vs 427); actions 450–453 share `0xab3410` (completed cover entry selects loop 87 or 129 from sanitized `player+0x4e88` bit2); actions 461–465 share `0xab3af0` (completed actions 462/463 pass the sanitized selector into the prone-move resolver, which requests 428; other variants request 456). Prone turn completions462/463→428 and461/464/465→456 are [IMPLEMENTED] and tested; cover450–453 remains [STATIC ANALYSIS ONLY]/excluded. Callback details: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep23 and [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.29.

**State-word lifecycle (Ghidra sweep 24):** action init clears player `+0x4e68/+0x4e6c/+0x4e70`; slide 411/turn 415 init re-OR `+0x4e68` bits 4 and 2. Evaluator `FUN_00da4650` sets completion bit 28 only after motion completion, once per action instance. `+0x4e88` is read and clamped to 0–7 for cover/prone exits; no writer was identified in the inspected paths, so selector semantics remain open. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 24.

| idx | class | tflags | eval | cost | regen |
|---|---|---|---|---|---|
| 0 | pl_act_wait | 0x0 | 0xab74e0 |  | 33.33 |
| 1 | pl_act_walk_to_wait | 0x0 | 0xab7550 |  | 33.33 |
| 2 | pl_act_emotion | 0x0 | 0xab48d0 |  | 33.33 |
| 3 | pl_act_motion_ex | 0xf | 0xab8d90 |  | 100 |
| 4 | pl_act_walk | 0x0 | 0xab7590 |  | 16.67 |
| 5 | pl_act_walk | 0x1 | 0xab7620 |  | 16.67 |
| 6 | pl_act_run | 0x0 | 0x0 |  | 16.67 |
| 7 | pl_act_run_stop | 0x0 | 0xab8d90 |  | 16.67 |
| 8 | pl_act_dash | 0x0 | 0xab0e30 |  |  |
| 9 | pl_act_dash_turn | 0x1 | 0xab0fb0 |  |  |
| 10 | pl_act_dash_turn | 0x2 | 0xab0fb0 |  |  |
| 11 | pl_act_dash_stop | 0x0 | 0xab7680 |  |  |
| 12 | pl_act_dash_wall_stop | 0x0 | 0xab0ff0 |  |  |
| 13 | pl_act_dash_wall_move | 0x1 | 0xab1110 |  |  |
| 14 | pl_act_dash_wall_move | 0x2 | 0xab1110 |  |  |
| 15 | pl_act_dash_wall_stop | 0x4 | 0xab0ff0 |  |  |
| 16 | pl_act_dash_wall_move | 0x5 | 0xab1110 |  |  |
| 17 | pl_act_dash_wall_move | 0x6 | 0xab1110 |  |  |
| 18 | pl_act_dash_wall_stop | 0x8 | 0xab0ff0 |  |  |
| 19 | pl_act_dash_wall_move | 0x9 | 0xab1110 |  |  |
| 20 | pl_act_dash_wall_move | 0xa | 0xab1110 |  |  |
| 21 | pl_act_back | 0x0 | 0xab76d0 |  | 25 |
| 22 | pl_act_back | 0x0 | 0xab76d0 |  | 25 |
| 23 | pl_act_back | 0x0 | 0xab76d0 |  | 25 |
| 24 | pl_act_gadget | 0x0 | 0xab1150 |  | 25 |
| 25 | pl_act_motion_ex | 0xc | 0xab7710 |  | 25 |
| 26 | pl_act_wireless | 0x1a | 0xab7810 |  | 25 |
| 27 | pl_act_look_gadget | 0x0 | 0xab7780 |  | 25 |
| 28 | pl_act_look_gadget_end | 0x0 | 0xab7710 |  | 25 |
| 29 | pl_act_wireless | 0x1d | 0xab48d0 |  | 25 |
| 30 | pl_act_wireless | 0x1e | 0xab48d0 |  | 25 |
| 31 | pl_act_reaction_ex | 0x1f | 0xab48d0 |  | 25 |
| 32 | pl_act_reaction_ex | 0x20 | 0xab48d0 |  | 25 |
| 33 | pl_act_weapon_ready_begin | 0x0 | 0xabd1d0 |  | 25 |
| 34 | pl_act_weapon_ready_loop | 0x0 | 0xabd540 |  | 25 |
| 35 | pl_act_weapon_ready_end | 0x0 | 0xab11b0 |  | 25 |
| 36 | pl_act_weapon_fire | 0x0 | 0xab78e0 |  | 16.67 |
| 37 | pl_act_weapon_reload | 0x0 | 0xab8250 |  | 16.67 |
| 38 | pl_act_weapon_change | 0x0 | 0xabd860 |  | 16.67 |
| 39 | pl_act_weapon_change | 0x1000 | 0xabdbd0 | arbiter-enabled weapon_change (0x1000 arm of FUN_00a59c10 -> 38/27); req[38]>[41]>[37]>[36] chain, skipped when FUN_00a44340 in 0x112/0x117 and +0xf58==0x29, or +0x4f4c>0 (Sweep 77) | 16.67 |
| 40 | pl_act_wepmode_change | 0x0 | 0xabd860 |  | 16.67 |
| 41 | pl_act_wepmode_change | 0x1000 | 0xabdbd0 | arbiter-enabled wepmode_change (0x1000 arm of FUN_00a74270 -> 40/29); same chain as row 39 (Sweep 77) | 16.67 |
| 42 | pl_act_hand_type_change | 0x0 | 0xab8d90 |  | 16.67 |
| 43 | pl_act_hand_type_change | 0x1000 | 0xab4850 |  | 16.67 |
| 44 | pl_act_weapon_change | 0x400000 | 0xabd860 |  | 16.67 |
| 45 | pl_act_weapon_comn_quick_shot | 0x0 | 0xab8450 | 0x1 |  |
| 46 | pl_act_weapon_comn_quick_shot | 0x1 | 0xab8450 | 0x1 |  |
| 47 | pl_act_weapon_comn_quick_shot | 0x1 | 0xab8450 |  |  |
| 48 | pl_act_weapon_comn_quick_shot | 0x1 | 0xab8450 |  |  |
| 49 | pl_act_weapon_comn_quick_shot | 0x1 | 0xab8450 |  |  |
| 50 | pl_act_weapon_comn_quick_shot | 0x0 | 0xab8450 | 0x1 |  |
| 51 | pl_act_weapon_comn_quick_shot | 0x1 | 0xab8450 |  |  |
| 52 | pl_act_grenade_remocon_action | 0x100 | 0xab8d90 |  | 16.67 |
| 53 | pl_act_grenade_remocon_action | 0x200 | 0xab2240 |  | 16.67 |
| 54 | pl_act_grenade_remocon_action | 0x400 | 0xab8ba0 |  | 16.67 |
| 55 | pl_act_grenade_remocon_action | 0x800 | 0xab8d90 |  | 16.67 |
| 56 | pl_act_tablet_take_out | 0x1000 | 0xab26a0 |  | 16.67 |
| 57 | pl_act_tablet_ready_loop | 0x0 | 0xab23c0 |  | 16.67 |
| 58 | pl_act_tablet_ready_end | 0x0 | 0xabdfe0 |  | 16.67 |
| 59 | pl_act_tablet_take_out | 0x0 | 0xab26a0 |  | 16.67 |
| 60 | pl_act_tablet_eat | 0x0 | 0xab8bf0 |  | 16.67 |
| 61 | pl_act_tablet_make | 0x0 | 0xab8bf0 |  | 16.67 |
| 62 | pl_act_fence | 0x0 | 0xab8d90 |  | 8.333 |
| 63 | pl_act_1m_up | 0x0 | 0xab8d90 |  | 8.333 |
| 64 | pl_act_1m_down | 0x0 | 0xab4730 |  | 8.333 |
| 65 | pl_act_2m_up | 0x0 | 0xab8d90 |  | 8.333 |
| 66 | pl_act_down | 0x0 | 0xab4730 |  | 8.333 |
| 67 | pl_act_land | 0x0 | 0xab4730 |  | 8.333 |
| 68 | pl_act_land | 0x1 | 0xab4730 |  | 8.333 |
| 69 | pl_act_3m_front_jump | 0x0 | 0xab8d90 |  | 8.333 |
| 70 | pl_act_fence | 0x10 | 0xab47b0 |  |  |
| 71 | pl_act_1m_up | 0x10 | 0xab47b0 |  |  |
| 72 | pl_act_1m_down | 0x10 | 0xab47b0 |  |  |
| 73 | pl_act_2m_up | 0x10 | 0xab47b0 |  |  |
| 74 | pl_act_down | 0x10 | 0xab2c70 |  |  |
| 75 | pl_act_land | 0x2 | 0xab2c70 |  |  |
| 76 | pl_act_3m_front_jump | 0x10 | 0xab47b0 |  |  |
| 77 | pl_act_dash_to_getting_over | 0x0 | 0xab2d50 |  |  |
| 78 | pl_act_dash_to_getting_over | 0x100 | 0xab2d50 |  |  |
| 79 | pl_act_1m_down | 0x1e | 0xab4730 |  | 8.333 |
| 80 | pl_act_down | 0x1e | 0xab4730 |  | 8.333 |
| 81 | pl_act_sliding_1m_down_to_cover | 0x0 | 0xab2df0 |  | 8.333 |
| 82 | pl_act_down | 0x20 | 0xab4730 |  | 8.333 |
| 83 | pl_act_getting_over_pupa | 0x0 | 0xab8d90 |  | 8.333 |
| 84 | pl_act_motion_ex | 0x0 | 0xab2700 |  | 16.67 |
| 85 | pl_act_cover_wall_begin | 0x4 | 0xabe2c0 |  | 16.67 |
| 86 | pl_act_cover_wall_loop | 0x84 | 0xabe2c0 |  | 16.67 |
| 87 | pl_act_cover_wall_loop | 0x4 | 0xabe360 |  | 100 |
| 88 | pl_act_cover_wall_end | 0x4 | 0xab8d90 |  | 25 |
| 89 | pl_act_cover_wall_end_to_ready | 0x4 | 0xab2890 |  | 25 |
| 90 | pl_act_cover_wall_hand_type_change | 0x4 | 0xabe970 |  | 25 |
| 91 | pl_act_cover_wall_hand_type_change | 0x20004 | 0xabe970 |  | 25 |
| 92 | pl_act_cover_wall_walk | 0x5 | 0xabeaa0 |  | 25 |
| 93 | pl_act_cover_wall_walk | 0x6 | 0xabeaa0 |  | 25 |
| 94 | count | 0x0 | 0xab2810 |  | 25 |
| 95 | count | 0x0 | 0xab2810 |  | 25 |
| 96 | pl_act_cover_wall_peeping_loop | 0x5 | 0xabef00 |  | 100 |
| 97 | pl_act_cover_wall_peeping_loop | 0x6 | 0xabef00 |  | 100 |
| 98 | pl_act_cover_wall_weapon_ready_begin | 0x5 | 0xab2a60 |  | 25 |
| 99 | pl_act_cover_wall_weapon_ready_begin | 0x6 | 0xab2a60 |  | 25 |
| 100 | pl_act_cover_wall_weapon_ready_loop | 0x5 | 0xabf370 |  | 25 |
| 101 | pl_act_cover_wall_weapon_ready_loop | 0x6 | 0xabf370 |  | 25 |
| 102 | pl_act_cover_wall_weapon_ready_end | 0x5 | 0xab8e10 |  | 25 |
| 103 | pl_act_cover_wall_weapon_ready_end | 0x6 | 0xab8e10 |  | 25 |
| 104 | pl_act_weapon_fire | 0x5 | 0xab78e0 |  | 25 |
| 105 | pl_act_weapon_fire | 0x6 | 0xab78e0 |  | 25 |
| 106 | pl_act_weapon_reload | 0x4 | 0xab8eb0 |  | 25 |
| 107 | pl_act_weapon_change | 0x4 | 0xab2850 |  | 16.67 |
| 108 | pl_act_weapon_change | 0x4 | 0xab2850 |  | 16.67 |
| 109 | pl_act_weapon_change | 0x4 | 0xab2810 |  | 16.67 |
| 110 | pl_act_weapon_change | 0x1005 | 0xab2b40 |  | 16.67 |
| 111 | pl_act_weapon_change | 0x1006 | 0xab2b40 |  | 16.67 |
| 112 | pl_act_weapon_change | 0x1004 | 0xab2810 |  | 16.67 |
| 113 | pl_act_wepmode_change | 0x4 | 0xab2850 |  | 16.67 |
| 114 | pl_act_wepmode_change | 0x4 | 0xab2850 |  | 16.67 |
| 115 | pl_act_wepmode_change | 0x4 | 0xab2810 |  | 16.67 |
| 116 | pl_act_wepmode_change | 0x1005 | 0xab2850 |  | 16.67 |
| 117 | pl_act_wepmode_change | 0x1006 | 0xab2850 |  | 16.67 |
| 118 | pl_act_wepmode_change | 0x1004 | 0xab2810 |  | 16.67 |
| 119 | pl_act_weapon_fire | 0x4 | 0xab78e0 |  | 16.67 |
| 120 | pl_act_grenade_remocon_action | 0x804 | 0xab8bf0 |  | 16.67 |
| 121 | pl_act_tablet_take_out | 0x1004 | 0xab26a0 |  | 16.67 |
| 122 | pl_act_tablet_ready_loop | 0x4 | 0xab23c0 |  | 16.67 |
| 123 | pl_act_tablet_ready_end | 0x4 | 0xabdfe0 |  | 16.67 |
| 124 | pl_act_tablet_take_out | 0x4 | 0xab26a0 |  | 16.67 |
| 125 | pl_act_tablet_eat | 0x4 | 0xab8bf0 |  | 16.67 |
| 126 | pl_act_tablet_make | 0x4 | 0xab8bf0 |  | 16.67 |
| 127 | pl_act_cover_wall_begin | 0x8 | 0xabe2c0 |  | 16.67 |
| 128 | pl_act_cover_wall_begin | 0x88 | 0xabe2c0 |  | 25 |
| 129 | pl_act_cover_wall_loop | 0x8 | 0xabe360 |  | 100 |
| 130 | pl_act_cover_wall_end | 0x8 | 0xab8d90 |  | 25 |
| 131 | pl_act_cover_wall_end_to_ready | 0x8 | 0xab3290 |  | 25 |
| 132 | pl_act_cover_wall_hand_type_change | 0x8 | 0xabe970 |  | 25 |
| 133 | pl_act_cover_wall_hand_type_change | 0x20008 | 0xabe970 |  | 25 |
| 134 | pl_act_cover_wall_walk | 0x9 | 0xabeaa0 |  | 25 |
| 135 | pl_act_cover_wall_walk | 0xa | 0xabeaa0 |  | 25 |
| 136 | count | 0x0 | 0xab2810 |  | 25 |
| 137 | count | 0x0 | 0xab2810 |  | 25 |
| 138 | pl_act_cover_wall_end | 0x808 | 0xab8d90 |  | 25 |
| 139 | pl_act_cover_wall_peeping_loop | 0x9 | 0xabef00 |  | 100 |
| 140 | pl_act_cover_wall_peeping_loop | 0xa | 0xabef00 |  | 100 |
| 141 | pl_act_cover_wall_weapon_ready_begin | 0x9 | 0xab2a60 |  | 25 |
| 142 | pl_act_cover_wall_weapon_ready_begin | 0xa | 0xab2a60 |  | 25 |
| 143 | pl_act_cover_wall_weapon_ready_loop | 0x9 | 0xabf370 |  | 25 |
| 144 | pl_act_cover_wall_weapon_ready_loop | 0xa | 0xabf370 |  | 25 |
| 145 | pl_act_cover_wall_weapon_ready_end | 0x9 | 0xab8e10 |  | 25 |
| 146 | pl_act_cover_wall_weapon_ready_end | 0xa | 0xab8e10 |  | 25 |
| 147 | pl_act_weapon_fire | 0x9 | 0xab78e0 |  | 16.67 |
| 148 | pl_act_weapon_fire | 0xa | 0xab78e0 |  | 16.67 |
| 149 | pl_act_weapon_reload | 0x8 | 0xab8eb0 |  | 16.67 |
| 150 | pl_act_weapon_change | 0x8 | 0xab2850 |  | 16.67 |
| 151 | pl_act_weapon_change | 0x8 | 0xab2850 |  | 16.67 |
| 152 | pl_act_weapon_change | 0x8 | 0xab2810 |  | 16.67 |
| 153 | pl_act_weapon_change | 0x1009 | 0xab2b40 |  | 16.67 |
| 154 | pl_act_weapon_change | 0x100a | 0xab2b40 |  | 16.67 |
| 155 | pl_act_weapon_change | 0x1808 | 0xab2b40 |  | 16.67 |
| 156 | pl_act_wepmode_change | 0x8 | 0xab2850 |  | 16.67 |
| 157 | pl_act_wepmode_change | 0x8 | 0xab2850 |  | 16.67 |
| 158 | pl_act_wepmode_change | 0x8 | 0xab2810 |  | 16.67 |
| 159 | pl_act_wepmode_change | 0x1009 | 0xab2850 |  | 16.67 |
| 160 | pl_act_wepmode_change | 0x100a | 0xab2850 |  | 16.67 |
| 161 | pl_act_wepmode_change | 0x1808 | 0xab2850 |  | 16.67 |
| 162 | pl_act_weapon_fire | 0x8 | 0xab78e0 |  | 16.67 |
| 163 | pl_act_grenade_remocon_action | 0x808 | 0xab8bf0 |  | 16.67 |
| 164 | pl_act_tablet_take_out | 0x1008 | 0xab26a0 |  | 16.67 |
| 165 | pl_act_tablet_ready_loop | 0x8 | 0xab23c0 |  | 16.67 |
| 166 | pl_act_tablet_ready_end | 0x8 | 0xabdfe0 |  | 16.67 |
| 167 | pl_act_tablet_take_out | 0x8 | 0xab26a0 |  | 16.67 |
| 168 | pl_act_tablet_eat | 0x8 | 0xab8bf0 |  | 16.67 |
| 169 | pl_act_tablet_make | 0x8 | 0xab8bf0 |  | 16.67 |
| 170 | pl_act_cover_wall_weapon_ready_begin | 0x1808 | 0xab2950 |  | 16.67 |
| 171 | pl_act_cover_wall_weapon_ready_begin | 0x808 | 0xab2ac0 |  | 16.67 |
| 172 | pl_act_cover_wall_weapon_ready_loop | 0x808 | 0xabf570 |  | 16.67 |
| 173 | pl_act_cover_wall_weapon_ready_end | 0x808 | 0xab8e60 |  | 25 |
| 174 | pl_act_weapon_fire | 0x808 | 0xab78e0 |  | 25 |
| 175 | pl_act_cover_wall_end_to_ready | 0x1008 | 0xab3290 |  | 25 |
| 176 | count | 0x0 | 0xab2d50 |  | 8.333 |
| 177 | count | 0x0 | 0xab2d50 |  | 8.333 |
| 178 | pl_act_getting_over_to_cover | 0x0 | 0xab2df0 |  | 8.333 |
| 179 | pl_act_getting_over_to_dash | 0x80000 | 0xab4770 |  | 8.333 |
| 180 | pl_act_getting_over_to_dash | 0x0 | 0xab47b0 |  | 8.333 |
| 181 | count | 0x0 | 0xab2df0 |  | 8.333 |
| 182 | pl_act_cover_wall_begin | 0x44 | 0xabe2c0 |  | 16.67 |
| 183 | pl_act_cover_wall_loop | 0xc4 | 0xabe360 |  | 16.67 |
| 184 | pl_act_cover_wall_loop | 0x44 | 0xabe360 |  | 100 |
| 185 | pl_act_cover_wall_end | 0x44 | 0xab8d90 |  | 25 |
| 186 | pl_act_cover_wall_end_to_ready | 0x44 | 0xab2890 |  | 25 |
| 187 | pl_act_cover_wall_hand_type_change | 0x44 | 0xabe970 |  | 25 |
| 188 | pl_act_cover_wall_hand_type_change | 0x20044 | 0xabe970 |  | 25 |
| 189 | pl_act_cover_wall_peeping_loop | 0x45 | 0xabef00 |  | 100 |
| 190 | pl_act_cover_wall_peeping_loop | 0x46 | 0xabef00 |  | 100 |
| 191 | pl_act_cover_wall_weapon_ready_begin | 0x45 | 0xab2a60 |  | 25 |
| 192 | pl_act_cover_wall_weapon_ready_begin | 0x46 | 0xab2a60 |  | 25 |
| 193 | pl_act_cover_wall_weapon_ready_loop | 0x45 | 0xabf370 |  | 25 |
| 194 | pl_act_cover_wall_weapon_ready_loop | 0x46 | 0xabf370 |  | 25 |
| 195 | pl_act_cover_wall_weapon_ready_end | 0x45 | 0xab8e10 |  | 25 |
| 196 | pl_act_cover_wall_weapon_ready_end | 0x46 | 0xab8e10 |  | 25 |
| 197 | pl_act_weapon_fire | 0x45 | 0xab78e0 |  | 16.67 |
| 198 | pl_act_weapon_fire | 0x46 | 0xab78e0 |  | 16.67 |
| 199 | pl_act_weapon_reload | 0x44 | 0xab8eb0 |  | 16.67 |
| 200 | pl_act_weapon_change | 0x44 | 0xab2850 |  | 16.67 |
| 201 | pl_act_weapon_change | 0x44 | 0xab2850 |  | 16.67 |
| 202 | pl_act_weapon_change | 0x44 | 0xab2810 |  | 16.67 |
| 203 | pl_act_weapon_change | 0x1045 | 0xab2b40 |  | 16.67 |
| 204 | pl_act_weapon_change | 0x1046 | 0xab2b40 |  | 16.67 |
| 205 | pl_act_weapon_change | 0x1044 | 0xab2810 |  | 16.67 |
| 206 | pl_act_wepmode_change | 0x44 | 0xab2850 |  | 16.67 |
| 207 | pl_act_wepmode_change | 0x44 | 0xab2850 |  | 16.67 |
| 208 | pl_act_wepmode_change | 0x44 | 0xab2810 |  | 16.67 |
| 209 | pl_act_wepmode_change | 0x1045 | 0xab2850 |  | 16.67 |
| 210 | pl_act_wepmode_change | 0x1046 | 0xab2850 |  | 16.67 |
| 211 | pl_act_wepmode_change | 0x1044 | 0xab2810 |  | 16.67 |
| 212 | pl_act_weapon_fire | 0x44 | 0xab78e0 |  | 16.67 |
| 213 | pl_act_grenade_remocon_action | 0x844 | 0xab8bf0 |  | 16.67 |
| 214 | pl_act_tablet_take_out | 0x1044 | 0xab26a0 |  | 16.67 |
| 215 | pl_act_tablet_ready_loop | 0x44 | 0xab23c0 |  | 16.67 |
| 216 | pl_act_tablet_ready_end | 0x44 | 0xabdfe0 |  | 16.67 |
| 217 | pl_act_tablet_take_out | 0x44 | 0xab26a0 |  | 16.67 |
| 218 | pl_act_tablet_eat | 0x44 | 0xab8bf0 |  | 16.67 |
| 219 | pl_act_tablet_make | 0x44 | 0xab8bf0 |  | 16.67 |
| 220 | pl_act_cover_wall_begin | 0x48 | 0xabe2c0 |  | 25 |
| 221 | pl_act_cover_wall_begin | 0xc8 | 0xabe2c0 |  | 25 |
| 222 | pl_act_cover_wall_loop | 0x48 | 0xabe360 |  | 100 |
| 223 | pl_act_cover_wall_end | 0x48 | 0xab8d90 |  | 25 |
| 224 | pl_act_cover_wall_end_to_ready | 0x48 | 0xab3290 |  | 25 |
| 225 | pl_act_cover_wall_hand_type_change | 0x48 | 0xabe970 |  | 25 |
| 226 | pl_act_cover_wall_hand_type_change | 0x20048 | 0xabe970 |  | 25 |
| 227 | pl_act_cover_wall_end | 0x848 | 0xab8d90 |  | 25 |
| 228 | pl_act_cover_wall_peeping_loop | 0x49 | 0xabef00 |  | 100 |
| 229 | pl_act_cover_wall_peeping_loop | 0x4a | 0xabef00 |  | 100 |
| 230 | pl_act_cover_wall_weapon_ready_begin | 0x49 | 0xab2a60 |  | 25 |
| 231 | pl_act_cover_wall_weapon_ready_begin | 0x4a | 0xab2a60 |  | 25 |
| 232 | pl_act_cover_wall_weapon_ready_loop | 0x49 | 0xabf370 |  | 25 |
| 233 | pl_act_cover_wall_weapon_ready_loop | 0x4a | 0xabf370 |  | 25 |
| 234 | pl_act_cover_wall_weapon_ready_end | 0x49 | 0xab8e10 |  | 25 |
| 235 | pl_act_cover_wall_weapon_ready_end | 0x4a | 0xab8e10 |  | 25 |
| 236 | pl_act_weapon_fire | 0x49 | 0xab78e0 |  | 16.67 |
| 237 | pl_act_weapon_fire | 0x4a | 0xab78e0 |  | 16.67 |
| 238 | pl_act_weapon_reload | 0x48 | 0xab8eb0 |  | 16.67 |
| 239 | pl_act_weapon_change | 0x48 | 0xab2850 |  | 16.67 |
| 240 | pl_act_weapon_change | 0x48 | 0xab2850 |  | 16.67 |
| 241 | pl_act_weapon_change | 0x48 | 0xab2810 |  | 16.67 |
| 242 | pl_act_weapon_change | 0x1049 | 0xab2b40 |  | 16.67 |
| 243 | pl_act_weapon_change | 0x104a | 0xab2b40 |  | 16.67 |
| 244 | pl_act_weapon_change | 0x1848 | 0xab2b40 |  | 16.67 |
| 245 | pl_act_wepmode_change | 0x48 | 0xab2850 |  | 16.67 |
| 246 | pl_act_wepmode_change | 0x48 | 0xab2850 |  | 16.67 |
| 247 | pl_act_wepmode_change | 0x48 | 0xab2810 |  | 16.67 |
| 248 | pl_act_wepmode_change | 0x1049 | 0xab2850 |  | 16.67 |
| 249 | pl_act_wepmode_change | 0x104a | 0xab2850 |  | 16.67 |
| 250 | pl_act_wepmode_change | 0x1848 | 0xab2850 |  | 16.67 |
| 251 | pl_act_weapon_fire | 0x48 | 0xab78e0 |  | 16.67 |
| 252 | pl_act_grenade_remocon_action | 0x848 | 0xab8bf0 |  | 16.67 |
| 253 | pl_act_tablet_take_out | 0x1048 | 0xab26a0 |  | 16.67 |
| 254 | pl_act_tablet_ready_loop | 0x48 | 0xab23c0 |  | 16.67 |
| 255 | pl_act_tablet_ready_end | 0x48 | 0xabdfe0 |  | 16.67 |
| 256 | pl_act_tablet_take_out | 0x48 | 0xab26a0 |  | 16.67 |
| 257 | pl_act_tablet_eat | 0x48 | 0xab8bf0 |  | 16.67 |
| 258 | pl_act_tablet_make | 0x48 | 0xab8bf0 |  | 16.67 |
| 259 | pl_act_cover_wall_weapon_ready_begin | 0x1848 | 0xab2950 |  | 25 |
| 260 | pl_act_cover_wall_weapon_ready_begin | 0x848 | 0xab2ac0 |  | 25 |
| 261 | pl_act_cover_wall_weapon_ready_loop | 0x848 | 0xabf570 |  | 25 |
| 262 | pl_act_cover_wall_weapon_ready_end | 0x848 | 0xab8e60 |  | 25 |
| 263 | pl_act_weapon_fire | 0x848 | 0xab78e0 |  | 16.67 |
| 264 | pl_act_cover_wall_end_to_ready | 0x1048 | 0xab3290 |  | 25 |
| 265 | pl_act_lying_down_to_cover | 0x48 | 0xab3410 |  | 16.67 |
| 266 | pl_act_sliding_to_cover | 0x48 | 0xab3410 |  | 16.67 |
| 267 | pl_act_weapon_fire | 0x0 | 0xab8060 | 0x1 |  |
| 268 | pl_act_weapon_fire | 0x0 | 0xab8060 |  | 8.333 |
| 269 | pl_act_weapon_fire | 0x0 | 0xab4850 | 0x1 |  |
| 270 | pl_act_weapon_fire | 0x0 | 0xab4850 |  | 8.333 |
| 271 | pl_act_weapon_fire | 0x0 | 0xab4850 |  | 8.333 |
| 272 | pl_act_weapon_fire | 0x0 | 0xab4850 |  | 8.333 |
| 273 | pl_act_weapon_tame_loop | 0x0 | 0xab15b0 |  | 8.333 |
| 274 | pl_act_weapon_fire | 0x4 | 0xab2850 |  | 8.333 |
| 275 | pl_act_weapon_fire | 0x4 | 0xab2850 |  | 8.333 |
| 276 | pl_act_weapon_tame_loop | 0x4 | 0xab1310 |  | 8.333 |
| 277 | pl_act_cover_wall_weapon_ready_begin | 0x4 | 0xab14e0 |  | 8.333 |
| 278 | pl_act_cover_wall_weapon_ready_end | 0x4 | 0xab1480 |  | 8.333 |
| 279 | pl_act_weapon_tame_loop | 0x4 | 0xab8540 |  | 8.333 |
| 280 | pl_act_weapon_fire | 0x8 | 0xab2850 |  | 8.333 |
| 281 | pl_act_weapon_fire | 0x8 | 0xab2850 |  | 8.333 |
| 282 | pl_act_weapon_tame_loop | 0x8 | 0xab1310 |  | 8.333 |
| 283 | pl_act_cover_wall_weapon_ready_begin | 0x8 | 0xab14e0 |  | 8.333 |
| 284 | pl_act_cover_wall_weapon_ready_end | 0x8 | 0xab1480 |  | 8.333 |
| 285 | pl_act_weapon_tame_loop | 0x8 | 0xab8540 |  | 33.33 |
| 286 | pl_act_weapon_fire | 0x808 | 0xab2850 |  | 8.333 |
| 287 | pl_act_weapon_fire | 0x808 | 0xab2850 |  | 8.333 |
| 288 | pl_act_weapon_fire | 0x808 | 0xab2850 |  | 8.333 |
| 289 | pl_act_weapon_tame_loop | 0x808 | 0xab8540 |  | 8.333 |
| 290 | pl_act_weapon_fire | 0x44 | 0xab2850 |  | 8.333 |
| 291 | pl_act_weapon_fire | 0x44 | 0xab2850 |  | 8.333 |
| 292 | pl_act_weapon_tame_loop | 0x44 | 0xab1310 |  | 8.333 |
| 293 | pl_act_cover_wall_weapon_ready_begin | 0x44 | 0xab14e0 |  | 8.333 |
| 294 | pl_act_cover_wall_weapon_ready_end | 0x44 | 0xab1480 |  | 8.333 |
| 295 | pl_act_weapon_tame_loop | 0x44 | 0xab8540 |  | 8.333 |
| 296 | pl_act_weapon_fire | 0x48 | 0xab2850 |  | 8.333 |
| 297 | pl_act_weapon_fire | 0x48 | 0xab2850 |  | 8.333 |
| 298 | pl_act_weapon_tame_loop | 0x48 | 0xab1310 |  | 8.333 |
| 299 | pl_act_cover_wall_weapon_ready_begin | 0x48 | 0xab14e0 |  | 8.333 |
| 300 | pl_act_cover_wall_weapon_ready_end | 0x48 | 0xab1480 |  | 8.333 |
| 301 | pl_act_weapon_tame_loop | 0x48 | 0xab8540 |  | 33.33 |
| 302 | pl_act_weapon_fire | 0x848 | 0xab2850 |  | 8.333 |
| 303 | pl_act_weapon_fire | 0x848 | 0xab2850 |  | 8.333 |
| 304 | pl_act_weapon_fire | 0x848 | 0xab2850 |  | 8.333 |
| 305 | pl_act_weapon_tame_loop | 0x848 | 0xab8540 |  | 8.333 |
| 306 | pl_act_weapon_fire | 0x10 | 0xab3320 |  | 8.333 |
| 307 | pl_act_weapon_fire | 0x10 | 0xab3320 |  | 8.333 |
| 308 | pl_act_weapon_tame_loop | 0x10 | 0xab15b0 |  | 33.33 |
| 309 | pl_act_weapon_ready_loop | 0x2000000 | 0xab18f0 | ready loop, no bit28 escape: req[34] -> motion_ex 310/314 (bit4); else +0x4f8c vs [0x017d0468+0xdc] (COMISS, threshold = compiled default **1.0f**) -> weapon_fire 311/315 or piers_canon_fire 312/316 (Sweep 77) | 33.33 |
| 310 | pl_act_motion_ex | 0xd | 0xab11b0 |  | 33.33 |
| 311 | pl_act_weapon_fire | 0x0 | 0xab78e0 |  | 33.33 |
| 312 | pl_act_piers_canon_fire | 0x2000000 | 0xab1290 |  | 33.33 |
| 313 | pl_act_weapon_ready_loop | 0x2000010 | 0xab18f0 | same body as row 309: req[34] -> motion_ex 310/314; else 311/315 vs 312/316 by +0x4f8c (Sweep 77) | 33.33 |
| 314 | pl_act_motion_ex | 0xe | 0xab3320 |  | 33.33 |
| 315 | pl_act_weapon_fire | 0x10 | 0xab8f70 |  | 33.33 |
| 316 | pl_act_piers_canon_fire | 0x2000010 | 0xab1290 |  | 33.33 |
| 317 | pl_act_weapon_ready_begin | 0x2000000 | 0xab19c0 | req[34]==0 -> 319; else FUN_00a5b880 pose snapshot -> motion_ex 347/0x188; then req[411]/420/421/422 -> 411-415/353-355; bit28 -> 318 (Sweep 77) | 33.33 |
| 318 | pl_act_weapon_ready_loop | 0x2000000 | 0xab1b20 |  | 100 |
| 319 | pl_act_motion_ex | 0x8 | 0xab11b0 |  | 33.33 |
| 320 | pl_act_cvr_jake_hand_ready_loop | 0x5 | 0xab1d10 |  | 100 |
| 321 | pl_act_cvr_jake_hand_ready_dash | 0x5 | 0xab1f00 |  | 100 |
| 322 | pl_act_cvr_jake_hand_ready_loop | 0x6 | 0xab1d10 |  | 100 |
| 323 | pl_act_cvr_jake_hand_ready_dash | 0x6 | 0xab1f00 |  | 100 |
| 324 | pl_act_cvr_jake_hand_ready_loop | 0x9 | 0xab1d10 |  | 100 |
| 325 | pl_act_cvr_jake_hand_ready_dash | 0x9 | 0xab1f00 |  | 100 |
| 326 | pl_act_cvr_jake_hand_ready_loop | 0xa | 0xab1d10 |  | 100 |
| 327 | pl_act_cvr_jake_hand_ready_dash | 0xa | 0xab1f00 |  | 100 |
| 328 | pl_act_cvr_jake_hand_ready_loop | 0x49 | 0xab1d10 |  | 100 |
| 329 | pl_act_cvr_jake_hand_ready_dash | 0x49 | 0xab1f00 |  | 100 |
| 330 | pl_act_cvr_jake_hand_ready_loop | 0x4a | 0xab1d10 |  | 100 |
| 331 | pl_act_cvr_jake_hand_ready_dash | 0x4a | 0xab1f00 |  | 100 |
| 332 | pl_act_jake_hand_ready_dash | 0x0 | 0xab8860 |  |  |
| 333 | pl_act_jake_hand_ready_dash | 0x1 | 0xab8860 |  |  |
| 334 | pl_act_jake_hand_ready_dash | 0x2 | 0xab8860 |  |  |
| 335 | pl_act_jake_hand_ready_dash | 0x3 | 0xab8860 |  |  |
| 336 | pl_act_jake_hand_ready_dash | 0x4 | 0xab8860 |  |  |
| 337 | pl_act_jake_hand_ready_attack | 0x0 | 0xab1f40 |  |  |
| 338 | pl_act_jake_hand_ready_attack | 0x1 | 0xab1f40 | 0x31 |  |
| 339 | pl_act_jake_hand_quick_attack | 0x0 | 0xab2090 | 0x1 |  |
| 340 | pl_act_jake_hand_quick_attack | 0x1 | 0xab2090 |  |  |
| 341 | pl_act_jake_hand_quick_attack | 0x2 | 0xab2090 | 0x1 |  |
| 342 | pl_act_jake_hand_quick_attack | 0x3 | 0xab2090 | 0x1 |  |
| 343 | pl_act_jake_hand_quick_attack | 0x4 | 0xab2090 | 0x1 |  |
| 344 | pl_act_jake_hand_quick_attack | 0x5 | 0xab2090 | 0x1 |  |
| 345 | pl_act_jake_hand_quick_attack | 0x6 | 0xab2090 | 0x1 |  |
| 346 | pl_act_jake_hand_quick_attack | 0x7 | 0xab2090 | 0x1 |  |
| 347 | pl_act_attack_ex | 0x1e | 0xab21e0 |  |  |
| 348 | pl_act_attack_ex | 0x1f | 0xab21e0 |  |  |
| 349 | pl_act_attack_ex | 0x20 | 0xab21e0 |  |  |
| 350 | pl_act_attack_ex | 0x21 | 0xab21e0 | 0x31 |  |
| 351 | pl_act_attack_ex | 0x22 | 0xabfc40 |  |  |
| 352 | pl_act_attack_ex | 0x23 | 0xab8d90 | 0x31 |  |
| 353 | pl_act_go_lying_down | 0x10 | 0xab2e30 |  |  |
| 354 | pl_act_go_lying_down | 0x20 | 0xab2e30 |  |  |
| 355 | pl_act_go_lying_down | 0x40 | 0xab2e30 |  |  |
| 356 | pl_act_jake_em7400_avoid | 0x0 | 0xab8d90 |  |  |
| 357 | pl_act_jake_em7400_avoid | 0x0 | 0xab8d90 |  |  |
| 358 | pl_act_jake_em7400_avoid | 0x0 | 0xab8d90 |  |  |
| 359 | pl_act_jake_em7400_avoid | 0x0 | 0xab8d90 |  |  |
| 360 | pl_act_jake_em7400_avoid | 0x168 | 0xab8d90 |  |  |
| 361 | pl_act_attack_ex | 0x24 | 0xabfc40 |  |  |
| 362 | pl_act_attack_ex | 0x25 | 0xab8d90 | 0x31 |  |
| 363 | pl_act_attack_ex | 0x26 | 0xab8d90 | 0x31 |  |
| 364 | pl_act_attack_ex | 0x27 | 0xab8d90 | 0x31 |  |
| 365 | pl_act_attack_ex | 0x28 | 0xab8d90 | 0x31 |  |
| 366 | pl_act_attack_ex | 0x29 | 0xab8d90 | 0x31 |  |
| 367 | pl_act_attack_ex | 0x2a | 0xab8d90 | 0x31 |  |
| 368 | pl_act_attack_ex | 0x2b | 0xab8d90 | 0x31 |  |
| 369 | pl_act_attack_ex | 0x2c | 0xab8d90 | 0x31 |  |
| 370 | pl_act_attack_ex | 0x2d | 0xabfc40 |  |  |
| 371 | pl_act_attack_ex | 0x2e | 0xab8d90 | 0x31 |  |
| 372 | pl_act_attack_ex | 0x2f | 0xab8d90 | 0x31 |  |
| 373 | pl_act_attack_ex | 0x30 | 0xabfc40 |  |  |
| 374 | pl_act_attack_ex | 0x31 | 0xabfc40 |  |  |
| 375 | pl_act_attack_ex | 0x32 | 0xab8d90 | 0x31 |  |
| 376 | pl_act_attack_ex | 0x33 | 0xab8d90 | 0x31 |  |
| 377 | pl_act_attack_ex | 0x34 | 0xab8d90 | 0x31 |  |
| 378 | pl_act_attack_ex | 0x35 | 0xabfc40 |  |  |
| 379 | pl_act_attack_ex | 0x36 | 0xab8d90 | 0x31 |  |
| 380 | pl_act_attack_ex | 0x37 | 0xab8d90 | 0x31 |  |
| 381 | pl_act_attack_ex | 0x0 | 0xabdec0 |  |  |
| 382 | pl_act_attack_ex | 0x1 | 0xab8d90 | 0x31 |  |
| 383 | pl_act_attack_ex | 0x2 | 0xabfc40 |  |  |
| 384 | pl_act_attack_ex | 0x3 | 0xab8d90 | 0x31 |  |
| 385 | pl_act_attack_ex | 0x4 | 0xab8d90 | 0x31 |  |
| 386 | pl_act_attack_ex | 0x5 | 0xab8d90 | 0x31 |  |
| 387 | pl_act_attack_ex | 0x6 | 0xab8d90 | 0x31 |  |
| 388 | pl_act_attack_ex | 0x7 | 0xab8d90 | 0x31 |  |
| 389 | pl_act_attack_ex | 0x8 | 0xabfc40 | 0x31 |  |
| 390 | pl_act_attack_ex | 0x9 | 0xabfc40 | 0x31 |  |
| 391 | pl_act_attack_ex | 0xa | 0xab8d90 |  |  |
| 392 | pl_act_attack_ex | 0xb | 0xab4480 |  |  |
| 393 | pl_act_attack_ex | 0xc | 0xab8d90 |  |  |
| 394 | pl_act_attack_ex | 0xd | 0xab8d90 |  |  |
| 395 | pl_act_attack_ex | 0xe | 0xab8d90 |  |  |
| 396 | pl_act_attack_ex | 0xf | 0xab8d90 |  |  |
| 397 | pl_act_attack_ex | 0x10 | 0xab8d90 |  |  |
| 398 | pl_act_attack_ex | 0x11 | 0xab8d90 |  |  |
| 399 | pl_act_attack_ex | 0x12 | 0xab8d90 |  |  |
| 400 | pl_act_attack_ex | 0x13 | 0xab8d90 |  |  |
| 401 | pl_act_attack_ex | 0x14 | 0xab8d90 |  |  |
| 402 | pl_act_attack_ex | 0x15 | 0xab8d90 |  |  |
| 403 | pl_act_attack_ex | 0x16 | 0xabfc40 | 0x1 |  |
| 404 | pl_act_attack_ex | 0x17 | 0xabfc40 | 0x1 |  |
| 405 | pl_act_attack_ex | 0x18 | 0xabfc40 | 0x1 |  |
| 406 | pl_act_attack_ex | 0x19 | 0xabfc40 | 0x1 |  |
| 407 | pl_act_attack_ex | 0x1a | 0xabfc40 | 0x1 |  |
| 408 | pl_act_attack_ex | 0x1b | 0xabfc40 |  |  |
| 409 | pl_act_attack_ex | 0x1c | 0xabfc40 |  |  |
| 410 | pl_act_attack_ex | 0x1d | 0xabfc40 |  |  |
| 411 | pl_act_sliding | 0x0 | 0xabf930 | 0x31 |  |
| 412 | pl_act_sliding | 0x8 | 0xabf930 | 0x31 |  |
| 413 | pl_act_sliding | 0x20 | 0xabf930 | forward aim dive: req[411] from ready/fire/84 → `FUN_00a5ae90` 0x80; BhA 0xbe blend 20 (trace 20261018-194830) |  |
| 414 | pl_act_sliding | 0x0 | 0xab8d90 |  |  |
| 415 | pl_act_sliding_turn | 0x0 | 0xabfb20 |  |  |
| 416 | pl_act_weapon_fire | 0x800010 | 0xab8f70 |  | 8.333 |
| 417 | pl_act_weapon_reload | 0x800010 | 0xabf930 |  | 8.333 |
| 418 | pl_act_sliding_to_stand | 0x0 | 0xab3390 |  | 8.333 |
| 419 | pl_act_go_lying_down | 0x1 | 0xabf710 |  |  |
| 420 | pl_act_go_lying_down | 0x2 | 0xabf710 |  |  |
| 421 | pl_act_go_lying_down | 0x4 | 0xabf710 |  |  |
| 422 | pl_act_go_lying_down | 0x8 | 0xabf710 |  |  |
| 423 | pl_act_weapon_fire | 0x2010 | 0xab8f70 |  | 8.333 |
| 424 | pl_act_weapon_fire | 0x4010 | 0xab8f70 |  | 8.333 |
| 425 | pl_act_weapon_fire | 0x8010 | 0xab8f70 |  | 8.333 |
| 426 | pl_act_weapon_fire | 0x10010 | 0xab8f70 |  | 8.333 |
| 427 | pl_act_lying_down_weapon_ready_loop | 0x0 | 0xac19c0 |  | 100 |
| 428 | pl_act_lying_down_weapon_ready_move | 0x2000 | 0xac1a90 |  | 33.33 |
| 429 | pl_act_lying_down_weapon_ready_turn | 0x0 | 0xab2ef0 |  | 25 |
| 430 | pl_act_lying_down_weapon_ready_turn | 0x0 | 0xab2f70 |  | 25 |
| 431 | pl_act_lying_down_weapon_ready_turn | 0x0 | 0xab2f70 |  | 25 |
| 432 | pl_act_lying_down_weapon_ready_turn | 0x0 | 0xab2f70 |  | 25 |
| 433 | pl_act_weapon_fire | 0x10 | 0xab8f70 |  | 25 |
| 434 | pl_act_weapon_reload | 0x10 | 0xab9180 |  | 25 |
| 435 | pl_act_weapon_change | 0x1010 | 0xab3320 |  | 25 |
| 436 | pl_act_wepmode_change | 0x1010 | 0xab3320 |  | 25 |
| 437 | pl_act_hand_type_change | 0x10 | 0xab3320 |  | 25 |
| 438 | pl_act_weapon_fire | 0x10 | 0xab3320 |  | 25 |
| 439 | pl_act_grenade_remocon_action | 0x810 | 0xab8bf0 |  | 16.67 |
| 440 | pl_act_tablet_take_out | 0x1010 | 0xab26a0 |  | 25 |
| 441 | pl_act_tablet_ready_loop | 0x10 | 0xab23c0 |  | 25 |
| 442 | pl_act_tablet_ready_end | 0x10 | 0xabdfe0 |  | 25 |
| 443 | pl_act_tablet_take_out | 0x10 | 0xab26a0 |  | 25 |
| 444 | pl_act_tablet_eat | 0x10 | 0xab8bf0 |  | 25 |
| 445 | pl_act_tablet_make | 0x10 | 0xab8bf0 |  | 25 |
| 446 | pl_act_gets_up | 0x0 | 0xab92a0 |  | 16.67 |
| 447 | pl_act_gets_up | 0x80000 | 0xab9360 |  | 16.67 |
| 448 | pl_act_gets_up | 0x200000 | 0xab92a0 |  | 16.67 |
| 449 | pl_act_gets_up | 0x280000 | 0xab9360 |  | 16.67 |
| 450 | pl_act_lying_down_to_cover | 0x4 | 0xab3410 |  | 16.67 |
| 451 | pl_act_lying_down_to_cover | 0x8 | 0xab3410 |  | 16.67 |
| 452 | pl_act_sliding_to_cover | 0x4 | 0xab3410 |  | 16.67 |
| 453 | pl_act_sliding_to_cover | 0x8 | 0xab3410 |  | 16.67 |
| 454 | pl_act_stand_to_creeping | 0x0 | 0xab3b70 |  | 25 |
| 455 | pl_act_motion_ex | 0x1 | 0xab8d90 |  | 25 |
| 456 | pl_act_motion_ex | 0x2 | 0xab34a0 |  | 33.33 |
| 457 | pl_act_motion_ex | 0x3 | 0xab93e0 |  | 25 |
| 458 | pl_act_motion_ex | 0x4 | 0xab3b70 |  | 25 |
| 459 | pl_act_creeping_move | 0x0 | 0xab3830 |  | 25 |
| 460 | pl_act_creeping_move | 0x4000 | 0xab3830 |  | 25 |
| 461 | pl_act_lying_down_weapon_ready_turn | 0x30 | 0xab3af0 | 0x1 |  |
| 462 | pl_act_lying_down_weapon_ready_turn | 0x30 | 0xab3af0 |  | 25 |
| 463 | pl_act_lying_down_weapon_ready_turn | 0x30 | 0xab3af0 |  | 25 |
| 464 | pl_act_lying_down_weapon_ready_turn | 0x30 | 0xab3af0 |  | 8.333 |
| 465 | pl_act_lying_down_weapon_ready_turn | 0x30 | 0xab3af0 |  | 8.333 |
| 466 | pl_act_gadget | 0x20 | 0xab1150 |  | 25 |
| 467 | count | 0x0 | 0xab7710 |  | 25 |
| 468 | pl_act_gadget | 0x20 | 0xab7780 |  | 25 |
| 469 | count | 0x0 | 0xab7710 |  | 25 |
| 470 | pl_act_weapon_reload | 0x30 | 0xab3b70 |  | 16.67 |
| 471 | pl_act_weapon_change | 0x30 | 0xab3320 |  | 16.67 |
| 472 | pl_act_wepmode_change | 0x1030 | 0xab3320 |  | 16.67 |
| 473 | pl_act_hand_type_change | 0x30 | 0xab3320 |  | 16.67 |
| 474 | pl_act_grenade_remocon_action | 0x830 | 0xab8bf0 |  | 16.67 |
| 475 | pl_act_tablet_take_out | 0x1030 | 0xab26a0 |  | 16.67 |
| 476 | pl_act_tablet_ready_loop | 0x30 | 0xab23c0 |  | 16.67 |
| 477 | pl_act_tablet_ready_end | 0x30 | 0xabdfe0 |  | 16.67 |
| 478 | pl_act_tablet_take_out | 0x30 | 0xab26a0 |  | 16.67 |
| 479 | pl_act_tablet_eat | 0x30 | 0xab8bf0 |  | 16.67 |
| 480 | pl_act_tablet_make | 0x30 | 0xab8bf0 |  | 16.67 |
| 481 | pl_act_motion_ex | 0xb | 0xab3bb0 | req[34] -> 427; else FUN_00a4a9e0(1)==1 -> gets_up 448/449 (+0xf10<2) or 446/447 (>=2), bit2 splits each pair; otherwise bare ret, no maintenance (Sweep 77) | 16.67 |
| 482 | pl_act_slope_slip_down | 0x0 | 0xab8d90 |  | 16.67 |
| 483 | pl_act_test | 0x0 | 0xab8d90 |  | 8.333 |
| 484 | pl_act_gunemp_ride_on | 0x0 | 0xab8d90 |  | 8.333 |
| 485 | pl_act_gunemp_ride_off | 0x0 | 0xab8d90 |  | 8.333 |
| 486 | pl_act_gunemp_ready_loop | 0x0 | 0xab99f0 |  | 25 |
| 487 | pl_act_gunemp_fire | 0x0 | 0xab9b40 |  | 8.333 |
| 488 | pl_act_gunemp_reaction | 0x0 | 0xab49d0 |  | 8.333 |
| 489 | pl_act_gunemp_reaction | 0x1 | 0xab49d0 |  | 8.333 |
| 490 | pl_act_gunemp_reaction | 0x2 | 0xab49d0 |  | 8.333 |
| 491 | pl_act_gunemp_cover | 0x0 | 0xab4990 |  | 33.33 |
| 492 | pl_act_gunemp_cover | 0x1 | 0xab49d0 |  | 8.333 |
| 493 | pl_act_motion_ex | 0x7 | 0xab4a10 | req[33] -> FUN_00a59740 (494/502/33 by stage); else req[37] -> FUN_00a59870 (498 on stage 0x226, else state-mask); else bare ret (Sweep 77) | 8.333 |
| 494 | pl_act_weapon_ready_begin | 0x1000000 | 0xabfd20 |  | 8.333 |
| 495 | pl_act_weapon_ready_loop | 0x1000000 | 0xabfdf0 |  | 8.333 |
| 496 | pl_act_weapon_ready_end | 0x1000000 | 0xab4a80 |  | 8.333 |
| 497 | pl_act_weapon_fire | 0x1000000 | 0xab9cc0 |  | 8.333 |
| 498 | pl_act_weapon_reload | 0x1000000 | 0xab4af0 |  | 8.333 |
| 499 | pl_act_bike_wait | 0x0 | 0xab4b80 |  | 8.333 |
| 500 | pl_act_bike_action | 0x0 | 0xab9c40 |  | 8.333 |
| 501 | pl_act_bike_hand_type_change | 0x0 | 0xab4c20 |  | 8.333 |
| 502 | pl_act_bike_weapon_ready_begin | 0x0 | 0xabfe80 |  | 8.333 |
| 503 | pl_act_bike_weapon_ready_loop | 0x0 | 0xabff20 |  | 8.333 |
| 504 | pl_act_bike_weapon_ready_end | 0x0 | 0xab4c20 |  | 8.333 |
| 505 | pl_act_bike_weapon_fire | 0x0 | 0xab9cc0 |  | 8.333 |
| 506 | pl_act_bike_hand_type_change | 0x1 | 0xab4850 |  | 8.333 |
| 507 | count | 0x0 | 0x0 |  | 8.333 |
| 508 | count | 0x0 | 0x0 |  | 8.333 |
| 509 | count | 0x0 | 0x0 |  | 8.333 |
| 510 | count | 0x0 | 0x0 |  | 8.333 |
| 511 | count | 0x0 | 0x0 |  | 8.333 |
| 512 | count | 0x0 | 0x0 |  | 8.333 |
| 513 | count | 0x0 | 0x0 |  | 8.333 |
| 514 | count | 0x0 | 0x0 |  | 8.333 |
| 515 | count | 0x0 | 0x0 |  | 8.333 |
| 516 | count | 0x0 | 0x0 |  | 8.333 |
| 517 | count | 0x0 | 0x0 |  | 8.333 |
| 518 | pl_act_water_action | 0x0 | 0xab4d00 |  | 8.333 |
| 519 | pl_act_water_action | 0x1 | 0xee2a50 |  | 8.333 |
| 520 | pl_act_water_action | 0x2 | 0xab4da0 |  | 8.333 |
| 521 | pl_act_water_action | 0x3 | 0xab4da0 |  | 8.333 |
| 522 | pl_act_water_action | 0x4 | 0xab4eb0 |  | 8.333 |
| 523 | pl_act_water_action | 0x5 | 0xab4e10 |  | 8.333 |
| 524 | pl_act_water_action | 0x6 | 0xab4e10 |  | 8.333 |
| 525 | pl_act_water_action | 0x7 | 0xab4eb0 |  | 8.333 |
| 526 | pl_act_water_action | 0x8 | 0xab4e70 |  | 8.333 |
| 527 | pl_act_water_action | 0x9 | 0xab4e70 |  | 8.333 |
| 528 | count | 0x0 | 0x0 |  | 8.333 |
| 529 | count | 0x0 | 0x0 |  | 8.333 |
| 530 | pl_act_water_action | 0xa | 0xab4eb0 |  | 8.333 |
| 531 | pl_act_water_action | 0xb | 0xab4eb0 |  | 8.333 |
| 532 | pl_act_water_die_action | 0xc | 0xab4d00 |  | 8.333 |
| 533 | pl_act_water_action | 0xd | 0xab4f80 |  | -0.01667 |
| 534 | pl_act_emotion | 0xe | 0xab5450 |  | -0.01667 |
| 535 | pl_act_water_action | 0xf | 0xab50c0 |  | -0.01667 |
| 536 | pl_act_water_action | 0x10 | 0xab5150 |  | -0.01667 |
| 537 | pl_act_water_action | 0x11 | 0xab5450 |  | -0.01667 |
| 538 | pl_act_water_action | 0x12 | 0xab51c0 |  | -0.01667 |
| 539 | pl_act_water_action | 0x13 | 0xab5450 |  | -0.01667 |
| 540 | pl_act_water_action | 0x14 | 0xab5250 |  | -0.01667 |
| 541 | pl_act_water_action | 0x15 | 0xab5250 |  | -0.01667 |
| 542 | pl_act_water_action | 0x16 | 0xab5350 |  | -0.01667 |
| 543 | pl_act_water_action | 0x17 | 0xab5350 |  | -0.01667 |
| 544 | pl_act_water_action | 0x18 | 0xab5450 |  | -0.01667 |
| 545 | pl_act_water_action | 0x19 | 0xab5450 |  | -0.01667 |
| 546 | pl_act_water_action | 0x1a | 0xab54b0 |  |  |
| 547 | pl_act_water_action | 0x1b | 0xab5450 |  |  |
| 548 | pl_act_water_dmg_action | 0x224 | 0xab5450 |  | -0.01667 |
| 549 | pl_act_water_dmg_action | 0x225 | 0xab5450 |  | -0.01667 |
| 550 | pl_act_water_die_action | 0x1c | 0xab4d00 |  | 8.333 |
| 551 | pl_act_lightning_rod_action | 0x227 | 0xab55d0 |  | 8.333 |
| 552 | pl_act_lightning_rod_action | 0x228 | 0xab54f0 |  | 8.333 |
| 553 | pl_act_lightning_rod_action | 0x229 | 0xab5560 |  | 8.333 |
| 554 | pl_act_lightning_rod_action | 0x22a | 0xab8d90 |  | 8.333 |
| 555 | pl_act_s904_event_action | 0x0 | 0xab8d90 |  | 8.333 |
| 556 | pl_act_climb_action | 0x22c | 0xabffe0 |  | 8.333 |
| 557 | pl_act_climb_action | 0x22d | 0xabffe0 |  | 8.333 |
| 558 | pl_act_climb_action | 0x22e | 0xac0000 |  | 8.333 |
| 559 | pl_act_climb_action | 0x22f | 0xac0000 |  | 8.333 |
| 560 | pl_act_climb_action | 0x230 | 0xab5610 |  | 8.333 |
| 561 | pl_act_climb_action | 0x231 | 0xab56a0 |  | 8.333 |
| 562 | pl_act_climb_action | 0x232 | 0xab5700 |  | 8.333 |
| 563 | pl_act_climb_action | 0x233 | 0xab5610 |  | 8.333 |
| 564 | pl_act_climb_action | 0x234 | 0xab5610 |  | 8.333 |
| 565 | pl_act_climb_action | 0x235 | 0xab5700 |  | 8.333 |
| 566 | pl_act_climb_action | 0x236 | 0xab5700 |  | 8.333 |
| 567 | pl_act_climb_action | 0x237 | 0xab56a0 |  | 8.333 |
| 568 | pl_act_climb_coop_catch | 0x0 | 0xab56a0 |  | 8.333 |
| 569 | pl_act_single_arm_action | 0x239 | 0xab5890 |  | 8.333 |
| 570 | pl_act_single_arm_action | 0x23a | 0xab58d0 |  | 8.333 |
| 571 | pl_act_tablet_eat | 0x2000000 | 0xab8d90 |  | 8.333 |
| 572 | pl_act_coop_treat | 0x0 | 0xab4890 |  | 8.333 |
| 573 | pl_act_coop_treat | 0x0 | 0xab4890 |  | 8.333 |
| 574 | pl_act_coop_tablet_treat | 0x0 | 0xab4890 |  | 8.333 |
| 575 | pl_act_coop_tablet_treat | 0x0 | 0xab4890 |  | 8.333 |
| 576 | pl_act_coop_help | 0x0 | 0xab4890 |  | 8.333 |
| 577 | pl_act_damage_common | 0x0 | 0xab8d90 |  | 8.333 |
| 578 | pl_act_damage_common | 0x1000 | 0xab8d90 |  | 8.333 |
| 579 | pl_act_damage_common | 0x1 | 0xab8d90 |  | 25 |
| 580 | pl_act_buttobi_damage_common | 0x400 | 0xab4250 |  | 8.333 |
| 581 | pl_act_buttobi_damage_common | 0x0 | 0xab4250 |  | 8.333 |
| 582 | pl_act_buttobi_damage_common | 0x8 | 0xab4250 |  | 100 |
| 583 | pl_act_buttobi_damage_common | 0x10 | 0xab4480 |  | 8.333 |
| 584 | pl_act_buttobi_damage_common | 0x2 | 0xab4250 |  | 8.333 |
| 585 | pl_act_buttobi_damage_to_lying | 0x40 | 0xab3030 |  | 33.33 |
| 586 | pl_act_buttobi_damage_to_lying | 0x80 | 0xab3030 |  | 33.33 |
| 587 | pl_act_buttobi_damage_to_lying | 0x100 | 0xab3b70 |  | 33.33 |
| 588 | pl_act_damage_lying_loop | 0x40 | 0xab45e0 |  | 33.33 |
| 589 | pl_act_damage_lying_loop | 0x2000 | 0xab44c0 |  | 33.33 |
| 590 | pl_act_damage_lying_loop | 0x80 | 0xab45e0 |  | 33.33 |
| 591 | pl_act_damage_gets_up | 0x40 | 0xab4250 |  | 33.33 |
| 592 | pl_act_damage_gets_up | 0x80 | 0xab4250 |  | 33.33 |
| 593 | pl_act_dmg_contact_weapon_ready | 0x2 | 0xab3030 |  | 8.333 |
| 594 | pl_act_damage_common | 0x2 | 0xab3030 |  | 8.333 |
| 595 | pl_act_damage_common | 0x42 | 0xab3030 |  | 8.333 |
| 596 | pl_act_bound_damage_common | 0x50 | 0xab4250 |  |  |
| 597 | pl_act_bound_damage_common | 0x90 | 0xab4250 |  |  |
| 598 | pl_act_bound_damage_common | 0x60 | 0xab4730 |  |  |
| 599 | pl_act_bound_damage_common | 0xa0 | 0xab4730 |  |  |
| 600 | pl_act_damage_common | 0x12 | 0xab3250 |  |  |
| 601 | pl_act_die | 0x1 | 0xab4730 |  |  |
| 602 | pl_act_dmg_contact_weapon_ready | 0x2 | 0xab3030 |  |  |
| 603 | pl_act_damage_common | 0x100 | 0xab3030 |  |  |
| 604 | pl_act_damage_common | 0x200 | 0xab3030 |  |  |
| 605 | pl_act_die | 0x4 | 0xab4730 |  |  |
| 606 | pl_act_die | 0x8 | 0xab4730 |  |  |
| 607 | pl_act_damage_upper | 0x0 | 0xab48d0 |  |  |
| 608 | pl_act_damage_common | 0x4000 | 0xab8d90 |  |  |
| 609 | pl_act_damage_common | 0x4 | 0xab8d90 |  |  |
| 610 | pl_act_damage_upper | 0x1 | 0xab48d0 |  |  |
| 611 | pl_act_damage_ice | 0x0 | 0xab8d90 |  |  |
| 612 | pl_act_damage_upper | 0x2 | 0xab8d90 |  |  |
| 613 | pl_act_damage_upper | 0x3 | 0xab8d90 |  |  |
| 614 | pl_act_damage_common | 0x802 | 0xab3030 |  |  |
| 615 | pl_act_damage_common | 0x4002 | 0xab3030 |  |  |
| 616 | pl_act_damage_common | 0x6 | 0xab3030 |  |  |
| 617 | pl_act_damage_common | 0x3 | 0xab3030 |  |  |
| 618 | pl_act_damage_ice | 0x2 | 0xab3030 |  |  |
| 619 | pl_act_damage_upper | 0x4 | 0xab3030 |  |  |
| 620 | pl_act_damage_upper | 0x5 | 0xab3030 |  |  |
| 621 | pl_act_damage_common | 0x900 | 0xab3030 |  |  |
| 622 | pl_act_damage_common | 0x4100 | 0xab3030 |  |  |
| 623 | pl_act_damage_common | 0x104 | 0xab3030 |  |  |
| 624 | pl_act_damage_upper | 0x6 | 0xab3030 |  |  |
| 625 | pl_act_damage_ice | 0x100 | 0xab3030 |  |  |
| 626 | pl_act_damage_upper | 0x7 | 0xab3030 |  |  |
| 627 | pl_act_damage_upper | 0x8 | 0xab3030 |  |  |
| 628 | pl_act_buttobi_damage_spin | 0x0 | 0xab3c20 |  |  |
| 629 | pl_act_buttobi_damage_spin | 0x0 | 0xab3c20 |  |  |
| 630 | pl_act_damage_fall | 0x0 | 0xab9410 |  |  |
| 631 | pl_act_motion_ex | 0x0 | 0xab8d90 |  |  |
| 632 | pl_act_motion_ex | 0x5 | 0xab8d90 |  |  |
| 633 | pl_act_motion_ex | 0x6 | 0xab8d90 |  |  |
| 634 | pl_act_damage_stage | 0x0 | 0xab8d90 |  |  |
| 635 | pl_act_damage_ex | 0x0 | 0xab8d90 |  |  |
| 636 | pl_act_damage_ex | 0x1 | 0xab8d90 |  |  |
| 637 | pl_act_damage_ex | 0x2 | 0xab4250 |  |  |
| 638 | pl_act_damage_ex | 0x3 | 0xab8d90 |  |  |
| 639 | pl_act_damage_ex | 0x4 | 0xab8d90 |  |  |
| 640 | pl_act_damage_ex | 0x5 | 0xab8d90 |  |  |
| 641 | pl_act_damage_ex | 0x6 | 0xab8d90 |  |  |
| 642 | pl_act_damage_ex | 0x7 | 0xab4250 |  |  |
| 643 | pl_act_damage_em3300 | 0x0 | 0xab3030 |  |  |
| 644 | pl_act_damage_em3300 | 0x1 | 0xab3030 |  |  |
| 645 | pl_act_water_dmg_action | 0x285 | 0xab4eb0 |  |  |
| 646 | pl_act_damage_common | 0x8004 | 0xab8d90 |  |  |
| 647 | pl_act_damage_common | 0x8006 | 0xab3030 |  |  |
| 648 | pl_act_damage_common | 0x8104 | 0xab3030 |  |  |
| 649 | pl_act_damage_griping | 0x0 | 0xab3c60 |  |  |
| 650 | pl_act_setHelperPos | 0x0 | 0xab4730 |  |  |
| 651 | pl_act_setEventAct | 0x0 | 0xab4730 |  |  |
| 652 | pl_act_damage_sticking_begin | 0x100000 | 0xab94a0 |  |  |
| 653 | pl_act_damage_sticking_loop | 0x100000 | 0xab95d0 |  |  |
| 654 | pl_act_damage_sticking_end | 0x100000 | 0xab3ca0 |  |  |
| 655 | pl_act_ext_weapon_ready_begin | 0x100000 | 0xab3da0 |  |  |
| 656 | pl_act_ext_weapon_ready_loop | 0x100000 | 0xab96c0 |  |  |
| 657 | pl_act_ext_weapon_ready_end | 0x100000 | 0xab3c60 |  |  |
| 658 | pl_act_weapon_fire | 0x100000 | 0xab9890 |  |  |
| 659 | pl_act_weapon_reload | 0x100000 | 0xab3da0 |  |  |
| 660 | pl_act_weapon_change | 0x100000 | 0xab3da0 |  |  |
| 661 | pl_act_wepmode_change | 0x100000 | 0xab3da0 |  |  |
| 662 | pl_act_motion_ex | 0x9 | 0xab3c60 |  |  |
| 663 | pl_act_dmg_contact_wait | 0x0 | 0xab48d0 |  |  |
| 664 | pl_act_dmg_contact_move | 0x1 | 0xab48d0 |  |  |
| 665 | pl_act_dmg_contact_move | 0x6 | 0xab48d0 |  |  |
| 666 | pl_act_dmg_contact_dash | 0x0 | 0xab1110 |  |  |
| 667 | pl_act_dmg_contact_weapon_ready | 0x0 | 0xab4850 |  |  |
| 668 | pl_act_go_any_down | 0x0 | 0xab3320 |  |  |
| 669 | pl_act_go_any_down | 0x1 | 0xab3b70 |  |  |
| 670 | pl_act_reaction_stumble | 0x0 | 0xab4770 |  |  |
| 671 | pl_act_reaction_stumble | 0x0 | 0xab4770 |  |  |
| 672 | pl_act_reaction_stumble | 0x1 | 0xab1110 |  |  |
| 673 | pl_act_reaction_m | 0x0 | 0xab48d0 |  |  |
| 674 | pl_act_dmg_motion_ex | 0x0 | 0xab8d90 |  |  |
| 675 | pl_act_reaction_ex | 0x2a3 | 0xab7810 |  |  |
| 676 | pl_act_reaction_ex | 0x2a4 | 0xab7810 |  |  |
| 677 | pl_act_dmg_motion_ex | 0x1 | 0xab8d90 |  |  |
| 678 | pl_act_motion_ex | 0x10 | 0xab8d90 |  |  |
| 679 | pl_act_dmg_motion_ex | 0x4 | 0xab8d90 |  |  |
| 680 | pl_act_reaction_upper | 0x5 | 0xab2810 |  |  |
| 681 | pl_act_reaction_upper | 0x9 | 0xab2810 |  |  |
| 682 | pl_act_reaction_upper | 0x49 | 0xab2810 |  |  |
| 683 | pl_act_reaction_upper | 0x4 | 0xab2810 |  |  |
| 684 | pl_act_reaction_upper | 0x8 | 0xab2810 |  |  |
| 685 | pl_act_reaction_upper | 0x48 | 0xab2810 |  |  |
| 686 | pl_act_dmg_motion_ex | 0x2 | 0xab3030 |  |  |
| 687 | pl_act_dmg_motion_ex | 0x3 | 0xab3030 |  |  |
| 688 | pl_act_dying_loop | 0x0 | 0xab3fb0 |  |  |
| 689 | pl_act_creeping_move | 0x4000000 | 0xab4120 |  |  |
| 690 | pl_act_lying_down_weapon_ready_turn | 0x4000000 | 0xab4480 |  |  |
| 691 | pl_act_motion_ex | 0xa | 0xab4210 |  |  |
| 692 | pl_act_die | 0x0 | 0xab4730 |  |  |
| 693 | pl_act_die | 0x2 | 0xab4730 |  |  |
| 694 | pl_act_die_stage | 0x0 | 0xab4730 |  |  |
| 695 | pl_act_die_zombie_gus | 0x0 | 0xab4730 |  |  |
| 696 | pl_act_die_zombie_gus | 0x10 | 0xab4730 |  |  |
| 697 | pl_act_motion_ex | 0x11 | 0xab4850 |  |  |
| 698 | pl_act_motion_ex | 0x12 | 0xab5910 |  |  |
| 699 | pl_act_motion_ex | 0x13 | 0xab59b0 |  |  |
| 700 | pl_act_motion_ex | 0x14 | 0xab59f0 |  |  |
| 701 | pl_act_motion_ex | 0x15 | 0xab4730 |  |  |
| 702 | pl_act_motion_ex | 0x16 | 0xab4730 |  | 8.333 |
| 703 | pl_act_test | 0x0 | 0xee2a50 |  | 8.333 |
| 704 | pl_act_test | 0x1 | 0xee2a50 |  |  |
| 705 | em1000_act | 0x0 | 0xbf666666 | — | — |
| 706 | em3000_act | 0x0 | 0x40200000 | — | — |
| 707 | em3100_act | 0x0 | 0x3eb33333 | — | — |
| 708 | em3200_act | 0x0 | 0x2 | — | — |
| 709 | em3300_act | 0x0 | 0x8 | — | — |
| 710 | em4700_act | 0x0 | 0x28 | — | — |
| 711 | em5000_act | 0x0 | 0x29 | — | — |
| 712 | em5000_act | 0x0 | 0x2c | — | — |
| 713 | em5600_act | 0x0 | 0x38 | — | — |
| 714 | em5700_act | 0x0 | 0x39 | — | — |
| 715 | em7600_act | 0x0 | 0x3a | — | — |
| 716 | emXXXX_act | 0x0 | 0x3b | — | — |

## Prone fire/reload evaluator notes (Ghidra sweep 22) [PARTIAL]

- Callback pointer table base is `0x01769db8` (4-byte slots): action **416** slot `0x0176a438`, actions **423–426** slots `0x0176a454–0x0176a460`, and action **433** slot `0x0176a47c` point to shared weapon-fire evaluator `FUN_00ab8f70`. Action **434** slot `0x0176a480` points to `FUN_00ab9180`.
- The 434 prone-reload evaluator can route Aim release into dying-loop action **688** when `FUN_00a532c0()==1` and bleed-out timer `player+0x3aac` is nonzero; otherwise its get-up gate routes through `FUN_00a5ae10` to **446–449**. Request bytes `uPlIntel+0x633/+0x634` select prone turns 431/432 when HP-state is not 1.
- Shared prone-fire evaluator `FUN_00ab8f70` processes weapon selection/alternate requests before directional actions 430, 429, 431, 432 (`uPlIntel+0x632/+0x631/+0x633/+0x634`), then Fire request 36 (`+0x4a8`); action completion uses `player+0x4e68` bit 28. Full branch conditions and helper flags: [ANIMATION_FORMAT.md §7.28](ANIMATION_FORMAT.md).
- **[PARTIAL] Viewer status:** Action434 recovery uses HP/+0x4e78 bit2 to select446–449; prone-fire movement/queued-fire/completion routes are wired. Eligibility, req[38]/[41]/[42] outputs, and cadence remain unmapped. Equipment435–438 completion to456/427 uses StateOnly timing; turns461–465 are [IMPLEMENTED] fixed completion routes.

## Cover weapon-ready loop evaluator (Ghidra sweep 25) [STATIC ANALYSIS ONLY]

- Actions **172** (`pl_act_cover_wall_weapon_ready_loop`, tflags `0x808`) and **261** (same class, tflags `0x848`) use `FUN_00abf570` at callback slots `0x0176a068` and `0x0176a1cc` (table base `0x01769db8`). On Aim release, `FUN_00a47ae0` sends stage value `0x226` to action **496**; value `0x227` selects **35** or **504** based on signed `player+0x4e84`; other values go to **35**. During normal input, dive requests **420/421/422** at `uPlIntel+0x628/+0x629/+0x62a` preempt Fire 36, weapon change 38, request 41, reload 37, and request 56. For req420, mask `0x48` routes to action 131 (`pl_act_cover_wall_end_to_ready`), otherwise flag `0x2` through `FUN_00a48d80` normally requests 420 (`FUN_004805e0` result `0x119/0x11a` selects 270/268); req421/422 flags `0x4/0x8` request those actions. See [PLAYER_CONTROLLER.md Sweep 25](PLAYER_CONTROLLER.md) and [ANIMATION_FORMAT.md §7.31](ANIMATION_FORMAT.md) for offsets and limitations.

## Damage-lying and damage-reaction evaluators (Ghidra sweep 26) [PARTIAL]

- Action rows **588/590** (`pl_act_damage_lying_loop`, tflags `0x40/0x80`) point to `FUN_00ab45e0`. Its observed routes are 585/586 (`pl_act_buttobi_damage_to_lying`), 701/702 (`pl_act_motion_ex`), 591/592 (`pl_act_damage_gets_up`), 456 (`pl_act_motion_ex`), and 427 (`pl_act_lying_down_weapon_ready_loop`), gated by state bits, request bytes, and `FUN_00a4a9e0(1)`.
- Shared callback `FUN_00ab3030` applies to player rows585/586,593–595,602–604,614–627,647/648,686/687; enemy-specific643/644 are excluded. It gates requests on event31 and completion bit28; timing is unknown.
- **[PARTIAL] Viewer status:** damage-lying588/590 and common player-reaction branches are wired/tested from explicit state/event snapshots; live event production, clip identity, and timing remain unmodeled. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep26 and [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.32.

## Get-up evaluator notes (Ghidra sweep 27) [PARTIAL]

- Rows446/448 use `FUN_00ab92a0`;447/449 use `FUN_00ab9360`. Reselection is bit29+`+0x4e78` bit2; event31+bit14 hands to1; completion routes first pair to0, second to4. **[PARTIAL] Viewer status:** branches are wired/tested from `PL_4E78`/`PL_4C0` snapshots; 446 uses B0xc6, 447 uses four direction-selected B clip pairs with L1/L3 overlays (three trace-backed sectors, positive-rear inferred from authored +180° clip0x144), 448 remains StateOnly, and 449 keeps the prior fixed clip. The fourth row's runtime weight is unverified; exact native blend updates remain partial. Details: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep27 and get-up runtime follow-up; [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.33/§7.83.

## Critical dying-loop crawl/turn evaluator (Ghidra sweep 29) [PARTIAL]

- Rows **688–691** use callbacks `FUN_00ab3fb0`, `FUN_00ab4120`, `FUN_00ab4480`, and `FUN_00ab4210`; their callback slots are `0x0176a878`, `0x0176a87c`, `0x0176a880`, and `0x0176a884` respectively (table base `0x01769db8`). Rows 688–690 are dying-loop, creeping-move, and lying-down weapon-ready turn; row 691 is `pl_act_motion_ex`.
- In the HP-1/nonzero bleed-timer branch of action 688, Fire request 36 can route to 392; otherwise request 690 is checked before request 689. Action 689 remains active only while its own request 689 remains asserted and Aim/turn requests are clear; request 690 selects the turn, while Aim/released request/critical-state exit returns to 688. The request array is `uPlIntel+0x484+action_id`, resolving `+0x735/+0x736` to requests 689/690.
- Action 690 shares `FUN_00ab4480` with rows 392 and 583; completion bit 28 at `player+0x4e68` routes these to 688. Action 691 completion routes to 427. Full branch order, helper addresses, and unresolved clip/event details: [PLAYER_CONTROLLER.md Sweep 29](PLAYER_CONTROLLER.md); animation evaluator summary: [ANIMATION_FORMAT.md §7.35](ANIMATION_FORMAT.md). [PARTIAL] Viewer branches 688–691 are wired/tested from explicit player snapshots; live request/event production and StateOnly timing remain approximate. Water/tablet routes are excluded.

## Water action continuation evaluators (Ghidra sweep 29) [STATIC ANALYSIS ONLY]

- Rows **535/538** (`pl_act_water_action`) use `FUN_00ab50c0` / `FUN_00ab51c0` at callback slots `0x0176a614/0x0176a620`; both test L0/coll0 event31 with `uPlIntel+0x69e` (request538), then the float gate `player+0x4f4c <= 0` and clear request535 at `uPlIntel+0x69b` to select 537 or 539 respectively. Rows **537/539** share `FUN_00ab5450` at `0x0176a61c/0x0176a624`; completion bit28 selects 535 when req[535] is held, otherwise 533. Callback table base: `0x01769db8`.
- Full transition/gate evidence and unknown timer semantics: [PLAYER_CONTROLLER.md Sweep 29](PLAYER_CONTROLLER.md), [ANIMATION_FORMAT.md §7.36](ANIMATION_FORMAT.md). These are native evaluator paths only; no clip mapping or viewer binding is asserted.
- **Collateral req[59] route:** action688 passes flag `0x10` to `FUN_00a5a350`; outside state 1, either `(short)(player+0xf10)<(short)(player+0xf12)` or `*(float *)(player+0x3b00)<*(float *)(player+0x3b04)` enables the route, then `player+0x4e68` bit5 chooses action475 (`0x1db`) or 440 (`0x1b8`), both `pl_act_tablet_take_out`. The compared-field and linked-object meanings remain unresolved; full predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 29.

## Climb action continuation evaluators (Ghidra sweep 30) [STATIC ANALYSIS ONLY]

- Actions **558/559** (`pl_act_climb_action`, tflags `0x22e/0x22f`) use `FUN_00ac0000` via callback slots `0x0176a670/0x0176a674`. `FUN_00ab9d80` may divert to action **562** before completion; otherwise bit28 sends 558→557 and 559→556.
- Actions **561/567** and cooperative-catch action **568** share `FUN_00ab56a0` (slots `0x0176a67c/0x0176a694/0x0176a698`): completion bit28 plus `player+0x4e68` bit14 selects action **556** (bit set) or **557** (clear).
- Actions **562/565/566** use `FUN_00ab5700`; it updates `player+0x4e74` bit12 from `player+0x4f4c`, with contextual transitions to 560 or 557. Detailed gates, exact offsets, and unknown state semantics: [PLAYER_CONTROLLER.md Sweep 30](PLAYER_CONTROLLER.md); animation summary: [ANIMATION_FORMAT.md §7.37](ANIMATION_FORMAT.md). No evaluator-to-viewer binding is claimed.

## Sweep 31 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Water action rows **522/525/530/531** (`pl_act_water_action`) point to shared evaluator `FUN_00ab4eb0`; callback slots are `0x0176a5e0/0x0176a5ec/0x0176a600/0x0176a604` (table base `0x01769db8`). L0/coll0 event31 plus `uPlIntel+0x68c/+0x692/+0x693` prioritizes destinations **520/526/527**; otherwise completion bit28 routes to **518**.
- Lightning-rod row **551** (`pl_act_lightning_rod_action`, tflags `0x227`) points to `FUN_00ab55d0` at `0x0176a654`; completion bit28 routes to action **552** (`0x228`). The row's successor callback pointer `0x00ab54f0` has no Ghidra function in the current analysis database.
- These are static evaluator mappings only, not viewer bindings or authored animation/clip identifications. Evidence, branch details, and limitations: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 31; [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.38.

## Sweep 32 evaluator cross-reference [PARTIAL]
- Row **652** (`pl_act_damage_sticking_begin`) points to `FUN_00ab94a0` at slot `0x0176a7e8`; event31 plus mode/input flags routes to actions **655/656** or **662**, with completion fallback to **653**. Row **653** (`pl_act_damage_sticking_loop`) points to `FUN_00ab95d0` at `0x0176a7ec`; it repeats mode/input routing behind a state guard but does not test event31 or generic completion.
- Row **656** (`pl_act_ext_weapon_ready_loop`) points to `FUN_00ab96c0` at `0x0176a7f8`; its guarded request order can route to fire **658**, reload **659**, weapon-change helper `FUN_00a59c10` (may request **660**), mode-selection helper `FUN_00a74270` (may request **661**), or Aim-release return **653**. Shared guard `FUN_00ab6590` may instead request damage-sticking end **654** using mode/timer predicates.
- Callback table base is `0x01769db8`; the viewer implements snapshot-based portions of actions 652/653/656, including damage-sticking event/completion arbitration and weapon-ready fire/reload/change/Aim transitions. Opaque helper results use explicit `PL_EVAL_*` snapshots; live producers, helper fallback paths, and complete state-guard logic remain unmodeled, so the evaluator routes are [PARTIAL] and no clips are identified. Exact branch conditions and unresolved flag semantics: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 32; animation summary: [ANIMATION_FORMAT.md §7.39](ANIMATION_FORMAT.md); player-facing note: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

## Sweep 34 evaluator cross-reference [PARTIAL]
- Row **669** (`pl_act_go_any_down`, tflags `0x1`) points to `FUN_00ab3b70` at callback slot `0x0176a82c`; on motion-finished bit28 it passes the sanitized selector to `FUN_00a49020`, whose `FUN_00590b00` lookup chooses the indexed object slot (`+0x24+selector*4`, selector 0–7) and sends action **456** (`pl_act_motion_ex`, `0x1c8`) through that object's vtable `+0xb8`. The selector chooses the dispatch recipient, not the action ID.
- Rows **675/676** (`pl_act_reaction_ex`, tflags `0x2a3/0x2a4`) share `FUN_00ab7810` at slots `0x0176a844/0x0176a848`. The shared request resolver `FUN_00ab5a30` gets first opportunity to handle the frame; otherwise motion-finished bit28 routes to walk-to-wait/walk (1/4) when context bits12/13 are clear, or to context-mask-selected cover-wall weapon-ready actions when either is set.
- Callback table base is `0x01769db8`. The clear-context completion mapping for675/676 (req0 plus explicit wait predicate→1, otherwise4) is [IMPLEMENTED] and tested with explicit snapshots; common request arbitration and context/cover routes remain [PARTIAL]/excluded, and StateOnly visuals/timing remain partial. Action669's object-VTable route remains excluded/static. Clip identity and authored timing are unestablished. Full evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep34; [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.41; [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep34.

## Sweep 35 callback cross-reference [PARTIAL]
- Rows **670/671** (`pl_act_reaction_stumble`) share `FUN_00ab4770` (slots `0x0176a830/0x0176a834`) and complete to action **4** (`pl_act_walk`); row **672** uses `FUN_00ab1110` (`0x0176a838`) and completes to action **8** (`pl_act_dash`). Each waits for motion-finished bit28; selector sanitization chooses the dispatch recipient, not these fixed action IDs.
- Row **697** (`pl_act_motion_ex`, tflags `0x11`; slot `0x0176a89c`) completes through `FUN_00a47a50`: table `0x226` → **495**, table `0x227` plus signed `player+0x4e84 >= 0` → **503**, otherwise **34**. Rows **699/700** (`0x0176a8a4/0x0176a8a8`) complete to **698/0** respectively; row 699's sanitized selector chooses the recipient object, with 698 fixed as the action ID. Rows **701/702** (`0x0176a8ac/0x0176a8b0`) complete to **1**.
- Row **698** points to `0x00ab5910`, but Ghidra has no function defined at that address; no behavior beyond the 699→698 destination is claimed. Callback base: `0x01769db8`. Fixed stumble670/671→4,672→8 and701/702→1 transitions are [IMPLEMENTED] and tested at evaluator level; StateOnly timing is partial. Later stage/context routes remain excluded/static; no clip identity is implied. Full evidence/limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 35; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.42; gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass and status protocol: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 35.

## Sweep 36 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **57** (`pl_act_tablet_ready_loop`) points to `FUN_00ab23c0` at `0x01769e9c`. The callback prioritizes requests 38, 41, then 57; when 57 is absent it uses a state-dependent fallback, and when present it considers request 37 before lower-priority cover-wall requests 85/127. The latter are gated by `player+0x4e68 & 0x3010` and dispatch through `FUN_00a684e0` to actions 85/86 or 127/128.
- Rows **60/61** (`pl_act_tablet_eat/make`) share `FUN_00ab8bf0` at `0x01769ea8/0x01769eac`. At bit-28 completion, bit 5 selects action 456; otherwise an object descriptor must satisfy `(returned_record+0x18 & 0xffff00) == 0x12000` before state-dependent exits are considered. Missing/mismatching descriptor data uses the shared fallback; matching data routes by bits 12/13, bit 4, and req[0] to helper-selected actions or 1/4.
- Callback table base is `0x01769db8`. Request/state/descriptor semantics and clip/timing identity are unresolved. Full branch evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 36; animation detail: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.43; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); verification/status protocol: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 36. All findings are [STATIC ANALYSIS ONLY].

## Sweep 37 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **58/123/166/216/255/442/477** (`pl_act_tablet_ready_end`) share `FUN_00abdfe0`; row 58's callback pointer is at `0x01769ea0`. It handles req[33]/req[36] before req[38]/req[41], then bit-28 completion through context-sensitive action/helper routes. The exact request gates and state-bit distinctions are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 37.
- Rows **56/59** (`pl_act_tablet_take_out`) share `FUN_00ab26a0` at `0x01769e98/0x01769ea4`; on bit-28 completion, the selector-resolved state word chooses action **479/444**, **218/125**, **257/168**, or fallback **60** according to bits 4/5, 12/19, and 13/19.
- Callback table base is `0x01769db8`. No viewer binding or animation identity was established; both evaluator routes remain [STATIC ANALYSIS ONLY]. Further caveats: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.44; [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 37.

## Sweep 38 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **84** (`pl_act_motion_ex`, tflags `0`) uses `FUN_00ab2700` at callback slot `0x01769f08`. With `FUN_00a443e0()==0`, req[411] (`+0x61f`) has priority and dispatches slide action **413** through `FUN_00a5ae90` flag `0x80` and the sanitized `player+0x4e88` selector.
- Absent req[411], requests **420/421/422** (`+0x628/+0x629/+0x62a`) run in order through `FUN_00a48d80` flags `0x2/0x4/0x8`; contextual results `0x119/0x11a` redirect request 420 to **270/268**. With no handled request, completion bit28 sends action **1** (`pl_act_walk_to_wait`); request/state meanings and clip identity remain unresolved.
- These routes have no matching viewer binding and remain [STATIC ANALYSIS ONLY]. Callback base is `0x01769db8`; exact predicates/evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 38; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.45; gameplay note: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass/status record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 38.

## Sweep 39 cover-peeping evaluator cross-reference [STATIC ANALYSIS ONLY]
- Actions **96/97, 139/140, 189/190, and 228/229** (`pl_act_cover_wall_peeping_loop`) share `FUN_00abef00`; callback slots are `0x01769f38/0x01769f3c`, `0x01769fe4/0x01769fe8`, `0x0176a0ac/0x0176a0b0`, and `0x0176a148/0x0176a14c`. Its `FUN_00ab9f00` cover/object gate and released-Aim `req[34]` route use `FUN_00a48790` and the sanitized `player+0x4e88` selector.
- With Aim held, `req[36]` can route to grenade-remote-control actions **474/439, 213/120, 252/163, or 55** only after the `map_actor_action_state()==0x2000` and selected-record-byte `==1` gates; `FUN_00a483c0` distinguishes `player+0x4e68` bits 4/5, 12/13, and 19. Full predicates and unknown semantics: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 39; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.46; gameplay summary: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); tracking record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 39. No viewer binding or animation identity was found; both discoveries are [STATIC ANALYSIS ONLY].

## Sweep 40 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **589** (`pl_act_damage_lying_loop`, tflags `0x2000`) uses `FUN_00ab44c0` at slot `0x0176a6ec`. Aim release routes to **691**; with `FUN_00a4a9e0(1)==1`, req[701] then req[1] may route to **701/702** or **591/592** according to the selected object's bit 5. On completion, that predicate selects **591/592**; otherwise current bit 5 selects **456/427**.
- Rows **572–576** (`pl_act_coop_treat`, `pl_act_coop_tablet_treat`, `pl_act_coop_help`) share `FUN_00ab4890` at slots `0x0176a6a8`–`0x0176a6b8`; on bit-28 completion it sanitizes the selector and sends fixed action **44** (`pl_act_weapon_change`) to the resolved recipient.
- Callback xrefs, destination rows, and exact predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 40; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.47; gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 40. Both evaluator discoveries remain [STATIC ANALYSIS ONLY], with no viewer binding, clip identity, or action semantics asserted.

## Sweep 41 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **630** (`pl_act_damage_fall`) uses `FUN_00ab9410` at slot `0x0176a790`; on bit-28 completion, the zero-extended word at `player+0xf10` selects action **601** (`pl_act_die`) for 0, **596** (`pl_act_bound_damage_common`) for 1, or **588** (`pl_act_damage_lying_loop`) for ≥2. `FUN_00a45d60` resolves the recipient selector and `FUN_00a47700` dispatches the fixed destination.
- Rows **649**, **657**, and **662** (`pl_act_damage_griping`, `pl_act_ext_weapon_ready_end`, `pl_act_motion_ex`) share `FUN_00ab3c60` at slots `0x0176a7dc/0x0176a7fc/0x0176a810`; at bit-28 completion it resolves the selector recipient and sends fixed action **653** (`pl_act_damage_sticking_loop`) through `FUN_00a494b0`.
- Callback xrefs and destinations, including action rows 588, 596, 601, and 653: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 41; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.48; gameplay caveats: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 41. Both findings are [STATIC ANALYSIS ONLY], without a viewer binding, clip identity, or interpretation of `player+0xf10`.

## Sweep 42 bike action evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **500** (`pl_act_bike_action`) uses `FUN_00ab9c40` at callback slot `0x0176a588`; a linked-object DTI/class match plus object flag bit 23 can suppress its transition, otherwise callback-context byte `+0x678 == 0` dispatches bike-wait action **499** through `FUN_00a477f0`.
- Rows **501** and **504** (`pl_act_bike_hand_type_change` / `pl_act_bike_weapon_ready_end`) share `FUN_00ab4c20` at slots `0x0176a58c/0x0176a598`. Byte `+0x4ae` preempts byte `+0x4a5`; absent both, bit-28 completion routes to **499**. Before completion, pose maintenance runs and byte `+0x678` can request **500**. The first helper path carries immediate `0x1f5`; callback-byte/object-field semantics remain unknown.
- These native action routes do not identify bike clips or gameplay triggers and remain [STATIC ANALYSIS ONLY]. Exact predicates/xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 42; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.49; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 42.

## Sweep 43 weapon-fire callback cross-reference [STATIC ANALYSIS ONLY]
- Rows **497** (`pl_act_weapon_fire`) and **505** (`pl_act_bike_weapon_fire`) share `FUN_00ab9cc0`, at callback slots `0x0176a57c` and `0x0176a59c`. Fire req[36] passes only through `FUN_00ab6710`'s helper predicate; when Fire is absent, req[34] release and bit-28 completion select ready-state endpoints instead.
- Stage `0x226` resolves Fire to **497**, Aim release to ready-end **496**, and completion to ready-loop **495**. Stage `0x227` selects Fire **505** vs **36**, ready-end **504** vs **35**, and ready-loop **503** vs **34**, using signed `player+0x4e84` for the split. This is a static action-flow map only; stage/field and gate meanings, clips, and firing outcome remain unknown. Both discoveries are [STATIC ANALYSIS ONLY]. Detailed predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 43; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.50; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 43.

## Sweep 44 reaction/death evaluator cross-reference [PARTIAL]
- Row **673** (`pl_act_reaction_m`) uses `FUN_00ab48d0` at slot `0x0176a83c`, extending the previously mapped 663–665 callback family. Completion uses action 1/4 in clear context (req[0] plus wait predicate selects 1); context bits 12/13 instead use `FUN_00a489e0`.
- Rows **692/693** (`pl_act_die`), **694** (`pl_act_die_stage`), and **695/696** (`pl_act_die_zombie_gus`) share `FUN_00ab4730` at slots `0x0176a888`–`0x0176a898`; completion bit 28 routes the sanitized-selector recipient to fixed action **1** (`pl_act_walk_to_wait`).
- [PARTIAL] The clear-context action-673 evaluator branch is wired/tested; its context-selector route and rows 692–696 remain unimplemented/excluded. No clip identity or action-name semantics are inferred. This mixed finding is [PARTIAL]. Full predicates and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 44; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.51; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 44.

## Sweep 46 evaluator cross-reference [PARTIAL]
- Rows **650/651** use `FUN_00ab4730` at callback slots `0x0176a7e0/0x0176a7e4`; on `player+0x4e68` bit-28 completion they route the sanitized-selector recipient to action **1**. Rows **680–685** share `FUN_00ab2810` at slots `0x0176a858`–`0x0176a86c`; completion routes to **87** when state bit 2 is set, otherwise **129**.
- [IMPLEMENTED] Rows 680–685 are wired/tested in the viewer; helper-position rows 650/651 remain unimplemented because the selector-resolved dispatch target is unresolved. No clip, timing, or helper semantics are established. This mixed finding is [PARTIAL]. Detailed predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 46; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.52; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 46.

## Sweep 47 evaluator cross-reference [PARTIAL]
- Rows **686/687** share `FUN_00ab3030` at slots `0x0176a870/0x0176a874`. L0/coll0 event 31 request priority routes to **429**, **431/432**, or **461/464/465** according to request bytes and state bit 5. On bit-28 completion, state bit 5 routes to **456**; otherwise the clear-`+0x4a6`/`FUN_00a4a9e0(1)==0` gate selects **587**, with **427** as fallback.
- [IMPLEMENTED] The viewer `damage_reaction_transition` is wired/tested from explicit event/request/state snapshots, including action 429 priority independent of bit 5 and all event/completion destinations. Live request/event production, underlying state-field meanings, and animation identity remain unknown; the exact mode-1 `FUN_00a4a9e0` AL predicate is documented in Sweep26 but is not modeled by the viewer, so the complete runtime path remains [PARTIAL]. Full callback branch evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 47; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.53; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 47.

## Sweep 48 evaluator cross-reference [PARTIAL]
- Rows **666/672** use `FUN_00ab1110` at callback slots `0x0176a820/0x0176a838`; bit-28 completion dispatches fixed action **8**. Row **667** (`pl_act_dmg_contact_weapon_ready`) uses `FUN_00ab4850` at `0x0176a824`, shared with row **697**; completion routes stage `0x226`→**495**, stage `0x227` with signed `player+0x4e84 >= 0`→**503**, otherwise **34**.
- [IMPLEMENTED] Rows 666/672 are wired/tested as completion-to-Sprint release. Stage-aware row 667 remains unimplemented/excluded; action-8, stage, and field semantics, clips, and timing are unknown. This mixed finding is [PARTIAL]. Predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 48; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.54; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 48.

## Sweep 49 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **526/527** (`pl_act_water_action`, tflags `0x8/0x9`) point to `FUN_00ab4e70` at callback slots `0x0176a5f0/0x0176a5f4`; bit-28 completion dispatches fixed action **0** (`pl_act_wait`) through the sanitized selector recipient.
- Rows **488/489/490** (`pl_act_gunemp_reaction`, tflags `0/1/2`) and **492** (`pl_act_gunemp_cover`, tflag `1`) share `FUN_00ab49d0` at slots `0x0176a558/0x0176a55c/0x0176a560/0x0176a568`; bit-28 completion sends fixed action **486** (`pl_act_gunemp_ready_loop`) to the selector-resolved recipient. Both callbacks have no earlier request/state branch in the decompilation. These are static action routes only, without clip/timing claims or viewer binding. Evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 49; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.55; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 49.

## Sweep 50 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **320/322/324/326/328/330** (`pl_act_cvr_jake_hand_ready_loop`) share `FUN_00ab1d10` at slots `0x0176a2b8/0x0176a2c0/0x0176a2c8/0x0176a2d0/0x0176a2d8/0x0176a2e0`; rows **321/323/325/327/329/331** (`pl_act_cvr_jake_hand_ready_dash`) share `FUN_00ab1f00` at `0x0176a2bc/0x0176a2c4/0x0176a2cc/0x0176a2d4/0x0176a2dc/0x0176a2e4`. The loop evaluator prioritizes req[34]/req[36], contextual req pairs, and req[130]; the dash evaluator's bit-28 path selects **332** or **337** according to `player+0x4e8c`.
- Rows **337/338** (`pl_act_jake_hand_ready_attack`) share `FUN_00ab1f40` at `0x0176a2fc/0x0176a300`; rows **339–346** (`pl_act_jake_hand_quick_attack`) share `FUN_00ab2090` at `0x0176a304`–`0x0176a320`. Event17 plus req[51] calls `FUN_00a6de60`; gated request branches route to **413** or **353/354/355**, with bit-28 fallback to **1**. These evaluator routes are [STATIC ANALYSIS ONLY], without clip/hand-placement claims or viewer binding. Full predicates/xrefs: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 50; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.56; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 50.

## Sweep 51 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **546** (`pl_act_water_action`, tflags `0x1a`) points to `FUN_00ab54b0` at callback slot `0x0176a640`; motion-finished bit 28 dispatches action **519** (`0x207`) through `FUN_00a45d60`/`FUN_00a47700`. Its immediate successor row 519 is `pl_act_water_action` with callback address `0x00ee2a50`; no further evaluator behavior is inferred.
- Rows **332–336** (`pl_act_jake_hand_ready_dash`, tflags `0–4`) share `FUN_00ab8860` at slots `0x0176a2e8`–`0x0176a2f8`. Bit-28 completion—and an earlier query-result/tolerance path—uses `FUN_00a5a270`, which resolves to action **338** when linked-object/class/state or vertical-delta tests pass, otherwise **337**. Before that fallback, Aim release routes to **7**, req[411] uses flag `0x80`, req[420/421/422] use `0x10/0x20/0x40`, and bit 29 plus req[335]/req[336] routes to **335/336**. Exact gates and unresolved meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 51; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.57; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 51. Both findings are [STATIC ANALYSIS ONLY].

## Sweep 52 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **486** (`pl_act_gunemp_ready_loop`) points to `FUN_00ab99f0` at callback slot `0x0176a550`. Its DTI-parent/+0x32a4 gate can bypass an early player-state branch; otherwise `player+0x4e74 bit 2 && !(player+0x4e78 bit 8)` routes to **485**. Later object-field checks gate request index 487 (`uPlIntel+0x66b`)→**487**, a matched-object/request route→**491**, and an opaque virtual call; exact predicates are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 52.
- Row **487** (`pl_act_gunemp_fire`) points to `FUN_00ab9b40` at `0x0176a554`. The same early gate can route to **485**; if request index 487 is set and the object predicate fails it only maintains pose, otherwise it dispatches **486**. It does not test completion bit 28. Helpers resolve the selector recipient and dispatch actions 485/487/491/486 via vtable `+0xb8`; callback xrefs were verified. These are [STATIC ANALYSIS ONLY] action routes: request/object-field semantics, clips, timing, and viewer binding remain unestablished. Summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.58; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) Sweep 52; pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 52.

## Sweep 53 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **628/629** (`pl_act_buttobi_damage_spin`) share `FUN_00ab3c20` at callback slots `0x0176a788/0x0176a78c`; completion bit 28 dispatches fixed action **588** (`pl_act_damage_lying_loop`, tflags `0x40`) to the selector-resolved recipient.
- Row **600** (`pl_act_damage_common`, tflags `0x12`) uses `FUN_00ab3250` at slot `0x0176a718`; on completion bit 28, `FUN_00a493a0` checks the resolved recipient's `+0x4e68` bit 5 and dispatches **597** (`pl_act_bound_damage_common`, tflags `0x90`) if set, otherwise **596** (tflags `0x50`). These are static action routes only; state meaning, clip identity/timing, and viewer behavior are unknown. Callback xrefs and rows were checked. Full predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 53; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.59; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 53.

## Sweep 54 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **556/557** (`pl_act_climb_action`, tflags `0x22c/0x22d`) share callback target `0x00abffe0` at slots `0x0176a668/0x0176a66c`. The call xref at `0x00abfff5` reaches `FUN_00ab57f0`, whose `player+0xf58 == 0x22c` and `uPlIntel+0x6b2` gate requests action **558** (`0x22e`); for another current action, `uPlIntel+0x6b3` requests **559** (`0x22f`). This callback also sets/clears `player+0x4e74` bit12 from whether `player+0x4f4c` is positive. Byte/field semantics and the unrecognized caller body's remaining behavior are unknown. Full predicates and limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 54; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.60; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md).

## Sweep 55 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **90/91, 132/133, 187/188, and 225/226** (`pl_act_cover_wall_hand_type_change`) share `FUN_00abe970` at slots `0x01769f20/0x01769f24`, `0x01769fc8/0x01769fcc`, `0x0176a0a4/0x0176a0a8`, and `0x0176a13c/0x0176a140`. The evaluator gives `FUN_00ab9f00` first opportunity to handle/exit; otherwise it waits for bit-28 completion. Callback byte `+0x4a6` selects the `FUN_00a48790` dispatch family (recipient `+0x3b70/+0x3b74` comparison) or, when set, a `player+0x3b70 == 1`-selected pair of callback byte gates into cover-wall-walk actions **92/93/134/135**; unmatched gates fall back to cover-wall-loop actions **87/129/184/222**. These are [STATIC ANALYSIS ONLY] transitions; field/byte meanings, clip identity, timing, and visible behavior are unknown. Full predicates/helpers: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 55; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.61; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 55.

## Sweep 56 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **102/103, 145/146, 195/196, and 234/235** (`pl_act_cover_wall_weapon_ready_end`) share `FUN_00ab8e10` at slots `0x01769f50/0x01769f54`, `0x01769ffc/0x0176a000`, `0x0176a0c4/0x0176a0c8`, and `0x0176a160/0x0176a164`; rows **173/262** use `FUN_00ab8e60` at `0x0176a06c/0x0176a1d0`. Both first call `FUN_00ab6820`, which only consumes a non-sentinel stack entry on completion bit 28 with depth 1–16; the popped code selects one of four continuation helpers or defaults to action **0**. Without a handled stack entry, `FUN_00ab8e10` routes completion through `FUN_00a48940` with context sample `FUN_00a451b0(3)`, whereas `FUN_00ab8e60` uses `FUN_00a48730` with sample `FUN_00a451b0(1)`. Stack-code and context meanings, clips, and timing remain unknown. Static-only predicates/code groups: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 56; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.62; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 56.

## Sweep 57 stack cross-reference [STATIC ANALYSIS ONLY]
- The continuation callbacks for rows **102/103, 145/146, 173, 195/196, 234/235, and 262** ultimately share `FUN_00ab6820`; `FUN_00a42ee0` is the bounded append helper (old depth 0–15 only). `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350` can push further stack codes during continuation dispatch, while `FUN_00ab6820` reports a recognized pop as handled without inspecting delegate success. No action-table row or clip behavior is inferred for the pushed values. Detailed predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 57; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.63; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 57.

## Sweep 58 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **312/316** (`pl_act_piers_canon_fire`, flags `0x2000000/0x2000010`) share `FUN_00ab1290` at `0x0176a298/0x0176a2a8`; its lookup-sensitive completion split routes to action **427** or **1**, with a zero lookup taking action 1 without waiting for bit 28.
- Row **318** (`pl_act_weapon_ready_loop`, flag `0x2000000`) uses `FUN_00ab1b20` at `0x0176a2b0`: Aim release routes to motion-ex **319**; held Aim with Fire clear gates variant actions **332/333/334** on a typed descriptor and may redirect to **337**; held Fire prioritizes req[411]→**413**, then req[420]/[421]/[422]→**353/354/355**. No viewer binding, clip identity, or field meaning is established. Detailed conditions: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 58; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.64; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 58.

## Sweep 59 cross-sweep evaluator links [STATIC ANALYSIS ONLY]
- `FUN_00a5ae90` xrefs connect row **84** (`FUN_00ab2700`, Sweep 38), Jake ready/quick-attack rows **337–346** (`FUN_00ab1f40`/`FUN_00ab2090`, Sweep 50), Jake dash rows **332–336** (`FUN_00ab8860`, Sweep 51), and row **318** (`FUN_00ab1b20`, Sweep 58). Their req[411] routes use flag `0x80`→**413**; the distinct Sweep20 slide-turn route uses flag `0x20000`→**415**. `FUN_00a48d80` is shared too: flags `0x2/0x4/0x8` route req[420/421/422] to **420/421/422** (context may redirect 420 to **270/268**), while flags `0x10/0x20/0x40` route the same request slots to **353/354/355** in Sweeps 50/51/58. The callsite and flag—not the request index alone—determine the recorded destination.
- Action **427** (`pl_act_lying_down_weapon_ready_loop`) is a shared destination through `FUN_00a49050`: xrefs include callback evaluators for rows **312/316**, **435–438**, **588/590**, and shared damage rows (Sweeps 26, 36, 40, 47, 58). Their gates differ; this is a destination convergence, not a new equivalence claim.
- `FUN_00ab6820` continuation-stack dispatch (rows **102/103, 145/146, 173, 195/196, 234/235, 262**) shares helper endpoints `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350` with existing evaluator families: tablet-ready `FUN_00ab23c0`, cover-peeping `FUN_00abef00`, and cover-ready `FUN_00abf570` (Sweeps 25, 36, 39, 56, 57). This records call-graph reuse only; token and request meanings remain separate/unresolved. Full linkage notes and xref scope: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 59; summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.65; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 59.

## Sweep 60 weapon-tame-loop evaluator cross-reference [STATIC ANALYSIS ONLY]
- Rows **279/285/289/295/301/305** share `FUN_00ab8540` at callback slots `0x0176a214/0x0176a22c/0x0176a23c/0x0176a254/0x0176a26c/0x0176a27c`. Clear Aim req[34] dispatches through `FUN_00a48790`; selected-recipient fields `+0x3b70/+0x3b74` and `player+0x4e68` bits 12/19 select cover-wall-end variants **88/130/138/185/223/227** or walk-to-wait **1**.
- The completion path selects cover-wall weapon-ready-begin actions **277/283/299** or weapon-fire variants **287/288/303/304**, gated by motion-finished bit 28, context bits 12/16/19, and a threshold comparison against `DAT_017d0468+0xd8`. Exact branch order, early gates, and limitations: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 60; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.66; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 60. No clip identity or viewer binding is claimed.

## Sweep 61 action-53 evaluator cross-reference [STATIC ANALYSIS ONLY]
- Row **53** (`pl_act_grenade_remocon_action`, flags `0x200`) uses `FUN_00ab2240` at callback slot `0x01769e8c`. Its early branch order is action-local byte `+0x61f`→`FUN_00a5ae90` selector `0x80`→action **413** (`pl_act_sliding`); otherwise req[38]→`FUN_00a59c10`; only then does clear Aim req[34] select row **54**.
- With Aim held, action-local `+0x4d9` routes to `FUN_00a684e0` with selector 4. If clear, `FUN_00a4b220(0x16)` writes the record marker before `+0x503` can route to the same helper with selector 8. The helper selects cover-wall rows **85/86** or **127/128** from selector bit 4 and a context comparison. Later `+0x4d8` selects row **84**, then Fire req[36] calls `FUN_00a483c0`; its state-bit destinations 474/439, 213/120, 252/163, and 55 are cross-referenced in Sweep 39. Detailed branch order and evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 61; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.67; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); pass record: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 61. No new action semantics, clip identity, or viewer binding is inferred.

## Sweep 62 action callback cross-reference [STATIC ANALYSIS ONLY]
- Rows **347–350** (`pl_act_attack_ex`, flags `0x1e`–`0x21`) share `FUN_00ab21e0` at callback data `0x0176a324`–`0x0176a330`; completion bit28 gates an Aim req[34] dispatch through `FUN_00a47a50` versus action 1 via `FUN_00a47840`.
- Rows **353–355** (`pl_act_go_lying_down`, flags `0x10/0x20/0x40`) share `FUN_00ab2e30` at callback data `0x0176a33c/0x0176a340/0x0176a344`; its gated context route uses `FUN_00a47a50`, completion routes to row **318**, and the incomplete path refreshes linked state. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 62 for exact predicates; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.68; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); evidence: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 62. No clip identity, viewer binding, or gameplay meaning is inferred.

## Sweep 63 gadget callback cross-reference [STATIC ANALYSIS ONLY]
- Rows **27** (`pl_act_look_gadget`, flags `0x0`) and **468** (`pl_act_gadget`, flags `0x20`) share callback `FUN_00ab7780` at `0x01769e24` and `0x0176a508`. With `player+0x4e68` bit 4 clear, the callback first invokes `FUN_00ab5a30` and exits if it reports handled.
- On fallthrough, `player+0x4e78` bit 10 selects the `FUN_00a45da0`/`FUN_00a57ae0` path; otherwise bit 4 set dispatches fixed action **456** (`pl_act_motion_ex`) through `FUN_00a49020`, and bit 4 clear reaches `FUN_00a47700` after selector sanitization. The latter destination and state-field semantics are unresolved. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 63; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.69; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); evidence: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 63. No clip identity or viewer binding is claimed.

## Sweep 64 weapon-change callback cross-reference [STATIC ANALYSIS ONLY]
- Forty rows share `FUN_00ab2850`: 26 weapon-change/mode-change rows (`107,108,113,114,116,117,150,151,156,157,159,160,161,200,201,206,207,209,210,239,240,245,246,248,249,250`) and 14 weapon-fire rows (`274,275,280,281,286,287,288,290,291,296,297,302,303,304`). This callback routes only on player bit 28 completion, then uses the existing `FUN_00a489e0` context resolver.
- Ten additional weapon-change rows (`110,111,153,154,155,203,204,242,243,244`) share `FUN_00ab2b40`. It checks context mask bits 1, 2, and `0x800` against zeroed callback request bytes `+0x4e4/+0x50f`, `+0x4e5/+0x510`, and `+0x530`, in that order; matching gates use `FUN_00a48b60` before the bit-28 fallback through `FUN_00a489e0`. Exact conditions and request indices: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 64; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.70; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); evidence: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 64. No action semantics, clip identity, or viewer coverage is inferred.

## Sweep 65 callback cross-reference [STATIC ANALYSIS ONLY]
- Rows 100/101, 143/144, 193/194, and 232/233 (`pl_act_cover_wall_weapon_ready_loop`) share `FUN_00abf370`. Rows 430–432 (`pl_act_lying_down_weapon_ready_turn`) share `FUN_00ab2f70`; its gated `FUN_00a5ae10` route selects the existing get-up rows 446–449, and its completion route reaches row 427 (`pl_act_lying_down_weapon_ready_loop`). Callback logic and unresolved predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 65; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.71; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); evidence: [AGENT_HANDOFF.md](AGENT_HANDOFF.md) Sweep 65. These are callback cross-references only, not clip/runtime claims.

## Sweep25-26 focused resweep cross-reference [STATIC ANALYSIS ONLY]
- Sweep25 rows419–422 point at `FUN_00abf710` (user-created Ghidra function boundary; four DATA refs at `0x0176a444/0x0176a448/0x0176a44c/0x0176a450`); its `RET 0x4` at `0x00abf928` precedes `FUN_00abf930`. It shares the event31/clear-req34 recovery route to `FUN_00a5ae10` with rows430–432 (`FUN_00ab2f70`); this is static control flow only. Sweep26 callback `FUN_00ab3030` includes damage_em3300 rows643/644 in addition to its other documented rows. Field-flow search traced the `+0x4f68` updater and `+0x301c` whole-word writer through `FUN_00acb940`/`FUN_00ace590` and `FUN_0129b6b0`/`FUN_0129c340`; the selector is mapped (high-byte bit 25 clear→`+0x2e28`; else bit 26 clear→`+0x2e40`; else `+0x2e48`), while source-word semantics and same-runtime-instance aliasing remain unknown; no `+0x301e` literal hit. Resweep details and the AL-level `FUN_00a4a9e0(1)` predicate: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweeps 25–26; animation notes: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §§7.31–7.32; evidence: [ghidra-scripts.md](ghidra-scripts.md), `/tmp/re6-sweep25-26-recovery-gate-final.log`. The callback cross-reference does not claim clip/runtime semantics. The recovery predicate receives the callback's second state argument (`ESI`), while its `EDI=ECX` context drives a separate `+0x4a6` gate; see the bounded field-flow note in `PLAYER_CONTROLLER.md` Sweep 26.

## Sweep 66 callback cross-reference [STATIC ANALYSIS ONLY]

- Action 654 (`pl_act_damage_sticking_end`) maps to `FUN_00ab3ca0`.
- Action 658 (`pl_act_weapon_fire`) maps to `FUN_00ab9890`.
- Sweep32 rows 652/653/656 contain upstream request evaluators; they do not replace the row-654/658 callback analysis. Full predicates: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 66; concise summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.72. No clip or runtime semantics are inferred.

## Sweep 67 callback cross-reference [STATIC ANALYSIS ONLY]

- Rows 98/99, 141/142, 191/192, and 230/231 map to ready-begin callback `FUN_00ab2a60`; rows 171/260 map to alternate ready-begin callback `FUN_00ab2ac0`.
- Rows 278/284/294/300 map to ready-end callback `FUN_00ab1480`.
- The callbacks route through `FUN_00a489e0`/`FUN_00a47da0`; see [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 67 for gate and flag mappings. No additional row, clip, or runtime semantics are inferred.

## Sweep 68 callback cross-reference [STATIC ANALYSIS ONLY]

- Weapon-fire rows **36, 104, 105, 119, 147, 148, 162, 174, 197, 198, 212, 236, 237, 251, 263, 311** share `FUN_00ab78e0`.
- Rows **580, 581, 582, 584, 591, 592, 596, 597, 637, 642** share `FUN_00ab4250` across `pl_act_buttobi_damage_common`, `pl_act_damage_gets_up`, `pl_act_bound_damage_common`, and `pl_act_damage_ex` entries.
- Detailed ordered predicates, selectors, comparator callbacks, and unresolved field/event meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 68; animation synopsis: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.74; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); provenance: [ghidra-scripts.md](ghidra-scripts.md). Static callback linkage only; no clip/runtime semantics or viewer coverage is inferred.

## Sweep 69 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- Water-action rows **520/521** map to callback address `0x00ab4da0`; rows **523/524** map to `0x00ab4e10`. These pointer-group assertions are live-verified against callback table `0x01769db8`.
- Row 520/521 callback priority: req[523] can route to action 523; otherwise a non-positive `player+0x4f4c` plus clear req[520] routes to action 522. Row 523/524 callback clears `player+0xf90` while req[523] is set; otherwise a `0.5` threshold can route to action 525.
- Actions 522/525 are handled by the already documented Sweep31 callback `FUN_00ab4eb0`; rows 526/527 (`FUN_00ab4e70`, Sweep49) remain comparison only. Detailed raw branches and caveats: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 69; summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.75; no clip/runtime semantics or viewer coverage is inferred.

## Sweep 70 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- Water-action rows **540/541** map to callback `0x00ab5250` (DATA slots `0x0176a628/0x0176a62c`); rows **542/543** map to `0x00ab5350` (slots `0x0176a630/0x0176a634`). The callbacks use the current-action-specific request byte and req[535] to route to actions 533/535 after prioritizing the opposite sibling requests.
- Full ordered branches, raw body limits, and comparator boundaries: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 70; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.76; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); script provenance: [ghidra-scripts.md](ghidra-scripts.md). No clip/runtime semantics or viewer coverage is inferred.

## Sweep 71 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- Rows **25/28/467/469** map to `FUN_00ab7710` at callback slots `0x01769e1c/0x01769e28/0x0176a504/0x0176a50c`; rows **106/149/199/238** (`pl_act_weapon_reload`) map to `0x00ab8eb0` at slots `0x01769f60/0x0176a00c/0x0176a0d4/0x0176a170`.
- `FUN_00ab7710` gives shared request helper `FUN_00ab5a30` priority; on helper fallthrough, completion bit28 with `+0x4e68` bit4 routes to action456 or action1. The formerly unbounded callback is now `FUN_00ab8eb0`, decompiled as `void __thiscall FUN_00ab8eb0(int param_1,int param_2);`; it checks req[34], req[40], `FUN_00ab6360(...,1)`, then bit28 completion via `FUN_00a48730`. Exact branches and unresolved state semantics: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 71; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.77; gameplay limits: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); audit/boundary scripts: [ghidra-scripts.md](ghidra-scripts.md). These remain native callback-routing findings, not clip/runtime claims.

## Sweep 72 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- `pl_act_dash_wall_stop` rows **12/15/18** map to callback `0x00ab0ff0` (DATA slots `0x01769de8/0x01769df4/0x01769e00`); `pl_act_climb_action` rows **560/563/564** map to `0x00ab5610` (slots `0x0176a678/0x0176a684/0x0176a688`).
- `0x00ab0ff0` prioritizes local req[16]/req[17] under the `+0x4f4c` sign gate, then req[85]/req[127] through shared spatial helper `FUN_00a684e0`, and finally completion action1. `0x00ab5610` uses table value `0x2be` to select an action557 completion route; otherwise a non-positive `+0x4f4c` gates action561. Full branch order, xrefs, and unresolved meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep72; animation summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.78; gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); audit and boundary scripts: [ghidra-scripts.md](ghidra-scripts.md). After the user ran the boundary script, direct decompilation succeeded for both callbacks (`void __thiscall FUN_00ab0ff0(int param_1,int param_2);`, `void FUN_00ab5610(int param_1);`); the combined full audit passed (705 slots, 13 groups, 54 signatures, no errors).

## Sweep 75 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- Water rows **518/532/550** map to raw `0x00ab4d00` (slots `0x0176a5d0/0x0176a608/0x0176a650`): req[520]→520, req[526]→526, req[527]→527, else stay; no event/completion gate. 526/527 preset target yaw ±3.1241395 via `FUN_00a47660`.
- `cover_wall_walk` rows **92/93/134/135** map to raw `0x00abeaa0` (slots `0x01769f28/0x01769f2c/0x01769fd0/0x01769fd4`): exit/action/dive helpers first, then own-direction request holds, opposite → 91/133, none → 87/129; ready requests via `FUN_00a5a8b0` (120° gate → 170/171/33). Full order: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep75.

## Sweep 76 callback cross-reference [C] [STATIC ANALYSIS ONLY]

- `pl_act_gadget` rows **24/466** map to raw `0x00ab1150` (slots `0x01769e18/0x0176a500`): hold while req[24] (`+0x49c`); on clear, `+0x4e68` bit4 → 456 (`FUN_00a49020`), else → 25 (`FUN_00a47700`); no bit28 gate.
- `pl_act_weapon_tame_loop` rows **273/308** map to raw `0x00ab15b0` (slots `0x0176a1fc/0x0176a288`): `+0x4a6`/flag-bit routing and req[85]/[127]/[411]/[421]/[422] chain first, then (frame `+0x67c >= 21.0`, not `+0x4e78`b11&`+0x4e74`b5) 273 → 271/272, 308 → 306/307 by `DAT_017d0468+0xd8 <= +0x4f8c`; always pose maintenance after. See [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 76.

## Sweep 73 callback cross-reference [C] [PARTIAL]

- Dash-turn rows **9/10** (`pl_act_dash_turn`, tflags `1/2`) share evaluator `0x00ab0fb0` (slots `0x01769ddc/0x01769de0`); back-step rows **21/22/23** (`pl_act_back`) share evaluator `0x00ab76d0` (slots `0x01769e0c/0x01769e10/0x01769e14`).
- The player arbiter's req[9]/req[10] branches call `FUN_00a45d60(player)` → `FUN_00a479b0`; raw stack args show constants 1/2 in the dispatcher's tested third-argument slot, which would select action10 for both under its decompiled prototype. This conflicts with the action-specific guards; native 9/10 mapping remains unresolved. The req[21] branch reaches action21 only; no player-arbiter path to 22/23 was found. Callback exit order and call-frame limitation: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep73; animation/viewer status: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.79; Ghidra evidence: [ghidra-scripts.md](ghidra-scripts.md). Viewer binding is partial; row-table membership alone does not imply viewer reachability.
- **ABI resolved (2026-10-16 follow-up) [STATIC ANALYSIS ONLY]:** `FUN_00590b00` is callee-cleanup (`ret 0x4` at `0x00590b0b`), so `FUN_00a479b0`'s `cmp dword ptr [esp+0xc],0` at `0x00a479c6` reads the caller's third argument, the pushed constant 1 (req[9], `0x00ab5e58`) or 2 (req[10], `0x00ab5e8f`); both are nonzero, so **both arbiter paths request action 10**. There is no ABI mismatch: the decompiled prototype was right. The player arbiter never requests action 9 (its only two direct callers are those sites; other `vt+0xb8(9,…)` literals are in non-player FSMs `FUN_00c56xxx`/`FUN_00be0dc0`/`FUN_00b7e7d0`/`FUN_0092c670`). The constants 1/2 equal action rows 9/10's param column (`0x1`/`0x2`) but `FUN_00a479b0` does not forward them. Pinned: `re6_sweep.py 73` bytes steps. Still unknown: whether anything else enters action 9 for the player, and which side/clip action 10 plays.
## Sweep 77 ready/change evaluator cross-reference [C] [STATIC ANALYSIS ONLY]

- Rows **309/313** (`pl_act_weapon_ready_loop`, tflags `0x2000000`/`0x2000010`) share evaluator `0x00ab18f0`. It never tests completion bit 28: a ready loop only leaves on Aim release req[34] (`+0x4a6`), which dispatches `pl_act_motion_ex` **310** (or **314** when `player+0x4e68` bit 4 is set) via `FUN_00a47700`. With Aim held and Fire req[36] (`+0x4a8`) set it only runs pose maintenance (`FUN_00a45da0` + `FUN_00a57ae0`); otherwise the float at `player+0x4f8c` is compared against `[0x017d0468]+0xdc` and `FUN_00a47f80` sends **311/315** `pl_act_weapon_fire` (below the constant) or **312/316** `pl_act_piers_canon_fire` (at/above it), with bit 4 selecting the `0x0` or `0x10` tflags twin.
- Rows **39/41** (`pl_act_weapon_change` / `pl_act_wepmode_change`, tflags `0x1000`) share evaluator `0x00abdbd0`. Prologue: when `FUN_00a44340(player)` is `0x112`/`0x117` while `player+0xf58 == 0x29`, or the fire timer `player+0x4f4c > 0`, it skips arbitration and goes straight to the bit-28 tail. Otherwise requests are arbitrated in strict order weapon_change req[38] (`+0x4aa`) → wepmode_change req[41] (`+0x4ad`) → reload req[37] (`+0x4a9`) → fire req[36] (`+0x4a8`) through `FUN_00a59c10`, `FUN_00a74270`, `FUN_00a59870`, `FUN_00a5a350`. Each is passed `FUN_00a451b0(3)` when `player+0x4e68` bit 12/13 is set and otherwise the literal `0x1000` (or `0x10` when bit 4 is set), which is what separates the tflags-`0x1000` endpoints **39/41** from the plain **38/40** pair: `FUN_00a59c10` default-clears to **38** and `FUN_00a74270` to **40**, but the `0x1000` arm of both requests **27**/**29** (rows 39/41 only take **38**/**40** when `FUN_00cc7360()==0` fails or the stance branches fire). The fire request falls through to `FUN_00ab9fd0` gating when `FUN_00a443a0(player,0x4000)` does not match. Bit-28 tail: bit 2 → `FUN_00a47a50` (stage-selected **495/503/34**), else req[0] (`+0x484`) → `FUN_00a47840` (**1**) or `FUN_00a478f0` (**4**); no completion → pose maintenance only.
- Row **317** (`pl_act_weapon_ready_begin`, tflags `0x2000000`) uses evaluator `0x00ab19c0`. With the fire timer `player+0x4f4c` clear: Aim already released (req[34] `== 0`) dispatches ready-loop **319** immediately; Aim held with Fire clear calls `FUN_00a5b880`, which snapshots the pose into `player+0x13ac..0x13b0` and requests `pl_act_motion_ex` **0x15b (347)** — or **0x188** when the pushed context has `0x4000000`. The slide/gadget request block always runs afterwards: req[411] (`+0x61f`) via `FUN_00a5ae90` flag `0x80` → **411/412/413/415**, req[420]/[421]/[422] (`+0x628/+0x629/+0x62a`) via `FUN_00a48d80` flags `0x10/0x20/0x40` → **353/354/355**. Completion bit 28 then always enters `FUN_00a480b0` → ready-loop **318**, so 317 is the only ready-begin that hard-codes its loop successor; otherwise pose maintenance.
- Row **481** (`pl_act_motion_ex`, tflags `0xb`) uses evaluator `0x00ab3bb0`. Aim release req[34] → `FUN_00a49050` → fixed **427** (`pl_act_lying_down_weapon_ready_loop`). Else, only when `FUN_00a4a9e0(1)==1`, `FUN_00a5ae10` reads the zero-extended word `player+0xf10`: `<2` selects **448**/**449**, `>=2` selects **446**/**447**, with `player+0x4e68` bit 2 choosing within each pair. With neither branch the evaluator is a bare `POP ESI; RET 4` — no pose maintenance and no transition, so it can stall the action indefinitely.
- Row **493** (`pl_act_motion_ex`, tflags `0x7`) uses evaluator `0x00ab4a10`. Req[33] (`+0x4a5`) → `FUN_00a59740`, which switches on the stage id: `0x226` → gunemp-cover ready-begin **494**, `0x227` with `player+0x13a1 >= 0` → bike ready-begin **502**, anything else → **33**. Else reload req[37] → `FUN_00a59870`, giving stage-`0x226` reload **498** or, on the state mask, **0x1b2/0x1c9**, **106**, **149**, **0x1a1**, **37**. With no handled request it returns immediately (no pose maintenance), matching row 481.
- Callback base remains `0x01769db8`; all five boundaries are still unlabelled in the Ghidra project, so the decoding is from `re6_sweep.py --disasm` listings and every destination is [STATIC ANALYSIS ONLY] — no clip identity, viewer binding, or gameplay meaning of `player+0x4f8c`, `player+0x4f4c`, `player+0x13a1`, or the `0x017d0468` float is asserted (the float's *value* is known since 2026-11-04: 1.0f, `cPlParam[0x24]`). Reproduce: `python3 scripts/re6_sweep.py 77 --groups-only` plus the `disasm` evidence steps; boundaries: `scripts/ghidra/create_callback_functions.py` Sweep77 rows.
- **In-game probes are wired** (`scripts/run_trace.sh 77`, 9 probes, validated by `re6_sweep.py 77 --groups-only`): the post-gate PCs `0x00ab18fe`/`0x00ab194e`/`0x00ab1964` (309/313), `0x00abdbdf` (39/41, ESI=player + EDI=intel), `0x00ab19c8` (317), `0x00ab3bbc` (481), `0x00ab4a21`/`0x00ab4a53` (493) log the request bytes, `player+0x4f8c`/`0x4f4c`/`0x13a1` and the live `*(0x017d0468)+0xdc` constant, plus a `playMotion`-entry probe (`0x00a57490`, ECX=player) filtered to these actions for clip identity. Still open after the trace: three field meanings (`player+0x4f8c`, `+0x4f4c`, `+0x13a1`) and the video-side clip mapping. The fourth is closed: `*(0x017d0468+0xdc)` = `cPlParam[0x24]` = **1.0f**, a compiled default (see `AGENT_HANDOFF.md`, ▶ 2026-11-04).
