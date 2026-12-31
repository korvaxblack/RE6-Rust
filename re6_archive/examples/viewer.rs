//! Minimal Bevy viewer — the first runnable launch of the RE6 model pipeline.
//!
//! Drives the whole chain end to end: read `.mod` bytes → `Model::parse` → `decode`
//! → `to_bevy_meshes` → on-screen PBR meshes, framed by the model's bounding sphere.
//!
//! Run:
//!   cargo run --example viewer --features viewer -- <path/to/model.mod> [bank ...]
//! Each bank is a loose `.lmt` or a whole `.arc` (every LMT inside is loaded straight from the
//! archive, e.g. `nativePC/arc/.../uPl00LeonUsa.arc`). `LMT_BANK=<substr>` picks the start bank.
//! With no argument it loads a bundled sample (`md001d.mod`).
//!
//! Materials resolve per primitive across every unpacked package (`re6_archive::assets`): the
//! `.mod`'s material-id table → `.mrl` material (by id hash) → its `c3` texture slots. Leon's body
//! `.mrl` lives in the costume pack (`uPlTex0000_<COSTUME>`, env `COSTUME`, default 0).
//!
//! Controls: Space play/pause · ←/→ scrub (Shift ±10) · L loop · ↑/↓ or [/] previous/next clip ·
//! R world root motion ↔ in place · B next bank (Shift+B previous).

use std::f32::consts::PI;

use bevy::prelude::*;
use bevy::image::Image;
use bevy::render::mesh::skinning::SkinnedMeshInverseBindposes;
use re6_archive::model::Model;
use re6_archive::assets::sibling_models;
use re6_archive::bevy_bridge::{apply_root_motion, build_part_rig, build_rig, pose_at, root_motion_at, ChainSim, PartJoint, PartRig};
use re6_archive::ccl::Ccl;
use re6_archive::face::FaceLayer;
use re6_archive::ctc::Ctc;
use re6_archive::lmt::{AnimBlock, Lmt};
use re6_archive::tex::Texture;
use re6_archive::scene::{clamped, model_materials, spawn_skinned, visible_meshes};

const DEFAULT_MODEL: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/coreEff/effect/mod/001d/md001d.mod");

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| DEFAULT_MODEL.to_string());
    let lmt: Vec<String> = args.collect(); // optional banks: `.lmt` files and/or `.arc` archives
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(ModelPath(path))
        .insert_resource(LmtPath(lmt))
        .add_systems(Startup, setup)
        .init_resource::<Focus>()
        .add_systems(Update, ((animate, animate_face, animate_chains, orbit).chain(), auto_shot))
        .run();
}

#[derive(Resource)]
struct ModelPath(String);

#[derive(Resource)]
struct LmtPath(Vec<String>);

/// World offset the camera orbits around (root-motion displacement, else zero).
#[derive(Resource, Default)]
struct Focus(Vec3);

/// UI header line showing the active clip.
#[derive(Component)]
struct Header;

/// Live animation state: sampled every frame to pose the joint hierarchy.
#[derive(Resource)]
struct AnimState {
    joints: Vec<Entity>,
    bind_locals: Vec<Mat4>,
    parents: Vec<Option<usize>>,
    /// Every loaded LMT bank `(name, lmt)`; `bank` is the active one.
    banks: Vec<(String, Lmt)>,
    bank: usize,
    /// `lmt.clip_starts()`: one entry per playable (layer-merged) clip.
    clips: Vec<usize>,
    /// Position in `clips` of the active clip.
    clip_pos: usize,
    block: AnimBlock,
    model: Model,
    /// true = apply the id-255 world root motion; false = play in place.
    root_motion: bool,
    fps: f32,
    conjugate: bool,
    // Playback state (interactive controls drive these instead of wall-clock).
    cursor: f32,   // current frame position
    playing: bool,
    looping: bool,
}

/// Facial animation for an attached head part ([`FaceLayer`]: head package `motsoft/*FaA.lmt`).
#[derive(Resource)]
struct FaceAnim(FaceLayer);

/// Secondary-motion (jiggle) physics, one [`Chain`] per model with a `.ctc` beside it ([`re6_archive::ctc`]):
/// head hair (`pl0003.ctc`) and body jacket hem/collar (`pl0000.ctc`). Those bones have no LMT
/// tracks; the sim adds gravity-driven swing on top of whatever pose the body/face animation
/// produced. Disable with `PHYS=0`.
#[derive(Resource, Default)]
struct ChainPhys(Vec<Chain>);

struct Chain {
    sim: ChainSim,
    /// Part-skeleton parent index per joint (matches `joints`).
    parents: Vec<Option<usize>>,
    /// One entity per part joint, parallel to the part skeleton (both shared and own joints).
    joints: Vec<Entity>,
    /// Bone indices the sim drives (hair/collar), written back each frame.
    driven: Vec<usize>,
}

/// Load `<model>.ctc` (if present and enabled) into a [`Chain`] over that model's joint entities.
fn load_chain(model_path: &std::path::Path, model: &Model, joints: &[Entity]) -> Option<Chain> {
    if std::env::var("PHYS").is_ok_and(|v| v == "0") { return None; }
    let ctc_path = model_path.with_extension("ctc");
    let ctc = Ctc::parse(&std::fs::read(&ctc_path).ok()?).map_err(|e| warn!("{}: {e:?}", ctc_path.display())).ok()?;
    let r = build_rig(&model.bones);
    let mut sim = ChainSim::new(&ctc, model, &r.locals);
    if sim.node_count() == 0 || r.parents.len() != joints.len() { return None; }
    // Collision shapes (`.ccl`) beside the same model; COLL=0 disables.
    let ccl_path = model_path.with_extension("ccl");
    if std::env::var("COLL").map_or(true, |v| v != "0") {
        if let Some(ccl) = std::fs::read(&ccl_path).ok().and_then(|b| Ccl::parse(&b).map_err(|e| warn!("{}: {e}", ccl_path.display())).ok()) {
            sim.set_colliders(&ccl, model);
        }
    }
    info!("chain physics: {} drives {} strand(s) / {} node(s), {} collider(s) (PHYS=0 / COLL=0 disable)", ctc_path.display(),
        sim.strand_count(), sim.node_count(), sim.collider_count());
    Some(Chain { driven: sim.driven_indices(), sim, parents: r.parents, joints: joints.to_vec() })
}


/// Marker + pivot for the slow auto-orbit so you can see the mesh in 3D.
#[derive(Component)]
struct Orbit {
    center: Vec3,
    radius: f32,
    /// Fixed camera yaw (radians) from `YAW=<deg>`; `None` = slow auto-orbit.
    yaw: Option<f32>,
}

/// Env-driven camera overrides for reproducible shots: `YAW=<deg>` fixes the orbit angle,
/// `ZOOM=<f>` scales the orbit distance, `LOOK_X`/`LOOK_Y` move the aim point (head ≈ y 165,
/// right wrist ≈ (-70, 148)).
fn env_f32(k: &str) -> Option<f32> {
    std::env::var(k).ok()?.parse().ok()
}

/// `SHOT=<file.png>`: after the scene has settled, save the primary window to `<file.png>` and
/// exit. Combine with `FRAME=<n>` (start paused on frame n), `YAW`, `ZOOM`, `LOOK_Y`, `INPLACE=1`.
fn auto_shot(mut commands: Commands, mut n: Local<u32>, mut exit: EventWriter<AppExit>) {
    let Ok(path) = std::env::var("SHOT") else { return };
    *n += 1;
    if *n == 45 {
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(path));
    } else if *n == 60 {
        exit.write(AppExit::Success);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut inverse_bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    path: Res<ModelPath>,
    lmt_path: Res<LmtPath>,
) {
    let data = std::fs::read(&path.0).unwrap_or_else(|e| panic!("read {}: {e}", path.0));
    let model = Model::parse(&data).expect("parse .mod");

    // Separately packaged parts (head, hands) sharing the body's virtual directory attach to the
    // body skeleton (`build_part_rig`). PARTS=0 disables them. Socketed parts (hands on the wrists)
    // replace the body's rigid per-pose hand meshes, so collect their sockets before filtering.
    let parts: Vec<(std::path::PathBuf, Vec<u8>, Model, PartRig)> = if std::env::var("PARTS").is_ok_and(|v| v == "0") {
        vec![]
    } else {
        sibling_models(std::path::Path::new(&path.0))
            .into_iter()
            .filter_map(|p| {
                let d = std::fs::read(&p).ok()?;
                let m = Model::parse(&d).ok()?;
                let rig = build_part_rig(&m.bones, &model.bones)?;
                Some((p, d, m, rig))
            })
            .collect()
    };
    let sockets: Vec<usize> = parts.iter().filter_map(|(.., r)| r.socket).collect();

    let (meshes_in, skipped) = visible_meshes(&model, &data, &sockets, &[], &[]);

    let bs = model.header.bsphere; // [cx, cy, cz, radius]
    let center = Vec3::new(bs[0], bs[1], bs[2]);
    let radius = if bs[3] > 1e-3 { bs[3] } else { 1.0 };

    // Textures are shared across the body and its parts (one cache), materials are per model.
    let costume = std::env::var("COSTUME").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut image_cache: std::collections::HashMap<(std::path::PathBuf, bool), (Handle<Image>, bool)> = Default::default();
    // Returns (image, has_alpha). BC3 albedo carries a cut-out alpha (hair cards, eyelashes).
    let mut load_image = |p: std::path::PathBuf, normal: bool| -> Option<(Handle<Image>, bool)> {
        if let Some(h) = image_cache.get(&(p.clone(), normal)) {
            return Some(h.clone());
        }
        let t = match Texture::parse(&std::fs::read(&p).ok()?) {
            Ok(t) => t,
            Err(e) => {
                warn!("skip texture {}: {e}", p.display());
                return None;
            }
        };
        let img = if normal && std::env::var("RAW_NM").is_err() { t.to_bevy_normal_image() } else { t.to_bevy_image() };
        let h = (images.add(clamped(img)), matches!(t.format, re6_archive::tex::TexFormat::Bc3 { .. }));
        image_cache.insert((p, normal), h.clone());
        Some(h)
    };
    let slot_materials = model_materials(&model, std::path::Path::new(&path.0), costume, &mut materials, &mut load_image);

    // Every mesh now carries JOINT_INDEX/WEIGHT, so Bevy routes it through the skinned pipeline
    // and needs a `SkinnedMesh` + joint bind group. We build the REAL skeleton: parent-relative
    // local transforms in a joint-entity hierarchy + the matching inverse-bind matrices parsed from
    // the model. Composing the hierarchy reproduces each bone's model-space bind matrix, so the
    // skin matrices collapse to identity and the mesh renders in bind pose (T-pose) — but the rig
    // is now animation-ready: driving any joint's Transform poses its whole subtree.
    let rig = build_rig(&model.bones);
    let joint_count = rig.locals.len().max(1);
    let bindposes = if rig.inverse_bindposes.is_empty() {
        // Rigid/boneless model (e.g. a 1-bone prop with no skeleton parsed): identity fallback.
        inverse_bindposes.add(SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY; joint_count]))
    } else {
        inverse_bindposes.add(SkinnedMeshInverseBindposes::from(rig.inverse_bindposes.clone()))
    };
    // Spawn one entity per joint with its parent-relative local transform, then parent them so
    // Bevy's GlobalTransform propagation rebuilds each bone's model-space bind matrix.
    let joints: Vec<Entity> = if rig.locals.is_empty() {
        (0..joint_count).map(|_| commands.spawn(Transform::IDENTITY).id()).collect()
    } else {
        let ids: Vec<Entity> = rig
            .locals
            .iter()
            .map(|l| commands.spawn(Transform::from_matrix(*l)).id())
            .collect();
        for (i, parent) in rig.parents.iter().enumerate() {
            if let Some(p) = parent {
                commands.entity(ids[*p]).add_child(ids[i]);
            }
        }
        ids
    };

    let count = meshes_in.len();
    spawn_skinned(&mut commands, &mut meshes, meshes_in, &slot_materials, &bindposes, &joints);
    let mut chains = ChainPhys::default();
    chains.0.extend(load_chain(std::path::Path::new(&path.0), &model, &joints));
    info!("spawned {count} primitive mesh(es) ({skipped} LOD/shell/decal/duplicate/socket-replaced skipped) from {}", path.0);

    // Parts: shared bone ids reuse the body joints (so the body animation drives them); part-only
    // bones (face, fingers) become child joints holding their bind local.
    for (part_path, part_data, part, prig) in &parts {
        let mut pj: Vec<Entity> = Vec::with_capacity(prig.joints.len());
        for j in &prig.joints {
            pj.push(match j {
                PartJoint::Body(b) => joints[*b],
                PartJoint::Own { parent, local } => {
                    let e = commands.spawn(Transform::from_matrix(*local)).id();
                    commands.entity(pj[*parent]).add_child(e);
                    e
                }
            });
        }
        let mats = model_materials(part, part_path, costume, &mut materials, &mut load_image);
        let (pm, pskipped) = visible_meshes(part, part_data, &[], &[], &[]);
        let n = pm.len();
        let ibp = inverse_bindposes.add(SkinnedMeshInverseBindposes::from(prig.inverse_bindposes.clone()));
        spawn_skinned(&mut commands, &mut meshes, pm, &mats, &ibp, &pj);
        let own = prig.joints.iter().filter(|j| matches!(j, PartJoint::Own { .. })).count();
        // A non-socket part with its own joints (the head) gets its facial LMT, if packaged.
        if prig.socket.is_none() && own > 0 {
            let joints = prig.joints.iter().zip(&pj).map(|(j, e)| matches!(j, PartJoint::Own { .. }).then_some(*e)).collect();
            if let Some(mut f) = FaceLayer::load(part_path, part_data, joints) {
                f.cursor = env_f32("FRAME").unwrap_or(0.0);
                info!("face: block {} of {} drives {own} joint(s); F = next face clip", f.block, f.lmt.blocks.len());
                commands.insert_resource(FaceAnim(f));
            }
        }
        // Hair/collar jiggle physics from the `.ctc` beside the part model (head: pl0003.ctc).
        if own > 0 {
            chains.0.extend(load_chain(part_path, part, &pj));
        }
        info!(
            "part {}: {n} mesh(es) ({pskipped} skipped), {} shared + {own} own joint(s){}",
            part_path.display(),
            prig.joints.len() - own,
            prig.socket.map_or(String::new(), |s| format!(", socket bone id {}", model.bones[s].id)),
        );
    }

    if !chains.0.is_empty() { commands.insert_resource(chains); }

    let mut header_text = format!("{} — no animation", path.0);
    // Load every bank named on the command line (`.lmt` / `.arc`) once the model has a skeleton.
    // Start bank: $LMT_BANK name substring, else the first. Start clip: $LMT_BLOCK, else the first.
    // No banks on the command line: fall back to the model's own packaged `motsoft` banks beside it
    // (`<pkg>/soft/<x>/motsoft/*.lmt`), so `viewer <model.mod>` animates without extra arguments.
    let default_paths: Vec<String> = re6_archive::face::part_lmts(std::path::Path::new(&path.0))
        .iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let bank_paths = if lmt_path.0.is_empty() { &default_paths } else { &lmt_path.0 };
    let banks = if rig.locals.is_empty() { vec![] } else { load_banks(bank_paths) };
    if !banks.is_empty() {
        info!("{} bank(s): {}", banks.len(), banks.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(" "));
        let bank = std::env::var("LMT_BANK").ok().and_then(|f| banks.iter().position(|b| b.0.contains(&f))).unwrap_or(0);
        let lmt = &banks[bank].1;
        let clips = lmt.clip_starts();
        // $LMT_BLOCK picks a clip by `lmt.blocks` index (either layer of a pair works).
        let pick = std::env::var("LMT_BLOCK").ok().and_then(|s| s.parse::<usize>().ok());
        let clip_pos = pick
            .and_then(|i| clips.iter().position(|&c| c == i || lmt.blocks[c].id == lmt.blocks.get(i).map_or(usize::MAX, |b| b.id & !1)))
            .unwrap_or(0);
        let block = lmt.clip(clips[clip_pos]).unwrap(); // lower+upper body layer pair
        let fps = std::env::var("LMT_FPS").ok().and_then(|s| s.parse().ok()).unwrap_or(60.0); // LMT frames are 1/60 s (see play.rs game_fps)
        let conjugate = std::env::var("CONJ").is_ok();
        info!("controls: Space=play/pause  ←/→=scrub (Shift ±10)  L=loop  ↑/↓ or [/]=clip  B=bank  R=root motion");
        let anim = AnimState {
            joints, bind_locals: rig.locals, parents: rig.parents, banks, bank, clips, clip_pos,
            block, model, root_motion: std::env::var("INPLACE").is_err(), fps, conjugate,
            cursor: env_f32("FRAME").unwrap_or(0.0),
            playing: std::env::var("FRAME").is_err(),
            looping: true,
        };
        info!("{}", anim.describe());
        header_text = anim.describe();
        commands.insert_resource(anim);
    }

    // Camera orbits the model at ~2.5× its radius.
    let cam_dist = radius * 2.5 * env_f32("ZOOM").unwrap_or(1.0);
    let center = Vec3::new(env_f32("LOOK_X").unwrap_or(center.x), env_f32("LOOK_Y").unwrap_or(center.y), center.z);
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(center + Vec3::new(0.0, radius * 0.4, cam_dist))
            .looking_at(center, Vec3::Y),
        Orbit { center, radius: cam_dist, yaw: env_f32("YAW").map(f32::to_radians) },
    ));

    commands.spawn((
        DirectionalLight { illuminance: 10_000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -PI / 4.0, -PI / 4.0, 0.0)),
    ));
    commands.insert_resource(AmbientLight { brightness: 200.0, ..default() });
    commands.spawn((
        Header,
        Text::new(header_text),
        TextFont { font_size: 16.0, ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(8.0), left: Val::Px(8.0), ..default() },
    ));
}

impl AnimState {
    /// Header line: clip position/count, block pair, track split, frames, root-motion mode.
    fn describe(&self) -> String {
        let lower = &self.banks[self.bank].1.blocks[self.clips[self.clip_pos]];
        format!(
            "bank {}/{} {}  clip {}/{}  block {}+{}  {} tracks ({} lower + {} upper)  {} frames @ {}fps  frame {:.0}  [{}]{}{}",
            self.bank + 1,
            self.banks.len(),
            self.banks[self.bank].0,
            self.clip_pos + 1,
            self.clips.len(),
            lower.id,
            lower.id ^ 1,
            self.block.tracks.len(),
            lower.tracks.len(),
            self.block.tracks.len() - lower.tracks.len(),
            self.block.frame_count,
            self.fps,
            self.cursor,
            if self.root_motion { "root motion" } else { "in place" },
            if self.playing { "" } else { "  paused" },
            match (self.looping, self.block.loop_frame) {
                (false, _) => "  no-loop".to_string(),
                (true, lf) if lf >= 0 => format!("  loop@{lf}"),
                (true, _) => "  one-shot (forced loop)".to_string(),
            },
        )
    }

    /// Switch to clip `pos` (wrapping), restarting at frame 0.
    fn select_clip(&mut self, pos: isize) {
        self.clip_pos = pos.rem_euclid(self.clips.len() as isize) as usize;
        self.block = self.banks[self.bank].1.clip(self.clips[self.clip_pos]).unwrap();
        self.cursor = 0.0;
        info!("{}", self.describe());
    }

    /// Switch to bank `pos` (wrapping) and its first clip. Banks without clips are never loaded.
    fn select_bank(&mut self, pos: isize) {
        self.bank = pos.rem_euclid(self.banks.len() as isize) as usize;
        self.clips = self.banks[self.bank].1.clip_starts();
        self.select_clip(0);
    }
}

/// Load every bank named on the command line (`.lmt` or every LMT of a `.arc`, see
/// [`re6_archive::lmt::load_banks`]). Banks that fail to parse or have no clips are skipped with a warning.
fn load_banks(paths: &[String]) -> Vec<(String, Lmt)> {
    let mut out = Vec::new();
    for path in paths {
        match re6_archive::lmt::load_banks(std::path::Path::new(path)) {
            Ok(found) => for (name, r) in found {
                match r {
                    Ok(lmt) if !lmt.clip_starts().is_empty() => out.push((name, lmt)),
                    Ok(_) => warn!("skip bank {name}: no playable clips"),
                    Err(e) => warn!("skip bank {name}: {e}"),
                }
            },
            Err(e) => warn!("skip bank {path}: {e}"),
        }
    }
    out
}

/// Slow turntable so the geometry is legible without input handling.
/// Follows the root-motion `Focus` so a travelling clip stays framed.
fn orbit(time: Res<Time>, focus: Res<Focus>, mut q: Query<(&mut Transform, &Orbit)>) {
    for (mut t, o) in &mut q {
        let a = o.yaw.unwrap_or(time.elapsed_secs() * 0.5);
        let center = o.center + focus.0;
        let lift = if o.yaw.is_some() { 0.1 } else { 0.4 };
        let eye = center + Vec3::new(a.sin() * o.radius, o.radius * lift, a.cos() * o.radius);
        *t = Transform::from_translation(eye).looking_at(center, Vec3::Y);
    }
}

/// Loop the face clip (F = next block) and write the part-only face joints. Paused / scrubbed
/// together with the body: it follows the body's `playing` flag when a body clip is loaded.
fn animate_face(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    face: Option<ResMut<FaceAnim>>,
    body: Option<Res<AnimState>>,
    mut q: Query<&mut Transform>,
) {
    let Some(mut face) = face else { return };
    let f = &mut face.0;
    if keys.just_pressed(KeyCode::KeyF) {
        f.select(f.block + 1);
        info!("face clip: block {} (id {}, {} frames)", f.block, f.lmt.blocks[f.block].id, f.lmt.blocks[f.block].frame_count);
    }
    let dt = if body.as_ref().is_none_or(|b| b.playing) { time.delta_secs() } else { 0.0 };
    for (e, p) in f.tick(dt) {
        if let Ok(mut tr) = q.get_mut(e) {
            *tr = p;
        }
    }
}

/// Step the hair/collar chain physics ([`ChainPhys`]) after body + face posing. The sim works in
/// the part skeleton's local space, so we rebuild each joint's part-local transform from Bevy's
/// propagated `GlobalTransform` (one frame of lag, invisible for a jiggle), advance the Verlet
/// solver, and write the resulting rotations back onto the driven hair joints only. Pauses with
/// the body.
fn animate_chains(
    time: Res<Time>,
    phys: Option<ResMut<ChainPhys>>,
    body: Option<Res<AnimState>>,
    globals: Query<&GlobalTransform>,
    mut locals: Query<&mut Transform>,
) {
    let Some(mut phys) = phys else { return };
    let dt = if body.as_ref().is_none_or(|b| b.playing) { time.delta_secs() } else { 0.0 };
    for Chain { sim, parents, joints, driven } in phys.0.iter_mut() {
        // Rebuild skeleton-local transforms from world transforms (consistent across shared/own joints).
        let mut pose: Vec<Transform> = (0..joints.len()).map(|i| {
            let Ok(gi) = globals.get(joints[i]) else { return Transform::IDENTITY };
            let world = gi.affine();
            let local = match parents[i] {
                Some(p) => globals.get(joints[p]).map(|gp| gp.affine().inverse() * world).unwrap_or(world),
                None => world,
            };
            Transform::from_matrix(Mat4::from(local))
        }).collect();
        sim.step(&mut pose, parents, dt);
        for &i in driven.iter() {
            if let Ok(mut tr) = locals.get_mut(joints[i]) {
                tr.rotation = pose[i].rotation;
            }
        }
    }
}

/// Advance (or scrub) the playback cursor from keyboard input, then pose every joint entity.
/// Controls: Space = play/pause, ←/→ = scrub ±1 frame (hold Shift for ±10), L = loop toggle.
/// Looping honors the block's `loop_frame` ([`AnimBlock::play_time`]). One-shots replay from 0.
fn animate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    anim: Option<ResMut<AnimState>>,
    mut focus: ResMut<Focus>,
    mut q: Query<&mut Transform>,
    mut header: Query<&mut Text, With<Header>>,
) {
    let Some(mut anim) = anim else { return };

    let next = keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::BracketRight]);
    let prev = keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::BracketLeft]);
    if next || prev {
        let pos = anim.clip_pos as isize + if next { 1 } else { -1 };
        anim.select_clip(pos);
    }
    if keys.just_pressed(KeyCode::KeyB) {
        let back = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let pos = anim.bank as isize + if back { -1 } else { 1 };
        anim.select_bank(pos);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        anim.root_motion = !anim.root_motion;
        info!("{}", anim.describe());
    }

    if keys.just_pressed(KeyCode::Space) {
        anim.playing = !anim.playing;
    }
    if keys.just_pressed(KeyCode::KeyL) {
        anim.looping = !anim.looping;
    }
    // Manual scrub pauses playback so the frame holds where you left it.
    let step = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) { 10.0 } else { 1.0 };
    if keys.just_pressed(KeyCode::ArrowRight) {
        anim.cursor += step;
        anim.playing = false;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        anim.cursor -= step;
        anim.playing = false;
    }

    if anim.playing {
        let fps = anim.fps;
        anim.cursor += time.delta_secs() * fps;
    }
    // Wrap into the clip's loop region (`loop_frame`..last key) when looping, else hold the end.
    anim.cursor = anim.block.play_time(anim.cursor, anim.looping);

    let mut poses = pose_at(&anim.block, &anim.model, &anim.bind_locals, &anim.parents, anim.cursor, anim.conjugate);
    // Root motion is applied after pose_at (whose leg IK solves in character space).
    focus.0 = if anim.root_motion {
        let world = root_motion_at(&anim.block, anim.cursor, anim.conjugate);
        apply_root_motion(&mut poses, &anim.parents, world);
        world.translation
    } else {
        Vec3::ZERO
    };
    if let Ok(mut text) = header.single_mut() {
        text.0 = anim.describe();
    }
    for (ent, pose) in anim.joints.iter().zip(poses) {
        if let Ok(mut tr) = q.get_mut(*ent) {
            *tr = pose;
        }
    }
}
