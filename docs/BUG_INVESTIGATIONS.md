# Error / bug investigations

Compact evidence log for reproducible viewer or tool bugs. For each case record source (native game/viewer/tool), exact repro + environment, observed result, evidence vs hypothesis, and next action. Keep unresolved causes explicit; link technical findings to their authoritative spec.

## BI-001 — Sprint-start replay (viewer repro; native report unlocalized)

- **Report:** BhB 18 sprint/dash start or BhA 54 run start reportedly replayed at frame 0; original report did not establish native game vs viewer.
- **Known:** BhB 18 / BhA 54 are distinct one-shot assets; BhA 78 is a loop. The viewer starts from idle/start phases with BhA 54 → BhA 78, or switches directly to BhA 78 from walk/run loops at carried phase; sprint release now follows BhA 80 mode 0x17, phase-0x11 mode-9 directional stop pair (68/70 with upper siblings 69/71) at the carried raw cursor, then the mode-0 six-sector idle pair. BhA clip lengths (68/70=46 frames, idle 0/2=181-frame loops) match the captured frame-45 stop exit and persistent idle; BhB clips are longer/one-shot, so Bank A is strongly inferred, though the resolver return is not directly captured. Ghidra now clarifies that native action-8 phase 0xf initially selects mode 0x11 from run-start table `0x176c378` (forward row 2 run entries 54/60, with final bank resolution untraced), then selects dash mode 0x12 / table `0x176c5b8` after the motion-state completion bit. While waiting, `FUN_00a5ce50(0x11)` uses each layer's current frame (`+0xff` lower, `+0x19f` upper) as the start-frame argument; that branch does not statically show a frame-0 restart. Native phase 0x11 also has a separate sprint re-entry path during stop: intent 0x10 requests mode 0x11 again. Viewer now permits neutral release during phase 0xf and models the observed phase-0x11 stop pair; sprint re-press during phase 0x11 remains unmodeled.
- **Trace update:** `TRACE=1` now logs requested gait, intent, phase before→after, source bank/row, current clip/cursor, and `then`; low-posture forced resets are labeled.
- **Repro:** `FIXED_DT=1 AUTOMOVE=0,1 AUTOSPRINT=1 TRACE=1 CAP_FRAME=180 scripts/re6cap.sh /tmp/re6-sprint-trace.png s1200` (headless Xvfb/lavapipe; fixed 1/60 step). Inspect `/tmp/re6cap.log` for cursor restarts, phase changes, and handoffs. **This tests the viewer only.**
- **Validation (2026-10-14):** targeted `rustfmt --check --edition 2024 examples/play.rs` passed; `cargo test --release --features viewer --example play` passed 47/47. Release build succeeded with a dead-code warning for `mapped_player_evaluator_step` (`examples/play.rs:5132`). Workspace-wide `cargo fmt --all -- --check` was blocked by existing formatting diffs in unrelated files; it changed nothing.
- **Run (2026-10-14):** deterministic held-sprint Xvfb capture completed at update 180; `/tmp/re6-sprint-trace.png`, trace `/tmp/re6cap.log`. BhB 18 had one `phase 0x00->0x0f` entry at cursor 0, advanced monotonically through cursor 19, then handed off once (`phase 0x0f->0x10`) to BhA 78. No frame-0 re-entry was observed.
- **Startup image series (2026-10-15):** separate headless captures at updates 5, 9, 13, 17, 20, 24 are collated in `/tmp/re6-sprint-start-contact.png` (individual captures `/tmp/re6-sprint-frame-{5,9,13,17,20,24}.png`). Overlays show clip 18 frames 5/10/16 followed by clip 78 frames 1/5/10. This confirms the expected single start→loop handoff and visible pose evolution, not a repeat; the independent screenshots are not a continuous trajectory.
- **Input-pulse retry (2026-10-15):** Xvfb window `RE6 — s1200`, Shift was pulsed/re-pressed during the run-up; `/tmp/re6-sprint-reentry-retry.png`, trace `/tmp/re6-sprint-reentry-retry.log`. The trace showed one `phase 0x07->0x0f` start (B18), one `0x0f->0x10` handoff (A78), and no entry to phase `0x11` stop, so it did not exercise sprint re-entry during stop or reproduce a repeat.
- **Frame-level debug verified (2026-10-15):** `HAND_TRACE=1` logs final, post-transform-propagation left/right wrist positions (bone 13/8) as player-root-local XYZ centimeters on sprint start/loop/stop phases, with phase, clip cursor, upper overlay, and fade. `HAND_TRACE=1 AUTOMOVE=0,1 AUTOSPRINT=1 CAP_FRAME=180 scripts/re6cap.sh /tmp/re6-hand-trace.png s1200` saved `/tmp/re6-hand-trace.png`; `/tmp/re6cap.log` contains 240 samples: 16 B18 start updates and 224 A78 loop updates, with one B18 frame-0 entry and one handoff, no restart. The screenshot is at update 180; `auto_shot` exits 60 updates later, so trace continues through update 240.
- **Follow-up static audit (2026-10-15):** `PYTHONPATH=scripts python3` via `pyghidra_mcp.MCPClient` decompiled `/BH6.exe` functions `FUN_00a68e30`, `FUN_00a57580`, `FUN_00a49ad0`, `FUN_00a5c6d0`, `FUN_00a5ce50`, `FUN_00a4a420`, `FUN_0062f120`, `FUN_00facf00`, and `FUN_00fa8170`; `/tmp/re6-locomotion-start-audit.log`. `0x00ab0e30` returned no decompiled function. Native release during phase 0xf can select stop mode 0x17 / phase 0x11; renewed sprint in phase 0x11 requests mode 0x11 again. This is a plausible input-sensitive replay, not proof of the reported trigger. The MCP Ghidra-hosted `re6_locomotion_start_audit.py` was only syntax-checked (CPython); it has not been run in Script Manager.
- **Offline asset probes:** `probe_layers` confirmed BhB18/19 are 20-frame blocks; BhB19 wrist tracks (bones 8/13) rotate up to 105°/146° from frame 0. Bank-A run-start upper blocks BhA55/61 have maxima 60°/119° and 54°/121°; BhA79 (sprint loop) reaches 153°/179°. These are angular maxima, not temporal trajectories.
- `probe_arms` compares per-axis FK wrist envelopes over full clips, not time order. For the exact forward run-start entries 54/60 in `pl0000BhA.lmt`, FK range is L `(7,21,49)` / `(9,21,49)` cm and R `(22,31,70)` cm for each; BhA78 loop is L `(53,49,76)` / R `(51,45,69)`. In `pl0000BhB.lmt`, BhB18/19 start is L `(29,70,52)` / R `(64,72,79)`; BhB54 is L `(117,99,58)` / R `(128,91,67)`; BhB60 is L `(47,54,78)` / R `(55,48,65)`; BhB78 is L `(43,81,45)` / R `(68,94,89)`. On these clips, viewer hand-IK changes are only 0.3–0.5 cm mean and at most 1.4 cm (BhB54), far smaller than the FK envelopes, so IK is not a plausible cause of the large swings. Asset motion is substantial and bank-dependent; neither probe establishes a forward/back snap sequence or the active native bank. Per-frame wrist-path comparison remains pending.
- **Result/status:** continuous held sprint still does not reproduce the reported replay. The native state machine has a concrete release/re-press re-entry route; if input was continuously held, the static branch is not the explanation and the authored start/upper-overlay motion remains a candidate. Original native/viewer source and exact input sequence remain unlocalized; do not change locomotion semantics until the trigger is traced.

## New-entry minimum

`ID / symptom / source | exact repro + build/environment | result | evidence vs hypothesis | status + next action`.

## run_trace.sh silently defaulted to sweep 25-26 (FIXED 2026-10-16)

- **Observed:** runs at 17:12 and 18:28 meant for Sweep 73 / the stick-down+L3 test logged `"sweeps":["25-26"]` (header of `/tmp/re6-trace-latest.jsonl`). Infra was healthy (`trace_ended` exit 0); the wrong probes were armed.
- **Cause:** `scripts/run_trace.sh` did `set -- 25-26` when launched with no arguments; the shared `/tmp/re6-trace-latest.jsonl` was also truncated on every launch, so earlier logs were lost.
- **Fix:** no args → trace ALL sweeps that have a trace block, announced on screen; per-run log `/tmp/re6-trace-<keys>-<stamp>.jsonl` with `latest` symlinks; auto-copy to `traces/`. Repro of old bug: `bash scripts/run_trace.sh` (now traces all sweeps). Evidence copy of the 18:30 run: `traces/2026-10-16-1830-slide-turn-415-incidental.jsonl`.

## BI-002 — Stick drift / prone get-up direction (viewer; partial)

- **Report:** user reports noticeable stick drift and incohesive get-up transitions; requested re-use of existing `slide-flip-anim` logs and explicitly noted camera movement is unavoidable.
- **Evidence:** `FUN_00d9bec0` clamps stick axes and zeros angle/power at ≤0.3; `cfg+0x154=0.4` is the separate minimum active-power gate, and `cfg+0x64=0.7` is run threshold. The six action447 trials in `traces/re6-trace-slide-flip-anim-20261018-150749.*` split 3 sprint/3 no-sprint and show three direction-dependent L0/L1/L2/L3 clip tuples with equal L1/L3 weights. `FUN_00a5d7e0` provides matching 90° interpolation geometry but is not directly xref'd from action447.
- **Viewer change:** `re6_archive/examples/play.rs` applies a .4 activation threshold to both sticks and chooses/updates four action447 rows using current camera-transformed wish and actor-relative direction; phase is preserved on sector changes. Three rows are trace-backed; positive-rear `(320,324)` is inferred from BhB block68/69's authored +180° root yaw, not runtime-captured.
- **Limit / next:** pad logger `dir=neutral` means each component is under 0.5, not that the physical stick is calibrated at center; recorded neutral-labeled vectors reach magnitude .67. The six trials suffice for observed animations; if drift remains after this viewer change, capture a short stationary pad sample and calibrate separately. A positive-rear animation capture is optional confirmation only. No camera-still instruction is needed. `cargo test --example play` passes 58/58 and `git diff --check` passes; full native parity is still unverified.
- **Follow-up 2026-10-18i (get-up root yaw / rear sprint) [PARTIAL]:** user reported ice-skating on right get-ups, no-sprint rear get-up running back, and sprint+rear get-up not walking back. Root causes: (1) 447 never set `turn_root_motion`, so authored row yaw (rear 326 ≈ -180°, side ±90°) was dropped while the clip-entry-frame translation still played → sideways slide. Native actor yaw 87.8 → -91.8 over L0 frames 4.6–33.8 at trace t102.86, with `stick_4e98` staying ≈ -180° throughout (rows follow the entry frame, not the turning actor). (2) `FUN_00ac1c00` tail (`0xac7f9b`): with dash held (`uVar15`), `FUN_00a4a900()`, bit 8 clear-check, `FUN_00a4a6a0(0)==0` and rear sector `iStack_350==2`, `+0x4e78 &= 0xfffffff9` → get-up selects 446 and req[21] walks back (trace t109.954: 4e78 = 0x4009). req[8] dash also excludes sector 2 (`0xac4c0e`), so dash+rear leaves 411 via 446 not 418. (3) Bit 2 uses rescaled run power `clamp((p - cfg+0x154)/(0.95 - cfg+0x154))` ≥ cfg+0x64 (`0xac4518`, also the prone roll gate `0xac5da5`), i.e. raw ≈ .785, not raw .7.
- **Viewer fix (`re6_archive/examples/play.rs`):** 447 start sets `turn_root_motion` + entry heading; full authored yaw applied (like rolls/415); translation rotated by entry heading; row updates use stick angle relative to the entry heading; dash/rear clears 4e78 bits 1/2 (same partial gate as req[21]: FUN_00a4a900 / bit 8 / FUN_00a4a6a0 unmodelled); `BodyInput.dash` excludes raw rear stick; new `run_power()` feeds 4e78 bit 2, locomotion gait bit, and `prone_locomotion_request`. Headless checks (re6cap): rear 429→447 turns yaw -104.6 → -284.5 (180°) then moves backward; right 428→447 turns -90° and moves along the new facing; sprint+rear 428→446→21 walk-back (A82) without turning. `cargo test --example play` 58/58, `git diff --check` clean. Native 446→1→21 idle step is collapsed (viewer goes 446→21 directly).

## BI-003 — Viewer stuck in prone after aim release (viewer; FIXED 2026-10-19 — gamepad LT resting noise held Aim)

- **Report (2026-10-18):** in the viewer, the character sometimes stays prone after aim is released and only gets up after aim is pressed again. Long-standing; first reported alongside the 413 forward dive work.
- **Native reference:** release before/inside the dive/slide bit31 window → get-up at the window; release after → clip end → `FUN_00ab6650` get-up; in 427 aim release → `FUN_00a5ae10` get-up (PLAYER_CONTROLLER.md "Forward aim dive 413 — 2026-10-18k").
- **Next:** by user direction, no viewer code search yet. First get a clean native trace of the same inputs (release timings around the windows, and in 427/428 prone move/rolls), then compare with a viewer `TRACE=1` repro.
- **Native trace 2026-10-18 205104 (`traces/re6-trace-side-dive-20261018-205104`):** native never stays prone after release. 413 released early → get-up at frame ~48-50 (446, or 447 if the stick is held at run power); 427→428 crawl, release → 447 within 50 ms; 431 side roll, release at frame ~26 → 446 at frame 48.1 (roll event31 window, not clip end 103). Rolls 430-432 share `FUN_00ab2f70` (event31 && !req[34] && `FUN_00a4a9e0(1)` → `FUN_00a5ae10`; else bit28 → `FUN_00a49050`).
- **Viewer fix (2026-10-18l):** 431/432 now exit on aim release at clip bit31 [48,51) / [85,103) (`prone_roll_event31`) instead of waiting for clip end; headless 413→427→431, release → 446 at frame 48.8. 430 (BhB 32) / 429 (BhB 34) have no bit31 and still exit at clip end (native-consistent).
- **Still open:** the reported "stays prone until aim is pressed again" was not reproduced headless; the long roll wait was the only native mismatch found. If it recurs, note the action shown in the HUD (427/428/429-433) and the input just before release.
- **Live recurrence 2026-10-19:** user reported stuck prone while viewer open. Read-only screenshot showed `action 427`, L0 idle clip 164, upper 165, frame 66/81, stick 0. Code path `body_action_step(427, aim=false)` immediately returns get-up; existing test asserts this. At observation, raw Linux LT/RT axis values were both 0 and X11 mouse buttons were up, but viewer's internal `aim_held` is not shown, so root cause is not established. Added `aim {}` to HUD so after restarting viewer we can distinguish stuck input state from evaluator/transition failure. Do not add unconditional forced get-up until that flag is checked.
- **Root cause (2026-10-19, live gdb on running viewer):** stuck in 427 for 28.5 s with `body_action`/`manager.current` both `Some(427)` (in sync), `grounded` true, stick 0, but `aim_held = true`. At `combat_input` the mouse pressed-set was empty; `left_raw` (`GamepadButton::LeftTrigger2`) = **0.0087977 = 9/1023** vs `trigger_threshold` **2/255 = 0.0078431** → `aim_down` true every frame. The evaluator was correct (native also holds 427/428 while Aim bit 0x400 is set); the input was wrong. Native ≥2/255 is a rule on XInput u8 bytes that rest at 0; the Linux/gilrs trigger is 10-bit and idles/drifts around ~2.2/255, so the occasional "random" get-ups were the noise dipping below threshold. Confirmed: unplugging the pad → immediate get-up.
- **Fix:** `examples/play.rs` `TRIGGER_NOISE_FLOOR = 0.04` (viewer-only, not native): `combat_input` zeroes trigger readings below it before the native ≥2/255 digital test and 0.30/0.95 analog curve; the pad-macro `live_trigger` cancel uses the same floor. `PAD_TRACE` logging stays raw.
- **Unrelated mismatch noted:** 435→427 (`examples/play.rs` `switch_upper(None, 1.0)`) drops layer-2 165, while native (trace 20261018-133632) keeps L0/L2 0xa4/0xa5 running and only releases layer 4.

## BI-004 — Right-stick camera jitter, worst while walking (viewer; fix applied 2026-10-18n — confirm in play)

- **Report (2026-10-18):** turning the camera with the right stick is jittery in the viewer, especially while walking.
- **Native reference [STATIC ANALYSIS ONLY]:** `FUN_00615c40` integrates the look stick once per frame as a plain rate × dt × stick (no acceleration found): elevation += `table[DAT_0186e23c+0xd88+speed*4]`·dt·y, yaw −= `table[+0xdb4+speed*4]`·dt·x·child+0x348, after `FUN_00abc8d0` shaping (0.3 dead zones, invert options). The QFPS output then passes through the manager smoother `FUN_00600c50` (ported as `smooth_camera`; it was blending in the player-yaw frame, the cause below).
- **Viewer today:** `camera_input` uses `stick_cam_rate` 2.5 rad/s × `delta_secs` after `deadzone_stick`; `follow_camera` evaluates the entry at `cam.pitch`/`cam.yaw` (lie types use body yaw), then `smooth_camera` relative to `pl.yaw`, then the collision ray. Unverified suspects (do not fix without the trace): body yaw stepping under the smoother frame while walking, the collision ray toggling, frame-time spikes vs the 60 fps-frame smoother rate.
- **Trace staged:** `scripts/run_trace.sh camera-jitter` (probes: `FUN_00615c40` entry, QFPS blend `0x00625099`, smoother `0x00600c50`, per-frame player+view `0x00AC28F2`; pad log now has raw `axis` events). Viewer side: `CAM_TRACE=1` prints `look_trace` (dt, raw/shaped stick, cam yaw/pitch) and `cam_trace … t dt` per frame.
- **Trace result (2026-10-18n, `traces/re6-trace-camera-jitter-20261018-231541`, ~18 fps under GDB, look dt ≈3.4–3.8 frames):**
  - **Cause:** the native smoother `FUN_00600c50` works relative to the player's root *position only*. Replaying the trace: translation-only frame 98.8% of steps within 0.05 cm (median 0.0002 cm; outliers at LT transitions) vs p90 6.2 cm / max 51 cm with root yaw; the old get-up trace gives 99.9% vs 86.1%. The viewer smoothed in the body-yaw frame, so every body-turn step while walking dragged/snapped the lagged camera. Native view yaw while walking+panning steps an even 2.4–3.1°/frame.
  - **Rates:** free look yaw 0.0499 rad per 60 fps frame at full stick (3.0 rad/s, call site `0x00622f3e`, actions 1/4/35); while aiming (call site `0x00622c85`, actions 33/34) exactly half (0.025). Walking does not change the rate (action 4 ratio 0.97). Elevation 0.0396 per frame per unit of a [-1, 1] fraction (clamped). Shaping per axis ≈ (|v| − .3)/.7 (bins .4/.5/.6/.7/.9 → .12/.26/.38/.52/.83).
  - **Viewer fix (`re6_archive/examples/play.rs`):** `smooth_camera(pose, Quat::IDENTITY, …)`; `look_stick_shape` (.3 per-axis rescale); `stick_cam_rate` 3.0, ×0.5 while `aim_held`; pitch rate `LOOK_ELEVATION_RATE` (0.0396·60) × the mid→up/down pitch span. Headless: body turning 4°/frame under a still camera leaves the view at 0.00°/frame; pan steps an even 2.86–2.9°/frame.
  - **Not checked:** real frame-time spikes (headless is fixed 1/60) and the collision ray. If jitter remains in play, record `CAM_TRACE=1 cargo run --release --example play 2> /tmp/viewer-cam.log` while walking + panning.

## BI-005 — Prone turning: legs glide (viewer; fix applied 2026-10-18p — confirm in play)

- **Report:** turning while prone, the viewer's legs slide; native plays a leg turn animation.
- **Viewer today:** `examples/play.rs` (after the locomotion yaw tail) rotates `pl.yaw` toward the camera yaw at `AIM_TRACK_RATE` for every prone action except rolls, with no clip change.
- **Native facts so far:** 20 existing traces have 427/428 frames, but the actor yaw never changes in any of them, because no one turned while prone. Rows 429–432 are `lying_down_weapon_ready_turn` (the viewer uses them as rolls). Rows 461–465 are also `..._turn` (`FUN_00ab3af0`; the viewer only wires their completion routes, without clips or triggers). The 427/428 evaluators (`FUN_00ac19c0`/`FUN_00ac1a90`) do not decide turning. Turning happens in the request dispatcher `FUN_00ac0070` or the pose maintenance `FUN_00a45da0`/`FUN_00a57ae0` (not yet read).
- **Trace staged:** `scripts/run_trace.sh prone-turn`. It logs play_motion, requests, and per-frame L0–L5 layer id/weight/frame. Layer offsets assume a stride of 0x140 from L0 id `0x3b4`; this is inferred, so check that `l0_id` matches the play_motion layer-0 motion before relying on the others.
- **Traced 2026-10-18p** (`traces/re6-trace-prone-turn-20261019-000912`): the action stays 427. Only layer 0 swaps, to 0xbc (yaw decreasing, right) or 0xba (yaw increasing, left), blend 10, caller `0x00a458d1` (`FUN_00a45890`, vt+0x200 play_motion). It goes back to 0xa4 with blend 10 when `+0x4e78` bit 0x20000 (right stick active) clears. Layer 2 keeps the 0xa5 aim torso. The turn-clip frame advances 0.6 frames per degree turned, not with time; the clips are 56-frame loops. The body follows at about the camera rate with a 5–9° lag that is never re-centred. Row 433 is an idle fidget, not a turn. `cam_yaw +0x4e9c` is in degrees.
- **Fix:** `examples/play.rs` `prone_turn_step` (6° lag band, `AIM_TRACK_RATE` cap), `prone_turn_clip`, `update_prone_turn` (L0 swap with blend 10, rate = |Δ°|·0.6/df). Test `prone_turn_follows_camera_with_lag_band_and_turn_clips`. Headless run: 164 → 188 (right) → 164 → 186 (left) → 164, 0.86 frames per 1.43°.
- **Not matched:** the exact native start rule (0.2–0.66 s delay, no clean threshold found); the post-stop coast of about 2 frames. The 0xba/0xbc swap under the mirrored stance `+0x2f21` is assumed, not traced. Prone turning during crawl (428) still uses the old yaw tracking. **Follow-up 2026-11-09:** the residual-vs-input gate mismatch, and why this model is worst with a mouse, is BI-028.

## BI-006 — Shoulder swap reverses weapon bore (viewer; fix applied 2026-10-19)

- **Report:** shoulder swap made the barrel face back toward the player/camera for multiple weapons.
- **Cause:** `sync_weapon_hand` mirrored the right-hand mount placement with the same local-X reflection used for the body. Asset bounds show weapon bore/length is primarily local X (1012 extent 23.49 cm; 1020 extent 75.31 cm), so reflecting local X reversed the barrel.
- **Fix:** in `re6_archive/examples/play.rs`, keep the body X reflection but mirror the weapon across local Y (`diag(1,-1,1)`) when calculating the counterpart-hand bind placement. This keeps the compound transform proper and preserves the local-X bore direction. Native left-hand attachment data is still not decoded; this remains the viewer's approximation.
- **Headless verification:** `MIRROR=1 AUTOAIM=1 CAM_FREE=0,120,260 CAP_FRAME=120 scripts/re6cap.sh /tmp/mirror-fixed-rear.png s1200` (1012 pistol) and the same command with `WEAPONS=1020` (shotgun). Both shots show the bore aligned forward with the mirrored pose, rather than reversed toward the player. Release build passed; `cargo test --release --features viewer --example play` passed 61/61; `git diff --check -- re6_archive/examples/play.rs BUG_INVESTIGATIONS.md` was clean.

## BI-007 — Mirrored grip hand/thumb intersects weapon (viewer; fix applied 2026-10-19; follow-up BI-009)

- **Report:** after shoulder swap, Leon’s mirrored pose looked horizontally flipped and his thumb penetrated the gun.
- **Cause:** the procedural support/finger-grip path was disabled for `stance_2f21`, and its normal-side assumptions always treated physical left as support. In mirrored stance the left hand is the weapon hand and the right is support, so the mesh-aware clearance solver never corrected the mirrored grip.
- **Fix:** `re6_archive/examples/play.rs::grip_hand_roles(weapon_left)` chooses weapon/support hands and grip zones from the active weapon side; the procedural anchor and finger solver now run for mirrored poses. The body still reflects on X, while the weapon mount reflects on its local Y axis so the local-X bore remains forward. This is a viewer-side approximation; native left-hand mount/finger pose tables are not yet decoded.
- **Verification:** `CHAR_ID=0 WEAPONS=1020 MIRROR=1 AUTOAIM=1 CAM_FREE=0,30,70 CAM_AT=weapon GRIP_TRACE=1 CAP_FRAME=120 scripts/re6cap.sh /tmp/leon-mirrored-shotgun-grip.png s1200`. Mirrored thumb chain 9 improved from animated clearance −0.52 cm to −0.06 cm; screenshot shows the support hand under the fore-end and weapon hand at the grip. Pistol and normal-side screenshots are also in `/tmp`; visual confirmation in the interactive viewer remains useful.

## BI-008 — Urban Chaos static scene props absent (viewer; fixed; collision controller partial; follow-up BI-010)

- **Report:** the Mercenaries city-street map looked sparse and was thought to lack proper collision.
- **Cause:** the viewer rendered all 48 world-space scenery `.mod` files but skipped the base `.lot` `cSetInfoInsModel` placements; collision SBCs were already loaded.
- **Fix:** `re6_archive/examples/play.rs::setup` now instantiates layout models at `mPosition`/`mScale` with native `mOrder` rotation, builds bind-pose joints, and caches assets. `re6_archive/src/lot.rs` now reads `mOrder`. `re6_archive/src/model.rs` adds observed SNORM position layouts `0xCBF6C01A` and `0xA013501E` (sm1127 decoded bounds match header AABB); `re6_archive/examples/probe_scenery.rs` prints layout/stride on decode errors.
- **Verification:** `CHAR_ID=1 CAP_FRAME=120 scripts/re6cap.sh /tmp/s1202-complete-static.png s1202` logged 48 scenery models/157,055 tris plus 94 placements, 416 mesh instances, 17 unique models. `SHOW_COL=1` capture `/tmp/s1202-collision-overlay.png` shows h_scr geometry aligned with the street; `probe_spawns s1202` puts all eight starts within 0.11 cm of the h_scr floor. The map-title match is content-based (Urban Chaos ↔ s1202) rather than a decoded title-table mapping. Player wall/ground behavior remains simplified and needs interactive testing; Soft gameplay props/wave logic are not fully drawn/implemented.

## BI-009 — Shoulder swap bends weapon thumb backward (viewer; FIXED 2026-10-19i)

- **Report:** after BI-007, swapping shoulders bent Leon's thumb violently backward, fighting the dynamic grip.
- **Cause:** mirrored stance requests hand shapes `(0,13)`/`(1,12)` which the library lacked → both hands relaxed; grip solver curled the weapon (left) thumb about the hand-tuned left-thumb `-axis` hinge, which is not the reflection of the right-thumb hinge. Palm knuckles were also filtered with `is_left(c)`.
- **Fix:** `play.rs` `mirror_hand_shapes`, `mirror_finger_hinges` → `finger_hinges_mirrored`, palm filter by `support_hand`. See AGENT_HANDOFF Session 2026-10-19i.
- **Verification:** `GRIP_TRACE=1` mirrored weapon thumb (40) θ/clearance equal unmirrored (24): [0.338, 0, −0.30] / −0.14; mirrored-camera flipped captures match (shotgun 1020, pistol 1010).

## BI-010 — Urban Chaos (s1202) missing walls / irregular collision (viewer; FIXED 2026-10-19i)

- **Report:** walls/geometry missing, collision broken; suspected s1202 is a cutscene variant.
- **Finding:** s1202 is the playable map (no Demo/Stq; Soft FSM/enemy sets/bonuses; 8 starts). 327 material slots were hidden because textures named `s0023_BM-wall05` (infix role tag) did not match the `_BM` suffix test; collision was correct but blocked invisible facades.
- **Fix:** `re6_archive/src/mrl.rs::TexRef::has_suffix` accepts `_BM-` infix; `scene.rs` uses `_NUKI` as albedo fallback. Hidden slots 327 → 16. Test `mrl::tests::stage_library_infix_roles`.
- **Verification:** `CAM_FREE=-3000,2500,3000 CAP_FRAME=60 scripts/re6cap.sh /tmp/u3b.png s1202`; `grep -c "no _BM" /tmp/re6cap.log` → 16.

## BI-011 — Cover support-hand thumb bends backward (viewer; FIXED 2026-10-19j)

- **Report:** in cover, the thumb looks wrong with the opposite shoulder viewed.
- **Cause:** support hand ~70 cm off the weapon kept grip `want` 1.0; `DistanceField::sample` saturates at 2.5 cm so `reach` ≤ 2.5 < near (6 cm) always → solver curled the thumb to θ≈1.2 rad. Both stances; seen on the opposite shoulder because that hand faces the camera.
- **Fix:** `re6_archive/src/grip.rs` `band()`; `grip_inner` ignores saturated clearances; fading out holds last target.
- **Verification:** support thumb decays to weight 0 in both stances (`/tmp/hzg2.png`); normal aim grip trace unchanged.

## BI-012 — New cover/slide body actions dropped after one frame (viewer; FIXED 2026-10-19j)

- **Symptom:** 99 (edge aim) started then run/walk locomotion played instead.
- **Cause:** `src/combat.rs` `is_player_evaluator_body_action` did not list 96–105 / 129 / 138 / 453, so the manager sync cleared `body_action`.
- **Fix:** list extended (`91..=105 | 129 | 138 | 453`); `COVER_TRACE=1` prints `dropped`; unit test asserts membership.

## BI-013 — Low-cover peek only allows vertical aim (viewer; FIX APPLIED, awaiting user retest)

- **Report:** while peeking from low cover, user can aim up/down but horizontal aiming does not work; holding the peek direction can also cycle the character in/out of the peek.
- **Attempted fix:** keep ready-loop actions 143/144 active while the peek stick remains held, even when camera-relative side classification temporarily disappears. Unit tests passed, but user retest confirms the behavior is still not working properly.
- **Status:** the latch-only attempt was ineffective (user confirmed vertical-only aim). Ghidra-led refinement is now implemented below, awaiting user retest; do not close BI-013 until that retest.
- **Root cause (2nd pass):** the 143/144 placement branch in `re6_archive/examples/play.rs` pinned `pl.yaw = sc.back + π` every frame, so the body could never turn with the camera. Trace evidence (layer-frame matrices in `traces/re6-trace-cover-20261020-{161324,163842,164718,171123,171647,182742}.jsonl`, facing = 180° − atan2(m20,m22), camera = atan2 of eye→target): in 143/144 native body facing follows camera yaw directly, no trailing band — steady-camera residual p95 4.8°, max 8.6°; facing vs previous-frame camera median 0.8°. `aim_yaw_4ec0` is constant. The stick latch (stay while stick held, neutral → 145/146, LT release → 35) matches the trace and is kept.
- **Fix:** 143/144 now set `pl.yaw = cam_yaw` (fallback back+π). [IMPLEMENTED]; 62 tests pass. Needs user in-game retest.
- **Big-turn exit (now modelled, 3rd pass):** `FUN_00a4a0e0` (per-frame turn check) / `FUN_00da7880` (ready-loop update, shared by wall 100/101 and low 143/144) compare the body yaw with θ = `+0x50c0` (pre-step-out yaw + π = viewer `SlideCover::back` / `CoverEdge::base_yaw`); limit 90° − cfg+0x170 (10) = 80°, one-sided toward the step-out side. Traces 163842/164718: all four 175 requests fire as the facing enters ±80° of θ on the step-out side (…−85, −81 → 175; …82, 79 → 175); −100…−81 never fired. Low cover → 175 `pl_act_cover_wall_end_to_ready` (L0 0x86/L2 0x87, blend 20, start frame 14) → 427 prone ready at frame 28; wall cover → 34 standing aim (caller 0x00da79fd; no wall big turn in the traces, routing from code). This is the user-described native behaviour (half cover 180° → prone, wall cover 180° → standing, both release cover). Viewer: `COVER_TURN_OUT_LIMIT`, `cover_turn_out`, `LOW_COVER_TURN_OUT`, `CrouchInput.turn_out`, `cover_wall_body_step(.., turn_out)`. Camera recentre after prone (`cam_refresh_target`) is a viewer approximation; the native camera handoff was not traced (cover launch argument too laggy to re-trace). [IMPLEMENTED, awaiting user retest]
- **Wall cover:** checked trace 20261019-183825 — 100/104 facing retains an entry offset, with residuals around 9°/1°/3°. The previous viewer's 11° clamp was only a rough approximation and has been replaced by camera-delta integration.
- **Ghidra turn-animation refinement (4th pass):** `FUN_00a57580` selects aim mode 0x1f for 4e68 bit12 (wall), bit13 (low), or bit19; `FUN_00a68e30` dispatches to shared `FUN_00a4a0e0`. `DAT_01768a00` rows: wall `[0x78, 0x164, 0x166]`; low `[0x8e, 0x168, 0x16a]`; 172 `[0x5a, 0x5e, 0x60]`. Columns select idle / positive camera-yaw delta / negative delta, swapped for mirror bit `+0x2f21`. Native swaps L0 only at cfg+0x50 (10 frames); turn rate is `abs(yaw delta °/s) / cfg+0x160 (100)`. The 0x164/0x166 and 0x168/0x16a entries are bank-B MotionIds (slots), resolving respectively to clips 100/102 and 104/106, not A-bank clips 356/358/360/362.
- **Viewer implementation:** wall cover now integrates camera yaw deltas from the cover entry (preserving its entry offset) and switches the row's lower turn clips; low 143/144 still face camera directly per trace, with native lower turn clips added. Zero delta immediately returns to idle, as the native table does. Asset evidence: turn clips are 42-frame lower-only loops, no root translation, ±90° root yaw; viewer suppresses this root yaw from actor rotation because the same update already directly follows camera yaw. 64 example tests and 99 library tests pass; awaiting in-game retest. No new traces were collected.
- **Related:** `AGENT_HANDOFF.md`, “Follow-up — low-cover peek aim loop latch (attempted fix)” and “Follow-up — BI-013 peek yaw follows camera”.

## BI-014 — 1m ledge traversal absent from viewer (FIX APPLIED, awaiting in-game retest)

- **Report:** user traced prompted drop, climb-up, sprint-up, sprint-off, and sprint+LT slide-down-to-cover; requested viewer implementation.
- **Evidence:** `traces/re6-trace-drop-down-20261021-030127` and `...-030337`. Native actions/motions: 63 uses CoA2/3 (+100cm); 64 CoA4/5→20/21 (−100cm); 71 BhA236/237 (+100cm), then action7/run-stop or action8/dash; 72 BhA238/239→BhB40/41 (−100cm); 81 BhB50/51 (−100cm)→129 cover. Ghidra callbacks: `FUN_00ab8d90`, `FUN_00ab4730`, `FUN_00ab47b0`, `FUN_00ab2df0`; motion-bank slot4 is common CoA.
- **Fix:** `re6_archive/examples/play.rs` loads `pl0000CoA.lmt`, registers the five actions, triggers them from adjacent collision-floor heights and A/sustained-sprint inputs, plays paired motions including observed phase changes, follows trace-sampled piecewise-linear actor-Y curves with destination-floor clamps, and lands 81 in action129 with a cover anchor. Action63 begins with BhA idle before CoA2 at +0.158s and ends at +1.301s (viewer uses 1.1× on CoA2 to match the observed cursor progress; native request rate is 1.0); action81 hands off at +0.583s.
- **Limitations:** geometry probe samples 45cm ahead and uses a ±70–135cm height band; this is a viewer heuristic, not decoded native prompt/collision flags. 71 action8 is represented as viewer sprint gait, and custom/other ledge heights remain unverified. No live viewer retest yet; user should try the same ledge and report prompt/action/landing mismatches.

## BI-015 — Sprint-drop crosses supporting floor in s1200 (FIX IN PROGRESS; RETEST PENDING)

- **Report:** user m03586 reports the viewer sends Leon into a pocket after sliding off a ledge; asks to begin a general fix from log/game comparison. After the first support-pause change, user m03923 reports Leon now hits a wall and will not drop to the tracks.
- **Evidence:** `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/traces/s1200-pocket.log` shows this is the smooth sprint-drop action72 (`A/238`), not slide-to-cover 81 (no 411/81/129 sequence). The old 45/80/120cm lookahead selected action72 at `(1497,100,468)`, ≈132cm before the native trace request near `(1365.5,100.1,474.9)`. Viewer Y begins falling while horizontal motion is blocked and reaches y=0 although `h_scr` still supports the capsule at y=100. After action72, it runs down an actual collision ramp with `grounded=true`, ending at `(1316,−200,1290)` on the real y=−200 surface. No layout/spawn evidence ties the lower pocket to zombies.
- **Cause:** action72 was selected ≈132cm early by the old 120cm lookahead, and its trace-timed downward actor-Y curve was independent of actual support loss. The target-floor-only clamp queried around y=0, so it did not protect a still-supported y=100 source floor; point/radius floor checks alone could not stop vertical motion through it. The later y=0→−200 movement is normal grounded traversal down an authored collision slope, not a second fall.
- The first fix narrowed trigger sampling to 45cm and paused vertical motion while source-floor support remained or horizontal displacement was blocked. That prevented floor penetration in code but caused the reported wall-stall. A follow-up in `re6_archive/examples/play.rs` lets active downward traversal actions 64/72/81 with a lower target bypass ordinary wall-slide projection; it still delays Y until the source support clears. Climb-up and ordinary locomotion retain wall collision. Regression assertions cover downward-only bypass. After this change, `cargo test --release --lib` passed (100 passed, 1 ignored), `cargo test --release --example play` passed (69 passed), and `git diff --check` passed. A viewer retest is still required.
- **Scope:** this is a continuity safeguard for traced traversal root-Y, not a full capsule collision solver or a synthetic bridge across missing level geometry. The low pocket is a real `h_scr` slope/floor; no evidence identifies it as a zombie staging area. A post-fix viewer/game comparison remains required.
- **Follow-up 2 (climb-up blocked / wrong drop animation):** user reports Leon cannot climb back up the track edge and the drop plays the wrong animation. New probe `re6_archive/examples/probe_ledge.rs` (`cargo run --release --example probe_ledge -- x z0 z1 [stage]`) shows every s1200 track edge (x=730/759/1071/1325) is a two-sided wall at z=405: face 0..100 flags `0x28200`, topped by an invisible `0x400` barrier from 100 to ~300 cm. Native positions (traces `re6-trace-drop-down-20261021-030127/030337`): 63 starts 40–73 cm in front of the face (z 332–365) and ends z≈438 on top; 64 starts z 445–447 → z≈325; 72 z 487–510 → z≈267; 71 z≈300 → z 521–530; 81 z 451 → 362. So every traversal crosses the barrier, and plain locomotion cannot (consistent with no native walk-off). Viewer causes: (1) 63/71 kept wall-slide, so the 0x400 barrier blocked the root and `horizontal_blocked` paused Y — the climb never rose (the one viewer 71 that rose ended at (1166,100,376), *in front of* the edge); (2) `source_supported` used the 30 cm capsule footprint, so 81 crossed the edge but held y=100 until it ended at (855,100,386), leaving Leon in a pocket past the barrier; running out of it then fell with the plain run clip (log `(749,97,362) grounded=false`). Fix in `play.rs`: `traversal_ignores_wall_collision` (was `traversal_drop_ignores_wall_collision`) now bypasses wall-slide for all of 63/64/71/72/81 with a non-zero height target, and source support is a centre-point `ground` query. ponytail: the bypass ignores *all* walls for the action's duration, not just the edge barrier; a traversal near unrelated geometry could clip it. Tests: `cargo test --release --features viewer --example play` 69 passed. Viewer retest pending.
- **Follow-up 3 (height/animation/smoothness mismatch):** viewer log `traces/s1200-pocket.log` vs native frames. Root causes: (1) the synthetic `traversal_vertical_fraction` curve started on the first unpaused frame, so Y moved before/after the clip (63 rose at A/0 idle; 64 dropped at 0x404 f25 while its root was still flat). The clip roots *are* the native height: `examples/probe_rooty.rs` (`probe_rooty <lmt> <block id>...`) shows CoA 2 (0x402) y 0→100 f15–41 (native f19.7=21, f24.1=47.7 ✓), BhA 236 f8–27, CoA 4 (0x404) 100 to f30 then an open fall to −896, BhA 238 99.7→−0.2 at f21 then open fall to −3078, BhB 50 (81) 100→0 f0–11. (2) 0x404 and 238 are fall loops: native swaps to the landing clip on floor contact (0x414 at 0x404 f≈50, 0x128 at 238 f21.6, both where the root crosses y=0); the viewer swapped on seconds (0x414 at 0x404 f44, 0x128 at 238 f15) → early landing pose. (3) Native snaps yaw perpendicular to the edge and pulls to an edge-aligned start (every 63 ends at face+33, every 72 at face−138, whatever the request distance); viewer kept the approach yaw (diagonal climbs) and 45 cm sprint probe (native 71/72 request 94–109 cm out). (4) 0x402 ran at rate 1.1 (native a5 1.0). Fix in `play.rs`: Y = `traversal_root_y` (pos.y + root Δy, clamped to the endpoints and, for drops, to the centre floor so the source platform still holds the actor); clip switches/releases keyed by clip frame (63 f74.5; 64 0x414 on landing|f60, release 0x414 f24; 71 236 f46.5 → sprint or 78(f27)→80(f37); 72 0x128 on landing|f30, release f16); request probe reach 75 (A) / 105 (sprint) / 45 (slide→81); `ledge_face` casts at step mid-height, snaps yaw into the face and spreads `traversal_face_distance` (63 47, 64 41, 71 105, 72 100 cm) over `TRAVERSE_ALIGN_SECS` 0.25. Tests 69 pass. Viewer retest pending.

**Follow-up 4 (81 stayed elevated).** Per-frame root delta clamped by the source floor lost
BhB50's whole descent (f0–11, centre still over the platform) → 129 anchored at y=100. Now the
root delta accumulates (`Player::traversal_root`) and is caught up once the centre clears the edge
(native 81: y 91.8 at f7.7, 0.1 at f12.3). 81 now also snaps yaw perpendicular and aligns to the
native end face−43 via `begin_traversal`/`traversal_face_distance(81) = -1`.

**Follow-up 5 (trace 20261021-145647).** 81 snaps onto the face along the slide line then rides
BhB50's 42 cm root to face−42.6; 129 keeps yaw 180 (back to face). Viewer had fade-blended root
y (stuck at 55), slide momentum, and 129 facing the wall. Fixed with unblended root for 81/height,
face snap, reach 110, and forward-facing cover normal. LT released before the window → 446, no drop.

## BI-016 — s1200 Mercenaries start opening / terminal stair obstruction [ARTIFICIAL WALL REVERTED]

- **Original report:** user said ordinary movement between the trash can and bench left of Leon's start enters out-of-bounds; no climb/drop action is involved.
- **Original finding:** `s1200h_scr.sbc` has a wall opening at x=2350, z=600–1050 while the floor remains walkable at y=100. From spawn `(2222,100,895)`, the original `probe_wall` found no wall along +X; `probe_point -- 2350 895 s1200` later reported vertical faces at y≈233/367, but its XZ-only point-in-triangle check yields false positives on vertical/degenerate projections. Direct segment casts across x=2222→2522 at actual `wall_slide_delta` sample heights y=120,170,220,270 found no h_scr or h_eff hit. The gap was treated as missing boundary despite no authored blocking wall there.
- **Reverted change:** a viewer-side `collision_patches` helper had inserted two full-height triangles at x=2350, y=100–500, z=600–1050 into both ordinary and traversal collision worlds and the collision wireframe. User later reported a huge invisible wall in front of stairs leading to the inner subway terminal (m02290). This synthetic wall is the strongest known culprit and has been removed; no patch should be re-added without proving the intended boundary and preserving the stair route.
- **Current regression:** `collision_regression_tests::s1200_terminal_approach_has_no_synthetic_boundary_wall` builds the same stage-world triangles used by the viewer from h_scr and checks the segment `(2222,150,895)`→`(2522,150,895)` remains unobstructed. It is asset-gated when extracted stage data is absent. The probe confirms no raw h_scr/h_eff wall at the viewer's four body-sweep heights. `cargo test --release --features viewer --example play` passes 80/80 after removal; the in-game stair route and original trash/bench out-of-bounds route still need user verification.
- **Tradeoff / next step:** removal may re-expose the earlier reported out-of-bounds route. User confirmed the stairs are now traversable (m02528). Retest the earlier trash-can/bench edge, which may be exposed again; if any wall remains, record its exact location and inspect authored h_scr/prop collision rather than reinstating a guessed full-height wall.

## BI-017 — s1200 trash-can penetration/sticking and rare stair vault

- **Report:** user confirms s1200; Leon still penetrates/gets stuck in the trash can beside the bench just forward-left from the default Leon spawn (`[2222,100,895]`), and the stairs can rarely trigger a vault. Retail gameplay allows walking up the train stairs; preserve that route.
- **Root cause evidence:** Ghidra analysis of `/media/montel/Extreme SSD1/Games/Decomp/Resident Evil 6/BH6.exe` confirms native player code uses collision casts plus object-shape tests: `FUN_00ac1c00` calls `FUN_00a65c10` in branches where local `iStack_358` is 4 or 8; that helper traces segments through `FUN_00506040`, and checks nearby object colliders via `FUN_00a45030` → `FUN_00505290`. The dispatcher has shape cases 5–8 for sphere (`FUN_00e9be50`), capsule (`FUN_00e9c300`, segment endpoints plus radius), axis-aligned box (`FUN_00ea0960`), and oriented box (`FUN_00ea0dc0`). `FUN_00a6d200` also performs forward obstacle probes. This establishes native capsule-query support and character-probe use of nearby object shapes, but **does not prove** the player’s locomotion body is a capsule, what collider the can uses, or that this path is the full locomotion solver. The viewer’s earlier prop mesh filter already loads `komono03`/`komono04` vertical triangles overlapping the reported spawn-side area (e.g. `s1200_a00komono` bounds x=1931..2269, y=32..138, z=474..1150). The stronger code-path suspect is `player_move`: it skipped the entire wall world for authored traversal actions, including loaded prop walls.
- **Change under test:** retain the 40 cm `wall_slide_delta` sweep and 5–70 cm stair-riser gate at each traversal probe’s 75/105/110 cm reach; this handles the measured 12.5 cm h_scr ramp lip at x=3325,z=895. New `PropCollision` keeps the loaded prop walls active during authored root-motion actions 63/64/71/72/81 while those actions still bypass h_scr edge barriers, preserving the retail train-stair route. Added regression `authored_traversal_skips_stage_barrier_but_keeps_prop_walls`; release suite passes 75/75. Headless `AUTOSPRINT` from (3250,300,895) reached (3810,350,892) grounded in Sprint with action None, so the route remains walkable. Default-spawn sprint reached `(1860,100,636)`, stopped at a Tall Oaks sign pillar and passed around it; the capture did not identify the user's can, so reproduction remains unresolved.
- **Limits:** the rounded `tetu00` cylinder is a strong match for the Helena trace, but is not yet matched to the separately reported can beside the bench, forward-left of Leon's default start `[2222,100,895]`. Ghidra confirms native capsule collision-query support, but not that either can is assigned a capsule or that the player's body solver uses one. The `goods00` atlas depicts bins, but the local all-material probe found no nearby goods wall triangles; it did find nearby `komono03`/`komono04` walls, which the old filter already loaded. No Soft `.lot` can placement is nearby. The viewer still lacks native dynamic-object collider parity; in-game retest of the can/bench sticking and rare stair-vault report remains pending. The separate synthetic-wall stair blockage was confirmed fixed by the user (m02528).
- **Verification:** earlier filtered prop changes passed 74/74 and loaded 54,095 vertical triangles, but did not fix the user-reported issue. Ground probe found center/support y=337.5/350 and only 12.5 cm delta 75 cm ahead at x=3325. A scripted sprint capture stayed in `Run`, grounded, and reached (3806,350,892) without reproducing the rare vault. The stair guard suite passes 74/74 after correcting a test’s `ground_within(x,z,y_min,y_max,radius)` argument order; the new prop-only traversal collision test passes as part of the 75-test suite. Headless `AUTOSPRINT` from (3250,300,895) reached (3810,350,892) grounded in Sprint with action None, so the route remains walkable. Default-spawn sprint reached `(1860,100,636)`, stopped at a Tall Oaks sign pillar and passed around it; the capture did not identify the user's can, so reproduction remains unresolved. The isolated `probe_tetu_collision` compile/run succeeded; this is not a full suite or in-game retest.
- **Exact stuck-point mesh inspection (2026-10-22):** Helena's viewer trace `/tmp/re6-viewer-position-20261022-022019.log` repeatedly settled at `(645,100,1110)` with `mv Vec3(0,0,0)` and `grounded true`; the last approach jitters around x=641–647,z=1106–1111. A targeted decode of `s1200_a00komono.mod` primitive 42 (material `s1200_tetu00_*`) finds a low, rounded/cylindrical object centered about `(643,1109)`, approximately 70×70 cm in footprint and y=100–205; the exact trace XZ lies within its top-cap triangle at y≈201 and among its vertical side faces. The `tetu00_BM` atlas includes a cylindrical steel waste bin, making this very likely the can-like object at the Helena trace. It is excluded from `is_prop_collision_texture()` because that filter only accepts texture names containing `komono` or `gomi`, so its vertical walls are absent from the viewer's prop collision world; this directly explains why the viewer can enter the traced object. The reported can near Leon's default spawn `(2222,100,895)` is a separate location and has not yet been matched to this instance. `s1200_a00komono.mod` primitive 32 uses `kabe03` and has nearby wall panels, but the strict XZ projection check does not find it covering the stuck point. Caveat: `probe_point`'s XZ `inside()` treats degenerate projections of vertical triangles as hits, so its reported vertical faces at exact z=1110 (including h_scr) are false-positive-prone and should not be used as exact overlap evidence.
- **Candidate collider response test (isolated, 2026-10-22):** a temporary `probe_tetu_collision` used the 1,224 vertical wall triangles from prim42 with the viewer's `wall_slide_delta`. Approaching from outside hit at `t=0.482`; starting inside and commanding movement toward +X hit the exit wall at `t=0.701` and projected motion to `[0.0453,0,-1.5050]` (nearly all of the outward X motion was suppressed). Toward −X similarly projected to `[-0.0453,0,1.5050]`. This confirms a concrete risk: the current double-sided segment casts treat an exit crossing as a wall, so admitting `tetu00` without overlap recovery can turn penetration into persistent sideways sliding/sticking. Read-only review verified `CollisionWorld::wall` has no overlap/depenetration path (`re6_archive/src/collision.rs:141-144,158-185`), and `wall_slide_delta` projects the entire move (`re6_archive/examples/play.rs:2811-2858`). Do not add `tetu00` alone as a fix; a general response needs start-overlap/escape handling and enter/exit regression coverage.
- **Overlap-response feasibility check (isolated, 2026-10-22):** prim42's 288 near-vertical side triangles split 172 with normals pointing radially outward and 116 inward relative to approximate center `(643,1109)`. The mixed winding may reflect inner and outer surfaces of the can, but confirms that blindly converting these triangles to one-sided walls is not a safe exit fix. Native `FUN_00a45030` initializes contact-output records for `FUN_00505290`, but discards them and returns only a boolean on the first hit; this object-shape probe is not evidence of a depenetration response. Keep the solver unresolved; any generic escape approach must handle overlap without assuming consistent triangle winding, then pass ordinary enter/exit and retail-stair regressions.
- **Shape/data provenance cross-check (2026-10-22):** The recalled spheres/boxes do exist as native runtime object-query shapes: `FUN_00505290` switches on the collider tag at `+4`, with cases 5–8 calling sphere (`FUN_00e9be50`), capsule (`FUN_00e9c300`), AABB (`FUN_00ea0960`), and OBB (`FUN_00ea0dc0`) tests. Player-related `FUN_00a65c10` builds short segments relative to the player and calls `FUN_00a45030` against nearby registered objects; it is contextual obstacle/clearance probing, not proof that the locomotion body is one of these shapes, nor that the reported can has one. No serialized stage-world collider source for these shapes has been identified. `.sbc` is static stage triangle soup; `.hit` `rHit` setinfos reference animation-driven `rHitGeometry` combat volumes (`ANIMATION_FORMAT.md` §7.7); `.ccl` sphere/capsule records are `rChainCol` inputs for hair/jacket chain simulation (`re6_archive/src/ccl.rs`). None identifies the player movement hull. As a spawn-area cross-check, `probe_wall` found no hit in eight 120 cm radial segments from `(2222,100,895)` at y+50 and y+120 cm across discovered `s1200h_scr.sbc` and `s1200h_eff.sbc`; this is a coarse point-ray test, not proof that no static/dynamic can collider exists.
- **Native follow-up:** `FUN_0129fea0` → `FUN_012a47d0` is a static-triangle shape/contact path that writes hit point/normal state; `FUN_00fe5bc0` dispatches shape queries including capsules. But `FUN_00a6c660` uses this query while adjusting a camera-related position, and the `FUN_00d221a0`/`FUN_00d1d310` caller’s exact actor role is not proven. New Sweep 79 analysis found `FUN_00ac8750` calls `FUN_00a6d200`, which records a forward obstacle candidate after `FUN_00506040` surface-flag checks (`0xc000`), side-clearance probes (`FUN_00a65c10`), and nearby-object checks (`FUN_00a45030`, `FUN_00a66530`). This is not an action request or proof of the locomotion body solver; the full native player locomotion solver and Leon-start can's collider remain unidentified. No production gameplay code or in-game fix has been tested; retest the separate Leon can and preserve the retail stair route. The staged `elevation-collision` trace now logs raw obstacle-candidate fields after the native probe at `0x00ac8809`; its four marked in-game trials remain pending, and those fields have no assigned semantics. See `PLAYER_CONTROLLER.md` Sweep 79 and `RESWEEPS.md` Sweep 80.
- **Viewer overlap response [PARTIAL] (2026-10-22):** `CollisionKind::{World,Prop}` tags stage triangles separately from the filtered vertical scenery-prop triangles (`re6_archive/src/collision.rs:17-35`; `re6_archive/examples/play.rs:3981-3996`). `player_move` now tracks `Player::prop_escape_active` and temporarily excludes only `Prop` walls once the player center is detected inside a compact closed shell; the override stays active until the player clears the 40 cm wall buffer. `World` walls remain in the sweep, including during authored traversal (`re6_archive/examples/play.rs:2818-2875,3427,9713-9718`). This is a viewer-only bounded escape heuristic, not native parity: native solver and shape assignment remain unknown; open/large props outside the 75 cm four-ray reach are not covered, and it does not push the player out without movement. Regressions cover embedded exit, near-wall ordinary entry, world-wall blocking, and the traced prim42 shell; `cargo test --release --features viewer --example play` passes 78/78; `cargo test --release --features viewer --lib` passes 100 with 1 ignored. In-game checks remain pending.

## BI-018 — Mouse-look resistance and native keyboard/mouse auto-switch [STATIC + RUNTIME TRACE; selector writer unresolved]

- **Report:** user says mouse movement in the viewer feels blocked/resisted or forced while standing, walking, and sprinting; suspects native keyboard/mouse auto-input switching was missed by prior controller-only traces. Exact viewer build/repro details remain pending; a native input-source trace has now been captured (Sweep81).
- **Viewer evidence (not a complete diagnosis):** Before the fix, `re6_archive/examples/play.rs::camera_input` applied captured mouse motion directly to `cam.yaw`/pitch while separately sampling pad right-stick look, allowing both sources to coexist; keyboard WASD also overrode movement while pad axes remained active. `grab_mouse` captures on left click, which is also the fire/melee input. System order is `camera_input` before `player_move`; `player_move` recenters yaw when sprinting without aim, but no equivalent unconditional recenter was found for ordinary walking. A viewer-side last-active-source arbiter is implemented in `camera_input`: keyboard/mouse activity selects K/M for look and locomotion, while fresh above-deadzone stick movement or pad button activity selects pad; interactions remain dual-bound. Read-only review’s simultaneous gamepad-South/keyboard interaction finding was fixed. Final `cargo test --release --features viewer --example play` passed 80/80 after the fix; `git diff --check` passed. This is an approximation from observed native source switching, not exact native implementation parity. Viewer stand/walk/sprint retest remains pending.
- **Native evidence:** `FUN_00455770` selects K/M when a per-port manager selector is `0x10000`; `FUN_00457d00` reads gated raw mouse deltas; `FUN_0045ea40` synthesizes keyboard movement and mouse axes for the selected source. `FUN_00457d90` contains a port1 activity-driven selector change, but its two known callers (`FUN_00a0ee90`, `FUN_00a0ada0`) are state routines. The new runtime trace confirms port0 selector `+0x364` changes pad→K/M on raw mouse motion and K/M→pad on right-stick activity. The runtime writer/trigger for these changes remains unidentified: none of the instrumented candidate setter/resetter functions ran at the transition timestamps.
- **Sweep81 captures:** first two-probe capture `traces/re6-trace-input-source-20261022-150630.*` showed K/M→pad only. The second five-probe capture `traces/re6-trace-input-source-20261022-152624.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` completed with GDB exit 0 and 649 frames (58.956–77.160 s). Port0 changed pad bit `1`→K/M `0x10000` at 64.589 s on the same frame as raw mouse `(dx=2,dy=36)` and synthetic axes `(1200,21600)`, then returned to pad at 69.881 s after right-stick axis activity began around 69.715 s. Port1 remained 0. Both keyboard state masks and port0 K/M left axes were zero in all 649 frames: this run confirms mouse-triggered source selection and right-stick→pad return, but not keyboard activation or W movement. `move_dir_4e98` stayed 0 during the mouse episode while look/camera fields changed, separating camera look from locomotion. Auto Input Switch setting state was not recorded. Candidate hooks fired only at startup: `FUN_00455530` once at 7.715 s from `0x00472158`, `FUN_00455cd0` once at 12.853 s from `0x009f1c65`; `FUN_004555b0` and `FUN_00457d90` had zero hits. Thus the actual port0 transition writer is outside the hooked candidates. User reports 2–3 s between actions; per-frame data records last nonzero mouse at 64.908 s and first pad right-axis sample at 69.715 s (4.807 s apart). Trial labels are not in the trace, so the interval mismatch cannot be resolved from this run. No viewer code was changed.
- **Unclassified intermediate capture:** `traces/re6-trace-input-source-20261022-163104.*` has 371 frames and mouse activity, with pad→K/M at 72.989 s; there is no W-axis evidence or explicit trial labeling, so do not treat it as the W-only trial.
- **Third capture (W-only):** `traces/re6-trace-input-source-20261022-163244.{jsonl,timeline.txt,pad.jsonl,gdb.txt}` has 352 frames. Port0 changed pad bit `1`→K/M `0x10000` at 73.784 s with synthesized left-Y `0x7fff`; action `1→4` followed at 73.815 s. Full-scale left-Y persisted for 135 frames (~3.76 s), then zeroed at 77.572 s; action returned to 1 at 78.369 s. `keyboard_bits_48`/`input_mask_50` remained zero, but the synthesized axis confirms W movement input. Port0 reset to pad at the final sample 78.718 s near exit; do not infer its cause. Candidate setter/resetter hooks did not align with live selector changes.
- **Next:** user test the viewer with a connected controller: stand still and move mouse, walk with WASD+mouse, then sprint with Shift+W+mouse; report whether camera resistance persists and whether pad activity now takes control. Keep native selector-writer attribution separate: it remains unresolved, and viewer behavior is only an approximation of observed last-active source selection. Earlier overlap/collision in-game test is separately pending under BI-017.

### BI-018 follow-up (2026-10-31) — root cause found: the mouse was never synthesized into a stick

- **Cause [C].** Native has no rad-per-pixel mouse path. `FUN_0045ea40` turns the raw mouse delta into a **right-stick axis** (delta ×600, clamped to the int16 full-deflection ±32767) and `FUN_00ac1c00` then stores it in the ordinary look fields, so every stick stage applies: the `.3` shaping knee (`FUN_00abc8d0`), `FUN_00d9bec0`'s ≤0.3 power gate, the 3 rad/s yaw cap (0.0499 rad per 60 fps frame) and the aim ½ rate (states 33/34). The viewer instead did `cam.yaw -= motion.delta.x * mouse_sens` with a constant `0.003` rad/px — no shaping, no cap, no aim ½ — which is why the stick trace could never explain the feel.
- **Fix.** `re6_archive/examples/play.rs` `mouse_look_stick` + `MOUSE_AXIS_PER_PX` (600/32767) feed the existing stick path; `MOUSE_SENS=<gain>` scales the synthesized axis (1.0 = native, raise it to reach full stick at fewer pixels per frame). The `.4` movement dead zone is pad-only — on a synthesized mouse vector it would swallow every delta below ~22 px/frame. Yaw at full stick is unchanged (`stick_cam_rate` 3.0); pitch still runs through `LOOK_ELEVATION_RATE × span`. Full stick now means 32767/600 ≈ **55 px of delta in one frame**.
- **Kept from BI-018:** the pad/keyboard source arbitration (`select_input_source`) is unchanged; the mouse now only produces the same vector shape a pad does. Test `mouse_look_is_synthesized_as_a_stick` pins the knee (10 px/frame → zero turn), full deflection (55 px/frame ≈ 1.0) and the sign (mouse up = +y).
- **Not verified in-game:** headless captures have no mouse device, so this is static analysis + unit test. Interactive check: slow pan should feel damped, no flick should exceed ~172 °/s (`MOUSE_SENS=1`).
- **Confirmed against the binary (2026-10-31).** `FUN_0045ea40` writes the synthesized axes into the same per-slot input words the pad path fills: `+0x53c = mouseΔx × 600`, the next word = `mouseΔy × 600`, clamped to ±0x7fff; digital/keyboard axes (`+0x534/+0x538`) are scaled by `32767` (×0.85 = `27851.951` when both axes are non-zero, ×0.41 = `13434.47` when a modifier bit is set). No branch on input device exists downstream — one shaping chain.


## BI-019 — s1200 ladder interaction and long drop [VIEWER ASCENT IMPLEMENTED (Sweep 87); USER RETEST PENDING]

- **Sweep 87 resolution:** bottom interaction now runs `TRAVERSE_LADDER_CLIMB` (`ActionId(0x8000)`) with slot-15 `pl0000sm9000.lmt` clips F00 → F02/F04 ×count → F06/F08 by step parity, count = `ROUND((mHeight−200)·0.02+0.5)` from `cSmVLadder_stepCount` (`FUN_00ca1e80`), state machine `cSmVLadderAct_Climb_update` (`FUN_00ca3580`). Headless run reaches y 619 at the top exit in 8 steps. Details: `PLAYER_CONTROLLER.md` Sweep 87. The SnapUp text below is historical. Native climb is uninterruptible (no mid-ladder stop/descend). Action24/crouch after Back was the user crouching to reach the quit menu while tracing — not a ladder exit; drop it as an open item.
- **Sweep 88:** top-out hand slip fixed — native re-seats xz per step from `cSmVLadderAct_Climb_init` table (prop ∓40/41.997), root xz unblended, no wall slide during climb; viewer F06 now ends x 664 vs native 664.8 (was 653). See PLAYER_CONTROLLER.md Sweep 88.
- **Sweep 89:** F06/F08 top-out hands float above the rails. This is **authentic**: the user confirmed it on retail console, because the clip's attach targets grip a bar +28/+46 cm above the ladder top while the s1200 rails peak at +8. The viewer-only `LADDER_TOPOUT_HAND_CAP` (6 cm above top) clamps the limb-attach targets. See PLAYER_CONTROLLER.md Sweep 89.

- **Report/layout:** User reports zombies approach/climb the ladder, can be knocked away, and hit the player during descents. `s1200_k10.lot` has one handled `cSetInfoSmVLadder uSm9000` at top `(603.4682,619.1328,1.791701)`, yaw `−π/2`, `mHeight=600`; trace endpoints are about `(650,600,0)` and `(559,20,−2)`, roughly 50 cm on either side of its yaw-normal. Do not generalize this anchor convention to s1201/s1202 without checking each fixture.
- **Descent evidence:** Four action66 (`pl_act_down`) runs descend ~580 cm using CoA clips 8/9 (`0x408/0x409`) then 10/11 (`0x40A/0x40B`), switching near clip8 frame69 and finishing near clip10 frame42. CoA clip8 supplies ≈619 cm vertical root; clip10 has negligible vertical root. Action64 is `pl_act_1m_down` (~100 cm), not the ladder drop.
- **Ascent evidence (updates Sweep82/83):** Unfiltered trace `traces/re6-trace-ladder-20261022-200741.jsonl` shows sentinel action `0x80000000`, y≈20.11→619.13, with paired slot15 clips F00/F01, repeated F02/F03 and F04/F05 steps, then F06/F07. Follow-up `traces/re6-trace-ladder-20261022-205041.jsonl` identifies the native `cSmVLadderAct_Climb` path: `FUN_00ca42c0` copies the ladder object's slot1 bank into player slot15 (observed bank pointer `0x0bb47f30`), and `FUN_00ca3580` computes the 50 cm step progression. The source asset is `nativePC/arc/DX9/uSm9000.arc`, containing `soft\chara\pl\pl0000\motsoft\pl0000sm9000` / `pl0000sm9000.lmt` (v67). The captures end with different pairs (F06/F07 vs F08/F09); derive the terminal branch from native state before choosing a viewer clip. The Sweep83 `esp+0x20` return candidate is inside generic `FUN_00ca2140`, not the high-level ladder state. Action24 after Back is `pl_act_gadget`, not confirmed crouch; exit behavior remains unresolved. The 205041 run had no gunshot marker.
- **Viewer status:** `re6_archive/examples/play.rs` still represents handled ladders as interaction volumes. Bottom-to-top is a guarded SnapUp, not a climb; top-to-bottom requests action66 and uses CoA8→10 with traversal root/floor handling. `re6_archive/src/combat.rs::is_player_evaluator_body_action` includes action66. User rejected the SnapUp and authorized a proper ascent implementation. Enemy ladder approach/climbing, knockback, and attacks remain unmodeled.
- **Support-gate fix and verification:** User (m03767) reported the SnapUp reached the top then fell back. Runtime now requires real collision support within 20 cm at the destination, rejects unsupported interactions, snaps to the validated floor, and uses an arrival lock to prevent held-sprint traversal from firing at the top. `s1200_ladder_drop_matches_trace` and `ladder_interaction_routes_snap_and_root_drop` cover the fixture, action66 descent, support gate, arrival lock, and cleanup. Targeted ladder tests passed 2/2; library tests passed 100 (1 ignored); `cargo test --release --features viewer --example play` passed 82/82; focused review `del_mvk8dapm_t0cs` found no findings; `git diff --check` is clean. These checks validate the existing snap/drop approximation, not native climb-up. User retest of both directions remains necessary.
- **Next:** implement bank-backed vertical ascent in `re6_archive/examples/play.rs`, resolve the terminal-pair branch without hardcoding, and replace SnapUp-specific tests with clip-order, height/root movement, interruption, landing, and missing-resource coverage. Then ask the user to retest ascent and descent in-game. Keep the separate trash-can/bench collision and mouse-arbitration retests open.

## BI-020 — s1200 train crease slide-through and outside-rail stair climb

- **Crease:** `one_meter_surface_delta` sampled floor 110 cm ahead with no line of sight; from the
  platform the sample landed inside the train (track y=0) → delta −100 → 81 slide-down-to-cover,
  which drops h_scr walls → player went through the train side (face z=390, flags 0x14000).
  Fix: cast walls at `max(y, y+delta)+30` toward the probe; any wall without bit 0x400 rejects the
  traversal. Authored traversal edges (track z=405, train-roof stair top) carry the 0x400 barrier.
  Native picks 452/453 slide-to-cover there (0x4000 set), which the viewer now also reaches.
- **Stairs:** `CollisionWorld::ground_within` took the max of 9 footprint samples without checking
  walls; 11 cm outside a stringer (x=−1431/−1588) the 30 cm sample hit the stair ramp → rode to
  y=250. Fix: drop offset samples when a wall blocks centre→sample at `sample_y+10`.
- Regression: `s1200_train_crease_and_stair_rails` (play.rs).
- **Follow-up (rail-top strand):** from the stair landing / upper stairs, probes facing a side rail
  found its 7 cm walkable top (0x100 strips x=-1438..-1431, ≈350) as a 70–135 cm "ledge"; the climb
  ignores h_scr walls and left the player outside the stairs against the rail/barrier faces.
  `one_meter_surface_delta` now also requires the target floor to extend 25 cm forward and ±25 cm
  sideways at the target height. Grid scan (61×51 positions × 16 yaws × reach 75/105/110): non-roof
  landing traversals 143 → 0; roof climb from the landing kept.
- **Pad camera lock after traversal:** pad A = sprint, which latches `cam_refresh_target` (native
  dash recenter, 0.9/frame ease). After release, a held right stick (3 rad/s) balances the ease
  ≈50° off the body and the target only clears at |Δ|<0.01 — i.e. after swinging back through it.
  `camera_input` now drops the pending recenter on manual look while A is not held.
- **Stuck walking along the stair sides (both sides):** headless repro `SPAWN=-1605,100,440 AUTOMOVE=0,1`
  froze at (-1609,111,732) (right side (-1410,115,752)). Hugging the outside of a stringer
  (x=-1588 / -1431), the wall sweep's inner-side body probes (r=30) started *inside* the stair box
  and hit its 0x100 end cap at z=762, zeroing the move. `wall_slide_delta_ignoring_kind` now skips
  an offset probe when a wall lies between the centre and the probe start (same rule as
  `ground_within`). Headless runs along both sides, walk and sprint, now reach z≈1100.

**BI-020 follow-up (2026-10-23): native body ported.** Locomotion now uses the `cPosAdjust`-style swept sphere
(r 40, mask `0x3dbfffff`, see PLAYER_CONTROLLER.md §Collision). Stair-side sticking, outside-stringer climbing and
the train crease are now outcomes of the same body rule as every other map instead of per-geometry fixes; the
`ground_within` wall check and `wall_slide_delta_ignoring_kind` inner-probe skip are still in place for the
traversal paths. Not yet verified in-game by the user.

## BI-021 — Get-over / slide-drop camera jerk (viewer; get-over improved, slide-drop pending native trace)

- **Report:** camera lacks the native smooth motion on step-up/get-over and when sliding/dropping into cover. Original issue m00001.
- **Diagnosis:** ordinary stairs/steps need no camera special case: native player root Y changes gradually over several frames and camera eye/target offsets remain essentially rigid to root. On s1200 get-over, camera ray collided with invisible `0x400000` crate-top boxes that native traces pass through. On action 81→129, the viewer still hits four track triangles (`0x100`/`0x28200`) and eye distance collapses during the drop; no native camera fields exist for 81/129 in collected traces, so collision/yaw changes remain unproven.
- **Viewer changes (`re6_archive/examples/play.rs`):** camera collision world now retains flags and filters with `CAMERA_FILTER=0x3dbff3ff` (native relaxed player mask by analogy), ignoring `0x400000` and `0x400` barriers. Camera obstruction pulls in immediately and releases at 5 cm per 60fps frame, fit to trace 182742. Action 179 applies clip-46 movement in its constant authored 180° root frame (native actor advances forward); its final descent uses floor-limited fall rather than the prior 60 cm one-frame snap. Get-over headless repro has zero camera hits and 78→179→idle; the last ~46 cm landing snap is removed. Release example tests pass 86/86.
- **Remaining / trace needed:** new `scripts/sweeps.py` profile `camera-traversal`, run `bash scripts/run_trace.sh camera-traversal`, captures native player pose and camera eye/target through walking actions 1–8, traversal actions 60–84/129, and slide actions 411–415/450–453 using one per-frame hook. On s1200, test a safe step-up/down twice, then repeat the clean sprint/drop-to-cover route once with camera stick neutral. Then compare native eye/target world motion to the viewer before adjusting the 81 collision flags or 33→2 camera transition. No interactive viewer retest yet; see [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) camera follow-up.

## BI-022 — s1200 prompted drops beyond 1 m (PATCHED; viewer retest pending)

- **Report/evidence:** user traced three drops from reopened square sections, three horizontal sprint-over runs, and a second drop area. Capture: `traces/re6-trace-drop-down-20261024-083123.{jsonl,pad.jsonl,timeline.txt}`. Native samples contain three action63 rises (about 248→350 cm), five action66 descents (three 350→100 cm, then 700→350→100 cm at the other location), and three action74 runs at near-constant y≈350. Action74's trace is horizontal; it is not evidence for a vertical drop.
- **Cause:** the shared one-metre surface probe only looks within ±150 cm and accepts 70–135 cm deltas, so 250/350 cm prompted descents could not reach action selection. Widening it would affect 63/64 and sprint/vault callers, while routing its result to action64 would select the wrong native animation.
- **Fix (`re6_archive/examples/play.rs`):** separate `prompted_drop_surface_delta` is only considered on an explicit interact press, searches down to 400 cm, and keeps the broad supported landing-width / edge-wall checks. Valid drops dispatch the already implemented action66 root-motion path, with the source-floor hold and destination-floor clamp. Action63 and the 70–135 cm action64 path remain unchanged; action74 is not treated as a vertical traversal.
- **Verification / limits:** regression covers 250/350 cm supported landings, rejects a blocking `0x14000` wall, confirms no route without interact, and checks the 700→350 cm source/target clamp. The focused test passes 1/1 and `cargo test --release --example play` passes 87/87. Headless action66 captures passed from both native drop heights: 350→100 grounded near x=−2066, and 700→350 grounded near x=−1278 (close to the traced 700 cm route). No interactive viewer retest yet. The native-coordinate straight sprint repro stops at x≈−1975,y=350 with action None before the gap; native action74 starts at x≈−1922 and crosses to x≈−2386 with a brief ~32 cm root rise. The earlier off-axis sprint run veered around the gap. Action74 parity is still missing. The drop-down trace does not capture camera eye/target; BI-021's `camera-traversal` trace is still needed before changing slide-camera collision/yaw behavior.

- **Native gate (2026-10-24, static):** action 66 (drop) condition `0x00a46de0` has **no height limit** (only ledge-down found + flag `0x400`), while 64 requires ≤110 cm and 63 ≤110 / 65 ≤210 cm up. This confirms the 135–400 cm prompted-drop route is native-consistent. Full table: PLAYER_CONTROLLER.md "Traversal gate".

## BI-023 — Track→platform step-up: wrong "slide over" animation, leg clipping, and getting stuck inside a low prop (VIEWER FIXED; user retested: still clipped on sprint/plain mount, second fix below)

- **Report (user, 2026-10-24):** stepping from the s1200 train tracks up onto the platform sometimes plays the "slide over" animation instead of the step-up, clips the legs on the platform lip, and a box against the wall near Helena's spawn leaves the player stuck inside the object after a hop over it.
- **Native reference:** the track edge at x≈1000 is a 100 cm face at z=405 (`probe_ledge`: floors y=0 for z<405 and y=100 for z≥405, vertical face flags `0x28200` from y=0–100, invisible `0x400` barrier above). Actions 63/64/66/71/72/81 exist in native (traces `re6-trace-drop-down-20261024-083123` and `-20261021-030127/030337`) and each request is a fixed action id, so the *choice* of animation is not in the request thunk.
- **Ghidra note (implementation-status: [STATIC ANALYSIS ONLY]):** the trace "caller" recorded for a traversal request (`0x00a583b4` 63, `0x00a583f4` 64, `0x00a58474` 66, `0x00a58924` 71, `0x00a58964` 72, `0x00a58794` 81) is the return site inside a per-action request thunk (`0x00a58300` pushes 0x45=69, `0x00a583a0` 0x3f=63, `0x00a583c0` 0x40=64, …), not the traversal decision site. Those thunks are only referenced from the action-table initializer `FUN_00ac8a70` (rows carry the action id plus evaluator/exit pointers); they have no Ghidra function boundary. The decision predicate (surface height/flag test) is therefore still not localized, and the viewer keeps its probe geometry. Do not cite these callers as the native gate.
- **Cause 1 (leg clipping):** the viewer pulled the actor onto a fixed start distance of 47 cm from the face (`TRAVERSE_CLIMB` in `traversal_face_distance`). CoA clip 2 (`0x402`) reaches its full 100 cm at f42 with a root z of only 28.7 cm (`probe_rooty`), and native tops out with the actor at the face (trace 083123: y 248→350 while z closes 428→401). With the 47 cm start the vertical finished ≈18–21 cm *in front* of the face, so the actor floated over the tracks at platform height and the legs clipped the lip. Headless before: y=100 at z=384 with the face at 405.
- **Cause 2 (wrong animation):** the open-space walking+A get-over (77/78→179, the native T10 bug the viewer reproduces) was suppressed only when a 1 m ledge or stair was detected within the 75 cm request reach. A pad A press — A is both sprint and interact — that landed slightly farther out fell through to 77, so the hop played over the real step instead of 63 `pl_act_1m_up`.
- **Cause 3 (stuck in a prop):** the get-over collision world deliberately omits prop shells (otherwise the vaulted box would block the hop) and `CollisionWorld::wall` has no depenetration (BI-017), so a hop whose authored root ends inside a low box leaves the player overlapped with prop triangles the locomotion sphere cannot exit.
- **Fix (`re6_archive/examples/play.rs`):** (1) `CLIMB_TOP_OUT_DISTANCE = 28.7` replaces the 47 cm climb start, and `traversal_start_offset` never pulls a climb *away* from the edge (drops keep the two-way native pull); (2) `traversal_surface_ahead` + `GET_OVER_SUPPRESS_REACH = 150` suppress the open-space get-over near any ledge/prompted drop/stair, while the request probes keep their 75/105/110 cm reaches; (3) `prop_escape_delta` pushes the actor out through the nearest prop face when a root traversal releases inside a closed prop. New `PROBE_TRACE=1` logs each surface probe and the request it produced.
- **Verification:** `cargo test --release --features viewer --example play` 90/90 (3 new regressions: climb start offset, edge suppression, prop-shell escape) and `cargo test --release --features viewer --lib` 108 passed/1 ignored; `git diff --check` clean. Headless s1200: A at the track edge (`SPAWN=1000,0,380 SPAWN_YAW=0 AUTOINTERACT_AT=1.0`) requests 63 and now tops out at z=402 against the face at 405 (was 384); sprint-up still 71→A/44→A/236; sprint-down still 72→A/238→B/40; the crate get-over still 78→B/48→B/46 (unchanged). Interactive retest at the track edge and the Helena-spawn box is required before calling this fixed; the prop escape is a viewer-only safeguard, not native depenetration parity.

### BI-023 follow-up (2026-10-24) — remaining limb clipping on the step-up

- **User retest:** the wrong-animation fix held, but sprinting up onto the platform clips legs for both Leon and Helena, and Leon's plain A-prompt mount still clips. The user's guess "could be that they're simply too close" was correct in a different way than the first pass assumed.
- **Correction to the first pass:** the 47 cm climb start was *right* (native 63 stands ≈42–45 cm from the face: drop-down trace 083123 actor z 435 with the face at 390, topping out ≈11 cm from it). The 28.7 cm constant from the first pass only measured where CoA clip 2's *vertical* finishes; using it as the start moved the actor 11–18 cm too close. `CLIMB_START_DISTANCE` is back to 47 cm.
- **Real cause (placement, not distance):** the native edge-aligned start is a *placement applied before the clip runs*. The viewer spread it over `TRAVERSE_ALIGN_SECS = 0.25 s`, so the clip's forward root (CoA 2 ≈1 cm/frame, BhA 236 ≈4 cm/frame in its first frames) outran the ramp: the sprint climb actually started 40 cm from the face instead of 105, and the climb played its authored reach from the request position. `begin_traversal` now returns the placement offset and the caller applies it immediately (81 keeps its slide-line `traversal_align`).
- **Face clamp (`[PARTIAL]`, viewer-only):** even placed natively, the sprint clip throws the leading foot 44 cm forward in its first frames, which pokes through the vertical face below the step top. `step_face_penetration` measures the posed skeleton against the recorded ledge plane (`Player::traversal_wall`) and pushes the actor back by exactly the penetration (cap 20 cm/frame), counting only points more than 5 cm below the step top and no more than 30 cm past the face. That leaves no correctable poke while ignoring a long stride landing on the deck — an earlier version counted those and ratcheted Helena off the ledge (she ended at y=0). It uses the posed bones, so it is character-agnostic (no per-character numbers) and replaces per-model tuning for imported characters.
- **Prop-escape tightening:** `prop_escape_delta` now requires prop faces on all four axes within `radius + 10 cm`, not merely within reach; a lone nearby prop or a corner between props previously read as an enclosure and could push an actor standing correctly on the platform.
- **Verification (headless s1200, `SPAWN=1000,0,340 SPRINT/INTERACT`, face z=405, platform y=100):** `CHAR_ID=0` and `CHAR_ID=1`, stand (A) and sprint: all four finish grounded on the platform at (1000,100,445) / (1030,100,1107) — identical for both characters; zero frames with a toe inside the step volume (`LEG_TRACE=1`, toes below y=98 and past z=407). Crate get-over still 78→B/48→B/46; sprint drop still 72→A/238→B/40. Play example suite 91/91 (new `step_face_penetration_counts_only_shallow_limb_pokes`), library 108 passed/1 ignored, `git diff --check` clean.
- **Remaining / not claimed:** the deep-stride foot that dips ≈10 cm under the platform deck at the end of the climb is a clip-pose/IK issue, not body collision; the viewer does not do foot IK. Native body-solver parity for traversal is still unproven. Debug hooks: `LEG_TRACE=1` (world ankle/toe per frame, now also for root traversals) and `PROBE_TRACE=1` (probe results, placements, face pushes).

### BI-023 follow-up (2026-10-30) — props had no lids, and only s1200 props were solid at all

- **User report:** "certain collisions can still be clipped through if sliding over an object".
- **Cause A (root cause of sliding over a prop):** the scenery import kept only `is_vertical_wall`
  primitives, so every `komono`/`gomi`/`tetu00` prop contributed its four sides and *nothing on
  top*. A body sliding across a crate lid crossed an open top, fell through the shell interior and
  came out the far side — visible as clipping straight over the object. Native collides against a
  closed object shape (".poa" rObjAdjust boxes/spheres), so a lid is a surface.
- **Fix A (`re6_archive/examples/play.rs:4823`):** the import now keeps `is_vertical_wall(tri) ||
  is_floor_like(tri)`, i.e. lids become collision floors of `CollisionKind::Prop`. Regression:
  `prop_lids_are_solid` (`play.rs:3695`) asserts a synthetic lid is `is_floor_like` and not
  `is_vertical_wall`, so lid faces can be re-added only if the filter keeps accepting them.
- **Cause B:** the texture filter was gated on `stage.0 == "s1200"` — a leftover from the original
  s1200 bin investigation (BI-017). Every other stage's crates, tanks and cars were non-solid.
- **Fix B (`play.rs:4777`):** the gate is gone; any `*komono*` model contributes prop collision.
  The `.sbc`-side `tetu00` bin from BI-017 is therefore still walls+lid like every other prop.
- **Not claimed:** this does not add native object colliders (moving props, rotating shapes) and
  does not tick the BI-017 pending interactive retest at the bench/bin.

## BI-024 — Female-held weapons sit ~10% of the mount offset too close to the palm (VIEWER FIXED 2026-10-26)

- **Symptom:** Helena's three-gun loadout (Picador 1011 / Hydra 1022 / grenade launcher 1080) in the
  viewer — every weapon floated toward the palm; the earlier shotgun-in-the-hands report (BI title of
  the `weapon-grip` sweep) was the same defect seen on a female body. Male bodies looked right.
- **Evidence:** trace `traces/re6-trace-weapon-grip-20261026-164914.jsonl`, 134 frames, handgun held.
  Native weapon matrix vs parent socket 9: `R_w = 0.9 * R_parent` exactly (det 0.729), but
  `R_parent^T * (t_w - t_parent)` = `(-12.587, -1.72, 5.512)` — the **raw** female table row, not
  `row / 0.9`. The viewer built the socket offset with Bevy's
  `Mat4::from_scale_rotation_translation` (= `S * R * T`), which scales the translation too:
  it produced `t_parent + 0.9 * R_parent * m` = `(-13.986, -1.911, 6.125)`, a 1.54 cm error.
- **Fix (`re6_archive/examples/play.rs`, weapon mount spawn):** build the offset as
  `Mat4::from_translation(pos) * Mat4::from_quat(rot) * Mat4::from_scale(scale)` — the offset is
  applied in socket space and never scaled, the 0.9 (`FEMALE_WEAPON_SCALE`) applies to the weapon only.
- **Guard:** `equipment::tests::female_mount_is_a_raw_table_row_not_a_scaled_one` pins `female_pos` to
  the un-scaled table row, so the tempting wrong fix (pre-dividing `female_pos` by 0.9) fails a test.
- **Remaining:** viewer retest on Helena (all three weapons + a male character as the no-op control);
  left-hand rows (+0x70/+0x90, mirror with z angle π) are still not modelled — the support hand is
  posed by IK/grip, not attached.

## BI-025 — Helena's support hand penetrates the Hydra; pistol clipped into the palm (HYDRA FIXED NATIVELY 2026-10-27, WRIST FIXED 2026-10-28)

- **RESOLUTION (read first):** the game never poses the Hydra support fingers. `FUN_00a66f10` shows
  pre-posed body mesh part `0x176c960[7]` = **43** (0-indexed table; right `0x176c908[6]` = 40) and
  `FUN_00a66dc0` hides the finger-boned hand. The viewer now does the same for `GRIP_IK_OFF` weapons
  (`HandShapeParts` / `HAND_SHAPE_PART` in `examples/play.rs`) at the **native wrist**: the 1022
  `SUPPORT_GRIPS` refit is removed and the relaxed-shape-1 override below is reverted. Thumb on the
  near side, fingers wrap the forend from below, idle and aim. Everything under "Cause 2" and
  "Default visual compromise" is **superseded history**; the failure modes (open/splayed hand =
  shape 1, buried fingers = part 41, floating hand = wrist refit) are listed in `WEAPONS.md`
  "Hydra support hand — DO NOT". Guards: `equipment::tests::hydra_uses_native_hand_shape_parts`,
  `hydra_support_wrist_is_native`, `hydra_native_support_hold_is_traced_and_female_only`, `play` test
  `hydra_hand_shape_parts_are_native`.
- **2026-10-28 follow-up — the wrist itself was still wrong in idle.** Part 43 was drawn at the
  clip-driven wrist, which is **~5 cm further along the weapon** than native in idle/walk
  (`rel (-34.03,-6.27,5.90)` vs the traced `(-35.98,-7.00,0.91)`; aim `(-36.98,-6.45,1.02)` was
  already right). That put the pre-posed fingers past the forend — the hand looked open and "not
  gripping", and the previous agent's answer to it was the splayed relaxed hand. Fixed by
  `equipment::NATIVE_SUPPORT_HOLDS` (joint 14 in the joint-9 frame, blended by upper-body weight),
  not by any offset in target space. Viewer now reports `rel -35.98 -7.00 0.91` under
  `WEAPON_HAND_TRACE=1`. The `5 cm` source in the exe is still unlocated (not the weapon row, not
  `ready1010`, not the banks — 1022 and 1080 play byte-identical `ArA` blocks and 1080 is correct).
  Male Hydra is untraced, so the hold has no male row; Leon idle is off by the same 5-6 cm and can
  reuse the row once a trace pins his numbers.
- **Finger-hinge trap (2026-10-28):** `finger_hinges` derives the shared left-thumb flexion axis
  (joint 42) from the clip shapes *plus* the fitted `HYDRA_LEFT_SHAPE7`, so refitting that constant
  re-aims the finger solver's curl for **every** finger-solved weapon; the 2026-10-27 refit to part 43
  regressed the pistol 1011 and GL 1080. Dropping the library vote instead is worse (GL fingers splay
  apart, A/B on the aim poses), so the constant is pinned by `play` test
  `left_thumb_hinge_source_is_pinned`.

- **Symptom:** user report — "her left hand still penetrates the hydra underneath the barrel"; also
  "the pistol clips into the palm". Right hand was fine.
- **Evidence (`GRIP_TRACE=1`, idle, 1022):** the clip-driven support wrist is *correct* (within ~0.1 cm
  of the native joint-14 target), yet the support phalanges sat `clear` −0.03 / −0.09 / −0.35 / −0.67 cm
  for the four chains against a 1.4 cm contact offset, and `palm |0.199| frozen` — i.e. the solver was
  pushing the whole palm in and hitting its 0.20 clamp.
- **Not tuning:** sweeping pad height × palm cap (26 combinations) never cleared the chains; pad 20 mm
  only flattened the fingers and made `anim` worse. So the geometry of the *goal*, not the parameters,
  was wrong.
- **Cause 1 — goal inside the metal (`re6_archive/examples/play.rs`, grip solve):** `grip::Hit.normal`
  is the authored outward normal of the *closest triangle*, and on a barrel bore / magazine well that
  triangle is an interior face pointing into the prop, so `hit.point + normal * contact` lands inside
  the weapon. Fixed by pushing out along the tip's own side (`tip - hit.point`, falling back to
  `hit.normal` when degenerate) and adding the tip's depth when it is already inside
  (`contact - hit.dist.min(0.0)`). Idle clearance −0.67 → −0.40 cm.
- **Cause 2 — reachable grip nowhere near the native wrist:** with the goal fixed the hand still could
  not wrap the three barrels from the clip pose (best reachable side is the barrel underside, and the
  authored fingers are open). `equipment::SUPPORT_GRIPS` gained a 1022 row:
  `SupportGrip { native_attach: true, anchor_offset: Some([-2.75, 0.25, 1.0]) }` — hand-local cm applied
  to the IK target only, never to the mount. Idle **−0.40 → +0.01 cm**, aim −0.74 → −0.08, walk −0.38
  (unchanged, the walk clip animates the hand away).
- **Guard (removed 2026-10-27, refit superseded):** `equipment::tests::hydra_support_hand_anchor_stays_a_refit` — the 1022 row must keep
  `native_attach` on, keep a *nudge* anchor (< 4 cm), and leave 1021/1080 on `NATIVE`; reverting to the
  old global 1020 anchor or re-adding a long-gun row fails. `equipment` suite 10/10, `cargo check
  --features viewer --example play` clean.
- **Cost / honesty:** the support wrist now deviates ~2.8 cm from the native clip target on this one
  weapon (slightly forward hand, hidden by the low-poly forend). A/B with the old goal expression gives
  identical clearances once the anchor is in, so cause 1 is a correctness fix that is currently
  redundant but cheap — revert path is the single line `hit.point + hit.normal * contact`.
- **[WRONG — REVERTED] Default visual compromise (2026-10-27):** same-frame Helena/Hydra captures at update 180 compared
  the dynamic solver with the opt-out. Solver-off alone still let direct animation finger keys curl the
  support thumb into the forend, so the Hydra-only fallback now overrides those keys with relaxed hand
  shape 1 on the support hand (`examples/play.rs`). This removes the pronounced curl in the idle capture,
  at the cost of an open, loose grip; it does not guarantee zero contact in every animation. Hydra is in
  `GRIP_IK_OFF` by default; use `GRIP_IK_OFF=none` to restore the native pose and solver. Pistol 1011
  and grenade launcher 1080 remain dynamic.
- **Not claimed / remaining:** the wrist is still IK-posed rather than attached, and walking clearance
  in the solver-on measurements was −0.38 cm; nothing here says the exe wraps its own support fingers.
  Debug hooks: `GRIP_TRACE=1`, `GRIP_ANCHOR=x,y,z`, `GRIP_PALM_MAX=<m>`, `GRIP_IK_OFF`, headless
  `scripts/re6cap.sh`.
- **Separately measured, NOT fixed — pistol into the palm (1011, idle):** the trigger-hand ring/pinky
  leaf chain 3 (joint 33) *solves* to `clear` **−0.50 cm** while its animated pose is **−0.26 cm**, i.e.
  the solver pushes that one chain 0.24 cm deeper into the thin grip (both Hydra and the long gun
  improve over `anim` on every chain, so this is specific to the pistol's grip geometry). The empty
  support hand grazes the same pistol at −0.18 cm (anim −0.16). Close-up `CAM_AT=weapon
  CAM_FREE=-18,-14,-24 WEAPONS=1011` shows the gun passing through the unwrapped palm.
  Fix candidate (not applied, needs its own A/B): reject a chain's solved pose when it is worse than
  its animated clearance, or split the pistol zone to the grip only. Cause 1+2 above neither help nor
  hurt it — both the current and the legacy goal expression give −0.50 cm.
- **Cause 3 — finger crossing, fixed by lanes (`GRIP_LANE`, default 0.6 cm):** user report after the
  anchor went in — swapping to the Hydra "the four finger then bend into crossing each other". Every
  finger asked `GripMesh::closest` for the surface point nearest *its own tip*, so all four converged on
  the same point and the middle/ring fingers overlapped. `grip::GripParams.lane` now biases each
  non-thumb probe along the weapon's long axis (+X = barrel) by `(ordinal − 2.5) × lane`, ordinal counted
  within that hand only, and the push-out ray uses the same biased probe. Measured (Hydra, `GRIP_TRACE=1`,
  `CAP_FRAME=180`): chain 6 (43) `clear` 1.30 → 2.26 cm, chain 7 (46) 1.46 → 1.50, chains 8/9 0.94/0.58
  unchanged, thumb 0.01. `GRIP_LANE=0` restores the visible crossing. **Why 0.6 and not 1.2:** lane 1.2
  keeps the idle pose clean (0.03 cm) but costs the aim pose — `AUTOAIM=1 CAP_FRAME=300` gives −0.44 cm at
  lane 0 and 0.6, but **−1.06 cm at 1.2**, so the default is the largest value that does not regress aim.
- **Cause 4 — no wrap; `GRIP_WRAP` measured and deliberately LEFT OFF:** a closest-point goal can only
  offer the surface the fingertip already rests on, so the support hand read as an *open* hand under the
  barrels with nothing to curl toward. `grip::far_contact(field, from, dir, max_len, contact)` marches the
  signed distance field from the palm along the palm→tip ray and returns the point just inside the *far*
  surface; `GripParams.wrap` (`GRIP_WRAP=1`) swaps that in for the goal. A/B (`GRIP_TRACE=1`, 1022):
  idle −0.02 cm better (goal distance to tip up to **10.9 cm**), walk 0.07 cm better (**10.5 cm**), but
  **aim 1.24 cm worse (−0.44 → −1.68 cm, goal distance 7.3 cm)** — in the aim pose the far surface is out
  of reach, so the fingers drive into the prop chasing an unreachable target. Visually the idle wrap does
  read as a grip (`CAM_AT=weapon CAM_FREE=0,-14,-24`), which is why the code is kept behind the knob rather
  than deleted; enabling it needs reachability gating first (skip the wrap goal when `|goal − tip|` exceeds
  the chain's reachable span).
- **Guard (cause 3/4):** `grip::tests::far_contact_pierces_to_the_far_surface` pins the march (a pierced
  cube's far face at half-extent 2.0 with contact 0.8 must yield x ≈ 1.2 ± 0.4, an un-reached near face and
  a clean miss must both return `None`), so the knob cannot silently become a no-op that always returns the
  near surface. `cargo test --lib` 129/129 pass.
- **Pistol unchanged by either change** (1011, idle, lane 0.6): left −0.14 cm, right still **−0.50 cm** —
  the trigger-hand ring/pinky clip above is untouched by lanes/wrap; the fix candidates listed there stand.

## BI-026 — Body can sink under a floor plane and never recover (FALL-THROUGH; guarded 2026-10-29)

User report: after sliding over props in s1200, the actor went *through* the floor; a step-up traversal
(clip 63) brought them back onto the deck, which native does not allow.

- **Mechanism.** `CollisionWorld::slide_sphere` (`src/collision.rs:250-300`) resolves depenetration along
  the **contact-relative** normal `n = (c − p)/|c − p|`. Once the sphere centre is below a floor plane,
  that normal points *down*, so the contact is classified as a ceiling (`n[1] ≤ −FLOOR_MIN_NY`) and the
  body is pushed **further under** every iteration, spreading the sink over successive frames. The native
  `cPosAdjust` mover walks a one-sided world with a vertical floor cast after every sweep and cannot lose
  the floor this way, so this is a port-only hole. `ground()`/`ground_within()` deliberately accept either
  winding (`n[1].abs() < FLOOR_MIN_NY` skips), so the geometry test is not the invariant to rely on.
- **Entering it.** Two port paths can put the root below a surface: a `traversal_root_y` release arm that
  falls back to `pos.y + delta.y` when `ground_within` returns `None`, and a prop-lid edge under the
  sphere. Both are small drops; the sink then compounds.
- **Guard.** `recover_floor()` (`examples/play.rs:499`) + one check at the end of the player mover
  (`examples/play.rs:12328-12340`): when the body is not grounded and descending (`pl.vy <= 0.0`), snap
  onto the highest walkable surface in `[feet.y − 1 cm, feet.y + tuning.step_up]`. Ascending (jump) is
  excluded so the recovery cannot cancel an impulse, and `y_min = feet.y − 1` keeps a legitimate fall
  falling once it is deeper than a step.
- **Guard test.** `collision_regression_tests::recover_floor_undoes_a_body_under_the_deck` pins the three
  cases (30 cm under → snapped up, 50 cm under → still falling, above the deck → no upward snap).
  `cargo test --example play` 96/96 pass.
- **Not closed.** `traces/s1200-pocket.log` (the only playthrough log on disk) contains 7 571 traced gait
  frames, all `pos.y = 100` and `grounded true`, with no Slide/Cover/Jump gait — it predates the test
  session and does not contain the incident, so the exact entering path is still unconfirmed. A rerun with
  `TRACE=1 PROBE_TRACE=1 COVER_TRACE=1` redirected to a file would show the frame where `pos.y` leaves the
  floor and whether it came from a traversal release or the sweep.

## BI-027 — Helena aims off to the left and her head looks wrong while aiming/firing (VIEWER FIXED 2026-10-31)

- **Report:** user: aiming and shooting on Helena has "weird animations with head" and "she points off to the left"; not remembered from earlier builds.
- **Cause [C].** Two separate things, both in the body retarget for character ids 1/5/6 (`PlayerBase base.XFS`): (1) `std-upv-rot` was never applied. Its four **mode-1** items are pre-multiplied Y rolls in *parent* axes — 11/6 (upper arms) ±16°, 20/16 (thighs) ∓6°, 22/18 ∓3.2° — and mode 1 keys a *global*-frame rotation, so the arms hang and swing ±16° from the un-rolled build. The aim clip's left-hand grip was therefore solved from a rolled-out shoulder, which is what put the gun (and the retargeted arm line) to the left. (2) The head "weirdness" is the camera/yaw offset, not the rig: the HUD `yaw` in the captures was −165° while the free camera sat at 180°, a 15° frame difference that reads as a turned neck; with the third-person camera and the aim pose fixed, the head sits straight.
- **Fix.** `bevy_bridge::IkRetarget::limb_rot` (the `std-upv-rot` mode-1 group, gain from `FUN_00a56180`) is applied by `pose_layer_rt` **after** the waist shift and **before** the IK targets are solved, base poses only (`IkRetarget::layer()` samplers inherit the rolled chain; re-applying would double the ±16°). `LIMB_ROT=0` is the A/B switch. A/B captures: `CHAR_ID=1 AUTOAIM=1` — before, the pistol pointed left of the camera axis with the support arm crossing the body; after, it points down the camera axis with both arms extended (`/tmp/h_aim_before.png`, `/tmp/h_free_aim_after.png`, `/tmp/h_tp.png`, firing frame `/tmp/h_tp` series).
- **Test note.** The asset test `slide_clips_resolve_with_upper_pairs_for_leon_and_helena` used "elbow local rotation differs from bind" as its T-pose detector; with the roll Helena's A164 upper reaches the wrist target with an unbent elbow, which is a legitimate straight-arm slide pose, so the check is now a **hand-global distance from the bind hand** (> 5 cm), which still fails on a real bind fallback. 97/97 play tests pass.
- **Not closed:** Sherry/Ada (ids 5/6) share the same code path and were not captured; `dwn-*`, `link` and the track-251 gain gate are still unmodelled, so a prone/lie pose may still need them.

## BI-028 — Prone mouse-aim: body never settles and the legs chatter between idle and turn clips (viewer; ranked causes, FIX APPLIED 2026-11-10, retest pending)

- **Report (2026-11-09):** "hard to aim and character behaves strangely via animations" when aiming
  with the mouse while prone. One symptom was not pinned down by the user, so the causes below are
  ranked by mechanism strength, not by a confirmed screenshot. Prior context: BI-005 built the current model; BI-018 covers the
  mouse→stick synthesis.
- **Native rule (Sweep 94 + the BI-005 trace).** In 427 the body turns at the camera rate, but the
  layer-0 turn clip is gated on the **look input being active** — `player+0x4e78` bit `0x20000`,
  set by `FUN_00ac1c00` whenever the right stick/mouse is deflected past the min-power gate — and
  returns to 0xa4 with blend 10 on the frame that bit clears. Rate is `0.6` clip frames per degree
  of body yaw, L2 keeps the 165 aim torso, and the clip's authored root yaw is *not* applied. The
  shot direction is `player+0x4ec0` (aim yaw, `FUN_00aa5790`), independent of actor yaw.
- **Viewer today.** `re6_archive/examples/play.rs:12441-12448` steps the body by
  `prone_turn_step(cam_yaw − yaw, 600°/s·dt)`, i.e. a **6° dead band**, and
  `play.rs:10646` (`let want = (step.abs() > 1e-5).then(...)`) gates the 0xba/0xbc clips on that
  residual. `play.rs:10656` (`pl.switch(next, 10.0)`) then restarts the clip at cursor 0 behind a
  10-frame blend every time the gate flips.
- **Cause 1 (primary) — wrong gate.** The clip follows "the body is still catching up", native
  follows "the player is holding a look direction". A mouse only produces input on frames where it
  moves, so the residual crosses 6° for a few frames and drops back to 0xa4 the moment the mouse
  stops: the legs alternate idle → turn → idle, each re-entry snapping to frame 0. On a pad the
  stick is held, which is why BI-005 looked acceptable and the mouse does not.
- **Cause 2 — the band is never closed.** Native re-centres (the body ends on the camera); the 6°
  band leaves `|cam_yaw − yaw| ≤ 6°` permanently, so torso, arms and muzzle sit up to 6° off the
  reticle and the next mouse movement starts from that skew. Aiming "does not point where the body
  does" is exactly the reported feel, and it is worst in prone because the whole body has to rotate.
- **Cause 3 — 427 does not share the other prone actions' yaw law.** 428/433/423–426 take the
  `else if` branch at `play.rs:12449-12453`, which snaps `pl.yaw` to the camera with
  `clamp(±600°/s·dt)` and **no band**, so entering or leaving 427 shifts the body by up to 6° in a
  single frame (visible as a torso jerk at every scoot↔ready and fire→ready edge).
- **Cause 4 — the K/M look rate is quantised, and prone is where that hurts most.**
  `mouse_look_stick` (`play.rs:2580`) is proportional to the per-frame pixel delta through the `.3`
  shape knee, and the aim branch halves the camera rate (`play.rs:8524`, `stick_cam_rate = 3.0`,
  `MOUSE_AXIS_PER_PX = 600/32767` → 86°/s while aiming). Under roughly 22 px/frame at `MOUSE_SENS=1`
  the look input is zero and nothing exceeds 86°/s, so slow corrections are dead and fast ones are
  clipped. A pad is continuous, and the native look warp (`FUN_00dba740`, Sweep 94) adds up to
  +60°/s yaw driven by the input *direction* — the viewer has neither.
- **Checked and cleared (not the cause).** `play_upper(moves, 164)` really plays **165**:
  `equipment.rs:480 upper_motion` → `upper_clip(164)` → `164|1`, so the aim torso is not replaced by
  a body clip. `pl.upper` and `pl.cur.upper_overlay` are mutually exclusive in layer-2 camera
  resolution (`play.rs:14548-14557`), so no torso is applied twice. `update_prone_turn` seeding
  `pl.upper` with 165 is therefore correct, and the 0xa4→0xba switch keeps the aim torso as traced.
- **Recommended fix (deliberately not applied — user asked for documentation first).** Drive the
  427 turn from the camera **delta**, not the residual: apply `wrapped(cam_yaw − yaw)` in full while
  look input is active, gate the clip on "look input active" plus a ~4-frame hold (so mouse
  stop-start cannot chatter), keep `0.6` frames/deg and the blend-10 swap, and shrink the band to
  ~1° as float noise. Do not port `FUN_00dba740` to the K/M path — its yaw/pitch split reads the
  mouse stroke direction, which is precisely what makes a mouse feel broken.
- **Next / evidence needed.** One in-game mouse capture: the existing `prone-turn` sweep profile
  logs actions, requests and L0–L5 layer frames but not mouse deltas, so pair it with
  `CAM_TRACE=1` (`look_trace`, `play.rs:8533`) and confirm that native 0xba/0xbc tracks
  `+0x4e78 bit 0x20000` rather than the residual angle. No viewer tests were changed; `play` suite
  was not re-run for this entry.
- **Applied 2026-11-10 (`re6_archive/examples/play.rs`).** `Player::prone_look_hold` (`PRONE_LOOK_HOLD` = 4/60 s, set from `manual_look` in the input system) gates the 0xba/0xbc clip in the 427 branch; `update_prone_turn` holds the clip at rate 0 while look is held and the residual is 0, so mouse stop-start no longer flicks idle→turn→idle. `PRONE_TURN_BAND_DEG` 6 → 1 (re-centres, fixes cause 2). Cause 3/4 untouched. 106/106 `play`; needs user retest on K/M.

## Aim release "snaps back to idle" (fixed)

`POSE_TRACE` `pose_jump` (max per-frame joint delta) isolated the snap to the **neck/head (LMT 3/4)**, not the
lower body: 9.2° at aim → `92` hand-off, 7.3° when `92` ends, plus a 21° head pop ~15 frames later. Layer
composition itself was smooth (≤0.5°/frame on bone 3); the jumps came from the post-pass head look:
- weighted by `upper_w` alone, which `switch_upper` restarts at 0 on every hand-off/end → now
  `upper_look_weight` (live action `upper_w` + retired action share of `upper_prev`);
- `apply_head_look` applied the head share unweighted (full correction at any weight > 1e-3) → now × weight.
Native 35 (`FUN_00dc1960` init / `FUN_00db34f0` update) only drives layer 2 (motion 93, blend cfg+0x50 = 10)
and leaves layer 0 to the locomotion FSM; `+0x4f4c` is its cancel lock (10.0, cleared at cfg+0xa0 % progress).
