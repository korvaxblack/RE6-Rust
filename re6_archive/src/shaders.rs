//! Native-shader replicas as Bevy `ExtendedMaterial`s (`docs/PLAYER_MODS.md`, `SHADER_PIPELINE.md`).
//!
//! [`Re6ShadersPlugin`] owns one entry per feature in [`crate::mods::SHADER_FEATURES`]. Each
//! feature: an embedded WGSL (mods can replace it or switch it off via `manifest.json`), a
//! `MaterialExtension` whose uniform is filled from `.mrl` `$Globals`, and a swap system. Spawn code
//! keeps producing plain `StandardMaterial`s; `model_materials` tags the ones a feature claims
//! ([`claim_hair`], [`claim_surface`]) and the swap system re-points those entities to the extended material, so no
//! spawn path has to know which features exist.

// `#[derive(ShaderType)]` expands a `check` fn per field into its own impl; a struct-level
// `#[allow(dead_code)]` cannot reach that expansion, so the module carries the allowance.
#![allow(dead_code)]

use bevy::{
    asset::{load_internal_asset, weak_handle},
    pbr::{ExtendedMaterial, MaterialExtension},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef, ShaderType},
};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;

pub const HAIR_SHADER: Handle<Shader> = weak_handle!("4b8f1d2e-6a3c-4e5f-9b7a-2c1d0e3f4a5b");
pub const SURFACE_SHADER: Handle<Shader> = weak_handle!("7c2e9a41-3d5b-4f6e-8a1c-5b9d2e0f7a36");

/// `FBRDFHair` constants (`$Globals`, `docs/MATERIAL_FORMAT.md` §3). Layout mirrored in `re6_hair.wgsl`.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct HairParams {
    /// fPrimaryColor.rgb, fPrimaryShift
    pub primary: Vec4,
    /// fSecondaryColor.rgb, fSecondaryShift
    pub secondary: Vec4,
    /// fShininess, fPrimaryExpo, fSecondaryExpo, fSpecularColor.r
    pub params: Vec4,
    /// x = 1 → bitangent is the strand axis (`HAIR_BITANGENT=1`; native uses the tangent).
    pub strand: Vec4,
}

impl HairParams {
    /// `Some` for materials whose `FBRDF` feature is `FBRDFHair`.
    pub fn from_mat(m: &crate::mrl::Mat) -> Option<Self> {
        use crate::mrl::*;
        if m.feature(F_BRDF) != Some(F_BRDF_HAIR) {
            return None;
        }
        let g = |i, n: usize| m.globals(i, n).map(|v| v.to_vec()).unwrap_or(vec![0.0; n]);
        let (pc, sc) = (g(G_PRIMARY_COLOR, 3), g(G_SECONDARY_COLOR, 3));
        let shift = g(G_PRIMARY_SHIFT, 2);
        let expo = g(G_PRIMARY_EXPO, 2);
        Some(Self {
            primary: Vec4::new(pc[0], pc[1], pc[2], shift[0]),
            secondary: Vec4::new(sc[0], sc[1], sc[2], shift[1]),
            params: Vec4::new(g(G_SHININESS, 1)[0], expo[0], expo[1], g(G_SPECULAR_COLOR, 1)[0]),
            strand: Vec4::new(std::env::var("HAIR_BITANGENT").is_ok() as u32 as f32, 0.0, 0.0, 0.0),
        })
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct HairExt {
    #[uniform(100)]
    pub hair: HairParams,
    #[texture(101)]
    #[sampler(102)]
    pub shift_map: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    pub specular_map: Handle<Image>,
}

impl MaterialExtension for HairExt {
    fn fragment_shader() -> ShaderRef {
        HAIR_SHADER.into()
    }
}

pub type HairMaterial = ExtendedMaterial<StandardMaterial, HairExt>;

/// `FSpecularMap` + `FReflectCubeMap` on ordinary (non-hair) surfaces — `re6_surface.wgsl`.
/// Native combine (`docs/SHADER_PIPELINE.md` FBRDFHair, shared lighting core):
/// `col = alb·diffL + (env + spec·fSpecularColor) · tSpecularMap.g · F`, `env = cube(R).rgb / cube.a ·
/// fReflectiveColor`. Bevy's GGX lobe stands in for `spec`; the mask scales its reflectance.
#[allow(dead_code)]
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct SurfaceParams {
    /// x = spec mask bound, y = env cube bound (1/0).
    pub flags: Vec4,
    /// fReflectiveColor.rgb, w = native→Bevy luminance scale (`scene::NATIVE_TO_NITS`).
    pub reflective: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SurfaceExt {
    #[uniform(110)]
    pub surface: SurfaceParams,
    #[texture(111)]
    #[sampler(112)]
    pub spec_map: Option<Handle<Image>>,
    #[texture(113, dimension = "cube")]
    #[sampler(114)]
    pub env_map: Option<Handle<Image>>,
}

impl MaterialExtension for SurfaceExt {
    fn fragment_shader() -> ShaderRef {
        SURFACE_SHADER.into()
    }
}

pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, SurfaceExt>;

// ponytail: global hand-off so `model_materials`' signature (5 call sites) stays as is; becomes a
// Resource if materials are ever built inside systems with world access.
static HAIR_CLAIMS: Mutex<Vec<(AssetId<StandardMaterial>, HairExt)>> = Mutex::new(Vec::new());
static SURFACE_CLAIMS: Mutex<Vec<(AssetId<StandardMaterial>, SurfaceExt)>> = Mutex::new(Vec::new());
/// Which surface features the plugin enabled (bit 0 spec_mask, bit 1 env_map); claims are
/// dropped when neither is on, so spawn code never has to check.
static SURFACE_ON: AtomicU8 = AtomicU8::new(0);

/// Mark a `StandardMaterial` as `FBRDFHair`; entities using it are swapped to [`HairMaterial`].
pub fn claim_hair(id: AssetId<StandardMaterial>, p: HairParams, shift: Handle<Image>, specular: Handle<Image>) {
    HAIR_CLAIMS.lock().unwrap().push((id, HairExt { hair: p, shift_map: shift, specular_map: specular }));
}

/// Mark a non-hair material with its `tSpecularMap` / `tEnvMap` (either may be absent). No-op when
/// the features are off or nothing is bound. `reflective` = `CBMaterial.fReflectiveColor`.
pub fn claim_surface(id: AssetId<StandardMaterial>, spec_map: Option<Handle<Image>>, env_map: Option<Handle<Image>>, reflective: Vec3) {
    let on = SURFACE_ON.load(Ordering::Relaxed);
    let spec_map = spec_map.filter(|_| on & 1 != 0);
    let env_map = env_map.filter(|_| on & 2 != 0);
    if spec_map.is_none() && env_map.is_none() {
        return;
    }
    let surface = SurfaceParams {
        flags: Vec4::new(spec_map.is_some() as u8 as f32, env_map.is_some() as u8 as f32, 0.0, 0.0),
        reflective: reflective.extend(crate::scene::NATIVE_TO_NITS),
    };
    SURFACE_CLAIMS.lock().unwrap().push((id, SurfaceExt { surface, spec_map, env_map }));
}

/// The one-sided variant of a claimed material inherits the claim.
pub fn copy_claim(from: AssetId<StandardMaterial>, to: AssetId<StandardMaterial>) {
    fn copy<E: Clone>(c: &Mutex<Vec<(AssetId<StandardMaterial>, E)>>, from: AssetId<StandardMaterial>, to: AssetId<StandardMaterial>) {
        let mut c = c.lock().unwrap();
        if let Some(e) = c.iter().find(|(id, _)| *id == from).map(|(_, e)| e.clone()) {
            c.push((to, e));
        }
    }
    copy(&HAIR_CLAIMS, from, to);
    copy(&SURFACE_CLAIMS, from, to);
}

pub struct Re6ShadersPlugin;

/// Apply the mods' toggle / WGSL override for `feature` to the embedded shader `handle`.
/// `false` = switched off (mod `enabled: false` or env `env_off` set). A bad file keeps the built-in.
pub fn feature_shader(app: &mut App, feature: &str, handle: &Handle<Shader>, env_off: &str) -> bool {
    let entry = crate::mods::registry().and_then(|r| r.shader(feature));
    if entry.is_some_and(|(_, s)| !s.enabled) || std::env::var(env_off).is_ok() {
        info!("re6 shaders: {feature} disabled");
        return false;
    }
    if let Some((m, file)) = entry.and_then(|(m, s)| s.file.as_ref().map(|f| (m, f))) {
        match m.roots.iter().map(|r| r.join(file)).find_map(|p| std::fs::read_to_string(&p).ok().map(|s| (p, s))) {
            Some((p, src)) => {
                info!("re6 shaders: {feature} from mod '{}' ({})", m.manifest.id, p.display());
                app.world_mut().resource_mut::<Assets<Shader>>().insert(handle.id(), Shader::from_wgsl(src, p.to_string_lossy().into_owned()));
            }
            None => warn!("re6 shaders: mod '{}' {feature} shader '{file}' unreadable; using built-in", m.manifest.id),
        }
    }
    true
}

impl Plugin for Re6ShadersPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, HAIR_SHADER, "shaders/re6_hair.wgsl", Shader::from_wgsl);
        load_internal_asset!(app, SURFACE_SHADER, "shaders/re6_surface.wgsl", Shader::from_wgsl);
        if feature_shader(app, "hair", &HAIR_SHADER, "NO_RE6_HAIR") {
            // Hair-card pairs carry their own reverse-wound copy; don't shade both sides of an
            // unpaired card, which produced the remaining checker-like highlight on Helena.
            let hair_base = |b: &StandardMaterial| StandardMaterial {
                specular_tint: Color::BLACK,
                double_sided: false,
                cull_mode: Some(bevy::render::render_resource::Face::Back),
                ..b.clone()
            };
            app.add_plugins(MaterialPlugin::<HairMaterial>::default()).add_systems(PostUpdate, swap(&HAIR_CLAIMS, hair_base));
        }
        // Both features share `re6_surface.wgsl`; a mod overriding either row replaces it.
        let on = feature_shader(app, "spec_mask", &SURFACE_SHADER, "NO_RE6_SPEC_MASK") as u8
            | (feature_shader(app, "env_map", &SURFACE_SHADER, "NO_RE6_ENV_MAP") as u8) << 1;
        SURFACE_ON.store(on, Ordering::Relaxed);
        if on != 0 {
            app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default()).add_systems(PostUpdate, swap(&SURFACE_CLAIMS, StandardMaterial::clone));
        }
    }
}

/// System: re-point entities on a claimed `StandardMaterial` to its `ExtendedMaterial<_, E>`
/// (built once per source material, base adjusted by `base`).
fn swap<E: MaterialExtension + Clone>(
    claims: &'static Mutex<Vec<(AssetId<StandardMaterial>, E)>>,
    base: fn(&StandardMaterial) -> StandardMaterial,
) -> impl FnMut(Commands, Res<Assets<StandardMaterial>>, ResMut<Assets<ExtendedMaterial<StandardMaterial, E>>>, Query<(Entity, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>) {
    let mut params: HashMap<AssetId<StandardMaterial>, E> = HashMap::default();
    let mut cache: HashMap<AssetId<StandardMaterial>, Handle<ExtendedMaterial<StandardMaterial, E>>> = HashMap::default();
    move |mut commands, std_mats, mut ext_mats, q| {
        params.extend(claims.lock().unwrap().drain(..));
        for (e, mat) in &q {
            let id = mat.0.id();
            let Some(ext) = params.get(&id) else { continue };
            let Some(b) = std_mats.get(id) else { continue };
            let h = cache.entry(id).or_insert_with(|| ext_mats.add(ExtendedMaterial { base: base(b), extension: ext.clone() }));
            commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(h.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leon_hair_params_from_mrl() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../extracted_assets/uPlTex0000_0/data/chara/pl/pl0000/model/pl0003_0.mrl");
        let Ok(data) = std::fs::read(p) else { return };
        let mrl = crate::mrl::Material::parse(&data).unwrap();
        let h = HairParams::from_mat(mrl.mat_by_id(0xf63dd994).unwrap()).unwrap();
        let r = |v: Vec4| (v * 1000.0).round() / 1000.0;
        assert_eq!(r(h.primary), Vec4::new(0.36, 0.288, 0.24, -0.1));
        assert_eq!(r(h.secondary), Vec4::new(0.26, 0.236, 0.14, 1.0));
        assert_eq!(r(h.params), Vec4::new(500.0, 0.2, 0.1, 1.0));
    }
}
