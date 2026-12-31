# Ghidra gameplan: action 21 and the reported spin

## Objective
Determine what turns during the user's **stick-back + L3** move: the player character, the camera, both, or neither (with the visual impression coming from the back-step animation). Then explain why native action **21 (`pl_act_back`)** appears to be only a backward step in the Bevy viewer, where action 21 currently uses BhA82.

This is an investigation plan, not a claim that the spin mechanism is already known. Do not change viewer behavior until the native transform/animation path is supported by evidence.

## What is known

- Pad-coupled trace `traces/re6-trace-25-26_73_20-415-20261016-195905.timeline.txt` repeatedly correlates rear stick + L3 with action **21**, including from walking and from sprint-stop. The run had no action 9, 10, or 415. User reported the camera/character spin, but the log does not establish which transform moved.
- Static executable analysis found the req[21] store at `0x00ac4c8a` in `FUN_00ac1c00`: `mov byte [edi+0x19],1`, with EDI = `uPlIntel+0x480` and EBX = player. The surrounding conditions include a logical button mask, rear stick sector, and an action gate. See `PLAYER_CONTROLLER.md`, Sweep 73, “req[21] producer found”. This is the request-production site; validate the meaning of every condition in Ghidra before describing it as a particular physical button or aim state.
- `FUN_00a45ef0` is the generic action request function; `action_f58` in its trace is the previous action. The `21-src` trace probe is at the req[21] store, but currently uses `log: "changes"`, which can suppress repeated identical hits. Fix that before using it to count repetitions.
- The current `yaw=` fields in `scripts/sweeps.py` / `scripts/trace_timeline.py` use **unverified** player offsets `+0x60..+0x6c` as a quaternion. Do not treat those values as evidence until Ghidra validates the object layout and quaternion order. Cheat Engine's teleporter table is for an older build and is only a lead, not proof.
- The 19:59 user test showed `L-stick down + L3 → 21`; the reported spin's exact occurrence was not independently video-marked. The goal now is not another broad action-ID survey: it is to identify the native facing and camera transforms and measure their change during a repeatable 21 event.

## Plan

### 1. Confirm the Ghidra image and request path
1. Verify the Ghidra program is the same BH6 executable/build used for the current traces; confirm image base and that addresses such as `0x00ac4c8a` correspond to the expected bytes.
2. In Ghidra, inspect/decompile `FUN_00ac1c00` around `0x00ac46xx–0x00ac4dxx`. Trace the branch into `0x00ac4c8a` and identify the source/meaning of the stack locals: button masks `[esp+0x20]`, `[esp+0x24]`, stick angle `[esp+0x90]`, magnitude `[esp+0x50]`, and sector `[esp+0x30]`.
3. Follow the callers/helpers that fill those values. Specifically establish whether the relevant mask is held state, trigger edge, or remapped logical input; what `FUN_00a4a6a0(0)` actually tests; and whether the rear threshold is exactly 135° for the same config object. Keep these claims separate from the already observed correlation of L3 + rear stick with action 21.
4. Follow req[21] from the input block through the consumer/evaluator (`FUN_00ab5a30` / back-step path) into `FUN_00a45ef0`. Record the exact call chain and any other request or state writes in the same frame.

**Deliverable:** a short, cited control-flow chain from input-state construction → req[21] store → action 21 request, with unresolved semantics explicitly marked.

### 2. Identify the real player-facing transform (do not guess offsets)
1. Use Ghidra data types, xrefs, and reads/writes to identify the player object's transform/pose pointer and the exact world-facing yaw representation. Start from already understood player orientation/yaw code and transform conversion helpers, not the guessed `+0x60` quaternion.
2. Inspect known yaw-related routines (for example `FUN_00fa7f00` and existing yaw integration sites documented in `PLAYER_CONTROLLER.md`). Determine whether they operate on a player transform, motion-layer root, target angle, or another object. Follow the pointers until the backing field and units are clear.
3. Independently identify the camera's orientation/target state and its relation to player facing. Find which code updates it during locomotion/action 21; do not assume camera follows body yaw.
4. Validate candidate fields statically by finding at least one writer and one meaningful reader, and confirming their owner/object identity. Do not infer quaternion order or yaw formula from neighboring floats alone.

**Deliverable:** player-facing field (or transform path), camera-facing field/path, units/conversion, and cited writers/readers. If Ghidra cannot resolve one, state exactly what pointer/field remains unknown; do not add speculative trace fields.

### 3. Explain action 21's own behavior
1. Inspect action-table row 21 and its callback/evaluator, including `FUN_00ab76d0`, its init/update hooks, transition calls, flags, motion layer setup, and clip selection. Confirm which native clip/motion corresponds to action 21 rather than relying only on the viewer's BhA82 binding.
2. Follow every call from action 21 that can alter player yaw, motion/root orientation, camera target, or a turn/facing flag. Check for a secondary action request after 21 and for an event-driven turn not represented as a new action ID.
3. Inspect the native animation/root-motion data for the selected clip and any paired layers or directional variants. Determine whether a 180° turn is encoded in clip motion, applied by code, or absent from the native action.
4. Compare action 21 with action 10 and action 415 only where useful to identify a shared turn helper or a distinct camera/body path. Do not force those actions as the first test; forcing them would answer a different question.

**Deliverable:** one of (a) action 21 rotates the player, (b) action 21 rotates camera only, (c) both rotate, (d) neither—the reported effect needs another explanation, or (e) unresolved—with concrete code/data evidence.

### 4. Add the smallest trustworthy runtime confirmation
Do this only after Step 2 identifies valid fields.
1. Update the existing trace to log every execution of the `0x00ac4c8a` req[21] store, not just changed records; validate with `python3 scripts/re6_sweep.py --groups-only 21-src` and a mock trace test.
2. Add a minimal probe that records the verified player yaw and camera yaw at action 21 request, and at action 21 completion/next action. If the turn may occur during the action, probe the known update routine or use a narrow, bounded sampler during action 21; do not log arbitrary frame data for every character.
3. Keep the existing controller timeline. Use one quiet-area trial: gunshot marker, release aim, wait until ready/fire transitions have ended, then rear stick + one L3 tap; release and wait. Repeat only enough times to confirm repeatability. Note exactly which attempt visibly spins. Avoid the proposed 12-trial matrix for now; standing/walking/sprinting and A-button comparisons are secondary unless the static branch analysis makes them necessary.
4. Check event ordering and GDB timing; compare angle before, during, and after action 21, and compare camera independently. Treat the user's visual observation as a correlation, not a substitute for the transform measurements.

**Deliverable:** trace + interpretation with a measured yaw delta and identified object for each transform. If no turn occurs in the instrumented attempt, report the inconclusive run rather than forcing an explanation.

### 5. Update findings and decide viewer follow-up
- Record static analysis separately from runtime observations in `PLAYER_CONTROLLER.md` Sweep 73 and `AGENT_HANDOFF.md`; preserve log paths and exact function/address evidence.
- Only after native evidence, compare against viewer `BhA82` root-motion measurement and action-21 binding. If viewer is missing a native facing/camera update or the wrong clip, present the evidence and proposed behavior to the developer before changing viewer code.
- Do not use Cheat Engine for this pass unless Ghidra cannot locate the transform/input field. The request producer is already known, and the current high-value task is validating object semantics and the turn path.

## Stop conditions / guardrails
- Stop and report if the Ghidra database is for a different executable or address mapping.
- Do not call `FUN_00a4a6a0(0)` an aim test without verifying its implementation.
- Do not call `[esp+0x24]` an L3 press edge until source and mask semantics are traced.
- Do not trust `+0x60..+0x6c` quaternion values until the player transform owner/layout is proven.
- Do not infer a player turn from camera motion, clip name, or action 21 alone.
- No viewer changes until the native player/camera/animation path is evidenced.

## Status: CLOSED (2026-10-16)
Answer: (c) both turn, but not because of action 21. The spin is walk (action 4) turn-around substates + a camera swing; action 21 itself does not turn. See PLAYER_CONTROLLER.md Sweep 73 "Runtime result".
