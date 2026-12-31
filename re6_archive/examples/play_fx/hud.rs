//! Native Resident Evil 6 3D in-game HUD (`uIdLife00` + `uIdArmSelector00`) and D-pad cross-selector.
//!
//! Renders the actual unpacked `Gadget00..03` native `.mod` meshes (`vital_00.mod`, `itslot_00.mod`)
//! and `_BM_NOMIP.tex` atlases (`agent00`/`bsaa`/`jake`/`neo`, `itemicon`, `etcicon`) on a dedicated
//! overlay `Camera3d` (`RenderLayers::layer(1)`, `order: 1`, `ClearColorConfig::None`), driven by
//! the exact `BH6.exe` transform tables, UV-shift formulas, and state machine:
//! - `uIdLife00` (`0x009b25e0`, `0x009b16b0`, `0x009b2030`, `0x009b18e0`, `0x009b1c30`, `0x009b1e90`):
//!   - Root 3D placement `[0x0175ac00]` = `(140, -121, -310)`, rot `[0x0175ac40]` = `(-1.1519, -1.0996, 0.6632)`
//!   - 6 health blocks (`pitch = 12.8`, UV x-shift `(1 - fill) * 0.0625`)
//!   - 6 stamina segments (`pitch = 9.7`, UV x-shift `(1 - fill) * 0.041016`)
//!   - Equipped weapon icon (`itemicon_BM_NOMIP` 10x10 grid)
//!   - Loaded + reserve ammo digits (`agent00_BM_NOMIP` 36/1024 UV step)
//!   - Herb tablets count + RB prompt (`tablets`, healed via RB / `H` key)
//! - `uIdArmSelector00` (`0x0096d140`, `0x0096cf00`, `0x0096d330`, `0x0096d930`, `0x0096e020`, `0x00970200`):
//!   - Root 3D placement `[0x01767d40]` = `(-18, 27, -265)`, rot `[0x01767d80]` = `(-0.2443, -0.3142, 0.0349)`
//!   - Horizontal arm (axis 0, D-pad Left/Right): player weapons (`pl.loadout.weapons`), `X` pitch `23.5`
//!   - Vertical arm (axis 1, D-pad Up/Down): sub-weapons & recovery (Hand/Flash/Incendiary Grenades, First Aid Spray), `Y` pitch `23.5`
//!   - `scroll` decays at `5.0/s` (`0x0150dbac`), axis cross-fade at `4.0/s` (`0x0151285c`), Z pushback `-2.0` (`0x0151870c`),
//!     hold `1.0 s`, fade-out `9.0/s` (`0x01515584`), selected scale `1.3`, `y += 6.0`, white↔orange (`0xffff7d00`) pulse.
//! - Native UI SE decoded from `Gadget00/sound/se/sys/id/snd_id_gj00.srq`.
use super::*;
use bevy::audio::Volume;
use bevy::math::Affine2;
use bevy::render::view::RenderLayers;
use re6_archive::model::DecodedPrimitive;
use re6_archive::mrl::Material as MrlMaterial;
use re6_archive::sound;
use std::collections::HashMap;
use std::sync::Arc;

const HUD_LAYER: usize = 1;

// Exact BH6.exe constants (`0x0159b0c8`, `0x015998a4`, `0x0159b0b8`, `0x0159b0bc`, `0x015987c0`).
const HP_BLOCK_PITCH: f32 = 12.8;
const HP_BLOCK_UV_SPAN: f32 = 0.0625; // 64 / 1024
const STAM_SEG_PITCH: f32 = 9.7;
const STAM_SEG_UV_SPAN: f32 = 0.041016; // 42 / 1024
const DIGIT_UV_STEP: f32 = 36.0 / 1024.0; // 0.03515625
const ARM_SLOT_PITCH: f32 = 23.5; // 0x015a71ac / 0x015a71d0
const ARM_SCROLL_SPEED: f32 = 5.0; // 0x0150dbac
const ARM_AXIS_SPEED: f32 = 4.0; // 0x0151285c
const ARM_FADE_SPEED: f32 = 9.0; // 0x01515584
const ARM_HOLD_SECS: f32 = 1.0; // 0x0096d35a
const ARM_Z_PUSHBACK: f32 = -2.0; // 0x0151870c

/// Vertical arm sub-weapon / recovery item (`uIdArmSelector00` slots 8..12).
#[derive(Clone, Copy)]
pub struct VerticalItem {
    pub kind: re6_archive::equipment::UtilityKind,
    #[allow(dead_code)]
    pub name: &'static str,
    pub icon_cell: u16,
    pub count: u8,
    pub is_spray: bool,
}

/// Request emitted by `weapon_input` when the player throws a grenade/bomb (`G` or vertical fire).
#[derive(Clone, Copy, Debug)]
pub struct PendingUtilityThrow {
    pub kind: re6_archive::equipment::UtilityKind,
}

/// Native RE6 HUD state (replaces the provisional 2D `WeaponHud`).
#[derive(Resource)]
pub struct NativeHudState {
    pub active_axis: u8, // 0 = horizontal weapons, 1 = vertical sub-weapons/items
    pub scroll: f32,     // -1.0..+1.0 decaying toward 0 at ARM_SCROLL_SPEED
    pub axis_blend: f32, // 0.0 = horizontal front, 1.0 = vertical front
    pub hold_timer: f32, // counts down from ARM_HOLD_SECS
    pub alpha: f32,      // 0.0..1.0 fading out at ARM_FADE_SPEED when hold_timer == 0
    pub swaps: u32,
    pub vertical_idx: usize,
    pub vertical_items: Vec<VerticalItem>,
    pub tablets: u8,
    pub last_cam_pos: Option<Vec3>,
    pub sway_offset: Vec3,
    pub pending_se: Option<UiSeKind>,
    pub pending_throw: Option<PendingUtilityThrow>,
}

#[derive(Clone, Copy)]
pub enum UiSeKind {
    Cursor,
    AxisSwitch,
    Heal,
    Error,
}

impl NativeHudState {
    /// Add `delta` charges of a vertical-arm utility item (`HandGrenade`, `FlashGrenade`,
    /// `IncendiaryGrenade`, `RemoteBomb`, or `FirstAidSpray`), creating the slot if absent.
    pub fn add_utility(&mut self, kind: re6_archive::equipment::UtilityKind, delta: u8) {
        if delta == 0 {
            return;
        }
        if let Some(item) = self.vertical_items.iter_mut().find(|v| v.kind == kind) {
            item.count = item.count.saturating_add(delta).min(99);
            return;
        }
        self.vertical_items.push(VerticalItem {
            kind,
            name: kind.name(),
            icon_cell: kind.icon_cell(),
            count: delta.min(99),
            is_spray: kind == re6_archive::equipment::UtilityKind::FirstAidSpray,
        });
    }
}

impl Default for NativeHudState {
    fn default() -> Self {
        use re6_archive::equipment::{mercenaries_kit, UtilityKind};
        let char_idx = std::env::var("CHAR_ID")
            .or_else(|_| std::env::var("START"))
            .ok()
            .and_then(|v| v.parse::<u8>().ok())
            .unwrap_or(0)
            .min(7);
        let kit = mercenaries_kit(char_idx, 0);
        let tablets = std::env::var("TABLETS")
            .ok()
            .and_then(|v| v.parse::<u8>().ok())
            .unwrap_or(kit.tablets);
        // Native `0x1797450` utilities, overridable via `UTILITIES=hand:3,flash:2,incendiary:2,remote:2,spray:1`.
        let mut vertical_items: Vec<VerticalItem> = if let Ok(spec) = std::env::var("UTILITIES") {
            spec.split(',')
                .filter_map(|tok| {
                    let (k, n) = tok.trim().split_once(':')?;
                    let count = n.trim().parse::<u8>().ok()?;
                    let kind = match k.trim().to_ascii_lowercase().as_str() {
                        "hand" | "grenade" => UtilityKind::HandGrenade,
                        "flash" => UtilityKind::FlashGrenade,
                        "incendiary" | "fire" => UtilityKind::IncendiaryGrenade,
                        "remote" | "bomb" => UtilityKind::RemoteBomb,
                        "spray" | "fas" => UtilityKind::FirstAidSpray,
                        _ => return None,
                    };
                    Some(VerticalItem {
                        kind,
                        name: kind.name(),
                        icon_cell: kind.icon_cell(),
                        count,
                        is_spray: kind == UtilityKind::FirstAidSpray,
                    })
                })
                .collect()
        } else {
            kit.utilities
                .iter()
                .map(|&(kind, count)| VerticalItem {
                    kind,
                    name: kind.name(),
                    icon_cell: kind.icon_cell(),
                    count,
                    is_spray: kind == UtilityKind::FirstAidSpray,
                })
                .collect()
        };
        // Keep standard utility slots present in the vertical cross (0-count slots remain visible
        // when empty or ready for pickups, matching RE6's 4-slot vertical arm).
        if vertical_items.is_empty() {
            for kind in [
                UtilityKind::HandGrenade,
                UtilityKind::FlashGrenade,
                UtilityKind::IncendiaryGrenade,
                UtilityKind::FirstAidSpray,
            ] {
                vertical_items.push(VerticalItem {
                    kind,
                    name: kind.name(),
                    icon_cell: kind.icon_cell(),
                    count: 0,
                    is_spray: kind == UtilityKind::FirstAidSpray,
                });
            }
        }
        Self {
            active_axis: 0,
            scroll: 0.0,
            axis_blend: 0.0,
            hold_timer: 0.0,
            alpha: 0.0,
            swaps: 0,
            vertical_idx: 0,
            vertical_items,
            tablets,
            last_cam_pos: None,
            sway_offset: Vec3::ZERO,
            pending_se: None,
            pending_throw: None,
        }
    }
}

impl NativeHudState {
    pub fn trigger_scroll(&mut self, axis: u8, dir: f32) {
        let switched = self.active_axis != axis;
        self.active_axis = axis;
        self.scroll = if switched { 0.0 } else { dir.clamp(-1.0, 1.0) };
        self.hold_timer = ARM_HOLD_SECS;
        self.alpha = 1.0;
        self.swaps = self.swaps.saturating_add(1);
        self.pending_se = Some(if switched { UiSeKind::AxisSwitch } else { UiSeKind::Cursor });
    }
}

#[derive(Resource, Default)]
struct HudAudio {
    cursor: Option<Handle<gunfire::Pcm>>,
    axis: Option<Handle<gunfire::Pcm>>,
    heal: Option<Handle<gunfire::Pcm>>,
    error: Option<Handle<gunfire::Pcm>>,
}

#[derive(Component)]
struct HudLifeRoot;
#[derive(Component)]
struct HudLifeHpBlock(usize);
#[derive(Component)]
struct HudLifeStamSeg(usize);
#[derive(Component)]
struct HudLifeWeaponIcon;
#[derive(Component)]
struct HudLifeBulletCap;
#[derive(Component)]
struct HudLifeBulletFill;
#[derive(Component)]
struct HudLifeReserveDigit(usize); // 0 = ones, 1 = tens, 2 = hundreds (reserve)
#[derive(Component)]
struct HudLifeTabletDigit(usize); // 0 = ones, 1 = tens

#[derive(Component)]
struct HudArmRoot;
#[derive(Component)]
struct HudArmHorizRail;
#[derive(Component)]
struct HudArmVertRail;
#[derive(Component)]
struct HudArmCenterFrame;
#[derive(Component)]
struct HudArmWeaponSlot(usize);
#[derive(Component)]
struct HudArmWeaponDigit {
    slot: usize,
    place: usize,
}
#[derive(Component)]
struct HudArmItemSlot(usize);
#[derive(Component)]
struct HudArmItemDigit {
    slot: usize,
    place: usize,
}

#[derive(Resource)]
struct HudAccent(Color);

pub fn plugin(app: &mut App) {
    app.init_resource::<NativeHudState>()
        .init_resource::<HudAudio>()
        .add_systems(OnEnter(Screen::InGame), spawn_native_hud.after(setup))
        .add_systems(
            Update,
            (tick_hud_state, update_life_hud, update_arm_hud, play_hud_audio)
                .chain()
                .after(weapon_input)
                .run_if(in_state(Screen::InGame)),
        );
}

fn load_tex_image(path: &Path, images: &mut Assets<Image>) -> Option<Handle<Image>> {
    let bytes = std::fs::read(path).ok()?;
    let tex = Texture::parse(&bytes).ok()?;
    let mut img = tex.to_bevy_image();
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    Some(images.add(img))
}

struct HudModPrims {
    prims: HashMap<u8, (DecodedPrimitive, String)>,
}

/// Load a HUD `.mod` and resolve each primitive's exact diffuse texture stem from its companion
/// `.mrl` by material ID hash (matching MT Framework's `model.material_ids[p.material] == mrl.id`).
fn load_hud_mod(mod_path: &Path, mrl_path: &Path) -> HudModPrims {
    let mut prims = HashMap::new();
    let Ok(mod_bytes) = std::fs::read(mod_path) else {
        return HudModPrims { prims };
    };
    let Ok(model) = Model::parse(&mod_bytes) else {
        return HudModPrims { prims };
    };
    let Ok(decoded) = model.decode(&mod_bytes) else {
        return HudModPrims { prims };
    };
    let mrl_tex_by_id: HashMap<u32, String> = std::fs::read(mrl_path)
        .ok()
        .and_then(|b| MrlMaterial::parse(&b).ok())
        .map(|mrl| {
            mrl.materials
                .iter()
                .filter_map(|mat| {
                    let tex_name = mat
                        .commands
                        .iter()
                        .filter(|c| c.tag() == 0xc3)
                        .find_map(|c| {
                            let w0 = u32::from_le_bytes(c.payload[0..4].try_into().ok()?) as usize;
                            w0.checked_sub(1)
                                .and_then(|idx| mrl.textures.get(idx))
                                .map(|t| t.basename().to_ascii_lowercase())
                        })?;
                    Some((mat.id_hash, tex_name))
                })
                .collect()
        })
        .unwrap_or_default();

    for (p, m) in decoded.into_iter().zip(&model.primitives) {
        let mat_id = model.material_ids.get(p.material as usize).copied().unwrap_or(0);
        let tex_stem = mrl_tex_by_id
            .get(&mat_id)
            .cloned()
            .unwrap_or_else(|| "agent00_bm_nomip".to_string());
        prims.entry(m.id).or_insert((p, tex_stem));
    }
    HudModPrims { prims }
}

fn hud_material(
    materials: &mut Assets<StandardMaterial>,
    tex: Option<Handle<Image>>,
    color: Color,
    uv_offset: Vec2,
) -> Handle<StandardMaterial> {
    hud_material_mode(materials, tex, color, uv_offset, AlphaMode::Blend)
}

fn hud_material_mode(
    materials: &mut Assets<StandardMaterial>,
    tex: Option<Handle<Image>>,
    color: Color,
    uv_offset: Vec2,
    alpha_mode: AlphaMode,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        base_color_texture: tex,
        unlit: true,
        alpha_mode,
        cull_mode: None,
        uv_transform: Affine2::from_translation(uv_offset),
        ..default()
    })
}

/// Build a simple centered quad in HUD-local units with exact UV rectangle `[u0..u1, v0..v1]`.
fn make_quad_mesh(w: f32, h: f32, u0: f32, v0: f32, u1: f32, v1: f32) -> Mesh {
    let hw = w * 0.5;
    let hh = h * 0.5;
    let mut mesh = Mesh::new(
        bevy::render::mesh::PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-hw, -hh, 0.0],
            [hw, -hh, 0.0],
            [hw, hh, 0.0],
            [-hw, hh, 0.0],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[u0, v1], [u1, v1], [u1, v0], [u0, v0]],
    );
    mesh.insert_indices(bevy::render::mesh::Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    mesh
}

/// Compute UV translation for a 10x10 `itemicon_BM_NOMIP` cell, given a primitive's base UV min.
fn item_cell_uv(cell: u16) -> Vec2 {
    let col = (cell % 10) as f32;
    let row = (cell / 10) as f32;
    Vec2::new(col * 0.1, row * 0.1)
}

/// Compute UV offset for a digit (`0..=9` -> glyph `1..=10`, `None` -> blank glyph `0`) in `agent00_BM_NOMIP`.
fn digit_uv_offset(digit: Option<u8>) -> Vec2 {
    let glyph = match digit {
        Some(d) => (d.min(9) + 1) as f32,
        None => 0.0,
    };
    Vec2::new(glyph * DIGIT_UV_STEP, 0.0)
}

/// Exact `BH6.exe 0x9af9b0` bullet-strip `(u_step_per_round, v_row)` in `etcicon_BM_NOMIP.tex`
/// (`512×512`, rows spaced every `25/512`). `prim 57`/`58` start at `u=[0.5034, 1.0]` (empty right
/// half), so shifting `u` by `count * u_step` (negative) reveals exactly `count` bullets/shells.
fn bullet_strip_uv(weapon_id: Option<u16>) -> (f32, f32) {
    match weapon_id {
        Some(1020..=1029) => (-32.0 / 512.0, 125.0 / 512.0), // Shotgun / Hydra shells (row 5)
        Some(1030..=1039) => (-12.0 / 512.0, 50.0 / 512.0),  // Assault rifle rounds (row 2)
        Some(1040..=1049) => (-25.0 / 512.0, 225.0 / 512.0), // Sniper rifle rounds (row 9)
        Some(1050..=1059) => (-43.0 / 512.0, 250.0 / 512.0), // Grenade launcher shells (row 10)
        Some(1060..=1069) => (-37.0 / 512.0, 150.0 / 512.0), // Magnum rounds (row 6)
        Some(1070..=1079) => (-7.0 / 512.0, 25.0 / 512.0),   // SMG / machine pistol (row 1)
        _ => (-14.0 / 512.0, 0.0),                           // 9mm handgun (Picador / Wing Shooter, row 0)
    }
}

/// Character slot -> `(GadgetNN dir, suffix, emblem atlas stem, accent color)`.
/// Matches `BH6.exe 0x0054f9f0`: 0/1 Leon/Helena (`Gadget00`), 2/3 Chris/Piers (`Gadget01`),
/// 4/5 Jake/Sherry (`Gadget02`), 6/7 Ada (`Gadget03`).
fn gadget_variant(char_idx: usize) -> (&'static str, &'static str, &'static str, Color) {
    match char_idx {
        2 | 3 => ("Gadget01", "01", "bsaa_BM_NOMIP.tex", Color::srgb(0.42, 0.96, 0.52)),
        4 | 5 => ("Gadget02", "02", "jake_BM_NOMIP.tex", Color::srgb(1.0, 0.78, 0.30)),
        6 | 7 => ("Gadget03", "03", "neo_BM_NOMIP.tex", Color::srgb(1.0, 0.36, 0.44)),
        _ => ("Gadget00", "00", "agent00_BM_NOMIP.tex", Color::srgb(0.58, 0.86, 1.0)),
    }
}

fn spawn_native_hud(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut pcm: ResMut<Assets<gunfire::Pcm>>,
    mut hud_audio: ResMut<HudAudio>,
    players: Query<&Player>,
) {
    let root = assets_root();
    let char_idx = std::env::var("CHAR_ID")
        .or_else(|_| std::env::var("START"))
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let (gadget_dir, suffix, atlas_name, accent) = gadget_variant(char_idx);
    commands.insert_resource(HudAccent(accent));

    // Load native UI sound effects directly from Gadget00's `snd_id_gj00.spc` & `snd_id_cmn.spc`.
    let gj00_se_dir = root.join("Gadget00/Gadget00/sound/se/sys/id");
    let mut decode_spc_wave = |spc_file: &str, wave_idx: usize| -> Option<Handle<gunfire::Pcm>> {
        let bytes = std::fs::read(gj00_se_dir.join(spc_file)).ok()?;
        let spc = sound::Spc::parse(&bytes)?;
        let wave = spc.waves.get(wave_idx)?;
        let mono = wave.decode();
        if mono.is_empty() {
            return None;
        }
        let src_rate = wave.rate.max(8000) as f64;
        let dst_rate = sound::RATE as f64;
        let dst_len = ((mono.len() as f64) * dst_rate / src_rate).round().max(1.0) as usize;
        let mut stereo = Vec::with_capacity(dst_len * 2);
        for i in 0..dst_len {
            let pos = (i as f64) * src_rate / dst_rate;
            let idx = (pos as usize).min(mono.len() - 1);
            let next = (idx + 1).min(mono.len() - 1);
            let frac = (pos - idx as f64) as f32;
            let s = ((mono[idx] as f32) * (1.0 - frac) + (mono[next] as f32) * frac)
                .clamp(-32768.0, 32767.0) as i16;
            stereo.push(s);
            stereo.push(s);
        }
        Some(pcm.add(gunfire::Pcm(Arc::from(stereo))))
    };
    hud_audio.cursor = decode_spc_wave("snd_id_gj00.spc", 0).or_else(|| decode_spc_wave("snd_id_cmn.spc", 0));
    hud_audio.axis = decode_spc_wave("snd_id_gj00.spc", 1).or_else(|| decode_spc_wave("snd_id_cmn.spc", 1));
    hud_audio.heal = decode_spc_wave("snd_id_gj00.spc", 2).or_else(|| decode_spc_wave("snd_id_cmn.spc", 2));
    hud_audio.error = decode_spc_wave("snd_id_gj00.spc", 3).or_else(|| decode_spc_wave("snd_id_cmn.spc", 3));
    info!(
        "HUD SE: loaded snd_id_gj00.spc (cursor={}, axis={}, heal={}, error={})",
        hud_audio.cursor.is_some(),
        hud_audio.axis.is_some(),
        hud_audio.heal.is_some(),
        hud_audio.error.is_some()
    );

    // Load per-campaign native HUD meshes (`vital_0N.mod`, `itslot_0N.mod`) and atlases,
    // falling back to `Gadget00` if a campaign mesh isn't unpacked.
    let g0_cockpit = root.join("Gadget00/Gadget00/data/id/cockpit");
    let gv_cockpit = root.join(format!("{gadget_dir}/{gadget_dir}/data/id/cockpit"));
    let tex_agent = load_tex_image(&gv_cockpit.join(atlas_name), &mut images)
        .or_else(|| load_tex_image(&g0_cockpit.join("agent00_BM_NOMIP.tex"), &mut images));
    let tex_items = load_tex_image(&gv_cockpit.join("itemicon_BM_NOMIP.tex"), &mut images)
        .or_else(|| load_tex_image(&g0_cockpit.join("itemicon_BM_NOMIP.tex"), &mut images))
        .or_else(|| load_tex_image(&root.join("Game/data/id/cockpit/itemicon_BM_NOMIP.tex"), &mut images));
    let tex_etc = load_tex_image(&gv_cockpit.join("etcicon_BM_NOMIP.tex"), &mut images)
        .or_else(|| load_tex_image(&g0_cockpit.join("etcicon_BM_NOMIP.tex"), &mut images));

    let vital_mod = {
        let m = load_hud_mod(
            &gv_cockpit.join(format!("vital_{suffix}.mod")),
            &gv_cockpit.join(format!("vital_{suffix}.mrl")),
        );
        if m.prims.is_empty() {
            load_hud_mod(&g0_cockpit.join("vital_00.mod"), &g0_cockpit.join("vital_00.mrl"))
        } else {
            m
        }
    };
    let itslot_mod = {
        let m = load_hud_mod(
            &gv_cockpit.join(format!("itslot_{suffix}.mod")),
            &gv_cockpit.join(format!("itslot_{suffix}.mrl")),
        );
        if m.prims.is_empty() {
            load_hud_mod(&g0_cockpit.join("itslot_00.mod"), &g0_cockpit.join("itslot_00.mrl"))
        } else {
            m
        }
    };

    let resolve_tex = |stem: &str| -> Option<Handle<Image>> {
        if stem.contains("itemicon") {
            tex_items.clone()
        } else if stem.contains("etcicon") {
            tex_etc.clone()
        } else {
            tex_agent.clone()
        }
    };

    // Dedicated overlay 3D HUD camera (RenderLayers::layer(1), order 1, HDR to share target with
    // main camera, transparent clear, no tonemapping so HUD stays crisp, IsDefaultUiCamera so Bevy
    // 2D UI renders once on top instead of twice).
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1,
            hdr: true,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        IsDefaultUiCamera,
        Projection::Perspective(PerspectiveProjection {
            fov: 45.0_f32.to_radians(),
            near: 1.0,
            far: 2000.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 0.0, 0.0).looking_at(Vec3::NEG_Z, Vec3::Y),
        RenderLayers::layer(HUD_LAYER),
    ));

    // Helper: spawn a primitive from a decoded `.mod` with its MRL-resolved native texture and
    // explicit blend mode (`AlphaMode::Blend` for dark glass/solid icons, `AlphaMode::Add` for
    // holographic cyan/emerald/amber/crimson glow, grid, and bezel lines).
    let spawn_prim_mode = |parent: &mut ChildSpawnerCommands,
                           hmod: &HudModPrims,
                           id: u8,
                           color: Color,
                           tf: Transform,
                           alpha_mode: AlphaMode,
                           meshes: &mut Assets<Mesh>,
                           materials: &mut Assets<StandardMaterial>|
     -> Option<Entity> {
        let (p, tex_stem) = hmod.prims.get(&id)?;
        let mut m = p.to_bevy_mesh();
        // HUD `.mod` meshes have 0 bones; strip joint attributes so Bevy binds the unskinned PBR pipeline.
        m.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
        m.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
        let mesh = meshes.add(m);
        let tex = resolve_tex(tex_stem);
        let mat = hud_material_mode(materials, tex, color, Vec2::ZERO, alpha_mode);
        Some(
            parent
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(mat),
                    tf,
                    RenderLayers::layer(HUD_LAYER),
                ))
                .id(),
        )
    };
    let spawn_prim = |parent: &mut ChildSpawnerCommands,
                      hmod: &HudModPrims,
                      id: u8,
                      color: Color,
                      tf: Transform,
                      meshes: &mut Assets<Mesh>,
                      materials: &mut Assets<StandardMaterial>|
     -> Option<Entity> {
        spawn_prim_mode(parent, hmod, id, color, tf, AlphaMode::Blend, meshes, materials)
    };

    // =========================================================================
    // 1. uIdLife00 (Bottom-right 3D angled Agent/BSAA/Jake/Neo HUD)
    // =========================================================================
    // Native single-player placement from BH6.exe `0x0175ac00` / `0x0175ac40` adapted to Bevy's
    // 45° vertical FOV so the angled glass smartphone anchors cleanly to the bottom-right corner
    // with its lower bezel bleeding off-screen just like retail RE6.
    let life_pos = Vec3::new(150.0, -112.0, -305.0);
    let life_rot = Quat::from_euler(EulerRot::YXZ, -0.40, 0.16, 0.06);

    commands
        .spawn((
            HudLifeRoot,
            Transform::from_translation(life_pos).with_rotation(life_rot),
            Visibility::Visible,
            RenderLayers::layer(HUD_LAYER),
        ))
        .with_children(|life| {
            // 1a. Dark translucent glass chassis & backing (`AlphaMode::Blend`, z = -2..-19.9).
            for &(id, tint) in &[
                (0u8, Color::srgba(0.03, 0.07, 0.12, 0.72)), // outer dark glass shell
                (1u8, Color::srgba(0.02, 0.05, 0.09, 0.76)), // recessed inner glass plane
                (4u8, Color::srgba(0.05, 0.12, 0.19, 0.56)), // tinted screen plate
                (9u8, Color::srgba(0.01, 0.03, 0.06, 0.58)), // deep parallax shadow backing
                (67u8, Color::srgba(0.02, 0.06, 0.10, 0.52)), // bullet strip dark backing
            ] {
                spawn_prim_mode(
                    life,
                    &vital_mod,
                    id,
                    tint,
                    Transform::IDENTITY,
                    AlphaMode::Blend,
                    &mut meshes,
                    &mut materials,
                );
            }

            // 1b. Additive holographic glow, grid, bezel trim, scanlines, and icon frames
            // (`AlphaMode::Add`) — gives RE6's crisp luminous smartphone hologram aesthetic.
            for &(id, tint) in &[
                (2u8, accent.with_alpha(0.75)),              // outer glowing bezel rim
                (3u8, accent.with_alpha(0.95)),              // corner LED / status accent
                (5u8, accent.with_alpha(0.42)),              // holographic screen grid lines
                (6u8, Color::srgba(0.55, 0.85, 1.0, 0.28)),  // inner glass sheen / scanlines
                (7u8, accent.with_alpha(0.80)),              // top smartphone status bar (signal/battery)
                (15u8, accent.with_alpha(0.28)),             // health bar horizontal glow halo
                (16u8, accent.with_alpha(0.40)),             // health bar rail accent line
                (17u8, accent.with_alpha(0.18)),             // deep parallax glow pad behind HP/stamina
                (18u8, accent.with_alpha(0.22)),             // deep parallax glow strip
                (36u8, accent.with_alpha(0.72)),             // Herb Tablet glowing hexagonal frame
                (43u8, accent.with_alpha(0.32)),             // stamina rail glow accent
                (61u8, accent.with_alpha(0.45)),             // weapon icon inner highlight
                (69u8, accent.with_alpha(0.82)),             // weapon icon glowing hexagonal frame
                (71u8, accent.with_alpha(0.40)),             // RB badge subtle glow halo
                (90u8, accent.with_alpha(0.26)),             // upper-right holographic corner accent
            ] {
                spawn_prim_mode(
                    life,
                    &vital_mod,
                    id,
                    tint,
                    Transform::IDENTITY,
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                );
            }

            // 1c. Authored fire-mode / ammo-type badge (`prim 76`, `etcicon_BM_NOMIP.tex`,
            // `x=[-48.3,-34.8], y=[20.1,33.2]`) directly below the bullet strip.
            spawn_prim_mode(
                life,
                &vital_mod,
                76,
                accent.with_alpha(0.88),
                Transform::from_xyz(0.0, 0.0, 0.25),
                AlphaMode::Blend,
                &mut meshes,
                &mut materials,
            );
            // Parallax back-layer glow pads behind digits & RB badge (`prim 35`, `65`, `80`, z=-11.2).
            for &(id, tint) in &[
                (35u8, Color::srgba(0.20, 0.85, 0.45, 0.22)),
                (65u8, accent.with_alpha(0.22)),
                (80u8, accent.with_alpha(0.20)),
            ] {
                spawn_prim_mode(
                    life,
                    &vital_mod,
                    id,
                    tint,
                    Transform::IDENTITY,
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                );
            }

            // 6 Health blocks (`0x009b2030`: prim 10 fill + prim 11 crisp border frame, x = i * 12.8).
            // Shrink prim 10 slightly around its own AABB center (0.86x X, 0.90x Y) so adjacent
            // blocks keep clean retail separator gaps without shifting block 0's local origin.
            let hp_fill_mesh = vital_mod.prims.get(&10).map(|(p, stem)| {
                let mut m = p.to_bevy_mesh();
                m.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
                m.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
                if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(pos)) =
                    m.attribute_mut(Mesh::ATTRIBUTE_POSITION)
                {
                    let (mut min_x, mut max_x, mut min_y, mut max_y) =
                        (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
                    for v in pos.iter() {
                        min_x = min_x.min(v[0]);
                        max_x = max_x.max(v[0]);
                        min_y = min_y.min(v[1]);
                        max_y = max_y.max(v[1]);
                    }
                    let (cx, cy) = ((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
                    for v in pos.iter_mut() {
                        v[0] = cx + (v[0] - cx) * 0.86;
                        v[1] = cy + (v[1] - cy) * 0.90;
                    }
                }
                (meshes.add(m), resolve_tex(stem))
            });
            for i in 0..6 {
                let x = i as f32 * HP_BLOCK_PITCH;
                if let Some((ref mesh_h, ref tex_h)) = hp_fill_mesh {
                    let mat = hud_material(
                        &mut materials,
                        tex_h.clone(),
                        Color::srgba(0.28, 0.95, 0.58, 0.96),
                        Vec2::ZERO,
                    );
                    life.spawn((
                        HudLifeHpBlock(i),
                        Mesh3d(mesh_h.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(x, 0.0, 0.20),
                        RenderLayers::layer(HUD_LAYER),
                    ));
                }
                spawn_prim_mode(
                    life,
                    &vital_mod,
                    22,
                    Color::srgba(0.15, 0.95, 0.45, 0.22),
                    Transform::from_xyz(x, 0.0, 0.0),
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                );
                spawn_prim_mode(
                    life,
                    &vital_mod,
                    11,
                    Color::srgba(0.82, 0.96, 1.0, 0.78),
                    Transform::from_xyz(x, 0.0, 0.35),
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                );
            }

            // 6 Stamina segments (`0x009b18e0`: prim 42 outline + prim 40 fill, x = i * 9.7).
            for i in 0..6 {
                let x = i as f32 * STAM_SEG_PITCH;
                spawn_prim(
                    life,
                    &vital_mod,
                    42,
                    Color::srgba(0.60, 0.70, 0.80, 0.48),
                    Transform::from_xyz(x, 0.0, 0.0),
                    &mut meshes,
                    &mut materials,
                );
                if let Some(e) = spawn_prim(
                    life,
                    &vital_mod,
                    40,
                    Color::srgba(0.98, 0.82, 0.28, 0.95),
                    Transform::from_xyz(x, 0.0, 0.25),
                    &mut meshes,
                    &mut materials,
                ) {
                    life.commands().entity(e).insert(HudLifeStamSeg(i));
                }
            }

            // Authored curved weapon icon (`vital_0N.mod` prim 74, `itemicon_BM_NOMIP.tex`,
            // authored at `x=[29.8, 49.6], y=[27.8, 47.6]`).
            if let Some(e) = spawn_prim(
                life,
                &vital_mod,
                74,
                Color::WHITE,
                Transform::from_xyz(0.0, 0.0, 0.35),
                &mut meshes,
                &mut materials,
            ) {
                life.commands().entity(e).insert(HudLifeWeaponIcon);
            }

            // Authored bullet-strip ammo bar (`0x009b2330`: prim 58 empty magazine silhouettes +
            // prim 57 loaded rounds, `etcicon_BM_NOMIP.tex`, `x=[-48.1, 24.0], y=[34.4, 41.8]`).
            if let Some(e) = spawn_prim(
                life,
                &vital_mod,
                58,
                Color::srgba(0.45, 0.65, 0.80, 0.42),
                Transform::from_xyz(0.0, 0.0, 0.20),
                &mut meshes,
                &mut materials,
            ) {
                life.commands().entity(e).insert(HudLifeBulletCap);
            }
            if let Some(e) = spawn_prim(
                life,
                &vital_mod,
                57,
                Color::srgba(1.0, 0.96, 0.82, 0.98),
                Transform::from_xyz(0.0, 0.0, 0.45),
                &mut meshes,
                &mut materials,
            ) {
                life.commands().entity(e).insert(HudLifeBulletFill);
            }

            // Authored reserve ammo 3-digit counter (`vital_0N.mod` prim 55, `agent00_BM_NOMIP`,
            // authored at `x=[42.7, 48.0], y=[21.0, 29.7]`, right-aligned under the weapon icon).
            for place in 0..3 {
                let x_off = -(place as f32) * 5.6;
                if let Some(e) = spawn_prim(
                    life,
                    &vital_mod,
                    55,
                    Color::WHITE,
                    Transform::from_xyz(x_off, 0.0, 0.50),
                    &mut meshes,
                    &mut materials,
                ) {
                    life.commands().entity(e).insert(HudLifeReserveDigit(place));
                }
            }

            // Authored Herb Tablet leaf (`prim 31`), `RB` prompt badge (`prim 70` + `71` glow),
            // and 2-digit tablet counter (`prim 30`, `x=[39.9, 45.0], y=[56.9, 64.9]`).
            spawn_prim(
                life,
                &vital_mod,
                31,
                Color::srgba(0.55, 0.98, 0.68, 0.96),
                Transform::from_xyz(0.0, 0.0, 0.35),
                &mut meshes,
                &mut materials,
            );
            spawn_prim(
                life,
                &vital_mod,
                70,
                Color::WHITE,
                Transform::from_xyz(0.0, 0.0, 0.45),
                &mut meshes,
                &mut materials,
            );
            for place in 0..2 {
                let x_off = -(place as f32) * 5.2;
                if let Some(e) = spawn_prim(
                    life,
                    &vital_mod,
                    30,
                    Color::srgba(0.45, 0.98, 0.62, 0.98),
                    Transform::from_xyz(x_off, 0.0, 0.50),
                    &mut meshes,
                    &mut materials,
                ) {
                    life.commands().entity(e).insert(HudLifeTabletDigit(place));
                }
            }
        });

    // =========================================================================
    // 2. uIdArmSelector00 (Floating 3D Cross-Style Weapon & Item Selector)
    // =========================================================================
    // Native single-player placement from BH6.exe `0x01767d40` / `0x01767d80`:
    // pos = (-18, 27, -265), rot = (-0.2443, -0.3142, 0.0349).
    let arm_pos = Vec3::new(-18.0, 18.0, -275.0);
    let arm_rot = Quat::from_euler(EulerRot::YXZ, -0.22, -0.14, 0.03);
    let weapon_count = players
        .single()
        .map(|p| p.loadout.weapons.len())
        .unwrap_or(3)
        .max(1);

    // Pre-build authored slot icon (`itslot_0N.mod` prim 1) & digit (`prim 2`) meshes
    // with fallback to flat quads only if a campaign mesh lacks them.
    let slot_icon_mesh = itslot_mod
        .prims
        .get(&1)
        .map(|(p, _)| {
            let mut m = p.to_bevy_mesh();
            m.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
            m.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
            meshes.add(m)
        })
        .unwrap_or_else(|| meshes.add(make_quad_mesh(20.0, 20.0, 0.0, 0.0, 0.1, 0.1)));
    let slot_digit_mesh = itslot_mod
        .prims
        .get(&2)
        .map(|(p, _)| {
            let mut m = p.to_bevy_mesh();
            m.remove_attribute(Mesh::ATTRIBUTE_JOINT_INDEX);
            m.remove_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT);
            meshes.add(m)
        })
        .unwrap_or_else(|| meshes.add(make_quad_mesh(5.2, 8.2, 0.0, 0.0, DIGIT_UV_STEP, 0.21)));

    commands
        .spawn((
            HudArmRoot,
            Transform::from_translation(arm_pos).with_rotation(arm_rot),
            Visibility::Hidden,
            RenderLayers::layer(HUD_LAYER),
        ))
        .with_children(|arm| {
            // Horizontal cross rails from `itslot_0N.mod` (prims 21..24 -> `agent00_BM_NOMIP`, additive).
            for id in [21u8, 22, 23, 24] {
                if let Some(e) = spawn_prim_mode(
                    arm,
                    &itslot_mod,
                    id,
                    accent.with_alpha(0.88),
                    Transform::IDENTITY,
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                ) {
                    arm.commands().entity(e).insert(HudArmHorizRail);
                }
            }
            // Vertical cross rails (`prim 25..28`) + directional arrows (`prim 61, 62`, additive).
            for id in [25u8, 26, 27, 28, 61, 62] {
                if let Some(e) = spawn_prim_mode(
                    arm,
                    &itslot_mod,
                    id,
                    accent.with_alpha(0.85),
                    Transform::IDENTITY,
                    AlphaMode::Add,
                    &mut meshes,
                    &mut materials,
                ) {
                    arm.commands().entity(e).insert(HudArmVertRail);
                }
            }
            // Center holographic halo (`prim 30`, additive) + center glow ring (`prim 60`, additive)
            // + crisp center selection reticle (`prim 4`).
            spawn_prim_mode(
                arm,
                &itslot_mod,
                30,
                accent.with_alpha(0.22),
                Transform::from_xyz(0.0, 0.0, 0.2),
                AlphaMode::Add,
                &mut meshes,
                &mut materials,
            );
            if let Some(e) = spawn_prim_mode(
                arm,
                &itslot_mod,
                60,
                accent.with_alpha(0.38),
                Transform::from_xyz(0.0, 0.0, 0.6),
                AlphaMode::Add,
                &mut meshes,
                &mut materials,
            ) {
                arm.commands().entity(e).insert(HudArmCenterFrame);
            }
            if let Some(e) = spawn_prim_mode(
                arm,
                &itslot_mod,
                4,
                Color::srgba(1.0, 1.0, 1.0, 0.92),
                Transform::from_xyz(0.0, 0.0, 1.2).with_scale(Vec3::splat(0.92)),
                AlphaMode::Add,
                &mut meshes,
                &mut materials,
            ) {
                arm.commands().entity(e).insert(HudArmCenterFrame);
            }

            // Horizontal weapon slots (`0..weapon_count`) using authored `prim 1` + `prim 2`.
            for i in 0..weapon_count {
                let mat = hud_material(&mut materials, tex_items.clone(), Color::WHITE, Vec2::ZERO);
                arm.spawn((
                    HudArmWeaponSlot(i),
                    Mesh3d(slot_icon_mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, 0.0, 2.0),
                    RenderLayers::layer(HUD_LAYER),
                ))
                .with_children(|slot| {
                    for place in 0..3 {
                        let dmat = hud_material(&mut materials, tex_agent.clone(), Color::WHITE, Vec2::ZERO);
                        slot.spawn((
                            HudArmWeaponDigit { slot: i, place },
                            Mesh3d(slot_digit_mesh.clone()),
                            MeshMaterial3d(dmat),
                            Transform::from_xyz(4.6 - place as f32 * 4.6, -1.8, 0.5),
                            RenderLayers::layer(HUD_LAYER),
                        ));
                    }
                });
            }

            // Vertical sub-weapon / recovery item slots (`0..4`) using authored `prim 1` + `prim 2`.
            for i in 0..4 {
                let mat = hud_material(&mut materials, tex_items.clone(), Color::WHITE, Vec2::ZERO);
                arm.spawn((
                    HudArmItemSlot(i),
                    Mesh3d(slot_icon_mesh.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(0.0, 0.0, 2.0),
                    RenderLayers::layer(HUD_LAYER),
                ))
                .with_children(|slot| {
                    for place in 0..2 {
                        let dmat = hud_material(&mut materials, tex_agent.clone(), Color::WHITE, Vec2::ZERO);
                        slot.spawn((
                            HudArmItemDigit { slot: i, place },
                            Mesh3d(slot_digit_mesh.clone()),
                            MeshMaterial3d(dmat),
                            Transform::from_xyz(2.3 - place as f32 * 4.6, -1.8, 0.5),
                            RenderLayers::layer(HUD_LAYER),
                        ));
                    }
                });
            }
        });
}

/// Step native `uIdArmSelector00` timers (`0x0096cf00`, `0x0096d330`) and camera sway (`0x009afe20`).
fn tick_hud_state(
    time: Res<Time>,
    mut hud: ResMut<NativeHudState>,
    cams: Query<&GlobalTransform, (With<Camera3d>, Without<HudLifeRoot>, Without<HudArmRoot>)>,
) {
    let dt = time.delta_secs().min(0.05);

    // Decay scroll offset toward 0 at 5.0/s (`0x0150dbac`).
    if hud.scroll > 0.0 {
        hud.scroll = (hud.scroll - ARM_SCROLL_SPEED * dt).max(0.0);
    } else if hud.scroll < 0.0 {
        hud.scroll = (hud.scroll + ARM_SCROLL_SPEED * dt).min(0.0);
    }

    // Cross-fade horizontal <-> vertical active axis at 4.0/s (`0x0151285c`).
    let target_blend = hud.active_axis as f32;
    if hud.axis_blend < target_blend {
        hud.axis_blend = (hud.axis_blend + ARM_AXIS_SPEED * dt).min(target_blend);
    } else if hud.axis_blend > target_blend {
        hud.axis_blend = (hud.axis_blend - ARM_AXIS_SPEED * dt).max(target_blend);
    }

    // Hold 1.0 s (`+0x24c`), then fade out at 9.0/s (`+0x254`, `0x01515584`).
    if hud.hold_timer > 0.0 {
        hud.hold_timer = (hud.hold_timer - dt).max(0.0);
        hud.alpha = 1.0;
    } else if hud.alpha > 0.0 {
        hud.alpha = (hud.alpha - ARM_FADE_SPEED * dt).max(0.0);
    }

    // Subtle floating-hologram inertia from main world camera delta (`0x009afe20`).
    if let Some(cam_tf) = cams.iter().next() {
        let pos = cam_tf.translation();
        if let Some(prev) = hud.last_cam_pos {
            let delta = (pos - prev).clamp_length_max(12.0);
            let target = Vec3::new(-delta.x * 0.35, -delta.y * 0.35, 0.0);
            hud.sway_offset = hud.sway_offset.lerp(target, (dt * 10.0).min(1.0));
        }
        hud.last_cam_pos = Some(pos);
    }
}

fn set_digits(
    val: Option<u32>,
    place: usize,
    mat: &mut StandardMaterial,
    vis: &mut Visibility,
    color: Color,
) {
    let Some(v) = val else {
        *vis = Visibility::Hidden;
        return;
    };
    let v = v.min(999);
    let divisor = 10u32.pow(place as u32);
    if place > 0 && v < divisor {
        *vis = Visibility::Hidden;
        return;
    }
    let digit = ((v / divisor) % 10) as u8;
    mat.uv_transform = Affine2::from_translation(digit_uv_offset(Some(digit)));
    mat.base_color = color;
    *vis = Visibility::Inherited;
}

/// Update `uIdLife00` (health blocks, stamina segments, active weapon icon, bullet strip,
/// reserve ammo & tablet digits).
fn update_life_hud(
    time: Res<Time>,
    hud: Res<NativeHudState>,
    accent: Option<Res<HudAccent>>,
    players: Query<&Player>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut life_root: Query<&mut Transform, With<HudLifeRoot>>,
    hp_blocks: Query<(&HudLifeHpBlock, &MeshMaterial3d<StandardMaterial>)>,
    stam_segs: Query<(&HudLifeStamSeg, &MeshMaterial3d<StandardMaterial>)>,
    wp_icon: Query<&MeshMaterial3d<StandardMaterial>, With<HudLifeWeaponIcon>>,
    bullet_cap: Query<&MeshMaterial3d<StandardMaterial>, With<HudLifeBulletCap>>,
    bullet_fill: Query<&MeshMaterial3d<StandardMaterial>, With<HudLifeBulletFill>>,
    mut res_digits: Query<(&HudLifeReserveDigit, &MeshMaterial3d<StandardMaterial>, &mut Visibility), Without<HudLifeTabletDigit>>,
    mut tab_digits: Query<(&HudLifeTabletDigit, &MeshMaterial3d<StandardMaterial>, &mut Visibility), Without<HudLifeReserveDigit>>,
) {
    let Ok(pl) = players.single() else { return };
    let accent_col = accent.map_or(Color::srgb(0.58, 0.86, 1.0), |a| a.0);
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * std::f32::consts::TAU).sin();

    // 1. Apply camera-sway inertia to uIdLife00 root.
    if let Ok(mut tf) = life_root.single_mut() {
        tf.translation = Vec3::new(150.0, -112.0, -305.0) + hud.sway_offset;
    }

    // 2. 6 Health blocks (`pl.hp` / 150.0 = 6 blocks of 25 HP; native UV wipe `(1 - fill) * 0.0625`).
    let hp_blocks_f = (pl.hp as f32 / 150.0).clamp(0.0, 1.0) * 6.0;
    let dying = pl.bleedout_seconds > 0.0 || pl.hp <= 30;
    for (b, mat_h) in &hp_blocks {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            let fill = (hp_blocks_f - b.0 as f32).clamp(0.0, 1.0);
            mat.uv_transform = Affine2::from_translation(Vec2::new((1.0 - fill) * HP_BLOCK_UV_SPAN, 0.0));
            mat.base_color = if fill <= 0.01 {
                Color::srgba(0.15, 0.18, 0.22, 0.20)
            } else if dying {
                Color::srgba(1.0, 0.16 + 0.18 * pulse, 0.14, 0.96)
            } else {
                Color::srgba(0.26, 0.95, 0.56, 0.96)
            };
        }
    }

    // 3. 6 Stamina segments (`pl.stamina / pl.stamina_max`; native UV wipe `(1 - fill) * 0.041016`).
    let stam_f = (pl.stamina / pl.stamina_max.max(1.0)).clamp(0.0, 1.0) * 6.0;
    let exhausted = pl.status_2a08 & STATUS_EXHAUSTED != 0;
    for (s, mat_h) in &stam_segs {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            let fill = (stam_f - s.0 as f32).clamp(0.0, 1.0);
            mat.uv_transform = Affine2::from_translation(Vec2::new((1.0 - fill) * STAM_SEG_UV_SPAN, 0.0));
            mat.base_color = if fill <= 0.01 {
                Color::srgba(0.14, 0.16, 0.20, 0.22)
            } else if exhausted {
                Color::srgba(1.0, 0.22, 0.18, 0.92)
            } else {
                Color::srgba(0.98, 0.82, 0.28, 0.95)
            };
        }
    }

    // 4. Active weapon icon (`prim 74`), bullet-strip ammo bar (`prim 57`/`58`), and digits.
    let active_id = pl.loadout.active();
    let active_w = active_id.and_then(weapon);
    if let Ok(mat_h) = wp_icon.single() {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            if let Some(cell) = active_w.and_then(|w| w.icon) {
                mat.uv_transform = Affine2::from_translation(item_cell_uv(cell));
                mat.base_color = Color::WHITE;
            } else {
                mat.base_color = Color::NONE;
            }
        }
    }
    let loaded_val = loaded(pl).map(|n| n as u32);
    let reserve_val = reserve(pl).map(|n| n as u32);
    let mag_cap = active_id.and_then(fire_stats).map_or(0u32, |s| s.0 as u32);
    let (u_step, v_row) = bullet_strip_uv(active_id);
    if let Ok(mat_h) = bullet_cap.single() {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            if mag_cap > 0 {
                let cap_u = (mag_cap as f32 * u_step).clamp(-0.5, 0.0);
                mat.uv_transform = Affine2::from_translation(Vec2::new(cap_u, v_row));
                mat.base_color = if loaded_val == Some(0) {
                    Color::srgba(1.0, 0.20 + 0.18 * pulse, 0.18, 0.85)
                } else {
                    Color::srgba(0.45, 0.65, 0.80, 0.42)
                };
            } else {
                mat.base_color = Color::NONE;
            }
        }
    }
    if let Ok(mat_h) = bullet_fill.single() {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            if let Some(cur) = loaded_val.filter(|&n| n > 0 && mag_cap > 0) {
                let fill_u = (cur as f32 * u_step).clamp(-0.5, 0.0);
                mat.uv_transform = Affine2::from_translation(Vec2::new(fill_u, v_row));
                mat.base_color = Color::srgba(1.0, 0.96, 0.82, 0.98);
            } else {
                mat.base_color = Color::NONE;
            }
        }
    }
    let res_col = if loaded_val == Some(0) && reserve_val == Some(0) {
        Color::srgb(1.0, 0.22, 0.22)
    } else {
        accent_col.with_alpha(0.96)
    };
    for (d, mat_h, mut vis) in &mut res_digits {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            set_digits(reserve_val, d.0, mat, &mut vis, res_col);
        }
    }
    for (d, mat_h, mut vis) in &mut tab_digits {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            set_digits(Some(hud.tablets as u32), d.0, mat, &mut vis, Color::srgb(0.45, 0.98, 0.62));
        }
    }
}

/// Update `uIdArmSelector00` (floating 3D cross rails, horizontal weapons, vertical items & counts).
fn update_arm_hud(
    time: Res<Time>,
    hud: Res<NativeHudState>,
    accent: Option<Res<HudAccent>>,
    players: Query<&Player>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut arm_root: Query<(&mut Visibility, &mut Transform), (With<HudArmRoot>, Without<HudArmWeaponSlot>, Without<HudArmItemSlot>)>,
    horiz_rails: Query<&MeshMaterial3d<StandardMaterial>, With<HudArmHorizRail>>,
    vert_rails: Query<&MeshMaterial3d<StandardMaterial>, With<HudArmVertRail>>,
    center_frames: Query<&MeshMaterial3d<StandardMaterial>, With<HudArmCenterFrame>>,
    mut arm_weapons: Query<(&HudArmWeaponSlot, &mut Transform, &MeshMaterial3d<StandardMaterial>), (Without<HudArmRoot>, Without<HudArmItemSlot>)>,
    mut arm_items: Query<(&HudArmItemSlot, &mut Transform, &MeshMaterial3d<StandardMaterial>), (Without<HudArmRoot>, Without<HudArmWeaponSlot>)>,
    mut arm_w_digits: Query<(&HudArmWeaponDigit, &MeshMaterial3d<StandardMaterial>, &mut Visibility), (Without<HudArmRoot>, Without<HudArmItemDigit>)>,
    mut arm_i_digits: Query<(&HudArmItemDigit, &MeshMaterial3d<StandardMaterial>, &mut Visibility), (Without<HudArmRoot>, Without<HudArmWeaponDigit>)>,
) {
    let Ok(pl) = players.single() else { return };
    let accent_col = accent.map_or(Color::srgb(0.58, 0.86, 1.0), |a| a.0);
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * std::f32::consts::TAU).sin();

    // uIdArmSelector00 cross-style overlay.
    let visible = hud.alpha > 0.01;
    if let Ok((mut vis, mut tf)) = arm_root.single_mut() {
        *vis = if visible { Visibility::Visible } else { Visibility::Hidden };
        tf.translation = Vec3::new(-18.0, 18.0, -275.0) + hud.sway_offset * 0.6;
    }
    if !visible {
        return;
    }

    // Axis fade & Z pushback (`0x0096cf00`, `0x00970200`): inactive arm dims by 70% and shifts -2.0 Z.
    let h_fade = hud.axis_blend;
    let v_fade = 1.0 - hud.axis_blend;
    let h_alpha = hud.alpha * (1.0 - 0.7 * h_fade);
    let v_alpha = hud.alpha * (1.0 - 0.7 * v_fade);
    let h_z = 2.0 + ARM_Z_PUSHBACK * h_fade;
    let v_z = 2.0 + ARM_Z_PUSHBACK * v_fade;

    for mat_h in &horiz_rails {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.base_color = accent_col.with_alpha(0.75 * h_alpha);
        }
    }
    for mat_h in &vert_rails {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.base_color = accent_col.with_alpha(0.75 * v_alpha);
        }
    }
    // Selected center frame pulses white <-> orange (`0xffff7d00`, `FUN_0096d500`).
    let sel_pulse_col = Color::srgba(1.0, 1.0 - 0.51 * pulse, 1.0 - pulse, hud.alpha);
    for mat_h in &center_frames {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.base_color = sel_pulse_col;
        }
    }

    // Horizontal weapon slots centered around `pl.loadout.current`.
    let n_w = pl.loadout.weapons.len().max(1) as i32;
    let cur_w = pl.loadout.current as i32;
    let h_scroll = if hud.active_axis == 0 { hud.scroll } else { 0.0 };
    for (slot, mut tf, mat_h) in &mut arm_weapons {
        let mut rel = slot.0 as i32 - cur_w;
        if rel > n_w / 2 {
            rel -= n_w;
        } else if rel < -n_w / 2 {
            rel += n_w;
        }
        let is_sel = hud.active_axis == 0 && slot.0 == pl.loadout.current;
        // Keep center (0, 0) clear for the active axis so horizontal & vertical icons never overlap.
        let slot_offset = if hud.active_axis != 0 && rel >= 0 {
            rel as f32 + 1.0
        } else {
            rel as f32
        };
        let x = (slot_offset + h_scroll) * ARM_SLOT_PITCH;
        let lift = if is_sel { (1.0 - h_scroll.abs()) * 4.0 } else { 0.0 };
        let scale = if is_sel { 1.3 - 0.3 * h_scroll.abs() } else { 0.92 };
        tf.translation = Vec3::new(x, lift, h_z);
        tf.scale = Vec3::splat(scale);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            let cell = pl
                .loadout
                .weapons
                .get(slot.0)
                .copied()
                .and_then(weapon)
                .and_then(|w| w.icon)
                .unwrap_or(13);
            mat.uv_transform = Affine2::from_translation(item_cell_uv(cell));
            mat.base_color = if is_sel {
                sel_pulse_col.with_alpha(h_alpha)
            } else {
                Color::srgba(1.0, 1.0, 1.0, h_alpha)
            };
        }
    }
    for (d, mat_h, mut vis) in &mut arm_w_digits {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            let id = pl.loadout.weapons.get(d.slot).copied();
            let mag = id.and_then(fire_stats).and(pl.ammo.get(d.slot).copied());
            let res = id
                .and_then(ammo_item)
                .and_then(|(k, _)| pl.reserve.get(&k).copied());
            let total = mag.map(|m| (m as u32 + res.unwrap_or(0) as u32).min(999));
            set_digits(total, d.place, mat, &mut vis, Color::srgba(1.0, 1.0, 1.0, h_alpha));
        }
    }

    // Vertical sub-weapon / recovery item slots centered around `hud.vertical_idx`.
    let n_i = hud.vertical_items.len().max(1) as i32;
    let cur_i = hud.vertical_idx as i32;
    let v_scroll = if hud.active_axis == 1 { hud.scroll } else { 0.0 };
    for (slot, mut tf, mat_h) in &mut arm_items {
        let Some(item) = hud.vertical_items.get(slot.0) else {
            tf.scale = Vec3::ZERO;
            continue;
        };
        let mut rel = slot.0 as i32 - cur_i;
        if rel > n_i / 2 {
            rel -= n_i;
        } else if rel < -n_i / 2 {
            rel += n_i;
        }
        let is_sel = hud.active_axis == 1 && slot.0 == hud.vertical_idx;
        let slot_offset = if hud.active_axis != 1 && rel >= 0 {
            rel as f32 + 1.0
        } else {
            rel as f32
        };
        let y = -(slot_offset + v_scroll) * ARM_SLOT_PITCH;
        let scale = if is_sel { 1.3 - 0.3 * v_scroll.abs() } else { 0.92 };
        tf.translation = Vec3::new(0.0, y, v_z);
        tf.scale = Vec3::splat(scale);
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            mat.uv_transform = Affine2::from_translation(item_cell_uv(item.icon_cell));
            let dim = if item.count == 0 { 0.35 } else { 1.0 };
            mat.base_color = if is_sel {
                sel_pulse_col.with_alpha(v_alpha * dim)
            } else {
                Color::srgba(dim, dim, dim, v_alpha)
            };
        }
    }
    for (d, mat_h, mut vis) in &mut arm_i_digits {
        if let Some(mat) = materials.get_mut(&mat_h.0) {
            let count = hud.vertical_items.get(d.slot).map(|it| it.count as u32);
            set_digits(count, d.place, mat, &mut vis, Color::srgba(1.0, 1.0, 1.0, v_alpha));
        }
    }
}

fn play_hud_audio(mut commands: Commands, mut hud: ResMut<NativeHudState>, audio: Res<HudAudio>) {
    let Some(kind) = hud.pending_se.take() else {
        return;
    };
    let handle = match kind {
        UiSeKind::Cursor => audio.cursor.clone(),
        UiSeKind::AxisSwitch => audio.axis.clone().or_else(|| audio.cursor.clone()),
        UiSeKind::Heal => audio.heal.clone().or_else(|| audio.cursor.clone()),
        UiSeKind::Error => audio.error.clone(),
    };
    if let Some(h) = handle {
        commands.spawn((
            AudioPlayer(h),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.55)),
        ));
    }
}
