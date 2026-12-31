//! Player & enemy (zombie/J'avo) sound effects for the viewer (v2).
//!
//! Decodes native RE6 `.srq`/`.spc` sound banks via [`re6_archive::sound`] into [`gunfire::Pcm`]
//! stereo buffers (resampling voice `.spc` waves to `sound::RATE`) and triggers them from player
//! locomotion/combat/traversal states and enemy AI states with distance attenuation and cooldown
//! budgets. See `docs/AUDIO_SYSTEM.md` and `docs/SOUND_FORMAT.md`.
use super::*;
use bevy::audio::{AddAudioSource, Volume};
use re6_archive::sound;
use std::collections::HashMap;
use std::sync::Arc;

pub fn plugin(app: &mut App) {
    app.add_audio_source::<PannedPcm>()
        .init_resource::<CharacterAudio>()
        .init_resource::<SoundEventQueue>()
        .add_systems(
            PostUpdate,
            (tick_player_audio, tick_enemy_audio)
                .after(TransformSystem::TransformPropagate)
                .run_if(in_state(Screen::InGame)),
        );
}

/// Zero-copy stereo-panned wrapper around an existing `Arc<[i16]>` stereo PCM buffer.
#[derive(Asset, TypePath, Clone)]
pub struct PannedPcm {
    samples: Arc<[i16]>,
    gain_l: f32,
    gain_r: f32,
}

pub struct PannedPcmDecoder {
    samples: Arc<[i16]>,
    idx: usize,
    gain_l: f32,
    gain_r: f32,
}

impl Iterator for PannedPcmDecoder {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let s = *self.samples.get(self.idx)?;
        let g = if self.idx & 1 == 0 { self.gain_l } else { self.gain_r };
        self.idx += 1;
        Some(((s as f32) * g).clamp(-32768.0, 32767.0) as i16)
    }
}

impl bevy::audio::Source for PannedPcmDecoder {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.idx))
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        sound::RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs_f32(
            self.samples.len() as f32 / 2.0 / sound::RATE as f32,
        ))
    }
}

impl Decodable for PannedPcm {
    type DecoderItem = i16;
    type Decoder = PannedPcmDecoder;
    fn decoder(&self) -> PannedPcmDecoder {
        PannedPcmDecoder {
            samples: self.samples.clone(),
            idx: 0,
            gain_l: self.gain_l,
            gain_r: self.gain_r,
        }
    }
}

/// Equal-power stereo panning gains (`pan` in `-1.0..=1.0`, clamped to `±0.88` so hard-panned
/// sources stay audible in both ears; `gain_l = gain_r = 1.0` at center `pan = 0.0`).
fn stereo_pan_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-0.88, 0.88);
    let theta = (p + 1.0) * std::f32::consts::FRAC_PI_4;
    (theta.cos() * std::f32::consts::SQRT_2, theta.sin() * std::f32::consts::SQRT_2)
}

fn world_pan(cam_tf: Option<&GlobalTransform>, listener_pos: Vec3, src_pos: Vec3) -> f32 {
    let to_src = Vec2::new(src_pos.x - listener_pos.x, src_pos.z - listener_pos.z);
    if to_src.length_squared() < 25.0 {
        return 0.0;
    }
    let dir = to_src.normalize();
    let right = cam_tf.map_or(Vec2::X, |c| {
        let r = c.right();
        Vec2::new(r.x, r.z).normalize_or(Vec2::X)
    });
    right.dot(dir).clamp(-1.0, 1.0)
}

/// One-shot world sound events emitted by combat/utility/pickup systems and played by `audio.rs`.
#[derive(Clone, Copy, Debug)]
pub enum SoundEvent {
    GrenadeBlast { kind: re6_archive::equipment::UtilityKind, pos: Vec3 },
    WoodBoxSmash { pos: Vec3 },
    CrystalPickup,
}

#[derive(Resource, Default)]
pub struct SoundEventQueue(pub Vec<SoundEvent>);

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
    // Enemy (`uEm1000` J'avo) vocal, swing, roll, & per-weapon firearm pools.
    enemy_ambient: Vec<Handle<gunfire::Pcm>>,
    enemy_alert: Vec<Handle<gunfire::Pcm>>,
    enemy_attack: Vec<Handle<gunfire::Pcm>>,
    enemy_pain_elem: Vec<Handle<gunfire::Pcm>>,
    enemy_death: Vec<Handle<gunfire::Pcm>>,
    enemy_swing: Vec<Handle<gunfire::Pcm>>,
    enemy_roll: Vec<Handle<gunfire::Pcm>>,
    enemy_gunshot: Vec<Handle<gunfire::Pcm>>,
    enemy_gun_smg: Vec<Handle<gunfire::Pcm>>,
    enemy_gun_sniper: Vec<Handle<gunfire::Pcm>>,
    enemy_gun_ar: Vec<Handle<gunfire::Pcm>>,
    enemy_gun_rpg: Vec<Handle<gunfire::Pcm>>,
    enemy_gun_reload: Vec<Handle<gunfire::Pcm>>,
    // World combat & prop pools (grenades/bombs, breakable wood boxes, bonus crystals).
    blast_hand: Vec<Handle<gunfire::Pcm>>,
    blast_flash: Vec<Handle<gunfire::Pcm>>,
    blast_fire: Vec<Handle<gunfire::Pcm>>,
    blast_remote: Vec<Handle<gunfire::Pcm>>,
    wood_box_smash: Vec<Handle<gunfire::Pcm>>,
    crystal_pickup: Vec<Handle<gunfire::Pcm>>,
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
    exhaust_breath_cd: f32,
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
    audio.enemy_alert = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[510, 520],
        pcm,
    );
    audio.enemy_attack = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[525, 530],
        pcm,
    );
    audio.enemy_pain_elem = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_10.srq",
        &[500, 502, 504],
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
    audio.enemy_roll = load_reqs(
        &root,
        "uEm1000/sound/se/em/em1000/snd_em1000_body.srq",
        &[200, 205],
        pcm,
    );
    audio.enemy_gunshot = load_reqs(
        &root,
        "uWp1012/sound/se/wp/snd_wp1012.srq",
        &[0],
        pcm,
    );
    // Native per-weapon J'avo firearm banks (`uWp1200` SMG, `1201` Sniper, `1202` AR, `1204` RPG).
    audio.enemy_gun_smg = load_reqs(&root, "uWp1200/sound/se/wp/snd_wp1200.srq", &[100], pcm);
    audio.enemy_gun_sniper = load_reqs(&root, "uWp1201/sound/se/wp/snd_wp1201.srq", &[100], pcm);
    audio.enemy_gun_ar = load_reqs(&root, "uWp1202/sound/se/wp/snd_wp1202.srq", &[100], pcm);
    audio.enemy_gun_rpg = load_reqs(&root, "uWp1204/sound/se/wp/snd_wp1204.srq", &[100], pcm);
    audio.enemy_gun_reload = load_reqs(&root, "uWp1200/sound/se/wp/snd_wp1200.srq", &[300], pcm);
    if audio.enemy_gun_reload.is_empty() {
        audio.enemy_gun_reload = load_reqs(&root, "uWp1202/sound/se/wp/snd_wp1202.srq", &[300], pcm);
    }
    // Native throwable detonations (`uWp1090..1093`) & Mercenaries breakable crates / bonus crystals.
    audio.blast_hand = load_reqs(&root, "uWp1090/sound/se/wp/snd_wp1090.srq", &[300], pcm);
    audio.blast_flash = load_reqs(&root, "uWp1091/sound/se/wp/snd_wp1091.srq", &[200], pcm);
    audio.blast_fire = load_reqs(&root, "uWp1092/sound/se/wp/snd_wp1092.srq", &[300], pcm);
    audio.blast_remote = load_reqs(&root, "uWp1093/sound/se/wp/snd_wp1093.srq", &[200], pcm);
    audio.wood_box_smash = load_reqs(&root, "uSm1078/sound/se/sm/snd_sm1078.srq", &[550, 300], pcm);
    audio.crystal_pickup = load_reqs(&root, "uSm5923/sound/se/sm/snd_sm5923.srq", &[510], pcm);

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

fn spawn_se_panned(
    commands: &mut Commands,
    pcm: &Assets<gunfire::Pcm>,
    panned: &mut Assets<PannedPcm>,
    handle: Handle<gunfire::Pcm>,
    volume: f32,
    pan: f32,
) {
    if volume <= 0.01 {
        return;
    }
    if pan.abs() < 0.06 {
        spawn_se(commands, handle, volume);
        return;
    }
    if let Some(src) = pcm.get(&handle) {
        let (gain_l, gain_r) = stereo_pan_gains(pan);
        let h = panned.add(PannedPcm {
            samples: src.0.clone(),
            gain_l,
            gain_r,
        });
        commands.spawn((
            AudioPlayer::<PannedPcm>(h),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume.clamp(0.0, 1.0))),
        ));
    } else {
        spawn_se(commands, handle, volume);
    }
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
    mut panned: ResMut<Assets<PannedPcm>>,
    mut audio: ResMut<CharacterAudio>,
    mut queue: ResMut<SoundEventQueue>,
    players: Query<(&Player, &Transform)>,
    cams: Query<&GlobalTransform, With<FollowCam>>,
) {
    let Ok((pl, ptf)) = players.single() else {
        return;
    };
    ensure_loaded(&mut audio, &mut pcm, pl.female);
    let cam_tf = cams.single().ok();
    // Drain world combat/prop sound events (grenade blasts, crate smashes, bonus crystals).
    for ev in queue.0.drain(..) {
        let a = &mut *audio;
        match ev {
            SoundEvent::GrenadeBlast { kind, pos } => {
                use re6_archive::equipment::UtilityKind;
                let dist = ptf.translation.distance(pos);
                let vol = 0.92 * distance_atten(dist, 3400.0).max(0.28);
                let pan = world_pan(cam_tf, ptf.translation, pos);
                let pool = match kind {
                    UtilityKind::FlashGrenade => &a.blast_flash,
                    UtilityKind::IncendiaryGrenade => &a.blast_fire,
                    UtilityKind::RemoteBomb => &a.blast_remote,
                    _ => if !a.blast_remote.is_empty() { &a.blast_remote } else { &a.blast_hand },
                };
                if let Some(h) = pick_from(&mut a.rng, pool) {
                    spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
                }
            }
            SoundEvent::WoodBoxSmash { pos } => {
                let dist = ptf.translation.distance(pos);
                let vol = 0.78 * distance_atten(dist, 1800.0).max(0.25);
                let pan = world_pan(cam_tf, ptf.translation, pos);
                if let Some(h) = pick_from(&mut a.rng, &a.wood_box_smash) {
                    spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
                }
            }
            SoundEvent::CrystalPickup => {
                if let Some(h) = pick_from(&mut a.rng, &a.crystal_pickup) {
                    spawn_se(&mut commands, h, 0.72);
                }
            }
        }
    }
    let dt = time.delta_secs();
    audio.player_cd = (audio.player_cd - dt).max(0.0);
    audio.voice_cd = (audio.voice_cd - dt).max(0.0);
    audio.exhaust_breath_cd = (audio.exhaust_breath_cd - dt).max(0.0);

    // Subtle exhausted / critical-HP panting breath (pairs with Pass 47 breathing posture).
    if !pl.dead
        && pl.body_action.is_none()
        && !pl.aim_held
        && matches!(pl.gait, Gait::Idle | Gait::Walk)
        && (pl.status_2a08 & STATUS_EXHAUSTED != 0 || pl.hp <= 30)
        && audio.exhaust_breath_cd <= 0.0
        && audio.voice_cd <= 0.0
    {
        let a = &mut *audio;
        if let Some(h) = pick_from(&mut a.rng, &a.voice_effort) {
            spawn_se(&mut commands, h, 0.24);
        }
        a.exhaust_breath_cd = 3.4;
    }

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
            } else if act == ActionId(581) && matches!(src, (BankSet::A, 10 | 14)) {
                // Pass 46 `buttobi` ground-impact slam (`0x60a`/`0x60e`): heavy body thud.
                if let Some(h) = pick_from(&mut a.rng, &a.body_heavy) {
                    spawn_se(&mut commands, h, 0.78);
                }
                if let Some(h) = pick_from(&mut a.rng, &a.foot_scuff) {
                    spawn_se(&mut commands, h, 0.42);
                }
            } else if act == ActionId(688) && matches!(src, (BankSet::A, 136 | 138)) {
                // Dying crawl entry/loop (`0x688`/`0x68a`): subtle cloth/floor scuff.
                if let Some(h) = pick_from(&mut a.rng, &a.cloth_light) {
                    spawn_se(&mut commands, h, 0.34);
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
    mut panned: ResMut<Assets<PannedPcm>>,
    mut audio: ResMut<CharacterAudio>,
    players: Query<(&Player, &Transform)>,
    cams: Query<&GlobalTransform, With<FollowCam>>,
    enemies: Query<(Entity, &Enemy, &Transform)>,
) {
    let Ok((pl, ptf)) = players.single() else {
        return;
    };
    ensure_loaded(&mut audio, &mut pcm, pl.female);
    let cam_tf = cams.single().ok();
    let dt = time.delta_secs();
    audio.global_enemy_vocal_cd = (audio.global_enemy_vocal_cd - dt).max(0.0);

    let a = &mut *audio;
    for (ent, enemy, etf) in &enemies {
        let dist = ptf.translation.distance(etf.translation);
        let pan = world_pan(cam_tf, ptf.translation, etf.translation);
        let prev = a.enemy_prev_action.insert(ent, enemy.action);
        let mut cd = (*a.enemy_vocal_cd.get(&ent).unwrap_or(&0.0) - dt).max(0.0);

        // 1. Death vocal on transition into EnemyAction::Death.
        if enemy.action == EnemyAction::Death && prev != Some(EnemyAction::Death) {
            let vol = 0.78 * distance_atten(dist, 2200.0);
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_death) {
                spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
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
                spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
            }
            if let Some(h) = pick_from(&mut a.rng, &a.enemy_swing) {
                spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.45 * distance_atten(dist, 1200.0), pan);
            }
            cd = 2.2;
            a.global_enemy_vocal_cd = a.global_enemy_vocal_cd.max(0.40);
        }

        // 2b. Native per-weapon enemy firearm gunshot SE on each fired round (`RangedFire`/`RunFire`).
        let prev_shots = a.enemy_prev_shots.insert(ent, enemy.shot_count);
        if prev_shots.is_some_and(|p| p != enemy.shot_count) && dist < 2600.0 {
            let vol = (if enemy._weapon_id == 0x70154 { 0.90 } else { 0.70 })
                * distance_atten(dist, 2600.0);
            let pool = match enemy._weapon_id {
                0x70150 if !a.enemy_gun_smg.is_empty() => &a.enemy_gun_smg,
                0x70151 if !a.enemy_gun_sniper.is_empty() => &a.enemy_gun_sniper,
                0x70152 if !a.enemy_gun_ar.is_empty() => &a.enemy_gun_ar,
                0x70154 if !a.enemy_gun_rpg.is_empty() => &a.enemy_gun_rpg,
                _ => &a.enemy_gunshot,
            };
            if let Some(h) = pick_from(&mut a.rng, pool) {
                spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
            }
        }

        // 2c. Enemy reload Foley, combat roll/landing thud, spot-player alert, & elemental distress.
        if prev != Some(enemy.action) && dist < 1600.0 {
            match enemy.action {
                EnemyAction::RangedReload => {
                    if let Some(h) = pick_from(&mut a.rng, &a.enemy_gun_reload) {
                        spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.50 * distance_atten(dist, 1200.0), pan);
                    }
                }
                EnemyAction::RollF | EnemyAction::RollL | EnemyAction::RollR | EnemyAction::JumpLand => {
                    if let Some(h) = pick_from(&mut a.rng, &a.enemy_roll) {
                        spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.52 * distance_atten(dist, 1200.0), pan);
                    }
                }
                EnemyAction::LadderStart | EnemyAction::LadderClimb => {
                    let pool = if !a.steps_metal.is_empty() { &a.steps_metal } else { &a.steps_concrete };
                    if let Some(h) = pick_from(&mut a.rng, pool) {
                        spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.34 * distance_atten(dist, 1100.0), pan);
                    }
                }
                EnemyAction::Find if a.global_enemy_vocal_cd <= 0.0 => {
                    if let Some(h) = pick_from(&mut a.rng, &a.enemy_alert) {
                        spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.62 * distance_atten(dist, 1600.0), pan);
                        a.global_enemy_vocal_cd = 0.85;
                    }
                }
                EnemyAction::DmgFlash | EnemyAction::DmgFire => {
                    if let Some(h) = pick_from(&mut a.rng, &a.enemy_pain_elem) {
                        spawn_se_panned(&mut commands, &pcm, &mut panned, h, 0.72 * distance_atten(dist, 1800.0), pan);
                    }
                }
                _ => {}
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
                spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
            }
            cd = if is_taunt { 3.2 } else { 5.5 };
            a.global_enemy_vocal_cd = 1.9;
        }
        a.enemy_vocal_cd.insert(ent, cd);

        // 4. Nearby enemy footsteps (Walk, Run, & RunFire within 1050 cm, surface-banded & panned).
        if matches!(enemy.action, EnemyAction::Walk | EnemyAction::Run | EnemyAction::RunFire)
            && dist < 1050.0
        {
            let is_run = matches!(enemy.action, EnemyAction::Run | EnemyAction::RunFire);
            let phase = (enemy.anim_t * if is_run { 1.45 } else { 1.15 }).fract();
            let prev_p = *a.enemy_step_phase.get(&ent).unwrap_or(&phase);
            if phase_crossed(prev_p, phase, 0.20) || phase_crossed(prev_p, phase, 0.70) {
                let vol = (if is_run { 0.38 } else { 0.26 }) * distance_atten(dist, 1050.0);
                let y = etf.translation.y;
                let pool = if y > 260.0 && !a.steps_metal.is_empty() {
                    &a.steps_metal
                } else if y < 40.0 && !a.steps_gravel.is_empty() {
                    &a.steps_gravel
                } else {
                    &a.steps_concrete
                };
                if let Some(h) = pick_from(&mut a.rng, pool) {
                    spawn_se_panned(&mut commands, &pcm, &mut panned, h, vol, pan);
                }
            }
            a.enemy_step_phase.insert(ent, phase);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_pan_gains_are_symmetric_and_equal_power() {
        let (lc, rc) = stereo_pan_gains(0.0);
        assert!((lc - 1.0).abs() < 1e-4 && (rc - 1.0).abs() < 1e-4);
        let (ll, rl) = stereo_pan_gains(-0.8);
        let (lr, rr) = stereo_pan_gains(0.8);
        assert!(ll > rl && rr > lr);
        assert!((ll - rr).abs() < 1e-4 && (rl - lr).abs() < 1e-4);
        assert!((ll * ll + rl * rl - 2.0).abs() < 1e-3, "equal-power stereo pan must preserve energy");
    }
}
