# Player & Enemy Audio System

Status: **Implemented (v2)** in [audio.rs](file:///media/montel/Extreme%20SSD/Games/Resident%20Evil%206/RE6-Project/re6_archive/examples/play_fx/audio.rs) alongside weapon/impact audio in [gunfire.rs](file:///media/montel/Extreme%20SSD/Games/Resident%20Evil%206/RE6-Project/re6_archive/examples/play_fx/gunfire.rs) and the native `.srq`/`.spc` MS-ADPCM decoder in [sound.rs](file:///media/montel/Extreme%20SSD/Games/Resident%20Evil%206/RE6-Project/re6_archive/src/sound.rs). Binary container format details live in [SOUND_FORMAT.md](file:///media/montel/Extreme%20SSD/Games/Resident%20Evil%206/RE6-Project/docs/SOUND_FORMAT.md).

## Architecture

1. **Decoding & Playback**:
   - `.srq`/`.spc` SE banks are decoded via `sound::load_srq` + `sound::render` into stereo `i16` PCM at `sound::RATE` (48 kHz), applying **program-level** (`SpcProgram.vol_db` / `SpcProgram.pitch_cents`), **entry-level**, and **request-level** gain and pitch offsets.
   - **Player English voice banks** (`nativePC/sound/se/pl/pl00..pl07/snd_pl0X00_v_eng.spc` — `pl00` Leon, `pl01` Helena, `pl02` Chris, `pl03` Piers, `pl04` Jake, `pl05` Sherry, `pl06` Ada, `pl07` Agent; 6 programs / 77–78 waves each) are parsed directly with `sound::Spc::parse`.
   - **Critical SPAC Program-Table Pitch (`-600` cents):** Capcom authored every player voice bank (`pl00..pl07`, both `_v_eng` and `_emo_v00_eng`) sped up by `+600` cents (`×√2`) at ~48 kHz to save ~30% ADPCM bandwidth, storing `pitch_cents = -600` (and per-program `vol_db`) in the 20-byte SPAC program table (`programOff`, `SpcProgram`). Playing waves at raw `wave.rate` without `SpcProgram.pitch_cents` pitches voices up half an octave (making Helena sound like an anime girl and Leon sound like a teenager). Resampling by `(wave.rate / 48000) * 2^((prog.pitch_cents + entry.pitch_cents) / 1200)` (effective rate ~33.94 kHz) restores exact retail voice pitch for all 8 characters.
   - Every SE spawns as a one-shot `AudioPlayer::<gunfire::Pcm>` entity with `PlaybackSettings::DESPAWN`.

2. **Verified Native `.srq` & `.spc` Catalog**:

| Category | Bank | Program / Request IDs | Verified Length / Peak | Viewer Trigger |
|---|---|---|---|---|
| **Player voice — Hurt** | `snd_pl0100_v_eng.spc` / `pl0000` | `prog 0`, keys `0,1,2,10,11,12` | `0.46–0.61 s` | Player HP decrement (`voice_cd = 0.55 s`) |
| **Player voice — Effort** | `snd_pl0100_v_eng.spc` / `pl0000` | `prog 1`, keys `0,1,10,11,20,21,22` | `0.14–0.41 s` | Roof leap (`0xf2`/`0xf4`), slides/dives (`411`/`413`), climb-over (`77`/`78`), step-up (`63`/`71`), drop-down landings (`64`/`66`/`72`) |
| **Player voice — Melee** | `snd_pl0100_v_eng.spc` / `pl0000` | `prog 2`, keys `10..13, 20, 21` | `0.19–0.45 s` | Player melee attacks (`pl.melee_actions`) |
| **Player voice — Downed** | `snd_pl0100_v_eng.spc` / `pl0000` | `prog 3`, keys `10,11,20,21` | `0.44–0.59 s` | Transition into `bleedout_seconds > 0` |
| **Player voice — Death** | `snd_pl0100_v_eng.spc` / `pl0000` | `prog 4`, keys `0,1,2` | `1.76–2.35 s` | Transition into `hp <= 0 && bleedout <= 0` |
| **Floor footsteps (surface-aware)** | `s1200/.../snd_mtf01.srq` (concrete), `mtf07` (metal), `mtf09` (gravel) | `0..=5` | `0.19–0.31 s` | Player locomotion phase `0.18` / `0.68` (height-banded: tracks `<40 cm` gravel, platform concrete, train roof `>260 cm` metal); ladder rungs use metal; nearby walking enemies (`< 900 cm`) |
| **Floor slide / scuff / land** | `snd_mtf01.srq` | `18, 19` | `0.90 s`, peak `1679` | Slide (`411`), forward dive (`413`), slide-to-cover (`81`), drop-down landings (`64`/`66`/`72`) |
| **Player cloth & weapon swap** | `snd_pl0100_cloth.srq` / `pl0000` | `1201, 1202` (heavy), `1206, 1211, 1216, 1221` (light) | `0.11–0.42 s` | Rolls, slides, melee, climbs, sprint footfalls, ladder rungs, weapon-slot swaps |
| **Player body impacts** | `snd_pl0100_body.srq` / `pl0000` | `160, 170` (land), `180, 190` (roll), `270` (hurt) | `0.20–0.38 s` | Drop landings, roof-leap roll landing, damage taken |
| **Enemy (`uEm1000`) ambient / taunt** | `snd_em1000_10.srq` | `508, 515, 520` | `0.56–1.19 s` | `EnemyAction::Taunt` / `Walk` within `1600 cm` (per-enemy `3.2–5.5 s`, global `1.9 s` cooldown) |
| **Enemy (`uEm1000`) attack & swing** | `snd_em1000_10.srq` (`525, 530`), `snd_em1000_body.srq` (`150,155,160`) | `525, 530` + `150..160` | `0.29–0.78 s` | Transition into `EnemyAction::Attack` within `1600 cm` |
| **Enemy (`uEm1000`) death** | `snd_em1000_10.srq` | `515, 530` | `0.78–1.19 s` | Transition into `EnemyAction::Death` within `2200 cm` |
| **Enemy (`uEm1000`) pain / flesh / head** | `snd_em1000_10.srq` (`500..504`), `snd_em1000_body.srq` (`50..75`) | Handled in `gunfire.rs` + `audio.rs` (`DmgFlash`/`DmgFire`) | `0.56 s` vocal | Bullet, melee, flash, & incendiary hits |
| **Enemy (`uEm1000`) per-weapon firearms & reload** | `snd_wp1200` (SMG), `1201` (Sniper), `1202` (AR), `1204` (RPG) | `#100` (fire), `#300` (reload) | `0.19–0.62 s` | `RangedFire` / `RunFire` shots & `RangedReload` |
| **Grenade / bomb detonations** | `snd_wp1090` (Hand), `1091` (Flash), `1092` (Fire), `1093` (Remote) | `#300` / `#200` | `0.42–6.07 s` | `SoundEvent::GrenadeBlast` from throwables & Grenade Launcher (`1080`) |
| **Mercenaries crates & bonus crystals** | `snd_sm1078.srq` (wood box), `snd_sm5923.srq` (bonus crystal) | `#550`/`#300`, `#510` | `1.39 s` / `1.46 s` | `SoundEvent::WoodBoxSmash` & `SoundEvent::CrystalPickup` |

## Distance Attenuation, 3D Stereo Panning, & Crowd Cooldowns

- **Quadratic falloff**: `atten(dist, max_dist) = clamp(1 - dist / max_dist, 0, 1)^2` so distant enemies fade naturally without cluttering the mix.
- **Equal-power 3D stereo panning (`PannedPcm`)**: All enemy SE, grenade blasts, and crate smashes pan left/right via `FollowCam` right-axis dot product (`stereo_pan_gains`, clamped `±0.88`, zero-copy `Arc<[i16]>`).
- **Crowd vocal budget**: `global_enemy_vocal_cd` (`2.2 s` for ambient/taunt growls, `0.45 s` floor after attack yells) + per-enemy `enemy_vocal_cd` (`2.5–6.0 s`) prevent No Mercy crowds from stacking simultaneous vocals.

## Planned Next Steps

1. **LMT `coll-1` sound-event parsing (`re6_archive/src/lmt.rs`)**: Parse native motion collection-1 SE event tracks directly from `.lmt` blocks so footsteps, cloth rustles, weapon Foley, and enemy swing whooshes fire on exact authored animation frames instead of phase-threshold heuristics.
2. **Per-surface floor material switching (`snd_mtf01..30`)**: Query the `.sbc` triangle surface material under the feet to select metal (`mtf07/08`), gravel/dirt, wood, or water banks automatically per stage.
3. **Enemy family audio banks**: Add `uEm5000` (Urban Chaos zombies) and `uEm2200`/boss `.srq` mappings to `EnemyFamilySpec` in Milestone 3.
