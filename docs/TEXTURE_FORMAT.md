# RE6 `.tex` Texture Format (PC / DX9)

> **Status:** [IMPLEMENTED] `.tex` parsing and supported DX9 texture upload paths are in `re6_archive/src/tex.rs`; unsupported format variants and native engine behavior remain [STATIC ANALYSIS ONLY]/unverified.

MT Framework texture container. Validated across the 64 non-font `.tex` samples in
`extracted_assets`. Little-endian. Confidence: **[C]** confirmed, **[P]** probable, **[?]** open.

RE6 PC ships its render assets under `nativePC/sa/DX9/`, so the pixel formats are **DX9
block-compressed** (BC1/BC3, DXT5nm normals) or uncompressed RGBA8 — BC7 is impossible on this target.

## 1. Header

| Offset | Type | Field | Notes |
|--------|------|-------|-------|
| `0x00` | `char[4]` | **magic** `TEX\0` | **[C]** |
| `0x04` | `u32` | **a** | low 16 = version `0x009A`; high 16 = layout flags **[C]** |
| `0x08` | `u32` | **b** | packed dims (below) **[C]** |
| `0x0C` | `u32` | **c** | format byte = `(c >> 8) & 0xFF` **[C]** |
| `0x10` | `u32[mipCount]` | **mip offset table** | absolute byte offsets, one per mip **[C]** |

Packed dims word **b**:

```
mipCount = b & 0x3F
width    = (b >> 6)  & 0x1FFF
height   = (b >> 19) & 0x1FFF
```

Layout flags (`a >> 16`):
- `0x2000` — normal: mip offset table at `0x10`, pixels at the listed offsets. **[C]**
- `0x6000` — **cube map [C — decoded Sweep 100, parsed by `tex.rs`]**. Same 0x10-byte header
  (format byte **is** `(c >> 8) & 0xFF`: `0x11406`→`0x14` BC1, `0x12306`→`0x23` BC3,
  `0x10206`→`0x02` **RGBA16F**, 8 B/texel). Then `0x10..0x7C` = 27 `f32` (an SH9 RGB irradiance
  prelude; `0xCD` fill in some s1200 files), then **`u32[6 × mip]` offsets at `0x7C`**, face-major
  (face 0 mips 0..n, face 1 …), faces in D3D order +X −X +Y −Y +Z −Z. Each face's full chain is
  contiguous, so the pixel block from the first offset is exactly the wgpu layer-major cube upload.
  Size check: `0x7C + 24·mip + 6·chain` — BC1 32² mip5 `0x7C+120+6·688 = 4372`, BC3 32² mip5 `8500`,
  RGBA16F 32² mip1 `0x94+6·8192 = 49300`, BC1 64² mip6 `16684`. (Sweep 99's "0xF4 prelude ending
  in a 5-entry mip table, two chains" reading was wrong: `0xF4` is just `0x7C + 6·5·4`, and the
  "mip table" was face 0's slice of the 30-entry face table.)

Corpus census (`extracted_assets/**/*_CM*.tex`, 19 files): 8 × (`0x6000`, mip 5, 32×32, `0x12306`,
8500 B), 5 × (`0x6000`, mip 5, 32×32, `0x11406`, 4372 B), 2 × (`0x6000`, mip 1, 32×32, `0x10206`,
49300 B), 1 × (`0x6000`, mip 6, 64×64, `0x11406`, 16684 B), 3 × (`0x2000`, mip 8, 256×256,
`0x11401`, 43744 B — these already parse today).

## 2. Format byte → surface format

`(c >> 8) & 0xFF`, mapping confirmed by block-size math (`mip0_bytes == blocks × bytesPerBlock`)
across every sample:

| Code | Format | Bytes/block | Typical suffix (role) |
|------|--------|-------------|------------------------|
| `0x02` | **RGBA16F** uncompressed (HDR) | 128 (8 B/texel) | `_CM_*` HDR cube maps (s1200) |
| `0x14` | **BC1** (DXT1), sRGB | 8 | `_BM`, `_CM` diffuse |
| `0x18` | **BC3** (DXT5), sRGB | 16 | `_BM` diffuse + alpha |
| `0x19` | **BC1** (DXT1), linear | 8 | `_MM`, `_AM` mask |
| `0x1F` | **DXT5nm** (BC3: X in alpha, Y in green), linear | 16 | `_NM` tangent-space normal |
| `0x25` | **BC3** (DXT5), linear | 16 | `_PM` parameter map |
| `0x27` | **RGBA8** uncompressed | 64 (4 bpp×16) | `_LIN` lookup/ramp |
| `0x2F` | **BC3** (DXT5), linear | 16 | `_GM` |

sRGB-ness is inferred from role: color maps (`_BM`/`_CM`) decode as sRGB; data maps
(normal/mask/param) as linear. **[P]** for the sRGB split, **[C]** for the block size.

Mip level 0 occupies `[offset[0], offset[1])` (or `[offset[0], EOF)` when `mipCount == 1`).
Block count for a BCn surface is `ceil(w/4) × ceil(h/4)`.

## 3. GPU upload (no CPU decode)

We do **not** decode BCn blocks on the CPU. wgpu (hence Bevy) decodes BC1/BC3 natively
on upload when the `TEXTURE_COMPRESSION_BC` feature is present (default on desktop). The core
`re6_archive::tex` parser therefore returns the raw mip-0 block bytes plus a `TexFormat`; the
`bevy` feature maps `TexFormat → wgpu::TextureFormat` and uploads the **full stored mip
chain** (every level the file already carries — see below) wrapped in a `bevy::Image`:

| `TexFormat` | `wgpu::TextureFormat` |
|-------------|------------------------|
| `Bc1 { srgb:true }` | `Bc1RgbaUnormSrgb` |
| `Bc1 { srgb:false }` | `Bc1RgbaUnorm` |
| `Bc3 { srgb:true }` | `Bc3RgbaUnormSrgb` |
| `Bc3 { srgb:false }` | `Bc3RgbaUnorm` |
| `Dxt5Nm` | `Bc3RgbaUnorm` *(fallback only — normal maps are CPU-decoded, see below)* |
| `Rgba8` | `Rgba8UnormSrgb` |

### `_NM` normal maps are DXT5nm, CPU-decoded

Format `0x1F` was first read as BC5 (two BC4 channels). **It is DXT5nm**: a BC3 block whose
alpha half (BC4-style, 8 B) holds normal **X** and whose colour half (BC1, 8 B) holds normal
**Y in green**; every colour endpoint has red = blue = 31 (full). Proof
(`examples/probe_nm.rs` + python check on `pl0000_00jacket_NM` and three `s0101` `_NM`):
R/B endpoints are 31 in 100% of blocks, and X(alpha)/Y(green) gives `x²+y² ≤ 1` for 100% of
texels (the BC5 reading: 85% on the jacket). Reading the colour half as BC4 produced the
high-frequency speckle on Leon's jacket and on all scenery. Test:
`tex::tests::dxt5nm_xy_inside_unit_disc`.

For `_NM` the `bevy` bridge:

1. **CPU-decodes** X from the alpha block and Y from the colour block's green.
2. **Reconstructs Z** per texel: `z = sqrt(max(0, 1 - x² - y²))`, written as `(x, y, z, 1)`.
3. **Generates a full mip chain** by 2×2 box-averaging the *normal vectors* and renormalizing.
4. Uploads the chain as **linear `Rgba8Unorm`** with trilinear sampling.

`StandardMaterial` normal mapping also needs per-vertex tangents — the viewer calls
`Mesh::generate_tangents` (from UVs) on every textured primitive.

### Diffuse/mask (BC1/BC3) use the file's own stored mip chain

Unlike normal maps, diffuse (`_BM`/`_CM`) and mask (`_MM`/`_PM`/`_GM`) surfaces stay
block-compressed for the GPU, so we **do not** CPU-generate their mips (that would need a BCn
*encoder*: decode → box-filter → re-encode). MT Framework already authored a complete mip chain
into every `.tex` — the `0x10` offset table has one entry per level and the levels run
contiguously from `offset[0]` to EOF. `Texture::parse` keeps the whole chain in `mips`; the
`bevy` bridge uploads it with `mip_level_count` set, and the viewer's sampler (`clamped()`) is
already trilinear, so diffuse surfaces downscale smoothly instead of aliasing under minification.

`Texture::gpu_mip_chain()` returns `(&chain, levels)`, clamping `levels` to the number of
*complete* levels actually present so a truncated/padded file can never trip wgpu's
`mip_level_count`-vs-data-length assertion (it would panic on upload). Verified live: `sm1710_00_BM`
(1024×512 BC3 sRGB, **10 mip levels**) uploads and renders with no validation error.

## 4. Rust API (`re6_archive::tex`)

```rust
pub enum TexFormat { Bc1 { srgb: bool }, Bc3 { srgb: bool }, Dxt5Nm, Rgba8 }
impl TexFormat { pub fn from_code(code: u8) -> Option<Self>; }

pub struct Texture { pub width: u32, pub height: u32, pub mip_count: u32,
                     pub format: TexFormat, pub mip0: Vec<u8>, pub mips: Vec<u8> }
impl Texture {
    pub fn parse(d: &[u8]) -> Result<Self, TexError>;
    // Stored mip chain + complete-level count (clamped so wgpu's size assertion holds).
    pub fn gpu_mip_chain(&self) -> (&[u8], u32);
    // DXT5nm `_NM` only: decode + reconstruct Z -> single-level linear RGBA8 (w, h, rgba).
    pub fn decode_normal_rgba8(&self) -> Option<(u32, u32, Vec<u8>)>;
    // Same, plus a box-averaged renormalized mip chain: (w, h, levels_concatenated, count).
    pub fn decode_normal_mips(&self) -> Option<(u32, u32, Vec<u8>, u32)>;
}
// 1 + floor(log2(max(w,h))): number of levels in a full chain down to 1x1.
pub fn mip_level_count(w: u32, h: u32) -> u32;

// feature = "bevy":
impl Texture {
    pub fn to_bevy_image(&self) -> bevy::image::Image;        // raw BCn / RGBA8, full stored chain
    pub fn to_bevy_normal_image(&self) -> bevy::image::Image; // DXT5nm -> RGBA8 + Z + mips
}
```

## 5. Open items

- ~~`0x6000` cube layout~~ — done: `Texture.faces == 6`, `to_bevy_image` emits a 6-layer
  `TextureViewDimension::Cube` image (`tex.rs::parse_cube_maps` test). Consumer: `env_map` feature
  (`shaders/re6_surface.wgsl`, MATERIAL_FORMAT.md §3).
- **Default env cube missing from assets:** the shared `system/texture/XfEnvCube.rtex`
  (`extracted_assets/uSm1001`, `uSm1007`, …) is a **16-byte stub** — the real cube lives behind the
  package id, so `tEnvMap` needs either a stage-local `_CM` texture or a neutral fallback.
- sRGB vs linear is heuristic by suffix; the true flag may live in the material (`.mat`,
  not yet extracted) or elsewhere in word **c**. **[?]**
- Per-texel semantics of `_MM`/`_PM`/`_GM` channels await `.mat` shader binding. **[?]**
- Hair assets `pl_VTF.tex` (128×4, code `0x0e`) and `pl0000_50_hair_MVTF.tex` (128×128, code `0x28`) use format bytes not yet mapped by `TexFormat::from_code`; their layout and shader roles remain unknown. See [SHADER_PIPELINE.md](SHADER_PIPELINE.md). **[?]**
