# Agent handoff (consolidated — single source; supersedes any HANDOFF_FOR_GPT_LUNA.md)

> **⚠ MANDATORY RULE — HEADLESS ONLY FOR ALL AGENT RUNS/TESTS/CAPTURES:**
> Agents MUST run, test, screencap, or record `play` / `viewer` **headless only** (e.g. `xvfb-run -a env SHOT=/tmp/... SHOT_FRAME=... ./target/release/examples/play s1200`). Never launch a visible desktop window on the user's display (`DISPLAY=:0`).

> **⚠ MANDATORY RULE — KEEP ONE-COMMAND COLLABORATOR SETUP IN SYNC (`scripts/setup_assets.py` & `README.md`):**
> Whenever you add or require a new `.arc` archive, stage, character, enemy, weapon, or setup step, **update `scripts/setup_assets.py` (and `README.md` if commands change) in the same pass**. Our goal is that any collaborator or AI agent with legal access to Resident Evil 6 (PC) can run `python3 scripts/setup_assets.py` + `cargo run --release --example play -- s1200` and immediately reach our exact playable state without redoing reverse-engineering or setup work. Never commit copyrighted game binaries, `.arc`/`.fsm` assets, shader dumps, or mods to the public repo.

> **▶ 2026-12-31 17:35 CST (pass 55) — LIVE 3D SNIPER J'AVO LASER SIGHTS (`0x70151`), REAL FLYING 3D `uWp1204` RPG ROCKETS WITH EXPLOSIVE AOE & COLLATERAL KNOCKDOWN (`0x70154`), GLOWING ENEMY BULLET TRACERS, & CAMERA-RELATIVE 4-WAY DIRECTIONAL DAMAGE INDICATOR (`play.rs`, `play_fx/gunfire.rs`). All tests pass (132/132 `play`), zero `play` warnings, release binary built, headless `s1200` `em01` verified (`/tmp/t_s1200_pass55.png`). No new `.arc` archives required (`scripts/setup_assets.py` stays in sync).**
> - **Live 3D Sniper Laser Sights (`draw_enemy_combat_vfx` in `play.rs`):**
>   - Sniper J'avo (`0x70151`) holding `EnemyAction::RangedAim` project a `BULLET_FILTER`-raycasted crimson laser sight beam from their gun barrel toward the player, pulsing bright white-red during the final 10 frames before firing so players can time evasive dodges.
> - **Real Flying 3D RPG Rockets (`EnemyRocket`, `tick_enemy_rockets` in `play.rs`):**
>   - Replaced instant hitscan on `0x70154` (`uWp1204`) RPG J'avo with a real dodgeable 3D rocket projectile (`1650 cm/s`) carrying a glowing orange `PointLight` and blazing exhaust trail.
>   - Impacts on walls, floors, crates, or the player detonate with native explosion SE, a `45M lm` `UtilityFlash`, crate smashing (`320 cm`), `2400 cm` acoustic blast alerts, player explosive damage (`ActionId(581)` `buttobi` knockback), and friendly-fire J'avo knockdown (`220 cm`).
> - **Glowing Enemy Bullet Tracers (`EnemyTracer` in `play.rs`):**
>   - SMG/AR (`0x70150`/`0x70152`, golden-amber `0.09 s`) and Sniper (`0x70151`, crimson-white `0.14 s`) shots emit 3D fading tracer streaks from barrel to impact/target so incoming fire reads immediately in dark subway corridors.
> - **Camera-Relative 4-Way Directional Damage Indicator (`play_fx/gunfire.rs`, `play.rs`):**
>   - Upgraded `CombatFeedback` (`trigger_damage_from`, `damage_quadrant`) and `combat_feedback_ui` with 4 screen-center crimson directional bars (`HudDamageDir(0..3)` = Top/Right/Bottom/Left) computed against live `FollowCam` forward/right axes, plus unit test `gunfire::sway_tests::damage_quadrant_maps_all_four_camera_directions`.

> **▶ 2026-12-31 01:25 CST (pass 54) — NATIVE RE6 MERCENARIES RANK (`0x017987ac` / `0x0179880c`), END-OF-ROUND RESULTS OVERLAY WITH ONE-KEY REPLAY, LIVE COMBO COUNTDOWN & LOW-TIME HUD URGENCY, CROSSHAIR HITMARKERS, & SCREEN-EDGE DAMAGE FLASH (`src/game_mode.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/GAME_MODES.md`). All tests pass (9/9 `game_mode`, 131/131 `play`), zero `play` warnings, release binary built, headless `s1200` `em00` verified (`/tmp/t_s1200_pass54.png`). No new `.arc` archives required (`scripts/setup_assets.py` stays in sync).**
> - **Native RE6 Mercenaries Rank & Time-Up Finalization (`src/game_mode.rs`):**
>   - Added `MercenariesRank` (`SS`/`S`/`A`/`B`/`C`/`D`) implementing exact `BH6.exe 0x017987ac` solo (`140k/100k/80k/60k/40k/0`) & duo (`220k/180k/120k/90k/60k/0`) thresholds and `0x0179880c` skill-point awards (`5000/3000/1500/1000/600/200`).
>   - Tracked `MercenariesRound::max_combo`, added `rank_solo()` / `rank_duo()`, and committed pending combo bonus on time-up (`FUN_0055afd0` parity) so active chains aren't lost at `00:00`.
>   - Added unit test `game_mode::tests::rank_thresholds_skill_points_and_time_up_combo_commit`.
> - **Mercenaries Results Screen, Live Combo Countdown, & Low-Time Urgency (`play.rs`):**
>   - Added `HudResultsOverlay` + `mercenaries_results_ui`: displays `STAGE CLEAR!` / `TIME UP`, tier-colored `RANK SS..D`, `FINAL SCORE`, `KILLS N/150`, `MAX COMBO`, `TIME BONUS`, and `SKILL POINTS`, with clean round restart at spawn on `Enter` / `Space` / `(A)`.
>   - Upgraded `weapon_hud` with pulsing red/amber low-time urgency (`<= 30 s`) on `HudMerceTimer` and live combo window countdown + pending bonus (`COMBO xN (12.4s +1000) | 2X 24s`) on `HudMerceScore`.
> - **Visceral Combat Feedback (`play_fx/gunfire.rs`, `play.rs`):**
>   - Added `CombatFeedback` resource + `combat_feedback_ui` driving a 4-corner crosshair `HudHitmarker` (white body, crimson headshot/kill/counter, silver blade-guard deflect) and a screen-edge crimson `HudDamageFlash` on incoming melee/ranged hits.

> **▶ 2026-12-31 00:49 CST (pass 53) — RE6 MERCENARIES COMBAT READABILITY, NATIVE 150-KILL STAGE CLEAR QUOTA, & ICONIC 180° QUICK-TURN (`src/game_mode.rs`, `play.rs`, `docs/ROADMAP.md`). All tests pass (8/8 `game_mode`, 131/131 `play`), zero `play` warnings, release binary built, headless `s1200` `em00` verified (`/tmp/t_s1200_pass53.png`). No new `.arc` archives required (`scripts/setup_assets.py` stays in sync).**
> - **Contextual `[F / RB] COUNTER!` & `[F / RB] COUP DE GRACE` HUD Prompts & Bonus Feed (`play.rs`):**
>   - Added `HudCombatPrompt` (lower-center) driven by the exact `pick_melee_target` rules so players get a glowing gold `[F / RB] COUNTER!` prompt during enemy melee windups (`<= 235 cm`) and a cyan `[F / RB] COUP DE GRACE` prompt on stunned/flashed/burning J'avo.
>   - Added `CombatBanner` / `HudBonusBanner` displaying live Mercenaries callouts (`+10s COUNTER KILL!`, `+7s COUP DE GRACE!`, `+{n}s TIME BONUS!`, `COMBO BONUS (30s)!`, `STAGE CLEAR! (+{bonus} TIME BONUS)`).
> - **Native 150-Kill Mercenaries Stage Clear Quota (`src/game_mode.rs`, `play.rs`):**
>   - Added `MercenariesRound::KILL_QUOTA = 150`, `kill_quota`, `cleared`, and `MercenariesRound::for_quota(u32)`. Hitting the kill quota freezes the clock, commits pending combo points, awards `time_bonus()` (`remaining_seconds * 200` floored to 100), and displays `CLEAR!` + `KILLS N/150` in the Mercenaries HUD.
>   - Added unit test `game_mode::tests::kill_quota_clears_round_and_awards_time_and_combo_bonus`.
> - **Resident Evil 180° Quick-Turn (`Q` key, `play.rs`):**
>   - Added smooth `0.24 s` Hermite-eased 180° character + camera spin (`Player::quick_turn_t`) from free locomotion so players can instantly whip around to face Pass 52's behind-player J'avo flank ambushers.

> **▶ 2026-12-31 00:05 CST (pass 52) — EQUAL-POWER 3D STEREO AUDIO PANNING (`PannedPcm`), TRAVERSAL & EXHAUSTION AUDIO, & OUT-OF-FOV FLANK AMBUSH / GUNFIRE SUPPRESSION AI (`src/enemy_ai.rs`, `play.rs`, `play_fx/audio.rs`, `docs/AUDIO_SYSTEM.md`). All tests pass (17/17 `enemy_ai`, 131/131 `play`), zero `play` warnings, release binary built, headless `s1200` `em01` verified (`/tmp/t_s1200_pass52.png`). No new `.arc` archives required (`scripts/setup_assets.py` stays in sync).**
> - **Zero-copy equal-power 3D stereo panning (`play_fx/audio.rs`):**
>   - Added `PannedPcm` / `PannedPcmDecoder` (`AddAudioSource`) + `stereo_pan_gains` (`pan` in `±0.88` via `FollowCam` right axis) so all enemy gunshots, vocals, swings, reloads, rolls, footsteps, ladder rungs, ledge landings, grenade blasts, and crate smashes pan smoothly left/right in 3D space without copying PCM buffers.
>   - Added enemy `LadderStart`/`LadderClimb` metal rung clanks, `JumpLand` landing thuds, and subtle player exhausted/critical-HP panting breaths (`voice_effort`, every `3.4 s`), plus unit test `audio::tests::stereo_pan_gains_are_symmetric_and_equal_power`.
> - **Flank-Ambush & Gunfire-Suppression AI (`src/enemy_ai.rs`, `play.rs`):**
>   - Added `EnemyAi::behind_player` (updated in `enemy_chase` when outside the player's facing cone): flanking token holders sprint aggressively (`> 160 cm`) to punish tunnel vision while non-holders tighten their ring (`×0.85`) and suppress taunts.
>   - Added `EnemyAi::suppression_t` (`2.2 s` on `on_hit`): suppressed firearm J'avo refuse to stand static in `Idle` inside their firing band and reposition laterally instead.
>   - Added unit test `enemy_ai::tests::behind_player_ambush_and_gunfire_suppression_sharpen_ai`.

> **▶ 2026-12-30 23:48 CST (pass 51) — NATIVE RE6 SOUND EXPANSION & ENEMY AI REFINEMENT: PER-WEAPON J'AVO FIREARM/RELOAD BANKS (`uWp1200..1204`), GRENADE/BOMB DETONATIONS (`uWp1090..1093`), CRATE SMASH (`uSm1078`) & BONUS CRYSTAL (`uSm5923`) SE, BLADE `Guard` RICCOCHET CLANG, ENEMY `Run`/`RunFire` FOOTSTEPS & ALERT/ROLL/ELEMENTAL AUDIO, `guard_cd`, FIREARM CROSSFIRE SPREAD, & ACOUSTIC BLAST ALERTS (`src/enemy_ai.rs`, `play.rs`, `play_fx/{audio,gunfire}.rs`, `docs/AUDIO_SYSTEM.md`). All tests pass (16/16 `enemy_ai`, 130/130 `play`), zero `play` warnings, release binary built, headless `s1200` `em01` verified (`/tmp/t_s1200_pass51.png`). No new `.arc` archives required (`scripts/setup_assets.py` stays in sync).**
> - **Native RE6 Sound Expansion (`play_fx/audio.rs`, `play_fx/gunfire.rs`, `play.rs`, verified via `probe_se`):**
>   - Replaced placeholder `uWp1012` pistol sound for enemy firearms with real per-weapon native banks: SMG (`uWp1200 #100`), Sniper (`uWp1201 #100`), AR (`uWp1202 #100`), RPG (`uWp1204 #100`), plus `RangedReload` Foley (`uWp1200/1202 #300`).
>   - Added `audio::SoundEventQueue` draining native throwable & Grenade Launcher blasts (`uWp1090 #300`, `uWp1091 #200` Flash, `uWp1092 #300` Incendiary, `uWp1093 #200` Remote/Hand boom), breakable wood box smash (`uSm1078 #550`), and Mercenaries Time/Combo crystal shatter (`uSm5923 #510`).
>   - Wired blade `Guard` metallic ricochet clang + spark VFX in `gunfire.rs` (replacing flesh/pain on guarded shots), sprinting/`RunFire` surface-aware enemy footsteps (up to `1050 cm`, including metal train roofs), `Find` alert / `Roll*` body thud / `DmgFlash`+`DmgFire` distress SE, and player `ActionId(581)` `buttobi` ground-slam + `dying` crawl Foley.
> - **Enemy AI Refinements (`src/enemy_ai.rs`, `play.rs`):**
>   - Added `EnemyAi::guard_cd` (`6.5 s`) to prevent blade guard-spam, lowered firearm crossfire-lane repulsion threshold (`0.25`) so stacked shooters fan out, shortened post-`RangedReload` recovery (`attack_cd = 0.45 s`), and added `2400 cm` acoustic blast alerts on grenade detonations.
>   - Added unit test `enemy_ai::tests::blade_guard_respects_cooldown_and_firearms_spread_into_crossfire`.

> **▶ 2026-12-30 21:38 CST (pass 50) — `zword`-VERIFIED `uEm1000` RUN-AND-GUN SMG `RunFire` (`0x6a84e0`), 180° QUICK-TURNS `TurnR`/`TurnL` (`0x6977b0`/`0x697e80`), & DIRECTIONAL REAR KNOCKDOWN `KnockdownBack` (`g00 88/89`) (`src/enemy_ai.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (15/15 `enemy_ai`, 130/130 `play`), zero `play` warnings, release binary built, headless `s1200` `em01` verified (`/tmp/t_s1200_pass50.png`). No new `.arc` archives required (`scripts/setup_assets.py` remains in sync).**
> - **SMG Run-and-Gun (`cEm1000ActAtkMachineRunFire` `0x6a84e0`, `ghga 4 + 95`):** Added `AiIntent::RunFire` & `EnemyAction::RunFire` (`clips_firearms[12]`). Skirmisher SMG J'avo (`0x70150`) closing in at `340..760 cm` with clear LOS and a token can sprint forward while spraying a 3-round burst (`f16/f28/f40`), firing muzzle flashes & gunshot SE and decrementing `mag_bursts` toward `RangedReload`.
> - **Native 180° Quick-Turns (`cEm1000ActTurn` `0x6977b0` `ghga 8/9`, `TurnL` `0x697e80` `ghga 58/59` + per-weapon `gcca`/`gmma`/`gsra`/`grla` `9/59`):** Added `EnemyAction::TurnR` & `EnemyAction::TurnL`. When the player flanks behind a standing/walking J'avo (`|yaw_err| > 123°`), the enemy executes an authentic 41-frame pivot turn instead of rotating in place.
> - **Directional Heavy Knockdowns (`EnemyAction::KnockdownBack`, `g00 88/89` 156f):** Rear melee, shotgun `force_blow`, poise-break, and explosive knockdowns now play `g00 88/89` (face-down fall + rise) while frontal knockdowns play `g00 86/87` (face-up).
> - Added unit test `enemy_ai::tests::smg_skirmisher_can_trigger_run_and_gun_fire` and expanded `u_em1000_firearm_and_directional_hit_clips_exist` to assert `g00 88`, `ghga 8/58/95` + `4+95` merged, `gcca 9`, and `gmma`/`gsra`/`grla` `9/59` merged clips.

> **▶ 2026-12-30 19:18 CST (pass 49) — COLLECTIVE `zword`-POWERED RE6 `uEm1000` COMBAT ECOSYSTEM: 4-WEAPON FIREARM TACTICAL RELOADS (`0x6a8680`/`0x6aa1a0`/`0x6a9580`), ELEMENTAL `DmgFlash` (`0x6baa20`) & `DmgFire` (`0x6b9d60`) STAGGERS, BLADE `Guard` DEFLECT (`0x6a6680`), & 3-AXIS `RollL`/`RollR` COMBAT ROLLS (`0x69a080`/`0x69a410`) (`src/enemy_ai.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (14/14 `enemy_ai`, 130/130 `play`), zero `play` warnings, release binary built, headless `s1200` `em12` verified (`/tmp/t_s1200_pass49.png`).**
> - **Firearm Tactical Magazine & Reload Cycle (`EnemyAction::RangedReload`, `Enemy::mag_bursts`):**
>   - Batch-decompiled `cEm1000ActAtkMachineReload` (`0x6a8680`), `SniperReload` (`0x6aa1a0`), and `RocketReload` (`0x6a9580`) via `zword` and wired all 4 firearm classes (`clips_firearms[9]`): SMG (`0x70150`, 3 bursts → `ghga 66+101` 211f), AR/LMG (`0x70152`, 4 bursts → `gmma 106/107` 266f), Sniper (`0x70151`, 2 shots → `gsra 100/101` 236f), RPG (`0x70154`, 1 rocket → `grla 100/101` 261f). Emptying a magazine releases `AttackRights` and creates an authentic tactical opening.
> - **Native Elemental Staggers (`EnemyAction::DmgFlash` & `EnemyAction::DmgFire`):**
>   - Flash Grenades now trigger `cEm1000ActDmgFlash` (`0x6baa20`, `g00 132/133`, 181f blinded stagger, eligible for RE6 Coup-de-Grâce melee finishers); Incendiary Grenades trigger `cEm1000ActDmgFire` (`0x6b9d60`, `g00 126/127`, 259f burning flail with `18 dmg/s` burning DoT).
> - **Native Blade Guard / Deflect Stance (`EnemyAction::Guard`, `cEm1000ActAtkOneHandGuard` `0x6a6680`):**
>   - Aimed-at `MeleeBlade` J'avo (`220..520 cm`) can raise their weapon into `gcca 112/113` (81f guard hold), deflecting frontal body shots (`×0.35` dmg, directional `hit_flinch` recoil, no stagger in `gunfire.rs`) until headshot, legshot, flanked, or melee/explosive guard-broken; cancels cleanly if rushed `< 175 cm`.
> - **Full 3-Axis Combat Rolls (`EnemyAction::RollL` / `RollR`, `0x69a080` / `0x69a410`):**
>   - Wired `ghga 18/19` (`RollL`, 86f) and `ghga 20/21` (`RollR`, 86f) into `EnemyAi::think_combat` so agile aimed-at J'avo mix lateral combat rolls with `StepL`/`StepR` and `RollF`.
>   - Added unit test `enemy_ai::tests::aimed_at_blade_javo_raises_guard_and_agile_javo_rolls_laterally` and expanded `u_em1000_firearm_and_directional_hit_clips_exist` for `g00 126/132`, `ghga 18/20/101`, `gcca 112`, `gmma 106`, `gsra 100`, `grla 100`.

> **▶ 2026-12-30 17:01 CST (pass 48) — SET UP `sai2fast/zword` (v0.2.7) RUST DECOMPILER ON `BH6.exe` & WIRED `zword`-VERIFIED NATIVE `uEm1000` `RollF` COMBAT ROLL (`0x699f80`), `Find` SPOT-PLAYER ALERT (`0x699340`), & `IkakuMachine` FIREARM TAUNTS (`0x6997e0`) (`tools/zword/`, `src/enemy_ai.rs`, `play.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (13/13 `enemy_ai`, 130/130 `play`), zero `play` warnings, release binary built, headless `s1200` `em00` verified (`/tmp/t_s1200_pass48.png`).**
> - **RE toolchain upgrade (`tools/zword/`):**
>   - Built `zword` and `zword-mcp` v0.2.7 (pure Rust, zero JVM/Ghidra lock overhead) in `tools/zword/target/release/` (gitignored along with `.zword/`). Decompiles `BH6.exe` virtual methods (`--assume-entry --text`) in `< 1s`.
> - **`zword`-verified `BH6.exe` `uEm1000` actions wired (`src/enemy_ai.rs`, `play.rs`):**
>   - **`cEm1000ActRollF` (`0x699f80`, `ghga 16/17` 106f + `gcca 17` 106f blade upper):** Added `EnemyAction::RollF` & `AiIntent::RollF`. J'avo now dive/roll away from nearby live `ThrownUtility` grenades (`< 380 cm`, before detonation), and agile non-token `MeleeBlade`/`Unarmed` J'avo aimed at in mid-close range (`300..520 cm`) can roll diagonally forward to close distance evasively.
>   - **`cEm1000ActFind` (`0x699340`, `ghga 52` 31f + per-weapon `53` 31f upper across `ghga`/`gcca`/`gmma`/`gsra`/`grla`):** Added `EnemyAction::Find`. Unaware J'avo transitioning to alerted while `Idle` play their weapon-matched 31-frame spot-player reaction before advancing.
>   - **Fixed `cEm1000ActIkakuMachine` (`0x6997e0`) firearm taunts:** `zword` revealed `ghga 24/25` was actually `cEm1000ActFind` (`0x218/0x219`), not `Taunt`. Switched default/firearm `Taunt` to native `ghga 116/117` (`0x274/0x275`, 341f) and `gmma 114/115` (51f) for AR/LMG (`0x70152`).
>   - Added unit test `enemy_ai::tests::aimed_at_javo_can_trigger_forward_combat_roll` and expanded `u_em1000_firearm_and_directional_hit_clips_exist` to assert `ghga` `16/52/116`, `gcca` `17/53`, and `gmma`/`gsra`/`grla` `53` merged clips.

> **▶ 2026-12-30 13:05 CST (pass 47) — PLAYER ANIMATION & ENEMY AI REFINEMENT: FIREARM J'AVO MIDRANGE HOLD/RETREAT BAND & PLAYER-VULNERABLE PACK AGGRESSION (`think_combat`), `BULLET_FILTER` MELEE LOS, ENEMY `Run` CORNERING BANK & SUPER-ARMOR BULLET FLINCH, DIRECTIONAL PLAYER BULLET-GRAZE FLINCH & `dying` COLLAPSE VARIANTS, SMOOTH EXHAUSTION POSTURE, `ActionId(581)` WAKE-UP I-FRAMES & `FaA` PAIN FACE (`src/enemy_ai.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (12/12 `enemy_ai`, 130/130 `play`), zero `play` warnings, release binary built, headless `s1200` `em01` verified (`/tmp/t_s1200_pass47.png`).**
> - **Enemy AI refinements (`src/enemy_ai.rs`, `play.rs`):**
>   - **Firearm midrange hold & retreat band (`EnemyAi::think_combat`):** Gun-equipped J'avo with clear LOS no longer march into shotgun/melee range while on burst cooldown or waiting for an `AttackRights` token—they hold a `360..1150 * ring_scale` cm firing band (flanking laterally, aim-evading with `StepL`/`StepR`, or holding idle facing the player) and `BackStep` if crowded at `220..360 cm`, while still falling back to `cEm1000ActAtkGunBlow` inside `< 220 cm` and advancing via `NavMesh` when `!has_los`.
>   - **Player-vulnerability pack aggression (`player_vulnerable`):** While the player is reloading, using a consumable/utility, or downed (`hp <= 1`), non-token J'avo suppress idle `Taunt` pauses, token holders tighten stale-token handoff (`×0.75`), and close-in sprint threshold lowers (`185 cm` vs `210 cm`) so packs capitalize on openings.
>   - **Melee ledge-lip LOS fix (`animate_enemies`):** Switched enemy melee LOS checks from unmasked `wall()` to `wall_masked(..., BULLET_FILTER)` so `0x400` platform edge barriers don't falsely block close-range melee hits across ledge lips.
> - **Enemy & Player animation polish (`play.rs`, `play_fx/gunfire.rs`):**
>   - **Enemy `Run` cornering bank & super-armor bullet flinch (`play.rs`, `play_fx/gunfire.rs`):** Chasing J'avo bank spine (`idx 1`) + chest (`idx 2`) up to `±0.10 rad` into `Run` turns, and super-armored bullet impacts (`on_hit == None`) apply a non-interrupting directional chest recoil (`Enemy::hit_flinch` / `hit_flinch_dir`) instead of freezing static until poise breaks.
>   - **Player directional hit flinch, smooth exhaustion, & Pass 46 `581`/`dying` polish (`play.rs`):** Upgraded `Player::hit_flinch` to directional `hit_flinch_dir` recoil away from incoming SMG/AR grazes; smoothly blended `Player::exhaust_w` (`4.5/s`) so exhausted/critical breathing hunches never pop; extended `ActionId(581)` `buttobi` wake-up i-frames (`0.95 s` on `0x610`/`0x612` entry); wired directional front/back `dying` collapse variants (`0x650` vs `0x652`) on ranged lethal and critical-HP melee hits; and added `ActionId(581)` + `hit_flinch > 0.25` to `animate_face` pain block `4`.
>   - Added unit tests `enemy_ai::tests::firearm_enemy_holds_midrange_band_on_cooldown_and_steps_back_when_crowded` and `enemy_ai::tests::player_vulnerable_suppresses_taunts_and_sharpens_token_pressure`.

> **▶ 2026-12-27 16:31 CST (pass 45) — FIXED TRACK-TO-PLATFORM SHOOTING (`BULLET_FILTER = 0x3dbff3ff`), FIXED ENEMY HIDEY-HOLE OVERHANG CLIPPING & `Up1m`/`Down1m` `0x400` BARRIER BUGS (PYGHIDRA-VERIFIED `EM1000_TRAV_FILTER = 0x3da7f3ff` FROM `FUN_0065c3f0`/`0065c8b0` + `em1000.poa` `mHeight = 180 cm` HEADROOM GATE), & PACK ALLY-DEATH SURGE (`src/collision.rs`, `play.rs`, `play_fx/gunfire.rs`). All tests pass (3/3 `collision`, 129/129 `play`), release binary built, headless `s1200` verified (`/tmp/t_s1200_pass45.png`).**
> - **Fixed shooting from subway tracks onto platform (`src/collision.rs`, `play_fx/gunfire.rs`, `play.rs`):**
>   - Root cause: `CollisionWorld::ray_flags` and `CollisionWorld::wall` ran with `mask = None`, colliding with the invisible `0x400` platform edge-barrier wall (`y = 100..300` at `z = 405`), eating every bullet fired from the tracks toward platform enemies and blocking enemy firearm LOS across ledges.
>   - Added `BULLET_FILTER` (`0x3dbf_f3ff`, native `FUN_00a453d0`), `EM1000_TRAV_FILTER` (`0x3da7_f3ff`, native `FUN_0065c3f0`/`0065c8b0`), `CollisionWorld::ray_flags_masked`, and `CollisionWorld::wall_masked`; wired into `gunfire.rs` bullet/decal raycasts and `play.rs` enemy LOS checks.
> - **Fixed enemy hidey-hole under-platform alcove bug (`play.rs`, verified in `s1200h_scr.sbc` + `BH6.exe 0x65c3f0`/`0x65c8b0`):**
>   - Root cause: (1) `Up1m`/`Down1m` clearance checks used unmasked `wall()`, so the `0x400` barrier blocked climbing/dropping on real platform ledges while allowing unguarded climbs inside the hidey hole; (2) `animate_enemies` only swept a 40 cm waist sphere (`y + 40`), letting 180 cm-tall J'avo walk under the 100 cm-tall overhang.
>   - Fix: switched enemy traversal probes to `EM1000_TRAV_FILTER` (`0x3da7f3ff`), added vertical overhead-ceiling & destination-headroom checks to `Up1m..3m`, enforced a `165 cm` standing-headroom + upper-torso wall gate in `animate_enemies` (matching `em1000.poa` `mHeight = 180 cm`), and added immediate `NavMesh` ejection if an enemy is knocked back under a low overhang.
> - **Pack refinement & regressions (`play.rs`):**
>   - Added pack ally-death surge (`recent_deaths` within `600 cm`, same floor → immediate alert + repath).
>   - Added regression tests `s1200_bullet_filter_shoots_from_tracks_onto_platform` and `low_overhang_hidey_hole_blocks_headroom_and_up1m_climb`.

> **▶ 2026-12-27 15:31 CST (pass 44) — BLADE J'AVO `DashAttack` LUNGE (`cEm1000ActAtkOneHandDash` `0x6a6480`, `gcca 98`), BREAKABLE WOOD BOXES (`cSetInfoSmWoodBox`) & WORKING `uItem` PICKUPS, PLAYER LIGHT-HIT FLINCH & PLATFORM LANDING ABSORB (`src/enemy_ai.rs`, `play.rs`, `play_fx/{gunfire,hud}.rs`, `docs/ROADMAP.md`). All tests pass (10/10 `enemy_ai`, 127/127 `play`), zero `play` warnings, release binary built, headless `s1200` verified (`/tmp/t_s1200_pass44.png`).**
> - **Enemy AI & animation (`src/enemy_ai.rs`, `play.rs`, `play_fx/audio.rs`):**
>   - Added `AiIntent::DashAttack` & `EnemyAction::DashAttack` (`BH6.exe 0x6a6480` `cEm1000ActAtkOneHandDash`, `em1000_gcca.lmt` slot `98`, 226f): token-holding `MeleeBlade` J'avo closing in at `195..285 cm` with clear LOS launch a lunging blade charge (`195 cm` hit reach, Counterable by the player's Pass 43 RE6 Counter-Attack).
> - **Combat completion — breakable crates & item pickups (`play.rs`, `play_fx/gunfire.rs`, `play_fx/hud.rs`):**
>   - Tagged `cSetInfoSmWoodBox` props with `BreakableBox { hp: 40.0, drop_seed }`; both player melee swings (`animate_enemies`) and gunfire raycasts (`gunfire.rs`) smash crates with impact VFX and drop collectible supply `Pickup`s (ammo, herb tablets, hand/flash grenades).
>   - Wired `collect_pickups` + `NativeHudState::add_utility` so `MercenariesPickupKind::Item` pickups actually refill active-weapon reserve ammo, Herb Tablets (`+2`), First Aid Sprays (`+1`), and Grenades/Bombs (`+1`) with UI pickup SE.
> - **Player animation polish (`play.rs`):**
>   - Added `Player::hit_flinch` (damped chest/spine recoil jolt when grazed by `< 15 dmg` SMG/AR shots without locking movement) and `Player::land_dip` (damped pelvis settle + brief forward spine flex when landing from a fall `vy < -260 cm/s`).
>   - Added unit test `enemy_ai::tests::melee_blade_token_holder_triggers_dash_attack_at_lunge_range` and `gcca 98` asset check in `u_em1000_firearm_and_directional_hit_clips_exist`; resolved `MeleeTargetCandidate.pos` dead-code warning.

> **▶ 2026-12-27 14:18 CST (pass 43) — RE6 MELEE COMBAT PASS: TARGET LOCK-ON & LUNGE (`FUN_00a6e3e0`), COUNTER-ATTACK PARRY (`+10s` BONUS, ZERO STAMINA, `0.75s` I-FRAMES), COUP-DE-GRÂCE FINISHER (`+7s` BONUS, GUARANTEED KNOCKDOWN, `0.45s` I-FRAMES), CAPCOM HITSTOP, DIRECTIONAL MELEE STAGGERS (`DmgBodyBack`), & 3D IMPACT VFX (`play.rs`, `play_fx/gunfire.rs`). All tests pass (127/127 `play`), release binary built, headless `s1200` `em00` verified (`/tmp/t_s1200_pass43.png`).**
> - **All-character melee target lock-on & lunge (`action_manager`, `pick_melee_target`):**
>   - Fixed the Leon-only `ActionId(381)` yaw-snap gap so all characters (Helena `373/376`, Leon `381/382`, etc.) lock onto valid nearby enemies within `265 cm`, prioritizing **Counterable attackers** (`Attack`/`Attack2` windup) > **Stunned Coup-de-Grâce targets** (`DmgKneeDown`/`DmgHead*`/`DmgLeg*`) > closest forward-hemisphere enemy, with a smooth wall-slid lunge step (`up to 48 cm`) to close gaps cleanly.
> - **RE6 Counter-Attack & Coup-de-Grâce Finisher systems (`action_manager`, `animate_enemies`, `melee_hit_outcome`):**
>   - Pressing Melee during an incoming enemy `Attack`/`Attack2` windup (`<= 235 cm`, facing player) triggers an RE6 **Counter-Attack**: upgrades immediately to heavy melee (`melee_actions[1]`) even when exhausted, waives stamina cost, grants `0.75 s` counter i-frames, cancels the enemy's swing (`hit_done = true`), deals `620` dmg (`900` poise, guaranteed Knockdown), and awards **`+10s` Mercenaries Counter-Kill time bonus** (`500` base score).
>   - Stunned Coup-de-Grâce melee strikes grant `0.45 s` finisher i-frames, guaranteed Knockdown even on `Heavy` J'avo, and **`+7s` Mercenaries Finisher time bonus** (`400` base score).
> - **Visceral melee feedback (`player_move`, `animate_enemies`, `play_fx/gunfire.rs`):**
>   - Added Capcom melee hitstop (`0.045s` light, `0.060s` heavy, `0.070s` finisher, `0.090s` counter) freezing player & struck enemy animation frames on impact, directional `DmgBodyBack` vs `DmgBody` melee staggers, brief impact flash `UtilityFlash` on heavy/finisher/counter strikes, and 3D blood/impact sprite bursts at `Player::melee_hit_pos`.
>   - Added unit tests `enemy_weapon_tests::melee_target_prioritizes_counter_then_stunned_then_closest` and `enemy_weapon_tests::melee_hit_outcomes_scale_for_light_heavy_finisher_and_counter`.

> **▶ 2026-12-27 11:08 CST (pass 42) — PYGHIDRA-VERIFIED J'AVO FIREARM `RangedAim` TELEGRAPH & `GunBlow` CQC (`0x6812a0`/`0x683c00`/`0x6a8140`), `gmma` WALK FIX, DIRECTIONAL BACK-HIT & LEG-HIT REACTIONS (`0x6b1010`/`0x6b1680`/`0x6b29f0`/`0x6b2cd0`), & PLAYER EXHAUSTED/CRITICAL BREATHING POSTURE (`src/enemy_ai.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (9/9 `enemy_ai`, 125/125 `play`), release binary built, headless `s1200` `em12` verified (`/tmp/t_s1200_pass42.png`).**
> - **Enemy firearm animation & AI fixes (`BH6.exe` via `pyghidra-mcp`):**
>   - **Fixed `em1000_gmma.lmt` (`0x70152` AR/LMG) Walk loading bug (`play.rs`):** `gmma` has no slot `2` (upper walk lives in slot `3`, 67f), so `own_walk = true` previously fell back to slot `1` (Idle). Now merges `ghga 2` lower + `gmma 3` upper identically to Sniper (`gsra`) and RPG (`grla`).
>   - **Native `EnemyAction::RangedAim` telegraph (`0x6812a0`, `0x683c00`, `0x6822a0` `case 0..1`):** Expanded `EnemyModel::clips_firearms` to 7 slots (`[idle, walk, run, back, fire 84, aim_ready 66/67, gun_blow 88]`). Firearm J'avo now enter `RangedAim` first, tracking yaw & vertical `aim_pitch` for a weapon-specific telegraph (`0.35s` SMG/AR, `0.65s` Sniper, `0.75s` RPG) before firing `RangedFire` (`84/85`), aborting cleanly to `Idle` if LOS breaks or the player rushes `< 220 cm`.
>   - **Native close-quarters `cEm1000ActAtkGunBlow` (`0x6a8140`):** Firearm J'avo inside melee reach now swing their native slot `88` gun-butt bash (`ghga 88` 101f SMG, `gmma 88` 201f AR, `gsra 88` 146f Sniper, `grla 88` 251f RPG) instead of unarmed kicks.
> - **Native directional back-hit & leg-hit J'avo staggers (`0x6b1010`, `0x6b1680`, `0x6b29f0`, `0x6b2cd0`, `play.rs`, `play_fx/gunfire.rs`):**
>   - Added `DmgHeadBack` (`g00 16`, 138f), `DmgBodyBack` (`g00 32`, 201f), `DmgLegL` (`g00 22`, 208f), and `DmgLegR` (`g00 24`, 183f) to `EnemyModel::clips` (`[Option<AnimBlock>; 30]`). `gunfire.rs` selects front vs back by `enemy_fwd.dot(shot_xz)` and left vs right knee-buckle on `legshot`, with Coup-de-Grâce melee finisher eligibility on `DmgHeadBack`/`DmgLegL`/`DmgLegR`.
> - **Player animation polish (`play.rs`):**
>   - Added subtle exhausted / critical-HP breathing posture (forward spine hunch + rhythmic `1.35 Hz` chest heave in `Idle`/`Walk` when `STATUS_EXHAUSTED` or `hp <= 30`), pairing with Pass 41's `FaA` block `3` exhausted face.
>   - Added regression tests `enemy_ai::tests::firearm_enemy_closes_dead_zone_and_falls_back_to_gun_blow` and `enemy_weapon_tests::u_em1000_firearm_and_directional_hit_clips_exist`.

> **▶ 2026-12-26 14:27 CST (pass 41) — AUTHORED CONSUMABLE/THROW UPPER-BODY ANIMATIONS (`CoA 83`/`81`, `BoA 85`), DYNAMIC CROSSFADED `FaA` FACIAL EXPRESSIONS (`src/face.rs`, `play.rs`), `UtilityFlash` PEAK-INTENSITY FIX, & FLASH-GRENADE `DmgKneeDown` STUN. All tests pass (4/4 `face`, 8/8 `enemy_ai`, 124/124 `play`), release binary built, headless `s1200` verified.**
> - **Authored utility & consumable upper-body animations (`re6_archive/examples/play.rs`):**
>   - Loaded `uWp1090/soft/chara/pl/pl0000/motsoft/pl0000BoA.lmt` (`Player.grenade_bank`) alongside `pl0000CoA.lmt` (`common_motion_bank`) and added `UTILITY_UPPER_CLIP` + `play_utility_upper` (10-frame layer-2 crossfade with automatic weapon-stance return blend in `player_move` and weapon-grip release in `animate_player`).
>   - Wired into `weapon_input`: Herb Tablet (`RB`/`H`) → `pl0000CoA` slot **`83`** (31f, `pl_act_tablet_eat` from Trace 77), First Aid Spray (`RB`/`H`/`G`) → `pl0000CoA` slot **`81`** (27f), and Grenade/Bomb throw (`RB`/`G`) → `pl0000BoA` slot **`85`** (24f standing throw).
> - **Dynamic crossfaded `FaA` facial expression state machine (`re6_archive/src/face.rs`, `play.rs`):**
>   - Added `FaceLayer::transition_to_id(block_id, blend_secs)` with smooth pose crossfading (respecting `FACE_BLOCK` override) and unit test coverage on Leon (`pl0003.mod`) & Helena (`pl0103.mod`).
>   - Upgraded `animate_face` to switch `FaA` blocks dynamically by live `Player` state (`0` idle, `1` aiming/firing, `3` stamina exhausted, `4` hit flinch/knockdown, `5` dying/dead, `6` melee effort).
> - **Combat VFX & Flash Grenade polish (`play.rs`):**
>   - Fixed `UtilityFlash` (`{ remaining, duration, peak }`) so enemy firearm muzzle-flash lights fade smoothly from `900k`/`2.2M` lm instead of spiking to `45M` lm grenade detonation intensity.
>   - Upgraded close-range Flash Grenade stuns (`dist < radius * 0.6`) to `EnemyAction::DmgKneeDown`, opening blinded J'avo up to RE6 Coup-de-Grâce melee finishers (`×1.65` damage).

> **▶ 2026-12-26 14:12 CST (pass 40) — PLAYER & ENEMY AI ANIMATION REFINEMENTS (PYGHIDRA-VERIFIED `BH6.exe`): NATIVE J'AVO FIREARM SHOOTING & PER-WEAPON BANK 1 OVERLAYS (`ghga`/`gmma`/`gsra`/`grla` SLOT `84/85`), VERTICAL AIM-PITCH SPINE TRACKING (`FUN_0094e120`), POST-BURST SIDESTEP REPOSITION, PLAYER RUN/SPRINT CORNERING TORSO BANK, STAIR TORSO LEAN, & RUN HEAD GLANCE (`src/enemy_ai.rs`, `play.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (8/8 `enemy_ai`, 124/124 `play`), release binary built, headless `s1200` `em01` verified.**
> - **Enemy AI & animation refinements (`BH6.exe` via `pyghidra-mcp` — `cEm1000ActAtkMachine` `0x6812a0`, `cEm1000ActAtkSniper` `0x683c00`, `cEm1000ActAtkRocket` `0x6822a0`, `cEm1000ActAtkGunBlow` `0x6a8140`):**
>   - **Native firearm shooting & per-weapon Bank 1 overlays (`play.rs`):** Replaced the `EnemyAction::RangedFire => 0` (standing Idle) placeholder with each firearm's real native 40-frame shooting clip (`slot 84/85`) and upper-body locomotion overlays (`clips_firearms` keyed by `mWeaponId`): SMG `0x70150` (`em1000_ghga.lmt` `0x254/0x255`), AR/LMG `0x70152` (`em1000_gmma.lmt` `1/2-3/5/7/84`), Sniper `0x70151` (`em1000_gsra.lmt` `1/3/5/7/84`), and RPG `0x70154` (`em1000_grla.lmt` `1/3/5/7/84`). Synced burst/single-shot firing frames (`f10/18/26` SMG, `f10/17/24` AR, `f18` Sniper, `f20` RPG, `end=38`) to the 40-frame firing recoil animation.
>   - **Vertical aim-pitch spine tracking (`FUN_0094e120`):** Added smoothed `Enemy.aim_pitch` (`±0.45 rad`) during `EnemyAction::RangedFire`, applied across `em1000.mod` spine (`idx 1`, 40%) and chest (`idx 2`, 60%) via frame-independent `apply_actor_bone_rot` so elevated/lowered firearm J'avo pitch their torso toward the player.
>   - **Tactical firearm range & post-burst reposition (`enemy_ai.rs`, `play.rs`):** Closed the `260..380 cm` firearm dead zone (`think_tactical` now engages `RangedFire` across `260..1500 cm`, falling back to close-quarters gun-butt melee `< 260 cm`), and added 33% post-burst `StepL`/`StepR` tactical reposition when `< 650 cm`.
> - **Player animation refinements (`re6_archive/examples/play.rs`):**
>   - **Run/Sprint cornering torso bank:** Tracks smoothed angular yaw rate (`Player.turn_bank`, clamped `±0.14 rad` / `±8°`) during free `Gait::Run` and `Gait::Sprint` curves (gated off during aim, body actions, low posture, and 180° `turn_root_motion`) and banks spine (`LMT 1`, 45%) + chest (`LMT 2`, 55%) cleanly into the turn.
>   - **Seamless Run camera head glance (`cPlAIEyeController`) & stair torso lean (`pl00.poa`):** Extended camera-aware head glance from `Idle | Walk` into `Run` (`±30°`, weight `0.35`) so gait transitions never snap the head, and added a proportional `±0.10 rad` (`±5.7°`) spine pitch lean on steep stairs (`|stair_grade| > 0.25`) alongside the pelvis settle.

> **▶ 2026-12-26 03:38 CST (pass 39) — PLAYER ANIMATION & ENEMY AI POLISH: CAMERA-AWARE IDLE/WALK HEAD GLANCE, STAIR PELVIS SETTLE (`pl00.poa`), J'AVO HEAD TRACKING (`em1000` NECK=3/HEAD=4), RANGED MUZZLE-FLASH LIGHTS, & FAST DISTANT TOKEN HANDOFF (`src/enemy_ai.rs`, `play.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass (8/8 `enemy_ai`, 124/124 `play`), release binary built.**
> - **Player animation polish (`re6_archive/examples/play.rs`):**
>   - **Camera-aware subtle head glance (`cPlAIEyeController`):** When standing or walking freely (`Gait::Idle | Gait::Walk`) with no nearby enemy within `1500 cm`, the player subtly glances toward the camera's look direction (`±38°`, weight `0.52`) instead of staring rigidly straight ahead.
>   - **Stair pelvis settle (`cPosAdjust` / `pl00.poa`):** Probes local ground grade `±35 cm` along player facing in `animate_player`, smooths `Player.stair_grade`, and applies a subtle `0..7.5 cm` pelvis settle on steep stairways (`|grade| > 0.25`) so the trailing foot stays planted on the lower tread.
> - **Enemy AI & animation polish (`re6_archive/src/enemy_ai.rs`, `re6_archive/examples/play.rs`):**
>   - **J'avo head tracking (`em1000.mod` `idx 3` neck, `idx 4` head):** Added `Enemy.head_look_dir` / `head_look_w` and `apply_head_look` in `animate_enemies` so circling, strafing, sidestepping, and aiming J'avo keep their gaze locked onto the player.
>   - **Ranged muzzle-flash lights:** Every fired round during `EnemyAction::RangedFire` spawns a brief `0.07 s` orange `UtilityFlash` point light at the J'avo's gun barrel (`900k` lm SMG/AR/Sniper, `2.2M` lm RPG) so enemy fire reads clearly in dark subway corridors.
>   - **Distance-prioritized token handoff (`enemy_ai.rs`):** Distant `AttackRights` token holders (`> 360 cm`) yield their attack token after `1.4 s` (vs `3.2 s` up close) so nearby pack members rotate in immediately without waiting for far-away J'avo.

> **▶ 2026-12-25 21:22 CST (pass 38) — J'AVO COMBAT AI REFINEMENT: NATIVE `StepL`/`StepR` COMBAT DODGES, `DmgKneeDown` MELEE FINISHER STUN, IMMEDIATE MERCENARIES HUNTING, & POST-ATTACK PACK ROTATION (`src/enemy_ai.rs`, `play.rs`, `play_fx/gunfire.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`). All tests pass, release binary built.**
> - **Reverse engineered & wired (`BH6.exe` + `em1000_ghga.lmt` / `em1000_g00.lmt`):**
>   - Added `EnemyAction::StepL` (`ghga` `10`, `+59.7 cm X`), `EnemyAction::StepR` (`ghga` `12`, `-84.4 cm X`), and `EnemyAction::DmgKneeDown` (`cEm1000ActDmgKneeDownFaceUp`, `0x73a240`, `g00` `76`) into `EnemyModel::clips` (`[Option<AnimBlock>; 26]`).
>   - **Aim-evade combat dodges:** Aiming at a non-token J'avo (`210..720 cm`) triggers `StepL`/`StepR` on `evade_cd` (`3.2..5.0 s`), falling back to lateral flanking while on cooldown.
>   - **Kneel-stun Coup-de-Grâce:** High-poise headshots (`>= 45%` knockdown poise) drop J'avo into `DmgKneeDown` (`clip 76`); melee attacks against `DmgKneeDown`/`DmgHead` enemies deal `×1.65` finisher damage + instant knockdown/kill.
>   - **Active Mercenaries hunting & pack rotation:** Wave-spawned enemies now start `ai.alert()` so distant waves hunt immediately; token holders sprint aggressively whenever `> 210 cm`; 40% of melee swings disengage via `StepL`/`StepR` so the next pack member rotates in seamlessly.

> **▶ 2026-12-25 20:20 CST (pass 37) — FIXED SUBWAY TRACK STUCK BUG (`enemy_ai.rs` + `play.rs`), DECODED FULL `0x1797450` MERCENARIES LOADOUT TABLE (HELENA REAL KIT + CUSTOM LOADOUT HOOKS), & WIRED WORKING CONSUMABLES/UTILITIES (`equipment.rs`, `play_fx/hud.rs`, `play.rs`, `docs/WEAPONS.md`). All tests pass, release binary built.**
> - **Subway track stuck fix (`src/enemy_ai.rs`, `examples/play.rs`):**
>   - Root cause: `enemy_ai.rs` popped reached waypoints with `(wp[1] - pos[1]).abs() < 160.0`, which deleted `y = 100` platform climb-up waypoints while enemies were still down on the `y = 0` tracks (`|100 - 0| < 160`), steering them parallel along the track wall forever. Tightened vertical reach tolerance to **`55.0 cm`** and expanded `enemy_chase`'s `Up1m..3m` probe to a **3-ray fan (`want_dir`, `±35°`) + `to_player_dir`** at both `85 cm` and `125 cm` so enemies on the tracks immediately latch onto the `y = 100` platform and climb up.
> - **Real Helena & Mercenaries Loadout Table (`BH6.exe 0x1797450`, `src/equipment.rs`, `docs/WEAPONS.md`):**
>   - Decoded all 36 `0x70`-byte Mercenaries kit records at `0x1797450`. Confirmed Helena Default (`cos=0`, row 2 `0x1797530`): **Picador `1011` (16+50)**, **Hydra `1022` (3+30)**, **Grenade Launcher `1080` (1+12)**, **6 Herb Tablets** (no starting grenades/spray; EX1 row `0x17975a0` has Spray ×1 + Incendiary ×3).
>   - Added `UtilityKind`, `MercenariesKit`, `MERCENARIES_KITS`, `mercenaries_kit(char_id, costume)`, and `ammo_item(1080) = Some((0x209, 12))` to `src/equipment.rs`, plus `TABLETS=` and `UTILITIES=hand:3,flash:2,incendiary:2,remote:2,spray:1` custom loadout overrides in `play_fx/hud.rs`.
> - **Working Consumables & Utilities (`play.rs`, `play_fx/hud.rs`):**
>   - Herb Tablets (`RB`/`H`: `+25 HP` + heal SE), First Aid Spray (`RB`/`H`/`G`: full `150 HP` + heal SE), and thrown ballistic `HandGrenade`, `FlashGrenade`, `IncendiaryGrenade`, & `RemoteBomb` (`G` or `RB` on vertical arm → `tick_thrown_utilities` 3D arc, wall/floor bounce, detonation flash light, and real AoE damage/knockdown/flash-stun on enemies).

> **▶ 2026-12-25 19:50 CST (pass 36) — NATIVE `uEm1000` TRAVERSALS (JUMP-OFF, CLIMB-UP, VAULT, LADDERS), 3-TIER SUBWAY ANTI-STUCK RECOVERY, & FULL HUD/AI DOC SYNC (`play.rs`, `docs/{ENEMY_WEAPONS_AND_AI,PROJECT_MAP,ROADMAP,UI_SYSTEM}.md`). All tests pass, release binary built.**
> - **Reverse engineered `uEm1000` traversals & ladders (`BH6.exe 0x65c3f0..0x65dd20` + `em1000_g00.lmt` 210..248 / `em1000sm9000.lmt`):**
>   - Added 10 native traversal actions to `EnemyAction` & `EnemyModel::clips` (`[Option<AnimBlock>; 23]`): `Up1m` (`210`, `+100 cm`), `Up2m` (`214`, `+200 cm`), `Up3m` (`216`, `+300 cm`), `Down1m` (`212`, `-100 cm`), `JumpDown` (`218`) → `JumpLand` (`220`), `Over1m` (`222`, `+236 cm` vault), and `LadderStart` (`230`) → `LadderClimb` (`244` loop) → `LadderTopOut` (`248`).
>   - Wired automatic detection in `enemy_chase` for `StageLadders` (`cSetInfoSmVLadder`), 1m/high ledge drops, 1m/2m/3m platform/train-roof climbs, and 1m crate vaults, driven by exact 3D bone-255 root motion in `animate_enemies` (bypassing `0x400` edge barriers like native `mFilter = 0x3da7f3ff`).
>   - Added **3-tier anti-stuck recovery** in `enemy_chase` to stop subway traps: Tier 1 (`0.7 s`) repath + sidestep + blocked traversal probes; Tier 2 (`2.2 s`) clean projection onto nearest `NavMesh` polygon center + `collision.ground`; Tier 3 (`6.5 s`, `> 900 cm` from player) Mercenaries spawn-point recycle via `WaveDirector::pick_spawn`.
> - **Documentation sync:** Updated `docs/ENEMY_WEAPONS_AND_AI.md` (§3.3), `docs/PROJECT_MAP.md`, `docs/ROADMAP.md`, `docs/UI_SYSTEM.md`, and `docs/HUD_SYSTEM.md`.

> **▶ 2026-12-25 19:32 CST (pass 35) — HOLOGRAPHIC 3D HUD AESTHETIC PASS (`play_fx/hud.rs`) & TACTICAL J'AVO AI REFINEMENT (`src/enemy_ai.rs`, `play.rs`, `play_fx/audio.rs`). All `enemy_ai`, `sound`, and `play` tests pass, release binary built.**
> - **HUD Visual & Holographic Polish (`play_fx/hud.rs`, `docs/HUD_SYSTEM.md`, verified in `/tmp/t_hud_native6.png`):**
>   - Split `vital_0N.mod` & `itslot_0N.mod` into dark translucent glass (`AlphaMode::Blend`: `prim 0, 1, 4, 9, 67`) + additive luminous hologram layers (`AlphaMode::Add`: bezel/grid/scanlines `prim 2, 3, 5..7`, health/stamina/digit parallax glow pads `prim 15..18, 22, 35, 43, 65, 80, 90`, matching hexagonal Herb Tablet frame `prim 36` + Weapon frame `prim 69`, and fire-mode/caliber badge `prim 76`).
>   - Anchored `uIdLife00` cleanly to the lower-right corner (`(150, -112, -305)`, rot `(-0.40, 0.16, 0.06)`) and added additive cross rails (`prim 21..28`), vertical directional arrows (`prim 61, 62`), and holographic center target halo (`prim 30, 60`) on `uIdArmSelector00`.
> - **Tactical Enemy AI Refinement (`src/enemy_ai.rs`, `play.rs`, `play_fx/audio.rs`, `docs/ENEMY_WEAPONS_AND_AI.md`):**
>   - Added `EnemyAi::think_tactical` with real line-of-sight gating (`collision.wall`) so firearm J'avo flank around cover instead of firing into walls, 360° angular ring repulsion so non-token packs spread around the player's flanks, intelligent aim-evade juking when the player aims directly at a non-token J'avo, point-blank `Taunt` cancel (`< 195 cm`), and distance-aware melee selection (`Attack2` `< 125 cm`, `Attack` `125..188 cm`).
>   - Upgraded `EnemyAction::RangedFire` to weapon-specific firing cadences & damage (`0x70150` SMG / `0x70152` AR 3-round bursts, `0x70151` Sniper `22` dmg, `0x70154` RPG `32` dmg) with native contact flinch (`ActionId(663)`) on heavy hits and distance-attenuated enemy gunshot & `Attack2` SE in `play_fx/audio.rs`.

> **▶ 2026-12-25 19:15 CST (pass 34) — FIXED HELENA/ALL-CHARACTER VOICE PITCH BUG (`SpcProgram.pitch_cents = -600` IN `src/sound.rs` & `play_fx/audio.rs`) & 100% AUTHORED NATIVE 3D HUD (`play_fx/hud.rs`, `docs/{AUDIO_SYSTEM,SOUND_FORMAT,HUD_SYSTEM}.md`). 4/4 `sound` + 124/124 `play` tests pass, release binary built.**
> - **Root cause & fix of Helena "cute anime girl" voice bug (`re6_archive/src/sound.rs`, `play_fx/audio.rs`):**
>   - `Spc::parse` previously skipped the 20-byte SPAC program table (`programOff`, `nPrograms` @ `+0x0c`/`+0x14`) containing `{id, entry_count, vol_db, pitch_cents, runtime_ptr}`.
>   - Verified across all 8 player voice banks (`../nativePC/sound/se/pl/pl00..pl07/snd_pl0X00_v_eng.spc` & `_emo_v00_eng.spc`) that Capcom authored every player voice wave sped up by `+600` cents (`×√2` at ~48 kHz) to save ~30% ADPCM bandwidth and stored **`pitch_cents = -600`** (`÷ √2 ≈ 33.94 kHz`) in the SPAC program table! Playing raw `wave.rate` pitched Laura Bailey (Helena) up half an octave into an anime-girl chirp (and Matthew Mercer / Leon into a teenager).
>   - Added `SpcProgram` parsing (`Spc::programs`, `Spc::program(id)`) to `sound.rs`, applied `prog.vol_db` + `prog.pitch_cents` in both `sound::render_gun_pitched` and `play_fx/audio.rs::load_spc_voices`, added unit test `player_voice_spc_parses_program_pitch_minus_600_cents`, and documented the SPAC program table in `docs/AUDIO_SYSTEM.md` & `docs/SOUND_FORMAT.md`.
> - **100% Authored Native 3D HUD (`play_fx/hud.rs`, `docs/HUD_SYSTEM.md`):**
>   - Replaced all flat helper quads on `uIdLife00` (`vital_0N.mod`) with real authored primitives: `prim 74` weapon icon + `prim 61/69` glowing frame, `prim 57/58/67` `etcicon_BM_NOMIP.tex` bullet-strip ammo bar driven by the exact `BH6.exe 0x9af9b0` caliber `(u_step, v_row)` table, `prim 55` reserve ammo digits, and `prim 31`/`70`/`30` herb leaf + `RB` badge + tablet counter. Fixed `prim 10` health block alignment (AABB-centered scaling with `prim 11` crisp frame in front).
>   - Replaced `uIdArmSelector00` (`itslot_0N.mod`) helper quads with authored `prim 1` slot icons, `prim 2` slot count digits, and `prim 60` center glow ring, and wired per-campaign native meshes (`vital_00..03.mod`, `itslot_00..03.mod` for Leon/Helena, Chris/Piers, Jake/Sherry, Ada).
>   - Verified headlessly on `s1200` (`CHAR_ID=1 AUTOSWAP=0.5 SHOT_FRAME=90` → `/tmp/t_hud_native5.png`).
> - **Note on `scripts/start-pyghidra-mcp.sh`:** `../ghidra project/RE6 Working.lock` is a stale lock file from Dec 23 (`no ghidra process` running), causing `LockException`; static RE used `scripts/ui_re/re6dis.py` directly on `BH6.exe`.

> **▶ 2026-12-25 18:59 CST (pass 33 — SESSION HANDOFF) — MRL-HASH 3D HUD TEXTURES, `docs/HUD_SYSTEM.md`, & OPEN MYSTERIES FOR NEXT SESSION (`play_fx/hud.rs`, `play_fx/audio.rs`, `docs/HUD_SYSTEM.md`, `docs/PROJECT_MAP.md`). 124/124 `play` tests pass, release binary built.**
> - **Completed this pass:**
>   - Fixed `itslot_00.mod` / `vital_00.mod` 3D HUD texture resolution (`load_hud_mod` in `play_fx/hud.rs`) to match `model.material_ids[p.material]` against `mrl.materials[k].id_hash` instead of linear slot index — `itslot_00` cross rails (`prim 21..28`) and center reticle (`prim 4`) now render with their real native dotted holographic texture from `agent00_BM_NOMIP.tex` (verified headlessly in `/tmp/t_hud_native3.png`).
>   - Created dedicated [`docs/HUD_SYSTEM.md`](HUD_SYSTEM.md) and linked it from `docs/PROJECT_MAP.md`.
>   - Wired per-character `CHAR_ID` voice bank selection (`pl00..pl07`) and removed effort voice spam on plain step-ups/drops/climb-overs in `play_fx/audio.rs`.
> - **Open items for next session (Milestone 1 — `s1200` Rail Yard baseline):**
>   1. **Mystery voice bug (HIGH PRIORITY):** User checked retail RE6 on console and confirmed the voice playing for Helena (`CHAR_ID=1`) in our viewer (`../nativePC/sound/se/pl/pl01/snd_pl0100_v_eng.spc`) is **NOT Helena's voice** ("sounds like a cute anime chick"). Investigate in `BH6.exe` (and/or inspect `snd_pl0000..pl0700_v_eng.spc` + `snd_pl0100_emo_v00_eng.spc` + `sound::Wave::decode` / `Spc::parse`!) to determine **whose voice that actually is** (e.g. wrong `plNN` bank mapping, wrong `Spc::parse` wave offset/rate/channel decode, or wrong `prog`/`key` vs `BH6.exe`'s real player voice loader) and fix Helena's (and all characters') voice playback to match retail.
>   2. **3D HUD 1:1 parity refinement (`play_fx/hud.rs`, `docs/HUD_SYSTEM.md`):** Current native 3D HUD (`vital_00.mod` + `itslot_00.mod`) is much closer, but not yet 1:1 with retail:
>      - Bind `vital_00.mod`'s authored curved screen primitives (`prim 76` weapon icon, `prim 57/58` bullet-strip ammo bar from `etcicon_BM_NOMIP.tex`, `prim 30/55/56/70/72/80..82` native digits & RB badge) instead of flat helper quads, and match exact retail screen angle/scale/glow (`0x0175ac00`/`0x0175ac40`, `vital_00.UNK#3B5C7FD3` `rIdAnim`).
>      - Refine `itslot_00.mod` cross selector (`itslot_00.UNK#3B5C7FD3` `rIdAnim`, per-slot frame/highlight, and exact `uIdArmSelector00` vertical/horizontal behavior).
>      - Support per-campaign native meshes (`vital_01..03.mod`, `itslot_01..03.mod`) for Chris/Piers, Jake/Sherry, and Ada.
>   3. **After Milestone 1 sign-off:** Move to **Milestone 2** (`s1202` Urban Chaos shader/MRL audit & visual fixes + `scripts/audit_enemies.py --stage s1202`), then **Milestone 3** (`uEm5000` Urban Chaos zombies).
> - **Workspace state:** Modified/uncommitted files: `re6_archive/examples/play.rs`, `re6_archive/examples/play_fx/{audio.rs,gunfire.rs,hud.rs}`, `scripts/sweeps.py`, `docs/{AUDIO_SYSTEM.md,HUD_SYSTEM.md,UI_SYSTEM.md,PROJECT_MAP.md,AGENT_HANDOFF.md}`. All 4 `Gadget00..03` arcs are unpacked in `extracted_assets/Gadget00..03/`.

> **▶ 2026-12-25 (pass 32) — NATIVE 3D RE6 HUD (`uIdLife00` + `uIdArmSelector00` FROM `Gadget00..03`), EXACT D-PAD CROSS-SELECTOR & RB HERB-TABLET LOGIC, AND `snd_id_gj00.spc` UI SE (`play_fx/hud.rs`, `play.rs`, `docs/UI_SYSTEM.md`). 124/124 `play`.**
> - **Static RE of `uIdLife00`, `uIdArmSelector00`, & `uIdWpSlot00` (`BH6.exe` via `scripts/ui_re/re6dis.py`):**
>   - Confirmed `uIdWpSlot00` (`0x00a266ef`) is the full `Y`/Triangle slot/combine inventory screen (SE `0x32`/`0x33`), while `uIdArmSelector00` (`0x0096d140`, `0x0096cf00`, `0x0096d330`) is the real-time D-pad cross selector: horizontal arm = player weapon slots `0..6` (`X` pitch `23.5`), vertical arm = sub-weapon/recovery slots `8..12` (`Y` pitch `23.5`, Grenades + First Aid Spray), scroll decay `5.0/s` (`0x0150dbac`), axis switch cross-fade `4.0/s` (`0x0151285c`), inactive arm Z pushback `-2.0` (`0x0151870c`), hold `1.0 s`, fade-out `9.0/s` (`0x01515584`).
>   - Confirmed `uIdLife00` (`0x009b2030`, `0x009b18e0`, `0x009b1e90`, `0x009b16b0`, `0x009afe20`): 3D placement `[0x0175ac00]`/`[0x0175ac40]`, 6 health blocks (`pitch 12.8`, UV x-wipe `(1-fill)*0.0625`), stamina segments (`pitch 9.7`, UV x-wipe `(1-fill)*0.041016`), `agent00_BM_NOMIP` digits (`36/1024` step), Herb Tablets + RB prompt (not on D-pad cross), and camera-delta hologram sway (`0x009afe20`).
> - **Native 3D HUD Renderer (`re6_archive/examples/play_fx/hud.rs`):**
>   - Renders unpacked `Gadget00..03` native `.mod` meshes (`vital_00.mod` cell-phone housing, health blocks, stamina bars; `itslot_00.mod` 3D cross rails & orange center reticle) + per-character atlases (`agent00`/`bsaa`/`jake`/`neo_BM_NOMIP.tex`, `itemicon_BM_NOMIP.tex`, `etcicon_BM_NOMIP.tex`) on a dedicated HDR overlay `Camera3d` (`RenderLayers::layer(1)`, `order: 1`, `ClearColorConfig::None`, `Tonemapping::None`, `IsDefaultUiCamera`), stripping joint attributes from 0-bone HUD `.mod` meshes.
>   - Wired exact native D-pad behavior in `weapon_input` (first press on inactive axis switches axis without skipping items; RB / `H` consumes Herb Tablet `+25 HP` or First Aid Spray instead of cycling weapons) and decoded native UI SE directly from `Gadget00/sound/se/sys/id/snd_id_gj00.spc`.
>   - Verified headlessly in `/tmp/t_hud_native2.png` (`CHAR_ID=1 AUTOSWAP=0.5 SHOT_FRAME=90`).

> **▶ 2026-12-25 (pass 31) — FIXED D-PAD DOWN UNARMED BUG ON HELENA, ADDED RE6 IN-GAME HUD (6-BLOCK HEALTH, STAMINA, CROSS-STYLE INVENTORY OVERLAY, MERCENARIES TIMER/SCORE, AIM RETICLE), & `hud_ui` TRACE (`play.rs`, `scripts/sweeps.py`). 124/124 `play`.**
> - **D-pad Up/Down fix (`weapon_input`):** Removed the bogus viewer-only `DPadDown => Some(0)` (`set_unarmed()`), which put Helena into non-existent hand-to-hand. D-pad Up/Down now steps the vertical support-item arm of the RE6 cross selector (`HudItemSlot`) while D-pad Left/Right steps the horizontal weapon carousel (`HudSlot`).
> - **In-game HUD (`play.rs`):** Added bottom-right 6-block Health gauge (`HudHealthBlock`), 6-segment Stamina gauge (`HudStaminaBlock`), RE6 cross-style weapon/item overlay (`uIdArmSelector00` horizontal weapons + vertical Herb/First-Aid slots with `itemicon_BM_NOMIP.tex`), top-right Mercenaries Timer/Score/Combo/Kills panel, and center Aim Reticle (`HudCrosshair`) — all themed by `CHAR_HUD`.
> - **`hud_ui` trace (`scripts/sweeps.py`):** Added live trace probes on `uIdArmSelector00` (`0x0096D930`) & `uIdGadget00` PDA (`0x00996360`) for 1:1 native HUD/PDA refinement.

> **▶ 2026-12-25 (pass 30) — AUDIO v2 (HELENA/LEON ENGLISH VOICE `.spc` BANKS, SURFACE-AWARE FOOTSTEPS, WEAPON SWAP FOLEY, ENEMY SWINGS) + `roof_roll` TRACE SWEEP (`play_fx/audio.rs`, `scripts/sweeps.py`, `docs/AUDIO_SYSTEM.md`). 124/124 `play`.**
> - **Helena & Leon real English voices (`nativePC/sound/se/pl/pl01/snd_pl0100_v_eng.spc` & `pl00/snd_pl0000_v_eng.spc`, 6 programs / 77 waves):** Parsed directly via `sound::Spc::parse`, linear-resampled to 48 kHz stereo PCM16, and wired into hurt (`prog 0`), effort/jump/roll/vault/climb (`prog 1`), melee shouts (`prog 2`), downed (`prog 3`), and death (`prog 4`) with `voice_cd` cooldowns.
> - **Surface-aware footsteps & richer Foley:** Wired `snd_mtf01` (concrete platform), `snd_mtf07` (metal train roofs & ladder rungs), and `snd_mtf09` (gravel/ballast train tracks), weapon-swap cloth Foley, and enemy attack swing SE (`snd_em1000_body.srq` `150/155/160`).
> - **`roof_roll` trace (`scripts/sweeps.py`):** Added stride-1 trace for `act=74` (`0xf2 → 0xf4 → exit`) on the subway roof holes.

> **▶ 2026-12-25 (pass 29) — REFINED ROOF-LEAP COMBAT ROLL (`act=74`) & ADDED NATIVE PLAYER + ENEMY AUDIO SYSTEM (`play_fx/audio.rs`, `docs/AUDIO_SYSTEM.md`). 124/124 `play`.**
> - **Roof-leap combat roll (`TRAVERSE_SPRINT_LEAP`, `act=74`) refinement (`play.rs`):**
>   - Distinguished all 3 player intentions on `0xf4` exit: holding Sprint → `Release(Gait::Sprint)` at `f40.5`; releasing Sprint while holding stick (`wish >= 0.25`) → `Release(Gait::Run)` at `f40.5`; releasing stick → finishes stand-up recovery through `f46.0` before blending into `BhA 80` (`CLIP_DASH_STOP`, 20f blend) → `walk_to_wait` idle.
>   - Added `TRAVERSE_SPRINT_LEAP` to `follow_camera`'s 24-frame `cam.xfade` on exit so the camera glides smoothly out of the roll.
> - **Brand-new Player & Enemy Audio System (`re6_archive/examples/play_fx/audio.rs`, documented in `docs/AUDIO_SYSTEM.md`):**
>   - Decodes native RE6 `.srq`/`.spc` MS-ADPCM banks (`snd_mtf01.srq`, `snd_pl0100/0000_cloth.srq`, `snd_pl0100/0000_body.srq`, `snd_em1000_10.srq`) into `gunfire::Pcm`.
>   - **Player audio:** locomotion cycle-synced footsteps (Walk/Run/Sprint/Aim-strafe/Walk-back), sprint cloth, ladder rung grabs, slide/dive/drop-down/roll landing scuffs & impacts, and player damage impact on HP drop.
>   - **Enemy (`uEm1000` J'avo) audio:** distance-attenuated (`(1 - d/max)^2`) ambient/taunt growls (`508, 515`) with global (`2.2 s`) & per-enemy cooldowns, attack yells (`525, 530`), death vocals (`515, 530`), and nearby enemy footsteps (`< 900 cm`).

> **▶ 2026-12-25 (pass 28) — THREE PLAYER ANIMATION REFINEMENTS: `TRAVERSE_SPRINT_DROP` (`act=72`) NATIVE SPRINT/RUN EXIT, BODY-ACTION HEAD-TRACKING GATE, & TRAVERSAL-EXIT SUPPORT-WRIST FADE SYNC (`play.rs`). 124/124 `play`.**
> 1. **`TRAVERSE_SPRINT_DROP` (`act=72`) exit (`sprint_climb` trace recs `666→667` & `2094→2095`):** Changed `0x0128@16.0` exit from `Release(Gait::Walk)` to `Release(if sprinting { Gait::Sprint } else { Gait::Run })`, eliminating the brief walk downshift after sprinting off 1 m ledges.
> 2. **Authored head motion during body actions (`animate_player`):** Gated procedural enemy head-tracking on `pl.body_action.is_none() && !pl.low_posture()` so ladder climbs, vaults, rolls, and melee kicks keep 100% of their authored head animation instead of twisting toward nearby zombies.
> 3. **Traversal-exit `uCnsLimbIK` support-wrist sync (`animate_player`):** Scaled `want_limb_w` by `pl.fade` while crossfading out of traversals (`!in_swap && !pl.prev.is_empty() && pl.fade < 1.0`) so the left wrist doesn't tug sideways faster than the 30-frame exit blend.

> **▶ 2026-12-25 (pass 27) — FIXED `TRAVERSE_SPRINT_LEAP` (`act=74`, `0xf4`) ROOF-LEAP COMBAT ROLL EXIT TRANSITION (`play.rs`). 124/124 `play`.**
> - **Root cause (`traces/re6-trace-drop-down-20261024-083123.jsonl`, recs `3119→3133`, `3414→3416`, `3765→3767`):** At `0xf4 f40.5`, native plays `act=7` (`BhA 80` = `CLIP_DASH_STOP`, 20-frame blend) when Sprint is released before settling into idle. Our `play.rs` skipped `BhA 80` completely and called `Release(Gait::Run)` with a 10-frame `AIM_BLEND_FRAMES`, abruptly cutting the combat roll into `Run → RUN_STOP`.
> - **Fix:** Routed `!sprinting` at `0xf4 f40.5` into `BhA 80` (`blend_frames: 20`) → `Release(Gait::Idle)` (`start_walk_to_wait` 30f blend) at `f37.0` (with instant re-sprint cancel), and increased `release_body_action` blend for `Gait::Sprint`/`Gait::Run` from `10.0` to `20.0` frames.

> **▶ 2026-12-25 (pass 26) — FIXED PARALLEL-TO-LEDGE DROP/CLIMB BUG (`ledge_block`/`ledge_face`/`begin_traversal`) & LADDER WEAPON STOWING (`animate_player` IN `play.rs`). 124/124 `play`.**
> - **Parallel-to-ledge drop/climb bug:**
>   - `ledge_block` had no approach-angle check (so `one_meter_surface_delta`'s `.or_else(|| native_ledge_probe(...))` bypassed `surface_delta_at_reach`'s angle gate), `surface_delta_at_reach` returned `Some(delta)` even when `col.wall_flags` returned `None` on drops, and `ledge_face` used `col.wall` (no `0x400` flag check), so facing parallel along a platform could latch onto a train/pillar/wall ahead and play `act=64` on top of the platform.
>   - Fixed all 4 layers: tightened `surface_delta_at_reach`, `ledge_block`, and `begin_traversal` to `±45°` (`>= 0.707`), required `flags & 0x400 != 0` in `ledge_face` for drops and in `surface_delta_at_reach` (`None if delta < 0.0 => None`), and verified a real landing floor exists 55 cm past the face at the target elevation before accepting any traversal.
> - **Stowing weapons during ladder climbs (`animate_player`):**
>   - Per `WEAPONS.md:170` & `traversal_exit` trace (`0x80000000` `0xF00..0xF08`), RE6 has no back/holster slot — climbing hides the equipped weapon (`Visibility::Hidden`) and restores it upon exiting into `act=0/1`. Now syncs `pl.weapon_meshes` visibility every frame (`weapon_stowed = pl.body_action == Some(TRAVERSE_LADDER_CLIMB)`) and suppresses weapon-grip hand-shape parts during climbs so both hands grip the rungs cleanly.

> **▶ 2026-12-25 (pass 25) — THREE GHIDRA/NATIVE PLAYER MOVEMENT REFINEMENTS: DIRECTIONAL/180° SPRINT-START, EXACT `play_motion` BLEND DURATIONS, & `cPosAdjust` STAIR STRIDE CONSERVATION (`play.rs`). 124/124 `play`.**
> 1. **Directional sprint-start (`0x0176c378`) + 180° sprint turn-start (`A/56/58`):** Holding Sprint (`A`) from idle (or upgrading from `WALK_START`/`WALK_TURN_START`) previously bypassed `turn_start_clip` and `locomotion_start_pair`, playing forward-only `A/54` while slowly steering at `90°/s`. Now plays `56/58` on >135° reversals (with latched entry heading, handing off to `A/78`) and directional `54..66` (dynamically updated at `blend=1.0` during `DASH_START`) for 60°–135° sprint starts.
> 2. **Exact native `play_motion` locomotion blend durations (`stick_pivot` trace):** Replaced flat `20.0`-frame switches with native `15.0`f (`idle/stop → start/turn_start`), `10.0`f (`WALK_START → RUN_START/DASH_START`), and `20.0`f (`loop ↔ loop` / `→ stop` / `TURN_START → TURN_FOLLOW`) for snappier start & acceleration feel.
> 3. **Native `cPosAdjust` (`FUN_00e131e0` + `pl00.poa`) `cos(θ)` stair stride conservation (`player_move`):** Projects horizontal ground locomotion by `1 / sqrt(1 + grade²)` (clamped `>= 0.72`) when climbing/descending slopes >18% so 3D footfall speed matches treads on `s1200`'s train-roof and terminal staircases.

> **▶ 2026-12-25 (pass 24) — FIXED `act=21` WALK-BACK AIM TRANSITION, A-RELEASE EXIT, & `FUN_00a4a980` TURN-START GUARD (`play.rs`). 124/124 `play`.**
> - **Root causes of unrefined walk-back (`act=21`) & inability to aim during it (confirmed against `0x00ab76d0`, `FUN_00a4a980`, and `traces/re6-trace-dash-back-cam-20261019-123312.jsonl`):**
>   1. **Couldn't aim during `act=21`:** `combat_input` didn't gate `BACK_STEP_REQUEST` (`21`) on `!aim_down && action_state.current.is_none()`, so pressing LT entered `aim_begin` (`33`) for 1 frame and was immediately kicked back into `act=21` on the next frame; and `ready_needed` required `action_state.current.is_none()`, blocking held LT during `act=21`. Fixed both so LT transitions cleanly through `common_request_arbiter` → `aim_begin` (`33`) → `aim_strafe` (`104`).
>   2. **Stuck walking backwards after releasing A:** `sweep73_input_held` only checked `raw_stick_is_back(pl.stick)` without `pl.sprint`. Now requires `pl.sprint && backward`, matching native trace recs `743`/`1135`/`2056` (releasing A exits `act=21` immediately into free locomotion / 180° turn-around).
>   3. **Native `FUN_00a4a980` guard:** Blocked entering `act=21` mid-180°-turn (`WALK_TURN_START` `10` / `RUN_TURN_START` `12`).

> **▶ 2026-12-24 (pass 23) — GATED `sprint_leap` (`act=74` ROOF-GAP LEAP + COMBAT ROLL) TO DEEP DROPS `< -135 cm` (`play.rs`). 124/124 `play`.**
> - **Root cause:** `sprint_leap` only checked `block.down_y.is_some()`, so when sprinting toward a 1 m platform edge (like the `s1200` train tracks, `-100 cm`) on a frame where `one_meter_surface_delta` returned `None`, `action_manager` fell through to `TRAVERSE_SPRINT_LEAP` (`act=74`, `0xf2 → 0xf4` epic leap + combat roll from the subway roof holes).
> - **Fix:** Gated `sprint_leap` on `block.down_y.is_some_and(|y| y - pos.y < -135.0)` so 1 m platform edges belong exclusively to `act=72` (`TRAVERSE_SPRINT_DROP`), while roof gaps (`-250..-350 cm`) still trigger `act=74`.

> **▶ 2026-12-24 (pass 22) — APPLIED `sprint_climb` TRACE: EXACT `act=71` (`75 cm`) & `act=72` (`45 cm`) SPRINT LEDGE PLACEMENT & UNBLENDED ROOT TRAJECTORY (`play.rs`). 124/124 `play`.**
> - **Live `sprint_climb` trace (`traces/re6-trace-sprint_climb-20261224-225526.jsonl`):**
>   - **Why Helena's left leg cut through the platform on sprint step-up (`act=71`):** `TRAVERSE_SPRINT_CLIMB` plays `0.146 s` of `A/44` (run, ~62 cm root travel!) before `0x00ec` (`BhA 236`). Starting at `105 cm` minus `62 cm` of `A/44` run-in put `0x00ec` at `~43 cm` from the ledge instead of the exact traced **`75.0 cm`** (`z = -325.0` vs `-400.0`, and `+325.0` vs `+400.0` on both ledges — crossing `z_face` at `y = 77.4 cm`!).
>   - **Sprint drop-down (`act=72`):** Trace proved `0x00ee` (`BhA 238`) starts at exact **`45.0 cm`** (`z = 445.0` vs `400.0`) on both drops (was hardcoded to `100.0 cm`).
>   - **Fix:** Set `traversal_face_distance(TRAVERSE_SPRINT_CLIMB) = 75.0` and `TRAVERSE_SPRINT_DROP = 45.0`, routed both through `0.14 s` smooth `traversal_align`, zeroed intro-clip root overshoot (`A/44` / `A/0`) so `traversal_align` lands on the exact millimeter mark when `0x00ec`/`0x00ee` starts, and switched `0x00ec`/`0x00ee`/`0x0128` to unblended `current_delta`.

> **▶ 2026-12-24 (pass 21) — APPLIED `stick_pivot` TRACE: FULL 180° TURN ROOT YAW + ENTRY-HEADING TRANSLATION + `1.0f` NATIVE SECTOR SWITCH BLENDS (`play.rs`). 124/124 `play`.**
> - **Live `stick_pivot` trace (`traces/re6-trace-stick_pivot-20261224-223747.jsonl`, 1,681 stride-1 frames + 725 `play_motion` calls) exposed 4 exact causes of left-stick pivot/position ice-skating:**
>   1. **Truncated 180° turn yaw (`pl.yaw += yaw * w`):** During `WALK_TURN_START` (`ph=10`, `A/22/24`) and `RUN_TURN_START` (`ph=12`, `A/56/58`), `body` is `None`, so `play.rs` multiplied `current_yaw` by fade `w` (`0→1` over 20 frames while the 180° spin happens in frames `5..20`), turning only `~70°` instead of `180°` and leaving Helena facing `110°` the wrong way. Now uses `1.0` (matching trace recs `86..97`: `-21.0° → +159.0° = -180.0°`).
>   2. **Spinning root-translation frame on 180° turns:** Trace recs `86..101` proved `A/58`'s world travel stays locked to `entry_yaw + 180°` (`+153°..+167°`) throughout the entire 180° spin. Latched `pl.turn_root_motion_heading = Some(pl.yaw)` on `WALK_TURN_START`/`RUN_TURN_START` entry and routed both `root_motion_yaw(...)` and unblended `current_delta` through it.
>   3. **20-frame lag on directional sector switches:** Native `play_motion` uses `blend = 1.0` on every `WALK_START`/`RUN_START`/`WALK_LOOP`/`RUN_LOOP` sector switch (seamless because the shared clip is at weight 0/1 at the seam). Changed `pl.switch(next, tuning.blend_frames)` (20f!) to `pl.switch(next, 1.0)` so rapid left-stick pivots never accumulate 20 frames of stale `pl.prev` root motion.
>   4. **Start/turn handoffs (`locomotion_phase_handoff`):** Cut `WALK_START`/`RUN_START → LOOP` at `blend = 1.0` (native `0.0`), initialized the live directional `(primary, secondary, weight)` pair immediately, and carried `~44%` cycle cursor into `TURN_FOLLOW` (`ph=13`, matching recs `101→102` `f24 → f20.2`).

> **▶ 2026-12-24 (pass 20) — APPLIED `ledge_pivot` TRACE: STRICT LEDGE FACE VALIDATION & NATIVE `0x0176c378` DIRECTIONAL START + `WALK_TURN_START→RUN_TURN_START` UPGRADE (`play.rs`). 124/124 `play`.**
> - **Live `ledge_pivot` trace (`traces/re6-trace-ledge_pivot-20261224-220440.jsonl`):**
>   - **No more ledge animations playing in place when off-angle/misaligned:** In native `BH6.exe`, every off-angle/parallel A-tap had `ledge_hit=0` and never triggered `act=63`/`act=64`. Previously `begin_traversal` mutated `player.traversal_y` and returned `None` when `ledge_face` failed, and `action_manager` STILL pushed `ActionRequest`. Changed `begin_traversal` to return `Result<Option<Vec3>, ()>`, validating `ledge_face`, `into.dot(dir) >= 0.5` (`±60°` cone), and `ray <= 135.0` *before* mutating `player`; `action_manager` now aborts pushing `ActionRequest` on `Err(())`.
>   - **Eliminated post-traversal ice-skating pivots:**
>     - Extracted `BH6.exe`'s 12-row directional start table at `0x0176c378` (`WALK_START_ROWS` `20..32`, `RUN_START_ROWS` `54..66`, plus mirrored `+0x2f21` rows `6..11`) and wired `locomotion_start_pair` into `WALK_START`/`RUN_START` entry and per-frame sector updates (matching `ledge_pivot` recs `1737..1742` & `2165..2183`: `66 → 62` at carried cursor instead of forward-only `20`/`54` spinning in place).
>     - Preserved 180° turn-around clips when an analog stick ramps from Walk into Run mid-turn (`WALK_TURN_START` `22/24` → `RUN_TURN_START` `56/58`, matching `ledge_pivot` recs `1135→1140`), instead of dropping `turn_root_motion` and jumping into `RUN_LOOP` facing backwards.

> **▶ 2026-12-24 (pass 19) — APPLIED `tap_a_tracks` TRACE: RAPID A-TAP `Sprint→Run` PHASE CARRY & EXACT TRACK-LEDGE ALIGNMENT (`play.rs`). 124/124 `play`.**
> - **Live `tap_a_tracks` trace (`traces/re6-trace-tap_a_tracks-20261224-205716.jsonl`):**
>   - **Rapid A-tapping (`recs 208..480`):** Native toggles `act=4` (`0x002c`) ↔ `act=8` (`0x004e`) with `blend=20.0` carrying the exact loop phase in BOTH directions (`@5.6→@8.6→@12.1→@17.3→@21.9`). Our `play.rs` carried phase on `Run→Sprint` but omitted `Gait::Sprint` from `Sprint→Run`, resetting `cursor` to `0.0` on every A-tap release! Added `Gait::Sprint` to `old_gait` phase carry.
>   - **Train-track ledge jump-up (`act=63`) & jump-down (`act=64`):** Native smoothly eases into the ledge start during the `0.15 s` `0x0000` intro (instead of frame-0 teleport) at `38 cm` (`act=63`: `z=365` @ `0x402 f4.6` vs `z_face=400`, fixing shin/leg ledge clipping) and `45 cm` (`act=64`: `z=445` vs `z_face=400`). Updated `CLIMB_START_DISTANCE = 38.0`, `TRAVERSE_PROMPT_DROP = 45.0`, and `traversal_align` (`0.14 s`) in `begin_traversal`.

> **▶ 2026-12-24 (pass 18) — FIXED PARALLEL-TO-LEDGE DROP-DOWN BUG (`surface_delta_at_reach` & `ledge_face` IN `play.rs`). 124/124 `play`.**
> - **Root cause:** Facing parallel (or >60° grazing) along a platform/train-track ledge and pressing A could still cross the `0x400` barrier at `reach = 75 cm` because `surface_delta_at_reach` didn't check the angle against the `0x400` barrier normal, and `ledge_face` cast only at `from.min(to) + 50` (missing open platform lips), leaving `player.yaw` parallel to the ledge so `0x404` played on top of the platform.
> - **Fix:** Gated downward `surface_delta_at_reach` on `|n2.dot(dir)| >= 0.5` (`±60°` cone into the `0x400` ledge barrier) and added a `from + 30.0` fallback in `ledge_face` for drops so `begin_traversal` always snaps yaw perpendicular to the drop edge.

> **▶ 2026-12-24 (pass 17) — FIXED `-19 cm` SINGLE-FRAME LADDER TOP-OUT DROP & CAMERA JUT (`player_move` IN `play.rs`). 124/124 `play`.**
> - Headless `CAM_TRACE=1` on `s1200` ladder (`SPAWN=555,19.1,1.8 AUTOINTERACT_AT=0.3`) revealed `pos.y` jumping from `619.0` → `600.0` (`-19.0 cm` in 1 frame!) on the exact release frame of `0xF06` because `s1200_k10.lot`'s ladder prop sits 19.1 cm above the top platform (`619.13` vs `600.0`).
> - Added a smoothstep settle onto `ladder_floor` across frames `45..80` of `0xF06/0xF08` inside `player_move`, so Helena's feet reach `y = 600.0` before `TRAVERSE_LADDER_CLIMB` releases (0.0 cm drop, zero camera jut).

> **▶ 2026-12-24 (pass 16) — SMOOTH LADDER-EXIT CAMERA XFADE & HIGH LEDGE-DROP GRAVITY SAFETY (`play.rs`). 124/124 `play`.**
> - **Ladder-exit camera jump (`follow_camera` in `examples/play.rs`):** Forced a smooth 24-frame (`0.40 s`) `cam.xfade` from `cam.last` whenever `cam.prev_body == Some(TRAVERSE_LADDER_CLIMB)` exits (ignoring `no_end_inter` and firing even when `cur == want`) so the camera glides cleanly out of the dynamic ladder climb with zero jump.
> - **High ledge drop / sprint-leap onto train tracks (`player_move` & `action_manager` in `examples/play.rs`):** Added gravity fall continuation (`-800 cm/s`) when any downward traversal (`to < from`) reaches the end of its fall clip while still above the lower floor, and scoped `prop_escape_delta` to `is_getting_over_action(body)` so train-track landings and ladder exits are never unexpectedly shoved.

> **▶ 2026-12-24 (pass 15) — FIXED T-POSE ARM-FLARE ON ALL TRAVERSAL/ACTION-BANK EXITS (`play_action_bank_motion` IN `play.rs`) FROM LIVE `traversal_exit` TRACE. 124/124 `play`.**
> - **Live `traversal_exit` trace (`traces/re6-trace-traversal_exit-20261224-182153.jsonl`):** Proved all 5 traversals (`77→179` climb-over, `64` step-down, `0x80000000` ladder climb-up, `66` ladder drop-down, `63` step-up) exit directly into `act=1` (`walk_to_wait`) / `act=0` with a clean `30.0`-frame crossfade of layer 0 + layer 2 (`0x0000/0x0201` or `0x0002/0x0203`), with no separate exit clip.
> - **True root cause of arms flaring out (`play_action_bank_motion` in `examples/play.rs`):**
>   - `play_action_bank_motion` (`0x402` step-up, `0x404`/`0x414` step-down, `0x408`/`0x40a` ladder-drop, `0xF00..0xF08` ladder-climb, melee `0x500`) was splitting the matched lower/upper pair across `pl.cur` (lower-only 12-track block with `upper_overlay: None` → **T-pose bind arms!**) and `pl.upper` (`0x403`/`0xF07`).
>   - On exit, `start_walk_to_wait` moved `pl.cur` into `pl.prev` while fading `pl.upper` out over 30 frames — leaking `pl.prev`'s **T-pose arms** directly into `base_pose` mid-blend (`25%` T-pose arms straight out to the sides at `w = 0.5`)!
>   - Fixed `play_action_bank_motion` to bind `upper_overlay: Some(block)` directly onto `pl.cur` (protected by `UPPER_SLOT_FIXED`) and fade out `pl.upper`, matching `body_playback` / `play_layer_pair` so `pl.prev` carries real posed arms throughout the entire 30-frame exit crossfade.

> **▶ 2026-12-24 (pass 14) — FIXED PLAYER ARM-FLARE ON TRAVERSAL EXITS (`LimbAttach::blend` IN `bevy_bridge.rs`). 17/17 `bevy_bridge`, 124/124 `play`.**
> - **Root cause of arms flaring out after climb-over, ladder climb, and step-up:**
>   - Every traversal clip (`pl0000AcA` `2`, `pl0000sm9000` `6`/`8`, `pl0000BhB` `50`/`52`/`54`/`62`) keeps tracks `252`/`253` populated with far-out wall/ladder/box coordinates (e.g. `x = -57.5 / +38.1`, `y = 155.8`, `z = -31.7`) even after releasing hands (`weight == 0.0`).
>   - `LimbAttach::blend` in `src/bevy_bridge.rs` only treated `None` as inactive — NOT `Some(LimbAttach { weight: 0.0, .. })` — so crossfading from a released traversal clip into standing weapon-idle lerped the IK target from `(-57.5, 155.8, 26.7)` toward the weapon grip while ramping weight `0 → 1`, yanking both arms wide out into the air!
>   - Filtered `weight <= 1e-4` to `None` inside `LimbAttach::blend` (preserving `overlay_limb`'s explicit zero-weight upper override while eliminating arm-flare on every traversal exit) and added a regression assertion in `rig_tests::limb_attach_blend_ramps_weight`.

> **▶ 2026-12-24 (pass 13) — FIXED `0x70100` UNARMED J'AVO STANCE + PLAYER TRAVERSAL EXIT SNAP (`settle_walk_to_wait` & `is_root_traversal_action`). 124/124 `play`.**
> - **`0x70100` (`uWp0000`) unarmed J'avo stance (`play.rs`):** Verified at `BH6.exe 0x006c9365` that `mWeaponId == 0x70100` natively skips spawning a weapon (unarmed brawler/mutator). Because `uEm1000Base/em1000_ghga.lmt` is byte-identical to `uWp1200/em1000_ghga.lmt` (SMG aiming stance), `Unarmed` J'avo looked like gun-wielding enemies missing their guns. Switched `EnemyWeaponClass::Unarmed` locomotion (`0..4`) & taunt (`6`) to the low-arm hunched `gcca` stance while keeping `ghga` unarmed attacks (`88`/`90`).
> - **Player climb-over, ladder-climb, & step-up exit transition (`play.rs`):**
>   - `settle_walk_to_wait` previously called `pl.switch(next, 1.0)` 4–7 frames into `start_walk_to_wait`'s 30-frame crossfade, killing the remaining ~25 frames of blend and snapping the body straight to resting idle in 1 frame. Now matches native `FUN_0094cf80` (no-op when layer 0 already plays `primary`, letting the 30-frame crossfade finish smoothly).
>   - Expanded `BodyStep::Release(Gait::Idle)` from `TRAVERSE_CLIMB | TRAVERSE_PROMPT_DROP | TRAVERSE_SPRINT_CLIMB` to `is_root_traversal_action(body)` so climb-over (`62`/`69`/`81`), ladder-climb (`0x8000`), and ladder-drop (`66`) also use the smooth 30-frame `start_walk_to_wait` sector-idle transition.

> **▶ 2026-12-24 (pass 12) — COMPLETE `s1200` WEAPON CLASSIFICATION, UNPACKED ALL `s1200` FIREARMS (`uWp1200/1201/1202/1204`), `scripts/audit_enemies.py`, & `docs/ENEMY_WEAPONS_AND_AI.md`. 124/124 `play`.**
> - **Root cause of "gun-wielding enemy missing its gun":**
>   - Scanned all `uWp12xx` DTI static initializers in `BH6.exe` + all 18 `s1200_em*.lot` files via new `scripts/audit_enemies.py`:
>     - `0x70156` (`uWp1206` Sword/Machete, 67 spawns, `em1000_gcca.lmt`),
>     - `0x70150` (`uWp1200` SMG / Machine Pistol, **40 spawns** including all of `em01`, `em1000_ghga.lmt`),
>     - `0x70100` (Unarmed, 39 spawns),
>     - `0x70151` (`uWp1201` Sniper Rifle, 3 spawns, `em1000_gsra.lmt`),
>     - `0x70154` (`uWp1204` Rocket Launcher, 2 spawns, `em1000_grla.lmt`),
>     - `0x70152` (`uWp1202` Assault Rifle/LMG, 1 spawn, `em1000_gmma.lmt`).
>   - Unpacked `uWp1200`, `uWp1201`, `uWp1202`, `uWp1204` into `extracted_assets/`, loaded `[1200, 1201, 1202, 1204, 1205, 1206, 1208, 1210, 1212]` in `play.rs`, and mapped every ID to its exact `0x017497b0` native mount transform.
> - **Permanent mathematical docs & automated regression test:**
>   - Created `docs/ENEMY_WEAPONS_AND_AI.md` (linked from `PROJECT_MAP.md` and `GHIDRA_MAP.md`) documenting the exact `0x017497b0` mount math, `FUN_0094dd70`/`FUN_0094dca0`/`FUN_00fa5880`, left-hand mirror equations, `-X` firearm vs `+Z` blade conventions, `cPosAdjust` stair math, and the stage-porting audit workflow.
>   - Added `enemy_weapon_tests::s1200_every_lot_weapon_id_is_classified_and_mounted` in `play.rs` so `cargo test` automatically verifies every `s1200` `mWeaponId` has an extracted `.mod` and native mount offset.

> **▶ 2026-12-24 (pass 11) — NATIVE `0x017497b0` WEAPON MOUNT TABLE, GHIDRA `cPosAdjust` (`em1000.poa`) STAIR TRAVERSAL, & CROWD STEERING / `PRESS` FIX (`play.rs`). 123/123 `play`.**
> - **Fixed swords & pipes inside forearms (`BH6.exe 0x017497b0` + `FUN_0094dd70` / `FUN_0094dca0` / `FUN_00659440`):**
>   - Found `uEm1000`'s exact native weapon mount table at `0x017497b0` (`+0x3a74`), attached to right wrist **bone 9 (`remap_id 8`)** with per-weapon `(pos, rot)`:
>     - `0x70156` (`uWp1206` Sword/Machete): `pos = (-10.0, -3.0, +24.0)`, `rot = (0, -7°, 0)` (moves the `z = -33..-15` grip squarely into the closed fist and projects the blade cleanly forward).
>     - `0x70155`/`0x70150` (`uWp1205` Stun Rod): `pos = (-9.0, -2.0, +25.0)`, `rot = (0, -3°, 0)`.
>     - `0x70154` (`uWp1210` Assault Rifle): `pos = (+3.5, -1.8, +10.5)`.
>     - `0x70100` (`uWp1212` Pipe): `pos = (-10.0, -3.0, +14.0)`, `rot = (0, -7°, 0)`.
> - **Implemented Ghidra `cPosAdjust` (`FUN_00e131e0` + `em1000.UNK#35BDD173` / `em1000.poa`) stair traversal (`play.rs`):**
>   - Read `em1000.poa`: `mType = 0` (sphere), `mSoftRadius = 40.0`, `mSlopeDegree = [30.0, 30.0]`, `mSlopeOffset = [10.0, 10.0]`.
>   - Added local stair/slope grade probing (`±30 cm` along travel), `cos(theta)` stride scaling so 3D travel matches bone-255 stride, slope-aware downward sweep bias, native Step 3 `mbFit` ground-raycast snap (eliminating `+r*(1/cos θ - 1)` floating above stair ramps) + `recover_floor` safety, `mSlopeOffset` (`10 cm`) pelvis sink on stairs, and disabled lateral strafe on stairs.
> - **Eliminated crowd slipping & sliding (`play.rs`):**
>   - Replaced the `115 cm` spring separation with ally-aware steering & pace yielding in `enemy_chase` (curves `target_yaw` cleanly around allies ahead, downgrades `Run -> Walk -> Idle` when boxed in or filing on stairs), tight `PRESS` hard-contact resolution (`72 cm`, max `5.5 cm/frame` inside `slide_sphere`), and `enemy.move_ratio` animation pace matching so legs never moonwalk/skate when blocked.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1 NO_MERCY=1`, `/tmp/t_s1200_sword_hand.png`):** Swords held cleanly in right hands with zero forearm clipping; enemies descend `s1200` stairs smoothly (`y=1100 -> 542 -> 400`, `y=515 -> 400`, `y=600 -> 492 -> 400`) and file single-file cleanly.

> **▶ 2026-12-24 (pass 10) — RAIL YARD (`s1200`) WAVE 1 SWORDS (`uWp1206`) + NATIVE BANK 1 `em1000_gcca.lmt` OVERLAYS (`play.rs`). 123/123 `play`.**
> - **Root cause of "oddly placed guns on Wave 1":**
>   - Confirmed from the user's Rail Yard (`s1200`) No Mercy trace (`20` `uEm1000` spawns matching `s1200_em00.lot` × 2) + `probe_lotinfo` that **100% (11/11) of Wave 1 `s1200_em00.lot` J'avo have `mWeaponId = 0x70156` (459094) = Sword / Machete (`uWp1206`)**, NOT `uWp1208` (which is a 17 cm-wide launcher/gun with `wp1208aca.lmt`). Also removed the invented `wp1215` handgun from `0x70100` (now `wp1212` blade/pipe or unarmed).
> - **Wired native Bank 1 `uWp1206/soft/chara/em/em1000/motsoft/em1000_gcca.lmt` (`play.rs`):**
>   - Discovered that `uWp1206.arc` (and `uWp1205.arc`) carry their own native Bank 1 `em1000_gcca.lmt` upper-body weapon overlay bank whose frame counts match `em1000_ghga.lmt` lower-body locomotion 1:1 (`41` 111f Idle, `3` 67f Walk, `5` 46f Run, `7` 65f BackStep) plus full-body `cEm1000ActAtkOneHand` sword slashes (`84` 141f, `88` 151f, `events0 0x400/0xc00`) and taunt (`114` 101f).
>   - Added `enemy_clip_merged` to compose `ghga` lower-body (`0/2/4/6`) + `uWp1206/em1000_gcca` upper-body (`41/3/5/7`) for all `MeleeBlade` J'avo.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1 NO_MERCY=1`, `/tmp/t_s1200_swords_gcca.png`):** Zero Wave-1 guns, natural hunched `gcca` sword stalking poses, and 1 hit in 8 s (`150 → 131`).

> **▶ 2026-12-24 (pass 9) — APPLIED REAL RE6 RAIL YARD (`s1200`) NO MERCY TRACE: SCALED DAMAGE, `5.0 s` BLOCK HP REGEN, GLOBAL POST-HIT GRACE WINDOW, & FIXED `enemy_s1200` `uEm1000::move` HOOK (`0x006C9090`). 7/7 `enemy_ai`, 123/123 `play`.**
> - **Live Rail Yard (`s1200`) No Mercy trace (`/tmp/re6-trace-latest.jsonl`, 30 s hands-off as Helena):**
>   - Confirmed `s1200` = **Rail Yard** (not Mining the Depths).
>   - Helena spawned at `(-828.4, 400.1, 3514.8)` with `900 HP` (6 blocks × `150`). Only **2 hits** landed in 30 s while motionless: hit 1 at `t = 7.69 s` (`900 → 788`, `-112 HP` = `-12.4%`, `action 578`, `l0_mot = 0x606`), HP regenerated `788 → 900` starting at `t = 12.74 s` (`5.0 s` delay, `+15 HP/s`), hit 2 at `t = 23.83 s` (**16.1 s** after hit 1!).
> - **Applied to `re6_archive` (`src/enemy_ai.rs`, `examples/play.rs`):**
>   - Added `AttackRights::global_cd` (`on_player_hit()`: clears active attack tokens and enforces `5.5 s` Standard / `4.5 s` No Mercy post-hit grace), raised per-enemy post-attack cooldown to `3.2..4.6 s` and initial spawn `attack_cd` to `2.0..3.6 s`.
>   - Scaled J'avo hit damage to match `-112/900` (`Brawler = 16`, `Skirmisher = 19`, `Heavy = 24`, `RangedFire = 10` on `play.rs`'s `150 HP` scale).
>   - Added native RE6 **block HP regeneration** in `tick_round` (`Player::hp_regen_delay = 5.0 s`, `+2.5 HP/s` up to the current 25-HP block ceiling).
> - **Fixed `enemy_s1200` trace hook (`scripts/sweeps.py`):** `0x0066D080` (`vt+0x0c`) didn't fire; updated to verified `0x006C9090` (`uEm1000::move` at `vt+0x14`) so a follow-up trace captures every live `uEm1000`'s exact motion IDs and weapon transforms.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1 NO_MERCY=1`, 15 s):** First hit at `+7.5 s` (`150 → 140`), block regen active (`140 → 142`, `126 → 128`), Helena still at `109/150 HP` after 15 s motionless.

> **▶ 2026-12-24 (pass 8) — MILESTONE 1 REFINEMENT: NATIVE `bone 10` WEAPON MOUNT (`gkama`/`ghga` BANK MATCHING), FULL-BODY ENEMY HITBOXES, FORWARD SWING CONE + LOS DAMAGE, AND RE6 NO MERCY PACING (`gunfire.rs`, `enemy_ai.rs`, `play.rs`). 7/7 `enemy_ai`, 123/123 `play`.**
> - **Native weapon holding (`examples/play.rs`):** Confirmed `em1000.mod` `bone 10` (`remap_id 9`) is identical to `pl0100.mod` `bone 9` (`Transform::IDENTITY`). Removed guessed Y rotations and matched every `EnemyWeaponClass::MeleeBlade` (`wp1205/1206/1208/1212`) to `em1000_gkama.lmt` (which natively animates `bone 9` for ±Z blades/rods) and `Firearm`/`Unarmed` to `em1000_ghga.lmt` (which natively animates `bone 9` for +X firearms). Fixed `gkama` `attack2` to clip `22` (charging slash) and added `events0` `0xc00` (`gkama` 28 f37..42) alongside `0x4` (`ghga` 88/90).
> - **Full-body bone hitboxes (`examples/play_fx/gunfire.rs`):** Replaced the 3 disconnected spheres (which left a dead zone across stomach/hips/arms) with 9 bone-anchored spheres covering Head (`joints[4] + Y*9` r=16, prioritized within 12 cm of torso), UpperTorso (`joints[3]` r=23), LowerTorso/Pelvis (`joints[0]` r=23), L/R Arms (`joints[7]/joints[13]` r=13), L/R Thighs (`joints[19]/joints[23]` r=16), and L/R Shins (`joints[20]/joints[24]` r=14).
> - **Fair player damage checks (`examples/play.rs`):** Replaced 360° melee damage circle with a forward swing cone (`fwd.dot(to_player) >= 0.45`, `±63°`) + wall line-of-sight check (`collision.0.wall`), added sprint/action dodge check on `RangedFire`, and raised post-attack cooldowns (`1.85..2.65 s` melee, `2.40..3.40 s` ranged).
> - **RE6 No Mercy pacing (`src/enemy_ai.rs`):** Lowered opening wave (`Standard`: `4`, `NoMercy`: `8` ramping smoothly to `10..20` at `0.85..1.25 s` cadence, `min_spawn_dist = 850 cm`), lowered opening `AttackRights` (`Standard`: `1→2→3→4`, `NoMercy`: `2→3→4`), and raised sprint thresholds (`820..1350 cm`) so J'avo walk menacingly, taunt, and encircle instead of all 20 sprinting nonstop.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1 NO_MERCY=1`, `/tmp/t_s1200_nomercy_paced.png`):** 8 initial → 12 active over 8 s, Helena still at `105/150 HP` while motionless, native weapon grips & menacing walk/taunt pacing around the crates.

> **▶ 2026-12-24 (pass 7) — MILESTONE 1 COMPLETE (`s1200` GOLD BASELINE: WEAPON ORIENTATION/GRIP, MELEE VS RANGED AI, DATA-DRIVEN `EnemyFamilySpec` REGISTRY). 7/7 `enemy_ai`, 123/123 `play`.**
> - **Weapon orientation & closed right-hand grip (`examples/play.rs`):**
>   - `enemy_weapon_spec` aligns each J'avo weapon's blade/barrel forward along `+Z` in `joints[10]` (`remap_id 9`) socket space (`wp1208` Kama rotated `180° Y`, `wp1210` Assault Rifle & `wp1215` Handgun rotated `-90° Y`, `wp1205/1206/1212` identity) and switches `JavoAppearance` right hand from open palm (`part 28`) to closed weapon-grip (`part 30`) whenever armed.
> - **Melee vs Ranged enemy combat (`src/enemy_ai.rs`, `examples/play.rs`):**
>   - Added `EnemyWeaponClass` (`Unarmed`, `MeleeBlade`, `Firearm`) and `AiIntent::RangedFire` / `EnemyAction::RangedFire`.
>   - `MeleeBlade` J'avo get extended melee reach (`178/198 cm` AI, `190 cm` hit check) matching their 75–100 cm blades/rods; `Firearm` J'avo (`wp1210`/`wp1215`) stop at `380..1500 cm` when holding an `AttackRights` token, telegraph `0.50 s`, fire a line-of-sight wall-checked shot (`15` HP), and seamlessly fall back to melee if rushed `< 260 cm`.
> - **Data-driven `EnemyFamilySpec` registry (`examples/play.rs`):**
>   - Decoupled `setup` and `spawn_enemy_entity` from hardcoded `uEm1000` paths/banks/sockets into `EnemyFamilySpec` (`model_rel`, `mot_dir_rel`, `primary_lmt`, `damage_lmt`, `alt_lmt`, `weapon_socket_joint`, `uses_javo_parts`). Unregistered families (such as `s1202`'s `uEm5xxx` zombies) log a single clean warning per family instead of spamming per placement.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1`, `/tmp/t_s1200_m1.png`):** `7/7` `enemy_ai`, `123/123` `play`, clean forward-aligned blades & closed grips on `s1200`. Ready for Milestone 2 (stage/enemy audit script + `s1202` shader audit).

> **▶ 2026-12-24 (pass 6) — J'AVO 3D WEAPONS (`uWp1205/1206/1208/1210/1212/1215`), TAUNT BEHAVIOR, AND STAGE-AWARE AI PROFILES (`enemy_ai.rs`, `play.rs`). 6/6 `enemy_ai`, 123/123 `play`.**
> - **J'avo 3D weapons (`extracted_assets/uWp1205..1215`, `play.rs`):**
>   - Unpacked `uWp1205` (Stun Rod), `uWp1206` (Cleaver/Machete), `uWp1208` (Kama), `uWp1210` (Assault Rifle), `uWp1212` (Combat Blade), and `uWp1215` (Handgun) from `../nativePC/arc/DX9/` via `tools/python/unpack_arc.py`.
>   - `load_enemy_weapon_meshes` loads LOD0 weapon meshes once in `setup` and attaches each J'avo's `mWeaponId`-matched weapon directly onto `joints[10]` (`remap_id 9` right-hand weapon socket) with `EnemyPart(enemy)` cleanup.
> - **Taunt / threaten behavior (`enemy_ai.rs`, `play.rs`):**
>   - Added `AiIntent::Taunt` / `EnemyAction::Taunt` wired to native `em1000_ghga.lmt` clip `24` (`131 f`, in-place taunt) and `em1000_gkama.lmt` clip `24` (weapon brandish, capped at `130 f`), plus fixed `gkama` `attack2` from `30` (180° turn) to `14` (`158 f` forward slash).
>   - Non-attackers periodically taunt when pausing in the stalking ring or closing into mid-range (`taunt_cd` staggered per enemy + stage profile), facing the player steadily while roaring/brandishing.
> - **Stage-aware AI (`StageAiProfile` in `enemy_ai.rs`):**
>   - Added per-stage profiles: `s1200` (tight subway corridors, `ring_scale = 0.92`, `taunt_cd = 5.2 s`), `s1201` (Steel Beast open walkways, `ring_scale = 1.15`, `sight = 2450 cm`), `s1202` (Urban Chaos wide street encirclement, `ring_scale = 1.10`, `taunt_cd = 4.8 s`, `aggro = 1.08`).
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1`, `/tmp/t_s1200_weapons_taunt.png`):** All 6 weapon models loaded, visible in J'avo right hands, with multiple J'avo entering `Taunt` mid-corridor and in the stalking ring while attackers engage.

> **▶ 2026-12-24 (pass 5) — J'AVO MODEL VARIETY, NATIVE `mWeaponId` ARCHETYPES (`ghga` + `gkama`), AND REFINED AI SPACING/PACING (`game_mode.rs`, `enemy_ai.rs`, `play.rs`). 5/5 `enemy_ai`, 7/7 `game_mode`, 123/123 `play`.**
> - **Fixed J'avo model stacking & added authentic outfit variety (`examples/play.rs`):**
>   - `StagePropAsset::parts` now preserves `meta.id` (`part_id`) instead of spawning all 119 LOD0 primitives of `em1000.mod` simultaneously (which previously stacked all 4 masks, both heads, 26 hand-shape parts, insect carapace `120..=124`, burnt corpse `126..=130`, shadow proxies `131..=135`, gore chunks `195..=196`, and every shirt/vest/pants layer on every J'avo).
>   - Added `JavoAppearance` selecting clean, mutually exclusive parts per J'avo: 1 head (`151`/`152`), 1 mask (`80..=83`) or unmasked, 1 top (`T-shirt 200..202`, `Tank 208..209`, `Button shirt 205`, or `Tactical jacket 206`), optional army vest (`210`) / gun belt (`227..=230`) / arm guard (`225`), 1 pants (`Chinos 241..242` or `Army cargo 245/246/249`), boots (`250..251`), and single hand pair (`28..29`), reducing 6 J'avo from `714` to `258` clean mesh parts.
> - **Native `cSetInfoEm1000` spawn types & motion banks (`src/game_mode.rs`, `src/enemy_ai.rs`, `examples/play.rs`):**
>   - Parsed `mWeaponId` (`0x70100`, `0x70150`, `0x70151`, `0x70152`, `0x70154`, `0x70156`) and `mMontageNo` from `s1200_em*.lot` into `MercenariesEnemy` / `WaveSpawnEntry`.
>   - Mapped `mWeaponId` + `mLife` to 3 `EnemyArchetype` tiers (`Brawler`, `Skirmisher`, `Heavy`) with distinct outfit bias, poise thresholds (`480/550/760`), damage (`25/30/40`), score (`250/300/400`), and `em1000_gkama.lmt` combat/locomotion bank for `0x70156` J'avo alongside `em1000_ghga.lmt`.
> - **AI spacing & pacing polish (`src/enemy_ai.rs`, `examples/play.rs`):**
>   - Widened separation (`ENEMY_SEP_DIST: 75 → 115 cm`) and non-attacker stalking rings (`200..420 cm` by archetype) with radially centered flank orbits, added per-enemy `speed_scale` (`0.83..1.08`) so packs don't move in lockstep, and added pivot-before-stride (`cos(yaw_err).clamp(0.15, 1.0)`) to eliminate sideways skating during sharp turns.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1`, `/tmp/t_s1200_variety.png`):** Distinct masked/tactical/T-shirt/tank-top/chinos/camo J'avo converging cleanly with zero overlapping parts or hand blobs.

> **▶ 2026-12-24 (pass 4) — FIXED "ONLY 1 ENEMY" ON `s1200` (MULTI-FLOOR NAVMESH + STAIR/LEDGE DROP-OFF TRAVERSAL + NATIVE `EmSet1200.fsm` `stock_group` WAVES + MERCENARIES NO MERCY). 5/5 `enemy_ai`, 7/7 `game_mode`, 1/1 `nav`, 123/123 `play`.**
> - **Why only 1 enemy previously reached Helena (`CHAR_ID=1`, `(-828, 400, 3515)`):**
>   1. All 18 `s1200_em*.lot` sets have `0` spawns on `y = 400` inside `650..2800 cm` of Helena — enemies spawn on `y = 100..285` (lower tracks) or `y = 750..1300` (upper street/overpass) and must climb stairs or drop off overpass ledges to reach `y = 400`.
>   2. `NavMesh::find_path` (`src/nav.rs`) had `MAX_EXPAND = 1024` on `s1200.nav`'s `3274` polygons, truncating multi-floor routes. Raised to `n.max(4096)`, added `find_path_checked` / `path_distance`, and penalized upward vertical ledge climbs (`8×` cost when `dy > 100 && dy > d_xz * 1.1`) so A* routes *up* via real stairs while freely dropping *down* ledges.
>   3. `animate_enemies` (`examples/play.rs`) used a flat horizontal `slide_sphere(..., p.y + 40, r = 30)` that snagged on stair risers and got blocked by `PLAYER_FILTER`'s edge-barrier at `y = 1100 -> 400` drop-down ledges. Upgraded to `player_move`'s native `cPosAdjust` `PLAYER_SPHERE_RADIUS = 40 cm` swept-sphere stair mover + smooth `800 cm/s` drop-off ledge traversal when the next nav waypoints drop `> 100 cm`.
> - **Native `EmSet1200.fsm` `stock_group` waves + Mercenaries No Mercy (`src/game_mode.rs`, `src/enemy_ai.rs`, `examples/play.rs`):**
>   - Added `MercenariesEnemy::set_index` (`emNN`) and `MercenariesStage::wave_stages()` parsing `EmSet*.fsm` `EnemyAdd` stages (`min_enemy_count`, `add_enemy_count`, `wait_timer`, `stock_group` bitmask: `4 → 6 → 7 → 8 → 9` active).
>   - `WaveDirector::with_stages` filters by `stock_group` (merging `set_mask` on dedup, widening if a character starts far from `em00`) and scores spawns by real `NavMesh::path_distance` instead of raw XZ across floors.
>   - Added `MercenariesMode::Standard` (default, native `EmSet*.fsm` counts) vs `MercenariesMode::NoMercy` (`NO_MERCY=1`, 14 initial → 16..24 concurrent active enemies, `0.35 s` cadence, `AttackRights +1`). Note: `s1210Soft` is not extracted, so No Mercy scales the same stage `.lot` pool.
> - **Verified headless (`xvfb-run -a`, `CHAR_ID=1`, `ENEMY_TRACE=1`):**
>   - Standard (`/tmp/t_s1200_std.png`): **6/6** initial J'avo drop from `y=1100` and converge on Helena within 10 s (`d = 138..326 cm`, 5 visible in frame).
>   - No Mercy (`NO_MERCY=1`, `/tmp/t_s1200_nomercy.png`): **14 initial → 20 active** enemies climbing stairs (`y=100 → 400`), descending stairs (`y=600 → 474 → 400`), and dropping from overpasses (`y=1100 → 400`).

> **▶ 2026-12-24 (pass 3) — MERCENARIES WAVE SPAWNING & TACTICAL ENEMY AI OVERHAUL (`enemy_ai.rs`, `play.rs`). 4/4 `enemy_ai`, 123/123 `play`.**
> - **Mercenaries wave spawning (`WaveDirector` in `src/enemy_ai.rs`, `play.rs`):**
>   - Deduplicated stacked `.lot` placements (`< 100 cm`), reducing `s1200`'s 152 pool to **85 unique** spawn points so `WaveDirector` no longer stacks 7 enemies in one clump.
>   - Added `WaveDirector::pick_spawn` with `280 cm` live-enemy separation, 14 s / `450 cm` recent-spawn cooldowns, central-FOV close-range pop-in penalty (`fwd_dot > 0.78 && d < 1200 cm`), angular diversity across corridors, and floor-snap + player-facing orientation.
>   - Seeded an initial spread of **5 active (`aware = true`)** J'avo across distinct zones at startup (`waves_enabled = true`) and spawned all Mercenaries reinforcements `aware = true` (immediately hunting via navmesh instead of standing frozen until proximity).
> - **Tactical `EnemyAi` refinements (`src/enemy_ai.rs`, `play.rs`):**
>   - Replaced sideways idle ice-skating (`AiIntent::Idle` + `strafe_xz`) inside the combat ring with alternating **walking flank arcs** (`AiIntent::Walk` along `yaw_to_player ± 1.15 rad`) and brief menacing stance pauses.
>   - Added obstacle stuck-detection (`0.65 s`, `< 22 cm` displacement → forced navmesh repath + `0.55 s` tangential unstick steer), `2.8 s` stale `AttackRights` token timeout so blocked attackers hand off to closer allies, gunshot noise alerting (`2600 cm` radius for non-wave modes), lunge reach (`175 cm` on `Attack2`), and per-enemy staggered attack cooldowns (`1.15..1.79 s`).
>   - Verified headless on `s1200` (`/tmp/t_merc_waves.png`: 5 initial + reinforcements closing in from across the subway platform).

> **▶ 2026-12-24 (pass 2) — WALKING RELOAD ARMS FIXED + DYNAMIC FINGER GRIP OFF BY DEFAULT (NATIVE `FUN_00a66f10` HAND-SHAPE PARTS FOR ALL WEAPONS) + BEHIND HYDRA `aim_begin` FIX. 123/123 `play`.**
> - **Walking-toward-camera reload arms (`play.rs` `animate_player`):** `RELOAD_CLIP` (`213`) on handguns (`1011`, etc.) authors `limb_attach` tracks `252`/`253` (`w = 0.93` on both hands) in standing model-root space. Applying `apply_limb_attach` over a forward-leaning walking/running lower body yanked both wrists up near the head and twisted the left arm straight through the chest. `is_hand_free_upper(p)` (`RELOAD_CLIP`, `RELOAD_CLIP_PRONE`, `SWAP_CLIP`) now returns `[None, None]` so reload/swap rides the moving torso in pure FK. Verified headless (`/tmp/t_rel_fixed_1011.png`).
> - **Dynamic finger grip OFF by default → real native RE6 hand shapes (`play.rs`, `BH6.exe` `FUN_00a66f10` / `FUN_00a66dc0`):**
>   - `Tuning::grip_enabled` now defaults to **`false`** (`GRIP_IK=1` or F7 `"Dynamic hand grip"` trainer toggle re-enables the procedural `src/grip.rs` solver + `SupportGrip` anchor IK; code retained intact, not deleted).
>   - Native pre-posed body hand-shape mesh switching (`HAND_SHAPE_PART` parts `30..69`, hiding `pl0x01`/`pl0x02` for shapes `1..=21` and showing finger-boned hands for shape `0`) now runs for **all weapons and unarmed** whenever `!tuning.grip_enabled` (not just `GRIP_IK_OFF`). Track `250` (`HAND_SHAPE_TRACK`) and direct finger keys now sample in native layer priority (`weapon default → L0 → L0 upper overlay → L2/L4 pl.upper`), resolving `-1` to weapon default (`DAT_0176ca68/0x176ca6c`). Verified headless on Picador (`1011`, `/tmp/t_native_hand_1011.png`) and Grenade Launcher (`1080`, `/tmp/t_native_hand_1080.png`).
> - **Hydra left-hand swap & native `uCnsLimbIK` offset (`BH6.exe` `FUN_00a73bb0` → `FUN_00648090` → `FUN_0063dd80`, `equipment.rs`, `play.rs`):** Located the exact native exe offset that previously caused Hydra (`1022`) to differ from Grenade Launcher (`1080`) despite sharing `ArA`: `FUN_00a73bb0` reads `FUN_014c0fe0` row `+0x120` (male) / `+0x130` (female) into `player+0x3e90` (`uCnsLimbIK_left+0x130`) and `(-x, y, z)` into `player+0x3cb0` (`uCnsLimbIK_right+0x130`), and `FUN_0063dd80` shifts the wrist target in its own local frame (`wrist_mat.transform_point3(offset * ramp)` with the 15-frame ramp `+0x144 * 1/15`). Hydra row 6 (`0x106`): male `[3.10, 4.90, 0.23]`, female `[2.80, 4.60, 0.17]` cm; all other Mercenaries weapons (`1010/1011/1012/1020/1021/1030/1031/1080`) are `[0, 0, 0]`. Replaced the legacy hardcoded `NATIVE_SUPPORT_HOLDS` j9-snap with `equipment::native_limb_ik_offset`, active during `SWAP_CLIP` (`215`) as well as idle/walk/run so swapping to Hydra lands straight on `rel (-36.3, -6.8, +1.0)` during `ArA 215` with zero post-swap inching.
> - **Behind Hydra Quick-Shot `aim_begin` fix (`play.rs`):** Changed `aim_begin` (`33`, priority `10`) from `InterruptPolicy::Never` to `InterruptPolicy::HigherPriority` so Quick-Shot (`priority: 50`) immediately interrupts `aim_begin` on frame 1 (matching `hydra_back` trace `33` f1.62 → `50`), saved `Player::pre_aim_yaw` before `aim_begin` snaps yaw so `rel_yaw` evaluates against real pre-aim facing (`< 300 cm` behind → `ShB 226` `0x1e2`), and set `>= 300 cm` behind Hydra `ShB 204` (`0x1cc`) to `init_yaw = target_yaw` with `turn_root_motion = false`. Verified headless (`ShB 226` f40→f41 → `ShB 230` → 180° free steering).

> **▶ 2026-12-24 — FIXED FORWARD-ONLY MOVEMENT LOCK AFTER QUICK-SHOT (`BH6.exe` `FUN_00dc4350` / `FUN_00dbdba0` / `FUN_00da5f70` / `FUN_00a68e30` / `FUN_00da9720`). 123/123 `play`.**
> - **Root causes (verified against `BH6.exe` via PyGhidra MCP + `/tmp/re6-play.log`):**
>   1. **Stuck `quick_shot_shot_pending` / `quick_shot_yaw` / `quick_shot_target`:** `combat_input` mutated `pl.yaw`, `quick_shot_yaw`, `quick_shot_target`, and `quick_shot_shot_pending = true` *before* `action_manager` accepted the request; if rejected (low stamina, active reload, body action) or interrupted by an enemy hit (`663`) before shot release, `tick_combat_state` skipped cleanup (`if !quick_shot_shot_pending`), leaving `player_move`'s Quick-Shot homing (`FUN_00dbdba0`) running *outside* Quick-Shot and yanking `pl.yaw` back to the stale target every frame forever. Fixed by staging `(target_pos, target_yaw, init_yaw)` in `Player::quick_shot_staged` (kept alive via `PlayerAction::pending_action()` while queued, consumed only when Quick-Shot starts), gating homing/camera sling strictly on active Quick-Shot (`in_quick_shot`), and unconditionally calling `clear_quick_shot_state` on exit/interruption (matching `FUN_00da5f70`).
>   2. **Leaked `turn_root_motion` / `turn_root_motion_heading`:** `release_body_action`, `start_walk_to_wait`, `action_manager` action starts, and `animate_enemies` damage interrupts (`663`/`688`/`691`) did not clear `turn_root_motion` / `turn_root_motion_heading`, leaving `player_move`'s steering gate (`!pl.turn_root_motion`) suppressed after turn Quick-Shots (`45..=51`) or get-ups. Fixed on all exit/start paths plus a `FUN_00a68e30`-matching guard in `player_move` so free locomotion outside `WALK_TURN_START` (`0xa`) / `RUN_TURN_START` (`0xc`) never suppresses steering.
>   3. **Bonus fixes (`play.rs`):** Added `ActionId(663)` (`cPlAction_pl_act_dmg_contact_wait`, `FUN_00da9720` / `FUN_00dcf600`) to `body_action_step` so hit-reacts play to completion instead of instant-releasing on frame 1; switched corpse part cleanup in `animate_enemies` to `try_despawn()` to stop Bevy 0.16 child double-despawn warnings.
> - **Verified:** `123/123` `play` release tests (new `quick_shot_and_damage_wait_release_cleanly_to_free_steering`), plus headless `xvfb-run -a` behind-Hydra Quick-Shot (`ShB 204` → `ShB 216`) + `AUTOWALK=a` + `YAW_TRACE=1` proving 180° Quick-Shot turn/hit (`8.38° → -171.62°`) followed immediately by smooth 90° lateral steering (`-171.62° → -81.62°`, `turn=false`).

> **▶ 2026-12-24 — LIVE `dying_qs` TRACE APPLIED: HYDRA BEHIND QUICK-SHOT + NATIVE CAMERA ENTRIES + REAL `DmA` DYING→DEATH→CONTINUE? BACKBONE. 122/122 `play`.**
> - **Live trace `dying_qs` (`2,515` records, Helena `s1200`):**
>   - **Hydra Quick-Shot (`ShB`):** forward `0x1c8` (`456`, `entry 93`) → `0x1d4` (`468`, `blend=0.0`, `entry 4`); side `0x1cc` (`460`) → `0x1d8` (`472`, `blend=0.0`); behind/turnaround **`0x1e0`/`0x1e2`** (`480`/`482`, `entry 88`/`86`) → **`0x1e4`/`0x1e6`** (`484`/`486`, `blend=0.0`, `entry 4`). Removed fake `follow_camera` Quick-Shot offset so native `CameraList` entries `93/88/87/86/4` render cleanly; kept pure yaw/pitch sling.
>   - **Dying → Death → Continue? (`DmA` bank slot 6 loaded onto `Player::damage_bank`):** lethal hit (`hp <= 1`) enters locked Dying (`ActionId(688)`), playing native **`0x650`** (`DmA 80`, `entry 24`) → **`0x652`** (`DmA 82`, 413 f loop). Player cannot stand up manually, can fire weapon from the ground while bleedout ticks down (surviving → self-revive `GET_UP` `449` in critical state), and taking another hit while downed triggers Death (`ActionId(691)`, **`DmA 0x68e`**, `entry 27`) + **`YOU DIED / Continue? [Enter/Space/Pad A: YES (Restart) | Esc/Pad B: NO (Quit)]`** (`GameOverOverlay` / `game_over_ui`). Verified headless (`/tmp/t1_hydra_native_cam-135.png`, `/tmp/t1_dying_end.png`, `/tmp/t1_dying_end-1180.png`).
> - **From-behind Quick-Shot (`FUN_00dc3a20` + live trace) & Death time-freeze (`play.rs`):**
>   - Pre-orients actor yaw by the inverse of turn-clip root rotation (`target_yaw ± π/2` or `+ π`) so `turn_root_motion` lands squarely on target without double-rotating; latches `cam_refresh_target` ONLY when `events0` bit 22 (`FUN_00616170`) opens (holding camera during spin, then whipping 180° around).
>   - Implemented Hydra `0x106` native `< 300 cm` distance split (`FUN_00dc3a20`: `< 300 cm` combo 0 → `0x1e0`/`0x1e2` close standing/behind; `>= 300 cm` → `0x1c8`/`0x1cc` kneeling), plus recovery reset (`ACTION_MOTION_END`/`prev_ev`) and `events0` bit-31 early movement cancel.
>   - Implemented authentic `YOU ARE DEAD / CONTINUE ? YES / NO` overlay (`docs/reference/`), delayed `1.1 s` for `DmA 0x68e` collapse, full input lockout while dead, Mercenaries clock freeze (`tick_round`), enemy slow-mo (`0.35×`) → full world freeze (`enemy_chase`/`animate_enemies`), and `-4.0 s` dying recovery boost per kill while downed.
> - **Trace tooling (`scripts/run_trace.sh`, `scripts/sweeps.py`):** Added `dying_qs` profile; `run_trace.sh` now defaults `WINEPREFIX` to `/home/montel/Games/Heroic/Prefixes/Resident Evil 6` and sets `SDL_GAMECONTROLLERCONFIG` for Hyperkin Competitor (`2e24:1124`).

> **▶ 2026-12-23 late night — TIER 1 COMBAT COMPLETE (PLAYER HIT REACTIONS + MELEE HITS + QUICK-SHOTS + SLIDE-SHOOTING). 122/122 `play`.**
> - **Player damage reactions & i-frames (`play.rs`, `BH6.exe` `FUN_00da9720`):** Bound `cPlAction_pl_act_dmg_contact_wait` (`ActionId(663)`) to native `BhA 226/227` (front hit, variant 0) and `BhA 228/229` (back hit when `|rel_angle| > pi/2`, variant 1). Enemy attacks now knock the player back via `wall_slide_delta`, grant `0.85 s` post-hit i-frames (`Player::invuln_timer`; slides/dives grant `0.35 s`), and trigger `ActionId(663)` when `hp > 1` (reserving `dying` `688` for `hp <= 1`). Verified headless (`/tmp/t1_hit_react-175.png`, `-215.png`).
> - **Melee hit detection + stagger/knockdown (`play.rs`, `gunfire.rs`):** Active swing window on `pl.melee_actions` (`381`/`382` Leon, `373`/`376` Helena, `391` exhausted) traces enemies within `165/190 cm` forward arc, deals `180/280` dmg + `180/350` poise + `25/55 cm` `wall_slide_delta` knockback, triggers `DmgBody` / `Knockdown` / `Death` (`+5.0 s` Mercenaries melee kill time bonus), and plays flesh impact + J'avo pain SE via `Player::melee_hits`. Verified headless (`/tmp/t1_melee-165.png`, `melee hit! dmg=180 hp=520`).
> - **Quick-Shots (`45–51`) full-body pairing, Hydra `ShB`, & camera sling (`play.rs`, `gunfire.rs`, `BH6.exe` `FUN_00dc3a20` / `FUN_00dc4350` / `FUN_00616170`):**
>   - Bound `45–51` as full-body paired `ActionAnimation::BodyMotion` (not upper-only `UpperClip`) so lower-body footwork/turns, root motion (`turn_root_motion` for turn variants), and layer-0 LMT events run natively without locomotion fighting the torso.
>   - Added native `dir_code` (`0` front / `1` left / `2` right / `3` back) from `wrapped_look_angle(target_yaw - pl.yaw)` with smooth pre-shot yaw alignment.
>   - Added **Hydra (`1022`) `ShB` Quick-Shot table** (`DAT_0178e028`: `456/458/460/464/466` = `ShB 200/202/204/208/210`), exact LMT `events0`-driven shot release (rising edge of bits `30/24/23`), Hydra skip-reload recovery (`DAT_0178e210` on `events0` bit 29: `200→468`, `202→470`, `204→472`, `206→474`, `208→476`; auto-reloads inside flourish when empty), and combo-chain window (`events0` bit 17).
>   - Added dynamic **Quick-Shot camera sling** (`FUN_00616170` on `events0` bit 22): brisk target yaw/pitch whip-pan (`keep = 0.74`) + tight over-the-shoulder offset & `+6.5°` FOV punch (`Player::quick_shot_cam_sling`), easing back to normal as bit 22 clears. Verified headless on Helena + Hydra (`/tmp/t1_hydra_qs.png`, `-115.png`, `-155.png`: `ShB 200` kneel-shot at f51/189 → `ShB 212` skip-reload recovery).
> - **Seamless `dying` (`688`) fall & self-revive (`play.rs`):** `dying` enters via `BhA 192 → BhA 164/165` (with native LMT collection-2 camera lowering) and self-revive exits via `GET_UP` (`449`, `BhA 198/199`, `1.2 s` i-frames).
> - **Slide-shooting (`416`) & slide-reload (`417`, `play.rs`):** During slide/forward-dive (`411`/`413`, `cursor >= 10.0`), pressing Fire fires `start_weapon_fire` mid-slide and pressing Reload triggers upper-body reload (`RELOAD_CLIP`).

> **▶ 2026-12-23 night — GUNFIRE AUDIO/COMBAT + WALKING RELOAD ARMS + CONTROLLER→MOUSE PRONE + RECOIL TABLE (`BH6.exe`). 122/122 `play`.**
> - **Gunfire audio & combat (`play_fx/gunfire.rs`, `src/sound.rs`):**
>   - `uWpGun` vtable `+0x1b4` (`FUN_00ccc870` → `FUN_00ccb860(1, owner)` → `FUN_005367d0(1, player_idx, 10)`): P1 plays **`req 1`** (shaped by `rSoundGunTool`), P2 `req 11` (+100 cents), P3 `req 21` (-100 cents), NPC `req 51`. Replaced broken `req 0`/`req 10` stacking with `req 1` + subtle ±12-cent variation.
>   - Replaced broken undamped mono reverb + non-unitary allpass in `sound.rs` with stereo damped Freeverb (`reverb_stereo`, 18 ms pre-delay, LP `damp = 0.48`, `+23`-sample R spread, unitary Schroeder allpass `g = 0.5`) and `tanh` `soft_limit`.
>   - Wired enemy bullet-flesh hit SE (`snd_em1000_body.srq` reqs `50/62/64/66`, `72/75`), J'avo pain/death vocals (`snd_em1000_10.srq` `500..504`), weapon reload SE (`snd_wpNNNN.srq` `100..101`), `rAttackParam` damages, `uWpShotGun::shoot` (`FUN_00cd7af0`) 7-pellet spread + 250 cm `ATTACK_BLOW` knockdown, GL `1080` 320 cm AoE, bone-anchored multi-zone hitboxes (`joints[4]` head 2×, `joints[2]` torso 1×, legs 0.85× + 1.5× poise), smooth `enemy.set_action` crossfade, and `wall_slide_delta` knockback.
> - **Walking reload arms bug (`play.rs`, `animate_player` `layer2`):** `RELOAD_CLIP` (`0xd5`), `RELOAD_CLIP_PRONE` (`0xb9`), and `SWAP_CLIP` (`0xd7`) own both arms; previously `layer2` inherited Layer 0's walking `limb[1]` hand-attach target whenever reload had no track-253 attach, yanking Helena's left arm back to the walking grip. Fixed via `is_hand_free_upper(p)`. Verified headless walking+reloading with Picador (`1011`) and Hydra (`1022`) (`/tmp/helena_rel_1011_fixed-*.png`, `/tmp/helena_rel_1022_fixed-*.png`).
> - **Controller → mouse instant-prone bug (`play.rs`):** Promoted `ActiveInputSource { source, just_switched }` to a `Resource`; `combat_input` now ignores gamepad triggers when `KeyboardMouse` is active, and `sprint_pressed` / `interact_pressed` / `slide_entry` are suppressed on `just_switched` frames so a resting/drifting controller trigger can't trigger `evade_dive_request` / `slide_entry` on switch.
> - **Weapon recoil & sway table (`BH6.exe` `FUN_014c0fe0` / `DAT_0180d0b0` + `FUN_00abaa40` + `FUN_00cc6d30`):** Populated all 9 weapon rows in `shot_heat` (`play.rs`) and `sway_angle` (`gunfire.rs`): `1010` `(0.5, 4f, 1.1°)`, `1011` `(0.4, 8f, 1.0°)`, `1012` `(0.4, 6f, 1.1°)`, `1020` `(0.9, 20f, 1.7°)`, `1021` `(0.8, 18f, 1.5°)`, `1022` Hydra `(1.5, 10f, 1.9°)`, `1030` `(1.3, 9f, 1.1°)`, `1031` `(1.4, 10f, 1.0°)`, `1080` `(1.15, 12f)`. Verified Hydra shot-1 camera pitch kick (`1.79° → 4.18°`) via headless `CAM_TRACE=1`.

> **▶ 2026-12-23 late night — STAGE INTERACTABLES: GETTING-OVER ON WALL-ADJACENT BOXES FIXED FROM `BH6.exe`. 120/120 `play`.**
> - **Root causes verified in `BH6.exe` (PyGhidra MCP):**
>   1. `cPlAction_pl_act_dash_to_getting_over` init (`FUN_00dc8bf0`, rows 77/78) places the actor at `wall_probe.place - 80 * into` (`+0x4eb0` via `FUN_00a4a5a0`, `FUN_00638a60`) before clip `0x14c`/`0x130` runs. When approaching a crate near a wall corner (`s1200` box 1 at `(-690, 400, 3160)`), `FUN_00a55380` shifts `wall_probe.place` 40 cm away from the wall edge where only one ±40 cm side ray agrees. `play.rs` computed `WallProbe::place` as `#[allow(dead_code)]` and never used it, so Helena vaulted straight into the corner wall, stopped over the crate top, and landed standing on top of the box (`y = 494.4`).
>   2. `GETTING_OVER_TO_DASH` (179) probed landing height with `ground_within(..., radius=30)` instead of centre-column `ground(...)`, so the rear 30 cm footprint caught the crate top lip (`y = 500`) during descent.
>   3. `FUN_00ac8a70` registers 77/78 (`0x00a47020`) in the `0x203` A-prompt group; `play.rs` only gated on `sprint_pressed` (Shift/pad A), ignoring keyboard `E`/`Space` (`interact_pressed`).
>   4. Native Action 63 climb-up (`0x00a46c90`) requires `flags & 0x200`; `surface_delta_at_reach` now rejects waist-height `0x8000` low-cover faces lacking `0x200`.
> - **Implemented (`re6_archive/examples/play.rs`):** `getting_over_start_offset`, `pl.traversal_align` applied before `wall_slide_delta` on `getting_over`, centre-column `ground` landing in `GETTING_OVER_TO_DASH`, `interact_pressed || sprint_pressed` for A-prompt getting-over, and low-cover guard in `surface_delta_at_reach`. Verified headless on `s1200` `box1_rev` (before: stranded at `y = 494.4`; after: cleanly lands on floor at `(-510.6, 400.0, 3334.5)` with both Shift and E/Space). Regression test `getting_over_placement_shifts_away_from_wall_corner_and_blocks_low_cover_climb`.

> **▶ 2026-12-23 late evening (pass 2) — PLAYER ANIMATION POLISH + NAVMESH/AI/WAVES COMPLETE. 119/119 `play`, 4/4 `enemy_ai`, 1/1 `nav`, 7/7 `game_mode`.**
> - **Player animation polish (`re6_archive/examples/play.rs`):**
>   - Fixed weapon-swap entry/exit snaps: `weapon_input` now captures old `pl.cur` into `upper_prev` *before* `pl.switch(next, 30.0)` installs the new weapon stance (`SWAP_ENTRY_BLEND_FRAMES = 8.0`, removing the 120°–132.5° 1-frame snap); `SWAP_CLIP` (`215`) fades out with a 20% lead (up to 10 f) over `UPPER_RETURN_BLEND_FRAMES = 24.0` (cutting `SWAP_HG` exit from 68° in 3 f to max 15.9°); prone swap entry/exit (`435`) blended over `6.0`/`16.0` frames instead of `1.0`.
>   - Fixed Helena's 118.8° left-elbow snap on Picador → Hydra swap: `native_support_hold` now smoothly chases `Player.support_hold_w` (`dt * 4.5`) and `support_grip` `anchor_offset` weights continuously via `reload_upper_weight`.
>   - Fixed `dying` (`ActionId(688)`): drops smoothly into downed/lying posture (`BhA 164/165`, 15 f) instead of standing frozen upright; self-revive smoothly restores standing via `release_body_action`.
>   - Wired smooth enemy head-look tracking (`Player.head_look_dir` / `head_look_w` → `apply_head_look`): tracks nearest alive enemy within 1500 cm in front of the player when idle/moving, smoothly returning to forward during upper-body actions.
> - **Navmesh + AI + Waves (`re6_archive/src/nav.rs`, `re6_archive/src/enemy_ai.rs`):** MT Framework `NAV\0` v33 parser + A* pathfinder (`s1200.nav`: 2015 verts, 3274 tris, 9114 links), `AttackRights` token coordinator (`Attack_Control_*.fsm`), `EnemyAi` (sight/ally alert, nav pathing, combat-ring circling/backstepping, alternating `AtkKick`/`Attack2`, poise knockdown `g00 86`), and `WaveDirector` (`EmSet1200.fsm` `min_enemy_count = 7`, `wait_timer = 0.75 s`; `ENEMY_DEMO=1` opt-in when waves active).

> **▶ 2026-12-23 late evening — `uEm1000` ENEMY ANIMATIONS + COMBAT FIXED FROM `BH6.exe` GROUND TRUTH. 119/119 `play`, 7/7 `game_mode`, clean release build.**
> - **Root cause of the broken previous pass:** the previous pass took mutated-variant Bank 8/13 (`0x800/0x80e/0xdc8`) and weapon Bank 1 (`0x156`) slot numbers and blindly plugged them into Bank 0 (`em1000_g00.lmt`) and Bank 11 (`em1000_gcob.lmt`). In Bank 0 (`em1000_g00.lmt`), slot 14 (`0x00e/0x00f`) is actually `cEm1000ActDmgHead` (headshot stagger — enemies were clutching their heads while sliding toward Leon) and slot 0 is a non-looping 56 f reaction.
> - **Ground truth verified via PyGhidra MCP (`docs/GHIDRA_MAP.md` updated):** `uEm1000`'s resource list `0x1530f10` maps **Bank 0 = `em1000_g00.lmt`** (damage/knockdown/death) and **Bank 2 = `em1000_ghga.lmt`** (default unmutated locomotion/kicks). Unmutated action updates confirmed:
>   - `Idle`: `cEm1000ActWait` (`0x695190`) → `0x200/0x201` (`em1000_ghga` slot 0, 111 f `loop=0`)
>   - `Walk`: `cEm1000ActWalk` (`0x695a30`→`0x695f04`) → `0x202/0x203` (`em1000_ghga` slot 2, 67 f `loop=0`, bone-255 rm 165.4 cm, rate 0.95 from `0x1530e20`)
>   - `Run`: `cEm1000ActRun` (`0x696240`→`0x696575`) → `0x204/0x205` (`em1000_ghga` slot 4, 46 f `loop=0`, bone-255 rm 318.0 cm, rate 0.90)
>   - `Attack`: `cEm1000ActAtkKick` (`0x6a6ca0`→`0x6a6ddf`) → `0x25a/0x25b` (`em1000_ghga` slot 90, 156 f, `events0` bit 30 windup tracking f0..30, bit 2 active hit window f55..66)
>   - `DmgHead` / `DmgBody`: `0x6b1010` / `0x6b1680` → `0x00e/0x00f` (`g00` slot 14) / `0x022/0x023` (`g00` slot 34)
>   - `Death`: `DeadFaceUp` (`0x6bbc39` `g00` slot 200), `DeadFaceDown` (`0x6bc020` `g00` slot 198), `DeadKuzure` (`0x6bc560` `g00` slot 202)
>   - Native `rAttackParam` (`em1000.UNK#6E45FABB`): `em1000_S = 150`, `M = 300`, `L = 450` (1000-HP scale; scaled to 30 HP on `play.rs`'s 150-HP bar). Mercenaries score table `0x017984c0`: normal `uEm1000` = 300.
> - **Implemented in `re6_archive/examples/play.rs` & `play_fx/gunfire.rs`:** full 7-state `EnemyAction {Idle, Walk, Run, Attack, DmgHead, DmgBody, Death}`, bone-255 root-motion displacement with collision + floor snap + soft enemy-enemy separation, smooth joint crossfade blending between states, `events0`-driven attack tracking & hit window, headshot/bodyshot hit reactions, and 2.5 s corpse hold before despawn. Visually verified across frames 20/75/160/220 (`/tmp/enemy_fixed*.png`): clean sprint → walk → kick strike (`HP 150 -> 90`). Note: `uEm1000` is J'avo (`s1200` spawns `uEm1000`); classic zombies are `uEm5000`.

> **▶ 2026-12-23 evening — ENEMY ANIMATION / AI ATTEMPT: OWNER SAYS ANIMATIONS + LOGIC ARE WRONG. DO NOT TRUST; REWORK FROM GROUND TRUTH.**
> **Working tree warning:** repo already had many uncommitted edits before this attempt (never commit/push without owner approval). This attempt touched: `re6_archive/examples/play.rs`, `re6_archive/examples/play_fx/gunfire.rs`, `re6_archive/examples/probe_enemy_pose.rs`, `docs/AGENT_HANDOFF.md`, `docs/PROJECT_MAP.md` (new), `docs/GHIDRA_MAP.md` (new), `scripts/peek.py` (new).
>
> **What was attempted (all heuristic/placeholder, owner rejected):**
> - `play.rs`: `EnemyAction {Idle,Walk,Attack,Death}` (~L3448), `Enemy` gained `action/anim_t/attack_cd/hit_done/stem/joints` (~L3452), `EnemyAnims`/`EnemyModel` (~L3460), `enemy_clip` (~L3476). Setup (~L5800+): per stem loads `em1000_g00.lmt` for Idle/Walk/Death and `em1000_gcob.lmt` for Attack; **assumed** defaults Idle=slot 0/1, Walk=14/15, Death=200 (g00), Attack=86 (gcob); `ENEMY_CLIP_IDLE/WALK/ATTACK/DEATH` slot-id overrides. `enemy_chase` (~L14446): straight-line chase (unchanged skeleton), faces player, starts Attack within 140 cm. `animate_enemies` (~L14491): samples `pose_at_opts(block, model, locals, parents, cursor, false, false)` (hand_ik=false, conjugate=false), writes joint Transforms; Attack hit at 40 % of clip → 30 HP, clamps player HP at 1 and requests player `dying` action, `attack_cd = 1.5 s`; Death despawns `EnemyPart` + root after clip. Registered in Update chain (~L3351–3352). `gunfire.rs` (~L453): lethal hit sets `enemy.action = EnemyAction::Death; anim_t = 0.0;` (corpse cleanup left to `animate_enemies`).
> - Removed per-frame `ENEMY_TRACE` log (was debug only); kept `info!("enemy anims …")` load log.
> - Screenshots showed hunched standing/limbs, a reaching pose, and a lying pose (`/tmp/true_*.png`, `/tmp/d200*.png`), and enemy attack logs fired (`enemy attack: dmg 30 hp 150->120`), **but owner says the animations and logic are wrong** — treat all clip choices, sampling flags, and combat values as wrong until verified against the native game.
>
> **Why it is suspect (known gaps / likely root causes):**
> 1. **Bank-id → LMT-file mapping was never proven.** Ghidra says motion `bank=motion>>8`, `slot=motion&0xff`, bank table at `entity+0x3d28`; em1000 code uses Wait `0x800/0x801`, Walk `0x80e/0x80f`, AtkOneHand `0x156/0x157` (variant 2 `0x158/0x159`), DeadFaceUp `0xdc8/0xc9` (+`0xdb4/0xdb5`, `0x1c8`, `0x1b4/0x1c8`, `0x9e`). But em1000's own LMT lists (`res list 0x1530f10`, `mot_tmp list 0x1531020`) put g00 at index 0, **gcca** at 1, ghga at 2, gkama at 4, gcob at 11 — and `gcca`, `gkma`, `gkmb`, `gfla`, `gria` are NOT in `extracted_assets/uEm1000Base.arc` (verified arc entries only hold em1000_g00/ghga/gkama/gcob). Banks 8 & 13 are copied by `FUN_0066db10` from a child object (`uEm2200`-family at `entity+0x4238`, child bank5→8, bank6→13), so the real Wait/Walk/Death LMTs may be child-class/other assets, not g00. g00 slots 0/14/200 were picked only because pose metrics looked idle/walk/lying — likely wrong clips/layers.
> 2. **Sampling may not match native layering:** `Lmt::clip(i)` merges even/odd lower+upper siblings by adjacency; enemy uses `pose_at_opts(..., conjugate=false, hand_ik=false)` (player uses hand IK / `pose_layer_rt` / retarget; enemy model rig mapping via `resolve_lmt_bone`). Root motion ignored; no additive/upper-body layer; no clip timing/event data.
> 3. **Enemy logic is placeholder:** straight-line steering (no nav, no waves/FSM), fixed 140 cm attack reach, hit at arbitrary 40 % of clip, 30 HP, HP clamp at 1, no windup/contact sync, no hit reactions/knockdown/dead-face-down/crawl, no real attack variants or per-status damage; kill→Death→despawn not verified end-to-end (headless AUTOAIM shots missed). Native attack trigger/timing/damage/score/hit table still unextracted.
>
> **Ground truth collected (use, verify further):** see `docs/GHIDRA_MAP.md` for addresses: motion decode `FUN_00950ac0`, play helpers `0x0095c130`/`0x0095c1d0`/`0x0094cf80`, bank setter `0x0094e320`, resource handler `0x00959c80`, bank-copy `0x0066db10`, action classes Wait `0x0153a278`, Walk `0x0153a288`, AtkOneHand `0x0153b464`, DeadFaceUp `0x0153c548`/DeadFaceDown `0x0153c560`, class DTIs (`uEm1000=0x17d5084`, `uEm2200=0x17d54a4`, `uEm2210=0x17d3b84`, `uEm2220=0x17d3524`), resource lists (`0x1530f10`, `0x1531020`, `0x15318e0`). `docs/PROJECT_MAP.md` indexes repo/play.rs/probes; `scripts/peek.py` wraps raw-PE search + PyGhidra MCP (`decompile/disasm/xref`; MCP `search_code` hangs, `decompile` returns dict, read_bytes ≤8192). `probe_enemy_pose.rs` supports `SLOTS=0,14,86,200` and `MOD=…/em1000.mod`; `probe_enemy_anim.rs` maps slots→bones.
> **Next agent:** first establish the real bank→LMT mapping/which assets exist (check other archives/updates, or extract missing em22xx/em23xx assets; trace native runtime with `scripts/trace_gdb.py`/`re6_auto.py` if needed), verify native clip playback/layering/flags, then derive enemy AI (spawn waves `EmSet1200.fsm`, attack timing/contact/damage, reactions, death) from Ghidra instead of placeholders. Consider reverting this attempt's play.rs/gunfire.rs hunks before rework.

> **▶ 2026-12-23 (Mercenaries pickup/enemy slice + trace automation; session paused for PC restart).**
> Working tree has many uncommitted changes (docs + `re6_archive/examples/play.rs`, `examples/play_fx/gunfire.rs`, `src/game_mode.rs`, `src/stage.rs`, `src/lib.rs`, new `examples/probe_fsm.rs`; do not commit/push without owner approval).
> **Trace automation scaffold (done + validated):** `scripts/re6_auto.py` (xdotool/scrot scenario driver, shots in `<log>.shots/`), `scripts/auto_scenarios.py` (`menu_probe`, `options_probe`, `pause_probe`, `camera_speed`, `input_probe`, `look_probe`), `scripts/run_auto_trace.sh` (private Xvfb :98, setsid trace + driver, timeout cleanup, sets `RE6_AUTO=1`/`RE6_AUTO_INPUT`/`RE6_AUTO_QUIT=1`/`RE6_NO_PAD=1`), `scripts/trace_gdb.py` (auto menu probe 0x009C4DB0, one-shot gameplay 0x00AC1C00, `AutoInput` at 0x00AC1F01 after cPad::update writing cPad On/Old/Trg/Rel/sticks/triggers and **raw mouse deltas at `*(u32*)0x0186E974 + 0x3C/+0x40`**, not cPad look; K/M port stays 0x10000). Zombie Vac fixed: `[eax-0x18]==1` is enemy/non-player; cave 0x1501100 chunked into <=16-byte GDB writes (winedbg stub corrupts larger writes), `VAC_POS=0x1878F00`; validated with auto Mercenaries run. Final camera_speed run `/tmp/re6-auto-camera_speed-20261223-150822.jsonl` clean exit; camera rate tables resolved and documented in `PLAYER_CONTROLLER.md:2551`: elev `+0xd88=[0.015,0.02,0.025,0.03,0.035,0.04,0.045,0.05]`, yaw `+0xdb4=[0.025,0.03,0.035,0.04,0.045,0.05,0.06,0.07]`, default index 5 = 0.04/0.05, sGameMan+0x134=speed, +0x140=aim_speed, +0x5a8 enable, +0x5b0 block bits; always restore CAMERA SPEED to 5 after traces. Usage: `bash scripts/run_auto_trace.sh camera_speed camera-speed` (Ghidra MCP not required; Xvfb/xdotool needed).
> **Mercenaries round data (done):** `game_mode.rs` implements real rules (`START_TIME=120.0`, `COMBO_WINDOW=15.0` + skill note, `COMBO_BONUS_DURATION=30.0`, `SCORE_CAP=9_999_999`, `TIME_BONUS_RATE=200.0`, combo tier table 0x0179858c, `kill_scored`, `apply_combo_bonus`, `time_bonus`); `StageFiles.fsm` + `MercenariesStage.wave_scripts` parse all stage FSMs via existing `src/fsm.rs`; `docs/GAME_MODES.md` has exe tables/offsets/remaining opens. `examples/probe_fsm.rs <file>` dumps FSM nodes/processes. `game_mode` tests 7 passed at last run.
> **Pickups/props (done):** unpacked `uSm5923`, `uSm5924`, `uSm1078`; `MercenariesStage::pickups()` parses time/combo bonuses (s1200 6 time 60/90 s, 3 combo) + 25 item entries; `play.rs` spawns effect models/wood boxes/item static proxies, `collect_pickups` applies time (`add_time`) and combo buff (`apply_combo_bonus`) within 110 cm, HUD shows `bonus Xs`/`pending N`; item collection and breakable boxes remain. Verified shots `/tmp/merc_pickups.png`, `/tmp/merc_collect.png` (2:59), `/tmp/merc_combo.png` (bonus 28.5s).
> **Enemies (static + temporary chase done):** unpacked `uEm1000` + `uEm1000Base` into `extracted_assets` (`uEm1000/data/chara/em/em1000/model/em1000.mod`, 27 bones/298 prims); `MercenariesStage::enemies(set)` returns placements (`em00..em17` Em1000 + `em20` Em4300, total 153; em20 model missing so 152 spawn). Default `ENEMY_SET=all` (every placement), `ENEMY_SET=emNN` filters, `none`/`0` disables; while FSM waves are unwired, 4 temporary Em1000 demo spawns around start (`ENEMY_DEMO=0` disables). Root joints are parented under the `Enemy` root; temporary `enemy_chase` walks roots toward player at 160 cm/s with wall slide + floor snap (straight-line placeholder; enemies on other floors mostly get stuck/behind walls). `gunfire.rs` ray-sphere hit uses `stage_t = t*RANGE` (critical Collision::ray_flags t is 0..1; fixed), placeholder weapon damage 350/700, death despawns `EnemyPart` and calls `Round::kill_scored(300, 0)`. Verified default-start shot `/tmp/merc_demo.png`: 156 spawned (152 Em1000 stage + 4 demo; em20 Em4300 skipped because its model is not unpacked) with zombies visible/chasing, HUD score/combo; kill test earlier showed hit/kill/score 300/combo 1. **Update 2026-12-23 evening:** enemy skinned motion playback + attack/contact + death wired (`animate_enemies`, `EnemyAction`, `EnemyAnims`, `Enemy.joints`): native `uEm1000` clips from Ghidra (`GHIDRA_MAP.md`) — Idle g00 0/1, Walk g00 14/15, Attack gcob 86, Death g00 200 (env `ENEMY_CLIP_*` override); attack hits at ~40 % of clip, 30 HP, triggers player dying action; gunfire kill sets `Death`, corpse despawns after clip. Repo index: `docs/PROJECT_MAP.md`; binary peek CLI: `scripts/peek.py`. Still no nav/FSM spawning, health HUD not shown; attack/kill visual re-verify + real kill test still pending (AUTOAIM shots missed the off-center reticle in headless run).
> **Next session (ordered):** (1) finish enemy AI/anim polish (verify kill→death→despawn in-game, tune attack reach/hit frame/cd to gcob 86, possible nav); (2) execute `EmSet1200.fsm` `EnemyAdd` waves (`stock_group` mapping unresolved) and replace demo spawns/temporary chase with real spawn/nav; (3) native hit/score table from `0x017984c0` instead of placeholder 300/350/700; (4) item pickup collection/effects + breakable wood boxes; (5) map id→name / start slot order / native kill-quota early end + time-up rng; (6) unpack `uEm4300` for em20. Tests: `cargo test --release --features viewer --lib game_mode` (7 pass), `cargo check --release --features viewer --example play` clean; full `play` suite not rerun after enemy/demo edits (last green before them 118/118).

> **▶ 2026-11-12 (slide-cover camera) — HELD-SLIDE CAMERA FLIP FIXED: ENTRY-33 SWING + ORBIT CROSSFADE. 114/114 `play`, 136 lib + 1 ignored.** Two missing pieces, both in `re6_archive/examples/play.rs`. (1) **Frame yaw:** the viewer's 81 body is BankSet **B** and requests camera entry **33** (keyed local eye `[-30,175,−125]` → `[50,100,135]`, `mIsNoEndInter`), not entry 4 (that is the A-bank 81 event). Entry 33's keys already produce the native 81 swing (eye +147 → −133 world z, actor yaw 180°); easing `cam.yaw` during 81 double-rotated against those keys and ended 180° behind, so the 129 cut flipped. The viewer now leaves `cam.yaw` alone during 81 and adds π at the 81→129 handoff (`FollowCam::prev_body`): entry 33's last local pose and entry 2's first are exact negatives, so the eye/view stay continuous while the frame yaw flips. (2) **Crossfade degeneracy:** `CamPose::lerp` moved eye and target in Cartesian world space; for opposed entries the blend passed through the player, `target − want` collapsed to zero, and `looking_to` produced the upside-down clock spin. `orbit_blend()` now rotates each offset around the player root (azimuth shortest arc, radius/height lerp); `last_view` guards any residual degeneracy. Tests `orbit_blend_never_passes_through_the_player`; `CAM_TRACE` log from the user's run confirms entry 33 at 81 and entry 2 at 129. Needs a 411→81→129 hold retest; native 81 eye is 97 cm on this route (the 103 cm lift is 6 cm above). (3) **Crossfade weight:** `orbit_blend()` also took the crossfade weight inverted — `t=1` (the first fade frame) meant the *new* pose, so the old camera held through the whole fade and released at the hand-off, which read as a rough 78→103→88 cm bob on the 411 slide. `t` is now the old-pose weight: the 411 entry blends monotonically from the previous 130 cm eye to the authored 40 cm (native 411 eye is 107.7→40.6), and no frame over-/undershoots. 114/114 `play` still.

> **⚠ CAUTION — BLEND WEIGHTS AND PRONE UPPER (2026-11-12). 116/116 `play`; regression tests `orbit_blend_holds_old_pose_at_fade_start_and_new_at_end`, `orbit_blend_never_passes_through_the_player`, `prone_scoot_torso_is_the_body_upper_not_the_aim_hold`, `prone_scoot_roll_fire_and_exit_transitions`.**
> Four separate "missing/broken" reports this session all reduced to a blend weight or a wrong clip, so treat these as invariants:
> 1. **`orbit_blend(new, old, root, t)` takes the OLD pose's weight.** The xfade timer counts down (`total → 0`); `t=1` must equal `old`, `t=0` must equal `new`. The inverted version held the old camera through the fade and released it at the hand-off — the 411 slide read as a 78→103→88 cm bob. Do not "simplify" `let u = t` back to `1.0 - t`.
> 2. **Never ease `cam.yaw` through a keyed camera entry.** Entry 33's own keys swing 81 from +147 to −133 world z; an extra yaw chase double-rotated it and ended 180° behind, then the 129 cut flipped. The 81→129 transition is a `prev_body` **frame-yaw +π flip**, nothing else.
> 3. **Never Cartesian-lerp opposed `CamPose`s.** A straight `lerp` passes through the player root, collapses `target − eye`, and `looking_to` rolls (the "upside-down clock"). `orbit_blend` keeps eye/target on an azimuth arc; `last_view` guards residual degeneracy.
> 4. **Prone scoot torso is native layer-2 `165`, not the standing aim hold `90`/`91`.** The 2026-10-17 `prone-scoot` trace has 427→428 = L2 165 (blend 20), and 427 already plays 164/165. The scoot clips are lower-only and 175/177 are empty, so 165 is the only torso. `90` resolves to 91, the standing ready/fire aim hold; substituting it snaps the chest upright on scoot entry (the 2026-11-12 forward/back scooting regression). `body_playback`/`update_prone_scoot` request `164` (`164 | 1 == 165`). The ~65° forward lean from `upper_clip` stripping 165's pelvis was fixed 2026-11-13 (`upper_clip` keeps joint 1; see banner below).
> 5. `cam.last` is the **pre-smoothing** pose; if another transition stage is added, blend the final post-`smooth_camera`/post-collision output, not the pre-smooth pose (double-blending makes the eye overshoot).
> 6. All camera floors are viewer-only (20 cm base, 40 cm/frame step, 110 cm during 129, 103 cm low-cover lift). Native traces carry **no** pull-in minimum; do not label these native.

> **▶ 2026-11-13 (recoil) — NATIVE SHOT-HEAT CAMERA KICK REPLACES THE PROCEDURAL HIPFIRE KICK. 117/117 `play`.** `FUN_00abaa40` heat accumulator (`player+0x4afc`, per-weapon add/hold from table `0x180d0b0` +0x2c/+0x30, decay `cPlParam[0x36]` 1.2/s): only heat over 1.0 raises the aim pitch, so slow fire never moves the camera. Viewer: `shot_heat`/`heat_shot`/`heat_decay` + `FollowCam.heat/heat_hold/kick` in `play.rs`, fired from `play_fx/gunfire.rs`; test `heat_kicks_only_on_rapid_fire`; `AUTOAIM=1 AUTOFIRE=0.25 CAM_TRACE=1` climbs ~1°/shot from shot 5. Trace: `traces/re6-trace-recoil-20261113-212419.*` (`scripts/run_trace.sh recoil`). Aim sway added too (`Osc` in `gunfire.rs`, test `sway_stays_inside_the_native_angle`, 118/118). Open: sway period unit/idle ramp, weapon→row for non-1012/1020, dual-mode 0x103 override row `0x018110c0`. Details `COMBAT_MECHANICS.md` Q7.

> **▶ 2026-11-13 (reload clip) — STANDING RELOAD IS 0xd5, HIP OR AIMED; 0xa5+0xb9 IS PRONE 434. Pelvis strip removed. 116/116 `play`.** Reload update `0x00dc1cf0` keys on the action-*table* flags (37=0, 106/199=0x4/0x44, 149/238=0x8/0x48, 434=0x10, 470=0x30), not a hip/aim bit; the `0x10` row (L2 165 + L4 185) is the prone reload, and 165/185 belong to BhA's lying family (joint 1 ≈ −73°). So Helena's back-arch was the viewer playing the prone clip standing. `examples/play.rs`: `RELOAD_CLIP = 0xd5` for both reload variants; `start_moveset_action` no longer strips joint 1 (the "native per-layer joint mask" hunt is closed: `FUN_00fa99d0` binds per-joint 0x34-byte records with each TrackDef weight, all 1.0 in BhA — no mask exists). Headless Helena hip reload: upper 213, j1 up 0.99. New probe `examples/probe_track_weights.rs`. Prone 434 now plays L4 `RELOAD_CLIP_PRONE` 0xb9 (185, same lying pelvis as the 165 torso, so one upper slot) with `reload_events` shell/fill + clip-end finish; headless `AUTOAIM_AT=0.5-99 AUTOMOVE_AT=1.0,0,1,1.8,0,0,4.0,0,1 AUTOSPRINT_AT=1.3-1.45 AUTORELOAD=3.6 CAP_FRAME=170 CAM_FREE=70,60,-280,20` shows upper 185, action 434, mag 15→16. `ghidra project/mcp_snapshot` deleted. Ghidra: user closed the GUI; `RE6 Working` is now served directly by `PYGHIDRA_MCP_PORT=8001 scripts/start-pyghidra-mcp.sh` (renames persist) — the `mcp_snapshot` workaround below is obsolete.

> **▶ 2026-11-13 (prone pelvis) — 428 scoot torso no longer leans ~65° forward. 116/116 `play`.** `Moveset::upper_clip` had stripped LMT joint 1 from every upper clip (added for Helena's hip-reload 185 back-arch), which also removed prone 165's −73.7° lying pelvis, so 428 (L0 174 + L2 165) bent forward over an upright hip. Only odd (upper) BhA blocks author joint 1, so `upper_clip` keeps it again; the strip now lives in `start_moveset_action` (single-slot upper actions only, `ponytail:` note — replace with native per-layer mask). `AUTORELOAD` while prone now requests 434 (it queued the standing role, which `body_action_step` rejected). Prone captures: `SHOT` runs use a fixed chest-height `shot_camera` that misses a lying player — use `CAM_FREE=70,60,-280,20` (side) or `SHOT_CAM=follow`. Recipe: `AUTOAIM_AT=0.5-99 AUTOMOVE_AT=1.0,0,1,1.8,0,0,4.0,0,1 AUTOSPRINT_AT=1.3-1.45` → 413 dive → 427 → 428. Note AUTOMOVE_AT steps are instant flicks, so a sideways step fires the 431/432 roll (native fresh-tilt rule), not a scoot. Ghidra MCP gotcha: the running `pyghidra-mcp --gui` on :8000 was launched against the OLD `Decomp/ghidra_project` (`RE6_Analsis`, empty), and the GUI CodeBrowser holds the lock on `RE6 Working`. Workaround used: copy `RE6 Working.gpr/.rep/-pyghidra-mcp` to `ghidra project/mcp_snapshot/` (drop `*.lock*`) and run `GHIDRA_PROJECT=…/mcp_snapshot/RE6\ Working.gpr PYGHIDRA_MCP_PORT=8001 scripts/start-pyghidra-mcp.sh`; `re6_sweep.py --url http://127.0.0.1:8001/mcp`. Read-only in effect: renames there do not reach the GUI project.

> **▶ 2026-11-12 (prone-scoot regression) — 428 TORSO REVERTED TO NATIVE 165. 116/116 `play`.** The 428 scoot torso had been switched from 164 to 90 (block 91, the standing aim hold). 427 still plays 164/165 and the scoot clips are lower-only (175/177 empty), so 427→428 snapped the chest upright and broke forward/backward scooting. Native `traces/re6-trace-prone-scoot-20261017-200257.jsonl` says L2 165; `body_playback` and `update_prone_scoot` now request 164 again (`164 | 1 == 165`). Test renamed `prone_scoot_torso_is_the_body_upper_not_the_aim_hold`; `COMBAT_MECHANICS.md`, `PLAYER_CONTROLLER.md`, `ANIMATION_FORMAT.md`, and `RESWEEPS.md` corrected. The separate ~65° lean from `upper_clip` stripping 165's pelvis remains open.

> **▶ 2026-11-12 (third follow-up) — 129 EYE HEIGHT CLEARS THE LEDGE GRAZE; req[84] IS A TRAVERSAL TRAMPOLINE; 59/56 BLOCKED ON THE TABLET ITEM. 113/113 `play`, 136 lib + 1 ignored.** (1) **Camera 129 grazing hits:** the same 1598 native 129 rows that give the distance also give the eye height above the root — 96.5–110.6 cm, median 103.1. The authored low-cover camera entry (XFS `mCameraList` #2) sits at exactly 100 cm, which is the s1200 track-ledge top, so the obstruction ray grazed the `0x28200` face. Added `CAMERA_LOW_COVER_EYE_Y = 103.0` + `low_cover_eye()` in `re6_archive/examples/play.rs`, applied before the ray while `CROUCH_COVER_LOOP` (129) runs; it lifts the eye only, not the target or any other entry, and ignores no collision flags. Test `low_cover_eye_clears_the_100cm_ledge`. This is the native-median fit; it still needs an in-game 129 retest. (2) **Native 81 captured:** the 15:23 `slide-81` run (3× **411→81→129**, s1200 track ledge, root Y 100→0) shows the eye at **118–143 cm world** while the actor crosses the ledge, settling at **97.3 cm** above the root / **169–172 cm** behind; native 129 is **95–97 cm** / 169–172 cm. Native never collapses; the viewer's authored 100 cm height was coplanar with the ledge top. The 103 cm lift stays (safe side of the graze; this route's native is 97), retest to tune. The 15:15 run was flat ground (411→453→129, root y=400), hence no 81; `bash scripts/run_trace.sh slide-81` remains the repeat profile. (3) **req[84] decoded:** row 84 is `pl_act_motion_ex` (evaluator `FUN_00ab2700`), a traversal trampoline — req[411]→`FUN_00a5ae90` stage 0x80, req[420]/[421]/[422]→`FUN_00a48d80` stages 2/4/8, then walk_to_wait on bit 28. The viewer raises 411/415/453 directly from its own slide paths, so 84 is behaviourally covered; no viewer trampoline needed. (4) **85/127 producers exist:** the viewer's `cover_wall_requested` probe raises 85/127/128; native's `FUN_00a684e0` selector just chooses high vs low. (5) **59/56 tablet is genuinely blocked:** `pl_act_tablet_take_out` needs item kind `0x10002`, but no uItem archive is extracted, the tablet clip identities/events are unestablished (`ANIMATION_FORMAT.md` §7.43), and there is no tablet camera/UI; the put-away completion `FUN_00a485d0` routes to a context idle (0x1df/0x1bc/0xda/0x7d/0x101/0xa8 or 0x3c). A faithful tablet is a separate item-system pass, not an arbiter tweak.

> **▶ 2026-11-12 (reload family) — ROW 498 (`pl_act_weapon_reload`, tflags `0x1000000`) IS DECODED; ROW 470's LOW-POSTURE RELOAD EXIT IS 456. 108/108 `play`, 135 lib + 1 ignored, `re6_sweep.py reload` PASS; coverage regenerated (S 377 / D 682, row 498 off the work queue).** Ghidra-MCP only. (1) `0x00ab4af0` has no Ghidra function boundary (gap `FUN_00ab49d0`–`FUN_00ab4c20`); disassembly: `CMP byte [ECX+0x4a5],0` = `req[33]`; if set and `player+0x4e68` bit2 clear → `FUN_00a59740(player, FUN_00a45d60(player))` and return; otherwise if bit28 → `FUN_00a47a50(player, stage)`; else `FUN_00a45da0` + `FUN_00a57ae0`. (2) `FUN_00a59740` reads the stage id at `DAT_017cf49c+0x20*0x3ce4+0x412a4`: `0x226`→request `0x1ee` (**494** ready_begin), `0x227`→`0x1f6` (**502** bike_ready_begin) when `player+0x13a1 >= 0` else `0x21` (**33**), all others→`0x21` (**33**). `FUN_00a47a50`: `0x226`→`0x1ef` (**495** loop), `0x227`→`0x22` (**34**) when signed `+0x4e84 < 0` else `0x1f7` (**503** bike loop), others→`0x22` (**34**). So 498 is the aimed/ready sibling of 37: row 493 `motion_ex` sends `req[37]` to `FUN_00a59870`, which picks 498 on stage `0x226`; the viewer already plays the same `0xd5`/`0xb9` clips, so no code change is needed. (3) Row 470 evaluator `0x00ab3b70` tests only `+0x4e68` bit28 → `FUN_00a49020` → **action 456** `pl_act_motion_ex`; row 499 is `bike_wait`, not reload. (4) Side finding for the open camera item: `FUN_00a453d0` (ray context) writes `+0x2fa8 = 10.0f` and mask `0x3dbff3ff`; the 10.0 is the standard probe standoff, **not** a camera pull-in minimum — don't use it as one. (5) Tooling: `scripts/sweeps.py` reload group now pins `0xab4af0`/`0xab3b70` and decompiles `FUN_00a49020`/`FUN_00a59740`/`FUN_00a47a50`/`FUN_00a45d60`; `docs/PLAYER_CONTROLLER.md` has a new "Ready-aimed reload (498) and low-posture reload (470)" subsection; `PLAYER_ANIMATION_COVERAGE.md` regenerated (previously stale at 2026-10-16).

> **▶ 2026-11-12 (second follow-up) — 129 COVER-CAMERA FLOOR FROM NATIVE TRACES, ARBITER req[127], PER-SHELL COUNT CONFIRMED. 112/112 `play`, 136 lib + 1 ignored.** (1) **Camera 81→129:** the cover traces do carry native 129 camera eye/target — 1598 rows across `traces/re6-trace-cover-20261020-*`, eye distance 117–221 cm (p5 167, median 175.5), never collapsed; native action 81 has zero camera rows. Added `CAMERA_COVER_MIN_DIST = 110.0` (`camera_min_distance`, `re6_archive/examples/play.rs`), raising the collision floor to the trace minimum while the low-cover loop 129 runs; `CAM_MIN_DIST` still overrides. The 81 drop half is still untraced. (2) **Arbiter `+0x503`:** it is literally `req[127]`, not a separate selector; native bypasses the whole chain and calls the side-effecting `FUN_00a684e0(8)`, which raises low-cover 127 or 128. `common_request_arbiter` (`re6_archive/src/combat.rs`) now takes `low_cover: Option<ActionId>` and returns it for req[127]; the back-step caller passes `None`. Decoded producer: `FUN_00a684e0(selector)` requests 85/86 (selector bit 4, high cover) or 127/128 (bit 4 clear, low cover) from its cover-edge probe; the viewer's own cover state raises 85/127/128, 84 is `FUN_00a47700(0x54)`, and 59/56 are tablet (`FUN_00a5a350`) with no viewer item. (3) **Idle hold:** closed as unreachable in the viewer — the refresh needs the tablet item kind `0x10002` or intel stage `0x110`/`0x303`, and the viewer has neither; `WALK_HOLD=1` remains the only hook. (4) **Per-shell count:** trace `re6-trace-reload-20261025-174503.jsonl` shows 1020 partial reload 5→7 (+2 at the first shell event) then 7→8 (+1 because only one space remained), confirming 2 rounds per `0x1b` event plus the magazine/reserve cap; `magazine_take` matches.
>
> **▶ 2026-11-12 (follow-up pass) — ARBITER req[50]/168/169, CAMERA EYE-STEP GUARD, IDLE HOLD RULE, PER-SHELL EDGE TEST. 111/111 `play`, 135 lib + 1 ignored.** (1) **Arbiter:** `common_request_arbiter` (`re6_archive/src/combat.rs`) now returns req[50] (quick shot) and req[168]/[169] in native order, gated by new `quick_shot_ammo` / `grenade_mode` inputs (`FUN_00a52240`, `FUN_00a43650`+`FUN_00cc71a0`); the `+0x503` spatial-selector fallthrough is still assumed clear. The only viewer callsite (`play.rs:9485`, back-step filtering) passes both false because no producer exists there; cover/table moves (85/84/59/56) still have no viewer producer. Tests extended. (2) **Camera 81→129:** added viewer-only `CAMERA_MAX_STEP = 40 cm` per 60 fps frame (`CAM_MAX_STEP=0` disables) + `camera_step()` so the 33/2 180°-opposed entry switch pans instead of teleporting; the 20 cm `CAMERA_MIN_DIST` floor is unchanged. The four `0x100`/`0x28200` track-face hits and the native camera trace are still open — no claim of native parity. (3) **Idle 5.0 s hold:** `idle_hold_remaining()` implements the state-1 refresh; decoded conditions are `+0x4e84` bit 8, the tablet item kind `0x10002` (`FUN_00a4ab50`), `+0x4f54 != 0`, `+0x3af8 != 0`; stage `0x110` zeroes it unless `FUN_005109b0(0xf)`, stage `0x303` forces 5.0. The viewer has no tablet/stage producer, so the seeded 4/7 s case is unchanged; `WALK_HOLD=1` exercises the held refresh. (4) **Per-shell reload:** extracted `magazine_take()` and tested the reserve edges — space/event-count/reserve caps mean a reload needing 1 round moves 1, and 0 reserve moves 0; the count 2 per LMT event remains inferred. Docs: `PLAYER_CONTROLLER.md` (arbiter, idle hold, camera), `COMBAT_MECHANICS.md` reload open item.
>
> **▶ 2026-11-12 (four-item close-out) — CAMERA FLOOR, COVER-IDLE N/A, PER-SHELL RELOAD VERIFIED, QUICK SHOT 45 VERIFIED. 109/109 `play`, 135 lib + 1 ignored.** (1) **Camera:** viewer-only `CAMERA_MIN_DIST = 20 cm` floor in `camera_allowed()` (`CAM_MIN_DIST` env override), test `camera_pull_in_keeps_eye_off_the_head`; the native obstruction traces carry no pull-in minimum (182742 rows 1025/1036 are smoother-only, no eye-distance field). (2) **`+0x4e84` bit 14 / CoA 212/214:** the only documented setter is the `FUN_00e51910` code-0x46 cutscene handoff (`+0x4e84 |= 0x4000`, action 1 walk_to_wait), so the fast path is a scripted action-1 entry pose, not the cover loop; viewer cover loops are BhA 130/154 and cover exits release to `Gait::Idle`, so the branch has no viewer equivalent. (3) **Per-shell reload:** headless `WEAPONS=1020 AUTOAIM_AT=0.1-3.0 AUTOFIRE_AT=0.8-2.0 AUTORELOAD=3.0 SHOT_FRAME=240` shows action 37 mid-clip (upper 185) with 7/8 → 8/7 after the first 0x1b/0x1c/0x1d event — incremental transfer, not an end-of-clip fill. (4) **Quick shot:** `QUICKSHOT_TEST_TARGET=1 AUTOAIM=1 AUTOFIRE_AT=0.05-0.5` HUD `action Some(ActionId(45))`, upper 217, one-handed pose; 45–51 need real enemy targets only (ROADMAP #4).

> **▶ 2026-11-12 (idle sector) — `FUN_00a5c430` IS DECODED AND ITS SECTOR IS LIVE IN THE VIEWER. 108/108 `play`, no warnings.** Ghidra-MCP only (no traces). (1) **`FUN_00a5c430` read end to end**: `+0x502c` = body heading *relative to the camera*, chased toward the target heading `+0x5028` at `dt·360` deg/s, wrapped, then `v = |yaw+180|`, `+0x5030 = int(v/90)`, `+0x503c = v − 90·sector` — the same decomposition the dash lean uses, and `+0x503c / 90` (1/90 at `DAT_015ab65c`) is the pair weight. (2) **`+0x5028` is LIVE — this point was CORRECTED the same day**: the first literal search only matched `+ 0x5028` and missed the `param_1[0x140a]` aliasing. `FUN_00a618e0`, the player per-frame update, rewrites it as `wrap180(camera yaw − body yaw)` in degrees every frame (`FUN_00e4e3d0(FUN_00e4e370(cam yaw) − FUN_00e4e370(body yaw)) · 57.295776`), and the action-start helper `FUN_00a75530` (`param_2 & 1 == 0`) plus every heading branch of `FUN_00a5c6d0` seed `+0x502c = +0x5028` on entry. The chase is therefore live: a camera flick sweeps the stance table at 360°/s, and the ±180 pseudo-sectors 4/5, the `sector == 4` reuse and the 70°/20° holds are all reachable on a fast spin — the holds are a *representation* switch, since row 0's clip 8 (−180°) and row 3's clip 6 (+180°) are the same facing. (3) **The pair table's second dword is dword 1 of the same 0x10 record** (`0x176c1fc`), not a neighbouring row. (4) **Caller `0x00db1e57`–`0x00db1f9f`, action 1's state 1** (the 4/7-second timer state, `MOVZX EAX,byte [ESI+0x14]; SUB/DEC/DEC` dispatches 0→`0xdb1d7c`, 1→`0xdb1e57`, 2→`0xdb1d02`, ≥3→`0xdb1fa7`): sector update every frame, `FUN_00da4700(param_2 = 1)` re-entry (blend 1.0 at the held frame `+0x67c`) only on a `+0x5034 != +0x5030` change or the force flag, then `+0x678 = 1.0` / `+0x7b8 = frac/90` and `+0x3f8`/`+0x538` for the second pair every frame. **The timer `+0x1c` is in seconds, not frames**: `+0x1c -= [engine+0x10234]` (the same delta `FUN_00a5c430` multiplies by 360), seeded 4.0/7.0 by `FUN_00dbf4a0`, refreshed to the literal float at `0x0150dbac` = **5.0** while the hold conditions are live, and expiry does `INC byte [+0x14]` → state 2. (5) **Two different `+0x4e84` bits, not one**: state 0 tests **bit 14** (`MOV EDX,[ECX+0x4e84]; SHR EDX,0xe; TEST DL,1`) and runs `FUN_00a458e0(0x4d4 + 2*([+0x3b6c]==1), 0, 0, 1.0, 0)` + `FUN_00a45980(layer,1)`/`(layer,3)` — the 0x4d4/0x4d5 fast path the older notes describe; states 1 and 2 instead test **bit 8 / 0x100** (`SHR EAX,8; TEST AL,1`), which skips the pair replay (state 2 → `+0x4e6c &= ~0x20`, `+0x24 = 0`) and keeps resetting the 5.0 s timer. `FUN_00a4ab50() == 1`, `+0x4f54 != 0` and `+0x3af8 != 0` join the same hold test. (6) **Viewer:** `idle_sector_frac` / `idle_pair_weight` / `is_walk_to_wait_idle_clip` in `re6_archive/examples/play.rs` replace the frozen `PL_5030` sector and the flat 0.5 weight: the stop handoff seeds the chased heading `idle_heading_502c` from `-yaw_delta`, every idle frame then chases it at `dt·360°` (`idle_slew_step`, short-way wrapped) before deriving sector/frac through `idle_sector_frac_seam`, the row is replayed as the native hard cut on a sector change, and the second clip's weight follows `+0x503c / 90`. `Player::walk_to_wait_sector_5030` → `idle_sector_5030` + `idle_frac_503c` (`PL_5030` still seeds the sector, default 1 / frac 45). New test `idle_sector_frac_matches_fun_00a5c430`. Docs: `ANIMATION_FORMAT.md` §7.12 "Idle sector `FUN_00a5c430`", ROADMAP row 1, PLAYER_CONTROLLER start/stop bullet. (7) **Asset check (`examples/probe_idle_sector.rs`, new):** BhA clips 0/2/4/6/8 are all 181 frames, `loop_frame` 0, single identity root key (bone 255 usage 3 identity, usage 4 zero) and identical `bone 0` u1 translation — **no root yaw, no root motion** — differing only by a static posture offset of a few degrees on `bone 15/16/19/20/23` over the same 15-frame-keyed breathing loop. So the "4-direction idle" is a subtle stance-variant set (base facings clip 8 = −180°, 4 = −90°, 0 = 0°, 2 = +90°, 6 = +180° via rows `(8,4) (4,0) (0,2) (2,6)` + frac), the body is already turning to camera-forward, and a sector change is a small weight shift rather than a 90° snap — no actor-yaw offset belongs in this path. Still open: whether the viewer should also honour the 5.0 s hold refresh (it currently just runs the 4/7 s timer out, which matches the unheld case). (8) **`FUN_00a5c6d0(player, mode)` read (the other pair family):** one directional table per locomotion mode — `DAT_0176c378` (0/1 at blend 10, 2 at 15), `DAT_0176c4f8` (4/9), `DAT_0176c438` (0xc/0xd), `DAT_0176c5b8` (0x12), `DAT_0176c678` (0x17), `DAT_0176c848` (0x21, both pairs), `DAT_0176c2b8` (3/8/0xe/0xf, blend 20 with second-pair weight 15/34 and flags `0x30000`, weight zeroed unless `+0xf5c` is 4/6) — two motion pairs per row, mirror `+6` from `+0x2f21`, the second pass adding `+1` (odd/upper sibling) only when `+0x4e68 & 0x40` is clear, heading from the camera basis for 0xc/0xd/0x21, from `+0x4a18` past the `cfg+0x74` dead zone for 0x12, and commit `+0x5030 = +0x5034 = sector`, `+0x503c = frac`, `+0x504c = mode`. So the idle pair's 1-frame cut is the outlier; every mode table fades 10/15/20 frames. (9) **`0x4d4`/`0x4d6` identified as the CoA cover idle:** `examples/probe_idle_sector.rs 212,214` finds the clips only in `pl0000CoA.lmt` (180 frames, `loop 0`, identity root, `b0u1 v(0,108.5/108.2,0)`, differing only by static `b15/16/19/20/23` offsets), so the `+0x4e84` bit-14 fast path is the cover-idle branch (`+0x3b6c == 1` picks 212 vs 214) and is out of scope for standing idle.
>
> **▶ NATIVE GAME ROOT — DO NOT CHANGE:** Always run/trace the native game from `/media/montel/Extreme SSD/Games/Resident Evil 6`. Never set `RE6_GAME_ROOT` or redirect native game scripts to `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6`; that duplicate is broken; the mistaken `cover` attempt on 2026-10-23 ran it, then BH6 exited with code 1 and zero samples (`/tmp/re6-trace-cover-20261023-190116`). Keep the Decomp folder for source/assets only. `scripts/run_trace.sh` defaults to and rejects that broken copy.

> **▶ RETARGET WAIST SHIFT — APPLY ONCE (2026-10-29).** `bevy_bridge::pose_layer_rt` folds the `base.XFS` waist shift (`std-waist-trans` = a constant `(0,-5.587,0)` root translation) into every sample. Layer poses are sampled *over the already-shifted base pose*, so each upper layer applied it a second time: Helena (and Sherry/Ada — character ids 1/5/6) stood 5.6 cm inside the floor, and the weapon-swap pose, which authors no root track, sank another 5.6 cm for its duration (measured `CHAR_ID=1`: pelvis 509.3 -> 503.8, both ankles 406.5 -> 400.9 in one frame, X/Z unchanged; Leon never moved). Fixed with `IkRetarget::layer()` (waist group emptied, IK target scales kept) + `Player::retarget_layer`, passed by the layer samplers only; the base sampler keeps the full retarget. If a pose path ever samples a layer from bind locals instead of a base pose, that sampler must get the *full* retarget, not `retarget_layer`. Details: `docs/WEAPONS.md` weapon-change section, `docs/ANIMATION_FORMAT.md` §7.10 retarget bullet.

> **▶ 2026-11-06 — THE NATIVE PLAYER WALL PROBE IS PORTED, SO 77/78 ("SLIDE OVER") ARE DATA-DRIVEN AND THE LEAP'S 110 cm STAND-IN IS GONE. 106/106 `play`, 135 lib + 1 ignored, no warnings.** Ghidra + `scripts/ui_re/re6dis.py` only (no new traces). (1) **`FUN_00a65330` + `FUN_00a55380` are decoded end to end** and mirrored as `struct WallProbe`/`wall_probe()` in `examples/play.rs`: centre ray `pos+40up−40fwd → pos+40up+140fwd` (mask `0x3dbfffff`), then two ±40 cm side rays through the hit along the face normal, giving hit code `+0x4550`, normal `+0x4570`, hit `+0x4580`, top `+0x4590`, **placement `+0x4560`** (side-hit midpoint → `+0x4eb0`), `dist²` `+0x4598`, `≤100 cm` `+0x459c`, agreement `+0x459d`, all-three `+0x459e`, and the face's two attribute words `+0x45c4`/`+0x45c8`. (2) **`+0x45c8` is not zero** — that stale note in `sbc.rs` is why half the traversal gates were guessed. It is attribute-record word1: `8` = getting-over-able, `0x10` = 78 instead of 77, `2` = no dash traversal, `0x20` = probe cleared, `1` = `+0x4ec4`. `Sbc::attr_flags2`/`CollisionWorld::surface2` (`with_flags2`, `wall_attr`) now carry it, keyed through `src` so degenerate-tri filtering cannot shift it. (3) **Getting-over (77/78) rewritten to the native prompt rule**: `!(F&0x2200) && +0x459c && +0x4550 && +0x459d && (+0x45c8 & 8)`, 78 iff `+0x45c8 & 0x10`; dash group (`0x00a46fb0`, automatic while sprinting, stick ≥ 0.5) also rejects `word1 & 2`, the A group (`0x00a47020`) sits *after* 62–66 so the viewer keeps `traversal_surface_ahead` as its ordering guard. Yaw snaps to `+0x4ec0` (`at2(n.x,n.z)`). The old `vault: Option<f32>` / cover-probe fallthrough is gone: a prop or scenery face has no attribute record, so `word1 = 0` refuses it by data. (4) **`sprint_leap()` (74) uses the native tail** now: `≤100 cm` (`+0x459c`) + side-ray agreement + `!(word1 & 2)` instead of the 110 cm stand-in; `dash_wall_stop()` gates on `+0x459e`/`+0x4598 ≤ 6400`/37° as before. (5) **`COVER_PROBE_HEIGHT` 60 → 40 cm** — the 2026-11-04 banner's `+0xac` value, confirmed again at ctor `0x00e05ac4` (`[esi+0x60] = 40.0` = param `[0x18]` = sPlayer `+0xac`); the old "runtime-only, 60 is a guess" comment was simply wrong. Docs: PLAYER_CONTROLLER.md "Native wall probe `FUN_00a65330` + `FUN_00a55380`" (new, at end of file), COLLISION_FORMAT.md attribute-record layout + word1 bits. Still unmodelled: `+0x4e90 != 2`, `FUN_00a444b0(0)&4`, dash 70/71/72/73/76 (73 needs `+0x4590`, which `WallProbe` computes no longer — add it back with the clip), and the dash-group ordering above the manager probe.
>
> **▶ 2026-11-12 (final) — ROW 1 `walk_to_wait` IS THE START-CANCEL, AND `FUN_00ab5a30` IS BRANCH-COMPLETE IN THE DOCS. 107/107 `play`, no warnings.** `re6_archive/examples/play.rs`: `start_melee_walk_to_wait` → `start_walk_to_wait` (it is the generic action-1 entry: sector pair from `DAT_0176c1f8`, blend `cfg+0x58` = 30, then the `FUN_00dbf4a0` 4/7-frame timer), and the start-cancel branch now calls it for walk, run AND dash starts instead of playing the stop pair — native is `FUN_00a47840` → row 1 from `FUN_00ab7590`/`7620` for all three (`FUN_00a45a40` admits phase 1/6/0xf). `stop_quadrant` is cleared on that path; there is no stop clip. `docs/PLAYER_CONTROLLER.md` now carries the full ordered branch inventory of `FUN_00ab5a30` (~45 `req[id]` tests, requester per branch, `req[610]` → 0x269/0x262 on `+0x4e68` bit 4, the second `+0x503` block, the `FUN_00a684e0` fallback) and states exactly what `common_request_arbiter` models vs omits (gadget/cover/weapon branches have no viewer producer → not ported, `[PARTIAL]` by design). Also recorded: every `FUN_00a45d60(a,0,0)` push is dead (it reads only `this`), so a branch's action id lives in its requester, not at the call site.
>
> **▶ 2026-11-12 (last) — THE 180° DASH TURN IS NOT A GAP: NATIVE CAMPAIGN NEVER REQUESTS ACTIONS 9/10. NO CODE CHANGE; ROADMAP + PLAYER_CONTROLLER CORRECTED.** `re6_sweep.py --xrefs 0x00a479b0` gives two call sites, both in `FUN_00ab5a30` (`0x00ab5e66` / `0x00ab5e9d`), so a consumer for the dash turn exists for every player; but the campaign intel builder `FUN_00ac1c00` emits 41 distinct request ids via `FUN_00ab6ee0` and **9/10 are absent** (only the six Agent Hunt uPlEm*Intels push them). `FUN_00a479b0` tests `param_2` (the actor index), not a third arg: `index == 0 → row 9`, else `row 10` — the pair has no mirror flag because the pick is slot-derived. Viewer already matches native (campaign player never requests `DASH_TURN_REQUEST`). Remaining movement work is row 1 `walk_to_wait` binding + the `FUN_00ab5a30` chain. 107/107 `play` still green (docs only).
>
> **▶ 2026-11-12 (perf) — THE "STUTTER" IS PACING, NOT COST: A 60 Hz LOOP CAP IS NOW THE DEFAULT. `PERF=1`/`PERF=2`/`VSYNC=0`/`WINDOW=WxH`/`FPS=n` KNOBS ADDED.** Measured on this machine (RTX 5060 Ti, two displays: HDMI-0 1920x1080 @120 Hz on the NVIDIA card, HDMI-1-1 @60 Hz on the Intel iGPU, X11 screen 3840x1080): real frame cost is **p50 8.1 ms / p90 9.4 ms** at 1920x1056, resolution-independent (identical at `WINDOW=640x360`, geometry clamped by the WM) and scene-independent. On the 120 Hz panel that cost straddles the 8.33 ms vblank budget, so fifo vsync emits an alternating 120/60 fps cadence — the reported stutter. `FPS=60` gives p50 16.7 / p90 17.5 / p99 26.6, i.e. a steady 60 fps with ~8 ms of headroom, and it matches the engine's authored 1/60 s step (`game_fps()`). Uncapped is still available (`FPS=0`) and is what you want only below ~4 ms of cost. Remaining anomaly: one ~250 ms frame during startup and occasional 40–50 ms frames (shader/pipeline and upload first-use) — not fixed here. New code in `re6_archive/examples/play.rs`: `FrameCap` resource + `frame_cap_from_env()` (default 1/60, `FPS=0` disables), `pace_frame` system (sleeps the remainder of the budget, registered with `log_pads`), `log_hitches` (`PERF=2`, logs every frame's `Time` delta), `VSYNC=0` → `PresentMode::AutoNoVsync` (no measurable effect on this X11/NVIDIA setup — Fifo appears to win regardless), `WINDOW=WxH` → `WindowResolution`, plus a one-line note when the binary is a debug build. 107/107 `play`. Note the window is maximized by the WM, so window size cannot be used to change render resolution.
>
> **▶ 2026-11-11 — SWEEP 94 COMPLETED: THE FIVE AIM-STANCE HANDLERS ARE ACTION HAND-OFFS, NOT CLIPS. RESEARCH ONLY, NO VIEWER CODE CHANGED.** Ghidra-MCP + `re6_sweep.py` only (no traces, no tests). All five `0x00a9f0xx/0x00a9f220` callbacks are `0x80`-byte stubs with **byte-identical bodies**; only the constant they write to `player+0x46b8` differs: **slot 0 (motion 5) → 0xbd = 189 `pl_act_cover_wall_peeping_loop`, slot 1 (motion 7) → 0x2a = 42 and slot 2 → 0x2b = 43 `pl_act_hand_type_change`, slot 3 (motion 6) → 0x2e = 46 and slot 4 (motion 4) → 0x2f = 47 `pl_act_weapon_comn_quick_shot`.** Each body: `FUN_00590b00(slot)` → `FUN_00a4a5a0` → `FUN_00a45d60` (sanitized index, `-(byte[+0x4e88] < 8) & byte[+0x4e88]`) → second `FUN_00590b00`, skip when `byte[actor+0xf64] == 1`, `FUN_00aa3f20(ctrl, 0)` → `[actor+0x4e8c] = target`, then `vtable[0xb8](0x2cb, 0, 0, -1, 0)`. **`FUN_00aa3f20` is the target picker** (8 slots, skip `vtable+0x140`, `FUN_00e506b0(..., π)` cone, nearest by 3D distance, **mode 0 = `dist² < 250000`, i.e. 5 m**), so **`player+0x4e8c` now has a known producer**. **`+0x46b8` is the aim action id**: `FUN_00a9f2a0` / `FUN_00a9bb00` / `FUN_00a79950` switch on it, put **the aim point 113 cm (ids 0x2a/0x2b) or 100 cm (0x2e/0x2f/0xbd) along the aim yaw `+0x4ec0` from `+0x4eb0`**, write `aimObj+0x3bb0 = +0x4ec0 + π`, set `FUN_00a45ec0(0x800000,0)`, and commit with the same `vtable+0xb8(id,0,0,-1,0)`; `FUN_00a79950` remaps the id by weapon slot `+0x46d8` first. **No new clips** — the stances are upper-body hand-offs with a stance-specific aim distance, and the viewer's `aim_locomotion()` (`play.rs:11809`) has no aim point/target/action-id at all, so nothing here changes which aim clips play. Unread: `FUN_00a4a5a0`, `ctrl+0x3d64`, the five second callbacks, and the stubs' literal `0x2cb` (715 = `em7600_act`, an enemy row). Details: PLAYER_CONTROLLER.md Sweep 94 "The five stance handlers — read" + "`+0x46b8` is the aim action id".

> **▶ 2026-11-12 (later) — LOCOMOTION INPUT IS NOW NATIVE: TWO GATES (0.3 / 0.4) AND DASH RATE 1.2. 107/107 `play`, no warnings.** One Ghidra decompile (`FUN_00d9bec0`) + the already-read cPlParam table; no traces. (1) **`FUN_00d9bec0(axes, &angle, &power)` confirmed:** clamps x/y to ±1, `angle = −x·57.295776` (**y never enters the angle**), `power = sqrt(x² + y² + axes[2]²)` clamped to ≤1, and zeroes angle+power when `power ≤ 0.3` — **hard-coded 0.3, not cPlParam**. So the 0.3 dead zone and `cfg+0x154` = 0.4 activation gate are two different numbers: a stick at 0.35 has power but no movement-live bit, and the 0.7 run threshold applies to the *rescaled* power, so a raw stick needs ≈ .785 to run. The viewer had collapsed both into one `dead_zone = 0.4`, which made a half-tilted pad stand still. (2) **Viewer split:** `Tuning::stick_dead_zone = 0.3` at every raw-axis site (`deadzone_stick`, `pad_stick_moved`, the `look_angle` gate, pad-macro power) and `Tuning::stick_gate = 0.4` for the `cfg+0x154` consumers (`run_power`/`stick_bits_4e78`, get-up reselection, walk-stop test). Turn rates (240/150/600/180 °/s), the 135° turn-start gate and `AIM_TURN_RATE_DIV` 100 were already native. (3) **Dash rate:** `sprint_rate` 1.3 → **1.2** = `cfg+0xa8`, the per-layer rate for dash states 0xf–0x13 (§7.13/§7.16), so the dash is ~509 cm/s rather than the provisional ~550. Test `native_stick_deadzone_filters_drift_and_keeps_threshold_input` asserts both constants. Still open for feel: the 180° dash turn (BhB 44) is not played, the start-cancel plays the stop pair instead of row 1 `walk_to_wait` (motion unbound), `FUN_00ab5a30`'s request-priority chain is not ported, and camera stick/mouse rates + the PC key bindings are still viewer-side. Details: PLAYER_CONTROLLER.md "Input gates: 0.3 zeroing vs 0.4 activation" and "Open: 1:1 feel from BH6.exe".

> **▶ 2026-11-12 — WALK/RUN START-STOP IS DECODED AND THE START-CANCEL GATE IS PORTED. 107/107 `play`, no warnings.** Ghidra-MCP + `re6_sweep.py` only. (1) **The start/stop clip choice was never table data.** Rows 4/5 (`pl_act_walk`, tflags 0x0/0x1) point at `FUN_00ab7590`/`FUN_00ab7620`, row 6 (`pl_act_run`) at **`0x0`** — run is a state, never requested — and row 1 (`pl_act_walk_to_wait`) at `0xab7550`, mid-block. The evaluators only read "wants action N" bits in the input-intel block (`byte[intel+0x484+idx]`, per `docs/PLAYER_CONTROLLER.md:595`) and call three requesters: **`FUN_00a47840` → row 1, `FUN_00a47920` → row 5, `FUN_00a479b0(intel, idx, int)` → row 9 when the int is 0 else row 10**. All via `vtable+0xb8(row, 0, 0, -1, 0)`, so **`vtable+0xb8` = "request this action row"** — which closes that vcall for the whole family (the aim stubs' literal `0x2cb` is still the one odd call). (2) **`FUN_00a45a40(player)` = the start-cancel gate:** returns 1 iff `+0x5048 == 0` or (`+0x5048` ∈ **{1 walk-start, 6 run-start, 0xf dash-start}** && `+0xf58` ∉ **{5 walk, 7 run_stop}** && `(+0x3fc / +0x404) × 100 < 20`). So a release cancels a start **only inside its first 20 %**; past that the start latches. `+0x3fc` is the motion frame counter; `+0x404` is read as its length (inferred, noted in the doc). (3) **`FUN_00a45aa0(player)`** returns 1 iff idle or (`+0x504c` ∈ **{4 walk_stop_release, 9 run_stop_release, 0x17 dash_stop}** && progress ≥ 50 %) — the viewer's own phase codes; row 5 uses it to let a higher-priority request win before re-issuing the walk. (4) **Viewer** (`re6_archive/examples/play.rs`): `START_CANCEL_PERCENT = 20.0` + `start_cancel_allowed(phase, cursor, frames)` mirror the gate in phase terms (`1 | 6 | 0x0f` only — turn starts 0x0a/0x0c are **not** cancellable, matching native); `LocomotionPhase::wants_transition` no longer special-cases `DASH_START` (it now returns false for every start) and the call site ORs in `start_cancel`. Before this the viewer could not cancel a walk/run start at all and cancelled a dash start at **any** frame. New test `start_cancel_gate_matches_fun_00a45a40`; the two `DASH_START.wants_transition(Idle)` asserts flipped. **Stand-in:** the cancel plays the existing stop pair — row 1's motion is still unbound in the viewer. Not ported: `FUN_00ab5a30`'s priority chain (no request queue in the viewer) and the 50 % hold. Details: PLAYER_CONTROLLER.md "Locomotion start/stop — the start-cancel gate `FUN_00a45a40`".

> **▶ 2026-11-10 — BI-028 PRONE MOUSE-AIM FIX APPLIED IN THE VIEWER [USER RETEST PENDING].** 106/106 `play`. `re6_archive/examples/play.rs`: (1) turn clip 0xba/0xbc now gated on look input — new `Player::prone_look_hold` (`PRONE_LOOK_HOLD` = 4 frames, refreshed from `manual_look`), `update_prone_turn` keeps the current clip at rate 0 while held with no residual; (2) `PRONE_TURN_BAND_DEG` 6 → 1 so the body re-centres on the reticle (causes 1–2). Not changed: 428/433 camera snap branch (cause 3, already unbanded), mouse look quantisation (cause 4), `FUN_00dba740` deliberately not ported. Test `prone_turn_follows_camera_…` updated for the 1° band. Details: BUG_INVESTIGATIONS.md BI-028 "Applied", PLAYER_CONTROLLER.md Sweep 94 status.
>
> **▶ 2026-11-09 — PRONE MOUSE-AIM: THE NATIVE LEG-TURN CLIP IS GATED ON LOOK INPUT, THE VIEWER GATES IT ON A YAW RESIDUAL. RESEARCH ONLY, NO VIEWER CODE CHANGED.** Ghidra-MCP only, no traces, no tests run. (1) **New native object:** the aim controller is a pooled 0xff0-byte task (`player+0x4e50`, vtable `0x015b9378`, registered with `FUN_00f136e0(4,…)` by `FUN_00aa0b10`), with five registered stance handlers at `player+0x461c` (motion slots 5/7/7/6/4, callbacks `0x00a9f020/0a0/120/1a0/220` plus secondaries), a target picker `FUN_00aa08e0`, and the aim-point setter `FUN_00aa5790` that writes **`player+0x4ec0` = aim yaw** and `+0x4eb0` = aim point — so aim and facing are separate by design. (2) **`FUN_00dba740` decoded end to end: it is a direction-keyed *look warp*, not a prone rule.** While the look input is active (`+0x4e78` bit 0x20000) it adds yaw `tri(d)/90 · (aim?60:30)°/s` where `tri(d)=|||d|−90|−90|` and `d` is the look angle in degrees (`+0x4f40`), and, past `|d|>90` only, elevation `(|d|−90)/90 · 60°/s · 2`, weighted by `player+0x3aa8` (ramps up at 1.0/s, down at 0.5/s, seeded 0.5 when moving without aiming; `+0x4e78` bit0 = *move* input). It reads the **direction** of the input, so on K/M (`dirR = −atan2(mouseVec)·57.2958`) a vertical mouse stroke gets zero yaw assist and pitch instead — **do not port it to the mouse path.** (3) **BI-028 written** (`docs/BUG_INVESTIGATIONS.md`): `play.rs:12441-12448` keeps a 6° band and `play.rs:10646` gates the 0xba/0xbc turn clips on the residual, while native gates them on the look-input bit; with a mouse the clips therefore flick idle→turn→idle and restart at frame 0 (`pl.switch(next,10.0)`), and the band never re-centres, leaving the torso permanently up to 6° off the reticle. Also: 428/433 snap yaw to the camera with no band (`play.rs:12449-12453`), so every 427 edge jerks the body up to 6°. **Cleared:** `play_upper(moves,164)` really plays 165 (`equipment.rs:480`), so the aim torso is not swapped out; layer-2 resolution is exclusive, so no double torso. (4) **Recommended, not applied:** gate the turn on look input (+~4-frame hold), apply the camera delta in full, band → ~1°, keep 0.6 frames/deg — details in BI-028 and the new `PLAYER_CONTROLLER.md` **Sweep 94** section.
>
> **▶ 2026-11-05 — DASH WALL MOVE 13–20 + SPRINT GAP LEAP 74 IN THE VIEWER [USER RETEST PENDING].** 105/105 `play`, viewer check clean. (1) The console "bump then sprint along the wall" is `pl_act_dash_wall_move` rows 13–20 (motions 0xfc/0xfe/0x102/0x104/0x108/0x10a, rate 1.5, ±90° yaw by motion f17, exit straight into dash); stop rows 12/15/18 now play at rate 1.5 too. Stick-side sign is inferred — run `bash scripts/run_trace.sh 94` (rewritten to function-entry probes) to confirm. *(Superseded 2026-11-06: the sign is now settled statically — `a` is measured against the wall yaw and both conventions are positive-to-the-left, so no trace is needed; see PLAYER_CONTROLLER.md "Dash wall move 13–20".)* (2) s1200 roof squares: sprinting played the wall stop on the hole's 0x400 barrier; native auto-requests 74 `pl_act_down` tflags 0x10 (leap 0xf2 → land 0xf4), now `sprint_leap()`/`TRAVERSE_SPRINT_LEAP`, verified headless against all three traced request frames. (3) Map-interaction baseline: `probe_sbc_flags` table in COLLISION_FORMAT.md; ladders ungated from s1200 — `floor_checked_ladders` keeps 1/9/2 on s1200/s1201/s1202 (test `mercenaries_ladders_land_on_floors`). Details: PLAYER_CONTROLLER.md "Dash wall move 13–20" and "Sprint gap leap (74)".
>
> **Leap 74 refinement (later 2026-11-05):** viewer fell through the s1200 roof squares (centre floor ray saw the hole bottom). Now: yaw snaps to the face normal, placement face−47 (`SPRINT_LEAP_FACE`), unblended xz root, `sprint_leap_floor` lands on the far 10 cm rim, 0xf4 at f36.5, then floor-follow off the rim. Headless matches 083123 within ~2–20 cm (PLAYER_CONTROLLER.md "Refinement"). 66 drop now unblended xz too (landed 23 cm long → matches). 105/105.
>
> **▶ 2026-11-04 — THE cPlParam DEFAULTS ARE STATIC AFTER ALL: `+0xac`/`+0xdc`/`+0x16c`/`+0x170` READ OUT OF BH6.exe, NO LIVE SESSION NEEDED. RESEARCH ONLY, NO VIEWER CODE CHANGED.** Done through the Ghidra MCP server against the analysed BH6.exe (MD5 `f97da648154c8cd8d29d57a12b8103a1`, Ghidra 12.1.4), which retires the claim in the 2026-11-02 banner (item 5) and in the Sweep-77 list that these floats were runtime-only. (1) **The cPlParam ctor is `FUN_00e05930`.** Call site inside the sPlayer ctor: `0x005934cb LEA ECX,[EDI+0x4c]` then `0x005934d4 CALL 0x00e05930`, so the base really is sPlayer+0x4c and `cPlParam index = (sPlayerOff − 0x4c) / 4`. Every default is a plain immediate (`param_1[0x18] = 0x42200000`, `[0x24] = 0x3f800000`, `[0x48] = [0x49] = 0x41200000`), nothing is loaded from a param file, so the whole block is static. (2) **The index arithmetic is validated on eight defaults already in `PLAYER_CONTROLLER.md:1136`**: 0x5c=70 `[0x04]`, 0x60=135 `[0x05]`, 0x64=0.7 `[0x06]`, 0xa4=1.0 `[0x16]`, 0xa8=1.2 `[0x17]`, 0xe4=1.6 `[0x26]`, 0x154=0.4 `[0x42]`, 0x160=100 `[0x45]` — every immediate matches the documented value. (3) **Resolved values:** `+0xac` = `cPlParam[0x18]` = `0x42200000` = **40.0** (the cover probe height: native is 40 cm, the viewer's 60 cm was a guess); `+0xdc` = `[0x24]` = `0x3f800000` = **1.0**; `+0x16c` = `[0x48]` = `0x41200000` = **10.0**; `+0x170` = `[0x49]` = **10.0** (the very value `BUG_INVESTIGATIONS.md` BI-013 already used as `90° − 10 = 80°`, which independently corroborates the arithmetic); `+0xd8` = `[0x23]` = **1.0**. (4) **`+0xdc` is consumed as a float** — `0x00ab1957 MOVSS XMM0,[ESI+0x4f8c]`, `0x00ab195f MOV EAX,[0x017d0468]`, `0x00ab1964 COMISS XMM0,[EAX+0xdc]`, `0x00ab1978 JC` — so rows 309/313 read `player+0x4f8c < 1.0f` → 311/315 `weapon_fire` and `>= 1.0f` → 312/316 `piers_canon_fire`. The *constant* is settled; the *producer* of `+0x4f8c` (with `+0x4f4c` and `+0x13a1`) is still open, and that is now the only thing `scripts/run_trace.sh 77` should chase. (5) **MCP gotcha not to repeat:** `uvx pyghidra-mcp --gui --transport streamable-http` started without `--project-path/--project-name` serves an **empty** project and complains with empty data, not an error (`ghidra_list_project_binaries` → `[]`, `ghidra_decompile_function` → `Binary BH6.exe not found in project. Available binaries: []`). Always launch it through `scripts/start-pyghidra-mcp.sh` (project `RE6 Working`; BH6.exe already imported and analysed — 42810 functions, 4.25 M instructions). Decompiler-only work needs no GUI CodeBrowser.
>
> **▶ 2026-11-03 — SWEEP 77 IN-GAME CAPTURE: the Mercenaries knockdown chain is measured, and two of its five rows moved out of `StateOnly`.** 100/100 `play`. The campaign half of the sweep (309/313/317 ready-loop/ready-begin, 481 lying-down motion_ex, 493 gunemp-cover) **never fired** across two sessions — they are the gun-emplacement/bike family Mercenaries never exercises, so they stay `V=0` on purpose; do not spend another session on them without a campaign reason. The probe that broke the case open was a **10th probe with no `actions` key** (`trace_gdb.py:155` `wanted()` returns true when `actions` is absent), logging every `FUN_00a57490` call; each record self-names through the injected `action_f58`. Capture: `traces/re6-trace-77-20261029-000807.jsonl` (1248 records, 122 s, `hp` 1…900). **Chain, measured:** `581 buttobi_damage_common` (DmA slot 6: 8/9 → 10/11 → 88/89 → 16/17, blend 1, entered through a 30-frame blend to A0/A1) → `585 buttobi_damage_to_lying 0x40` (L0 **B36**, L2 **B37**, blend 10) → `427 lying_down_weapon_ready_loop` (L0 **A164** blend 10, L2 **A165** blend 20) → optional `433 weapon_fire 0x10` (L0 **A166**, L2 **A167**, blend 1, returns to 164/165 between shots) → `446`/`448 gets_up` (L0 **A198**, L2 **A199**, blend 20) → idle (A0/A1, blend 30). **427/433/446 were already bound with exactly those clips**, so the only viewer gaps were 448 and 585. Both are now bound in `ActionTable::default` (`examples/play.rs`, after the `StateOnly` chain so the later `catalog.bind` overrides the placeholder without re-adding a definition and keeping the damage-reaction priority 20 / `HigherPriority`); test `knockdown_chain_pairs_match_the_sweep77_trace` pins the clip ids and the odd-sibling pairing. **The `+0xf10 < 2` gate is measured, not inferred:** hp 550 → row **446** with `flags_4e78` bit 0x80 set, hp **1** → row **448** with `4e78 == 0`, and **both play the identical A198/A199 pair at blend 20** — so `FUN_00a4a9e0`/`FUN_00a5ae10` flips a behaviour flag (tflags 0x200000), it is not a second animation. The on-screen recovery meter is just the 433 → 446/448 hand-off; mashing does nothing but re-enter row **38**. **RETRACTION, and the reason to distrust my earlier 215 note:** row **38 `weapon_change`** plays `L0 A0, L2 A1, L4 A215 blend 1.0` — `WEAPONS.md` was right and `SWAP_CLIP = 215` (`play.rs:6350`) stays. Rows 39/41 are the `0x1000` arbiter arms which *forward* to 38/27 and 40/29, so the B27/B85 layer-4 poses seen in the earlier capture belong to that forward, not to a second swap pose. **Still open:** `581` (a four-stage DmA sequence, and 581 is bound nowhere at all) and `591 damage_gets_up` (DmA slot 6) — `MotionId::bank()` (`src/equipment.rs:419`) only accepts slots 0/1, so `BodyMotion` cannot express either; that needs a slot-aware body motion, not a one-line bind. Also open: what condition picks 38 vs 27 inside the `0x1000` arm. Collateral measured in the same capture (slot-encoded): 8 dash A78/B58/A79/B59 b20; 33 A87 b10 + A86 b5; 34 A91 b10 + A90 b10; 35 A93/A92 b10 → A98/A100; 36 A85/A84 b1; 37 L4 A213 b10 + A72/A73; 52 B200/B201 b10; 53 L4 B203 b10; 55 L4 B205 b10; 56 tablet_take_out L4 CoA 81→83 b10; 58 tablet_ready_end L4 A215 b1; 60 tablet_eat L4 CoA 85 b10 (hp 550→900, herb); 386 attack_ex AcA 16/17 b10; 591 DmA 16/17 b20. Rows 33/34 measuring A86/87 and A90/91 is independent proof that **the coverage doc's "ready loop" label on 309/313 was the error**, not the viewer. Notes: `.pi/trace77-knockdown.txt` (gitignored scratch).
>
> **▶ 2026-11-02b — TIER-1 ITEM 4 DONE: one real robustness bug fixed, THREE of the four "viewer-only approximations" turned out to be stale docs, each now guarded by a test.** 99/99 `play`, 135 lib + 1 ignored. (1) **`Moveset` bank positions were keyed on which files exist on disk.** `Moveset::load` (`src/equipment.rs:507`) pushed a stance bank only when `<prefix><set>.lmt` existed, but `upper_slot_bank` (`examples/play.rs:6724`) indexes them positionally (`0 => a.get(1)`, `2 => a.get(2)` …). Real data: `uWp1030` (Lightning Hawk, stance `["Hg","Ma"]`) ships `MaA` with **no** `MaB`, so `a = [BhA, HgA, MaA]` but `b = [BhB, HgB]` and slot 3 silently resolved to nothing instead of "authors no such clip". `load` now pushes an empty `Lmt { version: 0, blocks: Vec::new() }` for a missing file, so positions always track `w.stance`; an empty bank authors nothing, so `bank_upper_clip` → `None` → the `[s+2, s, s+8]` fallback behaves exactly like native `FUN_00a459d0`'s "does this bank author the clip" test. Test `stance_banks_stay_positionally_aligned_with_the_stance_list` (1010/1020/1022/1030/1031/1080 → `a.len() == b.len() == 1 + stance.len()`). (2) **Idle turn 94/96 was already wired.** `aim_turn_clip` (`play.rs:2255`) is `(yaw_delta > 0.0) != mirrored`, which is `FUN_00a49d79`'s `0x5e + 2*(dir>0 ? 2f21!=0 : 2f21==0)` exactly; four-quadrant test added. (3) **Direct finger keys were already mirrored** — `pl.hand_mirror.mirror(&raw)` (`play.rs:14053`) reflects them onto the counterpart joints (24..39 ↔ 40..55); only the comment above it still said "skipped". (4) **The GL `Gl` stance bank was already used by the fire animation.** `Moveset::upper_clip` searches the stance banks **last-first**, so for `1080` (`["Ar","Gl"]`) `GlA`'s 61-frame block 85 wins over `ArA`'s 31-frame one — matching native `FUN_00a459d0`'s `s+2` before `s`. Test `fire_clip_resolves_through_the_last_stance_bank` also pins the reverse case: the Lightning Hawk's `Hg` stance authors no block 85 at all, so `MaA` (47 frames) supplies it. Collateral: the retired FOR-LUNA "remaining approximations" list in `ANIMATION_FORMAT.md` §7.11 was 3/4 stale — only the native left-hand placement table (weapon vt+0x1c0) and the pose-mirror evaluator remain genuinely undecoded.
>
> **▶ 2026-11-02 — TIER-1 TEST SWEEP: the permanently-red lib test is green, and the aim-waist blade now has a numeric guard. TWO TESTS ADDED/FIXED, no viewer behaviour changed (the aim block was extracted into a pure helper, same logic).** 99/99 `play`, 133 lib + 1 ignored. (1) **`limb_attach_locks_hands_at_full_weight` could never pass.** It asserted `weight == 1.0` for `pl0000BhB` block 1, whose bone-252/253 usage-2 track is authored 8-bit (`8/255, 248/255, 227/255, 13/255` at frames 0/7/35/43 → 0.958/0.940/0.923 at the tested frames 12/18/24). Native is now confirmed rather than inferred: `FUN_0063ad50` @0x0063aecb compares component **`.x`** of that usage-2 sample against `0x015110a0` = `0x34000000` = FLT_EPSILON with no rescale, and uses it straight as the slerp (rotation) / lerp (translation) fraction. So the port reading `u[0]` with no `.y` gate is correct and "full weight" is not a state this clip has. Renamed `limb_attach_blends_hands_by_the_authored_weight`; it now asserts the authored envelope (0.90..0.98) and that the wrist lands on the `1 − w` residual of its own pre-attach gap instead of a flat 1 cm. (2) **Aim waist pinned** (`aim_waist_survives_the_strafe_change`). Inventory across all four player LMTs (`BhA`, the 1010 stance bank, `BhB`, its stance bank): **every joint-1 (waist) track is on an ODD block; even/lower blocks author none at all**. The aim lowers 84/86/88/90 and the strafe rows 94/96/98/100/102/104/106 are root+legs only, and 95/97/99/101/103/105 **do not exist in the file** — the strafes have no odd sibling block, so nothing in the pair authors joint 1 after a strafe change. The blade is `pl0000BhA` block 91, 44.0° off bind. (3) **Collateral finding — two overlay constructors disagree about the pelvis.** `Moveset::upper_clip` (`src/equipment.rs:467`) deliberately drops `bone_id == 1 && usage == 0` (the 2026-10-29 hip-reload-185 torso arch), but `bank_upper_clip` (`examples/play.rs:6738`) strips only bone 255, and `refresh_layer_pair`'s slot path uses the latter — so for the aim stand the slot-resolved overlay is the *same* block 91 **with** its waist track, i.e. the strip that fixed the reload arch is bypassed on that path. The blade only reaches the pose through it (which is why the cache works at all), so the strip is not uniformly effective; whether the 185 arch returns on the slot path needs a game session, not more reading. (4) **Decision recorded, not guessed:** `hold_aim_waist` still writes the cached blade at full weight and ignores `pl.fade`/`pl.upper_fade`. Unreachable on the stand → strafe path (the stand pair authors the value the cache holds); the reachable pop is re-aim after releasing aim while walking, and a `ponytail:` comment on the helper names it plus the upgrade (blend by the layer weight if a trace shows it). Tier-1 item 4 (the four viewer-only approximations: `Moveset::b` B-bank shift, idle turn 94/96, finger keys under mirror, unused `Gl` stance bank) was **not** started in this pass — it is done in the ▶ 2026-11-02b banner above: one real bug, three stale doc claims.
>
> **▶ 2026-11-01 — LIE-POSTURE RETARGET (`dwn-*`) IMPLEMENTED; the last documented §7.10 retarget hole measured shut.** `FUN_00a56180` swaps the *whole* `std-*` group set for its `dwn-*` twin when the lie bit (`player+0x4e68` bit 4) is set, not just the waist. `bevy_bridge::IkRetarget` now builds both sets (`from_base`) and `IkRetarget::lie()` selects the lie variant; `layer()` recurses so layer samplers still omit the waist. Wired in `examples/play.rs` via `Player::low_posture()` (`combat::is_low_posture_action`) at all three retarget samplers (`retarget_for_pose`/`retarget_for_layer`). Authored effect: `dwn-waist-trans` is `(0,0,0)` vs `std-waist-trans` `(0,-5.587,0)` — a body on the floor takes no 5.587 lift (prone torso sits 5.587 cm higher, hip Y 3.906 → 9.493 on BhA 164/Helena; toe IK targets are model-space so the feet stay planted) — plus toe target `1.1 → 0.8` in Y and wrist `0.97 → 0.92` in Z; `dwn-upv-rot` is identical to `std-upv-rot`. Test `lie_posture_selects_dwn_retarget_groups`. Two open items closed by measurement instead of code: the **track-251 gain gate is inert** (`examples/probe_rt251.rs`: 167 track-251 tracks, every usage-2 value `(0.3,0.7,1e-12)` → 3rd component 0 never exceeds the 0.9 literal, which is the `FUN_005e1a20(0xfb,2,…)` record's 4th u32, not `DAT_01734744`) and the **§7.23 "toe u0 without a u1 track" case is unreachable** (`examples/probe_toe_u0.rs`: rotation-only 0, rotation+target 316, target-only 0). `link` (writer of `+0x4314/+0x4318` untraced) and `water-effector` (no water state) remain unmodelled. Details: `ANIMATION_FORMAT.md` §7.10 / §7.23.
>
> **▶ 2026-10-31 — `std-upv-rot` (the aim/limb roll) + mouse look is a synthesized stick. TWO IMPLEMENTED FIXES, 97/97 play tests pass.** (1) **Helena's aim pose is fixed**: `PlayerBase base.XFS` `std-upv-rot` was listed as "not modelled" and it is the group that rolls the *limbs* — mode-1 items on 11/6 (upper arms) ±16°, 20/16 (thighs) ∓6°, 22/18 ∓3.2°, pre-multiplied in *parent* axes. Without it every retargeted body (ids 1/5/6) aimed from an un-rolled shoulder, which is the "points off to the left" report; the head looked wrong because of the 15° free-camera yaw offset, not the rig. Now `IkRetarget::limb_rot` is applied by `pose_layer_rt` after the waist shift and before the IK solvers, **base poses only** (`IkRetarget::layer()` inherits the rolled chain; re-applying doubles the ±16°). `LIMB_ROT=0` A/B. (2) **Mouse look had no native path at all**: `FUN_0045ea40` synthesizes the mouse into a right-stick axis (delta ×600, clamped to int16 ±32767) and `FUN_00ac1c00` stores it as the ordinary look fields, so the `.3` knee, the ≤0.3 power gate, the 3 rad/s cap and the aim ½ all apply; the viewer was doing `cam.yaw -= delta.x * 0.003`. Now `mouse_look_stick` + `MOUSE_AXIS_PER_PX` (600/32767) feed the stick path, `MOUSE_SENS=<gain>` (1.0 = native) scales it, and the `.4` movement dead zone stays pad-only. Full stick = 55 px of delta in one frame. Details: `BUG_INVESTIGATIONS.md` BI-027 and BI-018 follow-up, `PLAYER_CONTROLLER.md` "Keyboard/mouse look is a synthesized stick", `ANIMATION_FORMAT.md` §7.10 retarget bullet.
>
> **▶ HYDRA SUPPORT HAND — SOLVED FOR GOOD (2026-10-28). READ `WEAPONS.md` "Hydra support hand — DO NOT" BEFORE TOUCHING HELENA'S LEFT HAND.** The left hand is a **pre-posed body mesh part**, never a finger pose: `FUN_00a66f10` reads the shape selector (`player[hand+0x113e]`, track 250, `-1` → the `0x176ca68` default pair from the weapon row's hand type), calls `FUN_00a66dc0` (clears that hand's shape bits **and hides the finger-boned hand mesh**), then sets bit `part = 0x176c908/0x176c960[shape]` in `player[(part>>5)+0x4d]`. Both tables are **0-indexed `uint32[22]`**; Hydra (type 3) = `0x176ca68[3] = (6,7)` → right part **40**, left part **43**. Part **41** is wrong (it is left shape *6*, the mirror of the right trigger grip) and burying the fingers in the forend is what it looks like. The viewer implements this natively (`HAND_SHAPE_PART` / `HandShapeParts` in `examples/play.rs`, `equipment::GRIP_IK_OFF = [1022]`, shape selector must be > 0). The wrist is held at the **traced** native transform to the joint-9 frame — `equipment::NATIVE_SUPPORT_HOLDS` = j14 `(-35.98,-7.00,0.91)` cm / quat `(-0.3458,-0.4500,0.7871,0.2418)` for Helena — because the shared idle/walk clips put the support wrist-IK target 5 cm further along the weapon (aim already matched, so aim needs no hold). Verified numerically (`WEAPON_HAND_TRACE=1` → `rel -35.98 -7.00 0.91`) and by screenshot; the native game does not penetrate, so any pose whose fingertips are cut off by the forend is a viewer bug, **not** a reason to open the hand. Never use relaxed shape 1 / `SupportGrip` wrist refits / `GRIP_ANCHOR`. Related trap: `finger_hinges` takes the shared left-thumb axis partly from the fitted `HYDRA_LEFT_SHAPE7`, so refitting that constant re-aims the finger curl for every solved weapon (it regressed 1011/1080 on 2026-10-27); it is now pinned by `play` test `left_thumb_hinge_source_is_pinned`. Details: `WEAPONS.md` §"Hydra support hand — DO NOT", `BUG_INVESTIGATIONS.md` BI-025.
>
> **▶ 2026-10-26 — MERCENARIES LOADOUT + APPEARANCE, BREAST PHYSICS, F7 CHARACTER MENU.** (1) **Helena's third weapon**: the Mercenaries kit table in BH6.exe is at **`0x1797450`** (`0x70`-byte records keyed `costume<<8 | chara`; xref `0x1798410`, duplicate list `0x1797b50`) — Helena `0x0001` = `0102`(1011 Picador) `0010`, `0106`(1022 Hydra) `0003`, `1112`(1080 **grenade launcher**) `00c0`; Leon `0x0000` = 1012+1020; plus every other character. `COSTUME_LOADOUTS` is no longer provisional (`WEAPONS.md` "Loadout"); `ammo_item(1022)` corrected 8 → **30** (`020e`), the GL (`uWp1080`, stance `Ar`/`Gl`, icon cell 23, hand type 6 → shapes (12,13), native mount male (-20.1,-2.2,9.5)/female (-19.7,-2.2,8.25)) has no reserve row. Captures: `CHAR_ID=1 WEAPONS=1080` seats it in the right palm with the left hand on the foregrip — no new grip trace needed. (2) **Mercenaries outfit**: the player models are the plain `Usa` archives (portrait table `0x1797302`: costume key 0 = `LeonUsa`/`HelenaUsa`; no Merc stage arc carries a player `.mod`). The game simply does not draw three campaign props there — Leon's **earpiece** (head part id 6), Leon's **undershirt** panel (body slot 2, the orange V; hiding it gives the bare chest the game shows) and Helena's **necklace** (body `pl0100_25_acs` slots 0/6) — which is why her portrait keeps the necklace. No native parts-disp flag exists for it, so `visible_meshes(..., hidden_parts, hidden_slots)` hard-codes it for Merc stages + the `Usa` default (`MERC_HIDE=0` = A/B); test `merc_hide_drops_necklace_and_earpiece`. (3) **Breast physics**: `pl0100.ctc` groups 2/3 (bones 120→121, 122→123, spring 0.1, ζ≈0.32, cone ±22.5°, gravity -300) are the breasts, not "collar flaps" (`ANIMATION_FORMAT.md` §4.5 corrected). The port was already faithful to `FUN_012067d0`; the two viewable differences were viewer-side and are fixed — free nodes now **interpolate between fixed 60 Hz steps** (`SimNode::prev_frame`, slerp by `accum/step_time`) instead of stair-stepping on >60 Hz displays, and `animate_chains` builds the pose from the **current** local `Transform`s (was one frame of lag behind the body). (4) **F7 trainer rewritten** (`examples/play.rs`): cheat-console foldable sections (Player state / Movement / Debug / **Character**) with a 12-slider grid — gravity / spring / damping / swing limit × Bust / Hair / Accessory — as multipliers over the shipped `.ctc` (`ChainTune`, `ChainSim::tune`, 1.0× = game values, Enter resets, clamp 0–max). Cursor navigation (Up/Down, Left/Right, Enter), the old hotkeys stay single-implementation (virtual key presses). Lib 126 tests (+1 ignored). **Not done**: the GL's `Gl` stance bank is unused by the viewer's fire animation, and the necklace chain (bones 170–172) still simulates with no mesh to move in Merc.
>
> **▶ SWEEP 107 (2026-10-27) — FRONT-END MENU MAP CONFIRMED LIVE; FOLLOW-UP TRACE POSTPONED. RESEARCH ONLY, NO VIEWER CODE CHANGED.** (1) **The `rowmap` trace ran** (`traces/re6-trace-rowmap-20261027-150607.jsonl`): main-menu row labels, row → handler pairing and the page each row leaves in `uIdMenu+0x220` are now trace-verified (new **[T]** evidence tag) — `0x01` PLAY GAME, `0x29` GRAPHIC SETTINGS, `0x0c` OPTIONS, `-1` CREDITS/RECORDS, `0x12` SPECIAL FEATURES, `0x2a` QUIT; row 6 STEAM STORE is greyed and never reaches the dispatch at `0x00d292c6`. Full table in `docs/UI_SYSTEM.md` §11. (2) **Two corrections that matter for the port**: `page = -1` means "this screen has no uIdMenu text pool" (do not clamp it to 0 — CREDITS and RECORDS would go through the default label handler `0x009c3d10` and get their text overwritten), and `0x29`–`0x2c` are *not* OPTIONS sub-pages but main-menu sibling screens (`uIdOption16` GRAPHIC SETTINGS, `uIdOption17` QUIT) — `docs/UI_TEXT_MODEL.md` §11.4. The old `[P]` guess "PLAY GAME row 1 = SKILLS" is dead: the row is **DOG TAGS**. (3) **[POSTPONED — user asked to defer this on 2026-10-27]** Sweep 108 (`scripts/run_trace.sh rowmap`, now 16 probes including a per-frame page sampler at the label pass `0x009c4db0`) is wired and validated (`python3 scripts/re6_sweep.py rowmap --groups-only` → PASS) but **has not been run**: it would page-map GRAPHIC SETTINGS' ten rows, OPTIONS' nine rows + five sub-screens + both bindings screens, DOG TAGS, EXTRA CONTENT's AGENT HUNT / MERCENARIES / NO MERCY, and COLLECTIONS / CUTSCENES. **Nothing depends on it and nothing is blocked** — resume whenever; `scripts/run_trace.sh --list` prints the in-game prompt.
>
> **▶ SWEEP 104 (2026-10-28) — VIEWER GUNFIRE: SHOT SE, MUZZLE FLASH, SHELL CASINGS, IMPACTS, CAMERA KICK.** Every weapon-motion-2 start (aimed, prone, cover fire) now fires presentation in `re6_archive/examples/play_fx/gunfire.rs` (included from `play.rs`; `Player::shots` counter bumped in `start_weapon_animation`). (1) **Sound**: new `src/sound.rs` decodes `.spc` (SPAC, MS-ADPCM) and `.srq` (SREQ) — **`docs/SOUND_FORMAT.md`**; shot = srq request 0 + its chained layers [INFERRED], rendered once to 48 kHz stereo and played through a custom Bevy `Decodable` (`Pcm`). Probe: `probe_se <srq> <req> [out.wav]`. (2) **Shell**: native `FUN_00e49a90` → `FUN_00cc99b0` spawns the casing from weapon joint **102** when weapon motion frame ≥ table frame; table `DAT_0180d0b0` recovered by emulating `FUN_014c0fe0` (1012: type 0, frame 2, vel (−200,100,−50) ±30 cm/s); casing model `Game.arc` `sm5900` parts 0/1/2. (3) **Muzzle**: joint **101**, bore = joint −X; flash/plume/smoke from atlas `tx0008_BM` + 0.06 s point light (EFL `maz_00` not decoded → approximation). (4) **Impact**: camera ray vs stage collision → sparks + puff + `snd_mtr01` ricochet 10–14. (5) `cam.hipfire_recoil` is now set per shot. Verified by screenshots (`WEAPONS=1012|1020 AUTOAIM=1 AUTOFIRE=1.5 FIRE_TRACE=1 SHOT=… SHOT_FRAME=182,…`; shots at update 91/181/271). Tests: lib 123 (+1 ignored), play 91. **Not done**: ammo, enemy hits/damage, quick shots 45–51, EFL playback, 3D audio. Details: `COMBAT_MECHANICS.md` "Gunfire presentation", `RESWEEPS.md` Sweep 104.
>
> **▶ SWEEP 103 (2026-10-27) — UI TEXT PIPELINE CLOSED: POOL ALLOCATOR, RECORD LAYOUT, PER-CLASS RESOURCE ROOTS. RESEARCH ONLY, NO VIEWER CODE CHANGED.** Extends `docs/UI_TEXT_MODEL.md` (§8). (1) **One inherited method does all text setup**: `uIdCBase::SetMessageSource` `0x0097ca40` = method slot **18** of *every* Id class (its address appears as the 19th dword of 82 class tables, so nobody hard-codes it) [C]: releases old `+0x208`, stores the new message source (`+0x208` is a **pointer to the gmd manager**, correcting Sweep 102's "flag" reading; addref `FUN_00f34b50`, release `FUN_00f34b60`), sets `+0x1fc = *(int*)(msgSrc+0x7c)` (#messages), then `n = virtual slot 20` (GetTextSlotCount), `+0x1f8 = n`, allocates `n*0xa0+0x10` (header dword = n at `base-0x10`, hence the dtor's `[ecx-0x10]` test) and constructs each 0xa0 record with `FUN_00d7d600`. **Slot 20 per class**: `uIdCBase` `0x00bd2e30` → 0, `uIdMenu` `0x009c2630` → **0x32d = 813** slots, `uIdExtra` `0x0098c730` → **0xbc = 188** slots. (2) **Full 0xa0 text record** from ctor `FUN_00d7d600` (record vtable `0x016ae184`) [C]: `+0x00` vtable, `+0x04` flags (bit0 = code-set position), `+0x08` u16 msgId, `+0x0a` u16 resolved index, `+0x0c` **colour = `DAT_0179e69c` 0x00FFFFFF**, `+0x18` = **0x100** (1.0 in 8.8 scale/line-height), `+0x20/24/28` position A + `+0x2c` w, `+0x30/34/38` position B (move start, for lerping), `+0x40/44/48` **scale = (1,1,1)** (`DAT_017a6930..38`), `+0x50..+0x8f` **4×4 transform = identity** (`DAT_017a69e0..`), `+0x90` byte. Everything a renderer needs — colour, scale, matrix, two positions. (3) **Per-class resource roots** [C]: slot 21 returns a class constants block = string + floats; slot 19 returns the `data\id\…` root. uIdMenu: slot 21 `soft\id\common\menu` followed by `0.4603, 29.5, −48.5, −41.0` then `effect\sdl\menu\menu_12`; slot 19 `data\id\jpn\menu360` followed by **5.1439** and **5.1** — i.e. the cursor row pitches decoded in Sweep 102 are per-class literals stored next to the path. uIdExtra: slot 19 `data\id\jpn\extra\extra360_dlc`; slot 21 `soft\id\jpn\extra\extra` **or** `…\extra_dlc` when `sGameMan+0x48 > 2` → the Mercenaries/No Mercy panels come from the **DLC** set after that point. (4) **uIdMenu overrides only 9 of 24 method slots** (diff vs `0x01598db8`): 0 dtor `0x009c2930`, 4 GetDTI `0x009c2620`→`0x017e57d4`, 5 move, 8 cleanup `0x009c5110`, 15 **ReleasePageAssets** `0x009b8bf0` (per slot `+0x400…+0x440`: `asset+0x10 &= ~0x2000`, call `asset->vtbl[0x3c]`, null the slot), 17 stage thumbs, 19 fade gate `0x009b9150` (`DAT_017d0564` ×4 probes), 20 GetTextSlotCount, 21 root string. Everything else (input, layout, text draw, transform) is inherited → porting the menu system = 9 behaviours + one base text renderer. (5) **Correction**: the 5-row list layout runs along **X** (20.0 → +14.7628 → +10.2354 = 20/34.76/45/55.24/65.47), y = **−24.5159**, z = **−110.999**; slot 0 at (0,0,−648.2406); slot `0x263` follows `DAT_0186dd80/84/88` with z−31. `FUN_009bb030` writes the *same* slots `0x226`/`0x227` five times (only position changes, last wins) → geometry trustworthy, slot assignment is not the per-row binding. (6) `uIdBase` ctor `FUN_0097d330` holds two **identity 4×4 matrices** at `+0x170` and `+0x1b0`, `+0x160 = 0x100`, `+0x204 = 1.0`, self-registers via `FUN_00f12370(DAT_0186e5f4, this, 0, 0)`. **Next:** per-screen text slot maps (which slot each screen writes, now that the record is known), the `this+0x78` runtime dump for the `& 0xfff` id space, and row→action via `0x00d29176`/`0x00d291b4`/`0x00d292c6`.
>
> **▶ SWEEP 102 (2026-10-27) — UI TEXT + MENU-ITEM MODEL: GMD FORMAT SOLVED, MAIN MENU DECODED. RESEARCH ONLY, NO VIEWER CODE CHANGED.** New **`docs/UI_TEXT_MODEL.md`** (companion to UI_SYSTEM.md; answers its §8 #1-partial, #2, #3). (1) **Text is a pool of 0xa0-byte records, not a part** [C]: `FUN_0097d5e0(this, msgId, slot)` writes `{+0x08 i16 msgId, +0x0a u16 resolvedIndex}` at `*(int*)(this+0x214) + slot*0xa0` (bound `slot < *(uint*)(this+0x1f8)`), `FUN_0097c1e0(this, xyz, slot)` sets `rec+0x05 |= 1` (code-set position flag) and `rec+0x20/24/28 = xyz`; pool lives in `uIdCBase` (0x220, ctor 0x0097d330). `FUN_00f49510(msgId)` = id→index over a stride-0x30 table at `this+0x78`, count `this+0x7c`, match `(entry & 0xfff) == msgId`, **miss → 0**. (2) **`.gmd` format decoded** [C]: 7 dwords (`'GMD\0'`, 0x00010202, lang, file hash, 0, **count @0x14**, 0) + `count` × u32 **pool offsets** (0xFFFFFFFF = unused) + NUL-separated UTF-8 pool at `0x1C+4*count`; **message id = index + 1** (id 0 = "Yes" = the lookup-miss string). Verified: mes_system 1643 used / 2814 ids (15 Chapter, 16–20 Leon/Chris/Jake/Ada/Prelude, 19 Ada, 25 Jake, 26 Sherry, 155 `<ICON BTN_A>`, 2511 costume unlock text), mes_file 4734/4748 (64 `Combo Bonus +`, 65 `Limit Breaker`, 550 `Default dog tag.`), mes_stage05 11799 ids. Markup: `<COL RRGGBBAA>…<COL FFFFFFFF>`, `<ICON BTN_A>`, `\r\n`. **New tool `scripts/ui_re/gmd.py`** (`--self` self-check passes). (3) **Menu row = data**: `FUN_009c0210(this, index, labelId, iconId, alt, state)` → row record `this + index*0x18 + 0x264` (`+0x264 label`, `+0x268 state` clamped 0/1/2, `+0x26c icon`, `+0x270 alt`), max 13 rows (`0xd`), behind sId thunk `FUN_0055f260` (menu obj in `DAT_017cf478`, guard `+0x4550`). `uIdMenu::setItemCount` 0x009c01d0 clamps to 0xd; `setCursor` 0x009c0270 gates on `DAT_0159be18[page] >= 0`. (4) **Main menu = page 0, 8 items** [C]: `0x00a04f60` sets `+0x4c = 8`, seeds cursor from `sGameMan+0x38`, fires thunks (page 0 / count 8 / cursor) then `0x00a01e60`: `state = ((*(uint*)(this+0x50) >> i) & 1) ? 0 : 2`, label = `byte[0x01766e38 + i]` (= bytes `00..07`, row kind ids), and **row 6 forced to state 2 when `FUN_00528d90()` ≠ 0 = Steam not running/logged on** → row 6 is the online-only entry (UI_SYSTEM §8 #3 answered: rows vanish via the `+0x50` mask bit, not via ids). (5) **`FUN_009b9240` = cursor highlight effect spawner** [C]: per-page anchor table `0x0175c0c0` (stride 0x10 `{x,y,z=-80}`, page 0 = (12.4457, 4.874)), `y = table.y − cursor*5.1439` (page 0x26 special pitch 5.1 when `sGameMan+0xac == 0x50`), spawns 2× `effect\e2d\009f\rt009f_00..03` (`06/07` for page 0x26), keeps the first, kills prior pair at `+0x4c4/+0x4c8`. (6) **uIdMenu asset slot map** from cleanup `FUN_009c5110`: `+0x400 + 4k` k=0..16 (17 slots), effects `+0x4c4/+0x4c8`, extra child `+0x4cc/+0x4d0`; per-asset life state `asset+0x10 & 7` ∈ {1,2} = alive. (7) `FUN_009bb030` is the shared 5-row list layout (x −24.516, z −110.999, y 20 / 34.76 / 45.0 / 55.24 / 65.47, slots 0x226/0x227 ↔ msgs 0x41/0x40), not a per-page map. (7) **`FUN_00a01ee0` is NOT the row→action map** [C]: it is the **unlock-notification reveal** ticker — state `+0x39` (0…10) → jump table `0x00a020c0`, walks the 16-bit `+0x3d8` badge mask (`mov eax,1; shl eax,cl; test [esi+0x3d8],eax`), two timers `+0x3e0/+0x3e4` driven by frame delta `DAT_0186e1b4+0x10234`, thresholds 0.1 / 60.0 / 1.0; `FUN_00a032a0` is its reset (zeroes `+0x160..+0x178, +0x3d4, +0x3d8`, rebuilds the mask from `DAT_017cf454+0x1008`). (8) **Front-end screen router decoded**: `cDemoStartUp::move 0x00d29050` dispatches state byte `+0x5` (0…0x5b) through byte table `0x00d29354` onto a **10-entry** dword table `0x00d2932c` = {0xd29073 (states 0,2), 0xd29176, 0xd291b4, 0xd292c6, 0xd2922b, 0xd29232, 0xd2923b, 0xd290c9, 0xd2924c, 0xd29327 (default)}; handler 0x00d29073 then dispatches `DAT_017cf454+0x5c` (1…0x12) via byte table `0x00d293c0` = `00 01 00 02 03×15` onto {0xd290c5, 0xd29090, 0xd290fd, 0xd29153} — i.e. the whole front-end is two static tables. **Next:** row→action via handlers 0x00d29176/0xd291b4/0xd292c6 + uIdMenu cursor `+0x22c`/result `+0x228`, per-screen label setters for StartUp01/02/30/31/32 (callers of 0x0097d5e0 in 0x009a0000–0x00a30000), runtime dump of `this+0x78` to settle the `& 0xfff` id space.
>
> **▶ SWEEP 101 (2026-10-27) — UI BASELINE: FRONT END → MERCENARIES PATH + HUD MAP. RESEARCH ONLY, NO VIEWER CODE CHANGED.** New **`docs/UI_SYSTEM.md`** (read it before any menu/HUD work). (1) RE6 UI is the **"Id" unit system**, not rGUI: each screen = `uIdBase` unit + `data\id\…\*.mod` whose **bones are UI parts** + `.mrl`/atlases + **`rIdAnim`** (ext `0x3B5C7FD3`, XFS — already parses with `xfs.rs`). Logic screens (`uIdStartUpNN`) drive one visual `uIdMenu` (vt 0x0159ca58) via sId thunks (setMenuPage 0x00560460, item count 0x0055f240, cursor 0x0055f2a0). (2) **Full native path for the milestone decoded** [C]: `cDemoStartUp::move` 0x00d29400 → main menu 0x00d29050 (StartUp00, sGameMan+0x38) → PLAY GAME 0xd28eb0 (StartUp01, +0x40) → EXTRA CONTENT 0xd28a50 (StartUp02, +0x48: 0 Agent Hunt, **1 Mercenaries, 2 No Mercy**, 3 Survivors, 4 Onslaught, 5 Predator, 6 Siege) → Merc driver 0xd2b120 (`+0xac = 0x1e / 0x50`; StartUp30 top menu → +0x50: 0 Solo…5 Leaderboards) → SOLO 0xd2a4e0: **StartUp31 stage select** (writes +0x3e50; unlock mask FUN_00563a00) → **StartUp32 character select** (writes +0x87c) → launch (FUN_00d29ea0 + FUN_00540570). (3) **HUD builder `FUN_00a4b4c0`** (uPlayer vt slot 5 0x00acedb0): Life/Gadget/ArmSelector/WpSlot × 5 variants from `FUN_0054f9f0` → `Gadget00..04.arc` (Leon/Chris/Jake/Ada/Agent Hunt by emblem); assets `vital_0N`, `os_360_0N`, `itslot_0N`. Mode HUDs (uIdMerceUI etc.) spawned at stage start by `FUN_0046ee80`. (4) **Corrections to Sweep 96:** vtable 0x01520f28 = **sBioStorage** (rich-presence owner), not the menu object; `FUN_00471e00` is the stage-start path (calls 0x46ee80), not a title dispatcher. (5) RE tooling preserved in `scripts/ui_re/` (pefile+capstone; `dti_all.json` = 3372 MT classes with size/ctor/vtable). Next: UI_SYSTEM.md §8 #1 (uIdMenu page→part/anim map) and #2 (gmd text binding), then a runtime trace to confirm fields.
>
> **▶ SWEEP 100 (2026-10-26) — IDLE AFTER MOVING, VISIBLE BLINKS, SPEC MASK + ENV CUBES.** (1) Walk/run stops never returned to idle (only dash did) → fixed in `play.rs` `player_move`. (2) Blinks were "verified" but authored dips are partial (≤0.62 u; 1.0 u closes the lid) and the native head class has no blink driver (`re6_sweep.py face`), so `face.rs` adds an [INFERRED] blink overlay (`NO_BLINK=1`). (3) `tex.rs` parses cube layout `0x6000` + RGBA16F; shader features `spec_mask`/`env_map` (`re6_surface.wgsl`, `NO_RE6_SPEC_MASK`/`NO_RE6_ENV_MAP`). Tests: lib 121 (+1 ignored), play 91. **Lessons for agents:** (a) a frame number in a note is meaningless without its clock — face = 30 fps, `play` updates = 60 Hz, so `CAP_FRAME=N` = face frame N/2; (b) "the data contains X" is not "X is visible": measure the visible threshold (FACE_POKE) against the authored amplitude; (c) a doc's decoded layout is only [C] once its size arithmetic reproduces every corpus file size (Sweep 99's cube prelude didn't); (d) state-machine fixes need a trace of every branch (walk, run, dash), not just the one reported; (e) when native RE finds nothing, pin the negative result as a `sweeps.py` entry so the next agent re-checks instead of re-searching. Full entry: `docs/RESWEEPS.md` Sweep 100.
>
> **▶ SWEEP 97 (2026-10-26) — FACE BANK PLAYBACK (IDLE BLINKS) + NATIVE COLOUR CORRECTION.** (1) **Faces were frozen** because nothing ticked `motsoft/<head>FaA.lmt`; new `re6_archive/src/face.rs` (`FaceLayer`) poses every head part (`prig.socket.is_none()`) from the `…FaA` bank in **its own** `motsoft/` dir — the same one-bank-per-head pairing the native head table at `0x015c3c90` encodes, but derived from the asset tree instead of the table. `play` runs `animate_player` → `animate_face` → `animate_chains` (chains read posed face joints) and `tick(0)` under `PAUSE`; `FACE_BLOCK=<idx>`, `NO_FACE=1`. Blinks verified headless (eyelid joints 121/122 as a y dip, Leon 242–258 & 530–537, Helena 127–135/531–536/547–553/583–588; `CAP_FRAME=247` vs `200`), probe `examples/probe_face_blink.rs`. Unresolved: native state → face-block selector, face blend weights, eye-gaze targets; personal banks (`pl0100PeA.lmt`) are not played. (2) **Colour correction** decoded (`FUN_00f780f0` builder, `FUN_00f80dd0` compose, row-vector 4×4 `out = [r g b 1]·M`) and implemented as a mod-replaceable fullscreen pass, `re6_archive/src/color_correct.rs` + `shaders/re6_color_correct.wgsl` (shader feature `"color_correct"`), `NO_RE6_COLOR_CORRECT=1`, `CC_BLEND=<0..1>`. Placeholders: `mGamma`→`pow` (constant uploader untraced, approved 2026-10-26) and no depth ramp. Full entry: `docs/RESWEEPS.md` Sweep 97. **Next graphic parity candidates (in data already parsed):** `mBloom` (threshold .4, color (2,1.86,1.67), dispersion 1 — shader math undecoded), `mHeightDensity` height fog (`CBFog` math known, data unwired), runtime area switching that lerps the whole `mFilter` block. Details: `SHADER_PIPELINE.md` “Colour correction”, `STAGE_LIGHTING.md`, `PLAYER_MODS.md` §4.1.
>
> **▶ SWEEP 96 (2026-10-25) — TITLE/MAIN-MENU FRONT END IN THE VIEWER.** Trace `traces/re6-trace-menu-baseline-20261024-210641` (records=4): the old `0x00471e90`/`0x0046xxxx` probes are dead on PC (5 runs, 0 hits); the live anchors are `setRichPresenceState` (`0x00598ec0`) state 1 "Viewing title screen" from `FUN_00d24e40` (ret `0x00d24e94`) at 13.1 s, before the first OK, and state 2 "Selecting menu item" from `FUN_00d29050` (ret `0x00d290a0`) 4 s after PRESS ANY KEY; both `this` vtable `0x01520f28` (**Sweep 101: this is sBioStorage, not the menu — see UI_SYSTEM.md**). Pad log shows only **two** A presses before the menu (Load-OK, PRESS ANY KEY) — the auto-save notice did not appear in that run (first-boot only? unconfirmed). New `re6_archive/src/front_end.rs`: `Screen { FrontEnd, InGame }` Bevy state, pure `advance(step, t, input)` (Loading → CAPCOM fade → Load successful OK → auto-save OK → movie placeholder (skippable) → PRESS ANY KEY → 8-row menu → QUIT confirm, No default, Left = Yes); glyph swaps `[A]`↔`[Enter]` on pad vs keyboard/mouse input; left stick works as d-pad. PLAY GAME enters `InGame`, which now runs `setup` via `OnEnter` (profile stage, else s1200); other rows say "not implemented". All in-game Update/PostUpdate systems are `run_if(in_state(Screen::InGame))`. **Direct launch unchanged:** `play s1200` (any explicit stage; only s1200–s1202 are extracted — s1203–s1209 have no `.sbc` under `extracted_assets/` and panic in `setup`, pre-existing), `FRONTEND=0`, or `SHOT` skip the front end, so `re6cap.sh` is unaffected. Text stand-ins only: Capcom logo/title background/movie not decoded, labels hardcoded English (not from message files), menu clamps (wrap untraced), timed-step durations guessed. Unit test `front_end::tests::traced_route_exits` replays the traced route. Headless xdotool run: menu, quit dialog, Yes exits, PLAY GAME loads s1200.
>
> **▶ SWEEP 95 (2026-10-25) — MOD SELECTION MENU + PROFILE; DLSS HELPER STILL BLOCKED.** New `re6_archive/src/profile.rs`: `Profile { character, outfit, costume, stage, loadout }` persisted to `mods/profile.json` (atomic write; broken file = defaults), `Profile::manifest(slot)` rebuilds a `CharacterManifest` from the roster name and sets `body_override`. `CharacterManifest::body_override: Option<String>` is a **virtual** path resolved by `assets::find_all` (mods first, then vanilla packages) — one string covers a vanilla costume package, a mod overriding `pl0000.mod`, or an added `pl0001.mod`; no slot count hardcoded. `examples/play.rs` gained the F8 menu (`mod_menu`, `build_mod_items`, `MODS_MENU=1` opens it on frame 1 for screenshots): rows are built from the registry every frame (vanilla body, `costumes_for(character)`, every mod's stages), Enter writes the profile and the row says "restart to apply" — body/stage are chosen in `setup`, so no fake live swap. A profile stage beats the built-in default, an explicit `play s0101` argument beats the profile; `parse_play_args` now returns `Option<String>`. Verified: menuless run with `profile.json` stage `s0101` loads s0101; menu screenshot lists 2 modded outfits + 2 stages. **DLSS-NR helper still down** and now diagnosed to the exe, not our side: `dlssnr-helper doctor` clean, `setup` complete, `start` reports a PID, Proton boots (`ntsync: up and running`), then the helper is gone and `dlssnr-shmctl status` stays `helper_state=5 model_up=0 heartbeat=0`; the log never reaches `[dlssnr] === dlssnr_helper starting ===` and a hand-run exits 1 silently (PE32+ GUI subsystem, so it dies in/before NGX init). Two durable findings: GE-Proton's launcher needs `STEAM_COMPAT_CLIENT_INSTALL_PATH` (else `KeyError` in `g_compatdata.setup_prefix`), and a `runner_path` pointing at the GE-Proton *directory* passes the script's `-x` test then fails `exec: … Is a directory`. Next: `WINEDEBUG=+loaddll,+module` on the hand-run, recreate `~/.local/share/dlssnr/prefix/pfx` (it was upgraded from `None`), try `runner_type=wine`. Tests: lib 114 (2 new profile tests), play 91. Details: `docs/PLAYER_MODS.md` §5.3, §7.6. Uncommitted.
>
> **▶ SWEEP 94 (2026-10-25) — RENDER ATTACHMENTS + DLSS-NR VULKAN BRIDGE.** New `re6_archive/src/frame.rs` (`Re6FramePlugin`): every `Camera3d` gets `DepthPrepass` + `NormalPrepass` + `MotionVectorPrepass` + `Msaa::Off`; `TAA=1` and `MOTION_BLUR=<shutter>` consume them, `MV_VIEW=<gain>` draws the velocity buffer (static = black, walking = red camera ramp + green limb motion on Leon — Bevy keeps the previous joint palette, so skinned velocity is real). `NO_PREPASS=1` = old path. New `src/bridge.rs` (`RE6_BRIDGE=1`, `RE6_BRIDGE_TRACE=1`): logs raw `VkPhysicalDevice`/`VkDevice` via wgpu `as_hal` and publishes per-frame `FrameAttachments` from a `Render`-schedule system (**must** be added through `app.get_sub_app_mut(RenderApp)`); observed `1280x720 depth=Depth32Float normal=Rgb10a2Unorm mvec=Rg16Float`. **The DLSS-NR bridge needs no interop code:** the installed implicit layer (`/usr/lib64/dlssnr/layer/libVkLayer_NV_dlssnr.so`, manifest `VK_LAYER_NV_dlssnr.x86_64.json`, enabled by `VKLayer_DLSS5=1`) intercepts `vkCreateDevice`, injects `VK_NVX_binary_import`/`VK_NVX_image_view_handle`/`VK_NV_optical_flow` itself (wgpu-hal has no extension passthrough), hooks our swapchain (`1280x720 fmt=50`), starts its composition pass and reads `/tmp/dlssnr-<uid>/shm.bin`. Only the Wine helper (`/usr/lib64/dlssnr/helper/dlssnr_helper.exe` + `~/.local/share/dlssnr/binaries/nvngx_dlssnr.dll`) is down: `dlssnr-shmctl status` shows `model_up=0 helper_state=5` while `seq_req` climbs. `DLSSNR.ControlMask`/`UIAlpha` exist only in the DLL and cannot be fed from the layer, so MRL hair/skin masks cannot reach the model. Details + next steps: `docs/PLAYER_MODS.md` §7. Uncommitted.
>
> **▶ SWEEP 93 (2026-10-24e) — PLAYER MODS + FIRST NATIVE-SHADER REPLICA.** New `docs/PLAYER_MODS.md`. (1) `src/mods.rs`: `mods/` (or `RE6_MODS`) scanned at startup — loose folders, `.zip`, bare native `.arc` (unpacked to `mods/.cache`), optional `manifest.json` (`ModManifest`: shaders / costumes / weapons / stages; unknown fields ignored; bad mod = skipped + logged). Overlay wired into `assets::find_all` + `CharacterManifest` paths, so every lookup sees mods first. (2) `src/shaders.rs` + `src/shaders/re6_hair.wgsl`: `Re6ShadersPlugin` swaps `FBRDFHair` materials to `ExtendedMaterial<StandardMaterial, HairExt>` (dual shifted Kajiya-Kay from the native disassembly; fixes the white-hair anisotropy failure). Mods can disable or replace the WGSL; `NO_RE6_HAIR=1` A/B. (3) Ghidra: native costume slots = fixed 19-row table `0x01741df8` read by `FUN_0054f150`, preloaded by `FUN_0058ad50` (`uPlTex%02d%d0_%d`) — viewer keeps outfits data-driven instead. OpenShadersNR is GPL-3.0: reference only. Tests: lib 112, play 91. Uncommitted.
>
> **▶ 2026-11-05 — TRACES 93/94 SOLVED STATICALLY.** Old trace 93 probed enemy AI (`FUN_006d91f0` = uEm1000Intel; the
> "height-bucket" handlers `FUN_00702d30`/`FUN_007730f0` = uEm3100/uEm4700Intel) — never fires for the player. Player
> ledge ray = `(0,50,0)→(0,50,140)` once per frame (`FUN_00638c10`); prompt gates use wall-probe flags `+0x45c4`.
> Dash wall stop row = `+0x45c4 & 0x30000` (0→12, 0x10000→15, 0x20000→18); move = stick side (req16/17). Viewer
> `ledge_vault_legal()` ±80° mirrors an enemy test. 93/94 are now optional 1-min confirm traces. PLAYER_CONTROLLER.md
> "Sweep 93/94 resolved statically".

> **▶ SWEEP 93 (2026-10-25) — VIEWER CODE CHANGED.** Ledge block now mirrors `FUN_006341f0` as
> `ledge_block()` (play.rs ~:413) and is the *only* permission for every traversal request; the face
> attribute word is the raw `.sbc` `attr_flags`, no remap (0x200 up 1376 faces / 0x400 down 1716 /
> 0x2000 vault 4548 / 0x4000|0x8000 cover; no word has 0x200+0x2000). Only angle test in the gate is
> ±80° on 0x2000 faces (`ledge_vault_legal`). Closed the "vault on top of a prop" bug: `getting_over_request`
> no longer reads a missing probe as permission (needs `+0x3254`). **Props carry no attribute word**, so
> they are untraversable by data. PLAYER_CONTROLLER.md "Sweep 93" also records the standing "ray guard"
> rule for heuristic paths. Still open: 0x15–0x1b/0x27 clip mapping, 200 cm-up ray length, and the
> wall-bump 12/15/18 vs 13/14/16/17/19/20 routing (wants a trace). Tests: play 100/100, lib 135 pass.
>
> **▶ SWEEP 92 (2026-10-24d) — VIEWER CODE CHANGED.** (1) Ledge flags writer found: `FUN_006341f0` (called by every chooser, out = player+0x3210; 0x200 face → top probe 300 up/100 in → `+0x3240`; 0x400 face → drop probe 1500 down/95 in → `+0x3241`). Ported as `native_ledge_probe` (fallback in `one_meter_surface_delta`, play.rs) — PLAYER_CONTROLLER.md "Ledge writer". (2) MRL shader params now drive Bevy materials (`MrlSurface` in scene.rs: shininess→roughness, spec tint, hair primary colour, BSAddAlpha→Add; `NO_MRL_PARAMS=1` A/B) — SHADER_PIPELINE.md "Status (Sweep 92)". Tests: play 91/91, lib 109 pass. Uncommitted.
>
> **▶ SWEEP 91 (2026-10-24c) — RESEARCH ONLY, NO VIEWER CODE CHANGED.** (1) Traversal "surface-height predicate" mystery **resolved**: prompt conditions + height buckets (≤110 / ≤210 / drop unlimited) — PLAYER_CONTROLLER.md "Traversal gate". (2) CTC hair **wind** formula decoded — ANIMATION_FORMAT.md §4.6 end. (3) **Shaders cracked:** AppShaderPackage.mfx names every MRL id; MRL header triple = render states; `0x35a` = tSpecularMap; RE6 is a **light pre-pass** renderer; hair = dual shifted Kajiya-Kay; output = linear×HDRFactor→sRGB. See SHADER_PIPELINE.md (top section + "Porting recipe"), MATERIAL_FORMAT.md §3, `tools/shader/README.md`, `docs/shader_dumps/`. Next viewer steps: bind spec map + shininess→roughness, custom hair material, native light falloff, exposure/no-tonemap.
>
> **▶ GET-OVER VIEWER FIX (2026-10-24): [HEADLESS PASS; USER RETEST PENDING]** `re6_archive/examples/play.rs` drives actions 77/78/179 with authored root and removes only low-cover, prop, and `PLAYER_FILTER`-ignored surfaces from their action collision set. The blocker was a `0x400000` stage triangle hit by the unmasked get-over wall ray; native player collision ignores it. Full release example suite passes 87/87, and headless A/sprint moves from the clean native start across the box (78→179, lands at y=400). Interactive viewer retest remains pending; details in `PLAYER_CONTROLLER.md` under “User trace + viewer get-over correction.”
>
> **▶ TRACK→PLATFORM STEP-UP / STUCK-IN-BOX (2026-10-24): [VIEWER FIXED; USER RETEST PENDING]** User reported that stepping from the s1200 tracks up onto the platform (100 cm face at z=405, `0x28200` + `0x400` barrier) sometimes played the "slide over" hop instead of `pl_act_1m_up`, clipped the legs on the lip, and that a wall-side box at Helena's spawn leaves the player stuck inside it. Three causes fixed in `re6_archive/examples/play.rs`: (1) the climb pulled the actor to a fixed 47 cm start, but CoA clip 2 (`0x402`) tops out at root z 28.7 cm (f42) and native tops out at the face, so the vertical finished 18–21 cm in front of it — `CLIMB_TOP_OUT_DISTANCE = 28.7` + `traversal_start_offset` (climbs are never pulled away from the edge) moved the headless top-out from z=384 to z=402; (2) the open-space walking+A get-over (77/78→179) was suppressed only within the 75 cm request reach, so a pad A press (A = sprint + interact) landed in the hop — `traversal_surface_ahead` now suppresses within `GET_OVER_SUPPRESS_REACH = 150`; (3) the get-over collision world omits prop shells and the mover has no depenetration, so `prop_escape_delta` pushes the actor out through the nearest prop face when a root traversal releases inside a closed prop (viewer-only safeguard). Ghidra [STATIC ANALYSIS ONLY]: the traversal request "callers" in traces are the return sites of per-action request thunks (`0x00a583a0` 63, `0x00a583c0` 64, `0x00a58460` 66, 71/72/81 family) referenced only from the action-table initializer `FUN_00ac8a70` — the surface-height decision predicate is still unlocalized, so the viewer keeps its own probe. Play example suite 90/90 (3 new regressions), library 108 passed/1 ignored, `git diff --check` clean; sprint-up 71→236, sprint-down 72→238→B/40 and the crate get-over 78→179 are unchanged headless. New `PROBE_TRACE=1` logs every surface probe. Details: `PLAYER_CONTROLLER.md` "Track→platform step-up", `BUG_INVESTIGATIONS.md` BI-023.
>
> **▶ STEP-UP LIMB CLIPPING (2026-10-24b): [VIEWER FIXED; USER RETEST PENDING]** Follow-up to the track→platform work: sprint mount clipped legs on both characters and Leon's plain A mount still clipped. Correction: the 47 cm climb start was right (native 63 stands ≈42–45 cm from the face, tops out ≈11 cm — drop-down 083123), and the 28.7 cm from the first pass only measured where CoA clip 2's vertical ends. The real cause was that the native edge-aligned start is a *placement applied before the clip runs* (native z 484→424 in 0.2 s) while the viewer ramped it over 0.25 s, so the clip's forward root outran it (sprint climb started 40 cm out instead of 105) and the authored hand/foot reach played from the wrong position. `begin_traversal` now returns the offset and the caller applies it immediately; 81 keeps its slide-line snap. Added `step_face_penetration` [PARTIAL, viewer-only]: the posed skeleton is measured against the ledge plane recorded in `Player::traversal_wall` and the actor is pushed back by exactly the penetration (cap 20 cm/frame), counting only points >5 cm below the step top and ≤30 cm past the face — deep strides landing on the deck are ignored (counting them ratcheted Helena off the ledge). It uses posed bones, so imported characters need no per-model numbers. `prop_escape_delta` now requires prop faces on all four axes within radius+10 cm. Headless s1200: `CHAR_ID=0/1` × stand/sprint all end grounded on the platform at (1000,100,445)/(1030,100,1107) with zero toe-in-step-volume frames (`LEG_TRACE=1`); crate get-over 78→179 and sprint drop 72→238→B/40 unchanged; play suite 91/91, lib 108/1 ignored, `git diff --check` clean. Known residue: the clip's deep stride dips a foot ≈10 cm under the deck at the end of the climb (pose/IK, no foot IK in the viewer). Details: `BUG_INVESTIGATIONS.md` BI-023 follow-up, `PLAYER_CONTROLLER.md` step-up follow-up.
>
> **▶ CAMERA / S1200 FOLLOW-UP (2026-10-24): [PARTIAL; CAMERA TRACE + VIEWER RETEST PENDING]** Get-over camera ray filters native-mask-ignored `0x400000`/`0x400` barriers and eases collision release at ~5 cm per 60-fps frame; action 179 root direction and floor approach are corrected. Headless get-over has zero camera hits; the focused drop-probe test passes 1/1 and `cargo test --release --example play` passes 87/87. Do not claim slide-drop parity: viewer action 81→129 still camera-collides with `0x100`/`0x28200` track faces and the eye collapses. No native camera fields for 81/129; run the staged `bash scripts/run_trace.sh camera-traversal` in s1200: safe step-up/down twice, then the same drop-to-cover edge, camera stick neutral. Native `drop-down` capture is now in `traces/re6-trace-drop-down-20261024-083123.*`: it records five action66 drops (three 350→100 cm from the reopened squares, then 700→350→100 cm at the second area), three action63 climbs, and three horizontal action74 runs near y=350. Viewer now has a prompt-gated action66 probe for 135–400 cm drops; 63/64 paths are preserved. Headless action66 repros from both traced starts passed: 350→100 ended grounded near (−2066,100), and 700→350 ended near (−1278,350), both close to native endpoints. The native trace separates action66 prompted drops from the action74 sprint-over sequence; action74 includes a brief root rise (~32 cm), so do not route it through the drop helper. The straight native-coordinate sprint line stops at x≈−1975,y=350 with action None, before the gap. Native action74 starts at x≈−1922 and root-moves across the gap to x≈−2386, with a ~32 cm jump arc; the earlier off-axis sprint capture veered around it. Investigating a safe gap trigger/action74 implementation. Do not change the slide camera flags/yaw without the camera trace. Details: `PLAYER_CONTROLLER.md` s1200 follow-up, `BUG_INVESTIGATIONS.md` BI-021/BI-022, and `RESWEEPS.md`.
>
> **▶ CURRENT VIEWER RENDERING (2026-10-23): [PARTIAL]** Sweep84’s native D3D9 shader/package evidence and verified MRL `0x347`/`0x34a` → Bevy base/normal mapping are in [SHADER_PIPELINE.md](SHADER_PIPELINE.md); this is not native shader parity. `play.rs` now enables shadows on its existing global 3000-lux directional key (ambient fill 600). Sweep86 identifies the native stage-light XFS area/light schema and LightCtrl registration; `xfs.rs` now decodes type-0x80 resource references; the library suite passes 101 tests (0 failed, 1 ignored), including the new parser test; post-parser `cargo check --release --features viewer --example play` passed without warnings, `cargo test --release --features viewer --example play` passed 82/82, and `git diff --check` is clean. Runtime area selection and viewer binding remain unimplemented; see [STAGE_LIGHTING.md](STAGE_LIGHTING.md). Removed the normal-build `SbcTri` unused-import and `wall_slide_delta` dead-code warnings (the import/helper are test-only). Headless A/B captures show Leon’s hair checker only when both LOD0 card material slots 6/8 are drawn; hiding either removes it, but slot 6 suppression changes card coverage, and a one-step positive depth bias did not fix it. No safe generic-material fix is established; keep custom hair shading deferred. `cargo check --release --features viewer --example play` passed with no warnings, the viewer example suite passed (82/82), and `mrl::tests::decode_dogtag_materials` passed (1/1) after reverting the unsuccessful bias experiment. `git diff --check` passed. Workspace format check remains non-clean due pre-existing formatting differences; no broad reformat. See [SHADER_PIPELINE.md](SHADER_PIPELINE.md), `MATERIAL_FORMAT.md`, `MODEL_FORMAT.md` §4b, `ROADMAP.md`, `STAGE_LIGHTING.md`, and `RESWEEPS.md` Sweeps85–86. Any viewer test must remain headless per project rules.

> **▶ CURRENT (2026-10-20k + follow-up traces):** T5 low cover (127→129), T6 over-cover aim (171/172/173; camera trailing, viewer's 85° unlatch → standing aim), and dive (413) → slide-to-cover are implemented and headless-verified on s1202. T8–T11 are now recorded in `traces/re6-trace-cover-20261020-174424.*`: walking A at a half-height prop and sprint+A both lead to getting-over (78→179); walking+A in the open reproduces a native animation path (77→179) the user says is already a game bug; slide into low cover ends 411→453→129. The trace pad worked, with 6,232 samples and no error. Viewer implementation has now started: low-cover side actions 133–146 are catalogued and wired through the cover body FSM; traversal 77/78→179 has a first-pass action/motion path. The full viewer example suite now passes 62 tests; the changes are still unverified in-game, and low-cover lateral clearance/object-specific vault gating remain provisional. A separate earlier side-peek run showed 175→427 prone on a full turn while LT was held. Only clear trace gap is a focused right-stick rotation while action172 is still active; in the 171647 run no right-stick axis samples fell inside 172. T7 confirms A-from-cover does not vault and outside-cover A+forward can vault; specific non-vaultable-object contrast remains unisolated and only needs another test if trace-level proof is wanted. Collision review found no decoded per-object vaultability flag (the `0x8000` low-cover flag is known; other surface bits remain unknown). **Next agent: read [Session 2026-10-20k](#session-2026-10-20k) follow-up trace notes and "What still needs to be done / how" first.** Older banner (19j) below.
> **▶ CURRENT STAIR OBSTRUCTION FIX (2026-10-22):** User reports a huge invisible wall before the inner-terminal stairs on s1200 (m02290). The only agent-authored full-height wall patch was the two-triangle x=2350, z=600–1050 `collision_patches` addition, directly across the original open approach from `(2222,100,895)`; it has now been removed from both collision worlds and the wireframe. A regression checks that the authored h_scr approach is open. Direct h_scr/h_eff segment casts from x=2222→2522 at viewer sweep heights y=120,170,220,270 found no wall; `probe_point`'s vertical-face hits at y≈233/367 were XZ-projection false positives. `cargo test --release --features viewer --example play` passes 80/80 after the removal, including the open-approach regression and the existing Tetu escape/traversal checks. **User confirmed the inner-terminal stairs are now traversable.** The earlier trash/bench out-of-bounds route still needs an in-game retest; it may return after removing the patch. Do not restore a guessed wall; if the barrier remains, capture exact coordinates and inspect authored h_scr/prop geometry. See BI-016.

> **▶ LADDER CLIMB-UP IMPLEMENTED (Sweep 87, 2026-10-23) — USER IN-GAME RETEST PENDING.** **Sweep 89:** top-out hand float above the rails is authentic retail behaviour (user-verified on console). The viewer clamps the F06/F08 limb-attach targets to 6 cm above the ladder top (`LADDER_TOPOUT_HAND_CAP`, deliberately non-native). Lesson: when the viewer path and clip data already match native, have the user check retail before hunting a bug. **Sweep 88:** top-out hand slip fixed — native `cSmVLadderAct_Climb_init` (0x00CA4A00) rung-line table re-seats xz every step (prop −40 even / −41.997 odd; old viewer 43 was wrong), terminal not re-seated, root xz unblended and not wall-collided (viewer F06 end 664 vs native 664.8). Native `cSmVLadderAct_Climb_update` (`FUN_00ca3580`, renamed in Ghidra) plays slot15 F00, then `count = ROUND((mHeight−200)·0.02+0.5)` steps alternating F02/F04 (+50 cm each, root-driven), then terminal F06 if the last step was F04/none, F08 if F02 (the F06-vs-F08 "mystery" was step parity; trace 205041 is the s1202 ladder). Viewer: `TRAVERSE_LADDER_CLIMB = ActionId(0x8000)` in `re6_archive/examples/play.rs`, bank `extracted_assets/uSm9000/.../pl0000sm9000.lmt` as `Player.ladder_bank`; SnapUp removed. Headless repro: `CAP_FRAME=840 TRACE=1 SPAWN=559,20,-2 AUTOINTERACT_AT=2 scripts/re6cap.sh /tmp/x.png s1200`. Open: s1201/s1202 ladders, weapon stays in hand during climb (native hide not traced). Not gaps: native climb is uninterruptible, and the action24/crouch after Back was the user crouching to open the quit menu, not a ladder exit. See `PLAYER_CONTROLLER.md` Sweep 87 / BI-019.
>
> **▶ ACTION CATALOG NOTE (2026-10-22):** `ActionTable::default()` still builds entries directly with `catalog.insert`/`catalog.bind`. `ActionTable::register_action` registers an `ActionDefinition` and `(ActionId, variant)` animation binding only; it does not create an input/request route or load a bank. The existing action-900 test checks registration, not playback. For weapon actions, check the request source, bank/clip availability, body ownership, and quick-shot gating as applicable (see `re6_archive/examples/play.rs` and `re6_archive/src/combat.rs`).

> **▶ CURRENT COLLISION FOLLOW-UP (2026-10-22):** User m01865 reports the prior s1200 prop mesh change did not fix can sticking or rare stair vaults; do not call it fixed. The reported can is beside the bench, forward-left of default Leon spawn `[2222,100,895]`; its mesh instance at that spawn-side location remains unidentified. The outside ramp's h_scr profile at x=3325,z=895 is y=337.5 with footprint support y=350 and only 12.5 cm floor delta 75 cm ahead, so the old 15 cm lower threshold missed its lip. Both traversal paths (77/78 and 63/64/71/72/81) are now guarded against 5–70 cm floor changes using their actual lookahead, preserving walking. The updated 5 cm threshold and 12.5 cm riser regression pass the full 74-test suite, including a check that a true 100 cm ledge still traverses; the scripted ramp capture stayed in Run and grounded but did not reproduce the rare vault. Local asset scan finds `komono03`/`komono04` vertical geometry near the spawn-side bench area already in the prop world; `goods00` has bin-like atlas art but no nearby vertical triangles, so that clue is not confirmed. `player_move` currently skips the entire wall world during authored traversal; a follow-up now keeps a prop-only collision world active while still bypassing h_scr edge barriers. The new regression and full release suite pass 75/75. Headless `AUTOSPRINT` from (3250,300,895) reached (3810,350,892) grounded in Sprint with action None; the route remains walkable. A default-spawn sprint reached `(1860,100,636)`, stopped at a Tall Oaks sign pillar and passed around it; the capture did not identify the user's can. User's Helena trace confirms the stuck point at `(645,100,1110)` in `/tmp/re6-viewer-position-20261022-022019.log`; successive updates remain fixed there. Targeted mesh inspection identifies `s1200_a00komono.mod` prim42 (`tetu00`) as a likely cylindrical steel waste bin centered near `(643,1109)`, about 70×70×105 cm; the Helena trace `(645,100,1110)` lies within its footprint. Its vertical faces are omitted by the current `komono`/`gomi` texture-name filter, a strong explanation for entering this traced object. The reported Leon spawn-side can at `(2222,100,895)` is not yet matched to this mesh instance. Prim32 (`kabe03`) is a nearby wall panel, not an exact XZ overlap; note `probe_point` falsely reports vertical triangles when their XZ projection is degenerate. Isolated test of prim42's 1,224 `tetu00` wall triangles with `wall_slide_delta` showed an embedded outward move projected almost entirely sideways; the double-sided segment response has no depenetration, so do not add this mesh without overlap/escape handling. Ghidra confirms native character probes use segment casts and nearby-object shape dispatch (sphere/capsule/AABB/OBB); a lower-level capsule/contact path exists, but its player-body use is unproven. New static-only Sweep 79 also found a contextual forward obstacle query (`FUN_00a6d200`) with `0xc000` surface filtering and side/object clearance checks; it does not reveal the locomotion solver or prove a vault trigger. The staged `elevation-collision` profile now logs raw candidate fields at post-call `0x00ac8809`; the four marked native trials remain pending and the fields are uninterpreted. BI-017 records the measurements, paths, and limits. Prioritize a general start-overlap/escape response, then test this specific bin; keep the Leon-start can unmatched and preserve the retail stair route. Follow-up feasibility checks found mixed Tetu side-face winding (172/288 outward relative to the approximate center), so do not use one-sided triangle winding alone as an escape heuristic; `FUN_00a45030` discards contact outputs and returns only a boolean, not proven depenetration. Native shape cases 5–8 (sphere/capsule/AABB/OBB) are runtime object-query primitives used by contextual segment probes, not proof of the player-body shape or a serialized world-collider source. `.sbc` remains stage triangle soup; `.hit` `rHit` setinfos index animation-driven `rHitGeometry` combat volumes, while `.ccl` is hair/jacket chain collision. A coarse eight-direction `probe_wall` check at the Leon start found no h_scr/h_eff triangle ray hits at y+50/y+120 cm; the can collider is still unidentified. See BI-017 and RESWEEPS Sweep 80. `bash scripts/trace_viewer_position.sh s1200` now defaults to Helena (`CHAR_ID=1`), logs locomotion coordinates, and prints the last sampled position on exit. Preserve the retail stair route. See BI-017.

> **▶ CURRENT VIEWER COLLISION UPDATE (2026-10-22): [PARTIAL]** A compact closed-prop escape path is implemented; `cargo test --release --features viewer --example play` passes 78/78, including the Tetu-shell, near-entry, world-wall, and authored-traversal regressions; `cargo test --release --features viewer --lib` passes 100 with 1 ignored. User in-game retest of the original can/bench escape remains pending. It distinguishes stage walls from filtered scenery props, activates only when the player center starts enclosed, and remains active until the 40 cm wall-clearance buffer is cleared. This is a viewer heuristic, not native parity: the 75 cm four-ray enclosure detector does not cover large/open prop shapes, does not depenetrate without movement, and native player-body solver semantics remain unproven. `Resident Evil 6/re6_archive/examples/play.rs` is the live path; see BI-017. User confirmed the previously patched inner-terminal stair route is traversable after the synthetic wall was removed; the rare stair-vault report remains separate.

> **▶ CURRENT INPUT FOLLOW-UP (2026-10-22): [TESTS PASS; USER TEST PENDING]** User reports mouse look feels resisted/forced while standing, walking, and sprinting (BI-018). Native traces show live source switching: `traces/re6-trace-input-source-20261022-152624.*` captured pad→K/M on raw mouse `(2,36)` and K/M→pad after right-stick activity; `traces/re6-trace-input-source-20261022-163244.*` captured W alone selecting K/M and driving left-Y `0x7fff` for ~3.76 s. K/M keyboard masks `+0x48/+0x50` remained zero; use synthesized left axis as the observed W evidence. The live port0 `+0x364` writer remains unidentified; candidate hooks did not align. `re6_archive/examples/play.rs::camera_input` now arbitrates camera/locomotion by last active source (keyboard/mouse vs gamepad), with fresh gamepad stick motion above the deadzone switching back; action-specific systems outside this function remain dual-source. Focused source persistence/deadzone tests were added. Initial release example task `b4d16e128` passed 80/80 before the last interaction-preservation edit. Read-only review `del_mvk2g3us_aje4` caught that a simultaneous keyboard event could swallow a gamepad South interaction; `interact_pressed` now remains dual-bound. Final release example rerun `bb89fbcfc` passed 80/80 after the fix; `git diff --check` is clean. **Next: user tests viewer mouse at stand/walk/sprint with pad connected; do not claim native writer attribution or exact parity.** Exact traces, limits, and commands: `PLAYER_CONTROLLER.md` Sweep81, `RESWEEPS.md` Sweep81, `BUG_INVESTIGATIONS.md` BI-018, and `ghidra-scripts.md` Sweep81.

> **(superseded) 2026-10-19j:** cover support-thumb fixed (BI-011); T3 wall-edge aim/peeping/fire (96–105) and T4 slide-to-cover (411→453→129→138) implemented and headless-verified; new body actions must be added to `combat.rs::is_player_evaluator_body_action` (BI-012). Next: user records T6–T11. See [Session 2026-10-19j](#session-2026-10-19j--cover-support-thumb-fix-t3-wall-edge-aim-t4-slide-to-cover-viewer-implemented-headless-verified).

> **▶ CURRENT HANDOFF (2026-10-19i):** (1) Shoulder-swap thumb bending backward is FIXED: the mirrored stance looked up hand shapes `(0,13)`/`(1,12)` that did not exist, both hands fell back to the relaxed pose, and the grip solver then curled the weapon thumb with a non-mirror-consistent hinge. Shapes and finger hinges are now mirrored onto the counterpart hand (BI-009). (2) Urban Chaos **is** `s1202` (full playable map, not a cutscene variant); its "missing walls" were 311 building material slots hidden by the viewer because `s0023_BM-wall05`-style texture names were not recognized as `_BM` (BI-010). Collision was always correct and is now visible against the walls it was blocking. **Read [Quirks & Pitfalls](#quirks--pitfalls-read-before-touching-mirroring-or-stages) first.** Details: [Session 2026-10-19i](#session-2026-10-19i).

### ▶ BLOOM / `mFilter.mBloom` (2026-10-27) **[D+C]** — viewer had no bloom, now has it

Native bloom is `uBloomFilter` (`0x00f83c80` ctor, `0x00f83d80` render). XFS exposes only
`mBloomDispersion` / `mBloomThrethold` / `mBloomColor` / `mEnable`; engine defaults are dispersion
**8.0** and threshold **1.0**, but s1200 authors `mBloomDispersion = 1`,
`mBloomThrethold = 0.4`, `mBloomColor = [2.0, 1.859426, 1.673469]` — so the colour is tint ×
intensity, not a hue. The CPU pass builds a 4-level pyramid at `screensize / (4 << i)` (1/4 …
1/32) and blurs each level with a 15-tap separable gaussian whose weights are
`exp(-(i·s)²/σ)` with `s = 2^(2-level)` and whose reach doubles per level; the composite is
`decode(base)·HDRFactor + decode(bloom)`, an additive add-back.

Implemented: `stage_light::StageBloom` replaces the dead `Area::bloom_threshold`, and
`examples/play.rs` inserts Bevy's `Bloom` on the camera — `intensity` = Rec.709 luminance of
`mBloomColor` (1.88 warm / 1.06 neutral area), `low_frequency_boost = 0`, additive composite,
hard `prefilter.threshold` at the authored value **unscaled** (the viewer's HDR buffer is already
native-linear). s1200 sweep put the knee where native puts it: buffer threshold 0.4 → RMSE 0.026
vs bloom-off, 0.2 → 0.13, 0.8 → 0.003. Not ported: per-level σ (`mBloomDispersion`), hue tint
(Bevy intensity is scalar), quarter-res pyramid, post-exposure thresholding. Env overrides
`NO_RE6_BLOOM`, `BLOOM_THRESHOLD`, `BLOOM_INTENSITY`. Full write-up in
`docs/SHADER_PIPELINE.md` → "Bloom (2026-10-27)".

### ▶ GUNFIRE / AMMO / RELOAD PARITY (2026-10-25) **[PARTIAL; uncommitted; not yet tested in-game]**

Done in `re6_archive/examples/play.rs` (92 play tests pass): fire gate (`fire_gate`: ammo > 0 &&
cooldown ≤ 0, fresh-press bypass for 1010/1011/1012/1022), per-weapon mag/cooldown/bypass
(`equipment::fire_stats`), reserve stacks (`equipment::ammo_item`, 0x201 rounds / 0x202 shells),
HUD `loaded / reserve`, 36→36 in-place re-fire with hard-cut blend 1.0 (`FUN_00dd57c0`), reload =
clip 0xd5 (213) upper-body with `reload_events` (events 0x1d/0x1c/0x1b +2 rounds, full/empty reserve
→ jump to 0x1e, 0x1e fills), LT/RT/aim requests ignored during reload, pad X accepted as gilrs
`North` or `West`. Details: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) "Fire rate, refire gate and ammo".

**Still to do:**
1. **Verify in-game** that pad X now reloads (assumed cause: evdev BTN_X → gilrs `North`); if not, log
   `GamepadButton` events for the Hyperkin pad.
2. **Run the `gunfire` T5 and `reload` trace profiles** (`scripts/sweeps.py`, `scripts/run_trace.sh`) and
   compare with the viewer: shot spacing when mashing vs holding (1012, 1020), reload length per weapon,
   partial shotgun reload shell counts.
3. **Per-event reload count** `FUN_0062e420(player+0x8b0, 0, id)` is [INFERRED] = 2 from the trace; read
   it statically (`RELOAD_EVENT_ROUNDS`). 1022 has an unhandled event bit 26 @54 (native only checks
   0x1d/0x1c/0x1b — confirm).
4. **Reload start blend** `DAT_017d0468+0x50` value unknown (viewer uses 20 frames via
   `start_moveset_action`); also used by other phase-0 motions.
5. **Input sampling rate:** native samples RT once per game tick; viewer per render frame → mashing may
   be slightly faster than native. Needs an unprobed trace to measure.
6. **Not modelled:** weapon-model reload anim (`FUN_00dad090`, kinds 0x106/0x108/0x112), cover/slide
   reload variants (0x6c/0x82+0x9d, 0xa5+0xb9), prone reload still state-only (`reload_seconds`),
   dry-fire click (`FUN_00ab6ce0`), automatic weapons (`FUN_00a441a0` restart via `FUN_00dc1a10`),
   weapons other than 1010–1031 have no ammo model (∞), capacity source of `FUN_00d7f740`
   (inventory +0x10) unknown — magazine sizes are from traces/tables.
7. Commit the work (currently working tree only).

### ▶ STAGE SCHEDULE VISIBILITY BASELINE (2026-10-24) **[PARTIAL; DOCS UPDATED, CODE WORKING-TREE ONLY]**

The s1200 doors/roof squares were not an incorrect train mesh: the viewer loaded every scenery `.mod` and ignored `<id>_00.sdl`. `s1200_ustanak.mod` contains the door/roof geometry (six static prims, Y≈100–355 cm, Z≈175–578 cm), while its initial `mDrawMode=4` has bit 0 clear. The working-tree filter reads frame-0 SDL modes and omits scenery only when `mDrawMode & 1 == 0`; an s1200 headless load logged 24 loaded models and `s1200_ustanak` as the one hidden model. Sampled s0101/s1201/s1202 schedules support the same bit-0 baseline for `uScrModel`, including environment/shadow variants; values 5/7/9/13/17/19/21 must remain drawable because their low bit is set.

**Handoff rule:** for a surprising map object, first match its `mpModel` path in the stage `_00.sdl`, inspect `mDrawMode` at frame 0 and later keys, then compare `.mod` prim bounds. Do not hide by filename or apply this rule to other object classes. Frame-0 parsing is not enough for objects whose mode changes with time/state. Renderer-side native consumer and mode-specific Mercenaries behavior remain untraced. Full baseline / exact observed format / stage comparison / verification / limits: [STAGE_SCHEDULE.md](STAGE_SCHEDULE.md). The SDL implementation is currently uncommitted in `re6_archive/src/sdl.rs`, `src/stage.rs`, `src/lib.rs`, and `examples/play.rs`; do not mistake this handoff/doc update for a commit.

### ▶ CHAIN PHYSICS / HELENA NECKLACE (2026-10-24) **[FIXED — native uCnsTinyChain port; uncommitted]**

The old `ChainSim` was invented (spring-to-bind on every chain, misread CTC layout), which made the
necklace stiff/hidden and forced a "root 170 static" hack. `.ctc` was re-read from `BH6.exe`
(loader `FUN_0120b2c0`, frame `FUN_0120fb70`, integrate `FUN_012067d0`, stretch `FUN_011ff320`,
angle `FUN_0120d0f0`, collision `FUN_0120e7b0`/`FUN_01209530`, writeback `FUN_01204720`): the 80 B
blocks are **groups** (strands), nodes carry kind/cone frame/mass. `re6_archive/src/ctc.rs` and
`bevy_bridge::ChainSim` now follow it for both viewers (hair, collar and necklace alike); the
170 hack is gone and `PHYS_ROOT` filters groups. Necklace = group 4 (170–172, cones, no spring).
Headless capture shows the pendant hanging; 108 lib tests pass. Not ported: wind, self/chain/scr
collision, CCL shape 3, cross-model collision. Details: [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §4.5–4.6.

## Quirks & Pitfalls (read before touching mirroring or stages)

1. **Mirroring is a reflection, so never flip the pose and hope fingers follow.** Shoulder swap (`stance_2f21` / native `mirror_2f21`, R3 → REQ 43 → 34) reflects the body with `G' = M·G_c·B_c⁻¹·M·B` (`mirror_pose_x`, M = diag(−1,1,1)). Reflection changes handedness, so:
   - **Fingers are not in the body skeleton.** They live in the hand part models `pl0001.mod` (right, wrist 8, fingers 24–39) and `pl0002.mod` (left, wrist 13, fingers 40–55). Body helpers (`resolve_lmt_bone`, `counterparts`) cannot map them; the counterpart is `id ± 16`. Use `mirror_hand_shapes` / `mirror_finger_hinges` in `re6_archive/examples/play.rs`.
   - **Hand-shape keys are per physical hand.** `pl.hand = [w.hands[swap], w.hands[1-swap]]` means the mirrored stance asks for `(0, left-shape)` and `(1, right-shape)`. If the library has no such key the hand silently gets `pl.relaxed`. Every new shape added to `hand_shapes` must have its mirrored counterpart (handled automatically by `mirror_hand_shapes`; check for the `hand shapes: mirrored (h,s) -> (h',s)` log line).
   - **Hinge axes are pseudo-vectors.** A mirrored axis is `a_i = −(B_i⁻¹·M·B_c·a_c)`. The hand-tuned `-axis` for the left thumb (40–42) is NOT the mirror of the right thumb: mirror(24) → 40 = (0.98, 0.10, −0.19) vs hack (−0.89, −0.08, −0.44), ~143° apart, i.e. it curls the thumb the opposite way. In mirrored stance use `finger_hinges_mirrored`; never reuse unmirrored hinges for the swapped weapon hand. A wrong hinge looks like a thumb that "bends backward" as the solver curls it.
   - **Weapon mount:** reflect the weapon across its local **Y** (`diag(1,−1,1)`), not X. Local X is the bore; reflecting X turns the barrel toward the camera (BI-006).
   - **Roles swap with the stance.** Weapon hand = left when mirrored. All per-hand filters (palm knuckles, grip zones, support anchor) must use `grip_hand_roles(weapon_left)`, never `is_left(c)`.
   - **Verify by symmetry, not by eye:** capture unmirrored and mirrored with the camera reflected across the character's right axis (`d' = d − 2(d·r)r`, CAM_FREE), flip one PNG horizontally, and compare; also compare `GRIP_TRACE=1` chain thetas/clearances (mirrored weapon thumb 40 must equal unmirrored 24).
2. **"Missing walls" are usually hidden materials, not a wrong/cutscene stage.** Before deciding a stage ID is wrong, count `no _BM` lines in `/tmp/re6cap.log` (the log line now includes the model stem). `scene.rs::model_materials` hides a slot whose resolved `.mrl` material has no `_BM` map. The Lanshiang/stage-library textures use an **infix** naming convention `<set>_BM-<name>` (`s0023_BM-wall05`, `s0500_BM-ground00aa`, also `_NM-`, `_MM-`, `_NUKI-`), which a suffix-only check misses. `TexRef::has_suffix` now accepts both; `_NUKI` (cutout) is used as albedo when no `_BM` exists.
3. **Cutscene vs playable stage archives.** Playable Mercenaries maps are `s1200`–`s1209` (each `sNNNN`, `Scr`, `Etc`, `Soft` arcs). `s1210`–`s1219` and `s13xx`–`s16xx` are **Soft-only layout variants** (other modes/wave sets; e.g. `s1212Soft` adds em17/em21, Em_BossPop_3rd, L4D_EnemySet; `s1210` layouts start identical to `s1200`) that reuse the s120N geometry; they are not separate maps and have no Scr/collision. Cutscene stage data comes with **`Demo`/`Stq` arcs** (campaign stages, e.g. `s1000`/`s1001`/`s1003`); a stage without `Demo`/`Stq` but with `Soft` FSM/enemy-set/item/time-bonus layouts and `.stp` starts (s1202: EmSet1202, Em_BossPop, em00–em20, k01 time bonus, k02 combo bonus, 8 starts) is gameplay. Mercenaries maps also reuse campaign asset sets by name (`s0500_douuro`, `s0023_*`): that is library reuse, not evidence of a cutscene. Urban Chaos = **`s1202`**.
4. **Collision looked "broken" because its walls were invisible.** `h_scr` (player) and `h_eff` (camera) blocked buildings that were not drawn. Use `SHOW_COL=1` plus a scripted run (`AUTOMOVE=0,1 AUTOSPRINT=1 TRACE=1`, check `pos … grounded` in the log) before rewriting collision.
5. **Grip influence must fade with distance.** `DistanceField::sample` saturates at `band()` (2.5 cm); never use saturated clearances as a "how far is the hand" measure, or a hand far from the weapon keeps full grip weight and the thumb curls to its limit (BI-011, looked like a mirroring bug because it was only visible on the opposite shoulder).
6. **New body actions need `combat.rs::is_player_evaluator_body_action`.** Otherwise the action starts, the manager sync drops it next frame and locomotion takes over with no warning (BI-012). Use `COVER_TRACE=1` (prints `dropped`).
7. **Cover wall ends are tri-state.** Wall continues / outer edge (free step → edge aim 99/98) / closed corner (→ 87). Test edges with `examples/probe_coveredge.rs`; many s1200 walls are closed at both ends.
8. **129/138 are the CROUCHED cover loop/end, not "slide-cover" actions.** 129 `pl_act_cover_wall_loop` is reached from 127 (LT held + A near low cover), from 453 (slide/dive into *any* cover — full `0x4000/0x14000` **and** low `0x8000`) and from 173. Do not restrict slide-to-cover to full-height walls (old viewer bug, fixed 2026-10-20k). High (standing) cover is the separate 85/87/91–105 family.
9. **Low cover is entered with LT held + A (sprint button), not A alone.** All 11 traced 127 requests came from 33/34 (weapon ready) with stick neutral; native picks 85 vs 127 in the same function by `bl&4` (`0xa68ad3 push 0x55` / `0xa68ade push 0x7f`). A without aim near low cover is UNTRACED — do not invent it. A + stick forward while aiming is the dive 413 (which can itself end in 453 → 129).
10. **Collision flags are per `.sbc` file, and `h_eff` uses different bits.** Cover semantics (`0x4000` full, `0x8000` low, `0x1000000` = upper part of a low object above ≈120 cm) are only valid in `h_scr.sbc`. `h_eff.sbc` flags (`0x100/0x1000/0x1200/0x2000/0x3000/0x4000`) are bullet/effect material classes — never feed them to cover/ledge logic.
11. **Ladders are layout gimmicks, not collision.** `cSetInfoSmVLadder` (`uSm9000` generic "はしご", `uSm9040` wooden ladder) in `sNNNNSoft/.../sNNNN_kNN.lot` carries `mPosition`, `mAngle` (yaw ±π/2, 0, ±π/4), `mHeight` (550 cm on s1202) and `mbHandle`; it can be switched by stage FSMs (e.g. `s1202Soft/.../fsm/plan/fix/hasigo_off.fsm`, *hasigo* = ladder). `mPosition.y` is **sometimes the top (≈550) and sometimes the bottom (≈0–5)** of the ladder — verify against `h_scr` floor heights per instance before using it as an anchor.
12. **There is no generic "ledge" object.** No `cSetInfo*` ledge/drop/hang class exists in extracted layouts (only `cSetInfoSmJumpArea uSm9003` on s0101, a scripted jump trigger). The traced 1m routes are now viewer-implemented using adjacent `h_scr` floor heights; the 70–135cm geometry threshold and non-1m/scripted ledge semantics remain unverified.
13. **Use the stage scheduler before hiding scenery.** `<id>_00.sdl` maps `uScrModel` objects to resource models and initial `mDrawMode`; the current evidence-backed baseline is bit 0 set = draw, clear = omit. Match by the SDL `mpModel` path and inspect bounds/keys; do not use name heuristics. Frame-0 handling is a baseline, not dynamic schedule support. Details and cross-stage examples: [STAGE_SCHEDULE.md](STAGE_SCHEDULE.md).

> **⚠ Ghidra MCP preflight (mandatory, before any BH6.exe work):** at the start of every session that touches the game executable (static analysis, sweeps, trace probe staging, address validation), first check the Ghidra MCP connection (`local-mcp` / `ghidra` server, or `python3 scripts/re6_sweep.py --groups-only <key>`; "Connection refused" = not running). If it cannot be reached, **tell the user immediately, before beginning the work**, report the exact failing operation/status (distinguish a refused connection from HTTP 404/tool-routing errors), and prompt the user to attempt to fix the Ghidra connection issues; also ask them to confirm Ghidra is open with BH6 loaded. A 404 may indicate an adapter/route mismatch rather than a closed program (the legacy bridge expected REST routes while PyGhidra MCP exposes `/mcp`); do not treat it as proof BH6 is absent. Retry the preflight after the user attempts the fix. Do not silently fall back to objdump-only analysis; objdump (`/tmp/bh6.dis`) is acceptable only after the user has been told about the failure and explicitly chooses to proceed without Ghidra.

> **Status key:** [IMPLEMENTED] executable viewer path; [PARTIAL] viewer route exists but native logic, bindings, or state inputs are approximated/placeholders; [STATIC ANALYSIS ONLY] Ghidra behavior is documented without a viewer path. Existing `[C]`/`[P]` tags describe evidence confidence, not implementation status.

### Permanent discovery and implementation-status protocol

- Track reproducible viewer/native/tool defects in [BUG_INVESTIGATIONS.md](BUG_INVESTIGATIONS.md), separating observed results from hypotheses and preserving exact reproduction commands; static/native and viewer evidence must not be conflated.
- Tag every new Ghidra finding and touched related section with exactly one status: **[IMPLEMENTED]** only when the behavior is wired into the viewer path in `re6_archive/src/combat.rs` and/or `re6_archive/examples/play.rs`; **[PARTIAL]** when only a limited/approximate path is wired; otherwise **[STATIC ANALYSIS ONLY]**. Native evidence, parsed assets, action-table rows, and documentation alone never qualify as implementation.
- Before claiming [IMPLEMENTED] or [PARTIAL], inspect the actual caller/binding and execution path in `combat.rs`/`play.rs`; cite the path and tests. If no viewer binding exists, keep the finding static-only and do not add speculative runtime code just to change its tag.
- Put the implementation tag beside each finding and on each related touched subsection (including action-table/combat summaries); never rely on a document-wide heading or neighboring feature's tag to classify it. Retain Ghidra confidence tags separately.
- In each fresh discovery pass, check existing sweeps/specs for novelty, preserve Ghidra addresses, action IDs, predicates, transition destinations, and uncertainty, and label all novel and collateral findings. Keep evidence confidence (`[C]`/`[P]`) distinct from implementation status. Apply status per finding/subsection, not just per document: mixed sections must not let a static-only item inherit an adjacent [IMPLEMENTED] tag.
- Record the detailed evidence in the authoritative technical spec (`PLAYER_CONTROLLER.md` or `ANIMATION_FORMAT.md`), then update the related `ACTION_TABLE.md`, `COMBAT_MECHANICS.md`, and this handoff as appropriate. Keep this handoff's coverage table honest: static-only discoveries do not increase executable coverage. Revisit status only after viewer wiring and verification.

### Required discovery-pass tracking record

- Assign the next unused `Sweep N`; check existing specs first so rediscovered mechanics are labeled as corrections/cross-references, not new discoveries. Include every novel primary and collateral finding, with its own implementation-status tag.
- Preserve Ghidra function/address and callback-slot evidence, action IDs/names, exact predicates and transition order, and unresolved meanings/timing. Record detailed control flow in `PLAYER_CONTROLLER.md`; add the animation-facing summary in `ANIMATION_FORMAT.md`, row cross-references in `ACTION_TABLE.md`, gameplay summary in `COMBAT_MECHANICS.md`, and a concise pass record here. Cross-link all touched records and tag them explicitly.
- Treat action-table metadata and Ghidra request destinations as static evidence, never proof of a viewer implementation. Before using `[IMPLEMENTED]` or `[PARTIAL]`, inspect the actual `combat.rs`/`play.rs` binding and caller; cite it. If absent, label `[STATIC ANALYSIS ONLY]` and do not add speculative runtime code.
- Close each pass with a viewer-binding check, exact verification results (including tests and `git diff --check` when code changed), and a statement that static-only findings do not increase coverage. Leave unresolved clip identities, input meanings, event frames, and status semantics explicit; update tags only after implementing and verifying a real viewer path.
- Ghidra callback triage: see [ghidra-scripts.md](ghidra-scripts.md) and run [`re6_animation_callback_sweep.py`](../scripts/ghidra/re6_animation_callback_sweep.py) inside Ghidra with BH6 open. It inventories callback-table rows and prioritizes candidate decompilations; manually verify novelty, semantics, assets, and viewer bindings. The script does not update specs or status tags.

### No-guess protocol for unresolved native behavior (mandatory)

Sweep73's binding shipped viewer-side guesses (135° rear cone, 9-vs-10 side choice, 21/22/23 cone split, `InterruptPolicy::Always` for `FUN_00ab5a30`) that later static work partly contradicted. Do not repeat this.

- **Never silently invent a predicate, threshold, angle, clip choice, priority, or arbiter substitute.** If native evidence for a choice is missing, stop before coding that choice and present it to the developer *in the session*.
- **Present an options block** for each unresolved choice, before implementing: (1) the exact unknown and why it blocks; (2) what is already proven (addresses, branches); (3) 2–4 concrete ways to resolve it, cheapest first — e.g. a specific `local-mcp_search_code` literal / `re6_sweep.py --decompile|--disasm|--xrefs` query the agent can run now, a Script Manager run the developer must do, a `scripts/run_trace.sh N` probe with the field to log, an Xvfb/visual check, or asking the developer what the live game does; (4) a fallback placeholder the developer may explicitly approve. Use `ask_user_question` when available.
- **Run the cheap static options yourself first** (literal search for the request byte, decompile the entry helper/arbiter) — most "no producer found" gaps close in one or two queries.
- **Approved placeholders** must be: isolated in one named fn/const, commented `// PLACEHOLDER (approved <date>): <unknown>; resolve via <option>`, tagged [PARTIAL] (never [IMPLEMENTED]), listed in the pass record under "Open guesses", and covered by a test that asserts only the proven part.
- **Defer instead of guessing** when the developer is unavailable: bind only the native-proven part and leave the rest static-only.

### Modular search scripts and animation-master scope

- Continue creating small, single-purpose search/probe scripts as repeatable questions emerge. Keep offline Python archive parsing, Ghidra Script Manager automation, MCP-assisted interactive analysis, and viewer checks explicitly separate; the MCP endpoint does not imply custom-script execution. Orchestrate proven modules later rather than starting with a monolithic script. Index each reusable tool in [ghidra-scripts.md](ghidra-scripts.md) with path, purpose, and runtime; append a compact record for **every run** (date/command, inputs, result/output, errors, limits). Never let a heuristic silently create findings, update implementation tags, or edit specs.
- **Permanent script layout:** keep all Ghidra Script Manager scripts under `scripts/ghidra/`; keep standalone CPython/MCP tools directly under `scripts/`. Do not recreate `re6_archive/scripts/Ghidra Scripts/` or duplicate scripts across both roots. Add `<repo>/scripts/ghidra/` once to Ghidra's script search path. Dated logs may retain their original execution paths; links and current commands use the canonical path.
- **Resweep standing rule:** append each pass to [RESWEEPS.md](RESWEEPS.md); inspect the existing Ghidra scripts and always attempt an appropriate extension/merge. If no existing script fits, create a focused one and record why extension/merge was unsuitable; update the index and record every invocation.
- Current baseline is substantial but human-led: 74 documented animation sweeps; 717 action/evaluator rows; and 21/23 selected behavior clusters with some viewer path. The 21/23 ratio is scoped cluster coverage, not coverage of the action table or native animation behavior. The callback sweep is an inventory/triage prototype: it groups table rows, compares simple spec text, gathers call references, and decompiles up to 32 ranked candidates. Its first user-reported Script Manager run hit `OverflowError: Cannot convert value to Java int` because the default 717-row scan treated enemy metadata row705 (`0xbf666666`) as a player callback pointer. The scanner now defaults to player rows0–704 (705 total), rejects larger counts, and passes callback values through the `toAddr(String)` overload. The user reran it successfully; `scripts/animation_callback_triage_report.txt` records 705 slots scanned, 111 unique callback functions, 100 invalid/unresolved nonzero entries, five specs found, and one successful decompilation out of a 32-function limit. These unresolved entries require manual triage and are not proof of runtime errors. The 717-row total action table includes enemy metadata rows705–716. The report's top score-11 candidate is `FUN_00ab8ba0` / action54; it remains an unverified lead, not a new finding. The script does not infer control-flow meaning, clip identity, timing, or viewer implementation.
- Planning estimate (one experienced RE/Ghidra engineer, current BH6 project/specs available): **about 2–4 weeks** for a useful, reproducible master *triage workflow*—validate the Ghidra script, normalize cross-layer inventory/report output, and test/tune against representative evaluator families. A broad, manually corroborated catalog of action semantics, request producers, animation assets, and viewer bindings is **multiple person-months**; it cannot be achieved by pattern matching alone and has no defensible fixed completion date until row coverage and semantic scope are defined. The live Ghidra run and the documented MCP port mismatch are schedule risks.

### PyGhidra sweep tooling consolidated (2026-10-16)

- All read-only MCP audits now run through **one** runner: `python3 scripts/re6_sweep.py --list | <key...> | all [--groups-only]` (`scripts/re6_sweep.py` = stdlib MCP client + action/callback/param table decoders + step engine; `scripts/sweeps.py` = per-sweep data). The `sweeps.py` docstring is the **master template** for new player-animation sweeps: add one dict entry (rows/anchors, callback groups, decompile list, needles, searches, xrefs, raw disasm, byte/struct checks, or a `call` hook for a bespoke decoder) instead of writing a new script. Start cheap with `--groups-only` (~1 s) before full decompiles (`all` ≈ 2.5 min).
- Retired: 11 `scripts/sweep*_audit/resweep.py` files, `pyghidra_mcp.py`, `action_table.py`; GUI helpers `create_sweep68/69_callback_functions.py` merged into idempotent `scripts/ghidra/create_callback_functions.py`. Verified `all` PASS with output equivalent to the old scripts (24,572 vs 24,597 lines; headers only). Doc commands were rewritten to `re6_sweep.py <key>`. Unchanged/separate: `sweep-27_attr_scan.py` (archive parser, no Ghidra), `ghidra/re6_animation_callback_sweep.py` and `ghidra/re6_locomotion_start_audit.py` (Script Manager runtime), GDB/Wine launchers.

### Disassembling callbacks without a Ghidra function (agents do this themselves — never ask the user)

Many evaluator callbacks (e.g. Sweeps 73–76) have **no Ghidra function boundary**, so `--decompile` fails with `Function or symbol 'FUN_…' not found` and Ghidra has no code units there. Do **not** ask the developer to disassemble by hand or run the Script Manager just to read a body — do it yourself:

1. `python3 scripts/re6_sweep.py --binary /BH6.exe --rows ROW… --xrefs 0xADDR` — confirm the callback address and its DATA slots.
2. `python3 scripts/re6_sweep.py --binary /BH6.exe --disasm 0xADDR:N` — N instructions. If MCP has no code units at ADDR it silently lists the *next defined function* instead; the runner now detects that (first listed address ≠ ADDR), prints `NOTE: MCP listing starts at …; using objdump on raw bytes`, and disassembles `read_bytes` output with binutils `objdump -D -b binary -mi386 -Mintel --adjust-vma=ADDR` (installed at `/usr/bin/objdump`). Increase N until you reach the final `ret 0x4`; follow `jmp DWORD PTR [reg*4+TABLE]` switch tables with `--hex TABLE:SIZE`.
3. `python3 scripts/re6_sweep.py --binary /BH6.exe --hex 0xADDR:SIZE` — SIZE = bytes up to and including the last `ret` (end address − ADDR). Prints 96-char quoted hex lines to paste straight into a `("bytes", label, 0xADDR, bytes.fromhex(…))` sweep step; pin switch tables and float constants the same way.
4. Decompile the *callees* normally (`--decompile FUN_00a47700 …`) — helpers usually do have functions.
5. Add the callback to `scripts/ghidra/create_callback_functions.py` so a later (optional) Script Manager run gives it a boundary; that is a convenience for decompilation, not a prerequisite for the sweep.

Reading raw x86 conventions used throughout: callbacks are `__thiscall` with `ECX = uPlIntel` context and `[esp+4] = player`; request bytes are `uPlIntel + 0x484 + action_id`; the pushed constant before `FUN_00a47700`-style dispatchers is the destination action id; `FUN_00a45d60` returns the normalized `player+0x4e88` selector.

### Coverage report + sweep-driven traces (2026-10-16)

- `python3 scripts/coverage.py` regenerates `PLAYER_ANIMATION_COVERAGE.md`: 705 player rows → 157 evaluator groups, sorted least-covered first (work queue). First run: S 336 rows/43 groups, T 56/11, D 644/120, V 135 rows, 45 rows/27 groups with nothing. `--verify` confirmed ACTION_TABLE.md evaluators == live Ghidra for all 705 rows. Marks are heuristic (D = any address mention).
- In-game probes now live in `sweeps.py` `"trace"` blocks; `scripts/run_trace.sh KEY` loads `scripts/trace_gdb.py` under winedbg --gdb, log `/tmp/re6-trace-latest.jsonl`. `re6_sweep.py --groups-only KEY` validates probe addresses (25-26: all 16 return sites are `CALL 0x00a4a9e0`; four get-up vcalls disassemble). Sweep 25-26 trace = the former recovery-gate probe minus the obsolete bit2-setter (bit2 = run magnitude, see above). **Infra bug (fixed 2026-10-16, needs one confirming run):** every live trace so far (both `run_trace.sh` runs and all older `/tmp/re6-recovery-gate-*.jsonl`) logs 1–2 hits within the first minute and then nothing — not even a `repeat_count`, although the second prone trial must re-hit the 16-site predicate. That is the debugger going away, not the game: the heredoc ended in a bare `continue`, so any stop not swallowed by a probe (Windows exception → SIGSEGV/SIGTRAP etc.) returned gdb to its prompt, stdin hit EOF, gdb quit and winedbg detached; the game kept running untraced. Also `ReturnsProbe.stop()` created a temporary breakpoint, which GDB forbids inside `stop()`. Fixes in `scripts/trace_gdb.py`: return-site breakpoints are pre-installed (`ReturnSite`, `PENDING[(thread, pc)]`); `run()` loops `continue` until the inferior exits; unswallowed stops are logged as `debugger_stop` (signal, pc, thread) and exit as `trace_ended`. `run_trace.sh` now tees the gdb console to `/tmp/re6-trace-latest.gdb.log`. A healthy log ends with `trace_ended`; if it doesn't, read the `.gdb.log`. Mock test: `/tmp/mockgdb_test.py scripts`. Prior data still stands: action427 recovery, HP900, AL=1 → selector `0x00a5ae80` → 446 (seen with `+0x4e78` 0x80 and 0x00); 447 still unconfirmed. **Run 3 (post-fix, 12:39):** debugger survived to exit (`trace_ended` exit 0, zero `debugger_stop`), so the infra fix holds — but it again captured only one 427 recovery (`+0x4e78=0x80`, AL=1 → 446). Reason: in the stick-held trial the player scooted first (action 428, `FUN_00ac1a90`), which runs the *same* aim-released → `FUN_00a4a9e0(1)` → `FUN_00a5ae10` get-up path, but its return site `0x00ac1bbb` was missing from `S25_RECOVERY_SITES` and the selector probes filtered `actions: [427]`. Fixed: site added, selector filter now `[427, 428]` (`re6_sweep.py --groups-only 25-26` PASS). Note `FUN_00a4a9e0` has 28 call sites in total (incl. `0x00ab351f`, `0x00ab3ac0`, `0x00ab3bec` and non-player ranges); the sweep list covers only the player mode-1 evaluators. Next run: same two trials; scooting is fine. **Run 4 (12:45) — 447 CONFIRMED, infra stable:** `trace_ended` exit 0, 4 records, no `debugger_stop`. Trial 1 (stick released): action 427, `+0x4e78=0x80`, site `0x00ac1a4a`, AL=1 → 446 at `0x00a5ae80`. Trial 2 (full stick, no deliberate scoot): player was already in **428** (full stick from prone enters the scoot state immediately), `+0x4e78=0x408f` (bit 2 set), site `0x00ac1bbb`, AL=1 → **447** at `0x00a5ae78`. Encoded as assertions in `re6_archive/src/combat.rs` (`get_up_and_stumble_evaluators_follow_native_priorities`). Get-up selection 446/447 is closed; 448/449 (HP<2) remain trace-unobserved but follow the same branch.
- To add a trace: put `"trace": {"prompt": ..., "probes": [...]}` on a sweep entry (schema in the `sweeps.py` docstring), run `--groups-only KEY`, then `run_trace.sh KEY`; several keys can be traced in one session.

### Sweep 27 archive-attribute scan verification (distinct from player animation Sweep 27)

- [`scripts/sweep-27_attr_scan.py`](../scripts/sweep-27_attr_scan.py) is a standalone Python archive parser for the single Sweep 27, not a Ghidra Script Manager script; it checks `.fsm`, `.sce`, and `.lot` XFS `mAttr` values for bit `0x40000`. Run from this repository with `python3 -u scripts/sweep-27_attr_scan.py nativePC` (redirect output for a persistent log).
- Verified full `nativePC` run: **2,971 archives, 13,092 XFS objects, 0 errors, 0 hits**; elapsed ~255 seconds. Python 3 `py_compile` passed. The optional `HASHES`/`dti_names.pkl` mapping was unavailable/not supplied, so class hashes were unlabeled. Temporary output: `/tmp/re6-sweep-27-attr-scan.log` (name normalized after the run); no report artifact was added to the repository.
- The run did not use Ghidra APIs. The configured pyghidra endpoint on port 8000 responded, but the exposed `ghidra` adapter attempted port 8080 and refused the connection. Treat this as an offline asset-scan result, not MCP corroboration; repair the adapter endpoint before Ghidra-backed checks. No action-evaluator finding, viewer binding, or coverage change is claimed.

### Player animation/movement coverage (audit)

Coverage basis: 23 behavior clusters selected from the Ghidra sweeps and player-animation references below; a cluster counts as covered when an executable viewer path exists (including partial paths), not when native game parity is complete.

| Finding cluster | Status | Executable coverage / limitation |
|---|---|---|
| LMT pose playback, paired layers, root motion | [IMPLEMENTED] | Viewer animation pipeline; open format/physics approximations remain documented in `ANIMATION_FORMAT.md`. |
| Locomotion phase/start/loop/stop/turn transitions | [IMPLEMENTED] | Phase cursor and clip-completion handoff; phase map is inferred from static FSM evidence. |
| Aim begin/hold/end and standing fire | [IMPLEMENTED] | Bound viewer clips and request path; native timing/weapon cadence is not fully reproduced. |
| Slide 411, stand/get-up and prone entry | [IMPLEMENTED] | Paired body actions; native collision/event gates are simplified. |
| Slide turnaround 415 | [IMPLEMENTED] | BhB44/45 pair and root-driven yaw; camera follow rate is viewer-tuned. |
| Prone ready/scoot/roll/fire 427–433 | [IMPLEMENTED] | Bound paired/lower-only clips; specialized fire 423–426 has a separate partial evaluator path, with native request and roll-cancel windows unresolved. |
| Melee 381/382 and 373/376 | [IMPLEMENTED] | Paired AcA clips and two-hit route; Helena/Ada reuse Leon's 52–87-frame follow-up window pending per-action event data. |
| Action/status word subset (`+0x4e68`, `+0x2a08`, `+0x4e78`, `+0x4c0`) | [PARTIAL] | Viewer emulates selected bits; `PL_2A08`, `PL_4E68`, `PL_4E78`, and `PL_4C0` are startup snapshots, not live native state/event production. |
| Cover-ready 172/261 continuation | [PARTIAL] | Stage/field inputs drive static-derived branch helper; cover loops are `StateOnly` placeholders with no native clip binding. |
| Cover-loop requests 420–422 | [PARTIAL] | Input order and context resolver are wired; route actions are `StateOnly`, and context fields are environment/test state. |
| Prone reload 434 and specialized fire 423–426 evaluators | [PARTIAL] | Viewer routes recovery through the HP/`+0x4e78` get-up selector and models prone-fire movement/re-fire/completion; native stand/request-byte gates, req[38]/[41]/[42] handler outputs, and weapon cadence remain approximate or unmodeled. |
| Prone equipment completion 435–438 | [PARTIAL] | Bit-28 completion and bit-5 → 456/427 fork are wired; StateOnly timer substitutes for native clip completion and equipment handlers remain out of scope. |
| Cover-entry 450–453 | [STATIC ANALYSIS ONLY] | Cover selector/context routes are documented only and remain out of scope. |
| Prone-turn completion 461–465 | [IMPLEMENTED] | Tested fixed completion mapping: 462/463 → 428, other variants → 456; StateOnly timing/visuals are placeholders. |
| Aim strafe/right-stick look bias and dash exits (Sweep 11) | [PARTIAL] | Viewer wires aim-leg sectors, look-stick angle, dash heading, and bank fallback; cover-side and exact native event/option gates remain out of scope or approximate. |
| Traversal/vault exits and general native evaluator dispatch | [STATIC ANALYSIS ONLY] | Static action/callback control flow; no general native evaluator runtime in the viewer. |
| Damage-lying recovery and damage-reaction continuations (Sweep 26) | [PARTIAL] | 588/590 and shared player callbacks are wired/tested from explicit state/request/event snapshots; `combat::native_mode1_predicate_al` models/tests the raw `AL` result but is not live-wired because snapshots lack `player+0x4f68`/`+0x301c`; field meanings, event production, and StateOnly clip/timing remain unresolved. |
| Damage-upper action607 clear-context exit (Sweep 12) | [PARTIAL] | Clear-context completion→1/0 mapping is [IMPLEMENTED] and tested with explicit snapshots; cover-context branch and live event/request producer remain out of scope or snapshot-driven. |
| Get-up evaluator 446–449 (Sweep 27) | [PARTIAL] | Reselection/event exits are wired; 446 uses B0xc6, 447 has four directional layer pairs (three trace-backed, rear-right asset-inferred), 448 remains StateOnly, 449 retains its fixed clip; live event bits and exact blend caller remain unresolved. |
| Critical downed crawl/turn/fire 688–691 (Sweep 29) | [PARTIAL] | Critical/timer, fire, aim, 689/690 priority and completion routes are wired/tested; animation timing and live event/request production remain approximations. |
| Damage-contact clear-state exits 663–666 (Sweep 33) | [PARTIAL] | Context-free completion 663–665→1/4 and fixed 666→dash8 mappings are [IMPLEMENTED] and tested with explicit snapshots; context/stage branches remain excluded and StateOnly timing is a placeholder. |
| Reaction-ex clear-state exits 675/676 (Sweep 34) | [PARTIAL] | Clear-context completion→walk-to-wait1/walk4 mapping is [IMPLEMENTED] and tested from explicit predicate snapshots; common request arbitration and context/cover branches remain excluded. |
| Stumble recovery 670–672 (Sweep 35) | [PARTIAL] | Fixed completion → walk 4 / dash 8 mapping is [IMPLEMENTED] and tested; StateOnly timing and visuals are placeholders. |

**Coverage ratio:** 21/23 clusters (91.3%) have at least a wired viewer path; 2/23 (8.7%) remain static-only. The added evaluator routes are partial where StateOnly clips, explicit state snapshots, or unresolved native gates stand in for game runtime behavior. This is a scoped cluster ratio, not a claim that 90% of all action-table rows or native behavior is ported.

Repo `Resident Evil 6/`, crate `re6_archive/`. See `git log` for HEAD; CCD stabilization is the latest commit.
Target: Leon (`pl0000`) on `s1200` with pistol `1012` (Wing Shooter, stand-in for Xbox `uWp0000`) and
shotgun `1020`.

Behavioral requirements for movement and combat sweeps: [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md).
Use the Ghidra-backed action/state mappings there alongside [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md)
and [ACTION_TABLE.md](ACTION_TABLE.md); community-guide techniques are explicitly labeled as unverified.

## Safety rules (mandatory)

- **Never launch Bevy on the host display** (it froze Pop Shell/X11 and logged the user out).
- Headless only: `LIBGL_ALWAYS_SOFTWARE=1`, `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`
  (`lvp_icd.x86_64.json` does not exist), `xvfb-run -a`, capture with `/usr/bin/import -window root`
  (`~/.local/bin/import` is a no-op shield), then kill the viewer.
- Ready-made wrapper: `scripts/re6cap.sh <out.png> [stage]` (env passes through). It first builds
  `target/release/examples/play` with `cargo build --release --features viewer --example play`, then
  runs it under Xvfb with `SHOT=<out> SHOT_FRAME=${CAP_FRAME:-180}`. The `viewer` feature is enabled
  by default, so `cargo run --example play` works directly; pass `--features viewer` explicitly when
  building/launching if desired. `SHOT` forces a fixed 1/60 s update step
  (`TimeUpdateStrategy::ManualDuration`, also `FIXED_DT=1`), and the viewer saves its own swapchain
  image at that update, then exits 60 updates later (the trace continues through exit). **Frame-exact**:
  two identical runs are pixel-identical
  (`compare -metric AE` = 0), so on/off pairs (`GRIP_IK=0/1`) sit on the same animation frame. The old
  wall-clock `sleep 12; import` path drifted ≥1 frame between runs. Log in `/tmp/re6cap.log`.
- **▶ HYDRA HAND — FINAL (2026-10-27), supersedes the two notes below and the BI-025 refit:** the
  game draws hand shapes as pre-posed body parts and hides the finger-boned hand. Tables
  `0x176c908`/`0x176c960` are **0-indexed**, so Hydra (6,7) = parts **40 / 43** (not 40/41). The viewer
  now swaps those parts in for `GRIP_IK_OFF` weapons (`HandShapeParts`, `HAND_SHAPE_PART` in
  `examples/play.rs`) at the native wrist (1022 `SUPPORT_GRIPS` refit removed, relaxed-shape-1 support
  override reverted, `HYDRA_LEFT_SHAPE7` refitted to part 43 as fallback). Before touching Helena's
  left hand read `docs/WEAPONS.md` "Hydra support hand — DO NOT".
- **Hydra grip fixed, solver back on (2026-10-26) [SUPERSEDED — see "HYDRA SUPPORT HAND" above; part 41 below is WRONG, it is 43]:** `equipment::GRIP_IK_OFF` is now empty (kept as a
  per-weapon hook, env `GRIP_IK_OFF=<ids|none>`). The real fault was the hand **shapes**, not the
  solver: the exe's default shapes come from pair table `0x176ca68` indexed by the weapon row's
  hand type (+0x54, `FUN_00e0f780` arg 22; reader `FUN_00a66f10`): `0(1,1) 1(2,1) 2(12,13) 3(6,7)
  4(8,1) 5(12,13) 6(12,13) 7(14,15) 8(16,16) 9(21,21) 10(2,1) 11(17,1)`. Hydra is type 3 → (6,7);
  the viewer used the shotgun's (12,13), whose open support hand sank through the barrels (which
  sit 4–7 cm lower in the joint-9 frame than the 1020 forend, while both share the same ArA clip
  wrist). In-game, shapes are body mesh parts (shape → part via `0x176c908`/`0x176c960`; Hydra 6/7 =
  parts 40 / 43, the `lod 0x03` 532/535-vertex wrist meshes); `examples/probe_handfit.rs` fitted finger
  locals to them (`HYDRA_RIGHT_SHAPE6`/`HYDRA_LEFT_SHAPE7` in `play.rs` `hand_shapes`, chamfer
  1.64→0.40 / 2.58→0.82 cm). With 6/7 + solver: `GRIP_TRACE` clearance −0.04…−0.67 cm, palm
  push-out still at its 0.20 clamp (`/tmp/a_on*.png`). Old opt-out reasoning (far-wall goals) only
  held for the 12/13 open hand.
- Useful env: `CAP_FRAME=<n>` (capture update), `GRIP_IK=0` / `GRIP_IK_OFF=<ids|none>` / `GRIP_TRACE=1`, `ANIM_FPS=0` (freeze f0), `WEAPONS=1012|1020`, `CAM_FREE=dx,dy,dz[,h]` (front view of
  the hands: `-120,20,-110,95`; close-up `-50,-10,-45,95`), `CAM_AT=weapon` to aim that camera at
  the weapon root (without it `h` targets player height), `GRIP_AXES=1` (weapon root axes + left
  socket sphere), `TRACE=1`, `HAND_TRACE=1` (sprint wrist XYZ, player-root-local cm; see BI-001),
  `HAND_IK=0/1`, `MOUNT_<id>=x,y,z[,ax,ay,az]` (cm, deg).

## Agent Code Editing Guidelines

- **Targeted Blocks Only:** Never rewrite or replace large chunks of a file or entire functions when only a few lines are changing. Keep replacement blocks minimal.
- **Always Read First:** Immediately before generating an edit block, call `load_file` to inspect the exact current file contents. Match the on-disk whitespace, newlines, and surrounding context precisely; if the environment names this operation differently, use its equivalent file-reading tool.
- **Omit Unused Comments:** Keep untouched code, block comments, and boilerplate out of `oldText` matchers. Use tight, unambiguous structural anchors such as unique function headers or variable names.

## Slide/prone camera and aiming follow-up

- `examples/play.rs::follow_camera` now blends camera-list entry 3 during slide 411 and prone-ready
  427 (12 frames); entry 3 has a low profile (`eye=(-30,25,-110)`, `target=(-30,90,200)`, `mType=3`).
  `PRONE_CAM_ENTRY` overrides it. The camera collision ray starts at the blended eye height (25 cm
  at full low posture), rather than a fixed standing-head point. Headless captures still show tight
  slide framing; entry 3's native action-state mapping remains an inference, not proven from
  `pl0000.UNK#1AADF7B7`.
- Native camera hook found in Ghidra: `FUN_0062c840` reads `player+0x4e68` low-posture bit 4 and
  updates follow-camera tracking; `FUN_00a56180` selects `std-*` versus `dwn-*` body retarget weights
  from the same bit. They support a distinct low posture camera/pose path, but do not establish the
  viewer's camera-list entry selection.
- In `action_manager`, slide and prone body actions remain in paired layer-0 motions; slide **411**
  and prone **427–433** keep `ACTION_LOW_POSTURE`, matching native slide init `FUN_00dc9fc0` and the
  prone state. `player_move` tracks camera yaw on ready/scoot/fire, not on rolls. Prone Fire now
  selects verified paired BhA **166/167**, action **433**, instead of standing upper fire/hold.
  Releasing Aim gets up through 449 (rolls finish first); the low camera releases smoothly.
- **Down-aim foot clipping diagnosis/fix:** Ghidra shows `FUN_00dc9fc0` sets `+0x4e68` bit 4 on
  slide entry 411; the viewer incorrectly cleared it until action 427, so pitch used `normal-D` after
  leg IK. A probe of actual blocks 200/164 found the raw crossfade's toe Y stable, but applying
  `normal-D` to slide 200 drove toe Y negative at frames 30/108; `lie-D` kept both toes positive.
  `is_low_posture_action` now preserves the native low bit and selects Lie groups for 411 and
  427–433. Detailed numbers are in `ANIMATION_FORMAT.md` §7.10. Sensitivity was not changed.
  Still required: Xvfb visual confirmation of down-aim slide 411→prone 427.
- **Native reverse-slide turnaround (Ghidra follow-up):** `FUN_00ac1c00` produces `req[415]` for a
  nonzero stick-direction class when `|angle| >= cfg+0x60` (comparison at `0x00ac4cb4`; numeric
  threshold not recovered). The slide evaluator `FUN_00abf930` accepts it only inside layer-0/coll-0
  event bit 31; on clip 200 that window is frames **30–60**. The `req[415]` branch has no additional
  `+0x4e68` / `+0x4e78` turn-specific mask; higher-priority cover/get-up branches can win. Otherwise
  it transitions through `FUN_00a5ae90(...,0x20000)` to distinct action **415**
  (`pl_act_sliding_turn`, evaluator `FUN_00abfb20`), motion 300 → target moveset BhB clip **44**
  fallback (78 frames). Turn init is `FUN_00dca570`; it sets low-posture/weapon-state flags but not
  yaw. The entry helper keeps yaw under lock-on, otherwise sets target yaw `+0x4e9c` −
  `FUN_00a54170()` (weapon kind `0x116` retains current yaw); the functions do not implement a facing snap. Asset data
  shows BhB44 reaches −180° root yaw by frame 30 and travels +506.9 cm local +Z over 78 frames; there
  is no separate native action ID between 411 and 415. A dedicated collision-offset register remains
  unestablished. Viewer action415 uses paired BhB44/B45 and entry-yaw translation, turns the camera continuously with the root motion at a 4.0 rad/s limit, then smoothly catches up any remaining yaw error. Details:
  `PLAYER_CONTROLLER.md` Sweep 20 and `ANIMATION_FORMAT.md` §7.27.
- Headless Xvfb capture of the rebuilt viewer at update150 reached Action415/BhB44 frame30/78 at 538 cm/s; the low camera framing cropped much of the body, so the runtime action/clip is confirmed but a full-body visual review remains.
- **Sprint/run-start retrigger (latest investigation; unresolved):** User reports Leon's hands spring
  forward/back/forward before proper sprint animation. The earlier viewer fix gates start-phase
  transitions until `Playing::then` completes; added phase/successor and BhA54/BhB18 completion tests.
  `cargo test --release --features viewer --example play` passed 47/47; targeted rustfmt and
  `git diff --check` passed. Release build warning `mapped_player_evaluator_step` was fixed with
  `#[cfg(test)]` in `re6_archive/examples/play.rs`.
  Ghidra `FUN_00a68e30`: bit 3 of `player+0x4e68` enables the FSM; phase is `+0x5048`, prior selector
  mode `+0x504c`; action 8 (`+0xf58`) maps to intent `0x10`. From phase 0, mode `0x11` / phase `0xf`
  selects run columns from table `0x176c378` (forward row 2 run entries 54/60; active-bank resolution is
  untraced). While motion-state byte `+6` bit 2 is clear, `FUN_00a5ce50(0x11)` reuses each layer's
  current frame as its start-frame argument (`+0xff` lower, `+0x19f` upper); static code does not show
  a frame-0 restart in this held-intent path. When complete, mode `0x12` / table `0x176c5b8` starts phase `0x10`. Release during
  `0xf` can start stop mode `0x17` / phase `0x11`; renewed sprint in stop requests mode `0x11` again,
  a plausible input-sensitive re-entry. `FUN_00a49ad0` resets `+0x5048` and clears `+0x4e74` bit 0.
  The viewer at the time used BhB 18 → BhA 78; current sprint entry is BhA 54 → BhA 78 from idle/start phases or BhA 78 at carried phase from loops, and release uses BhA 80 → idle. Held-sprint Xvfb trace (2026-10-14, update 180) logged
  one BhB18 pass cursor 0→19 and one handoff to BhA78, no re-entry. Separate update5/9/13/17/20/24
  captures show clip18 frames5/10/16 then clip78 frames1/5/10 (`/tmp/re6-sprint-start-contact.png`);
  this is one start→loop sequence, not a repeated start (`BUG_INVESTIGATIONS.md`).
  Follow-up MCP audit (2026-10-15) is saved at `/tmp/re6-locomotion-start-audit.log`; focused
  `scripts/ghidra/re6_locomotion_start_audit.py` (moved from `re6_archive/scripts/Ghidra Scripts/`) is indexed and CPython syntax-
  checked, but has not been executed in Ghidra Script Manager. A separate raw-table read (`/tmp/re6-locomotion-start-tables.log`)
  confirms run-start row 2 `(20,26,54,60)`. `probe_layers` shows BhB19 wrist tracks (bones 8/13)
  rotate up to 105°/146° from frame 0; bank-A BhA55/61 reach 60°/119° and 54°/121°, while BhA79
  reaches 153°/179°. `probe_arms` finds FK wrist envelopes of BhA54/60 `L=(7,21,49)/(9,21,49) cm,
  R=(22,31,70) cm` vs BhA78 `L=(53,49,76), R=(51,45,69) cm`; bank-B clips vary strongly. These are
  asset maxima/envelopes, not frame sequences or proof of replay. `probe_arms` hand-IK displacement
  is 0.3–0.5 cm mean, ≤1.4 cm max, much smaller than FK arm swing. `HAND_TRACE=1` now logs each
  sprint-phase wrist position after transform propagation as player-root-local XYZ centimeters,
  alongside phase, source/clip cursor, upper overlay and fade. Capture with
  `HAND_TRACE=1 AUTOMOVE=0,1 AUTOSPRINT=1 CAP_FRAME=180 scripts/re6cap.sh /tmp/re6-hand-trace.png s1200`
  (inspect `hand_trace` lines in `/tmp/re6cap.log`); controlled release/re-press trace and original
  runtime source/trigger remain unresolved. Authoritative notes: `ANIMATION_FORMAT.md` §7.12,
  `PLAYER_CONTROLLER.md`, `BUG_INVESTIGATIONS.md`, and `ghidra-scripts.md`.
- **Aim-release latch fix:** `combat_input` now cancels the queued opposite ready edge on every Aim
  press/release. Viewer `PlayerAction::queue` replaces pending requests only for strictly higher
  priority; ready-begin 33 and ready-end 35 both have priority 10. If begin 33 was queued behind a
  locked one-shot, releasing Aim could leave that stale begin to start after release. The release
  edge now cancels it, and emits end 35 only if the ready action actually became active/raised.
  Native `FUN_00abd1d0` only advances begin→loop 34 when layer-2 frame reaches
  `DAT_01514e50` (16) and `+0x4e78` bit 14 is set; it does not establish a native persistent Aim latch.
  Edge cancellation is the viewer-side parity fix; a combat unit test covers the queued-begin/release
  sequence. Release verification: example/play **40 passed**; library **84 passed, 1 ignored** (the
  existing ignored hand-IK fixture test). Targeted formatting checks pass for the modified Rust files.

### Native prone locomotion sweep (post-slide)

- **Bindings:** 427 BhA164/165; **428 scoot** directional lower-only BhA172/174/176/178
  plus layer-2 native **165** (`164 | 1`; do not substitute the standing aim hold 90/91 — see caution item 4; 175/177/179 are absent); **429 back roll** encoded0x122 = BhB34/35; **430 forward reversal**
  encoded0x120 = BhB32/33; **431 right** BhA168/169, mirrored170/171; **432 left** inverse;
  **433 fire** BhA166/167. Roll lateral rate1.25. Encoded IDs must be decoded with `MotionId`,
  not treated as BhA clip numbers. These are not the dive/evade entries 419–422.
- **Ghidra:** `FUN_00ac19c0` / `FUN_00ac1a90` are ready427 / move428 evaluators;
  `FUN_00ac0070` common prone requests routes request+0x630 →428, +0x631→429,
  +0x632→430, +0x633→431, +0x634→432. Entry `FUN_00a49090` starts428 (FSM0x17),
  `FUN_00a49110` flags0x4000/0x2000/0x8000/0x10000 select429/430/431/432 (FSM0x19).
  `FUN_00ac1c00` builds requests; native disassembly around0x00ac4646 gives fresh roll vs scoot
  tests and0x00ac4790 gives reversal handling. `FUN_00b25040` initializes cfg+0x5c=70°,
  +0x60=135°,+0x64=0.7,+0x68=0.1s,+0x154=0.4.
- **Input:** power≥0.4 scoots; fresh lateral/back power≥0.7 and cone age≤0.1s rolls, without Sprint.
  Forward cone strictly abs<70°, back strictly abs>135°, sides include boundaries. Forward430 only
  reverses an active429. Cone age is tracked through slide/roll, avoiding a fake fresh direction at
  slide exit. Ctrl+WASD half tilt scoots; fresh A/D/S full tilt rolls. Held direction becomes scoot.
- **Scoot FSM:** `FUN_00a5d9d0` table0x0176c798 uses rows
  `[(172,178),(178,174),(174,176),(176,172)]`; mirrored rows offset+6 are
  `[(172,176),(176,174),(174,178),(178,172)]`. Wrap angle+180°, sector90°, fractional weight.
  Directional blends preserve phase cursors/root deltas, rather than restarting at every sector
  crossing. Scoot arms/torso come from native layer-2 165 (`164 | 1`), not the standing aim hold 90/91 and not the nonexistent odd siblings. Ready layer-2 upper165 follows both pose sources while blending.
- **Roll FSM:** `FUN_00db7a30` reads table0x0178dfa0 (action,normal,mirrored motion), facing from
  player+0x4e78 bit1; `FUN_00db7c70` handles update/events. `FUN_00a55e40(1)` locks low posture:
  player+0x2fac=0x40001000,+0x3054=2,+0x3051=1,+0x3060/+0x3064=0,
  +0x3068=DAT_0154ee70. `FUN_00a57580` selects prone locomotion intent0x1c/0x1d, distinct
  from standing0x1a/0x1b. Viewer reuses low capsule/stance path; it does not emulate all native fields.
- **Implementation:** `src/combat.rs` owns cone/request/mirrored-roll mapping; `examples/play.rs`
  owns body FSM, pair/phase/root blending, fire gate, camera and weapon-swap preservation. Missing
  paired body upper siblings (or the scoot layer-2 165) are refused rather than silently T-posing. Fire166
  has43 frames/loop_frame0; each requested shot overrides its playback instance to one-shot and
  queues subsequent shot edges until ready. Native cadence is not modeled. No standing84/91 overlay
  is introduced while prone. Aim yaw remains camera-tracked during fire.
- **Open native gaps:** the viewer now has a partial model for prone reload434 and fire423–426
  evaluator transitions (Sweep22). Native request-byte eligibility, req[38]/[41]/[42] handler
  resolution, the exact get-up selector/stand gate, and weapon cadence remain unmodeled. Precise
  roll-cancel motion-event windows, prone pitch curve/`dwn-*` retarget math, and camera entry3
  mapping remain unresolved. Roll reversal currently happens at forward input rather than a
  recovered cancel-event window.
- **Native prone action Sweep22 (Ghidra):** action434 callback slot `0x0176a480` → `FUN_00ab9180`.
  Releasing Aim while `FUN_00a532c0()==1` and bleed timer `player+0x3aac != 0` requests dying-loop
  688; otherwise `FUN_00a4a9e0(1)` / `FUN_00a5ae10` selects get-up 446–449. When HP-state !=1,
  requests `uPlIntel+0x633/+0x634` transition to prone turns 431/432. The second discovery is shared
  weapon-fire evaluator `FUN_00ab8f70` on 416, 423–426 and 433: weapon/alt requests precede prone
  action requests 430,429,431,432, then Fire req[36]; completion uses `player+0x4e68` bit28.
  Full gates, request offsets, collateral, and limitations: `PLAYER_CONTROLLER.md` Sweep22 and
  `ANIMATION_FORMAT.md` §7.28; action rows and callback-slot addresses: `ACTION_TABLE.md`.
- **Deterministic harness:** `AUTOMOVE_AT=seconds,x,y` changes stick once after `AUTOMOVE`.
  Example after build: `AUTOAIM=1 AUTOMOVE=0,1 AUTOSPRINT=1 AUTOMOVE_AT=3,1,0 CAP_FRAME=200
  scripts/re6cap.sh /tmp/prone-right.png` (Xvfb only).
- **Final validation:** `cargo test --release --features viewer --example play`: **45 passed**;
  `cargo test --release --features viewer --lib`: **83 passed, 1 pre-existing ignored**
  (`hand_ik_reaches_chest_frame_targets`, fixture re-baseline required); release viewer build passed.
  Asset-backed tests exercise Leon/Helena with base/pistol/shotgun movesets, all prone lower/torso
  bindings, finite sampled poses, driven elbows (no bind/T-pose), fire one-shot completion, encoded
  roll banks, sector selection and FSM return/get-up routes. The latest melee update pairs AcA even
  blocks on layer 0 with odd siblings on layer 2: Leon 381/382 use 0/1 and 4/5; Helena/Ada 373/376
  use 108/109 and 112/113. Strike 2 has no third-hit transition, and each one-shot returns to idle.
  The native 1.6-second combo memory is modeled; Helena/Ada currently reuse Leon's 52–87 in-clip
  follow-up gate pending their per-action event-window data. Detailed mapping is in
  `ANIMATION_FORMAT.md` §7.7. Prior probes confirmed AcA block 0 has root/leg/toe tracks and preserves
  its authored root motion. Final release reruns passed: **40 example tests; 83 library tests, 1 pre-existing ignored**.
  `git diff --check` passed. **No rendered capture of the kick chain yet**: automated probes/tests do not verify in-scene playback.
- Test controls: sprint forward, press/hold RMB (LT on gamepad); hold Aim through 411 to stay prone,
  then click Fire while aiming. Fixed-step Xvfb captures at updates 115/230 for Leon and Helena show
  actions 411/427 with coherent poses and no T-pose; the slide camera crop remains tight. See
  `PLAYER_CONTROLLER.md` and `COMBAT_MECHANICS.md`; Bevy captures must use the mandatory Xvfb setup.

### Wrap-up sign-off and next session

- Release validation totals: **40 example tests passed** and **83 library tests passed**; the library suite has **1 pre-existing ignored test** (`hand_ik_reaches_chest_frame_targets`, fixture re-baseline required).
- First, visually verify the down-aim slide 411→prone 427 and both melee strikes for Leon (381→382) and Helena (373→376) under Xvfb; automated probes/tests do not replace in-viewer ground-contact or leg-motion checks.
- Next feature target: recover and implement the native directional dive/evade actions **419–422**, including their input gates, motion bindings, and transitions into prone/get-up states. Do a headless Xvfb visual pass after implementation; quick-shot chain refinements are a follow-up alternative.

## Shotgun 1020: mount-shift experiment REVERTED; Helena/Hydra cross-character testing started

- **Reverted (user request):** the 1020 mount is back to `[-29,-2,6]` and `SUPPORT_GRIPS` again holds
  `(1020, SupportGrip { native_attach: true, anchor_offset: Some([0,-2,0]) })` (test
  `support_grip_defaults_native` asserts it). Reason: shifting the whole weapon moved the right-hand
  grip/trigger reference that the trigger-squeeze and right-hand finger logic are tuned against;
  the support-hand delta belongs to the left hand only. Note `[-29,-2,6]` is itself a render-fit
  value, not native MT data (no per-weapon offset was found in the assets).
- **Anchor source finding (still valid):** the weapon-stance upper overlay (`pl.cur.upper_overlay`)
  bone-13 usage-1 IK target equals the FK left wrist in the bone-3 frame exactly
  (`(17.70,-34.66,40.74)`); idle `pl.cur.block` has no bone-13 tracks. The `[0,-2,0]` anchor is a
  non-native cosmetic hand-local delta, kept deliberately.
- **Mount-shift experiment record** (`[-28.0,-1.5,7.7]`, not in code any more):
  - **Matched A/B (WEAPONS=1020, CAM_AT=weapon, close-up `-50,-10,-45,95`, update 180; `/tmp/ab-*`, `/tmp/aim-*`):**

    | variant | support hand in weapon frame | palm pushout | right chains 0/1 anim (cm) | left 5–8 anim |
    |---|---|---|---|---|
    | idle, old re-sample anchor (= native) | (-7.2,-5.4,0.7) | 0.200 clamped | -1.05/-1.26 | -0.61/-0.39/-0.44/-0.90 |
    | idle, hand offset [0,-2,0] | (-8.2,-5.9,-1.0) | 0.184 | -1.05/-1.26 | -0.21/-0.16/-0.18/-0.46 |
    | idle, mount shift (reverted) | (-8.2,-5.9,-1.0) | 0.188 | -0.22/-0.18 | -0.23/-0.16/-0.18/-0.48 |
    | aim, hand offset | (-6.4,-5.9,-1.1) | 0.200 clamped | -1.04/-1.25 | -0.20/-0.10/-0.21/-0.04 |
    | aim, mount shift (reverted) | (-7.4,-6.4,-2.8) | 0.036 | -0.21/-0.18 | -0.11/-0.20/-0.22/-0.08 |

    Visually equivalent (left hand cups the wooden pump from below, right hand on grip); final build
    reproduces the mount row (`/tmp/final-w50.png`).

### Helena (char id 1) + Hydra (1022)

- **Run:** `CHAR_ID=1 WEAPONS=1022 CAM_AT=weapon CAM_FREE=35.3,20,-158.9,95 scripts/re6cap.sh out.png`.
  `CAM_FREE` is world-relative and Helena spawns at yaw -165° (Leon -105°), so Leon's front view
  `-120,20,-110` must be rotated -60° about Y. (The first Helena capture looked like she held the
  Hydra vertically; Leon at the same spawn looked identical, so that was purely the camera angle.)
- **No Helena motion set exists:** every costume arc puts its bank at
  `soft/chara/pl/pl0000/motsoft/plXX00PeA`; PlayerBase and `uWp1022` only ship `pl0000` motions
  (ArA/ArB/ShA/ShB, `ready1010`). The game plays Leon's motions on all bodies. `CharacterManifest`
  now has `motion` (env `MOTION_CHARA`, default `pl0000`) used for motsoft/camera/fingers/ready/AcA;
  `chara` (`pl0100`) is used only for the body model and loadout.
- **Body retarget (`player+0x3b6c == 1`)** implemented as `bevy_bridge::IkRetarget`, loaded from
  `PlayerBase/soft/chara/pl/pl0000/base.UNK#14EA8095` when `CharacterManifest::body_retarget()`
  (slots 1/5/6; env `RETARGET=0/1` overrides). Applied in `pose_layer_rt`: `std-waist-trans`
  `(0,-5.587,0)` on joint 0 after FK and before IK, plus Type-4 scales on the usage-1 IK targets: toes
  19/23 `(0.95,1.1,0.95)` and wrists 8/13 `(0.92,0.95,0.97)` (gain 1), plus **`std-upv-rot`** (mode-1
  pole rolls, base poses only — implemented 2026-10-31, `LIMB_ROT=0` A/B), plus the **lie set**
  (`dwn-*`, selected by `Player::low_posture()` — implemented 2026-11-01: no 5.587 waist lift, toe
  target Y 1.1→0.8, wrist Z 0.97→0.92). Not modelled: `link` (ramp writer untraced),
  `water-effector` (no water state), and the track-251 gain-off gate (measured inert in `pl0000`,
  `examples/probe_rt251.rs`).
- **Skeleton check (`examples/probe_body_cmp.rs`):** pl0100 51 bones vs pl0000 54; same LMT ids and
  parents. Hips height 105.0 vs 110.6 (Δ5.6 = the waist shift), arm chain 50.7 vs 53.2 (ratio 0.953,
  ≈ the hand scales), shoulder x -10.8 vs -14.0. The XFS data matches Helena's proportions.
- **Textures:** Helena's body needs `nativePC/arc/DX9/uPlTex0100_0.arc` unpacked into
  `extracted_assets/uPlTex0100_0` (done; the asset lookup searches every package). Her hair had the
  same blocky artefact as Leon's; both are **fixed** (Sweep90): hair cards are authored front/back pairs
  (same positions, reversed winding) and were drawn double-sided; paired primitives are now back-face
  culled. The auxiliary hair samplers and custom shader path remain deferred.
- **Face/neck artefacts (fixed).** The user reported stretched eyes and odd geometry on the front of
  the model, especially the neck; Leon did not have them. There were two independent causes:
  1. **Part-rig id collision.** Helena's head `pl0103` has facial joints with ids **120/121/122** near
     the eyes (y≈158). Her body `pl0100` uses the same ids for chest/collar joints about 30 cm lower
     (y≈128). `build_part_rig` bound every shared *id* to the body joint, so eye/cheek vertices were
     skinned with the collar's matrices (stretched eyes, a grey streak from face to chest). Fix: a
     part bone shares a body joint only if its bind position (after the root offset) matches within
     0.5 cm; otherwise it is a part-own joint. Helena's head now shares 2/3/4/5/10, same as Leon's.
     Hands are unchanged (socket 8/13). Test `part_rig_shares_only_bind_matching_ids`; probe
     `examples/probe_part_bones.rs <part.mod> <body.mod>` (`PARTS=1` prints only the shared list).
  2. **`e6c8` / lod `0xFF` special-pass shells were drawn.** Each character model has one whole-body
     shell (layout `14d40020`, ~40 bones: pl0000 #51, pl0100 #38, pl0003 #10, pl0103 #183). Helena's
     body shell (skin material `68b3d093`) poked through her shirt and collar as black patches. Her
     head shell is the `earLight` material, which on Leon was hidden only by accident (no `_BM`
     suffix); Helena's `pl0100_00_earLight_BM` passed and painted dark blotches over the face. Leon's
     body shell (pants material) left a beige patch at his collar. All are now skipped by
     `ModPrimitive::is_special_pass` in `scene::visible_meshes` (env `SPECIAL_PASS=1` draws them
     again). The weapon `e6c8` pieces are around the grip; `grip.rs` still samples them (unchanged,
     so hand fits are unaffected: Leon 1022 support hand still `(-2.2,-5.4,-1.3)`).
  - Debug envs added: `HIDE_PRIM=i,j` (primitive indices, every model) and `HIDE_MAT=<stem>:a,b[;…]`
    (material slots per model file stem, e.g. `pl0100:5`). Probe `examples/probe_prims.rs <mod>`
    lists per-primitive marker/lod/material/layout/bbox. Face close-up for Helena:
    `CHAR_ID=1 WEAPONS=1022 CAM_FREE=25,0,-60,138`; full body `60,-20,-170,100`
    (`/tmp/hel-face4.png`, `/tmp/hel-full.png`).
- **A/B (WEAPONS=1022, update 180; `/tmp/x-{hel,hel0,leon}-{idle,aim}.{png,log}`):**

  | run | support hand in weapon frame | left chains 5–9 anim (cm) | palm |
  |---|---|---|---|
  | Leon idle | (-2.2,-5.4,-1.3) | — | 0.200 clamped |
  | Helena idle, RETARGET=0 | (-2.2,-5.4,-1.3) | 2.14/-0.70/-0.80/-0.31/-0.16 | 0.200 clamped |
  | Helena idle, retarget | (-0.0,-4.3,-2.1) | 1.12/-0.76/-0.29/-0.06/-0.16 | 0.200 clamped |
  | Leon aim | (-4.7,-5.7,-6.6) | — | 0 |
  | Helena aim, RETARGET=0 | (-4.7,-5.7,-6.6) | 1.41/0.14/-0.16/0.23/-0.62 | 0 |
  | Helena aim, retarget | (-3.0,-4.5,-7.0) | 0.26/0.15/0.06/0.44/-0.14 | 0 |

  **Generalization result:** without the retarget the support hand lands at exactly Leon's
  weapon-frame position. The bone-3-frame IK targets plus the shared mount reproduce the weapon/hand
  relation on a smaller body (the arm IK absorbs the 5% shorter chain). The `std-hand-trans` scale
  moves the hand about 2 cm toward the receiver and clearly reduces finger penetration in aim
  (worst -0.62 → -0.14). Both bodies hold the Hydra in the same low-ready / aim poses
  (`/tmp/x-hel-aim.png` vs `/tmp/x-leon-aim.png`).
- **Picador grip fix (2026-10-24):** Helena's default 1011 looked like it floated off her hands. `WEAPON_HAND_TRACE=1` gave identical support-hand-in-joint-9 values for Leon 1011/1012 and Helena RETARGET=0 (`-0.92,-6.14,-3.61` = native), so the retarget was not the cause; the 1011 render-fit mount `[-16,-2,6]` was. 1010/1011 now use 1012's native mount (same grip pivot). Capture: `CHAR_ID=1 WEAPONS=1011 AUTOAIM=1 CAM_AT=weapon CAM_FREE=14,-10,-65.8,95 CAP_FRAME=120`.
- **Open:** the Helena Mercenaries loadout `("pl0100","HelenaUsa",&[1011,1022])` is provisional (not
  read from the game's Mercenaries tables). The 1022 mount `[-34,-2,8]` is still a geometry estimate
  with no SUPPORT_GRIPS entry, and its idle palm pushout clamps at 0.200 on both bodies, like the
  pre-anchor 1020. `std-upv-rot` (elbow pole) should be modelled for Helena/Sherry/Ada. The
  `e6c8`/`0xFF` pass is unidentified (outline? rim/ear light? wet?). `earLight` textures are format
  `0x28` (undecoded). Helena's `lod 0x03` 532/535-vertex meshes (part ids 30–35, 40–43, 52–55, 60–65, 68, 69) are the
  game's per-shape hand meshes on the wrists (see the 2026-10-27 Hydra note); drawn natively for
  `GRIP_IK_OFF` weapons, otherwise hidden (`SHOW_PART=<ids>` forces them).

## Solved: bent wrist / un-rotated off-hand (root cause, not a tuning)

- When a hand has a live usage-1 IK target (ids 8/13), its **usage-0 rotation is in bone 3's frame**
  too (same frame as the position target), not parent-local.
  `rot(global(3)) · q8 == attach 252` and `rot(global(3)) · q13 == attach 253`:
  constant ≈0°, spread 0.5° mean / 1.9° max (1012, 228 samples), 2.0° mean (1020, 692 samples).
  As local, the spread was 47–78° with a 108–234° mean offset → the bent wrist both hands showed.
  Probe: `re6_archive/examples/probe_wrist_frame.rs <weapon>` (`WEAPON_ONLY=1`, `NO_TARGET=1`).
- Every attach-bearing clip has a live hand target, so the rule is exact for weapon stances. Preserve
  this transform-space logic: bone 3 is the upper-spine/neck IK frame (`HAND_IK_FRAME_BONE = 3`); do
  not alter it while changing weapon mounts. The supplied community note confirms bone 3 as the native
  IK parent for the hand effectors (its bone-8/9 naming is external; this model's parser uses 8/13).
- Fix in `re6_archive/src/bevy_bridge.rs` `pose_at_opts`: after `solve_arm_ik`, set
  `out[hand].rotation = inv(rot(global(elbow))) · rot(global(3)) · q`. Only when `hand_ik` is on
  (weapon held), so unarmed locomotion is unchanged.
- Result: weapon root local vs socket 9 = identity (0.03 cm, 0.03°, TRACE). Pistol: RE6 two-hand
  low-ready, both hands on the gun (`/tmp/re6-mount-1012.png`). Shotgun: right hand on the pistol
  grip (`/tmp/re6-mount-1020.png`); the left hand hangs free in idle clip 0, which is **authored**:
  253 usage-2 = `(0,0,2)` vs 252 `(0,0,1)`. Sweep 3 (BH6.exe `FUN_0063ad50`): the native
  attach blend weight is **u2.x** (0 here → no 252/253 override); z is not read by that solver.

## Solved: gun sat inside the forearm (per-weapon grip offset)

- The clips put the **wrist** at the weapon root: attach 252 u1 == IK'd wrist 8 (≈1 cm), bone 9 has
  zero local offset, weapon LMT bone 0 is identity, and the shoulder→attach reach (p90 52.5 cm on
  1012) matches the 53.2 cm arm. Probe: `re6_archive/examples/probe_attach_pos.rs <weapon>`.
- A weapon `.mod`'s identity root is not necessarily its grip center. For 1012, magazine/grip-area
  bone 3 is at (7,0,-5.7); for 1020, the measured grip region is ≈ (20,0,-6.5). Other models were
  measured individually; do not assume every item has a trigger-centered origin or named pivot.
- Fix = `WeaponMount::right(offset_pos)` per weapon in `re6_archive/src/equipment.rs`, mapping the
  grip centre onto the closed fist at socket (-9,-2,-0.5): **1012 = (-16,-2,6)**, **1020 = (-29,-2,6)**.
  Independent check: with that offset the clip-driven LEFT hand lands on the shotgun pump and wraps
  the pistol hand by itself (`/tmp/off1012_all.png`, `/tmp/off1020_all.png`, `/tmp/final_all.png`).
- Additional offsets for 1010/1011/1021/1022/1030/1031 were derived from model geometry and checked
  with candidate and source-baked headless renders. Grenade 1090 now has a separate geometry-derived
  rotation/position mount; see “Grenade orientation & consumables” below.
- Not in data: `wp*.UNK#296BD0A6/#6E45FABB` are hit/collision XFS; `ready*.XFS` = aim posture
  (normal-U/D…); PlayerBase `base.XFS` = IK target scales (`std-hand-trans` Type 4 (0.92,0.95,0.97)
  on joints 8/13 — gated to character ids 1/5/6, never Leon; see audit above). Exe `mAttachOffsetPos` source still unknown (offset 0x35d0 is
  shared by many classes; `objdump -d -M intel BH6.exe` takes 4 s for grepping).

## Architecture (commit 84ee9f7)

- `equipment::WeaponMount { joint: u8, offset_pos: [f32;3], offset_ang: [f32;3] }` mirrors the exe's
  `mAttachJointNo / mAttachOffsetPos / mAttachOffsetAng` (`FUN_00cda250`, +0x35c4/+0x35d0/+0x35f0).
  `WeaponMount::RIGHT_HAND` (joint 9) / `LEFT_HAND` (joint 14, for twin-gun `TgA`). `WeaponDef.mount`
  is per weapon; the current geometric values and validation status are recorded below.
- `play.rs`: the weapon rig root is spawned under `joints[mount.joint]` with local
  `T(offset_pos)·R(XYZ offset_ang)·bind0`. No per-frame weapon code. The off-hand comes entirely
  from clip IK (253/id 13 target, now with the correct rotation).
- Removed: Luna's `HandSocket/WeaponSocket` (wrist roll −105° on 1012-R, `[0,-0.7,-2]` rad on 1012-L,
  both guesses), the `grip_point` mesh estimator and its test, and the 252 re-mount. These weapon/socket hacks
  compensated for the mis-framed wrist. The current viewer does not implement `GRIP_<id>_*` or
  `WRIST_ROT_*` environment controls; wrist corrections are configured in `equipment::SUPPORT_GRIPS`,
  distinct from the `MOUNT_<id>` weapon-root offset.
- The ready1012 XFS Type=9 vectors (`[0,-0.7,-2]`, joints 8/13) are **not** wrist corrections.
  Their meaning is still unknown (possibly aim/IK posture limits).

## Verification (84ee9f7)

- `cargo check --features viewer --examples`: clean, no warnings.
- `cargo test --release --features viewer --lib`: 53 pass, 5 fail. The same 5 fail on the pre-change
  stash: missing fixture files (`model::tests::*md0000/md0009/dogtag/closure*`,
  `tests::parse_custom_arc_entry_count` → `read Custom.arc`).
- Headless renders: `/tmp/re6-mount-1012.png`, `/tmp/re6-mount-1020.png` (defaults, no env tuning).

## Asset-first weapon offsets (findings; source renders verified)

- Do **not** use Ghidra to search for per-weapon numeric grip offsets absent new evidence. Generic
  executable attachment fields do not contain the per-weapon table; inspect `.arc` assets first.
- Inspection completed on weapon archives `uWp1010`, `uWp1011`, `uWp1021`, `uWp1022`, `uWp1030`,
  `uWp1031`, `uWp1090`, plus `PlayerBase.arc` and `uPl00LeonUsa.arc` (extracted under
  `extracted_assets/`; base revision `e845214`). Target weapon arcs contain `.mod`, motion-bank LMTs,
  `ready*.UNK#14EA8095` XFS, and effect `.epv` files; no `.wep`/`.usr` attachment tables were found.
  Recursive scans of loose `nativePC/data` and `_OTHER/_UNCENSORED/nativePC/data` also found no
  `.wep`/`.usr` files or weapon parameter directory. `.epv` is an effect-provider resource. No native
  mount-offset table has been identified in these locations.
- Leon `pl0000.mod`: bone 9 has zero local translation from wrist 8 and bone 14 from wrist 13.
  PlayerBase `base.UNK#14EA8095` has generic `std-hand-trans` Type-4 scales `[0.92,0.95,0.97]` on
  joints 8/13 (plus lowered-hand scales), not per-weapon socket translations. This supports a
  weapon/model-local offset; it does not identify where native `mAttachOffsetPos` values are authored.
- Ver211 `.mod` bone-info has numeric id/parent/child fields but no name strings. `probe_wpbones.rs`
  prints numeric IDs and local translations; `WEAPONS.md` contains the full scan for all seven models.
  IDs 3/4 in 1010/1011/1030 are at `[6.978,0,-5.659]`, the same grip-area point as 1012's id 3.
- Geometry-derived grip centers (cm): 1021 `[30,0,-8]`, 1022 `[25,0,-8]`, 1031 `[13,0,-8]`.
  `equipment.rs` uses 1010/1011/1030 `[-16,-2,6]`, 1021 `[-39,-2,8]`, 1022 `[-34,-2,8]`,
  1031 `[-22,-2,8]`; grenade 1090's separate `[-6,0,0]`/+90° Z mount is detailed below. These
  values derive from shared pivots or mesh geometry relative to the calibrated hand target; they are
  not native-table values.
- Candidate MOUNT overrides rendered through `scripts/re6cap.sh`: `/tmp/re6-<id>-candidate.png` for
  all seven; weapon-centered reference/candidate captures are `/tmp/re6-{1012,1020,1021,1022,1031}-weaponview.png`.
  The close-ups show both hands on the 1021/1022 shotguns and the right hand on Elephant Killer
  1031. 1010/1011/1030 share the 1012 grip-area pivot; the old zero-offset 1090 view shows the
  grenade intersecting the wrist and motivated the orientation follow-up.
- Fresh verification task `ba7bf2980` passed: `cargo check --features viewer --examples` and
  `cargo build --release --features viewer --example play` both completed cleanly. The final
  source-baked, no-override captures `/tmp/re6-<id>-source.png` for all seven were rendered via
  `scripts/re6cap.sh` in task `b601a6ce3`; inspection shows each gun grip or grenade in hand.
  `git diff --check` passed. The calibrated offsets and finger-track priority were committed as
  `36ea5a8` (`feat(anim): add per-joint LMT finger track priority and update weapon mount calibrations`);
  grenade/consumable follow-up edits are separate and currently uncommitted.
- Preserve the solved placement invariant: the LMT attach track puts the wrist at the weapon root;
  mount the weapon under socket 9 and apply the per-weapon grip offset there. Preserve
  `HAND_IK_FRAME_BONE = 3`; do not reintroduce a wrist rotation or remount to attach track 252 to
  solve a model-origin mismatch. The archive investigation began at `e845214`; the calibrated baseline
  was committed as `36ea5a8`.

## Weapon hand/finger poses (asset scan; current implementation)

- Leon's hand parts carry right finger joints 24–39 (`pl0001.mod`) and left 40–55 (`pl0002.mod`).
  Weapon/character LMTs use track 250 usage 2 for right/left hand shape IDs. `animate_player` now
  applies keyed finger rotations from the active merged LMT block per joint first, then the
  selected library pose, then `pl.relaxed`. This lets clips with authored finger tracks work even
  when track 250 selects a nonzero shape.
- Weapon-bank scan: `uWp1090` `BoA` has 44 blocks and `BoB` 26; neither contains finger tracks,
  though `BoA` selects right shape 16. Weapon `.mod`-animation `AcA` files likewise contained no
  finger tracks. Other clips do: `TgA` 157/185/213 key both hands; `SpA`/`SsA`/`ShA`/`MrA`
  157/185/213 key left fingers; `ShB` 201–231 has left-finger keys. This is not a universal
  per-weapon static pose table.
- PlayerBase supplies right shape 12/13 from `DmA` 219, relaxed left from `CoA` 203, and left 16/20
  from `AcA` 101/99. No native right shape-16 grenade pose was found. Current right-16 mapping uses
  keyed `PlayerBase/CoA` block 39 as a provisional stand-in (its right-finger mean rotation is
  40.5° at frame 0, 43.5° mid-clip); headless preview `/tmp/re6-1090-coa39.png` looks curled around
  the grenade but is not evidence of the native pose. `AcA` 59 was rejected after its render was
  too open. Keep this explicit limitation; do not claim the grenade pose was extracted from its
  weapon archive. Further work needs a native shape source or an explicitly requested authored pose.
- `cargo check --features viewer --examples` and `cargo build --release --features viewer --example
  play` passed after the resolver change (task `b6360a16f`); a second `cargo check` also passed and
  `git diff --check` is clean. Headless renders via `scripts/re6cap.sh` succeeded for all seven
  target weapons in task `b7b50423e`: `/tmp/re6-<id>-handpose-final.png`; the CoA39 grenade preview
  is `/tmp/re6-1090-coa39.png`, and the `SpA` 157 captures are `/tmp/re6-1020-spa157.png` (f0)
  and `/tmp/re6-1020-spa157-mid.png` (f64/211). The later image shows the action's transitional
  hand pose, not a static grip confirmation. Those changes are included in baseline commit `36ea5a8`;
  the earlier screenshots were rendered from base `e845214`.

## Grenade orientation & consumables (follow-up to `36ea5a8`)

- `uWp1090.mod` is long on local +Y. Leon's `pl0001.mod` right-hand fingers extend along local −X;
  body socket 9 has zero local transform from wrist 8. The source-baked baseline had the grenade
  cutting across the wrist. Rotating +90° around Z maps its long axis to the finger axis.
- Translation matters too: right-hand part AABB is `[-18.024,-3.094,-4.975]..[1.067,3.323,5.066]`
  cm; grenade AABB is approximately `[-4.2,-5.8,-4.4]..[3.5,9.2,3.5]`. With `Rz(+90°)` and
  `offset_pos=[-6,0,0]`, the grenade bounds become `[-15.2,-4.2,-4.4]..[-0.2,3.5,3.5]`; its
  center is about 1 cm from the hand-part bounds center. This geometry-derived fit agrees with the
  headless override preview `/tmp/re6-1090-rz90-xminus6.png`; the source change is in
  `re6_archive/src/equipment.rs`. Angle-only renders `/tmp/re6-1090-rz90.png` and
  `/tmp/re6-1090-rzminus90.png` left the model obscured at the wrist. Translation comparisons at
  x=-3.3/-4.5/-5.5/-6 cm are `/tmp/re6-1090-rz90-xminus3.png`,
  `/tmp/re6-1090-rz90-xminus4_5.png`, `/tmp/re6-1090-rz90-xminus5_5.png`, and
  `/tmp/re6-1090-rz90-xminus6.png`; -6 best matches the hand-bounds center and keeps the grenade
  visibly in the palm. `cargo check --features viewer --examples`, the release example build, and
  `git diff --check` passed; the source-baked capture `/tmp/re6-1090-oriented-final.png` was rendered
  through `scripts/re6cap.sh` and confirms the chosen placement. No native attachment matrix or named
  grip locator was found; do not call this an extracted value.
- Consumables: the `s1200_it00.lot` loadout points to First Aid Spray `uWp1173` and herb models
  `uIt0300`/`uIt0301`. Spray `wp1173.mod` has only identity root bone 0, AABB
  `[-3.646,-8.792,-3.619]..[3.540,14.084,3.619]`, and `KnA`/`KnB` (42/15 blocks) contain no player
  finger tracks. Its local-Y long axis suggests the same +90° Z orientation, but there is no named
  grip locator or authored hand pose; its root-to-palm translation is unverified. It is not in the
  weapon table. The herbs are rigid, bone-free pickup models, not evidence of a weapon-socket grip.
  Other item IDs `uIt0200`–`uIt0213` / `uIt0400`–`uIt0411` remain unmapped by name. `uWp1092` shares
  1090's skeleton and bounds; `uWp1094` shares its two-bone skeleton but adds a primitive. Neither
  establishes a native shared mount table. Extend the transform only when a held preview validates
  the geometry.
- All preview/final renders must continue through `scripts/re6cap.sh` (Xvfb + software Vulkan), not
  the desktop display. The historical baseline was `36ea5a8`; this task adds the procedural grip
  implementation and a provisional held-spray profile.

## Dynamic mesh-aware finger grip (stabilized CCD)

- `re6_archive/examples/play.rs` builds a triangle surface per loaded weapon/held prop from decoded
  LOD0 `.mod` primitives (no shadow shells), in the weapon-root frame. Finger chains: right IDs
  24–39, left 40–55, discovered per `PartRig`. `animate_player` produces the smoothed animated base
  (`finger_base_rotations`: active LMT per-joint track → hand shape → relaxed, 15/s smoothing).
  `procedural_finger_grip` runs in `PostUpdate` before `TransformPropagate`.
- **Why the first version twitched** (commit `6253582`): (1) the goal was sensed from the *already
  solved* tip, so the solve fed back into its own target; (2) the normal `tip − surface` flips sign
  when the tip penetrates, so the goal jumped between the two sides of the surface; (3) a free
  3-axis per-joint search (best of X/Y/Z, ±0.25 rad) allowed sideways/twist bends and picked a
  different axis each frame; (4) a hard 12 cm on/off cutoff and a 0.15 cm deadband popped joints in
  and out of the solve; (5) the result was written over the base without temporal state.
- **Solver math** (now `re6_archive/src/grip.rs`, tunables in `GripParams`; see the performance
  section below for the per-frame scheduling that replaced the per-frame solve):
  - *Hinge constraint*: each joint gets one flexion axis in its own frame, `finger_hinges()` = the
    axis of the largest delta `relaxed⁻¹ · shape` across the shape library (the authored curl);
    31/32 joints get one (deltas < 0.1 rad → no hinge, joint stays on animation). Local rotation
    = `base · R(axis, θ·w)`, so the output is an *additive curl on the LMT base*, never a replacement.
  - *Joint limits*: θ ∈ [−0.30, +1.20] rad from the animated pose; CCD step ≤ 0.20 rad, 4 passes,
    distal→proximal, angle measured in the plane ⟂ hinge (`atan2(axis·(pt×pg), pt·pg)`).
  - *Skin / contact margin*: goal = closest surface point + `GRIP_SKIN` = 1.0 cm along the
    face normal oriented toward the knuckle (outside the prop; stable when penetrating). The solve
    stops once the pad (¾ of the last segment past the distal joint) is within `GRIP_DEADBAND`
    = 0.35 cm, so the joint keeps its warm-started angles instead of flip-flopping.
  - *Sensing on the animated pose*: distance/goal come from θ = 0 FK, not the solved pose.
  - *Stance blending*: influence `w` = smoothstep falling from 1 at 6 cm to 0 at 12 cm
    (animated-tip distance), itself smoothed; out of range θ relaxes to 0 → pure LMT pose.
  - *Damping*: θ, `w`, and the goal (weapon frame) follow exponential smoothing
    `k = 1 − e^(−12·dt)`; θ is also velocity-capped at 6 rad/s. State (`Local<GripState>`) resets on
    weapon swap.
- **Herbs 300/301 are skipped** (no solve; plain animation pose): no usable held-prop frame in this
  preview and a different item workflow. Not tested. Scope: pistol 1012, shotgun 1020, grenade 1090,
  spray 1173. Spray 1173 `[-5.8,0.2,0]`/+90° Z and grenade `[-6,0,0]`/+90° Z mounts are still
  geometric fits, not native values.
- **Contact padding + lateral spread (fix for shotgun penetration / clustered fingers):**
  - *Branched chains split*: the palm metacarpal 33/49 parents both ring (37–39 / 53–55) and pinky
    (34–36 / 50–52); the old flattened chain `[33,37,38,39,34,35,36]` was solved as one serial FK,
    hanging the pinky off the ring tip (the "cluster"). Chains are now one root→leaf path per leaf
    (10 chains), and the metacarpal gets no hinge.
  - *Flexion-only hinges*: measured shape-delta axes contain abduction (Y) and twist (X) (e.g. 27:
    `(-0.39,-0.39,0.83)`), letting CCD swing fingers sideways into each other; some distal
    deltas were extensions (sign flip). Index..pinky phalanges are now pinned to ±Z (bone runs
    along local X) with one curl sign per hand by angle-weighted vote (24–39: +1, 40–55: −1).
    Right thumb keeps its measured axis; left-thumb ids 40–42 negate it because their local part
    matrices have identity rotations and mirrored-X translations. Abduction comes from LMT/shape.
  - *Padding*: `contact = GRIP_FINGER_RADIUS (0.8 cm) + GRIP_PAD (0.6 cm, env GRIP_PAD_MM)`;
    the tip goal = closest point + outward normal · `contact`.
  - *Signed distance / inside origins*: per-triangle outward normal = mean authored vertex
    normal (agrees with winding on all 2439 shotgun tris); `signed_distance()` signs by the
    nearest triangle's normal, so samples that start inside the receiver/pump read negative and
    get pushed out (no ray-origin ambiguity). Candidates pre-filtered to tris within
    `GRIP_REACH` = 16 cm of the knuckle.
  - *Contact refinement* after CCD: coordinate descent over hinge θ (each probe tries curl and
    extension: bidirectional), steps 0.24/0.12/0.06/0.03 rad, minimising
    `50·Σ max(0, contact − d)² + |tip − goal|² + 8·|θ − θ_prev|²` over mid + end samples of every
    segment. Runs from the CCD warm start and from θ = 0, keeping the cheaper one; the hold term
    stops near-equal minima alternating between frames.
- Verification (this round): `cargo check --features viewer --examples` clean; release build ok.
  Close-up on/off pairs `/tmp/re6-pad-<id>-close-pair.png` (left = IK, right = `GRIP_IK=0`, same
  frame), full view `/tmp/re6-pad-<id>-pair.png`. `GRIP_TRACE=1` now logs per-sample signed
  clearance (`grip chain N near K samples [..] anim [..]`); stats `/tmp/re6-pad-<id>-stab.txt`.
  Shotgun 1020 min clearance solved vs animated (cm), chains 0–9: −0.78/−1.03, 0.06/−1.28,
  1.30/0.46, 0.42/0.42, 0.54/0.19, −0.19/−0.23, −0.48/−0.30, −1.01/−0.97, −0.18/−0.28, 2.06/3.28.
  Max dθ ≤ 0.018 rad/frame. Remaining negatives are knuckle-segment samples (metacarpal or the
  first phalanx midpoint near the knuckle) that no finger hinge can move: they come from
  the wrist/hand-IK placement, not the finger solve. The pistol (1012) is similar (all phalanx
  samples ≥ −0.2).
  Spray 1173 / grenade 1090: the mount fit puts the can inside the palm (animated clearance
  −1.7…−2.6 cm on 3 chains), so the solver opens those fingers rather than wrapping. Fixing that
  needs a better mount offset (or palm push-out), not finger IK.

## Ghidra pattern sweep (BH6.exe, MT Framework) — native findings **[C] [STATIC ANALYSIS ONLY]**

Full detail: ANIMATION_FORMAT.md §7.4 (actions/motions), PLAYER_CONTROLLER.md "Native pad pipeline
and LT/RT thresholds", WEAPONS.md "Native weapon classes and fire selection". This section
**supersedes** older bullets below that call the `0x800` setter unknown, call 146 a hipfire
candidate, or say no XInput / analog threshold exists.

Resweep campaigns (initial passes excluded): Sweep 1 **2** · Sweep 2 **2** · Sweep 3 **1** · Sweep 4 **1**.
See [RESWEEPS.md](RESWEEPS.md) for chronology and [ghidra-scripts.md](ghidra-scripts.md) for run logs.

### Answers to the three open questions
1. **What sets fire `action+0x10` & `0x800`?** The flags are static per table index (sweep 2: the
   instantiator `FUN_00d02b20` copies them once at spawn); the **runtime choice** is which index the
   fire request `FUN_00a67f00` asks for, driven by `player+0x4e68` bit16 "over the top" (→ idx 174 /
   263, flags 0x808/0x848). The player action table
   (`uPlayer` vtable 0x015ab678 slot +0x1c4 → `0x0176ab90`, slot +0x1c8 → count 0x2cd = 717) holds
   `{MtDTI* cls, u32 flags}` per action index; the flags are passed through cAction vt slot 5
   `setParam(a,b)` (0x00d02550: `+0xc=a; +0x10=b`). `0x800` belongs to the cover-wall
   "pop up over the top" entries (idx 174/286–288: 0x808; 263/302–304: 0x848). Other bits:
   0x4/0x8 cover group A/B, 0x40 extra cover set, 0x1/0x2 peek side, 0x10 prone, 0x1000
   transition-from-other-state, 0x20000 hand-type change, 0x80000 over-to-dash, 0x800000 sliding,
   0x100000 ext weapon/sticking, 0x1000000 bike, 0x2000000 Piers canon.
2. **Is 146 the native un-aimed hipfire?** **No.** 146/147 = in-cover (crouched) fire (category 8,
   0x800 clear). Free-standing aimed fire = table idx 36 (flags 0) → category 0 → *upper-only*
   layer 2 = 85 over locomotion (lower 84 only if already standing in 84). The true un-aimed/quick
   shot is a separate class, `cPlAction_pl_act_weapon_comn_quick_shot` (idx 45–51, DTI 0x01809838,
   size 0x40, init 0x00dc3a20, update 0x00dc4350), motions **456–492** (paired lower N / upper N+1).
   Handgun-kind (0x101–0x103/0x10d/0x128) table `0x0178e1a8[combo*5+dir] | 0x100`:
   combo0 [472,474,476,478,490], combo1/3 [480,482,484,486,490], combo2 [492,474,476,478,490],
   combo4 [488,488,488,488,490]; dir 0 none,1/2 left/right,3 back(180°),4 special.
   Combo counter `player+0x4e4c` (reset when flags==0, else ++ clamp 4); `player+0x46cc = combo&1`
   (alternating hand); `player+0x2f21` mirrors dir 1↔2. Kind 0x117 → 0x1ca/0x1cc/0x1c8;
   other kinds → 0x1d4/0x1d6/0x1d2. Suggested viewer port: no-Aim fire = quick shot 472/473
   (dir 0, combo 0), not 146/147 or 82/83.
3. **Where is LT/RT threshold processing?** XInput is loaded dynamically (no import stub).
   `sPad` (singleton `DAT_0186e8e8`, 0x2e50; `mPad[16]` +0x3c stride 0x2d8). XInput poll
   `FUN_00f44b70`: trigger scaled byte×0x80, threshold 0x80 for codes 0x08 (LT) / 0x14 (RT) →
   digital press at raw byte ≥ 2; sticks threshold 0x3fff. DirectInput poll `FUN_00f44800`.
   LT → map slot 0xa → pad bit 0x400 (Aim), RT → slot 0xc → bit 0x800 (Fire). Per-pad
   `sPad::Pad`: On +0x15c, Old +0x160, Trg +0x164, Rel +0x168, Chg +0x16c, Rep +0x170,
   Rx/Ry/Lx/Ly +0x174..+0x180 (s32), RT u8 +0x184, LT u8 +0x185. Game input manager
   (`DAT_017c1384`, per-frame `FUN_0045ea40`) copies LT/RT bytes to +0x634/+0x638 + port*8.
   Analog float `cPad::mTriggerL/R` (+0x1d4, cPad update 0x00d9cd00) = byte/255, **<0.30 → 0,
   >0.95 → 0.95**. Rust port: `pressed = byte >= 2`; `analog = if v<0.30 {0} else {v.min(0.95)}`.

### Reusable engine patterns
- **MtDTI registry** (no MSVC RTTI): `MtDTI::MtDTI(this, name, parent, size, 0,0,0)` = 0x00e67920,
  8344 static registrations — class name, parent, and object size for every class. DTI vtable
  `[0x878f20, newInstance]`. `GetDTI` is vtable slot 4 on cAction objects (`mov eax, DTI; ret`).
- **cAction** (+0 vt, +4 refcount, +8, +0xc param A, +0x10 flags, +0x14 phase byte, +0x18 owner
  player; cPlAction size 0x1c). Vtable: 0 dtor, 1 ret0, 2 ret1, 3 nop, 4 GetDTI, 5 setParam,
  6 init, 7 update, 8 per-class, 9 release, 10 clear-player-flag. Fire: vt 0x016b3088, factory
  0x00dae390 (size 0x28), init 0x00dd5380, update 0x00dd57c0.
- **Motion layers:** actor vt+0x78 `play_motion(layer,id,f,f,f,blend)`; layer 0 lower, 2 upper,
  1 cleared with 0xffff. `set_paired_body_motion` 0x00a458e0 = (layer0 N, layer2 N+1).
- **Player offsets:** +0x3b4 u16 current layer-0 motion, +0x46c8 current weapon, +0x46cc alt-hand,
  +0x46d8 weapon slot, +0x4e4c quick-shot combo, +0x4e8c target, +0x4ed0 float (variant sign),
  +0x4f4c fire timer, +0xf58 **current action index** (cActionManager +0xf3c, +0x1c; *not*
  weapon kind — corrected in sweep 2), +0x4e68 cover/prone state bits. `FUN_00a44340` = weapon-kind code (0x101..0x128).
- **Class sizes:** uPlayer 0x5180 (DTI 0x017e6b60) ← uCharacter 0x3a50 ← uBioModel 0x2f20 ← uModel;
  uPlPlayer 0x5220 → uPl00Leon (DTI 0x017eaea0) …; weapons see WEAPONS.md.

### Sweep 2: action manager and pad → action pipeline **[C] [STATIC ANALYSIS ONLY]**

Full detail: PLAYER_CONTROLLER.md "Pad → action requests", WEAPONS.md "Context → fire/reload action
index", ANIMATION_FORMAT.md §7.5.

- **cActionManager** at `player+0xf3c` (size 0x4c, vt 0x016a3bd4): +0x18 action array, +0x1c current
  idx (= `player+0xf58`), +0x24 min priority, +0x30 current action. Instantiator `FUN_00d02b20`
  (newInstance + setParam(owner, flags) per table entry, once at spawn), setTable `FUN_00d03070`,
  `setAction` `FUN_00d02c80(mgr, idx, p3, requester, prio)`. `uPlayer::requestAction` = vt+0xb8
  `FUN_00a45ef0` (priority from `DAT_017d0468+0x1b8+idx*0xc`). Live Ghidra MCP check (2026-10-14):
  `FUN_00d02c80` also rejects `idx == 0x80000000` and `idx == 0xffffffff` before the count/priority
  checks; details in ANIMATION_FORMAT.md §7.5, audit script in ghidra-scripts.md.
- **uPlIntel** (size 0xfa0, vt 0x015ccdc0) builds `req[actionIdx]` bytes at `uPlIntel+0x484`
  every frame in `FUN_00ac1c00` from the embedded cPad (`+0xce0`): Aim 0x400 held → 33/34; Aim+Fire
  held → 36; **Fire without Aim → 381 melee**; Aim and Fire hold timers (+0xa9c/+0xaa0) both in
  (0, 0.30 s] → 50 quick shot. Gate: `paramFlags(idx)&0x10 || curPrio <= prio(idx)`.
- **Evaluators** `0x01769db8[717]` (per current action, via `FUN_00ab7310`) turn req bytes into
  request calls: ready aim `FUN_00a59740`, ready end `FUN_00a47ae0`, try fire `FUN_00ab9fd0` → fire
  `FUN_00a67f00`, reload `FUN_00a59870`, quick shot `FUN_00a6de60`.
- **Context resolution:** `player+0x4e68` bits (4 prone, 12/13 cover A/B, 14/15 peek L/R, 16 over
  top, 19 alt set, 29 quick-shot-from-ready) pick the concrete index: free fire 36, prone 433, cover
  B over-top 174, peek 147/148, cover A 104/105, alt set 263/236/237/197/198.
- **Quick-shot gate** `FUN_00ac0340`: requires current 33 (or quick-shot chain / melee attack_ex),
  target scan ≤ 600 units (dist² 360000), near 450 units, front cone 25°.
- **Port recipe:** LT hold → 33→34 (release → 35); LT+RT → 36 (upper-only 85 over locomotion); RT
  only → melee; LT+RT pressed within 0.30 s → quick shot (idx 45 chain, motions 472/473…).

### Still open (updated after sweep 7; sweeps 8–10 list their own open items below)
- Exact enemy action-index → action-table entry → LMT motion mapping: selectors now have family-level
  outputs documented in ANIMATION_FORMAT.md §7.9, but vt+0x58's local table/data is not fully mapped.
  J'avo `FUN_006f3180` indexes raw paired constants; uEm3100 vt+0xd0 also remains unresolved.
- Exact human-facing names of 2-mode kinds 0x10b, 0x10d/0x10e/0x128, 0x110, and 0x116 remain unverified
  from BH6.exe strings/static tables. Launcher/bow ammo labels (item types 0x1d/0x1c/0x1b/0x1e) are
  still guesses; only the dedicated ammo pools/mode counts are established.
- Per-mode fire/projectile behavior beyond mode byte +0x31c4 and ammo pools.
- Kind 0x116 has count 2 but no `FUN_00a74270` dispatcher case; identify its actual switching path or
  confirm the count's purpose before implementing it.
- Exact class name of melee-weapon action `FUN_00dc4350` (weapon DTI 0x18039a4).
- Attr0/Attr1 bit *names* remain inferred from reaction usage; rAttackParam data could confirm them.

### Sweep 3: forend IK, melee 381, +0x4e68 writers, quick shot **[C] [STATIC ANALYSIS ONLY]**
Full details: ANIMATION_FORMAT.md §7.6, WEAPONS.md "Sweep 3", PLAYER_CONTROLLER.md "Sweep 3".
- **Forend / hand IK is native and data-driven.** uPlayer embeds 4 × `uCnsLimbIK` (vt 0x152eb10,
  size 0x1e0) at player+0x3b80 (R arm, root joint id 6), +0x3d60 (L arm, 11), +0x3f40 (R leg, 16),
  +0x4120 (L leg, 20); set up in uPlPlayer init `FUN_00acedb0` via `FUN_0063ad00(ik, joint, 1000)`
  (arms mode +0x80=0x18, +0x84=3; legs 0x1d). Solve = vt+0x58 `FUN_00648090` → two-bone
  `FUN_0063dd80` → `FUN_0063ad50`, which samples LMT tracks **252 (hand id 8) / 253 (hand id 13)**
  (swapped when mirrored, +0xf0) on **motion layer 2**: usage 0 = rotation, usage 1 = translation
  (in model-root space, × model vt+0x50(-1) matrix), **usage 2 .x = blend weight**. If weight >
  1.19e-7 the hand is lerped/slerped from the IK result to the attach target by that weight.
  Verified with `probe_handtracks`: idle stance clips (1012/1020 bank A 0, 2) have u2 = (0,0,1|2)
  → weight 0 (override off; usage-1 hand targets on bones 8/13 do the work); bank B clips ramp
  u2.x 0.03→1.0 (e.g. B 0–5, 32–35, 74/75) and B 82/83 hold 1.0 → hand locked to 252/253.
  The previous "u2.z attach-mode flag" hypothesis is **wrong for the weight**; z is not read here.
- Explicit IK targets (`FUN_00a42d20(ik, enable, mode, joint, pos, upv)` → ik+0x100..+0x12c) are
  only used by gun emplacements (cSmGunEmpRideAct_Break, uWpGunEmpRide vt+0x88, gunemp_cover)
  and last_shooting_sherry; `FUN_00a546f0` clears both arm targets on release.
- **Melee 381** = `cPlAction_pl_act_attack_ex` (vt 0x16b2914) variant 0 "SIDE KICK" motion 0x500;
  58-entry EX_ATTACK table at 0x178e740 (stride 0x30). Resolver `FUN_00a6e3e0` picks the variant
  (no stamina 391, tackle 387, back attack 389/390, long-gun stock 383/378, per-character chains).
  Stamina gate/deduction is generic in requestAction `FUN_00a45ef0` (cPlActParam cost nibble).
- **+0x4e68** is the per-action posture word rebuilt on every action init (`FUN_00a75530` zero,
  `FUN_00a55db0` table-flag → bit map, per-class `FUN_00a45ec0` setters). Bit table in
  PLAYER_CONTROLLER.md.
- **Correction:** `FUN_00a628e0` is a per-inventory-slot weapon mode byte, not a combo window.

### Sweep 4: melee hitboxes, stamina table, limb-IK y/z, cover evaluators **[C] [STATIC ANALYSIS ONLY]**
Full details: ANIMATION_FORMAT.md §1 (64-B block header) + §7.6 tail + §7.7, WEAPONS.md "Sweep 4",
PLAYER_CONTROLLER.md "Sweep 4", new **ACTION_TABLE.md** (717 actions).
- **Melee hitboxes** come from LMT motion events: block header +0x34 → 4 collections × 0x48
  (`u16 remap[32]`, count, offset → run-length `{bits, frames}`). Hit controller `FUN_00d7d1b0` maps
  collection-0 bits 0–7 through remap → rHit setinfo → rHitGeometry shapes + rAttackParam damage.
  Leon 381 side kick: hit frames 24–25 (Kick capsule r45, ATTACK_U_S dmg 100), combo bit 17 f50–87,
  cancel bit 31 f66–87.
- **rPlParam** is never shipped; cPlParam lives inside sPlayer (+0x4c) with compiled-in defaults
  (static init `0x014beab0`). Cost flag 0x20 = deferred charge after 0.30 s (`FUN_00a500a0`), not
  free. Opening melee 381 = 0 segments, chains 1, quick shot 1. Max stamina 500 (skills 600/700/1000).
- Live Ghidra resweep (2026-10-14) refines `FUN_00a500a0`: bit21 at `player+0x4e68` marks cost
  processing complete, not necessarily a deduction. Without flag `0x20` it is set immediately; with
  `0x20` it is set only after `player+0x4f48 >= 0.30 s` and charge. The helper reads metadata only
  below action index `0x2c1` (705 entries); it also clears `player+0x2a08` bits 0/17 on entry (meaning
  unresolved). Details: PLAYER_CONTROLLER.md Sweep 4; script/run evidence: RESWEEPS.md.
- **Table-read caveat:** MCP `read_bytes` returns pre-initialization image bytes at `0x0180ba88`; the static
  initializer `0x014beab0` writes sampled rows before the constructor copies them. Raw zero bytes are not
  effective runtime costs; register-fed initializer values were not independently recovered.
- **uCnsLimbIK `FUN_0063c870`**: 252/253 usage-2 **y = enable flag only**, **z unused**; target = the
  end bone's own layer-0 pose; blend by x.
- **ab2890 / ab2950** = uPlIntel evaluators of cover end_to_ready (89/186) and cover weapon_ready_begin
  (170/259); they pick charge loops (273–308) or ready 34.

### Sweep 5: melee hit resolution, action rate value, IK override instances **[C] [STATIC ANALYSIS ONLY]**
Full details: WEAPONS.md "Sweep 5", PLAYER_CONTROLLER.md "Sweep 5", ANIMATION_FORMAT.md §7.8.
- **Melee hit chain:** contact cb `0x00d7b440` → hit record queue → `FUN_00d79080` (best contact per
  target, damage × skill/difficulty mults) → target damage info at owner+0x24a0 (strongest hit wins,
  damage accumulates) → enemy `uEm*Intel` vt+0x84 `FUN_00942a80`/`FUN_009425f0` → `FUN_0095cf00`
  applyDamage (HP short +0xf10) → reaction id from intel vt+0x9c/0xd4 using the damaged rHitGeometry
  shape's region byte + front/back (uEm6000: 0x14–0x1b, stagger 0x12).
- **Rate field:** no reader anywhere in BH6.exe → dead data; regen uses per-action constants at
  player+0x3b10.
- **IK:** +0xf8 is `mbLerp` (always 1) → 252/253 blend enabled on all limb IKs but only meaningful for
  hand end-joints; `mbAttach` only for mounted guns / coop partner grab.
- **Event bits:** coll-0 bit 18 = melee homing turn (deg/s at clip header +0x24); bit 22 = hand effect
  in melee-weapon action (tentative); coll-2 = rumble (bits 6/7/8); coll-3 enemy-only.


### Sweep 6: weapon mode swap, player damage/hit reactions, enemy reaction pattern, bit 22 **[C] [STATIC ANALYSIS ONLY]**
Full details: WEAPONS.md "Sweep 6", PLAYER_CONTROLLER.md "Sweep 6", ANIMATION_FORMAT.md §7.9.
- **Mode swap:** aim held (LT/L1, 0x400) + Y/Triangle pressed (0x1000) → player+0x46dc = −1 → request
  40/41 (`cPlAction_pl_act_wepmode_change`, vt 0x16b310c, init 0xdc2d20 / update 0xdc2fe0) via
  `FUN_00a74270`. Mode byte per inventory slot (+0x46e0 + i·0x1c, +8), per-mode mags +0xa/+0x10;
  weapon object gets it at +0x31c4 (vt+0x1cc). Wing Shooter (kind 0x103, uWpHandGunx2): mode 1 =
  dual (left gun shown), 0 = single, ammo moved losslessly between mags. Launcher 0x112 (3 types,
  skip empty) and crossbow 0x117 reload into the new type; sniper 0x10b toggles instantly.
- **Player damage:** player+0x24a0 → canReceive `FUN_00a62b10` (invuln timer +0x3ab4, no-damage
  +0x2a08 bit14, super-armor bits unless Attr1 bit8) → processHit `FUN_00acc1a0` → reaction
  `FUN_00acc690` (Attr0 bits → 577–694 family) → applyDamage 0xa63570 with **150-HP block
  quantiser** `FUN_00a53050`. Light hits (Attr0 bit0) = additive flinch only. **No guard action.**
- **Enemy reactions:** all intels share consume `FUN_009425f0`; selectors read the last-hit snapshot
  (+0x2ac8 Attr0). Zombie (uEm1000Intel `FUN_006e1d50`) and J'avo (uEm3000Intel `FUN_006f5890`)
  decoded at pattern level. Correction: sweep-5 "enemy+0x2ac8 bit19 super armor" = hit Attr0 bit19.
- **Coll-0 bit 22** = camera focus request on joint 0xf via player uCameraCtrl (+0x3324) +0x1570
  `FUN_00616170` — not a particle effect.

### Sweep 7: enemy reaction tables and multi-mode weapon identity **[C / partial] [STATIC ANALYSIS ONLY]**
Full details: ANIMATION_FORMAT.md §7.9, WEAPONS.md “Sweep 6” / “Bevy Port Notes — weapon mode swap”,
PLAYER_CONTROLLER.md “Sweep 7 cross-reference”. Static-only; no Rust/Bevy source changed.
- **Reaction dispatch:** `FUN_00942a80` → shared `FUN_009425f0` → `FUN_0095cf00`; alive vt+0x9c/dead
  vt+0xa0 selects a family reaction; vt+0x58 starts an enemy-local action index. Corrected bit19:
  hit Attr0 bit19 is no-flinch, not enemy super armor.
- **Selectors:** zombie `FUN_006e1d50` / standing `FUN_006d4f20` / crawl `FUN_006ce6d0` now records
  major region/action groups, heavy flag IDs, mirror and dismember branches; J'avo `FUN_006f5890`
  records suppression, bit-family precedence, fallback IDs and dodge/step branch. Added observed
  uEm6000, uEm5000/Light, uEm4100 and uEm7000 IDs. These are action-table indices, not motion IDs;
  no universal reaction clip table exists. J'avo raw lookup constants are recorded in
  ANIMATION_FORMAT.md §7.9. Still open: uEm3100 selector and full per-enemy action-to-motion resolution.
- **Weapon modes:** kind 0x117 is `uWp1100` Bow (not crossbow); kind 0x110 class string is `AssaultRifle`.
  Launcher 0x112 uses three mode-specific reserves (types 0x1d/0x1c/0x1b; fallback 0x1e), bow 0x117
  has two bolt modes. Human-readable ammo names and remaining variant names could not be proven from
  available executable symbols/strings. `FUN_00575010` says kind 0x116 has 2 modes but `FUN_00a74270`
  has no case; document as unresolved rather than inventing a swap.
- **Bevy:** use family-specific ordered `select_reaction` tables with ActionIds; no-flinch `None` still
  applies damage/flash. Preserve per-slot ammo pools and mode reload behavior. Keep guessed game labels
  out of serialized IDs until inventory/model/message data confirms them.

### Sweep 8: master locomotion FSM `FUN_00a68e30` **[C] [PARTIAL]**
Full details: ANIMATION_FORMAT.md §7.12, PLAYER_CONTROLLER.md "Locomotion yaw and turn starts".
- State `+0x5048`: 0 idle; 1/2 walk start/loop; 3/4 walk stop; 6/7 run start/loop; 8/9 run stop;
  0xa/0xb walk-turn start/follow; 0xc/0xd run-turn start/follow; 0xf dash start; 0x10 dash loop;
  0x11 dash stop/exit; 0x12/0x13 alternate action-9/10 dash branch; 0x14–0x18 special-action
  states; 0x19/0x1a mode-0x21 family. Tables: `0x176c1f8` idle, `0x176c378` starts,
  `0x176c2b8` loops, `0x176c4f8` stops, `0x176c438` turns (22 → +180°, 24 → −180°), dash
  `0x176c5b8/0x176c678`.
- Blend 10 frames on upper-bank change else 1; loops from starts 20/15. Walk↔run start-frame remap
  ×61/46 or ×46/61. Yaw: 240°/s default, 150°/s turn follow-through, 600°/s, dash lean·90°/s.

### Sweep 9: intent byte and right-stick look-bias **[C] [PARTIAL]**
Full details: ANIMATION_FORMAT.md §7.13, PLAYER_CONTROLLER.md "Sweep 9".
- `FUN_00a57580` intent: 0x1f cover/hang, 0x1a/0x1c (+stick) special, 5 release (action 5/0xb),
  0x10 dash, else 6 run / 1 walk / 4 idle. Co-op replicates only intent + `+0x4e78 & 0xf`
  (`FUN_00d99690` → netslot +0xb5/+0xb6).
- `FUN_00ac1c00` snapshot: right stick → `+0x4f40` (CamReverse LR/UD) / `+0x4f44` (AimReverse),
  option getters `FUN_00554250..5543d0` (mapping **[I]**); dash (action 8) with 30° ≤ |look| ≤ 150°
  steers `+0x4e98 = clamp(DirL + look, ±179°)`.
- Viewer status: `locomotion_intent`, `look_stick_angle`, and `dash_move_angle` are wired into movement/input paths and tested; native pad-latch production, option getters, and co-op replication remain unmodeled.

### Sweep 10: scripted pad macros + post-event hand-off **[C] [STATIC ANALYSIS ONLY]**
Full details: PLAYER_CONTROLLER.md "Sweep 10", ANIMATION_FORMAT.md §7.14.
- **Discovery 1 — pad-macro player.** The sweep-9 "input latch" (`cmd+0xabc..0xae5`, cmd =
  intel+0x480) is a virtual-pad sequencer: `FUN_00ab6b30(idx<13, additive)` loads step lists from
  static table `0x17699ac`; `FUN_00ab6be0` (per frame from `FUN_00abd0a0`) counts down
  `dt = DAT_0186e1b4+0x10234` and advances 0x24-byte steps `{secs, DirL, PowL, DirR, PowR, -, -, On,
  Trg}` until secs ≤ 0; `FUN_00ab6ba0` releases. 13 macros: 0 pause+run −170°, 1 hold Aim 0x400 2 s,
  2 run −10° + 0x4000, 3 walk 0° (PowL 0.475), 4 run 0°, 5–12 run at −170/150/160/170/180/−170/−160/−150°.
  Replacing macros are cancelled by live PowL/LT/RT/On/Trg (not the right stick, which they zero);
  additive ones only OR buttons. Deferred start via `player+0x50fc/+0x5100` when the intel is not
  local-pad type (`+0x38==1 && +0x39==2` **[I]**).
- **Discovery 2 — cutscene exit hand-off.** `FUN_00e525d0` (restore record: mode +4, code +6,
  pos +0x10..0x18, yaw +0x20) → `FUN_00e51910(code)` maps ~40 exit codes to action requests
  (wait, dash 8, weapon-ready 0x22/0x1ab/0x290, cover 0x57/0x81, climb 0x22c/0x22d, water, dying
  0x2b0…) plus macros: codes 0x33/0x3d/0x48–0x4e = dash + scripted rear heading, aim exits add an
  additive 2 s Aim hold. Collateral: a dying player (HP < 2, `FUN_00a532c0`) is auto-revived on
  exit (`FUN_00a53030` → `FUN_00a52f40`) and healed to **150 HP (one block)**.
- Collateral: the latch doc was corrected — the cancel test checks PowL/LT/RT/On/Trg only.
  Walk-speed macro PowL 0.475 hints the walk/run split `cfg+0x64` ∈ (0.475, 0.95] **[I]**.
- play.rs: `PAD_MACROS`, `pad_macro_step`, `pad_macro_merge` + test
  `pad_macros_play_back_and_yield_to_live_input` (21 tests total).
- Later sweeps resolve the earlier open items: cover-side semantics and `FUN_00dac880` dash-exit effects in Sweep 11; scene object `FUN_0048a970` macro-0 trigger in Sweep 14; runtime `cfg` dead-zone/threshold values in Sweep 12. `FUN_00a44970`'s observed local-pad intel gate (`+0x38 == 1 && +0x39 == 2`) remains **[I]** as to the underlying type; the resweep reconfirmed the predicate but did not identify that type.

## Ghidra notes

- Strings: `mpAttachModel/JointNo/OffsetPos/OffsetAng` 0152ea04.., `mAttachJointNo/OffsetPos/Ang`
  01699bf0.., `SeJointAttachFlag` 015260a8, `mAttachMode` 016eeba0.
- `FUN_0063a1a0` registers mpAttach* at +0x104/+0x108/+0x110/+0x120. `FUN_00cda250` registers
  mAttach* at +0x35c4/+0x35d0/+0x35f0. `FUN_00a56180` selects ready-XFS posture groups.
- Socket 9 reproduces the authored *wrist* exactly; the grip offset (above) is per weapon and its
  exe source is still unknown.

## Grip solver performance + support-hand forend (cached field, rate-limited solves)

- **Problem**: the per-frame solver ran brute-force closest-triangle queries for every cost
  probe (~10 chains × 2 descents × ~4 steps × probes × samples × near tris). Measured with
  `GRIP_PROFILE=1`: **~115 ms/frame on the shotgun 1020, ~80 ms on the pistol 1012** — the lag.
- **Now ~0.06–0.17 ms/frame** (120-frame means, 1020: 90–144 µs, 1012: 63–167 µs; headless
  lavapipe host, release). ≈1000× faster. Mechanics:
  - *Cached primitive (load time)*: `grip::GripMesh::from_model` (LOD0, non-shadow tris, outward
    normals, dominant bone id per tri) + `grip::DistanceField::build` — a narrow-band signed
    distance grid (cell `field_cell` 0.5 cm, band 2.5 cm, trilinear `sample`, central-difference
    `gradient`). Shotgun: 2439 tris → 286 ms build, 957 KiB; pistol: 1512 tris → 140 ms, 236 KiB.
    Built once per loadout slot in `setup` (`Player.weapon_grip: Vec<Option<WeaponGrip>>`).
    Signs at shared edges are tie-broken by normal alignment (convex-edge correctness; unit test).
    Outside the band/grid the field reads `+band` (no penalty) — fine for fingers.
  - *Solver inner loop reads only the field* (`grip::solve_chain`: CCD warm start + coordinate
    descent, same cost as before). Exact triangle queries (`GripMesh::closest` over the hand's
    zone) run only on solve ticks, once per chain, for the fingertip goal.
  - *Rate limit + wake*: a chain re-solves only when its inputs moved (wrist pose in the weapon
    frame > `wake_pos` 0.02 cm / `wake_rot` 0.002 rad, or any base joint rotation > 0.002 rad) **and**
    ≥ 1/`solve_hz` (30 Hz, `GRIP_SOLVE_HZ`) since its last solve. Signature = wrist matrix + base
    rotations at the last solve.
  - *Freeze*: a hand whose chains all sit within `freeze_eps` = 0.001 rad of their targets with
    unchanged inputs does no work (`GRIP_PROFILE` logs solves/frame and frozen hands/frame; idle
    shows ~0.5–2 solves/frame from LMT idle breathing, hands frozen ~50–100 % of frames).
  - *Target hysteresis*: a new solve replaces the cached target only if some joint differs by
    > `target_deadband` 0.04 rad (above the 0.03 finest descent step) — kills probe-quantisation
    micro-twitching.
  - *Output smoothing every frame*: `θ += clamp((target − θ)·α(dt), ±max_vel·dt)`,
    `α(dt) = 1 − (1 − 0.15)^(dt·60)` (= 0.15 per 60 Hz frame, frame-rate independent, `GRIP_ALPHA`),
    `max_vel` 6 rad/s; influence `w` uses the same α. Result: idle drifts are smooth exponential
    curves; max dθ ≤ 0.05 rad/frame on 1020, ≤ 0.001 on 1012 / 1173 (`/tmp/stab.py` on traces).
- **Separate hand zones / forend anchor** (`equipment::FOREND_BONES`, `forend_bone(id)`):
  - Bone id 1 is a separately skinned forend on all three shotgun models: 1020 (358 tris,
    x −25.6…11.8 cm), 1021 (278 tris, x −23.2…2.8 cm), and 1022 (1720 tris, x −24.7…3.8 cm).
    Found with `examples/probe_forend.rs <wpNNNN.mod>` (bones + per-bone zone extents + field cost).
  - Left (support, joints 40–55) fingertip goals are found only on forend tris; right (24–39)
    only on the complement. Penetration still uses the whole-weapon field, so the left hand can
    wrap the pump but never sink into the receiver. Weapons not in the table use the whole mesh
    for both hands (pistol, items).
  - *Palm push-out* (forend weapons only): the left wrist pivots (`grip::palm_pushout`, ≤
    `palm_max` 0.2 rad, weapon-frame rotation vector, smoothed with α) so palm samples (each left
    knuckle + wrist→knuckle midpoint) clear `contact` along the field gradient. Sensed on the
    animated wrist (no feedback), re-solved under the same wake/rate rules. Applied as
    `local' = local · W⁻¹ · Δ · W` (W = world wrist rotation). In the pre-anchor-fix 1020 idle trace it saturated at 0.2 rad
    (knuckle samples 0.0–0.06 cm vs 1.4 contact), and the hand-IK target still sat slightly deep;
    remeasure after the pose-source fix before treating those values as current. `play.rs` applies a fixed 2 cm downward correction in the bone-3 frame (geometric tuning,
    not native data); there is no `GRIP_1020_L` environment override.
  - **Pre-anchor-fix finger-solver illustrations** (not current wrist-placement verification):
    `/tmp/re6-perf-1020-pair.png` (front close-up, left = grip on, right = `GRIP_IK=0`),
    `/tmp/re6-perf-1020-under.png` (under the pump: left-hand fingers wrap the pump
    with IK, stick straight out without), `/tmp/re6-perf-other.png` (1012 + 1173 pairs, unchanged
    behaviour), stats `/tmp/re6-perf-<id>-stab.txt`. Pre-existing lib test failures (5, missing
    sample files: model::tests decode_*, closure_*, parse_custom_arc_entry_count) are unrelated;
    `cargo test --features bevy --lib grip` → 4/4 pass.
- **Modding / extension points**:
  - Tunables: `grip::GripParams` (all fields documented); env overrides `GRIP_PAD_MM`,
    `GRIP_ALPHA`, `GRIP_SOLVE_HZ`, `GRIP_FIELD_CELL`. Add more in `GripParams::from_env`.
  - New two-handed weapon: run `probe_forend` on its `.mod`, add `(weapon id, forend bone id)` to
    `equipment::FOREND_BONES`. Nothing else changes.
  - Engine reuse: `grip.rs` is ECS-free (glam via Bevy, no systems): `GripMesh`, `DistanceField`,
    `solve_chain`, `palm_pushout`, `chain_world`/`chain_tip`/`clearances`. The Bevy glue
    (scheduling, state, joint writes) is `procedural_finger_grip` / `grip_inner` in `play.rs`.
  - Debug: `GRIP_IK=0` off, `GRIP_TRACE=1` (per-chain θ/w/clearance + palm samples/pivot +
    frozen flags), `GRIP_PROFILE=1` (µs/frame, solves/frame, frozen hands).
- Not verified: interactive 60 FPS on a real display (handoff safety rule: headless only). The
  solver is now ~0.1 ms of the 16.7 ms frame budget, so it is no longer a frame-rate factor.

## Gun firing + recoil (ready → fire → hold → lower)

- RE: `cPlAction_pl_act_weapon_{ready_begin,ready_loop,ready_end,fire,reload}` and weapon
  `wp_act_{fire,ready_loop}` vtables/init/update addresses and motion ids are in ANIMATION_FORMAT.md
  §7.3. Native ready-begin sets layer 2=89 + layer 0=88, or 87/86; ready-loop update sets layer 2=91;
  ready-end `pl_weapon_ready_end_update` (0x00db34f0) sets layer 2=93. Fire update
  `pl_weapon_fire_update` (0x00dd57c0) uses `flags&0x1c`; for category 8, bit `0x800`
  clear selects motion 146 and set selects 84 (cover group B: in-cover vs over-the-top; see Ghidra
  sweep above — not an Aim/hipfire bit). Weapon
  fire init `0xe4b9f0` plays weapon motion 2.
- Viewer input (`aim_input`, `fire_input`, Update chain after `weapon_input`): RMB / pad LT holds Aim;
  LMB / pad RT fires. Aimed fire overlays layer-2 siblings 87/89 → 91 → 85; no-Aim uses the
  provisional alternate-fire candidate 147 → upper low-ready 83. Both run independently over the
  current gait, rather than replacing locomotion. Env: `AUTOFIRE=<s>` and `AUTOAIM=1` (headless
  hooks), `FIRE_REFIRE` (12 f), `FIRE_TRACE=1`. `AUTOFIRE_AT=<s>[-<s>]` holds the trigger for a
  scripted window like a real RT hold (`AUTOAIM_AT=0-99 AUTOFIRE_AT=0-99 FIRE_TRACE=1 CAP_FRAME=520`
  → `gunfire: shot #n … interval …s`), which is what a refire-cadence check needs; `AUTOFIRE=<s>`
  bypasses `fire_gate` and so cannot measure it. RT/LMB may also be a contextual zombie-counter
  prompt, which is not implemented here.
- Weapon motion (`animate_weapon`, inside `animate_player`): poses non-root weapon joints from the
  AcA block, restores bind at the end. Mount offset untouched.
- Grip: the left-hand finger/palm sensing uses the pump's bind frame (−Δpump from the live pump
  joint), so the forend grip follows the pump.
- Prior whole-body baseline captures (before the separate layer-2 overlay): `AUTOFIRE=1.5` (frames 113 hold / 117 recoil / 134 recovery; 158/164 pump)
  `/tmp/re6-fire-{1012,1020}-seq.png`, close-ups `/tmp/re6-firec-*-seq.png`,
  `/tmp/re6-firec-1020-pump.png`. Clip sequence 0 → 86 → 90 → 84 → 90 → 84 ... Finger stability
  during fire: right hand frozen (max dθ 0), left hand max dθ ≤ 0.10 rad/frame during the pump
  (1020), ≤ 0.04 (1012).
- Open: muzzle flash/SE/bullet (events SE 1235 @ f25), posture/kind dispatch 124/166/167,
  weapon motion 0x16 for kind 0x117xx, reload (`pl_act_weapon_reload` 0x16b30b4).

## Aim, hipfire, trigger mapping, and hand corrections

- **Viewer controls (current):** RMB / LT holds Aim; LMB / RT without Aim maps to melee 381;
  aimed fire maps to 36. Pad triggers use digital ≥2/255 and analog deadzone/clamp 0.30/0.95.
  LT/RT press edges 0.15–0.30 s apart select quick-shot actions 45–51. `AUTOAIM=1` and
  `AUTOFIRE=<seconds>` remain headless test hooks; LMB is not gated by cursor lock.
- **Native action evidence:** `pl_weapon_ready_begin_update` (0x00dc0e20) sets upper/lower
  ready-begin pairs 89/88 or 87/86; `pl_weapon_ready_loop_update` (0x00dc1510) sets upper 91;
  `pl_weapon_ready_end_update` (0x00db34f0) sets upper 93. In `pl_weapon_fire_update` (0x00dd57c0), category
  `flags&0x1c==8` selects motion 146 when action flag `0x800` is clear and 84 when set — resolved:
  cover group B in-cover vs over-the-top (Ghidra sweep sections above). Natively there is no
  un-aimed hipfire: RT alone = melee 381, LT+RT within 0.30 s = quick shot 45–51. The viewer now
  routes those controls to melee/quick-shot overlays rather than the former provisional 147/83 path.
- **Viewer action overlays:** Native paired ids are lower/upper (even/odd). Aimed controls overlay
  upper siblings (raise 87/89 → hold 91 → recoil 85; release 93). Melee 381 now plays its AcA pair:
  even block 0 on layer 0 (root + leg IK tracks), odd block 1 on layer 2 (torso/arms); the lower gait
  stays locked through the one-shot and returns to idle on completion. Quick-shot 45–51 resolves
  motion 456–492 through the active moveset's low-byte LMT block, strips root id255, and leaves actor
  displacement to locomotion. Motions 82/83 are not used as a hipfire substitute; they remain useful
  test clips for track-253 forend blending.
- **Input research (superseded by Ghidra sweeps above):** older notes said no XInput and no
  analog threshold. Resolved: XInput is loaded dynamically; trigger byte ≥ 2 sets bits 0x400/0x800;
  `cPad` analog dead zone 0.30 / cap 0.95; `uPlIntel` consumes the bits (PLAYER_CONTROLLER.md).
  `default_mapping.ini` LT=7/RT=8 and `map_pad_control_binding` (0x0045ced0) are the KB/pad
  remap + HUD prompt layer. The viewer now uses the native ≥2/255 digital threshold and 0.30/0.95
  analog deadzone/clamp, after a viewer-only `TRIGGER_NOISE_FLOOR` (0.04) that zeroes host pad
  resting noise (Linux LT idled at 9/1023 > 2/255 and held Aim — BI-003).
- **Layering / movement:** `set_paired_body_motion` (0x00a458e0) calls vtable+0x200 for layer 0 with motion id N and layer 2
  with N+1. Viewer `Moveset::upper_clip` now fetches only the odd upper sibling; `Player::upper` and
  `player_move` advance/fade it separately while locomotion continues. `upper_clip` strips root
  id255 from action overlays, so only locomotion contributes actor root motion. This addresses
  aim/fire cancellation during movement and prevents clip82's lower root channel entering root-motion. A
  targeted `upper_clip` asset test checks that arm tracks are present, leg/root tracks absent from
  upper sibling 83, and required layer-2 action siblings exist.
  Interactive LT/RT hardware testing remains outstanding. Current input adapter emits action
  requests for RT-alone melee 381, LT aim / aimed fire 36, and quick-shot actions 45–51 when trigger
  timestamps differ by at most the configured 0.30 s and a `QuickShotTarget` candidate passes the
  range/cone scan. It loads quick-shot upper siblings from the active moveset and melee from character
  AcA, stripping root id255. No target actors are currently spawned/tagged, so live quick-shot
  gating falls back to aimed fire; class-specific 0.15 s windows still need mapping.
- **Camera:** XFS camera entry 1 is a provisional aim view, selectable via `AIM_CAM_ENTRY` (default
  1); exact action mapping is unknown. Hipfire uses a procedural recoil impulse (eye `(0,+3,-4)` cm,
  target `+8 cm Y`, exponential decay 12/s), not a verified native camera effect.
- **Thumb:** `finger_hinges()` negates the measured axis for left thumb ids 40–42; asset local
  rotations are identity and translations mirror X relative to right ids 24–26. Keep
  `HAND_IK_FRAME_BONE=3`; no `bevy_bridge` matrix conversion change was needed. Headless close-up
  `/tmp/re6-1020-aimfire-close.png` shows the support hand on the lower pump with no obvious thumb
  inversion; other stances remain unverified.
- **Shotgun 1020:** mount `[-29,-2,6]` + `(0,-2,0)` support-wrist anchor (the mount-shift
  alternative `[-28.0,-1.5,7.7]` was reverted, see top). Forend remains weapon bone 1.
- **Contextual action:** RE6 may also show RT / LMB as a counter prompt when a zombie begins an
  attack. This viewer currently handles those inputs only as weapon fire; counter action/state is
  not implemented. Do not interpret a contextual counter prompt as a fire-animation defect.
- **Verification:** `cargo check --features viewer --examples` passed on the overlay changes. Full
  `cargo test --features viewer --lib` ran 63 tests: 58 passed, including
  `equipment::tests::stance_overlay_replaces_upper_body`; 5 asset-fixture tests failed because
  `md0000.mod`, dogtag, `md0009`, and `Custom.arc` are unavailable at the paths expected by this
  checkout (one path points to the absent `Extreme SSD1` mount). The earlier grip-filtered test run
  passed 4/4. The fresh release build succeeded. Moving headless captures at update 160
  (`/tmp/re6-aim-move.png`, `/tmp/re6-hipfire-move.png`) show speed 523 cm/s; their HUD actions
  are aimed 91 and no-Aim 147. `FIRE_TRACE` selected aimed recoil 85 and provisional no-Aim upper
  motion 147 for weapon 1012. This confirms both viewer paths run over forward movement without the
  old backward root drift, but a pillar obscures most of both images, so they do not validate pose
  quality or a native camera effect. Physical controller testing is unavailable; no hardware LT/RT
  test has been performed.

## Limb attach / support grip (track 252/253, motion layer 2)

- **Native model** (ANIMATION_FORMAT.md §7.6): left-arm `uCnsLimbIK` (player+0x3d60) blends the wrist
  from its IK result toward attach track 253 (usage 1 pos in model-root space, usage 0 rot), weight =
  usage-2.x of the layer-2 motion (y = enable only, z unused). Right arm = 252.
- **Code** (`re6_archive/src/bevy_bridge.rs`): `LimbAttach`, `LIMB_ATTACH_TRACKS`,
  `LIMB_ATTACH_EPSILON`, `sample_limb_attach`, `apply_limb_attach`, `pose_layer` (no attach),
  `pose_at_opts` (= `pose_layer` + attach when `hand_ik`). The old WIP that skipped wrist IK while
  attach was active was removed — native blends from the IK result.
- **Order in `play.rs::animate_player`:** action state (`action_manager`) → per-layer `pose_layer`
  (lower cur/prev, upper cur/prev) → layer cross-fades → attach sampled per layer (layer 2
  overrides layer 0 per hand, faded with the same weights) → procedural support anchor → native
  `apply_limb_attach` → joints written → PostUpdate `procedural_finger_grip` →
  `publish_hand_weapon_transforms`. Root bone and `hand_ik` toggles untouched; attach runs only
  when `hand_ik` (weapon held or `HAND_IK=1`).
- **Modding hook** (`re6_archive/src/equipment.rs`): `SupportGrip { native_attach, anchor_offset }`,
  `SUPPORT_GRIPS`, `support_grip(id)`. Default = `SupportGrip::NATIVE` (track-driven only).
  `anchor_offset: Some([x,y,z])` adds the bone-3-frame offset to the effective wrist position from
  the fully composed pose (stance/action overlays and fades), then re-solves the arm before the
  native blend; used by 1020 (`[0,-2,0]`, non-native cosmetic; the mount-shift alternative was reverted).
  Skipped when `stance_2f21` (mirrored: bone 13 is the weapon hand). `native_attach: false`
  disables track 252/253 for that weapon. `LIMB_ATTACH=0` disables native attach globally.
- **Data reality / regression fixed:** only bank-B / BhA upper blocks carry weight > 0; all bank-A
  shotgun clips (82/83/84/88/90) are weight 0. The old anchor chose `pl.upper`/the first outgoing
  upper action, otherwise `pl.cur.block`; it skipped `pl.cur.upper_overlay`, which is the weapon
  stance used in the visible pose. Thus idle/no-action could re-solve the support arm toward a
  lower/stale target, and action fades used one unweighted source. The anchor now offsets the final
  blended wrist in the current bone-3 frame, preserving the effective stance/action pose before
  native attach. The 1021/1022 finger zones now also use their probed bone-1 forends.
- **Trace:** `FIRE_TRACE=1` logs `limb attach w [right, left] native .. active .. upper ..` on change and
  every 30 frames `support hand in weapon frame (x,y,z) speed ..`. Verified 2026-10-10,
  `WEAPONS=1020 AUTOMOVE=0,1 [AUTOAIM=1 AUTOFIRE=1.5]`: hip-carry ≈(-8.1,-6.4,-1.0) cm at
  64/337/383 cm/s and idle (±0.4 cm); aiming ≈(-6.4,-5.9,-1.1) at 64/337/383 cm/s; firing follows
  the pump −5.5…−6.4 / z −0.8…−2.0. Weight stays 0/0 (bank-A clips 88/84).
- **Probes:** `examples/probe_attach_weight.rs` (which blocks have active 252/253 u2),
  `examples/probe_attach_frame.rs` (target-frame hypotheses, `HYP=1`).

## Next tasks (suggested order)

1. The scanned weapon/character archives and loose data contain no native mount table; continue
   searching only if new evidence appears. Treat the seven current offsets as geometric/render
   calibrations, not confirmed native values.
2. **Done — native limb attach (tracks 252/253):** see "Limb attach / support grip" below. Remaining:
   play bank-B upper clips (BhB/ArB 1/3/5/83) in the viewer's layer 2 (currently `BankSet::A` only),
   so weight > 0 is exercised in-game, not only in unit tests.
3. Fingers: direct clip tracks now override shape fallbacks per joint. The native right-hand
   grenade shape 16 is still missing from the scanned assets; decide whether to keep the tested
   PlayerBase `CoA` 39 stand-in or leave the relaxed fallback until a native pose source is found.
4. Crossfades: the effector rotation is set per pose before `blend`. Fine so far. Watch for pops
   when blending from an unarmed (local-rotation) clip into a stance clip.
5. Dual-wield `TgA`: second weapon on `WeaponMount::LEFT_HAND`.
6. Consumables: headlessly test First Aid Spray `uWp1173` as a held prop and derive a separate contact
   point before applying any mount; do not reuse grenade offsets from axis similarity alone. Identify
   the remaining `uIt0200`–`uIt0213` / `uIt0400`–`uIt0411` item models by name if they enter the port.
7. Finger grip: herbs 300/301 are excluded from the CCD; revisit once a held-item frame exists.
   Numeric penetration check exists (`GRIP_TRACE` signed clearance). Next: fix 1090/1173 mount
   offsets so the can sits outside the palm. Palm push-out and forend zones now cover shotguns
   1020/1021/1022; extend push-out to the right hand / items once mounts are fixed.

## Core combat implementation: request/action foundation (current task)
- Current slice is priorities 1–2: input → action requests and the action-manager skeleton. User's
  requested priorities 3–5 (weapon-mode switching, animation-event melee hitboxes, basic damage and
  reactions) remain the next work in the declared order after this slice validates. Preserve dynamic
  hand grip and forend IK code.
- `re6_archive/src/combat.rs` now contains reusable `ActionId`, `ActionRequest` Event,
  `ActionDefinition`, public `ActionCatalog` bindings, `PlayerAction` component, and manager logic for
  highest-priority pending requests, action lifetime, and interrupt policy. Focused tests cover pending
  priority, one-shot lockout, interruptible loops, held-request cancellation, and zero-gap quick-shot timing;
  example tests cover route bindings, state gating, and content registration.
- `re6_archive/examples/play.rs` has `ActionTable` data for input thresholds, action definitions,
  clip/animation bindings, and quick-shot routes. `combat_input` polls device state and emits requests;
  `action_manager` resolves them through the catalog and starts the bound presentation. Playback
  cursors/transitions stay in `Player.upper`/`player_move`; there is no second animation cursor.
- Quick-shot validity uses configurable timestamp difference ≤0.30 s and a sorted, capped candidate
  scan over `QuickShotTarget` components. Real combat targets are not spawned in the current viewer;
  `QUICKSHOT_TEST_TARGET=1` creates an invisible fixture to exercise the action route. Actual enemy
  entities still need the marker; otherwise invalid/missing target falls back to aimed fire. Current
  eligibility allows active 33/34, quick-shot chain, or melee states; exact weapon-kind state exceptions
  and targetless kinds 0x118–0x11a from `FUN_00ac0340` remain open, as do class-specific 0.15 s windows.
- Verification: `cargo check --features viewer --example play` passed;
  `cargo test --features bevy --lib combat::tests` passed 6/6 and
  `cargo test --features viewer --example play combat_tests` passed 3/3. `git diff --check` passes.
  `cargo fmt` is unavailable in this environment (`error: no such command: fmt`). Hardware LT/RT and
  in-viewer quick-shot validation remain untested. Pre-existing modifications in
  `re6_archive/examples/play.rs` were incorporated into this feature; the unrelated user modification
  `re6_archive/src/bevy_bridge.rs` remains untouched and must not be staged.

## Hand/weapon placement and aimed-fire regression fix
- This fix leaves the hand/weapon pipeline untouched: preserve the `HAND_IK_FRAME_BONE=3` wrist
  frame, existing Track 252/253 weighted attach handling, dynamic grip solver, and socket-9 mounts.
  Action 36 now queues once on the fire-button edge (or aim edge if fire is already held), waits for
  `aim_loop`, and is consumed when requested; release cancels a pending shot. `AUTOFIRE=<seconds>`
  remains the explicit timed-repeat path.
- Added public `re6_archive::transforms::HandWeaponTransforms` on the actor. Its optional
  `right_hand`, `left_hand`, and active `weapon` values each provide world-space `position: Vec3`
  (plain X/Y/Z in centimeters) and `rotation: Quat` (x/y/z/w). The viewer publishes after transform propagation,
  so consumers read the final wrist and mounted-weapon poses without entering IK internals.
- Manual check: in the interactive viewer with `FIRE_TRACE=1`, aim, press and hold LT+RT, and
  confirm a single Action 36 start for that trigger press (then aim-loop clip 90); use
  `scripts/re6cap.sh` for headless visual captures of the resulting pose.
  with no repeated fire starts until RT is released and pressed again. Inspect `HandWeaponTransforms`
  in a system/debugger; compare wrist/weapon world poses while aiming and across stance/weapon swaps.
  Controller-based visual validation remains hardware-dependent.

## Live locomotion, turn root yaw, and pad macros
- `re6_archive/examples/play.rs` now maps live wish magnitude and sprint state through
  `locomotion_intent`; directional clip selection uses `locomotion_move_angle`, which feeds the
  corrected right-stick angle through `dash_move_angle` during sprint/dash locomotion.
- At idle-to-walk/run transitions, `turn_start_clip` chooses the native 180° clip when the 135°
  gate is crossed. `advance_with_yaw` samples bone 255 usage-3 quaternion tracks, computes a
  wrap-aware yaw delta, and applies it to actor yaw during that one-shot with the current fade
  weight; direct wish-facing is suspended during the clip to avoid snapping.
- F5 starts replacing PAD_MACROS entry 2 (Macro 3, dash/run left-front); F6 starts entry 3
  (Macro 4, forward walk). Live left-stick, face-button, trigger, mouse-button, or sprint/action
  input cancels; right-stick input is suppressed, but does not cancel, while a replacing macro
  owns the virtual pad. Mouse-look remains independent.
- Updated `PLAYER_CONTROLLER.md` and `ANIMATION_FORMAT.md` with live controls and root-yaw/macro
  behavior. Existing LMT `TrackValue::Quat` support means `model.rs` needed no change.
- Verification: `cargo check --features viewer --example play` passed; `cargo test --features
  viewer --example play` passed **22/22**, including incremental root-yaw sampling. `git diff --check`
  passed for touched files. Workspace-wide `cargo fmt` was not run. Interactive controller/visual
  validation remains outstanding.

## Sweep 11 — aim strafe, bank fallback, cover side, dash exits (resolved) [PARTIAL]
- **Aim / backward movement:** `FUN_00a5d7e0` aim strafe (table `0x176c738`: 98 fwd, 100 +90°,
  104 back, 102 −90°, mirrored swaps 100/102), sector from body-relative move dir, layer-1 weight
  = fraction/90. Root yaw only integrates aim yaw delta `+0x4ecc` (`FUN_00a45da0` from uPlIntel),
  so no 180° flip; torso yaw = root, pitch = ready XFS. Still aim: 94/96 turn or lower partner
  table `0x1768970`. Lie: `FUN_00a5d9d0` / `0x176c798`. Entry `FUN_00a49b20` (layer 2 = 91).
- **Bank fallback:** vt+0x78 `0xa45890` → vt+0x200 `0xa57490` → `FUN_00a459d0` → `FUN_00facf00`.
  Only slots 0/1 fall back; slots ≥ 2 (≥ 0x500) unchanged; missing clip ⇒ layer id 0xffff
  (fade out). Test asserts added to `upper_slot_selection_follows_native_bank_rules`.
- **Cover side [STATIC ANALYSIS ONLY — excluded]:** `FUN_00a73de0` `+0x3b70[0..2]` = weapon hand / entry hand / side request; hand gate in `0xabe360`, exit selector `FUN_00a48790`.
- **Dash exit:** `FUN_00dac880` = blend-0 straight dash (BhA 78/79, sector 2) in FSM state 0x10; viewer dash heading/phase route is wired [PARTIAL].
- Docs: ANIMATION_FORMAT.md §7.15, PLAYER_CONTROLLER.md "Sweep 11".
- Still open (aim strafe/turn and runtime `cfg` thresholds resolved in Sweep 12): the raw
  physical pad/geometry event that enters cover-side state `0x10`; whether any idx-2 caller chooses
  side 0; and the semantic meaning of `FUN_005541d0`'s per-player slot-record field. Sweep 14
  traces the state-driven idx-2 request and resolves scene caller `FUN_0048a970`; see its remaining
  event limits below.
- Verified: `cargo check --features viewer --example play` clean; `cargo test --features viewer
  --example play` 22/22 pass (in `re6_archive/`). No `cargo fmt` run.

## Sweep 12 — viewer aim strafe/turns, melee combo tree, runtime cfg (this pass) [PARTIAL]
- **Viewer aim layers (done):** `re6_archive/examples/play.rs` `aim_locomotion` (called from
  `player_move` when `aim_held && !unarmed`) drives layer 0: strafe `aim_strafe_pair`
  (`FUN_00a5d7e0`, table `0x176c738`, mirrored rows with `stance_2f21`, layer-1 weight frac/90,
  10-frame same-frame cross-fade on sector change), still 90 (phase-locked to the upper layer),
  turn-in-place 94/96 (`aim_turn_clip`, rate |yaw°/s| / cfg+0x160 = 100, looped, 0.1 s settle).
  Body yaw tracks camera yaw (≤ 600°/s); no authored root yaw → no 180° flip; upper layer is the
  existing aim action (clip 91). Leaving aim returns to idle (10-frame blend) and the gait FSM.
  New Player fields `aim_l0`, `aim_turn_idle`. Gait/stop/reselect/facing blocks are skipped
  while aiming.
- **Root blend fix:** `advance_with_yaw` now lerps layer-1 root deltas by weight (was additive →
  1.5–2× speed at row seams). Affects walk/run rows too; tests still pass.
- **Runtime cfg (done):** `DAT_017d0468` = sPlayer, cPlParam at +0x4c with compiled defaults
  (no rPlParam) ⇒ minimum active-power gate `cfg+0x154` = **0.4**, walk/run `cfg+0x64` = **0.7**; `FUN_00d9bec0` separately zeros stick power ≤**0.3**. Aim-turn
  divisor `+0x160` = 100, combo memory `+0xe4` = 1.6 s. Tooling: `/tmp/va.py` `rd(va,n)` reads
  BH6.exe sections directly (Ghidra MCP has no raw memory read); `/tmp/re6dis.py <hex> [len]`
  capstone disassembly for code without Ghidra functions (both temp — recreate if lost).
- **Melee (done):** 381 evaluator `0xabdec0` (follow-up at L2 frame ≥ 52; cancel b31 + pending
  request; motion-end bit 28), follow-ups `0xab8d90` (cancel only), back attack `0xabfc40`;
  resolver `FUN_00a6e3e0` decision tree; combo memory `0xa44cf0` from attack_ex start
  `FUN_00dcb0d0`. Upper reactions 680–685 `0xab2810` / 607 `0xab48d0` exit only at motion end;
  invuln `+0x3ab4` writers listed. Docs: PLAYER_CONTROLLER.md "Sweep 12", ANIMATION_FORMAT.md §7.16.
- **Still open:** viewer melee/combo, contextual attacks, and reaction actions 680–685 remain unimplemented; action 607's clear-context exit is wired/tested [PARTIAL]. Exact producer that sets req[381] and the action-391 no-stamina gate in requestAction remain untraced. Sweep 15 partially traced a candidate contextual attack from dying-loop action 688 to
  attack_ex 392 (variant 0xb) and back on motion end; producer/meaning of intel `+0x4a8`, the
  EX_ATTACK row-11 clip, and whether it is the zombie-counter prompt remain unknown. Aim turn
  behaviour with a mirrored stance and interactive pad feel unverified (headless only); the raw
  physical pad/geometry event entering cover-side state `0x10`, the semantic meaning of
  `FUN_005541d0`'s slot field, event-record payloads, and manager scheduling remain open. Scene
  caller `FUN_0048a970` and `cmd+0xae4` latch writer are resolved in Sweep 14.
- Verified: `cargo check --features viewer --example play` clean; `cargo test --features viewer
  --example play` **23/23** (new `aim_strafe_matches_fun_00a5d7e0`). No `cargo fmt` run.

## Animation crossfade regressions — resolved in viewer
- `re6_archive/examples/play.rs::locomotion_pose_unmirrored` now treats an upper hand with no
  attach track as inheriting the lower-layer attach for that hand. Upper A/B attach samples are
  composed over the same lower attach and blended with the same weight as their poses; an explicitly
  authored zero-weight attach still overrides the lower one. This preserves the right-hand constraint
  and socket-mounted weapon during aim/upper-layer blends.
- `Player::switch` retains all outgoing motions when a fade is interrupted (including walk/run → dash
  start), instead of dropping the already-fading source. Each source advances for both pose and root
  motion; pose weights follow the existing smoothstep blend while root weights preserve the existing
  linear blend. The sprint-start clip still begins once at frame 0, while prior momentum/root sources
  blend out continuously.
- `Player::switch_upper` likewise retains the complete outgoing upper blend, not just its current clip;
  upper pose and per-hand attach samples are composed from all sources with the lower-pose fallback and
  then crossfaded into the new action. This avoids losing an older upper clip's arm/attach contribution
  when another action interrupts an in-progress fade.
- Aim-strafe sector changes now carry normalized loop phase (including proportional pre-loop intro
  progress) into the new clip and synchronize its root cursor; same raw frame numbers across clips of
  different lengths caused phase/pose pops. Aim pitch is normalized/clamped independently of yaw.
- Regression tests cover missing/authored hand attachments, normalized aim-strafe phase including
  pre-loop handoff, independent pitch gains, and interrupted lower/upper pose/root crossfades.
  `cargo check --features viewer --example play` passed; `cargo test --features viewer --example play`
  passed **28/28**. `git diff --check` passed; no workspace-wide `cargo fmt` was run. No visual
  capture was taken in this pass.

## Player Animation Sweep 13 — earlier mitigation, superseded by the native-state correction above
- Sweep 13 retained BhB 18 across a held-Sprint zero-magnitude sample, but still used a 20% early
  handoff and allowed explicit-release aborts. The user later reported that frame-0 replay persisted;
  that mitigation was insufficient. The `LocomotionPhase` driver above now uses raw `+0x5048`
  phases to control transition eligibility and advances start states only when the one-shot finishes.
- Continuous 94/96 aim turning used to reset the one-shot cursor/root cursor directly to frame 0 at
  end-of-clip. It now replays via `Player::switch` and the 10-frame aim crossfade, preserving outgoing
  pose/root sources across the odd upper sibling seam. No zero composite upper weight was found in
  the source audit; pitch is a separate Ready-XFS overlay.
- `aim_pitch_theta` now returns no sample for nonfinite inputs or degenerate authored ranges. While
  aiming, `update_aim_pitch` holds the last valid up/down gains rather than replacing them with 0 for
  one bad/missing camera sample; valid center pitch remains neutral and non-aim fade is unchanged.
- Historical tests covered held-Sprint zero-magnitude ticks and the now-removed handoff threshold.
  On 2026-10-15, `cargo test --features viewer --example play` passed **47/47** in the debug
  profile, including raw phase-code/successor and BhA54/BhB18 one-shot completion tests. The release
  profile was not run; this viewer test does not establish native runtime parity. No Rust source was
  changed by the Sweep13/14 resweep. Workspace-wide `cargo fmt` and host-display viewer launch were
  not run.

## Player Controller / Animation Sweep 14 — cover-side state and scene macro lifecycle
- **Cover-side selector state path:** `FUN_00a45d90(int intel)` extracts `(intel+0x2a08 >> 4) & 0x3f`;
  `FUN_00dad0e0(player)` dispatches it. State `0x10` calls `FUN_00a75a20(0,1)` then
  `FUN_00a73de0(1,2)`, requesting side 1 at `player+0x3b78`. `FUN_00dc22e0` reaches the dispatch
  when its action flags `+0x10` include `0x100000`. This resolves a state-driven side request beyond
  the prior stick/edge inference. The raw physical pad/geometry event that enters state `0x10` is
  still untraced; other idx-2 callers choosing side 0 were not established.
- **Scene macro / `cmd+0xae4`:** `FUN_0048a970` data ref `0x01512934` updates only when
  `FUN_0053f980()==0`; with `FUN_005518c0()` enabled, stage counter 10–29 and scene `+0xf95==0`, it
  checks intel slots 4 and 5 for bytes `(+0x38,+0x39)==(1,2)` plus command availability from
  `FUN_00a44910`. Each qualifying command receives `FUN_00ab6b30(0,0)`, and `+0xf95` advances only
  if both qualify; stage ≥30 sets `+0xf95=10`. `FUN_00ab6b30` is the direct latch writer: valid
  `idx<13` and nonnull `0x17699ac[idx]` sets `cmd+0xae4=1`, `+0xae5=additive`, stores list pointer
  `+0xabc`, and copies the first 0x24-byte step to `+0xac0..+0xae0`. Scene call is macro 0 replacing.
- **Other scene lifecycle:** after stage counter >49, `+0xf97` gates HP-ratio/low-HP achievement
  checks (IDs `0x49`, `0x46`–`0x48`, `0x14`), and a 20-record key table at `0x0173c3a6` drives
  conditional object unregistration. Based on each primary lookup/type and four fallback keys,
  matching secondary-type objects take vtable slot `+0x160`, then `FUN_00ad3f20` wraps
  `FUN_005968b0`; this requests manager removal by encoded object key and marks object `+0xa82` bit 31.
  The independent `+0xf9a` block sets up one-time event/listener objects. Exact event-record payloads, manager-side scheduling,
  `FUN_005541d0`'s player-validity semantics, and the raw cover-side pad event remain unresolved.
- **Resweep 1 (2026-10-15):** original Sweep 13 was a viewer-side phase mitigation, not a separate
  native target. Rechecking its native Sweep 8 parent (`FUN_00a68e30`, one-shot/loop selectors,
  paired loader, reset, and completion predicate) matched the prior record; no new native finding or
  coverage change.
- **Sweep 14 resweep 1 (2026-10-15):** a raw 20×0x28-byte table read confirms all primary type
  bytes are `0x14` with keys `[0x7e,0x6e,0x6d,0x6a,0x66,0x64,0x6c,0x68,0x67,0x6f,0x71,0x73,0x72,0x82,0x76,0x79,0x78,0x77,0x88,0x74]`; fallback type `0x01` keys are dense `0x0000`–`0x002f`, padded by `(0xff,0xffff)`. `FUN_00dad0e0` has 12 direct call xrefs (seven named caller functions and five callsites with no Ghidra function boundary); only `FUN_00dc22e0` was traced to the `0x10` side-1 path. `FUN_00a73de0` has 306 call xrefs, not an individually classified caller set. Raw pad/geometry event, object names/types, and other side-0 contexts remain unresolved.
- Docs synced: `PLAYER_CONTROLLER.md` Sweep 14 and `ANIMATION_FORMAT.md` §7.17. No native/game source
  was changed. Prior verification in `re6_archive/`: `cargo check --features viewer --example play`
  passed; `cargo test --features viewer --example play` passed **30/30**. `git diff --check` passed
  for the three documentation files. Workspace-wide `cargo fmt` not run.

## Player Animation Sweep 15 — contextual attack loop and request arbitration
- **Contextual attack candidate:** `FUN_00ab3fb0` evaluates action-table index 688 (`pl_act_dying_loop`).
  Following higher-priority branches, when `FUN_00a532c0()==1`, `FUN_00a44550()==false`, and intel
  byte `+0x4a8` is nonzero, it passes flag `0x4000000` to `FUN_00a6e3e0`; that resolver clears the
  saved target and requests action 392 (`pl_act_attack_ex`, tflags `0xb`). Its evaluator
  `FUN_00ab4480` waits for `+0x4e68` bit 28, then `FUN_00a49630` requests action 688. Confirmed
  static sequence: **688 → 392 → 688**, with the return motion-end-gated. It may implement a
  contextual counter, but prompt/source semantics and EX_ATTACK row-11 clip are not established.
- **Ordinary melee request arbitration:** shared player-input evaluator `FUN_00ab5a30` (used by
  wait/walk and other action evaluators) consumes `intel+0x601` (request index 381) through the melee
  resolver only after earlier-priority requests and under its `currentAction != 0x25` condition.
  This is not proof that active reload blocks all melee globally; action 37 has its own evaluator.
  The producer of `req[381]` remains unresolved.
- **Collateral:** dying-loop bytes `+0x735/+0x736` dispatch through `FUN_00a49090` /
  `FUN_00a49110` to posture/movement actions (indices 428–432, 460–465, 689–690); exact source
  meanings are unresolved.
- Docs updated: `PLAYER_CONTROLLER.md` Sweep 12 follow-up and `ANIMATION_FORMAT.md` §7.18. No game
  or viewer source changed. Ghidra evidence is static/decompiler-level; no animation clip or live
  contextual prompt was verified in-game.

## Player Animation Sweep 16 — request producer and stamina/context gates [STATIC ANALYSIS ONLY]
- **Request 381 producer confirmed:** In `FUN_00ac1c00`, the no-Aim branch from `0x00ac4f80` reaches
  `0x00ac5ad9`, which tests logical Fire `Trg & 0x800`. Action 381 (`0x17d`) parameter flags then
  apply the `FUN_00a447b0` bit-`0x10` bypass or compare `FUN_00a44780(381)` against player vtable
  `+0x1f0`; allowed requests write `cmd+0x181` at `0x00ac5b11`, i.e. `req[381]` / `uPlIntel+0x601`.
  The physical button is upstream/remappable; native game logic receives the logical Fire edge.
  `FUN_00ab5a30` dispatches req[381] to `FUN_00a6e3e0` only after earlier requests and when current
  action `player+0xf58 != 0x25` (37/reload). This is not a global reload prohibition.
- **Action 391 generic gate:** action-table index 391 (`0x187`, `pl_act_attack_ex`, evaluator
  `FUN_00ab8d90`) has parameter flags `0xA`. `FUN_00a45ef0` has no special 391/current-action
  branch: if player vtable `+0xe8` enables its stamina comparison, it denies when vtable `+0x1f0`
  returns less than low-nibble threshold 10; when accepted, absent flag `0x20`, it calls vtable
  `+0x1ec(10)` before `FUN_00d02c80`. If `+0xe8` returns zero, comparison is skipped but the charge
  and manager call still occur. `FUN_00d02c80` independently rejects invalid/reserved IDs, out-of-
  range IDs, or manager `+0x24 >` last forwarded argument; `+0x28==1` ends/swaps current action.
  Since charging precedes this manager gate, a rejected manager request can follow a charge; no
  refund appears in `FUN_00a45ef0` (possible handling elsewhere unverified).
  With existing stamina scale (usable max 7 segments), the 10-unit threshold cannot pass under a
  normal enabled check. Therefore the prior “391 no-stamina” label does not establish an ordinary
  zero-stamina `requestAction(391)` route; producer/override semantics remain open. The low nibble
  is used as both the request-gate comparison value and requestAction stamina threshold; do not
  describe it solely as a separate “priority” without qualification.
- **+0x4a8 producer candidate, not closed:** dying-loop `FUN_00ab3fb0` uses nonzero
  `uPlIntel+0x4a8` after its other predicates to request attack_ex 392 (variant `0xb`), returning to
  688 on motion end. `FUN_00736490`, called by `FUN_00737810` case 0, writes a receiver's byte
  `+0x4a8`, increments `+0x4a4`, can clear via a slot-10 virtual predicate, and performs candidate
  selection using linked object `+0x54` squared-distance checks against positions from
  `FUN_007362d0()`. This looks event/target-proximity related but receiver identity is not proven to
  match `uPlIntel`; no enemy-only, QTE, or hit-reaction semantics are established. Do not promote
  this to a confirmed producer or zombie-counter explanation.
- **Sweep16 doc sync:** details recorded in `PLAYER_CONTROLLER.md` Sweep 16 and
  `ANIMATION_FORMAT.md` §7.19. No source edits or live animation tests. Remaining: identify the
  concrete `+0xe8` override and actual action391 caller, prove/disprove the `FUN_00736490` receiver
  match for `uPlIntel+0x4a8`, then verify any clip/prompt interpretation. Ghidra conclusions are
  static and `git diff --check` remains to be rerun after this documentation update.

## Player Animation Sweep 17 — 391 producer, `+0x4a8` identity, reload filtering [STATIC ANALYSIS ONLY]
- **391 resolved (Sweep 16 corrected):** `0xA` was the action-table tflags/variant column, not
  `cPlActParam` cost. Static init `0x014beab0` stores flags 0 for 391 (`0x014bfef2`, source global
  `[0x0180b9f8]` never written → 0); also 0 for 37/381/392/393/688. Flags 0 ⇒ `FUN_00a45ef0`
  threshold 0 always passes (vt+0x1f0 `0x00acaa20` never negative) and vt+0x1ec `0x00ace4c0(0)` does
  not charge. Producer `FUN_00a57d90`: exhausted (`+0x2a08` bit3) → requestAction 391 (or 373 for a
  specific descriptor kind), first step of melee resolver `FUN_00a6e3e0`.
- **`+0x4a8` resolved:** request bytes live at `uPlIntel+0x484+id` (`cmd+4+id`, cmd=`uPlIntel+0x480`)
  ⇒ `+0x4a8` = req[36] `pl_act_weapon_fire`, written by `FUN_00ac1c00` at `0x00ac5a50` (Aim+Fire
  held) and `0x00ac5c09` (`player+0x4e68` bit4 + Fire held). Dying loop 688 → 392 = downed shooting.
  `FUN_00736490` rejected: caller `FUN_00737810` is in a `uEm4200Intel` vtable (`0x01545940`, DTI
  registrar `0x0145ea60`, name at `0x01545968`) — enemy AI.
- **Reload guards:** `FUN_00ab5a30` `0x00ab5fc5 cmp cur,0x25; je 0x00ab6251` skips req 21/50/52/53/
  33/56/4/37/2 during reload but jumps directly to req[381] melee (`+0x601`), then 483, 42. Sweep 16's
  “381 only when current≠37” was inverted: melee cancels reload. Reload evaluator `FUN_00ab8250`
  also handles 38/42 (when `+0x4e68` bit2), 421/422, and bit28 exits; fire req[36] ignored.
- **Docs:** PLAYER_CONTROLLER.md Sweep 17 (+ stamina paragraph corrected), ANIMATION_FORMAT.md §7.20.
  Open: semantics of `player+0x4e68` bits 2/4/28, `FUN_00a532c0`/`FUN_00a44550` dying predicates,
  live verification. No source edits.

## Player Animation Sweep 18 — `+0x4e68` bits 2/4/28, dying predicates [STATIC ANALYSIS ONLY]
- **Method:** classified all 670 `FUN_00a45ec0` setter sites by mask → class via DTI registrar →
  factory vtable (slot 6 init, 7 update, 8 forced finish). Helper scripts were ad-hoc in /tmp.
- **Bit2 (0x4) = weapon raised:** set by ready/fire/quick-shot/change/tablet/lying-ready inits. Reload
  init `0x00dc1af0` copies it from the previous action (read at `0x00dc1b04` before the vt+0x1cc
  reset, re-set at `0x00dc1ca4`). Only direct clear `0x00dbf979` (motion_ex, weapon kind 0x120).
- **Bit4 (0x10) = low/downed posture:** set in dying_loop init `0x00dcfac0`, lying/creeping/
  damage/die inits, etc. Enables `FUN_00ac1c00` fire-without-aim (`0x00ac5c09`) → closes the
  688 → req[36] → 392 chain.
- **Bit28 (0x10000000) = action finished:** 107/171 sites in update slot; 69 gated by
  `FUN_00fa8180` motion end. Reload update `0x00dc1cf0`: no weapon → immediate; else layer-4 end +
  1.0 counter − Δ×6 → set at `0x00dc2205`. Slot 8 `FUN_00da5aa0` loops update until bit28.
- **`FUN_00a532c0`:** 0 dead/vehicle/no-damage; 3 if HP ≥ 2; HP==1 → 1 (bit15 clear) / 2 (bit15).
  **`FUN_00a44550`:** bleed-out timer `+0x3aac == 0`; set on dying entry `FUN_00a6c2e0` from
  `FUN_00555050` (5/7/10 or global `+0xd0`), ticked by `FUN_00ace590` (corrected in Sweep 19) unless `+0x4e6c` bit10.
- **Docs:** PLAYER_CONTROLLER.md Sweep 18, ANIMATION_FORMAT.md §7.21. Open: `+0x2a08` bit15 meaning
  (likely grabbed), `+0x3aac` units, live verification. No source edits.

## Player Animation Sweep 19 — critical bit15, timer units, dying exits [PARTIAL]
- **`+0x2a08` bit15 = critical/revived-at-1-HP** (not grab/QTE). Set only via revive `FUN_00a63340`
  → `FUN_00a52f40` → `FUN_005915e0`/`FUN_00a44710(1)` (starts effect 0x230). Cleared on enter-dying,
  heal above 1 HP (`FUN_00a63ae0`), treat, death selectors, reset. Drives slow HP regen
  (`FUN_00a53480`). Enemy writers of bit15 touch their own objects.
- **Δ = seconds**: `FUN_00511950` Δ = `+0x70`(60 Hz frames from QPC × speed) / 60.0. Bleed-out timer
  = 5/7/10 s. Decrementer is `FUN_00ace590` (Sweep 18 said `FUN_00ace4c0` — wrong).
- **Timer 0 → self-revive** (`0xace81f–0xace86c`, local players only `+0x4e90 != 2`), not death.
  Damage flag-8 sets timer −1 → no self-revive.
- **Exits:** 392 done → 688 (`FUN_00ab4480`). 688 order: req[59] → req[34] → (not dying-with-timer →
  get-up 446–449 or 458/481) → req[36] → 392 → 690/689. Death only from damage reaction (693/601/695/696).
- **Docs:** PLAYER_CONTROLLER.md Sweep 19 (+ Sweep 18 text corrected), ANIMATION_FORMAT.md §7.22.
- **Viewer status:** bleed-out/critical countdown is modeled in `tick_combat_state`; dying/crawl/turn routes 688–691 are wired with explicit request snapshots. Timer cadence, event production, get-up variants, and life-state gates remain approximate [PARTIAL].
- **Open:** gameplay semantics of `+0x4f68` and source words `+0x2e28`/`+0x2e40`/`+0x2e48`; exact runtime-instance alias between sync and recovery table paths; stage ids in `FUN_00a5ad60`, effect 0x230 asset, live verification. The high-byte bit25/bit26 selector into `+0x301c` is now mapped.

## Solved: aim / sprint transition T-pose (Helena literal T-pose, Leon pose pop)
- **Symptom:** sprint/run/strafe → aim dropped the upper body to bind (T-pose) for ~10–20 frames
  (Helena: exact bind, Leon: partially masked by his own bind-ish arms → "pop").
- **Root cause (viewer, not FSM/combat):** the aim strafe/turn clips in bank A **94, 96, 98, 100,
  102, 104 have only the even (lower) block — no odd upper sibling** (probe
  `examples/probe_aim_pairs.rs`; tracks bones 255,0,15,16,18–20,22,23). Bank B: 91/95/99 upper
  only, 100/102/104 lower only. 90 has 91; sprint 18/19, 40/41, BhA 78/79 have both halves.
  Sequence (action manager runs before `player_move`): aim_begin takes layer 2 (upper A88 → A90,
  20-frame fade) while `self.upper == None`, so `switch_upper` pushed `FadingUpper{motion: None}`
  = "live layer-0 pair pose". Then `aim_locomotion` switched layer 0 from 78 (sprint) to 98 (aim
  strafe, no upper half, 10-frame fade). The None source re-derived from the *new* layer 0, whose
  upper body is untracked → bind. The 88→90 interrupt then froze it as `(None, 0.718)` in
  `upper_prev`. Trace (Helena, `POSE_TRACE=1`): mean upper-joint (LMT 1..14) deviation from bind
  31.6° sprint → **12.6° at L0 98 f9 with base dev 0.0** → 38.6° steady aim.
- **Native basis:** `set_paired_body_motion` `0x00a458e0` = (L0 N, L2 N+1); a later layer-0-only
  request (aim strafe, §7.15) leaves layer 2 alone, and a layer-2 takeover blends out the N+1 clip
  that was playing — it does not re-derive it from whatever layer 0 becomes.
- **Fix (`re6_archive/examples/play.rs`):** `FadingUpper.pair: Option<Playing>` — when layer 2 is
  taken over while the pair was live, `switch_upper` snapshots `self.cur` (via
  `interrupted_upper_sources(.., pair, ..)`); that source keeps sampling the captured motion's odd
  sibling (`pair_upper_over`, mirror-aware) and advances at its own rate × locomotion scale until
  the fade ends. No character-specific code.
- **Verification:** `POSE_TRACE` scenarios, both chars (WEAPONS=1012): sprint→aim, strafe R/L +
  aim, run→aim, idle aim. Helena min final dev 27.1°/max per-frame drop 1.6°; Leon 27.4°/1.6°;
  strafe aim min 38.4°/38.9° with base dev 0.0 (overlay fully covers). No collapse in any scenario.
  Capture `/tmp/h_sprint_aim2.png` f150: Helena aiming while strafing.
- **Debug aids:** `POSE_TRACE=1` (per-frame `pose_trace l0 .. | upper .. src [(motion, pair, w)] |
  dev base X final Y`), `AUTOAIM_AT=<s>[-<s>]` scripted aim press/release.

## Solved (round 2): aim while walking → T-pose (Helena) / open arms (Leon) — Ghidra ground truth
User report: Helena aiming + walking forward = literal T-pose with broken fingers; Leon sometimes
open arms. The heuristic approach was halted and replaced by a Ghidra sweep; everything below is
mapped 1:1 from BH6.exe.
- **Helena cause 1 (data lookup):** default loadout 1011 Picador (`src/equipment.rs`
  `("pl0100","HelenaUsa",&[1011,1022])`). The uWp1011 archive ships the *family* bank
  `soft/chara/wp/wp1010/motsoft/wp1010AcA.lmt`, so `action_bank_path` missed it → no weapon action
  bank → `firearm` false → ready never requested, but the old `aim_move = aim_held && !unarmed`
  still drove aim strafe (L0 98, no upper half) with layer 2 empty → bind pose (fingers keep the
  grip curl = "broken fingers"). Fix: `action_bank_path` tries `wp{id}AcA.lmt`, then scans
  `soft/chara/wp/*/motsoft/<dir>AcA.lmt` (sorted).
- **Leon cause (non-native gates):** the viewer rejected the ready request while a start/stop
  motion was < 0.2 / < 0.5 progressed, yet aim strafe already took layer 0 → upper fell to ~12.6°.
  Native common locomotion evaluator `FUN_00ab5a30` requests ready (`FUN_00a59740` → action 33) on
  `req[0x21] && !(+0x4e68 bit2) && !FUN_00a443e0()` with **no motion-progress gate**.
- **Native aim entry (all offsets BH6.exe):**
  - Ready begin 33 init `FUN_00dc0c40` (vtable slot `0x016b3048`): vt+0x1cc `FUN_00a75530` reset
    (zeroes `+0x4e68/6c/70` → FSM bit3 off), `FUN_00a45ec0(4)` bit2; variant `+0x1c` = 1 if
    wrap(target yaw `+0x4ec0` − yaw)·57.2958 ≥ `cfg+0x94` (−45°, sign flipped when mirrored
    `+0x2f21`) — a turn-direction choice, **not** alternation; snaps yaw `FUN_00fa7f00(+0x4ec0)`.
  - `pl_weapon_ready_begin_update` `0x00dc0e20` phase 0: mirrored → variant ^= 1; variant 0 →
    vt+0x78(2, 0x59, cfg+0x50=10, 0, 1.0, 4) + vt+0x78(0, 0x58, `_DAT_0150dbac`=5, 0, 1.0, 4);
    variant 1 → 0x57 / 0x56. So **during 33 legs play the ready-begin lower half (88/86), not aim
    strafe** (FSM off). Kind 0x2000000: `set_paired_body_motion(0x1c8)`.
  - Evaluator 33 `0x00abd1d0`: layer-2 frame `+0x67c` ≥ `DAT_01514e50` (16.0) && `+0x4e78` bit14
    (set at `0xac82a4` when any of req[4,8,9,0xa,0x15,0x21,0x25,0x26,0x38]; held aim keeps
    req[0x21]) → `FUN_00a47a50` → 34; else bit28 (motion end) → 34; aim released → 35.
  - Ready loop 34 init `FUN_00dc1340` (slot `0x016b2628`): vt+0x1cc(1), bit6, `+0x4aa0`=1,
    non-0x1000000: **bit3 FSM on** + `FUN_00a49af0(0x14)`; bit2. Update `0x00dc1510` phase 0:
    layer 2 = 0x5b (91), blend cfg+0x50 (10; `DAT_0150c568` after 0x27, `DAT_015105c0`=30 for
    0x1a4–0x1a6). FSM `FUN_00a68e30` (runs only with bit3) → aim posture `FUN_00a49b20` / strafe
    `FUN_00a5d7e0` (layers 0/1 only, table `0x176c738`, never touches layer 2).
  - Fire init `0x00dd5380` (no Ghidra function; slot `0x016b30a0`): category 0, kind ≠ 0x10b →
    vt+0x1cc(1), bit6, bit3; then bit2.
  - Bank A vs B with no upper tracks: native never evaluates the strafe clips' upper half — layer 2
    always holds 89/87 (33) or 91 (34) while 94–104 run; strafe exists only with bit3 (34+).
- **Viewer implementation (`re6_archive/examples/play.rs`):** `ACTION_FSM_ON` (bit3, initial on);
  aim_begin start: set bit2, clear bit3, yaw snapped to camera, variant by `ready_begin_variant`
  (±45° rule, mirror xor), L2 = 89/87 (blend 10), L0 = paired lower 88/86 (blend 5); after L2
  frame ≥ 16 (`READY_BEGIN_EXIT_FRAME`) the manager starts aim_loop: L2 = 91 (blend 10), bit3 on;
  other action starts set bit3. `player_move`: aim strafe only when bit2 && bit3; bit2 && !bit3
  locks gait/locomotion/yaw (action owns L0). Removed `ready_alt` toggle and the start/stop-motion
  aim gates.
- **Verification (POSE_TRACE, `/tmp/allscen.sh`, chars 1 and 0, default loadouts):** sprint→aim,
  walk fwd aim, early aim at 0.2 s (start motion), strafe R/L, backward walk, WEAPONS=1012, idle.
  Min final upper dev 26.7° (sprint, during 78→86 fade), all others ≥ 32.9°; max per-frame drop
  1.8°. 33→34 handoff: L0 86→98 and L2 87→91 cross-fade with final dev constant ~38.7°.
  Capture `/tmp/scen_fwd_1.png`: Helena walking + aiming Picador, action 34, `+0x4e68`=0xc.


### Player Animation Sweep 20: toe IK root cause + slide state machine **[C] [PARTIAL]**
Full details: ANIMATION_FORMAT.md §7.23/§7.24, PLAYER_CONTROLLER.md "Sweep 20".
- Viewer status: [PARTIAL] slide 411/415/418 and prone-entry paths are wired; native event/request windows remain approximations. Toe IK and cover/context exits remain static-only/out of scope.
- **Toe bend fixed.** Native legs are `uCnsLimbIK` mType 0x1d, `mEffBaseNo` 0xff (model space).
  `FUN_00642e60`: toe u0 = toe **model-space** rotation; ankle track rotation is **relative to the
  toe** (reversed foot hierarchy); ankle pos = toe target − ankleWorld·toeOffset. Viewer used toe u0
  as parent-local → 45–49° mean / 120° peak flex. `bevy_bridge.rs::solve_leg_ik` rewritten; test
  `sprint_toe_does_not_overflex` (now mean ~4°, max 43°/38° at push-off). 81 pass, 1 ignored.
- **`is_action_bit_set(p, bit, coll, layer)` = LMT clip event bit** on motion layer `layer`
  (`model+0x3b0+layer*0x140+0x110`), not an input bit. Corrected in ANIMATION_FORMAT.md.
- **Slide:** sprint (action 8) + dash button + stick → 411; aim + dash button: fwd 411, back 420,
  sides 421/422 dives. Cost 1 deferred segment. Clip 200 events: bit31 [30,60) exit window, bit30 fire,
  bit28 impact. Exits: bit31 + dash held → 418 → dash 8 (stick released → 7); bit31 → 449 gets_up;
  clip end → prone (aim 427 / 449 / 458); cover → 452. Steering ±60°/s.
- Open: toe u0 without u1 track (still parent-local); slide clip root motion vs speed; `+0x5044`,
  `+0x4e80` bit8/10 meaning; input manager `0x17c1384` word (likely PC dodge key).

## Slide 411 in the viewer (action layer + body motions) **[C / viewer]**
Native hooks (BH6.exe): request `FUN_00ac1c00` (req[411] @0xac5950: stick ≥ cfg+0x154=0.4 &&
On(+0x88c)&0x4000 && action 8; aim-held angle split 411/420/421/422, gated by `+0x4e68` bit12/13,
`+0x4e80` bit8/10, `+0x4e84` bit9) → dash evaluator 0xab0e30 (not a Ghidra function; req[27] first,
then req[411] → entry `FUN_00a5ae90`). Action vtables (slot6 init / slot7 update), found via DTI
newInstance: 411 `0x16b2880` (init 0xdc9fc0, update 0xdca2a0: paired body 200 blend cfg+0x50,
flag 0x20 → 190 blend 20, bit28 impact, steering `FUN_00dbd490`, bit30 → `+0x4e68` bit29);
418 `0x16b373c` (init 0xdca5c0 sets 0x800000, update 0xda7fc0: body 208); 427 `0x16b37c0`
(init 0xdcab00, update 0xda8210: body 165/164 blend 10, 20 after 0x249/0x24a/0x252/0x253/0x2ae);
449 `0x16b3844` (init 0xdcada0, update 0xdb7ca0: body 198 blend 20). Evaluators: 411 `FUN_00abf930`,
finished → `FUN_00ab6650`; 418 `FUN_00ab3390`; 427 `FUN_00ac19c0` (aim released → gets-up family
`FUN_00a5ae10`: 446/447/448/449 by hp<2 and `+0x4e78` bit2; cannot stand → 458).
Constants: DAT_0154a67c 20.0, DAT_0150c568 10.0, DAT_015105c0 30.0.

Viewer (`re6_archive/examples/play.rs`, `src/combat.rs`):
- `ActionAnimation::BodyMotion { clip, blend_frames }` = `set_paired_body_motion`: BhA even clip
  (lower + root) with its odd upper sibling on L0, L2 blended out (`start_body_motion`). Roles
  `slide` 411 (200/10), `slide_stand` 418 (208/10), `prone_ready` 427 (164 loop/10), `gets_up` 449
  (198/20); priority 60, `InterruptPolicy::Never`.
- Input: **Aim held while sprinting** (gait Sprint + dash held, stick ≥ 0.4, within ±45° of facing,
  not `ACTION_EVADE_BLOCKED`/LOW_POSTURE) → req 411 (`slide_entry`, in `combat_input` before aim
  begin). The native dash-held-only path (req[411] from On&0x4000 alone) is not bound because
  On vs Trg semantics are unresolved and it would fire on every sprint frame.
- `Player::body_action` drives `action_manager`'s body block: deferred stamina 100 at 0.30 s
  (`ACTION_STAMINA_CHARGED` = bit21), MOTION_END on clip end, `body_action_step` evaluator
  (411: frames 30–60 && !aim → dash ? 418 : 449; end → aim ? 427 : 449. 418: frames 33–64 &&
  stick released → idle [run stop 7 approx], end → sprint/run/idle. 427: aim released → 449.
  449 end → walk (action4). All other requests are dropped while a body action is live. `player_move` locks
  L0 (no gait FSM/facing/aim strafe), applies clip root motion, steers 411 by `slide_steer_step`.
  Sprint stamina drain is paused during body actions.
- Deviations: native 411 init sets `+0x4e68` bit2|0x10 — viewer clears bit2; bit4 is set only on
  entering 427 and is shared with its existing downed/dying low-posture gate/camera. Not modelled:
  412/413/415/416/417/420–422/452/474, native 427 aim/fire motion selection, aim-yaw steering
  (`+0x4ecc`), LMT event-bit parsing (windows are frame constants).
- Tests: `slide_family_binds_paired_body_motions`, `slide_entry_needs_dash_forward_stick_and_clear_gates`,
  `slide_evaluator_exits_follow_native_windows`, `slide_steering_is_rate_limited_and_ignores_reverse_stick`,
  `slide_clips_resolve_with_upper_pairs_for_leon_and_helena` (asset-backed). 38 example / 52 lib pass.
- Runtime check (`FIXED_DT=1 AUTOMOVE=0,1 AUTOSPRINT=1 TRACE=1 AUTOAIM_AT=…`, CHAR_ID 0/1,
  `SHOT_CAM=260,90,60,0,50,40`): AIM 1.5 → 18→78→200→427 (164), stamina −100; AIM 1.5–2.1 → 200→208→78;
  AIM 1.5–2.9 → 200→198→18→78. Leon and Helena poses clean (no T-pose). Open: follow camera keeps
  standing height during the slide.

### Player Animation Sweep 21: traversal event exits + vault follow-up routing **[C] [STATIC ANALYSIS ONLY]**
Full details: `ANIMATION_FORMAT.md` §7.26, `PLAYER_CONTROLLER.md` Sweep 21; action table cross-reference
in `ACTION_TABLE.md`.
- Basic traversal 62/63/65/69/83 uses layer-0/coll-0 event 31 for a conditional early exit to action 1
  (`walk_to_wait`) only when `player+0x4e78` bit14 is set; bit28 is the fallback finish.
- Traversal follow-ups 70–73/76 use event31 + `req[1]==0` to request 7 (`run_stop`); at bit28 `req[2]`
  selects 8 (`dash`) or 4 (`walk`).
- Dash-to-getting-over 77/78 waits for bit28, then state-selects 178 (`getting_over_to_cover`) or 179/180
  (`getting_over_to_dash`, tflags `0x80000`/0). Sweep 28 resolved their evaluator asymmetry: 179 finishes to walk 4 only; 180 can event31-interrupt to run_stop 7, then selects dash 8 vs walk 4 on completion from req[2]. Clip IDs and exact event frames remain unknown; findings are static Ghidra control-flow only.

## Targeted slide-camera / sprint-start sweep
- Action 415 is requested from 411 on layer-0/coll-0 event 31 (BhA clip 200, frames 30–60; `FUN_00abf930`); its init `FUN_00dca570` sets low-posture/weapon-state bits but does not write actor or camera yaw. The 415 branch in `FUN_00a5ae90` returns before its ordinary `FUN_00fa7f00` yaw setter; no 415-specific camera flip was found.
- `FUN_0062c840` is the native follow-camera update: it follows the actor pose and camera orientation, uses `+0x4e68` bit2 / player `+0x4edc` for the vertical blend, and suppresses `DAT_015163bc` when low-posture bit4 is set. `FUN_00cc6d30` supplies the camera/action profile parameters; it has no 415 branch. `FUN_00a54170` supplies current camera yaw to movement/evade heading calculations. Native code therefore keeps follow pose and low-posture offsets contextual, but this sweep did not find a discrete Action 415 yaw snap.
- Viewer implementation in `re6_archive/examples/play.rs`: Action 415 accumulates authored root-yaw change and turns `FollowCam.yaw` throughout the action at a rate-limited 4.0 rad/s (using seconds, not animation frames), then continues smoothly until aligned. This keeps the camera moving without masking the whole spin or snapping; aim-relative orientation is restored and pitch stays independent. Native Ghidra shows no Action415 camera-yaw write. `re6_archive/src/combat.rs::is_low_posture_action` already classifies 411/415 as low posture.
- Follow-up root-motion fix: decoded `pl0000BhB.lmt` clip 44 (78 frames) travels +506.9 cm Z while its quick 180° spin completes by frame 30. Rotating each translation delta by evolving actor yaw nearly cancels/curves the authored path; 415 now transforms translation by its entry yaw. The clip itself is the native quick-turn animation; Ghidra found no separate action inserted between 411 and 415.
- Sprint clue **not confirmed; stop sprint implementation**. `FUN_00a68e30` uses the same `+0x4e68` bit3 locomotion-FSM enable and `+0x5048` phase gates regardless of exhaustion; state0 + action8 maps to intent `0x10` and phase `0xf`, whose held-sprint branch re-evaluates mode `0x11`. Completion/exit uses `FUN_004738f0(0)` → `FUN_00fa8170` layer-0 motion-state byte `+6` bit2; no exhaustion-only event/latch gate was found; `FUN_00ab5a30` is the separate action-request dispatcher, not the sprint locomotion-phase evaluator.
- Exhausted animation fix: `FUN_00a57d90` requests action391 (or 373 for one descriptor); evaluator `FUN_00ab8d90` reads L0 event31 / `+0x4e78` bit14 or `+0x4e68` bit28, and `FUN_00a47840` exits to action1. `AcA` raw blocks80/81 are paired 171-frame one-shots: block80 has root/leg tracks, block81 torso/arm tracks. Viewer now pairs motion0x550, owns the body through completion, and fades the action upper overlay before locomotion resumes, fixing the paralyzed/stale Action391 pose. `+0x2a08` bit3 still selects the native InA tired upper locomotion bank, so its hand posture while exhausted is intentional.
- Exhaustion bit `+0x2a08` bit3 affects run-bank/rate selection, not sprint-start eligibility.

## Player animation sweep 23 (BH6.exe, Ghidra) [PARTIAL]
- **Discovery 1 — low-posture equipment/fire completion gate:** actions 435–438 share evaluator `FUN_00ab3320` (callback table `0x01769db8`, entries `0x0176a484`–`0x0176a490`). On motion-finished bit 28 (`player+0x4e68`), bit 5 routes to action 456 (`pl_act_motion_ex`) via `FUN_00a49020`; bit 5 clear routes via `FUN_00a49050` to prone-ready action 427. While unfinished, it maintains pose/aim with `FUN_00a45da0` / `FUN_00a57ae0`. Bit-5 semantics unresolved.
- **Discovery 2 — prone-to-cover resolves cover side on exit:** actions 450–453 share `FUN_00ab3410` at callback entries `0x0176a4c0`–`0x0176a4cc`. At bit 28 it sanitizes `player+0x4e88` through `FUN_00a45d60` (values ≥8 become 0) and calls `FUN_00a48730`: selector bit 2 chooses action 87 (`pl_act_cover_wall_loop`, tflags 0x4); clear chooses action 129 (tflags 0x8). The helper's 0x40 selector branch cannot be reached through this sanitizer; exact selector semantics are unknown.
- **Collateral — prone turn exit [IMPLEMENTED]:** actions 461–465 use `FUN_00ab3af0` (callback entries `0x0176a4ec`–`0x0176a4fc`). On bit 28, current action 462/463 calls `FUN_00a49090` with the sanitized `player+0x4e88` selector; because it is 0–7, helper tests `0x4000000`/`0x20` fail and it refreshes pose then requests action 428 (`pl_act_lying_down_weapon_ready_move`). Other variants route to action 456. The tested viewer helper wires these fixed destinations; StateOnly timing/visuals remain [PARTIAL]. See `ANIMATION_FORMAT.md` §7.29 and `PLAYER_CONTROLLER.md` Sweep 23.
- **Follow-up — entry/context state words (Ghidra sweep 24):** `FUN_00a75530` clears `player+0x4e68/+0x4e6c/+0x4e70` at action init; slide 411 and turn 415 init set `+0x4e68` bits 4 and 2. Motion-finished evaluator `FUN_00da4650` later sets bit 28 once when `FUN_00fa8180()` is true. Cover/prone exits read fixed `ECX+0x4e88`, sanitize to 0–7, then branch on the selector; no `+0x4e88` write was found in inspected paths. Do not infer selector meaning/environmental provenance. Detailed branch map, machine instruction, and unresolved boundary: `PLAYER_CONTROLLER.md` Sweep 24 and `ANIMATION_FORMAT.md` §7.30.

## Player animation sweep 25 (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — stage-specific cover-ready exit:** actions 172/261 share `FUN_00abf570` (callback slots `0x0176a068/0x0176a1cc`). Releasing Aim routes through `FUN_00a47ae0`: stage-table value `0x226` requests action496; value `0x227` tests signed `player+0x4e84` and requests 35 or 504; all other values request35. Branch504 also calls `FUN_00ab6d30`, clearing player fields `+0x830..+0x850` (selected dwords) and writing `DAT_0180ba00` to `+0x85c`. Meanings are unresolved.
- **Discovery 2 — cover-loop dive arbitration:** req420/421/422 at `uPlIntel+0x628/+0x629/+0x62a` route through `FUN_00ab6360` before Fire36 → weapon-change38 → req41 → reload37 → req56; pose/aim is refreshed only if no request transitions. For request420, sampled mask `0x48` chooses `FUN_00a48ca0` → action131 (`pl_act_cover_wall_end_to_ready`), otherwise `FUN_00a48d80` flag `0x2` normally requests420 (`FUN_004805e0` result `0x119/0x11a` selects 270/268); requests421/422 use `FUN_00a48d80` flags `0x4/0x8`. Full offsets and boundaries: `PLAYER_CONTROLLER.md` Sweep25 / `ANIMATION_FORMAT.md` §7.31; action rows in `ACTION_TABLE.md`.
- **Post-boundary update (2026-10-15):** the initial Sweep25/26 pass had no Ghidra function symbol at `0x00abf710` and used raw disassembly. The user subsequently created the boundary in Ghidra Script Manager; the loaded `BH6.exe` now decompiles `FUN_00abf710` as `void __thiscall FUN_00abf710(int param_1,int param_2);`, with DATA xrefs for rows419–422 at `0x0176a444/0x0176a448/0x0176a44c/0x0176a450`. It shares the event31/clear-req[34]/`FUN_00a4a9e0(1)`→`FUN_00a5ae10` recovery route with `FUN_00ab2f70` (rows430–432); see `PLAYER_CONTROLLER.md` Sweep25. No clip/input semantics or same-runtime-instance alias is inferred.

## Player animation sweep 27 — get-up evaluator interrupts and completion routing [PARTIAL]
- `FUN_00ab92a0` serves actions 446/448 (callback slots `0x0176a4b0/0x0176a4b8`); `FUN_00ab9360` serves 447/449 (`0x0176a4b4/0x0176a4bc`), table base `0x01769db8`.
- New native control-flow findings: 446/448 first test `player+0x4e68` bit29 AND `player+0x4e78` bit2 and may re-run `FUN_00a5ae10` selection; all four can exit on L0/coll-0 event31 plus `+0x4e78` bit14 to action1 before completion bit28. At completion, 446/448 request action0 (wait), while 447/449 request action4 (walk). Bit meanings/event frames and get-up clip identities remain unknown.
- Viewer status: [PARTIAL]. `re6_archive/src/combat.rs` and `re6_archive/examples/play.rs` wire/test HP+bit2 reselection, event31+bit14→1, and completion 446/448→0, 447/449→4. Actions446–448 use StateOnly placeholders and `PL_4E78`/`PL_4C0` are startup snapshots, not live native producers. See `PLAYER_CONTROLLER.md` Sweep27 and `ANIMATION_FORMAT.md` §7.33; `ACTION_TABLE.md` has callback slots.
- **Bit2 producer sweep (2026-10-16):** `FUN_00d985a0(int param_1,byte param_2)` sets actor `+0x4e78` bits 0–3 from `param_2`’s low nibble; bit2 follows `param_2 & 4`. Callers `FUN_00d99390`/`FUN_00d99450` decode that byte from update packets; `FUN_00d99850` receives it through `FUN_0051c290`, whose handler excludes the local player slot. `FUN_00d98100` directly copies a serialized byte for action IDs `0x2c1`–`0x2cb`, paired with serializer `FUN_00d98090`. A local per-slot propagation path also exists: `FUN_00aa5cd0` → `FUN_00ab7420` → `FUN_00d98620`; the nearby table string `mPartnerAI` is suggestive, not a confirmed field-name mapping. `FUN_00aa5820` resets the word or ORs `0x10040`, never bit2. No ordinary slide/damage action was found setting bit2; it appears to be a per-player/replicated mode byte, but exact local trigger remains unknown. Healthy bit2-clear action446 is verified; bit2-set action447 remains unobserved. The GDB probe logs `FUN_00d985a0` transitions where `param_2 & 4` and target bit2 is clear, recording caller return PC, target action, and before/after flags. Latest run `/tmp/re6-recovery-gate-20261016-071111.jsonl` recorded one normal action427 slide/get-up: HP900, `+0x4e78=0`, native AL=1, action446; no `getup_bit2_setter_transition` was logged. Thus the tested local slide/get-up path kept bit2 clear. No damage was taken.
- **Bit2 resolved (markdown cross-check, 2026-10-16):** the local producer is the input builder `FUN_00ac1c00` (PLAYER_CONTROLLER.md “Left/right stick → `+0x4e78`”): each frame `|= 2` at StickPowL ≥ `cfg+0x154` (0.4) and `|= 4` at run magnitude ≥ `cfg+0x64` (0.7); ANIMATION_FORMAT.md §7.13 names bit2 “run magnitude”. `FUN_00d985a0` is only the remote/co-op mirror of that nibble (net slot `+0xb6`), which is why the GDB setter probe never fired for the local player. So get-up 447/449 (finish → action 4 walk) = stick held at run magnitude when the get-up is selected, and 446/448 reselect to 447/449 during the `+0x4e68` bit29 window if the stick is pushed to run. The 071111 trace (stick released, bit2 clear, action446) is consistent. Native confirmation run (optional): Aim-slide to prone, release Aim while holding the left stick fully → expect `native_getup_action_call` action447 at `0x00a5ae78`.
- **Viewer fix:** `re6_archive/examples/play.rs` never refreshed `action_state_4e78` (only the `PL_4E78` startup snapshot), so get-up was always 446/448. Added `stick_bits_4e78(state, magnitude, run_threshold)` (rebuilds bits 0–2 from live `wish` magnitude, keeps the other bits) applied each frame in `action_manager` before `select_get_up_action`/`get_up_transition`; test `stick_bits_4e78_track_live_stick`. `PL_4E78` bits 0–2 are now overwritten by live input (higher bits still settable).

## Player animation sweep 28 — post-vault and cover-ready continuations [STATIC ANALYSIS ONLY]
- **Discovery 1 — action 179 has a completion-only walk handoff:** callback slot `0x0176a084` (base `0x01769db8`) points to `FUN_00ab4770`; on `player+0x4e68` bit28, it routes through `FUN_00a478f0` to action4 (`pl_act_walk`). It does not test event31 or request bytes.
- **Discovery 2 — cover-ready completion fans out to three destinations:** actions 131/175/224/264 (`pl_act_cover_wall_end_to_ready`) share `FUN_00ab3290` at slots `0x01769fc4/0x0176a074/0x0176a138/0x0176a1d8`. On completion bit28, `+0x4e68` bit5 routes to action456 (`pl_act_motion_ex`); else `+0x4e74` bit5 routes through `FUN_00a47c30` flag `0x10` to action308 (`pl_act_weapon_tame_loop`); otherwise action427 (`pl_act_lying_down_weapon_ready_loop`). Before completion it calls `FUN_00a45da0`/`FUN_00a57ae0` to retain/update cover pose. This evaluator/action-family fan-out is newly mapped; bit producers, meanings, and clips remain unknown.
- **Collateral — action 180 supports interrupt and dash/walk completion choice:** slot `0x0176a088` points to `FUN_00ab47b0`; L0/coll0 event31 with `uPlIntel+0x488` (`req[1]`) zero requests action7 (`pl_act_run_stop`) before completion. Otherwise bit28 selects action8 (`pl_act_dash`) when `uPlIntel+0x48c` (`req[2]`) is nonzero, or action4 (`pl_act_walk`) when zero. This evaluator behavior is already mapped for other traversal actions in Sweep21; action180 is the new cross-reference.
- **Collateral:** action178 (slot `0x0176a080`) and row181 share `FUN_00ab2df0`; on bit28, sanitized `player+0x4e88` goes through `FUN_00a48730` to cover loop87 or129 (selector bit2). No native evaluator binding exists in the viewer; do not change the existing [STATIC ANALYSIS ONLY] coverage classification.
- Clip IDs, event-frame windows, and `req[1]/req[2]` semantic names remain unresolved. Full Ghidra evidence and disassembly ranges: `PLAYER_CONTROLLER.md` Sweep28 and `ANIMATION_FORMAT.md` §7.34; row metadata: `ACTION_TABLE.md`.

## Player animation sweep 29 — critical dying-loop crawl/turn arbitration [PARTIAL]
- **Discovery 1 — actions 688/689 form a gated critical crawl/turn state machine:** action688 enters this branch only at HP-state 1 with nonzero bleed-out timer; Fire request36 preempts, then request690 is checked before request689, while neither leaves action688 active. Action689 remains active only with the same critical/timer condition, req[689] held, and Aim/req[690] clear; req[690] selects action690, while Aim, req[689] release, or leaving the critical condition returns to 688. Request offsets `uPlIntel+0x735/+0x736` resolve to req[689]/req[690]. Aim request34 separately selects 691; noncritical state uses recovery selection.
- **Discovery 2 — water-action callbacks encode event/request and float-gate transitions:** actions535/538 test L0/coll0 event31 plus req[538] at `uPlIntel+0x69e`, requesting 538 when both are set. Otherwise `player+0x4f4c <= 0` plus clear req[535] at `uPlIntel+0x69b` routes 535→537 or 538→539. Shared callback `FUN_00ab5450` for 537/539 uses completion bit28 to return to 535 if req[535] is held, else 533. The water meaning of `+0x4f4c` is unresolved.
- **Collateral:** actions392, 583, and 690 share `FUN_00ab4480`; on `player+0x4e68` bit28 they return to action688. Action691's `FUN_00ab4210` returns to action427 on bit28. Callback rows 688–691 are at `0x0176a878`–`0x0176a884`, table base `0x01769db8`.
- **Collateral req[59] route:** the earlier action688 check at `uPlIntel+0x4bf` calls `FUN_00a5a350(0x10)`. Its normal route requires `FUN_00a532c0()!=1` and either `(short)(player+0xf10)<(short)(player+0xf12)` or `*(float *)(player+0x3b00)<*(float *)(player+0x3b04)`; `player+0x4e68` bit5 then selects tablet-take-out action475 (`0x1db`) or 440 (`0x1b8`). A linked-object check at `player+0x46c8` can divert to `FUN_00a485d0`; the compared fields and linked-object semantics remain unresolved.
- Viewer status: [PARTIAL]. The 688–691 evaluator is wired/tested for critical/timer gates, Fire36, Aim34, req690-before-689, cancellation, and completion routes. StateOnly durations and `PL_4E68`/`PL_4C0` startup snapshots approximate native animation/event production; water-family branches and the linked-object req59/tablet route remain [STATIC ANALYSIS ONLY]/out of scope. Full predicates and evidence: `PLAYER_CONTROLLER.md` Sweep 29; `ANIMATION_FORMAT.md` §§7.35–7.36; metadata: `ACTION_TABLE.md`; gameplay note: `COMBAT_MECHANICS.md`.

## Player animation sweep 30 — climb action continuations and scenario gates [STATIC ANALYSIS ONLY]
- **Discovery 1 — climb actions 558/559 are scenario-gated before completion:** callback slots `0x0176a670/0x0176a674` point to `FUN_00ac0000`. Its helper `FUN_00ab9d80` can divert to action562; absent that handled route, completion bit28 sends 558→557 and 559→556. The helper's common gate tests `player+0x4e78` bit19 and `uPlIntel+0x6b1/+0x6b0`, with special global contexts `0x228/0x2be/0x3b6`; height/time/object-test semantics remain unresolved.
- **Discovery 2 — climb/catch completion splits on `player+0x4e68` bit14:** actions561/567 and cooperative-catch568 share `FUN_00ab56a0` at callback slots `0x0176a67c/0x0176a694/0x0176a698`; on completion bit28, bit14 set requests556, clear requests557.
- **Collateral:** actions562/565/566 use `FUN_00ab5700`, which synchronizes `player+0x4e74` bit12 with the sign of `player+0x4f4c` and can route to action560 or557 using request/context/completion gates. State/float meanings, climb pose/clip identities, event windows, and partner-facing semantics are unknown.
- No native climb evaluator binding was found in the searched viewer paths; maintain [STATIC ANALYSIS ONLY]. This is an excluded environment-dependent investigation and remains outside the scoped 21/23 viewer-feature coverage ratio. Full decompilation/disassembly and limits: `PLAYER_CONTROLLER.md` Sweep30 and `ANIMATION_FORMAT.md` §7.37; table rows 556–568: `ACTION_TABLE.md`; gameplay-facing note: `COMBAT_MECHANICS.md`.

## Player animation sweep 31 — water-event routing and lightning-rod completion [STATIC ANALYSIS ONLY]
- **Discovery 1 — shared water evaluator routes four actions by event-window flags before completion.** Actions 522/525/530/531 (`pl_act_water_action`) share `FUN_00ab4eb0` at callback slots `0x0176a5e0`, `0x0176a5ec`, `0x0176a600`, and `0x0176a604` (table base `0x01769db8`). It tests L0/coll0 motion event bit31 with `is_action_bit_set(param_2,0x1f,0,0)`. When set, `uPlIntel+0x68c` has priority and requests action 520 (`0x208`); otherwise `+0x692` requests 526 (`0x20e`); otherwise `+0x693` requests 527 (`0x20f`). These requests use `FUN_00a45d60` and `FUN_00a47660`. If no event/flag route is taken, completion bit28 at `player+0x4e68` requests action 518 (`0x206`). The three flag meanings, clip identities, and event-frame timings are unresolved.
- **Discovery 2 — lightning-rod action 551 has a completion-only handoff to 552.** Action 551 (`pl_act_lightning_rod_action`, tflags `0x227`) uses `FUN_00ab55d0` at callback slot `0x0176a654`; when `player+0x4e68` bit28 is set it requests `0x228` (action 552) through `FUN_00a45d60`/`FUN_00a47700`. No input or event31 predicate is present in this evaluator. Action 552's table entry points to `0x00ab54f0`, but Ghidra has no function there, so its subsequent behavior remains unknown.
- **Status and limits:** both discoveries and collateral water-family rows remain [STATIC ANALYSIS ONLY]; searches found no corresponding binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. This maps native evaluator transitions only, not authored LMT identity, pose, timing, or player-facing semantics. Full branches and evidence: `PLAYER_CONTROLLER.md` Sweep31 and `ANIMATION_FORMAT.md` §7.38; row/callback mappings: `ACTION_TABLE.md`; gameplay summary: `COMBAT_MECHANICS.md`. No executable coverage change is claimed.

## Player animation sweep 32 — damage-sticking and extended weapon-ready evaluator branches [PARTIAL]
- **[PARTIAL] Discovery 1 — damage-sticking begin action 652 uses an authored-event gated follow-up split.** `FUN_00ab94a0` (callback slot `0x0176a7e8`) checks L0/coll0 event31, mode flags from `FUN_00e05e30`, and byte `uPlIntel+0x4a5`; mode flag `0x200` selects action 656 after `FUN_00a44910`/`FUN_00ab6db0`, otherwise action 655. A separate mode-flag `0x20` plus `uPlIntel+0x601` requests action 662. If neither branch fires, completion bit28 routes to damage-sticking loop 653. Loop callback `FUN_00ab95d0` repeats the mode/input split after `FUN_00ab6590` allows it, but does not test event31 or generic completion. Flags and byte semantics remain unknown.
- **[PARTIAL] Discovery 2 — extended weapon-ready loop action 656 has a distinct ordered fire/reload/change resolver.** `FUN_00ab96c0` (slot `0x0176a7f8`) first applies the same `FUN_00ab6590` guard. Its mode-flag `0x2` + `req[36]` path tries action 658 when `FUN_00a52240()>0`; otherwise a helper/critical-state check plus mode flag `0x10` may request reload 659 or run `FUN_00ab6ce0`. Next priority is mode flag `0x10` + `req[37]` → 659, flag `0x4` + `req[38]` → `FUN_00a59c10` (may request action 660), then flag `0x8` + `req[41]` → `FUN_00a74270` (may request action 661). With no selected request, clear Aim `req[34]` requests action 653; held Aim refreshes pose/aim. The guard can route to action 654 when `FUN_00a45d90()` is 2–5 or 13–15 with `player+0x3aa8<=0`, or is 17 with `player+0x4e8c==0` / `FUN_005e4350()` true.
- **[STATIC ANALYSIS ONLY] Collateral state guard:** `FUN_00a45d90()` reads `(player+0x2a08 >> 4) & 0x3f`; `FUN_00e05e30()` uses that index in `DAT_0178f228` (stride `0x34`). Do not assign semantic labels to mode bits, context helper results, or thresholds. Ghidra confirms evaluator logic only; action IDs do not prove clip/pose identity. Snapshot-based action 652/653/656 subsets are now wired in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`; opaque helper results use `PL_EVAL_*` inputs. Live request producers, helper fallbacks, and the collateral mode/state guard remain unmodeled; the implemented subset is [PARTIAL], and semantic mode labels, clip/pose identity, and timing are unknown. Evidence and limitations: `PLAYER_CONTROLLER.md` Sweep32 / `ANIMATION_FORMAT.md` §7.39; action metadata in `ACTION_TABLE.md`; player-facing summary in `COMBAT_MECHANICS.md`.

## Player animation sweep 33 — damage-contact movement and weapon-ready exits [PARTIAL]
- **[PARTIAL] Discovery 1 — damage-contact wait/move completion forks on context state.** Actions 663–665 share `FUN_00ab48d0` at callback slots `0x0176a814/0x0176a818/0x0176a81c`. At bit28, when `player+0x4e68` bits12/13 are clear, `req[0]` plus `FUN_00a45a40()==1` requests action1 (`walk_to_wait`); otherwise it requests action4 (`walk`). If either bit is set, `FUN_00a451b0(3)` feeds context masks to `FUN_00a489e0` instead. Selector semantics are unresolved.
- **[STATIC ANALYSIS ONLY] Discovery 2 — damage-contact weapon-ready completion can select a bike loop from stage context.** Action667 uses `FUN_00ab4850` at slot `0x0176a824`; `FUN_00a47a50` routes stage `0x226` to action495, stage `0x227` to action34 when signed `player+0x4e84<0` or action503 otherwise, and all other stage values to action34. Actions495/34/503 are weapon-ready loops (503 is the bike variant). Stage/field meaning remains unknown.
- **[IMPLEMENTED] Collateral:** action666's `FUN_00ab1110` (slot `0x0176a820`) requests dash action8 at completion through `FUN_00a47980`; the tested viewer route is wired, with StateOnly timing still [PARTIAL].
- **Status and verification:** [IMPLEMENTED] Clear-context completion mappings for663–665 and fixed666→dash8 are tested with explicit predicate/state snapshots; context and stage-dependent667 routes remain [STATIC ANALYSIS ONLY]/out of scope, and StateOnly visuals/timing remain [PARTIAL]. `cargo test --release --features viewer --example play`: 46 passed, 0 failed; targeted rustfmt check and `git diff --check` passed. Detailed predicates/evidence: `PLAYER_CONTROLLER.md` Sweep33 and `ANIMATION_FORMAT.md` §7.40; cross-reference: `ACTION_TABLE.md`; gameplay summary: `COMBAT_MECHANICS.md`.

## Permanent feature-status and discovery documentation protocol
- Every new Ghidra or viewer finding, including collateral branches, must be tagged explicitly as `[IMPLEMENTED]`, `[PARTIAL]`, or `[STATIC ANALYSIS ONLY]`. Use `[IMPLEMENTED]` only for tested behavior with a working viewer binding; use `[PARTIAL]` when the evaluator path is wired but native gates, live state/event production, or animation binding remain approximate; otherwise use `[STATIC ANALYSIS ONLY]`. A native action-table callback is not evidence of viewer implementation. Do not change coverage counts for static research.
- Search both viewer paths before choosing a tag. For an implementation, document its binding and tests; for static-only work, document the Ghidra function/address, action IDs and callback slots, observed branch predicates/destinations, and unresolved clip/pose/timing semantics. Never infer visible animation identity from action IDs alone.
- Keep the documentation synchronized: detailed transitions and evidence in `PLAYER_CONTROLLER.md`; concise numbered animation sweep sections in `ANIMATION_FORMAT.md`; action callback/row cross-references in `ACTION_TABLE.md`; gameplay-facing summary and caveats in `COMBAT_MECHANICS.md`; pass record, status decision, and verification in this file. Link related sections and update all five specs when the discovery pass touches them.
- Before edits, re-read the target file and use small exact anchors. After implementation, run relevant tests; after every pass run `git diff --check`, report formatting/test outcomes accurately, and do not conceal unrelated pre-existing failures.

## Player animation sweep 34 — evasive-down recovery and reaction-ex continuations [PARTIAL]
- **Discovery 1 — action 669 completes to motion-ex 456 through a selector-indexed dispatch slot.** Callback `FUN_00ab3b70` at slot `0x0176a82c` checks motion-finished bit28 and samples sanitized `player+0x4e88`; `FUN_00a49020` passes that selector to `FUN_00590b00`, which indexes the object at `+0x24+selector*4` (0–7), then requests action 456 (`pl_act_motion_ex`) through that object's vtable. The selector picks the recipient slot, not the action ID. No event/input gate is present.
- **[PARTIAL] Discovery 2 — reaction-ex actions 675/676 arbitrate requests before completion and then branch by context.** Shared callback `FUN_00ab7810` at slots `0x0176a844/0x0176a848` first lets `FUN_00ab5a30` handle common player requests. If unhandled, completion bit28 selects walk-to-wait/walk (actions 1/4) with context bits12/13 clear; otherwise `FUN_00a451b0(3)`/`FUN_00a489e0` selects cover-wall weapon-ready continuations by context mask.
- **Status:** Action669's VTable dispatch remains [STATIC ANALYSIS ONLY]/excluded. The clear-context completion mapping for675/676 (req0 plus explicit wait predicate→1, otherwise4) is [IMPLEMENTED] and tested with explicit snapshots; common request/event production and context/cover routes remain [PARTIAL]/excluded, and StateOnly visuals/timing are partial. Clip identity, authored timing, and context-bit meanings remain unresolved. Detailed evidence/predicates: `PLAYER_CONTROLLER.md` Sweep34 and `ANIMATION_FORMAT.md` §7.41; action rows: `ACTION_TABLE.md`; gameplay-facing summary: `COMBAT_MECHANICS.md`; permanent status protocol above.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed); `git diff --check` passed. `cargo fmt --manifest-path re6_archive/Cargo.toml --check` reports formatting differences in `re6_archive/src/scene.rs` and `re6_archive/src/stage.rs`; neither file was edited in this sweep.

## Player animation sweep 35 — stumble recovery and motion-ex completion routes [PARTIAL]
- **[IMPLEMENTED] stumble transition mapping (viewer visuals [PARTIAL]):** actions 670/671 share `FUN_00ab4770` (slots `0x0176a830/0x0176a834`) and, on bit28, dispatch fixed action 4 (`pl_act_walk`); action 672 uses `FUN_00ab1110` (slot `0x0176a838`) and dispatches fixed action 8 (`pl_act_dash`). The tested viewer helper routes these completions; `FUN_00a45d60` sanitizes the object selector but does not change the destination ID.
- **Discovery 2 — motion-ex completion handlers branch into distinct downstream actions.** Action 697 (`FUN_00ab4850`, slot `0x0176a89c`) completes via `FUN_00a47a50`: stage-table `0x226` → action 495; `0x227` → action 503 if signed `player+0x4e84 >= 0`, otherwise action 34; other values → 34. Actions 699/700 complete to 698/0 through `FUN_00ab59b0`/`FUN_00ab59f0`; action 699's selector selects the recipient object while target 698 is fixed. Collateral actions 701/702 use `FUN_00ab4730` (slots `0x0176a8ac/0x0176a8b0`) and complete to walk-to-wait action 1.
- **Status and caveats:** Stumble 670–672 and fixed 701/702→1 handoffs are [IMPLEMENTED] at the evaluator level; StateOnly timing/visuals are [PARTIAL]. Stage/context motion-ex routes (including 697/699/700) remain [STATIC ANALYSIS ONLY] or out of scope. Ghidra has no function defined at callback address `0x00ab5910` (action 698), so only 699's destination is claimed. Stage-table/field meaning, tflag purpose, clip identity, authored timing, and visible poses remain unresolved. Detailed evidence: `PLAYER_CONTROLLER.md` Sweep35 and `ANIMATION_FORMAT.md` §7.42; action rows: `ACTION_TABLE.md`; gameplay summary: `COMBAT_MECHANICS.md`; permanent status/tagging protocol above.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed); `git diff --check` passed. `cargo fmt --manifest-path re6_archive/Cargo.toml --check` reports formatting differences in `re6_archive/src/scene.rs` and `re6_archive/src/stage.rs`; neither file was edited in Sweep35.

## Player animation sweep 36 — tablet action request/state evaluators [STATIC ANALYSIS ONLY]
- **Discovery 1 — action 57's evaluator arbitrates prioritized requests and context-based cover exits.** `FUN_00ab23c0` is at callback slot `0x01769e9c`; it dispatches req[38] then req[41] before testing req[57]. If req[57] is absent, `FUN_00a48470` immediately selects an action from `player+0x4e68` flags; if present, req[37] precedes the later paths. Only with `(player+0x4e68 & 0x3010)==0` can req[85] or req[127] reach `FUN_00a684e0` (selectors 4/8), which requests cover-wall actions 85/86 or 127/128. Request and bit meanings are unresolved.
- **Discovery 2 — tablet actions 60/61 share a completion-gated descriptor test and state-dependent continuation.** `FUN_00ab8bf0` at slots `0x01769ea8/0x01769eac` waits for bit 28; bit 5 routes to action 456. Otherwise it requires a resolved object's `+0x18` word to satisfy `(word & 0xffff00)==0x12000`; missing/mismatching data uses the same flag-dependent fallback. Matching data routes through context/state helpers or action 1/4 based on `player+0x4e68` bits 12/13/4 and req[0]. Descriptor and state semantics remain unknown.
- **Status and evidence:** Callback slots cross-checked against action rows 57/60/61; decompiled `FUN_00ab23c0`, `FUN_00ab8bf0`, and helper functions, and disassembled `FUN_00ab8bf0`. Search found no `tablet_ready`, `tablet_eat`, `tablet_make`, or action 57/60/61 binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. These additions are [STATIC ANALYSIS ONLY]; no viewer implementation, clip identity, event timing, pose, or gameplay trigger semantics are claimed. Detailed findings: `PLAYER_CONTROLLER.md` Sweep 36 and `ANIMATION_FORMAT.md` §7.43; action callback cross-reference: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md`.
- **Verification:** `git diff --check` passed. `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed); `git diff --check` passed.

## Player animation sweep 37 — tablet ready-end and take-out continuation routes [STATIC ANALYSIS ONLY]
- **Discovery 1 — ready-end action family 58/123/166/216/255/442/477 shares `FUN_00abdfe0`, which arbitrates multiple requests before completion.** At action58 slot `0x01769ea0`, clear state bits12/13/4 gate req[33] and req[36]; req[38] and req[41] are next in priority. With motion-finished bit28, bits12/13 delegate to `FUN_00a48730`; otherwise bit4/bit5, req[0], and `FUN_00a45a40()` select helper/action routes including 456, 1, and 4. State/request semantics remain unresolved.
- **Discovery 2 — take-out actions 56/59 share completion callback `FUN_00ab26a0` and the state-word router `FUN_00a485d0`.** Once bit28 is set, a sanitized selector resolves the target through `FUN_00590b00`; state bits4/5, 12/19, and 13/19 route to actions 479/444, 218/125, or 257/168, with action60 as fallback. No semantics are assigned to these bits or the selected recipient.
- **Status and evidence:** Callback xrefs/slots were cross-checked against action rows; decompiled `FUN_00abdfe0`, `FUN_00ab26a0`, `FUN_00a485d0`, and `FUN_00a59740`, and disassembled `FUN_00abdfe0`. Searches found no matching evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings are [STATIC ANALYSIS ONLY]; no implementation coverage increase, clip identity, event timing, or visible pose is claimed. Detailed predicates: `PLAYER_CONTROLLER.md` Sweep 37 and `ANIMATION_FORMAT.md` §7.44; cross-reference: `ACTION_TABLE.md`; gameplay summary: `COMBAT_MECHANICS.md`. The status protocol and coverage accounting above remain unchanged.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed); `git diff --check` passed.

## Player animation sweep 38 — motion-ex action 84 evade arbitration [STATIC ANALYSIS ONLY]
- **Discovery 1 — req[411] has highest evade-request priority and resolves to slide action 413.** Action 84 (`pl_act_motion_ex`, tflags `0`) uses `FUN_00ab2700` at callback slot `0x01769f08`. When `FUN_00a443e0()==0`, req[411] (`uPlIntel+0x61f`) immediately enters `FUN_00a5ae90` with selector flag `0x80`; after sanitizing `player+0x4e88`, a resolved recipient gets action 413 (`0x19d`) through vtable `+0xb8`. The linked-object gate and req producer semantics are unknown.
- **Discovery 2 — lower-priority dive requests resolve in order 420/421/422, then completion returns to action 1.** These checks occur only with the gate clear and req[411] absent. Req[420/421/422] (`+0x628/+0x629/+0x62a`) enter `FUN_00a48d80` with flags `0x2/0x4/0x8`; the normal destinations are the corresponding actions, with `0x119/0x11a` context results redirecting 420 to 270/268. If no request handles, bit28 completion dispatches action 1 through `FUN_00a47840`. State/request semantics, animation identity, and event timing remain unresolved.
- **Status and evidence:** Decompiled/disassembled `FUN_00ab2700` and decompiled `FUN_00a443e0`, `FUN_00a45d60`, `FUN_00a5ae90`, `FUN_00a48d80`, and `FUN_00a47840`; action and callback slot metadata were cross-checked against `ACTION_TABLE.md`. Searches found no matching action-84 evaluator binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both discoveries are [STATIC ANALYSIS ONLY], with no viewer implementation or coverage increase. Detailed record: `PLAYER_CONTROLLER.md` Sweep 38 and `ANIMATION_FORMAT.md` §7.45; action cross-reference: `ACTION_TABLE.md`; gameplay note: `COMBAT_MECHANICS.md`.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed); `git diff --check` passed. Only the five requested specification markdowns are to be committed; unrelated pre-existing work remains unstaged.

## Player animation sweep 39 — cover-peeping-loop evaluator (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — context/object gate and Aim release preempt peeping-loop requests [STATIC ANALYSIS ONLY].** Actions 96/97, 139/140, 189/190, and 228/229 share `FUN_00abef00` at callback slots `0x01769f38/0x01769f3c`, `0x01769fe4/0x01769fe8`, `0x0176a0ac/0x0176a0b0`, and `0x0176a148/0x0176a14c`. `FUN_00ab9f00` routes through `FUN_00a48790` when bit19 is clear and `player+0x5074` is zero, or when bit19 is set and a non-null `player+0x4e8c` object's DTI chain does not satisfy the `DAT_017d5de8`/object `+0x2a08` bit0 exception. If not handled there, clear Aim req[34] independently takes the same selector/entry-hand exit. The helper's semantics are known from Sweep 11; the object class and field meanings are not.
- **Discovery 2 — a gated Fire req[36] selects grenade-remote-control actions by player state [STATIC ANALYSIS ONLY].** With Aim held, `FUN_00ab62f0` requires a resolved object, `map_actor_action_state()==0x2000`, and `FUN_00a628e0()==1` (the selected enabled inventory row's byte +8), as well as req[36]. `FUN_00a483c0` maps `player+0x4e68` bits 4/5 to 474/439, bit12 plus bit19 to 213/120, bit13 plus bit19 to 252/163, or otherwise 55. The rows share the grenade-remote-control class; do not infer that the peeping clip itself throws a grenade.
- **Status/evidence:** `FUN_00abef00`, `FUN_00ab9f00`, `FUN_00ab62f0`, `FUN_00a451b0`, `FUN_00a45d60`, `FUN_00a48790`, `FUN_00a483c0`, and `FUN_00a628e0` were decompiled; action/callback metadata was checked against `ACTION_TABLE.md`. Source searches found no corresponding viewer binding. Both findings remain [STATIC ANALYSIS ONLY]; no coverage change, motion identity, event timing, or request producer is claimed. Detailed section: `PLAYER_CONTROLLER.md` Sweep 39; animation summary: `ANIMATION_FORMAT.md` §7.46; action map: `ACTION_TABLE.md`; gameplay summary: `COMBAT_MECHANICS.md`.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed, 0 ignored; 0.04s); `git diff --check` passed. Stage/commit/push only the five specification markdowns; leave unrelated working-tree changes unstaged.

## Player animation sweep 40 — damage-lying and cooperative-action evaluators [STATIC ANALYSIS ONLY]
- **Discovery 1 — action 589 has request arbitration followed by a state-sensitive completion fork.** `FUN_00ab44c0` is referenced at callback slot `0x0176a6ec`. Aim-release req[34] at `uPlIntel+0x4a6` takes priority and sends action **691** via `FUN_00a49660`. Otherwise `FUN_00a4a9e0(1)==1` enables req[701] (`+0x741`) before req[1] (`+0x488`): `FUN_00a492b0` chooses action **701/702**, and `FUN_00a49260` chooses **591/592**, based on bit 5 of the selector-resolved object's `+0x4e68`. If neither request handles the frame, bit-28 completion uses the same predicate to choose **591/592**; when it is not 1, current actor bit 5 chooses motion-ex **456** or lying-down weapon-ready **427**. The mode-1 `FUN_00a4a9e0` AL-level threshold/bit18 condition is documented under Sweep26; request producers and the gameplay meanings of the tested state fields remain unknown.
- **Discovery 2 — cooperative actions 572–576 converge on action 44 at completion.** These `pl_act_coop_treat`, `pl_act_coop_tablet_treat`, and `pl_act_coop_help` rows all reference `FUN_00ab4890` (slots `0x0176a6a8`–`0x0176a6b8`). The evaluator only checks `player+0x4e68` bit 28; when set, `FUN_00a45d60` sanitizes the selector and `FUN_00a47c00` resolves its recipient and sends fixed action **44** (`pl_act_weapon_change`) through vtable `+0xb8`. Selector selects recipient, not action ID; purpose/semantics are not inferred.
- **Status/evidence:** Decompiled/disassembled `FUN_00ab44c0` and `FUN_00ab4890`; decompiled `FUN_00a4a9e0`, `FUN_00a49660`, `FUN_00a492b0`, `FUN_00a49260`, `FUN_00a49020`, `FUN_00a49050`, `FUN_00a45d60`, and `FUN_00a47c00`; cross-checked callback data xrefs and action rows in `ACTION_TABLE.md`. Source searches found no corresponding binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings remain [STATIC ANALYSIS ONLY]; no viewer coverage, clip identity, input/request producers, event timing, or gameplay meaning is established. Details: `PLAYER_CONTROLLER.md` Sweep 40; animation summary: `ANIMATION_FORMAT.md` §7.47; callback map: `ACTION_TABLE.md`; gameplay caveats: `COMBAT_MECHANICS.md`.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed, 0 ignored; 0.04s); `git diff --check` passed. Stage/commit/push only the five requested specification markdowns; leave unrelated pre-existing work unstaged.

## Player animation sweep 41 — damage-fall and damage-sticking completion routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — damage-fall action 630 selects a completion destination from `player+0xf10` [STATIC ANALYSIS ONLY].** Its callback `FUN_00ab9410` is referenced by slot `0x0176a790`. Only when `player+0x4e68` bit 28 is set, the callback zero-extends the word at `+0xf10` and uses `FUN_00a45d60`/`FUN_00a47700` to route the selector-resolved recipient to action **601** (`0x259`, `pl_act_die`) for value 0, **596** (`0x254`, `pl_act_bound_damage_common`) for value 1, or **588** (`0x24c`, `pl_act_damage_lying_loop`) for values ≥2. The field's purpose/semantics and selected recipient role are unknown.
- **Discovery 2 — three action classes share a fixed completion continuation to action 653 [STATIC ANALYSIS ONLY].** Rows **649** (`pl_act_damage_griping`), **657** (`pl_act_ext_weapon_ready_end`), and **662** (`pl_act_motion_ex`) reference `FUN_00ab3c60` at slots `0x0176a7dc`, `0x0176a7fc`, and `0x0176a810`. The evaluator has only a bit-28 completion gate; once set, `FUN_00a45d60` sanitizes the selector and `FUN_00a494b0` resolves the recipient and dispatches fixed action **653** (`0x28d`, `pl_act_damage_sticking_loop`) through vtable `+0xb8`. The reason these classes converge is not established.
- **Evidence/status:** Decompiled and disassembled `FUN_00ab9410` and `FUN_00ab3c60`; decompiled `FUN_00a45d60`, `FUN_00a47700`, and `FUN_00a494b0`; checked callback xrefs and destination rows against `ACTION_TABLE.md`. Source searches found no matching binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`. Both findings remain [STATIC ANALYSIS ONLY], with no viewer coverage, clip identity, authored event timing, or player-facing interpretation claimed. Detailed record: `PLAYER_CONTROLLER.md` Sweep 41; summary: `ANIMATION_FORMAT.md` §7.48; cross-reference: `ACTION_TABLE.md`; gameplay note: `COMBAT_MECHANICS.md`.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed, 0 ignored; 0.04s); `git diff --check` passed. Only the five specification markdowns are to be committed/pushed; unrelated pre-existing changes remain untouched.

## Player animation sweep 42 — bike action and hand-type-change evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — action 500's bike-wait exit is conditional on a linked-object class/flag check [STATIC ANALYSIS ONLY].** `FUN_00ab9c40` is referenced from callback slot `0x0176a588`. It follows the object at `player+0x40`'s DTI parent chain for `DAT_01803ba4`; a matching object with `piVar3[0xcfc]` bit 23 set suppresses all further evaluator work. Otherwise callback-context byte `+0x678 == 0` dispatches action **499** (`pl_act_bike_wait`) via `FUN_00a477f0`; byte nonzero leaves the action unchanged. DTI and byte/flag meanings are unknown.
- **Discovery 2 — bike hand-type-change/ready-end actions have pre-completion priority gates and a re-entry edge [STATIC ANALYSIS ONLY].** Actions **501** (`pl_act_bike_hand_type_change`) and **504** (`pl_act_bike_weapon_ready_end`) share `FUN_00ab4c20` at slots `0x0176a58c/0x0176a598`. Byte `+0x4ae` first enters the selector-routed path with immediate `0x1f5`; if clear, byte `+0x4a5` invokes `FUN_00a59740` (which selects actions 494, 502, or 33 via stage/state gates). With both clear, bit28 at `player+0x4e68` sends the selector-resolved actor to action 499. Before completion, the evaluator updates aim/pose; callback byte `+0x678` can then request action **500**. Byte semantics and why 501/504 share this evaluator are unresolved.
- **Evidence/status:** Decompiled/disassembled `FUN_00ab9c40` and `FUN_00ab4c20`; decompiled `FUN_00a477f0`, `FUN_00a59740`, and `FUN_00a45d60`; checked xrefs at `0x0176a588/0x0176a58c/0x0176a598` and corresponding action rows in `ACTION_TABLE.md`. Findings remain [STATIC ANALYSIS ONLY]; no bike clip, authored timing, object meaning, or runtime behavior is claimed and no viewer implementation was added. Detailed record: `PLAYER_CONTROLLER.md` Sweep 42; animation summary: `ANIMATION_FORMAT.md` §7.49; cross-reference: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md`.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed, 0 ignored; 0.04s); `git diff --check` passed. Commit/push only the five specification markdowns; leave pre-existing non-specification changes unstaged.

## Player animation sweep 43 — weapon-fire evaluator and ready-state routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — shared weapon-fire callback has a helper predicate that can suppress all exit arbitration [STATIC ANALYSIS ONLY].** Actions **497** (`pl_act_weapon_fire`) and **505** (`pl_act_bike_weapon_fire`) share `FUN_00ab9cc0` at slots `0x0176a57c/0x0176a59c`. It checks `FUN_00ab6710` before req[36] (`+0x4a8`): the predicate requires `FUN_00a43650(0) != 0` and `FUN_00a52240() > 0`; action states `0x200`/`0x400` require action bit31. Other states can pass for object/type codes `0x101,0x102,0x103,0x106,0x10c,0x10d,0x10e,0x128,0x150` plus callback-context `+0xf29`, or if `FUN_00a441a0()==0` and `player+0x4f4c<=0`. When req[36] is held but the gate is false, it only runs pose/aim maintenance, bypassing req[34] and completion. Accepted Fire calls `FUN_00a67f00`: stage `0x226` routes to **497**; stage `0x227` routes to **36** if signed `player+0x4e84<0`, otherwise **505**. Gate/object/field semantics are unresolved.
- **Discovery 2 — Aim-release and completion choose stage-specific general or bike weapon-ready endpoints [STATIC ANALYSIS ONLY].** If req[36] is zero, clear req[34] (`+0x4a6`) immediately calls `FUN_00a47ae0`: stage `0x226`→**496**; stage `0x227` with signed `player+0x4e84>=0`→**504**, else **35**; other stage→35. If req[34] remains set, bit28 at `player+0x4e68` gates `FUN_00a47a50`: stage `0x226`→**495**; stage `0x227` with signed field>=0→**503**, else **34**; other stage→34. Before completion, only pose/aim maintenance runs. These are action routes only; stage/field meaning and motion identity are unknown.
- **Evidence/status:** Decompiled/disassembled `FUN_00ab9cc0`; decompiled `FUN_00ab6710`, `FUN_00a67f00`, `FUN_00a47ae0`, `FUN_00a47a50`, `FUN_00a43650`, `FUN_00a52240`, `FUN_00a441a0`, and `FUN_00a45d60`; checked callback references and action rows. Search found no direct action IDs 497/505 or `FUN_00ab9cc0` evaluator in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs` (the example does have generic `start_weapon_fire`). Findings remain [STATIC ANALYSIS ONLY]; no Rust implementation or viewer coverage change.
- **Verification:** `cd re6_archive && cargo test --release --features viewer --example play` passed (45 passed, 0 failed, 0 ignored; 0.05s); `git diff --check` passed. Commit/push only the five specification files; leave unrelated pre-existing work unstaged.

## Player animation sweep 44 — reaction and death-action completion evaluators (BH6.exe, Ghidra) [PARTIAL]
- **[PARTIAL] Discovery 1 — reaction-M action 673 joins the shared context-sensitive damage-contact completion resolver. Ghidra's data xref at callback slot `0x0176a83c` maps `pl_act_reaction_m` action **673** to `FUN_00ab48d0`, also used by damage-contact actions 663–665. At bit-28 completion, when `player+0x4e68` bits 12/13 are clear, req[0] (`uPlIntel+0x484`) plus `FUN_00a45a40()==1` dispatches action **1** through `FUN_00a47840`; other clear-context cases dispatch **4** through `FUN_00a478f0`. If either context bit is set, `FUN_00a451b0(3)`'s result is sanitized by `FUN_00a45d60` and routed to `FUN_00a489e0`. No transition is requested before bit 28; context semantics are unknown.
- **Discovery 2 — die/die-stage/zombie-gus actions 692–696 share a completion-only handoff to action 1 [STATIC ANALYSIS ONLY].** Actions **692/693** (`pl_act_die`), **694** (`pl_act_die_stage`), and **695/696** (`pl_act_die_zombie_gus`) reference `FUN_00ab4730` at slots `0x0176a888`, `0x0176a88c`, `0x0176a890`, `0x0176a894`, and `0x0176a898`. Its only condition is bit 28 of `player+0x4e68`; when set, `FUN_00a45d60` sanitizes `player+0x4e88` and `FUN_00a47840` dispatches fixed action **1** (`pl_act_walk_to_wait`) to the selector-resolved recipient via vtable `+0xb8`. The action labels do not establish why this continuation is used.
- **Evidence/status:** Decompiled `FUN_00ab48d0`, `FUN_00ab4730`, `FUN_00a47840`, `FUN_00a478f0`, and `FUN_00a45d60`; verified callback data xrefs (`0x0176a83c`, `0x0176a888`–`0x0176a898`) and destination action rows in `ACTION_TABLE.md`. The clear-context action-673 branch is wired/tested in `Resident Evil 6/re6_archive/src/combat.rs` and `Resident Evil 6/re6_archive/examples/play.rs`; the context-selector route and actions 692–696 remain unimplemented/excluded. Clip identity, authored event timing, selector/context semantics, and visible pose are unknown. This mixed sweep is [PARTIAL]. Detailed predicates: `PLAYER_CONTROLLER.md` Sweep 44; animation summary: `ANIMATION_FORMAT.md` §7.51; callback map: `ACTION_TABLE.md`; gameplay caveats: `COMBAT_MECHANICS.md`.

## Player animation sweep 46 — upper-reaction and helper/event completion paths (BH6.exe, Ghidra) [PARTIAL]
- **[IMPLEMENTED] Discovery 1:** Actions 680–685 share `FUN_00ab2810` at slots `0x0176a858`–`0x0176a86c`; bit-28 completion calls `FUN_00a48730` with sanitized `player+0x4e88`, selecting action 87 when state bit 2 is set and 129 otherwise. `FUN_00a45d60` limits the selector to 0–7, so the helper's 0x40 selector routes cannot occur here.
- **Discovery 2:** Rows 650/651 reference `FUN_00ab4730` at slots `0x0176a7e0/0x0176a7e4`; the callback has only a bit-28 gate, then sanitizes `player+0x4e88` and dispatches action 1 (`pl_act_walk_to_wait`) via `FUN_00a47840`.
- Decompiled `FUN_00ab2810`, `FUN_00a48730`, `FUN_00ab4730`, `FUN_00a47840`, and `FUN_00a45d60`; checked callback xrefs and table rows. Actions 680–685 are wired/tested in the viewer; rows 650/651 remain unimplemented because their selector-resolved targets are unresolved. Selector/context semantics and animation identity are unknown; this mixed sweep is [PARTIAL]. Details: `PLAYER_CONTROLLER.md` Sweep 46; `ANIMATION_FORMAT.md` §7.52; `ACTION_TABLE.md`; `COMBAT_MECHANICS.md`.

## Player animation sweep 47 — damage-motion event and completion arbitration (BH6.exe, Ghidra) [PARTIAL]
- **[IMPLEMENTED] Discovery 1:** Damage-motion rows 686/687 share `FUN_00ab3030` at `0x0176a870/0x0176a874`. L0/coll0 event 31 gates requests: `uPlIntel+0x631`→429 first; then bit 5 set checks `+0x651/+0x654/+0x655`→461/464/465, while bit 5 clear checks `+0x633/+0x634`→431/432.
- **[IMPLEMENTED] Discovery 2:** At bit-28 completion, the same callback sends bit-5-set state to action 456; with bit 5 clear, `uPlIntel+0x4a6 == 0` and `FUN_00a4a9e0(1)==0` select action 587; remaining cases select 427. Incomplete actions only refresh pose/context.
- Decompiled/disassembled `FUN_00ab3030`; decompiled `FUN_00a49110`, `FUN_00a49370`, `FUN_00a49020`, `FUN_00a49050`, and called predicate/helper paths; verified callback xrefs and action rows. [IMPLEMENTED] The viewer helper is wired/tested with snapshots, including req[0]/action-429 priority regardless of bit 5 and all mapped event/completion destinations. The mode-1 `FUN_00a4a9e0` AL-level threshold/bit18 condition is now documented in Sweep26; request/state-field meanings, live event/request production, event timing, and clip identity remain incomplete, so the complete runtime path remains [PARTIAL]. Details: `PLAYER_CONTROLLER.md` Sweep 47; `ANIMATION_FORMAT.md` §7.53; `ACTION_TABLE.md`; `COMBAT_MECHANICS.md`.

## Player animation sweep 48 — damage-contact and weapon-ready completion routes (BH6.exe, Ghidra) [PARTIAL]
- **[IMPLEMENTED] Discovery 1:** Actions 666 (`pl_act_dmg_contact_dash`) and 672 (`pl_act_reaction_stumble`) use `FUN_00ab1110` at slots `0x0176a820/0x0176a838`; bit-28 completion dispatches fixed action 8 through `FUN_00a47980`.
- **Discovery 2:** Action 667 (`pl_act_dmg_contact_weapon_ready`) shares `FUN_00ab4850` with row697 (slots `0x0176a824/0x0176a89c`). At bit 28 it uses `FUN_00a47a50`: stage `0x226`→495; stage `0x227` with signed `player+0x4e84 >= 0`→503, otherwise 34; all other stages→34.
- Decompiled `FUN_00ab1110`, `FUN_00a47980`, `FUN_00ab4850`, `FUN_00a47a50`, and `FUN_00a45d60`; callback-table xrefs confirm rows 666/667/672/697. Actions 666/672 are wired/tested as completion-to-Sprint release; stage-aware action 667 remains unimplemented/excluded. Action-8, stage, and field meanings, clip identity, and timing remain unknown; this mixed sweep is [PARTIAL]. Full predicates: `PLAYER_CONTROLLER.md` Sweep 48; `ANIMATION_FORMAT.md` §7.54; `ACTION_TABLE.md`; `COMBAT_MECHANICS.md`.

## Player animation sweep 49 — water and gun-emplacement completion evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — water actions 526/527 complete to wait action 0.** `FUN_00ab4e70` at slots `0x0176a5f0/0x0176a5f4` checks only `player+0x4e68` bit 28; on completion it sanitizes `player+0x4e88`, resolves the selector recipient through `FUN_00590b00`, and dispatches fixed action 0 (`pl_act_wait`) via vtable `+0xb8`.
- **Discovery 2 — gun-emplacement reaction/cover rows 488–490/492 converge on ready-loop action 486.** `FUN_00ab49d0` at slots `0x0176a558/0x0176a55c/0x0176a560/0x0176a568` has only the bit-28 completion gate; it sanitizes the selector and `FUN_00a46260` dispatches fixed action 486 (`pl_act_gunemp_ready_loop`) to the resolved recipient. No earlier request/state branch was observed.
- Decompiled/disassembled `FUN_00ab4e70` and `FUN_00ab49d0`; decompiled `FUN_00a45d60`, `FUN_00590b00`, `FUN_00a47660`, and `FUN_00a46260`; verified callback data xrefs and action rows. No matching evaluator binding was found in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; no viewer implementation or coverage change is claimed. Both findings are [STATIC ANALYSIS ONLY]; action labels do not establish clip identity, authored event timing, trigger meaning, or visual behavior. Full predicates: `PLAYER_CONTROLLER.md` Sweep 49; animation summary: `ANIMATION_FORMAT.md` §7.55; callback map: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md`.
- Verification: `cd re6_archive && cargo test --release --features viewer --example play` passed (47 passed, 0 failed, 0 ignored); `git diff --check` passed. Only the five specification markdowns are staged for commit/push; pre-existing unrelated work remains unstaged.

## Player animation sweep 50 — Jake hand-state evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Cover-wall Jake hand-ready loop actions 320/322/324/326/328/330 share `FUN_00ab1d10` (slots `0x0176a2b8/0x0176a2c0/0x0176a2c8/0x0176a2d0/0x0176a2d8/0x0176a2e0`). Aim req[34] and Fire req[36] have priority; clear Fire routes through `FUN_00a48240` to sibling dash actions 321/323/325/327/329/331. Fire-held paths branch on context masks and req[92]/[93] or req[134]/[135], then req[130] or pose maintenance.
- **Discovery 2:** Ready attack 337/338 (`FUN_00ab1f40`) and quick attacks 339–346 (`FUN_00ab2090`) share an event17+req[51] fork to `FUN_00a6de60`; state codes `0x151` vs `0x153/0x154` gate req[411]→413 or req[420]/[421]/[422]→353/354/355; bit28 otherwise returns to action 1.
- **Collateral:** Dash rows 321/323/325/327/329/331 share `FUN_00ab1f00`; bit28 dispatches action 337 when `player+0x4e8c==0`, otherwise 332, through `FUN_00a48340`.
- Decompiled evaluators and transition helpers; disassembled `FUN_00ab1f00`; verified callback-table xrefs and ACTION_TABLE rows. Search of `re6_archive/src/combat.rs` and `re6_archive/examples/play.rs` found no matching evaluator binding. These are action routes only—not hand-placement logic, clip identity, or visual behavior—and remain [STATIC ANALYSIS ONLY]. Full predicates/limits: `PLAYER_CONTROLLER.md` Sweep 50; `ANIMATION_FORMAT.md` §7.56; `ACTION_TABLE.md`; `COMBAT_MECHANICS.md` Sweep 50.

## Player animation sweep 51 — water-action and Jake hand-ready dash evaluators (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Action 546 (`pl_act_water_action`, tflags `0x1a`) uses `FUN_00ab54b0` at callback slot `0x0176a640`; bit-28 completion dispatches action 519 through sanitized selector `0x207`.
- **Discovery 2:** Actions 332–336 share `FUN_00ab8860` at slots `0x0176a2e8`–`0x0176a2f8`; bit-28 or query/tolerance early-out routes through `FUN_00a5a270` to action 338 or 337 based on linked-object tests/vertical delta. The other ordered request gates lead to actions 7, 413, 353–355, or 335/336.
- Decompiled `FUN_00ab54b0`, `FUN_00ab8860`, `FUN_00a5a270` and dispatch helpers; verified callback xrefs and destination rows. No clip identity, authored event meaning, linked-object/query/request semantics, player-facing behavior, or viewer binding is claimed. Full evidence and limits: `PLAYER_CONTROLLER.md` Sweep 51; summary: `ANIMATION_FORMAT.md` §7.57; rows: `ACTION_TABLE.md`; caveat: `COMBAT_MECHANICS.md` Sweep 51.
- Verification: `cd re6_archive && cargo test --release --features viewer --example play` passed (47 passed, 0 failed, 0 ignored); `git diff --check` and `git diff --cached --check` passed. Only the five specification markdowns are staged for this sweep.

## Player animation sweep 52 — gun-emplacement ready/fire arbitration (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — ready-loop action 486 has ordered state/object and request branches.** `FUN_00ab99f0` at callback slot `0x0176a550` traverses the player object's DTI ancestors for `DAT_01803ba4`; a matching object with nonzero `+0x32a4` bypasses an early route, otherwise player bits `+0x4e74[2] && !+0x4e78[8]` dispatch action 485. Later, object `+0x3139 != 0` and `(+0x313c & 1) != 0` gate the byte at `uPlIntel+0x66b` (request index 487)→action 487; a matched object plus `uPlIntel+0x4d8` routes to 491. A further request/object branch invokes object vtable `+0x1b8`; default paths maintain aim/pose.
- **Discovery 2 — action 487 ordinarily returns to ready-loop 486 without testing completion bit 28.** `FUN_00ab9b40` at slot `0x0176a554` shares the DTI/+0x32a4 and player-bit route to 485. If request index 487 is set while the object predicate is false, it only maintains pose and returns; otherwise it dispatches action 486. Opaque fields, request producers, and virtual-call meaning remain unresolved.
- Decompiled/disassembled both callbacks and checked their xrefs/action rows; transition helpers resolve selector recipients and dispatch 485/487/491/486 through vtable `+0xb8`. No matching viewer evaluator binding was found. Action names do not prove clip or gameplay semantics; no viewer implementation/coverage is claimed. Detailed predicates: `PLAYER_CONTROLLER.md` Sweep 52; summary: `ANIMATION_FORMAT.md` §7.58; rows: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep 52. Static-only coverage does not change the permanent viewer coverage ratio.

## Player animation sweep 53 — damage-spin and damage-common completion routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Actions 628/629 (`pl_act_buttobi_damage_spin`) share `FUN_00ab3c20` at callback slots `0x0176a788/0x0176a78c`; completion bit 28 dispatches action 588 (`pl_act_damage_lying_loop`) through the selector-resolved recipient.
- **Discovery 2:** Action 600 (`pl_act_damage_common`) uses `FUN_00ab3250` at `0x0176a718`; on completion bit 28, `FUN_00a493a0` checks the resolved recipient's `+0x4e68` bit 5 and dispatches 597 or 596 (`pl_act_bound_damage_common`). The state-bit meaning is unknown.
- Decompiled all three evaluators/helpers and verified callback xrefs and action rows. No matching viewer binding, clip identity, authored timing, or gameplay meaning is established; the static-only findings do not change viewer coverage. Full predicates: `PLAYER_CONTROLLER.md` Sweep 53; animation summary: `ANIMATION_FORMAT.md` §7.59; rows: `ACTION_TABLE.md`; caveat: `COMBAT_MECHANICS.md` Sweep 53.

## Player animation sweep 54 — climb base-state gates and status synchronization (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Rows 556/557 share callback-table target `0x00abffe0` (slots `0x0176a668/0x0176a66c`); its call site `0x00abfff5` reaches `FUN_00ab57f0`. When current action `player+0xf58` is `0x22c`, byte `uPlIntel+0x6b2` requests action 558 (`0x22e`); otherwise byte `+0x6b3` requests 559 (`0x22f`). The latter gate is skipped for current action 556, and neither branch tests completion bit 28.
- **Discovery 2:** Before transition checks, `FUN_00ab57f0` synchronizes `player+0x4e74` bit 12 with the sign of `player+0x4f4c`: positive sets the bit, zero/negative clears it. Float/bit meanings and byte producers remain unknown.
- Decompilation of `FUN_00ab57f0` and its caller xref plus ACTION_TABLE callback rows support these findings; callback body `0x00abffe0` is not recognized as a function in Ghidra, so no additional behavior is inferred. No clip identity, authored timing, partner semantics, viewer binding, or runtime coverage is claimed. Full predicates: `PLAYER_CONTROLLER.md` Sweep 54; summary: `ANIMATION_FORMAT.md` §7.60; rows: `ACTION_TABLE.md`; caveat: `COMBAT_MECHANICS.md` Sweep 54.
- Verification for Sweep 54: `cd re6_archive && cargo test --release --features viewer --example play` passed (47 passed, 0 failed); `git diff --check` passed.
- Verification: `cd re6_archive && cargo test --release --features viewer --example play` passed (47 passed, 0 failed); `git diff --check` passed.

## Player animation sweep 55 — cover-wall hand-type-change evaluator exits (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Rows 90/91, 132/133, 187/188, and 225/226 share `FUN_00abe970` at callback slots `0x01769f20/0x01769f24`, `0x01769fc8/0x01769fcc`, `0x0176a0a4/0x0176a0a8`, and `0x0176a13c/0x0176a140`. `FUN_00ab9f00` gets first opportunity to handle an exit; otherwise, completion bit 28 is required. If callback-context byte `+0x4a6` is clear, `FUN_00a48790` resolves a recipient and compares its `+0x3b70/+0x3b74` fields; the context mask selects actions 88/130/185/223 for unequal fields, or 1/138/227 for equal fields.
- **Discovery 2:** If `+0x4a6` is set and `player+0x4e68` bit 19 is clear, `player+0x3b70 == 1` selects callback bytes `+0x4e0/+0x50a`, otherwise `+0x4e1/+0x50b`. A nonzero selected byte routes through `FUN_00a488e0` to cover-wall-walk actions 92/93/134/135; missing gates or bit 19 set use `FUN_00a48730` and context bits `0x4/0x40` to select cover-wall-loop actions 87/129/184/222. Exact field/byte meanings remain unknown.
- Decompiled/disassembled `FUN_00abe970` (`0x00abe970`–`0x00abea96`), `FUN_00ab9f00`, and helpers `FUN_00a48790`, `FUN_00a488e0`, `FUN_00a48730`; checked callback xrefs and destination rows. No clip identity, hand/cover semantics, authored timing, viewer binding, or runtime coverage is claimed. Full predicates: `PLAYER_CONTROLLER.md` Sweep 55; summary: `ANIMATION_FORMAT.md` §7.61; rows: `ACTION_TABLE.md`; caveat: `COMBAT_MECHANICS.md` Sweep 55.
- Verification: `git diff --check` passed; this sweep changed documentation only, so no code tests were run.

## Player animation sweep 56 — cover-wall weapon-ready-end stack continuations (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** Rows 102/103, 145/146, 195/196, and 234/235 use `FUN_00ab8e10`; rows 173/262 use `FUN_00ab8e60`. Both callbacks first call `FUN_00ab6820`. That helper only pops when completion bit 28 is set, stack count `player+0x3a90` is in 1–16, and the top value at `player+0x3a4c+count*4` is not `0x2cd`; it decrements the count, writes `0x2cd` to the vacated slot, handles the value, and returns true. Empty, sentinel, out-of-range, or unfinished cases do not pop.
- **Discovery 2:** The popped code is a typed dispatch key: `{0x6a,0x95,0xc7,0xee}` goes to `FUN_00a59870` after selector sanitization from `FUN_00a451b0(3)`; `0x1b2` uses the same handler with fixed `0x10`. `{0x6b,0x6c,0x6d,0x96,0x97,0x98,0xc8,0xc9,0xca,0xef,0xf0,0xf1}` goes to `FUN_00a59c10`, restoring `player+0x4990` (or `FUN_00a43620()` if `-1`) into callback-owner `+0xf34`. `{0x79,0xa4,0xd6,0xfd}` uses `FUN_00a5a350`; `{0x73,0x9e,0xd0,0xf7,0x1b4}` uses `FUN_00a74270`; unmatched codes dispatch action 0 via `FUN_00a47840`. Raw code/field meanings are unknown.
- Decompiled/disassembled `FUN_00ab6820`, `FUN_00ab8e10`, and `FUN_00ab8e60`; checked callback data xrefs/rows. When the stack handler does not claim the frame, `FUN_00ab8e10` uses `FUN_00a451b0(3)`→`FUN_00a48940` on completion, while `FUN_00ab8e60` uses `FUN_00a451b0(1)`→`FUN_00a48730`. No clip identity, authored timing, action-code meaning, viewer binding, or runtime behavior is established. Detailed predicates: `PLAYER_CONTROLLER.md` Sweep 56; summary: `ANIMATION_FORMAT.md` §7.62; callback rows: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep 56.
- Verification: `git diff --check` passed; no code tests were run because this sweep only changed documentation.

## Player animation sweep 57 — pending-action stack chaining and failure paths (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — bounded push semantics:** `FUN_00a42ee0` accepts old depth 0–15, writes the supplied code at `player+0x3a50+depth*4`, then increments `player+0x3a90`. At negative or `>=16` depth it does nothing: no overwrite, repair, or overflow signal. It does not filter sentinel/code values.
- **Discovery 2 — nested continuation tokens:** `FUN_00ab6820` dispatches tokens to `FUN_00a59870`, `FUN_00a59c10`, or `FUN_00a5a350`, all of which have callsites to `FUN_00a42ee0` and `FUN_00a46050`. Example: `FUN_00a59870` can push `0x6a` (or `0xc7` with selector bit `0x40`) before requesting variant `0x67` (or `0xc4`); its flag-`0x8` branches similarly push `0x95`/`0xee` before follow-up variants. A popped continuation can therefore be replaced by another queued continuation before the next action is requested.
- **Discovery 3 — recognized pop suppresses fallback independent of delegate outcome:** after popping a recognized code, `FUN_00ab6820` returns 1 without testing the delegate result; callbacks `FUN_00ab8e10`/`FUN_00ab8e60` then omit their normal bit-28 completion resolver. Delegates can return without an action request: `FUN_00a59870` returns 0 when actor lookup or `FUN_00a522a0(1)` fails, and `FUN_00a59c10` exits if its 24-record scan finds no active record/object. The token is already popped and caller treats the frame as handled; runtime frequency and player-visible effects are unknown.
- Decompiled `FUN_00a42ee0`, `FUN_00ab6820`, `FUN_00ab8e10`, `FUN_00ab8e60`, `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; checked push-helper and callback xrefs. All three findings are [STATIC ANALYSIS ONLY]; no producer frequency, intended semantics, clip identity, timing, viewer binding, or runtime coverage is established. Detailed predicates: `PLAYER_CONTROLLER.md` Sweep 57; summary: `ANIMATION_FORMAT.md` §7.63; callback cross-reference: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep 57.
- Verification: `git diff --check` passed; no code tests were run because this sweep only changed documentation.

## Player animation sweep 58 — Piers-canon and weapon-ready-loop evaluation (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — Piers-canon actions 312/316 have lookup-sensitive completion routing:** `FUN_00ab1290` (slots `0x0176a298/0x0176a2a8`) calls `FUN_00a43650(0)`. A nonzero lookup holds the current action until `player+0x4e68` bit 28 is set; then bit 4 routes the sanitized selector through `FUN_00a49050` to action 427, while clear bit 4 routes through `FUN_00a47840` to action 1. A zero lookup routes to action 1 without waiting for completion (if the selector-resolved recipient exists).
- **Discovery 2 — action 318 has Aim/Fire-specific ordered exits:** `FUN_00ab1b20` (slot `0x0176a2b0`) routes Aim release (`req[34]`, `+0x4a6`) directly to motion-ex action 319. With Aim held and Fire clear, the selected object’s vtable `+0x10` result must satisfy `(word & 0xffff00) == 0x10000`; req[333]/[334] (`+0x5d1/+0x5d2`) select actions 333, 334, or 332, with `FUN_00a48340` redirecting 332–334 to 337 when recipient `+0x4e8c` is zero. With Fire held, req[411] has priority to action 413, followed by req[420]/[421]/[422] to actions 353/354/355; otherwise pose/aim maintenance runs. Field and request meanings remain unverified.
- Decompiled/disassembled `FUN_00ab1290` and `FUN_00ab1b20`; traced helper dispatches and checked callback-table xrefs for actions 312/316/318. Viewer-binding search found no evaluator/action implementation in `re6_archive/src` or `re6_archive/examples`; the incidental `318` text match is a locomotion cycle measurement, not an action binding. No viewer coverage is claimed. No gameplay semantics, clip identity, authored timing, or runtime frequency is established; both discoveries are [STATIC ANALYSIS ONLY]. Full predicates: `PLAYER_CONTROLLER.md` Sweep 58; summary: `ANIMATION_FORMAT.md` §7.64; callback rows: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep 58.
- Verification: `cd re6_archive && cargo test --release --features viewer --example play` passed (47 passed, 0 failed); `git diff --check` passed.

## Cross-sweep linkage audit 59 — evaluator/helper convergence (Ghidra xrefs) [STATIC ANALYSIS ONLY]
- **Shared request-routing helpers:** xrefs link `FUN_00a5ae90` to evaluators for motion-ex action 84 (`FUN_00ab2700`, Sweep 38), Jake ready/quick attacks (`FUN_00ab1f40`/`FUN_00ab2090`, Sweep 50), Jake dash (`FUN_00ab8860`, Sweep 51), and weapon-ready loop 318 (`FUN_00ab1b20`, Sweep 58). Their req[411] paths use flag `0x80` to route action 413; Sweep 20 separately documents a slide-turn route using `0x20000` to action 415. `FUN_00a48d80` xrefs link the same motion-ex/Jake/weapon-ready family and the cover-loop evaluator: flags `0x2/0x4/0x8` route req[420/421/422] to 420/421/422 (with context redirects 270/268 for req[420] in Sweeps 25/38); flags `0x10/0x20/0x40` route those same request slots to 353/354/355 (Sweeps 50/51/58). These are caller-local routes, not globally fixed request meanings.
- **Shared destination:** xrefs to `FUN_00a49050` connect `FUN_00ab1290` (Piers-canon 312/316, Sweep 58), `FUN_00ab3320` (low-posture equipment/fire 435–438, Sweep 36), `FUN_00ab45e0` (damage-lying 588/590, Sweep 26), and `FUN_00ab3030` (shared damage callbacks, Sweeps 40/47) to action 427. Each reaches it under different state/completion predicates; no shared gameplay semantics are inferred.
- **Continuation/evaluator handler reuse:** `FUN_00ab6820` (stack routes, Sweeps 56/57) calls `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`. Ghidra xrefs also connect these helpers to ordinary evaluator paths, including tablet-ready `FUN_00ab23c0`, cover-peeping `FUN_00abef00`, and weapon-ready-loop `FUN_00abf570` (Sweeps 25/36/39). Shared helpers establish call-graph reuse only; stack tokens are not equated with request bytes, and identical visual outcomes are not claimed.
- **Evidence/scope:** Ran Ghidra function-xref checks for `FUN_00a5ae90`, `FUN_00a48d80`, `FUN_00a49050`, `FUN_00a59870`, `FUN_00a59c10`, and `FUN_00a5a350`; reused existing decompilation notes instead of searching for new evaluator behavior. No viewer binding or coverage change is claimed. This run is investigative/documentation-only; `git diff --check` passed for the five edited spec markdowns; no tests were run because no code changed, and no commit/push was performed. Full linkage map: `PLAYER_CONTROLLER.md` Sweep 59; summary: `ANIMATION_FORMAT.md` §7.65; action rows: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep 59.

## Player animation sweep 60 — weapon-tame-loop dispatch (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — clearing Aim exits through recipient/entry-state arbitration:** `FUN_00ab8540` (actions 279/285/289/295/301/305; row301 slot `0x0176a26c`) sends a sanitized `player+0x4e88` selector to `FUN_00a48790` when req[34] is clear. The selected recipient's `+0x3b70/+0x3b74` comparison and `player+0x4e68` bits12/19 choose cover-wall-end variants 88/130/138/185/223/227 or walk-to-wait action1. This is before completion-bit arbitration.
- **Discovery 2 — completion fans out by context and a timer threshold:** after directional-request and action-byte gates, clear motion-finished bit28 (or the `+0x4e78` bit11 + `+0x4e74` bit5 exception) maintains pose. Otherwise bit12 selects cover-wall weapon-ready-begin 277; bits19/16 select 283, 299, timed fire pair 287/288, or timed fire pair 303/304. `DAT_017d0468+0xd8 <= player+0x4f8c` selects 288/304 rather than 287/303. Separate callback-byte/state gates can route to hand-type-change actions91/133.
- Decompiled/disassembled `FUN_00ab8540`, `FUN_00a48790`, `FUN_00a48840`, `FUN_00a47700`, `FUN_00a451b0`, and `FUN_00a45d60`; traced `FUN_00ab6360`/`FUN_00a5a710` call ordering; verified callback slots and destination action rows. Viewer search found no weapon-tame evaluator binding. Bit/field semantics, timer units, clip identity, and visible results remain unknown. Full predicates: `PLAYER_CONTROLLER.md` Sweep60; animation summary: `ANIMATION_FORMAT.md` §7.66; callback rows: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep60.
- Verification: `git diff --check` passed for the five edited specification markdowns; no code tests were run (documentation-only); no commit/push was requested or performed.

## Player animation sweep 61 — grenade-remocon action 53 (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1 — action-local state and weapon change preempt Aim release:** row53 (`pl_act_grenade_remocon_action`, tflags `0x200`) uses `FUN_00ab2240` at callback slot `0x01769e8c`. Nonzero `+0x61f` calls `FUN_00a5ae90` with selector `0x80`→action413 (`pl_act_sliding`) and returns; else req[38] (`+0x4aa`) calls `FUN_00a59c10` with `FUN_00a451b0(3)` and returns; only then does clear Aim req[34] (`+0x4a6`) route to action54. The `+0x61f` meaning is unknown.
- **Discovery 2 — held-Aim gates enter distinct spatial routes before later exits:** `+0x4d9` calls `FUN_00a684e0` with selector4. If clear, `FUN_00a4b220(0x16)` marks byte `+6` of a non-null record at `owner+0x461c+0x16*4`; then `+0x503` calls `FUN_00a684e0` with selector8. The helper resolves the recipient, runs world/path calculations, updates its position/orientation, and dispatches 85/86 (selector4) or 127/128 (selector8) based on `DAT_0151299c < local_74`. Later `+0x4d8` dispatches action84; Fire req[36] (`+0x4a8`) reaches `FUN_00a483c0`. The helper's shared row destinations and Fire fan-out were previously documented (Sweeps 36/39); this sweep adds action53's callback order and gates, not new semantics for the shared helpers.
- Ghidra decompiled/disassembled `FUN_00ab2240` and decompiled `FUN_00a684e0`, `FUN_00a483c0`, `FUN_00a47700`, `FUN_00a5ae90`, and `FUN_00a4b220`; checked callback-table xref from `0x01769e8c` and action rows. Viewer source search found no action-53 evaluator binding. Input producers, byte/record meanings, clip identity, authored timing, and visible behavior remain unresolved. Full branch predicates: `PLAYER_CONTROLLER.md` Sweep61; animation summary: `ANIMATION_FORMAT.md` §7.67; callback map: `ACTION_TABLE.md`; gameplay caveat: `COMBAT_MECHANICS.md` Sweep61.
- Verification: final `git diff --check` passed; no tests run because documentation-only; no staging, commit or push.

## Player animation sweep 62 — attack-ex and go-lying-down callback routes (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Attack-ex rows 347–350:** `FUN_00ab21e0` xrefs at `0x0176a324/0x0176a328/0x0176a32c/0x0176a330`. Recipient `+0x4e68` bit28 gates the callback; then Aim req[34] set dispatches through the existing context helper `FUN_00a47a50`, while Aim clear calls `FUN_00a47840`→action 1. The callback-specific completion/Aim split is new; helper destination mappings were already documented.
- **Go-lying-down rows 353–355:** `FUN_00ab2e30` xrefs at `0x0176a33c/0x0176a340/0x0176a344`. `FUN_005e1800(0x11)`, Fire req[36] clear, a resolved actor/state bit0, and current action 420–422 gate a context-helper route. Otherwise recipient bit28 returns to action 318 through `FUN_00a480b0`; bit28 clear refreshes linked fields through `FUN_00a45da0` and calls `FUN_00a57ae0`. These are native branch facts, not inferred event/input meanings or clip identities.
- Decompiled both callbacks and dispatch helpers; checked table xrefs and destinations. No matching viewer binding was found. All findings remain [STATIC ANALYSIS ONLY]; details: `PLAYER_CONTROLLER.md` Sweep 62, `ANIMATION_FORMAT.md` §7.68, `ACTION_TABLE.md`, and `COMBAT_MECHANICS.md` Sweep 62. No viewer coverage change is claimed.
- Verification: `git diff --check` passed; no tests run because documentation-only; no staging, commit or push.

## Player animation sweep 63 — gadget callback arbitration (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Finding 1 — gadget rows share a callback with different table flags:** action 27 (`pl_act_look_gadget`, flags `0x0`) and action 468 (`pl_act_gadget`, flags `0x20`) both reference `FUN_00ab7780` at `0x01769e24`/`0x0176a508`. The callback does not branch on the row flags; when `player+0x4e68` bit 4 is clear, it first calls `FUN_00ab5a30` and returns if that evaluator reports handled.
- **Finding 2 — remaining path is gated by bit10 then bit4:** after the early handler does not return (or bit4 skips it), `player+0x4e78` bit10 calls `FUN_00a45da0`/`FUN_00a57ae0`; otherwise bit4 set dispatches fixed action456 (`pl_act_motion_ex`) through `FUN_00a49020`, while bit4 clear calls `FUN_00a47700` after selector sanitization. The destination of that call and meanings of these fields remain unknown.
- Decompiled/disassembled `FUN_00ab7780`, `FUN_00ab5a30`, `FUN_00a45d60`, `FUN_00a47700`, and `FUN_00a49020`; checked callback-table xrefs, rows 27/468, and destination 456. Exact viewer-source search found no binding for action 27/468 or `FUN_00ab7780`. No input producers, clip identity, timing, or gameplay meaning is established. Details: `PLAYER_CONTROLLER.md` Sweep 63; `ANIMATION_FORMAT.md` §7.69; `ACTION_TABLE.md`; `COMBAT_MECHANICS.md` Sweep 63.
- Verification: final `git diff --check` passed; no tests run because documentation-only; no staging, commit or push.

## Player animation sweep 64 — weapon-change callback arbitration (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** `FUN_00ab2850` is shared by 40 rows: 26 weapon-change/mode-change actions and 14 weapon-fire actions. Its only local gate is completion bit28; on completion it samples `FUN_00a451b0(3)`, sanitizes with `FUN_00a45d60`, and calls existing context resolver `FUN_00a489e0`. The callback body does not branch on row tflags.
- **Discovery 2:** `FUN_00ab2b40` handles ten weapon-change rows. In order, context mask bits `1`, `2`, or `0x800` paired with clear `uPlIntel` request bytes `+0x4e4/+0x50f`, `+0x4e5/+0x510`, or `+0x530` take early routes through `FUN_00a45d60`/`FUN_00a48b60`; otherwise selected-player bit28 completion reaches `FUN_00a489e0`. Request-base `+0x484` maps the tested bytes to req[96]/req[139], req[97]/req[140], req[172]. Byte/state meanings remain unresolved; shared resolver mapping is cross-referenced to Sweeps 25/34.
- Scanned 705 player callback slots and verified both groups; decompiled the callbacks and shared context resolvers; raw-disassembled both callback entries. Viewer code has generic weapon-change/mode-change and weapon-fire paths, but no exact `ActionId` mapping for these native rows or these predicates. No viewer coverage, clip identity, weapon semantics, or runtime parity is claimed. Full record: `PLAYER_CONTROLLER.md` Sweep 64, `ANIMATION_FORMAT.md` §7.70, `ACTION_TABLE.md`, and `COMBAT_MECHANICS.md` Sweep 64.
- The original single-sweep implementation was later merged into `scripts/re6_sweep.py 64-65` because Sweep65 uses the same 705-row callback table; `scripts/re6_sweep.py 64-65` remains a compatibility entrypoint. The generic callback inventory is still Ghidra Script Manager-only. Original Sweep64 run record: `ghidra-scripts.md`, `/tmp/re6-sweep-64-weapon-actions.log`. No Rust tests were run because viewer code was unchanged; viewer coverage remains 21/23.

## Player animation sweep 65 — cover-wall ready-loop and lying-down turn callbacks (BH6.exe, Ghidra) [STATIC ANALYSIS ONLY]
- **Discovery 1:** `void __thiscall FUN_00abf370(int param_1,undefined4 param_2);` serves cover-wall weapon-ready-loop actions 100/101, 143/144, 193/194, and 232/233. Clear req[34] exits through `FUN_00a47ae0`; otherwise the directional handler runs, then the context-mask/request-byte gates, req[38]/[41]/[37]/[56], and finally req[36]. This differs from Sweep25's `FUN_00abf570` ordering for actions 172/261.
- **Discovery 2:** `void __thiscall FUN_00ab2f70(int param_1,int param_2);` serves lying-down weapon-ready-turn actions 430–432. Its event-31/clear-req[34]/state-selector gate can request get-up actions 446–449 through `FUN_00a5ae10`; the HP and `player+0x4e78` bit-2 mapping is already represented by the viewer helper. If the gate does not dispatch get-up, bit-28 completion reaches action 427, else pose maintenance. Full predicates and exact action groups: `PLAYER_CONTROLLER.md` Sweep 65 and `ANIMATION_FORMAT.md` §7.71.
- **Merged audit:** extended the Sweep64 MCP callback-table audit to Sweep65 because both use the same 705-row player table; the combined script verifies all four callback groups and decompiles 14 callbacks/helpers. Shared table reads/decoders are now in `scripts/re6_sweep.py`, used by the Sweep1-2, Sweep3-4, and Sweep64-65 MCP audits. The old `scripts/re6_sweep.py 64-65` remains a compatibility entrypoint to `scripts/re6_sweep.py 64-65`. The separate 705-player-row Ghidra Script Manager inventory remains distinct because it runs inside Ghidra and uses a different API; 717 is the total action-row count including enemy metadata. Live regression of all three MCP audits passed with no MCP/decompiler/read errors; logs `/tmp/re6-shared-tables-sweep1-2.log`, `/tmp/re6-shared-tables-sweep3-4.log`, `/tmp/re6-shared-tables-sweep64-65.log`; original Sweep65 report `/tmp/re6-sweep64-65-action-audit.log`. Python syntax/CLI, offline table-reader fixture, Markdown local links/whitespace, and `git diff --check` passed. The viewer has only related get-up/prone support, not these full native callback predicates. No coverage, gameplay, clip, or timing claim is made; static analysis only.

## Focused Sweep25-26 residual recheck (2026-10-15) [STATIC ANALYSIS ONLY]

- `scripts/re6_sweep.py 25-26` reverified callback groups for actions 172/261 (`FUN_00abf570`), 419–422 (`FUN_00abf710` after the post-audit Ghidra boundary creation), 588/590 (`FUN_00ab45e0`), and the shared `FUN_00ab3030` damage group, including rows 643/644. It uses shared `scripts/re6_sweep.py` and is separately scoped from the Sweep64/65 combined audit.
- The original expanded run preceded function creation and recorded raw disassembly through `RET 0x4` at `0x00abf928`; the later Script Manager boundary now permits named decompilation. The predicate `FUN_00a4a9e0(1)` remains false when `player+0x4f68 > 5.0`, otherwise true iff `player+0x301c` bit18 is clear. Field names/semantics, selector destinations, and clip timing remain unresolved; a supplemental field-flow trace is below.
- Final live report: `/tmp/re6-sweep25-26-resweep.log`; read-only/static evidence, no viewer or coverage changes.

## Sweep26 predicate integration debrief and field-flow audit (2026-10-15)

- Reviewer concern was valid: the Rust helper `combat::native_mode1_predicate_al` is unit-tested but is not a runtime binding. `Resident Evil 6/re6_archive/examples/play.rs` still derives `can_stand` from its approximate HP state rather than native `+0x4f68`/`+0x301c` inputs; do not wire the helper until raw fields are exposed and mapped in playback snapshots.
- Read-only Ghidra search indexed 50,877 functions: `0x4f68` appears in four bodies; `FUN_00acb940` updates the float, called by `FUN_00ace590`, which then calls `FUN_00a68e30`. `0x301c` appears in 15 bodies; literal `0x301e` has no hits. `FUN_00a4a9e0` is shared (18 code bodies, 28 direct xrefs).
- Concrete whole-word `+0x301c` writer: `void __thiscall FUN_0129b6b0(int param_1,int param_2,char param_3,char param_4,char param_5,char param_6);` copies from `*(param_2+0x10)+0x2e28` when `param_3==0`, from `+0x2e40` when `param_3!=0 && param_4==0`, else from `+0x2e48`; field transitions also update `+0x3020` sentinels and optionally a `+0x30cb8` history ring. `FUN_0129c340` calls it; `FUN_00fdadb0` and `FUN_00fdc680` each call `FUN_0129c340` with their `param_2` state object. High-byte bit25 clear selects `+0x2e28`; otherwise bit26 clear selects `+0x2e40`; otherwise `+0x2e48`. Raw `FUN_00ab2f70` entry shows `EDI=ECX` for the separate `+0x4a6` gate and `ESI=[ESP+0x8]` passed to `FUN_00a4a9e0(1)`. Sync parents pass their state argument through `FUN_0129c340` to the whole-word writer, establishing the same state-pointer role/layout but not the same runtime instance across independent table-dispatched paths. `FUN_00ab2f70` has action-table data references at `0x0176a470/0x0176a474/0x0176a478`; sync parents have only data references at `0x016e9d8c`/`0x016e9dfc`, so no direct code edge ties those dispatches. Source-word gameplay meanings remain unresolved.
- `FUN_00530570` separately logs `error event 0x%x 0x%x 0x%x\n` and writes `+0x301c` from an event record; its only reported xref at `0x0053122d` has no function owner. Do not attribute this writer to Player state. One intermediate script attempt failed with `Function or symbol '0x0053122d' not found.` after mistakenly targeting that callsite as a function; the final script removes that target and records the xref instead.
- `scripts/re6_sweep.py 25-26` logs field-literal queries, writer/caller decompiles, direct xrefs, and raw callsite/entry disassembly. The user-created `FUN_00abf710` boundary was verified through the direct PyGhidra client; the updated audit decompiles it by name, records its four table DATA xrefs, and checks the `c2 04 00` return bytes at `0x00abf928`. Initial recovery report: `/tmp/re6-sweep25-26-recovery-gate-final.log`; post-boundary report: `/tmp/re6-sweep25-26-boundary-followup.log` (PASS, exit 0; 3,752 lines; no errors/traceback). No new sweep count, viewer wiring, coverage, clip, or timing claim.

## Native-game save-crash capture and recovery-gate trace

- To reproduce the new-game-save crash in the **actual game**, launch the game-directory `BH6.exe` (not the Rust viewer/translation) under Wine GDB with `scripts/launch_re6_gdb_crash.sh`. Reproduce the crash; the GDB stop snapshot records `info registers`, `bt full`, and memory around ESP/EBP alongside Wine output. Default log: `/tmp/re6-save-crash-gdb-<timestamp>.log`; optionally pass a log path or set `RE6_GDB_LOG` / `RE6_WINEDEBUG` (`+seh` adds verbose exception tracing). The non-debugger `scripts/launch_re6_with_crash_log.sh` remains available for simple Wine-output capture.
- Latest two-run repro (2026-10-16): `/tmp/re6-save-crash-gdb-20261016-025047.log` exited normally; `/tmp/re6-save-crash-gdb-20261016-025113.log` stopped on SIGSEGV at EIP `0x00000000`. GDB's `bt full` only recovered `#0/#1` at zero. The EBP memory dump contains candidate return `0x028e01a0` at `[EBP+4]`, outside the BH6 image; no caller is identified yet. User reports the existing save is consistently marked corrupt and an internet-downloaded save was also rejected. Treat that as a shared profile/path or compatibility/validation clue, not proof that either particular file is bad; downloaded-save platform/build compatibility is unknown.
- Earlier save-crash follow-up: GDB did not identify the null-execute caller; new-game-save crash remains unverified. Save rejection in the separate new install was resolved by matching the active ALI213 `valve.ini` identity to the rebound save (`SteamUserID=025e4c00`, high word `01100001`); user confirmed it now loads. For the recovery trace, run `scripts/run_recovery_gate_trace.sh` (defaults to `/media/montel/Extreme SSD/Games/Resident Evil 6`; override with `RE6_GAME_ROOT`). Slide while holding Aim through landing to enter action 427, then release Aim to get up; repeat 2–3 times without intentional damage and exit normally. The GDB trace logs to `/tmp/re6-recovery-gate-<timestamp>.jsonl` (or `RE6_GATE_LOG`); it is not a port/viewer test.
- First trace run `/tmp/re6-recovery-gate-20261016-061055.jsonl`: two `mode1_decision_sample` records only—action 411 via `FUN_00ab6650` and action 413 via `FUN_00abf930`; both had native AL=1 and matched the native formula. No action-427 prone sample was captured. Ghidra shows callback `FUN_00ac19c0` (action 427, table entry `0x0176a464`) calls `FUN_00a4a9e0(1)` at `0x00ac1a45`, return PC `0x00ac1a4a`; that callsite was missing from the filter and is now added to `scripts/sweeps.py ("25-26" trace) + scripts/trace_gdb.py` as `FUN_00ac19c0`.
- Second trace `/tmp/re6-recovery-gate-20261016-061738.jsonl` captured one action-427 prone sample via `FUN_00ac19c0`: HP `900`, `+0x4f68=0.0`, `state+0x301c=0x00000100` (bit18 clear), `native_al=1`, matching both the native formula and the viewer's approximate healthy/can-stand result. The mode-1 gate therefore permits the get-up branch on this healthy prone sample; `FUN_00ac19c0` then calls `FUN_00a5ae10`. That selector chooses get-up action 446/447 for HP≥2 by `player+0x4e78` bit2 (bit clear→446, set→447); the trace did not record that bit, so the exact variant is unknown. This is one normal-HP prone sample, not a low-HP boundary test.
- Probe follow-up: `scripts/sweeps.py ("25-26" trace) + scripts/trace_gdb.py` now logs `player+0x4e78` on mode-1 samples and breaks at the four native `FUN_00a5ae10` vcall sites to capture the actual action: `0x00a5ae53`→449, `0x00a5ae5b`→448, `0x00a5ae78`→447, `0x00a5ae80`→446. The selector-call event is filtered to current action 427 and records bit2 plus HP. Launcher requests one Aim-held slide into prone, release Aim to rise, then normal menu exit.
- Follow-up trace `/tmp/re6-recovery-gate-20261016-064425.jsonl` captured action-427 gate `AL=1` and the actual get-up selector call at `0x00a5ae80`: action **446**, HP `900`, `player+0x4e78=0` (bit2 clear), no damage. This confirms the normal-HP/bit-clear branch of the native selector and the complete action-427→get-up path. It does not test low HP, bit2 set, gate-false, or action430–432 callback entry.

## Sweep 66 handoff

- Original player-animation pass; not a resweep-count increment. `/BH6.exe` audit scanned 705 callback rows, confirmed action654/658 groups, and decompiled 16 functions without errors. Detailed branches are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 66; brief format summary is [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.72.
- Sweep32 rows652/653/656 are upstream request paths. Reuse shared [`re6_sweep.py`](../scripts/re6_sweep.py) parsing, but retain the pair-specific Sweep64/65 audit assertions; the separate 705-player-row Ghidra Script Manager triage uses a different API/runtime; 717 is the total action-row count including enemy metadata. No full merge is warranted.
- Command: `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 66 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep66-player-action-audit-final.log 2>&1`. Final report: `/tmp/re6-sweep66-player-action-audit-final.log`. No viewer change; 21/23 remains the scoped viewer-cluster metric. The MCP server itself still has no create-function operation; the user performed the Ghidra Script Manager mutation.

## Sweep 67 handoff

- New original pass: `FUN_00ab2a60` (rows 98/99, 141/142, 191/192, 230/231), `FUN_00ab2ac0` (rows 171/260), and `FUN_00ab1480` (rows 278/284/294/300). The two findings are the ready-begin resolver split and the ready-end flag-to-action map; full predicates are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep 67.
- Live audit PASS: 705 rows, three exact callback groups, 11 named decomp targets. Related Sweep25/56/65 functions were comparison targets. `0x00ab2950` remains an unowned table pointer; do not retry as a Ghidra function.
- Reuse `scripts/re6_sweep.py`; do not merge pair-specific Sweep64/65 expected groups or the separate 705-player-row Script Manager scanner; 717 is the total action-row count including enemy metadata. Command: `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-player-action-audit-final.log 2>&1`. Original pass, no resweep-count or viewer-coverage change.

## Sweep 68 handoff

- User ran `re6_archive/scripts/Ghidra Scripts/create_callback_functions.py` to create boundaries at `0x00ab78e0` and `0x00ab4250` and confirmed saving the project (m00388). Post-save direct PyGhidra confirms both decompile signatures and exact 16/10 DATA callback slots. The legacy Ghidra MCP bridge remains generic 404 after restart/reconnect because `/home/montel/Tools/GhidraMCP/bridge_mcp_ghidra.py` expects REST routes while pointed at the PyGhidra MCP server root instead of `/mcp`; function-name searches fail too, so it is routing, not missing function entities. Project MCP server `local-mcp` is now installed at `http://127.0.0.1:8000/mcp` (25 native tools); use `local-mcp_*` for direct access.
- Initial pass records two distinct callback findings: `FUN_00ab78e0` is a multi-request weapon-fire dispatcher (16 rows); `FUN_00ab4250` is a damage/bound-recovery dispatcher (10 rows) with an event-`0x11` 581/582 route and HP-critical 688 completion path. Existing Sweep22/25/26/29/32/43/66 behavior is comparator evidence, not novel Sweep68 coverage. Full ordered gates are in `PLAYER_CONTROLLER.md` Sweep68.
- Read-only extension of `re6_sweep.py 67-72` scanned 705 slots, asserted all Sweep67 and Sweep68 groups, and decompiled 29 selected callback/helper/comparator functions without errors. Command: `PYTHONPATH=scripts PYTHONDONTWRITEBYTECODE=1 python3 -u scripts/re6_sweep.py 67-72 --binary /BH6.exe --timeout 60 > /tmp/re6-sweep67-68-player-action-audit-final.log 2>&1`; PASS, exit 0; report `/tmp/re6-sweep67-68-player-action-audit-final.log`. Post-save `list_xrefs` verified 16/10 DATA refs from the corresponding callback slots. Viewer search found no binding in `re6_archive/src/combat.rs` or `re6_archive/examples/play.rs`; status remains [STATIC ANALYSIS ONLY], scoped viewer metric 21/23, no resweep count increment.

## Sweep 69 handoff

- Sweep69 adds two [C] [STATIC ANALYSIS ONLY] water-action callback findings from raw disassembly and the verified player callback table: `0x00ab4da0` rows520/521 and `0x00ab4e10` rows523/524. Ordered gates, request offsets, literal 0.5 threshold, Sweep31/Sweep49 comparison boundaries, and unresolved float semantics are in `PLAYER_CONTROLLER.md` Sweep 69. No viewer binding; scoped coverage remains 21/23. This is an initial pass, not a resweep.
- The user ran `scripts/ghidra/create_callback_functions.py` (then at `re6_archive/scripts/Ghidra Scripts/create_callback_functions.py`) in Ghidra with `/BH6.exe` open and saved the project. Direct `local-mcp_decompile_function` succeeds for all five Sweep69–71 boundary targets. The canonical helper was extended with two Sweep72 targets and the user reports running it successfully; both new callbacks now decompile. The Sweep71 and Sweep72 combined full audits passed; Sweep72 scanned 705 slots, matched 13 groups, and produced 54 signatures with no errors. See `ghidra-scripts.md`.
- The existing `scripts/re6_sweep.py 67-72` was extended through Sweep71 and has a `--groups-only` option for use before function-boundary creation. The Sweep69 and Sweep70 row-only runs passed; Sweep71's combined run is recorded in `ghidra-scripts.md`. The separate 705-player-row Ghidra Script Manager inventory remains a different runtime/tool; 717 is the total action-row count including enemy metadata.

## Sweep 71 handoff

- New original pass: `FUN_00ab7710` (rows25/28/467/469) and `0x00ab8eb0` (rows106/149/199/238). The first gives shared `FUN_00ab5a30` request handling priority, then uses completion bit28 and `+0x4e68` bit4 to request action456 or action1. The second handles req[34], req[40], directional request helper `FUN_00ab6360(...,1)`, and completion through `FUN_00a48730`; exact branch order and unresolved field meanings are in `PLAYER_CONTROLLER.md` Sweep71. Related Sweeps22/56/63 are comparisons, not duplicates.
- Both findings are [C] [STATIC ANALYSIS ONLY]; no viewer binding was found, and coverage remains 21/23. The second callback's DATA refs and complete raw body were checked; its function boundary is now created and direct decompilation succeeds after the user ran/saved the combined helper. The full audit without `--groups-only` passed on 2026-10-15; Sweep71 and the Sweep69/70 decompilation follow-up are complete. See `/tmp/re6-sweep67-71-full-final.log` and `ghidra-scripts.md`.
- `scripts/re6_sweep.py 67-72` now asserts the two Sweep71 groups and includes both callbacks plus the relevant helper/comparator decomp targets. Sweep71 is an initial pass, not a resweep; no Rust changes/tests or coverage update.

## Sweep 72 handoff

- New original pass: dash-wall-stop callback `0x00ab0ff0` for rows12/15/18 and climb callback `0x00ab5610` for rows560/563/564. Both findings are [C] [STATIC ANALYSIS ONLY]; callback table DATA refs and complete raw disassembly through `RET 4` are verified. The user ran the shared metadata-only boundary script successfully, and direct decompilation now succeeds for both functions. Exact branch order, helper routes, and unresolved float/context meanings are in `PLAYER_CONTROLLER.md` Sweep 72.
- Novelty was checked against S30/S54 climb, S55 cover-walk, S61 spatial, S62 attack-ex, S69–71, and callback-address citations. A first scan falsely ranked abbreviated `0xabfc40`; the address normalization fix was tested against abbreviated/full forms with token boundaries. Corrected scan: 42 uncited candidate groups; textual novelty remains heuristic, not proof.
- `scripts/re6_sweep.py 67-72` now spans S67–72. The shared Ghidra boundary helper has seven targets; the user reports it ran successfully, and direct MCP decompilation now succeeds for both new callbacks (`void __thiscall FUN_00ab0ff0(int param_1,int param_2);`, `void FUN_00ab5610(int param_1);`). Group-only audit PASS: 705 player slots scanned, all 13 expected Sweep67–72 groups matched; log `/tmp/re6-sweep67-72-groups-final.log`, recorded in `ghidra-scripts.md`/`RESWEEPS.md`. The Ghidra-hosted `scripts/ghidra/re6_animation_callback_sweep.py` inventory still requires a manual Script Manager rerun; its unsigned callback pointer now uses `toAddr("0x%08x" % callback_value)` after the user-reported `OverflowError: Cannot convert value to Java int`. The full combined MCP audit passed (705 slots, 13 groups, 54 signatures, no errors). No viewer binding is known; coverage remains 21/23. All Ghidra scripts are now under `scripts/ghidra/`; standalone CPython/MCP tools remain under `scripts/`.

## Sweep 73 handoff (2026-10-16)

- Picked from the top of `PLAYER_ANIMATION_COVERAGE.md` (no S/D/V): dash turn 9/10 `0x00ab0fb0` and back-step 21–23 `0x00ab76d0`, both raw code without Ghidra functions; walk 5 `FUN_00ab7620` and dash-stop 11 `FUN_00ab7680` added as comparison groups. Findings in `ANIMATION_FORMAT.md` §7.79: dash turn holds while req[9]/req[10] set and exits to action 1 with no bit-28 gate and no arbiter; back-step runs `FUN_00ab5a30` then req[0] → action 1 with none of the `FUN_00a45aa0`/`FUN_00a45a40` gates. `re6_sweep.py 73` PASS (full run, `/tmp/sweep73.txt`).
- Tooling added while doing it: `re6_sweep.py --rows/--decompile/--disasm ADDR[:N]/--xrefs` ad-hoc exploration (no throwaway heredocs; DATA refs no longer "resolved" as callers); `trace_gdb.py` probe `fields` accept `(name, register, offset, kind)` so probes can read uPlIntel request bytes, not just player fields (mock test passes). `create_callback_functions.py` gained the two Sweep 73 targets — run it in the GUI, then the callbacks decompile by name.
- Open: `run_trace.sh 73` in game (dash → flick back → release; back-step → release); viewer binding for 9/10/21–23.

## Sweep 74 handoff (2026-10-16)

- New static-only pass selected two top uncovered groups: weapon-tame-loop rows276/282/292/298 callback `0x00ab1310`, and cover-wall weapon-ready-begin rows277/283/293/299 callback `0x00ab14e0`. PyGhidra live table groups and DATA slots verified; complete bytes and raw disassembly were pinned because Ghidra had no function boundaries. Detailed predicates are in [PLAYER_CONTROLLER.md](PLAYER_CONTROLLER.md) Sweep74; format/gameplay summaries in [ANIMATION_FORMAT.md](ANIMATION_FORMAT.md) §7.80 and [COMBAT_MECHANICS.md](COMBAT_MECHANICS.md) Sweep74.
- `python3 scripts/re6_sweep.py --groups-only 74` PASS (`/tmp/sweep74-cheap.txt`); `python3 scripts/re6_sweep.py 74` PASS (`/tmp/sweep74-full.txt`), decompiling the shared selector/dispatch helpers. Full predicates: first callback uses eligibility `+0x4e78` bit11 AND `+0x4e74` bit5 before bit28 completion routes actions 278/300/284; absent either, bit12/bit19 routes 274/296/280 without completion. Second callback uses bit28 directly and bit12/bit19 routes 275/297/281. Both have separate `+0x4a6==0` resolver paths. No bit producer, semantic identity, clip/timing, or in-game behavior is claimed.
- `scripts/ghidra/create_callback_functions.py` now lists both unbounded callbacks for a future metadata-only Ghidra GUI run. No viewer binding exists/was found; no viewer code/tests or coverage behavior changed. Static-only findings do not increase executable coverage.

## Sweep 75 handoff (2026-10-16)

- Took the top two coverage-queue groups: cover_wall_walk 92/93/134/135 (`0x00abeaa0`) and water 518/532/550 (`0x00ab4d00`); both raw (no Ghidra function). `python3 scripts/re6_sweep.py --binary /BH6.exe 75` PASS (`/tmp/s75_run.txt`). Findings: water rows are an ungated hold arbiter (520>526>527), with 526/527 presetting ±179° target yaw in `FUN_00a47660`; cover walk is request-held (no bit28), opposite direction → hand change 91/133, release → cover loop 87/129, ready requests via newly documented `FUN_00a5a8b0` 120° gate. Docs: PLAYER_CONTROLLER Sweep75, ANIMATION_FORMAT §7.81, ACTION_TABLE, COMBAT_MECHANICS.
- `create_callback_functions.py` gained both targets (run in GUI). Open: producers of req[92]/[93]/[134]/[135] (stick direction vs cover side), `+0x5074`/`+0x50a0` meaning; viewer binding — cover-walk loop is a good candidate for a pure `combat.rs` function next to `cover_dive_request`.

## Sweep 73 Bevy locomotion binding

- Viewer status is [PARTIAL]. In `re6_archive/examples/play.rs`, dash-turn actions 9/10 bind to paired BhB clip 44 and use authored root yaw; action 10 mirrors the clip to reverse its -180° turn. The viewer's current 9/10 choice still uses an input-side approximation. `FUN_00a45d60` reads `player+0x4e88`, but raw call-frame evidence does not yet explain the native 9/10 selection (details below). Back-step binds only to action 21 using paired BhA clip 82; 22/23 remain catalog entries but have no player-arbiter entry established. Back-step handoff uses the modeled subset `combat::common_request_arbiter`, not `InterruptPolicy::Always`; it hands off to action 1 when the backward request releases. The 135° rear-entry cone remains unverified; do not implement it as native behavior without evidence or explicit developer approval.
- Root-motion probe measured BhA82 as 71 frames, loop frame 0, -150.7 cm Z; BhB44 as 78 frames, -179.9° yaw, with B44 mirrored for the other turn direction. Native request producers (including what input creates req[9]/req[10]/req[21]) and any 22/23 entry remain unidentified; the viewer's 9/10 selector and 135° rear-entry cone are not native-verified. In-game trace `scripts/run_trace.sh 73` remains outstanding.
- Verification: `cargo test --example play sweep73_locomotion_actions_bind_and_exit_on_input_release` PASS (1 test); `cargo test --lib gun_emplacement_ready_and_fire_evaluators_follow_request_and_object_gates` PASS (1 test); `git diff --check` PASS. `cargo fmt --check` fails on existing formatting differences across the dirty repository; focused `rustfmt --check` for `examples/play.rs` reports only existing differences at lines 4291 and 7904. Preserve unrelated worktree changes. Source changes: `re6_archive/examples/play.rs`, `re6_archive/src/combat.rs`.

## Sweep 73 follow-up — native evidence replacing viewer guesses (2026-10-16) [C/P] [PARTIAL]

- **Boundaries:** user ran `scripts/ghidra/create_callback_functions.py` (no errors), saved and reopened `/BH6.exe`. Verified via `re6_sweep.py --binary /BH6.exe --decompile` + local-mcp: `FUN_00ab0fb0`, `FUN_00ab76d0` (Sweep73), `FUN_00ab1310`, `FUN_00ab14e0` (Sweep74), `FUN_00ab4d00`, `FUN_00abeaa0` (Sweep75) all decompile. Sweep73 Ghidra follow-up closed.
- **Arbiter `FUN_00ab5a30` decompiled (literal search `0x48d`)** — this is the native back-step/common arbiter, not "accept any request". Order: req `+0x4aa`→`FUN_00a59c10`, `+0x4c1`→`FUN_00a48680`, `+0x4bf`/`+0x4bc`→`FUN_00a5a350`; then if `+0x503==0` and `player+0x4e68` bit8 clear: `+0x4ad`, `+0x49f`(≠act27), `+0x487`→act3, `+0x49e`, `+0x4a1..+0x4a4`→acts29–32, `+0x727/+0x72a`→675/678, `+0x6e6`→610/617; then `+0x728`→676; **req[9] `+0x48d` && act≠9 and req[10] `+0x48e` && act≠10 each call `FUN_00a45d60(player)` then `FUN_00a479b0`**. The helper returns `player+0x4e88` if `<8`, else 0; at these callsites that value is pushed as `FUN_00a479b0`'s second stack argument and used by `FUN_00590b00`. The third argument is the earlier constant 1 (req[9]) or 2 (req[10]); `FUN_00a479b0`'s body tests that argument against zero and dispatches 9 only for 0, otherwise 10. Thus both callsites appear to dispatch 10 under the decompiled prototype, which conflicts with a straightforward interpretation of the req[9]/req[10] self-action guards. **The 9/10 call-frame/prototype interpretation is unresolved; do not claim the selector byte chooses the action or infer a req-byte→action mapping.** Then `+0x61f`, `+0x4d9`; then (if act≠37) **req[21] `+0x499` && act≠21 && !`FUN_00a4a980()` → `FUN_00a47a20` → action 21 only** (`FUN_00a4a980` = act==4 with `+0x5048`∈{10,12}); `+0x4b6`, `+0x4b8/9`, `+0x4a5`, `+0x48c`→dash 8, `+0x488`→act4 (blocked while req[21] set), `+0x4a9`, `+0x486`, `+0x601`, `+0x667`, `+0x4ae`; else return 0. Fallthrough when `+0x503`≠0 → `FUN_00a684e0(8)`.
- **Consequences for the viewer guesses:** (a) the `FUN_00a45d60` result is the recipient argument for `FUN_00590b00`; callsite constants 1 and 2 occupy `FUN_00a479b0`'s tested third argument, and both are nonzero. The callee/prototype interpretation therefore appears to dispatch 10 for both request paths, an unresolved mismatch with the action guards. Native side selection and the writer/meaning of `+0x4e88` remain unknown; the viewer's 9/10 input choice is not confirmed. (b) The player arbiter enters **only action 21**; no path to 22/23 (`+0x49a/+0x49b` appear only in non-player class `FUN_00aa20b0`), so the viewer's 21/22/23 cone split is unsupported. (c) `InterruptPolicy::Always` overstated preemption and has been replaced with the ordered modeled subset; native dash-turn 9/10 uses no common arbiter.
- **ABI resolved (2026-10-16 follow-up) [STATIC ANALYSIS ONLY]:** `FUN_00590b00` is callee-cleanup (`ret 0x4` at `0x00590b0b`), so `FUN_00a479b0`'s `cmp dword ptr [esp+0xc],0` at `0x00a479c6` reads the caller's third argument, the pushed constant 1 (req[9], `0x00ab5e58`) or 2 (req[10], `0x00ab5e8f`); both are nonzero, so **both arbiter paths request action 10**. There is no ABI mismatch: the decompiled prototype was right. The player arbiter never requests action 9 (its only two direct callers are those sites; other `vt+0xb8(9,…)` literals are in non-player FSMs `FUN_00c56xxx`/`FUN_00be0dc0`/`FUN_00b7e7d0`/`FUN_0092c670`). The constants 1/2 equal action rows 9/10's param column (`0x1`/`0x2`) but `FUN_00a479b0` does not forward them. Pinned: `re6_sweep.py 73` bytes steps. Still unknown: whether anything else enters action 9 for the player, and which side/clip action 10 plays.
- **Static follow-up result:** disassembly/decompilation resolved the helper body and exposed the call-frame mismatch above, but did not resolve native 9/10 selection. Searches for exact `0x48d`, `0x48e`, `0x499`, and `0x4e88` literals produced noisy unrelated field hits and did not establish request/field writers; further producer identification remains open.
- **Still unknown:** the `FUN_00a479b0` call ABI/prototype discrepancy and actual native 9/10 mapping; the input→request producer for `uPlIntel+0x48d/+0x48e/+0x499` (including stick-angle/sprint predicates); the writer and gameplay meaning of `player+0x4e88`; any player entry to 22/23; `+0x503` and `+0x4e68` bit8 meaning; and runtime behavior/clip identity beyond the viewer's asset-based hypotheses.

## Forward plan to bring Sweep 73 locomotion to fruition

1. **[DONE 2026-10-16]** **Correct the binding to the proven parts** (play.rs): route back-step entry to 21 only; replace `InterruptPolicy::Always` with a pure `combat.rs` fn mirroring `FUN_00ab5a30`'s ordered request list (only for requests the viewer models; unmodeled ones stay absent, documented); keep dash-turn with no arbiter. Update the Sweep73 test to assert these.
2. **Resolve remaining unknowns** (per No-guess protocol): (a) continue static query/xref or controlled write-watch for producers of `uPlIntel+0x48d/+0x48e/+0x499` and `player+0x4e88`; (b) identify any player-side entry to 22/23 (their callback slots are `0x01769e10/0x01769e14`; the arbiter path to `FUN_00a47a20` selects 21 only); (c) resolve `FUN_00a479b0`'s actual call ABI/prototype at both sites before deriving 9/10 behavior; request developer/in-game observations for native input and rear-entry behavior. Do not substitute plausible input predicates for missing evidence.
3. **In-game trace** `scripts/run_trace.sh 73` (log req9/req10/req0/req21, act id, `flags_4e68`) to confirm the no-completion-gate exits.
4. **[DONE 2026-10-16] Docs/coverage hygiene:** updated `PLAYER_CONTROLLER.md`, `ACTION_TABLE.md`, `COMBAT_MECHANICS.md`, `ANIMATION_FORMAT.md` §7.79, `ghidra-scripts.md`, and this handoff with verified selector evidence and explicit unknowns; regenerated `PLAYER_ANIMATION_COVERAGE.md` with `python3 scripts/coverage.py`.
5. **Close-out:** focused `cargo test`, `rustfmt --check examples/play.rs` (pre-existing diffs at ~4302/~7915 are out of scope), `git diff --check`; only then consider [IMPLEMENTED].

## Sweep 73 forward-plan step 1 done — binding corrected to proven parts (2026-10-16) [C/P] [PARTIAL]

- `re6_archive/src/combat.rs`: new pure `common_request_arbiter(requested, current, flags_4e68, phase_5048, ready_veto) -> Option<ActionId>` mirroring `FUN_00ab5a30` order/guards (38,61,59 → [4e68 bit8 clear] 41,27,3,26,29–32,675,678,610/617 → 676,9,10,411,85,84 → [cur≠37] 21 (!`FUN_00a4a980`), 33 (bit2 clear && !ready_veto), 56,8,4,37,2 → 381,483,42). Omitted/documented: 50, 52/53, `+0x503` spatial branch (assumed clear). Test `common_request_arbiter_follows_native_order_and_guards` (fire 36 cannot preempt; self-reentry/guard cases).
- `re6_archive/examples/play.rs`: `back_step_action` removed → `BACK_STEP_REQUEST = ActionId(21)` (22/23 have no player arbiter path; still in catalog but unreachable). `action_manager` `back_step_preempt` (any catalog request) replaced by `back_step_winner` = `common_request_arbiter(...)`, `ready_veto=false`, phase = `locomotion_phase.0`; winner clears `body_action` and `requests.retain(... == winner)` for that actor. Dash turn still has no arbiter (native `0x00ab0fb0` exits only via req[9]/[10] clear → action 1).
- Remaining PLACEHOLDERs (commented `// PLACEHOLDER (pending developer approval)` in play.rs, need approval or evidence): 135° rear cone (`BACKWARD_INPUT_ANGLE_DEG`). The 9/10 side selection is resolved (2026-10-16): the viewer now always requests action 10 (`DASH_TURN_REQUEST`, native) and `combat::common_request_arbiter` maps req[9] → action 10; only the clip mirror side remains an approved placeholder (`dash_turn_mirrored`, `// PLACEHOLDER (approved 2026-10-16)`).
- Checks: `cargo test --lib` 97 pass; `cargo test --example play` 49 pass; `git diff --check` clean; rustfmt only pre-existing hunks (play.rs ~4302 and ~7915).
- Developer decision (2026-10-16): resolve the PLACEHOLDERs with static Ghidra queries first (forward-plan step 2a/2b: `FUN_00ab5a30` disasm around req[9]/[10] → `FUN_00a479b0` side arg; producer of +0x48d/+0x48e/+0x499), then docs + coverage hygiene (step 4). Trace (step 3) not requested yet.

## Local REA tooling setup (Pi, project-scoped)

- `Resident Evil 6/.pi/mcp.json` now preserves the existing `pyghidra-mcp` HTTP server and adds REA as `npx -y rea-agents@6.5.0 mcp`, with `exposure: deferred` (207-tool catalog) and a 450-second per-request timeout. Version is pinned; no npm project dependency was added.
- Bundled REA v42 skill is installed under `Resident Evil 6/.agents/skills/reverse-engineer-anything/`.
- Node v24.19.0 meets REA's runtime requirement. MCP startup was validated in an isolated temporary Pi config: connected and listed all 207 tools with no errors.
- **Project trust still required:** Pi currently ignores this project's `.pi/mcp.json` and `.agents/skills/` until the user starts Pi from this `Resident Evil 6` project and grants project trust. Then reload/restart the session. Do not bypass or modify Pi's trust store.
- REA doctor detects local Ghidra 11.3.2, but REA 6.5.0's Ghidra provider accepts 12.1.x (verified 12.1.4) only. Do not install/upgrade it automatically; keep using the existing `pyghidra-mcp` for current Ghidra 11.3.2 workflows. Other REA tools can connect independently; unavailable providers are task-specific.
- **Usage verdict (2026-10-16): REA is not used in this project's pipeline.** Re-checked `npx -y rea-agents@6.5.0 doctor --json`: Ghidra provider `available=False` (`unsupported_version`: 11.3.2 vs required 12.1.x); IDA not configured. Its only relevant capability (native decompile/xrefs of `BH6.exe`) is therefore unavailable, and the provider-free tools (PE resources, JS/APK/packet/firmware, one-shot GDB) duplicate or don't apply to `re6_sweep.py`/`trace_gdb.py`. No REA analysis has been run; no findings cite REA. Only revisit if Ghidra 12.1.x is installed side-by-side and a second decompiler opinion is wanted (e.g. the `FUN_00a479b0` 9/10 prototype conflict).
- **Skill location:** keep `.agents/skills/reverse-engineer-anything/` and `.pi/mcp.json` here in the project repo (not the parent `Decomp/` folder, not the game install `/media/montel/Extreme SSD/Games/Resident Evil 6`). Pi discovers project `.agents/skills/` from the cwd up to the repo root, so it loads only when Pi is started inside `Resident Evil 6/`; sessions started from `Decomp/` see neither the skill nor the `rea` server. That is acceptable given the verdict above; no move needed.

## Context and continuation discipline

To avoid wasting user time and tokens on long investigations:
- Treat this handoff and existing compressed summaries as the working record. Search summaries first; restore only the smallest range needed. Do not repeatedly uncompress broad history to recover details already recorded here.
- Keep one concise status: active request/ref, completed versus pending work, exact paths/logs, and the next action. Read only the relevant file ranges once; retain patch anchors and batch independent edits/checks.
- Do not repeat successful audits or validations, or issue compress/read cycles when there is little reclaimable context. If a range or edit anchor fails, do one targeted recovery, then continue.
- When the user says “finish,” stop exploring once the requested deliverables and focused checks are complete; report results, limitations, and checks concisely.

## Sweep 73 in-game trace — log locations and run status (2026-10-16)

- **Where trace logs go (updated 2026-10-16 18:40, Part A):** `scripts/run_trace.sh KEY...` writes a per-run `/tmp/re6-trace-<keys>-<YYYYmmdd-HHMMSS>.jsonl` + same-stem `.gdb.log`, refreshes the `/tmp/re6-trace-latest.jsonl`/`.gdb.log` symlinks, and on exit copies both into `traces/` (`.gdb.txt`). `RE6_TRACE_LOG` overrides the path (no symlink); `RE6_TRACE_NO_COPY=1` skips the copy. No key → traces ALL sweeps with a trace block (currently `25-26 73`), printed as `No sweep key given -> tracing ALL trace sweeps: ...`. `re6_sweep.py` writes no trace log; it only validates probe addresses (`--groups-only KEY`). Probe definitions: `scripts/sweeps.py` key `"73"` → `"trace"` (`0x00AB0FD4` dash-turn exit, actions 9/10, `req9` ecx+0x48D / `req10` ecx+0x48E; `0x00AB76F7` back-step exit, actions 21–23, `req0` esi+0x484; each logs action and `flags_4e68`). `/tmp` is not persistent—copy any good log into the repo before reboot.
- **Run at 17:12–17:14 was NOT a Sweep 73 run.** `/tmp/re6-trace-latest.jsonl` header: `"sweeps":["25-26"]`, 5 probes (recovery predicate + get-up selectors); `trace_ended` exit 0, `records: 0`; gdb log shows `[trace] 5 probes from sweeps ['25-26']`, inferior exited normally, no `debugger_stop`. Cause: `run_trace.sh` was launched without a key and defaults to `25-26`. Infra was healthy; the data is simply for the wrong sweep. **Sweep 73 trace remains outstanding** — rerun with the key: `RE6_TRACE_LOG="/tmp/re6-sweep73-$(date +%Y%m%d-%H%M%S).jsonl" bash scripts/run_trace.sh 73` and confirm the header lists `"sweeps":["73"]`.
- **User in-game observation (unverified hypothesis, not evidence):** the user found the turn hard to trigger and suspects it is a rare animation that occurs when pressing the cover/duck button clumsily near a wall that cannot be taken cover on. This was not captured by any probe. It conflicts with the current dash-turn label (BhB44, -179.9° yaw, sprint flick-back), so treat it as a lead for the req[9]/[10] producer question: on the next `run_trace.sh 73` run, try both sprint flick-back and cover-press at a non-cover wall, and note which input produced each logged event.

## Sweep 76 handoff (2026-10-16)

- Took the top two coverage-queue groups: gadget 24/466 (`0x00ab1150`) and weapon_tame_loop 273/308 (`0x00ab15b0`); both raw (no Ghidra function). `python3 scripts/re6_sweep.py --binary /BH6.exe 76` and `--groups-only 76` PASS.
- Findings [C] [STATIC ANALYSIS ONLY]: gadget holds on req[24] (`+0x49c`) and exits immediately on clear (bit4 → motion_ex 456 via `FUN_00a49020`, else 25); no bit28 gate. Weapon-tame-loop 273/308: `+0x4a6`-zero flag routing (bits12/13 → `FUN_00a48790`, bit4 → 427, else `FUN_00a47ae0`), request chain req[85]/[127]/[411]/[421]/[422], then layer-2 frame `+0x67c >= 21.0` and not (`+0x4e78`b11 & `+0x4e74`b5) → switch on `+0xf58`: 273 → 271/272 (`FUN_00a6de00`), 308 → 306/307; higher ID when `DAT_017d0468+0xd8 <= +0x4f8c`; pose maintenance always after. Details in PLAYER_CONTROLLER.md "Sweep 76", ANIMATION_FORMAT.md §7.82.
- Tooling note: MCP `disassemble` on an address with no code units returns the next defined function's listing without error. `re6_sweep.py --disasm` now auto-falls back to objdump on raw bytes, and `--hex ADDR:SIZE` prints pinnable bytes — see “Disassembling callbacks without a Ghidra function” near the top of this file.
- `create_callback_functions.py` gained both targets (user must run in Ghidra GUI, save). Open: producers of req[24] and `+0x4a6`; bit4/12/13 semantics; viewer binding (none). Sweep 73 in-game trace (`scripts/run_trace.sh 73`) still outstanding.

### Sweep 73 follow-up: dash-turn 9/10 ABI resolved + viewer bound (2026-10-16)

- **Finding [STATIC ANALYSIS ONLY → viewer bound, see below]:** `FUN_00590b00` returns with `ret 0x4` (`0x00590b0b`), so inside `FUN_00a479b0` the test `cmp dword ptr [esp+0xc],0` (`0x00a479c6`) reads the caller's third argument: constant 1 for req[9] (`push 1` at `0x00ab5e58`) and 2 for req[10] (`0x00ab5e8f`). Both are nonzero, so the player arbiter `FUN_00ab5a30` requests **action 10** for either request byte; action 9 is never requested for the player (only 2 direct callers; other `vt+0xb8(9,…)` literals belong to non-player FSMs). Pinned as `bytes` steps in `re6_sweep.py 73` (PASS).
- **Viewer [PARTIAL]:** `re6_archive/examples/play.rs` `DASH_TURN_REQUEST = ActionId(10)` replaces `dash_turn_action`; `re6_archive/src/combat.rs` `common_request_arbiter` maps a req[9] hit to action 10 (test `common_request_arbiter_follows_native_order_and_guards`: `arb(&[9], 21, 0, 0) == Some(ActionId(10))`). Developer approved (2026-10-16) keeping the old visual side as a placeholder.
- **Open guesses:** `dash_turn_mirrored` (clip mirror side; `// PLACEHOLDER (approved 2026-10-16)`, the old behaviour: mirror when the stick angle ≥ 0), `BACKWARD_INPUT_ANGLE_DEG` 135° cone. The Sweep 73 trace should now show action 10 at the dash-turn exit for **both** turn directions; a 9 there would contradict this finding.

## NEXT TASK (2026-10-16 18:35): fix `run_trace.sh` + trace the user's "stick-down + L3 → spin" theory

**User report (live game, unverified):** "push downwards on the stick and then you click it [L3], and it makes the camera spin and the character turn." User will retest in game once the trace is fixed. Note PLAYER_CONTROLLER.md:277 lists **L3 = Sprint** (also Shift / pad A), so "stick back + L3" may be *sprint while reversing* — it could reach dash turn 10 (Sweep 73) or slide-turn 415 (Sweep 20); the trace must tell which.

**What the 18:28–18:30 run actually captured** (copied to `traces/2026-10-16-1830-slide-turn-415-incidental.jsonl` + `.gdb.txt`; `/tmp` copies get overwritten):
- Header `"sweeps":["25-26"]` again — the script was launched **without a key** and silently defaulted to 25-26. Not a Sweep 73 run; no 73 / 415-specific probe was armed.
- Infra healthy: `trace_ended` exit 0, `records:1`, no `debugger_stop`.
- The one record is incidental: the 25-26 recovery-predicate probe fires at return site `0x00abfba6` = `FUN_00abfb20`, which is the **action 415 (`pl_act_sliding_turn`) evaluator**. Record: `action_f58=415`, HP 900, `flags_4e68=0x20200014` (bit4 low posture, bit2 weapon-raised — matches 415 init `FUN_00dca570`), `flags_4e78=0`, AL=1; `repeat_count` 2. So **the game really entered action 415 at least once during the session** [C for "415 occurred"]. It does **not** show the previous action, the input, or whether it started from standing or from a slide 411.
- Static recap (PLAYER_CONTROLLER.md ~1512–1560): 415 is entered via `FUN_00a5ae90(player, idx, 0x20000)`; documented caller is slide evaluator `FUN_00abf930` (411/412/413) on `req[415]` (= `uPlIntel+0x484+415` = **`+0x623`**, verify) only inside coll0 event bit31 (clip 200 frames 30–60). `FUN_00a5ae90` is *also* called from the common arbiter `FUN_00ab5a30` at `0x00ab5ead` and from ready/aim evaluators — check which flags those pass before assuming 415 is slide-only. Producer `FUN_00ac1c00` compares `|angle| >= cfg+0x60` at `0x00ac4cb4`; `FUN_00b25040` initialises a `cfg+0x60 = 135°` — **confirm it is the same cfg object** before claiming the 415 threshold is 135°.

### Part A — fix the trace runner — **DONE 2026-10-16 18:40**
**Result:** `scripts/run_trace.sh` no longer silently defaults to 25-26 (no key → all trace sweeps, announced; changed 18:55 after the user found the key-required version "wont run"); per-run log names + `latest` symlinks; banner `=== Tracing sweeps: <keys> ===`; auto-copy to `traces/`; warns if the log lacks `trace_ended`; exit status = winedbg pipeline status. Verified: `bash -n`; no-arg exit 1, `--list` exit 0, bad key exit 1; fake-`winedbg`/`winepath` launch (`73 25-26`) produced log, symlinks, `traces/` copies, exit 0 (artifacts removed); `/tmp/mockgdb_test.py scripts` OK; `re6_sweep.py --groups-only 25-26` PASS, `73` PASS. `trace_gdb.py` unchanged. Next: Part B.

_Original plan:_
1. `scripts/run_trace.sh`: **remove the silent `set -- 25-26` default.** With no key: print `--list` and exit 1 (or require an explicit key). This is the root cause of two wasted runs (17:12 and 18:28).
2. Default log name per run, not shared: e.g. `/tmp/re6-trace-<keys>-<YYYYmmdd-HHMMSS>.jsonl` (+ `.gdb.log`), and keep/refresh a `/tmp/re6-trace-latest.jsonl` symlink. Print the resolved keys + log path before launch and have `trace_gdb.py` print `[trace] N probes from sweeps [...]` (already does) — tell the user to check it.
3. Optional but useful: at `trace_ended`, auto-copy the log into `traces/` (repo, `.txt` suffix for the gdb log because `*.log` is gitignored).
4. Re-run the mock test (`/tmp/mockgdb_test.py scripts` — recreate if `/tmp` was wiped) and `python3 scripts/re6_sweep.py --groups-only <key>` for every traced key. Update the `run_trace.sh` header comment, `ghidra-scripts.md` index, and the "Sweep 73 in-game trace" section above.

### Part B — add a slide-turn/L3 trace block (new `sweeps.py` key, e.g. `"20-415"`)
Goal: one session that distinguishes (a) standing stick-back + L3, (b) sprint then stick-back + L3, (c) slide 411 then stick-back during frames 30–60. Probes to add (validate every PC with `re6_sweep.py --disasm`/`--groups-only` first; follow the no-guess protocol — do not invent addresses):
- **415 entry**: `at` the `FUN_00a5ae90` entry, logging `action_f58` (= *previous* action, since it hasn't switched yet), the flags arg (`[esp+8]`/stack — check calling convention), and the return address to identify the caller (`FUN_00abf930` vs `FUN_00ab5a30` 0x00ab5ead vs aim evaluators). If `trace_gdb.py` can't log the return address / stack args for an `at` probe, extend it (small: read `[esp]`, `[esp+4]`…).
- **req[415] seen by slide evaluator**: `at` the `FUN_00abf930` bit31 branch that tests req[415]; field `req415` = `ecx`/`uPlIntel` `+0x623` u8, plus layer-0 frame if the offset is known; `actions:[411,412,413]`.
- **415 evaluator activity**: the existing `0x00abfba6` site already logs 415; add an `at` on `FUN_00abfb20` entry with `actions:[415]` so every 415 instance logs once even if the recovery call isn't reached.
- **Dash-turn comparison**: include key `73` in the same run (`run_trace.sh 73 20-415`) so a dash turn (action 10, exit `0x00AB0FD4`) is distinguishable from 415. Sweep 73's finding predicts action **10** (never 9) for both directions — a 9 contradicts it.
- **Input** (best effort): log `req[8]` dash/sprint (`+0x48c`), `req[4]` (`+0x488`), and the producer's stick angle at `0x00ac4cb4` if a register holds it. If the sprint/L3 bit has no known offset, say so and rely on the user's notes per trial — don't guess an offset.
- Trace prompt for the user (put it in the `"prompt"` field): *Trial 1:* stand still, hold stick back, click L3, release; wait 2 s. *Trial 2:* sprint forward, pull stick back + click L3. *Trial 3:* sprint, slide (Aim not held), pull stick back during the slide. Repeat each twice; note which ones spun. Menu exit (never force-kill).

### Part C — after the user's run
- Read the header (`"sweeps"` must list the new key and 73), then map each record to a trial. Record results in `PLAYER_CONTROLLER.md` (Sweep 20 slide-turn section and Sweep 73), `COMBAT_MECHANICS.md`, `ANIMATION_FORMAT.md` §7.27, this handoff, and `BUG_INVESTIGATIONS.md` (the runner default bug). Separate trace evidence from static inference.
- Viewer impact: viewer action 415 is [IMPLEMENTED] only from slide 411 (BhB44/45). If the trace shows 415 entered from a non-slide action (e.g. via `FUN_00ab5a30` 0x00ab5ead), that is a new native route — present it to the developer before wiring (no-guess protocol). Same for any L3/stick-back producer of req[9]/[10]/[415].
- Repo state at handoff: HEAD `2d54544`; worktree has unrelated `M SmartSteamEmu.ini`, untracked `.agents/`, and the new `traces/` folder (evidence copies). No code changed in this handoff pass.

### Retest run 2026-10-16 18:55–18:57 (`traces/re6-trace-25-26_73-20261016-185507.{jsonl,gdb.txt}`)
- Runner fix confirmed live: header `"sweeps":["25-26","73"]`, 7 probes, `trace_ended` exit 0, `records:2`, no `debugger_stop`. Session ≈108 s.
- User did the three trials a few seconds apart, no damage, slide trial last. User note: trial 3 (sprint → slide → stick back during slide) is **the slide/slide-turn feature already ported to the Bevy viewer**.
- Only records (+83 s, i.e. near the end = trial 3): `FUN_00a4a9e0` return site `0x00ac1a4a`, action 427, HP 900, `flags_4e68=0x1020001c`, `flags_4e78=0`, AL=1 → get-up selector `0x00a5ae80` → **446**. No 415 record this time; no Sweep 73 exit (`0x00AB0FD4`, `0x00AB76F7` → action 1) for trials 1–2.
- Limitation: these probes only fire on specific exit/recovery paths, so "no record" ≠ "action not entered". The earlier 415 hit (18:30) is consistent with the already-ported slide turn. To classify trials 1–2, Part B should add a generic action-transition probe on `FUN_00a5ae90` entry (log previous `action_f58`, requested id, flags, return address) — validate the address first.

### Part B (first cut) — generic action-request trace `20-415` (2026-10-16 19:05) [tooling; no viewer change]
- Correction: `FUN_00a5ae90` is **not** a generic action setter — it is the slide-family entry (cdecl `(arg1, selector, flags)`; `0x20000`→415, `0x80`→413, else 412/413 variants), 16 callers (incl. `FUN_00abf930` @0x00abfa74, arbiter `FUN_00ab5a30` @0x00ab5f0d/0x00ab5f36, plus two callers without function boundaries 0x00ab0e89/0x00ab1a4c). The generic request is `uPlayer::requestAction` `FUN_00a45ef0` (__thiscall, ECX=player, `[esp+4]`=action).
- New `scripts/sweeps.py` key `"20-415"` probes both entries (`requestAction`: caller/requested_action/arg2 + player fields, `action_f58`=previous action; slide entry: caller/arg1/selector/slide_flags). `re6_sweep.py --groups-only 20-415` PASS (prologue bytes pinned).
- `scripts/trace_gdb.py`: new probe options `"log": "changes"` (log each hit that differs from the probe's previous hit, with timestamp — keeps repeated trials) and `"this": None` (no player fields). Mock test with 3 sweeps OK; old mock OK.
- Risk: `requestAction` is hit for every character (partner AI too — tell apart by `player`) and may slow the game; if it stutters, restrict with `"actions"`.
- Next: user runs `scripts/run_trace.sh` (no key = all, now `25-26 73 20-415`) with trials T1–T4 from the prompt, noting clock times; map records by `timestamp_ns`.

### Test-protocol deliberation and final decision (2026-10-16 19:10) — for the `20-415` run
**Deliberation.** A second agent reviewed the T1–T4 plan and proposed: (1) keep the `20-415` trace unchanged; (2) make each trial self-identifying in the log with a marker action instead of correlating wall-clock times; (3) cut noise (quiet area, no other characters; tracer has no player-only filter — partner records are separated afterwards by the `player` pointer); (4) read, in order: requested action, previous action (`action_f58` at `requestAction` entry), caller, and whether it matches the T4 control. Its "don'ts": no further trace expansion before this run, no mixing in the recovery-gate fields (`+0x4f68`/`+0x301c`) question, and the log (not "camera spun") is ground truth — the visual note is secondary confirmation.

**Decision (user's call, final for this run):** the marker is **a gunshot before each trial**. Protocol:
1. Run `scripts/run_trace.sh` (no key → `25-26 73 20-415`; banner must list all three). Quiet spot, no enemies, take no damage.
2. Per trial: **aim, fire one shot at a wall, release aim fully**, wait ~2 s, do the trial, wait ~5 s. Aim must be released before the trial (aim held changes the slide path).
3. Order fixed: shot → T1 (stand, hold back, click L3) → shot → T2 (stand, L3 then back) → shot → T3 (sprint, back + L3) → shot → T4 (sprint, slide, back during slide = control, expect 415 via `FUN_00a5ae90` from `FUN_00abf930` @0x00abfa74, `slide_flags` 0x20000). Note which spun (secondary). Menu exit.
- Analysis: the aim/fire requests split the ordered log into four windows; the Nth shot window = TN. Caveat: firing may not itself go through `requestAction` — the **aim raise** (ready/aim action request) is the guaranteed marker; if neither appears, fall back to record order + gaps in `timestamp_ns`. One question to answer: **do T1–T3 request the same action/caller as T4 (415 slide turn), action 10 (dash turn), or something new?** Then record per the no-guess protocol (new route → present to developer before any viewer wiring).

### `20-415` results (2026-10-16 19:38 + 19:40 runs, gunshot markers) — ANSWER
- Logs: `traces/re6-trace-25-26_73_20-415-20261016-193846.{jsonl,gdb.txt}` and `-194034.*`; both `trace_ended` exit 0, no `debugger_stop`, only the player object (`0x19d68060`) logged — no partner noise, stutter acceptable. Marker = 33→34→36→35 (aim, fire, release).
- **T1 stand + back + L3 → action 21 `pl_act_back`** (19:40; 19:38 showed only walk/idle). **T2 L3 then back → nothing special** (walk 4 / idle 1). **T3 sprint + back + L3 → 8 dash → 11 dash_stop → 21 back → 4** (both runs). **T4 control → 411 → 415 sliding turn → 427 → 446** (19:40); 19:38 T4 had aim held → 413 → 447.
- Verdict: the "stick down + L3" spin is **action 21 (back-step / quick turn, BhA82 in the viewer)**, not 415 and not dash turn 10. **No 9/10 was requested at all**, so the viewer's sprint+flick-back → 10 (BhB44) binding is not supported by this trace; flick-back during sprint goes 11 → 21. Details in `PLAYER_CONTROLLER.md` Sweep 73 "In-game trace" bullet.
- Open: confirm with the user which trials visibly spun; caller one level above helper `0x00a47a4a` (req[21] producer, L3 bit offset) still unknown; how dash turn 10 is reached in-game (if at all); viewer 21/10 bindings to revisit with the developer (no-guess protocol — present before changing).
- Conflict to resolve: the viewer plays **BhA82** for action 21, measured as a −150.7 cm Z back-step with no 180° yaw, while the 180° clip (BhB44, −179.9°) is bound to dash turn 10. If the user's spin (a full turn) is action 21, either 21's clip binding is wrong or the turn comes from camera/body yaw outside the clip — check the 21 clip in the native action/motion table before changing anything.

### Gamepad input now logged with every trace (2026-10-16 ~19:57)
- `scripts/run_trace.sh` starts `scripts/pad_log.py` (stdlib evdev reader, no grab, auto device `/dev/input/by-id/*-event-joystick` = Hyperkin Competitor / xpad `event23`; override `RE6_PAD_DEVICE`, disable `RE6_NO_PAD=1`) → `<log>.pad.jsonl`, and on exit runs `scripts/trace_timeline.py <log> <pad>` → `<log>.timeline.txt` (pad events + requestAction/slide/probe lines, action names from `ACTION_TABLE.md`, t relative to trace_started). Both copied to `traces/` and symlinked as `/tmp/re6-trace-latest.pad.jsonl` / `.timeline.txt`.
- Pad records: button press/release (A B X Y LB RB Back Start Guide L3 R3), left/right stick 8-way direction changes (50 % deadzone; evdev y positive = **down**), LT/RT press/release (>30 %, range 0–1023), d-pad. Timestamps = kernel event time (CLOCK_REALTIME), same clock as `trace_gdb.py` `time.time_ns()`; game lines can lag by GDB breakpoint latency, so read order, not exact gaps.
- Verified: live 2 s capture OK; merged timeline on the 19:48 log with synthetic pad lines orders correctly. Next: user reruns the stick-down + L3 test; read `traces/*.timeline.txt` for which pad input precedes each request 21 (and any 381/9/10/415).

### First pad-coupled run (2026-10-16 19:59, `traces/re6-trace-25-26_73_20-415-20261016-195905.{jsonl,pad.jsonl,timeline.txt}`) — input → action map
- 22 aim/fire markers, 209 records, exit 0, pad log 532 events (Hyperkin, xpad). Request latency after the button edge ≈ 0.02–0.15 s.
- **Not aiming: L-stick down, then L3 press → action 21 `pl_act_back`** (caller helper 0x00a47a4a) every time: from walk 4 (57.9–67.6 s ×9, 92.3, 101.4, 105.3) and from sprint via 11 dash_stop (121.3, 132.4, 138.2, 148.4: stick down 0.3 s before → 11, L3 → 21). A press + stick down also gave 21 (95.0, 102.7). **No 9/10/415 in the whole run.**
- **Aim held (LT) + fire, then stick + L3 → evasive dive:** stick down → **420** go_lying_down (71.6, 81.2, caller 0x00a48f38); stick left → **421** (83.5, 87.2, caller 0x00a48e6d); stick up → **413** slide (108.6, slide entry flags 0x80 from fire 0x00ab7d81). All end in 446/447 get-up.
- A + stick + L3 near an obstacle → 78 dash_to_getting_over → 179 (vault). 381 attack_ex at 110.4 s with RT (likely melee, not aiming). Sprint (8) is L3 from walk; 411 slides from sprint with LT pressed at +0.01 s.
- So the user's "stick down + click" spin = **action 21**; the open problem is its visual (viewer BhA82 has no 180° yaw) and the producer above 0x00a47a4a (where the "stick back + run button" test lives).

### Cheat Engine assessment (user request 20:06)
- `scripts/BH6._Update1ct.CT` (22 entries: teleporter, infinite health/ammo, slow motion, super speed, big/mini zombies, etc.) targets an **older build**: none of its hook bytes match our `BH6.exe` (PE timestamp 0x5a543b8a) at the CT addresses; relocatable by signature (e.g. CT `+B9F4F0` super-speed `F3 0F 10 A7 D8 0D 00 00` → our 0x00FB0160, big-weapons → 0x00FB0168). Useful facts only: object +0x50/54/58 = position (teleporter), +0x390 = an object kind/id compare, +0xDD8 = a speed/rate float, +0x70/74/78 = scale.
- `scripts/cheat-engine-7.5` is the **source tree** (Pascal/Lazarus, includes Linux `ceserver` source), not a runnable build; no CE exe present.

### req[21] decision site (static, 2026-10-16 ~20:20) + sweep `21-src`
- Found by objdump of `BH6.exe` (`/tmp/bh6.dis`, regenerate with `objdump -d -M intel --no-show-raw-insn`): only writer of req[21] = `0x00ac4c8a` in `FUN_00ac1c00`. Rule: dash/run button bit `0x4000` in `[esp+0x24]` + `FUN_00a4a6a0(0)==0` + stick in the rear sector (|angle| > cfg+0x60, 135°) + action gate → req[21]. Full detail in `PLAYER_CONTROLLER.md` Sweep 73 "req[21] producer found".
- New sweep `21-src` (`scripts/sweeps.py`, `re6_sweep.py --groups-only 21-src` PASS): probe at `0x00ac4c8a` (this=ebx player) logs buttons `[esp+0x24]`/`[esp+0x20]`, stick angle/magnitude/sector, and the quaternion. The `20-415` requestAction probe now also logs pos `+0x50/54/58` and quat `+0x60..+0x6c` (offsets from the CE teleporter + MT uCoord layout, **unverified**). `trace_timeline.py` prints `yaw=` (2·atan2(q_y,q_w), Y-up assumed) on those lines, so yaw at request 21 vs the next request shows whether action 21 turns the character ~180°.
- Not done: GDB write watchpoints (not needed — the store instruction itself is probed).

### Next investigation plan: action 21 spin (2026-10-16)
- Pass `GHIDRA_PLAN_ACTION21_SPIN.md` to the next agent. Start by confirming the Ghidra binary/address mapping, validating req[21] branch semantics and the true player/camera transform fields, then inspect action 21's native update/animation path. Only after identifying valid transform fields should the agent fix the `21-src` probe to log every write and add a small runtime check. The plan explicitly rejects guessed quaternion offsets, assumes neither camera nor character rotation, avoids an unnecessary 12-trial input matrix, and prohibits viewer edits before native evidence.

### Action 21 spin — static pass done, runtime check staged (2026-10-16, plan steps 1–4)
- **Ghidra:** a headless `start-pyghidra-mcp.sh` fails on Ghidra 11.3.2 (pyghidra needs ≥12), but the user-launched GUI pyghidra-mcp (Ghidra 12.1.4, port 8000) works through the `local-mcp` server (binary `/BH6.exe`, MD5 matches). The `ghidra` server (GhidraMCP bridge) returns 404 against that port — use `local-mcp`.
- Results (full detail + addresses: `PLAYER_CONTROLLER.md` Sweep 73, "Action 21 spin investigation, static pass"): req[21] uses the **held** (On) mask `0x4000` + raw camera-relative rear stick sector (>135°) + `FUN_00a4a6a0(0)==0` (camera not in `uCameraQFPS`/`uCameraCallback`/`uCameraAnimation` mode; QFPS≈aim plausible, unproven) + action gate. Player facing = quaternion `+0x60..+0x6c` (verified writer/reader `FUN_00fa7f00`/`FUN_00fa5880`/`FUN_00fa64d0`); camera yaw = `player+0x4e9c` (deg, per-frame writer `0x00ac404d`). Action 21 = `cPlAction_pl_act_back` (vtable `0x16b3004`, start `FUN_00dc0c20`, update `FUN_00db32d0`): motion **82/83** (= viewer BhA82), only a 30°/s steer when 135°<|stick|<170°, generic camera follow, **no code-driven 180° body/camera turn**. Verdict so far: unresolved, leaning "neither inside action 21" — the spin may come from the clip root motion, the follow-up action turning to the held rear stick, or camera follow.
- **Sweep `21-src` re-scoped (runtime step 4, ready, not yet run):** `trace_gdb.py` new `"log": "every"`; probes = req[21] store `0x00ac4c8a`, action-21 per-frame sampler `0x00db33bc` (ESI=player), requestAction `FUN_00a45ef0`; all log quat + `cam_yaw` (+ body-relative stick at the store). Mock JSONL through `trace_timeline.py` prints `yaw=`/`cam=` correctly; py_compile OK. `re6_sweep.py --binary /BH6.exe --groups-only 21-src` PASS.
- **Next:** user runs `scripts/run_trace.sh 21-src` (prompt in sweeps.py: quiet area, stand still, stick straight back + one L3 tap, ×3, note which attempt spins and what turned). Read `traces/*.timeline.txt`: compare `yaw=` and `cam=` at the request 21 line, across the action21 frame lines, and at the next request. No viewer edits until then.

### Action 21 spin — runtime result (2026-10-16): action 21 is NOT the spin
- Trace `traces/re6-trace-25-26_73_21-src_20-415-20261016-223732.*` (3 trials). Body turns ≈180° and camera swings ≈180° in **every** trial, but action 21 was requested in only 1 of 3 and does not turn the body while it runs. The spin = walk (action 4) turn-around substates (`player+0x5048` 10/12, `FUN_00a68e30`) toward the camera-relative rear stick, plus a camera swing back behind the player (camera code not located). Details: `PLAYER_CONTROLLER.md` Sweep 73 "Runtime result". User notes keyboard Space may do the same (untested).
- Plan `GHIDRA_PLAN_ACTION21_SPIN.md` answered: closed. Per user (m00335) move on to another target.

### req[9]/[10] (dash turn) producers — found, static (2026-10-16)
- Generic request setter `FUN_00ab6ee0(this=uPlIntel+0x480, player, id)` (store `0x00ab6f15`). Ids 9/10 are pushed only inside Agent Hunt player-enemy intels: uPlEm1000 (`FUN_00a7bea0`), Em4700 (`FUN_00a8c660`), Em5000/5500 (`FUN_00a944f0`), Em5600 (`FUN_00a99ef0`), Em5700 (`FUN_00a9cbb0`), Em7600 (`FUN_00aa0b90`). The campaign producer `FUN_00ac8610`→`FUN_00ac1c00` (uPlIntel) never requests 9/10. Details + call addresses: `PLAYER_CONTROLLER.md` Sweep 73 "req[9]/[10] producers found". [STATIC ANALYSIS ONLY]
- **Developer decision pending:** the viewer's campaign dash turn (`DASH_TURN_REQUEST = ActionId(10)` → BhB44 in `re6_archive/examples/play.rs`) is not native for campaign characters. Options: remove it, keep it as a labeled non-native extra, or move it to Agent Hunt enemy rigs only. No viewer edit made.
- Optional runtime confirmation: probe `0x00ab6f15` filtered to ebx∈{9,10} during campaign play (expect zero hits) and in Agent Hunt (expect hits).

### Viewer trainer menu + native turn-around toggle (2026-10-16)
- `re6_archive/examples/play.rs`: **F7 trainer overlay** (`Trainer` resource, `trainer_menu`, `spawn_trainer`; `TRAINER=1` starts it open). Up/Down select, Enter/Left/Right apply. Hotkey entries (F1–F6, 1–3) are replayed as one-frame virtual key presses, so the existing systems stay the only implementation. Shows live `+0x5048` phase.
- New toggle **"Native 180-deg walk/run turn-around"** = `Tuning::native_turn_around` (default on). Off → plain directional start + 240°/s steering.
- Turn-around per `FUN_00a68e30` (local-mcp decompile) [STATIC ANALYSIS ONLY]: the 135° check (`FUN_00655e40(+0x4ea0, facing, 135°)` or bypass `FUN_00a4ab50`) runs only in states **0 (idle), 3 (walk stop), 8 (run stop), 0x11 (dash stop)** when intent becomes walk(1)/run(6). There is no check in walk/run loops, so a mid-walk reversal reaches the turn only when the stick passes the dead zone (loop → stop → turn start). States 4/9 (stop release) wait for completion and ignore input. Turn start 0xa/0xc → on one-shot end: intent 4 → stop, else loop mode 0xf/0xe (start frame 18/34) and state 0xb/0xd; 0xb/0xd → 2/7 when layer-0 `+0x3f4` == 0.
- Viewer change: follow-through 0xb/0xd now keeps the native **150°/s** (`TURN_FOLLOW_RATE`, `DAT_015aba50`) until the loop crossfade ends (`pl.fade >= 1`; `+0x3f4` read as the crossfade counter is [INFERRED]). Previously the follow phase was dropped the frame after handoff, so 240°/s applied.
- Not modelled: the viewer still allows input during stop-release 4/9 (native ignores it). Camera swing-back routine still NOT FOUND.
- Verified: `cargo test --release --example play --features viewer` 49 pass; Xvfb capture `TRAINER=1 scripts/re6cap.sh /tmp/trainer.png` shows the menu. In-game feel untested.

### Slide 1:1 trace staged (2026-10-17)
- User (2026-10-17): slide camera height in the viewer is definitely wrong; wants the slide matched 1:1 from measurements. Weapon hand placement bug: deferred by user.
- New sweep `slide-motion` (`scripts/sweeps.py`, check PASS `python3 scripts/re6_sweep.py --binary /BH6.exe --groups-only slide-motion`). Probe at **0x00ac28f2** in FUN_00ac1c00 (per-frame, EBX = player, EAX = matrix returned by camera `[player+0x3324]` vt+0x48; the code inverts it to make cam_yaw, so it is read as the **view matrix [INFERRED]**). Logs every frame while action ∈ {8, 411–449}: pos +0x50..58, quat +0x60..6c, motion +0x634 (u16), frame +0x3fc / end +0x404 / blend +0x3f4, StickDirL +0x4e98, cam_yaw +0x4e9c, dt `*(*0x186e1b4+0x10234)`, camera controller vtable `*(*(player+0x3324)+0x1b0)`, all 16 matrix floats. Plus requestAction (changes).
- `scripts/trace_gdb.py`: field base may be a pointer chain tuple (`("player",0x3324,0x1b0)`, `("abs",0x186e1b4)`), new kind `u16`. `scripts/trace_timeline.py`: "slide frame" lines with `cam_t` (raw matrix translation) and `eye` (= -t·Rᵀ, valid only if it is a view matrix).
- **Next:** user runs `scripts/run_trace.sh slide-motion` (4 trials in prompt). Then: decide view vs world matrix from whether `eye` sits ~behind/above `pos`; measure slide speed/decel per frame, yaw curve of 415, camera height/distance relative to pos per action, and which controller vtable is active during 411/415/427 (name via vtable+0x10 → DTI). Then replay the same inputs in the viewer and diff. No viewer edits before the trace.

### Slide camera matched to native entry 32 + dash turn gated (2026-10-17)
- Trace `traces/re6-trace-slide-motion-20261017-104153.*` (T1–T4; user steered T4 with the LEFT stick: yaw ≈ +1°/frame ≈ 60°/s while the stick is held sideways, camera follows ~4° behind — matches viewer `SLIDE_STEER_RATE` π/3).
- Probe matrix CONFIRMED a row-vector **view matrix** (eye = -t·Rᵀ; R columns = camera right/up/back). Camera controller during 8/411/415/427/446 is always **uCameraQFPS** (vtable `0x0152d9e8`, DTI `0x17d2a00`, size 0x1b80).
- Native camera pipeline (local-mcp, [STATIC ANALYSIS] + trace fit): `FUN_00625320` → `FUN_00622890` (elevation/direction angles; elevation clamped to [-1,1]) → `FUN_00624d60`: on cameraNo change (`FUN_00624ae0`) load entry `FUN_005aa510(no)` into slot `cameraState` (0 trans 0x350, 1 dash 0x740, 2 ready 0xb30, 3 lie 0xf20, 4 other 0x1310; 0x3f0 each) and start a **linear crossfade** from the previous output over the new entry's `mInterFrame` (`0x19f0/0x19f4`; `out += (old-out)·timer/total`). Per slot `FUN_00624490`: time from own timer (or player motion layer frame if `mIsSyncPlMot`), keys evaluated by `FUN_005f7c90` = cubic Hermite with tangents `FUN_005f7740` (interior `m=(vn-vp)/(dtin+dtout)`, in=m·dtin, out=m·dtout; ends one-sided; key mType 1/2 special cases). Up/Mid/Down picked by `FUN_00616320` = linear lerp Mid→Up (elev>0) or Mid→Down (elev<0), then optional yaw rotation.
- **Slide (411) camera = entry 32** (`mType 3` lie, inter 12, not sync/loop; keys t0/36/66, last key = entry 3 prone pose). Re-implementation reproduces the trace eye: 12-frame drop from the sprint cam (70→40 cm), plateau to f≈36, Hermite settle to (-30,25,-110) by f≈66 (trace within ~3 cm; residual = Mid→Up elevation blend and world-height smoothing while pos_y drops 6.5→0.3 at f39–51). The old cams.json kept only key 0 per entry — use `/tmp/sl/keys.json`-style all-key parsing.
- Viewer (`re6_archive/examples/play.rs`): `PlayerCamera::load_keys` (all keys + `mInterFrame`), `KeyedCamera::eval` (native Hermite), `SlideCamera` resource (`SLIDE_CAM_ENTRY`, default 32). `follow_camera`: while body action 411 → entry 32 at its own 60 fps timer, overriding sprint/aim (LT is held through the traced slides and the camera ignores it), with the native linear crossfade from the last output; on exit → 12-frame crossfade (entry 3's inter) into the prone/normal pose. `FollowCam` gained `slide_t`, `xfade`, `last`. Test `slide_camera_entry32_matches_native_hermite`.
- **Historical state before Sweep 77 implementation.** At this point roll was unapplied, 415 was unmatched (viewer kept entry 3), and 446/get-up camera plus direct `playDat.cameraNo` writer were unknown. The roll and 415 items were resolved in the continuation below; 446's entry identity was also recovered as entry 5, though exact pitch/pose timing remains open, as does the direct camera writer.
- **Dash turn (user decision 2026-10-17: Agent-Hunt-only):** viewer campaign player no longer requests action 10; sprint + stick back stays in locomotion steering. `dash_turn_mirrored` placeholder removed; `DASH_TURN_REQUEST` kept for the table/tests.
- Verified: `cargo test --example play` 50 pass. Not yet eyeballed under Xvfb.

## Camera sweep: entry selection lives in LMT event collection 2 (2026-10-17)

- `FUN_00611d40(uCameraQFPS*, cameraNo, plMotBlendNo)` = camera request API (priority gate,
  copies mPriority/mType/mNullType/mPadType/mPadLmtAng/mIsAgentHuntReady into mPlayDat).
- `FUN_00acb4d0` (player per-frame) requests `remap[0]` / `remap[1]` of LMT **collection 2 bits 0/1**
  from layer 4 > 2 > 0. Data-verified: slide clip BhA 200 → entry 32 (= trace-fit). Full table and
  uCameraQFPS property map in PLAYER_CONTROLLER.md "Sweep 77"; ANIMATION_FORMAT.md §7.7 table updated.
- Helper `scripts/lmt_camera_events.py` (not in repo) dumps coll-2 per clip; `re6_archive/examples/probe_camlist.rs`
  dumps entry-level camera fields.
- Historical next steps (completed/updated below): viewer now selects coll-2 remaps; `FUN_00a4a6a0` gate decoded statically; body-yaw conversion resolves the 415 trace as BhB44 → 56. Layer-4 runtime selection remains absent from viewer state.
- **Implemented (2026-10-17, follow-up below):** viewer camera is clip-driven (`requested_camera` → `CameraList` → `follow_camera`), replacing per-action sprint/aim/prone/slide resources. Aim uses native 65 (not 1); selection carries entry priority and mType. Follow-up resolves 415 as BhB44 → 56 after body-yaw transform; see latest handoff section for verified changes and remaining gaps.

### Camera gap continuation: 415/body-yaw, roll, priority (2026-10-17)
- `re6_archive/examples/play.rs`: `CameraEntry` now parses `mType` and `mPriority`; priority transitions obey `new.mPriority >= current.mPriority` (unless `CAM_ENTRY` forces the entry). Native `playState==1` override is omitted; all inspected base-game camera entries have priority 0.
- Pose reads/interpolates authored `mRoll`. Type 3 (lie camera) rotates the authored pose by player body yaw, not free-camera yaw, and crossfades in the already-rotated camera-output frame. This resolves **BhB block 44 / action 415 → camera entry 56** against T4 trace: body-yaw transform plus world-frame crossfade gives ≈3.32 cm RMS eye error in `/tmp/sl/p415d.py` (fit uses inter 25 and timer scale 0.9; entry metadata is `mInterFrame=20`, `mIsSyncPlMot=false`). Negative roll sign follows the native view-matrix convention. A small `camera_entry_pose_rotates_in_body_frame` test was added; `clip_camera_events_select_native_entries` asserts BhB44→56.
- Entry 32 and 56 both have `mType=3`, priority 0, `mIsSyncPlMot=false`; entry 32 inter12, 56 inter20. This explains why the 415 selection mismatch was in transform frame, not clip identity.
- Partial native camera→player gate decode (`PLAYER_CONTROLLER.md`, Sweep 77): `FUN_00a4a6a0(player,param2)` uses camera `[player+0x3324]`; for `param2==0`, camera `+0x2fd4` bit0 gates a status mask check against `+0x2fd8`: `FUN_00a43020/40/60` inspect ext-aware state 1/2/3 (`+0x184c` or `+0x1874` depending `+0x18ad`), selecting mask 1 on the first state-1 check, 2 if the repeated state-1 check alone succeeds, 4 for state 2, 8 for state 3, and 16 for no match. It then tests other camera/action predicates (`FUN_006120c0`, `FUN_005fdb30(-1)`, `FUN_005fd840`). For `param2==1`, `+0x2fdc` bit0 suppresses two branches, with `FUN_00a43000()==1` as an early deny. Helper flag semantics remain unresolved; do not implement this as a viewer action predicate.
- **Still open / trace only if implementation is desired:** layer 4 has no viewer motion source (native chooses layer4 > layer2 > layer0); `mIsSyncPlMot` path unmodeled for entries that set it; mType dash/ready offset behavior not implemented; `playState==1` override not modeled; camera gate has no established viewer equivalent; 446 uses BhA clip pair 198/199 → entry 5, but the direct manager trace now measures an outer-camera correction; see “Get-up camera manager trace result” below for status and the remaining helper-level question. Reload/weapon-layer trace was completed in Sweep 78; it did not show a layer-4 camera request. Other action families still need evidence before adding layer4 viewer state. Probe profile `bash scripts/run_trace.sh camera-layer4` now captures all layers' collection-2 bits/remaps and actual request/QFPS state at `FUN_00611d40`. The existing slide trace also shows action 446, motion `0x00c7` (49f); BhA clip 198/199 carries coll-2 entry 5 across f0–49. Entry 5 has type0, inter10, keys at t0/20/50. The pre-manager slide trace measured eye height ~24cm through f20 and ~108cm by f49 vs raw Middle key 130cm at t50; that observation motivated the manager trace below, which supersedes the earlier unresolved timer/pitch interpretation. `cargo test --example play`: 52 passed; prior suite 51+97 tests is historical, current run targeted example only.

### Camera reload trace result (2026-10-17)
- User said (m01034) this was a fresh-spawn trace with no walking/damage: fired once and reloaded standing, then fired while aimed and reloaded while maintaining aim.
- Trace artifacts: `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/traces/re6-trace-camera-layer4-20261017-143523.jsonl` and `.timeline.txt`. Standing action 37 (reload; ~82.13–83.46s): selected L0, L0 coll-2 bit0 set but remap[0]=0; L2/L4 bits clear. Aimed action 37 (~86.05–87.39s): selected L2, L2 bit0 set/remap[0]=65; L4 bits clear. Aim begin action33 maps to entry64, ready loop/fire actions34/36 use65. L4's remap pointer is non-null during standing reload but bits and remap ids are zero. Thus this typical reload sequence does not exercise layer4; layer4 remains unvalidated for other action families.
- **Probe correction:** original camera-layer4 profile read `+0x2c0/+0x2d4` through `player+0x3324` and got entry0/raw `0x3f800000`; that is not the `this` object of request function. `FUN_00acb4d0`'s second param is the QFPS request object passed in ECX to `FUN_00611d40`. `scripts/sweeps.py` no longer labels the player+0x3324 fields as QFPS state; it adds a second probe at `FUN_00611d40` capturing request camera id/layer plus actual q current entry/priority/playState/type. The logged layer-selection/remap values are still valid for this run; no rerun needed.

### Get-up camera manager trace result (2026-10-17)
- Status: **[PARTIAL]**. The mismatch is now localized to the outer camera manager after QFPS, but the exact helper/component that contributes the late vertical correction is not isolated. No further gameplay trace is needed to establish this stage; another trace is only warranted if we need to name the exact helper.
- `scripts/sweeps.py` profile `getup-camera-manager` uses one breakpoint per action-446 frame at `0x00AC28F2`. It logs the QFPS child at manager `+0x1b0`, child eye/target, manager’s copied values (`+0x90/+0xa0`), later stage values (`+0x630/+0x650`), manager final eye/target (`+0x50/+0x70`), transition/override fields, and the returned view matrix. `python3 -m py_compile scripts/sweeps.py`, `python3 scripts/re6_sweep.py --groups-only getup-camera-manager`, profile listing, and `git diff --check` passed. User ran two marked trials and exited through the realtime menu; action-446 filtering excludes the later crouch/camera movement.
- Trace artifacts: `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/traces/re6-trace-getup-camera-manager-20261017-165931.jsonl` (33 action rows: one nearly complete trial and a 4-row partial second) and `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/traces/re6-trace-getup-camera-manager-20261017-170107.jsonl` (65 action rows, two complete trials). All samples are action 446, motion 199, camera entry 5. Manager vtable `0x0152d620`; QFPS child pointer `0x18edc810`, vtable `0x0152d9e8` in the complete run.
- Direct child→manager copy is exact in all 65 complete-run rows (`manager_copy_eye_y == child_eye_y`). At the end of the first full trial: child eye Y 127.237 cm, manager stage/final eye Y 119.637 cm, actor root Y 6.481 cm, so the manager lowers the child pose by 7.600 cm and final actor-relative eye is 113.156 cm. At the end of trial 2: child 121.877 cm, manager stage/final 114.203 cm, actor root 0.288 cm; delta −7.674 cm, actor-relative final 113.915 cm. The earlier full trial in `...-165931.jsonl` independently measured child 131.345 cm → manager 123.580 cm (−7.765 cm; actor-relative final 114.195 cm). Thus late correction is repeatably about −7.6 to −7.8 cm. Manager stage differs from the child across the animation and converges to this late correction; manager final matches stage at trial endpoints (one transient sample differed by 0.119 cm). The resulting actor-relative final eye is ~113–114 cm, so the earlier ~108 cm estimate is not reproduced exactly; the parent-stage delta is repeatable, but absolute camera pose still varies by several cm across runs.
- Matrix inversion independently validates the endpoint: reconstructed view-matrix eye Y matches manager final eye Y within 0.00022 cm in the earlier run and 0.00011 cm in the complete run. Therefore this is not a QFPS-key vs view-matrix conversion error or the menu-exit crouch. The raw entry-5 Middle key at t50 (130 cm) is not the rendered camera: QFPS output is first copied unchanged to manager scratch, then `FUN_0060d380`’s downstream composition changes the stage pose before `FUN_005f80b0` builds the returned view matrix.
- `manager_transition` (`+0x370`) and `manager_override_flags` (`+0x4a04`) read zero at the final getter. Treat this only as the post-update value; the updater may consume/clear override flags before the getter, so zero does not prove no override branch ran. Exact contributing component among manager subobjects `+0x380/+0x1360/+0x1130/+0x5e0` remains unresolved. If needed, follow `FUN_0060d380` statically or extend the same single-stop probe with intermediate Y fields around `+0x210/+0x410`; avoid restoring the old multi-breakpoint sweep.
- Handoff for another agent: explain/locate the specific downstream transform in `FUN_0060d380` that takes the QFPS child eye to the manager stage eye. Evidence labels: QFPS-child-to-manager delta and final view pose are **[TRACE]**; manager component meanings/flow are **[STATIC ANALYSIS ONLY]**; exact helper attribution and the several-cm absolute-pose variation remain **[PARTIAL/UNRESOLVED]**. No viewer implementation change was made.

### Get-up camera "−7.6 cm correction" = manager+0x380 exponential smoother lag (2026-10-17) [STATIC + TRACE; 0.8-vs-0.7 RESOLVED]
- **Component:** `FUN_0060d380` sets `manager+0x5d0 = QFPS_child+0x140` immediately before calling sub `+0x380` (vtable `0x0152cb90`, vt+0x54 = `FUN_00600c50`). `manager+0x5d0` is that sub's `+0x250`. [STATIC]
- **`FUN_00600c50` [STATIC]:** gate: compares output eye/target/up (`+0x50/+0x70/+0x60`) vs input (`+0x90/+0xa0/+0xb0`) and roll/fov (`+0xc4/+0xc8`, `+0x4c/+0xc0`) with `FUN_00e4e320`, tolerance `DAT_01747db0`=3.0 normally or `DAT_01747db4`=0.1 when `+0x1b2` (moving last frame); also forced by `+0x1b0`/`+0x1b1`. When active: `k = pow((double)+0x250, (double)param_2)` (`CALL 0x013f7d90` at `0x00600d80`, XMM0=`+0x250`, XMM1=`[EBP+8]` dt); `out = in + (out_prev - in) * k` for eye, target, roll, fov, up. `+0x1b3` set → eye/target are NOT blended with `+0x250`: they are moved into the local space of matrix `+0x200` (input) / previous `+0x1c0` (prev output), then `a = pow(0.98, param_2)` (double `0x3fef5c29_00000000` at `0x0152cbf0`, call `0x006028fe`), `+0x240 = (1−a)·0.7 + a·+0x240` (float 0.7 at `0x015105bc`), `f = pow(+0x240, param_2)` (call `0x0060293d`), `out_local = in_local + (prev_local − in_local)·f`, transformed back by `+0x200`. `+0x250` still drives roll/fov (`+0xc4/+0x4c`) and `+0x110`. `+0x240` is reset to 0.9 (`0x3f666666`) on the non-`+0x1b3` and gate-inactive paths. Init (`FUN_005fe380`): `+0x250 = 0.8`.
- **Persistence:** manager pre-shifts the smoother's previous output (`+0x3d0/+0x3f0`) by the target-follow delta before the call, so only camera motion relative to the followed actor lags. Downstream `+0x1360`(`FUN_0060c440`, distance-scaled curve offset via `FUN_00609f20`, only when its `+0x200` flag set)/`+0x1130`/`+0x5e0` contribute nothing measurable here.
- **QFPS base:** `FUN_0061a430` (called from QFPS update `FUN_00625320`, vt+0x54 of `0x0152d9e8`) writes child `+0x140 = 0.8` if child `+0x31a` else `0` (k=0 → no smoothing). [STATIC]
- **Trace fit [TRACE]:** per-sample `k = (stage−child)/(stage_prev−child)` is identical for eye and target and equals `0.7^(Δchild_timer)` to ±4e-6 (19/19 samples in `...-165931.jsonl`, 44/45 in `...-170107.jsonl`). Re-simulating `stage_n = child_n + (stage_{n-1} − child_n)·0.7^Δt` from t≥11 reproduces manager stage eye Y within 7e-5 cm (trial 1 earlier run) and 4e-5 cm (trial 2 complete run); the other complete trial has max 0.9 cm error from one outlier sample (k^(1/Δt)=0.299). Early t<11 samples are noisy (follow-delta/gate transients).
- **Meaning:** the late −7.6..−8.1 cm is NOT an offset; it is the steady-state lag `v·k/(1−k)` of a camera rising ~5.8 cm/sample with k≈0.575 (≈7.8 cm). It decays to zero after the rise stops. Target lags ~3 cm for the same reason. Absolute-pose variation across runs follows from varying frame dt.
- **Resolved [STATIC + TRACE] (`traces/re6-trace-getup-camera-smoother-20261017-173957.jsonl`, low fps ~30):** `FUN_00600c50` entry probe (986 calls, vtable `0x0152cb90`, two instances interleaved: one static at Y=200 with flags `0x00000100`, the camera one with `+0x1b0` dword `0x01000100`/`0x01010100` i.e. `+0x1b1`=1, `+0x1b3`=1) shows `+0x250 = 0.8` at runtime and `param_2 == Δchild_timer` exactly (median ratio 1.000 over 48 action-446 intervals; `param_2 / (wall_dt·60) = 0.998`). So there is no unit mismatch and no other writer: the 0.8 base is real but unused for eye/target because `+0x1b3` selects the matrix-local path whose rate `+0x240` converges to the hardcoded 0.7 (per-call fit of the camera instance: median base 0.700001; 169/209 non-trivial steps match `0.7^param_2` within 0.01 cm; misses coincide with reference-matrix motion / gate transients). Low frame rate only scales `param_2` (≈2.0–2.5 frames/call) and does not change the base.
- **Viewer guidance:** to reproduce, apply `out = in + (out_prev − in)·r^Δframes` (60 fps frames) to eye and target after QFPS, in the follow-reference local space, with `r` itself smoothed `r ← 0.7 + (r − 0.7)·0.98^Δframes` starting from 0.9 when the smoother path (re)activates (steady state 0.7). **[IMPLEMENTED — viewer `smooth_camera` in re6_archive/examples/play.rs, called in `follow_camera` after the QFPS crossfade]**. Reference frame resolved by trace `traces/re6-trace-getup-camera-smoother-frame-20261017-181259.jsonl`: smoother+0x200 translation == player +0x50..+0x58 and its rotation == player yaw quaternion +0x60..+0x6c (yaw identical to 0.1°, every action-446 sample); manager+0x80 follow target == player pointer; +0x1c0 == previous frame's +0x200 (100%). Replaying the decompiled +0x1b3 branch (eye and 100 cm aim point blended in player root frame by f=r^dt, distance blended separately, `r ← 0.7+(r−0.7)·0.98^dt`) reproduces the next output within 0.05 cm on 93% of action-446 steps (median 0.00015 cm, p95 0.115 cm) and 85% of all 918 camera-smoother steps; r recurrence exact (max err 6e-8). Flags dword +0x1b0 was 0x01000100/0x01010100 throughout (+0x1b1 force-update = 1, +0x1b3 = 1), so the viewer always updates (no tolerance gate). Roll/fov use plain 0.8^dt. **Residual [PARTIAL]:** outside action 446, bursts during camera/character turns and locomotion starts (e.g. t≈7.7–7.9 s, 18.4–19.9 s, 25–26.6 s, 30–31.4 s of that trace) show 0.5–20 cm misfits not explained by the decompiled branch (eye and target errors differ, so not a pure translation such as the manager's +0x3d0/+0x3f0 follow delta); cause unknown.

## Open viewer bugs after the camera-smoother port (user report 2026-10-17) — traces staged, NO fixes applied
User direction: no jerry-rigged fixes; trace native behavior first, one session per bug.
- **Walking backward keeps walking back [PARTIAL, cause located in viewer]:** stick/S back from stand plays back-step clip 82 (body action 21) and keeps it while back is held; pushing forward while backing keeps backing. Headless repro: `TRACE=1 AUTOMOVE=0,-1 AUTOMOVE_AT=3,0,1` (gait Idle, phase 0x00, clip 82 loop with action-21 root motion; then 54 → 44 after forward). Cause: `re6_archive/examples/play.rs` ~4386-4398 requests `BACK_STEP_REQUEST` (21) whenever `!sprint && wish>0 && |stick_local_angle| >= BACKWARD_INPUT_ANGLE_DEG` (135°, play.rs:180-182, marked PLACEHOLDER pending approval); `sweep73_input_held` keeps 21 while back is held, relative to body yaw. This contradicts native evidence above: req[21] is only written at `0x00ac4c8a` and needs the HELD dash/run mask 0x4000 + camera-relative rear sector + `FUN_00a4a6a0(0)==0` + action gate; plain stick-back is walk action 4 turn-around substates (`+0x5048` 10/12). Viewer `native_turn_around` (trainer F7) already models the latter. Trace profile **`walk-back`** (scripts/sweeps.py) logs per-frame action/`+0x5048`/target yaw `+0x4ea0`/motion/yaw/stick for actions 0–29, req[21] stores, and every requestAction. Not run yet.
- **Prone scoot (428) start flashes bind pose [PARTIAL]:** Helena T-pose, Leon subtle hand spread, at 427→428. Viewer binds 428 = lower-only BhA172/174/176/178 + layer-2 native 165 (`164 | 1`). The 2026-11-12 90→91 experiment caused the forward/back scooting regression and was reverted. Possibly related to the unsolved Leon sprint-start "shimmy" (separate issue). Static: every layer motion goes through player vt+0x200 = `FUN_00a57490` (thiscall, `ret 0x1c`: [esp+4] layer, [esp+8] motion (0xffff clears), three floats, arg6, arg7). Trace profile **`prone-scoot`** logs every `FUN_00a57490` call during 411/427–433/446/447 (caller, layer, motion, args; note partner AI also uses the player vtable — filter on `player`), per-frame layer-0 `+0x3f4/+0x3fc/+0x404`, layer-2 frame `+0x67c` (confirmed) and `+0x674/+0x684` ([INFERRED] stride 0x280), and requestAction. Not run yet.
- **Controller triggers (aim/fire) dead, wonky auto-walk/sprint/slide [UNDIAGNOSED]:** play.rs ~4238-4256 reads `GamepadButton::LeftTrigger2/RightTrigger2` value vs `table.trigger_threshold`; user pad Hyperkin Competitor (evdev). Suspect gilrs maps its triggers as axes / stick drift producing auto-walk — unverified; needs a viewer-side input dump, not a game trace.
- Checks: `python3 scripts/re6_sweep.py --groups-only walk-back` and `... prone-scoot` PASS.

### Walk-back trace result + viewer fix (2026-10-17) [IMPLEMENTED; moving reversal PARTIAL]
- Trace `traces/re6-trace-walk-back-20261017-195041.{jsonl,pad.jsonl,timeline.txt}` (T1–T5, T5 twice; first T5 had an accidental sprint → action 8). **No requestAction 21 and no req[21] store in any trial.** Stick-back never walks backward natively: the character turns to face the camera-relative stick inside walk action 4.
  - From stand: `+0x5048` 0x0c (motion 0x023b/0x0239, ~24 frames, yaw flipped within ~0.4 s) → 0x0d (0x0235/0x022f) → 0x07 walk loop.
  - From walking, and back→forward reversal while walking: 0x0a (0x0217/0x0219, end 37) → 0x0c → 0x0d → 0x07.
- Viewer fix (`re6_archive/examples/play.rs`, input request block before `slide_entry`): removed the PLACEHOLDER plain-stick-back → back-step 21 request. Stick-back from idle now goes through the existing `native_turn_around` start (phase 0x0c turn clip → 0x0d → 0x07). Headless `TRACE=1 AUTOMOVE=0,-1 AUTOMOVE_AT=3,0,1`: run turn start A/58 (0x0c) → A/48 (0x0d) → loop, no clip 82. Dash-held back-step (req[21] with mask 0x4000) is still not modelled. `cargo test --release --features viewer --example play` 52 passed.
- **Still missing [PARTIAL]:** native reversal while already moving (substate 0x0a, motions 0x0217/0x0219) — the viewer only steers at the turn rate. Mapping of `+0x634` motion ids (0x02xx) to viewer BhA clip numbers is unconfirmed, so this was not implemented.

### Prone-scoot trace result (2026-10-17) [TRACE; flash NOT reproduced, no fix]
- Trace `traces/re6-trace-prone-scoot-20261017-200257.{jsonl,pad.jsonl,timeline.txt}` (Helena, one player object `0x18e98060`, 69 play_motion calls, 28 requests). `FUN_00a57490` args: a3 = blend frames (10, 20), a4 = start frame (carried phase on direction change: 36.98, 1.27, 6.12), a5 = speed (1.0; 1.25 on rolls 432), a6 = flags (4 on slide/roll entry, 0x30000 on get-up re-play) [a3/a4/a5 meaning INFERRED from values].
- Native sequence: slide 411 clears L1,L3–L7, plays L0 0xc8 / L2 0xc9 (200/201). 411→427: L2 0xa5 (165), L0 0xa4 (164), L1 cleared. **427→428: L2 0xa5 re-played with blend 20 (caller 0x00da8400), L0 = scoot primary, L1 = scoot secondary** (pairs seen: 0xae/0xb0 = 174/176, 0xac/0xb2 = 172/178, 0xb2/0xae = 178/174), blend 10. Direction change inside 428 re-plays L0+L1 only with a4 = current phase. 428→427 re-plays L2 165/L0 164 and clears L1. 432 roll: clears L1,L3–L7, L0 0xaa/L2 0xab (170/171), speed 1.25. Get-up 447: L0–L3 0x142/0x13e/0x143/0x13f, then re-play 0x13e/0x140/0x13f/0x141 at frame 51.33.
- Viewer comparison: `update_prone_scoot` already does L0 primary + blended secondary (= native L1) with phase carry and torso 165 on the upper layer — structurally the same as native. Headless repro (Leon and `CHAR_ID=1` Helena, `AUTOSPRINT=1 AUTOMOVE=0,1 AUTOAIM_AT=1.5-99 AUTOMOVE_AT=2,0,0,5,0,1,...`) shows **no flash**: new `POSE_TRACE` `pose_jump` line (max per-joint local rotation change per frame) stays ≤ 8° across 427→428, 428→427 and direction changes; screenshots at updates 296/300/304 look normal. So the flash likely depends on something not in the headless run (variable real-time dt, the user's weapon, or pad input). Next step: user captures a viewer log with `POSE_TRACE=1 TRACE=1` while reproducing.
- Viewer test harness changes only: `AUTOMOVE_AT` now takes repeated `t,x,y` triples; `POSE_TRACE` also logs `pose_jump`. Observation: a quick small stick wiggle while prone started a roll (168) in the viewer.

### Sprint-start "shimmy" trace staged (2026-10-17)
- Profile **`sprint-start`** (scripts/sweeps.py): every `FUN_00a57490` call during actions 1/4/5/8/11 (layer, motion, blend, start frame, speed, flags, `+0x5048`), per-frame `+0x5048`/`+0x634`/L0 blend/frame/end, L2 frame, stick, yaw, dt, and requestAction. `re6_sweep.py --groups-only sprint-start` PASS. Not run yet. Compare with viewer BhB 18 → BhA 78 start.

### Prone scoot finish flash fixed + sprint-start "shimmy" fixed from native trace (2026-10-17) [IMPLEMENTED]
- **Prone 428→427 open hands (user: flash happens when the scoot FINISHES):** viewer faded the aim-165 upper layer out over the 10-frame blend while layer 0 blended from the lower-only scoot clip (upper joints at bind) to 164 → torso exposed to bind pose mid-blend. Native (`traces/re6-trace-prone-scoot-20261017-200257.jsonl`): 427 entry re-plays L2 165 and L0 164, never clears L2. Fix `re6_archive/examples/play.rs` `fn start_body_motion`: keep the upper (`keeps_torso`) when the new body motion is the same clip as the current upper source. Headless: torso deviation stays 40.4 through 428→427 (was dipping to 30.3).
- **Sprint start (Leon "shimmy"), trace `traces/re6-trace-sprint-start-20261017-210442.jsonl` (6 sprint entries, 475 `FUN_00a57490` calls):** native NEVER plays BhB 18 (dash start) or BhB 40 for the player.
  - From idle / walk start / run start (`+0x5048` 1 or 6): action 8, phase 0x0f, L0 **A/54** (0x36) + L1 A/60 (blend 10, start frame = current start frame 0.8/4.3/6.8, speed 1.0), ~0.6 s, then phase 0x10.
  - From walk/run loop (2/7): straight to phase 0x10, L0 **A/78** + L1 **B/58** (0x13a) blend 20, start frame carried (2.8/6.0).
  - In the loop, L0/L1 swap between {A/78, B/58} and {B/60 (0x13c), A/78} with blend 1 and the same frame, `a6=0x00030000` (pair re-sort) — viewer plays A/78 alone (pair weights unknown, not modelled). L4 0x423/0x43b speed 1.2 (bank 4) also not modelled.
  - Sprint exits: 8→4 plays A/44 (+A/46) at carried frame blend 20, then A/68+A/70 run stop pair; 8→11 plays **A/80** (0x50) then A/68/A/70. Viewer still uses BhB 40 for sprint→idle stop — mismatch, NOT fixed yet.
  - Viewer fix: Sprint entry in `locomotion` no longer plays BhB 18; from Idle/WALK_START/RUN_START → A/54 (cursor carried from start phase) then A/78; from loops → A/78 at carried loop phase, phase DASH_LOOP. Headless: idle→sprint `A/54 → A/78`; `AUTOSPRINT_AT=4-99` run→sprint `A/44@~11 → A/78@11.3`. Blend still `tuning.blend_frames` (16) vs native 10/20 — not changed. New harness env `AUTOSPRINT_AT=<s>[-<s>]`. 52 tests pass.

## Weapon grip trace staged (2026-10-17) — shotgun sits wrong in the viewer hands [STATIC + trace not run]
User report: pistol "appears" right, shotgun wrong relative to the hands. Viewer mounts are render-fit, not native (`re6_archive/src/equipment.rs` `WeaponMount::right` 1012 (-16,-2,6), 1020 (-29,-2,6), socket 9 local cm).
- Static: player vtable 0x015ab678; vt+0x50 = `FUN_00fb47b0(model, jointNo)`: `idx = (*(model+0x398))[no&0xff]; idx != 0xff ? *(model+0x394)+0x10+idx*0xa0 : model+0xc0` (joint world matrix, 4x4 row-major, translation row 4). Current weapon = `*(player+0x46c8)`. uCoord fields +0x40 parent model, +0x44 parent joint no, +0x50 pos, +0x60 quat, +0x70 scale are [INFERRED], hence the trace also logs the matrix of whatever joint the weapon reports as its parent.
- `scripts/trace_gdb.py` `base()` gained `("joint", N[, chain...])` (world matrix of joint no N) and `("parent", chain...)` (world matrix of the parent joint of the object at chain). Tested offline against mocked memory.
- `scripts/sweeps.py`: helper `matrix_fields(prefix, chain, base_off)` + profile **`weapon-grip`** (per-frame 0x00AC28F2: weapon ptr/vtable, parent/no, local pos/quat/scale, weapon world matrix +0xc0, parent-joint matrix, player joints 8/9/13/14). Analysis plan: weapon-in-hand = inverse(j9)·wp (compare to viewer mount), left hand = inverse(wp)·j14 (pump grip). groups-only PASS. Run: `bash scripts/run_trace.sh weapon-grip`.

### Weapon grip trace result + native mounts applied (2026-10-17) [TRACE; IMPLEMENTED for 1012/1020]
- Trace `traces/re6-trace-weapon-grip-20261017-221349.jsonl` (Leon; handgun vt 0x01696050 → shotgun vt 0x01693698 → handgun; ~5 Hz under lag, zombie dodging did not matter: values are constant).
- The held weapon (`player+0x46c8`) is a rigid child of player joint 9 (parent model = player, parent_no 9, parent matrix == joint-9 world exactly), local quat identity, scale 1, constant local offset in every frame/action: **handgun (-13.968, -2.332, 6.857)**, **shotgun (-33.69, -2.258, 9.536)** cm; world reconstruction error ≤1.2e-4 cm. The same floats sit in the .rdata pool from 0x016ba09c read only by static initializer `FUN_014c0fe0` (weapon records built by `FUN_00e0f780`, vtable 0x016b9f84, 14 vec3s each). That table also holds other weapons' sets (e.g. -30.677/8.456/-2.187, -12.587/5.512/-1.72) — per-weapon mapping NOT decoded.
- Left wrist (joint 14) in weapon frame is constant: shotgun (-2.5,-5.1,-2.95), handgun (13.05,-3.80,-10.47); i.e. in joint-9 frame shotgun (-36.19,-7.36,6.59), handgun (-0.92,-6.13,-3.61).
- Viewer (`re6_archive/src/equipment.rs`): 1012 Wing Shooter mount → (-13.968,-2.332,6.857), 1020 Shotgun → (-33.69,-2.258,9.536) (was render-fit (-16,-2,6)/(-29,-2,6)); removed the 1020 `SUPPORT_GRIPS` anchor [0,-2,0] — with it the viewer left wrist was (-35.43,-7.92,4.85) (~1.9 cm off), without it (-36.24,-7.33,6.58) aiming / (-36.21,-7.38,6.63) idle = native within ~0.1 cm. Handgun wrist already matched (-0.92,-6.14,-3.62). New debug env `WEAPON_HAND_TRACE=1` (play.rs, after limb attach) prints joint 14 in joint-9 frame. Tests: play 52 + lib 97 pass.
- Assumption [INFERRED]: Leon's traced handgun = 1012 Wing Shooter (game vtable ↔ uWp id not mapped). Other weapons (1010, 1011, 1021, 1022, 1030, 1031, ...) keep render-fit mounts until the FUN_014c0fe0 table is decoded or traced.
- Supersedes the earlier "Shotgun 1020: mount-shift experiment REVERTED" section (that shift was render-fit; this one is native). That revert's concern still needs a live check: the right-hand trigger-squeeze / finger logic was tuned against the old `[-29,-2,6]` mount, so look at the right-hand fingers on the shotgun (and the Wing Shooter, which moved ~2 cm). Headless aim capture (`/tmp/sg_aim.png`) shows the left hand on the pump and the right hand on the grip.

### Slide flip 415 camera/actor fixes (2026-10-17) [IMPLEMENTED; residual PARTIAL, trace run]
- New viewer debug env `CAM_TRACE=1` (`re6_archive/examples/play.rs` `follow_camera`): per-frame action, l0 clip@cursor, camera entry, xfade timer, player pos/yaw, eye−player, camera forward yaw/pitch. Headless recipe: `CAM_TRACE=1 SHOT_CAM=follow AUTOSPRINT=1 AUTOMOVE=0,1 AUTOAIM_AT=1.5-99 AUTOMOVE_AT=2.0,0,-1,3.0,0,0 CAP_FRAME=400 bash scripts/re6cap.sh` (411 → 415 → 427). Compared against native `traces/re6-trace-slide-motion-20261017-104153.jsonl` (T4, 415 entry-local frame).
- Bug 1 (camera snap at 415→427): during 415 the Transform keeps the entry heading (`root_motion_yaw`, path frame) while `pl.yaw` turns; the camera smoother used `p.rotation` as its reference, so when 427 restored Transform = actor yaw the smoothed pose jumped ~140° and swung back over ~7 frames. Native smoother reference +0x200 = player root matrix with the actor quaternion +0x60 (trace getup-camera-smoother-frame). FIX: `smooth_camera(pose, Quat::from_rotation_y(pl.yaw), ...)`. Now 415→427 has no camera change, as native.
- Bug 2 (actor yaw −160° instead of −180°): 415 root yaw was scaled by the fade-in weight `w`. Native actor yaw reaches exactly −180°. FIX: 415 joins PRONE_ROLLS in taking full root yaw. Viewer now ends at −183° (3° over, unexplained; clip root yaw total not re-checked).
- After fixes (entry-local, viewer vs native): final eye−pos (28,45,99) vs (30,24,108.6); camera yaw final ±180 both; position path straight z 509 vs 507, x −21 vs −7.
- Lie neutral-pitch remap corrected in `re6_archive/examples/play.rs`: native cfg `+0xf4/+0xf8/+0xfc = -0.6/0.3/1.0`, whereas `update_aim_pitch` had passed identity `(-1,0,1)`. This suppressed the native `lie-D` gain (0.3) at neutral aim during the flip. Session1 trace plus headless capture now agree closely at action415 frame≈13 for joints1–3 up-axis: viewer `0.71/0.23/-0.11`, native `0.74/0.25/-0.15`. The early transition frames still differ; leave blend easing unchanged until native layer-weight semantics are identified. Added `lie_aim_pitch_uses_native_remap_at_neutral_camera` test. No live visual verification after the code change yet.
- Residual [PARTIAL]: mid-flip the viewer camera turns early (cam yaw −39° vs native −7° at clip f15; −65 vs −47 @f19–20; converges by f36–40). Unknown whether native runs the +0x1b3 player-local smoother branch during 415 (which would drag the camera with the actor) or the world-space branch, and what the raw entry-56 input is. Eye height is ~17–21 cm higher than native in the slide and after the flip (also before 415 — not a 415 issue). Trace `slide-flip-camera` still available for a focused follow-up; no fudge applied.

### Session plan after slide-flip fixes (user request 2026-10-17): flip animation 1:1, side dive, controller
- **Prior `slide-flip-anim` session COMPLETE, but its profile is now extended:** user followed the 3-trial procedure; trace `traces/re6-trace-slide-flip-anim-20261017-232419.jsonl` (591 records) includes play_motion, requestAction, per-frame player/layer/joint 0..3 fields for actions 8/411/415/418/427/446/447. It omitted blend-factor/control and camera-manager eye/target fields, so run the updated profile below. Root path/yaw is close; the Lie pitch remap above was a proven pose error; early 415 blend remains unresolved.
- **Deferred older request — `side-dive`**: profile remains staged for actions 1–8, 411, 419–433, 446, 447 to locate native side-dive (419–422) gates/motions. It is separate from the two current m01842 trace sessions below; not run.
- **Controller fix [IMPLEMENTED, cause verified from source + device caps]:** the user's pad (Hyperkin Competitor, usb 2e24:1124, xpad/GIP, kernel name "Microsoft Xbox Controller", gilrs GUID `06000000242e0000241100000c010000`) has no row in gilrs 0.11.2's bundled SDL_GameControllerDB, so gilrs used its default evdev map: analog triggers ABS_Z/ABS_RZ (0..1023) → `Axis::LeftZ/RightZ`, never `LeftTrigger2/RightTrigger2` → viewer saw no aim/fire (and no slide, which needs aim), and X/Y were swapped (BTN_NORTH 0x133 is xpad's X). Fix in `re6_archive/examples/play.rs`: `EXTRA_PAD_MAPPINGS` (standard Linux xpad row, same layout as the bundled "Hyperkin X91" row; derived from the device's evdev caps: keys 0x130,0x131,0x133,0x134,0x136,0x137,0x13a..0x13e, abs X,Y,Z,RX,RY,RZ,HAT0) injected via `SDL_GAMECONTROLLERCONFIG` at the top of `main` (user value appended → takes precedence). Startup log `gamepad … connected: <name>` (verified headless with the real pad attached: "Hyperkin Competitor"); `PAD_TRACE=1` prints mapped sticks/triggers/held buttons on change. Sticks read 0.00 at rest (no drift). The earlier "auto-walk" report most likely was the plain-stick-back → action 21 bug (fixed earlier); re-check live. Live trigger press NOT yet verified by the user.

### Follow-up: viewer flip and exhausted upper-body reports (2026-10-18) [PARTIAL]
- **Why the flip still looks wrong:** Action415 does run; it plays BhB44 and the viewer turns about 180° (entry yaw −105.35°, settled −284.51°). The mismatch is not a missing clip. Early body blending is visibly wrong: native trial3 at cursor2.83 has joint `j1_yy/j2_yy/j3_yy = .84/.68/.21`; a fresh viewer capture using the temporary linear fade at cursor3 has `.74/.82/.56`. By cursor≈10 both approach the target pose (native at9.68 `.73/.34/−.19`, viewer at10 `.73/.23/−.19`). This points to transition weight/starting-pose timing, not absent Action415 animation. The temporary linear Action415-only edit was reverted; `play.rs` is back to its prior `smoothstep(pl.fade)`. No viewer change should be made until the native traces identify the blend and exhaustion behavior.
- **Native blend/camera facts:** `FUN_00fb2e60` decrements layer0 `+0x3f4` by dt, then stores `FUN_00e949b0(layer+0x6c, remaining/duration)` at `+0x410`; the cubic's control values and how the factor is applied to the old/new pose still need runtime confirmation. The old trace omitted these values and camera eye/target. `slide-flip-anim` now records `+0x3f0`, `+0x3f4`, `+0x410`, `+0x41c/+0x420`, player `+0x4ed0`, standability inputs `+0x4f68/+0x301c`, action states `+0x4e68/+0x4e78`, camera manager eye/target, transition and override flags. The headless linear-fade capture completed (`bfe8681dc`), but its screenshot at update450 is after action427; use its logged joint data only as a provisional comparison. The native player position/camera world path remains unverified against a repeat trace.
- **Exhaustion remains unverified in the game:** natural headless exhausted locomotion uses InA block78 with its overlay active; cursor17.9→27.0 pose deviation changes 28.9°→34.8°, and no separate upper layer is present. This does not reproduce or disprove the reported live torso freeze. Action391 uses AcA80/81 and advances headlessly. `scripts/sweeps.py` profile `exhausted-upper` is ready to record normal melee, the same melee at zero stamina, then exhausted forward locomotion, including requests, stamina/status, layer frames/blends, and joints0–3.
- **Next two native sessions requested by user (m03527):** (1) `bash scripts/run_trace.sh slide-flip-anim`—repeat one clean aim-held slide→stick-back flip, keep camera pitch unchanged; this captures blend controls/factor and camera manager eye/target. (2) `bash scripts/run_trace.sh exhausted-upper`—normal melee, same melee at zero stamina, then exhausted forward locomotion. `python3 -m py_compile scripts/sweeps.py`, groups-only validation for both profiles, and `git diff --check` pass. Do not edit viewer until these traces are analyzed. Older side-dive and live Hyperkin trigger checks (m01129) remain deferred.

### Session 2026-10-18b: blend curve decoded, trace profiles corrected [STATIC ANALYSIS ONLY]
- **Blend curve (capstone disassembly of BH6.exe, bytes at 0x00A57490/0x00AC28F2 match the profiles):** `FUN_00e949b0(ecx=c, t)` returns `3·c0·t·(1−t)² + 3·c1·t²·(1−t) + t³` — a 1-D cubic Bézier with P0=0, P1=c0=`[c]`, P2=c1=`[c+4]`, P3=1 (constants 3.0 `0x16a7f70`, 1.0 `0x1510398`, 6.0 `0x1734768`). `FUN_00fb2e60` calls it with t = remaining/duration (`+0x44`/`+0x40`) and stores the result at layer `+0x60`; when remaining ≤ 0 it stores 0 and clears layer word `+6` bit 0x100. So `+0x60` runs 1→0 and is most likely the outgoing-pose weight (apply-side still unverified).
- **Layer layout:** layer i base = player `+0x3b0 + 0x140·i` (`FUN_00facf00`: `lea esi,[i*0x140 + edi + 0x3b0]`): `+4` motion u16, `+6/+8` state words, `+0xc` flags, `+0x40` blend duration, `+0x44` remaining, `+0x4c` frame, `+0x60` factor, `+0x6c/+0x70` Bézier c0/c1. Layer0: 0x3f0/0x3f4/0x3fc/0x410/0x41c/0x420; layer2: motion 0x634, frame 0x67c, factor 0x690, c0/c1 0x69c/0x6a0.
- **Curve presets** (selector at `0x005feb5b`, enum `[obj+0x28]`): 0 → `0x17a6c70` = (0, 1) = smoothstep `3t²−2t³`; 1 → `0x17a6c78` = (0.33333, 0.66666) = linear; 2 → `0x186def8` (.bss, runtime-initialised). Layer init `0x00fa8059` copies `0x186def8/0x186defc` into new layers' `+0x6c/+0x70`, so the player's default controls are runtime-only; no direct writer found by absolute-address scan. **The viewer's `smoothstep(pl.fade)` is exact iff the runtime controls are (0, 1).** The extended `slide-flip-anim` trace answers this directly.
- **Flip blend duration is native:** the user's 3-trial trace (`traces/re6-trace-slide-flip-anim-20261017-232419.jsonl`) shows Action415 `play_motion` L0 `0x12c` and L2 `0x12d`, a3 (blend) = 10.0, start 0, speed 1, a6 = 0x4, mirror 0; same 10.0 for 411 (0xc8/0xc9) and 427 (0xa4/0xa5). The viewer's `(roles.slide_turn, 0x12c, 10, OneShot)` is correct; the previous agent's 10↔1 toggling had no evidence behind it.
- **Profile fixes in `scripts/sweeps.py`:** `slide-flip-anim` also logs L2 remaining/factor/c0/c1 (`0x674/0x690/0x69c/0x6a0`). `exhausted-upper` was rewritten. The old version claimed it logged stamina, but it didn't, and it filtered `play_motion` to melee actions only, so exhausted locomotion overlays were never recorded. It now logs stamina `+0x3b00/+0x3b04/+0x3b08/+0x3b0c/+0x3b10`, per-frame layers 0–3 (motion/flags/duration/remaining/frame/factor/c0/c1) plus motion words for layers 4–7, and `play_motion` for actions 1–8, 373, 381, 382 and 391. The prompt no longer assumes sprinting drains stamina: drain is by repeated melee combos, and T1/T5 sprint so the trace can show whether sprint drains or not.
- **Unsourced viewer behaviour found (not changed; user asked not to touch the viewer until exhaustion is traced):** `tick_combat_state` in `re6_archive/examples/play.rs` (~line 5113) drains stamina by 150/s while sprinting and regenerates it at 100/s. Both values came in with commit 406532a without a source or PLACEHOLDER tag. Native regen `FUN_00a63c50` = dt × `+0x3b10` (per-action constant) × mode multiplier, and no native sprint drain is established. If sprint drains in the viewer but not in the game, the viewer reaches the exhausted state (InA upper bank) during ordinary sprinting. That would show up as a "tired/frozen" upper body which never happens natively in the same situation. The exhausted threshold `stamina ≤ 300` matches `FUN_00acaa20` (usable segments = 0 when stamina − 300 ≤ 0).
- **Next:** user runs (1) `bash scripts/run_trace.sh slide-flip-anim` and (2) `bash scripts/run_trace.sh exhausted-upper`. Then set the viewer blend from the measured c0/c1 and replace the stamina tick with the traced `+0x3b10` behaviour.

## Session 2026-10-18c: flip blend + stamina fixed from traces [IMPLEMENTED] / exhaustion pose [PARTIAL]

Traces (user ran 2026-10-18): `traces/re6-trace-slide-flip-anim-20261018-111222/-111514/-111715.*` (3 flips in -111715), `traces/re6-trace-exhausted-upper-20261018-112037.*`. User report: flip session "near perfect"; sprint and normal melee do NOT drain stamina; slides and melee prompts do.

- **Layer crossfade curve [IMPLEMENTED]:** every player layer 0–3 runs with Bezier c0 = c1 = 0, so native outgoing weight `+0x410` = (rem/dur)^3 (checked on 614 exhausted-upper samples, durations 10/15/20/30, |err| < 2e-3, and all flip samples). `re6_archive/examples/play.rs` `smoothstep` replaced by `layer_blend_weight(x) = 1 − (1−x)^3` (used by base fade, interrupted fades, upper fade). Root weight stays linear (unverified). Flip 415 check (headless flip recipe, JOINT_TRACE): cursor 3 viewer j1/j2/j3 yy .83/.64/.13 vs native 3.31 .82/.65/.11 (was .74/.82/.56). After the first sample native joint matrices match the viewer ≈3 frames earlier (one native update, dt ≈ 0.054 s ≈ 3.2 frames) with err ≤ 0.04 — consistent with the probe reading last update's matrices; not a viewer timing bug. Blend durations 411/415/427 = 10 confirmed again.
- **Stamina [IMPLEMENTED]:** removed unsourced sprint drain 150/s and flat regen 100/s (commit 406532a) — the sprint drain made the viewer go exhausted (InA upper bank, "paralyzed" torso) after ~5 s of sprinting, which never happens natively. New tick: `stamina += dt × stamina_regen_3b10(native_action_id) × STAMINA_REGEN_MODE_MULT (2.0)`; `stamina_regen_3b10` parses ACTION_TABLE.md's regen column (include_str). `+0x3b10` = cPlActParam f32 via `FUN_00a75530` (sweep 5's "no reader" was wrong; docs corrected). Measured Δstamina/(dt×`+0x3b10`) = 2.0 = sPlayer+0x174 mode mult. Leon's traced max was 800 (viewer still 1000; skill-dependent).
- Stamina costs seen: action 381 (melee prompt / attack_ex in this run) 800→725; slides ≈100 (deferred 0x31). Debit writers: `FUN_00aa52f0(cost)`, `FUN_00aa5390(segments×100)`, `FUN_00ace4c0` (vtable). Viewer only charges slides.
- **Exhausted state still untraced:** run 1 never got below 725 in probed frames (drain by melee doesn't work). `exhausted-upper` prompt rewritten to drain with back-to-back slides; frame/play_motion probes now also cover actions 0, 33–36, 411, 415, 427, 446. Tests: 55 pass (added `layer_blend_matches_traced_native_cubic`, `stamina_regen_uses_traced_cplactparam_rates`).
- **Next:** user reruns `bash scripts/run_trace.sh exhausted-upper` to capture the actual exhausted (≤300) layers/upper bank vs viewer InA overlay.

## Session 2026-10-18d: Jake Mercenaries exhausted trace [IMPLEMENTED stamina] / [PARTIAL exhaustion]
- Traces: `traces/re6-trace-exhausted-upper-20261018-120214` (Jake, No Mercy Mercs, max 800, two exhaustion episodes 341.1–352.1 s and 407.6–416.3 s; gate kept it to 2085 records). Also `-114216` (Leon, earlier unlogged run, min stamina 607, never exhausted — no exhaustion data).
- Stamina rules decoded + traced (see COMBAT_MECHANICS.md stamina section): usable/consume/add/gate. Viewer `play.rs`: `cplactparam()` parses cost+regen from ACTION_TABLE.md; `stamina_usable/consume/add`, `stamina_request_allowed` (refuses at take_ready), `charge_action_stamina` (immediate, at action start), `charge_deferred_stamina` (0x20 at 0.30 s, any action — replaces the slide-only code). Regen goes through `stamina_add` (300→400 snap). `native_action_id` now prefers `manager.current`. Test `stamina_segments_follow_native_consume_add_and_gate`.
- InA upper bank: exhausted locomotion (0 wait, 4 walk) plays L2 0x7xx (0x701, 0x73d); body actions while exhausted keep their banks (413 0x2bf, 446 0x8c7, 84 0x939, 447 0x93f though InA has clip 63). Viewer `Player::resolve_upper` masks exhaustion when `body_action` is set. Aim 33/34 normal (InA has no 87/91).
- Not reproduced: no dash (8) while exhausted (one A press at 411.9 gave nothing — weak; static says no sprint gate, so sprint is NOT gated in viewer). Sprint slide 411 needs dash, so "can't slide when exhausted" is consistent with that; aimed slide 413 (cost 0) did occur twice while exhausted.
- Open: exhausted melee 391 ("sluggish kick") never performed in a valid exhausted state (RT presses fell in prompt melee). Mercs mode mult 2.6 not modelled (viewer uses 2.0). Leon max 800 vs viewer 1000. +0x3b08 lock timer and +0x54 consume check undecoded.
- **Flip 415 instant-180 bug — ROOT CAUSE FIXED (2026-10-18d, user critical):** `update_player` ended with `tr.rotation = rot`, where `rot = from_rotation_y(root_motion_yaw(pl.yaw, turn_root_motion_heading, slide_turning))` — the *entry heading*, intended only to orient the clip-space root translation. So the rendered mesh stayed at the entry heading for all of 415 (and dash turns 0x..DASH_TURN_ACTIONS) while `pl.yaw` turned correctly, then snapped 180° when the action ended. Every earlier yaw check read `pl.yaw` (YAW_TRACE/JOINT_TRACE are actor-relative), which is why it looked correct in logs. Fix: `tr.rotation = Quat::from_rotation_y(pl.yaw)`; `rot` still used for translation. Verified headless with a 21-frame capture strip (`SHOT_FRAME` now accepts a comma list; extra frames saved as `<stem>-<n>.png`): body spins over ~27 frames and ends facing the new direction. pl.yaw path vs native (trace 111715): native actor yaw −122→58 over l0 frames 10–30, viewer same 180° over frames 1–28 (≈3-frame probe lag, as before). Live pad check by user still pending.

## Session 2026-10-18e — prone shoot / get-up (trace slide-flip-anim 20261018-125127)
- Native (trace): 427→433 on RT; refire 433→433; 433 finishing with LT released → 446 (stick idle) and 446→447 ~0.1 s later on stick-up (`+0x4e68` bit29 window = L0 coll-0 bit30, BhA 0xc6 frames 0–10). play_motion: 446 L0 0xc6/L2 0xc7 blend 20 a6=4; 447 L0 0x13e/L1 0x140/L2 0x13f/L3 0x141 blend 10. Weapon swap: 435 → 427 in ~0.35 s.
- Viewer bug: 433 finished into `select_get_up_action` → 447, but 447 was bound StateOnly, so the prone-fire clip froze ~60 frames then snapped to standing run; aim-release from 427 always used 449/clip 198.
- Fixes (re6_archive/examples/play.rs, src/lmt.rs): 446 → BodyMotion 0xc6 blend 20, 447 → BodyMotion 0x13e blend 10 (448 stays StateOnly, 449 keeps 198 as before, unsourced); BodyInput.get_up = `select_get_up_action(hp, +0x4e78)` used by body_action_step; `AnimBlock.events0` + `events0_at(frame)` (coll-0 runs); `ACTION_EVENT30_WINDOW` (bit29) mirrored from coll-0 bit30 during get-ups → 446→447 reselection. Headless: 433→446→447 at 446 frame 5 on stick-up, 447 plays clip B62 then hands to run. 56 tests pass.
- Not done: 447 L1/L3 layers (0x140/0x141) not modelled; prone weapon change 435–438 still StateOnly (no clip in trace — slide-flip-anim filters lacked 428–438; now widened to 427–438 + 446–449). Needs a rerun with prone fire + prone weapon swap.
- **Prone weapon swap 435 (trace slide-flip-anim 20261018-133632, user protocol fire×2 / L×3 / R×3 / L-R-L):** every d-pad direction → action 435 only (436–438 never). Swap pressed mid-slide is queued and 435 starts on 427 entry; 435 → 427 on end. play_motion 435: L0 0xa4 / L2 0xa5 restarted blend 1 (a6=4) + layer 4 = 0x115 (BhB blk 21, upper bones 1–14) blend 1; 435→427 only clears layer 4 (0xffff). 433 L0 0xa6/L2 0xa7 blend 1 (a6=4). 435 lengths alternate short (~13 frames) / long (~22) by target weapon; overlay blk 21 frame counts: Hg 21, shotgun ArB 17, TgB 25, Kn/Bo/Jr 14 → INFERRED overlay from the *new* weapon's stance bank (not proven; which 2nd weapon the user had is unknown). Viewer: `prone_weapon_change` flag set by the swap while prone/411/415 → 427 requests 435 (BodyMotion 0xa4 blend 1) + upper overlay 0x115; finishes when overlay ends; back to 427 only switches the upper off. PRONE_FIRE blend 10→1. Headless: 427→435 (16 frames, shotgun)→427, swap arm motion visible. Tool: re6_archive/examples/probe_events0.rs (`probe_events0 <lmt> <blk>..`).
- **Swap during slide (user live report + trace slide-flip-anim 20261018-135323):** d-pad during 411 (77.36) → gun unchanged until 427 (78.96) → 435 at 79.03 (≈5 frames after 427 entry) → 427 at 79.25. Viewer: `Player.pending_weapon_swap` holds a swap pressed during 411/415 and applies it when the slide ends (427 → 435 with the new weapon's overlay). D-pad Left/Right now step the weapon ring (native: L×3 alternated Wing Shooter/shotgun in 133632); previously Left/Right selected fixed slots 0/1, so a repeated Left did nothing. Headless: Wing Shooter shown through the whole slide, shotgun appears during 435. Viewer starts 435 on the first 427 frame (native ≈5 frames later — not modelled).
- **Open: 435 length per weapon.** Weapons confirmed by user: Wing Shooter + shotgun. 133632 alternation (pass A S-L-S, B L-S-L, C S-L-S) fits a 2-weapon ring with "to shotgun = short (bit28 by l0 ≈12.8, so ≤ ~14 frames) / to Wing Shooter = long (≈21.5, Hg/BhB blk21 = 21 frames)". Viewer's shotgun overlay is uWp1020 ArB blk 21 = 17 frames → viewer ≈4 frames long for shotgun. 135323 had two slide swaps both short, which doesn't fit the ring unless the weapon changed in between (unknown). Needs a weapon-id field in the trace (offset not yet known) and layer-4 frame count to settle which bank 0x115 resolves to for the shotgun.
- **447 "extra layers" are a directional turn variant, not arm layers (2026-10-18f).** `probe_tracks`/`probe_rootyaw` (new re6_archive/examples) on PlayerBase pl0000BhB: blk 62 (0x13e, L0) = straight get-up, root yaw static, root z 5→237 cm; blk 64 (0x140, L1) = same bones but root yaw animated 0→90° (quat y 0→0.707 by frame 31) and root travels +x 203 / +z 85 cm; blk 63/65 = their upper halves (L2/L3). Same scheme as aim strafe FUN_00a5d7e0 (layer1 weight = |frac/90|). Layer-1/3 weight source for 447 is UNKNOWN — trace 125127 had no layer-1/3 fields. Added to slide-flip-anim frame probe: l0_weight_3f8, l1_id_4f4/weight_538/frame_53c, l3_id_774/weight_7b8/frame_7bc, mirror_2f21 (layer rec = player+0x3b0+L*0x140; id +4, weight +0x48, frame +0x4c). Prompt gained the 4-direction get-up trials. Implement after that run (viewer `secondary` layer path already exists for aim strafe).

<a id="session-2026-10-18g"></a>
## Session 2026-10-18g — get-up/back-step trace and viewer port [PARTIAL]

- **Trace:** `traces/re6-trace-slide-flip-anim-20261018-150749.{jsonl,pad.jsonl,timeline.txt}` (capture wrapper ended with status 1 although `trace_ended.exit_code=0`, 968 probe rows, and artifacts were copied). User reported marker shots between trials, one accidental cover before the last test, and attempts with/without sprint.
- **Back-step result [TRACE]:** clean backward/no-sprint get-up at t≈102.860: 427→447 (motion 839, L1/L3 IDs 322/835, weights .00454), then action 4; no action 21. The sprint+back sample at t≈109.954 was **not** a clean prone comparison: it began in action 411 sliding; it proceeded 446→1 at 110.674→21 at 110.804→4 at 112.692 with A held and stick back. This supports action21 following a sprint-back input after stand-up, but does not prove it was initiated from prone. Accidental cover at t=123.193 was 411→453→129; final get-up at 131.711.
- **Viewer [PARTIAL]:** `re6_archive/examples/play.rs` now preserves raw left-stick axes on `Player`, uses the native camera-relative angle and gates request 21 on held sprint, magnitude ≥0.4 and strict rear angle >135°. The action remains held while the raw rear stick/power gate is held, and duplicate request writes are skipped while action 21 is current. The native `FUN_00a4a6a0(0)==0` camera-mode test and action eligibility test are not represented; do not replace them with an assumed `!aim` condition. This partial route fits the observed post-get-up sequence and preserves ordinary no-sprint back-turn behavior.
- **Get-up 447 overlays:** captured action447 samples vary in motion/layer IDs and L1/L3 weights (e.g. forward 831 / L1 320 / L3 833 / .0875; diagonal trials weights .6423, .2754, .4534 and .3847; backward/no-sprint 839 / L1 322 / L3 835 / .00454). The trace establishes direction/state dependence but not the selector or interpolation. Keep the viewer's fixed L0 clip 0x13e; do not infer a weight formula or wire a guessed secondary row. Generic L0/L1 and L2/L3 blending exists, but 447 does not populate it.
- **Verification / next:** `cargo test --example play sweep73_locomotion_actions_bind_and_exit_on_input_release` passed (1 passed). Repo-wide `cargo fmt -- --check` failed on existing formatting differences across `play.rs` and other files; no broad reformat was applied. See Session 2026-10-18h for later trace-backed get-up rows and the separate input deadzone/gate correction.

<a id="session-2026-10-18h"></a>
## Session 2026-10-18h — stick-power gate and directional get-up port [PARTIAL]

- **User request:** fix stick drift and incomplete prone/get-up direction/transition behavior using the existing capture; camera is expected to rotate during trials. No camera-still instruction is required.
- **Trace:** `traces/re6-trace-slide-flip-anim-20261018-150749.*` includes six action447 get-ups, three with A/sprint held (75.099, 118.148, 131.711) and three without (82.648, 92.849, 102.860). `play_motion` rows establish L0/L1/L2/L3 clips: 318/320/319/321 for positive local sector; 322/318/323/319 for negative side; 326/322/327/323 for rear. L1 and L3 weights match; examples .088 at +7.4°, .642 at +54.4°, .275 at −58.1° raw trace angle, .005 near −180°, .453 and .385 in later trials. Camera yaw changes and local angle changes are captured; the viewer must recompute direction, not hold camera still.
- **Native input correction:** the direct ghidra MCP proxy returned 404, which should have been disclosed earlier. However, `python3 scripts/re6_sweep.py --binary /BH6.exe --decompile FUN_00d9bec0 FUN_00a5d7e0` worked through `http://127.0.0.1:8000/mcp`. `FUN_00d9bec0` clamps stick axes, computes power and zeros angle/power at ≤0.3; `cfg+0x154=0.4` is the separate active-power gate, not the raw deadzone; run threshold `cfg+0x64=0.7`. `FUN_00a5d7e0` uses wrapped-angle/90° sector interpolation for aim strafe, but xrefs show no direct get-up evaluator call; same geometry for 447 is a trace-backed approximation, not proven call parity.
- **Viewer changes** in `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/re6_archive/examples/play.rs`: .4 activation threshold is applied to left-stick movement and right-stick camera input; action447 start and per-frame direction changes use four Bank B lower/upper clip pairs; paired L1/L3 are phase-locked and primary sector switches preserve phase with the existing 10-frame blend. Three rows are runtime-trace-backed; positive-rear `(320,324)` is inferred from BhB block68/69 (clip0x144/0x145) root yaw +180° and is not runtime-validated. No sprint/no-sprint split is hardcoded: trace shows the same directional layers in both groups.
- **Evidence limits:** pad logger's `neutral` direction label is a per-axis 0.5 classifier, not a centered-stick calibration; some neutral-labeled vectors have magnitude .67. Keep the native .4 activation gate; if drift persists, ask for a brief at-rest pad sample and tune/calibrate separately. Existing six traces plus authored clip root yaw are enough to implement all four sectors; no animation retake is needed now. A positive-rear runtime sample would only confirm the inferred fourth row. Action21 camera-mode/action-eligibility gates remain unresolved from Session g.
- **Verification:** final `cargo test --example play` passed 58/58 and `git diff --check` passed. Initial builds exposed E0502 because `pl.moves()` borrowed the whole player while mutating `pl.cur`; fixed by borrowing disjoint moveset/current-motion fields. `rustfmt --check` still reports existing unrelated formatting differences; no broad reformat. `FUN_00a5d7e0` decompilation is an ad hoc query, not a new numbered sweep.

## Session 2026-10-18i — get-up root yaw / rear-sprint get-up [PARTIAL]

- **User request:** fix ice-skating on right get-ups, no-sprint back get-up (should turn and walk/run per tilt, not run-turn), sprint+back get-up (native walks back via 21); then start dive-to-prone traces.
- **Findings:** user reported ice-skating on right get-ups, no-sprint rear get-up running back, and sprint+rear get-up not walking back. Root causes: (1) 447 never set `turn_root_motion`, so authored row yaw (rear 326 ≈ -180°, side ±90°) was dropped while the clip-entry-frame translation still played → sideways slide. Native actor yaw 87.8 → -91.8 over L0 frames 4.6–33.8 at trace t102.86, with `stick_4e98` staying ≈ -180° throughout (rows follow the entry frame, not the turning actor). (2) `FUN_00ac1c00` tail (`0xac7f9b`): with dash held (`uVar15`), `FUN_00a4a900()`, bit 8 clear-check, `FUN_00a4a6a0(0)==0` and rear sector `iStack_350==2`, `+0x4e78 &= 0xfffffff9` → get-up selects 446 and req[21] walks back (trace t109.954: 4e78 = 0x4009). req[8] dash also excludes sector 2 (`0xac4c0e`), so dash+rear leaves 411 via 446 not 418. (3) Bit 2 uses rescaled run power `clamp((p - cfg+0x154)/(0.95 - cfg+0x154))` ≥ cfg+0x64 (`0xac4518`, also the prone roll gate `0xac5da5`), i.e. raw ≈ .785, not raw .7.
- **Viewer fix (`re6_archive/examples/play.rs`):** 447 start sets `turn_root_motion` + entry heading; full authored yaw applied (like rolls/415); translation rotated by entry heading; row updates use stick angle relative to the entry heading; dash/rear clears 4e78 bits 1/2 (same partial gate as req[21]: FUN_00a4a900 / bit 8 / FUN_00a4a6a0 unmodelled); `BodyInput.dash` excludes raw rear stick; new `run_power()` feeds 4e78 bit 2, locomotion gait bit, and `prone_locomotion_request`. Headless checks (re6cap): rear 429→447 turns yaw -104.6 → -284.5 (180°) then moves backward; right 428→447 turns -90° and moves along the new facing; sprint+rear 428→446→21 walk-back (A82) without turning. `cargo test --example play` 58/58, `git diff --check` clean. Native 446→1→21 idle step is collapsed (viewer goes 446→21 directly).
- **Next:** user verifies in viewer; then dive-to-prone traces (`side-dive` profile, 419–422, staged in `scripts/sweeps.py`, not yet run).

## Session 2026-10-18j — aim+dash dives 420-422 port [PARTIAL]

- Analysed `traces/re6-trace-side-dive-20261018-180831` (trace good enough; T3/T4 were from walk, not run; one aborted T4 attempt at ~89 s). Native gate/consumers/evaluator documented in PLAYER_CONTROLLER.md "Aim+dash evasive dives 420-422 — 2026-10-18j".
- Viewer: `evade_dive_request` (gate `0xac6471`, fixed cones, angle positive = left), dash edge `sprint_pressed`, catalog 420→0xc0, 421→0xc2, 422→0xc4 blend 10, dive evaluator (event31 + aim release → get-up; end → 427 if aim). Request is placed before req21 back-step.
- Tests: `cargo test --example play` 59/59, `--lib` 97 pass. Headless recipe: `TRACE=1 CAM_TRACE=1 AUTOAIM_AT=1.0-4.5 AUTOMOVE_AT=0,0,0,2.28,X,Y,2.6,0,0 AUTOSPRINT_AT=2.3-2.5 scripts/re6cap.sh`; `/tmp/re6w/vd.py` summarizes dive displacement from /tmp/re6cap.log.
- Open: in-game feel check; forward 411 from standing aim untested natively; dive fire (bit29/req36), bits-12/13 and action-0x54 branches; 419 dispatch path; re6cap screenshots lag the sim (HUD frame earlier than cam_trace), so visual dive frames not captured.

## Session 2026-10-18k — forward aim dive 413 [PARTIAL]

- User trace `traces/re6-trace-side-dive-20261018-194830`: forward aim+dash is **413**, not 411 (9/9 requests, from 33/36/84). Viewer now requests 413 (`FORWARD_DIVE`, BhA 0xbe blend 20) from None/33/34/36; 413 shares the 411 evaluator with bit31 window (48, 54). Details + release-timing table in PLAYER_CONTROLLER.md "Forward aim dive 413 — 2026-10-18k".
- Early aim release is native: get-up at window start (frame 48), no 427, no reticle (413 aim mode 0).
- User-reported (not investigated, by request): viewer sometimes stays in prone after aim is released until aim is pressed again. Logged as BI-003; plan is a trace first, not a viewer code search.
- Tooling: `side-dive` probe action filters lack 33/34/36/84/413/416 — add them before the next trace. `rustfmt --edition 2024` was run on `examples/play.rs`/`src/combat.rs` (reformatted earlier sessions' unformatted hunks too).
- Tests: `cargo test --example play` 59/59, `--lib` 97 pass, `git diff --check` clean. Headless recipe: `AUTOAIM_AT=1.0-4.5|1.0-2.6 AUTOMOVE_AT=0,0,0,2.28,0,1,2.6,0,0 AUTOSPRINT_AT=2.3-2.5`; `/tmp/re6w/vd2.py` prints per-action clip/frames/displacement from /tmp/re6cap.log.

## Session 2026-10-18l — 413 frame data, prone release, roll event31 [PARTIAL]

- Analysed `traces/re6-trace-side-dive-20261018-205104` (no redo needed except optional 416 dive-fire). Findings in PLAYER_CONTROLLER.md "Forward dive 413 frames, prone release, roll event31 — 2026-10-18l" and BUG_INVESTIGATIONS.md BI-003.
- Viewer: `prone_roll_event31` (431/432 aim release → get-up at bit31 [48,51)/[85,103)). Tests 59/59, diff --check clean. Headless recipe: `AUTOAIM_AT=1.0-5.0 AUTOMOVE_AT=0,0,0,2.28,0,1,2.6,0,0,4.6,-1,0,4.75,0,0 AUTOSPRINT_AT=2.3-2.5`.
- Open: 416 dive fire (trace with aim held + RT late in dive), 413 viewer distance 345 vs native ~400, BI-003 "stays prone until re-aim" not reproduced.

## Session 2026-10-18m — camera-jitter trace setup [PARTIAL]

- User reported right-stick camera jitter (worst while walking); logged as BI-004. Native look integration decompiled (`FUN_00615c40`, see PLAYER_CONTROLLER.md "Right-stick look integration").
- New sweep/trace `camera-jitter` in `scripts/sweeps.py` (4 per-frame probes; `--groups-only camera-jitter` PASS). `scripts/pad_log.py` logs raw stick `axis` events (≥0.02 change); `scripts/trace_timeline.py` hides them unless `PAD_AXES=1` and formats the look/smoother probes. Viewer `CAM_TRACE=1` now also prints `look_trace` lines and `t`/`dt` at the end of `cam_trace` lines (appended, so old regexes still match).
- Next: analyse the trace: per-frame yaw step ÷ (dt·stick) → native rate table value; compare final view yaw steps while walking vs the viewer's `cam_trace`; check whether native body yaw / smoother frame steps per frame.

## Field guide: matching traces, the game and Ghidra (read before your first trace)

- **The loop:** decompile in Ghidra (`scripts/re6_sweep.py --decompile/--disasm/--xrefs/--rows`) → add a `sweeps.py` entry with `bytes` pins and a `trace` block → `re6_sweep.py --groups-only KEY` must PASS → user runs `scripts/run_trace.sh KEY` and plays the prompt → analyse `traces/re6-trace-KEY-*.{jsonl,timeline.txt,pad.jsonl}` → port to `re6_archive/examples/play.rs` → verify headless with `scripts/re6cap.sh` + `CAM_TRACE=1`/`TRACE=1` logs → document with status tags. The user runs traces and plays; agents run all Ghidra queries, `cargo test`, and headless captures themselves.
- **Unit tests are not traces.** `cargo test --example play` (e.g. `aim_dash_dives_follow_native_cones_and_evaluator`) pins already-confirmed native rules; never ask the user to run them as part of a trace.
- **Write the trace prompt as numbered trials** with a marker shot (or pause) between them so trials are separable in the timeline; keep the probe `actions` filter wide enough: frames of actions not listed are silently dropped (2026-10-18k lost all 413 frames this way). `"log": "every"` is capped at 100k records total.
- **Time:** jsonl `timestamp_ns` is wall clock at the breakpoint; timeline `t` is relative to `trace_started`. Pad times are kernel times (may lead the game by a few ms). The game runs slower under probes, so compare per-frame quantities with the logged `dt`, not wall time.
- **Core probes:** per-frame hook `0x00AC28F2` (`this=ebx` = player, `eax` = view matrix, dt = `*(0x0186E1B4)+0x10234`); `FUN_00a45ef0` requestAction (`caller` is a return address, often inside a dispatcher such as `FUN_00a48d80`, not the decision site); `FUN_00a57490` play_motion (`layer`, `motion` = clip id, `a3` = blend frames; ids ≥0x100 are bank B blocks `id & 0xff`).
- **Finding the decision:** requests are bytes at `uPlIntel+0x484+action` set in `FUN_00ac1c00` (pad → requests) and consumed by the *current* action's evaluator (ACTION_TABLE.md / `--rows N` gives the callback). Evaluator order decides priority (e.g. ready states never test req21, so dives beat back-step).
- **Conventions:** actor yaw = `2*atan2(q_y,q_w)` from player+0x60..0x6c (degrees); `+0x4e98` stick angle and viewer stick angles are both **positive = left**, camera-relative; `+0x4e9c` camera yaw. Run power is rescaled: `clamp((p-0.4)/(0.95-0.4))` vs 0.7 (raw ≈0.785). `+0x4e68` bit29 = fire window, bit28 = motion end.
- **Clip events:** `cargo run -q --release --example probe_events0 -- <pl0000BhA|BhB.lmt> <block>` lists event-bit runs as (end-exclusive frame, bits); bit31 = evaluator exit/get-up window, bit30 = fire window. Match these against the traced `l0_frame_3fc` at the transition.
- **Ghidra pitfalls:** thiscall decompiles show `param_1` = this; confirm stack offsets with `--disasm` before writing probe fields (`("esp", 0xC)` as base dereferences the pointer). No function boundary → disasm/objdump fallback (section above). Pin every probed address with a `bytes` step so a binary mismatch fails loudly.
- **Headless pitfalls:** `re6cap.sh` screenshots can lag the simulated frame; trust the `/tmp/re6cap.log` trace lines. Appending docs with python triple-quoted strings leaves a blank line at EOF → `git diff --check` fails; `rstrip` first.

## Session 2026-10-18n — camera jitter trace analysed, viewer camera fix [PARTIAL]

- Trace `traces/re6-trace-camera-jitter-20261018-231541` (user redid T6/T7 after zombie hits; T7 order L→R is harmless). No viewer-side `/tmp/viewer-cam.log` was recorded.
- Cause of the walking jitter: `smooth_camera` used the body-yaw frame; native uses translation only (fit 98.8–99.9% vs 86%). Now `Quat::IDENTITY`. Look rates are native now too: 3.0 rad/s, half while aiming; elevation 0.0396/frame fraction; per-axis .3 dead zone rescale. Details: BUG_INVESTIGATIONS.md BI-004, PLAYER_CONTROLLER.md "Camera-jitter trace … 2026-10-18n".
- Headless: `AUTOLOOK_AT=t,x,y[,t,x,y…]` drives the right stick (with `CAM_TRACE=1`); `/tmp/re6w/vj.py lo hi` prints body/view yaw deltas from `/tmp/re6cap.log`.
- Open: user play-confirmation; real frame-time spikes/collision ray not examined; exact `FUN_00abc8d0` curve (radial vs per-axis) not decompiled.

## Session 2026-10-18o — prone-turn and cover trace profiles staged

- User: prone turning glides the legs (BI-005); next goal is cover animation, then non-combat animation is nearly complete.
- New `scripts/sweeps.py` profiles `prone-turn` (actions 1–8, 33–36, 411–469) and `cover` (1–8, 33–36, 81–300, 450–453). Each has the play_motion probe, a requestAction probe, and a per-frame "layer frame" probe at `0x00AC28F2` with L0–L5 id/weight/frame (stride-0x140 guess from L0 id `0x3b4`; verify against play_motion). `--groups-only` PASS for both.
- No existing trace contains prone turning or cover. The viewer has no cover actions.

## Session 2026-10-18p — prone turn leg clips (BI-005)

- From the prone-turn trace: the action stays 427 and layer 0 swaps to 0xbc/0xba. The clip advances 0.6 frames per degree turned, and the body lags the camera by about 6°. Details are in PLAYER_CONTROLLER.md "Prone turn in 427" and BI-005.
- `examples/play.rs`: `Player.prone_turn_clip`, `prone_turn_step`, `prone_turn_clip`, `update_prone_turn`; player_move handles `PRONE_READY` before the generic prone yaw tracking. Test `prone_turn_follows_camera_with_lag_band_and_turn_clips`; 60/60 pass.
- Headless check: `AUTOAIM_AT=1.0-7.0 AUTOMOVE_AT=0,0,0,2.28,0,1,2.6,0,0 AUTOSPRINT_AT=2.3-2.5 AUTOLOOK_AT=4.0,1,0,5.0,0,0,5.5,-0.5,0,6.5,0,0 YAW_TRACE=1` (dive → 427 → look right/left).
- Cover is deferred: the user is researching cover input, because full-wall cover was hard to trigger. The `cover` profile is ready.

## Session 2026-10-19a — cover trace profile rewritten

- User-confirmed cover input: **wall cover = hold LT next to any wall**; **half-height object = on-screen prompt "A: take cover"**. The user also wants **A pressed without taking cover** traced (vault/climb over the object, A in the open). Recorded in COMBAT_MECHANICS.md.
- The `scripts/sweeps.py` `cover` profile now has trials T1–T11: wall cover via LT, low cover via A, vault over from cover, and A without cover (walk, run, open ground). The action filter `COVER_ACTIONS` is 1–8, 33–36, 60–300, 411–415 and 450–453. **The camera is logged this time**: QFPS pose blend (entry, yaw, elevation, crossfade), smoother in/out, player camera eye/target/transition/override flags, cam_ctrl_vt and the view matrix. Lesson from prone turn and dives: always record the per-frame layers *and* the camera for a new mechanic, and list every action the trial can reach.
- The layer offsets (`LAYER_FIELDS`, stride 0x140 from L0 id 0x3b4) are **verified**: on the prone-turn trace, l0/l2 ids equal the play_motion layer-0/2 motions (427: 164/165, turns 186/188, 413: 190/191). `--groups-only cover` PASS.

## Session 2026-10-19b — live viewer stuck in prone (BI-003, unresolved)

- User said viewer was open, Leon prone, and still prone after releasing Aim. Read-only X11 screenshot of window `RE6 — s1200` showed HUD `Idle clip 164 f66/81 upper Some(165) action Some(ActionId(427))`, `stick 0.00`, i.e. prone-ready 427 idle (not roll/fire). A later screenshot still showed 427, clip looping.
- Checked device state while investigating: evdev LT/RT ABS axes both 0/1023 (released); X11 mouse buttons all up. This does not reveal the viewer's cached `Player.aim_held`; process had no `AUTOAIM`/`AUTOAIM_AT` env override.
- Read `re6_archive/examples/play.rs`: `combat_input` sets `pl.aim_held = aim_down` each frame; `body_action_step(427, aim=false)` immediately returns get-up. Existing test asserts this path. Headless logs also show 427→446 on Aim release. No confirmed logic bug or safe semantic fix identified; do not force get-up before checking the app's internal Aim state.
- Added `aim {}` to HUD to distinguish input-state issue from evaluator/transition failure. Built `cargo build --example play`; 60/60 `cargo test --example play` passed, `git diff --check` clean. Existing running viewer is the pre-HUD process; needs restart for the indicator. After restart, reproduce: if HUD says `aim true` after release, investigate input source/focus; if `aim false` while 427 persists, instrument `player_move` evaluator selection/transition. BI-003 updated in BUG_INVESTIGATIONS.md.

## Session 2026-10-19c — BI-003 root cause: gamepad LT resting noise (FIXED)
- Live gdb on the stuck viewer: 427 with `body_action`/`manager.current` in sync, `aim_held = true`; `left_raw` LT = 9/1023 (0.0088) ≥ native 2/255 (0.0078), mouse buttons up. Unplugging the pad → immediate get-up. Evaluator was correct; host input noise held Aim.
- Fix: viewer-only `TRIGGER_NOISE_FLOOR = 0.04` in `examples/play.rs` (`combat_input` triggers + pad-macro `live_trigger`). `cargo build --example play` OK. Details in BUG_INVESTIGATIONS.md BI-003.
- Still open (unrelated): 435→427 drops L2 165 (viewer) vs native keeping L0/L2 0xa4/0xa5.

### Session 2026-10-19d — side dive 421/422 "feels off" (user report) [OPEN]
- Viewer headless check (`AUTOAIM=1 AUTOMOVE=1,0 AUTOSPRINT_AT=1.0-1.1 CAM_TRACE=1`, s1200): 422 plays L0 196 (0xc4) + L2 sibling as native, then 427 → 428 (stick still held). Animation IDs match `traces/re6-trace-side-dive-20261018-180831`.
- Camera is the visible problem: during 422 camera entry 47 keeps pitch ≈ −2° while the eye drops 142 → 44 cm, so the diving body leaves the bottom of the frame; at dive f51 and in prone 427/428 (entry 27) the collision ray clamps the eye to ~22–30 cm horizontal from the root (jumps to ~72 when clear). Native prone 427 (slide-flip-anim traces): eye ≈ 24 cm high, **113 cm** horizontal behind, target ≈ 100 cm high / ~280 ahead, pitch ≈ +12–17°.
- No native camera eye/target exists for 420–422 (side-dive traces only logged `cam_yaw`, which drifts ±4–8° and returns). New trace profile `scripts/sweeps.py` key **`dive-cam`** (motions, requests, pose, camera manager eye/target/transition/override for 1/33/34/36/84/413/419–433/446/447); `re6_sweep.py --groups-only dive-cam` PASS. Run: `bash scripts/run_trace.sh dive-cam` (prompt T1–T5 in profile).
- Next: run the trace; compare eye/target per dive frame vs viewer `CAM_TRACE`; investigate why the camera-collision ray clamps in open prone (viewer-only, no trace needed).
- **Correction (user):** the report was about the **slide 411 steered left/right**, not the dives. Dive-camera notes above remain valid but secondary.
- Static (local-mcp): 411 update `FUN_00dca2a0` plays only paired body 200 (0xbe if flag 0x20; flag 8 → start frame 40) and calls `FUN_00dbd490`: angle = `+0x4ecc` override, else if `+0x4e78` bit1: stick `+0x4e98` clamped ±90 (0 if |a|≥135), minus deadband `cfg(DAT_017d0468)+0x74`; nonzero → fixed ±60°/s yaw (`FUN_00fa7f00`). Viewer `slide_steer_step` lacks the bit1 gate, the deadband and the `+0x4ecc` override, and uses min-to-target instead of a fixed rate. No lean/turn motion call exists in the 411 update; existing traces only cover |stick| ≤ 28° during 411 and never logged L1/L3–L5.
- New trace profile **`slide-steer`** (LAYER_FIELDS L0–L5 ids/weights/frames, `+0x4ecc`, camera eye/target, joints 0–3 world matrices, play_motion every call, requests; actions 7/8/411/413/415/418/427/428/446/447/449). `--groups-only slide-steer` PASS. Run: `bash scripts/run_trace.sh slide-steer`.

## Session 2026-10-19e — slide-steer + dive-cam traces analysed, viewer fixed
- Traces: `traces/re6-trace-slide-steer-20261019-024018` (T1–T4; one accidental 411→453 wall cover at 72.06), `-023605` (short), `traces/re6-trace-dive-cam-20261019-024533` (421/422 dives → 427 → 446).
- **Slide 411 steering (native):** only L0 200 + L2 201 play the whole slide; L1/L3/L4/L5 empty → no lean/turn clip exists. Yaw changes at a fixed ±60°/s while the stick is out of the dead zone; turning starts at |stick| ≥ 15.45° and holds at ≤ 14.74° (all slide traces) → `cfg+0x74` ≈ 15°. **Camera yaw follows the body every frame during 411** (`cam_yaw[n] = yaw[n-1]`), so the camera-relative stick angle `+0x4e98` stays constant (~70–90°) and a held stick keeps turning for the whole slide (T1 turned −4°→88°). Stick sign + → yaw +. Steering stops when the stick is released.
- Viewer fix (`re6_archive/examples/play.rs`): `slide_steer_step` = fixed ±π/3·dt with `SLIDE_STEER_DEADBAND_DEG = 15.0` (no approach-to-target); the 411 steering block also adds the step to `cam.yaw`.
- **Dive/prone camera (native):** entries 47 (dive) / 27 (prone) sit on their **Middle** pose: prone eye 18–25 cm high, ~110 back, ~30 side, target ~95–105 high, pitch +13–16°, while aim pitch `+0x4ed0` ≈ 0. Entry 27 Middle = eye (−30,25,−110) tgt (−30,90,200) pitch 11.8°.
- Viewer bug: `PlayerCamera::at(cam.pitch)` treated the free pitch as an absolute angle against each entry's own Middle pitch, so a level look on entry 27/47/32 blended ~47% toward Down (eye 45 cm, pitch ≈3°, body leaving frame). Fix: `blend()` (pitch → −1..1 using entry 0) + `at_blend()`; follow_camera uses `e.keys.eval(t).at_blend(pcam.blend(cam.pitch))`. Headless dive: eye now 25 cm high / 114 back / pitch 11.8° (matches native). Remaining short eye in the s1200 headless run is real wall collision (AUTOMOVE crawls into a wall).
- `cargo test --example play`: 60 passed. Release build updated; the running viewer must be restarted.

## Session 2026-10-19f — dash(A)+stick-back camera swing: trace `dash-back-cam` [RUNTIME-VERIFIED writer + rate; trigger inferred; viewer IMPLEMENTED]
- User report: native stick-down = walk turn-around (body faces camera); pressing **A** then makes the camera spin ~180° behind the body and action 21 walk-back plays. Viewer has no camera swing for this (camera catch-up only for slide-turn/dash-turn in `play.rs`).
- Static: QFPS child (`*(player+0x3324)+0x1b0`) yaw `+0x294` has 16 direct writers (0x61be7c 0x61c654 0x622466 0x622cc6 0x622faa 0x623053 0x62361e 0x6237c6 0x62387a 0x623922 0x623a57 0x623a6b 0x62427f 0x625078 0x627eb2 0x628c93) plus look `FUN_00615c40` via pointer. Prime suspect: `FUN_006121e0` blend at 0x6237c6/0x62387a (a=`+0x29c` prev, b=`+0x294`, t from `+0x19e8/+0x19ec` timer or `pow(+0x1ad8|0x151f338, dt)`) — unconfirmed.
- Sweep `dash-back-cam` in `scripts/sweeps.py` (probe after each store + per-frame player/pad/child sample + req[21] + requestAction + FUN_00622890 mode). `re6_sweep.py --groups-only dash-back-cam` → PASS (Ghidra). Next: user runs `scripts/run_trace.sh dash-back-cam` (T1–T4 ×2), then identify the writer and port.
- **Result (trace `traces/re6-trace-dash-back-cam-20261019-122209.*`, T1–T5, gunshot markers ≈ t93.4/99.7/109.4/121.8/132.7):** the only writer that swings the camera is **0x61be7c in `FUN_0061a9c0`** (camera "refresh"/recenter, called from `FUN_00622890` at 0x623011); the suspect `FUN_006121e0` blend never fired. 0x623053/0x625078 are per-frame pass-through; 0x61c654/0x62427f/0x622466 only at load.
- `FUN_0061a9c0(child, yaw, pitch, p4, p5, _, up*)`: reflected fields `mbDelay` +0x31a, **`mbRefresh` +0x31b** (active), **`mRefreshInit` +0x31c** (request mask; registered at 0x614674/0x614700/0x61478c). When +0x31c bit0 set: target yaw +0x328 = heading of vector +0x1e0 (rotated by up), then +0x31c=0. While +0x31b: `k = pow(+0x32c, dt)`, shortest-path target (±2π), **`yaw = (1−k)·target + k·yaw`**, done when |Δ|<0.01 rad → +0x31b=0. Pitch same with +0x330 on +0x290 (bit1), +0x2a4 decay (bit2), +0x2a0 blend (bit3). Defaults: **+0x32c = 0.9** (0x152d9bc), +0x330 = 0.8 (0x15103a0). dt = 60 fps frames: T5 samples advance 4 motion frames and the remaining angle shrinks 0.65–0.67 per sample = 0.9⁴.
- Behaviour (superseded by follow-up below — stick is NOT required): recenter fires while **A held** and re-latches target = **body yaw every frame** (T5: cam tracks body during 21 with steady lag ≈ body rate·9 frames); after A release the last target finishes (T1 stop 0.25 s, T2 0.8 s after release). Fires in walk-turn sub 0x0c/0x0d without action 21 (T1/T2: action stays 4, sub 0x0d→0x07→0x08), in 21 (T3/T5) and from forward walk (T4). T3 (A held first) already had camera behind → tiny writes.
- **Not found:** the code that sets +0x31b/+0x31c/+0x1e0 (no direct `[reg+0x31b]` store besides clears; likely set by name through the MT property system or a struct copy). Trigger condition above is inferred from 5 trials, not from code. If needed: hardware watchpoint on child+0x31c during a dash.
- **Viewer [IMPLEMENTED]:** `play.rs` `player_move` after the root-motion yaw: `pl.cam_refresh_target = Some(pl.yaw)` while `sprint && !aim_held && body != slide`; then `cam.yaw = t + wrap(cam.yaw − t)·CAM_REFRESH_KEEP^(dt·game_fps())` (0.9), cleared at |Δ|<0.01; zeroes `turn_camera_yaw_remaining` while active (supersedes dash-turn catch-up). Build + 60 tests pass. Not visually checked by user yet.
- **Follow-up trace `traces/re6-trace-dash-back-cam-20261019-123312.*` (gunshot markers RT ≈ 70.8/75.0/80.9 … 164.2/170.8/178.4):**
  - *Test 1 (A tapped while standing, idle action 1, stick neutral, 3 hold lengths 0.34/0.30/0.14 s, t72.9/77.9/82.7):* recenter **fires anyway** — camera 113.7° → body −122.2° (150, 178, −163, −150, −141 … −122.6, stops inside 0.01 rad). So the trigger is **A held, stick not required**; target = body yaw. A pressed while aiming (t161.17, action 33 → 420) gave **no** recenter.
  - *Test 2 (walk toward camera then A, last 3 markers t167.03/174.60/181.95):* from idle the body starts walking straight at the camera (walk sub 01→06→07, body ≈ cam−180°, moves along body facing; no 0x0a/0x0c turn because the body already faced the stick). A → REQ 21 on the next frame; **body yaw frozen** in 21 (−71.5 / −77.9 / −101.4); camera swings ~175° the short way onto body yaw (102.8 → 53 → 6 → −21 → −39 … −71.3); motion **reverses** to opposite the body facing (dir −72 → +108, ≈50 cm per 0.4 s) = backing toward the new camera. 21 lasts while A held; A release → REQ 1 (idle) even with stick still down.
  - Viewer updated: dropped the `mag > 0` condition.

### Trace helper: zombie vac (`RE6_ZOMBIE_VAC=1`) [UNTESTED IN GAME]
- `RE6_ZOMBIE_VAC=1 scripts/run_trace.sh cover` — `scripts/trace_gdb.py:zombie_vac()` ports "Zombie Vac 1.0" (Steve Andrew CT): hook 0xe14c1a (`movss [eax],xmm0; movss xmm0,[esp+0x14]`, eax = actor+0x50, `[eax-0x18]==1` = player) → `jmp` to cave 0x1501100 (.text slack after vsize). Player store unchanged + copied to 0x1878f00 (.data slack); every other actor pinned to that + `RE6_VAC_OFFSET` (cm, default `0,10000,0` = 100 m above player). Patched once at start, no per-hit breakpoints. Logs a `zombie_vac` record (`ok`, `error`). Companions are probably pinned too (CT notes it sometimes grabs them).
- No freeze-time option: CT "Freeze Time" = Mercenaries timer (AOB not in our exe); "SLOW MOTiON" (BH6+B979A4) is the global time scale, so it would slow the player as well; "iNFiNiTE TiME" = mission timers.

### Cover T2 + aim shoulder swap (trace `traces/re6-trace-cover-20261019-143228`) [TRACED + VIEWER]
- **Shoulder swap** (77.3–90.2, 8 swaps): aiming 34, R3 → REQ 43 `pl_act_hand_type_change` (caller 0x00a47bf3, no play_motion) → REQ 34 (0x00a47a9e) ≈0.21 s later; 34's clips replay with `mirror_2f21` toggled (blend 10). Camera smoother input lateral offset (player-local x vs camera yaw) flips −40 ↔ +40, back/height unchanged, starting ≈0.13 s after REQ 43. Input progress per sample (all 8 identical): 0.20 / 0.64 / 0.84 / 1.0 → remaining ×0.765 per 60 fps frame, snap under ≈10%. Smoother FUN_00600c50 (r 0.7) lags on top.
- **T2 wall walk** (last marker, LT 167.71–174.81): 85 → 87 → stick sideways → **91** `cover_wall_hand_type_change` (116/117, play_motion a5 = 2.0, a6 = 5, 17 frames ≈0.215 s, actor does not move) **toggles mirror_2f21** → **92** (mirrored) / **93** (unmirrored), both 114/115 blend 10, 60-frame loop, body yaw fixed, root moves along body-local +x (unmirrored = yaw+90°) ≈125 cm/s (clip 141.7 cm / 60 f). Stick released → 87 at once (87 replays 108 with the current mirror). Same side again → 92/93 directly (no 91). LT release → 1. So the cover side **is** the stance mirror; camera shoulder follows it (cover eye ±44).
- Viewer (`re6_archive/examples/play.rs`): `cover_side_wanted` (stick ≥ 0.4, body-local 45–135°, negative = right = mirrored; ponytail: native sector bounds not found), `cover_wall_body_step(action, lt, finished, want, mirrored)` handles 85/87/91/92/93; 91 toggles `set_weapon_hand` before its clip, rate 2.0, root translation suppressed; catalog 91→116, 92/93→114. Viewer-only wall-end stop `cover_side_open` (into-wall ray 30 cm to each side; native edge/peeping is T3). Shoulder swap: R3 / middle mouse while in 33/34/36 → after 0.15 s toggle hand + re-switch cur/upper with blend 10 (action 43 not entered). Camera: `FollowCam.side` multiplies authored eye/target x, eased with 0.765^frames toward −1 when `stance_2f21` (applies to any stance flip, incl. F4 — unverified for scripted mirrors).

## Session 2026-10-19g — Urban Chaos Mercenaries stage located
- User clarified Urban Chaos is the Mercenaries city-street stage; do not assume prior `s1200` station/train map is Urban Chaos. Discovery workflow is in `GAME_MODES.md` (“Stage porting pipeline”): inspect `sNNNN`/`Scr` scenery models, Mercenaries thumbnails, layouts/collision/Soft, then run `probe_stage`.
- Best content match is **`s1202`**: `s1202Scr.arc` has street assets `mati_bill`, `yatai`, `gaitou`, `sinngouki`, reused `s0500_douuro` road model; the Mercenaries `st02` texture depicts a neon city street. `s1201` has underground/rubble (`s1201chika`, `s1201gareki`) and its spawn is in a mine-like lower area. The official localized title-to-ID mapping is still not decoded, so record s1202 as content-based Urban Chaos identification, not title-table proof.
- Unpacked `s1202.arc`, `s1202Scr.arc`, `s1202Soft.arc`, `s1202Etc.arc` into gitignored `extracted_assets/`. The earlier viewer omitted `.lot`-placed props; **Session 2026-10-19h below** records the follow-up that renders the complete base layout and verifies collision data.

## Session 2026-10-19h — mirrored grip solver + Urban Chaos scene completion [VIEWER PARTIAL]

> **Superseded in part by [Session 2026-10-19i](#session-2026-10-19i):** the mirrored grip below still bent the thumb backward (missing mirrored hand shapes/hinges, BI-009), and s1202 still lacked most building facades (material infix bug, BI-010).

- **Mirror grip:** `re6_archive/examples/play.rs` now lets `procedural_finger_grip` and its support anchor run in mirrored stance. `grip_hand_roles(weapon_left)` maps weapon and support hands/grip zones to the actual mirrored side; body X reflection remains, while weapon-local Y reflection preserves the local-X bore. The native left-hand attachment and per-weapon finger tables remain undecoded, so this is not claimed 1:1. Headless close-up: `CHAR_ID=0 WEAPONS=1020 MIRROR=1 AUTOAIM=1 CAM_FREE=0,30,70 CAM_AT=weapon GRIP_TRACE=1 CAP_FRAME=120 scripts/re6cap.sh /tmp/leon-mirrored-shotgun-grip.png s1200`; chain9 clearance improves from −0.52 cm animated to −0.06 cm post-solve. User should still verify pistol/shotgun interactively.
- **Urban Chaos:** user confirmed Mercenaries city-street stage. `s1202` remains a content-based best match (urban models + `st02` thumbnail; localized title↔ID table not decoded). `play.rs::setup` now draws 48 world-space scenery models plus 94/94 base `.lot` placements: 416 mesh instances across 17 unique model packages; `mOrder` uses the `LAYOUT_FORMAT.md` rotation table. Added observed SNORM layouts `0xCBF6C01A` and `0xA013501E` in `re6_archive/src/model.rs`; `sm1127.mod` decoded bounds match its header AABB. Capture: `/tmp/s1202-complete-static.png` visibly shows city shopfronts, cars, barriers and props. Launch: `cargo run --release --features viewer --example play -- s1202`; `CHAR_ID=1` selects Helena.
- **Collision:** s1202 native data exists and loads: `h_scr` 5,961 triangles (player floor/wall query), `h_eff` 47,101 triangles (camera collision). Collision-line capture `/tmp/s1202-collision-overlay.png` aligns with streets; `probe_spawns s1202` checked all 8 starts, each floor within +0.11 cm. The viewer’s controller/collision response remains approximate; Soft interactive props/wave script are not fully instantiated. Do not claim native collision parity based only on loading/overlay.
- **Validation:** `cargo test --release --features viewer --example play` passed **62/62**; `cargo test --release model::` passed **10/10** (88 filtered out); `git diff --check` on all touched code/docs passed. Headless s1202 prop render, collision overlay, and `probe_scenery` bounds check for `md0034` succeeded. These checks confirm viewer execution and loaded collision geometry, not native hand-pose or collision-response parity.

## Session 2026-10-19i

Two user-reported regressions from sessions 19h/BI-006/BI-007, both fixed and verified headless. Quirks distilled into [Quirks & Pitfalls](#quirks--pitfalls-read-before-touching-mirroring-or-stages).

### Shoulder swap bends the thumb backward (BI-009) [IMPLEMENTED, viewer-side approximation]
- **History:** BI-006 X-reflected the weapon (barrel reversed); the follow-up flipped pose horizontally and the thumb clipped through the gun (BI-007); BI-007's fix enabled the grip solver in mirrored stance, which then bent the weapon thumb backward.
- **Root cause:** in mirrored stance the per-physical-hand shape ids become `[13, 12]` (shotgun), so the lookups `(0,13)` / `(1,12)` miss the library (authored keys: (0,2),(0,12),(0,16),(1,3),(1,13),(1,1),(1,16),(1,20) from DmA 219, CoA 39/203, AcA 101/99) and both hands fall back to `pl.relaxed`. The solver then curled the relaxed left (now weapon) thumb about the hand-tuned left-thumb `-axis` hinge, which is not the mirror of the right-thumb hinge → backward bend (`GRIP_TRACE` chain 9 (40) θ [0.455, 0.651, −0.239], clearance −0.06, vs unmirrored chain 0 (24) [0.33, 0, −0.30]). Also the palm-knuckle filter used `is_left(c)` (left chains with the right wrist when mirrored).
- **Fix (`re6_archive/examples/play.rs`):** `mirror_hand_shapes(shapes, hand_parts)` adds every missing counterpart key by per-joint reflection through the hand part chains (`pl0001`/`pl0002`, counterpart id ± 16); `mirror_finger_hinges` builds `Player::finger_hinges_mirrored` (`a_i = −(B_i⁻¹·M·B_c·a_c)`), used by `grip_inner` when `stance_2f21`; palm knuckles filter `is_left(c) as usize == support_hand`. Unmirrored behaviour (incl. the left-thumb `-axis` hack for the support thumb) is unchanged.
- **Verification:** mirrored weapon thumb chain 9 (40) θ [0.338, 0, −0.30] clearance −0.14 == unmirrored chain 0 (24); weapon fingers identical; support thumb 24 [0.21, 0.27, 0.43] 1.41 vs unmirrored 40 [0.18, 0.30, 0.30] 1.47. Mirror-camera captures, flipped and compared side by side, match for shotgun 1020 and pistol 1010 (`CHAR_ID=0 WEAPONS=1020 MIRROR=1 AUTOAIM=1 CAM_FREE=35,30,-60.6 CAM_AT=weapon GRIP_TRACE=1 CAP_FRAME=120 scripts/re6cap.sh /tmp/mm1.png s1200` vs `MIRROR=0 CAM_FREE=0,30,70`). Native left-hand attachment/finger tables are still undecoded; interactive check by the user still useful.

### Urban Chaos missing walls / "broken" collision (BI-010) [IMPLEMENTED]
- **Stage ID verified:** `s1202` is the playable Urban Chaos map, not a cutscene variant: no `Demo`/`Stq` arcs; `s1202Soft` holds the Mercenaries FSM (Attack_Control, EmSet1202, Em_BossPop, RankUp, SecretEnemy_Pop, hasigo_off), em00–em20 enemy sets, it00/it01 items, k00 wood boxes (uSm1491), k01 time bonus (uSm5923), k02 combo bonus (uSm5924, up to y 1260 = rooftops), k03 ladders, `.nav`; `.stp` 8 starts. s120N contents: 1200 station/train, 1201 Edonia underground rubble, **1202 Lanshiang neon tram street (only city street)**, 1203 ice cave, 1204 carrier, 1205 s1205_00..05, 1206 Edonia s0301, 1207 rooftop/heliport (s0702), 1208 undersea (s0902/s0972), 1209 s0905 tank/pipes. `mes_file_eng.gmd` title order (Urban Chaos, Steel Beast, Mining the Depths, Rail Yard, High Seas Fortress, The Catacombs, Requiem for War, Liquid Fire, Rooftop Mission, Creature Workshop) is NOT index → s120N; `mes_system_eng.gmd` names Urban Chaos the default stage. Loader keeps loading `s1202`.
- **Root cause of missing geometry:** `re6_archive/src/scene.rs::model_materials` hides slots whose `.mrl` material has no `_BM` texture; Lanshiang buildings bind `s0023_BM-wall05`/`s0500_BM-ground00aa` (infix role tag), so `TexRef::has_suffix("_BM")` failed → 327 hidden slots (`y-kadotyabill_00` 27, `y-haibill_00` 26 of 30, `men`, `rikkyou`, `s0500_douuro`, `mati_bill`, …) = invisible facades and black road strips. The collision (h_scr 5,961 tris, h_eff 47,101) was correct all along; it just blocked invisible walls.
- **Fix:** `re6_archive/src/mrl.rs::TexRef::has_suffix` also matches `"{suffix}-"`; `scene.rs` falls back to `_NUKI` for albedo; `material …` log lines now include the model stem. Hidden slots s1202 327 → 16 (remaining: shared untextured material `0e8bf1f1` on buildings/tram, weapons/sm props as before); s1200 3, s1201 6, s0101 5 (unchanged-low). Test `mrl::tests::stage_library_infix_roles`.
- **Verification:** `cargo test --release --features viewer --lib` 99 passed; `--example play` 62 passed. Captures `/tmp/ug2.png` (before/after aerial: buildings now have facades/signage), `/tmp/u3b.png`; scripted run `AUTOMOVE=0,1 AUTOSPRINT=1 TRACE=1 SHOW_COL=1 CAP_FRAME=400 scripts/re6cap.sh /tmp/m1.png s1202` stops at a barrier at (−1394, 4, −4550), grounded throughout.
- **Still open:** Soft-layout gameplay props/waves are not instantiated; `0e8bf1f1` shader unknown; controller collision response simplified.

## Session 2026-10-19j — cover support-thumb fix, T3 wall-edge aim, T4 slide-to-cover [VIEWER IMPLEMENTED, headless-verified]

User reports/traces: thumb wrong in cover on the opposite shoulder; T3/T4 in `traces/re6-trace-cover-20261019-183825` (zombie hits interrupt some runs); T4 redone + T5 start + A presses in `traces/re6-trace-cover-20261019-220449` (stage s1202; **pad.jsonl only has `pad_error: no joystick device found`**, so no stick/button data in that run — check the pad device before T6–T11).

### Fixes / features
- **BI-011 cover support thumb (FIXED):** support hand ~70 cm off the weapon kept grip `want` 1.0 → thumb curled to its θ≈1.2 rad limit (backward bend, both stances; visible on the opposite shoulder because that hand faces the camera). `DistanceField::sample` saturates at `band` (2.5 cm), so `reach` was always ≤ 2.5 < near (6 cm). Fix: `re6_archive/src/grip.rs` `pub fn band()`; `grip_inner` ignores saturated clearances; fading out holds the last target. GRIP_TRACE prints `want`/`goal-dist`. Normal aim grip unchanged.
- **Hand mirroring:** `struct HandMirror` (`new`, `counterpart`, `mirror`) in `examples/play.rs`; clip finger tracks are mirrored onto the counterpart hand in the swapped stance instead of dropped.
- **BI-012 cover/slide body actions silently dropped:** `src/combat.rs` `is_player_evaluator_body_action` gates which body actions survive the manager sync; new actions not listed there start for one frame and locomotion takes over. Now `85 | 87 | 91..=105 | 129 | 138 | 453`.
- **T3 wall-edge aim** (play_motion L0/L2; even ids = mirrored): 96/97 peeping 126/127, 98/99 ready begin 118/119 (25 f), 100/101 ready loop 120/121, 102/103 end 122/123 (33 f), 104/105 fire 124/125 (one shot ≈0.72 s). Walk to an outer wall end with stick pushed → 99 (yaw snaps to camera, steps ≈60 cm along + 46 cm away from the wall) → 101 (yaw trails camera within ±11°) → RT → 105 → 101/103 → 97 peeping; push again → 99; push away → 91 → 92; LT up: peeping → 1, aim → 103 first. Blocked end → 87 (no aim).
  - Viewer: `COVER_PEEP/READY_BEGIN/READY_LOOP/READY_END/FIRE`, `COVER_EDGE_STEP (60,46)`, `COVER_EDGE_YAW_BAND`, `CoverWant {side, open}`, `cover_wall_body_step(..., fire)`, `CoverEdge` + `cover_edge_update`; `cover_side_open: [Option<bool>;2]` (Some(true) wall continues, Some(false) outer edge with free step, None closed corner). AUTOFIRE now also queues fire in edge aim.
  - Headless: `COVER_TRACE=1 SPAWN=-3850,100,950 SPAWN_YAW=0 CAM_YAW=0 AUTOAIM_AT=0.5-20 AUTOMOVE_AT=2,1,0,7,0,0,9,1,0,12,-1,0 scripts/re6cap.sh OUT s1200` → 93→99→101→103→97→99→101→103→97→91→92→98→100; with `AUTOFIRE=0.8` 101→105→101 every ≈0.8 s then 105→103→97. The s1200 spawn wall (2222,100,1095) is closed at both ends → 87.
- **T4 slide-to-cover:** sprint + aim → 411 slide; inside `SLIDE_EXIT_WINDOW` (30–60 f) with aim held and full cover (0x4000, not 0x8000 — **superseded 2026-10-20k: any 0xc000 cover qualifies, T5 slid into 0x8000**) ahead within `SLIDE_COVER_REACH` 120 cm → 453 (clip 206, 39 f; position settles at 29.7 cm from the wall, then yaw turns −180° → final yaw = slide yaw + 180, not the wall normal) → 129 loop (clip 130) while LT held → 138 (clip 154, 10 cm off the wall) → 1. Trace: 453 at 0.53–0.64 s after 411 with the wall 40/56/118 cm ahead. Non-cover target: 411 → 427 prone ready → 446/447 get up (existing path).
  - Viewer: `SLIDE_TO_COVER/SLIDE_COVER_LOOP/SLIDE_COVER_END`, `SlideCover`, `slide_cover_probe`, `slide_cover_body_step`, `BodyInput.slide_cover`. Headless s1202: `COVER_TRACE=1 SPAWN=2124,9,-4700 SPAWN_YAW=0 CAM_YAW=0 AUTOMOVE_AT=0,0,1,4.5,0,0 AUTOSPRINT_AT=0.3-9 AUTOAIM_AT=2.0-6 scripts/re6cap.sh OUT s1202` → 411→453 (2.77 s)→129→138, rest (2126,9,−3526) = trace rest z; aiming earlier (1.6/1.8 s) slides out short of the wall (no 453, correct). Capture `/tmp/slg.png` (crouched against the claw machine).
- **A presses in cover/standing (T5 tail):** 8 dash → 12 `pl_act_dash_wall_stop` when facing a wall → 1 (the user saw it as a camera recenter; see the dash-back camera notes in 2026-10-19f).
- **Tooling:** `SPAWN_YAW`, `CAM_AT=hand0|hand1`, `COVER_TRACE=1|2`, `examples/probe_wallrun.rs`, `examples/probe_coveredge.rs`.
- Tests: lib 99, `--example play` 62 pass (T3/T4 transition asserts in `cover_wall_probe_request_and_steps`).

### Open / caveats
- Edge fire is animation-only (like prone fire): no ammo/hit in the viewer path.
- Camera during edge aim and slide cover is the generic follow camera (untuned); the s1200 test edge has a rock wall 72 cm ahead, so aim captures look at rock (geometry, not a bug).
- 453 entry distance uses an explicit placement (ease over 10 f) rather than the clip root motion; minor ±3 cm wobble during the turn.
- T5 low cover (A) itself not captured (no 85/low-cover request in the 220449 trace); T6–T11 pending (user will record next).
- Native stick sector bounds for side selection: **45–135° is native-consistent** (2026-10-30). The chooser
  `FUN_00abeaa0` buckets on `0.7071` = cos 45° (camera-vs-cover-dir projection, `frame·fwd +
  0.7071·|frame·right| > 0`) and the cover aim table at `0x00ad1670` splits on `0.7072`, so lateral
  stepping wins only past ±45° off the stick axes — exactly the port's window, and side = sign of the
  lateral component. `ponytail:` comment in play.rs updated accordingly; only the *power* gate
  (`COVER_SIDE_STICK_MIN` = 0.4) still lacks a native producer value.


## Session 2026-10-20k

User request (paraphrased): port T5 (low cover, several entries) and T6 (aim over low cover, right-stick look up/down/left/right, 180° turn that unlatches from cover) from trace `traces/re6-trace-cover-20261020-002522` (s1202, pad OK); then review real collision of Urban Chaos and the other viewer maps and the map logic needed for ledge drops / ladder climbing (review only, no trace scripts); update handoffs so nothing is misinterpreted. User asked to stop and hand off at this point.

### Done — T5/T6 low cover [VIEWER IMPLEMENTED, headless-verified]
- **Trace facts** (play_motion clips, BhA bank, L0/L2): 127 `cover_wall_begin` (low) 128/129 · 129 `cover_wall_loop` 130/131 · 131 `cover_wall_end_to_ready` 134/135 (rolls ≈90 cm out, 180° turn → 427 → 446) · 138 `cover_wall_end` 154/155 · 171 `weapon_ready_begin` 150/151 rate 1.3, blend 0 · 172 loop 90/91 (+ turn partners 94/96, modelled since 2026-11-02 by `aim_turn_clip`) · 173 end 152/153 rate 1.3 blend 15 · 413 dive 190/191 · 453 206/207. `mirror_2f21` is always 0 in low cover (no shoulder swap observed).
- **Follow-up user trace `traces/re6-trace-cover-20261020-161324` (2026-10-20 16:13:24):** user reports repeating low-cover left/right movement, discovering and testing aim-peeks from both sides, looking up/down/left/right, then separately testing the over-cover aim option. The action log confirms side-peep routes 141→143→145→139 and 142→144→146→140, plus top-aim 129→171→172→173. This first follow-up's pad logger failed (`no joystick device found`), so retain it as action-only evidence. The current viewer does not bind/model 139/140; prior T6 implementation covers over-cover aim only.
- **Pad-correlated redo `traces/re6-trace-cover-20261020-163842` (2026-10-20 16:38:42):** pad logger opened `/dev/input/event23` (`usb-Hyperkin_Inc_Hyperkin_Competitor_00001B00E1460802-event-joystick`) and recorded 13,158 `pad` samples, no `pad_error`. L-stick left at 379.847 s precedes 141→143→145→139 at 380.457–381.359 s; L-stick right at 393.915 s precedes 142→144→146→140 at 394.678–395.455 s (repeated again at 409/410 and 439 s). Thus the input mapping is now evidenced: left→139, right→140. In each first side-peek sequence, a later large camera/right-stick turn leads to 175 `pl_act_cover_wall_end_to_ready`→427 `pl_act_lying_down_weapon_ready_loop`→428, at 387.673–388.032 s and 401.334–401.691 s; LT remained held until after the transition (released 389.855/402.923 s). User reports the turn as a full 180° and says it exits low cover into prone. This is distinct from the prior T6 claim that action172 unlatches to standing aim34 at about 85°; do not conflate the separate side-peek/over-cover paths or infer an exact threshold from this trace. Top-aim 171→172→173→129 occurred at 408.903–409.519 s, but 172 lasted only to 409.172; right-stick up/down samples begin at 411.027 s during side-peek ready actions 142/144, not while 172 is active. Thus the latest trace does **not** correlate pitch/turn controls with the top-aim loop; user visually reports that the over-cover option has no lock past a certain aim angle, but the input/transition needs a clean focused confirmation. User clarifies that the left stick must be held in the direction of the desired peek; do not instruct a neutral-left-stick test. Record the required left-stick direction and any resulting walking consistently for both left/right top-aim trials. Dedicated vault-over remains untested.
- **Latest user run `traces/re6-trace-cover-20261020-171647` (2026-10-20 17:16:47):** pad logger opened `/dev/input/event23`, recorded 12,449 samples, no `pad_error`; no 180° turn or 175→427 prone transition occurred. Three top-aim sequences were logged: 171→172→173→129 at 269.269–271.965 s, 275.949–278.033 s, and 287.124–288.436 s. Left stick was held up through each 172 interval, consistent with the user correction that stick direction is required to peek. There were **zero right-stick axis records** while 172 was active in all three sequences. The right-stick right rotation around 278.832 s occurred after the second top-aim path had already returned to 129, exited through 138→1, so it does not validate aim-over rotation. The user recalls doing one rotation, but this run does not correlate it to 172; request only a focused repeat if that particular behavior needs confirmation.
- **T8–T11 run `traces/re6-trace-cover-20261020-174424` (2026-10-20 17:44:24):** trace exited normally (`exit_code:0`, 11,607 records); pad opened `/dev/input/event23`, captured 6,232 records with no `pad_error`. T8 walk+A at a half-height prop requests 78 from action4 at 77.018 s, then 179 at 77.737 s. T9 sprint+A repeated twice from action8, with 78→179 at 88.393→89.129 and 102.241→103.007. User reports repeating T9 several times due to headtracking/zombies to avoid confounds. T10 walking+A in the open has a logged walking+A segment at 120.228 s followed by 77 (from8) at 121.287 and 179 at 121.882; user performed T10 twice and identifies the animation behavior as a native game bug, expected in the viewer and fixable later. Do not flag it as a viewer regression based on this trace. T11 at the end requests 411→453→129 at 189.447→190.142→190.816, then 138 at193.157. An earlier 411→453→129 also appears at 132.868–134.039; retain user's labeling of the final sequence as T11. User reports T8 perfect; all T8–T11 tasks are complete and need no rerun.
- **T7/vault evidence in the same run:** A presses while action172 was active (269.784–271.056 s, plus later taps) did not request 78/179, consistent with the user finding that A from cover position cannot vault. Three A presses paired with forward stick while standing/action4 at 296.580, 301.392, and 306.967 s each triggered 78→179 (296.595→297.335; 301.417→302.138; 307.010→307.741). The final attempt followed the final marker shot; positions changed from y≈0.28 to y≈100.28 and shifted ≈2.5–2.9 m, corroborating actual traversal. All three outside-cover attempts share the same action path, so the log does not identify which object, if any, was cover-capable but non-vaultable; user reports that such objects exist. No full test rerun is needed for the confirmed cover-vs-approach behavior; for trace-level object comparison, isolate one known non-vaultable object and one known vaultable object, both approached from outside cover with the same A+forward input.
- **Sequence:** LT held + A near `0x8000` cover → 127 (≈0.32 s, yaw snaps to back-to-wall, pos ≈30 cm from the face) → 129. In 129: stick toward the wall → 171 (yaw → camera, ≈19.5 cm out) → 172 (body yaw trails camera with ≈9.5° band; camera pitch changes nothing) → stick neutral → 173 (≈0.3 s back) → 129. 172 with body yaw ≈85–87° from into-wall → unlatch → 34 standing aim (native `push 0x22` @0xda79f9). LT up in 172 → 35; LT up in 129 → 138 (≈10 cm out) → 1; LT up + stick away → 131.
- **Viewer** (`re6_archive/examples/play.rs`): consts `LOW_COVER_BEGIN`, `LOW_COVER_ROLL`, `LOW_AIM_BEGIN/LOOP/END`, `LOW_AIM_RATE 1.3`, `LOW_AIM_STEP 19.5`, `LOW_AIM_YAW_BAND 9.5°`, `LOW_AIM_UNLATCH 85°`, `LOW_AIM_STICK_CONE 60°` (guess); `SLIDE_COVER_LOOP/END` renamed `CROUCH_COVER_LOOP/END`; `struct CrouchInput` + `crouch_cover_body_step` replace `slide_cover_body_step`; `SlideCover` gained `back`/`aim_yaw`; `slide_cover_probe` accepts any `0xc000` cover; 127 anchor set at request start; 413 dive may enter 453 inside `FORWARD_DIVE_EXIT_WINDOW`; `COVER_TRACE` now also prints releases. `src/combat.rs::is_player_evaluator_body_action` += 127, 131, 171–173. Unit asserts added for T5/T6. Tests: lib 99, play 62 pass.
- **Headless check:** `COVER_TRACE=1 SPAWN=-2519,18,-6800 SPAWN_YAW=0 CAM_YAW=0 AUTOAIM_AT=0.5-12 AUTOSPRINT_AT=1.5-1.6 AUTOMOVE_AT=3,0,1,5,0,0,6,0,1 AUTOLOOK_AT=6.5,0.6,0,12,0,0 scripts/re6cap.sh /tmp/lc.png s1202` → 127→129 (rest z −6748, trace −6749) → 171 → 172 (z −6768 = trace) → 173 → 129 → 171 → 172 → release at yaw −85.7 with aim held. Dive: same spawn with z −7050…−6950, `AUTOMOVE_AT=1.4,0,1` → 413→453→129. Captures look right (counter of the food stall).

### Done — collision / map logic review [REVIEW ONLY]
- Each map has exactly two collision files, `<id>h_scr.sbc` (player/world; what the viewer uses for movement **and** cover) and `<id>h_eff.sbc` (bullets/effects/camera, 8–13× more triangles). `Etc` arcs carry byte-identical copies. The viewer loads the real collision; s1200 `h_scr` has a known opening at the Mercenaries start. The broad viewer-side wall patch was reverted after it blocked the inner-terminal stairs; see BI-016 and the follow-up below.
- **`h_scr` surface-flag census** (triangles; floor = n.y>0.7, else wall):
  - s1202: `0x100` 3421 (generic, floors+walls) · `0x400` 270 wall · `0x4000` 236 · `0x8000` 309 wall (low cover) · `0xa000` 120 · `0x14000` 786 (full cover) · `0x20000` 65 · `0x24000` 76 · `0x28000` 450 · `0x10000` 20 · `0x40000` 8 floor-only · `0x1000000` 184 wall (above low cover).
  - s1201 additionally uses bit `0x1` (600 tris) and `0x80000/0x100000/0x800000/0x2000000`; s0101 uses `0x400000` (2746) and `0x28200`; s1200 `0x20000/0x22000/0x400000`.
  - Meaning confirmed only for `0x4000`, `0x8000`, `0xc000` mask (native `FUN_00a6d200`) and `0x1000000` (observed above low cover). **All other bits are UNKNOWN** — candidates for "no-cover", "climbable", "ledge/drop edge", "camera-only" etc. must be traced, not guessed.
- **Dynamic collision not in `.sbc`:** layout gimmicks in `sNNNNSoft/soft/stage/sNNNN/sNNNN_kNN.lot` — s1202: 8× `cSetInfoSmWoodBox uSm1491` (breakable crates, k00), time/combo bonuses (k01/k02), **2× `cSetInfoSmVLadder uSm9040`** (k03: (−569.5, 552.9, −4134.7) yaw −90°, (569.1, 550, −6612.9) yaw +90°, `mHeight` 550, `mbHandle` true), 6× `sm1048` set models (k04). Ladders elsewhere: s1200 `s1200_k10.lot` 1× `uSm9000` (603.5, 619.1, 1.8); s1201 `s1201_k00.lot` 4× `uSm9000` (two at y≈500, two at y≈0–5, yaws −90/0/+45/−45°). s1202 also has `hasigo_off.fsm` (stage FSM switching a ladder off). Crates remain outside the viewer collision world; the s1200 ladder is now loaded as an interaction volume, not solid collision.
- New tool: `re6_archive/examples/probe_lotinfo.rs` — `cargo run --release --example probe_lotinfo -- <lot> [ClassSubstring]` dumps every field of the `cSetInfo*` objects.

### Follow-up — s1200 start opening and inner-terminal stairs [ARTIFICIAL WALL REVERTED]
- The earlier fix inserted two synthetic full-height triangles at x=2350, z=600–1050 to block a reported out-of-bounds route from `(2222,100,895)`. User later reported a huge invisible barrier in front of the inner-terminal stairs (m02290); that injected wall was the clearest suspect. `collision_patches` was removed from both collision worlds and the wireframe; the authored h_scr opening is left open. Regression `collision_regression_tests::s1200_terminal_approach_has_no_synthetic_boundary_wall` now protects the approach from `(2222,150,895)` to `(2522,150,895)` from another guessed wall. The release example suite passed 80/80, including the open-approach regression, and the user confirmed the stairs are traversable (m02528). Retest the original trash/bench out-of-bounds report, which may return. If another wall remains, record exact coordinates and inspect authored h_scr/prop collision rather than restoring a broad patch.

### What still needs to be done / how (next agent)
1. **Ladders — climb-up IMPLEMENTED in Sweep 87 (see banner + `PLAYER_CONTROLLER.md` Sweep 87); remaining: user retest, wire s1201/s1202 ladders (`StageLadders` is s1200-only; s1202 bank is `uSm9040` `motsoft2/pl0000sm9040.lmt`, same F00–F0B), weapon hide during climb. (No mid-ladder interruption natively; the "exit crouch" was the user opening the quit menu — ignore.) Bullets below are pre-Sweep-87 history [PARTIAL]**:
   - Unfiltered trace `traces/re6-trace-ladder-20261022-205041.jsonl` establishes the native ascent: action `0x80000000`, slot15 bank `0x0bb47f30` installed by `FUN_00ca42c0` from the ladder object's slot1, then paired F00/F01, alternating F02/F04 steps, and terminal F08/F09. The asset is `Resident Evil 6/nativePC/arc/DX9/uSm9000.arc`, containing `soft\chara\pl\pl0000\motsoft\pl0000sm9000` (`pl0000sm9000.lmt`). `FUN_00ca3580` computes the 50 cm step progression. The other capture ends F06/F07; derive the terminal branch from native state rather than hardcode. Sweep83's `esp+0x20` return candidate is inside generic `FUN_00ca2140`, not the high-level state. Action24 (`pl_act_gadget`) does not confirm the crouch exit (m04717); the 205041 run had no shot marker (m05432).
   - For s1200, `s1200_k10.lot` has one handled `uSm9000` at `(603.4682,619.1328,1.791701)`, yaw −π/2, height600; the trace validates this as a top anchor with exits about ±50cm on its yaw-normal. Do not generalize this anchor convention to s1201/s1202; verify each fixture separately.
   - The viewer in `Resident Evil 6/re6_archive/examples/play.rs` still loads handled ladders as interaction volumes: bottom interaction SnapUps and top interaction runs traced action66 CoA8→10. This is not a climb. Implement the bank-backed ascent and vertical-root path, then replace the SnapUp regression with clip-order, height, interruption, landing, and missing-resource tests; user retest both in-game directions. User test (m03767) confirms the down-drop works but bottom-to-top snaps and falls back; top-floor support and held-input suppression were added. Reviewer `del_mvk837za_5icy` found that SnapUp was not gated on validated top support. The runtime now rejects ladder interactions without collision ground within 20 cm and snaps to the validated Y. Latest support-gate validation passed 2/2 targeted ladder tests, 100 library tests (1 ignored), and 82/82 full viewer example tests. Focused reviewer `del_mvk8dapm_t0cs` found no findings; `git diff --check` is clean. The user must retest both directions before calling climb-up fixed. Enemy ladder movement/knockback/attacks and `hasigo_off.fsm` remain unimplemented; decode the FSM before honoring it.
2. **Traced 1m surface traversal (implemented, needs in-game viewer retest):** trace bundles `traces/re6-trace-drop-down-20261021-030127` and `...-030337` establish 63 `pl_act_1m_up` (CoA2/3, +100cm), 64 prompted 1m down (CoA4/5 then 20/21, −100cm), 71 sprint-up (BhA236/237, +100cm; action7 run-stop when sprint released, action8/dash when held), 72 sprint-off (BhA238/239 then BhB40/41, −100cm), and 81 slide-down-to-cover (BhB50/51, −100cm, then action129). `re6_archive/examples/play.rs` now loads common `pl0000CoA.lmt`, plays paired native motions and root X/Z while following the traced actor-Y profile, detects a nearby ±100cm floor change from collision geometry, models traced phase timings, and seeds the 129 crouch-cover anchor after 81. Action 71 action7/8 behavior is represented by its clip/run-state handoff. The selector is an approximate adjacent-ground probe (45/80/120cm lookahead; 70–135cm delta); it is not a decoded native ledge prompt/collision flag system. Exact prompt location, other ledge heights/actions (65/66/73/74/79/80/82, 69/76, 556–570, 630), and dynamic geometry remain unverified. The drop-down profile has now been run; do not ask for another trace. Test the viewer in-game on the same ledge and report whether prompts, heights, transitions, and slide landing match.
3. **Unknown sbc bits:** write a probe that, per flag, prints triangle centroid/height range/normal so they can be visualised with `SHOW_COL=1`; correlate with what the player can do there in-game. Document results in `COLLISION_FORMAT.md`.
4. **Crates/gimmick collision:** `cSetInfoSmWoodBox` etc. need collision from their own model/`uSm` data (not decoded); until then the player walks through them.
5. **Low-cover open items:** A without aim near low cover remains untraced (distinct from T8's open-area A control). If validating top-aim camera control, do one focused repeat with right-stick input while 172 is visibly active; the 171647 run had no right-stick axis samples in 172. Hold the required left-stick direction (neutral-left-stick is not a valid test). `LOW_AIM_STICK_CONE` 60° remains a guess; fire from 172 is not wired (no traced fire in T6). Initial side-peek actions 133–146 are implemented in the viewer FSM; the full `play` example suite passes 62 tests, but the behavior still needs in-game validation. Low-cover side walk is now position-gated (see the 182742 note below); the 141/142 step-out/turn is still not placed. A full side-peek turn can request 175→427 prone while LT is held, per the earlier user trace. Camera in 129 is the generic follow camera and can hide the character; native unlatch limits come from `*(0x17d0468)+0x16c/+0x170` (runtime values unread — read them with a gdb probe to replace the 85° constant).
6. **Vault / A / slide tests:** T7–T11 are recorded. A from cover does not vault (user-observed and no 78/179 request during 172); outside-cover A+forward succeeds on tested props. The per-object cover-capable/non-vaultable distinction is not independently isolated in action logs; repeat only if trace-level proof is wanted, comparing named props with the same outside-cover input. T8 walking A and T9 sprint+A both trigger 78→179; T10 open-area walking+A triggers 77→179 and the user identifies the resulting animation as a native game bug—viewer first-pass logic now preserves this route as baseline behavior, potentially fix later. T11 slide into low cover ends 411→453→129. First-pass viewer routing for 77/78→179 has been added and passes the 62-test `play` example suite, but is not yet game verified. No T8–T11 rerun is needed.

7. **Sprint + right-stick trace:** `bash scripts/run_trace.sh sprint-right-stick` captures sprint clip/action requests, per-frame body pose and camera yaw, QFPS right-stick integration, and raw pad axes. The prompt asks for forward+sprint with right stick held right, then left, plus a right-stick-before-sprint trial. Profile is listed and Python-compiled; native run `ba09f7442` is active and awaits the prompted trials before the viewer comparison.

### Notes
- Ghidra MCP returned `Error 404: Not Found` for every call this session (bridge down); use `objdump -d --start-address=… BH6.exe` as fallback.
- In trace jsonl, not every `play_motion` record has `action_f58`; use `r.get('action_f58')`.

### Follow-up — trace `traces/re6-trace-cover-20261020-182742` + side-walk fix [VIEWER FIXED, headless-verified]
- **Native facts (s1202, pad OK):** 134/135 loop clip 0x88 and are *position-gated*, not clip-timed — same tri-state as the full wall: cover continues → keep walking; outer end with free space → 141/142 ready-begin (callers 0x00a5acf4 / 0x00a5ad19); closed/blocked end → 129 and it *stays* in 129 with the stick held (105.97: ≈69 cm walk then 4.6 s in 129; 168.25: blocked after ≈20 cm). This is why peeking "depends on the object": only open ends allow it. From 129 already at an open end the stick goes straight to 141 (191.15).
- **Side ↔ action mapping (corrected):** 127 enters unmirrored. Stick right with mir=0 → 135 directly (129→135 caller 0x00a48935); stick left → 133 (mir → 1) → 134. Sets are right/unmirrored 135/142/144/146/140 and left/mirrored 134/141/143/145/139. 133 only plays when the requested side differs from the stance.
- **141/142** steps the actor ≈50–75 cm diagonally out around the edge and turns the yaw ≈180° to face out — **viewer does not place this yet** (actor stays at the walk end).
- **Accidental dive roll explained:** L3 (stick click) in low cover → 421 `pl_act_go_lying_down` (caller 0x00a48e6d) from 129 (141.21) and from 143 (195.31) → 446 (→447 with stick held). Viewer maps L3 to sprint and has no 421-from-cover route yet.
- Peek loop + stick neutral → 145 → 139; LT release in 143/144 → 35 (viewer: 138); 413 dive → 453 → 129 reconfirmed (203.5).
- **Viewer bug fixed** (walking along an invisible wall): the old FSM only left 134/135 on `finished`, but clip 0x88 loops, so the walk never ended and `slide_cover.rest` kept being carried forward with no wall check. Now `LOW_COVER_*` arrays are [unmirrored, mirrored] = [135,134] etc.; `CrouchInput` gained `mirrored` + `open`; `crouch_cover_body_step` uses `Player::cover_side_open` (measured from `slide_cover.rest`/`back` in crouched cover and accepting `0x8000` surfaces) — continue/peek/129; stick released in a walk → 129; 133 just flips the stance. `COVER_TRACE=3` prints per-frame body/pos/yaw.
- Headless: `COVER_TRACE=3 SPAWN=-2519,18,-6800 SPAWN_YAW=0 CAM_YAW=0 AUTOAIM_AT=0.5-14 AUTOSPRINT_AT=1.5-1.6 AUTOMOVE_AT=3,-1,0,8,0,0,9,1,0 CAP_FRAME=840 scripts/re6cap.sh /tmp/lcside.png s1202` (needs bash timeout ≥300 s) → 129→133→134 walks x −2519→−2387 → 141→143 (stops at the counter end) → neutral 145→139 → 133→135 walks to −2613 → 142→144. Before the fix 135 walked ≈300 cm into collision and never ended. play tests: 62 pass.
- Next: place 141/142 step-out + 180° turn from the 182742 positions; add L3 → 421 from 129/143; LT up in 143/144 → 35.

### Follow-up — "low cover stands up instantly" in traces 192018 / 192303 [ROOT CAUSE: tracer frame hitch, not game logic]
- **Symptom:** every 127 `cover_wall_begin` → 129 → 138 `cover_wall_end` (caller 0x00a48831) after 1–3 samples with LT still held. Slide-to-cover worked.
- **Why 129 exits:** 129 evaluator 0x00abe360 first calls `FUN_00ab9f00`, which exits via `FUN_00a48790` (→138) when the cover probe byte `player+0x5074` is 0. The probe `FUN_00a6d200` (from `FUN_00ac8750`) casts, while 4e68 bit12/13 (in cover) is set, along **actor yaw + π** (behind the actor). In the bad runs 127 ended while the actor still faced the wall (yaw unchanged: −90.0/91.3; or only 15–25° turned), so the probe pointed away from the wall → miss → 138. `4e78` bit20 (cover valid, set in `FUN_00ac1c00` @ `/tmp/ac1c00.c` ~1377) is already clear at the 127→129 request (0x4100/0x4180 vs 0x104100 in good runs).
- **Why the turn is missing:** the 180° turn in 127 is clip 128 root rotation (bone 255 rot keys: frames 0–11 hold, **11→15 turn 180°**, 15–18 hold; trans z 0→−95.5 cm). `probe_rootyaw <lmt> 128 1` now takes an optional key step. 127 update `FUN_00da6ca0`: phase 1 sets 4e68 bit28 (`FUN_00a45ec0(0x10000000)`) once `FUN_00fa8180(player+0x630)` = layer2 `(+6 & 5)!=0`. The layer update `FUN_00fb2e60` sets bit 1 when `int(newFrame + step + 0.0005) >= int(end)`, a one-step lookahead that reuses the **current** step. Then the 127 evaluator 0x00abe2c0 requests 129 on bit28 (caller 0x00a48788). The root-yaw delta is applied about one update late, and the 129 request drops whatever is still pending.
- **Deterministic criterion (checked against every 127 entry in 161324/163842/171647/182742/192303):** with the first two `layer frame` samples f1, f2 in 127, the entry fails exactly when `f2 + (f2 − f1) ≥ 18`. That means a single update stepped ≈7+ motion frames (≈0.12 s hitch) around frames 3→11. Failures: 3.3→10.7, 3.7→11.1, 3.2→11.3, 4.1→11.5 (161324), 4.6→11.3 (171647 at the same −104,−3025 wall that succeeded twice in that run). Successes: 3.0→9.5…9.8, 3.6→9.7 (≤17.3). Same wall and probes otherwise. The per-entry stall comes from gdb: the 127 start fires ≈9 `play_motion` breakpoints plus the smoother/QFPS/requestAction probes. The later sessions ran slower overall (QFPS samples 14.4/s vs 19/s), which pushed the second step over the threshold every time.
- **Implications:** the real game at 60 fps (step 1) never hits this. The viewer is unaffected (LOW_COVER_BEGIN sets `pl.yaw = sc.back` directly). For future traces of short root-turn actions, reduce breakpoint load (drop the `camera smoother`/`QFPS` every-hit probes, or restrict `play_motion` to layers 0/2) and discard entries that match the criterion above instead of reading them as logic.
- Static map of 129 evaluator branches (ctx = uPlIntel, request bytes): 0x4a6 Aim==0 → exit; 0x4c1 → `FUN_00a48680`; 0x73e → 698; bit12 block: 0x4dc → `FUN_00a5a710`; 0x4e6/0x4e7/0x4e0/0x4e1 → `FUN_00a48840`/`FUN_00a5a8b0`/`FUN_00a488e0(5/6)`; bit13 block @0xabe5ee: 0x506 → `FUN_00a5a710`(sel 3), 0x52f → `FUN_00a5a8b0`(|0x800), 0x511/0x512 → `FUN_00a5a8b0` (stance 0x3b70 dependent, |1 / |2), 0x50a/0x50b → `FUN_00a488e0(9/10)` when 4e68 bit19 clear else `FUN_00a48840(|0x20000)`. Not yet mapped: which ctx byte is L3/A (→421 via `FUN_00a48e6d` caller) and the 141/142 placement math.

### Follow-up — static Ghidra sweep: low-cover dive, LT-up, 141–146 placement [VIEWER DONE, no new live test needed]
- **Dive from low cover (A or L3 = dash, pad 0x4000):** request gen in `FUN_00ac1c00` (in cover, LT held, move-stick mag ≥ cfg+0x154). `+0x4e68` bit2 clear (129/134/135/139/140) → facing-relative cones: front |a|<70 → req420, right −135..−70 → req421, left 70..135 → req422, back none. bit2 set (143/144) → camera-relative: back |a|>135 → req420, left → 421, right → 422. Consumer `FUN_00ab6360(ctx, pl, flip)`: req420 in low cover (`a451b0(3)&0x48`) → `FUN_00a48ca0` → **131 roll**; req421/422 → `FUN_00a48d80` → 421/422, with flip (129/134/135/139/140 pass 1, 143/144 pass 0) setting `+0x4ec0 = π` (dive yaw rotated 180°). Net effect: the world dive direction follows the stick on screen. Verified against 182742 (129→421, 143→421, both L3 + stick screen-left). Viewer: `low_cover_dive` (re6_archive/examples/play.rs ~:432).
- **4e68 bits:** bit12 = high cover, bit13 = low cover (from `FUN_00a48b60`/`FUN_00a48680`), bit14/15 = mirrored/unmirrored side, bit2 = ready/peek-aim (141–144).
- **LT release:** 143/144 `FUN_00abf370` → `FUN_00a47ae0` → 35 (496/504 in stage modes 0x226/0x227) — viewer releases to standing. 141/142, 145/146 ignore LT. Others → 138 via `FUN_00a48790`.
- **129 + stick away + LT up → 131** (req130 → `FUN_00a5a710`: |stick yaw − a45c40| ≥ 120° → snap yaw back+π → 131 low / 89 high; else 33). Matches trace 002522.
- **141/142 step-out** (init `FUN_00dc9700`, update `FUN_00db7090`): saves start pos `+0x50b0`, θ = wrap(yaw + π) → `+0x50c0`; offset = (side·cosθ − 46·sinθ, 0, −side·sinθ − 46·cosθ), side = mirrored ? +60 : −60; linear over 13 layer frames (15 high), then snap. Clip 0x8c root: no translation, constant 180° root rotation. Verified exactly on 182742 (141: (−55.2, +51.5); 142: predicted (−2844.34, 2358.88) = trace).
- **145/146 return** (class DTI 0x01809878, vtable 0x016b368c: init `FUN_00dc9b70`, update `FUN_00da7c00`): target = `+0x50b0` / wrap(`+0x50c0`+π); actor yaw snapped to target ∓ 3.1241395 (mirrored −; bit14/15 variants ±3.106686 only if on the wrong side); `FUN_00638a60` interpolates pos+yaw over 19 frames (22 high). Clip 0x90 (0x98 if bit16, 0x7a high), blend 15.
- Viewer: `low_cover_step_out`, LOW_COVER_STEP_* / RETURN_* consts (play.rs ~:333–349); placement block ~:8476 (141/142 lerp rest→out over 13 frames, 143/144 hold out with yaw back+π, 145/146 lerp back over 19 frames with yaw back ± 179°·(1−k)). Test in the dive test (~:11459). `cargo test --release --example play` → 62 pass.
- **Still open:** cover camera framing (182742 smoother offsets noted earlier; no static derivation yet). Wider question not tied to cover: tracer hitch — see previous section for probe-reduction advice before any new live trace.

### Follow-up — low-cover camera trace setup (minimal probe)
- Added `cover-camera` to `scripts/sweeps.py`, runnable with `scripts/run_trace.sh cover-camera`.
- This sweep uses one per-frame hook (`0x00AC28F2`) to sample player pose/action and final camera-manager eye/target/transition/override fields. It intentionally excludes requestAction, play_motion, QFPS, and `FUN_00600C50` smoother breakpoints (the expensive probes that contributed to the prior tracer hitch). Gamepad logging remains enabled for input correlation. The hook still fires each frame, so this is a reduced-overhead trace, not a zero-overhead capture.
- In-game protocol: one familiar low wall, quiet area. Stand still 2 s; enter low cover and hold neutral 2 s; side-walk to one edge; peek with LT and neutral sticks 2 s; return; repeat on other edge. At each side slowly pan right stick left/right while holding the same cover action, then recenter. Leave cover and stand still 2 s. No A/L3 or sprint. Exit normally through menu.
- Outputs are the normal `.jsonl`, `.pad.jsonl`, `.timeline.txt`, and `.gdb.txt` under `traces/`. The per-frame camera eye/target can be compared against player position/orientation by action and stick input. Do not combine with other sweep keys.

### Follow-up — reduced low-cover camera trace `cover-camera-20261020-212834`
- Saved bundle: `traces/re6-trace-cover-camera-20261020-212834.{jsonl,pad.jsonl,timeline.txt,gdb.txt}`. One JSONL contains 3,479 camera/player samples across ~93 s; both low-cover sides were captured. Sequences include 129→133→134→141→143→145→139 and 129→135→142→144→146→140; eye/target/transition/override fields were populated. The single per-frame probe averaged ~37 samples/s (previous heavy traces were ~14–19), a substantial reduction in slowdown.
- Next camera analysis: compare player-relative eye/target by action (especially steady 143/144), mirrored stance, and right-stick pan segments. This bundle is a useful baseline, but does not yet justify a viewer camera change.
- User observation (sub-test, not isolated by this camera bundle): while in ordinary full-height wall cover, pressing A makes Leon crouch as if in low cover; pressing A again stands him back up. The camera sweep omitted full-height cover rows 85–103/182+, so it cannot identify those transitions. User later clarified this is easy to trace; a dedicated low-overhead `cover-wall-a` trace now covers it (see below), superseding the earlier static-first plan.

### Follow-up — cover camera rule resolved from trace + authored profile data
- **No viewer code change was needed.** Native trace `cover-camera-20261020-212834` and the shipped assets identify the existing rule precisely: LMT event collection 2 selects the camera profile, then `follow_camera` mirrors profile X by stance (`stance_2f21`). In camera-right coordinates, mirror 0 gives negative lateral offset and mirror 1 positive.
- Verified profile mapping in `pl0000BhA.lmt`: blocks 0x82 (129 loop), 0x88 (side walk), remap to entry 2; block 0x94 (139/140 peep) → entry 39; 0x8c (141/142 begin) → entry 146; 0x8e (143/144 ready loop) → entry 26; 0x90 (145/146 end) → entry 39. (Block IDs are hex; `AnimBlock.id` prints decimal.)
- `pl0000.UNK#33046CD5` authored middle camera keys: entry 2 eye/target X = −50 cm, eye Z −135 / target Z +200; entry 39 X = −95 cm, eye Z −115 / target Z +200; entries 26 and 146 X = −38 cm, eye Z −70 / target Z +200. Trace measured signed camera-right offsets: action 129 ≈−50; mirrored 139 ≈+95, unmirrored 140 ≈−95; mirrored 143 ≈+38, unmirrored 144 ≈−38. Transitions 141/142 and 145/146 interpolate between their adjacent profiles, matching native.
- This is already implemented by LMT camera event selection (`requested_camera`) plus `follow_camera`'s `mirror_side` based on `stance_2f21`; adding a special cover-camera override would duplicate authored data. Existing camera code is the implementation; mark low-cover camera resolved.
- Validation used the saved trace and direct parsing of shipped LMT/XFS profiles; no additional live trace or agent needed.

### Follow-up — full-height wall-cover A toggle trace
- Added `cover-wall-a` to `scripts/sweeps.py`, runnable with `scripts/run_trace.sh cover-wall-a`.
- One per-frame hook (`0x00AC28F2`) records player pose, motion/layer frames, and action rows for full-height cover plus nearby transitions/low-cover alternatives. Built-in gamepad logging correlates A/LT events. Deliberately omits `requestAction`, `play_motion`, QFPS, and camera-smoother breakpoints to keep it light.
- User protocol: Leon + handgun, one known full-height LT-cover wall, no half-wall; enter cover, hold neutral 2 s; keep LT held while tapping/releasing A once, wait 2 s, tap/release A again, wait 2 s; release LT and exit normally. No movement, aim, fire, sprint/L3, or other objects. Outputs use standard `traces/re6-trace-cover-wall-a-<timestamp>.{jsonl,pad.jsonl,timeline.txt,gdb.txt}` bundle.
- User-designated valid test is the run after the final gunfire/RT marker in `re6-trace-cover-wall-a-20261020-224752`; all earlier fire/actions are setup/error attempts and excluded. Marker timestamp `1792554557261768000`; LT is pressed at +2.100s, then full-wall action 85 begins at +2.090s and enters loop 87 at +2.430s. First A edge +4.812s changes 87→129 at +4.844s (motion 109→131); second A +9.408s changes 129→87 at +9.443s (motion 131→109); LT release +11.828s leaves cover at +11.893s (87→1). Actor position is unchanged by both toggles. Ignore later A presses after LT release (menu/exit activity).
- Implemented in `re6_archive/examples/play.rs`: with LT held and neutral movement, A/L3 edge on wall loop 87 starts crouched cover loop 129; from 129, the same edge returns to 87 only when `cover_probe.full_height` confirms a full-height surface. Ordinary low-cover toggles are therefore not inferred from this trace. Unit assertions cover both directions. No Ghidra hunt or added live trace was needed.
- Validation: from `Resident Evil 6/re6_archive`, `cargo test --release --example play` passed (62 passed, 0 failed). `git diff --check` also passed for the touched source/docs.

### Follow-up — low-cover peek aim loop latch (attempted fix)
- User reports low-cover peeking will cycle in/out while holding the peek direction, preventing free aim/look; they have not tested whether full-height wall cover has the same issue.
- In `re6_archive/examples/play.rs`, the previous 143/144 ready-loop branch exited to 145/146 whenever `i.side != stance`, even if the player still held the peek stick. Camera-relative steering can make that side classification temporarily disappear/flip, producing an end/re-enter cycle. The attempted fix keeps 143/144 in the ready loop while `i.stick` remains held; neutral stick still returns through 145/146, and LT release retains the existing trace-based 35 exit. Added a regression assertion for a held stick whose side is not currently classified.
- This was a conservative input-latch fix, not a new native trace claim. User retested and reports it was ineffective (vertical aim only); the issue was reopened as BI-013. A later Ghidra-led refinement is recorded below and supersedes this attempted-fix status. Validation at that stage: 62 example tests; `git diff --check` passed.

### Follow-up — standing-melee trace
- Added `standing-melee` to `scripts/sweeps.py`, runnable with `scripts/run_trace.sh standing-melee`. It uses three probes: player per-frame samples at `0x00AC28F2` for actions 1–8, 33–36, and 370–410; `play_motion` at `0x00A57490`; and `requestAction` at `0x00A45EF0`. Captures player position/orientation, lower/upper motion IDs and frame timing, action state/timer, stamina/status, stick and camera yaw. Pad logging correlates RT/LT and movement; it avoids QFPS and camera-smoother hooks.
- Protocol: Leon + handgun in a quiet flat area, no enemy/prompt, camera steady, no gunfire markers (RT is the test input). Stand idle 2 s; RT tap/release once and wait; repeat and tap RT again ~1 s after first; separate fresh trials for early (~0.3 s) and late (~1.8 s) second taps; hold RT ~2 s; then walk slowly forward and tap RT once. Optional LT+RT once as aimed-fire control. No A/L3 or contextual melee prompt. Exit through menu.
- Script syntax/list checks passed. No game trace has been run yet; outputs use the normal `traces/re6-trace-standing-melee-<timestamp>.{jsonl,pad.jsonl,timeline.txt,gdb.txt}` bundle.

### Follow-up — BI-013 peek yaw follows camera
- `re6_archive/examples/play.rs` 143/144 placement: replaced the pinned `pl.yaw = sc.back + π` with `pl.yaw = cam_yaw.unwrap_or(sc.back + π)`. Native evidence: layer-frame traces 20261020-161324…182742 show actor facing == camera yaw during 143/144 (residual p95 4.8°, ≤1-frame lag). Latch (stick held → stay) kept, it matches trace. 175 big-turn exit not modelled (threshold undetermined). Wall cover (100/104) already trails camera correctly; unchanged. Tests: 62 pass. [IMPLEMENTED, awaiting user retest]
- `standing-melee` profile reviewed: probes/offsets/filters sound (records carry `player` pointer; prior traces show player-only hits; RT/LT logged as trigger events). Added quick-shot actions 45–51 to the per-frame/play_motion filter and clarified the optional LT+RT control (hold LT ≥1 s before RT to avoid the 0.30 s quick-shot window).

### Follow-up — Ghidra refinement of cover peek turn logic + melee return
- **Native cover-aim dispatcher:** `FUN_00a57580` returns mode 0x1f when `4e68` bit 12 (wall), bit 13 (low), or bit 19 is set; dispatcher `FUN_00a68e30` then calls shared `FUN_00a4a0e0`. It reads camera-yaw delta `+0x4ecc` (copied from camera object `+0x834` by `FUN_00a45da0`), selects a 3-column × 3-row table at `DAT_01768a00`, and changes layer 0 only with blend `cfg+0x50` = 10. Columns are no delta / positive delta / negative delta, swapped for `+0x2f21`; turn rate = `abs(yaw_delta_deg / dt) / cfg+0x160` (100). Verified table bytes: wall `[0x78, 0x164, 0x166]` (120, slot-1 clips 100/102); low `[0x8e, 0x168, 0x16a]` (142, slot-1 clips 104/106); 172 row `[0x5a,0x5e,0x60]`. Slot-1 table IDs are bank-B MotionIds, not oversized bank-A clip numbers.
- **Viewer refinement** in `re6_archive/examples/play.rs`: wall 100/101 now integrate per-frame camera yaw deltas (preserving their native entry offset; replaces the earlier 11° trailing-band approximation) and swap the native row's lower-only turn motions while leaving the idle upper layer running. Low 143/144 retain direct camera-facing yaw from trace, and now swap the matching 360/362 lower turn motions. Zero camera delta immediately selects the row idle, matching the native table; turn playback uses the 100°/s divisor and 10-frame crossfade. Cover entry resets the remembered turn state. Asset tests verify turn clips resolve as 42-frame lower-only loops with zero root translation and ±90° root yaw. Since the actor already follows camera yaw in the viewer, the authored root yaw is not added again (avoids double-turning); the idle's upper layer is kept running. No new game trace was available; this is static Ghidra + existing trace evidence, awaiting user retest.
- **Melee return — latest trace + Ghidra follow-up (20261021-014418):** Native 381/382 end requests action 1 (`FUN_00a47840` vtable+0xb8, caller `0x00a4786a`). In the new trace, returns begin action 1 with L0/L2 motions 4/5 and L1/L3 0/1, all blend 30. Repeated follow-up RT interrupts this state before an idle settle is observed; the longest uninterrupted sample remains motion 4 through L0 frame 65.7 (~1.08 s). Earlier trace 20261021-001412 did capture row changes to L0/L2 0/1 and L1/L3 2/3 at frames 16.67 (381 return) and 28.45 (382 return), blend 1; those are not a universal fixed frame handoff.
- Ghidra: `FUN_00dbf4a0` initializes action 1 with timer `+0x1c = (FUN_00a45d60(player+0x4e88) & 1) * 3 + 4` (4 or 7 — **seconds**, it is decremented by the engine delta `[engine+0x10234]`), state byte `+0x14=0`. `FUN_00a45d60` returns the byte at `player+0x4e88` only when `<8`, else 0. The state dispatch in `FUN_00db1cd0` is `MOVZX EAX,byte [ESI+0x14]; SUB EAX,0; JZ state0(0xdb1d7c); DEC; JZ state1(0xdb1e57); DEC; JNZ ≥3(0xdb1fa7)`, i.e. state 2 starts at `0xdb1d02`. **State 0** tests `player+0x4e84` **bit 14**: set enters the fast path through `FUN_00a458e0` with motions `0x4d4 + 2*([player+0x3b6c] == 1)` (so `0x4d4`/`0x4d5`) plus `FUN_00a45980(layer,1)`/`(layer,3)` and later clears the bit. **States 1 and 2** test `player+0x4e84` **bit 8 (0x100)** instead, together with `FUN_00a4ab50()==1`, `+0x4f54 != 0` and `+0x3af8 != 0`: state 1 then refreshes `+0x1c` to the literal `0x0150dbac` = **5.0** s and state 2 skips the pair replay (`+0x4e6c &= ~0x20`, `+0x24 = 0`). **State 1** is the idle proper: it decrements the timer, and while it is positive runs `FUN_00a5c430` plus the `FUN_00da4700` pair/weight block; expiry does `INC byte [+0x14]` → state 2, which replays the pair at blend 30 (`FUN_00da4700(0,0)`) and re-enters state 1 with `+0x1c = 5.0` when `+0x4f54`/`+0x3af8` hold, else `FUN_00a45ed0(0x20,0)` + `+0x24 = 1` + `FUN_00da48b0`. The latest trace did not record `+0x4e84/+0x4e88`, so the fast path and actual timer seed are not distinguishable yet.
- Ghidra `DAT_0176c1f8` rows (little-endian 32-bit clip pairs) are now table-driven in the viewer: normal sectors 0–5 are `[8,4] [4,0] [0,2] [2,6] [6,0] [0,8]`; mirrored sectors are `[6,2] [2,0] [0,4] [4,8] [8,0] [0,6]`. Action 1 starts the selected pair with 30-frame blend; after the exact 4/7 timer (seed exposed as `PL_4E88`, sanitized exactly), the current row is reselected with 1-frame blend. `PL_5030` optionally seeds the idle sector (defaults to sector 1 from the fresh trace's observed 4/0 pair); the character's `+0x2f21` mirror state chooses the mirrored table.
- `scripts/sweeps.py` standing-melee probe now records `+0x4e84`, `+0x4e88`, and idle-sector state `+0x5030/+0x5034/+0x503c/+0x5040`. The viewer now runs `FUN_00a5c430`'s live camera-relative sector (2026-11-12, see the top banner): the chased heading `+0x502c` is seeded on the stop handoff and then slewed at `dt·360°` per idle frame before the sector/frac decomposition, a sector change hard-cuts the row, and the weight is `+0x503c / 90`. Still missing: the `+0x4e84` bit-14 fast path's `0x4d4`/`0x4d6` motions — identified 2026-11-12 as CoA clips 212/214, i.e. the **cover** idle pair, so they belong to the cover branch rather than standing idle. No in-game retest has been run. Earlier "fixed-frame handoff" and "`+0x5028` always 0" descriptions were both overgeneralized.
- **Repeated melee press regression (user report m01579):** Root cause: `BodyStep::Start` for the in-window 381→382 follow-up set `body_action` only for generic evaluator/low-posture actions. 382 is instead a paired `ActionBankMotion`; with no body ownership, the same RT request fell through to the outer request loop and `next_melee_action` toggled 382 back to 381, producing a third strike from two presses. Fixed by sharing `action_owns_body` for evaluator-started and normally requested actions. Regression assertions now require both strikes in each character pair to own the body, preventing the same event from being remapped a second time. Awaiting in-game retest.
- Validation before this regression fix: `cargo test --release --example play` (65 passed), `python3 -m py_compile scripts/sweeps.py`, and `git diff --check` passed. Final test run for the regression fix is pending.

### Follow-up — one-meter surface traversal (traces 20261021-030127/030337)
- User-provided bundles: `traces/re6-trace-drop-down-20261021-030127.{jsonl,pad.jsonl,timeline.txt,gdb.txt}` and `...030337...`. Confirmed routes: action 63 starts with the BhA idle pair, switches at ≈0.158s to slot-4 CoA clip 2/3 (`0x402/0x403`, 10-frame blend), and climbs 100 cm; the viewer uses 1.1× playback for this pair and returns at the observed ≈1.301s action end (native `play_motion` rate is 1.0, so this is a viewer-clock fit); action 64 prompt-drop uses CoA 4/5 (`0x404/0x405`) then 20/21 (`0x414/0x415`) at about 43 frames into clip 4; action 71 sprint-up reuses dash pair 44/46, then BhA 236/237, then dash-stop/run or action 8 if sprint is still held; action 72 sprint-off uses BhA 238/239 then BhB 40/41 (`0x128/0x129`); action 81 slide-to-cover uses BhB 50/51 (`0x132/0x133`) then action 129 (clip 130/131). The route clips use 10-frame blends except action71's initial dash pair (20).
- Ghidra callbacks: `FUN_00ab8d90` (63) and `FUN_00ab4730` (64) return to action 1; `FUN_00ab47b0` (71/72) selects action 7, 8, or 4 based on state/sprint; `FUN_00ab2df0` (81) hands off based on action state. Action 81's observed next action is 129. Request callsites in trace are `0x00a583b4`, `0x00a583f4`, `0x00a58924`, `0x00a58964`, and `0x00a58794` respectively.
- Implemented in `re6_archive/examples/play.rs`: load common `pl0000CoA.lmt`, pair fixed slot-4 motions with odd upper siblings, bind the five actions and phase transitions. Root X/Z follows the clips; actor Y follows piecewise-linear height keys sampled from the per-frame traces, clamped to supported destination floors. Relative to action request, the observed vertical windows are action63 0.30–0.72s, 64 0.60–0.92s, 71 0.25–0.62s, 72 0.18–0.40s, and 81 0.10–0.20s. This avoids raw drop-clip Y tracks (which span several metres while the traced world transition is 100 cm). Adjacent floor samples detect a one-meter rise/drop: a fresh A edge selects actions 63/64; continuing sprint with movement selects 71/72. The slide route changes 411→81 during the native slide-exit window and seeds the existing 129 cover anchor at the landing pose.
- **Known approximation / retest:** the viewer does not reproduce the game's prompt/object eligibility; it infers a 1-m surface change from nearby floor triangles and currently samples 45 cm ahead. Root-Y clamping and support checks are viewer approximations. The Ghidra action callbacks and recorded clip phases match the traces; no in-game viewer retest has been run. Action1's dynamic sector selector remains the previously documented approximation.

### Follow-up — cover big-turn exits + standing-melee trace (20261021-001412)
- **Cover 180° exits** (user: half cover 180° → prone, wall cover 180° → standing, both release cover): implemented from traces 163842/164718 + `FUN_00a4a0e0`/`FUN_00da7880`. Rule: body yaw within 80° (90 − cfg+0x170) of θ (`+0x50c0` = away-from-wall yaw) on the step-out side → low 143/144 → 175 (L0 0x86/L2 0x87, start frame 14) → 427 prone at frame 28; wall 100/101 → release to standing aim (native req 34). See BI-013. [IMPLEMENTED, awaiting user retest]
- **standing-melee trace** `traces/re6-trace-standing-melee-20261021-001412.*` (Leon, no target): 381 L0 0x500/L2 0x501 blend 10 (caller 0x00a45923/0x00a4595c), 382 L0 0x504/L2 0x505; 381 runs to frame 88, 382 to 83, then → 1 (caller 0x00a4786a). 382 requested at 381 L0 frames 56.7 and 72.8 (caller 0x00a6e861), consistent with the 52–87 window. Held RT (2 s) gave a single 381, no repeat. Root motion matches the AcA lower clips exactly (381 fwd 72 / 382 fwd 123; viewer uses the same clips). Stamina: 381 0, 382 −100. T3 early/late second-tap trials were not captured (only ~1 s taps), so the pre-frame-52 buffering question remains open.
- **Fix:** every 381 start snaps body yaw to the camera yaw within its first 7 frames (attack_ex start `FUN_00dcb0d0` row +0xe → `+0x4ec0`, which resolver `FUN_00a6e3e0` points at the camera aim point `FUN_00a54e30` when no target is in 350 units); residuals 0.06–4.4°, turns up to 41° from a walk heading. 382 does not snap. Viewer `action_manager` now sets `player.yaw = cam yaw` when 381 starts (Leon only; Helena 373 untraced). [IMPLEMENTED, awaiting user retest]

### Follow-up — stage argument and s1200 track pocket
- User reported Leon entering a pocket after sliding off a ledge (m03486). Their screenshot title is **RE6 — s1200**, so that is the relevant stage; the earlier suggestion to use s0101 was incorrect for this screenshot. The subsequent logs show `stage "COVER_TRACE=1"` and `stage "TRACE=1"` because `cargo run --example play COVER_TRACE=1` / `cargo run --example play TRACE=1` passed assignments as stage arguments. The viewer now accepts `KEY=VALUE` arguments as env overrides; either `cargo run --release --features viewer --example play TRACE=1` or `TRACE=1 cargo run --release --features viewer --example play -- s1200` opens the default/train stage with movement logs. The stage ID can also be explicit: `TRACE=1 cargo run --release --features viewer --example play -- s1200`.
- The `0 scenery / 0 .sbc / 0 unique models` log belongs to invalid stage `TRACE=1`, not the screenshot's loaded s1200. s1200 assets are present: `s1200h_scr.sbc` (4,470 tris, 888 walkable), `s1200h_eff.sbc` (15,345 tris); its layout includes 18 enemy sets. Without the pocket's world position, there is no evidence that this location is an enemy holding/spawn area.
- Improved the missing-collision panic to print the requested stage ID and syntax. `CollisionWorld::ground` was point-only; added `ground_within`, sampling the center and eight points on the character footprint, used by player grounding, step, fall, cover snap and traversal landing. Added a narrow-seam regression test. This cannot create a missing collider or bridge a gap wider than the footprint.
- **Follow-up — s1200 sprint-drop crosses source floor (m03586, in progress):** user ran the correct stage and supplied `traces/s1200-pocket.log`. The viewer route is sprint/drop action72 (`A/238`), not slide-to-cover 81 (`411→81→129` does not appear). It requests action72 around `(1497,100,468)`, about 132 cm before the native trace's request near `(1365.5,100.1,474.9)`. In the viewer, Y begins falling while horizontal motion is blocked; it reaches y=0 while an `h_scr` floor at y=100 still supports the capsule. After action72 it continues running down a real collision ramp, with `grounded=true`, to y≈−200 near `(1316,−200,1290)`. The extra descent is not evidence of falling through the map or a zombie staging area (s1200 has 18 enemy sets, but no position/layout correlation has been made).
- First fix narrowed the probe to 45 cm and paused vertical movement while a downward action remained supported by the source floor or its horizontal root was blocked. **User m03923 reports this build now hits a wall and fails to drop to the tracks.** The follow-up change in `re6_archive/examples/play.rs` lets an active traced downward action (64/72/81 with a lower target) bypass ordinary wall-slide projection, while retaining source-floor support pause so the authored horizontal root can carry Leon off the ledge before Y descends. Climb-up and ordinary locomotion still use wall collision. Added regression assertions for the downward-only bypass.
- **Verification after wall bypass:** `cargo test --release --lib` passed (100 passed, 1 ignored); `cargo test --release --example play` passed (69 passed); `git diff --check` clean. No in-viewer retest of this latest change yet. The change is a continuity safeguard for traced traversal, not a full capsule/level collision solver.

### Follow-up — 1 m traversal rework: root-driven height, landing switches, edge alignment, no vault at ledges [VIEWER IMPLEMENTED, user retest: "mostly working"]
- **Supersedes** the piecewise-linear Y keys / 1.1× rate / 45 cm probe / support-pause notes above (details + numbers in BUG_INVESTIGATIONS.md BI-015 "Follow-up 3").
- **Height = clip root.** The traversal clips' root Y *is* the native actor Y frame-for-frame (`re6_archive/examples/probe_rooty.rs <lmt> <block id>...`): CoA 2 (0x402) 0→100 f15–41; BhA 236 f8–27; CoA 4 (0x404) flat to f30 then an open fall; BhA 238 100→0 by f21 then open fall; BhB 50 (81) 100→0 f0–11. `traversal_root_y` integrates root Δy, clamped to the endpoints; drops are also held by the centre floor so the source platform supports Leon until he clears the edge. All 63/64/71/72/81 skip wall-slide (`traversal_ignores_wall_collision`; s1200 face = two-sided wall + 0x400 barrier at z=405).
- **Landing-triggered clip switches.** Native swaps 0x404→0x414 and 238→0x128 on floor contact (where the root crosses the lower floor), so `traversal_body_step` takes `landed` (fallback frames 60 / 30). Other switches/releases are keyed by clip frame (63 f74.5, 0x414 f24, 236 f46.5, 78 f27→80, 80 f37, 0x128 f16). 0x402 now plays at native rate 1.0.
- **Edge alignment.** Native snaps yaw perpendicular to the edge and ends every 63 at face+33 / every 72 at face−138 regardless of request distance. `ledge_face` (wall cast at step mid-height) snaps yaw into the face; `traversal_face_distance` (63 47, 64 41, 71 105, 72 100 cm) is spread over `TRAVERSE_ALIGN_SECS` 0.25. Probe reach: A 75 cm, sprint 105, slide→81 45.
- **Walk/run + stick into ledge + A vaulted (78 → 179):** the ledge face is a non-0x8000 surface, so `cover_probe` read it as low cover and `combat_input`'s `getting_over_request` fired before the action manager's surface probe could request 63. `combat_input` now skips `getting_over_request` when `one_meter_surface_delta(.., 75)` sees a ledge (there is nothing to get over), so A+stick at a 1 m ledge falls through to 63/64. Not yet retested in the viewer. Open: whether aim+A (127 low-cover begin) at a ledge face should also be suppressed — untraced.
- Tests: `cargo test --release --features viewer --example play` 69 passed.

### Follow-up — 81 slide-off-ledge stayed elevated

- Symptom: aim-slide off the s1200 track ledge (411→81→129) kept Leon at y=100 (on the edge or
  floating past it); the lower floor then had to be "walked onto".
- Cause: `traversal_root_y` applied each frame's clip root delta.y to the current y and clamped it
  to the floor under the actor. BhB50 spends its whole 100 cm descent in f0–11 while the centre is
  still over the platform, so every delta was swallowed; 129 then anchored cover at y=100. 81 also
  had no edge alignment (BhB50 root only moves ≈42 cm forward).
- Native (trace 030337 81): request (-20.5,100.1,451.5) yaw 130 → f7.7 (31.1,91.8,396.2) yaw 180
  → f12.3 y 0.1 → ends (31.1,0.1,362.4) = face−43 (edge z=405). Native also holds y until the
  centre clears the face, then drops in a few frames.
- Fix (`re6_archive/examples/play.rs`): new `Player::traversal_root` accumulates `from + Σdelta.y`;
  `traversal_root_y(goal, from, to, floor_below)` so held-back descent is caught up once off the
  platform. New `begin_traversal` (endpoints, yaw snap, align) shared by the action-manager
  request and the slide→81 start; `traversal_face_distance(81) = -1` (align pulls ≈47 cm past the
  root travel to reach face−43). Tests 69 pass; not yet retested in the viewer.

### Follow-up — 81 facing / descent parity (trace re6-trace-drop-down-20261021-145647)

- Native, 3 aim-slides off the s1200 track ledge (face z=405):
  - 81 #0: 411 f33.7 at (268.6,100.1,488.2) yaw 141 → 0x132 f1.5 at (335.7,100.1,404.0) yaw 180
    (snapped onto the face along the slide line) → y 4.8 at f10.3 → ends (335.7,0.1,362.4).
  - 81 #1: 411 f30.7–32.2 at (1102.9,100.1,454.2) yaw 124 → (1148.4,100.1,404.0) yaw 180 → ends
    (1148.4,0.1,362.4). Both end at face−42.6 = BhB50 root travel from the face.
  - 129 keeps yaw 180 (back to the face, facing the track) and the 81 end position.
  - Third slide: LT released 0.40 s into 411 (before the f≈31 window) → no 81; slide wall-slides
    along z=445.1 (40 cm off the face) and ends 446 gets_up (caller 0x00a5ae82). Kept as parity
    case: no aim in the window = no drop.
- Viewer bugs (traces/s1200-pocket.log 14:52): 81 y stuck at 55 (root delta was fade-blended over
  10 frames, swallowing BhB50's f0–11 descent); 129 turned to yaw 0 (facing the wall; fallback /
  two-sided-wall probe normal); 81 kept slide momentum and ended z≈346.
- Fix (`re6_archive/examples/play.rs`): traversal height accumulates the unblended
  `current_delta.y`; 81 horizontal uses unblended `current_delta`; slide surface probe reach 110;
  `begin_traversal` snaps 81 along the slide line onto the face (`ledge_face` now also returns the
  ray length) over `TRAVERSE_SLIDE_SNAP_SECS = 0.05`; 81→129 cover normal = actor forward and rest
  = current position. Tests 69 pass; needs viewer retest.
- The earlier 9-offset/four-height sweep did not fully fix BI-017: user reports cans still allow penetration/sticking and stair vaulting occurs rarely. Ghidra analysis confirms native player-related `FUN_00ac1c00` calls `FUN_00a65c10` in branches where local `iStack_358` is 4/8; it traces segments via `FUN_00506040` and checks nearby object shapes through `FUN_00a45030` → `FUN_00505290`. Shape cases 5–8 include sphere, capsule, AABB, and OBB intersection routines (`FUN_00e9be50`, `FUN_00e9c300`, `FUN_00ea0960`, `FUN_00ea0dc0`); `FUN_00a6d200` also probes forward obstacles. This confirms native capsule-query support and object-shape checks in character probing, but not that the player body uses a capsule, that the can has a capsule collider, or that these probes are the full locomotion solver. It supports investigating a missing prop-collision path, not concluding the dash-wall-stop animation is causal.
- Current viewer change (`re6_archive/examples/play.rs`): LOD0 vertical triangles from rendered `*komono*.mod` scenery are added to player wall collision; horizontal/floor surfaces remain h_scr. Traversal-vault requests are suppressed when floor change is 5–70 cm at the action's actual probe reach. The s1200 ramp measures 12.5 cm at x=3325,z=895 over 75 cm, explaining the former threshold miss. User says the can is beside the bench forward-left from default Leon spawn `[2222,100,895]`; its exact model/mesh is not identified. New tests are running; prior 74/74 and smoke did not validate the reported behavior. Do not claim resolved until default-spawn can and stair tests are verified.

- Weapon mounts are now native data, not calibration: `scripts/run_trace.sh weapon-grip` takes a
  read-only 19,200-byte dump of the runtime mount table (`0x180d0b0 + (kind&0xff)*400`, rows 400 B:
  pos +0x60/+0x70/+0x80/+0x90 male/female R/L, radians +0xa0..+0xd0) via the new `dump` step /
  `trace_gdb.py` `DumpProbe`, decoded by the new `scripts/mount_table.py` (`--check` verifies known
  rows). Table: `docs/WEAPONS.md` "Weapon mount table". Helena 3-gun trace
  `traces/re6-trace-weapon-grip-20261026-164914.jsonl` reproduced all three rows exactly (1012 row 3,
  1022 row 6, 1080 row 18).
- BI-024 fixed: the female 0.9 weapon scale was scaling the mount *translation* as well as the model
  (Bevy `from_scale_rotation_translation` = S*R*T). Native composition is `T(offset) * R * S` —
  `R_w = 0.9*R_parent` but `t_w = t_parent + R_parent*offset` unscaled. `examples/play.rs` mount spawn
  now builds `from_translation * from_quat * from_scale`; viewer retest on Helena pending.
- BI-025 [refit SUPERSEDED 2026-10-27 by native part 43, see WEAPONS.md "Hydra support hand — DO NOT"]: Helena's support hand punched through the Hydra. Two causes — (1) the grip goal used
  the closest triangle's authored normal, which on a barrel bore points *into* the prop, so the goal
  landed inside the metal (`examples/play.rs` now pushes out along `tip - hit.point` and compensates
  tip depth); (2) the clip wrist cannot reach a wrapping pose (palm clamp pinned at 0.20, pad/palm
  sweeps useless), so `equipment::SUPPORT_GRIPS` got a 1022 row
  `anchor_offset: Some([-2.75, 0.25, 1.0])` (hand-local, IK target only, mount untouched): idle
  −0.40 → +0.01 cm, aim −0.74 → −0.08, walk unchanged −0.38. Guard:
  `equipment::tests::hydra_support_hand_anchor_stays_a_refit`. Cost: support wrist ~2.8 cm off the
  native clip target on that one weapon. Numbers/recipe: `docs/WEAPONS.md` "Support hand on the Hydra".
- **Grip finger lanes + wrap knob (`GRIP_LANE`, `GRIP_WRAP`).** After the Hydra anchor the user still
  saw the support fingers "crossing each other" and a thumb in the gun: every chain asked
  `GripMesh::closest` for the point nearest *its own* tip, so all four converged on one spot.
  `grip::GripParams.lane` (default 0.6 cm, `GRIP_LANE`) offsets non-thumb probes along the barrel axis
  by `(ordinal − 2.5) × lane` — crossing gone, aim unchanged; 1.2 cm cleans idle slightly more but
  costs 0.62 cm in aim, hence 0.6. Also implemented `grip::far_contact` (signed-field march to the prop's
  far surface, `GRIP_WRAP=1`) so fingers *can* wrap instead of resting on the nearest point; it stays OFF
  because the far surface is 7–11 cm away in the aim pose (aim −0.44 → −1.68 cm). Guard:
  `grip::tests::far_contact_pierces_to_the_far_surface`; `cargo test --lib` 129/129. Details: BI-025.
- **NaN clamp panic guards.** The reported crash was `f32.rs:1504 min > max ... NaN` inside
  `play::animate_player`, not reproducible in 1500-frame idle/aim/automove stress runs. New
  `clamp_sym(x, v)` (returns 0.0 when either side is non-finite) now wraps `locomotion_yaw_step`, the
  aim-yaw step and `slide_turn_camera_step`; `traversal_root_y` early-returns on non-finite
  `goal`/`from`/`to`. Still needs a `RUST_BACKTRACE=1` run of the crashing session to find the real site.

## Session 2026-10-30 (Ghidra-MCP refinement of 5 animation choices)

Five previously "chosen" animation behaviours were re-checked against `BH6.exe` through pyghidra-MCP
(`ghidra_decompile_function` / `ghidra_disassemble_function` on the live project). Three closed, two
narrowed.

1. **LMT key interpolation: nlerp/lerp, NOT Catmull-Rom/squad — CHANGED.**
   `FUN_005e1a20` → `FUN_005e18d0(record, …)` → `FUN_01213fa0(out, keyList, t)` is a generic
   key-list evaluator that looks the buffer type up in the record table at **`0x017adbe8`**
   (12-byte records `[keyStride, timeFn, evalFn]`) and passes **only the two bracketing keys** to
   `evalFn(out, keyA, keyB, u)`. Type **14** (quat) → **`FUN_012161a0`** = nlerp with hemisphere
   flip, renormalized; type **4** (vec3) → **`FUN_01214440`** = `a + (b−a)·u` on 1/65536 shorts.
   No slerp, no squad, no tangent term exists in the table — the native curve is **C0 per segment**
   and the motion blender `FUN_00fad1c0` renormalizes the mixed quaternion afterwards
   (`1/SQRT(...)` at `local_610…local_604`). `re6_archive/src/lmt.rs Track::sample` now lerps the
   vec3 and nlerps the quat between the bracketing pair; `slerp`/`squad`/`quat_intermediate`/`qexp`/
   `qlog` are deleted. Tests: `sample_passes_through_every_key`,
   `sample_is_per_segment_linear_with_no_smoothing` (replaces the C1/squad tests, which asserted
   behaviour the game does not have). Docs: ANIMATION_FORMAT.md interpolation section rewritten.
2. **Non-root usage-1 position tracks: dropped — DEVIATION DOCUMENTED, no code change.**
   Native *does* sample and mix them (two `FUN_01213fa0` calls per 0x50-stride joint record, +3 =
   translation, +7 = quat) but as a **weighted delta from the record's reference translation**
   (`fVar18 − record[-8]`) in the accumulated frame — never absolute. Reading them absolutely is
   what stretched limbs 140–668% in the port probe, so `pose_at` keeps dropping them; the
   `ponytail:` comment there now carries the native lines so this is not mistaken for "native
   ignores it".
3. **Cover side sector 45–135° — CONFIRMED (was "assumed").** The chooser `FUN_00abeaa0` buckets on
   **`0.7071` = cos 45°** (`frame·fwd + 0.7071·|frame·right| > 0`, where `frame = (1,0) + test·(0,
   fwd)` and `test` is the camera-vs-cover-dir projection) and the cover aim table at `0x00ad1670`
   splits on `0.7072`; the request pair is emitted as `vt+0x78(1, 0x59/0x5a)` + step-side handedness,
   i.e. side = sign of the lateral component and lateral wins only past ±45°. That is exactly the
   port's window. Nothing changed except the `ponytail:` comment; only the power gate
   (`COVER_SIDE_STICK_MIN` = 0.4) still lacks a native producer value.
4. **Dash-turn mirror side — PLACEHOLDER DELETED.** Native has no mirror flag for this motion: 9 and
   10 are the two directions (agent-hunt intel bits `0x400` → 9 mirrored, `0x800` → 10 unmirrored;
   campaign `uPlIntel` never requests either). `Player::dash_turn_mirror` was always `false` and
   never assigned, so `motion_flags` now just returns `stance_2f21`'s flag for every action.
5. **Cover probe height 60 cm — WRONG, the native value is 40 cm (resolved 2026-11-04).** The value is
   `*(DAT_017d0468 + 0xac)` = `cPlParam[0x18]` = `0x42200000` = **40.0**, a compiled default written as an
   immediate by the cPlParam ctor `FUN_00e05930` (called as `LEA ECX,[EDI+0x4c]; CALL 0x00e05930` from
   `FUN_005934c0`), so it *was* readable statically all along — `DAT_017d0468` is only the runtime *instance*.
   The separately-referenced 50 cm waist constant `_DAT_0154ee70` is unrelated. Viewing code still uses 60;
   see the ▶ 2026-11-04 banner for the whole cPlParam default set.

`cargo test --example play` 94/94 and `cargo test --lib` 131 passed + 1 ignored after the edits. One
lib test failed and is **pre-existing, unrelated**: `bevy_bridge::rig_tests::limb_attach_locks_hands_at_full_weight`
asserted `weight == 1.0`, but the weight it reads is `sample_limb_attach`'s `u[0]` from the bone-252/253
usage-2 vec3 track of `pl0000BhB` block 1, whose keys are `0.0314 / 0.9725 / 0.8902 / 0.0510` at
frames `0 / 7 / 35 / 43` — ≈0.958 at f12 under *either* interpolation scheme, so it failed before this
session too. Either that vec3 is not a 0..1 weight (the values look like 8/255…248/255) or the test's
"full weight" expectation is wrong; needs the native attach semantics, not a sampler change.

**RESOLVED 2026-11-02:** native semantics confirmed — the weight *is* `u[0]` used directly as the
slerp/lerp fraction, and the track is authored 8-bit, so 1.0 is unreachable by design. Test renamed
`limb_attach_blends_hands_by_the_authored_weight` and re-pinned (see the ▶ 2026-11-02 banner).

## Session 2026-10-30b (second pass: two user-reported bugs + three discoveries)

User report (verbatim): "ending animation for swapping guns still very fast, and certain collisions
can still be clipped through if sliding over an object and it seems an engine baseline has yet to be
discovered for that."

1. **Props had no lids → sliding over an object clipped straight through.** The scenery import kept
   only `is_vertical_wall` primitives, so every `komono`/`gomi`/`tetu00` prop was a lidless box: a
   body crossing one fell through the open top, crossed the shell and exited the far side. Native
   collides against a closed object shape, so a lid is a surface. `play.rs:4823` now keeps
   `is_vertical_wall(tri) || is_floor_like(tri)` as `CollisionKind::Prop`; regression
   `prop_lids_are_solid` (`play.rs:3695`). This is the direct cause of the reported clip-through.
2. **Props only collided on s1200.** The texture filter was gated on `stage.0 == "s1200"`, a leftover
   from the BI-017 bin investigation, so every other stage's crates/tanks/cars were non-solid.
   Gate removed (`play.rs:4777`).
3. **Contact classifier decoded — the "engine baseline" for the clip-through.** `FUN_00f103a0` is
   the classify function called from the collide-and-slide leaf (`FUN_01259dc0` @0x0125ad09) and the
   sphere sweep (`FUN_01258e70` @0x01258fc0). It reads **per-shape** cutoffs (+0x38 floor, +0x3c
   wall, +0x40 ceiling) and the shape case at +0x44 — not a global constant table, which is why no
   single runtime threshold was ever found. Returned bits: 1 ground-ish, 2 hit-point (case 2), 4
   wall, 8 steep, 16 forced pass. Case table and comparison directions are in
   `docs/COLLISION_FORMAT.md` ("Contact classification"). The port's single `FLOOR_MIN_NY = 0.5` is
   only the wall/floor split; native has a third steep band that zeroes the horizontal part instead
   of climbing. Not yet ported (would need the shape cutoffs, which are descriptor data).
4. **Buffer-type record table enumerated** (`0x017adbe8`, `docs/ANIMATION_FORMAT.md`): stride + eval
   fn for every supported buffer type (3,4,5,6,7,8,9,11,12,13,14,15,17,19,20,21). New finding: type
   **8** dispatches a *foreign* time function `0x00c438d0` (own time accumulation, not the shared
   relframe reader) and type **17** has no evaluator at all (`0x00765790`). `keyStride` 6 for type 14
   confirms the 3×u16 quat packing the port already decodes.
5. **Weapon change: stance blend was 20, native is 30.** Traced step 1 of action 38 re-creates the
   stance motions at blend **30** (start 0); the port cross-faded over 20. `pl.switch(next, 30.0)`.
   The *swap pose* timing itself is correct — native has **no end fade** (checked: no layer-4 release
   in the trace), so swap length is exactly the destination bank's clip 215, and a swap *to* the
   handgun falls back to `BhA` 51 f = 0.85 s, i.e. that direction is inherently short. The port's
   10-frame end crossfade is viewer-only and only shortens the perceived tail; documented in
   `docs/WEAPONS.md` ("Swap length is entirely the clip"). If the handover still reads fast after
   this, the remaining lever is that crossfade, not the clip length.

Verification: `cargo test --example play` **95/95**, including the new prop-lid regression.
Docs updated: `COLLISION_FORMAT.md`, `ANIMATION_FORMAT.md`, `WEAPONS.md`, `BUG_INVESTIGATIONS.md`
(BI-023 follow-up 2026-10-30).

## Session 2026-10-30c (third pass: the 5 last-undiscovered player-animation evaluators decoded)

`docs/PLAYER_ANIMATION_COVERAGE.md` listed five evaluator groups with S/T/D/V all zero; those were
the work-queue head, so they were the target. None of them has a Ghidra function boundary yet
(`re6_sweep.py --decompile 0x00ab18f0` → "Function or symbol not found"), so all five were decoded
from `re6_sweep.py --disasm` listings; boundaries are queued in
`scripts/ghidra/create_callback_functions.py` (Sweep77). New sweep entry `77`, cheap pins only:
`python3 scripts/re6_sweep.py 77 --groups-only` → **PASS**. Docs: ACTION_TABLE.md "Sweep 77".

1. **Ready loops 309/313 (`0x00ab18f0`) never test completion bit 28 — CONFIRMED by absence.** The
   body is three gates and nothing else: req[34] (`+0x4a6`) → `FUN_00a47700` → motion_ex **310**
   (bit 4 of `+0x4e68` set) or **314**; else req[36] (`+0x4a8`) → pose maintenance only
   (`FUN_00a45da0` + `FUN_00a57ae0`); else the float `player+0x4f8c` is compared with
   `*(DAT_017d0468 + 0xdc)` and `FUN_00a47f80(1|0)` sends **312/316** `piers_canon_fire` (at/above
   the constant) or **311/315** `weapon_fire` (below), bit 4 again selecting the `0x0`/`0x10` tflags
   twin. So a ready loop is exited by *input*, never by clip end — the port must not put an
   `is_finished` escape on `weapon_ready_loop` (the pre-existing viewer behaviour is right).
2. **`weapon_change`/`wepmode_change` 39/41 (`0x00abdbd0`) — the `0x1000` tflags pair is the
   *arbiter-enabled* variant.** Prologue: skip arbitration entirely when
   `(FUN_00a44340(player) == 0x112 || == 0x117) && player+0xf58 == 0x29`, or when the fire timer
   `player+0x4f4c > 0`. Otherwise a strict priority chain — req[38] weapon_change (`+0x4aa`) →
   `FUN_00a59c10`, req[41] wepmode_change (`+0x4ad`) → `FUN_00a74270`, req[37] reload (`+0x4a9`) →
   `FUN_00a59870`, req[36] fire (`+0x4a8`) → `FUN_00a5a350` (only when `FUN_00a443a0(player,
   0x4000)`, else the `FUN_00ab9fd0` bit-2 gate). Each hop's third argument is
   `FUN_00a451b0(3)` when `+0x4e68` bit 12/13 is set, else the literal `0x1000`, else `0x10` when
   bit 4 is set — and that literal is the whole difference from the plain **38/40** rows:
   `FUN_00a59c10` falls through to **38** and `FUN_00a74270` to **40**, while their `0x1000` arms
   request **27**/**29**. Bit-28 tail: bit 2 → `FUN_00a47a50` (stage → **495/503/34**), else req[0]
   (`+0x484`) → **1** or **4**; no completion → maintenance.
3. **Ready begin 317 (`0x00ab19c0`) hard-codes its own loop successor — CONFIRMED.** With the fire
   timer clear: Aim released (req[34] `== 0`) → **319** immediately; Aim held and Fire clear →
   `FUN_00a5b880` snapshots the pose into `player+0x13ac..0x13b0` (position + `FUN_00e4e860` angle)
   and requests motion_ex **0x15b (347)**, or **0x188** when the pushed context carries
   `0x4000000`. The gadget/slide request block always runs after: req[411] (`+0x61f`) →
   `FUN_00a5ae90(0x80)` → **411/412/413/415**, req[420]/[421]/[422] (`+0x628/+0x629/+0x62a`) →
   `FUN_00a48d80(0x10/0x20/0x40)` → **353/354/355**. Then bit 28 → `FUN_00a480b0` → **318**.
4. **Lying-down motion_ex 481 (`0x00ab3bb0`) can stall on purpose.** req[34] → `FUN_00a49050` →
   fixed **427** `lying_down_weapon_ready_loop`; else only if `FUN_00a4a9e0(1) == 1` does
   `FUN_00a5ae10` pick gets-up **448/449** (`player+0xf10 < 2`) or **446/447** (`>= 2`), bit 2
   choosing inside each pair; with neither branch it is a bare `POP ESI; RET 4` — **no pose
   maintenance and no transition**, so the same body can be asked again next frame.
5. **Gunemp-cover motion_ex 493 (`0x00ab4a10`) is the cover-mode request pump.** req[33] (`+0x4a5`)
   → `FUN_00a59740`, which switches on the stage id: `0x226` → ready-begin **494**, `0x227` with
   `player+0x13a1 >= 0` → bike ready-begin **502**, anything else → **33**. Else req[37] →
   `FUN_00a59870`: stage-`0x226` reload **498**, otherwise the state-mask picks **0x1b2/0x1c9**,
   **106**, **149**, **0x1a1**, **37**. Nothing else — like 481, a bare return when no request is
   pending. Still unknown among the five: what `+0x4f8c`, `+0x4f4c` and `+0x13a1` actually *hold* (their
   producers), and which clips the destinations play (none has a viewer
   binding; V stays 0 for all ten rows). `*(DAT_017d0468+0xdc)` is no longer unknown: it is the compiled
   default **1.0f** (`cPlParam[0x24]`) and the compare at `0x00ab1964` is a `COMISS` — see the ▶ 2026-11-04 banner.

Coverage after documenting + pinning: all five groups S=`77`, T=`77`, D=1, V=0;
`python3 scripts/coverage.py` regenerated `docs/PLAYER_ANIMATION_COVERAGE.md` (never hand-edited).
`scripts/run_trace.sh 77` now captures the four unknowns live: 9 probes at `0x00ab18fe`/`0x00ab194e`/
`0x00ab1964`, `0x00abdbdf`, `0x00ab19c8`, `0x00ab3bbc`, `0x00ab4a21`/`0x00ab4a53` plus a
`playMotion` entry probe at `0x00a57490` filtered to rows 39/41/309/313/317/481/493. That answers
what `+0x4f8c`, `+0x4f4c` and `+0x13a1` hold in practice and which motion ids
(slot<<8|clip) each destination plays — nothing in-game has been run yet, so all of it is still
open. (The fourth item on that list is closed statically: `*(0x017d0468+0xdc)` = 1.0f, ▶ 2026-11-04.) No `re6_archive` code changed, so no cargo run — the findings are static action-flow only.

## 2026-10-31 — player animation: `std-upv-rot` implemented, mouse look is a synthesized stick, and the aim+walk waist bug fixed (VIEWER)
Two viewer fixes landed and one mode of the aim-stance bug is closed; one bug class is still open
(§"Open" below). Everything below is re-verified headless (`xvfb` + lavapipe, stage `s1200`).

1. **`std-upv-rot` (the elbow/pole roll) is implemented — this is what made Helena aim off to the
   left.** `PlayerBase base.XFS` (ANIMATION_FORMAT.md §7.10) authors **three** type-0 mode-1 items,
   not just the `waist-rot` (joint 1, (0,90,0)) I had modelled: joints **20/16 ∓6° m1**, **22/18
   ∓3.2° m0** and **11/6 ±16° m1** (shoulder). `bevy_bridge::retarget_axis` mode 1 composes
   `parent * T(-p) * R * T(p) * g` — a rotation **about a parent-frame axis through the parent
   joint** (two-bone IK with a plane constraint, i.e. the elbow pole), *not* a per-joint local
   conjugate. `apply_xfs_items` now applies every group's base items in authored order (waist
   first, then rolls), which rolls the upper arm about the clavicle axis so the elbow lands where
   the shared `pl0000` aim clips expect it. Identity for Leon (`+0x3b6c == 0`, gain 0) so
   nothing changes for the non-retarget cast. `LIMB_ROT=0` turns the roll back off (A/B knob).
   - Test updated: `slide_clips_resolve_with_upper_pairs_for_leon_and_helena` compared the *elbow
     local* against bind to detect a frozen T-pose; after the roll the solver legitimately needs no
     elbow bend for Helena A164, so the test now measures the **left wrist vs its bind position**
     (T-pose fallback leaves it at the bind position) — that still catches the real failure and no
     longer contradicts the native pole.
   - Before/after renders: pre-fix Helena's gun hand pointed ~40° left of the camera and the body
     was square; post-fix the arm hangs along the camera in both the free and third-person views.
2. **The mouse is now synthesized into a right-stick axis** (`mouse_look_stick`, `MOUSE_AXIS_PER_PX
   = 28.0`, `MOUSE_SENS` = gain, default 1.0) instead of the viewer's rad-per-pixel
   (`0.003 rad/px`, see BI-018 follow-up and PLAYER_CONTROLLER.md "Keyboard/mouse look is a
   synthesized stick"). Root cause of the odd feel: `FUN_00d9bec0` zeroes `|power| ≤ 0.3` and
   `cfg+0x154 = 0.4` gates look activation, so the native path is rate-scaled + deadzoned and
   accelerated; a direct rad/px rotation skips both. The camera-speed option is native state at
   `cPlCamera+0x4f1c/0x4f20` (getter `FUN_005542d0`, fallbacks 0.75) and normalises against the
   default option, so `MOUSE_SENS=1` keeps the old speed with the deadzone/acceleration on top.
   `mouse_look_is_synthesized_as_a_stick` covers the mapping. Not verified in-game (headless has
   no mouse device).
3. **Aim + walk swung Helena's torso ~44° left (fixed).** The bladed aim stance (not 4.4° — a
   **44°** waist yaw on joint 1, **usage 0** on block 91 of the pair's odd half) only exists on the
   aim **stand** rows (84/86/88/90 lowers, whose 85/87/89/91 odd blocks carry it); the aim **strafe**
   rows (94/96/98/100/102/104) are root+legs clips with **no odd block at all**. `locomotion_pose`
   rebuilds a pair from two clips, so once a strafe pair takes layer 0 the blade collapses to bind
   while the aim arms (authored *for* the bladed stance) stay clipped for it → the whole upper body
   reads ~44° off to the left with the gun near the face. Native keeps one persistent pose buffer.
   The viewer now caches the authored joint-1 rotation while the **current** motion authors it
   (`Player::aim_waist`, decided by the pure helper `hold_aim_waist`) and re-applies it to the base
   pose at the end of `animate_player` when `aim_held` and the stance is normal. `AIM_TRACE=1`
   prints per-motion joint deviations at the base-pose point for this; `AUTOAIM=1 AUTOWALK=w` now
   logs `1:44` where it used to log `1:0`. Reference capture:
   `AUTOAIM=1 AUTOWALK=w CHAR_ID=1 SHOT=... SHOT_FRAME=200` — gun level along the camera, torso bladed.
   - Known limits: the hold is a single joint-1 yaw, not a persistent pose buffer, so it cannot
     carry per-joint drift while strafing (that needs the native buffer proper); and it only
     applies to `ReadyPosture::Normal` (the low-posture bit-4 matrix is separate).
   - The cache also **cannot** be refreshed by an overlay built by `Moveset::upper_clip`: that
     function strips `bone_id == 1 && usage == 0`, so the blade only reaches the pose through the
     slot-resolved overlay (`bank_upper_clip`). See the ▶ 2026-11-02 banner.

**Open / next:**
- `pl.prev` (fade-out) sources still author joint 1; the cache refresh deliberately ignores them
  (`authors(&pl.cur)` only). **Decided 2026-11-02: keep the full-weight override.** It is
  unreachable on the stand → strafe path (the stand pair authors the same value the cache holds);
  the reachable pop is re-aim after releasing aim while walking. `ponytail:` comment on
  `hold_aim_waist` names the ceiling and the upgrade (blend by the layer weight if a trace shows it).
- The waist hold now **has** a unit test: `aim_waist_survives_the_strafe_change` (`examples/play.rs`)
  pins the authored 44.0° blade on `BhA` 91, asserts no aim strafe/turn row authors joint 1 on either
  layer, and drives the cache through author → hold → release → cold.
- Camera-side aim yaw composition (`cam.yaw` from stick) still lacks the native aim point; the
  remaining aim-fidelity gap is there, not in the clips.
- Look sensitivity: options structs are static (`WEAPONS.md`/`CAData` pattern — no static reader
  for the option values themselves), so the *values* can only come from a live trace of the
  options/CAData globals; the K/M conversion constant `DAT_018e0908 = 10.0` is shared by both axes.
- `re6_archive/examples/play.rs` was damaged and repaired by hand during this work (a probe-removal
  splice deleted `pair_upper_over`'s tail and `animate_player`'s head — restored from
  `git show HEAD:` + the surviving body). Build and the 97-test `play` suite are green afterwards;
  treat that region with care.

## 2026-11-04 — traversal traces written (vault height, dash wall bump)

> **Superseded 2026-11-05:** both questions solved statically and the traces below replaced by short
> confirmation probes (see top banner / PLAYER_CONTROLLER.md "Sweep 93/94 resolved statically").

Two in-game traces for the only remaining player-controller questions that static analysis cannot close
were added to `scripts/sweeps.py` and validated against the binary (`python3 scripts/re6_sweep.py
--groups-only 93 94` → PASS):

- **`scripts/run_trace.sh 93`** — vault height / ledge block. **Revised after the first run froze the game
  during the Mercenaries load:** breaking on `FUN_006341f0` (entry, or even its four return sites inside
  `FUN_006d91f0`) costs a GDB stop per call and collision streaming calls it hundreds of times per frame.
  It now breaks on exactly one address, `0x006daed2` (`TEST BL,BL`, right after the four-call scan), and
  reads the block out of the caller's stack copy at `ESP+0xe0` (valid `+0x4`, contact vec4 `+0x10`, normal
  vec4 `+0x20`, up `+0x30`, down `+0x31`, ledge vec3 `+0x40`, h62 `+0x50`/`+0x54`, attr `+0x5c` — the
  same layout as `player+0x3210..+0x326c`), i.e. after the write, together with `state_301c`,
  `action_f58` and `+0x326c` from the actor.
  New static finding it tests: `FUN_006d91f0` casts four horizontal rays at 150 cm up / 400 cm reach
  and **accepts only `attr & 0x200000`**, then probes 600 cm vertically 100 cm past the face and
  dispatches state `0x6e`. No shipped `0x200`/`0x400` word has that bit; the only `0x2000` family word
  that does is `0x220000` → likely the "vault-able object" marker.
- **`scripts/run_trace.sh 94`** — dash wall bump. Probes `0x00ab0ff0` (rows 12/15/18) and `0x00ab1110`
  (rows 13/14/16/17/19/20) at entry with `actions` 12…20, logging `action_f58` (row that fired), the
  dash context bits `+0x4e68`, stick `+0x4e78`, the `+0x4f4c` sign gate, request bytes
  `+0x494`/`+0x495`/`+0x4d9`/`+0x503`, contact `+0x3214`, wall normal `+0x3230..+0x3238`.
  Hypothesis: the tflags variant is a quadrant code (`0x4`/`0x8` = wall side, `0x1`/`0x2` =
  along-wall motion, move family only).

Both write `traces/*.jsonl` + `.timeline.txt` (pad merged) like every other sweep. `run_trace.sh --list`
prints the in-game prompt for each; details and the motion-state note (the `vtbl+0x58` ids are states,
not ACTION_TABLE rows) are in `PLAYER_CONTROLLER.md` Sweep 93 "Still open".
