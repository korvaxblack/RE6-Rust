//! Shared Bevy scene helpers for the runnable examples (`viewer`, `play`): drawable-primitive
//! filtering, `.mrl` → `StandardMaterial` binding, skinned-mesh spawning, texture sampling.
//! Needs the full engine (`viewer` feature: PBR materials).

use bevy::image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};

use crate::assets::ResolvedMaterial;
use crate::model::Model;

/// Geometry signature for dedup: vertex count + exact position bits. RE6's stacked duplicates
/// are byte-identical, so exact bits collapse them without quantization.
fn geom_sig(p: &crate::model::DecodedPrimitive) -> (usize, Vec<u32>) {
    let bits = p.vertices.iter().flat_map(|v| v.position.iter().map(|f| f.to_bits())).collect();
    (p.vertices.len(), bits)
}

/// Per primitive: does the model supply this surface's opposite side itself? True when most of its
/// triangle corners sit on positions also used by triangles wound the other way relative to the
/// vertex normals (anywhere in LOD0). RE6 hair cards are authored this way: Leon `pl0003` slot 8 is
/// the front copy of slots 6/7 (same positions, reversed winding, different quad diagonals); Helena
/// `pl0103` pairs front/back primitives inside each hair slot. Drawn double-sided, both copies cover
/// every pixel: the non-planar quads intersect along the mismatched diagonals and the back-facing
/// copy gets its normal flipped (darker), so the winner alternates per triangle — the blocky
/// "checker". Such primitives must be back-face culled so exactly one copy draws per view.
/// Unpaired cutouts (eyelashes, Helena's two unpaired hair prims) stay double-sided.
pub fn authored_back_faces(model: &Model, prims: &[crate::model::DecodedPrimitive]) -> Vec<bool> {
    use std::collections::HashMap;
    let live = |i: usize| model.primitives[i].in_lod0() && !model.primitives[i].is_shadow_shell();
    // Triangle corners as (position bits, 1 = wound along the vertex normals / 2 = against).
    let corners: Vec<Vec<([u32; 3], u8)>> = prims
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if !live(i) {
                return Vec::new();
            }
            p.indices
                .chunks_exact(3)
                .flat_map(|t| {
                    let v = |k: usize| &p.vertices[t[k] as usize];
                    let (a, b, c) = (Vec3::from(v(0).position), Vec3::from(v(1).position), Vec3::from(v(2).position));
                    let n: Vec3 = (0..3).map(|k| Vec3::from(v(k).normal)).sum();
                    let side = if (b - a).cross(c - a).dot(n) >= 0.0 { 1 } else { 2 };
                    (0..3).map(move |k| (v(k).position.map(f32::to_bits), side))
                })
                .collect()
        })
        .collect();
    let mut sides: HashMap<[u32; 3], u8> = HashMap::new();
    for (q, side) in corners.iter().flatten() {
        *sides.entry(*q).or_default() |= side;
    }
    corners
        .iter()
        .map(|c| !c.is_empty() && c.iter().filter(|(q, _)| sides[q] == 3).count() * 2 >= c.len())
        .collect()
}

/// Force `ClampToEdge` sampling so UVs that touch 0/1 don't wrap and bleed the texture across a
/// quad (Bevy's default is already clamp, but RE6 textures must never repeat — set it explicitly).
/// Also request trilinear filtering so the normal map's mip chain is actually used — nearest mip
/// selection would reintroduce the specular aliasing the mips exist to kill.
pub fn clamped(mut img: Image) -> Image {
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Drawable primitives of a model: LOD0 only, no UV-less shadow shells, no zero-thickness decal
/// planes, no byte-identical duplicates, and nothing rigidly bound to a part `socket` bone (the
/// body's per-pose hand meshes, replaced by the articulated hand parts). Returns (meshes, skipped).
///
/// RE6 stacks coplanar duplicates (byte-identical LOD / material-skin variants) and lays
/// zero-thickness text/decal quads *on* the solid body; both z-fight when drawn.
/// ponytail: planar test = degenerate bbox on any axis; dedup by exact position bits.
/// `hidden_parts` / `hidden_slots` drop primitives by `.mod` part id / material slot. Mercenaries
/// uses them for the campaign-only props the game hides there (see `play.rs` `merc_hide`).
pub fn visible_meshes(
    model: &Model,
    data: &[u8],
    sockets: &[usize],
    hidden_parts: &[u8],
    hidden_slots: &[u16],
) -> (Vec<(u16, Mesh)>, usize) {
    let mut seen = std::collections::HashSet::new();
    let prims = model.decode(data).expect("decode");
    let paired = authored_back_faces(model, &prims);
    let slot_count = model.material_ids.len().max(1) as u16;
    let out: Vec<(u16, Mesh)> = prims
        .into_iter()
        .zip(&paired)
        .map(|(mut p, &back)| {
            if back {
                p.material += slot_count; // the slot's one-sided variant (see `model_materials`)
            }
            p
        })
        .zip(&model.primitives)
        .enumerate()
        .filter(|(i, (p, m))| {
            !hidden_parts.contains(&m.id)
                && !hidden_slots.contains(&(p.material % slot_count))
                && std::env::var("HIDE_PRIM").map_or(true, |v| !v.split(',').any(|x| x.parse() == Ok(*i)))
        })
        .map(|(_, x)| x)
        .filter(|(_, m)| m.in_lod0() && !m.is_shadow_shell() && (!m.is_special_pass() || std::env::var("SPECIAL_PASS").is_ok()))
        // `SHOW_PART=<ids>` keeps those pre-posed hand parts (the game's hand shapes) for comparison.
        .filter(|(p, m)| sockets.is_empty() || !p.rigid_on(sockets) || std::env::var("SHOW_PART").is_ok_and(|v| v.split(',').any(|x| x.parse() == Ok(m.id))))
        .map(|(p, _)| p)
        .filter(|p| !p.is_planar(0.01))
        .filter(|p| seen.insert(geom_sig(p)))
        .map(|p| (p.material, p.to_bevy_mesh()))
        .collect();
    let skipped = model.primitives.len() - out.len();
    (out, skipped)
}

/// One StandardMaterial per `.mod` material slot, bound through the resolved `.mrl` by id hash.
/// Models with no resolvable `.mrl` fall back to sibling `*_BM`/`*_NM` globbing (one material).
/// Returns (material, has_normal_map) per slot.
pub fn model_materials(
    model: &Model,
    path: &std::path::Path,
    costume: u32,
    materials: &mut Assets<StandardMaterial>,
    load_image: &mut dyn FnMut(std::path::PathBuf, bool) -> Option<(Handle<Image>, bool)>,
) -> Vec<Option<(Handle<StandardMaterial>, bool)>> {
    let resolved = ResolvedMaterial::for_model(path, costume);
    let slot_count = model.material_ids.len().max(1);
    let mut out = Vec::with_capacity(slot_count);
    for slot in 0..slot_count {
        let id = model.material_ids.get(slot).copied().unwrap_or(0);
        let (bm, nm, mrl_mat, hair_shift_path, hair_specular_path, env_path) = match &resolved {
            Some(rm) => {
                let mat = rm.material.mat_by_id(id);
                let path_for = |suffix: &str| mat.and_then(|m| rm.material.mat_texture(m, suffix)).and_then(|t| rm.texture_path(t));
                let path_for_slot = |slot| {
                    mat.and_then(|m| rm.material.mat_texture_by_slot(m, slot))
                        .map(|t| rm.texture_path(t))
                };
                // MRL C3 keys 0x347/0x34a are the verified base/normal bindings. Use suffix
                // fallback only when a slot is absent, never when its bound asset is unresolved.
                // `_NUKI` ("cut out") is the albedo-with-alpha map of cutout surfaces (`s0023_NUKI-biniru02`).
                let bm = path_for_slot(0x347)
                    .unwrap_or_else(|| path_for("_BM").or_else(|| path_for("_NUKI")));
                let nm = path_for_slot(0x34a).unwrap_or_else(|| path_for("_NM"));
                let hair_shift = path_for_slot(0x34f).flatten();
                let hair_specular = path_for_slot(crate::mrl::T_SPECULAR_MAP).flatten();
                let env = path_for_slot(crate::mrl::T_ENV_MAP).flatten();
                (bm, nm, mat, hair_shift, hair_specular, env)
            }
            None => {
                let p = path.to_string_lossy();
                (sibling_tex(&p, "_BM"), sibling_tex(&p, "_NM"), None, None, None, None)
            }
        };
        info!(
            "material {} {slot} ({id:08x}): {} | {}",
            path.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default(),
            bm.as_ref().and_then(|p| p.file_name()).map_or("no _BM".into(), |n| n.to_string_lossy()),
            nm.as_ref().and_then(|p| p.file_name()).map_or("no _NM".into(), |n| n.to_string_lossy()),
        );
        // A resolved `.mrl` material with no albedo is not a plain surface (pl0003 `aa7e46ec` binds
        // only the `earLight` render-target-ish map; drawn untextured it paints grey over the face).
        // ponytail: hidden until its shader is understood. (Helena's copy names an `_BM` map, but its
        // only primitive is an `is_special_pass` shell, already dropped by `visible_meshes`.)
        if resolved.is_some() && bm.is_none() {
            out.push(None);
            continue;
        }
        // Debug: `HIDE_MAT=pl0100:0,6` hides material slots of the model with that file stem.
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if std::env::var("HIDE_MAT").is_ok_and(|v| v.split(';').any(|e| e.split_once(':').is_some_and(|(m, s)| m == stem && s.split(',').any(|x| x.parse() == Ok(slot))))) {
            out.push(None);
            continue;
        }
        let base = bm.filter(|_| std::env::var("NO_BM").is_err()).and_then(|p| load_image(p, false));
        let normal_map_texture = nm.filter(|_| std::env::var("NO_NM").is_err()).and_then(|p| load_image(p, true)).map(|(h, _)| h);
        let has_nm = normal_map_texture.is_some();
        let surface = mrl_mat.filter(|_| std::env::var("NO_MRL_PARAMS").is_err()).map(MrlSurface::from_mat).unwrap_or_default();
        let alpha_mode = if surface.additive {
            AlphaMode::Add
        } else if base.as_ref().is_some_and(|(_, a)| *a) {
            AlphaMode::Mask(0.5)
        } else {
            AlphaMode::Opaque
        };
        let two_sided = alpha_mode != AlphaMode::Opaque;
        let base_color_texture = base.map(|(h, _)| h);
        let hair_params = mrl_mat.filter(|_| std::env::var("NO_MRL_PARAMS").is_err()).and_then(crate::shaders::HairParams::from_mat);
        let hair = hair_params.and_then(|p| {
            let shift = hair_shift_path.and_then(|path| load_image(path, false)).map(|(h, _)| h);
            let specular = hair_specular_path.clone().and_then(|path| load_image(path, false)).map(|(h, _)| h);
            match (shift, specular) {
                (Some(shift), Some(specular)) => Some((p, shift, specular)),
                _ => {
                    warn!("hair material {} {slot}: missing native shift/specular map; using standard material", path.display());
                    None
                }
            }
        });
        let handle = materials.add(StandardMaterial {
                base_color: if base_color_texture.is_some() { Color::WHITE } else { Color::srgb(0.8, 0.8, 0.85) },
                base_color_texture,
                normal_map_texture,
                alpha_mode,
                double_sided: two_sided,
                cull_mode: if two_sided { None } else { Some(bevy::render::render_resource::Face::Back) },
                perceptual_roughness: surface.roughness,
                specular_tint: surface.specular_tint,
                ..default()
        });
        if let Some((p, shift, specular)) = &hair {
            crate::shaders::claim_hair(handle.id(), *p, shift.clone(), specular.clone());
        } else if let Some(m) = mrl_mat.filter(|_| std::env::var("NO_MRL_PARAMS").is_err()) {
            // `spec_mask` / `env_map` features: tSpecularMap unless FSpecularDisable, tEnvMap only
            // under FReflectCubeMap (FReflectGlobalCubeMap samples the runtime global cube instead).
            use crate::mrl::*;
            let spec = hair_specular_path.filter(|_| m.feature(F_SPECULAR) != Some(F_SPECULAR_DISABLE)).and_then(|p| load_image(p, false)).map(|(h, _)| h);
            let env = env_path.filter(|_| m.feature(F_REFLECT) == Some(F_REFLECT_CUBE_MAP)).and_then(|p| load_image(p, false)).map(|(h, _)| h);
            let reflective = m.cb(CB_MATERIAL, M_REFLECTIVE_COLOR, 3).map_or(Vec3::ONE, Vec3::from_slice);
            crate::shaders::claim_surface(handle.id(), spec, env, reflective);
        }
        // Hair also needs tangents for the Kajiya strand axis.
        out.push(Some((handle, has_nm || hair.is_some())));
    }
    match &resolved {
        Some(rm) => info!("materials: {} slot(s) via {}", slot_count, rm.path.display()),
        None => info!("materials: no .mrl resolved for {} — sibling texture glob", path.display()),
    }
    // Entries `slot_count + slot`: back-face-culled variants for primitives that carry their own
    // back side (`authored_back_faces`; `visible_meshes` remaps those to this range).
    for slot in 0..slot_count {
        let variant = out[slot].clone().map(|(h, nm)| match materials.get(&h).filter(|m| m.cull_mode.is_none()).cloned() {
            Some(m) => {
                let v = materials.add(StandardMaterial { double_sided: false, cull_mode: Some(bevy::render::render_resource::Face::Back), ..m });
                crate::shaders::copy_claim(h.id(), v.id());
                (v, nm)
            }
            None => (h, nm),
        });
        out.push(variant);
    }
    out
}

/// `.mrl` shader parameters mapped onto `StandardMaterial` (decode: `docs/SHADER_PIPELINE.md`).
/// tSpecularMap / tEnvMap are bound by `shaders::claim_surface` (features `spec_mask`/`env_map`);
/// `FSpecularDisable` zeroes the GGX lobe here. ponytail: dual skin lobe (fShininess2) dropped.
/// Bevy `anisotropy_strength` on hair (Kajiya stand-in) saturates the skinned hair to white at
/// any strength (generated tangents suspect), so hair stays isotropic GGX for now.
/// fFresnelSchlick is 1 (no falloff) on every sampled material, so Bevy's default reflectance stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MrlSurface {
    pub roughness: f32,
    pub specular_tint: Color,
    /// `BSAddAlpha` (eye-cover gloss layers): additive, not an opaque cover.
    pub additive: bool,
}

impl Default for MrlSurface {
    fn default() -> Self {
        Self { roughness: 0.6, specular_tint: Color::WHITE, additive: false }
    }
}

impl MrlSurface {
    pub fn from_mat(m: &crate::mrl::Mat) -> Self {
        use crate::mrl::*;
        let d = Self::default();
        let g1 = |i| m.globals(i, 1).map(|v| v[0]);
        let hair = m.feature(F_BRDF) == Some(F_BRDF_HAIR);
        Self {
            // Blinn-Phong exponent n → GGX α = √(2/(n+2)); Bevy roughness is perceptual (√α).
            roughness: g1(G_SHININESS).filter(|n| *n > 0.0).map_or(d.roughness, |n| (2.0 / (n + 2.0)).sqrt().sqrt().clamp(0.089, 1.0)),
            // Hair: Kajiya's spec colour is fPrimaryColor · fSpecularColor (secondary lobe dropped).
            specular_tint: m
                .globals(G_SPECULAR_COLOR, 3)
                .map(|c| Vec3::from_slice(c))
                .map(|c| if hair { m.globals(G_PRIMARY_COLOR, 3).map_or(c, |p| c * Vec3::from_slice(p)) } else { c })
                .map_or(d.specular_tint, |c| Color::linear_rgb(c.x.min(1.0), c.y.min(1.0), c.z.min(1.0))),
            additive: m.blend_state() == BS_ADD_ALPHA,
        }
        .spec_disabled(m.feature(F_SPECULAR) == Some(F_SPECULAR_DISABLE))
    }

    fn spec_disabled(self, off: bool) -> Self {
        if off { Self { specular_tint: Color::BLACK, ..self } } else { self }
    }
}

/// Spawn skinned mesh entities bound to `joints` / `bindposes`.
pub fn spawn_skinned(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    meshes_in: Vec<(u16, Mesh)>,
    slot_materials: &[Option<(Handle<StandardMaterial>, bool)>],
    bindposes: &Handle<SkinnedMeshInverseBindposes>,
    joints: &[Entity],
) -> Vec<Entity> {
    let mut out = Vec::new();
    for (mat, mut mesh) in meshes_in {
        let Some((material, has_normal_map)) = slot_materials.get(mat as usize).unwrap_or(&slot_materials[0]).clone() else { continue };
        if has_normal_map {
            if let Err(e) = mesh.generate_tangents() {
                warn!("tangent generation failed ({e:?}); normal map may render flat");
            }
        }
        out.push(commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            SkinnedMesh { inverse_bindposes: bindposes.clone(), joints: joints.to_vec() },
            // Bevy culls with the *unskinned* mesh AABB. Wrist-local hand parts sit at the origin in
            // mesh space (and root motion moves everything away from it), so culling would drop them.
            bevy::render::view::NoFrustumCulling,
        )).id());
    }
    out
}

/// Fallback when no `.mrl` resolves: sibling `<stem><suffix>.tex`, else any `*<suffix>.tex` in
/// the model's directory (fonts excluded).
pub fn sibling_tex(model_path: &str, suffix: &str) -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(model_path);
    let dir = p.parent()?;
    let exact = dir.join(format!("{}{suffix}.tex", p.file_stem()?.to_str()?));
    if exact.is_file() {
        return Some(exact);
    }
    std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok().map(|e| e.path())).find(|q| {
        q.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(&format!("{suffix}.tex")) && !n.contains("font"))
    })
}

// --- Stage lighting (`stage_light.rs` → Bevy) ----------------------------------------------------

/// Native linear HDR 1.0 → Bevy luminance under the default camera exposure (EV100 9.7:
/// `1 / (1.2 · 2^9.7)` ≈ 1/1000), so a native color of 1.0 renders a white albedo at ≈1.0.
pub const NATIVE_TO_NITS: f32 = 1000.0;

/// Native lightmap range for an area's `mLightHDR` enum. `FUN_00587840` (light-area update)
/// switches 0/1/2/3 → 8/4/2/1 into render-param `+0x32c` (inverse into `+0x328`).
pub fn lightmap_range(light_hdr: i64) -> f32 {
    match light_hdr {
        0..=3 => (1 << (3 - light_hdr)) as f32,
        _ => 1.0,
    }
}

/// Histogram range (log2 native luminance) for [`native_auto_exposure`].
const AE_RANGE: (f32, f32) = (-12.0, 8.0);

/// Native auto-exposure target as an EV correction for a scene whose mean log2 luminance is
/// `avg`: `log2(mid_gray / compress_range) − clamp(avg, −log2 max_lum, −log2 min_lum)`.
/// (`uToneMapFilter_update` clamps `cur = 1/geomean` to `[min_lum, max_lum]`.)
pub fn native_exposure_ev(tm: &crate::stage_light::ToneMap, avg: f32) -> f32 {
    if tm.kind == 0 {
        return 0.0; // mToneMapType 0: factor fixed at 1
    }
    let (lo, hi) = ae_clamp(tm);
    ae_key(tm) - avg.clamp(lo, hi)
}

fn ae_key(tm: &crate::stage_light::ToneMap) -> f32 {
    (tm.mid_gray / tm.compress_range.max(1e-3)).max(1e-6).log2()
}

fn ae_clamp(tm: &crate::stage_light::ToneMap) -> (f32, f32) {
    let lo = -tm.max_lum.max(1e-6).log2();
    let hi = (-tm.min_lum.max(1e-6).log2()).max(lo + 0.01);
    (lo.max(AE_RANGE.0 + 0.01), hi.min(AE_RANGE.1 - 0.01))
}

/// Bevy `AutoExposure` reproducing the native `mToneMap` eye adaptation. Bevy's target EV is
/// `curve(avg) − avg`, so the curve is `key + avg − clamp(avg)`: flat at `key` inside the clamp,
/// slope 1 outside. Bevy meters the view target, which already carries the camera `Exposure`
/// (≈1/1000 → native units since `NATIVE_TO_NITS` = 1000).
/// ponytail: mAdjustCurve ignored (identity on s1200), whole-screen histogram mean instead of the
/// native 4×4 geomean, adaptation is log-space exponential at 60 fps instead of linear 1/L lerp.
pub fn native_auto_exposure(
    tm: &crate::stage_light::ToneMap,
    curves: &mut Assets<bevy::core_pipeline::auto_exposure::AutoExposureCompensationCurve>,
) -> bevy::core_pipeline::auto_exposure::AutoExposure {
    use bevy::core_pipeline::auto_exposure::{AutoExposure, AutoExposureCompensationCurve};
    use bevy::math::cubic_splines::LinearSpline;
    let ((lo, hi), (r0, r1)) = (ae_clamp(tm), AE_RANGE);
    // Piecewise linear with knees at the clamp bounds, so 4 points are exact. Knots snap to a
    // 1/64 grid: Bevy checks segment continuity with exact float equality (`a + (b−a) == b`).
    let snap = |v: f32| (v * 64.0).round() / 64.0;
    let points = [r0, lo, hi, r1].map(|x| {
        let x = snap(x);
        Vec2::new(x, snap(native_exposure_ev(tm, x) + x))
    });
    let curve = AutoExposureCompensationCurve::from_curve(LinearSpline::new(points))
        .expect("monotonic 4-point exposure curve");
    // Native lerps a fraction k of the gap every frame (60 fps): rate k·60/s = speed/distance.
    const DIST: f32 = 2.0;
    AutoExposure {
        range: r0..=r1,
        filter: 0.0..=1.0,
        speed_brighten: tm.bt_sens * 60.0 * DIST,
        speed_darken: tm.dk_sens * 60.0 * DIST,
        exponential_transition_distance: DIST,
        compensation_curve: curves.add(curve),
        ..default()
    }
}

fn native_color(c: [f32; 3]) -> (Color, f32) {
    let m = c[0].max(c[1]).max(c[2]).max(1e-6);
    (Color::linear_rgb(c[0] / m, c[1] / m, c[2] / m), m)
}

/// Lumens for a Bevy point/spot light whose illuminance at the native `start` radius equals
/// a native diffuse of `scale` (E = π·c·nits; I = E·4π·d²). Beyond `start` Bevy falls off by
/// inverse square windowed to `end`; native fades linearly start→end.
fn native_lumens(scale: f32, start: f32) -> f32 {
    let d = start.max(50.0);
    std::f32::consts::PI * scale * NATIVE_TO_NITS * 4.0 * std::f32::consts::PI * d * d
}

/// Stage lightmap (`_LM`) per material slot (indexed like `Model::material_ids`).
pub fn model_lightmaps(
    model: &Model,
    path: &std::path::Path,
    load_image: &mut dyn FnMut(std::path::PathBuf) -> Option<Handle<Image>>,
) -> Vec<Option<Handle<Image>>> {
    let Some(rm) = ResolvedMaterial::for_model(path, 0) else { return Vec::new() };
    model
        .material_ids
        .iter()
        .map(|&id| {
            let mat = rm.material.mat_by_id(id)?;
            load_image(rm.texture_path(rm.material.mat_texture(mat, "_LM")?)?)
        })
        .collect()
}

/// Spawn lights active at the player position and return that area's fog (put it on the camera).
/// Baked lights are already in the lightmaps, so these skip lightmapped diffuse; ambient comes
/// from the player hemisphere (group 2) and also skips lightmapped meshes.
/// ponytail: uses the startup area only; refresh when the player crosses an area boundary.
pub fn spawn_stage_lights(
    commands: &mut Commands,
    set: &crate::stage_light::StageLighting,
    position: [f32; 3],
) -> Option<DistanceFog> {
    use crate::stage_light::LightKind;
    let v = |a: [f32; 3]| Vec3::from_array(a);
    let area_index = set.area_index_at(position);
    let area_bit = 1u32.checked_shl(area_index as u32).unwrap_or(0);
    let area = set.areas.get(area_index);
    let shadows = std::env::var_os("NO_SHADOWS").is_none();
    let mut ambient = Vec3::ZERO;
    for l in &set.lights {
        if l.area_mask & area_bit == 0 {
            continue;
        }
        let (color, scale) = native_color(l.color);
        match l.kind {
            // Player (2) and set-model (17) hemispheres; enemy (24) is skipped.
            LightKind::Hemisphere { rev_color, .. } if matches!(l.group, 2 | 17) => {
                ambient += (v(l.color) + v(rev_color)) * 0.5;
            }
            LightKind::Directional { dir } => {
                commands.spawn((
                    DirectionalLight {
                        color,
                        illuminance: std::f32::consts::PI * scale * NATIVE_TO_NITS,
                        shadows_enabled: l.shadow && shadows,
                        affects_lightmapped_mesh_diffuse: false,
                        ..default()
                    },
                    Transform::default().looking_to(-v(dir), Vec3::Y),
                ));
            }
            LightKind::Point { pos, start, end } => {
                commands.spawn((
                    PointLight {
                        color,
                        intensity: native_lumens(scale, start),
                        range: end,
                        affects_lightmapped_mesh_diffuse: false,
                        ..default()
                    },
                    Transform::from_translation(v(pos)),
                ));
            }
            LightKind::Spot { pos, dir, start, end, cone, spread, .. } => {
                // ponytail: cone = full angle, spread = penumbra width (degrees) — unverified.
                let outer = (cone * 0.5).clamp(1.0, 89.0).to_radians();
                let inner = ((cone - spread) * 0.5).clamp(0.0, cone * 0.5).to_radians();
                commands.spawn((
                    SpotLight {
                        color,
                        intensity: native_lumens(scale, start),
                        range: end,
                        outer_angle: outer,
                        inner_angle: inner.min(outer),
                        affects_lightmapped_mesh_diffuse: false,
                        ..default()
                    },
                    Transform::from_translation(v(pos)).looking_to(v(dir), Vec3::Y),
                ));
            }
            // Rect/area lights: no Bevy equivalent; approximate as a point at the panel.
            LightKind::Rect { pos, end, .. } => {
                commands.spawn((
                    PointLight {
                        color,
                        intensity: native_lumens(scale, end * 0.25),
                        range: end,
                        affects_lightmapped_mesh_diffuse: false,
                        ..default()
                    },
                    Transform::from_translation(v(pos)),
                ));
            }
            _ => {}
        }
    }
    // ponytail: the area actor light (native: an actor-relative fill, balance −0.65) and SH probes
    // are folded into flat ambient at half strength; replace with a camera-relative fill once decoded.
    if let Some(a) = area.and_then(|a| a.actor_light) {
        ambient += v(a) * 0.5;
    }
    let (amb_color, amb_scale) = native_color(ambient.to_array());
    commands.insert_resource(AmbientLight {
        color: amb_color,
        brightness: amb_scale * NATIVE_TO_NITS,
        affects_lightmapped_meshes: false,
    });
    let fog = area?.fog.as_ref()?;
    let [r, g, b] = fog.color;
    commands.insert_resource(ClearColor(Color::linear_rgb(r, g, b)));
    Some(DistanceFog {
        color: Color::linear_rgba(r, g, b, fog.density.clamp(0.0, 1.0)),
        falloff: FogFalloff::Linear { start: fog.start, end: fog.end },
        ..default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helena_head_hair_card_pairs_are_classified() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extracted_assets/uPl01HeadHelenaUsa/data/chara/pl/pl0100/model/pl0103.mod"
        );
        let Ok(data) = std::fs::read(path) else { return };
        let model = Model::parse(&data).expect("parse Helena head");
        let prims = model.decode(&data).expect("decode Helena head");
        let paired = authored_back_faces(&model, &prims);
        for i in 17..=34 {
            assert!(paired[i], "Helena head primitive {i} is a documented front/back card pair");
        }
        assert!(!paired[16], "unpaired primitive must remain two-sided");
        assert!(!paired[35], "unpaired primitive must remain two-sided");
    }

    /// Mercenaries hides Helena's necklace by material slot and Leon's earpiece by head part id; the
    /// filters must actually drop primitives (a no-op would silently restore both props).
    #[test]
    fn merc_hide_drops_necklace_and_earpiece() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets");
        let body = format!("{root}/uPl01HelenaUsa/data/chara/pl/pl0100/model/pl0100.mod");
        let head = format!("{root}/uPl00HeadLeonUsa/data/chara/pl/pl0000/model/pl0003.mod");
        for (path, parts, slots) in [(&body, &[][..], &[0u16, 6][..]), (&head, &[6u8][..], &[][..])] {
            let Ok(data) = std::fs::read(path) else { return };
            let model = Model::parse(&data).expect("parse");
            let (all, _) = visible_meshes(&model, &data, &[], &[], &[]);
            let (hidden, _) = visible_meshes(&model, &data, &[], parts, slots);
            assert!(hidden.len() < all.len(), "{path}: hide filter dropped nothing");
        }
        // Leon's body slot 2 is the undershirt panel; Helena keeps her body slots 0/6 minus the necklace.
        let Ok(data) = std::fs::read(&body) else { return };
        let model = Model::parse(&data).expect("parse");
        let (all, _) = visible_meshes(&model, &data, &[], &[], &[]);
        let (body_hidden, _) = visible_meshes(&model, &data, &[], &[], &[0, 6]);
        // Only the LOD0 necklace prims that survive the back-face/planar passes are drawn at all.
        assert_eq!(all.len() - body_hidden.len(), 2, "necklace prims drawn from slots 0/6");
    }
}

#[cfg(test)]
mod exposure_tests {
    #[test]
    fn native_exposure_matches_tonemap_filter() {
        let tm = crate::stage_light::ToneMap {
            kind: 1, mid_gray: 0.15, min_lum: 0.1, max_lum: 7.0,
            bt_sens: 0.05, dk_sens: 0.05, compress_range: 1.0,
        };
        let ev = |geomean: f32| 2f32.powf(super::native_exposure_ev(&tm, geomean.log2()));
        assert!((ev(0.5) - 0.15 / 0.5).abs() < 1e-4); // inside clamp: midGray / geomean
        assert!((ev(0.01) - 0.15 * 7.0).abs() < 1e-3); // dark: capped at midGray·max
        assert!((ev(100.0) - 0.15 * 0.1).abs() < 1e-4); // bright: floored at midGray·min
        assert_eq!(super::native_exposure_ev(&crate::stage_light::ToneMap { kind: 0, ..tm }, 3.0), 0.0);
        // Bevy rejects curves whose segments don't meet exactly.
        let mut curves = bevy::prelude::Assets::default();
        for t in [tm.clone(), crate::stage_light::ToneMap { kind: 0, ..tm.clone() }] {
            super::native_auto_exposure(&t, &mut curves);
        }
    }
}
