# Resident Evil 6 — Ghidra resweep log

This is the concise chronological log of completed resweeps and their original sweep scopes. Detailed native evidence remains in the linked technical specs; these entries distinguish static analysis from viewer implementation and runtime parity.

## Standing procedure

For every resweep, compare against prior specs, record novel findings and corrections, inspect the existing Ghidra scripts, and attempt a suitable extension/merge. If no existing script is an appropriate fit, add a focused module and record why a merge was avoided. Index the script and log **every invocation** (date, command, input, result/output, errors, limitations) in [`ghidra-scripts.md`](ghidra-scripts.md). Keep Ghidra/MCP evidence distinct from offline asset parsing and viewer tests. See [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md). Count one completed review session as one resweep campaign; exclude the initial sweep and do not increment counts for extra test invocations.

Callbacks with no Ghidra function boundary are read by the agent, not the developer: `re6_sweep.py --disasm ADDR:N` (auto objdump fallback on raw bytes) and `--hex ADDR:SIZE` (pinnable bytes); see [AGENT_HANDOFF.md](AGENT_HANDOFF.md) “Disassembling callbacks without a Ghidra function”.

For Sweeps 3/4, the existing callback inventory is a Ghidra Script Manager tool, while the active MCP endpoint offers analysis calls but no arbitrary custom-script execution. To keep those paths distinct, shared standard-library MCP transport was extracted into [`scripts/re6_sweep.py`](../scripts/re6_sweep.py), `re6_sweep.py 1-2` was refactored to use it, and the focused [`re6_sweep.py 3-4`](../scripts/re6_sweep.py 3-4) was added. This is the documented merge/extension attempt; the Ghidra-hosted callback sweep remains unchanged.

## Sweep 1 — action/evaluator baseline (**2 resweeps**)

- Baseline: 717 action rows; metadata at `0x0176ab90`, evaluator pointers at `0x01769db8`; key weapon rows 33/34/36/50/51. **[STATIC ANALYSIS ONLY]**
- **Resweep 1 (2026-10-14):** MCP audit checked rows 33/34/36/50/51/381 and known callback anchors; row 381 points to code at `0x00abdec0` without a Ghidra function boundary. Log: [`ghidra-scripts.md`](ghidra-scripts.md).
- **Resweep 2 (2026-10-14):** reran the selected-row audit; anchors 33/36/50/51 passed and row 381 still resolves to raw code without a function symbol. Added the requestAction/setAction xref audit recorded under Sweep 2. **[STATIC ANALYSIS ONLY]**

## Sweep 2 — pad request to action-manager bridge (**2 resweeps**)

- Baseline: `uPlIntel` request bytes at `+0x484`, per-current-action evaluator dispatch, `uPlayer::requestAction` (`FUN_00a45ef0`), and `cActionManager::setAction` (`FUN_00d02c80`). Full predicates/limits: [`PLAYER_CONTROLLER.md`](PLAYER_CONTROLLER.md), [`ANIMATION_FORMAT.md` §7.5](ANIMATION_FORMAT.md), and [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md).
- **Resweep 1 (2026-10-14):** live Ghidra confirmed `FUN_00d02c80` rejects `0x80000000` and `0xffffffff` before count/priority checks; the second sentinel rejection was newly recorded. **[STATIC ANALYSIS ONLY]**
- **Resweep 2 (2026-10-14):** re-confirmed the guards. `list_xrefs` returned 54 DATA references to `FUN_00a45ef0` and one DATA reference to `FUN_00d02c80`, with no CODE references for either. These are data/vtable-reference counts, not caller counts; direct xrefs do not enumerate indirect virtual call sites. Log: [`ghidra-scripts.md`](ghidra-scripts.md). **[STATIC ANALYSIS ONLY]**

## Sweep 3 — posture, melee 381, quick shot, and limb IK (**1 resweep**)

- Existing baseline: `player+0x4e68` is rebuilt per action; melee 381 resolves through the 58-entry EX_ATTACK table at `0x0178e740`; quick-shot selection uses `FUN_00ac0340`; arm/hand constraints sample tracks 252/253, with usage-2 x as blend weight. **[STATIC ANALYSIS ONLY]** Detailed evidence: [`PLAYER_CONTROLLER.md` Sweep 3](PLAYER_CONTROLLER.md), [`WEAPONS.md` Sweep 3](WEAPONS.md), and [`ANIMATION_FORMAT.md` §7.6](ANIMATION_FORMAT.md).
- Resweep Ghidra check of `FUN_0063c870` confirmed the documented `+0xf8` enable gate, 252/253 source-track selection by end-joint/mirror state, and the layer-2 usage-2 x/y threshold. No new IK semantics beyond the existing Sweep 3 record; see the indexed run in [`ghidra-scripts.md`](ghidra-scripts.md). **[STATIC ANALYSIS ONLY]**

## Sweep 4 — melee events/hitboxes, stamina, and limb-IK variant (**1 resweep**)

- Existing baseline: motion event collection 0 drives hitbox setinfos; cPlParam stamina flags are compiled into BH6.exe (not shipped as `rPlParam`); flag `0x20` defers charge through `FUN_00a500a0`; `FUN_0063c870` uses usage-2 x for blend, y as enable, and does not read z. **[STATIC ANALYSIS ONLY]** Detailed evidence: [`WEAPONS.md` Sweep 4](WEAPONS.md), [`PLAYER_CONTROLLER.md` Sweep 4](PLAYER_CONTROLLER.md), and [`ANIMATION_FORMAT.md` §§7.6–7.7](ANIMATION_FORMAT.md).
- New Ghidra discovery: `FUN_00a500a0` uses `player+0x4e68` bit21 as a cost-processing completion latch. For current actions with no `0x20` deferred flag, it sets the bit immediately; with `0x20`, it waits for `player+0x4f48 >= 0.30 s`, consumes `FUN_00a44780(idx)`, then sets it. Metadata is read only for indices `<0x2c1` (705 entries); the helper also clears `player+0x2a08` bits 0/17 on entry (meaning/cadence unknown). Details: [`PLAYER_CONTROLLER.md` Sweep 4](PLAYER_CONTROLLER.md); evidence/run logs: [`ghidra-scripts.md`](ghidra-scripts.md). **[STATIC ANALYSIS ONLY]**
- The audit rechecked `FUN_0063c870` and found no new limb-IK semantics. `read_bytes` returned zero raw image values for sampled `cPlActParam` entries, but disassembly of startup initializer `0x014beab0` shows writes to those exact source addresses before the constructor copy. Thus raw zeros are pre-initialization bytes, not a runtime-cost contradiction; the register-fed values were not independently resolved, so existing cost claims remain unchanged. **[STATIC ANALYSIS ONLY]**

## Sweep 5 — sprint-start replay / phase-to-clip binding (**1 resweep**)

- Inspected the existing Ghidra callback inventory. It scans action evaluator rows and is not a locomotion-FSM or motion-table analyzer, so no merge was appropriate; added focused `re6_locomotion_start_audit.py` under `re6_archive/scripts/Ghidra Scripts/`. CPython syntax passes; Ghidra Script Manager execution remains pending. Index/limits: [`ghidra-scripts.md`](ghidra-scripts.md).
- MCP static decompilation of `FUN_00a68e30`, `FUN_00a5c6d0`, `FUN_00a5ce50`, `FUN_00a4a420`, `FUN_00facf00`, and related helpers clarified that phase 0xf initially uses selector mode 0x11 / run-start table `0x176c378` (forward row 2 run entries 54/60), then uses mode 0x12 / dash table `0x176c5b8` after the motion-state completion bit. The waiting branch calls `FUN_00a5ce50(0x11)` with each layer's current frame (`+0xff` lower, `+0x19f` upper) as its requested start; it does not statically show repeated frame-0 starts. Releasing during phase 0xf selects stop mode 0x17 / phase 0x11; renewing sprint during that stop requests mode 0x11 again, a concrete input-sensitive re-entry path. Active-bank resolution and user trigger remain unresolved. Full finding in [`ANIMATION_FORMAT.md` §7.12](ANIMATION_FORMAT.md), [`PLAYER_CONTROLLER.md`](PLAYER_CONTROLLER.md), and [`BUG_INVESTIGATIONS.md`](BUG_INVESTIGATIONS.md). **[STATIC ANALYSIS ONLY]**
- Held-sprint viewer capture from 2026-10-14 showed one BhB18 start cursor 0→19 and one handoff to BhA78, with no frame-0 re-entry. Separate startup captures at updates 5/9/13 showed clip18 frames 5/10/16; updates17/20/24 showed clip78 frames 1/5/10 (`/tmp/re6-sprint-start-contact.png`). This confirms one start→loop sequence and visible pose evolution, not a repeat. `probe_layers` found BhB19 wrist-track maxima 105°/146° from frame 0; bank-A BhA55/61 start maxima 60°/119° and 54°/121°, while BhA79 loop reaches 153°/179°. `probe_arms` found broad per-axis FK wrist ranges: BhA54/60 have L `(7,21,49)` / `(9,21,49)` cm and R `(22,31,70)`; BhA78 has L `(53,49,76)` / R `(51,45,69)`. BhB start/loop envelopes vary substantially by clip and bank; sampled hand-IK displacement is only 0.3–0.5 cm mean and ≤1.4 cm max (BhB54), so FK animation dominates the hand swing. These are clip envelopes, not frame sequences; they support authored motion and bank differences, not a restart diagnosis. A 2026-10-15 Xvfb Shift-pulse retry showed one B18 start and one A78 handoff, but never entered stop phase 0x11; it did not exercise stop re-entry. `HAND_TRACE=1` is verified: `/tmp/re6cap.log` recorded 240 post-propagation root-local wrist XYZ samples (16 B18, 224 A78), one B18 frame-0 entry and one handoff, no replay. Screenshot was update180; the viewer exits at update240. The report is not confirmed native or viewer behavior.

## Original player-controller Sweep 5 — stamina and melee homing (**1 resweep**)

- **Resweep 1 (2026-10-14):** rechecked `FUN_00a63c50`, `FUN_00a45ef0`, and `FUN_00dbdba0` against [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 5. Regeneration still uses the per-action `+0x3b10` value with mode multipliers; `requestAction` reads the 12-byte action entries' flag dword/nibble but not the adjacent rate float; homing yaw remains capped by clip-header `+0x24` × frame delta. No correction or new finding; this targeted pass does not repeat the original whole-binary scan for every possible runtime reader. Viewer check: `re6_archive/examples/play.rs` has a simulated stamina path, but not the native `cPlActParam` regen calculation or melee-homing callback. Run details: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep5-6-resweep-final.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 6 — incoming damage and reactions (**1 resweep**)

- **Resweep 1 (2026-10-14):** rechecked the hit dispatcher, `canReceive`, `processHit`, reaction selector, damage quantizer, DoT, and invincibility predicate against [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 6. Existing gates, block-quantized damage, reaction routing, and timer behavior were consistent; no new finding or correction. Address `0x00a63570` has no Ghidra function boundary, so its apply-damage entry region was checked by 80 instructions of raw disassembly. Viewer check: `re6_archive/src/combat.rs::damage_reaction_transition` and its caller in `re6_archive/examples/play.rs` cover a partial action-transition subset; the full native receive/process/apply-damage pipeline is not bound. Detailed run/output and limits: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep5-6-resweep-final.log`. No executable coverage change is claimed. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 7 — enemy reactions and weapon-mode identity (**1 resweep**)

- **Resweep 1 (2026-10-14):** rechecked the generic enemy-hit path, zombie/J'avo/uEm reaction selectors, weapon-mode count/dispatch/set/cycle functions, and raw lookup data. Dispatcher, documented selector branches, and mode behavior matched; no correction to the action-ID record. New raw-image evidence resolves J'avo table `0x0153e644`: row 0 is `[0x12,0x13,0x1d,0x1e,0x4f,0x50]`, row 1 `[0x3d,0x3e,0x1f,0x20,0x1f,0x20]`. uEm3100's class-specific selector and complete action-to-motion mapping remain unresolved. Viewer check found no enemy-reaction or weapon-mode path covering these native semantics; no coverage change. Run record/output: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep7-8-resweep.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 8 — master locomotion FSM (**1 resweep**)

- **Resweep 1 (2026-10-14):** rechecked `FUN_00a68e30`, intent/motion selectors, motion loader, reset/completion/yaw helpers, and all seven 12×4 clip tables. The phase, intent, paired-motion, yaw logic, and table values matched the existing record; no correction/new finding. Viewer `LocomotionPhase` and yaw-steering code provide only the existing partial approximation, not native trigger/event parity. No executable coverage change is claimed. Run record/output: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep7-8-resweep.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 9 — intent byte and right-stick look-bias (**1 resweep**)

- **Resweep 1 (2026-10-15):** rechecked `FUN_00ac1c00`, `FUN_00a57580`, option getters `FUN_00554250`–`FUN_005543d0`, and `FUN_00d99690`. Native input snapshot, 30°–150° dash look gate, ±179° move-angle clamp, intent predicates, and change-only co-op replication matched the existing record; no new native finding or correction. Getter-to-option property labels remain inferred. Viewer binding check corrected a stale note: `re6_archive/examples/play.rs::player_move` calls `locomotion_intent(0, stick, action, false)` and uses `locomotion_move_angle`/`dash_move_angle` while sprinting. This is a simplified movement path, not the native pad snapshot, option getters, pad latch, or co-op path. No executable coverage change is claimed. Run record/output: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep9-10-resweep.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 10 — scripted pad macros and post-event hand-off (**1 resweep**)

- **Resweep 1 (2026-10-15):** rechecked macro start/tick/release, `FUN_00a44970`, event restore/dispatch, recovery, scene macro caller, and side-effect helpers. All 13 pointers and 0x24-byte macro step rows at `0x017699ac` matched the documented values; function behavior and event-code routes showed no native correction. `FUN_00dac880` sets player phase `+0x5048 = 0x10` and calls `FUN_00a45ec0(8,0)` after the stop-selector helper, matching the later Sweep 11 record; cover-side and scene-caller details are cross-referenced to Sweeps 11/14. The `(intel+0x38, intel+0x39) == (1,2)` local-pad gate is confirmed as a predicate, but its underlying type remains inferred. Viewer macro playback helpers are present, while native cutscene-dispatch integration remains absent; no coverage change is claimed. Run record/output: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep9-10-resweep.log`. **[STATIC ANALYSIS ONLY]**

## New original player-controller Sweep 64 — weapon-change callback arbitration (initial pass; not a resweep)

- **Discovery 1:** `FUN_00ab2850` serves 40 weapon-change/mode-change/fire rows and routes only after completion bit28 through the existing `FUN_00a489e0` context resolver.
- **Discovery 2:** `FUN_00ab2b40` serves ten weapon-change rows and gives three context-mask/request-byte gates (`+0x4e4/+0x50f`, `+0x4e5/+0x510`, `+0x530`) priority through `FUN_00a48b60` before its completion fallback. Their meanings remain unresolved; full conditions and row IDs are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 64.
- Viewer code contains generic weapon-change/mode-change decisions and fire playback, not these native callback predicates; no coverage change. Script, run record, and log: [ghidra-scripts.md](ghidra-scripts.md), [`scripts/re6_sweep.py 64-65`](../scripts/re6_sweep.py 64-65), `/tmp/re6-sweep-64-weapon-actions.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 11 — aim strafe, bank fallback, cover side, dash exits (**1 resweep**)

- **Resweep 1 (2026-10-15):** rechecked the aim/lie sector selectors, upper-bank fallback, cover-side setter/exit selector, dash-exit caller and selector, and raw aim/lie/lower-partner tables. Control flow and known clip mappings agree with the existing record; the 32-byte lower-partner slice reconfirms the first two `{upper,lower,flags}` rows and the next clip pair already mapped in `ANIMATION_FORMAT.md` §7.15. This adds raw evidence, not a new control-flow finding. The expanded pass also checked 120 instructions at the cover-loop entry, not its full body. Viewer aim/bank and dash paths remain partial; the physical pad/geometry event entering cover-side state `0x10` is unresolved. No viewer coverage change is claimed. Details and both invocation records: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep11-12-resweep.log`, `/tmp/re6-sweep11-12-resweep-final.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 12 — runtime cfg, melee combo tree, upper hit-reaction exits (**1 resweep**)

- **Resweep 1 (2026-10-15):** rechecked the `sPlayer`/`cPlParam` constructors, documented runtime defaults, melee combo resolver/follow-up evaluators, attack-ex start and combo-memory writer, and upper-reaction 680–685 / damage-upper 607 evaluators. The 381 evaluator raw slice reconfirmed the documented 0.1-second quick-shot gate, frame-52 follow-up, cancel/event and motion-end exits; its 120 instructions continue into adjacent code after `0x00abdfd9`, which was excluded. Findings match the existing record; no correction or new native finding. Viewer melee chaining is simplified, upper reactions 680–685 remain unimplemented, and action 607 has only a partial clear-context path; no executable coverage change. Details and run records: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep11-12-resweep-final.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 13 — viewer phase mitigation (**1 resweep**)

- **Resweep 1 (2026-10-15):** Sweep 13 was a viewer-side mitigation, not a separate native Ghidra target. Rechecked its native Sweep 8 parent (`FUN_00a68e30`, one-shot/loop selectors, paired loader, reset, and completion predicate); behavior matched the existing record. No new native finding or coverage change. Viewer’s phase driver now uses raw `+0x5048` states rather than the earlier early-handoff rule; `cargo test --features viewer --example play` passed 47/47 in the debug profile (release not run). See [`AGENT_HANDOFF.md`](AGENT_HANDOFF.md) and the source checks in [`ghidra-scripts.md`](ghidra-scripts.md). **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 14 — cover-side state and scene macro/object lifecycle (**1 resweep**)

- **Resweep 1 (2026-10-15):** rechecked the state selector/dispatcher, scene macro handoff and lifecycle helpers. The 20 records at `0x0173c3a4` have primary type `0x14`, keys listed in [`PLAYER_CONTROLLER.md`](PLAYER_CONTROLLER.md) Sweep 14, and type-`0x01` fallback keys `0x0000`–`0x002f` with `(0xff,0xffff)` sentinels. `FUN_00dad0e0` has 12 direct call references (seven named caller functions, five callsites without function boundaries); the physical pad/geometry entry and object-type/name semantics remain unresolved. No existing behavior contradicted; no executable coverage change. Full caller/table limits and run records: [`ghidra-scripts.md`](ghidra-scripts.md), `/tmp/re6-sweep13-14-resweep.log`, `/tmp/re6-sweep14-dispatch-callers.txt`, `/tmp/re6-sweep13-14-resweep-final.log`. **[STATIC ANALYSIS ONLY]**

## Original player-controller Sweep 65 — cover-wall ready-loop and lying-down turn callbacks (initial pass; not a resweep)

- **Discovery 1:** `FUN_00abf370` serves eight cover-wall weapon-ready-loop rows and uses a different context/dive/request order from the related Sweep25 callback `FUN_00abf570`.
- **Discovery 2:** `FUN_00ab2f70` serves lying-down weapon-ready-turn rows 430–432 and can select get-up actions 446–449 under event/state gates; bit-28 completion returns to row 427.
- Scanned the 705-row player callback table, verified all four Sweep64/65 groups, and decompiled 14 callback/helper functions. Sweep64 and Sweep65 share the combined MCP audit; no resweep count changes. Static evidence only; no viewer coverage change. Details/log: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 65, [ghidra-scripts.md](ghidra-scripts.md), `/tmp/re6-sweep64-65-action-audit.log`.

## Original player-controller Sweeps 25–26 — focused residual resweep

- **Command (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 25-26 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep25-26-resweep.log 2>&1`; final run PASS. One failed strict pass exposed omitted callback rows643/644 in the expected `FUN_00ab3030` group; the checker was corrected and the full run repeated. Count one resweep campaign per original sweep.
- **Sweep25 (initial pass, before boundary creation):** verified groups `FUN_00abf570` rows172/261 and pointer `0x00abf710` rows419–422. At that run, Ghidra had no function boundary for `0x00abf710`; the 200-instruction raw slice showed a callback body returning at `0x00abf928`. This historical raw-only observation is superseded by the post-boundary follow-up below.
- **Sweep26:** verified `FUN_00ab45e0` rows588/590 and `FUN_00ab3030` rows585/586,593–595,602–604,614–627,643/644,647/648,686/687. Raw instructions confirm `FUN_00a4a9e0(1)` returns in `AL`: 0 for `player+0x4f68 > 5.0`, else 1 iff `player+0x301c` bit18 is clear. The names/producer semantics of these fields and event/request timing remain unknown.
- The audit uses shared [`re6_sweep.py`](../scripts/re6_sweep.py); script, limits, and live evidence: [`ghidra-scripts.md`](ghidra-scripts.md), [`PLAYER_CONTROLLER.md`](PLAYER_CONTROLLER.md) Sweeps 25–26, `/tmp/re6-sweep25-26-resweep.log`. Static-only; no viewer or coverage change.
- **Supplementary field-flow and recovery-gate trace (same campaign; no added resweep count):** `FUN_0129b6b0` copies a whole word into `+0x301c`; high-byte bit 25 clear selects nested `+0x2e28`, otherwise bit 26 clear selects `+0x2e40`, else `+0x2e48`. `FUN_00fdadb0`/`FUN_00fdc680` pass their state argument through `FUN_0129c340` to this writer. For recovery rows430–432, `FUN_00ab2f70` passes its second argument (`ESI`) to `FUN_00a4a9e0(1)`; raw `EDI=ECX` is the separate `+0x4a6` gate. These paths use the same state-pointer role/layout, but separate table dispatches do not prove the same runtime instance; source-word meanings remain unknown. `FUN_00530570` is a separate error-event writer with an unowned xref at `0x0053122d`; no `+0x301e` literal hits. Report: `/tmp/re6-sweep25-26-recovery-gate-final.log`. Static-only; viewer remains unwired.
- **Post-boundary follow-up (same campaign; no added resweep count):** after the user created `FUN_00abf710` in Ghidra Script Manager, direct PyGhidra confirms its signature and four DATA refs for rows419–422. It shares the event31/clear-req[34]/mode1 `FUN_00a4a9e0(1)`→`FUN_00a5ae10` path with `FUN_00ab2f70`; additional bit29/Fire and context/completion branches are in `PLAYER_CONTROLLER.md` Sweep25. The revised script decompiles the named function, records xrefs, and checks the `c2 04 00` RET bytes at `0x00abf928`. Final report: `/tmp/re6-sweep25-26-boundary-followup.log`; PASS, exit 0, 3,752 lines/145,393 bytes, no `ERROR:` or traceback.

## Original player-controller Sweep 66 — damage-sticking-end and weapon-fire callbacks

- **Command:** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 66 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep66-player-action-audit-final.log 2>&1`; PASS. The audit scanned 705 callback slots, verified rows 654/658, and decompiled 16 functions without errors.
- Two new callback findings: action654 `FUN_00ab3ca0` and action658 `FUN_00ab9890`. Sweep32 rows652/653/656 were cross-checked as upstream request paths. Full evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 66; script and provenance: [ghidra-scripts.md](ghidra-scripts.md).
- This is an original Sweep66 pass, not an additional resweep count. Static analysis only; no viewer behavior/coverage change. Keep the 21/23 metric scoped to selected viewer clusters.

## Original player-controller Sweep 67 — cover-wall weapon-ready callbacks

- **Command:** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-player-action-audit-final.log 2>&1`; PASS. The audit scanned 705 slots and verified rows 98/99, 141/142, 191/192, 230/231, 171/260, and 278/284/294/300; 11 named decomp targets, no errors.
- Two findings: the ready-begin callback variants route via `FUN_00a489e0`/`FUN_00a47da0`, with `+0x4e74` bit 5 selecting between them; the ready-end callback routes through the flag-sensitive `FUN_00a47da0`. Sweep25/56/65 handlers were checked as related comparators, not re-counted resweeps. Full evidence: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 67; audit index: [ghidra-scripts.md](ghidra-scripts.md).

## Original player-controller Sweep 68 — shared weapon-fire and damage/bound-recovery callbacks

- **Command/result:** user ran `re6_archive/scripts/Ghidra Scripts/create_callback_functions.py` in Ghidra Script Manager to create function boundaries at `0x00ab78e0` and `0x00ab4250`, then confirmed saving the project (m00388). Direct PyGhidra decompilation succeeded. Read-only audit: `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-68-player-action-audit-final.log 2>&1`; PASS, exit 0; 705 slots scanned; all five Sweep67/68 groups matched; 29 selected functions/helpers decompiled without error.
- **Scope:** 705 callback slots; `FUN_00ab78e0` verified for 16 weapon-fire rows (36,104,105,119,147,148,162,174,197,198,212,236,237,251,263,311); `FUN_00ab4250` for ten damage/bound/get-up rows (580,581,582,584,591,592,596,597,637,642). Decompilation distinguishes the shared weapon-fire dispatcher from Sweep43/66/22 handlers, and the damage/bound callback's Sweep26-shared recovery from new 581/582 event-`0x11` and HP-critical branches.
- **Post-save verification:** direct local PyGhidra found 16 DATA refs to `0x00ab78e0` and 10 to `0x00ab4250`, each at callback slot `0x01769db8 + 4*action_id`, and decompiled both expected signatures. The legacy Ghidra MCP bridge still returns generic 404 after restart/reconnect—even name search fails—because it expects REST routes but targets the PyGhidra MCP server root. The direct `/mcp` endpoint is now registered in the project gateway as `local-mcp` (25 tools), and direct decompilation/xrefs pass; no further Ghidra restart is needed.
- **Status:** static analysis only. No binding for either callback in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; viewer coverage remains 21/23. This is an initial Sweep68 pass, not a resweep. Detailed predicates/helpers and limits: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 68; synopsis: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.74; action link: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md); Ghidra/audit provenance and output: [ghidra-scripts.md](ghidra-scripts.md).
- This is an original Sweep68 pass, not a resweep-count increment. Static analysis only; no viewer behavior/coverage change; the 21/23 ratio remains scoped to selected viewer clusters.

## Original player-controller Sweep 69 — water-action continuation callbacks [C] [STATIC ANALYSIS ONLY]

- **Live row audit (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --groups-only --timeout 60 > /tmp/re6-sweep67-69-groups-final.log 2>&1`; PASS; 705 callback slots scanned. New groups: `0x00ab4da0` rows520/521 and `0x00ab4e10` rows523/524. Full callback decompilation was intentionally skipped in that initial row-only run because these entries lacked Ghidra function boundaries; the user has since run/saved the combined boundary script and direct decompilation succeeded.
- **Finding 1:** rows520/521 prioritize req[523]→action523; otherwise `player+0x4f4c<=0` plus clear req[520] routes to action522. **Finding 2:** rows523/524 clear `player+0xf90` when req[523] is set; otherwise the value must reach 0.5 before action525 is requested. Existing Sweep31 row522/525 and Sweep49 row526/527 handlers are comparators/destinations, not new findings. Exact conditions/uncertainties: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 69; synopsis: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.75; row link: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md).
- **Status:** initial Sweep69, not a resweep; both findings [STATIC ANALYSIS ONLY]. No viewer binding or coverage change; scoped ratio remains 21/23. The user has run/saved `re6_archive/scripts/Ghidra Scripts/create_callback_functions.py`, and direct decompilation now succeeds; the combined full audit passed. Reusable audit and exact run details are in [ghidra-scripts.md](ghidra-scripts.md).

## Original player-controller Sweep 70 — water-action request-dispatch callbacks [C] [STATIC ANALYSIS ONLY]

- **Candidate triage (2026-10-15):** inline CPython using `scripts/re6_sweep.py` and the shared PyGhidra MCP client scanned 705 player callback rows and 156 nonzero pointer groups. A first address-text filter mistakenly missed `FUN_`-style citations (118 provisional groups); the corrected filter found 54 callback addresses not cited in the four technical specs. Selected the novel water-action groups `0x00ab5250` rows540/541 and `0x00ab5350` rows542/543. Outputs: `/tmp/re6-sweep70-candidates.txt` (flawed filter; discard) and `/tmp/re6-sweep70-undocumented-groups.txt` (corrected comparison).
- **Live evidence:** `local-mcp_list_xrefs` found DATA refs at callback slots `0x0176a628/0x0176a62c` and `0x0176a630/0x0176a634`. `local-mcp_disassemble` bounded callbacks at RET4 `0x00ab5341` and `0x00ab5441`. Both entries initially lacked Ghidra function boundaries; the user later ran/saved the combined script and direct decompilation succeeded for both.
- **Group-audit run (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --groups-only --timeout 60 > /tmp/re6-sweep67-70-groups-final.log 2>&1`; PASS, 705 slots scanned and all expected Sweep67–70 groups matched. The user subsequently ran/saved the boundary script and direct decompilation succeeded; the combined full audit passed.
- **Findings:** rows540/541 prioritize req[542] then req[543]; otherwise the current-action-matching req[540]/req[541] clear path dispatches action533, and req[535] can dispatch 535. Rows542/543 mirror this, first prioritizing req[540] then req[541], then current-action-matching req[542]/req[543] clear to action533, with req[535] fallback to 535. Exact conditions and helper behavior: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 70; synopsis: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.76; cross-reference: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md).
- **Status:** initial Sweep70, not a resweep. Both findings are static-only; `re6_archive/src/combat.rs` and `re6_archive/examples/play.rs` contain no water-action binding. Scoped viewer coverage remains 21/23. The user has run/saved the metadata-only function-boundary script and direct decompilation succeeded; the combined full audit passed. Exact command and output are recorded in [ghidra-scripts.md](ghidra-scripts.md).

## Original player-controller Sweep 71 — motion-ex/gadget and weapon-reload callbacks [C] [STATIC ANALYSIS ONLY]

- **Candidate triage (2026-10-15):** scanned 705 player callback rows/156 nonzero groups and compared normalized callback citations against the technical specs. New candidates selected: `FUN_00ab7710` rows25/28/467/469 and `0x00ab8eb0` rows106/149/199/238. Rejected candidates with prior coverage are listed in the audit output `/tmp/re6-sweep71-candidates.log`; textual uncited status is not semantic proof.
- **Live row/xref evidence:** DATA slots for `FUN_00ab7710`: `0x01769e1c`, `0x01769e28`, `0x0176a504`, `0x0176a50c`; rows106/149/199/238 point to `0x00ab8eb0` at `0x01769f60`, `0x0176a00c`, `0x0176a0d4`, `0x0176a170`. The former decompiled as `void FUN_00ab7710(int param_1);`; after the boundary script was run/saved, the latter decompiled as `void __thiscall FUN_00ab8eb0(int param_1,int param_2);`, consistent with raw `RET 4` at `0x00ab8f64`.
- **Finding 1 [C] [STATIC ANALYSIS ONLY]:** `FUN_00ab7710` first yields to shared request handler `FUN_00ab5a30`; if it returns zero, bit28 completion and `+0x4e68` bit4 choose action456 or action1. **Finding 2 [C] [STATIC ANALYSIS ONLY]:** `0x00ab8eb0` prioritizes req[34], req[40], req[420–422] via `FUN_00ab6360(...,1)`, then bit28 completion. The helper's third argument 1 sets selector flag `0x20000`; complete branches and unresolved meanings: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 71.
- **Group-audit run (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --groups-only --timeout 60 > /tmp/re6-sweep67-71-groups-final.log 2>&1`; PASS, scanned all 705 player slots and matched all 11 expected Sweep67–71 groups. Log and syntax/link checks: [ghidra-scripts.md](ghidra-scripts.md).
- **Full-audit run (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-71-full-final.log 2>&1`; PASS, exit 0, all selected callbacks/helpers decompiled, 49 `signature:` records, no error/traceback text. This also closes the Sweep69/70 decompilation follow-up; see [ghidra-scripts.md](ghidra-scripts.md).
- **Audit/implementation status:** [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.77; row links: [ACTION_TABLE.md](ACTION_TABLE.md); gameplay caveat: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md). No binding was found; the viewer's reload role `ActionId(37)` and prone-reload path `ActionId(434)` are separate and not linked to these rows. Both findings [STATIC ANALYSIS ONLY], scoped ratio remains 21/23. The shared metadata-only helper `re6_archive/scripts/Ghidra Scripts/create_callback_functions.py` now includes the four Sweep69/70 boundaries and `0x00ab8eb0`; it has been run/saved by the user, and direct decompilation now succeeds for all five targets. The combined full decompilation audit passed, completing the Sweep69–71 decompilation follow-up.

## Original player-controller Sweep 72 — dash-wall-stop and climb callback routing [C] [STATIC ANALYSIS ONLY]

- **Candidate triage (2026-10-15):** scanned 705 player rows/717 total and 156 nonzero callback groups. Corrected normalized-address scan found 1,102 cited addresses and 42 uncited candidate groups; output `/tmp/re6-sweep72-candidates-normalized.log`. The superseded `/tmp/re6-sweep72-candidates.log` falsely ranked `0x00abfc40` because it missed abbreviated citations such as `0xabfc40`; callback citation matching in the reusable Ghidra scanner was fixed and checked against full/short forms.
- **Selected groups and xrefs:** `0x00ab0ff0` rows12/15/18 (`pl_act_dash_wall_stop`), DATA refs `0x01769de8/0x01769df4/0x01769e00`; `0x00ab5610` rows560/563/564 (`pl_act_climb_action`), DATA refs `0x0176a678/0x0176a684/0x0176a688`. Exact ordered branches, helper behavior, and prior-sweep comparisons: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep72.
- **Boundary/decomp follow-up:** initial raw bodies reached `RET 4` at `0x00ab110d` and `0x00ab5693`, while initial MCP probes returned missing-boundary errors. The user then ran `scripts/ghidra/create_callback_functions.py` successfully; direct decompilation now gives `void __thiscall FUN_00ab0ff0(int param_1,int param_2);` and `void FUN_00ab5610(int param_1);`. The Ghidra-hosted `scripts/ghidra/re6_animation_callback_sweep.py` inventory remains to be run manually.
- **Full audit (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-72-full-final.log 2>&1`; PASS, background task `b61eb0425` exited 0. Scanned 705 slots, matched all 13 Sweep67–72 groups, produced 54 `signature:` records, and no error/exception/traceback text. Log: `/tmp/re6-sweep67-72-full-final.log`. See [ghidra-scripts.md](ghidra-scripts.md).
- **Group audit (2026-10-15):** `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --groups-only --timeout 60 > /tmp/re6-sweep67-72-groups-final.log 2>&1`; PASS, scanned all 705 player slots and matched all 13 expected Sweep67–72 groups, including rows12/15/18 and560/563/564. Log: `/tmp/re6-sweep67-72-groups-final.log`; audit details: [ghidra-scripts.md](ghidra-scripts.md). This mode validates callback rows only; it does not decompile unbounded callbacks.
- **Status:** initial Sweep72, not a resweep. Both findings [C] [STATIC ANALYSIS ONLY]; no direct callback/action binding found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; coverage remains 21/23. No Rust change/test. Script-folder policy: Ghidra Script Manager files live only under `scripts/ghidra/`; standalone MCP/CPython scripts live directly under `scripts/`.

## Original player-controller Sweep 74 — weapon-tame-loop and cover-wall ready-begin callbacks [STATIC ANALYSIS ONLY]

- **Selection and xrefs:** picked the next uncovered callback groups from `PLAYER_ANIMATION_COVERAGE.md`: `0x00ab1310` rows276/282/292/298 and `0x00ab14e0` rows277/283/293/299. PyGhidra data xrefs confirmed callback slots `0x0176a208/0x0176a220/0x0176a248/0x0176a260` and `0x0176a20c/0x0176a224/0x0176a24c/0x0176a264`. Both callbacks lacked Ghidra function boundaries.
- **Finding 1:** `0x00ab1310` has a `+0x4a6` context-byte-zero resolver route. Otherwise, both player bits `+0x4e78:11` and `+0x4e74:5` gate the bit-28 completion fan-out; on completion, `+0x4e68:12`→278, else bit19→300, else284. If either pair bit is clear, bit12→274, else bit19→296, else280, without a completion check. Ready-end fan-out copies state through `FUN_00a475f0`; other destinations use `FUN_00a47700`.
- **Finding 2:** `0x00ab14e0` has the same separate `+0x4a6==0` resolver. On its nonzero branch, bit28 clear maintains pose; bit28 set routes by bit12→275, else bit19→297, else281. Unlike the first callback, it does not test the bit11/bit5 eligibility pair.
- **Evidence/limitations:** `python3 scripts/re6_sweep.py --groups-only 74` and `python3 scripts/re6_sweep.py 74` both PASS; full output `/tmp/sweep74-full.txt`, group output `/tmp/sweep74-cheap.txt`. Pinned callback bytes to each `RET 4`, confirmed rows/slots, disassembled both raw callbacks and decompiled shared helpers. Added the two targets to `scripts/ghidra/create_callback_functions.py`; user execution in Ghidra has not been claimed. This is static-only, no runtime trace or viewer binding; bit producers/meanings and clip/timing evidence remain unresolved. Detailed record: [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep74; summary: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.80 and [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) Sweep74.

## Original player-controller Sweep 76 — gadget and weapon-tame-loop 273/308 callbacks [C] [STATIC ANALYSIS ONLY]

- Took the top two coverage-queue groups (no S/D/V): gadget 24/466 (`0x00ab1150`) and weapon_tame_loop 273/308 (`0x00ab15b0`). Both raw; `re6_sweep.py --binary /BH6.exe 76` PASS.
- **Novel vs Sweep 74:** 273/308 use a different callback from 276/282/292/298 (`0x00ab1310`): no bit28 gate, a layer-2 frame ≥21.0 gate, and a current-action switch choosing timed fire pairs (273→271/272, 308→306/307). Gadget 24/466 holds on req[24] and exits immediately to 456/25. No corrections to prior specs.
- Script: extended `scripts/sweeps.py` (key `76`, `S76_GROUPS`/`S76_HELPERS`) and `create_callback_functions.py`; no new module needed.

## Status

All Ghidra findings above are static evidence. They do not change implementation tags or the scoped viewer-coverage ratio. No changes to viewer behavior are implied.

## Sweep 73 follow-up: `21-src` re-scoped for the action 21 spin (2026-10-16)

- Static pass (objdump, then re-checked in Ghidra via local-mcp; `--binary /BH6.exe --groups-only 21-src` PASS) on req[21] inputs, player facing quaternion, camera yaw `+0x4e9c`, and action 21 class `cPlAction_pl_act_back` (start `FUN_00dc0c20`, update `FUN_00db32d0`, motion 82/83). No 180° code turn in action 21. `FUN_00a4a6a0(0)` = camera-mode predicate (uCameraQFPS / uCameraCallback / uCameraAnimation). Details: `PLAYER_CONTROLLER.md` Sweep 73.
- `21-src` trace now logs every req[21] store, every action-21 update frame (`0x00db33bc`), and every requestAction, with quat + cam_yaw. `trace_gdb.py` gained `"log": "every"`. Runtime trial pending.
- Runtime run done: `traces/re6-trace-25-26_73_21-src_20-415-20261016-223732.*`. Spin happens with or without action 21 (walk turn-around + camera swing); action 21 = plain back step. Investigation closed.
- req[9]/[10] producer search (static): only uPlEm*Intel request producers push 9/10 to `FUN_00ab6ee0`; campaign `FUN_00ac1c00` never does. No sweep run.
- **Viewer (2026-10-16):** F7 trainer menu added; native 180° turn-around is a trainer toggle; follow-through 0xb/0xd at 150°/s until crossfade ends. See AGENT_HANDOFF.md "Viewer trainer menu".
- **slide-motion (2026-10-17):** per-frame slide/camera trace staged at 0x00ac28f2 (FUN_00ac1c00), static check PASS; awaiting user run.

## Get-up camera smoother follow-up (2026-10-17; not a resweep)

- Local-MCP decompilation confirms `FUN_00625320` invokes `FUN_0061a430`, which sets QFPS child `+0x140` to 0.8 iff child `+0x31a` is nonzero. In `FUN_0060d380`, the child update runs first, then child `+0x140` is copied to manager `+0x5d0` (= smoother `+0x250`) immediately before the smoother vcall. This rules out an intervening `+0x5d0` writer on this path; the trace fit's remaining cause is the time-argument vs child-timer unit mismatch.
- Extended `getup-camera-smoother` with a `FUN_00600c50` entry probe for actual `ECX+0x250`, `[esp+4]` (`param_2`), and smoother input/output/flags. `python3 -m py_compile scripts/sweeps.py` and `python3 scripts/re6_sweep.py --groups-only getup-camera-smoother` PASS. The game is not running, so the updated trace has not been run; numeric unit comparison remains open. No viewer change or resweep count change.
- **Run 2026-10-17 17:39:57** (`traces/re6-trace-getup-camera-smoother-20261017-173957.jsonl`, 986 smoother-entry + 49 action-446 rows; low fps ≈30, `param_2` ≈2.0–2.5): runtime `+0x250 = 0.8`, `param_2 == Δchild_timer` (median ratio 1.000), so the unit-mismatch hypothesis is **rejected**. Cause found statically: smoother flag `+0x1b3`=1 routes eye/target through the matrix-local branch using rate `+0x240 → 0.7` (`+0x240 = 0.7 + (+0x240 − 0.7)·0.98^dt`, `f = +0x240^dt`); per-call fit median 0.700001 (169/209 steps within 0.01 cm). The low fps only changes dt per call, not the base. No viewer change or resweep count change.


### Get-up camera smoother reference-frame probe (2026-10-17)
- Added `getup-camera-smoother-frame`: FUN_00600c50 entry logs smoother +0x1b0 flags, dt [esp+4], +0x240 r, +0x250 base, in eye/target (+0x90/+0xa0), out eye/target (+0x50/+0x70), matrices +0x200 (M) and +0x1c0 (P); action-446 probe logs manager+0x80 follow target, child timer, player +0x50..+0x6c.
- Purpose: identify the +0x200 local frame (expected player root? unverified) before porting the +0x1b3 smoother branch to the viewer. Static writer of +0x200 not found.
- Check: `python3 scripts/re6_sweep.py --groups-only getup-camera-smoother-frame` PASS. Not run in game yet.

- RESULT (traces/re6-trace-getup-camera-smoother-frame-20261017-181259.jsonl; user ran 5 marked tests: camera turn, character turn, slide+camera turn, slide+character turn, slide/nothing; one dive-roll error take): +0x200 = player root (translation = player +0x50, rotation = yaw quat +0x60); follow target = player; +0x1c0 = previous +0x200. Decompiled +0x1b3 model fits 93% of action-446 steps within 0.05 cm, 85% overall; unexplained bursts during turns/locomotion starts. Viewer: added `smooth_camera` (play.rs) after QFPS crossfade. `cargo build --release --features viewer --example play` OK; headless `SHOT_CAM=follow scripts/re6cap.sh` capture OK (no panic).


### Walk-back and prone-scoot traces staged (2026-10-17)
- `walk-back`: per-frame 0x00AC28F2 (actions 0-29; +0x5048 walk substate, +0x4ea0 target yaw, motion/frame/blend, quat, stick, cam yaw, dt), req[21] store 0x00AC4C8A, requestAction 0x00A45EF0 (changes). Purpose: native stick-back / back→forward behavior vs viewer back-step-21 placeholder.
- `prone-scoot`: FUN_00a57490 (vt+0x200 play_motion) entry args during 411/427-433/446/447, per-frame layer-0/layer-2 frame/blend, requestAction. Purpose: native layer motions at 427→428 vs viewer bind-pose flash.
- Checks: `re6_sweep.py --groups-only` PASS for both. Not run in game yet.


### Walk-back session 1 RESULT (2026-10-17)
- `traces/re6-trace-walk-back-20261017-195041.*`: 0 action-21 requests, 0 req[21] stores. Stick-back = walk action 4 turn (+0x5048 0x0c→0x0d→0x07 from stand; 0x0a→0x0c→0x0d→0x07 while walking). Viewer placeholder plain-stick-back→21 removed in play.rs. Moving reversal (0x0a) not modelled: motion-id→clip mapping unconfirmed.


### Prone-scoot RESULT + sprint-start staged (2026-10-17)
- `traces/re6-trace-prone-scoot-20261017-200257.*`: 427→428 = L2 165 (blend 20) + L0 scoot primary + L1 scoot secondary (174/176, 172/178, 178/174); direction change re-plays L0/L1 at carried phase; 428→427 clears L1. Viewer structure matches; flash not reproduced headless (pose_jump ≤8°). Needs a viewer-side log from the user.
- New profile `sprint-start` (FUN_00a57490 + per-frame + requestAction during actions 1/4/5/8/11), groups-only PASS, not run.


### Prone-scoot finish + sprint-start trace results (2026-10-17)
- prone-scoot (`traces/re6-trace-prone-scoot-20261017-200257.jsonl`): 427 entry keeps L2 165 → viewer start_body_motion now keeps upper 165 on 428→427. [IMPLEMENTED] The 2026-11-12 attempt to use the standing aim hold 90/91 on 428 caused the forward/back scooting regression; reverted to 164 (`164 | 1 == 165`).
- sprint-start (`traces/re6-trace-sprint-start-20261017-210442.jsonl`): no BhB 18/40 for player; dash start 0x0f = A/54 from start phases, loop 0x10 = A/78+B/58 pair from loops, exits via A/44 or A/80 then A/68/70 stop pair. Viewer sprint entry uses A/54 or A/78; release now uses A/80 from table `0x176c678` into idle. The native follow-up A/68/70 stop pair remains unmodeled. [PARTIAL]


### Weapon grip trace staged (2026-10-17)
- `weapon-grip`: per-frame 0x00AC28F2; weapon *(player+0x46c8) world matrix +0xc0, local pos/quat/scale, parent model/joint (+0x40/+0x44 [INFERRED]), parent-joint matrix, player joints 8/9/13/14 via FUN_00fb47b0 layout. New trace_gdb.py chain heads "joint"/"parent". Purpose: native weapon-in-hand transform for pistol vs shotgun vs viewer render-fit mounts. groups-only PASS; not run yet.


### Weapon grip trace result (2026-10-17)
- RESULT `traces/re6-trace-weapon-grip-20261017-221349.jsonl`: weapon = rigid child of joint 9, identity rotation, handgun (-13.968,-2.332,6.857), shotgun (-33.69,-2.258,9.536); left wrist in j9 frame shotgun (-36.19,-7.36,6.59), handgun (-0.92,-6.13,-3.61). Floats in .rdata 0x016ba09c.. (FUN_014c0fe0 initializer, records FUN_00e0f780). Applied to viewer 1012/1020; 1020 anchor removed (viewer wrist now within ~0.1 cm of native; debug env WEAPON_HAND_TRACE=1).


### Slide flip 415 (2026-10-17)
- Viewer baseline: smoother reference = actor yaw (`pl.yaw`), Action415 full root yaw; `CAM_TRACE=1` logs viewer camera direction. The old native trace omitted camera manager eye/target, so camera-path and eye-height differences remain unverified. The updated `slide-flip-anim` profile captures these fields; rerun it before tuning camera.


### Session plan + controller mapping fix (2026-10-17)
- Initially staged `slide-flip-anim` and `side-dive`. The older `side-dive` request remains deferred; it is separate from the two current native sessions requested in the follow-up below.
- Controller: gilrs 0.11.2 DB lacks Hyperkin Competitor 2e24:1124 → default map put triggers on LeftZ/RightZ (no aim/fire/slide) and swapped X/Y. Added standard xpad SDL row in play.rs `EXTRA_PAD_MAPPINGS`; verified pad now named "Hyperkin Competitor" (mapping matched); `PAD_TRACE=1` debug.

### Flip/exhaustion follow-up (2026-10-18)
- `slide-flip-anim` now records `aim_pitch_4ed0`, standability inputs `+0x4f68/+0x301c`, action states `+0x4e68/+0x4e78`, L0 blend duration/remaining/factor/curve values `+0x3f0/+0x3f4/+0x410/+0x41c/+0x420`, and camera manager eye/target, transition, and override flags. The old 3-trial trace omitted these. Static `FUN_00fb2e60` decrements `+0x3f4` and evaluates cubic `FUN_00e949b0` on remaining/duration; curve controls and pose-weight direction still need runtime confirmation. A temporary linear Action415 fade was tested then reverted; viewer is back to `smoothstep(pl.fade)`. Fresh viewer capture `bfe8681dc` completed, but the screenshot at update450 is after Action427. It does not replace the native trace.
- Added native profile `exhausted-upper`: normal melee, the same melee at zero stamina, then exhausted forward locomotion; records action requests, stamina/status, motion/layer timing, and world matrices for joints0–3. Headless Action391/AcA80–81 and natural exhausted InA block78 advance, with pose deviation varying 28.9°→34.8° and no separate upper layer; this neither reproduces nor rules out the live torso freeze.
- Action415 is not missing: headless viewer plays BhB44 and rotates about 180°. The observed mismatch is the early blend into that clip: native trial3 at cursor2.83 has j1/j2/j3 Y-axis values .84/.68/.21; the temporary-linear viewer capture at cursor3 had .74/.82/.56. Around cursor10 the values converge toward the native target pose. This points to blend/start-pose timing; the exact native curve is not yet captured.
- **Two native runs requested:** (1) `bash scripts/run_trace.sh slide-flip-anim`—one clean aim-held slide→stick-back flip, camera pitch unchanged, to measure blend controls/factor and camera path; (2) `bash scripts/run_trace.sh exhausted-upper`—normal melee, zero-stamina repeat, then exhausted forward locomotion. `py_compile`, groups-only checks for both profiles, and `git diff --check` pass. Do not change viewer code until these traces are analyzed. The older side-dive/controller task remains deferred.
- 2026-10-18b: `exhausted-upper` rewritten. It now logs stamina +0x3b00..+0x3b10, layers 0–3 blend/frame/factor/Bézier controls, layer 4–7 motions, and locomotion `play_motion` calls; it drains stamina by melee and tests sprint drain explicitly. `slide-flip-anim` also logs L2 blend factor/controls. Blend curve decoded statically as a Bézier (0,c0,c1,1); viewer smoothstep is exact iff runtime c0/c1 = (0,1). `py_compile` and `git diff --check` pass. Groups-only validation was not run because Ghidra MCP was down; probe bytes were checked against BH6.exe directly.
- 2026-10-18c: analysed slide-flip-anim 20261018-111715 (c0=c1=0, factor=(rem/dur)^3) and exhausted-upper 20261018-112037 (+0x3b10 = cPlActParam regen, ×2.0, no sprint drain, exhaustion not reached); exhausted-upper re-staged with slide drain.
- 2026-10-18d: trace_gdb.py gained probe "gate" (pre-read player condition); exhausted-upper re-staged for No Mercy Mercenaries melee-prompt drain, frame/play_motion gated on stamina <= 450 or +0x2a08 bit3.
- 2026-10-18d: analysed exhausted-upper 20261018-120214 (Jake Mercs; stamina usable/consume/add/gate decoded and ported; InA only on locomotion pair; Mercs regen 2.6×); 20261018-114216 (Leon) never exhausted, no data.
- 2026-10-18d: flip 415 instant-180 root cause: render rotation used the entry heading (translation-only) — fixed to pl.yaw; SHOT_FRAME comma list.
- 2026-10-18e: prone get-up 446/447 bound from trace 125127 (0xc6/0x13e), coll-0 bit30 → +0x4e68 bit29 reselection; slide-flip-anim filters widened to 427–438, 446–449 for 433/435 clips.
- 2026-10-18e: trace slide-flip-anim 20261018-133632 (prone swap protocol): all swaps → 435 (L0 0xa4 + layer-4 overlay BhB 0x115, blend 1); viewer 435 implemented; 433 blend 1.
- 2026-10-18e: trace slide-flip-anim 20261018-135323 (swap during slide): gun switches only at 427→435; viewer pending_weapon_swap; d-pad L/R = ring step.
- 2026-10-18f: 447 L1/L3 = 90° turning get-up variant (BhB 64/65); slide-flip-anim frame probe gains layer-1/3 id/weight/frame + mirror; awaiting direction run.

### `slide-flip-anim` runtime follow-up (2026-10-18g) — no new static sweep
- Trace `traces/re6-trace-slide-flip-anim-20261018-150749.*`: no-sprint backward get-up 427→447→4 did not request 21. Sprint+back later produced 446→1→21→4, but the attempt started in sliding action411, so it is not a clean prone comparison. Cover mistake was 411→453→129.
- Viewer partial port in `re6_archive/examples/play.rs`: raw-stick back-step req21 with sprint, magnitude ≥0.4, strict rear angle >135°; native camera-mode/action eligibility predicates remain unmodeled. No new Ghidra sweep was run; see `PLAYER_CONTROLLER.md` Sweep73 follow-up and `AGENT_HANDOFF.md` Session 2026-10-18g.
- Action447 L1/L3 IDs and weights vary across samples, but the trial set is mostly diagonal and does not reveal a reliable selector/interpolation law. Do not wire a guessed overlay; preserve fixed L0 0x13e until controlled traces resolve it.
- Verification: `cargo test --example play sweep73_locomotion_actions_bind_and_exit_on_input_release` passed (1 passed). Repo-wide `cargo fmt -- --check` remains blocked by existing formatting differences; no broad reformat was applied.

### `slide-flip-anim` runtime follow-up (2026-10-18h) — no new numbered sweep
- The six action447 trials in `20261018-150749` split 3 sprint / 3 no-sprint and captured changing camera angles. `play_motion` rows establish three direction-dependent L0/L1/L2/L3 sectors; asset probes show BhB clip0x144/block68 has +180° root yaw, supporting the fourth positive-rear pair by symmetry. See `PLAYER_CONTROLLER.md` get-up follow-up and `ANIMATION_FORMAT.md` §7.83.
- Viewer now blends all four sector pairs for action447 and uses a .4 minimum activation power for both sticks. The native raw normalizer `FUN_00d9bec0` zeros ≤0.3; `cfg+0x154=.4` is the separate active-power gate. Positive-rear `(320,324)` is asset-inferred, not runtime-captured.
- Direct Ghidra namespace calls returned 404, but ad hoc `re6_sweep.py --decompile` queries succeeded through local `127.0.0.1:8000/mcp`; no new numbered static sweep was performed. No animation retake is needed for the three captured sectors; a short positive-rear sample would only validate the inferred fourth. If drift remains after this change, collect an at-rest input sample; the pad logger's `neutral` label is not hardware calibration.
- Verification: `cargo test --example play` passed 58/58; `git diff --check` passed. Workspace/file rustfmt checks remain non-clean due pre-existing formatting differences; changed get-up/deadzone hunks are formatted, and no broad reformat was applied. Initial test attempts caught and fixed E0502 from borrowing `pl.moves()` while mutating `pl.cur`.

## Sweep 79 — player obstacle-query follow-up (2026-10-22) [STATIC ANALYSIS ONLY]

- Extended the existing `elevation-collision` entry in `scripts/sweeps.py`; no parallel sweep script was needed. The full `python3 scripts/re6_sweep.py elevation-collision` run passed and decompiled five targeted functions: `FUN_00ac8750`, `FUN_00a6d200`, `FUN_00a65c10`, `FUN_00a45030`, and `FUN_00a66530`. Output: `/tmp/re6-elevation-collision-sweep79.log` (941 lines). The run uses the live read-only PyGhidra endpoint and does not execute the game.
- `FUN_00ac8750` calls `FUN_00a6d200` at `0x00ac8804`; `--disasm 0x00ac87f0:24` verifies ESI is passed in ECX and remains the player pointer after return at `0x00ac8809`. The probe performs a context-dependent forward segment query, accepts only hit flags intersecting `0xc000`, then calls side-clearance/object-shape helpers before recording candidate state. Exact bit/field meanings and downstream action use are unknown; this is not proof of vault selection or the generic movement solver. See `PLAYER_CONTROLLER.md` Sweep 79.
- The existing `elevation-collision` trace now samples raw `player+0x5068..0x509c`, candidate flag `+0x5074`, and raw secondary field `+0x50c4` at `0x00ac8809`. These are deliberately unlabeled raw fields, not decoded hit position/normal. `python3 -m py_compile scripts/sweeps.py` PASS; post-extension `python3 scripts/re6_sweep.py --groups-only elevation-collision` PASS (including the new hook); `bash scripts/run_trace.sh --list` shows the profile. Native in-game capture remains pending; its four marked trials are needed to compare the probe candidate state and requested actions against the viewer repro.

## Sweep 80 — native shape-dispatch provenance cross-check (2026-10-22) [STATIC ANALYSIS ONLY]

- Followed the user's recollection of sphere/box world colliders with Ghidra analysis of `FUN_00505290` and its four shape routines. The dispatcher reads a tag at collider `+4`: cases 5–8 call sphere (`FUN_00e9be50`), capsule (`FUN_00e9c300`), AABB (`FUN_00ea0960`), and OBB (`FUN_00ea0dc0`) intersection tests. `FUN_00a65c10` makes player-relative segment probes and calls `FUN_00a45030` against nearby registered object colliders; this is contextual clearance/obstacle testing, not demonstrated movement-body resolution or depenetration. The binary shapes' serialized source and the Leon-start can's collider remain unidentified.
- Cross-checked formats: `.sbc` is stage static triangle soup; `.hit` `rHit` setinfos reference animation-driven `rHitGeometry` combat volumes (ANIMATION_FORMAT.md §7.7); `.ccl` spheres/capsules are `rChainCol` for hair/jacket chain simulation (`re6_archive/src/ccl.rs`). None of those establishes the player locomotion hull. No new sweep script was warranted; the existing ad hoc runner was used.
- Invocation `python3 scripts/re6_sweep.py --decompile FUN_00505290 FUN_00e9be50 FUN_00e9c300 FUN_00ea0960 FUN_00ea0dc0 FUN_00a45030 FUN_00a65c10 --xrefs FUN_00505290 FUN_00a45030 FUN_00a65c10 FUN_00e9be50 FUN_00e9c300 FUN_00ea0960 FUN_00ea0dc0` against `http://127.0.0.1:8000/mcp /BH6.exe` timed out at 120 s after writing all seven decompilations; partial output: `/tmp/re6-collision-shape-crosscheck-20261022.log` (1,395 lines). Direct read-only PyGhidra calls to `pyghidra_decompile_function` / `pyghidra_list_xrefs` supplied the xref results. A separate offline `probe_wall` cast from `(2222,100,895)` found no h_scr/h_eff triangle intersections in eight 120 cm radial directions at y+50/y+120 cm; this is a coarse point-ray check only, not evidence that no collider exists. No runtime/gameplay tests were performed. Full interpretation and caveats: `BUG_INVESTIGATIONS.md` BI-017 and `COLLISION_FORMAT.md`.

## Sweep 81 — keyboard/mouse input-source switching [STATIC + RUNTIME TRACE; writer attribution pending] (2026-10-22)

- **Question:** does native Auto Input Switch change the active input source during ordinary gameplay, and how does mouse input reach the player's camera/look fields? The viewer currently reads mouse camera motion directly and has no native selector.
- `FUN_00455770` checks selector `input_manager+0x364+4*port == 0x10000` for K/M. `FUN_00457d00` reads gated raw mouse deltas from `DAT_0186e974+0x3c/+0x40`; `FUN_00ac1c00` converts that vector to `dirR=-dx*57.295776`, `powR=sqrt(dx²+dy²)`. `FUN_0045ea40` reads selectors and maps configured keyboard controls and mouse deltas (×600, clamped ±32767) to synthesized axes for the selected port.
- `FUN_00455cd0` sets port0 selector from available pads or K/M; its only direct xref is `0x009f1c60` inside `FUN_009f1c40`, a three-stage state routine whose final stage calls the setter. `FUN_00457d90` contains a port1 activity-based switch: a pad event selects its pad bit; otherwise a type-8 configured keyboard/mouse binding selects `0x10000` and sets `+0x354=1` / `DAT_0186e974+0x39=1`. Its only direct callers are `FUN_00a0ee90` and `FUN_00a0ada0`. Static caller context does not establish ordinary gameplay use.
- The decompile+xrefs batch exceeded its 180 s task limit after producing partial `/tmp/re6-mouse-input-sweep81.log` (3,999 lines, 146,420 bytes), before xrefs. A second `re6_sweep.py --xrefs` run exceeded 120 s because the helper also decompiles each caller. Switched to raw `MCPClient.call_tool('list_xrefs',...)` calls (no caller decompilation): output `/tmp/re6-mouse-input-xrefs-sweep81.log` (91 lines). Counts: `FUN_00455770` 67 refs, `FUN_00457d00` 6 (includes player call site `0x00ac25d9`), `FUN_0045ea40` one data/vtable ref. Targeted decompilation saved to `/tmp/re6-mouse-input-switch-sweep81.log` (124 lines); entry disassembly for `FUN_00457d90` saved to `/tmp/re6-mouse-input-switch-disasm-sweep81.log` (12 instructions; entry bytes `5153568b35e8e88601`). All queries used read-only `http://127.0.0.1:8000/mcp /BH6.exe`.
- Added reusable profile `input-source` in `scripts/sweeps.py`: every-frame snapshot at `0x00ac28f2` logs both per-port selectors, raw mouse/keyboard fields, synthetic axes for both ports, and player look/movement/camera output; an additional entry hook at `FUN_00457d90` records call-site return address and selectors. Prompt compares standing mouse-only, W-only, walk+mouse, sprint+mouse, pad right-stick then mouse, and optionally Auto Input Switch OFF.
- **First captured trace:** user ran `bash scripts/run_trace.sh input-source`; `traces/re6-trace-input-source-20261022-150630.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` is from the original two-probe profile, before setter/resetter hooks. GDB ended cleanly with 4,094 samples over 175.725–295.139 s. Port0 stayed K/M (`+0x364=0x10000`) for 4,024 frames, then changed to pad bit `1` at 292.960 s after right-stick activity at 292.916 s; no mouse input followed, so return-to-K/M was not tested.
- **Second captured trace:** user then ran the expanded five-probe profile for controller → mouse → controller transitions. `traces/re6-trace-input-source-20261022-152624.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` has GDB exit code 0 and 649 frame samples from 58.956–77.160 s. Port0 changed pad bit `1` → K/M `0x10000` at 64.589 s on the same sample as raw mouse delta `(dx=2,dy=36)` (synthesized axes `(1200,21600)`), then returned to pad bit `1` at 69.881 s after right-stick axis activity began around 69.715 s. Port1 stayed 0. This demonstrates both directions of live selector switching; both keyboard state masks and port0 K/M left axes were zero in all 649 frames, so this proves mouse-triggered selection and right-stick→pad return, but not keyboard activation or W movement. `move_dir_4e98` stayed 0 during the mouse episode while look/camera fields changed, separating camera look from locomotion. The last nonzero mouse sample was 64.908 s, yielding a 4.807 s gap to first pad right-axis sample; the user estimated 2–3 s between actions, and trial labels are not explicitly captured. Auto Input Switch option state was not separately recorded.
- **Writer attribution remains open:** revised hook counts: `FUN_00455530` once at 7.715 s from caller `0x00472158`; `FUN_00455cd0` once at 12.853 s from caller `0x009f1c65`; neither hit coincides with the transitions. `FUN_004555b0` and `FUN_00457d90` had no hits. The actual gameplay writer/trigger for port0 `+0x364` remains unidentified. User reports 2–3 s intervals, but per-frame data marks raw mouse through 64.908 s and pad right-axis activity from 69.715 s; transition times are 64.589 and 69.881 s. Trial labels are not explicitly captured, and the initial unmarked pass was not separately saved.
- Literal Ghidra `search_code` for `param_1 + 0x364` returned 46 functions; direct assignment sites identified were `FUN_00455cd0` (pad-bit/`0x10000` value), and resetters `FUN_004555b0`/`FUN_00455530` (clear selected selector). Their xref counts are 1, 11, and 3. `FUN_00455cd0`'s caller at `0x009f1c60` is `FUN_009f1c40`; disassembly shows it passes `DAT_017c1384` in ECX, and decomp shows the setter invoked in its third state. Relation of that state to the runtime selector change is unproven.
- Expanded `input-source` with `FUN_00455cd0`, `FUN_004555b0`, and `FUN_00455530` entry probes plus byte checks; revised profile has 5 probes and was used for the second and third captures above. Validation: `python3 -m py_compile scripts/sweeps.py` PASS; `python3 scripts/re6_sweep.py --groups-only input-source` PASS for all 5 hooks; `bash scripts/run_trace.sh --list` shows 5.
- **Unclassified intermediate capture:** `traces/re6-trace-input-source-20261022-163104.*` is another 371-frame run. It has mouse activity and a pad→K/M change at 72.989 s, but no W-axis activity; trial labels are absent, so it is not evidence for the W test.
- **Third captured trace (W-only):** `traces/re6-trace-input-source-20261022-163244.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` has 352 per-frame samples from 68.872–78.718 s. Port0 started on pad bit `1`; at 73.784 s it changed to K/M `0x10000` on the first frame with K/M left-Y `0x7fff` (W), followed by `action_f58` 1→4 at 73.815 s. K/M left-Y stayed full-scale for 135 frames (~3.76 s), then reached zero at 77.572 s; action returned to 1 at 78.369 s. Keyboard masks `+0x48/+0x50` remained zero, so synthesized axis—not these masks—is the W evidence. Port0 returned to pad at the final sample 78.718 s near exit; reason is unproven. Candidate hooks `FUN_00455530` (caller `0x00472158`) and `FUN_00455cd0` (caller `0x009f1c65`) hit only at 8.092/13.244 s; `FUN_004555b0` and `FUN_00457d90` had no hits. The actual live port0 writer remains unidentified.
- **Viewer input arbitration implemented; user test pending:** `re6_archive/examples/play.rs::camera_input` selects either keyboard/mouse or gamepad for look and locomotion; fresh above-deadzone gamepad-axis movement or a just-pressed pad button switches back. Interactions remain dual-bound. Tests cover source persistence/priority/disconnect and axis deadzone/release. Read-only review caught a possible lost gamepad South press when a keyboard event coincided; interaction input was restored to a union of both devices. Final `cargo test --release --features viewer --example play` passed 80/80 after the fix; `git diff --check` is clean. This is a viewer approximation of observed input arbitration, not proof of native setter semantics or full parity. Next: user tests standing/walking/sprinting mouse behavior with pad connected. See `PLAYER_CONTROLLER.md` Sweep81 and `BUG_INVESTIGATIONS.md` BI-018.

## Sweep 82 — s1200 ladder interaction [SUPERSEDED BY SWEEP83] (2026-10-22)

- User ran `traces/re6-trace-ladder-20261022-172638.{jsonl,gdb.txt,pad.jsonl,timeline.txt}`: gunshot, climb up, gunshot, climb down, repeated; zombies approached/climbed, were knocked off, and hit the player during the last two descents. The trace contains 2,379 rows: 1,608 per-frame, 690 `play_motion`, 79 `requestAction`.
- The one s1200 handled ladder is `s1200_k10.lot` `cSetInfoSmVLadder uSm9000`, top anchor `(603.4682,619.1328,1.791701)`, yaw `−1.570796`, `mHeight=600`. Trace endpoints are about `(650,600,0)` at top and `(559,20,−2)` below, about ±50 cm on its yaw-normal.
- `requestAction 64` at 91.712 is `pl_act_1m_down` and drops ~100 cm; it is not the large ladder descent. Four `requestAction 66` events (`pl_act_down`) descend ~580 cm to floor: CoA lower/upper `0x408/0x409`, then landing `0x40A/0x40B`, switching near clip8 frame69 and ending clip10 near frame42. The prior capture does not establish ascent behavior. At 104.493 s, requestAction `0x80000000` from caller `0x00a68c50` precedes the return to action1 at 105.550 s and the top position at 105.641 s. The `play_motion` and per-frame probes were filtered by `DROP_DOWN_ACTIONS`, excluding the sentinel, so the absence of ascent frames/motions is inconclusive. No action63/65/556–570 was recorded, but this is not proof that no ascent animation plays. The actual climb-up mechanism remains unresolved.
- Viewer work in `re6_archive/examples/play.rs` is intentionally s1200-only: parsed handled ladder becomes an interaction volume; bottom interaction still snaps instantly to the trace-matched top exit. The user rejected this as not a climb; it is an unsupported approximation, not a proper ascent fix. Top interaction requests 66 and plays CoA8→10 while existing root/floor traversal moves the player down. `re6_archive/src/combat.rs::is_player_evaluator_body_action` also recognizes 66, so the evaluator owns layer 0. This is a trace-limited approximation, not decoded native ladder logic. Zombie ladder approach/knockback/attacks are not modeled.
- **User correction (m03767):** action66 down works, but bottom→top snapped at the top then fell back. Added top support only when collision geometry has a floor within 20 cm of the measured exit, plus an arrival lock that blocks sprint-traversal selection and consumes held movement until release; both still need user confirmation.
- Validation: `s1200_ladder_drop_matches_trace` checks asset endpoints, top support, CoA clips 8–11, action66 phases, and evaluator ownership; `ladder_interaction_routes_snap_and_root_drop` checks interaction gating, snap/drop state, arrival-lock state, queued action66, root-floor clamp, collision bypass, and cleanup. Those earlier suites passed 82/82 examples and 100 library tests (1 ignored), but predate reviewer fixes for unsupported virtual floors and held-sprint traversal. Reviewer `del_mvk837za_5icy` found a P2: SnapUp was not gated on the top support query. Runtime now requires real ground within 20 cm at the destination and returns no interaction without it; the snap Y uses the validated floor. Latest targeted ladder tests passed 2/2; library tests passed 100, 0 failed, 1 ignored. Focused re-review `del_mvk8dapm_t0cs` found no findings. Full viewer example suite `cargo test --release --features viewer --example play` passed **82/82**; `git diff --check` is clean. Current tests validate the snap/drop approximation, not native climb-up. The ladder profile's motion/frame probes are now unfiltered; run `bash scripts/run_trace.sh ladder` for one clean ascent-only s1200 trial after `python3 scripts/re6_sweep.py --groups-only ladder` (bottom, tap prompt once, no other input, wait at top). Implement ascent only after identifying captured action/motion/root behavior. Do not generalize the endpoint convention to s1201/s1202 without per-instance traces.

## Sweep 83 — s1200 animated ascent source mapping [BANK IDENTIFIED; VIEWER ASCENT PENDING] (2026-10-22; follow-up capture)

- Original unfiltered capture `traces/re6-trace-ladder-20261022-200741.jsonl` records sentinel action `0x80000000` from 127.388–131.939 s, rising y≈20.11→619.13. Slot15 plays paired F00/F01, F02/F03 ×4, F04/F05 ×4, then F06/F07. A at127.346 precedes ascent; the earlier Sweep82 filters hid the sentinel motions.
- Follow-up `traces/re6-trace-ladder-20261022-205041.jsonl` plus asset inspection identifies the native `cSmVLadderAct_Climb` path and bank setup. `FUN_00ca42c0` copies ladder-object slot1 bank `0x0bb47f30` into player slot15; `FUN_00ca3580` computes 50 cm step progression. Resource is `nativePC/arc/DX9/uSm9000.arc`, containing `soft\chara\pl\pl0000\motsoft\pl0000sm9000` / `pl0000sm9000.lmt` (v67). The capture's paired step sequence ends F08/F09, while 200741 ends F06/F07; derive the terminal branch from native state rather than hardcode a clip.
- The `esp+0x20` return candidate is inside generic `FUN_00ca2140`, not the high-level climb state; it is not a validated caller. `FUN_008cebd0` is not the climb (F32–F38). Action24 after Back is `pl_act_gadget`, not confirmed crouch; the top exit/crouch control remains unresolved. The 205041 run had no gunshot marker.
- **Viewer status/next:** bottom→top remains a guarded SnapUp, not an animated climb; top→bottom is action66 using CoA8→10. Implement bank-backed ascent and vertical-root movement, resolve terminal branch, and test clip order, height/root movement, interruption, landing, and missing-resource handling. Existing support gate requires real floor within 20 cm and rejects unsupported interactions. Tests passed: 2 targeted ladder, 100 library (1 ignored), 82 viewer examples; these validate snap/drop behavior, not ascent. User retest of both directions is still required. See `PLAYER_CONTROLLER.md` Sweep83 and `BUG_INVESTIGATIONS.md` BI-019.
- Probe-profile validation: `python3 -m py_compile scripts/sweeps.py` and `python3 scripts/re6_sweep.py --groups-only ladder` passed. These checks validate the probes, not the native interpretation.

## Sweep 84 — D3D9 shader pipeline and viewer material slots (2026-10-22) [STATIC ANALYSIS ONLY; viewer mapping PARTIAL]

- **Question:** what shader/material behavior can be established from BH6 and compiled `.spkg` assets, and what can the Bevy viewer safely bind without inventing shader semantics?
- **Ghidra preflight:** read-only PyGhidra MCP is reachable at `http://127.0.0.1:8000/mcp` with `/BH6.exe` loaded. From `Resident Evil 6/`, `python3 scripts/re6_sweep.py --groups-only camera-jitter` passed as the required BH6 preflight. Focused invocation `python3 scripts/re6_sweep.py --binary /BH6.exe --timeout 30 --decompile FUN_00f42bc0 FUN_01101e80 FUN_011034c0 FUN_01103830 --xrefs FUN_01101e80 FUN_011034c0 FUN_01103830` passed (exit 0; 805 output lines) with log `/tmp/re6-shader-pipeline-sweep84.log`; no MCP/decompiler errors. Full invocation and tool-call provenance are in `ghidra-scripts.md`.
- **Native D3D9 path:** `FUN_00f42bc0` calls `Direct3DCreate9(0x20)`, creates a D3D9 device through vtable calls, and checks pixel/vertex shader support ≥3.0. `FUN_01101e80` calls `D3DXGetShaderConstantTable` on shader bytecode, hashes CTAB names and packs register/semantic metadata; for stage flag 1 it also calls `D3DXGetShaderOutputSemantics` and sets packed flags for semantic values `0xC`/`0xA`. `FUN_011034c0` reflects a pair of shader blobs and assembles metadata. `FUN_01103830` drains shader-related queued records, hands paired blobs to `FUN_011034c0`, and compares a mode string with `Viewer`; data xrefs are `0x016f0238` and `0x01520990`. This establishes reflection/pair construction, not final lighting equations or actual device shader binding. Literal `CreatePixelShader`/`CreateVertexShader` searches did not find direct calls; those calls may be indirect.
- **Compiled asset evidence:** `extracted_assets/e4180/sc/DX9/e4180.spkg` (2,640,060 bytes) contains D3D9 shader bytecode and CTAB names (`fAlbedoColor`, `fGlobalTransparency`, `fSHCoef`, albedo/normal/specular/environment/depth/light-mask samplers, fog/HDR/view, skinning/displacement). Wine `d3dx9_43.dll` `D3DXDisassembleShader` inspection of VS3 bytecode at offset 180072 and PS3 bytecode at 365324 shows transforms/UV outputs and pixel-stage albedo/normal/environment/depth/light-mask samples feeding lighting/fog/alpha. Do not infer exact register mapping without CTAB resolution. Raw CTAB/stage-token scan hits are heuristic, not shader counts. `CreateSpkg.arc` payload has `0x6A5489B8` at +4, matching the MRL shader-table hash; `e4180.spkg` has `0x54226A19` there. Their relationship is unresolved.
- **Viewer mapping [PARTIAL]:** `re6_archive/src/mrl.rs::Material::mat_texture_by_slot` resolves exact C3 slots; `re6_archive/src/scene.rs::model_materials` prefers `0x347` base/albedo and `0x34a` normal, with existing suffix fallbacks only when the exact slot is absent (unresolved bound assets are not replaced). MRL shader triples/constants and slots `0x35a` mask / `0x34b` detail remain unused; Bevy `StandardMaterial` roughness remains fixed at 0.6. No custom Bevy shader or in-game shader comparison was done.
- **Verification:** `cargo test --release --features viewer --example play` passed (82/82); `mrl::tests::decode_dogtag_materials` passed (1/1); `git diff --check` passed. `cargo fmt --all -- --check` is non-clean because of pre-existing repo-wide formatting differences (including earlier lines in `re6_archive/src/mrl.rs`); no broad reformat was applied. No viewer launch or native parity check was performed.
- **Limits:** the MRL triple→SPKG variant mapping, package resource specialization, runtime constant binding, shader-device creation/binding, and dog-tag render-target composite remain open. Hair/custom shader work stays deferred. This is static native analysis plus a partial viewer texture-role mapping, not native parity.

## Sweep 85 — viewer lighting and Leon hair-card artifact (2026-10-23) [VIEWER PARTIAL; HAIR CAUSE UNRESOLVED]

- **Question:** clear `play.rs` build warnings, make the existing generic viewer key-light cast shadows, and test whether Leon's checker pattern can be removed safely without guessing native hair shader semantics.
- **Lighting:** `re6_archive/examples/play.rs` already had a 3000-lux global directional key and ambient fill 600; enabled `DirectionalLight.shadows_enabled`. The separate `examples/viewer.rs` already has a 10,000-lux directional light with shadows and ambient 200. No native stage-light resource parser or per-stage binding was added.
- **Warnings:** removed the production `SbcTri` unused import while retaining a `#[cfg(test)]` import for test use; marked test-only `wall_slide_delta` with `#[cfg(test)]`. Final `cargo check --release --features viewer --example play` passed with no warnings; `cargo test --release --features viewer --example play` passed 82/82; `cargo test --release --features viewer --lib mrl::tests::decode_dogtag_materials` passed 1/1. The test-only `SbcTri` import is retained under `#[cfg(test)]`.
- **Headless A/B captures:** at `CAM_FREE=-65,25,-15,160`, `CAP_FRAME=180`, `/tmp/re6-hair-base.png` showed the checker with both hair slots; `/tmp/re6-hair-no-slot6.png` (`HIDE_MAT=pl0003:6`) removed it and retained the smoother/full-looking layer; `/tmp/re6-hair-no-slot8.png` (`HIDE_MAT=pl0003:8`) also removed it but exposed small gaps. A temporary `depth_bias=1.0` for `pl0003` slot 8, captured to `/tmp/re6-hair-bias-slot8.png`, did not fix the pattern and was reverted. Both material slots are implicated, but this does not prove exact geometry z-fighting or the native shader cause.
- **Outcome:** keep the generic alpha cutoff and both card layers unchanged; suppressing one changes card coverage and is not a safe default fix. Hair sampler roles (`0x34f`, `0x366`, `0x367`), extra texture formats, native alpha/pass behavior, and custom hair shading remain unresolved. `HIDE_MAT` remains available for diagnostic/manual workaround. Viewer validation was headless Xvfb/software Vulkan only; no native/Ghidra calls were made for this pass. See `SHADER_PIPELINE.md`, `MATERIAL_FORMAT.md`, and `ROADMAP.md`.

## Sweep 86 — native stage-light XFS and LightCtrl path (2026-10-23) [STATIC ANALYSIS ONLY; viewer lighting PARTIAL]

- **Question:** after the generic viewer lighting update, determine whether the native stage-light resources and runtime path can be identified (user m01526).
- **Ghidra preflight:** `python3 scripts/re6_sweep.py --groups-only camera-jitter` passed against `/BH6.exe` on the active PyGhidra endpoint `http://127.0.0.1:8000/mcp`. Focused decompilation/xrefs are logged in `ghidra-scripts.md` Sweep86.
- **Asset/schema:** extracted `data/stage/sNNNN/light/sNNNN.UNK#4B92D51A` files for s0101 and s1200–s1202 are XFS root class `0x4B92D51A`. `s0101` has 23 `mAreaList` records and 126 `mLightList` entries. Area records include filters, tone/color correction, bloom, fog and image-plane texture references; light entries contain position/direction/color/range/projection/shadow-related fields under multiple class hashes. Exact per-class semantics and active-area selection remain partly unknown.
- **Parser correction:** the previous `probe_xfs` failure (`XfsError("truncated at 0x18e37")`) was caused by unhandled XFS type `0x80`: one-byte tag followed by NUL-terminated resource type and path (e.g. `rTexture`, `data\stage\s0101\light\s0101_ip00_BM_NOMIP`). `re6_archive/src/xfs.rs` now preserves these as `Value::ResourceRef`; the synthetic unit test passes, stage XFS samples parse with root `0x4B92D51A`, and the library suite passes 101 tests (0 failed, 1 ignored).
- **Native trace:** `FUN_0057d120` registers light-area properties including `mAreaName`, `mFilter`, `mPrio`, `mLightHDR`, `mLightFadeDist`, `mShapeList`, and `mLightList` (`+0x670`). `FUN_005abce0` registers `rLightLinker` area/light lists; `FUN_005abb60` reads its count, and `FUN_005abb40` indexes entries. `FUN_004ccff0` registers `LightCtrl` with callback label `0x004cc910`; Ghidra has no function boundary there, so the callback body and complete runtime path remain unresolved. `FUN_005877b0` loads `etc\lightChr`, a separate character-light resource, not the stage XFS.
- **Viewer status [PARTIAL]:** `play.rs` still uses only its generic directional key (3000 lux, shadows enabled) and ambient fill (600). No stage light entities are instantiated: area/filter selection, light-class mappings, coordinate/color units, projection and SH behavior are not established, so mapping all serialized entries to Bevy lights would be speculative. See `STAGE_LIGHTING.md`, `LAYOUT_FORMAT.md`, `RESOURCE_PIPELINE.md`, and `ROADMAP.md`.
- **Verification:** library suite 101 passed, 0 failed, 1 ignored; after the parser change `cargo check --release --features viewer --example play` passed without warnings and `cargo test --release --features viewer --example play` passed 82/82; `git diff --check` passed.
- **Limits:** static data/schema plus task registration are confirmed; stage-to-render behavior, active area transition rules, native runtime values, and viewer comparison are not. No game launch or host-display viewer test.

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

## Sweep 90 — hair "checker" root cause: authored front/back card pairs drawn double-sided [FIXED in viewer] (2026-10-23)

- **Question:** user reported the "checker" on hair is not a literal checker pattern, only resembles one; find and fix the real cause in the viewer.
- **Ruled out:** texture — `pl0000_00hair_BM.tex` (BC3, 1024²) colour and alpha decode cleanly; shadows — identical artifact with the directional light's shadows disabled (temporary toggle, reverted).
- **Cause (geometry probes, `pl0003.mod`):** slot-8 primitives reuse slot-6/7 vertex positions exactly (e.g. prims 59↔75, 60↔74, 66↔77, 65↔79, 64↔88; nearest-position distance 0, normals equal) with different quad diagonals and reversed winding: slot 8 has 2208/2208 triangles wound along the vertex normals, slots 6/7 have 2234/2234 against. Helena `pl0103` pairs front/back primitives inside hair slots 0/1 (e.g. prims 17–25 back, 26–34 front; 16 and 35 unpaired). Drawn double-sided, both copies cover every pixel; intersecting diagonals plus Bevy's normal flip for back faces make the visible copy alternate per triangle — the blocky look.
- **Fix:** `re6_archive/src/scene.rs` — `authored_back_faces(model, prims) -> Vec<bool>` (paired when ≥50% of a primitive's triangle corners sit on positions used by oppositely wound triangles; LOD0, non-shadow-shell); `visible_meshes` remaps paired primitives to material `slot_count + slot`; `model_materials` appends a back-face-culled (`cull_mode: Some(Back)`, `double_sided: false`) variant per slot. Unpaired cutouts (eyelashes, tears) remain double-sided. Scenery (play.rs static path) is untouched.
- **Verification:** headless captures `/tmp/v-leon-top.png`, `/tmp/v-leon-front.png`, `/tmp/v-helena-top.png`, `/tmp/v-helena-back.png`, `/tmp/v-helena-front.png` (camera `CAM_FREE=-65,25,-15,160` etc., `CAP_FRAME=180`) show no artifact; baseline `/tmp/hair-base.png` showed it. `cargo test --release --features viewer --example play` 85/85; `cargo check` for `play`/`viewer` has no warnings. Native cull state was not traced in Ghidra; headless Xvfb/lavapipe only.

## Focused native trace pending — s1200 slide/drop-to-cover camera

- Added `camera-traversal` to `scripts/sweeps.py`; run `bash scripts/run_trace.sh camera-traversal`. It uses one per-frame hook (no QFPS/smoother breakpoints), records player position/orientation plus native camera eye/target, and filters for walking actions 1–8, traversal 60–84/127/129, and slide actions 411–415/450–453.
- In s1200, camera stick neutral: walk up/down a safe step-up object twice, then perform one clean sprint/drop-to-cover route at the same edge/object that reproduces viewer 81→129 and wait for camera settle. Repeat only if first run is clean. If action81→129 does not occur, note the exact object and on-screen prompt. This trace is necessary before changing viewer handling of the remaining 0x100/0x28200 camera-ray hits or 33→2 camera transition. Related status: `PLAYER_CONTROLLER.md` camera follow-up and `BUG_INVESTIGATIONS.md` BI-021.
- The `drop-down` trace is now recorded at `traces/re6-trace-drop-down-20261024-083123.*`. It captured three 1 m action63 climbs, five action66 drops (three y≈350→100 cm, then 700→350→100 cm at a second location), and three horizontal action74 runs at near-constant y. `play.rs` now probes supported 135–400 cm drops only on interact and dispatches the existing action66 path; the 1 m routes stay unchanged. The focused probe test passes 1/1 and `cargo test --release --example play` passes 87/87. Headless action66 repros from native y=350 and y=700 starts landed grounded at y=100 and y=350, respectively. Interactive viewer retest is pending. Straight native-coordinate headless sprint stops at x≈−1975,y=350 with action None before the gap; native action74 starts around x=−1922 and root-moves to x≈−2386, with a brief ~32 cm rise. The earlier off-axis run veered around the gap. Action74 parity is not implemented.
- For camera parity, still run `bash scripts/run_trace.sh camera-traversal`: in s1200, camera neutral, walk up/down a safe step twice, then reproduce 81→129 once at the same drop edge and wait for settle. The drop-down trace has no camera eye/target fields, so it cannot resolve the 0x100/0x28200 ray hits or 33→2 transition. See `PLAYER_CONTROLLER.md` and BI-021/BI-022.

## Viewer-animation pass — track→platform step-up (2026-10-24)

- **Question:** why does the s1200 track→platform step (100 cm face at z=405) play the wrong animation / clip the legs, and why does a hop over a wall-side box end inside it?
- **Ghidra (read-only, no new sweep script):** `--xrefs` on the traversal request call sites recorded in the drop-down trace shows each one is the return site inside a per-action request thunk (`0x00a58300`→69, `0x00a583a0`→63, `0x00a583c0`→64, `0x00a58460`→66, `0x00a58930`-family→71/72/81). Their only references are data references from the action-table initializer `FUN_00ac8a70` (rows carry action id + evaluator/exit pointers); they have no Ghidra function boundary and the surface-height decision predicate is still unlocalized. This corrects any reading of the trace "caller" field as the native traversal gate.
- **Asset checks:** `probe_rooty` on `pl0000CoA.lmt` clip 2 (`0x402`): root y 0→100 over f15–42, root z 28.7 at f42, 73.8 total — the vertical finishes 28.7 cm into the clip's forward travel. `probe_ledge` at x=1000: floors y=0 (z<405) / y=100 (z≥405), face `0x28200` y 0–100, `0x400` above.
- **Viewer changes:** see `BUG_INVESTIGATIONS.md` BI-023 and `PLAYER_CONTROLLER.md` "Track→platform step-up". Verification: play example suite 90/90, library 108/1 ignored, `git diff --check` clean; headless top-out moved from z=384 to z=402 against the face at 405, sprint-up/down and crate get-over unchanged. No new native trace was collected; in-game retest pending.

## Viewer-animation pass — step-up limb clipping (2026-10-24b)

- **Question:** after the edge/placement fixes, why do both characters still clip legs when sprinting up the track→platform step, and Leon on the plain A mount?
- **Measurements (viewer, `LEG_TRACE=1`, face z=405 / platform y=100):** with the ramp placement the sprint climb started 40 cm out instead of 105, and the leading foot reached 44 cm forward of the actor — 8 cm through the face while 37 cm below the top. Native 63 (trace `…-20261024-083123`) stands 42–45 cm from the face and tops out 11 cm from it, and native jumps the actor onto that start in ≈0.2 s (z 484→424).
- **Fix:** placement applied at entry (not over 0.25 s) + `step_face_penetration` skeleton clamp with band limits (5 cm below top, ≤30 cm past face) + tighter `prop_escape_delta` shell. Full record: `BUG_INVESTIGATIONS.md` BI-023 follow-up.
- **Verification:** `CHAR_ID=0/1` × stand/sprint headless all grounded on the platform, zero toes inside the step volume; get-over and sprint-drop sequences unchanged; play example suite 91/91; library 108 passed/1 ignored; `git diff --check` clean. No new native trace; native traversal body-solver parity still unproven, and the clip's own ≈10 cm foot dip under the deck at the end remains (needs foot IK).

## Sweep 91 — traversal gate, CTC wind, MFX/MRL shader decode, light pre-pass math [STATIC ANALYSIS ONLY] (2026-10-24c)

- **Traversal mystery resolved:** prompt registry `FUN_00ac8a70` pairs each request thunk with a condition callback (63: ledge-up ≤110 cm; 64: ledge-down ≤110; 65: up ≤210; 66: drop, no limit; constants `0x0152e634`=110.0, `0x01532ef4`=210.0). The move choice is made by height-bucket state handlers `FUN_00702d30` (walk), `FUN_007730f0` (sprint), `FUN_00726120` (cover), `FUN_008ed7f0` (state 0x34). Ledge probe `FUN_005066b0` = downward ray 100 cm past the wall contact from 340 cm up. Player ledge block `+0x3214..+0x3278`. Writer of `+0x3240/+0x3241` = `FUN_006341f0` (resolved Sweep 92). Full record: PLAYER_CONTROLLER.md "Traversal gate".
- **Hair physics:** CTC wind in `FUN_012067d0` decoded (wind volumes via scene query `FUN_00f07f70`, constant wind `owner+0x240`, per-node weight `node+0x68`). ANIMATION_FORMAT.md §4.6 end. Not ported.
- **Shaders:** found `nativePC/system/app_shader/AppShaderPackage.mfx` (hash `0x54226a19` = spkg header hash). MRL refs = `(jamcrc(name)&0xFFFFF)<<12 | mfx_id`; header "shader triple" = Blend/DepthStencil/Rasterizer states; `c0` = feature permutation, `c1` CB offsets, `c3` textures. `0x35a` is `tSpecularMap` (not mask). Corrected MATERIAL_FORMAT.md §3.
- **Disassembly (Wine d3dx9_43, `tools/shader/`):** G-buffer (spheremap normal, sqrt(shininess/800), light group), point light volume (`(1−sat((d−start)/len))²`, diffuse only), light-accumulation material pass, forward 8-light fallback, FBRDFHair (dual shifted Kajiya-Kay), HDR factor + sRGB output, auto-exposure, colour correction, fog. Dumps in `docs/shader_dumps/`, math + Bevy porting recipe in SHADER_PIPELINE.md.
- No viewer code changed this sweep; no new Ghidra script (MCP decompile only). New repo tools: `tools/shader/{mfx.py,mrl3.py,ext.py,ctab.py,dis.c,README.md}`.

## Sweep 92 — ledge-flag writer + MRL material params in the viewer [STATIC + VIEWER] (2026-10-24)
- Writer of `+0x3240/+0x3241` (and the whole `+0x3214..+0x326c` block) = `FUN_006341f0(player, from, to, out)`, 29 call sites across the stand/move/cover choosers (no dedicated per-frame task). 0x2000 → `+0x3260/+0x3264` (100/300); 0x200 → `FUN_005066b0(…, 300, 100)` top probe → `+0x3240`; 0x400 → `FUN_005064b0` (0,0,95)→(0,−1500,95) → `+0x3241`. Detail: PLAYER_CONTROLLER.md "Ledge writer `FUN_006341f0`".
- Viewer: `native_ledge_probe` (play.rs) as fallback for `one_meter_surface_delta`; s1200 edge asserts added. `src/mrl.rs` gained `Mat::blend_state/feature/globals` + MFX id consts (test `decode_leon_hair_shader_params`); `src/scene.rs` `MrlSurface` maps them onto `StandardMaterial`. Rejected: Bevy anisotropy on hair (white blowout), Fresnel→reflectance (all 1.0).

## Sweep 93 — player mods VFS + FBRDFHair ExtendedMaterial [VIEWER + STATIC] (2026-10-24)
- `re6_archive/src/mods.rs`: mod scan (folder / zip / bare arc), `manifest.json` schema, overlay in `assets::find_all` + `manifest.rs`; tests `zip_dir_and_priority_overlay`, `bare_arc_mod_unpacks_to_virtual_paths`.
- `re6_archive/src/shaders.rs`: `Re6ShadersPlugin`, `HairParams::from_mat` (test `leon_hair_params_from_mrl`), claim/swap pattern; `src/shaders/re6_hair.wgsl`.
- Ghidra: `FUN_0058ad50` resource-set preloader (key `((kind<<16)|id)<<8|variant`, hash `DAT_018145c8` via `FUN_00e67750`); players kind 1 → `FUN_0054f150` costume table `0x01741df8` (19 × `(chara, costume, texSet, flags)`) → `uPlTex%02d%d0_%d`.
- Full record: PLAYER_MODS.md.

## Sweep 94 (2026-10-25) — render attachments, velocity verification, DLSS-NR Vulkan bridge

- `src/frame.rs`: depth/normal/motion-vector prepasses on every `Camera3d` (+`Msaa::Off`), Bevy TAA (`TAA=1`) and motion blur (`MOTION_BLUR`) wired, `MV_VIEW` velocity overlay, `NO_PREPASS=1` escape.
- Velocity verified in-engine: static view black, `AUTOMOVE` shows a camera-translation ramp in red and limb motion in green on Leon (skinned previous-joint palette).
- `src/bridge.rs`: `RE6_BRIDGE` logs raw Vulkan handles via wgpu `as_hal`; per-frame attachment publication from the `Render` sub-app. Observed `1280x720 depth=Depth32Float normal=Rgb10a2Unorm mvec=Rg16Float`.
- DLSS-NR: the Vulkan implicit layer (`libVkLayer_NV_dlssnr.so`, `VKLayer_DLSS5=1`) already injects into the viewer — vkCreateDevice wrap, `swapchain 1280x720 fmt=50`, `composition up`, shm attached; helper/NGX model is not running (`model_up=0 helper_state=5`). No app-side interop code required, and none is possible for extensions (wgpu-hal has no passthrough).
- Docs: `PLAYER_MODS.md` §7 rewritten with the layer layout, logs, contract and remaining steps.

## Sweep 95 (2026-10-25) — mod selection menu, profile, DLSS helper diagnosis

- **Menu (F8, `examples/play.rs`)**: `mod_menu` + `build_mod_items` + `spawn_mod_menu`; rows from
  `mods::registry()` every frame (vanilla body, `costumes_for(<character>)`, all mod stages);
  `MODS_MENU=1` opens on frame 1. Enter → `Profile::save` → "restart to apply".
- **`src/profile.rs`**: `Profile` (character/outfit/costume/stage/loadout) in `mods/profile.json`,
  atomic write, `Profile::manifest(slot)`; tests `profile_roundtrips_and_overrides_the_body`,
  `body_override_resolves_through_the_package_scan`.
- **`src/manifest.rs`**: `CharacterManifest::body_override` (virtual path via `assets::find_all`).
- **`parse_play_args`** returns `Option<String>`; explicit stage argument beats the profile.
- **DLSS-NR helper**: `doctor`/`setup` clean, `start` boots Proton then the helper dies before its
  banner (exit 1, silent, GUI PE32+), `helper_state=5 model_up=0`. Found: GE-Proton needs
  `STEAM_COMPAT_CLIENT_INSTALL_PATH` (`KeyError` otherwise); a directory `runner_path` fails as
  `exec: … Is a directory`. Documented in `PLAYER_MODS.md` §7.6 with next debug steps.
- Checks: lib 114 pass (1 ignored), play 91 pass, `git diff --check` clean, menu screenshot
  `/tmp/menu.png`, profile-stage run on s0101.

## Sweep 96 (2026-10-26) — mFilter layout, light-area blending, CPU auto-exposure → HDRFactor [STATIC ANALYSIS ONLY]

- **mFilter (0x650 bytes, light area +0x20)**, registered by `FUN_0057d8c0`: +4 mToneMap, +0x80 mBokeh,
  +0xe0 mBloom, +0x110 mColorCorrect, +0x2f0 mImagePlane, +0x330 mTVNoise, +0x360 mColorFog,
  +0x3d0 mShadow0, +0x490 mShadow1, +0x550 mLanternLight, +0x5a0 mActorLight, +0x5f0 mScareLight.
- **Area switch blend** (`FUN_00587840`, light-area manager update): per viewport (2) current/previous
  area; on change state 1→2, `FUN_0057a120(dst, from, to, t/duration)` lerps the whole filter block,
  timer += frame delta until `> duration` (`this+0x2890`, blend skipped if < 0.01) → state 3.
  Filter blocks at `this+0x2920 + area*0x650`. mLightHDR switch writes 8/.125, 4/.25, 2/.5, 1/1.
- **uToneMapFilter** (vtable `0x016e7a30`, props `FUN_00f874d0`, update slot 8 `FUN_00f87030`,
  bind slot 18 `0x00f62e10`): full algorithm in `SHADER_PIPELINE.md` "Exposure (CPU side)".
  Result: `CBHDRFactor.x = mMidGray · clamp(adapted 1/geomean, mMinLuminance, mMaxLuminance)`.
- `FUN_00e94a10` = mAdjustCurve eval (8 x-knots, 8 y; Hermite, clamp [0,1]).
- uBloomFilter props `FUN_00f858e0`: +0x60 mpRTBloom[0..2], +0x70 mBloomColor, +0x80 mBloomDispersion,
  +0x84 mBloomThrethold (sic), +0xc9 mConeFilter, +0xca mLegacy. Bloom shader math not yet decoded.
- s1200 tonemap (all areas identical): type 1, midGray .15, min .1, max 7, Bt/Dk sensitivity .05,
  CompressRange 1, identity curve. → native exposure range 0.015–1.05.
- **Viewer:** `TONEMAP_GAIN` removed. `stage_light::ToneMap` parses mToneMap; `scene::native_auto_exposure`
  builds a Bevy `AutoExposure` (+ compensation curve) and `play` puts it on an HDR camera with
  `AutoExposurePlugin`. `NO_AUTO_EXPOSURE=1` for A/B, `AE_MID_GRAY=x` key override. s1200 spawn frame 180 mean luma: AE 74.4, factor-1 73.4, AE_MID_GRAY=.6 124.9 (frame 3: 41.4, still adapting). Test `exposure_tests::native_exposure_matches_tonemap_filter`.

## Sweep 97 (2026-10-26) — face bank playback (idle blinks) + native colour correction [STATIC + VIEWER]

- **Symptom (user):** the viewer's Leon/Helena play the body idle clip but the **face is frozen** — no
  blinks, no jaw. Cause: `pl00xx.mod` head parts ship their own `motsoft/<head>FaA.lmt` face bank (one
  per head model), and the viewer never loaded or ticked it.
- **Native head table** at `BH6.exe 0x015c3c90..0x015c42xx`: `{path, DTI 0x018710e8}` pairs mapping a
  head part to exactly one `…FaA` bank (`pl0003`→`pl0000FaA`, `pl0103`→`pl0100FaA`, plus `_2`,
  `0193`, `0183`, `0173` variants). The viewer reproduces the pairing by rule (stem ends in `FaA`
  inside the head part's **own** `motsoft/`) instead of copying the table.
- **Viewer:** new `re6_archive/src/face.rs` — `FaceLayer` (one per head part, `prig.socket.is_none()`),
  plays the first non-empty block with `loop_frame >= 0` (else block 0), `pose_at` + `loop_frame`
  wrap at 30 fps, `usage`-1 local translations on joints 100–122 applied as the rig expects.
  `animate_player` → `animate_face` → `animate_chains` ordering so hair/necklace chains read posed
  face joints; `tick(0)` while `PAUSE` so blinking stops with the body. `FACE_BLOCK=<idx>`,
  `NO_FACE=1`. Blinks verified headless (eyelid joints 121/122: Leon y 7.65→7.39 at frames
  242–258 min 245 and 530–537 min 532; Helena 6.46→5.96 at 127–135 min 130, 531–536, 547–553,
  583–588 min 585): capture `CAP_FRAME=247` vs `200`.
  New `examples/probe_face_blink.rs`.
- **Not decoded (next face work):** the native **state → face-block** selector (idle/talk/damage/aim),
  face blend weights, and eye-look targets; `pl0100PeA.lmt`-style personal banks are loaded by the
  native game but nothing shows which system picks them.
- **Colour correction decoded** (`docs/shader_dumps/color_correct_ps.asm`): `out = [r g b 1]·M` with a
  **row-vector** 4×4 (offset in row 3) — `FUN_00f780f0(type, f, f2)` builds one corrector matrix
  (identity `DAT_017a69e0`), `FUN_00f80dd0` composes up to four enabled correctors as `M = M·C_i`.
  Ported maths (`stage_light::Corrector`): type 2 contrast `(c−.5)·2f+.5`, 3 the same on Y in luma
  space, 4 saturation toward equal-weight grey `0.33333` (**not** luma), 6 brightness (≤.5 toward
  black, >.5 toward white), 7 as 6 on Y, 10 levels `(c−lo)/(hi−lo)`. Y-space types wrap
  `RGB→YCbCr × M × YCbCr→RGB` using `DAT_017a6a20`/`DAT_017a6a60`. Shader order confirmed:
  matrix → `lerp` by `fColorCorrectColor.w` → per-channel `pow(fColorCorrectGamma)` → sRGB.
  Types 1, 5, 8, 9, 11–23 exist in the builder but **no shipped stage uses them** (s0101, s1200
  areas use only 2/3/4/6/7/10).
- **Viewer:** new `re6_archive/src/color_correct.rs` — per-view `ColorCorrectSettings` (composed `Mat4`
  + gamma/blend) extracted from the spawn area's `mColorCorrect`, fullscreen node after
  `Node3d::Tonemapping`, WGSL `shaders/re6_color_correct.wgsl`. `NO_RE6_COLOR_CORRECT=1`,
  `CC_BLEND=<0..1>`; mod-replaceable as shader feature `"color_correct"`. **Placeholders:**
  `mGamma`→`pow` (the uploader of constant `c10` was never found; approved 2026-10-26) and the native
  depth ramp (`CBColorCorrectFilter`) is not reproduced — the whole frame gets full strength.
  A/B: on/off differ everywhere (max 21/255 per channel); s1200 spawn area gamma .9, correctors
  2@.5 / 4@.45 / 10(levels 0..1) / 7@.5, so only the desaturation is visible.
- **Tests:** `color_correct::tests::settings_match_native_matrix` (GPU column-major packing vs native
  row-vector product); lib 120 passed/1 ignored, play example 91 passed.

## Sweep 98 (2026-10-25) — face-layer audit: verified blink, joint→region map, viewer default banks [VIEWER]

- **Report:** "Leon/Helena idle + blinking still not visible in the viewer." Audit found the face
  layer *is* wired and *does* blink — but the Sweep 97 verification was taken on the wrong frames,
  which is why the eyelids looked frozen. `play` updates at 60 Hz while face blocks run at 30 fps, so
  `CAP_FRAME=N` samples face frame `N/2`; Sweep 97 compared `CAP_FRAME=247` vs `200` (face frames 123
  vs 100) and only saw the jaw move. Leon's block-0 blinks land at `CAP_FRAME≈484–516` and
  `1060–1074`. Re-verified: update 476 = iris open, update 496 = both lids down
  (`CAP_FRAME=496 CAM_FREE=-125,10,-33,155 ./scripts/re6cap.sh`). No code defect in `face.rs`.
- **Correction:** an off-by-one in the Sweep 97 claim that usage-1 pose tracks must be layered on top
  of `pose_at`. Measured no-op: head-only face joints are **roots** of the part skeleton, so
  `pose_at`'s root branch already applies their usage-1 positions (an override pass produced
  0 differing pixels). `face.rs` stays as-is; the note is recorded in `ANIMATION_FORMAT.md` §4.4 so
  the "rigid-limb rule drops position tracks" comment is not mistaken for a face bug again.
- **New diagnostic `scripts/face_joint_sweep.sh <ids…>`:** translates one face joint 1.5 u downward
  (`FACE_POKE=<lmt_id>:<x>,<y>,<z>` in `FaceLayer::tick`, diagnostic env removed afterwards) and
  reports changed pixels per joint. Result on Leon's head at face frame 245: jaw/lips 100–108
  (16–315 px), cheeks 109/110 (85/685), lower lids 111/112 (132/328), brow ring 113–116/119/120
  (1–952), eyeballs 117/118 (196/101), upper lids 121/122 (56/258). Amplitude calibration: a 1.0 u
  downward lid translation closes the eye fully, the authored dip is 0.32 u (Leon) / 0.5–0.7 u
  (Helena) — an authored **partial** blink, played as-is. `examples/probe_face_rig.rs` (new) prints
  each face joint's skeleton index, bind local and the bind-space centroid/extent of the vertices it
  dominates, so rig questions are answered from the mesh instead of guessing.
- **Viewer default animation:** `examples/viewer.rs` only animated when banks were passed on the
  command line, otherwise it spawned a T-pose (header `— no animation`). With no bank arguments it
  now loads every `.lmt` in the model's own `<pkg>/soft/<x>/motsoft/` dir (`face::part_lmts`, the
  same rule the head face layer uses), so `viewer pl0000.mod` plays `pl0000PeA` clips by default.
  Explicit bank arguments keep priority; `LMT_BANK`/`LMT_BLOCK`/`FRAME` unchanged.
- **Face baseline for other models (documented rule, not a table):** every head part with its own
  joints gets a `FaceLayer` iff a `…FaA` bank exists beside it; parts without one are skipped with
  the existing `part …` log line, `NO_FACE=1` disables globally. `probe_all_lmts LIST=Fa` over
  `extracted_assets` finds exactly two face banks (`pl0000FaA`, `pl0100FaA`), so the other heads have
  no facial data extracted yet — the rule covers them the moment their packages are unpacked.
- **Tests:** lib 120 passed / 1 ignored; `cargo test --lib face` (3) unchanged.

## Sweep 99 (2026-10-25) — graphics-parity census: env-map cubes, specular masks, vertex AO [STATIC]

Corpus sweep of every extracted `.mrl` (**325 files, 2322 materials**) to find what the viewer still
drops, plus the texture-layout work that gates it. No new render paths were enabled in this sweep;
the numbers below are what the *next* feature rows must target.

- **Census method:** `tools/shader/mfx.py` + `mrl3.py` run over `extracted_assets/**/*.mrl`,
  counting `c3` texture-command slots by resolved MFX variable name and `c0` feature selections.
  Full table in [MATERIAL_FORMAT.md](MATERIAL_FORMAT.md) §3.
- **Biggest gap by slot count: `tEnvMap` (mfx `0x356`) + `FReflectCubeMap` — 971 slots (42% of all
  materials) are unbound**, so no surface reflects the environment at all. Every one of those
  textures is a cube map (`_CM_*` names, plus the shared `XfEnvCube` default). Two data-side
  blockers, both now documented:
  - `re6_archive/src/tex.rs` rejects layout `0x6000` with `unsupported tex layout flags: 0x6000009A`
    (that's what `probe_texinfo` prints for `s1200Scr/.../scr00/_CM_dresden_night-01.tex`).
    Layout preliminarily decoded in [TEXTURE_FORMAT.md](TEXTURE_FORMAT.md) §1: 0xF4-byte prelude
    ending in a 5-entry mip table + sentinel, then **N contiguous single-face BC1 chains**
    (`tx0013_CM.tex` = `0xF4 + 2×0x1020 = 8500` bytes; a one-surface file of the same shape is
    4372). The format byte is *not* at `(c>>8)&0xFF` for this layout — block-size math is.
  - The shared default cube is not extractable: `uSm1001/system/texture/XfEnvCube.rtex` is a
    **16-byte stub** (`ERR truncated: need 20, have 16`), so a `tEnvMap` feature needs a stage-local
    `_CM` texture or a neutral fallback.
- **Second gap: `tSpecularMap` (`_MM`, mfx `0x35a`) — 1210 slots**, of which only `FBRDFHair`
  materials bind it today; `FSpecularMap` 1191, and 1041 materials select `FSpecularDisable` (those
  must *not* get the map). The handle/`_MM`-fallback plumbing already exists in `Re6Hair`, so this
  is a generalization, not a new decode.
- **Third gap: `FDiffuseVertexColorOcclusion` — 1249 slots.** Multiplies baked AO into albedo in
  native; the viewer never uploads `Mesh::ATTRIBUTE_COLOR`, and MODEL_FORMAT's vertex-layout table
  still has two layouts with the comment ``prop tangent/color field not yet resolved``, so this one
  needs format work before any shader work.
- Also measured for ordering: `FFresnelSchlick` 1177 (hair WGSL only), `FUVTransformOffset` 991
  (`fUVTransform` never uploaded), `FTransparencyAlpha` 349, `FDiffuseConstant` 249.
- **Mod-parity rule restated in [PLAYER_MODS.md](PLAYER_MODS.md) §4.3** next-feature list, now
  ordered by these counts: every candidate is claimed from material data (feature hash) and ships as
  a replaceable weak-handle WGSL behind a `SHADER_FEATURES` row — no model names, no stage
  constants, so a later OpenShaders-style mod can swap the implementation instead of the engine
  having baked a look in.

## Sweep 100 (2026-10-26) — idle stop freeze, blink overlay, `spec_mask` + `env_map` [IMPLEMENTED]

- **Idle freeze after moving:** `examples/play.rs` `player_move` stop block only returned to idle
  for dash stops; walk/run stops held the stop clip's last frame forever. Now every stop waits for
  `stop_done && layer2_complete` (stop clip finished / looping / upper overlay done) and then enters
  `walk_to_wait_idle_pair` + `IDLE_PAIR_WEIGHT`. Verify: `CAP_FRAME=700 TRACE=1 AUTOMOVE_AT=2,0,1,5,0,0
  scripts/re6cap.sh` then `grep "gait " /tmp/re6cap.log` → phase 0x08 stop clip → phase 0x00 clip 0
  looping (AUTOMOVE_AT before ~2 s is ignored during spawn).
- **Blink:** native head class has no blink driver — `re6_sweep.py face` (PASS) pins it. Authored
  FaA lid dips are partial (≤0.62 u, `examples/probe_lid_scan.rs`); viewer adds an [INFERRED]
  overlay in `face.rs` (ANIMATION_FORMAT.md §4.4 "Blink overlay").
- **Cube textures:** layout `0x6000` decoded properly (TEXTURE_FORMAT.md §1; Sweep 99's prelude
  reading was wrong), new format `0x02` = RGBA16F. `tex.rs` test `parse_cube_maps`.
- **Shader features** `spec_mask`/`env_map` (`shaders/re6_surface.wgsl`, PLAYER_MODS.md §4.1,
  MATERIAL_FORMAT.md §3). s1200 CAP_FRAME=120 A/B vs both off: env only +17.95 mean px (wet tiles),
  spec only −6.84, both −1.99. Open: lightmap occlusion on env, `FReflectGlobalCubeMap`, XfEnvCube stub.

## Sweep 101 (2026-10-27) — UI engine baseline (front end, Mercenaries menus, HUD) [STATIC ANALYSIS ONLY]

- New `docs/UI_SYSTEM.md` is the record; this entry is the index. No viewer code changed.
- Id-unit UI system: `.mod` bones = UI parts, `rIdAnim` (`0x3B5C7FD3`) keyframe tracks
  (disp/pos/rot/scale/color/alpha/uv), parsed by existing `xfs.rs`. rGUI only for font/message.
- MT DTI scan (`scripts/ui_re/dti.py`) → 3372 classes; all `uId*` screens/HUD units with size,
  ctor, vtable, spawner (UI_SYSTEM.md §6 table, `spawners.json`).
- Front-end state machine decoded down to Merc launch (UI_SYSTEM.md §4): sGameMan fields
  +0x38/+0x40/+0x48/+0x50/+0xac/+0x87c/+0x3e50; StartUp30/31/32 = Merc top / stage / character.
- HUD builder `FUN_00a4b4c0` + variant selector `FUN_0054f9f0` → `Gadget00..04.arc`.
- Corrections: vt 0x01520f28 = sBioStorage; `FUN_00471e00` = stage-start path (→ `FUN_0046ee80`
  spawns uIdMerceUI/SurvivorsUI/PredatorUI/SiegeUI).
- Open (UI_SYSTEM.md §8): uIdMenu page→part/anim map (`0x009bfce0`), gmd text binding, main-menu
  labels 1/6/7, char/stage grid tables, HUD value binding, runtime confirmation trace.


## Sweep 102 (2026-10-27) — UI text model, GMD format, main menu decoded [STATIC ANALYSIS ONLY]

- New `docs/UI_TEXT_MODEL.md` is the record; this entry is the index. No viewer code changed.
- Text is a **pool of 0xa0-byte records**, not a mesh part: `FUN_0097d5e0(this, msgId, slot)` writes
  `{+0x08 msgId, +0x0a resolvedIndex}` at `*(int*)(this+0x214) + slot*0xa0` (bound
  `slot < *(uint*)(this+0x1f8)`); `FUN_0097c1e0(this, xyz, slot)` sets `rec+5 |= 1` and the position
  (`rec+0x20/24/28`). Pool belongs to `uIdCBase` (0x220, ctor 0x0097d330) → menu and HUD share it.
- `FUN_00f49510(msgId)` = id→index resolver (stride 0x30 table at `this+0x78`, count `+0x7c`,
  `entry & 0xfff`, miss → 0).
- **`.gmd` format solved**: 7 dwords (`'GMD\0'`, 0x00010202, lang, file hash, 0, count @0x14, 0) +
  `count` × u32 pool offsets (0xFFFFFFFF = unused) + NUL-separated UTF-8 pool; **id = index + 1**.
  mes_system 1643/2814, mes_file 4734/4748, mes_stage05 11799 ids. Markup `<COL RRGGBBAA>`,
  `<ICON BTN_A>`, `\r\n`. New tool `scripts/ui_re/gmd.py` (`--self` passes).
- Menu row = data: `FUN_009c0210(index, labelId, iconId, alt, state)` → `this + index*0x18 + 0x264`,
  ≤13 rows, state clamped 0/1/2, behind sId thunk `FUN_0055f260` (menu in `DAT_017cf478`).
- Main menu = page 0 with **8 rows**: `0x00a04f60` sets `+0x4c = 8`; `0x00a01e60` sets
  `state = (mask+0x50 bit i) ? 0 : 2`, label = `byte[0x01766e38+i]` (`00..07`), and row 6 is
  **Steam-gated** (`FUN_00528d90` = Steam running && logged on).
- `FUN_009b9240` = **cursor highlight effect** (table `0x0175c0c0`, pitch 5.1439, `rt009f_00..07`),
  gated by `DAT_0159be18[page] >= 0`; not a page→part map.
- uIdMenu slot map from cleanup `FUN_009c5110`: `+0x400+4k` (17 slots), `+0x4c4/4c8` cursor effects,
  `+0x4cc/4d0` uIdExtra child; asset life state `asset+0x10 & 7` ∈ {1,2} = alive.
- `FUN_00a01ee0` = **unlock-notification reveal ticker** (16-bit badge mask `+0x3d8`, timers
  `+0x3e0/+0x3e4`, table `0x00a020c0`), *not* the row→action map; `FUN_00a032a0` rebuilds the mask.
- **Front-end router = two static tables**: `cDemoStartUp::move 0x00d29050` maps state byte `+0x5`
  (0…0x5b) via `0x00d29354` onto 10 handlers `0x00d2932c`, then `DAT_017cf454+0x5c` via
  `0x00d293c0` onto {0xd290c5, 0xd29090, 0xd290fd, 0xd29153}.
- Open (UI_SYSTEM.md §8): row→action (0xd29176/0xd291b4/0xd292c6), uIdMenu page→bone/anim map
  (draw), per-screen label setters (StartUp01/02/30/31/32), `& 0xfff` id-space question, char/stage
  grids, HUD value binding, runtime confirmation trace.

## Sweep 103 (2026-10-27) — UI text pipeline closed: allocator, record layout, resource roots [STATIC ANALYSIS ONLY]

- `uIdCBase::SetMessageSource` `0x0097ca40` (method slot 18 of every Id class) is the whole text
  setup: stores the gmd source at `+0x208` (**pointer**, not a flag), `+0x1fc` = message count,
  `n = virtual slot 20`, `+0x1f8 = n`, allocates `n*0xa0+0x10` (count at `base-0x10`), constructs
  every 0xa0 record with `FUN_00d7d600`.
- `GetTextSlotCount` (slot 20): uIdMenu `0x009c2630` = **813**, uIdExtra `0x0098c730` = **188**,
  uIdCBase `0x00bd2e30` = 0.
- 0xa0 record fully mapped (ctor `FUN_00d7d600`, record vt `0x016ae184`): `+0x04` flags, `+0x08`
  msgId, `+0x0a` resolved index, `+0x0c` colour `0x00FFFFFF`, `+0x18` = 0x100 (8.8 scale), `+0x20`
  position A, `+0x30` position B, `+0x40` scale (1,1,1), `+0x50` 4×4 identity transform, `+0x90` byte.
- Per-class roots: slot 21 = `soft\…` root string, slot 19 = `data\id\…` root. uIdMenu:
  `soft\id\common\menu` (+0.4603, 29.5, −48.5, −41.0, then `effect\sdl\menu\menu_12`) and
  `data\id\jpn\menu360` (+**5.1439**, **5.1** = the cursor pitches). uIdExtra: `data\id\jpn\extra\extra360_dlc`
  and `soft\id\jpn\extra\extra` **or** `…\extra_dlc` when `sGameMan+0x48 > 2`.
- uIdMenu overrides only 9 of 24 method slots (0,4,5,8,15,17,19,20,21); slot 15 `0x009b8bf0` =
  ReleasePageAssets (`asset+0x10 &= ~0x2000`, call `asset->vtbl[0x3c]`, null slot).
- Correction to Sweep 102: 5-row list runs along **X** (20 / 34.76 / 45 / 55.24 / 65.47),
  y = −24.5159, z = −110.999; `FUN_009bb030` rewrites slots `0x226`/`0x227` 5× (last wins).
- uIdBase ctor: identity 4×4 at `+0x170` and `+0x1b0`, `+0x160 = 0x100`, `+0x204 = 1.0`.
- Open (UI_SYSTEM.md §8): per-screen text slot maps, `& 0xfff` id space (`this+0x78` runtime dump),
  row→action (`0x00d29176`/`0x00d291b4`/`0x00d292c6`), uIdMenu page→bone/anim map, char/stage grids,
  HUD value binding, runtime confirmation trace.

## Sweep 104 (2026-10-28) — Gunfire presentation: shell table, SE formats, viewer gunfire [STATIC + VIEWER]

- Shell ejection chain [C]: fire action init `0x00e4b9f0` (weapon motion 2, eject frame
  `action+0x1c`), update `FUN_00e49a90` → `FUN_00cc99b0` at the frame → `FUN_00afe740` (uCartridge).
  Param table `DAT_0180d0b0` is filled at runtime by `FUN_014c0fe0`; values recovered by emulating
  the initializer (unicorn). Details: `COMBAT_MECHANICS.md` "Gunfire presentation".
- Sound formats decoded: `.spc` (SPAC, MS-ADPCM) and `.srq` (SREQ) → new `docs/SOUND_FORMAT.md`,
  `re6_archive/src/sound.rs`, `examples/probe_se.rs`. Shot = request 0 + chained layers [INFERRED].
- Viewer: `examples/play_fx/gunfire.rs` (shot SE, muzzle flash/light/smoke at joint 101, casing
  `sm5900` from joint 102 at the table frame, camera-ray sparks + ricochet SE, camera kick).
- Negative results: shot SE is **not** an LMT event (player collection-1 events are foley); the
  `FUN_0050ae70` SE-request callers found so far are not the gun. `md006e.mod` in uWp1012 is the
  dropped magazine (reload), not a casing.
- Open: shot SE + `maz_00` EFL call site, EFL/EPV format, ammo/damage, quick-shot fire frame,
  material → `snd_mtrNN` mapping, weapon id → shell row for non-1012 weapons, native shell physics.
