//! Player & enemy (zombie/J'avo) sound effects for the viewer (v2).
//!
//! Decodes native RE6 `.srq`/`.spc` sound banks via [`re6_archive::sound`] into [`gunfire::Pcm`]
//! stereo buffers (resampling voice `.spc` waves to `sound::RATE`) and triggers them from player
//! locomotion/combat/traversal states and enemy AI states with distance attenuation and cooldown
//! budgets. See `docs/AUDIO_SYSTEM.md` and `docs/SOUND_FORMAT.md`.
use super::*;
use bevy::audio::Volume;
use re6_archive::sound;
use std::collections::HashMap;
use std::sync::Arc;

pub fn plugin(app: &mut App) {
    app.init_resource::<CharacterAudio>().add_systems(
        PostUpdate,
        (tick_player_audio, tick_enemy_audio)
            .after(TransformSystem::TransformPropagate)
            .run_if(in_state(Screen::InGame)),
    );
}

#[derive(Resource, Default)]
struct CharacterAudio {
    loaded: bool,
    rng: u64,
    // Surface-aware floor footsteps & scuffs (`snd_mtf01` concrete, `mtf07` metal, `mtf09` gravel).
    steps_concrete: Vec<Handle<gunfire::Pcm>>,
    steps_metal: Vec<Handle<gunfire::Pcm>>,
    steps_gravel: Vec<Handle<gunfire::Pcm>>,
    foot_scuff: Vec<Handle<gunfire::Pcm>>,
    // Player cloth & body Foley (`snd_pl0100/0000_{cloth,body}.srq`).
    cloth_move: Vec<Handle<gunfire::Pcm>>,
    cloth_light: Vec<Handle<gunfire::Pcm>>,
    body_land: Vec<Handle<gunfire::Pcm>>,
    body_heavy: Vec<Handle<gunfire::Pcm>>,
    player_hurt_body: Vec<Handle<gunfire::Pcm>>,
    // Player English voice bank (`nativePC/sound/se/pl/pl01/snd_pl0100_v_eng.spc` or `pl00`).
    voice_effort: Vec<Handle<gunfire::Pcm>>,
    voice_melee: Vec<Handle<gunfire::Pcm>>,
    voice_hurt: Vec<Handle<gunfire::Pcm>>,
    voice_downed: Vec<Handle<gunfire::Pcm>>,
    voice_death: Vec<Handle<gunfire::Pcm>>,
    // Enemy (`uEm1000` J'avo) vocal, swing, & firearm pools.
    enemy_ambient: Vec<Handle<gunfire::Pcm>>,
    enemy_attack: Vec<Handle<gunfire::Pcm>>,
    enemy_death: Vec<Handle<gunfire::Pcm>>,
    enemy_swing: Vec<Handle<gunfire::Pcm>>,
    enemy_gunshot: Vec<Handle<gunfire::Pcm>>,
    // Player edge-detection state.
    last_phase: f32,
    last_body: Option<ActionId>,
    last_body_clip: Option<(BankSet, usize)>,
    last_hp: i16,
    last_weapon_slot: Option<usize>,
    last_downed: bool,
    last_dead: bool,
    player_cd: f32,
    voice_cd: f32,
    // Enemy tracking & cooldown budgets.
    enemy_prev_action: HashMap<Entity, EnemyAction>,
    enemy_prev_shots: HashMap<Entity, u8>,
    enemy_vocal_cd: HashMap<Entity, f32>,
    enemy_step_phase: HashMap<Entity, f32>,
    global_enemy_vocal_cd: f32,
}

fn pick_from(rng: &mut u64, pool: &[Handle<gunfire::Pcm>]) -> Option<Handle<gunfire::Pcm>> {
    if pool.is_empty() {
        return None;
    }
    *rng = rng
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let idx = ((*rng >> 32) as usize) % pool.len();
    Some(pool[idx].clone())
}

fn load_reqs(
    root: &std::path::Path,
    rel: &str,
    reqs: &[u32],
    pcm: &mut Assets<gunfire::Pcm>,
) -> Vec<Handle<gunfire::Pcm>> {
    let Some((srq, banks)) = sound::load_srq(root, &root.join(rel)) else {
        return Vec::new();
    };
    reqs.iter()
        .map(|&n| sound::render(&srq, &banks, n))
        .filter(|m| !m.is_empty())
        .map(|m| pcm.add(gunfire::Pcm(Arc::from(m))))
        .collect()
}

/// Decode a mono MS-ADPCM wave from an `.spc` bank, apply both program-level and entry-level
/// pitch (`pitch_cents`) & volume (`vol_db`) from the SPAC tables (every player voice bank
/// `snd_pl0000..0700_v_*.spc` carries `program.pitch_cents = -600`, i.e. `÷ sqrt(2) ≈ 33.94 kHz`),
/// linear-resample to `sound::RATE` (48 kHz), and duplicate to stereo `i16` PCM for `gunfire::Pcm`.
fn load_spc_voices(
    spc: &sound::Spc,
    prog: u32,
    keys: &[u32],
    pcm: &mut Assets<gunfire::Pcm>,
) -> Vec<Handle<gunfire::Pcm>> {
    let prog_meta = spc.program(prog);
    let prog_db = prog_meta.map_or(0.0, |p| p.vol_db);
    let prog_cents = prog_meta.map_or(0, |p| p.pitch_cents);
    keys.iter()
        .filter_map(|&key| {
            let entry = spc.entry(prog, key)?;
            let wave = spc.waves.get(entry.wave)?;
            let mono = wave.decode();
            if mono.is_empty() {
                return None;
            }
            let total_cents = prog_cents + entry.pitch_cents;
            let pitch_ratio = 2.0_f64.powf(total_cents as f64 / 1200.0);
            let step = (wave.rate.max(8000) as f64 / sound::RATE as f64) * pitch_ratio;
            let dst_len = ((mono.len() as f64) / step).round().max(1.0) as usize;
            let gain = 10.0_f32.powf((prog_db + entry.vol_db) / 20.0).min(1.5);
            let mut stereo = Vec::with_capacity(dst_len * 2);
            for i in 0..dst_len {
                let pos = (i as f64) * step;
                let idx = (pos as usize).min(mono.len() - 1);
                let next = (idx + 1).min(mono.len() - 1);
                let frac = (pos - idx as f64) as f32;
                let s = (mono[idx] as f32) * (1.0 - frac) + (mono[next] as f32) * frac;
                let v = (s * gain).clamp(-32768.0, 32767.0) as i16;
                stereo.push(v);
                stereo.push(v);
            }
            Some(pcm.add(gunfire::Pcm(Arc::from(stereo))))
        })
        .collect()
}

fn find_voice_spc(root: &std::path::Path, rel: &str) -> Option<sound::Spc> {
    let candidates = [
        root.join(rel),
        root.join("../nativePC").join(rel),
        root.join("../../nativePC").join(rel),
    ];
    for p in candidates {
        if let Ok(bytes) = std::fs::read(&p) {
            if let Some(spc) = sound::Spc::parse(&bytes) {
                return Some(spc);
            }
        }
    }
    None
}

fn ensure_loaded(audio: &mut CharacterAudio, pcm: &mut Assets<gunfire::Pcm>, female: bool) {
    if audio.loaded {
        return;
    }
    audio.loaded = true;
    audio.rng = 0x9E37_79B9_7F4A_7C15;
    let root = assets_root();

    // Surface-specific footsteps (`s1200` floor banks):
    // mtf01 = concrete platform, mtf07 = metal train roof/grate, mtf09 = gravel/ballast tracks.
    audio.steps_concrete = load_reqs(
        &root,
        "s1200/sound/se/mt_floor/snd_mtf01.srq",
        &[0, 1, 2, 3, 4, 5],
        pcm,
    );
    audio.steps_metal = load_reqs(
        &root,
        "s1200/sound/se/mt_floor/snd_mtf07.srq",
        &[0, 1, 2, 3, 4, 5],
        pcm,
    );
    audio.steps_gravel = load_reqs(
        &root,
        "s1200/sound/se/mt_floor/snd_mtf09.srq",
        &[0, 1, 2, 3, 4, 5],
        pcm,
    );
    audio.foot_scuff = load_reqs(
        &root,
        "s1200/sound/se/mt_floor/snd_mtf01.srq",
        &[18, 19],
        pcm,
    );

    // Player cloth & body Foley (`pl0100` Helena / `pl0000` Leon) and per-character English voice
    // bank (`pl00` Leon, `pl01` Helena, `pl02` Chris, `pl03` Piers, `pl04` Jake, `pl05` Sherry,
    // `pl06` Ada, `pl07` Agent).
    let char_idx = std::env::var("CHAR_ID")
        .or_else(|_| std::env::var("START"))
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(if female { 1 } else { 0 })
        .min(7);
    let voice_rel = format!("sound/se/pl/pl0{char_idx}/snd_pl0{char_idx}00_v_eng.spc");
    let (cloth_rel, body_rel) = if female {
        (
            "uPl01HelenaUsa/sound/se/pl/pl01/snd_pl0100_cloth.srq",
            "uPl01HelenaUsa/sound/se/pl/pl01/snd_pl0100_body.srq",
        )
    } else {
        (
            "uPl00LeonUsa/sound/se/pl/pl00/snd_pl0000_cloth.srq",
            "uPl00LeonUsa/sound/se/pl/pl00/snd_pl0000_body.srq",
        )
    };
    audio.cloth_move = load_reqs(&root, cloth_rel, &[1201, 1202], pcm);
    audio.cloth_light = load_reqs(&root, cloth_rel, &[1206, 1211, 1216, 1221], pcm);
    audio.body_land = load_reqs(&root, body_rel, &[160, 170], pcm);
    audio.body_heavy = load_reqs(&root, body_rel, &[180, 190], pcm);
    audio.player_hurt_body = load_reqs(&root, body_rel, &[270], pcm);

    // Player English voice bank (`snd_pl0X00_v_eng.spc`, 6 programs / 77 waves).
    // Use the lower-key subtle exertion breaths (`prog 1` keys `0, 1, 50..53`, -12..-2 dB) rather
    // than the bright 0 dB short yelps (`keys 10..22`) so Helena's exertion sounds natural.
    if let Some(spc) = find_voice_spc(&root, &voice_rel) {
        audio.voice_hurt = load_spc_voices(&spc, 0, &[0, 1, 2, 10, 11, 12], pcm);
        audio.voice_effort = load_spc_voices(&spc, 1, &[0, 1, 50, 51, 52, 53], pcm);
        audio.voice_melee = load_spc_voices(&spc, 2, &[10, 11, 12, 13, 20, 21], pcm);
        audio.voice_downed = load_spc_voices(&spc, 3, &[10, 11, 20, 21], pcm);
        audio.voice_death = load_spc_voices(&spc, 4, &[0, 1, 2], pcm);
    }

    // Enemy (`uEm1000` J'avo) vocals (`snd_em1000_10.srq`) & body/swing SE (`snd_em1000_body.srq`).
    audio.enemy_ambient = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[508, 515, 520],
        pcm,
    );
    audio.enemy_attack = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[525, 530],
        pcm,
    );
    audio.enemy_death = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[515, 530],
        pcm,
    );
    audio.enemy_swing = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_body.srq",
        &[150, 155, 160],
        pcm,
    );
    audio.enemy_gunshot = load_reqs(
        &root,
        "uWp1012/sound/se/wp/snd_wp1012.srq",
        &[0],
        pcm,
    );

    info!(
        "character audio v2: steps c/m/g {}/{}/{} voice eff/mel/hrt/dwn/die {}/{}/{}/{}/{} enemy amb/atk/die/swg {}/{}/{}/{}",
        audio.steps_concrete.len(),
        audio.steps_metal.len(),
        audio.steps_gravel.len(),
        audio.voice_effort.len(),
        audio.voice_melee.len(),
        audio.voice_hurt.len(),
        audio.voice_downed.len(),
        audio.voice_death.len(),
        audio.enemy_ambient.len(),
        audio.enemy_attack.len(),
        audio.enemy_death.len(),
        audio.enemy_swing.len(),
    );
}

fn spawn_se(commands: &mut Commands, handle: Handle<gunfire::Pcm>, volume: f32) {
    if volume <= 0.01 {
        return;
    }
    commands.spawn((
        AudioPlayer::<gunfire::Pcm>(handle),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume.clamp(0.0, 1.0))),
    ));
}

fn phase_crossed(prev: f32, cur: f32, mark: f32) -> bool {
    if cur >= prev {
        prev < mark && cur >= mark
    } else {
        prev < mark || cur >= mark
    }
}

fn tick_player_audio(
    mut commands: Commands,
    time: Res<Time>,
    mut pcm: ResMut<Assets<gunfire::Pcm>>,
    mut audio: ResMut<CharacterAudio>,
    players: Query<(&Player, &Transform)>,
) {
    let Ok((pl, ptf)) = players.single() else {
        return;
    };
    ensure_loaded(&mut audio, &mut pcm, pl.female);
    let dt = time.delta_secs();
    audio.player_cd = (audio.player_cd - dt).max(0.0);
    audio.voice_cd = (audio.voice_cd - dt).max(0.0);

    // 1. Player death / downed / damage vocals + body impact.
    let dead = pl.hp <= 0 && pl.bleedout_seconds <= 0.0;
    let downed = pl.bleedout_seconds > 0.0;
    if dead && !audio.last_dead {
        let a = &mut *audio;
        if let Some(h) = pick_from(&mut a.rng, &a.voice_death) {
            spawn_se(&mut commands, h, 0.90);
        }
        a.voice_cd = 1.5;
    } else if downed && !audio.last_downed {
        let a = &mut *audio;
        if let Some(h) = pick_from(&mut a.rng, &a.voice_downed) {
            spawn_se(&mut commands, h, 0.85);
        }
        a.voice_cd = 1.2;
    } else if audio.last_hp > 0 && pl.hp < audio.last_hp {
        let a = &mut *audio;
        if let Some(h) = pick_from(&mut a.rng, &a.player_hurt_body) {
            spawn_se(&mut commands, h, 0.65);
        }
        if a.voice_cd <= 0.0 {
            if let Some(h) = pick_from(&mut a.rng, &a.voice_hurt) {
                spawn_se(&mut commands, h, 0.85);
            }
            a.voice_cd = 0.55;
        }
    }
    audio.last_hp = pl.hp;
    audio.last_downed = downed;
    audio.last_dead = dead;

    // 2. Weapon swap Foley (light cloth/holster rustle).
    let cur_slot = (!pl.loadout.unarmed).then_some(pl.loadout.current);
    if audio.last_weapon_slot.is_some() && cur_slot != audio.last_weapon_slot {
        let a = &mut *audio;
        if let Some(h) = pick_from(&mut a.rng, &a.cloth_light) {
            spawn_se(&mut commands, h, 0.42);
        }
    }
    audio.last_weapon_slot = cur_slot;

    // 3. Body action entry / clip transitions (melee shouts, effort grunts, rolls, slides, climbs, ladders).
    let body = pl.body_action;
    let clip = Some(pl.cur.src);
    if body != audio.last_body || clip != audio.last_body_clip {
        if let Some(act) = body {
            let src = pl.cur.src;
            let a = &mut *audio;
            if pl.melee_actions.contains(&act) && body != a.last_body {
                // Melee attack shout + cloth whoosh.
                if a.voice_cd <= 0.0 {
                    if let Some(h) = pick_from(&mut a.rng, &a.voice_melee) {
                        spawn_se(&mut commands, h, 0.82);
                    }
                    a.voice_cd = 0.45;
                }
                if let Some(h) = pick_from(&mut a.rng, &a.cloth_move) {
                    spawn_se(&mut commands, h, 0.45);
                }
            } else if act == TRAVERSE_LADDER_CLIMB && matches!(src, (BankSet::A, 0 | 2 | 4 | 6 | 8))
            {
                if let Some(h) = pick_from(&mut a.rng, &a.cloth_light) {
                    spawn_se(&mut commands, h, 0.36);
                }
                let pool = if !a.steps_metal.is_empty() {
                    &a.steps_metal
                } else {
                    &a.steps_concrete
                };
                if let Some(h) = pick_from(&mut a.rng, pool) {
                    spawn_se(&mut commands, h, 0.30);
                }
            } else if act == TRAVERSE_SPRINT_LEAP && src == (BankSet::A, 0xf2) && body != a.last_body
            {
                // Roof-leap takeoff subtle exertion breath.
                if a.voice_cd <= 0.0 {
                    if let Some(h) = pick_from(&mut a.rng, &a.voice_effort) {
                        spawn_se(&mut commands, h, 0.42);
                    }
                    a.voice_cd = 1.1;
                }
            } else if act == TRAVERSE_SPRINT_LEAP && src == (BankSet::A, 0xf4) {
                // Roof-leap combat roll landing impact + cloth roll (no double yelp).
                if let Some(h) = pick_from(&mut a.rng, &a.body_heavy) {
                    spawn_se(&mut commands, h, 0.62);
                }
                if let Some(h) = pick_from(&mut a.rng, &a.cloth_move) {
                    spawn_se(&mut commands, h, 0.48);
                }
            } else if matches!(act, TRAVERSE_PROMPT_DROP | TRAVERSE_LADDER_DROP | TRAVERSE_SPRINT_DROP)
                && matches!(src, (BankSet::A, 20 | 10) | (BankSet::B, 40))
            {
                // Drop landing: crisp body + foot scuff Foley (retail RE6 does not yelp on plain drops).
                if let Some(h) = pick_from(&mut a.rng, &a.body_land) {
                    spawn_se(&mut commands, h, 0.58);
                }
                if let Some(h) = pick_from(&mut a.rng, &a.foot_scuff) {
                    spawn_se(&mut commands, h, 0.36);
                }
            } else if act == ActionId(411) || act == FORWARD_DIVE || act == TRAVERSE_SLIDE_COVER {
                if let Some(h) = pick_from(&mut a.rng, &a.foot_scuff) {
                    spawn_se(&mut commands, h, 0.44);
                }
                if let Some(h) = pick_from(&mut a.rng, &a.cloth_move) {
                    spawn_se(&mut commands, h, 0.44);
                }
                if body != a.last_body && a.voice_cd <= 0.0 {
                    if let Some(h) = pick_from(&mut a.rng, &a.voice_effort) {
                        spawn_se(&mut commands, h, 0.40);
                    }
                    a.voice_cd = 1.0;
                }
            } else if is_getting_over_action(act)
                || matches!(act, TRAVERSE_CLIMB | TRAVERSE_SPRINT_CLIMB)
            {
                // Plain step-up / climb-over: cloth Foley only (no anime yelp spam).
                if body != a.last_body {
                    if let Some(h) = pick_from(&mut a.rng, &a.cloth_move) {
                        spawn_se(&mut commands, h, 0.42);
                    }
                }
            }
        }
        audio.last_body = body;
        audio.last_body_clip = clip;
    }

    // 4. Surface-aware locomotion footsteps synced to lower-body cycle phase (two footfalls/cycle).
    let phase = loop_phase(&pl.cur.block, pl.cur.cursor);
    let moving_on_foot = pl.grounded
        && ((pl.body_action.is_none()
            && (pl.gait != Gait::Idle
                || (pl.aim_l0.is_some() && pl.wish.length() >= 0.15)))
            || pl.body_action.is_some_and(|a| BACK_STEP_ACTIONS.contains(&a)));

    if moving_on_foot
        && audio.player_cd <= 0.0
        && (phase_crossed(audio.last_phase, phase, 0.18)
            || phase_crossed(audio.last_phase, phase, 0.68))
    {
        let vol = match pl.gait {
            Gait::Sprint => 0.64,
            Gait::Run => 0.48,
            Gait::Walk | Gait::Idle => 0.32,
        };
        let a = &mut *audio;
        // s1200 height bands: track ballast (<40 cm), concrete platform (40..260 cm), metal train roof (>260 cm).
        let y = ptf.translation.y;
        let pool = if y > 260.0 && !a.steps_metal.is_empty() {
            &a.steps_metal
        } else if y < 40.0 && !a.steps_gravel.is_empty() {
            &a.steps_gravel
        } else {
            &a.steps_concrete
        };
        if let Some(h) = pick_from(&mut a.rng, pool) {
            spawn_se(&mut commands, h, vol);
        }
        if pl.gait == Gait::Sprint {
            if let Some(h) = pick_from(&mut a.rng, &a.cloth_light) {
                spawn_se(&mut commands, h, 0.20);
            }
        }
        a.player_cd = 0.14;
    }
    audio.last_phase = phase;
}

fn distance_atten(dist: f32, max_dist: f32) -> f32 {
    let t = (1.0 - dist / max_dist).clamp(0.0, 1.0);
    t * t
}

fn tick_enemy_audio(
    mut commands: Commands,
    time: Res<Time>,
    mut pcm: ResMut<Assets<gunfire::Pcm>>,
    mut audio: ResMut<CharacterAudio>,
    players: Query<(&Player, &Transform)>,
    enemies: Query<(Entity, &Enemy, &Transform)>,
) {
    let Ok((pl, ptf)) = players.single() else {
        return;
    };
    ensure_loaded(&mut audio, &mut pcm, pl.female);
    let dt = time.delta_secs();
    audio.global_enemy_vocal_cd = (audio.global_enemy_vocal_cd - dt).max(0.0);

    let a = &mut *audio;
    for (ent, enemy, etf) in &enemies {
        let dist = ptf.translation.distance(etf.translation);
        let prev = a.enemy_prev_action.insert(ent, enemy.action);
        let mut cd = (*a.enemy_vocal_cd.get(&ent).unwrap_or(&0.0) - dt).max(0.0);

        // 1. Death vocal on transition into EnemyAction::Death.
        if enemy.action == EnemyAction::Death && prev != Some(EnemyAction::Death) {
            let vol = 0.78 * distance_atten(dist, 2200.0);
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_death) {
                spawn_se(&mut commands, h, vol);
            }
            a.enemy_vocal_cd.insert(ent, cd);
            continue;
        }
        if enemy.health <= 0.0 || enemy.action == EnemyAction::Death {
            a.enemy_vocal_cd.insert(ent, cd);
            continue;
        }

        // 2. Attack yell + weapon swing on transition into Attack or Attack2.
        let is_melee = matches!(enemy.action, EnemyAction::Attack | EnemyAction::Attack2 | EnemyAction::DashAttack);
        let was_melee = matches!(prev, Some(EnemyAction::Attack | EnemyAction::Attack2 | EnemyAction::DashAttack));
        if is_melee && !was_melee && dist < 1600.0
        {
            let vol = 0.72 * distance_atten(dist, 1600.0);
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_attack) {
                spawn_se(&mut commands, h, vol);
            }
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_swing) {
                spawn_se(&mut commands, h, 0.45 * distance_atten(dist, 1200.0));
            }
            cd = 2.2;
            a.global_enemy_vocal_cd = a.global_enemy_vocal_cd.max(0.40);
        }

        // 2b. Enemy firearm gunshot SE on each fired round during RangedFire.
        let prev_shots = a.enemy_prev_shots.insert(ent, enemy.shot_count);
        if prev_shots.is_some_and(|p| p != enemy.shot_count) && dist < 2400.0 {
            let vol = 0.62 * distance_atten(dist, 2400.0);
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_gunshot) {
                spawn_se(&mut commands, h, vol);
            }
        }

        // 3. Taunt / ambient chase growl (rate-limited globally so crowds stay atmospheric).
        if dist < 1600.0
            && cd <= 0.0
            && a.global_enemy_vocal_cd <= 0.0
            && matches!(enemy.action, EnemyAction::Taunt | EnemyAction::Walk)
        {
            let is_taunt = enemy.action == EnemyAction::Taunt;
            let vol = (if is_taunt { 0.65 } else { 0.46 }) * distance_atten(dist, 1600.0);
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_ambient) {
                spawn_se(&mut commands, h, vol);
            }
            cd = if is_taunt { 3.2 } else { 5.5 };
            a.global_enemy_vocal_cd = 1.9;
        }
        a.enemy_vocal_cd.insert(ent, cd);

        // 4. Nearby enemy footsteps (within 900 cm while walking/chasing).
        if enemy.action == EnemyAction::Walk && dist < 900.0 {
            let phase = (enemy.anim_t * 1.15).fract();
            let prev_p = *a.enemy_step_phase.get(&ent).unwrap_or(&phase);
            if phase_crossed(prev_p, phase, 0.20) || phase_crossed(prev_p, phase, 0.70) {
                let vol = 0.26 * distance_atten(dist, 900.0);
                let pool = if etf.translation.y < 40.0 && !a.steps_gravel.is_empty() {
                    &a.steps_gravel
                } else {
                    &a.steps_concrete
                };
                if let Some(h) = pick_from(&mut a.rng, pool) {
                    spawn_se(&mut commands, h, vol);
                }
            }
            a.enemy_step_phase.insert(ent, phase);
        }
    }
}
