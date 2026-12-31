//! Per-frame render attachments for temporal / neural post passes (`docs/PLAYER_MODS.md` §7).
//!
//! Gives every `Camera3d` a depth, normal and motion-vector prepass. Bevy writes motion vectors
//! for skinned meshes too: it keeps the previous joint palette. Bevy's own TAA and motion blur
//! then consume these buffers, which is the in-engine check that the velocities are right before
//! any external pass (DLSS-NR layer) uses them.
//!
//! Env:
//! - `TAA=1`: temporal AA. Ghosting on moving limbs means the motion vectors are wrong.
//! - `MOTION_BLUR=<shutter>`: motion blur, e.g. `0.5`. Blur should follow the motion.
//! - `MV_VIEW=<gain>`: draw the motion-vector buffer full-screen, `|uv delta|·gain` in red/green
//!   (default gain 50). A static scene under a static camera must be black.
//! - `NO_PREPASS=1`: turn all of this off (old renderer path).

use bevy::{
    asset::{load_internal_asset, weak_handle},
    core_pipeline::{
        experimental::taa::{TemporalAntiAliasPlugin, TemporalAntiAliasing},
        motion_blur::MotionBlur,
        prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass},
    },
    pbr::NotShadowCaster,
    prelude::*,
    render::{
        render_resource::{AsBindGroup, ShaderRef},
        view::NoFrustumCulling,
    },
};

const MV_VIEW_SHADER: Handle<Shader> = weak_handle!("9d2e7c41-3b5a-4f6e-8a1d-0c4b7e2f5a93");

pub struct Re6FramePlugin;

impl Plugin for Re6FramePlugin {
    fn build(&self, app: &mut App) {
        if std::env::var("NO_PREPASS").is_ok() {
            return;
        }
        load_internal_asset!(app, MV_VIEW_SHADER, "shaders/mv_view.wgsl", Shader::from_wgsl);
        app.add_plugins((
            TemporalAntiAliasPlugin,
            // The overlay only reads the prepass; it must not write into it.
            MaterialPlugin::<MvViewMaterial> { prepass_enabled: false, shadows_enabled: false, ..default() },
        ))
        .add_systems(PostUpdate, attach);
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct MvViewMaterial {
    #[uniform(0)]
    gain: Vec4,
}

impl Material for MvViewMaterial {
    fn fragment_shader() -> ShaderRef {
        MV_VIEW_SHADER.into()
    }
}

fn env_f32(k: &str) -> Option<f32> {
    std::env::var(k).ok().map(|v| v.parse().unwrap_or(1.0))
}

fn attach(
    mut commands: Commands,
    cams: Query<Entity, Added<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<MvViewMaterial>>,
) {
    for cam in &cams {
        // Prepass textures need single-sample targets (MSAA would need MULTISAMPLED_SHADING).
        let mut e = commands.entity(cam);
        e.insert((Msaa::Off, DepthPrepass, MotionVectorPrepass, NormalPrepass));
        if std::env::var("TAA").is_ok_and(|v| v != "0") {
            e.insert(TemporalAntiAliasing::default());
        }
        if let Some(shutter) = env_f32("MOTION_BLUR") {
            e.insert(MotionBlur { shutter_angle: shutter, samples: 4 });
        }
        if let Some(gain) = env_f32("MV_VIEW").map(|g| if g == 1.0 { 50.0 } else { g }) {
            // ponytail: camera-parented quad just past the near plane (5 cm), as in Bevy's
            // shader_prepass example; a fullscreen render-graph node if this view ever ships.
            e.with_child((
                Mesh3d(meshes.add(Rectangle::new(400.0, 400.0))),
                MeshMaterial3d(mats.add(MvViewMaterial { gain: Vec4::splat(gain) })),
                Transform::from_xyz(0.0, 0.0, -6.0),
                NotShadowCaster,
                NoFrustumCulling,
            ));
        }
    }
}
