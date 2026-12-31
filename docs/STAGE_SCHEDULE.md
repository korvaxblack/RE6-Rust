# Stage scheduler and scenery visibility baseline

> **Status: [PARTIAL]** The viewer uses the stage's SDL `mDrawMode` to omit scenery entries whose frame-0 draw bit is clear. This fixes static, schedule-hidden scenery; it is not a general recreation of stage-script timing, animation, or visibility state. The SDL format and bit interpretation have not yet been confirmed by decompiling the renderer's consumer.

## Root cause: the stage schedule was ignored

`StageFiles::discover` previously collected every `.mod` under `<id>Scr/data/stage/<id>/scr/`, and `examples/play.rs` spawned every collected scenery model. The game's companion `<id>_00.sdl` schedule controls those models. As a result, a model intended to be hidden for the stage's initial state was rendered anyway.

For s1200, `s1200_ustanak.mod` is the anomalous object. Its six static, unskinned prims occupy roughly Y=100–355 cm and Z=175–578 cm; the lower prims match the closed train-door geometry and the upper prims match the square roof panels. Its `mDrawMode` is 4 (bit 0 clear). The viewer had drawn it because it loaded all scenery `.mod` files without consulting the schedule. `s1200_00.sdl` also gives the three `*GL` models mode 5 (bit 0 set), consistent with retaining them in the draw set.

This explains why the viewer displayed apparently closed train doors/roof panels that the user did not expect in Mercenaries. It is a viewer asset-selection/state omission, not evidence that the extracted train mesh itself is the wrong version. The SDL provides a stage baseline; exact mode-specific/native runtime state still needs tracing before concluding whether every Mercenaries state is identical.

## SDL format evidence

Observed format for the extracted v0x17 scheduler:

- Header starts `SDL\0`; entry count is a u16 at `0x06`; string-table offset is a u32 at `0x14`.
- Entries are 28 bytes from `0x18`: `u16 kind`, `u16`, `u32 parent`, `u32 name offset`, `u32 class hash`, `u32 key count`, `u32 frame-data offset`, `u32 value-data offset`.
- Kind `2` is an object. Class hash `0x54A9C99C` is `uScrModel` (CRC32 of that reflected class name). The object's tracks include `mpModel` and `mDrawMode`; `mpModel` points to a string-table resource path and model hash.
- The `uScrModel` `mDrawMode` property is registered in Ghidra at `FUN_00ff3030`; its getter `FUN_00f31670` returns `this+0x14`, and setter `FUN_00477310` stores there and notifies the update path. These facts identify the property, not the final render predicate.
- **Working visibility rule:** `mDrawMode & 1 != 0` is treated as drawn. Sampled schedules support this rule: hidden environment/shadow/cutscene variants have bit 0 clear, while ordinary scenery has it set. The renderer-side bit test is not yet traced, so preserve this as an evidence-backed baseline, not a complete native semantic definition.

## Cross-stage baseline (sampled `_00.sdl`, initial schedule values)

| Stage | Sampled non-default `mDrawMode` cases | Baseline interpretation |
|---|---|---|
| `s0101` | `env=0x10`, `kagemodel=0x8`; LOD variants also use 5/7/9/13 | Bit-clear environment/shadow variants are excluded; non-1 values can still be drawn when bit 0 is set. |
| `s1200` | `a00GL`, `train2GL`, `train3GL` = 5; `ustanak` = 4 | Keep the GL variants; omit `ustanak` under the frame-0 rule. |
| `s1201` | `env=0x812`, `shadowcast=0x200`; other named stage variants include `0x801`, `0x807`, `0x817`, `0x803` | Bit-clear environment/shadow/cutscene variants are omitted; retain the bit-0-set variants. |
| `s1202` | `kanban_env=0x10`; several environment/effect objects use `0x11`/`0x15` | Omit `kanban_env`; retain modes with bit 0 set. |

This is a small sample, not a universal classification of every set bit. In particular, do not equate `mDrawMode == 1` with “visible”: modes such as 5, 7, 9, 13, 17, 19, and 21 also set bit 0.

## Viewer behavior and limits

`re6_archive/src/sdl.rs` parses the schedule's model stems and frame-0 `mDrawMode`; `re6_archive/src/stage.rs` discovers `<id>_00.sdl` (prefer the `Scr` package, then the base package) and separates scheduled-hidden scenery; `re6_archive/examples/play.rs` only loads the remaining scenery. Models without a schedule entry remain included, so a partial/missing SDL does not accidentally erase unrelated scenery. `StageFiles::hidden_scenery` and the stage-load log expose skipped names for diagnosis.

The current pass assumes frame 0 and one stage-default state. A door, movable roof panel, or another scripted object that changes draw mode later will need its SDL track sampled at the relevant frame/state, not merely classified as permanently hidden. The parser and filter should also be checked against more stages before expanding the bit rule to other resource classes or to props/characters.

## Reusable baseline for a new map element

1. Find the model's placement/source in the stage's `_00.sdl`; match `mpModel` to the resource path/model stem rather than guessing from its appearance.
2. Read the object's `mDrawMode` at frame 0 and inspect subsequent keys. Record the SDL package, object name, value(s), and frames.
3. Inspect the `.mod` prim bounds and compare them with the unexpected geometry. This distinguishes the scheduled model from a similarly named prop or a mesh embedded in the stage shell.
4. Check the same name and mode in another playable stage/mode's scheduler. Do not generalize from one asset or infer visibility solely from names like `env`, `GL`, `door`, or `roof`.
5. Apply the bit-0 baseline only to `uScrModel` schedule entries; leave unmatched models visible and log them. Verify the result in the viewer and, when behavior changes by mode/time, compare to the native game.
6. If the initial value is correct but runtime behavior is still wrong, trace the SDL track's state/time source and the engine's render consumer in Ghidra before adding a viewer override.

### Reproduction and verification recorded

- `probe_prims` for `s1200_ustanak.mod`: 6 static prims; door/roof bounds above.
- `s1200_00.sdl` parser test: 25 scheduled models, `ustanak=4`, `train2GL=5`, exactly one model with bit 0 clear.
- `StageFiles` regression: s1200 places `s1200_ustanak` in `hidden_scenery` and leaves `s1200_train2` visible.
- Release library tests: 106 passed, 1 ignored. Release `play` example build succeeded. Headless load log reported `24 scenery .mod (1 hidden by schedule: ["s1200_ustanak"])`.
- The root cause and rule are data- and property-backed; final visual confirmation of the exact closed-door/roof view in the Mercenaries native game, the draw-bit consumer, and time-varying schedule evaluation remain open.
