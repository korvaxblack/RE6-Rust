# Native stage lighting and viewer status

> **Status:** [STATIC ANALYSIS ONLY] The native stage-light XFS schema and several light/shadow property paths are identified. [PARTIAL, 2026-10-24] The viewer now renders the authored **baked lightmaps** (`Rm_*_LM`) and spawns the stage XFS lights, ambient, and global fog for any stage that ships a light file (`re6_archive/src/stage_light.rs`). Unit conversions are [HEURISTIC]: visually tuned, not decoded from shaders. This is a baseline, not native-lighting parity.

## Stage resource and decoded schema

Stages contain XFS v15.10 files at `data/stage/sNNNN/light/sNNNN.UNK#4B92D51A`; `0x4B92D51A` is the root class hash. Extracted s0101, s1200, s1201, and s1202 samples parse with the generic `re6_archive/src/xfs.rs` reader. The s0101 root contains `mAreaList` (23 area records) and `mLightList` (126 records).

An area record includes its name/filter/priority plus tone-map, color-correction, bloom, fog, and image-plane settings. Image-plane texture properties use XFS type `0x80`, observed as a one-byte tag followed by NUL-terminated resource type and path (for example `2`, `rTexture`, `data\stage\s0101\light\s0101_ip00_BM_NOMIP`). `xfs.rs` now retains this as `Value::ResourceRef { tag, resource_type, path }`; a synthetic parser test covers the encoding, and actual stage files were parsed through `probe_xfs`.

`mLightList` entries use several reflected class hashes. Examples include:

- `0x7E962EC4`: group/attribute, color, shadow-group weights, area number/name, SH modulation/reverse color, and direction fields.
- `0x4EDC18A5`: position, color, start/end range, balance, projection texture/angle fields.
- `0x7FCDF047`: position/direction, color, start/end range, cone/spread/falloff, and projection-texture fields.
- `0x0D2578E4` shadow records: enable/type/target-light, camera-position flag, depth and slope bias, view distance, alpha threshold, border gradation, light direction/position/cone/spread, and optional range OBB.

These are data fields and hashes, not fully confirmed semantic names for each light class. Do not infer that every record maps one-to-one to a Bevy `PointLight` or `SpotLight`, or treat stored color/range values as Bevy units without validation.

## Native engine trace

- `FUN_0057d120` registers reflected light-area properties including `mAreaName`, `mFilter`, `mPrio`, `mLightHDR`, `mLightFadeDist`, `mShapeList`, and `mLightList` (the latter at `param_1+0x670`).
- `FUN_005abce0` registers `rLightLinker` fields `mAreaList` (`+0x68`) and `mLightList` (`+0x7c`). `FUN_005abb60` gets a manager count from `+0x80`; `FUN_005abb40` indexes entries from `+0x8c`.
- `FUN_004ccff0` registers a stage task named `LightCtrl` with callback label `0x004cc910` (still no function boundary; read via disassembly in the working v1.1.0.0 build). The body builds a table of ~22 hard-coded light **names** (`e_00_A_white`, `e_00_B_white`, `s_02_C_white`, `s_02_D_red`, `s_02_E_red`, `uSm1472_magma`, …, at `0x01516a14..0x01516b34`, each paired with state `2` or `0x0151415c`) and switches on a state byte at `this+4` (0/1/2), iterating light slots at `ctrl+0xfe4` through a vtable `+0x40` call. So it is a **scripted per-stage named-light toggler** (none of these names occur in the s0101/s1200–s1202 light files), *not* the generic area selector or the lightmap scale. Area selection / `mLightHDR` use still need to be found from readers of the light-area fields (`+0x684..+0x6a4`, see `FUN_0057d120`) once string/code indexing finishes.
- Separate character-light code loads `etc\lightChr` in `FUN_005877b0` and initializes/uses shadow data. Do not conflate this character resource with the per-stage `UNK#4B92D51A` XFS.

The evidence establishes native stage-light data structures and a stage `LightCtrl` task registration. It does **not** establish the full runtime selection rules, active-area transitions, light-class behavior, coordinate/color conversions, or final shader inputs.

## Light classes and area data (s1200, decoded by `stage_light.rs`)

| class | meaning | s1200 count | key fields |
|---|---|---|---|
| `0x7E962EC4` | hemisphere | 3 (`sm` g17, `EMhemi` g24, `PLhemi` g2) | `mColor`, `mRevColor`, `mDir` |
| `0x6981E170` | directional key | 0 (s1201 has one sun) | `mDir` |
| `0x4EDC18A5` | point | 100 | `mPos`, `mStart`/`mEnd` |
| `0x7FCDF047` | spot | 19 | `mPos`, `mDir`, `mStart`/`mEnd`, `mCone`, `mSpread`, `mFalloff` |
| `0x515EA480` | rect/area | 0 | `mWidth`/`mHeight`, `mDecrease*`/`mIncrease*` |
| `0x2EB6A8DC` | ambient/env (`amb`) | 1 | `mLightMapAtten`, `mEnvMapAtten` |

- Colors are linear HDR (s1200 spot colors reach 4–8). `mGroup` is observed as 1 ambient, 2 player, 17 set models, 24 enemies, and 26 stage locals. `mAttr` values 1/3 are unknown. These are observations, not binary-confirmed.
- `mAreaNo` behaves as a bitmask over `mAreaList`: s1200 `1_*` lights use 2 = area 1 `1_Plat`, `2_*` use 4, `3_*` use 8, `4_*` use 16, and global lights use `0x7FFFFFFF`. The viewer spawns all lights and does not filter by area yet.
- Areas: s1200 has 7 (`global`, `1_Plat` … `6_concourse`). Each holds `mPrio` (512–540), `mLightHDR` (3), `mLightFadeDist` (9000), zone AABBs (`mShapeList` → `mpZShape.mAABB`, raw 8×f32 min/max), and filters. The s1200 global filter values are:
  - tonemap `mMidGray` .15
  - bloom threshold .4 with color (2, 1.86, 1.67)
  - color fog density .5 over 300–5000, color (.016, .024, .017)
  - actor light (.45, .58, .43) over 50–500 with balance −.65
  - color correct on, `mToneCurve*` identity; all 7 areas use correctors 0..3 = type 2 @.5, type 4 @.45 (per-channel in 2 areas, e.g. `5_gesui` .45/.384/.361), type 10 → levels 0..1, type 7 @.5, so only the desaturation changes anything. `mGamma` .95 (global) / .9 / `5_gesui` (.8, .8, .83)
- `StageLighting::area_index_at(p)` picks the highest-`mPrio` zone that contains `p`, otherwise `global`. `play` now uses the player's initial spawn area to filter `mAreaNo` lights and select actor ambient/fog; it does not update when the player crosses a zone.

## Lightmaps (the main source of the native look)

- Scenery vertex layout `0x63B6C02F` (stride 36) is: pos f32×3, normal ubyte4 @12, tangent @16, uv half2 @20 (duplicated @24), and **lightmap uv half2 @28**. The old table had normal @16. That was wrong: decoded normals agreed with face normals on 1/4334 triangles, versus 4096/4334 now (`model::uv2_tests`). The `probe_normals` example checks every stage layout.
- Each `.mrl` material binds `Rm_<model>_00_LM` next to `_BM`/`_NM`/`_MM` and the `_CM` env cube. `.tex` format code `0x23` is BC3, not sRGB. Its RGB holds baked light (s1200 mean ≈0.2), and alpha is ≈1 on 98% of texels (unknown use).
- Lightmaps exist only on main shells: s0101 has 4, s1200 has 2 (`a00`, `a00GL`), s1201 has 5, and s1202 has 4. `komono` set models are not lightmapped.

## Bevy viewer (`play`) [HEURISTIC]

- Lightmapped shells get Bevy `Lightmap` + `ATTRIBUTE_UV_1` with `lightmap_exposure = lightmap_range(mLightHDR) × NATIVE_TO_NITS(1000)`. `lightmap_range` is binary-confirmed (below). Exposure is no longer a fixed `TONEMAP_GAIN = 3`: the camera is HDR with Bevy `AutoExposure` built by `scene::native_auto_exposure` from the spawn area's `mToneMap` (curve = native `mMidGray/geomean` with `1/geomean` clamped to [mMin, mMaxLuminance]; speeds from mBt/mDkSensitivity at 60 fps; `NO_AUTO_EXPOSURE=1` = factor 1, `AE_MID_GRAY=x` overrides the key). Approximations: histogram mean, log-space adaptation, mAdjustCurve ignored. The earlier `LIGHTMAP_HDR=3` read the enum as a multiplier; the value was right only by coincidence. The other lights skip lightmapped diffuse, so baked light is not counted twice.
- Native linear color 1.0 maps to 1000 nits (default Bevy exposure). Directional: `illuminance = π·c·1000`. Point/spot lumens make the illuminance at native `mStart` equal to `c` (inverse square beyond it, windowed at `mEnd`; native fades linearly). For spots, `mCone` is treated as the full angle and `mSpread` as the penumbra. Rect lights are treated as points.
- Ambient is the sum of the group-2 and group-17 hemisphere averages plus half of the global `mActorLight`. This is a stand-in for the native actor-relative fill and SH probes.
- Global `mColorFog` becomes camera `DistanceFog` (linear) and `ClearColor`.
- `mColorCorrect` → native colour correction as a post-process pass (`src/color_correct.rs`, after tonemapping): the four `mCorrectorN` are composed into one 4×4 (`stage_light::Corrector::matrix`, native `FUN_00f780f0`/`FUN_00f80dd0`) and uploaded per camera, `mGamma` becomes the `pow` exponent. WGSL is replaceable by a mod (`shaders: [{feature: "color_correct", file: ...}]`), `NO_RE6_COLOR_CORRECT=1` / `CC_BLEND=<0..1>` for A/B. Placeholder: `mGamma` → `pow` (constant uploader untraced) and the native depth ramp is not reproduced.
- Stages without a light file keep the old generic rig (3000-lux key plus 600 ambient). `GENERIC_LIGHT=1` forces that rig, `NO_LM=1` disables lightmaps, and `NO_SHADOWS=1` disables directional shadows for same-frame A/B captures.
- Headless captures (frame 60, spawn view): s1200 shows the green-tinted platform, lit train, and characters/props with fill; s1201 picks up its sun key.

**Not yet modeled:**
- runtime area switching (startup area selection and `mAreaNo` mask filtering are implemented; update when the player crosses a zone, lerping the whole `mFilter` block as `FUN_00587840`/`FUN_0057a120` does)
- bloom (`mBloom` threshold .4, color (2, 1.86, 1.67), dispersion 1 — parsed, shader math undecoded)
- height fog (`mHeightDensity`/`mHeightStart`/`mHeightEnd`/`mHeightColor` — `CBFog` math is known, data not yet wired)
- exposure: **decoded** (Sweep 96, `SHADER_PIPELINE.md`):
  `HDRFactor = mMidGray / geomean(lum)`, adapted 5%/frame, `1/geomean` clamped to [mMin, mMaxLuminance].
  s1200 caps it at .15·7 = 1.05 (the old `TONEMAP_GAIN = 3` over-exposed dark scenes ~3×); viewer now models it.
  Area changes lerp the whole mFilter block over the blend duration (`FUN_00587840`/`FUN_0057a120`).
- SH and env-cube lighting
- light projection textures
- shadow records
- the actor-light falloff/balance
- lightmap alpha and the exact decode scale (needs the scenery pixel shader or `LightCtrl`)

**`mLightHDR` [STATIC, BH6 v1.1.0.0]:** `FUN_0057d120` field offsets: `+4` mAreaName, `+8` mShapeList, `+0x20` mFilter, `+0x670` mLightList, `+0x684` mPrio, `+0x688` mbSceNo, `+0x69c` mLightHDR (int enum), `+0x6a0` mLightFadeDist, `+0x6a4` mVtxAnimNo. The light-area update `FUN_00587840` takes the current area via `FUN_0059ea20(this+0x124)` and switches on mLightHDR, writing render-param singleton `DAT_0186e280` `+0x32c`/`+0x328`: 0 → 8/0.125, 1 → 4/0.25, 2 → 2/0.5, 3 → 1/1. That is the HDR range of the lightmap/scene encoding (2^(3−n)) and its inverse. It also writes `DAT_0186e8bc+0x184 = mLightFadeDist` when > 0. All areas in s1200–s1202 use 3, so the native range is 1.0. Shader consumers of `+0x328/+0x32c` are not yet traced (byte-scan candidates are around 0x9b15xx/0x9b2exx/0x9b54xx).

**Ghidra follow-up:** `LightCtrl` is ruled out (named-light toggler, above). Next: xrefs/readers of light-area fields `+0x684` (`mLightHDR` candidate) and `+0x670` (`mLightList`), and the scenery pixel shader's lightmap constant. Ghidra now runs on the working-build project `ghidra project/RE6 Working` (`scripts/start-pyghidra-mcp.sh`); string/code search was still indexing at the time of writing.

## Verification and provenance

- XFS type-`0x80` resource-reference decoding is covered by `xfs::tests::parses_resource_ref_value`; the library suite passed **101 tests, 0 failed, 1 ignored**. After the parser change, `cargo check --release --features viewer --example play` passed and the viewer example suite passed **82/82**.
- `probe_xfs` parsed the extracted lighting XFS samples for s0101 and s1200–s1202; each reported root class `0x4B92D51A`.
- Sweep86 Ghidra invocations and outputs are logged in `ghidra-scripts.md`; the static findings and limitations are in `RESWEEPS.md` Sweep86.
- No interactive viewer launch or native runtime trace was performed for this analysis. Any viewer validation must use the project’s headless Xvfb/software-Vulkan workflow.
- 2026-10-24: `stage_light::tests::s1200_light_set` (counts, fog, area AABB lookup) and `model::uv2_tests` (lightmap UV in [0,1], normal agreement >90%) pass. The headless `scripts/re6cap.sh` captures for s1200 and s1201 render with stage lights and lightmaps.

## Shader-side light model (Sweep 91, 2026-10-24c) [C from disassembly]

The native consumer of these lights is now known (SHADER_PIPELINE.md "Renderer architecture"):
deferred point lights use `rgb·CBLightVolume.x·(1 − sat((d − start)·invLen))²·max(N·L,0)`, forward
fallback uses the **linear** `1 − sat((d − start)·invLen)` with `sLightParam` = [pos, dir, rgb+intensity
w, (start, invLen), …]; ambient is 9-coefficient SH (`fSHCoef`); light groups mask lights per pixel via
`fLightGroup` in G-buffer `.w`. Output is `linear × CBHDRFactor` then sRGB — so `mLightHDR`'s
`2^(3−n)` range likely feeds the same exposure scalar. Fog equation: SHADER_PIPELINE.md "Output
encoding". Mapping XFS light fields → `start/invLen/intensity` is the next step to replace the
heuristic `NATIVE_TO_NITS` units with native auto-exposure.
