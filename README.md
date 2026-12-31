# RE6-Rust

Clean-room Rust/Bevy engine reimplementation, MT Framework file-format parsers, and reverse-engineering research notes for **Resident Evil 6 (PC)**.

> **Copyright / Legal Notice:**
> This repository contains **original source code, shaders, tooling, and documentation only**.
> **No Capcom binaries (`BH6.exe`, DLLs), extracted game archives (`.arc`, `.mod`, `.tex`, `.lmt`, `.sbc`, `.fsm`, `.spc`, etc.), shaders, or copyrighted assets are included.**
> Running the viewer or asset-backed tests requires your own legally owned copy of Resident Evil 6 (PC). Resident Evil is a registered trademark of Capcom Co., Ltd.; this is an independent fan/research project not affiliated with or endorsed by Capcom.

## Repository Layout

| Folder | Contents |
|---|---|
| `re6_archive/` | Rust crate: MT Framework format parsers (`.arc`, `.mod`, `.mrl`, `.tex`, `.lmt`, `.sbc`, `.nav`, `.fsm`, `.xfs`, `.spc`, `.ctc`/`.ccl`, `.lot`, `.stp`) + Bevy playable viewer (`examples/play.rs`, `examples/viewer.rs`). |
| `docs/` | Reverse-engineering notes, format specs, combat/AI docs, and roadmap. Start with `docs/PROJECT_MAP.md` and `docs/AGENT_HANDOFF.md`. |
| `scripts/` | Analysis, audit, and trace helper scripts (`audit_enemies.py`, `sweeps.py`, `scripts/ghidra/`, `scripts/ui_re/`). |
| `tools/python/` | Asset unpack/index helpers (`unpack_arc.py`, `build_index.py`). |
| `tools/shader/` | MT Framework shader inspection utilities. |

## Quick Start (Get Playable in 1 Command)

1. Unpack the required `.arc` archives from your own legally owned Resident Evil 6 (PC) install into `extracted_assets/` (gitignored, stdlib-only Python 3):
   ```bash
   # If this repo sits inside your Resident Evil 6 install folder (default: ../nativePC/arc/DX9):
   python3 scripts/setup_assets.py

   # Or point at your Steam install directory:
   python3 scripts/setup_assets.py --game-dir "/path/to/Resident Evil 6"

   # Optional: unpack all stages (s1200, s1201, s1202, s0101):
   python3 scripts/setup_assets.py --profile full
   ```
2. Run unit tests (tests requiring local game assets skip automatically if `extracted_assets/` is absent):
   ```bash
   cd re6_archive
   cargo test --lib
   cargo test --example play
   ```
3. Build and run the playable Mercenaries viewer (`s1200` Rail Yard):
   ```bash
   cargo run --release --example play -- s1200
   ```

> **For contributors & AI agents:** Read `docs/PROJECT_MAP.md` and `docs/AGENT_HANDOFF.md` first. Whenever you add a new stage, character, enemy, or `.arc` dependency, keep `scripts/setup_assets.py` updated so everyone can reproduce the latest playable state in one command.
