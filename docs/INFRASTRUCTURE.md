# RE6 Asset Pipeline — Infrastructure Index

> **Status:** [IMPLEMENTED] parser/viewer components are listed per subsystem below; [STATIC ANALYSIS ONLY] executable resource-loader and engine lifecycle findings describe BH6.exe and do not mean that runtime pipeline is ported.

Index of the Resident Evil 6 (MT Framework) asset pipeline as rebuilt in `re6_archive`
(Rust/Bevy). Points at the format specs, the code that implements them, and the reference
tools used to validate the decoders. Addresses in the exe are image-relative (base `0x400000`).

---

## 1. Pipeline stages

```
.arc container  ──►  .mod (rModel)   ──►  decoded meshes  ──►  Bevy PBR
(ARC v7, zlib)       .mrl (material)      + textures           viewer
                     .tex (rTexture)      + skeleton rig
                     .lmt (motion list)   + animation tracks
```

| stage | on-disk | spec | code |
|-------|---------|------|------|
| archive | `nativePC/arc/DX9/*.arc` (ARC v7, LE, zlib) | `RESOURCE_PIPELINE.md` | `src/lib.rs` (arc entry parse) |
| model | `*.mod` rModel ver211 | `MODEL_FORMAT.md` | `src/model.rs` |
| material | `*.mrl` ver33 | `MATERIAL_FORMAT.md` | `src/mrl.rs` |
| texture | `*.tex` rTexture (BCn) | `TEXTURE_FORMAT.md` | `src/tex.rs` |
| animation | `*.lmt` Motion List ver67 | `ANIMATION_FORMAT.md` | `src/lmt.rs` |
| chain physics | `*.ctc` rCnsTinyChain v22 (groups+nodes, native solver) | `ANIMATION_FORMAT.md` §4.5 | `src/ctc.rs` + `bevy_bridge::ChainSim` |
| chain collision | `*.ccl` rChainCol 0x80618 | `ANIMATION_FORMAT.md` §4.6 | `src/ccl.rs` |
| XFS objects | `*.lot` and other XFS resources | `LAYOUT_FORMAT.md` | `src/xfs.rs` |
| stage layout | `*.lot` rLayout `0x15302EF4` | `LAYOUT_FORMAT.md` | `src/lot.rs` |
| stage collision | `*.sbc` rCollision `0x51FC779F` | `COLLISION_FORMAT.md` | `src/sbc.rs` |
| locomotion probes | clip root motion / layers / variants / fingers / hand IK | `PLAYER_CONTROLLER.md` | `examples/probe_rootmotion.rs`, `probe_layers.rs`, `probe_runvariants.rs`, `probe_fingers*.rs`, `probe_arms.rs` |
| playable test space | stage + collision + Leon controller | `PLAYER_CONTROLLER.md` | `src/collision.rs`, `src/scene.rs`, `examples/play.rs` |
| game modes | Mercenaries stage (`s1200`–`s1219`) + round rules | `GAME_MODES.md`, `ROADMAP.md` | `src/game_mode.rs`, `examples/probe_stage.rs` |
| player starts | `*.stp` rStartPos `0x671F21DA` (`Stp.arc`) | `GAME_MODES.md` | `src/stp.rs`, `examples/probe_spawns.rs` |
| stage discovery | `<id>`, `<id>Scr`, `<id>Soft` packages | `LAYOUT_FORMAT.md` | `src/stage.rs`, `examples/probe_stage.rs` |
| engine bridge | — | — | `src/bevy_bridge.rs` (`to_bevy_mesh`, `to_bevy_image`, `to_bevy_normal_image`, `build_rig`, `ChainSim`) |
| viewer | — | — | `examples/viewer.rs` (`--features viewer`) |

Resource type hashes (from Gibbed RE5/RE6 `archive file types.cfg`, shared table):
`0x58A15856` `.mod` rModel, `0x241F5DEB` `.tex` rTexture, `0x7808EA10` `.rtex`
rRenderTargetTexture.

---

## 2. `.mod` decode — key facts (see MODEL_FORMAT.md)

- 128-byte header: `boneCount`@0x06, **`meshCount`@0x08 = primitive count**, `materialCount`@0x0A.
  Then exactly `meshCount` 48-byte primitive descriptors. The primitive `+0x00` word is a
  group/flag value, **NOT a `0xFFFF` terminator** (it varies FFFF/FDF7/1020) — iterate by count,
  not by sentinel, or character models stop after 1 prim.
- Primitive field map confirmed against the MT Framework **Blender importer**
  (`MODMeshPartv2`): `id`@0x04, `material`@0x05 (u16), `LOD`@0x07, **`blockSize`@0x0A = vertex
  stride**, `vertexsub`@0x0C, `vertexoffset`@0x10, `hash`@0x14, `FaceOffset`@0x18,
  `FaceCount`@0x1C (index count, not triangles), `boneRemapId`@0x25.
- **Vertex base** = `vertexBufferOffset + vertexOffset + blockSize×vertexSub` (reference seek);
  equals a running cursor for contiguous buffers but handles dogtag's shared-buffer layout.
- **Stride comes from `blockSize`**, not from dividing the vertex buffer or guessing per hash.
  The hash supplies attribute offsets + the position encoding.
- **Two position encodings (by hash):** (a) `f32×3` @0 (effect/dogtag formats); (b) `int16
  SNORM×3` @0 rescaled `pos = i16/32767 · (aabbMax−aabbMin) + aabbMin` (character/scenery
  formats `0xA8FAB018` stride 20, `0xB0983013` stride 12). 7 character layouts total (see
  MODEL_FORMAT.md §4); character meshes carry a per-vertex skin channel (§4 below).
- Indices are primitive-local; rebased `raw − min` → 0-based. Verified: `Σ indexCount ==
  header indexCount`, no trailing padding read.
- UV `half2` decode is standard IEEE binary16 (identical to the Blender importer's `_rdhf`).

## 3. Decal / render-target planes

Some models (e.g. `dogtag.mod`) stack **zero-thickness decal/text quads** on the solid body.
Their text is a runtime `rRenderTargetTexture`, so a static viewer can't texture them; drawing
them with the opaque diffuse causes a stretched plane + z-fighting shimmer. The viewer skips
them via `DecodedPrimitive::is_planar(0.01)` (planes ~0.001 thin vs. solids ≥0.076). Details:
`MODEL_FORMAT.md` §4b, `MATERIAL_FORMAT.md` §4.

## 3b. Viewer rendering notes

- Byte-identical stacked LOD/skin duplicates are collapsed by exact-position-bits dedup.
- Textures are sampled **`ClampToEdge`** on all axes (explicit; prevents UV wrap/bleed).
- Normal mapping generates per-vertex tangents from UVs when a `_NM` map is bound.
- **`_NM` normal maps are DXT5nm** (BC3, X in alpha, Y in green — not BC5 as first assumed);
  CPU-decoded, Z-reconstructed, mip-chained, uploaded as linear `Rgba8Unorm`. The BC5 misread
  was the jacket/scenery speckle. See
  `TEXTURE_FORMAT.md` §3, `MODEL_FORMAT.md` §4c.
- Debug env toggles in `examples/viewer.rs`: `NO_BM`, `NO_NM`, `RAW_NM` (reproduces old bug).

---

## 4. Skeleton / skinning (`ptr_bone` = header 0x24, = 0x80)

- Flat bone array (MT Framework `MODBones`, ver211 LE), parsed into `ModBone { id, parent,
  child, local:[[f32;3];4], absolute:[[f32;3];4] }` in `model.rs` (`Model::bones`).
- **`ptr_bone` is header field `0x24`** (0x28 is `ptr_bone_map`, the 256 B remap table). Layout:
  `boneCount×24 B` info (`MODBoneInfo`: id/parentId/child/unk + 5 f32), then `boneCount×64 B` local
  (parent-relative) matrices, then `boneCount×64 B` absolute (bind-pose) matrices. Each matrix is a
  full row-major 4×4 of f32; the 4th element of every row is always (0,0,0,1), so only the vec3 of
  each row is stored. RE6 uses row-vector convention (stored row → glam column). The **local**
  matrices (rigid, scale 1, real model units) are what the rig uses; the **absolute** matrices use a
  different ~248×-scaled convention and are *not* the mesh-space bind. See `MODEL_FORMAT.md` §7.
- **Skinning wired to Bevy (validated on pl0000 / Leon, 54 bones):** character layouts carry a
  per-vertex skin channel selected by layout hash — `single_6` (bone u8@6), `two_c31` (i16 weight
  + half2 bone pair), `legacy4` (i16+half2 weights + u8×4 bones). Decoded 0-based into
  `Vertex.joints:[u16;4]`/`weights:[f32;4]` (matches Code-X `_decode_skin_row`, minus its +1
  Blender offset) and emitted as `Mesh::ATTRIBUTE_JOINT_INDEX` (`Uint16x4`) +
  `ATTRIBUTE_JOINT_WEIGHT`. Validated: all joints < bone_count, all weight vectors sum to 1.
- **Real skeleton rig (`build_rig` in `bevy_bridge.rs`):** uses the file's **stored local**
  (parent-relative) matrices directly as joint locals, composes them forward into world binds, and
  takes `inverse_bindposes = world.inverse()`, plus a parent index per bone. Deriving locals from
  the *absolute* matrices instead (`inverse(world[parent]) * world[i]`) baked their ~248× scale into
  every child and exploded the joints (stretched limbs) — fixed by using stored locals. The viewer
  spawns one entity per joint with its local
  `Transform`, parents them via `add_child`, and Bevy's `GlobalTransform` propagation rebuilds each
  bone's model-space bind matrix — so skin matrices collapse to identity and Leon renders in bind
  pose (T-pose suited humanoid, `/tmp/leon_realrig.png`). The rig is **animation-ready**: driving a
  joint `Transform` poses its subtree. Validated by `rig_reconstructs_bind_pose` (inverse-bind
  cancels to identity, every bind scale ≈ 1, 1 root, root bone inside the mesh). Animation playback
  (motion data) is wired through `src/lmt.rs` (§4b) and live-verified without mesh distortion on
  pl0000.mod + pl0000PeA.lmt. See `MODEL_FORMAT.md` §9/§9.1; sm1710 is a 1-bone rigid prop (identity rig).

---

## 4b. Animation / motion (`.lmt` Motion List, ver67)

- Parser `src/lmt.rs` (`ANIMATION_FORMAT.md`). One `.lmt` packs many animations (**blocks**), each a
  set of per-bone **tracks** of quantized **keyframes** (quaternion rotations / vec3 pos+scale).
- RE6-PC scope: version 67, 32-bit, little-endian; buffer types 1-7, 9, 11-15. That is the complete
  game-wide set: `examples/probe_all_lmts.rs` parses all 5482 LMTs inside the 3152 `.arc`s with
  0 anomalies (ANIMATION_FORMAT.md §3.1). Leon's main banks are in `nativePC/arc/DX9/PlayerBase.arc`.
  The viewer loads `.arc` banks directly (`B` cycles banks). Quantized quats de-quantize via per-track `Bounds` (`addin`/`offset` point4 →
  `lerpq`/`lerp3`). Frame times accumulate from per-key `relframe` deltas.
- Validated on `extracted_assets/uPl00LeonUsa/soft/chara/pl/pl0000/motsoft/pl0000PeA.lmt`
  (ver 67, 12 non-empty blocks, 216 tracks). Spot check: block0/bone3 (type 14) key0 quat
  `[0.99635,0.06707,-0.01744,0.01976]` matches Python ground truth exactly. Test `parse_leon_lmt`.
- **Live playback (done).** `bevy_bridge::pose_at(block, model, bind_locals, t, conjugate)` samples a
  block at frame time `t` (via `Track::sample` — per-segment nlerp quat / lerp vec3, C0 like the
  native key evaluator, clamped)
  and returns one parent-relative `Transform` per joint. LMT `bone_id` → skeleton index via the 256-byte
  remap table (`Model::resolve_lmt_bone`, stored at `bones_offset + n*24 + n*128`, **not** header
  0x28). Usage→channel: 0/3 rotation, 1/4 translation, 2 scale — assigned **directly** to each
  joint's local transform (rest-relative math collapses to the anim value in native space; see
  `ANIMATION_FORMAT.md` §4). The viewer's `animate` system drives the rig each frame.
  Run: `cargo run --example viewer --features viewer -- <model.mod> <anim.lmt>` (env: `LMT_BLOCK`,
  `LMT_FPS` default 30, `CONJ=1` to flip quat handedness; interactive: Space play/pause, ←/→ scrub
  ±1 frame / Shift ±10, L loop toggle). Verified on pl0000.mod + pl0000PeA.lmt:
  `block 0, 12 tracks, 105 frames @ 30fps`, poses live without panic.
- **Open:** honor `loop_frame` hold regions (currently plain full-length wrap); visual
  handedness/axis eyeball check (toggle `CONJ`). See `ANIMATION_FORMAT.md` §7.
- **Diffuse/mask mips (done).** BC1/BC3 (`_BM`/`_MM`/…) now upload the file's **own stored mip
  chain** (`Texture::gpu_mip_chain`, levels clamped to complete data) instead of mip-0 only, so
  minified surfaces downscale via the sampler's existing trilinear filtering. We do not CPU-generate
  these (would need a BCn encoder); only the DXT5nm normal path regenerates. Verified live on
  `sm1710_00_BM` (1024×512 BC3 sRGB, 10 levels), no wgpu validation error. See `TEXTURE_FORMAT.md` §3.

---

## 5. Reference tools (validation sources)

| tool | path | used for |
|------|------|----------|
| MT Framework Blender importer | `/home/montel/Tools/Resident Evil 6/mt-framework-blender-main/` | authoritative `.mod` field map (`mod_format.py` `MODMeshPartv2`), half-float decode (`easystuff/read_stream.py` `_rdhf`), **`.lmt` animation decoders (`lmt_format.py` / `lmt_import.py`)** |
| Noesis `fmt_mtframework_3ds_tex.py` | `/home/montel/Tools/Resident Evil 6/` | tex format cross-check |
| RE6 Code-X | `/home/montel/Tools/Resident Evil 6/RE6-PC-REHD-Code-X-v1.0.0/` | asset layout cross-check |
| Gibbed.MT | type-hash table | resource type hashes (`.mod`/`.tex`/`.rtex`) |

**Not relevant:** `/home/montel/Tools/universal-modder` is an AI sprite/video tool, unrelated
to MT Framework — ignore for this pipeline.

---

## 6. Tests

`cargo test --lib` — 24 tests: `.mod` closure invariants across 6 effect/decal models (incl.
`dogtag.mod` full decode), **sm1710 character-model decode (30 prims, compressed int16-SNORM
positions) + skeleton parse**, **pl0000/Leon skinned decode (all 7 character layouts; joints <
bone_count, weights sum to 1 over 25784 verts)**, **LMT bone remap resolve (`resolve_lmt_bone_remap`)
and per-segment-linear track sampling (`sample_lerps_and_clamps`, `sample_quat_nlerp_is_unit`,
`sample_passes_through_every_key`, `sample_is_per_segment_linear_with_no_smoothing`)**, `.mrl`
texture-table parse + **material-table decode (`decode_material_table`, `decode_dogtag_materials`:
command count = flag byte, param-block bounds)**, `.tex` parse + **diffuse mip-chain upload
(`mip_level_count_for_pow2_dims`, `gpu_mip_chain_counts_and_clamps`, `diffuse_uploads_full_stored_chain`)**,
DXT5nm normal Z-reconstruction (unit-length check) and mip-chain packing. The Bevy bridge adds a
test under `--features bevy` (**25 total**): **`rig_reconstructs_bind_pose`** (hierarchy composition
reproduces each bone's world bind matrix + inverse-bind cancels to identity on pl0000). `cargo run --example viewer
--features viewer -- <model.mod> [anim.lmt]` for visual verification.
