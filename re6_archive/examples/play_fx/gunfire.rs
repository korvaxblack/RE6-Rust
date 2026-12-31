//! Gunfire presentation for the viewer: shot SE (`.srq` request 0 of the weapon bank), muzzle
//! flash + light + smoke at joint 101, shell casing from joint 102 (`FUN_00cc99b0` params),
//! camera-ray impact sparks + ricochet SE, camera kick. Native chain: docs/COMBAT_MECHANICS.md
//! "Gunfire pipeline"; sound formats: docs/SOUND_FORMAT.md.
use super::*;
use bevy::audio::{AddAudioSource, Decodable, Volume};
use re6_archive::sound;
use std::sync::Arc;

pub fn plugin(app: &mut App) {
    app.add_audio_source::<Pcm>()
        .init_resource::<GunFx>()
        .init_resource::<CombatFeedback>()
        .add_systems(Update, tick_fx.run_if(in_state(Screen::InGame)))
        .add_systems(
            PostUpdate,
            fire_fx
                .after(TransformSystem::TransformPropagate)
                .run_if(in_state(Screen::InGame)),
        );
}

/// Pre-mixed stereo PCM16 at `sound::RATE` (rodio has no MS-ADPCM decoder).
#[derive(Asset, TypePath, Clone)]
pub struct Pcm(pub(super) Arc<[i16]>);

pub struct PcmDecoder(Arc<[i16]>, usize);

impl Iterator for PcmDecoder {
    type Item = i16;
    fn next(&mut self) -> Option<i16> {
        let s = self.0.get(self.1).copied();
        self.1 += 1;
        s
    }
}

impl bevy::audio::Source for PcmDecoder {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.0.len() - self.1.min(self.0.len()))
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        sound::RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs_f32(self.0.len() as f32 / 2.0 / sound::RATE as f32))
    }
}

impl Decodable for Pcm {
    type DecoderItem = i16;
    type Decoder = PcmDecoder;
    fn decoder(&self) -> PcmDecoder {
        PcmDecoder(self.0.clone(), 0)
    }
}

/// Shell casing per weapon: (`sm5900` part id = native shell type, eject frame of weapon motion 2).
/// Native table `DAT_0180d0b0` (static init `FUN_014c0fe0`, emulated): kind 0x103 type 0 frame 2,
/// vel (−200,100,−50) cm/s ± 30, ang vel (0,2π,2π) ± 2π rad/s; type 3 = none.
/// ponytail: weapon id → table row is inferred for all but 1012 (kind 0x103).
fn shell_for(id: u16) -> Option<(u8, f32)> {
    match id {
        1010 | 1011 | 1012 | 1030 => Some((0, 2.0)),
        1020 => Some((1, 40.0)), // pump: ejects on the rack (table idx 4)
        1021 => Some((1, 2.0)),
        _ => None, // Hydra break-action, revolver
    }
}
const SHELL_VEL: Vec3 = Vec3::new(-200.0, 100.0, -50.0);
const SHELL_VEL_JITTER: f32 = 30.0;
const GRAVITY: f32 = 980.0;
/// Bullet ray length (cm). ponytail: no weapon range table yet.
const RANGE: f32 = 10000.0;

#[derive(Resource)]
pub struct CombatFeedback {
    pub hitmarker_timer: f32,
    pub hitmarker_color: Color,
    pub damage_flash_timer: f32,
    pub damage_dir_timer: f32,
    pub damage_source_pos: Option<Vec3>,
}

impl Default for CombatFeedback {
    fn default() -> Self {
        Self {
            hitmarker_timer: 0.0,
            hitmarker_color: Color::WHITE,
            damage_flash_timer: 0.0,
            damage_dir_timer: 0.0,
            damage_source_pos: None,
        }
    }
}

impl CombatFeedback {
    pub const HITMARKER_DUR: f32 = 0.16;
    pub const DAMAGE_FLASH_DUR: f32 = 0.38;
    pub const DAMAGE_DIR_DUR: f32 = 0.55;

    pub fn trigger_hit(&mut self, critical: bool, guarded: bool) {
        self.hitmarker_timer = Self::HITMARKER_DUR;
        self.hitmarker_color = if guarded {
            Color::srgb(0.75, 0.80, 0.88)
        } else if critical {
            Color::srgb(1.0, 0.28, 0.20)
        } else {
            Color::WHITE
        };
    }

    pub fn trigger_damage_from(&mut self, source_pos: Vec3) {
        self.damage_flash_timer = Self::DAMAGE_FLASH_DUR;
        self.damage_dir_timer = Self::DAMAGE_DIR_DUR;
        self.damage_source_pos = Some(source_pos);
    }
}

/// Map an incoming world-space damage source into a screen-space quadrant relative to the camera:
/// `0` = front/top, `1` = right, `2` = behind/bottom, `3` = left.
pub fn damage_quadrant(cam_fwd_xz: Vec2, cam_right_xz: Vec2, player_pos: Vec3, source_pos: Vec3) -> u8 {
    let to_src = Vec2::new(source_pos.x - player_pos.x, source_pos.z - player_pos.z);
    if to_src.length_squared() < 1.0 {
        return 0;
    }
    let dir = to_src.normalize();
    let f = cam_fwd_xz.normalize_or(Vec2::NEG_Y).dot(dir);
    let r = cam_right_xz.normalize_or(Vec2::X).dot(dir);
    if f.abs() >= r.abs() {
        if f >= 0.0 { 0 } else { 2 }
    } else if r >= 0.0 {
        1
    } else {
        3
    }
}

#[derive(Resource, Default)]
pub struct GunFx {
    loaded: bool,
    /// Per weapon: rendered shot variants (srq request 0 with subtle ±15-cent natural variation).
    shots: std::collections::HashMap<u16, Vec<Handle<Pcm>>>,
    /// Per weapon: reload SE variants (srq requests 100..102).
    reloads: std::collections::HashMap<u16, Vec<Handle<Pcm>>>,
    ricochet: Vec<Handle<Pcm>>,
    /// Enemy bullet-flesh impact SE (`snd_em1000_body.srq` reqs 50/62/64/66).
    flesh_hit: Vec<Handle<Pcm>>,
    /// Heavy/headshot impact SE (`snd_em1000_body.srq` reqs 72/75).
    head_hit: Vec<Handle<Pcm>>,
    /// Enemy vocal pain/death grunts (`snd_em1000_10.srq` reqs 500..504).
    enemy_pain: Vec<Handle<Pcm>>,
    atlas: Option<Handle<Image>>,
    smoke_tex: Option<Handle<Image>>,
    quad: Handle<Mesh>,
    shells: Vec<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    rng: u32,
    /// Shots consumed from `Player::shots`.
    seen: u32,
    /// Melee hits consumed from `Player::melee_hits`.
    seen_melee: u32,
    /// Last upper-body clip seen, to trigger reload SE once on reload entry.
    seen_reload: bool,
    /// Pending ejection: (slot, weapon-motion eject frame).
    eject: Option<(usize, f32)>,
    /// `elapsed_secs` of the previous shot, for the `FIRE_TRACE` cadence log.
    last_shot: Option<f32>,
    /// Aim-sway oscillators (yaw, pitch) and the active angle (deg); 0 until the first shot.
    sway: [Osc; 2],
    sway_angle: f32,
}

/// Native aim-sway oscillator (`FUN_00e51100`/`FUN_00e50fe0`): a half-period sine whose direction
/// flips and whose amplitude (±`angle`) and period (`per`) are re-rolled every half period.
#[derive(Default, Clone, Copy)]
struct Osc {
    phase: f32,
    dir: f32,
    amp: f32,
    period: f32,
}
const SWAY_PERIOD: (f32, f32) = (6.0, 8.0);
impl Osc {
    fn reroll(&mut self, angle: f32, r: [f32; 2]) {
        self.period = SWAY_PERIOD.0 + (SWAY_PERIOD.1 - SWAY_PERIOD.0) * r[0];
        self.amp = angle * (2.0 * r[1] - 1.0);
    }
    /// `FUN_00e51090`: random start phase and direction on the first shot.
    fn start(&mut self, angle: f32, r: [f32; 4]) {
        self.reroll(angle, [r[0], r[1]]);
        self.phase = self.period * 0.5 * r[2];
        self.dir = if r[3] < 0.5 { -1.0 } else { 1.0 };
    }
    fn tick(&mut self, dt: f32, angle: f32, r: [f32; 2]) -> f32 {
        if self.period <= 0.0 {
            return 0.0;
        }
        self.phase += dt;
        if self.phase >= self.period * 0.5 {
            self.dir = -self.dir;
            self.phase -= self.period * 0.5;
            self.reroll(angle, r);
        }
        self.dir * self.amp * (std::f32::consts::TAU * self.phase / self.period).sin()
    }
}
/// Sway angle (deg, skill 0) from native weapon table `DAT_0180d0b0` (`FUN_014c0fe0`, row `+0x20`).
fn sway_angle(id: u16) -> f32 {
    match id {
        1010 | 1012 | 1030 => 1.1,
        1011 | 1031 => 1.0,
        1020 => 1.7,
        1021 => 1.5,
        1022 => 1.9,
        _ => 0.0,
    }
}

impl GunFx {
    fn rand(&mut self) -> f32 {
        // xorshift32 → [0, 1)
        let mut x = self.rng.max(1);
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    fn jitter(&mut self) -> f32 {
        (self.rand() - 0.5) * 2.0
    }
}

/// Short-lived sprite: billboard (or bore-aligned when `axis` is set), additive or smoke.
#[derive(Component)]
struct Sprite3d {
    age: f32,
    life: f32,
    size: (f32, f32),
    grow: f32,
    rise: f32,
    axis: Option<Vec3>,
    color: LinearRgba,
}

#[derive(Component)]
struct FlashLight(f32);

#[derive(Component)]
struct Shell {
    vel: Vec3,
    spin: Vec3,
    age: f32,
    rest: bool,
}

/// tx0008_BM is an 8×8 atlas of 128 px cells; `(col, row, w, h)` in cells.
fn cell(col: u32, row: u32, w: u32, h: u32) -> bevy::math::Affine2 {
    bevy::math::Affine2::from_scale_angle_translation(
        Vec2::new(w as f32, h as f32) / 8.0,
        0.0,
        Vec2::new(col as f32, row as f32) / 8.0,
    )
}

fn load_tex(images: &mut Assets<Image>, p: PathBuf) -> Option<Handle<Image>> {
    let t = Texture::parse(&std::fs::read(&p).ok()?).ok()?;
    Some(images.add(clamped(t.to_bevy_image())))
}

fn load(fx: &mut GunFx, images: &mut Assets<Image>, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, pcm: &mut Assets<Pcm>) {
    fx.loaded = true;
    fx.rng = 0x9e37_79b9;
    let root = assets_root();
    fx.atlas = load_tex(images, root.join("coreEff/effect/dds/core/tx0008_BM.tex"));
    fx.smoke_tex = fx.atlas.clone();
    fx.quad = meshes.add(Rectangle::new(1.0, 1.0));
    // Ricochet: material 01 table, gun impact = random set 10..14 (+ tail 50).
    // ponytail: surface material → snd_mtrNN mapping not traced; mtr01 for every surface.
    if let Some((srq, banks)) = sound::load_srq(&root, &root.join("Game/sound/se/mt_ric/snd_mtr01.srq")) {
        fx.ricochet = srq.variants(10).into_iter().map(|n| pcm.add(Pcm(sound::render(&srq, &banks, n).into()))).collect();
    }
    // Enemy bullet-flesh impact SE (`snd_em1000.UNK#0A4280D9` maps attack->defense reqs 50/62/64/66/72/75
    // in `snd_em1000_body.srq` → `snd_dmg_cmn.spc`).
    if let Some((srq, banks)) = sound::load_srq(&root, &root.join("uEm1000/sound/se/em/em1000/snd_em1000_body.srq")) {
        fx.flesh_hit = [50, 62, 64, 66]
            .into_iter()
            .map(|n| sound::render(&srq, &banks, n))
            .filter(|m| !m.is_empty())
            .map(|m| pcm.add(Pcm(m.into())))
            .collect();
        fx.head_hit = [72, 75]
            .into_iter()
            .map(|n| sound::render(&srq, &banks, n))
            .filter(|m| !m.is_empty())
            .map(|m| pcm.add(Pcm(m.into())))
            .collect();
    }
    // Enemy pain/death vocal grunts (`snd_em1000_10.srq` reqs 500..504).
    if let Some((srq, banks)) = sound::load_srq(&root, &root.join("uEm1000/sound/se/em/em1000/snd_em1000_10.srq")) {
        fx.enemy_pain = (500..=504)
            .map(|n| sound::render(&srq, &banks, n))
            .filter(|m| !m.is_empty())
            .map(|m| pcm.add(Pcm(m.into())))
            .collect();
    }
    // Casings: Game.arc sm5900 parts 0 handgun / 1 shotgun / 2 rifle (native shell types 0–2).
    let path = root.join("Game/data/chara/sm/sm5900/model/sm5900.mod");
    if let Some((d, m)) = std::fs::read(&path).ok().and_then(|d| Some((d.clone(), Model::parse(&d).ok()?))) {
        let mats = model_materials(&m, &path, 0, materials, &mut |p, n| {
            let t = Texture::parse(&std::fs::read(&p).ok()?).ok()?;
            let img = if n { t.to_bevy_normal_image() } else { t.to_bevy_image() };
            Some((images.add(img), false))
        });
        let prims = m.decode(&d).unwrap_or_default();
        fx.shells = (0..3u8)
            .map(|id| {
                let (p, _) = prims.iter().zip(&m.primitives).find(|(_, h)| h.id == id && h.in_lod0() && !h.is_shadow_shell())?;
                let mut mesh = p.to_bevy_mesh();
                mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
                mesh.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
                let mat = mats.get((p.material >> 4) as usize).or(mats.first())?.clone()?.0;
                Some((meshes.add(mesh), mat))
            })
            .collect();
    }
    info!(
        "gunfire fx: atlas {} ricochet {} flesh {} head {} pain {} shells {}",
        fx.atlas.is_some(),
        fx.ricochet.len(),
        fx.flesh_hit.len(),
        fx.head_hit.len(),
        fx.enemy_pain.len(),
        fx.shells.iter().flatten().count()
    );
}

fn shot_sound(fx: &mut GunFx, pcm: &mut Assets<Pcm>, id: u16) -> Option<Handle<Pcm>> {
    let variants = fx.shots.entry(id).or_insert_with(|| {
        let Some(w) = weapon(id) else { return vec![] };
        let dir = w.arc_dir(&assets_root()).join("sound/se/wp");
        let Some((srq, banks)) = sound::load_srq(&assets_root(), &dir.join(format!("snd_wp{id}.srq"))) else { return vec![] };
        // Native per-layer envelope: `rSoundGunTool` (snd_wpNNNN.UNK#2F4E7041), work 0.
        let work = std::env::var("SE_WORK").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        let gun = std::fs::read(dir.join(format!("snd_wp{id}.UNK#2F4E7041")))
            .map(|d| sound::gun_tool(&d).into_iter().nth(work).unwrap_or_default())
            .unwrap_or_default();
        // Native `FUN_00ccc870` -> `FUN_00ccb860(1, owner)` -> `FUN_005367d0(1, player_idx, 10)`:
        // P1 = req 1 (`1→2→3→4→5` or `1..7` for shotguns — every layer shaped by `rSoundGunTool`),
        // P2 = req 11 (+100 cents), P3 = req 21 (-100 cents), NPC = req 51. Request 0 is never
        // played by P1; render req 1 with subtle ±12-cent natural micro-variation.
        let req = if srq.get(1).is_some() { 1 } else { 0 };
        [-12, 0, 12]
            .into_iter()
            .map(|cents| sound::render_gun_pitched(&srq, &banks, req, &gun, cents))
            .filter(|m| !m.is_empty())
            .inspect(|m| info!("weapon {id}: shot SE req {req} ({:.2} s, {} gun-tool layers)", m.len() as f32 / 2.0 / sound::RATE as f32, gun.len()))
            .map(|m| pcm.add(Pcm(m.into())))
            .collect()
    });
    let n = variants.len();
    if n == 0 {
        return None;
    }
    let h = variants[0].clone();
    let i = (fx.rand() * n as f32) as usize % n;
    Some(fx.shots[&id].get(i).cloned().unwrap_or(h))
}

fn reload_sound(fx: &mut GunFx, pcm: &mut Assets<Pcm>, id: u16) -> Option<Handle<Pcm>> {
    let variants = fx.reloads.entry(id).or_insert_with(|| {
        let Some(w) = weapon(id) else { return vec![] };
        let dir = w.arc_dir(&assets_root()).join("sound/se/wp");
        let Some((srq, banks)) = sound::load_srq(&assets_root(), &dir.join(format!("snd_wp{id}.srq"))) else { return vec![] };
        [100, 101]
            .into_iter()
            .map(|no| sound::render(&srq, &banks, no))
            .filter(|m| !m.is_empty())
            .map(|m| pcm.add(Pcm(m.into())))
            .collect()
    });
    variants.first().cloned()
}

fn joint_of(pl: &Player, slot: usize, bone: u8) -> Option<Entity> {
    let a = pl.weapon_anims.get(slot)?.as_ref()?;
    a.model.bones.iter().position(|b| b.id == bone).and_then(|i| a.joints.get(i).copied())
}

fn sprite(
    commands: &mut Commands,
    fx: &GunFx,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
    uv: bevy::math::Affine2,
    additive: bool,
    s: Sprite3d,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(s.color),
        base_color_texture: fx.atlas.clone(),
        uv_transform: uv,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        alpha_mode: if additive { AlphaMode::Add } else { AlphaMode::Blend },
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(fx.quad.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(pos).with_scale(Vec3::new(s.size.0, s.size.1, 1.0)),
        bevy::pbr::NotShadowCaster,
        s,
    ));
}

#[allow(clippy::too_many_arguments)]
fn fire_fx(
    mut commands: Commands,
    mut fx: ResMut<GunFx>,
    players: Query<(&Player, &GlobalTransform)>,
    globals: Query<&GlobalTransform, Without<Player>>,
    joint_tfs: Query<&Transform, (Without<Player>, Without<Enemy>, Without<BreakableBox>)>,
    mut cams: Query<(&GlobalTransform, &mut FollowCam), Without<Player>>,
    mut enemies: Query<(Entity, &mut Transform, &mut Enemy), Without<Player>>,
    mut boxes: Query<(Entity, &Transform, &mut BreakableBox), (Without<Player>, Without<Enemy>)>,
    (mut round, mut sound_q, mut feedback): (
        Option<ResMut<Round>>,
        ResMut<audio::SoundEventQueue>,
        ResMut<CombatFeedback>,
    ),
    col: Res<Collision>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pcm: ResMut<Assets<Pcm>>,
    mut frame: Local<u32>,
    time: Res<Time>,
) {
    *frame += 1;
    let Ok((pl, root)) = players.single() else { return };
    if !fx.loaded {
        load(&mut fx, &mut images, &mut meshes, &mut materials, &mut pcm);
        fx.seen = pl.shots;
        fx.seen_melee = pl.melee_hits;
    }
    if pl.melee_hits != fx.seen_melee {
        fx.seen_melee = pl.melee_hits;
        feedback.trigger_hit(pl.melee_counter, false);
        if let Some(hit_pos) = pl.melee_hit_pos {
            let puff = cell((fx.rand() * 8.0) as u32 % 8, 4 + (fx.rand() * 4.0) as u32 % 4, 1, 1);
            let sz = if pl.melee_counter { 24.0 } else { 16.0 };
            sprite(&mut commands, &fx, &mut materials, hit_pos, puff, false, Sprite3d {
                age: 0.0, life: 0.34, size: (sz, sz), grow: 2.8, rise: 10.0, axis: None,
                color: if pl.melee_counter {
                    LinearRgba::new(0.85, 0.14, 0.06, 0.95)
                } else {
                    LinearRgba::new(0.58, 0.03, 0.03, 0.85)
                },
            });
        }
        let r1 = fx.rand();
        if !fx.flesh_hit.is_empty() {
            let h = fx.flesh_hit[(r1 * fx.flesh_hit.len() as f32) as usize % fx.flesh_hit.len()].clone();
            commands.spawn((AudioPlayer::<Pcm>(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.95))));
        }
        let r2 = fx.rand();
        if !fx.enemy_pain.is_empty() {
            let h = fx.enemy_pain[(r2 * fx.enemy_pain.len() as f32) as usize % fx.enemy_pain.len()].clone();
            commands.spawn((AudioPlayer::<Pcm>(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.85))));
        }
    }
    let slot = pl.loadout.current;
    let id = pl.loadout.weapons.get(slot).copied();
    // Reload SE on reload upper-body start.
    let reloading = pl.upper.as_ref().is_some_and(|u| u.src.1 == RELOAD_CLIP || u.src.1 == 213);
    if reloading && !fx.seen_reload {
        if let Some(h) = id.and_then(|wid| reload_sound(&mut fx, &mut pcm, wid)) {
            commands.spawn((AudioPlayer::<Pcm>(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.75))));
        }
    }
    fx.seen_reload = reloading;
    let angle = fx.sway_angle;
    let dt = time.delta_secs();
    let sway = [0, 1].map(|i| {
        let r = [fx.rand(), fx.rand()];
        let mut o = fx.sway[i];
        let v = o.tick(dt, angle.to_radians(), r);
        fx.sway[i] = o;
        v
    });

    // Shell ejection once the weapon motion reaches the table frame (`FUN_00e49a90`).
    if let Some((eslot, frame)) = fx.eject {
        let reached = match &pl.wp_motion {
            Some((s, _, cursor)) => *s != eslot || *cursor >= frame,
            None => true,
        };
        if reached {
            fx.eject = None;
            let shell = id.and_then(shell_for).and_then(|(t, _)| fx.shells.get(t as usize).cloned().flatten());
            let port = joint_of(pl, eslot, 102).and_then(|e| globals.get(e).ok());
            if let (Some((mesh, mat)), Some(port)) = (shell, port) {
                let rot = root.rotation();
                let j = Vec3::new(fx.jitter(), fx.jitter(), fx.jitter()) * SHELL_VEL_JITTER;
                let tau = std::f32::consts::TAU;
                let spin = Vec3::new(0.0, tau + fx.jitter() * tau, tau + fx.jitter() * tau);
                let (_, prot, ppos) = port.to_scale_rotation_translation();
                commands.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(mat),
                    Transform::from_translation(ppos).with_rotation(prot),
                    Shell { vel: rot * (SHELL_VEL + j), spin, age: 0.0, rest: false },
                ));
            }
        }
    }

    if pl.shots == fx.seen {
        return;
    }
    fx.seen = pl.shots;
    let Some(id) = id else { return };

    // Shot SE.
    if let Some(h) = shot_sound(&mut fx, &mut pcm, id) {
        commands.spawn((AudioPlayer::<Pcm>(h), PlaybackSettings::DESPAWN));
    }
    if let Some((_, frame)) = shell_for(id) {
        fx.eject = Some((slot, frame));
    }

    if std::env::var("FIRE_TRACE").is_ok() {
        let now = time.elapsed_secs();
        let iv = fx.last_shot.map_or(0.0, |t| now - t);
        fx.last_shot = Some(now);
        info!("gunfire: shot #{} weapon {id} interval {iv:.2}s ({:.2}/s)", fx.seen, if iv > 0.0 { 1.0 / iv } else { 0.0 });
    }
    let Ok((cam_tf, mut cam)) = cams.single_mut() else { return };
    if let Some((add, hold)) = shot_heat(id) {
        let r = fx.rand();
        let (mut heat, mut held) = (cam.heat, cam.heat_hold);
        cam.kick += heat_shot(&mut heat, &mut held, add, hold, r);
        (cam.heat, cam.heat_hold) = (heat, held);
    }
    // Aim sway: native writes it into the muzzle matrix, so only the bullet direction moves.
    // Each shot re-randomizes the oscillators (`FUN_00a55210`).
    let a = sway_angle(id);
    let mut sway = sway;
    if a > 0.0 {
        fx.sway_angle = a;
        for i in 0..2 {
            let r = [fx.rand(), fx.rand(), fx.rand(), fx.rand()];
            let mut o = fx.sway[i];
            o.start(a.to_radians(), r);
            sway[i] = o.tick(0.0, a.to_radians(), [0.0; 2]);
            fx.sway[i] = o;
        }
    }
    let cam_fwd = cam_tf.rotation() * (Quat::from_rotation_y(sway[0]) * Quat::from_rotation_x(sway[1]) * Vec3::NEG_Z);
    let cam_pos = cam_tf.translation();
    // Quick-Shot auto-aim (`FUN_00ac0340`): aim ray directly at the locked-on enemy torso.
    let (shot_origin, shot_fwd) = if let Some(target) = pl.quick_shot_target {
        let origin = root.translation() + Vec3::Y * 135.0;
        let dir = (target - origin).normalize_or_zero();
        if dir.length_squared() > 0.5 {
            (origin, dir)
        } else {
            (cam_pos, cam_fwd)
        }
    } else {
        (cam_pos, cam_fwd)
    };

    // Muzzle flash at joint 101 along the bore (joint −X).
    let muzzle = joint_of(pl, slot, 101).and_then(|e| globals.get(e).ok());
    let (mpos, bore) = match muzzle {
        Some(g) => (g.translation(), -(g.rotation() * Vec3::X)),
        None => (root.translation() + Vec3::Y * 150.0, cam_fwd),
    };
    if std::env::var("FIRE_TRACE").is_ok() {
        info!("gunfire: frame {} weapon {id} muzzle {mpos:.1?} bore {bore:.2?} cam fwd {cam_fwd:.2?} dot {:.2}", *frame, bore.dot(cam_fwd));
    }
    let r = fx.rand();
    let burst = if r < 0.5 { cell(0, 2, 1, 1) } else { cell(1, 3, 1, 1) };
    sprite(&mut commands, &fx, &mut materials, mpos + bore * 4.0, burst, true, Sprite3d {
        age: 0.0, life: 0.05, size: (14.0, 14.0), grow: 1.2, rise: 0.0, axis: None, color: LinearRgba::rgb(2.2, 1.8, 1.2),
    });
    let plume = if fx.rand() < 0.5 { cell(2, 2, 1, 2) } else { cell(4, 2, 1, 2) };
    sprite(&mut commands, &fx, &mut materials, mpos + bore * 14.0, plume, true, Sprite3d {
        age: 0.0, life: 0.05, size: (12.0, 26.0), grow: 1.3, rise: 0.0, axis: Some(-bore), color: LinearRgba::rgb(3.0, 2.2, 1.4),
    });
    let puff = cell((fx.rand() * 8.0) as u32 % 8, 4 + (fx.rand() * 4.0) as u32 % 4, 1, 1);
    sprite(&mut commands, &fx, &mut materials, mpos + bore * 6.0, puff, false, Sprite3d {
        age: 0.0, life: 0.8, size: (10.0, 10.0), grow: 4.0, rise: 25.0, axis: None, color: LinearRgba::new(0.55, 0.55, 0.55, 0.35),
    });
    commands.spawn((
        PointLight { color: Color::srgb(1.0, 0.75, 0.45), intensity: 4.0e6, range: 600.0, shadows_enabled: false, ..default() },
        Transform::from_translation(mpos + bore * 10.0),
        FlashLight(0.06),
    ));

    // Bullet ballistics from native `rAttackParam` (`wpNNNN.UNK#6E45FABB`).
    let spec = weapon_spec(id);
    let cam_right = cam_tf.rotation() * Vec3::X;
    let cam_up = cam_tf.rotation() * Vec3::Y;

    // Aggregate per-enemy damage across pellets (shotguns hit with up to 7 pellets).
    let mut hits: std::collections::HashMap<Entity, (f32, HitZone, Vec3, f32, bool)> =
        std::collections::HashMap::new();
    let mut first_stage_hit: Option<(Vec3, Vec3)> = None;

    // Native `uWpShotGun::shoot` (`FUN_00cd7af0`) spread pattern `DAT_0177b4b0` / `DAT_0177b474`.
    const SHOTGUN_PATTERN: [(f32, f32); 7] = [
        (0.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.7, 0.7),
        (-0.7, -0.7),
    ];

    for pellet in 0..spec.pellets {
        let dir = if pellet == 0 || spec.spread_deg <= 0.0 {
            shot_fwd
        } else {
            let (px, py) = SHOTGUN_PATTERN[(pellet as usize) % SHOTGUN_PATTERN.len()];
            let scale = spec.spread_deg.to_radians().tan();
            (shot_fwd + (cam_right * px + cam_up * py) * scale).normalize_or_zero()
        };
        let to = shot_origin + dir * RANGE;
        let stage_hit = col.0.ray_flags_masked(
            shot_origin.to_array(),
            to.to_array(),
            re6_archive::collision::BULLET_FILTER,
        );
        let stage_t = stage_hit.map_or(f32::INFINITY, |(t, _, _)| t * RANGE);

        // Check breakable wooden crates (`cSetInfoSmWoodBox`) along the shot ray.
        let mut best_box: Option<(f32, Entity, Vec3, u32)> = None;
        for (be, btf, bx) in &boxes {
            if bx.hp <= 0.0 {
                continue;
            }
            let center = btf.translation + Vec3::Y * 45.0;
            if let Some(t) = ray_sphere(shot_origin, dir, center, 52.0) {
                if t <= RANGE && t < stage_t && best_box.is_none_or(|(bt, _, _, _)| t < bt) {
                    best_box = Some((t, be, btf.translation, bx.drop_seed));
                }
            }
        }

        let mut best: Option<(f32, Entity, HitZone, Vec3)> = None;
        for (e, tf, enemy) in &enemies {
            if enemy.health <= 0.0 || enemy.action == EnemyAction::Death { continue }
            let scale = tf.scale.x.max(tf.scale.z);
            let joint_pos = |idx: usize, fallback_y: f32| {
                enemy
                    .joints
                    .get(idx)
                    .and_then(|&j| globals.get(j).ok())
                    .map(|g| g.translation())
                    .unwrap_or_else(|| tf.translation + Vec3::Y * fallback_y * tf.scale.y)
            };
            // Full bone-anchored hitbox coverage on `em1000.mod` (no stomach/hip/arm dead zones):
            // bone 4 = neck base (+9 cm Y = head center), bone 3 = upper chest, bone 0 = pelvis,
            // bones 7/13 = L/R upper arms, bones 19/23 = L/R thighs, bones 20/24 = L/R shins.
            let head_pos = joint_pos(4, 162.0) + Vec3::Y * (9.0 * tf.scale.y);
            let upper_torso = joint_pos(3, 145.0);
            let lower_torso = joint_pos(0, 108.0);
            let r_arm = joint_pos(7, 142.0);
            let l_arm = joint_pos(13, 142.0);
            let r_thigh = joint_pos(19, 88.0);
            let l_thigh = joint_pos(23, 88.0);
            let r_shin = joint_pos(20, 46.0);
            let l_shin = joint_pos(24, 46.0);

            let zones = [
                (HitZone::Head, head_pos, 16.0 * scale),
                (HitZone::Torso, upper_torso, 23.0 * scale),
                (HitZone::Torso, lower_torso, 23.0 * scale),
                (HitZone::Torso, r_arm, 13.0 * scale),
                (HitZone::Torso, l_arm, 13.0 * scale),
                (HitZone::Legs, r_thigh, 16.0 * scale),
                (HitZone::Legs, l_thigh, 16.0 * scale),
                (HitZone::Legs, r_shin, 14.0 * scale),
                (HitZone::Legs, l_shin, 14.0 * scale),
            ];
            let mut enemy_hit: Option<(f32, HitZone)> = None;
            for (zone, center, radius) in zones {
                if let Some(t) = ray_sphere(shot_origin, dir, center, radius) {
                    if t <= RANGE && t < stage_t {
                        // Prefer Head if a headshot is within 12 cm depth of a torso graze.
                        let better = match enemy_hit {
                            None => true,
                            Some((bt, HitZone::Head)) => zone == HitZone::Head && t < bt,
                            Some((bt, _)) => (zone == HitZone::Head && t < bt + 12.0) || t < bt,
                        };
                        if better {
                            enemy_hit = Some((t, zone));
                        }
                    }
                }
            }
            if let Some((t, zone)) = enemy_hit {
                if best.is_none_or(|(bt, _, _, _)| t < bt) {
                    best = Some((t, e, zone, shot_origin + dir * t));
                }
            }
        }
        if let Some((t, e, zone, hit_pos)) = best {
            let close_blow = spec.blow_damage > 0.0 && t <= spec.blow_range;
            let raw = if close_blow { spec.blow_damage } else { spec.damage };
            let mult = match zone {
                HitZone::Head => 2.0,
                HitZone::Torso => 1.0,
                HitZone::Legs => 0.85,
            };
            let entry = hits.entry(e).or_insert((0.0, zone, hit_pos, t, close_blow));
            entry.0 += raw * mult;
            if zone == HitZone::Head {
                entry.1 = HitZone::Head;
                entry.2 = hit_pos;
            }
            entry.4 |= close_blow;
        } else if let Some((bt, be, bpos, seed)) = best_box {
            if let Ok((_, _, mut bx)) = boxes.get_mut(be) {
                bx.hp = 0.0;
            }
            let drop_name = match seed % 4 {
                0 => "ammo_box",
                1 => "herb_green",
                2 => "hand_grenade",
                _ => "flash_grenade",
            };
            commands.spawn((
                Transform::from_translation(bpos + Vec3::Y * 25.0),
                Visibility::default(),
                Pickup { kind: MercenariesPickupKind::Item, seconds: 0.0, name: drop_name.into() },
            ));
            let puff = cell((fx.rand() * 8.0) as u32 % 8, (fx.rand() * 4.0) as u32 % 4, 1, 1);
            sprite(&mut commands, &fx, &mut materials, shot_origin + dir * bt, puff, false, Sprite3d {
                age: 0.0, life: 0.35, size: (22.0, 22.0), grow: 2.5, rise: 14.0, axis: None,
                color: LinearRgba::new(0.68, 0.52, 0.32, 0.85),
            });
            sound_q.0.push(audio::SoundEvent::WoodBoxSmash { pos: bpos });
            commands.entity(be).despawn();
            info!("gunfire smashed wood box -> dropped {drop_name}");
        } else if let Some((t, n, _)) = stage_hit {
            let hit = shot_origin + (to - shot_origin) * t;
            let n = Vec3::from_array(n).normalize_or_zero();
            if first_stage_hit.is_none() {
                first_stage_hit = Some((hit, n));
            }
        }
    }

    // Grenade launcher (`1080`) explosive AoE blast at impact point.
    if spec.splash_radius > 0.0 {
        let blast_pos = hits
            .values()
            .next()
            .map(|v| v.2)
            .or_else(|| first_stage_hit.map(|(p, _)| p))
            .unwrap_or(cam_pos + cam_fwd * 1200.0);
        sprite(&mut commands, &fx, &mut materials, blast_pos + Vec3::Y * 25.0, cell(0, 2, 1, 1), true, Sprite3d {
            age: 0.0, life: 0.22, size: (110.0, 110.0), grow: 2.2, rise: 30.0, axis: None,
            color: LinearRgba::rgb(3.5, 1.4, 0.35),
        });
        sound_q.0.push(audio::SoundEvent::GrenadeBlast {
            kind: re6_archive::equipment::UtilityKind::HandGrenade,
            pos: blast_pos,
        });
        commands.spawn((
            PointLight { color: Color::srgb(1.0, 0.55, 0.15), intensity: 1.4e7, range: 1200.0, shadows_enabled: false, ..default() },
            Transform::from_translation(blast_pos + Vec3::Y * 40.0),
            FlashLight(0.18),
        ));
        for (e, tf, enemy) in &enemies {
            if enemy.health <= 0.0 { continue }
            let d = tf.translation.distance(blast_pos);
            if d <= spec.splash_radius {
                let falloff = (1.0 - 0.5 * (d / spec.splash_radius)).clamp(0.4, 1.0);
                let entry = hits.entry(e).or_insert((0.0, HitZone::Torso, tf.translation + Vec3::Y * 100.0, d, true));
                entry.0 = entry.0.max(spec.damage * falloff);
                entry.4 = true;
            }
        }
    }

    let mut played_hit_se = false;
    let mut played_pain_se = false;
    for (e, (dmg, zone, hit, dist, force_blow)) in hits {
        let headshot = zone == HitZone::Head;
        let legshot = zone == HitZone::Legs;
        let poise_dmg = if legshot { dmg * 1.5 } else { dmg };
        let (dead, score, bonus_type, hp, max_hp, was_guarded) = match enemies.get_mut(e) {
            Ok((_, mut tf, mut enemy)) => {
                let pose: Vec<Transform> = enemy
                    .joints
                    .iter()
                    .filter_map(|&j| joint_tfs.get(j).ok().copied())
                    .collect();
                let enemy_fwd = tf.rotation * Vec3::Z;
                let shot_xz = Vec3::new(cam_fwd.x, 0.0, cam_fwd.z).normalize_or_zero();
                let from_back = enemy_fwd.dot(shot_xz) > 0.0;
                // Native `cEm1000ActAtkOneHandGuard` (`BH6.exe 0x6a6680`): guarding blade J'avo
                // deflect frontal non-headshot/non-legshot gunfire (`×0.35` dmg, no stagger).
                let guarded = enemy.action == EnemyAction::Guard && !headshot && !legshot && !from_back && !force_blow;
                let eff_dmg = if guarded { dmg * 0.35 } else { dmg };
                enemy.health = (enemy.health - eff_dmg).max(0.0);
                let dead = enemy.health <= 0.0;
                // Physical knockback along horizontal shot direction.
                let push_cm = if guarded { 4.0 } else if force_blow { spec.knockback_cm.max(30.0) } else { spec.knockback_cm };
                if push_cm > 0.0 {
                    let push = Vec3::new(cam_fwd.x, 0.0, cam_fwd.z).normalize_or_zero() * push_cm;
                    let delta = wall_slide_delta(&col.0, tf.translation, push, 30.0);
                    tf.translation.x += delta.x;
                    tf.translation.z += delta.z;
                }
                if dead {
                    enemy.set_action(EnemyAction::Death, 0.08, &pose);
                    enemy.corpse_t = 0.0;
                } else if guarded {
                    let local = tf.rotation.inverse() * shot_xz.normalize_or(Vec3::NEG_Z);
                    enemy.hit_flinch = 0.8;
                    enemy.hit_flinch_dir = Vec2::new(local.x, local.z).normalize_or(Vec2::new(0.0, -1.0));
                } else if force_blow {
                    let _ = enemy.ai.on_hit(poise_dmg, headshot);
                    enemy.set_action(if from_back { EnemyAction::KnockdownBack } else { EnemyAction::Knockdown }, 0.08, &pose);
                } else if let Some(knockdown) = enemy.ai.on_hit(poise_dmg, headshot) {
                    // Native directional hit reactions (`BH6.exe 0x6b1010` DmgHead, `0x6b1680`
                    // DmgBody, `0x6b29f0` DmgLegL, `0x6b2cd0` DmgLegR): shots from behind
                    // (`enemy_fwd.dot(cam_fwd) > 0`) play back staggers (`g00` 16 / 32), and
                    // legshots pick left/right knee-buckle (`g00` 22 / 24).
                    let enemy_right = tf.rotation * Vec3::X;
                    let next = if knockdown {
                        if from_back { EnemyAction::KnockdownBack } else { EnemyAction::Knockdown }
                    } else if headshot && enemy.ai.poise_damage >= enemy.ai.archetype.knockdown_poise() * 0.45 {
                        // High-poise headshot drops J'avo to one knee (`cEm1000ActDmgKneeDownFaceUp`,
                        // clip 76), opening them up for a Coup-de-Grâce melee finisher!
                        EnemyAction::DmgKneeDown
                    } else if headshot {
                        if from_back { EnemyAction::DmgHeadBack } else { EnemyAction::DmgHead }
                    } else if legshot {
                        let hit_rel = hit - tf.translation;
                        if enemy_right.dot(hit_rel) < 0.0 {
                            EnemyAction::DmgLegL
                        } else {
                            EnemyAction::DmgLegR
                        }
                    } else if from_back {
                        EnemyAction::DmgBodyBack
                    } else {
                        EnemyAction::DmgBody
                    };
                    enemy.set_action(next, 0.08, &pose);
                } else {
                    // Super-armor bullet hit: non-interrupting directional chest recoil so
                    // Heavy/armored J'avo still visibly react to every bullet impact.
                    let shot_xz = Vec3::new(cam_fwd.x, 0.0, cam_fwd.z).normalize_or(Vec3::NEG_Z);
                    let local = tf.rotation.inverse() * shot_xz;
                    enemy.hit_flinch = 1.0;
                    enemy.hit_flinch_dir = Vec2::new(local.x, local.z).normalize_or(Vec2::new(0.0, -1.0));
                }
                (dead, enemy.base_score, enemy.bonus_type, enemy.health, enemy.max_health, guarded)
            }
            Err(_) => (false, 0, 0, 0.0, 0.0, false),
        };
        let puff = cell((fx.rand() * 8.0) as u32 % 8, 4 + (fx.rand() * 4.0) as u32 % 4, 1, 1);
        let blood_sz = if headshot || dead { 18.0 } else { 12.0 };
        sprite(&mut commands, &fx, &mut materials, hit, puff, false, Sprite3d {
            age: 0.0, life: if was_guarded { 0.14 } else { 0.35 },
            size: if was_guarded { (24.0, 24.0) } else { (blood_sz, blood_sz) },
            grow: if was_guarded { 1.4 } else { 2.6 }, rise: 8.0, axis: None,
            color: if was_guarded {
                LinearRgba::rgb(2.6, 2.1, 1.4)
            } else if dead || headshot {
                LinearRgba::new(0.65, 0.02, 0.02, 0.92)
            } else {
                LinearRgba::new(0.45, 0.03, 0.03, 0.65)
            },
        });
        let vol = (900.0 / dist.max(150.0)).clamp(0.25, 1.0);
        if !played_hit_se {
            let r = fx.rand();
            let bank = if was_guarded && !fx.ricochet.is_empty() {
                &fx.ricochet
            } else if (headshot || dead) && !fx.head_hit.is_empty() {
                &fx.head_hit
            } else {
                &fx.flesh_hit
            };
            if !bank.is_empty() {
                let i = (r * bank.len() as f32) as usize % bank.len();
                commands.spawn((AudioPlayer::<Pcm>(bank[i].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol * 0.9))));
                played_hit_se = true;
            }
        }
        if !was_guarded && !played_pain_se && (dead || headshot || force_blow) && !fx.enemy_pain.is_empty() {
            let i = (fx.rand() * fx.enemy_pain.len() as f32) as usize % fx.enemy_pain.len();
            commands.spawn((AudioPlayer::<Pcm>(fx.enemy_pain[i].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol * 0.75))));
            played_pain_se = true;
        }
        feedback.trigger_hit(headshot || dead, was_guarded);
        if dead {
            if let Some(r) = round.as_mut() {
                r.0.kill_scored(score, bonus_type);
                info!("enemy killed ({zone:?}): weapon {id} dmg {dmg:.0} hp {hp:.0}/{max_hp:.0} score {} kills {} combo {}",
                    r.0.score, r.0.kills, r.0.combo);
            }
        } else {
            info!("enemy hit ({zone:?}): weapon {id} dmg {dmg:.0} hp {hp:.0}/{max_hp:.0}");
        }
    }

    if let Some((hit, n)) = first_stage_hit {
        let p = hit + n * 2.0;
        let c = (fx.rand() * 3.0) as u32 % 3;
        sprite(&mut commands, &fx, &mut materials, p, cell(c, 0, 1, 1), true, Sprite3d {
            age: 0.0, life: 0.12, size: (30.0, 30.0), grow: 1.4, rise: 0.0, axis: None, color: LinearRgba::rgb(2.5, 2.0, 1.5),
        });
        let puff = cell((fx.rand() * 8.0) as u32 % 8, 4 + (fx.rand() * 4.0) as u32 % 4, 1, 1);
        sprite(&mut commands, &fx, &mut materials, p + n * 3.0, puff, false, Sprite3d {
            age: 0.0, life: 0.7, size: (14.0, 14.0), grow: 3.0, rise: 10.0, axis: None, color: LinearRgba::new(0.5, 0.47, 0.42, 0.5),
        });
        if !fx.ricochet.is_empty() {
            let i = (fx.rand() * fx.ricochet.len() as f32) as usize % fx.ricochet.len();
            let v = (800.0 / (hit - cam_pos).length().max(1.0)).clamp(0.1, 1.0);
            commands.spawn((AudioPlayer::<Pcm>(fx.ricochet[i].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v))));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HitZone {
    Head,
    Torso,
    Legs,
}

/// Native weapon ballistics extracted from `wpNNNN.UNK#6E45FABB` (`rAttackParam`).
#[derive(Clone, Copy, Debug)]
struct WeaponSpec {
    damage: f32,
    blow_damage: f32,
    blow_range: f32,
    pellets: u8,
    spread_deg: f32,
    knockback_cm: f32,
    splash_radius: f32,
}

fn weapon_spec(id: u16) -> WeaponSpec {
    match id {
        1010 => WeaponSpec { damage: 150.0, blow_damage: 0.0, blow_range: 0.0, pellets: 1, spread_deg: 0.0, knockback_cm: 6.0, splash_radius: 0.0 },
        1011 => WeaponSpec { damage: 160.0, blow_damage: 0.0, blow_range: 0.0, pellets: 1, spread_deg: 0.0, knockback_cm: 6.0, splash_radius: 0.0 },
        1012 => WeaponSpec { damage: 120.0, blow_damage: 0.0, blow_range: 0.0, pellets: 1, spread_deg: 0.0, knockback_cm: 5.0, splash_radius: 0.0 },
        1020 => WeaponSpec { damage: 140.0, blow_damage: 180.0, blow_range: 250.0, pellets: 7, spread_deg: 3.2, knockback_cm: 35.0, splash_radius: 0.0 },
        1021 => WeaponSpec { damage: 150.0, blow_damage: 170.0, blow_range: 250.0, pellets: 7, spread_deg: 3.2, knockback_cm: 35.0, splash_radius: 0.0 },
        1022 => WeaponSpec { damage: 120.0, blow_damage: 170.0, blow_range: 250.0, pellets: 7, spread_deg: 3.6, knockback_cm: 40.0, splash_radius: 0.0 },
        1030 => WeaponSpec { damage: 1200.0, blow_damage: 1200.0, blow_range: 2500.0, pellets: 1, spread_deg: 0.0, knockback_cm: 40.0, splash_radius: 0.0 },
        1031 => WeaponSpec { damage: 1600.0, blow_damage: 1600.0, blow_range: 2500.0, pellets: 1, spread_deg: 0.0, knockback_cm: 45.0, splash_radius: 0.0 },
        1080 => WeaponSpec { damage: 800.0, blow_damage: 800.0, blow_range: 320.0, pellets: 1, spread_deg: 0.0, knockback_cm: 50.0, splash_radius: 320.0 },
        _ => WeaponSpec { damage: 150.0, blow_damage: 0.0, blow_range: 0.0, pellets: 1, spread_deg: 0.0, knockback_cm: 6.0, splash_radius: 0.0 },
    }
}

fn ray_sphere(o: Vec3, d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let oc = o - c;
    let b = oc.dot(d);
    let cc = oc.dot(oc) - r * r;
    let disc = b * b - cc;
    if disc < 0.0 { return None }
    let s = disc.sqrt();
    let t0 = -b - s;
    let t1 = -b + s;
    if t0 > 0.0 { Some(t0) } else if t1 > 0.0 { Some(t1) } else { None }
}

fn tick_fx(
    mut commands: Commands,
    time: Res<Time>,
    col: Res<Collision>,
    cams: Query<&GlobalTransform, With<FollowCam>>,
    mut sprites: Query<(Entity, &mut Sprite3d, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
    mut lights: Query<(Entity, &mut FlashLight, &mut PointLight)>,
    mut shells: Query<(Entity, &mut Shell, &mut Transform), Without<Sprite3d>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let cam = cams.single().ok().map(|g| (g.translation(), g.rotation()));
    for (e, mut s, mut tf, mat) in &mut sprites {
        s.age += dt;
        if s.age >= s.life {
            commands.entity(e).despawn();
            continue;
        }
        let k = s.age / s.life;
        let scale = 1.0 + (s.grow - 1.0) * k;
        tf.scale = Vec3::new(s.size.0 * scale, s.size.1 * scale, 1.0);
        tf.translation.y += s.rise * dt;
        if let Some((cpos, crot)) = cam {
            tf.rotation = match s.axis {
                // Bore-aligned: quad +Y along the flame axis, face turned toward the camera.
                Some(axis) => {
                    let to_cam = (cpos - tf.translation).normalize_or_zero();
                    let z = (to_cam - axis * to_cam.dot(axis)).normalize_or(Vec3::Z);
                    Quat::from_mat3(&Mat3::from_cols(axis.cross(z), axis, z))
                }
                None => crot,
            };
        }
        if let Some(m) = materials.get_mut(&mat.0) {
            let fade = 1.0 - k;
            let c = s.color;
            m.base_color = Color::LinearRgba(if m.alpha_mode == AlphaMode::Add {
                LinearRgba::rgb(c.red * fade, c.green * fade, c.blue * fade)
            } else {
                LinearRgba::new(c.red, c.green, c.blue, c.alpha * fade)
            });
        }
    }
    for (e, mut f, mut l) in &mut lights {
        f.0 -= dt;
        l.intensity *= 0.5;
        if f.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
    for (e, mut s, mut tf) in &mut shells {
        s.age += dt;
        if s.age > 8.0 {
            commands.entity(e).despawn();
            continue;
        }
        if s.rest {
            continue;
        }
        s.vel.y -= GRAVITY * dt;
        let from = tf.translation;
        let to = from + s.vel * dt;
        // Bounce off stage collision (restitution 0.3, friction 0.6); rest when slow on a floor.
        // ponytail: native shell physics (uCartridge) not traced; tuned by eye.
        match col.0.ray_flags_masked(
            from.to_array(),
            to.to_array(),
            re6_archive::collision::BULLET_FILTER,
        ) {
            Some((t, n, _)) => {
                let n = Vec3::from_array(n).normalize_or(Vec3::Y);
                tf.translation = from + (to - from) * t + n * 0.5;
                let vn = n * s.vel.dot(n);
                s.vel = (s.vel - vn) * 0.6 - vn * 0.3;
                s.spin *= 0.5;
                if n.y > 0.7 && s.vel.length() < 40.0 {
                    s.rest = true;
                }
            }
            None => tf.translation = to,
        }
        let sp = s.spin * dt;
        tf.rotation = tf.rotation * Quat::from_euler(EulerRot::XYZ, sp.x, sp.y, sp.z);
    }
}

#[cfg(test)]
mod sway_tests {
    use super::*;

    #[test]
    fn sway_stays_inside_the_native_angle() {
        let a = 1.1f32.to_radians();
        let mut o = Osc::default();
        o.start(a, [0.3, 0.9, 0.5, 0.1]);
        let mut seen = 0.0f32;
        for i in 0..6000 {
            let r = [(i as f32 * 0.37).fract(), (i as f32 * 0.61).fract()];
            seen = seen.max(o.tick(1.0 / 60.0, a, r).abs());
        }
        assert!(seen > 0.1 * a && seen <= a + 1e-6, "{seen}");
        assert_eq!(Osc::default().tick(0.1, a, [0.5; 2]), 0.0);
    }

    #[test]
    fn weapon_spec_matches_native_attack_params() {
        assert_eq!(weapon_spec(1011).damage, 160.0);
        assert_eq!(weapon_spec(1012).damage, 120.0);
        let hydra = weapon_spec(1022);
        assert_eq!(hydra.pellets, 7);
        assert_eq!(hydra.blow_damage, 170.0);
        assert!(weapon_spec(1080).splash_radius >= 300.0);
    }

    #[test]
    fn damage_quadrant_maps_all_four_camera_directions() {
        let fwd = Vec2::new(0.0, -1.0);
        let right = Vec2::new(1.0, 0.0);
        let p = Vec3::ZERO;
        assert_eq!(damage_quadrant(fwd, right, p, Vec3::new(0.0, 0.0, -200.0)), 0, "front");
        assert_eq!(damage_quadrant(fwd, right, p, Vec3::new(200.0, 0.0, 0.0)), 1, "right");
        assert_eq!(damage_quadrant(fwd, right, p, Vec3::new(0.0, 0.0, 200.0)), 2, "behind");
        assert_eq!(damage_quadrant(fwd, right, p, Vec3::new(-200.0, 0.0, 0.0)), 3, "left");
    }
}
