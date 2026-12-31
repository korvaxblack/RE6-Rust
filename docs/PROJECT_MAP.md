# Project map (where things live)

Quick index so a fresh session does not have to re-discover the repo. Read
`AGENT_HANDOFF.md` (current status, uncommitted work) first; `GHIDRA_MAP.md` has
the binary cheat sheet; `ENEMY_WEAPONS_AND_AI.md` has the enemy weapon mount
math (`0x017497b0`), weapon/LMT classification, and `cPosAdjust` stair logic
(audited via `scripts/audit_enemies.py`); `ANIMATION_FORMAT.md` / `ACTION_TABLE.md` /
`GAME_MODES.md` / `PLAYER_CONTROLLER.md` have format details.

Line numbers drift fast (`play.rs` is ~20k lines) — use the `fn`/`struct` names as
the real anchors (`grep -n "fn animate_enemies" re6_archive/examples/play.rs`).

## Repo layout

| Path | What |
|------|------|
| `re6_archive/src/` | Rust library: asset parsers (`lmt.rs`, `model.rs`, `lot.rs`, `fsm.rs`, `stage.rs`, `game_mode.rs`, `collision.rs`, `combat.rs`, `face.rs`, `tex.rs`, `sound.rs`, `xfs.rs`, `stp.rs`, …), bridge to Bevy (`bevy_bridge.rs`), shared state. |
| `re6_archive/examples/play.rs` | The whole playable viewer (stage, player, combat, camera, Mercenaries enemies/pickups, screenshot harness). |
| `re6_archive/examples/play_fx/gunfire.rs` | `mod gunfire;` player weapon fire, hit detection, enemy HP/death state (does not despawn corpses; `animate_enemies` does). |
| `re6_archive/examples/probe_*.rs` | Small read-only probes for formats/assets (run with `cargo run --release --example probe_<x>`). |
| `extracted_assets/` | Unpacked game data used by the viewer (read-only truth). |
| `scripts/` | `re6_sweep.py` (MCP client + sweep engine), `sweeps.py`, `peek.py` (fast exe peek CLI), `start-pyghidra-mcp.sh`, trace/capture drivers. |
| `docs/` | Handoff + format docs + Ghidra notes. |

## Build / run / capture

From `re6_archive/`:

```bash
cargo build --release --features viewer --example play
# normal run (needs a display):
./target/release/examples/play s1200
# headless screenshot at frame 45 (fixed 1/60 dt implied), exits when saved:
ENEMY_SET=all SHOT=/tmp/shot.png SHOT_FRAME=45 timeout 120 ./target/release/examples/play s1200
# multi-frame capture -> /tmp/shot.png, /tmp/shot-1.png, ...
SHOT=/tmp/shot.png SHOT_FRAME=30,60,90 ./target/release/examples/play s1200
```

Common env switches (full list in `play.rs` header lines 1–48):
- Start/stage: `SPAWN=x,y,z`, `ENEMY_SET=all|emNN|none`, `ENEMY_DEMO=0`, `WEAPONS=…`
- Enemies: `ENEMY_CLIP_IDLE/WALK/ATTACK/DEATH=<slot id>`, `ENEMY_TRACE=1` (per-frame anim log)
- Debug: `TRACE=1`, `FIXED_DT=1`, `FPS=<n>`, `NO_SHADOWS=1`, `WINDOW=WxH`
- Player/combat: `AUTOFIRE=…`, `AUTOAIM=1`, `AUTOWALK=w|a|s|d`, `FIRE_TRACE=1`, `POSE_TRACE=1`

Tests: `cargo test --release --features viewer --lib game_mode`; `cargo check
--release --features viewer --example play`. `play` has its own test suite (see
`cargo test --release --features viewer --example play`).

## `play.rs` navigation (approx. lines, Dec 2026)

| Area | Anchor |
|------|--------|
| Header: controls / env vars | top of file |
| `game_fps()` (default 60, `ANIM_FPS` override) | ~104 |
| System scheduling (`.add_systems(Update, …)`) | ~3300–3360 |
| `enum EnemyAction`, `struct Enemy`, `EnemyAnims`, `EnemyModel`, `fn enemy_clip` | ~3445–3480 |
| `mod gunfire;` / `mod audio;` / `mod hud;` (`play_fx/{gunfire,audio,hud}.rs` — see `docs/AUDIO_SYSTEM.md`, `docs/HUD_SYSTEM.md`) | ~5868 |
| `fn load_prop_asset` (model → `StagePropAsset`: parts, materials, locals, parents, inverse bindposes) | ~5238 |
| Mercenaries enemy spawn (stage lots + demo spawns, LMT load, joint/mesh entities) | ~5759–5850 |
| Player: `struct Player`, `PlayerAction`, animation sampling, `fn animate_player` | ~4900–5300, ~14725 |
| Weapon hand/weapon input/combat systems | ~8900–12400 |
| `fn enemy_chase` (steering, facing, Idle/Walk/Attack transition) | ~14439 |
| `fn animate_enemies` (pose sampling onto joints, attack hit, corpse cleanup) | ~14484 |
| `fn auto_shot` (screenshot harness) | ~15824 |

## Enemy state (2026-12-25, Pass 36)

- **Rendering & Weapons**: skinned `uEm1000` model (27 joints, `EnemyPart(enemy)`), with native right-hand weapon attachment (`0x017497b0` mount table in `docs/ENEMY_WEAPONS_AND_AI.md`) across all `s1200` weapons (`uWp1200` SMG, `1201` Sniper, `1202` AR, `1204` RPG, `1205` Stun Rod, `1206` Sword, `1208` Heavy). `EnemyModel::clips` loads 23 native `ghga`/`g00` clips + 7 `gcca` sword/unarmed clips.
- **Navigation, Traversals & Anti-Stuck**: `StageNav` (`s1200.nav` A* pathfinding), `StageLadders` (`cSetInfoSmVLadder`), `cPosAdjust` stair stride conservation + `PRESS` separation, native `uEm1000` traversals (`Up1m/2m/3m`, `Down1m`, `JumpDown→JumpLand`, `Over1m`, `LadderStart→Climb→TopOut` from `em1000_g00.lmt` 210..248), and 3-tier anti-stuck recovery (repath → NavMesh snap → Mercenaries spawn recycle).
- **Tactical Combat (`src/enemy_ai.rs`)**: `AttackRights` kill-band token coordinator, 360° angular encirclement, LOS-gated weapon-specific `RangedFire` bursts (with enemy gunfire SE), intelligent aim-evade juking, point-blank `Taunt` cancel, distance-aware `Attack`/`Attack2`, poise → stagger/knockdown, and `Death` corpse cleanup. See `docs/ENEMY_WEAPONS_AND_AI.md`.
- **In-Game 3D HUD (`play_fx/hud.rs`)**: 100% authored native `Gadget00..03` 3D HUD (`vital_00..03.mod` + `itslot_00..03.mod`) with additive holographic glow/glass, bullet-strip ammo bar (`etcicon_BM_NOMIP.tex`), herb/RB badge, and D-pad cross selector. See `docs/HUD_SYSTEM.md`.

Useful enemy probes (in `re6_archive/`, release build):
- `probe_enemy_anim`: LMT slot → bone remap mapping, clip frame counts/loops.
- `probe_enemy_pose`: per-slot pose metrics. Supports `SLOTS=0,14,86,200` and
  `MOD=…/em1000.mod`; prints `clip id fr loop travel headY0 headY1 headYmin
  pelvisYmin handFwd handLow` (lying ≈ headY < 30, in-place loops travel ≈ 0).

## Assets (enemy)

- Model: `extracted_assets/uEm1000/data/chara/em/em1000/model/em1000.mod`
- Motion banks: `extracted_assets/uEm1000Base/soft/chara/em/em1000/motsoft/`
  (`em1000_g00.lmt`, `em1000_gcob.lmt`, `em1000_gkama.lmt`, `em1000_ghga.lmt`)
- Other enemy data: `uEm1000Base/soft/chara/em/em1000/` (`em1000.hit`,
  `em1000.jex`, `em1000.rdd`, `em1000.UNK#*`).

## Binary / Ghidra

See `GHIDRA_MAP.md`. `scripts/peek.py` wraps the fast raw-PE searches and the
PyGhidra MCP decompile/disasm; start the server with
`scripts/start-pyghidra-mcp.sh` first for MCP commands.
