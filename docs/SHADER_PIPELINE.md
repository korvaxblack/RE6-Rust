# RE6 shader pipeline — native evidence and Bevy viewer mapping

> **Status (2026-10-24):** MRL→MFX naming, render-state triple, feature permutations, light pre-pass architecture and the hair/G-buffer/light-volume/tonemap/colour-correct shader math are **[C] decoded** (section below). Earlier text: native shader/package path was **[STATIC ANALYSIS ONLY]**. The viewer material path is **[PARTIAL]**: verified MRL base/normal sampler slots now feed Bevy `StandardMaterial`, but this is not native shader parity. See [MATERIAL_FORMAT.md](MATERIAL_FORMAT.md), [RESOURCE_PIPELINE.md](RESOURCE_PIPELINE.md), and [MODEL_FORMAT.md](MODEL_FORMAT.md) §4b.

## 2026-10-24 shader session — MFX package, renderer architecture, decoded shader math [C]

Tools: `tools/shader/` (README there). Raw disassembly: `docs/shader_dumps/*.asm`. All formulas below
are read straight from `D3DXDisassembleShader` output + CTAB register maps; register→name mapping is
exact (CTAB), and `GlobalsN`/`CBxxx__packedN` = float4 register N of that CB (so `Globals__packed11`
= `$Globals` floats 44..47 = fPrimaryExpo, fSecondaryExpo).

### MFX shader package (the missing link MRL ↔ spkg)

- `nativePC/system/app_shader/AppShaderPackage.mfx` (1,185,198 B, `MFX\0`, ver 0x35, hash
  `0x54226a19` at +8 = the hash at +4 of every regular `.spkg` → spkgs are compiled variants of this
  package). `nativePC/system/shader/ShaderPackage.mfx` (hash `0xa9c001be`) is the engine/system one.
- Layout: +0xC u32 entry count (2695), +0x10 string-table offset (0x10d1c0), +0x18 u32[count] entry
  offsets. Entry: +0 name (string-table offset), +4 secondary string, +8 type word (0 = constant
  buffer, 2 = feature, 4 = render state, 0x800001/0x400001 = texture), +0xC u32 whose bits 16..27 =
  **object id** (the 12-bit id MRLs use), +0x10 hash. CB entries list members from word 10, stride
  7 words: `[nameOff, ?, typeinfo (rows=(w>>8)&0xf, cols=(w>>4)&0xf), 0, packed (float index =
  (w>>8)&0xffff), defaultPtr, 0]`.
- MRL references = `(jamcrc(name)&0xFFFFF)<<12 | mfx_id` — full decode in MATERIAL_FORMAT.md §3.
  The old "shader triple" is Blend/DepthStencil/Rasterizer state; the actual shader variant is
  selected by the material's `c0` feature selections (FBump=…, FBRDF=…, …).
- Shader blobs: `nativePC/sa/DX9/*.arc` → `sc/DX9/<name>.spkg`. `root.spkg` (in `root.arc`) holds
  most variants incl. light volumes and post filters; `SNNNN.spkg` per stage; `e*.spkg` per event.
  Blob start = bytes `00 03 ff ff fe ff` (ps_3_0 + CTAB comment); a bare `00 03 ff ff` scan also
  hits the CTAB target-version field, so search the 6-byte pattern.

### Renderer architecture: Light Pre-Pass (deferred lighting) + forward fallback

1. **G-buffer pass** (`docs/shader_dumps/gbuffer_skin_ps.asm`): one RGBA8 target `tGBuffer`:
   `.xy` = view-space normal, spheremap-encoded `n.xy / sqrt(8·n.z + 8) + 0.5`; `.z` =
   `min(1, sqrt(lerp(fShininess, fShininess2, v0.x) · 0.00125))` (gloss, i.e. shininess/800 in
   sqrt space; skin lerps the two lobes by a vertex weight); `.w` = `fLightGroup`. Normals are
   two-sided (`vFace` flips). Depth is a separate RGB8-packed `tDepthMap`
   (`d = dot(rgb, (1, 1/255, 1/65025))`; view z = `fProj[3].z / (d + fProj[2].z)`).
2. **Light accumulation** (`light_volume_point_ps.asm`, CB `CBLightVolume`): screen-space light
   volumes into `tLightAccumulationTexture0`. Per pixel: light-group mask via
   `tComparisonTexture(gbuf.w·0.996+0.002, fLightGroup·0.996+0.002).y > 0.5` else `texkill`;
   normal decode (spheremap) → world via `fViewI`; position reconstructed from depth;
   `atten = (1 − sat((dist − start)·invLen))²` where sLightParam `[3].x` = start, `[3].y` = 1/len;
   output `rgb = lightColor · CBLightVolume.x · atten · max(N·L, 0)`, `a = 0`. **Diffuse only.**
3. **Material pass** (`material_lightacc_ps.asm`): samples the accumulation at
   `(vPos+0.5)·invScreen`, adds per-vertex ambient (`v1`, SH evaluated in VS), multiplies by
   `fDiffuseColor` (CBMaterial) and a vertex occlusion term, × `albedo·fAlbedoColor`; then fog
   and output encoding (below).
4. **Forward fallback** (`CBBruteForceLightingParam`, e.g. alpha/hair): up to 8 `sLightParamN`
   (5 float4 each: `[0]` pos, `[1]` dir, `[2]` rgb colour + w intensity, `[3].x` start, `[3].y`
   1/len); loop 1 over `[BF0.x, BF0.y)` = point lights with **linear** falloff
   `1 − sat((d−start)·invLen)`, loop 2 over `[BF0.z, BF0.w)` = directional lights. Hair variants
   in S0101 use a single `sLightParam0` (key light) plus SH.
- Ambient: `fSHCoef` (7 float4, c1..c7) = standard 9-coefficient RGB SH (`dp4` linear+const rows,
  quadratic rows on `n.xyzz*n.yzzx`, last row × `(x²−y²)`), the usual D3DX SH packing.
- Shadows: `tShadowMapCombine0/2` with `fShadowProjectNear/Middle/Far` (3 cascades), `fShadowRange`;
  `fLSFactor0..2` + `fLSSunDir` (sun light-scattering). Spot lights use `tSpotLightTexture0..4`
  cookies. Not disassembled yet.

### Output encoding / exposure / fog

- Every material pixel shader ends with `rgb · CBHDRFactor.x` then **linear→sRGB** encode
  (`x ≤ 0.0031308 ? 12.92x : 1.055x^(1/2.4) − 0.055`). There is no filmic curve: the HDR factor
  is a scalar exposure. `fGlobalTransparency` → alpha.
- Auto-exposure (`tonemap_adapt_ps.asm`, `CBToneMapFilter`): 16 taps of a 4×4 log-luminance
  texture for current and previous frames, `exp2(Σ·(−log2e/16))` = `1/geomean`, adapted with
  `lerp(prev, cur, packed0.x)` and scaled by `packed0.y` → that is the HDR factor.
- **Exposure (CPU side, Sweep 96).** The adapt pass output (`1/geomean`, 1×1) is read back with a
  4-frame latency ring by `uToneMapFilter::update` (`FUN_00f87030`) into `mAvgLuminance[vp]`. Per
  viewport (10 slots, enable mask `+0x12`), per frame (not dt-scaled):
  ```
  L   = mAvgLuminance (non-finite → 1/mMidGray)
  k   = L <= cur ? mBtSensitivity : mDkSensitivity
  cur = clamp(cur + (L - cur)*k, mMinLuminance, mMaxLuminance)          // mCurLuminance
  if min < max: a=ln(min+1), b=ln(max+1)
                cur' = exp(curve((ln(cur+1)-a)/(b-a))*(b-a) + a) - 1     // mAdjustCurve, FUN_00e94a10
  mToneMapFactor = 1 / max(mMidGray*cur', 0.001)
  ```
  The binder (vtable slot 18, `0x00f62e10`) writes a 4-float CB from `f = mToneMapFactor[vp]`
  (`f = 1` if `mToneMapType == 0`) and `c = mCompressRange`: `{1/(f·c), f·c, c, 1/c}`. So the
  material `CBHDRFactor.x = mMidGray·cur'/c = mMidGray / geomean(lum)` (Reinhard key), clamped by
  `mMin/MaxLuminance` on the *inverse* luminance. `mToneMapType` 1–4 picks a global shader
  permutation (`+0x3f50/58/60/68`); s1200 uses 1. Neutral point: geomean = mMidGray → factor 1.
- Colour correction (`color_correct_ps.asm`, matrix build `FUN_00f780f0`, compose `FUN_00f80dd0`) **[PARTIAL — viewer implemented, Sweep 97]**: sRGB→linear, `rgb` through the composed matrix, per-channel `pow` gamma, blended by `fColorCorrectColor.w`, depth ramp (`CBColorCorrectFilter.x` start, `.y` scale, `.z` floor), re-encoded to sRGB.
  - **Matrix**: native is row-vector, `out = [r g b 1]·M` (4×4, offset in row 3). `FUN_00f780f0` builds one corrector matrix from `(mType, mFactor, mFactor2)`; identity is `DAT_017a69e0..0x6a1c`.

    | `mType` | operation | params |
    |---|---|---|
    | 0 | skipped (none) | |
    | 2 | per-channel contrast `(c − .5)·2f + .5` | `mFactor.rgb` |
    | 3 | same, on Y only (luma space) | `mFactor.r` |
    | 4 | per-channel saturation toward equal-weight grey `0.33333` (not luma) | `mFactor.rgb` |
    | 6 | per-channel brightness: `f ≤ .5` scales toward black, `> .5` lerps toward white | `mFactor.rgb` |
    | 7 | same, on Y only | `mFactor.r` |
    | 10 | levels `(c − lo)/(hi − lo)` | `mFactor.rgb` = lo, `mFactor2.rgb` = hi |

    Y-space types (3, 7) wrap the matrix as `RGB→YCbCr × M × YCbCr→RGB`, using the constants stored at `DAT_017a6a20` (to YCbCr) and `DAT_017a6a60` (back). The same switch also implements types 1, 5, 8, 9, 11–23 (rotation/hue, offset, warp and skew variants); **no shipped stage uses any of them** (s0101 + s1200–s1202 area filters only contain 2, 3, 4, 6, 7, 10), so they are not ported.
  - **Compose** (`FUN_00f80dd0`): `M = I; for i in 0..4 { if mCorrectorN.enable && type != 0 { M = M · C_i } }` — later correctors apply after earlier ones.
  - **Gamma** is `pow(rgb, fColorCorrectGamma)` **after** the matrix and the blend (shader order: `lrp` with `c9.w`, then `log/mul c10/exp`). The uploader of `c10` was not found, so `mGamma` → `pow` remains a **PLACEHOLDER** (approved 2026-10-26); s1200 areas use 0.95 (global) / 0.9 (most) / 0.8, 0.8, 0.83 (`5_gesui`), s0101 all 1.0.
  - **Not decoded**: the `CBColorCorrectFilter` depth ramp and `fColorCorrectColor.w`. The viewer passes the whole frame at full strength (`CC_BLEND=<0..1>` overrides).
- Fog (`CBFog`): distance fog `fd = sat((viewDepth − Fog1.z)·Fog1.w)·Fog0.w·Fog4.y`, colour Fog0.rgb;
  height fog `fh = sat((worldY − Fog1.x)·Fog1.y)·Fog2.w·Fog4.z`, colour Fog2.rgb;
  `inscatter = lerp(fd·Fog0.rgb, Fog2.rgb, fh)`; lit colour is multiplied by
  `min(1, (1−fd)(1−fh) + …)` then `+ inscatter`. These map to the XFS fog fields in STAGE_LIGHTING.md.

### FBRDFHair (`hair_kajiya_ps.asm`, S0101 variant with tHairShiftMap)

Inputs: `v1` normal (+w = vertex occlusion), `v3` tangent (strand direction), `v2` world pos,
`v4` UV, `vFace`; `s0` tHairShiftMap, `s1` tAlbedoMap, `s2` tGlobalEnvMap (cube), `s3` tSpecularMap.
```
a      = albedo.a * vcol.a * fTransparency;  texkill if a <= CBROPTest.x   (alpha test)
N      = normalize(vFace ? -n : n);  T = normalize(tangent);  E = normalize(camPos - P)
shift  = tex(tHairShiftMap).g - 0.5
T1     = normalize(T + N*(shift + fPrimaryShift));  T2 = normalize(T + N*(shift + fSecondaryShift))
H      = normalize(L + E)                          // L = sLightParam0 dir, colour C = light.rgb*(2-light.w)
e1     = fShininess*fPrimaryExpo*0.5;  e2 = fShininess*fSecondaryExpo*0.5   // Leon: 50, 25
spec_i = smoothstep01(sat(dot(Ti,H)+1)) * (1 - dot(Ti,H)^2)^ei             // Kajiya-Kay sin^2e
spec   = (spec_1*fPrimaryColor + spec_2*fSecondaryColor) * smoothstep01(sat(N·L)) * C
wrap   = sat(N·L*0.75 + 0.25)
diffL  = (SH(N) + light.rgb*light.w*wrap) * fDiffuseColor * occl
alb    = albedo.rgb * fAlbedoColor * lerp(1, fAlbedoBlendColor.rgb, fAlbedoBlendColor.a)  // Leon x1.405
env    = cube(reflect(-E,N)).rgb / cube.a * fReflectiveColor      // RGBM-style divide
F      = lerp(fFresnelSchlick, 1, (1 - N·E)^5)
col    = alb*diffL + (env + spec*fSpecularColor) * specMap.g * occl * F
out    = sRGB(col * HDRFactor),  alpha = a * fGlobalTransparency
```
(`smoothstep01(x)=x²(3−2x)`.) Leon's hair uses BSBlendAlpha + DSZTestWrite: sorted alpha blend with
depth write, combined with the alpha test — together with the front/back card pairs (Sweep90) this
is why native hair has no checker artifacts.

### Porting recipe for the Bevy viewer (ordered by payoff)

**Status (validated 2026-10-25):** `re6_archive/src/shaders.rs` / `src/shaders/re6_hair.wgsl` use an `ExtendedMaterial` Kajiya-Kay shader with directional lights and native MRL maps: `0x34f` shift map and `0x35a` specular map. The active hair material is one-sided; missing maps retain the `StandardMaterial` fallback. Fixed-frame Helena front/back captures show the crown checker removed. Feature/mod architecture: `docs/PLAYER_MODS.md` §4.

**Status (Sweep 92 MRL mapping; Helena follow-up 2026-10-25):** viewer now reads MRL params (`re6_archive/src/mrl.rs` `Mat::blend_state`,
`Mat::feature`, `Mat::globals`; `src/scene.rs` `MrlSurface`): roughness from `fShininess`
(`sqrt(sqrt(2/(n+2)))`, perceptual), `specular_tint` = `fSpecularColor` (hair: `× fPrimaryColor`),
`BSAddAlpha` → `AlphaMode::Add`. `NO_MRL_PARAMS=1` restores the old flat 0.6 roughness for A/B.
Tried and rejected: Bevy `anisotropy_strength` on the hair (any strength >0 blows the skinned hair to
pure white), mapping `fFresnelSchlick` → reflectance (it is 1.0 on every sampled material = no
Fresnel falloff), and decoding the model's unknown tangent field (measured directions were often
not orthogonal to normals and the render was worse). Hair now samples its native shift/specular maps
and uses one-sided rasterization in the active custom material. Fixed-frame front/back captures
show no obvious crown checker or coverage gaps; shadows on/off were byte-identical. Remaining work:
items 1, 2 for non-hair materials, 5, 6, and exact hair blend/depth behavior.

1. **Output space:** native writes sRGB-encoded `linear·exposure`; in Bevy use
   `Tonemapping::None` plus one exposure scalar (auto-exposure = 1/geomean luminance, adapted) to match.
2. **Non-hair materials:** bind `tSpecularMap` (0x35a) as a specular mask (`fSpecularColor·mask.g`),
   and convert Blinn-Phong `fShininess` → roughness (`roughness ≈ sqrt(2/(shininess+2))`). Hair's
   custom shader already samples the green channel; skin's 2nd lobe remains unimplemented.
   **Done (Sweep 100):** mask + `tEnvMap` cube are bound by `SurfaceExt` (`shaders.rs`,
   `shaders/re6_surface.wgsl`, bindings 110–114, claimed per material in `scene.rs::model_materials`).
3. **Hair:** the custom `ExtendedMaterial` now binds the native shift/specular textures and uses
   generated mesh tangents. Still needed for closer parity: `BSBlendAlpha` with depth write and alpha
   test, environment-map contribution, and point/spot hair lobes.
4. **Render states:** honour BS*/DS*/RS* from the MRL header (BSAddAlpha → `AlphaMode::Add`,
   RSMesh vs two-sided raster states → `cull_mode`).
5. **Lights:** point/spot falloff = `(1 − sat((d−start)/len))²` (deferred) — Bevy's inverse-square
   with `range` will not match; use start/len from XFS lights and a custom falloff or tune
   `radius`/`range`. Ambient = SH9 from stage light data (`fSHCoef`) — Bevy `EnvironmentMapLight`
   or an irradiance volume approximation.
6. Fog formula above → Bevy `DistanceFog` (linear start/end) + a custom height-fog term.

## Native pipeline — evidence and limits

### Compiled shader packages

RE6 ships compiled D3D9 shader bytecode in `.spkg` resources; no HLSL/FX source was found in the inspected game assets. For example, `extracted_assets/e4180/sc/DX9/e4180.spkg` (2,640,060 bytes) contains `CTAB`, `vs_3_0` / `ps_3_0` bytecode markers, compiler string `Microsoft (R) HLSL Shader Compiler 9.29.952.3111`, and constant/sampler names. A separate `S0502.spkg` is 8,619,744 bytes and also contains CTAB data. Raw CTAB/stage-token scans are heuristic hits, not reliable shader counts.

The `e4180.spkg` vertex-shader bytecode at offset 180072 disassembles as `vs_3_0`; it transforms positions and normals and passes UV/binormal channels. Pixel-shader bytecode at offset 365324 disassembles as `ps_3_0`; the inspected program declares 2D/cube samplers and samples albedo, normal, environment, depth/light-mask-related inputs before lighting/fog/alpha output. These register uses are not mapped to exact constants unless CTAB metadata identifies them.

CTAB names include `CBMaterial__packed0`, `SSAlbedoMap__tAlbedoMap`, `SSNormalMap__tNormalMap`, `SSSpecularMap__tSpecularMap`, `SSEnvMap__tGlobalEnvMap`, `SSPoint__tDepthMap`, `SSPoint__tLightMaskMap`, `fAlbedoColor`, `fGlobalTransparency`, `fPrimModelAlpha`, `fSHCoef`, fog/HDR/view values, and skinning/displacement parameters. This demonstrates shader inputs, not their complete MRL/runtime binding or final lighting equations.

`nativePC/sa/DX9/CreateSpkg.arc` contains one `sc/DX9/CreateSpkg` entry (type hash `0x02358E1A`); its extracted `SPK\0` payload has `0x6A5489B8` at `+4`, matching the MRL header shader-table hash. The regular `e4180.spkg` header instead has `0x54226A19` at `+4`. **Resolved 2026-10-24:** `0x54226A19` is the AppShaderPackage.mfx hash; the MRL header triple is render states, not a shader id (see top section).

### D3D9 initialization, reflection, and shader-pair construction

- `FUN_00f42bc0` initializes D3D9 through `Direct3DCreate9(0x20)`, creates a device using vtable methods, and checks that pixel/vertex shader support is at least 3.0. Device shader creation/binding is indirect; literal searches for `CreatePixelShader` / `CreateVertexShader` did not locate direct calls.
- `int FUN_01101e80(int param_1,int param_2,undefined4 *param_3);` calls `D3DXGetShaderConstantTable` on bytecode at `param_2 + 8`, enumerates constant metadata, hashes names with `FUN_01100f40`, and packs register/semantic metadata. With `param_1 == 1`, it calls `D3DXGetShaderOutputSemantics`; semantic types `0xC` and `0xA` set packed flags. This is confirmed reflection/layout handling, not the material lighting implementation.
- `FUN_011034c0` invokes that reflection helper for a pair of shader bytecode inputs and assembles their reflected metadata into a shader-pair object. Ghidra's decompiler signature is `undefined8 * __thiscall FUN_011034c0(int param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,undefined4 param_5,undefined4 param_6,undefined4 param_7);`; argument recovery may be incomplete because its caller shows more arguments.
- `void __fastcall FUN_01103830(int param_1);` drains queued shader-related records and, on its ready path, passes paired resource blobs to `FUN_011034c0` before releasing the queue entries. The function also compares a mode string with `Viewer`; its exact branch purpose and owning resource class are unresolved. Data xrefs are `0x016f0238` and `0x01520990`.

The static trace therefore reaches D3D9 capability checks, shader bytecode reflection, paired metadata construction, and compiled package contents. It does **not** yet prove the full ARC resource specialization, the MRL shader-triple-to-package lookup, device shader object creation/binding, or the per-material runtime constants.

## Bevy viewer mapping — [PARTIAL]

`re6_archive/src/mrl.rs::Mat::texture_slots` decodes each MRL C3 sampler command as `(slot_key, texture_index)`. Keys are MFX object ids: `0x347` tAlbedoMap, `0x34a` tNormalMap, `0x35a` tSpecularMap (was mislabelled "mask"), `0x34b` tDetailNormalMap. `Material::mat_texture_by_slot` resolves an exact slot to its `TexRef`; `re6_archive/src/scene.rs::model_materials` now prefers slots `0x347` and `0x34a`, retaining the prior `_BM` / `_NUKI` and `_NM` filename fallback only when the corresponding slot is absent; an unresolved exact slot is not silently replaced by a different texture.

The current viewer creates Bevy `StandardMaterial`: base-color texture or fallback color, normal map, alpha mask threshold `0.5` when the decoded base image has alpha, double-sided alpha surfaces by default, and fixed perceptual roughness `0.6`. Tangents are generated when a normal map or custom hair shader needs them. Hair materials also resolve MRL slots `0x34f`/`0x35a` and use those maps in `HairExt` (group 2 bindings 101–104; hair uniform at 100); the active custom hair material culls back faces, while disabled/missing-map fallback remains unchanged. This is a practical PBR approximation, not a translation of the native D3D9 shader.

The viewer does not yet consume the MRL shader-id triple or most float constants, and does not bind `0x34b` detail, general-purpose specular, environment, depth, or light-mask inputs (hair alone consumes `0x35a`). Runtime `rRenderTargetTexture` composites (including dog-tag text), native shader variants, full fog/HDR/per-material passes, and exact hair blend/depth behavior are also not reproduced. A material whose resolved MRL has no base map remains hidden as before.

### Viewer lighting and Leon hair-card diagnostic (2026-10-23)

`re6_archive/examples/play.rs` already provided a global 3000-lux directional key and ambient fill of 600; the key now has `shadows_enabled: true`. The separate `examples/viewer.rs` already had a 10,000-lux key with shadows and ambient fill 200. This is generic viewer lighting, not native stage-light parity. Sweep86 has since parsed the per-stage XFS area/light data and identified a `LightCtrl` task registration; active-area selection and Bevy binding remain untraced. See [STAGE_LIGHTING.md](STAGE_LIGHTING.md).

Leon head `pl0003` has LOD0 hair-card material slots 6 (`0xa64a6abe`) and 8 (`0xf63dd994`), both using shader triple `[0x23baf165,0xb8139196,0x108cf19f]`. They bind base texture `pl0000_00hair_BM` at C3 slot `0x347` and also reference `pl0000_00hair_MM`, `pl000_00hair_sft2_MM`, `pl_VTF`, and `pl0000_50_hair_MVTF`; roles now known: `0x34f` tHairShiftMap, `0x35a` tSpecularMap, `0x366` tVtxDisplacement, `0x367` tVtxDispMask (see MATERIAL_FORMAT.md §3). `pl_VTF` uses texture format code `0x0e` and `pl0000_50_hair_MVTF` uses `0x28`; neither code is mapped by `TexFormat::from_code`, so do not assign them guessed roles. The viewer currently binds only the base texture for these materials and applies its generic alpha-mask threshold `0.5`.

**Fixed (2026-10-23, Sweep90).** The "checker" was the look of two-sided drawing, not a pattern: the hair cards are authored as front/back pairs: identical vertex positions with reversed winding (and different quad diagonals). Leon `pl0003` slot 8 is the front copy (2208/2208 triangles wound along the vertex normals) of slots 6/7 (2234/2234 wound against them); Helena `pl0103` pairs front/back primitives inside each hair slot 0/1. The viewer drew every cutout double-sided, so both copies covered every pixel; the non-planar quads intersect along the mismatched diagonals and Bevy flips the back-facing copy's normal (darker), so the depth winner alternates per triangle. It is not a texture pattern (the BC3 `_BM` colour/alpha decode cleanly) and not shadows (identical with shadows off). `scene::authored_back_faces` marks a primitive paired when ≥50% of its triangle corners sit on positions also used by oppositely wound triangles (LOD0, non-shadow-shell); `visible_meshes` maps such primitives to material index `slot_count + slot`, a back-face-culled copy of the slot's material appended by `model_materials`. At Sweep90, unpaired cutouts (including Helena hair prims 16/35) stayed double-sided; the later Helena follow-up below found those two still produced crown patches under the custom hair shader. Native cull state is not fully traced; reversed-winding duplicates only make sense with back-face culling. Earlier Sweep85 observations (hiding slot 6 or 8 removes it; depth bias does not) are consistent with this.

### Helena hair follow-up (2026-10-25)

With a fixed pose/camera, `NO_SHADOWS=1` produced a byte-identical image to shadows on. Binding native
MRL slots `0x34f`/`0x35a` reduced the harsh specular checker, but unpaired primitives 16/35 still
left dark crown patches. Hiding both removed the patches; forcing them one-sided removed them without
obvious coverage loss in front and back captures. The final `swap_hair` change applies back-face
culling only to the active `HairMaterial`, so disabled or missing-map StandardMaterial fallback is
untouched. Verified via `scene::tests::helena_head_hair_card_pairs_are_classified` (1/1) and
fixed-frame captures `/tmp/helena-hair-final-front.png` and `/tmp/helena-hair-final-back.png`.

### Bloom (2026-10-27) **[C] native chain decoded, viewer pass implemented**

The native bloom is `uBloomFilter` (vtable `PTR_FUN_016e8290`, ctor `FUN_00f83c80`, XFS key
registration `FUN_00f858e0`, render `FUN_00f83d80`; `FUN_00f83d70` returns the descriptor
`0x186ed74`). Ctor defaults give the object layout: `+0x60` `mpRTBloom[8]`, `+0x70`
`mBloomColor` (float4), `+0x80` `mBloomDispersion` = **8.0f**, `+0x84` `mBloomThrethold` =
**1.0f**, `+0xc9` `mEnable` (byte), `+0xca` a second bool.

**XFS parameters.** `mFilter.mBloom` has only three, plus `mEnable`: `mBloomDispersion`,
`mBloomThrethold`, `mBloomColor`. On s1200 the global area authors `mBloomDispersion = 1`,
`mBloomThrethold = 0.4`, `mBloomColor = [2.0, 1.859426, 1.673469]` (warm, >1 = boost); another
area uses `[1.032629, 1.1, 0.794237]`. So `mBloomColor` is tint × intensity, not a hue-only knob.

**CPU kernel (`FUN_00f83d80`).** The blur walks a 4-level pyramid whose render targets are
`screensize / (4 << level)` — 1/4, 1/8, 1/16, 1/32 — over two chains (`BloomTemp0..3`,
`GlareTemp0..3`). Per level it builds 8 gaussian weights `w(i) = exp(-(i·s)² / σ)` with
`s = (1 << (3 - level)) * 0.25` (= 2, 1, 0.5, 0.25) and `σ` taken from the pass-settings struct at
`+0x30`, normalized so that `w0 + 2·Σ w(1..7) = 1`. Tap offsets are `i / width` and `i / height`
for `i = 1..7` with a half-pixel centre shift, i.e. a **15-tap separable kernel per level** whose
reach doubles per level (≈±7 px of full-res width at level 0 up to ≈±56 px at level 3). The filter's
constant buffer `CBBloomFilter__packed0` is 4 floats: `.xyz` = `mBloomColor`, `.w` =
`mBloomThrethold`. (The asm packs offsets and weights into one interleaved stack constant block;
that exact interleave was not transcribed — the kernel shape above is what matters for a port.)

**Shader chain (spkg blobs).** Bright pass: point-sample the base map, unpremultiply alpha, apply
`CBHDRFactor` (i.e. threshold is applied **after** exposure), hue-preserving peak extraction on
`max(rgb)` against `CBBloomFilter.w`, then multiply by `CBBloomFilter.xyz`. Blur: the vertex shader
emits 7 texcoord pairs (`o2..o8`, `.xy`/`.zw`) = 14 taps at `±fBloomGaussOffsets[0..6]` with
`fBloomGaussWeights`, plus a half-pixel shift. Composite: `decode(base)·HDRFactor + decode(bloom)`,
linear→sRGB encode — an additive add-back, not an energy-conserving mix.

**Viewer mapping [PARTIAL].** `stage_light::StageBloom` (replacing the unused
`Area::bloom_threshold`) parses threshold/dispersion/colour from `mFilter.mBloom` when `mEnable`,
and `examples/play.rs` inserts Bevy's `Bloom` on the camera: `intensity` = Rec.709 luminance of
`mBloomColor` (≈1.88 for the warm global tint, 1.06 for the neutral one), `low_frequency_boost = 0`,
`composite_mode = Additive`, `prefilter.threshold` = the authored value **unscaled**,
`threshold_softness = 0` (native compares hard). Unscaled is correct: the viewer's HDR buffer is
already native-linear (`NATIVE_TO_NITS` ×1000 on lights is cancelled by the camera EV), and a s1200
sweep confirms 0.4 is the authored knee — RMSE vs bloom-off 0.026 at buffer threshold 0.4, 0.13 at
0.2, 0.003 at 0.8, ~0 at 1.6.

Not reproduced: per-level σ / `mBloomDispersion` (Bevy's mip chain has no per-level gaussian), the
hue tint (Bevy's additive `intensity` is a scalar), the quarter-res 4-level pyramid (Bevy uses 6
half-res mips and a parametric scatter curve), and post-exposure thresholding — Bevy applies
exposure at tonemapping, after bloom, so the deviation grows with the auto-exposure factor.
Env: `NO_RE6_BLOOM=1`, `BLOOM_THRESHOLD=<native-linear>`, `BLOOM_INTENSITY=<scalar>`.

## Future extension points

1. ~~MRL triple → spkg mapping~~ (done: render states + c0 feature permutation). Remaining: hash/key that picks a specific spkg blob from the feature set (not needed for a port — reimplement the math).
2. ~~CTAB→constants~~ (done via MFX member offsets + `GlobalsN` packing). ~~Bloom~~ (done: bright
   pass, 4-level 15-tap gaussian pyramid and additive composite decoded, viewer pass shipped — see
   "Bloom (2026-10-27)"). Next shaders to disassemble: shadow cascade receive, spot light cookie
   volume, SH ambient VS, standard FBRDF (non-hair) spec, water, `CBLightShaft`/god rays, DOF
   (`mBokeh`: `mFocal` 1000, `mNear` 200, `mFar` 200000, `mFocalLength` 0.8, `mScale` 0.02,
   `mAlphaScale` 10, `mMipScale` 0.5, enabled even in gameplay).
3. If needed, add a Bevy custom `Material`/shader for verified features (e.g. masks, specular/environment response, alpha/rim/hair passes); avoid speculative code in `StandardMaterial` that would be replaced later.
4. Implement render-target materials only with a verified producer/composite path; static `.tex` substitution is not equivalent.

## Verification

- Final `cargo check --release --features viewer --example play` passed with no warnings; `cargo test --release --features viewer --example play` passed (82/82); `cargo test --release --features viewer --lib mrl::tests::decode_dogtag_materials` passed (1/1), checking slots `0x347`, `0x34a`, and `0x35a` resolve to `dogtag_BM`, `dogtag_NM`, and `dogtag_MM`. `git diff --check` passed. The 2026-10-23 viewer warning/shadow/hair follow-up is recorded as Sweep85.
- `cargo fmt --all -- --check` is non-clean because of pre-existing repo-wide formatting differences; no broad reformat was applied. Viewer captures used only headless Xvfb/software Vulkan; no host display was launched and no native shader parity test was performed. Command provenance for native calls is in `ghidra-scripts.md`; Sweep84 is in `RESWEEPS.md`.
