# RE6 `.mrl` Material Library Format — MT Framework, version 33 (0x21)

> **Status:** [PARTIAL] `re6_archive/src/mrl.rs` parses headers, texture references, and C3 sampler slots; `re6_archive/src/scene.rs` binds verified base/normal slots to Bevy `StandardMaterial`. Native shader-variant selection and constant semantics remain [STATIC ANALYSIS ONLY]. See [SHADER_PIPELINE.md](SHADER_PIPELINE.md) for native evidence and limits.

MT Framework material library. An `.mrl` sits beside its `.mod` and names the textures
(and shader parameter blocks) the model uses. Validated across 40 extracted samples
(357 texture records). All multi-byte fields are **little-endian**. Confidence:
**[C]** confirmed, **[P]** probable, **[?]** open.

The parser (`re6_archive/src/mrl.rs`) decodes the header and the **texture table** — the
authoritative, engine-referenced texture list per model — which lets the viewer bind real
textures instead of globbing sibling `.tex` by filename suffix.

---

## 1. Header — 28 bytes (`0x00`..`0x1C`)

| off | type | field | notes |
|----|------|-------|-------|
| `0x00` | `char[4]` | **magic** `"MRL\0"` | **[C]** |
| `0x04` | `u32` | **version** = `33` (`0x21`) | **[C]** all RE6 samples |
| `0x08` | `u32` | **material_count** | **[C]** |
| `0x0C` | `u32` | **texture_count** | **[C]** |
| `0x10` | `u32` | shader-table hash | **[C]** const `0x6A5489B8` in corpus |
| `0x14` | `u32` | **texture-table offset** | **[C]** always `0x1C` |
| `0x18` | `u32` | **material-table offset** | **[C]** = `0x1C + texture_count*76` |

## 2. Texture table

`texture_count` records of **stride 76 bytes** at the texture-table offset (`0x1C`).

| off | type | field | notes |
|----|------|-------|-------|
| `+0x00` | `u32` | **type hash** | **[C]** `0x241F5DEB` rTexture (`.tex`), `0x7808EA10` rRenderTargetTexture (`.rtex`) |
| `+0x04` | `u32` | `0` | **[C]** always zero across 357 records |
| `+0x08` | `u32` | `0` | **[C]** always zero across 357 records |
| `+0x0C` | `char[64]` | **virtual path**, NUL-terminated | **[C]** backslash-separated, no extension |

The path is a virtual asset path (e.g. `effect\mod\001d\md001d_BM`); its final component
(`md001d_BM`) is what the loose `.tex` files are named on disk. Role is encoded by suffix:
`_BM` base/diffuse map, `_NM` tangent-space normal map, `_MM` specular mask (bound as `tSpecularMap`, see §3), `_AM` alpha maps.

## 3. Material table — structure decoded [verified], semantics partial

Immediately after the texture table (`mat_off = 0x1C + texture_count*76`) sit `material_count`
fixed **60-byte (`0x3c`) headers**, contiguous:

| off | type | field |
|-----|------|-------|
| 0x00 | u32 | `name_hash` — shared/default material-class hash (`0x5fb0ebe4` across the corpus) |
| 0x04 | u32 | `id_hash` — unique per material |
| 0x08 | u32 | param-block byte size |
| 0x0c | u32 | BlendState ref (e.g. `BSBlendAlpha`) — was "shader id [0]" |
| 0x10 | u32 | DepthStencilState ref (e.g. `DSZTestWrite`) |
| 0x14 | u32 | RasterizerState ref (e.g. `RSMesh`) |
| 0x18 | u32 | `flags` — **low byte = command count** (exact match, all samples) |
| 0x1c | u32 | `flags2` (`0x90900000` vs `0x8b800000`, correlates with shader type) |
| 0x34 | u32 | **absolute file offset** to this material's param block |

**Param block** (at `+0x34`, length `+0x08`): `N` 12-byte command records (`N = flags & 0xff`)
followed by the float constant buffer (the remainder, always a multiple of 4). Command record:
first 4 bytes LE = header (low byte = tag `0xc0`..`0xc3`; upper 24 bits = `0xcd` + a 16-bit
param-name id fragment), then an 8-byte value payload (two 4-byte words). The last material's
block ends exactly at EOF. Verified on all 22 corpus samples.

**Name/ID encoding (decoded 2026-10-24) [C].** Every 32-bit reference in an MRL (the header
"shader triple", each command header, and command payload words naming a feature/option/CB/sampler)
is `(jamcrc(name) & 0xFFFFF) << 12 | mfx_id`, where `jamcrc = ~zlib.crc32` and `mfx_id` is the
12-bit object index in `nativePC/system/app_shader/AppShaderPackage.mfx` (see
[SHADER_PIPELINE.md](SHADER_PIPELINE.md) §MFX). The old "slot key = `header >> 20`" is the mfx id
read from the wrong shift; it happens to be unique. Names resolve exactly through the MFX string table.

- Header `0x0c/0x10/0x14` are **not** shader ids: they are BlendState / DepthStencilState /
  RasterizerState objects. Leon hair `[0x23baf165,0xb8139196,0x108cf19f]` = `BSBlendAlpha`,
  `DSZTestWrite`, `RSMesh`. Also seen: `BSSolid`, `BSAddAlpha`, `DSZTest`.
- Command tag `c0` = **feature selection**: word2 = feature (`FBump`, `FBRDF`, `FAlbedo`, …),
  word1 = chosen option (`FBumpHair`, `FBRDFHair`, `FAlbedoMapModulate`, …). The set of c0
  commands is the shader permutation key (which compiled ps/vs variant in the `.spkg`).
- `c1` = constant buffer: word2 = CB id (`$Globals` 0x14c, `CBMaterial` 0x1ea,
  `CBVertexDisplacement` 0x22f, `CBVertexDisplacement2` 0x230, `CBColorMask`…), word1 = byte
  offset of that CB's values inside the material's float block. Member layout comes from the MFX.
- `c2` = sampler state (`SSAlbedoMap`, `SSNormalMap`, …).
- `c3` = texture: word2 = texture-variable id, word1 = **1-based texture-table index** (0 = unbound).

| mfx id | texture variable | notes |
|---|---|---|
| `0x347` | `tAlbedoMap` | `_BM` |
| `0x34a` | `tNormalMap` | `_NM` |
| `0x35a` | `tSpecularMap` | `_MM` — **specular mask, not a generic mask** (shader reads `.g` as spec intensity) |
| `0x34b` | `tDetailNormalMap` | detail normal |
| `0x348` | `tAlbedoBlendMap` | |
| `0x34f` | `tHairShiftMap` | `_sft*_MM`; `.g − 0.5` shifts hair tangent |
| `0x366` | `tVtxDisplacement` | `pl_VTF` (fmt 0x0e), vertex-texture fetch |
| `0x367` | `tVtxDispMask` | `*_MVTF` (fmt 0x28) |

**Constant blocks (key offsets, float index):** `$Globals` (84 floats): fAlbedoColor@0(3),
fAlbedoBlendColor@4(4), fDetailNormalPower@8, fDetailNormalUVScale@9, fPrimaryShift@12,
fSecondaryShift@13, fParallaxFactor@14, fLightMapColor@20(3), fThinMapColor@24, fThinScattering@27,
fIndirectOffset@28(2), fIndirectScale@30(2), fFresnelSchlick@32, fFresnelSchlickRGB@33(3),
fSpecularColor@36(3), fShininess@39, fEmissionColor@40(3), fAlphaClipThreshold@43,
fPrimaryExpo@44, fSecondaryExpo@45, fPrimaryColor@48(3), fSecondaryColor@52(3), fAlbedoColor2@56,
fSpecularColor2@60, fFresnelSchlick2@63, fShininess2@64, fTransparencyClipThreshold@68(4),
fBlendUV@72, fAlbedoBlend2Color@76(4), fDetailNormalU_VScale@80(2). `CBMaterial`:
fDiffuseColor@0(3), fTransparency@3, fReflectiveColor@4(3), fTransparencyVolume@7,
fUVTransform@8(2×4), fUVTransform2@16, fUVTransform3@24. `CBVertexDisplacement`: fVtxDispStart,
fVtxDispScale, fVtxDispInvArea, fVtxDispRCN, fVtxDispTiltU, fVtxDispTiltV.

**Worked example — Leon head `pl0003_0.mrl`** (`python3 tools/shader/mrl3.py <mrl> 7`):
- mat 7 (`0xf63dd994`, front hair cards): BSBlendAlpha/DSZTestWrite/RSMesh; FBump=FBumpHair,
  FBRDF=FBRDFHair, FAlbedo=FAlbedoMapModulate, FUVAlbedoBlendMap=FUVViewNormal,
  FTransparency=FTransparencyAlpha, FAmbient=FAmbientSH, FSpecular=FSpecularMap,
  FVertexDisplacement=FVertexDisplacementCurveUV (but fVtxDispScale=0 → no-op).
  Textures: tAlbedoMap=pl0000_00hair_BM, tSpecularMap=pl0000_00hair_MM,
  tHairShiftMap=pl000_00hair_sft2_MM, tVtxDisplacement=pl_VTF, tVtxDispMask=pl0000_50_hair_MVTF.
  Constants: fPrimaryShift=-0.1, fSecondaryShift=1, fPrimaryExpo=0.2, fSecondaryExpo=0.1,
  fShininess=500, fSpecularColor=1, fPrimaryColor=(0.36,0.288,0.24),
  fSecondaryColor=(0.26,0.236,0.14), fAlbedoBlendColor=(2.5,2.5,2.5,0.27), fFresnelSchlick=1.
- mat 8 (`0x90685e3a`): same features but BSSolid, no shift map, default constants (the opaque
  inner hair shell).
- mat 4 (head skin): FColorMaskAlbedoMapModulate, FBumpDetailNormalMap, FShininess=FShininess2,
  FSpecular=FSpecular2Map, tAlbedoBlend2Map=pl_Blood_BM (blood overlay, FUVSecondary);
  fSpecularColor 0.25 / fShininess 40 plus second lobe fSpecularColor2 5 / fShininess2 800.
- mat 5 eye fShininess 1000; mat 6 eye cover BSAddAlpha + FReflectGlobalCubeMap + FFresnelSchlick.

Viewer status: `Mat::texture_slots()` yields `(mfx_id, texture_index)`; `scene.rs::model_materials`
binds `0x347`/`0x34a` only (with `_BM`/`_NUKI`/`_NM` suffix fallback), plus the hair feature's own
`0x35a`/`0x34f` for `FBRDFHair` materials. `0x34b`, hair samplers on non-hair materials, render
states, features and constants are not yet consumed — see SHADER_PIPELINE.md "Porting recipe".
Tests: `decode_material_table`, `decode_dogtag_materials`.

**Slot census over the extracted corpus (Sweep 99: 325 `.mrl`, 2322 materials), i.e. what the
viewer currently drops on the floor:**

| slot / feature | materials | current viewer |
|---|---|---|
| `tAlbedoMap` | 2282 | bound ✅ |
| `FUV...` (4 UV-set features) | 4633 | primary UV only |
| `FDiffuseVertexColorOcclusion` | 1249 | **ignored** — vertex colour is not even decoded (MODEL_FORMAT vertex-layout table has two unresolved offsets) |
| **`tSpecularMap`** (`_MM`) | **1210** (`FSpecularMap` 1191, `FSpecularDisable` 1041) | ✅ `spec_mask` feature (`re6_surface.wgsl`): `reflectance *= √mask.g` (Bevy F0 = 0.16·r²); `FSpecularDisable` → `specular_tint` black, no mask |
| `tNormalMap` | 1131 | bound ✅ |
| **`tEnvMap` → `FReflectCubeMap`** | **971** (42% of all materials) | ✅ `env_map` feature: cube (layout `0x6000`, TEXTURE_FORMAT.md §1) sampled at world `reflect(-V,N)`, `rgb/a · fReflectiveColor (CBMaterial @4) · mask.g`, added after lighting. **[INFERRED]** for non-hair (formula from the hair PS); no lightmap-occlusion term yet, so shadowed floors over-reflect. `FReflectGlobalCubeMap` (134) and the 301 `XfEnvCube` stub slots stay unbound |
| `FFresnelSchlick` | 1177 | only inside the hair WGSL |
| `FUVTransformOffset` | 991 | ignored (no `fUVTransform` upload) |
| `FTransparencyAlpha` | 349 | `StandardMaterial` alpha mode only |
| `FDiffuseConstant` | 249 | ignored (`fAlbedoColor`) |

---

## 4. Render-target textures & decal planes

A `.mrl` texture record with type hash `0x7808EA10` is an **`rRenderTargetTexture`** — a
surface drawn *at runtime*, not a static `.tex` on disk. `dogtag.mrl` carries one: the
stamped dog-tag **text** is rendered to this target each frame and mapped onto thin decal
quads in `dogtag.mod`. A static viewer has no such target, so those quads cannot be textured
correctly and are skipped (see `MODEL_FORMAT.md` §4b and [SHADER_PIPELINE.md](SHADER_PIPELINE.md)). The material param blocks are decoded structurally (§3), but reproducing the runtime text composite still needs the shader-parameter semantics and verified render-target producer/composite path, so it remains out of scope for the current static preview [PARTIAL].

---

## 5. Locating a model's `.mrl` — costume texture packs **[C]**

RE6 does **not** always keep a model's materials next to it. `uPl00LeonUsa/.../model/pl0000.mrl` is a
**28-byte empty stub** (0 materials), so the viewer used to log `no _BM texture found`. Leon's real body
materials ship in the costume packs `nativePC/arc/DX9/uPlTex0000_{0,1,2}.arc`. Each pack holds
`data/chara/pl/pl0000/model/pl0000_<costume>.mrl` (5 materials, 17 textures: jacket/shirt/pants/hand
`_BM`/`_NM`/`_MM`, a detail map, plus the shared `data\chara\textures\pl_VTF` and `pl_Blood_BM`). The head,
accessories and hands are separate packages with their own `.mod`/`.mrl`
(`uPl00HeadLeonUsa` → `pl0003`, `uPl00AcHeadLeonUsa`, `uPl00HandLeft/RightLeonUsa` → `pl0002`/`pl0001`).

Unpack with `python3 unpack_arc.py <extracted_assets> re6_type_map.cfg <arcs...>`.

`re6_archive::assets` resolves this across unpacked packages:
- `VirtualPath::split(path)` splits an extracted path into `<root>/<package>/<virtual path>`. The
  virtual path starts at the first `data|effect|soft|system|sound` component.
- `ResolvedMaterial::for_model(model_path, costume)` tries `<stem>.mrl` in every package (skipping
  empty stubs), then `<stem>_<costume>.mrl`.
- `texture_path(&TexRef)` maps a texture-table virtual path to the `.tex` file in any package.

The viewer selects the costume with `COSTUME=<n>` (default 0) and falls back to a sibling `*_BM.tex`
glob when no `.mrl` resolves. Test: `leon_body_material_resolves_across_packages`.

**Viewer use (Sweep 92):** `re6_archive/src/mrl.rs` exposes `Mat::blend_state()` (header +0x0c & 0xfff), `Mat::feature(F_BRDF)` (c0) and `Mat::globals(index, n)` ($Globals via c1; offset is from the param-block start, so subtract `commands.len()*12`). Consumed by `scene.rs` `MrlSurface`.
