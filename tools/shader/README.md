# tools/shader — MFX / MRL / spkg shader RE helpers (Sweep: shader session)

- `mfx.py` — parses `nativePC/system/app_shader/AppShaderPackage.mfx` (override with `RE6_MFX`). Exposes `E` (entries), `ID` (12-bit object id → entry), `members(cb_id)` → (name, float offset, size). Imported by `mrl3.py`.
- `mrl3.py <file.mrl> [mat_index...]` — full MRL material decode: blend/depth/raster states, feature selections (FBRDF=FBRDFHair…), texture bindings, named constant-buffer values.
- `ext.py <file.spkg> <ctab-name> <rank...>` — finds ps_3_0 blobs whose CTAB mentions `<ctab-name>`, sorts by size, writes `out_<rank>.bin`.
- `ctab.py <blob.bin>` — prints CTAB register map (c#/s# → name).
- `dis.c` — Wine helper calling `d3dx9_43!D3DXDisassembleShader`. Build **32-bit**: `i686-w64-mingw32-gcc -O1 dis.c -o dis.exe`; run `wine dis.exe blob.bin` (needs native d3dx9_43.dll in the Wine prefix; 64-bit exe fails with "Bad EXE format").
- spkg source: `python3 tools/python/unpack_arc.py /tmp/spk tools/python/re6_type_map.cfg ../nativePC/sa/DX9/root.arc` (root.spkg holds most shaders incl. light volumes / post filters; SNNNN.spkg per stage; Game.spkg small).
- Disassembly results: `docs/shader_dumps/*.asm`; interpretation in `docs/SHADER_PIPELINE.md`.

**Importing as a library:** `mfx.py`/`mrl3.py` parse `sys.argv` at import time — set
`sys.argv = ['x']` (or `['x', path]` for mrl3) before `import mfx` from another script
(e.g. a census over every extracted `.mrl`).
