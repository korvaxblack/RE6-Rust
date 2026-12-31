# RE6 `.mod` (rModel) Format — MT Framework, version 211 (0xD3)

> **Status:** [IMPLEMENTED] supported `.mod` parsing, rig construction, and viewer skinning are in `re6_archive/src/model.rs` and `bevy_bridge.rs`; unverified layout semantics/engine behavior remain static research (see §10) rather than implemented native rules.

Derived empirically from 18 sample `.mod` files (Phase 1 extraction) and cross-checked
against the MT Framework resource pipeline (`RESOURCE_PIPELINE.md`). All multi-byte
fields are **little-endian**. Confidence is marked per field:
**[C]** confirmed (consistent across all samples + arithmetic closure), **[P]** probable,
**[?]** unverified.

`.mod` is loaded through the generic sResource path: the resource object's vtable `+0x28`
method parses this layout (see `RESOURCE_PIPELINE.md` §4). The `rModel` class string is at
`016e6b38` but is **reflection-only** (DATA xref from `014d34b0`) — no direct code call
site, so the layout here comes from the file bytes, not a decompiled parser.

---

## 1. Header — 128 bytes (`0x00`..`0x80`)

| off | type | field | notes |
|----|------|-------|-------|
| `0x00` | `u8[4]` | **magic** = `"MOD\0"` (`0x00444F4D`) | **[C]** |
| `0x04` | `u16` | **version** = `211` (`0xD3`) | **[C]** all RE6 samples |
| `0x06` | `u16` | **boneCount** | **[C]** 0 (rigid) .. 32 in samples |
| `0x08` | `u16` | **meshCount** (primitive/sub-mesh count) | **[C]** authoritative length of the mesh table (dogtag 32, sm1710 30, md0000 3) |
| `0x0A` | `u16` | **materialCount** (entries in sibling `.mrl`) | **[C]** |
| `0x0C` | `u32` | **vertexCount** (total) | **[C]** = Σ primitive vcount |
| `0x10` | `u32` | **indexCount** (total) | **[C]** = `3 × faceCount` |
| `0x14` | `u32` | **faceCount** (triangles) | **[C]** |
| `0x18` | `u32` | **vertexBufferSize** (bytes) | **[C]** = `indexOffset − vertexOffset` |
| `0x1C` | `u32` | reserved (`0`) | **[C]** |
| `0x20` | `u32` | **groupCount** | **[C]** = 25 on pl0000 (matches the `0x28` group table size); small (6) on effect/decal samples |
| `0x24` | `u32` | **bonesOffset** / `ptr_bone` (= `0x80`) | **[C]** verified pl0000 + sm1710 |
| `0x28` | `u32` | **groupsOffset** (group/bounds records, 32 B each) | **[C]** = 0x2190 on pl0000; `0x20` records, ends exactly at `0x2C`. **NOT** a bone remap table (earlier draft mislabeled it `ptr_bone_map`) |
| `0x2C` | `u32` | **texture/material section offset** | **[C]** = 0x24b0 on pl0000 (right after the group table) |
| `0x30` | `u32` | **meshTableOffset** (primitive descriptors) | **[C]** |
| `0x34` | `u32` | **vertexBufferOffset** | **[C]** |
| `0x38` | `u32` | **indexBufferOffset** | **[C]** = vertexOffset + vertexBufferSize |
| `0x3C` | `u32` | **indexBufferEnd** (≈ fileSize − 4) | **[C]** |
| `0x40` | `f32[4]` | **bounding sphere** (center xyz, radius) | **[P]** |
| `0x50` | `f32[4]` | **AABB min** (xyz, pad) | **[P]** |
| `0x60` | `f32[4]` | **AABB max** (xyz, pad) | **[P]** |
| `0x70` | `u32` | low LOD distance? (`1000`) | **[?]** constant in samples |
| `0x74` | `u32` | high LOD distance? (`3000`) | **[?]** |
| `0x78` | `u32` | flags (`1`) | **[?]** |
| `0x7C` | `u32` | `0xCDCD0000` (MSVC uninit filler) | **[C]** padding to `0x80` |

**Offset-chain closure (verified all 18 files):**
```
vertexBufferOffset(0x34) + vertexBufferSize(0x18) == indexBufferOffset(0x38)
indexBufferEnd(0x3C) == fileSize - 4
indexBufferOffset(0x38) + indexCount(0x10) * 2  <= indexBufferEnd(0x3C)
```
The index buffer is **4-byte aligned**: `indexBufferEnd - (indexOffset + indexCount*2)` is
0..3 pad bytes (0 when already aligned, e.g. md0000; 2 for md001f_02). The strict
`indexOffset + indexCount*2 == EOF-4` only holds for already-aligned models.

---

## 2. Section order

```
0x00  header (128 B)
0x24off  bones            : boneCount * 24 B info structs, then boneCount * 64 B local
                             matrices, then boneCount * 64 B absolute (bind) matrices (§7)
         lmt remap         : 256 B remap table, immediately after the absolute matrices at
                             bonesOff + boneCount*24 + boneCount*128 (= 0x2090 on pl0000).
                             NOT pointed to by any header field. LMT bone_id -> skeleton index.
0x28off  groups/bounds     : groupCount(0x20) * 32 B records (= 0x2190 on pl0000)
0x2Coff  texture/material  : (= 0x24b0 on pl0000)
0x30off  mesh table        : exactly meshCount primitive descriptors (48 B each)
0x34off  vertex buffer     : vertexBufferSize bytes (per-primitive stride via layout hash)
0x38off  index buffer      : indexCount * u16
EOF-4    4-byte trailer
```

---

## 3. Primitive (sub-mesh) descriptor — 48 bytes **[C]**

The mesh table at `meshTableOffset` is an array of 48-byte descriptors. **Parse exactly
`meshCount` (header `0x08`) entries.** The `0x00` word is a group/flag value, **not** a
`0xFFFF` terminator — it varies per model (`0xFFFF`/`0xFDF7`/`0x1020`…). A marker-terminated
loop stops early on character models (sm1710 would yield 1 of 30 prims); dogtag only worked by
luck (its first 32 words happened to be `0xFFFF`).

| off | type | field | notes |
|----|------|-------|-------|
| `0x00` | `u16` | marker / group-flag word | **[P]** NOT a sentinel. `0x1020`/`0x0000` = UV-less shadow/proxy shell (see §3.1) |
| `0x02` | `u16` | **vertexCount** (this primitive) | Σ over prims == header vertexCount **[C]** |
| `0x04` | `u8`  | **id** (sequential part index) | **[C]** 0,1,2,… — NOT the material |
| `0x05` | `u16` | **material** = slot `<< 4` (`material_index()` = `>> 4`); slot indexes the header material-id table, §3.2 | **[C]** |
| `0x07` | `u8`  | **LOD** bitmask | **[C]** `0x01` LOD0, `0x02` LOD1, `0x03` LOD0+1, `0xFC` LOD2+, `0xFF` all |
| `0x08` | `u16` | flags | **[P]** |
| `0x0A` | `u8`  | **blockSize** = vertex **stride** in bytes | **[C]** authoritative stride (Blender `blocksize`); equals the hash-implied stride on every sample |
| `0x0B` | `u8` | pad | **[P]** |
| `0x0C` | `u32` | **vertexSub** (base += stride × vertexSub) | **[C]** Blender `vertexsub` |
| `0x10` | `u32` | **vertexOffset** (byte offset into vertex buffer) | **[C]** Blender `vertexoffset` |
| `0x14` | `u32` | **vertexLayoutHash** | selects attribute offsets (normal/uv), not stride **[C]** |
| `0x18` | `u32` | **indexStart** (offset into index buffer, in indices) | **[C]** |
| `0x1C` | `u32` | **indexCount** (this primitive, index count not tri count) | max(start+count) == header indexCount **[C]** |
| `0x25` | `u8` | **boneRemapId** (index into skeleton remap table) | **[P]** |
| `0x20` | `u8[16]` | tail: vertex base / bone remap / bounds | **[P]** |

**Vertex base (reference importer's seek):** `vertexBufferOffset + vertexOffset + blockSize ×
vertexSub`. Equals a naive running cursor for contiguous buffers (verified for dogtag/md0000/
sm1710) but is robust to the shared-buffer layout dogtag uses (prims 3..31 share
`vertexOffset=328` and index via `vertexSub`).

**Field map confirmed** against the MT Framework Blender importer's `MODMeshPartv2`
(`mt_framework_import/mod_format.py`, RE6 ver211 path): `id`@0x04, `material`@0x05 (u16),
`LOD`@0x07, `blockSize`@0x0A, `vertexsub`@0x0C, `vertexoffset`@0x10, `blocktype/hash`@0x14,
`FaceOffset`@0x18, `FaceCount`@0x1C. Stride is read from `blockSize`, not divided out.

**Verified closure (4 models):** `md0000` 3 prims Σvc=64; `md0026_00` 7 prims Σvc=956;
`md0009` 8 prims Σvc=357; `md001e_00` 1 prim vc=36 — all match header counts exactly, and
`max(indexStart+indexCount)` equals header `indexCount` in every case.


### 3.1 Which primitives to draw (pl0000 case study) **[C]**

`pl0000.mod` has 103 primitives but most are not meant to be seen together:

- **LOD bitmask** (`0x07`): drawing every primitive stacks LOD0, LOD1 and LOD2+ copies of the same
  body on top of each other (z-fighting). Draw only `lod & 1` (`ModPrimitive::in_lod0`).
- **Shadow / proxy shells** (`marker` `0x1020` or `0x0000`, layouts `0cb68015` / `b0983013` /
  `db7da014`): **no UV channel** (0cb68015 bytes: pos snorm16×3 @0, pad @6, bones u8×4 @8,
  weights u8×4 @12 summing to 255, normal @16). They exactly overlap the textured body (100 % of
  their vertices lie on LOD0 textured geometry). Bevy's Mikktspace tangent generation fails on
  them (`MikktspaceError`: every triangle degenerate in UV space). Skip with
  `ModPrimitive::is_shadow_shell`. Corpus survey: only pl0000 uses these markers; visible pl0000
  parts are `0xFDF7`/`0xE6C8`, and every other model uses `0xFFFF`.
- **Special-pass shells** (`marker 0xE6C8` with `lod 0xFF`, `ModPrimitive::is_special_pass`). Each
  character model has one whole-body shell (layout `14d40020`, ~40 bones; pl0000 #51 pants material,
  pl0100 #38 skin, heads pl0003 #10 / pl0103 #183 `earLight` material) plus the `a8fab018` both-hands
  mesh (pl0000 #50, pl0100 #11). Every weapon has one small piece around the grip whose material has
  no albedo. These are not colour geometry: drawn textured, Helena's shells show through her shirt
  and face as black patches. The viewer skips them (`SPECIAL_PASS=1` draws them). Their native pass
  is unidentified.
- The viewer applies both filters plus the planar-decal and duplicate filters; pl0000 → 35 drawn
  primitives, every one with valid tangents (test `lod0_visible_primitives_all_have_uvs`).
- **Open:** material 4 (skin, `68b3d093`) has ~15 copies of 508/560-vertex `a8fab018` LOD0+1
  meshes (prims 77-91). These are probably hand-pose variants the game switches at runtime. They are
  deduplicated only when byte-identical.

### 3.2 Material slot → `.mrl` material **[C]**

The header `groups_offset` (`0x2C`) points to `material_count` `u32`s: the **material-id table**.
Entry *k* is the `id_hash` (+0x04) of the `.mrl` material used by slot *k*. It is **not** the `.mrl`
order (pl0000 slot 0 = `6390b116` = jacket = `.mrl` material 1). `Model.material_ids` exposes it;
`Material::mat_by_id` resolves it. See `MATERIAL_FORMAT.md` §5 for locating the `.mrl` itself.


### 3.3 Character parts — head & hands are separate `.mod`s on the body skeleton **[C]**

Leon is split across packages that share one virtual directory (`data/chara/pl/pl0000/model/`):

| model | package | bones | role |
|---|---|---|---|
| `pl0000` | `uPl00LeonUsa` | 54 | body (no head, no articulated hands) |
| `pl0003` | `uPl00HeadLeonUsa` | 52 | head: shares ids 2/3/4/5/10 (spine3, neck, head, clavicles) + 47 face bones (ids 100-164) |
| `pl0001` | `uPl00HandRightLeonUsa` | 17 | right hand: root id **8** (wrist) + 16 finger bones (ids 24-39) |
| `pl0002` | `uPl00HandLeftLeonUsa` | 17 | left hand: root id **13** (wrist) + finger bones |

Their materials follow the body's costume-pack rule: `pl000N.mrl` beside each is an empty stub, while
the real one is `uPlTex0000_<c>/…/pl000N_<c>.mrl`.

**Two authoring spaces, one binding rule** (probe_parts / probe_partbind):
- **Head**: root local = model-space bind. Composed globals of the shared bones equal the body's exactly,
  and `absolute` = `bind⁻¹·D` with the head's own dequant (scale 192.1, bias = its aabb_min).
- **Hands**: authored **wrist-local**. The root (wrist) has an identity local, the vertices span
  x ∈ [-18, 1] around the origin, and the dequant is the hand's own (23.09). `body_global(wrist)·absolute`
  is still `[s·I | bias]`, so the hand's `D` is expressed in the body's wrist frame.

`bevy_bridge::build_part_rig(part_bones, body_bones) -> PartRig` binds either kind:
- Shared ids reuse the body joint (`PartJoint::Body`), so the body animation drives them.
- Part-only bones become child joints holding their stored local (`PartJoint::Own`).
- **Ids are not globally unique:** a shared id only maps to the body joint if the bind positions agree
  (within 0.5 cm, after the root offset). Helena's head `pl0103` uses ids 120/121/122 for facial
  joints near the eyes, while her body `pl0100` uses them for chest/collar joints about 30 cm lower.
  Binding by id alone skinned her eyes to the collar. Test `part_rig_shares_only_bind_matching_ids`.
- The inverse binds are the part's **own** composed globals.

At bind every part skin matrix is then one constant: identity for the head, the wrist bind for a hand.
Test: `parts_attach_to_body_rig` (constant skin; hand verts within 15 units of the body wrist).

**Body hand variants are replaced by the hand parts.** `pl0000` LOD0 carries 22 rigid hand meshes on
the skin material (11 left/right pairs of 508/≈560 verts, `lod 0x03`, each weighted 100 % to wrist 8 or
13). These are probably fixed finger poses for when the articulated hands are not loaded. There is also
one 448-vertex both-hands mesh (`lod 0xFF`). A part that shares **only its root** with the body is a
*socket* (`PartRig::socket`). The viewer drops every body primitive that is `rigid_on(&sockets)`:
exactly those 23 meshes.

**Rendering notes.**
- `pl0003` material `aa7e46ec` binds only `pl0000_00_earLight` (format `0x28`, undecoded) and has no
  `_BM`. Drawn untextured it paints grey over the face, so the viewer hides `.mrl` materials without
  albedo. Helena's copy is named `pl0100_00_earLight_BM` and passes that test. Its only primitive is
  the head special-pass shell, which `is_special_pass` drops.
- Hair, eyelash and tear `_BM` are BC3 and need alpha-masked drawing; double-sided except where the
  model supplies the back side itself (hair cards: front/back primitive pairs, which must be culled).
- Skinned meshes need `NoFrustumCulling`, because Bevy culls with the unskinned AABB and wrist-local
  hands sit at the mesh-space origin.
- Open: the face bones (100-164) are driven by a separate face LMT (`pl0000FaA.lmt` in the head
  package). The head part has 214 primitives, of which the 28/29 LOD0 hair-card meshes on
  materials 6/8 are drawn. Hair cards ship as front/back pairs (same positions, reversed winding);
  drawing both double-sided caused the blocky "checker". Fixed by back-face culling paired
  primitives (`scene::authored_back_faces`, Sweep90); see [SHADER_PIPELINE.md](SHADER_PIPELINE.md).

---

## 4. Vertex layout hashes → attribute table

Each primitive names its vertex declaration by hash at `desc+0x14`. **Stride is the
primitive's `blockSize` byte at `desc+0x0A`** (the reference importer's authoritative value);
the hash supplies only the attribute *offsets* (normal/uv). For a model with a single layout,
`blockSize == vertexBufferSize / vertexCount` (e.g. `md0000`: `1536 / 64 = 24`), which is why
earlier closure-by-division matched — but `blockSize` is read directly and works even for the
mixed-layout micro-primitives where division is ambiguous.

**The hash is NOT a compiled switch in `bh6.exe`.** A byte search of the executable finds
7 of the 8 observed hashes absent as literal constants (the one hit, `0xA7D7D036`, lands in
unrelated `.rdata`/`.text` bytes); no `d3d9`/`CreateVertexDeclaration` import drives a
per-hash table. The vertex declaration is **data-driven** (built at runtime from the
material/shader input layout), consistent with the reflection-only `rModel` class (§ intro).
The layouts below are therefore derived **empirically from the asset bytes** and validated
by hard invariants: positions land inside the header AABB, packed normals decode to unit
length (avg |v| = 0.98–1.00 over every vertex), and UV fields decode as finite half-floats
while packed fields decode as half-float garbage (clean discriminator).

**Position has TWO encodings** (decode by hash, not stride). (a) **`f32×3` at offset 0** —
effect/dogtag formats (confirmed: `md001a` v0.y = `146.043` == header `aabb_max.y` exactly).
(b) **int16 SNORM×3 at offset 0**, character/scenery formats, dequantized with ONE **uniform**
scale: `pos = (i16 / 32767) · S + aabb_min`, where `S` is the AABB's *max* extent — **not** the
per-axis `aabb_max − aabb_min` (that was a bug: it squashed pl0000 to x·0.70, y·0.65, z·0.16 off its
bones, so posed joints swung flesh around displaced pivots — the "eldritch" stretch). The exact
value is baked into the skeleton: every bone's `absolute` = `bind⁻¹ · D` in normalized vertex space,
so `local_root · absolute_root = D = [S·I | aabb_min]` (`examples/probe_dequant.rs`: identical for
all 54 pl0000 bones to 2e-6; S = 248.677 vs extents 173.5/162.2/40.5). `Model::position_dequant()`
derives it from the root bone (fallback: max extent). After the fix decoded extents fill the AABB
exactly and heavy-weight vertex→bone mean distance drops 55.9 → 15.6 (`examples/probe_jointspace.rs`).
Packed vectors are `ubyte4`, decoded `c → c/255·2 − 1` then the xyz renormalized. UVs are `half2`
(IEEE-754 binary16); some character formats carry **no UV** (`uv0` column `—`).

| hash | stride | pos | normal | tangent | uv0 | uv1 | color/AO | seen in |
|------|--------|-----|--------|---------|-----|-----|----------|---------|
| `0xA7D7D036` | 20 | f32×3 @0 | ubyte4 @12 | — | half2 @16 | — | — | md001d*, md001d_00/01 |
| `0xD8297028` | 24 | f32×3 @0 | ubyte4 @12 | ubyte4 @16 | half2 @20 | — | — | md0000, md0001_00, dogtag* |
| `0xCBF6C01A` | 24 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @16 | — | ubyte4 @20 | md0034, sm1015, sm1016, sm1127, sm1150 |
| `0x207D6037` | 24 | f32×3 @0 | ubyte4 @12 | — | half2 @16 | — | ? @20 | dogtag (9v micro-prim) |
| `0x5E7F202C` | 28 | f32×3 @0 | ubyte4 @12 | ubyte4 @16 | half2 @20 | half2 @24 | — | md0009, md0026_00, md001f_* |
| `0xA14E003C` | 28 | f32×3 @0 | ubyte4 @12 | — | half2 @16 | half2 @20 | ubyte4 @24 | md001e_00 |
| `0x49B4F029` | 28 | f32×3 @0 | ubyte4 @12 | ubyte4 @16 | half2 @20 | ? @24 | — | dogtag (4v micro-prim) |
| `0x926FD02E` | 32 | f32×3 @0 | ubyte4 @12 | ubyte4 @16 | half2 @20 | half2 @24 | ubyte4 @28 | md001a_00 |
| `0xDB7DA014` | 16 | **i16sn×3 @0** | ubyte4 @8 | — | half2 @12 | — | — | **pl0000** (6 prims); unskinned |
| `0xB0983013` | 12 | **i16sn×3 @0** | ubyte4 @8 | — | **— (none)** | — | — | sm1710 (12), pl0000 (24); skin `single_6` |
| `0x0CB68015` | 20 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @16 | — | — | **pl0000** (17 prims); skin `single_6` |
| `0xA8FAB018` | 20 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @16 | — | — | sm1710 (18), pl0000 (25); skin `single_6` |
| `0xC31F201C` | 24 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @16 | — | — | **pl0000** (9 prims); skin `two_c31` |
| `0x14D40020` | 28 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @20 | — | — | **pl0000** (19 prims); skin `legacy4` |
| `0xA013501E` | 28 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @20 | — | ubyte4 @24 | sm1127 (3 prims); per-primitive bone binding |
| `0x64593023` | 40 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @20 | half2 @32 | — | **pl0000** (3 prims); skin `legacy4` |
| `0xD877801B` | 32 | **i16sn×3 @0** | ubyte4 @8 | 4B @12 | half2 @16 | half2 @24 | — | `wp1173.mod`; skin `single_6` |

**Character compressed-position layouts (sm1710.mod rigid + pl0000.mod skinned), validated** —
positions in AABB, normals unit-length, UVs finite over every vertex; skin indices in range and
weights sum to 1 over every vertex (see §9):
- `0xA8FAB018` stride 20: pos `i16sn×3` @0 (6B) · i16 pad @6 · normal `ubyte4` @8 · 4B tangent
  @12 (ignored) · uv `half2` @16. Skin `single_6`.
- `0xB0983013` stride 12: pos `i16sn×3` @0 (6B) · bone `u8` @6 · pad @7 · normal `ubyte4` @8 ·
  **no UV**. Skin `single_6`. (Code-X tags uv0 @8, but those 2 bytes are the ubyte4 normal's
  z/pad in-corpus and decode to NaN as a half2 — treated as normal@8, no UV.)
- `0xDB7DA014` stride 16: pos `i16sn×3` @0 · normal `ubyte4` @8 · uv `half2` @12. **Unskinned.**
- `0x0CB68015` stride 20: pos @0 · normal @8 · 4B tangent @12 · uv `half2` @16. Skin `single_6`.
- `0xC31F201C` stride 24: pos @0 · weight `i16` @6 · normal @8 · 4B tangent @12 · uv `half2` @16
  · bone pair `half2` @20. Skin `two_c31`.
- `0x14D40020` stride 28: pos @0 · weight `i16` @6 · normal @8 · 4B tangent @12 · bones `u8×4`
  @16 · uv `half2` @20 · weights `half2` @24. Skin `legacy4`.

**Bone-bearing prop layouts observed in Mercenaries packages** — positions decode with the model root
scale/bias and reproduce each header AABB; skin channels are not inferred from these hashes:
- `0xCBF6C01A` stride 24: i16sn pos @0 · normal `ubyte4` @8 · 4B tangent/unknown @12 · `half2` @16 · trailing `ubyte4` @20. Observed in md0034 and uSm1015/1016/1127/1150.
- `0xA013501E` stride 28: i16sn pos @0 · normal `ubyte4` @8 · 4B tangent/unknown @12 · `half2` @20 · trailing `ubyte4` @24. Observed in 3 sm1127 primitives.
- `0x64593023` stride 40: as `14D40020` plus uv1 `half2` @32 (ignored). Skin `legacy4`.
- `0xD877801B` stride 32: pos @0 · normal @8 · tangent @12 · uv `half2` @16 · single bone `u8@6` · uv1 `half2` @24 (ignored). Skin `single_6`.
- Position/normal decode identical to the f32 layouts (AABB rescale; `c/255·2−1` + renormalize).
- Normal decode: the reference uses `(byte−127)/128`; our `c/255·2−1` + renormalize differs <0.5%
  (the renormalize absorbs it) — kept uniform across all layouts to avoid regressing f32 formats.

**Confidence:** stride **[C]** (arithmetic closure, all samples); position **[C]**; normal
**[C]** (unit-length over every vertex); uv0 **[C]**; tangent/uv1/color field *roles* **[P]**
(a `ubyte4` that decodes to unit length is tangent; a trailing `ubyte4` that is near-constant
`0x6D6D6D` is color/AO). stride alone does **not** fix the layout — `0xD8297028` and
`0xCBF6C01A` are both stride 24 but differ (tangent vs. color in the `@16`/`@20` slots), so
decode **by hash**, not by stride.

Two residual hashes appear only on tiny (4–9 vertex) primitives inside the mixed-layout
`dogtag.mod`; their stride is the `blockSize` byte (24 and 28). These are **zero-thickness
decal/text planes** (see §4b), not solid geometry. UV offset chosen by sanity (the other
gives NaN half2): `0x207D6037` → stride 24, uv0 @16; `0x49B4F029` → stride 28, uv0 @20.
**[C]** stride (`blockSize`); uv0 **[P]** (finite, in `[0,1]`).

---

## 4b. Decal / render-target planes (dogtag.mod case study)

`dogtag.mod` renders two visual artifacts in a naive static viewer: (1) a flickering/
jittering texture, and (2) the diffuse stretched across a flat rectangle beyond the UV
bounds. Both come from the same structure — **zero-thickness quads laid on top of the solid
tag body**:

Empirical bbox of the 10 de-duplicated survivors (thin-axis extent, world units):

| prim | vc | material | hash | z-plane | thin axis | kind |
|------|----|----------|------|---------|-----------|------|
| #0 | 9 | 0 | `0x207D6037` | z=+0.09 | 0.00103 | decal/text plane |
| #1 | 4 | 0 | `0x49B4F029` | z=−0.15 | 0.00103 | large backdrop plane |
| #24 | 4 | 160 | `0xD8297028` | z=+0.08 | ~0.000 | small decal plane |
| #2–#7 | 238–907 | 16 | `0xD8297028` | z∈[−0.06,+0.06] | 0.076–0.126 | **solid tag body** |
| #23 | 618 | 144 | `0xD8297028` | z∈[−0.06,+0.06] | 0.126 | **solid tag body** |

The decal planes are ~0.001 thin vs. the solid body's ≥ 0.076 — a 70× gap — and sit ≈ coplanar
with the body front face → z-fighting = symptom (1). The `.mrl` lists a `rRenderTargetTexture`
(hash `0x7808EA10`, see `MATERIAL_FORMAT.md`): the stamped dog-tag text is a **runtime render
target**, so statically these planes have no valid diffuse and painting them with `_BM`
stretches the tag texture across the quad = symptom (2). The native shader/reflection path and the viewer's current slot-based `StandardMaterial` approximation are documented in [SHADER_PIPELINE.md](SHADER_PIPELINE.md).

**Fix (viewer):** skip primitives whose decoded vertices are coplanar on any axis
(`DecodedPrimitive::is_planar(0.01)` — threshold between the 0.001 planes and the 0.076 solids),
leaving only the solid body. This removes both symptoms without touching culling/double-sided
flags. Full fidelity (compositing the runtime text render target onto the decal planes) is out
of scope for the static viewer.

## 4c. Surface speckle (normal-map decode, dogtag.mod)

> **Superseded (stage work):** `_NM` (`0x1F`) is **DXT5nm**, not BC5 — X in the BC3 alpha
> block, Y in the colour block's green. The fixes below (Z rebuild, mips) still apply, but the
> channel source was wrong and left residual speckle; see `TEXTURE_FORMAT.md`.

After the decal planes were culled, the solid tag body still rendered with high-frequency
speckle — worst on the raised rim and at grazing/well-lit angles. **Root cause: the BC5
normal map.** Two compounding defects, both in texture upload (not geometry):

1. **No Z reconstruction.** BC5 stores only X,Y; wgpu samples blue as 0, so `n*2-1` gives
   `z = -1` and every normal points backward. A/B confirmed it: diffuse-only render is
   smooth, normal-map-only render speckles.
2. **No mipmaps.** Uploading only mip-0 left the high-frequency normals to alias into
   specular speckle wherever the surface minified (the rim). Mips + trilinear removed it.

**Fix (texture bridge, see `TEXTURE_FORMAT.md` §3):** `_NM` is CPU-decoded, Z-reconstructed,
given a renormalized mip chain, and uploaded as linear `Rgba8Unorm` with trilinear sampling.
What remains at bright angles is **real content** — the stamped dog-tag lettering/serial in
the diffuse + normal, now legible rather than noise.

Diagnostic knobs left in `examples/viewer.rs` (env vars): `NO_BM=1` (drop diffuse),
`NO_NM=1` (drop normal map), `RAW_NM=1` (upload raw `Bc5RgUnorm` to reproduce the old bug).

---

## 5. Index buffer

`indexCount` × `u16` triangle-list indices, shared across primitives; each primitive reads
its slice `[indexStart .. indexStart+indexCount)`. `indexCount == 3 × faceCount` always.
The buffer is padded to a **4-byte boundary** (`indexBufferEnd`), so up to 3 trailing pad
bytes may follow the last index.

### 5.1 Index rebasing (primitive-local decode) **[C]**

Raw index values are **primitive-local with a running vertex base**: within a run of
same-layout primitives they are globally continuous, and they reset at layout-group
boundaries (observed in the mixed-layout `dogtag.mod` micro-prims). The invariant
`(max_raw − min_raw) == vertex_count − 1` holds for **every** sampled primitive
(185/185 across all samples), so a primitive's indices always address exactly its own
`vertex_count` vertices.

Robust decode, per primitive:

1. Vertices: read `vertex_count` vertices at the running byte cursor
   (`cursor += vertex_count × stride`, each primitive at its own hash's stride).
2. Indices: `rebased = raw − min_raw` → clean 0-based indices into that primitive's own
   vertex array (range `0 ..= vertex_count-1`).

This makes each primitive a self-contained mesh and sidesteps group-boundary detection.
Models with an unmapped layout hash cannot advance the byte cursor and are rejected rather
than misdecoded. (All layout hashes in the current corpus are now mapped, so every sample
model — including `dogtag.mod` — decodes fully.)

---

## 6. Rust deserialization sketch

```rust
#[repr(C)]
struct ModHeader {        // 0x80 bytes
    magic: [u8;4],        // "MOD\0"
    version: u16,         // 211
    bone_count: u16,      // 0x06
    mesh_count: u16,      // 0x08  primitive count
    material_count: u16,  // 0x0A
    vertex_count: u32,
    index_count: u32,     // == 3 * face_count
    face_count: u32,
    vertex_buffer_size: u32,
    _r0: u32,
    bone_count2: u32,     // 0x20 bone_map row count
    bones_offset: u32,    // 0x24 ptr_bone
    bone_map_offset: u32, // 0x28 ptr_bone_map
    groups_offset: u32,
    mesh_table_offset: u32,
    vertex_buffer_offset: u32,
    index_buffer_offset: u32,
    index_buffer_end: u32,
    bsphere: [f32;4],
    aabb_min: [f32;4],
    aabb_max: [f32;4],
    lod_lo: u32, lod_hi: u32, flags: u32, _fill: u32, // 0x70..0x80
}

#[repr(C)]
struct ModPrimitive {     // 48 bytes; parse exactly header.mesh_count of them
    marker: u16,          // group/flag word (NOT a terminator)
    vertex_count: u16,
    id: u8,
    material: u16,        // 0x05
    lod: u8,
    _f0: [u8;2],
    block_size: u8,       // 0x0A stride
    _pad: u8,
    vertex_sub: u32,      // 0x0C
    vertex_offset: u32,   // 0x10
    vertex_layout_hash: u32,
    index_start: u32,
    index_count: u32,
    _tail: [u8;16],       // boneRemapId @ +0x25
}
```

Validation invariants (cheap self-check): magic/version match, offset chain closes,
Σ `primitive.vertex_count == header.vertex_count`, `max(index_start+index_count) ==
header.index_count`, `header.index_count == 3 * header.face_count`.

---

## 7. Skeleton (bones) — `bonesOffset` / `ptr_bone` (header `0x24`, = `0x80`)

Flat bone array (MT Framework `MODBones`, ver211 LE), confirmed against the Blender importer
`mod_format.py` and the RE6-PC Code-X importer (`_parse_bones`). **`ptr_bone` is header field
`0x24`** (an earlier draft mislabeled `0x24` reserved and read the skeleton at `0x28`, which gave
garbage parents like 252/205 and self-cycles; verified correct on pl0000 and sm1710). The 256 B
LMT remap table sits **immediately after the absolute matrices** (not at header `0x28`, which is the
group/bounds table — see §1):
```
ptr_bone + 0                         : boneCount * 24 B  MODBoneInfo
ptr_bone + 24*bc                     : boneCount * 64 B  LOCAL (parent-relative) matrices
ptr_bone + 24*bc + 64*bc             : boneCount * 64 B  ABSOLUTE matrices
ptr_bone + 24*bc + 128*bc            : 256 B             LMT remap table (= 0x2090 on pl0000)
```
- **MODBoneInfo (24 B):** `id` u8 @0, `parentId` u8 @1 (`0xFF` = root), **symmetry/counterpart
  joint index** u8 @2 (historically mislabelled `child`), unk u8 @3,
  then 5×`f32` (translation xyz + 2 aux). pl0000 parents are a clean tree (`[255,0,1,2,3,2,5,6,…]`,
  one root, topologically ordered so parent index < child index).
- **Matrix (64 B):** full row-major **4×4 of `f32`** (16 floats). The 4th element of every row is
  the homogeneous column and is **always `(0,0,0,1)`** (verified all 54 bones of pl0000 + sm1710),
  so we store only the `vec3` part of each row as `[[f32;3];4]` and re-append `(0,0,0,1)` when
  building a `Mat4`. RE6 uses the **row-vector** convention, so loading each stored
  row as a glam **column** performs the needed row→column-major transpose (`bone_matrix` in
  `bevy_bridge.rs`). The **LOCAL** matrix is the parent-relative bind (rigid, scale 1, real model
  units) and is what the rig uses (§9.1). The **ABSOLUTE** matrix uses a *different* convention
  (uniform ~248× scale, origin below the mesh) — it is **not** the mesh-space bind and must not be
  used to derive locals (doing so caused a joint explosion; see §9.1).
- ver211 has **no** `BoneMapCount`/remap-struct section after the 256 B table (that is ver>220).
- **Byte @2 = mirror counterpart index.** The loader `FUN_00fb9f50` (loop 0xfba3f0–0xfba6c1) builds
  the runtime joint table at model `+0x394` (stride `0xA0`, count `+0x390`, id→index map `+0x398`)
  from these records: joint `+0x93` = id, `+0x91` = parent, **`+0x94` = byte @2**, `+0x50..` = the
  info floats. Mirrored consumers (`FUN_00cb5da0` effect attach, `FUN_00cfacb0` hit reaction,
  `FUN_010e3270` counterpart matrix) read `table[joint[+0x94]]`, `0xFF` = none. pl0000: centre
  joints point at themselves, L/R pairs swap (5↔14, 23↔25, 42↔47, 52↔53); the map is an involution.
  Hands: joint id 9 (index 9, right) ↔ id 14 (index 18, left). The player mirror (layer flag 0x100,
  driven by `player+0x2f21`) and the viewer's weapon hand swap (`sync_weapon_hand`, weapon root
  reparented to the counterpart of its mount joint) both use this map.
- Parsed into `ModBone { id, parent, child, counterpart, local:[[f32;3];4], absolute:[[f32;3];4] }`
  (`counterpart` = byte @2, `0xFF` when ≥ bone count; `child` keeps the raw byte)
  (`model.rs`). sm1710 has `boneCount==1` (rigid prop); pl0000 (Leon) has `boneCount==54` and
  exercises the full joint/weight path (§9) and the animation rig (§9.1).

---

## 9. Skinning (blend weights / indices) — validated on pl0000.mod (Leon)

Character vertex layouts (§4) carry a per-vertex skin channel whose encoding is selected by the
layout hash. Decoders match the RE6-PC **Code-X** importer `_decode_skin_row` (authoritative;
`.../codex_re6_mod_import_fbx.py` `FVF_LAYOUTS` + `_decode_skin_row`). **Indices are kept 0-based**
(Code-X adds +1 for Blender vertex-group convention; we do not — RE6's per-vertex indices are
already direct bone references, max 49 < 54 on Leon). Decoded into `Vertex.joints:[u16;4]` /
`Vertex.weights:[f32;4]`; unskinned layouts default to `joints=[0;4]`, `weights=[1,0,0,0]`.

| kind | influences | encoding (offsets within the vertex record) |
|------|-----------|-----------------------------------------------|
| `single_6` | 1 | bone = `u8 @6`; weight 1.0 |
| `two_c31`  | 2 | `w1 = i16 @6 / 32767`; bones = `half @20`,`half @22` → round-to-int; weights `[w1, 1−w1]` |
| `legacy4`  | 4 | `w1 = i16 @6 / 32767`; bones = `u8×4 @16`; `w2 = half @24`, `w3 = half @26`, `w4 = 1−(w1+w2+w3)`; normalized to sum 1 |

Other Code-X skin kinds (`single_u16_6`, `single_7`, `two_20`, `two_u16_20`, `legacy8_half`,
`top4_bb`, `top4_cbc`) exist in the wider corpus but none appear in Leon — not implemented (YAGNI).

**Validation (test `decode_leon_skinned_model`):** over all 25784 verts of pl0000 — every joint
index `< bone_count` (54), every weight finite, every weight vector sums to 1.0 (±0.01), and
multi-influence verts present. Verified first-vertex spot checks: `C31` → bones {41,1};
`14D40020` → bones [2,37,1,1] weights ≈[0.65,0.20,0.15,0]; `single_6` max bone idx 49.

**Bevy bridge:** `to_bevy_mesh` emits `Mesh::ATTRIBUTE_JOINT_INDEX`
(`VertexAttributeValues::Uint16x4`) + `Mesh::ATTRIBUTE_JOINT_WEIGHT`. A mesh carrying these is
routed through wgpu's **skinned** pipeline, which requires a `SkinnedMesh` component + joint bind
group. See §9.1 for the real skeleton rig that satisfies it.

### 9.1 Skinning rig (bind pose → animation-ready) — `build_rig` in `bevy_bridge.rs`

The viewer builds the **real skeleton** from the parsed bones (§7), not an identity placeholder:
- `bone_matrix(&[[f32;3];4]) -> Mat4` reconstructs each bone's bind matrix (stored rows
  loaded as glam columns; §7).
- `build_rig(&[ModBone]) -> BoneRig { locals, inverse_bindposes, parents }`:
  - `locals[i] = bone_matrix(local[i])` — the file's **stored LOCAL** (parent-relative) matrices,
    used directly (they are rigid, scale 1, in the model's real-unit space).
  - `world[i] = world[parent] * locals[i]` (forward compose; root: `locals[i]`);
    `inverse_bindposes[i] = world[i].inverse()`.
  - `parents[i]` = `parentId` (`0xFF`→root).
  - **Why stored locals, not `absolute`:** deriving `locals[i] = inverse(absolute[parent]) *
    absolute[i]` bakes the absolute matrices' uniform ~248× scale into every child local; Bevy's
    scale-inheriting transform graph then amplifies any animated rotation into a **joint explosion**
    (stretched limbs). The stored locals compose into bones that sit *inside* the mesh (bone 0 at
    Y≈110, symmetric limbs at ±9.7) and share the LMT animation's real-unit space, so a track can
    replace a joint's local rotation/translation directly (§9.1 of `ANIMATION_FORMAT.md`).
- Viewer spawns one entity per joint with `Transform::from_matrix(locals[i])` and parents them via
  `add_child`, so Bevy's `GlobalTransform` propagation rebuilds each bone's model-space bind matrix;
  with the matching `inverse_bindposes` the skin matrices collapse to identity and Leon renders in
  bind pose (T-pose). The rig is now **animation-ready**: driving any joint's `Transform` poses its
  whole subtree. Boneless/1-bone models fall back to an identity rig.
- **Validation (test `rig_reconstructs_bind_pose`):** composing the hierarchy from the stored
  locals, `global[i] * inverse_bindpose[i]` ≈ identity (< 1e-2), every bind scale ≈ 1 (no 248× leak),
  exactly one root, parents topologically precede children, and the root bone lands inside the mesh
  (Y≈110). Live-verified on pl0000.mod + pl0000PeA.lmt: `animating: block 0, 12 tracks, 105 frames
  @ 30fps`, joints pose without mesh distortion.

---

## 10. Open / unverified

- `0x28` group/bounds table record contents (bone bounds vs LOD groups); `0x2C` texture/material
  section layout.
- **Per-primitive bone palette** — RE6 (ver211) has **none**: the reference importer only reads a
  `BoneMapCount` for ver<190 or >220, so for RE6 the per-vertex `BLENDINDICES` are **direct global**
  0-based bone indices (confirmed; max 49 < 54 on Leon). No `boneRemapId`/palette translation is
  needed. (The 256 B table after the matrices is the separate *LMT* bone_id→skeleton remap, §7.)
  Independently confirmed geometrically by `examples/probe_skin.rs`: reading each vertex's heaviest
  joint as a direct global bone index yields 93.8% laterality coherence (off-center verts bind to
  same-side bones) and 87.5% foot-region coherence (low verts bind to low bones); a palette-offset
  misread would scramble these to ~50% and bind feet to the root bone.
  `examples/probe_jointspace.rs` A/B-tests index-vs-`bone.id` readings: as array indices every
  influence resolves (mean heavy-vertex→bone 15.6 after the dequant fix); as raw `bone.id`s (ids
  reach 93 on a 54-bone skeleton) 4972 influences are unresolvable and the rest bind cross-body
  (j17 right hand → a bone 127 units away). So **do not remap id→index** for `ATTRIBUTE_JOINT_INDEX`;
  `SkinnedMesh.joints`/`inverse_bindposes` are built 1:1 in bone-array order and the test
  `bevy_bridge::rig_tests::joint_indices_are_dense_and_flesh_on_bones` asserts max index < joints.len().
- Header `0x70`/`0x74`/`0x78` semantics (LOD distances / flags — constant in samples).
