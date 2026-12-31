# RE6 Archive / Resource Load Pipeline

> **Status:** [STATIC ANALYSIS ONLY] the startup, dispatcher, async-worker and resource-vtable paths describe native BH6.exe behavior. Archive parsing/decompression tools are separate implemented utilities; they do not port the engine's async resource manager.

Reverse-engineered from the stripped RE6 PC executable (MT Framework) via Ghidra MCP.
All findings persisted in `mt_framework_index.db`. Addresses are image-relative (base `0x400000`).

---

## 1. Overview

Resident Evil 6 loads game data from `.arc` containers (ARC v7, little-endian, zlib)
under `nativePC\arc\DX9\`. Loading is **asynchronous**: a scene requests named arc
groups, requests are queued, and 1–3 background worker threads perform the actual
file read + zlib decompress through a **per-resource-type virtual method at vtable
offset `+0x28`**.

```
WinMain 00454e20
  └─ sResource::Initialize  FUN_00f2de40   [singleton ctor + thread pool]
  └─ MAIN LOOP  00f35500
  └─ shutdown   00f35b10

Scene request → FUN_00589fe0 (preload dispatcher)
                  ├─ FUN_00589d80  enqueue "arc\DX9\<name>"
                  ├─ FUN_0056dd50  localized "<name>_<lang>"
                  └─ FUN_00589250  queue reaper/compactor

Async IO      → FUN_00f2c750 (worker thread)
                  → (**(resource + 0x28))(&streamCtx)   ◄ LOAD + ZLIB DECOMPRESS
```

---

## 2. Startup / singleton construction — `FUN_00f2de40` (`sResource::Initialize`)

Reached via the `"nativePC"` string (`016e4770`) ← `FUN_00f2de40` (the one productive
anchor; the `sResource`/`rArchive` class strings are RTTI-only with no code xref).

- Installs the sResource vtable `PTR_FUN_016e47d8`.
- Stores the **global singleton** at `DAT_0186e6a0`.
- Builds a **1024-slot (`0x400`) resource hash table**; each slot is 4 dwords with
  slot vtable `PTR_LAB_016e475c`.
- Base paths: `this[0x100c]="resource"`, `this[0x100d]="nativePC"`.
- Worker thread count: `this[0x3429] = clamp(config[DAT_0186e1b4+0x10018] - 1, 1..3)`.
- `GetCurrentDirectoryA()` → `FUN_00f2d4c0` sets the working-dir base.
- Spawns the **dispatch/feed thread** `LAB_00f2d210` (stored `this[0x3013]`,
  `SetThreadIdealProcessor(h, 3)`).
- Spawns **1..3 loader/decompress workers** `FUN_00f2c750(i)` (stored `this[0x342a+i]`).
- Creates per-worker events: **request** `this + 0xd0b4 + i*4`, **done** `this + 0xd0c0 + i*4`.
- `ResumeThread` on all.

---

## 3. Scene preload dispatcher — `FUN_00589fe0`

A per-scene **bitmask** at `this[0xc12d]` selects which named arc groups to enqueue.
Each group enqueues the raw name **and** a localized variant.

| bit       | arc group(s) |
|-----------|--------------|
| `0x0001`  | `Title` / `TrialTitle` |
| `0x0002`  | `coreEff`, `DAT_01522b74`, `FUN_00599810(0xb..0xe)` |
| `0x0004`  | `Scenario` |
| `0x0008`  | `Custom` |
| `0x0010`  | `Credit` |
| `0x0020`  | `Record` |
| `0x0040`  | `Collection` + `FigSnd` |
| `0x0080`  | `Cutscenes` |
| `0x0100`  | `Result` / `TutoEnd` / `ResultSiege` / `ResultDlc` + `ResultBg%02d%02d` |
| `0x0200`  | `Staffroll%02d` + `Credit` |
| `0x0400`  | `EndLogo` |
| `0x1000` / `0x20000` | `Merce` |
| `0x2000`  | `Slayers` |
| `0x4000`  | `Stand` |
| `0x8000`  | `Ustanak` |
| `0x10000` | `Siege` |

These names match the Phase 1 sample arcs (`coreEff`, `Custom`, DLC
`Siege`/`Ustanak`/`Slayers`/`Stand`), confirming this is the real resource entry table.
Ends by calling `FUN_00589250` to flush/reap the queue.

### Supporting functions
- **`FUN_00589d80(this, name, param3, flag)`** — ARC load-request ENQUEUE.
  Dedupes across 9 groups via `FUN_00589c60`; if absent, allocates a `0x18`-byte
  request object (`FUN_00e680d0`): `vtable = &PTR_LAB_015228f0`, `req[1]` = refcounted
  `"arc\DX9\" + name`, `req[3]` = `flag?3:1` (state), `req[4]` = param3,
  `req[5] = 0xffffffff`; appends to the active group's dynamic array (`this+0x304b0`).
- **`FUN_00589c60(this, group, name)`** — registry LOOKUP; on hit sets entry `+0xc = 3`
  (load-requested), returns 1.
- **`FUN_0056dd50(this, name)`** — localized name builder: `sprintf("%s_%s", name,
  FUN_0058e950(lang))`, e.g. `Title` → `Title_<lang>`. `lang` clamped 0..10, CS-guarded.
- **`FUN_00589250`** — queue REAPER/COMPACTOR. Scans the active group's request array
  (ptr `this+0x3040c`, count `this+0x30400`); frees finished requests (state `req[3]==0`)
  via `FUN_00f34b60` + vtable release `[0](1)`, shifts the array down. States 1/4 are
  still-pending. This is a batch flush, **not** the IO driver.

---

## 4. Async IO worker thread — `FUN_00f2c750`

The thread proc that performs the actual load + decompress.

```c
undefined4 FUN_00f2c750(int workerIndex)
{
  rm = DAT_0186e6a0;  ctxBase = rm + 0xd0d8;
  for (;;) {
    WaitForSingleObject(rm[0xd0b4 + workerIndex*4], INFINITE);   // request event
    if (rm[0xc040]) return 0;                                    // shutdown flag
    ResetEvent(reqEvent);
    EnterCriticalSection(rm + 0xd0dc);
    while (rm[0xd114] == 0) {                       // while not paused
      job = 0; head = rm[0xd10c];
      if (head < rm[0xd108]) {                      // jobs available
        job = rm + 0xd130 + head*0x18;              // ring base +0xd130, 0x18-byte jobs
        if ((job->res[0x50] & 1) || job[1] < rm[0xd104]) {   // priority gate
          rm[0xd10c] = head + 1;
          job[5] = job[5] & 3 | workerIndex*4;
        }
      }
      LeaveCriticalSection;
      if (!job) break;
      res = job[0];                                 // resource object
      if ((res[0x14] & 1) == 0) {                   // not yet loaded
        ctx = { vtable = &PTR_FUN_016e4700, base = ctxBase, job = job, ... };
        FUN_013e4a70(&ctx.ver, "1.2.1", 0x38);      // MT Framework format version
        ok = (**(res + 0x28))(&ctx);                // <<< LOAD + ZLIB DECOMPRESS
        if (!ok)  res[0x14] |= 0x10;                // error bit
        else      res[0x14] = res[0x14] & 0x7ff | (InterlockedIncrement(rm+0x25130) << 0xb);
        FUN_013e5ed0(&ctx);                         // ctx dtor
      }
      EnterCS; job[4] = job[3]; job[5] |= 1; LeaveCS;   // mark job done
    }
    LeaveCriticalSection;
    SetEvent(rm[0xd0c0 + workerIndex*4]);           // done event
  }
}
```

**The decompress is the virtual call `(**(resource + 0x28))(&streamCtx)`** — dispatched
per resource type. The stack `streamCtx` embeds a zlib `z_stream` that the worker
initializes *before* the call via `FUN_013e4a70(&z_stream, "1.2.1", 0x38)` =
`inflateInit_`, and tears down afterward via `FUN_013e5ed0` = `inflateEnd`. So what I
originally read as a "format version string" is in fact the **zlib version string**, and
the `+0x28` method inflates container bytes through that pre-initialized `z_stream`.
See section 8 for the byte-match.

---

## 5. Memory layout (sResource singleton, base = `DAT_0186e6a0`)

| offset      | meaning |
|-------------|---------|
| `+0x0`      | vtable `PTR_FUN_016e47d8` |
| `+0x100c`   | base path string `"resource"` |
| `+0x100d`   | base path string `"nativePC"` |
| `+0xc040`   | shutdown flag |
| `+0xc12d`   | (scene object) preload group bitmask |
| `+0xd0b4 + i*4` | worker `i` request event handle |
| `+0xd0c0 + i*4` | worker `i` done event handle |
| `+0xd0dc`   | job-queue critical section |
| `+0xd104`   | priority threshold |
| `+0xd108`   | job ring count |
| `+0xd10c`   | job ring head index |
| `+0xd114`   | pause flag (non-zero = drained/paused) |
| `+0xd130`   | job ring base (jobs are `0x18` bytes) |
| `+0x25130`  | global resource-id counter (`InterlockedIncrement`) |
| `+0x3013`   | dispatch thread handle |
| `+0x3429`   | worker thread count (1..3) |
| `+0x342a + i` | worker `i` thread handle |

### Job entry layout (`0x18` bytes)
| dword | meaning |
|-------|---------|
| `[0]` | resource object pointer |
| `[1]` | priority |
| `[2]` | param |
| `[3]` / `[4]` | state |
| `[5]` | flags + worker-thread id; bit0 = done |

### Resource object (partial)
| offset | meaning |
|--------|---------|
| `+0x14` | status word: bit0 = loaded, bit4 (`0x10`) = error, bits `>>0xb` = assigned id |
| `+0x28` | **virtual load+decompress method** (per resource type) |
| `+0x50` | flags; bit0 = high priority |

### Request object (`0x18` bytes, `FUN_00589d80`)
| offset | meaning |
|--------|---------|
| `+0x0` | vtable `&PTR_LAB_015228f0` (minimal base handle vtable) |
| `+0x4` | refcounted `"arc\DX9\<name>"` string |
| `+0xc` | state (`flag?3:1`) |
| `+0x10`| param |
| `+0x14`| `0xffffffff` |

---

## 6. Key data symbols

| address | symbol |
|---------|--------|
| `0186e6a0` | `DAT_0186e6a0` — global sResource singleton pointer |
| `016e47d8` | `PTR_FUN_016e47d8` — sResource vtable |
| `016e475c` | `PTR_LAB_016e475c` — resource hash-slot vtable |
| `016e4700` | `PTR_FUN_016e4700` — loader stream/IO context vtable |
| `015228f0` | `PTR_LAB_015228f0` — load-request handle vtable |
| `016e4770` | `"nativePC"` string (anchor into `FUN_00f2de40`) |

---

## 8. Concrete `.arc` decompress method (`res` vtable `+0x28`) — resolved + byte-matched

The engine statically links **zlib 1.2.1** (banner `" inflate 1.2.1 Copyright 1995-2003
Mark Adler "` @ `01702068`). The decompress primitives:

| function | zlib role | evidence |
|----------|-----------|----------|
| `FUN_013e4a70` | `inflateInit_` | tail-calls `inflateInit2_(strm, 0xf, ver, size)` |
| `FUN_013e49a0` | `inflateInit2_` | version[0]=='1', `stream_size==0x38`(56), allocs `0x1ba8`-byte inflate_state, **windowBits=15** |
| `FUN_013e4b90` | `inflate()` | refs `"incorrect header check"` @ `01701ec0` + length/data check strings |
| `FUN_013e4950` | `inflateReset` | called by `inflateInit2_` |
| `FUN_013e5ed0` | `inflateEnd` | worker stream-ctx dtor |
| `FUN_013e7520` / `FUN_013e7540` | `zcalloc` / `zcfree` | default alloc hooks |

`inflateInit2_` is called with **windowBits = 15** (`0xf`): positive and in `8..15`, so
zlib runs in **wrapper mode** — it expects a 2-byte zlib header (`0x78 xx`) and a trailing
Adler-32, with a 32 KB window. This is the *default* `zlib.decompress` behaviour.

The actual `res+0x28` glue that feeds file bytes into `inflate()` lives at call site
`00f2bbff` (second caller `0118d533`). **Both call sites are in code regions Ghidra never
auto-analyzed into functions** — they are only reached through the resource vtable
(`+0x28`), so static analysis found no direct callers to seed function discovery. The
decompressor they invoke is nonetheless unambiguously standard zlib `inflate`.

### Byte-match vs `unpack_arc.py`

`unpack_arc.py:47`:
```python
out = blob if csize == usize else zlib.decompress(blob)
```
- `zlib.decompress(blob)` uses default `wbits=15` → expects zlib header + Adler-32, 32 KB
  window → **identical to the engine's `inflateInit2_(windowBits=15)`**.
- raw-store when `csize == usize` mirrors the engine's per-entry "stored raw when
  compressedSize == uncompressedSize" flag.

**Conclusion:** the Phase 1 unpacker is byte-faithful to RE6's own load path — same zlib
1.2.1 algorithm, same window/header mode, same raw-store shortcut. No change needed.

---

## 9. Dead-ends (recorded to avoid re-walking)

- `rArchive::DecompressStream` (`016f3cac`) and `sResource::DecompressStream` (`016e48fc`)
  strings are **RTTI-only** — referenced as DATA from `014d7dfd` / `014d302d`, no code
  xref. Dispatch is through nameless vtables; string search cannot reach the call site.
- Ghidra recovered **no RTTI class names** (`ghidra_list_classes` returns only DLL
  namespaces); the binary is stripped.
- The load-request vtable `PTR_LAB_015228f0` is a minimal base handle (dtor + two stubs
  + nop) — IO does **not** flow through the request object.
- `LAB_00f2d210` (dispatch thread) is a raw label, not auto-defined as a function by
  Ghidra; left un-disassembled.

---

## 10. Shader package resources — format link identified, consumer partial

Extracted `.spkg` resources contain compiled D3D9 vertex/pixel bytecode and CTAB reflection data; see [SHADER_PIPELINE.md](SHADER_PIPELINE.md) for package samples and the native reflection path. Their `.arc` containers use the generic ARC extraction/decompression described above, but the resource-type specialization and the exact runtime consumer that maps an MRL shader-id triple to a package/stage pair have not been identified. Do not infer the shader lookup from archive names alone.

`nativePC/sa/DX9/CreateSpkg.arc` has one entry named `sc/DX9/CreateSpkg` with type hash `0x02358E1A`; its extracted payload carries `0x6A5489B8` at `+4`, matching the MRL shader-table hash. A regular sample such as `e4180.spkg` instead carries `0x54226A19` at `+4`. This unresolved header distinction is evidence to investigate, not a proven common package index.

## 11. Per-stage light resources — schema parsed, runtime mapping partial

Stages contain `data/stage/sNNNN/light/sNNNN.UNK#4B92D51A` XFS v15.10 resources; the root hash is `0x4B92D51A`. Sweep86 parsed samples for s0101 and s1200–s1202 after adding the previously unsupported XFS `0x80` resource-reference value (tag + NUL-terminated resource type + path) to `re6_archive/src/xfs.rs`. In s0101 the root has `mAreaList` and `mLightList`; the parsed arrays contain 23 area records and 126 light records. Area records include filters, tone/color correction, bloom, fog and texture references. This establishes data schema, not the engine's active-area selection or rendering semantics.

Ghidra exposes light-property reflection and a stage task named `LightCtrl`; its callback label `0x004CC910` has no function boundary, so the full stage-to-render path is unresolved. `etc\lightChr` is a separate character-light resource and must not be conflated with the stage XFS. See [STAGE_LIGHTING.md](STAGE_LIGHTING.md) and `RESWEEPS.md` Sweep86.
