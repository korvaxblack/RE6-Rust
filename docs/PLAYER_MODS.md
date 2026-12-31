# Player Mods — universal mod archive, shader packs, outfit/weapon slots

Status: **Sweep 93 foundation.** The VFS overlay and manifest schema are in place. The `FBRDFHair`
replica in `examples/play` binds native shift/specular maps and renders hair single-sided when active;
fixed-frame Helena front/back captures show the checker reduced without obvious coverage gaps. Outfit/
weapon/stage *menus* are not built yet. The registry already holds their data, so the UI can read it
later without any format change.

Code: `re6_archive/src/mods.rs` (scan, overlay, zip/arc unpack, manifest),
`re6_archive/src/shaders.rs` + `src/shaders/re6_hair.wgsl` (shader plugin),
`re6_archive/src/assets.rs::find_all` / `manifest.rs` (lookups go through the overlay).

---

## 1. Design rules (why it looks like this)

1. **A mod is an overlay of virtual paths, never a patch.** RE6 already works this way: every
   `.arc` mounts into one virtual tree (`data/…`, `soft/…`, `system/…`) and later arcs shadow
   earlier ones. The viewer mirrors that over `extracted_assets/<package>/<virtual path>`. Mods are
   searched first and vanilla files are never touched. Deleting a mod restores vanilla.
2. **Native PC mods work unchanged.** A bare `.arc` in `mods/` (or inside a mod folder or zip) is
   unpacked to virtual paths with the same naming as `tools/python/unpack_arc.py`
   (`name + ext`, ext from `re6_type_map.cfg`). Existing arc-replacement mods "just work".
3. **Additive data goes in `manifest.json`; replaced files need no manifest.** A texture swap is
   just the file at the vanilla virtual path. New outfits, weapons, stages and shader settings are
   manifest entries.
4. **Fail per mod, never per game.** A bad zip, bad JSON, or zip-slip path (`../`) disables only
   that mod (`ModRegistry::errors`, printed at startup). A missing mod WGSL file falls back to the
   built-in shader.
5. **Forward compatible.** Unknown manifest fields are ignored and every list is optional. `schema`
   only changes on breaking edits.
6. **No new heavy deps.** `serde`/`serde_json` were already in the tree through Bevy. The zip
   reader is about 40 lines (stored + deflate via existing `flate2`; no zip64/encryption — swap in
   the `zip` crate if that is ever needed).

Python was considered for scripting mods. It is not needed: data-driven JSON covers outfits,
weapons, stages and shader toggles, and WGSL covers shader logic. Add a scripting layer only when
a mod needs *behaviour* (custom moves, AI), and expose it through the same registry.

## 2. Layout

```
RE6-Project/mods/                 (or RE6_MODS=/path)
  MyOutfit/                       loose folder
    manifest.json
    data/chara/pl/pl0000/model/pl0000.mod        ← same virtual path = replaces vanilla
    data/chara/pl/pl0000/model/pl0000_00_BM.tex
  HairPack.zip                    same tree, zipped (manifest.json at zip root)
  LeonTux.arc                     bare native arc, no manifest needed
  .cache/                         unpacked zips/arcs (git-ignored, rebuilt when the source is newer)
```

`nativePC/` prefixes inside a mod are accepted (`nativePC/data/…` = `data/…`).

**Priority:** higher `priority` wins. Ties are broken alphabetically by file name. Every lookup
returns mod copies first, then vanilla packages in the old order (`assets::find_all`). So
`ResolvedMaterial`, `sibling_models`, textures, and the `CharacterManifest` paths (body `.mod`,
camera list, `motsoft` `.lmt`) all honour mods with no per-call changes.

## 3. `manifest.json` schema (v1)

```json
{
  "schema": 1,
  "id": "leon_tux",                 // default: file/folder stem
  "name": "Leon — Tuxedo",
  "version": "1.0",
  "author": "…",
  "priority": 10,
  "enabled": true,
  "shaders": [
    { "feature": "hair", "enabled": true, "file": "shaders/my_hair.wgsl" }
  ],
  "costumes": [
    { "character": "Leon",        // roster name or "pl0000"
      "name": "Tuxedo",
      "body": "data/chara/pl/pl0000/model/pl0000.mod",
      "costume": 3,               // .mrl index (pl0000_<n>.mrl), optional
      "icon": "ui/leon_tux.png",  // menu card, optional
      "loadout": ["wp0000", "wp0100"] }
  ],
  "weapons": [ { "id": "wp0950", "name": "Golden Gun", "icon": "ui/gg.png" } ],
  "stages":  [ { "id": "s9001",  "name": "Custom Yard" } ]
}
```

Rust: `mods::{ModManifest, ShaderEntry, CostumeEntry, WeaponEntry, StageEntry}`. Queries:
`ModRegistry::costumes_for("leon")`, `ModRegistry::shader("hair")`, `resolve_all(virt)`.

## 4. Shader packs (the "Open Shaders" replica)

### 4.1 Architecture

- `Re6ShadersPlugin` (added to `play`) owns one entry per feature in `mods::SHADER_FEATURES`:
  - `"hair"` — **material extension** (the original replica, §4.2);
  - `"color_correct"` — **post-process pass** (Sweep 97, §4.4): the native `color_correct_ps`
    replica. Its uniform (`ColorCorrectUniform`, `@group(0) @binding(0)` + sampler at 1) holds one
    composed 4×4 (`stage_light::Corrector::matrix`, built exactly like native `FUN_00f780f0` +
    compose `FUN_00f80dd0`) and `gamma`/`blend`/`depth_ramp`; the WGSL is
    `shaders/re6_color_correct.wgsl` (embedded weak handle, replaceable per feature). `NO_RE6_COLOR_CORRECT=1`,
    `CC_BLEND=<0..1>`. A feature never assumes the other's material path: hair swaps materials,
    colour correction inserts a camera `ColorCorrectSettings` component and a render-graph node, so
    the next native pass (bloom, DOF…) is another `SHADER_FEATURES` row, not a rewrite.
  - `"spec_mask"` / `"env_map"` — **material extension** `SurfaceExt` (Sweep 100) sharing
    `shaders/re6_surface.wgsl`: uniform `Re6Surface { flags, reflective }` at `@group(2) @binding(110)`,
    `tSpecularMap` texture/sampler 111/112, `tEnvMap` cube texture/sampler 113/114. Claimed by
    `shaders::claim_surface(id, spec, env, fReflectiveColor)` for every non-hair `.mrl` material;
    each half switches on only if its feature is enabled **and** the material binds the texture
    (`FSpecularDisable` / non-`FReflectCubeMap` → unbound). `NO_RE6_SPEC_MASK=1`, `NO_RE6_ENV_MAP=1`.
  Each feature has:
  - an **embedded WGSL**: a `load_internal_asset!` weak handle, which a mod can replace;
  - a **`MaterialExtension`** on `StandardMaterial`, whose uniform is filled from the `.mrl`
    `$Globals` and whose texture handles resolve the native hair shift/specular maps;
  - a **swap system**.
- Spawn code is unchanged and still makes `StandardMaterial`s. `scene::model_materials` *claims*
  the ones a feature applies to (`shaders::claim_hair(id, params, shift, specular)` when
  `FBRDF == FBRDFHair`). `swap_hair` (PostUpdate, `Added<MeshMaterial3d<StandardMaterial>>`) then
  re-points those entities to `ExtendedMaterial<StandardMaterial, HairExt>`. No spawn path needs
  to know which features exist. That keeps shaders decoupled from character/outfit/UI code, which
  answers the concern that UI could interfere with shaders: UI meshes never claim a feature.
- Mod control:
  - `{"feature":"hair","enabled":false}` turns the feature off; `NO_RE6_HAIR=1` does the same.
  - `"file"` replaces the WGSL. It must keep the `Re6Hair` uniform at `@group(2) @binding(100)`;
    shift-map texture/sampler at 101/102; and specular-map texture/sampler at 103/104. The layout is
    the mod ABI.
  - Colour correction is **not** a material feature: the render-graph node is always registered and
    only draws when the camera has a `ColorCorrectSettings` (stamped from the spawn area's
    `mColorCorrect`). A mod replaces the WGSL the same way; `enabled: false` in the manifest skips
    the node (same as `NO_RE6_COLOR_CORRECT=1`). Native `mGamma` → `pow` is a **placeholder** (the
    constant's uploader was never traced); corrector types 2/3/4/6/7/10 are ported, the rest are
    unused by shipped stages and log a warning instead of silently rendering nothing.

### 4.2 `re6_hair.wgsl` (FBRDFHair replica)

- Bevy's `apply_pbr_lighting` provides diffuse, ambient and shadows. Kajiya-Kay replaces the GGX
  lobe (base `specular_tint` is set to black).
- Per directional light, the specular term is:

  `spec = Σ [kajiya(T1,H,e1)·fPrimaryColor + kajiya(T2,H,e2)·fSecondaryColor] · smoothstep(N·L) · light`

  where `T_i = normalize(T + N·(shiftMap.g−0.5+fShift_i))`, `e_i = fShininess·fExpo_i·0.5`, and
  `kajiya = smoothstep(sat(T·H+1))·(1−(T·H)²)^e`. This matches
  `docs/shader_dumps/hair_kajiya_ps.asm`. The result is scaled by `fSpecularColor`,
  `tSpecularMap.g`, and `view.exposure`.
- The strand axis is the mesh tangent, as in the native shader. `HAIR_BITANGENT=1` swaps to the
  bitangent for testing.
- Verified: on Leon (pl0003_0 mats 7/8), 60 hair entities are swapped and show an anisotropic band
  with no blow-out. On Helena, native maps plus one-sided hair rasterization remove the visible crown
  checker in fixed-frame front/back captures. This fixes the white hair that Bevy's built-in
  `anisotropy_strength` produced (Sweep 92).
- **Not yet:** point and spot hair lobes; the native wrap diffuse `sat(N·L·0.75+0.25)`; and exact
  native alpha-blend/depth-write behavior.

### 4.3 Using OpenShadersNRForked-Linux as a source

https://github.com/intosica/OpenShadersNRForked-Linux is a fork of Skyrim Community Shaders. It is
**GPL-3.0** (with a Modding Exception and a Linking Exception, see `EXCEPTIONS.md`). Copying its
HLSL into this repo would make the copied code GPL-3.0. Rules:

- Use it as **reference for technique and structure**: one folder per feature, an ini/json toggle
  per feature, a shared lighting core. That structure is what `SHADER_FEATURES` and the manifest
  `shaders` list copy.
- The RE6 replica math comes from **RE6's own shaders** (`docs/shader_dumps/*.asm`,
  `SHADER_PIPELINE.md`), not from Skyrim code. RE6 *is* Kajiya dual-lobe; CS "Hair Specular" also
  has a Marschner path.
- A user mod that ships GPL WGSL is that mod's licensing concern. The plugin loads it as data.

Next features, in order of payoff (census over 325 `.mrl` / 2322 materials, Sweep 99 — see
[MATERIAL_FORMAT.md](MATERIAL_FORMAT.md) §3 for the full table):

1. ✅ **done (Sweep 100)** `spec_mask` — `shaders/re6_surface.wgsl`, `NO_RE6_SPEC_MASK=1` to
   disable. Original note: `tSpecularMap.g` — **1210** material slots carry a specular map and only hair
   bound it. Cheapest real win: the plumbing (`0x35a` handle + `_MM` fallback +
   specular texture/sampler in the extension uniform) already exists in `Re6Hair`; generalize it to
   `FSpecularMap` materials (skip the 1041 `FSpecularDisable`).
2. `skin`: dual-lobe spec using `fShininess2`/`fSpecularColor2`; the `.mrl` constants are already
   decoded (`$Globals` @39/@64, colour @36/@60), so no new format work.
3. ✅ **done (Sweep 100)** `env_map` — same WGSL, `NO_RE6_ENV_MAP=1` to disable; `tex.rs` parses
   layout `0x6000` cubes. Still open: `FReflectGlobalCubeMap` (runtime cube) and the stub
   `XfEnvCube` slots. Original note: `tEnvMap` (`0x356`) + `FReflectCubeMap` — **971 slots (42%)**.
   Data-side blockers first (not shader work): `tex.rs` rejects layout `0x6000` and the shared
   `XfEnvCube.rtex` is a 16-byte stub — see [TEXTURE_FORMAT.md](TEXTURE_FORMAT.md) §5.
4. `light_falloff`: native `(1−sat((d−start)·invLen))²` instead of Bevy's inverse square.
5. `exposure`: native auto exposure, `1/geomean` with no filmic curve.
6. `vertex_ao`: `FDiffuseVertexColorOcclusion` — **1249 slots**; needs the missed vertex-colour
   offsets in MODEL_FORMAT's layout table decoded first (two layouts are flagged "field not yet
   resolved"), then a `Mesh::ATTRIBUTE_COLOR` upload and an albedo multiply.

Each one follows the same pattern: a WGSL file, an extension struct, a claim in
`model_materials`, and a name added to `SHADER_FEATURES`. Because every one of them is claimed by
**material data** (feature hash, not model name, not a stage constant) and every WGSL is a
replaceable weak handle, a later OpenShaders-style mod can swap the implementation without the
engine having been hardcoded around a particular look — the same rule that kept `hair` and
`color_correct` independent features rather than one monolithic shader.

## 5. Outfits, weapons, and the selection UI

### 5.1 What the native game does (Ghidra, Sweep 93)

- **`FUN_0058ad50(kind, id, variant, …)`** is the resource-set preloader. It looks up a registry
  node with `FUN_00e67750(((kind<<16)|id)<<8 | variant)`, a hash table of 256 buckets at
  `DAT_018145c8` keyed on that packed id. It then loads that node's arcs and recursively requests
  dependencies (enemy bases `uEm5000Base`…, weapons with kind 7, etc.).
- **Players use kind 1.** For `id` = character number and `variant` = costume:
  - It calls `FUN_0054f150(chara, costume, &texSet, 0)`. That scans a **fixed 19-entry `.rdata`
    table at `0x01741df8`** of 4-byte rows `(chara, costume, texSet, flags)`, for example
    `(0,0,0,0f) (0,1,1,0f) (1,0,0,0f) (1,1,1,0f) (1,2,0,0e) (2,0,0,0f) (2,1,0,08) (3,0,0,0f) …`.
    It returns −1 when the pair is missing.
  - It then mounts `uPlTex%02d%d0_%d` (chara, texSet, variant-from-stage) plus the voice arcs
    `uPlVoice%02d…`.
  - It also requests kinds 8–11 for the same id (sub-parts).
- **Consequence:** native costume slots are fixed by that table and by the registry entries.
  Adding a *new* slot to the real game means patching both, plus the menu. In the viewer a new
  outfit is only a `CostumeEntry`, so **nothing about slot count is hardcoded**.
- The native costume/loadout **menu** is not reverse-engineered yet. The next lead is the callers
  of `FUN_0054f150` that pass a UI selection.

### 5.2 Viewer rules that keep the UI open

- Treat character, outfit and weapon lists as **data from the registry**: vanilla `ROSTER` plus
  `costumes_for(name)`. They are not enums. When the selection UI is written it iterates these,
  so N extra outfits means N extra cards.
- A missing `icon` falls back to a text card. A missing `body` file falls back to the vanilla body
  (overlay lookup), so nothing crashes.
- Not built yet (YAGNI until the menu exists):
  - selecting a modded costume in `play` (today the vanilla costume plus file overrides apply);
  - applying weapon `loadout` defaults;
  - stage list entries.

  *(Superseded by §5.3 for outfit + stage selection; `loadout` and icons stay open.)*

### 5.3 The selection menu (Sweep 95) and what applies when

The viewer now has one: `play` builds its rows from the registry every frame, so new mods appear
without a code change. F8 toggles it, Up/Down select, Enter applies.

- **Rows** (`examples/play.rs`, `build_mod_items`): `<character> — vanilla body`, then one per
  `costumes_for(<character>)`, then one per `StagesEntry` across every mod. Cards are text; an
  `icon` is not drawn yet (falls back to the text label, as the rules above require).
- **Apply** writes `mods/profile.json` through `re6_archive::profile::Profile`:

  ```json
  { "character": "Leon", "outfit": "data/chara/pl/pl0000/model/pl0000.mod",
    "costume": 1, "stage": "s0101", "loadout": ["wp0000"] }
  ```

  The file is separate from the mods, so updating a mod never clobbers a selection.
- **When it takes effect:** body, costume and stage are read during `setup`, so a change applies on
  the **next launch** and the menu says so. A live swap would mean re-running the player/asset build
  in `setup` (500 lines), which is a separate, deliberate refactor — not smuggled in behind a menu.
- **Precedence:** an explicit stage argument (`play s0101`) beats the profile; otherwise the saved
  stage is used. The saved character wins over `CHAR_ID`/`START`; with no profile yet the env slot
  is used and recorded as the character.
- **`outfit` is a virtual path, not an index.** `CharacterManifest::body_override` resolves it with
  `assets::find_all` (mods first, then every vanilla package), so the same string selects a vanilla
  costume package, a mod that overrides Leon's `pl0000.mod`, or a mod that adds `pl0001.mod`. No
  slot count is hardcoded on our side either.
- Weapon `loadout` is stored and carried with the outfit but nothing consumes it yet.

## 6. Status / checks

- `cargo test --lib mods`:
  - zip + folder + priority, `nativePC/` prefix, broken manifest and zip-slip rejected, costume
    and shader queries, cache reuse;
  - a bare `Custom.arc` mod unpacked to virtual paths.
- `cargo test --lib shaders`: Leon hair `HairParams` read from pl0003_0
  (0.36/0.288/0.24, shift −0.1/1, 500, 0.2/0.1).
- Runtime: `RE6_MODS=/tmp/re6mods play` with a hair-off manifest and one broken manifest logs
  `mod: flat 'Flat hair'`, `mod skipped: …/bad: manifest.json: key must be a string…` and
  `re6 shaders: hair disabled`, and the game runs.

## 7. DLSS Neural Rendering — Vulkan layer bridge (Sweep 94)

**Result: the bridge works without owning NVIDIA's DLL.** A third-party *implicit Vulkan layer*
already installed on this machine merges NVIDIA's runtime into any Vulkan app. Our viewer was
injected with zero interop code, and it recorded our frames.

### 7.1 What is installed

| Path | What |
|---|---|
| `/usr/share/vulkan/implicit_layer.d/VK_LAYER_NV_dlssnr.x86_64.json` (+ `.i686`) | manifest, `type: GLOBAL`, `enable_environment: VKLayer_DLSS5=1`, `disable: DLSSNR_DISABLE=1` |
| `/usr/lib64/dlssnr/layer/libVkLayer_NV_dlssnr.so` (+ `layer32/`) | the layer |
| `/usr/lib64/dlssnr/helper/dlssnr_helper.exe` | Windows helper that owns the NGX session (runs under Wine/Proton) |
| `~/.local/share/dlssnr/{binaries,prefix}` | `nvngx_dlssnr.dll` (165 MB), `nvngx_dlss.dll`, `nvngx_dlssg.dll`, `nvapi64.dll`, `dxgi.dll`; GE-Proton11-3 prefix |
| `/usr/lib64/dlssnr/bin/dlssnr-shmctl` | inspect/tune the shared frame buffer |
| `/tmp/dlssnr-<uid>/shm.bin` | 1280×720 frame + control header (`magic 0x32524e47`, `version 20`, ~530 MB) |

**Why this is the right bridge.** The layer adds its own device extensions while intercepting
`vkCreateDevice` (`VK_NVX_binary_import`, `VK_NVX_image_view_handle`, `VK_NV_optical_flow`,
dma-buf, timeline semaphores; log line `vkCreateDevice refused the layer's additions …` is its
fallback). wgpu-hal has **no extension passthrough**, so an app cannot enable these itself — the
implicit layer is what makes them exist. Nothing about Windows D3D11/D3D12 interop is involved.

### 7.2 What we verified (this machine, `play` on s1200)

`VKLayer_DLSS5=1 cargo run --release --example play -- s1200` logs:

```
[dlssnr-layer] === VK_LAYER_NV_dlssnr loaded (VKLayer_DLSS5=1) ===
[dlssnr-layer] [layer] vkCreateDevice -> 0x… on NVIDIA GeForce RTX 5060 Ti (inert=0 enabled=1)
[dlssnr-layer] [layer] swapchain 0x… 1280x720 fmt=50 hdr=0 passThrough=0
[dlssnr-layer] [shm] attached /tmp/dlssnr-1000/shm.bin seq_req=20 seq_resp=0
[dlssnr-layer] [pass] composition up: 18 constant slots, stride 256
[dlssnr-layer] [shm] no answer in 20 ms x4 (helper not running); passing frames through, retrying in 5s
```

So: the layer wraps our device, sees the swapchain, sets up the composition pass and offers frames
to the neural pass. What is missing is the **helper** (Wine prefix + NGX session). `dlssnr-shmctl
<shm> status` confirms `model_up=0 helper_state=5 helper_frames=0` while `seq_req` climbs. Tuning
lives in the same header (`dlssnr-shmctl settings|set`): `enabled, passes, preset, style, automask,
intensity, localtone, localstructure, skinstructure, mvec, mvecquality, mvecunits, mvecpixels,
debugview, …`.

### 7.3 Our side of the contract (`re6_archive/src/frame.rs`, `src/bridge.rs`)

- `Re6FramePlugin`: every `Camera3d` gets `DepthPrepass`, `NormalPrepass`, `MotionVectorPrepass`
  and `Msaa::Off` (prepass textures are single-sample). Bevy's motion vectors include **skinned**
  joints — it keeps the previous joint palette — so character velocity is real, not just camera.
- `TAA=1` / `MOTION_BLUR=<shutter>` wire those buffers into Bevy's own temporal passes: the cheap
  in-engine check that velocities are right. `MV_VIEW=<gain>` draws the velocity buffer
  (`|uv delta|·gain` in red/green): static camera+static scene = black, walking = red gradient from
  camera translation with green limb motion on Leon.
- `Re6BridgePlugin` (`RE6_BRIDGE=1`) logs `VkPhysicalDevice`/`VkDevice` through wgpu's `as_hal`, and
  (`RE6_BRIDGE_TRACE=1`) publishes per-frame attachments from a `Render`-schedule system — the
  render world is a sub-app, so the system must be added through `app.get_sub_app_mut(RenderApp)`.
  Observed: `1280x720 depth=("Depth32Float") normal=("Rgb10a2Unorm") mvec=("Rg16Float")`.
- The same cell is readable from gameplay code via `bridge::BridgeShared`.
- `NO_PREPASS=1` restores the old single-pass renderer.

### 7.4 What we cannot hand to the layer

- `DLSSNR.ControlMask`, `UIAlpha` and friends exist only inside `nvngx_dlssnr.dll`, driven by the
  helper's own parameters; the layer's Vulkan side carries colour, depth, motion and its header
  settings only. **Per-pixel masks from `src/mrl.rs` (hair/skin ids) cannot reach the model through
  the stock layer.** Use its `automask=1` (automatic skin mask) or extend the layer's shm protocol
  (out of scope).
- `DLSSNR.BidirectionalDistortionField` is likewise helper-side.

### 7.5 Remaining work, in order

1. Bring the helper up (Wine prefix + `nvngx_dlssnr.dll`), then re-run `play` under
   `VKLayer_DLSS5=1` and watch `dlssnr-shmctl status` go `model_up=1`. Everything else is already
   attached.
2. If depth/motion are not picked up once the model runs, flip `mvec`/`mvecquality`/`mvecunits`
   in the header and compare — the layer can also fall back to NVIDIA Optical Flow (`VK_NV_optical_flow`).
3. Only after that is worth building our own TAA/sharpen fallback for non-NVIDIA GPUs (Bevy TAA is
   already wired; FSR-style upscale would be a `upscale` shader feature).

### 7.6 Helper attempt, Sweep 95 (where it stops)

`dlssnr-helper doctor` is clean (config, exe, `GE-Proton11-3` runner, prefix, DXVK 2.7.1,
`nvngx_dlssnr.dll` all `ok`; `nvngx.dll` missing is optional under Proton). `dlssnr-helper setup`
reports `setup complete`, then `dlssnr-helper start` reports a PID and the runner boots
(`ProtonFixes`, `ntsync: up and running`), but the helper is gone ~60 s later:

- `dlssnr-shmctl <shm> status` stays `helper_state=5 model_up=0 heartbeat=0 helper_frames=0
  layer_composition_up=0`;
- the log never reaches the exe's own banner `[dlssnr] === dlssnr_helper starting ===` (earlier
  sessions did, followed by `[helper] snippet init/create failed at 1920x1080`);
- running the exe by hand through the same runner gives exit code 1 with no message — it is a
  **GUI-subsystem** PE32+ x86-64 binary, so a silent exit means it died before/inside NGX init,
  not in `main`.

Two real findings from the attempt, both worth keeping:

- **`STEAM_COMPAT_CLIENT_INSTALL_PATH` is mandatory** for GE-Proton's launcher: without it,
  `proton` dies with `KeyError: 'STEAM_COMPAT_CLIENT_INSTALL_PATH'` (`g_compatdata.setup_prefix`).
  The helper exports it only when its own `detect_steam_root` finds a Steam root — from a shell it
  does, so this is not the current blocker, but any hand-run must set it.
- A stale `runner_path` that points at the **GE-Proton directory** rather than
  `…/GE-Proton-latest/proton` passes the script's `-x` test (directories are executable) and then
  fails as `exec: … Is a directory`. Check `dlssnr-helper doctor` prints `…/GE-Proton-latest/proton`.

Next debug steps, cheapest first: `WINEDEBUG=+loaddll,+module` around the hand-run to see which
import fails; delete `~/.local/share/dlssnr/prefix/pfx` and re-`setup` (this prefix was upgraded
from `None`); try `runner_type=wine` with system `/usr/bin/wine` instead of Proton.

