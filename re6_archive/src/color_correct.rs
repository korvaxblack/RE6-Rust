//! Native colour correction (`uColorCorrectFilter`) as a post-process pass
//! (`docs/SHADER_PIPELINE.md` → "Colour correction", `docs/shader_dumps/color_correct_ps.asm`).
//!
//! The corrector → matrix → multiply/extrapolate math is native (`stage_light::Corrector`); the
//! stage's `mColorCorrect` supplies the data. This plugin only carries that matrix to the GPU:
//! a per-view uniform + a fullscreen node after tonemapping, so a mod can swap the WGSL
//! (`shaders: [{feature: "color_correct", file: ...}]`) without recompiling.
//!
//! Env: `NO_RE6_COLOR_CORRECT=1` disables the pass (mod `enabled: false` does the same).
//!
//! Not reproduced yet: the native depth ramp (`CBColorCorrectFilter`) — the pass applies to the
//! whole frame.

// See `shaders.rs`: the `ShaderType` derive's generated `check` fn cannot be silenced from the
// struct, only from an enclosing scope.
#![allow(dead_code)]

use bevy::{
    asset::{load_internal_asset, weak_handle},
    core_pipeline::{
        core_3d::graph::{Core3d, Node3d},
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        extract_component::{
            ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
            UniformComponentPlugin,
        },
        render_graph::{NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner},
        render_resource::{
            binding_types::{sampler, texture_2d, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice},
        view::ViewTarget,
        RenderApp,
    },
};

pub const COLOR_CORRECT_SHADER: Handle<Shader> = weak_handle!("2f6b1c94-8d3e-4a7b-9c05-1e8d3f6a2b47");

/// Per-camera colour-correct state; filled from the active stage area (`stage_light::ColorCorrect`).
#[derive(Component, Debug, Clone, Copy, ExtractComponent, ShaderType)]
pub struct ColorCorrectSettings {
    /// Composed correctors in column-vector form (native uses the row-vector transpose).
    pub matrix: Mat4,
    /// xyz = `mGamma` exponents, w = blend toward corrected (native `fColorCorrectColor.w`).
    pub gamma: Vec4,
}

impl ColorCorrectSettings {
    /// `blend` = native `fColorCorrectColor.w`; the XFS `mColorCorrect` node carries no such field,
    /// so the caller picks it (full strength by default).
    pub fn new(cc: &crate::stage_light::ColorCorrect, blend: f32) -> (Self, Vec<i64>) {
        let (m, skipped) = cc.matrix();
        // Native is `out[j] = Σ_i in[i]·M[i][j] + M[3][j]`; WGSL's `mat4x4 · vec` gives
        // `out[j] = Σ_i elem(j,i)·in[i] + elem(j,3)`, so `elem(j,i) = M[i][j]`. A column-major
        // flat array indexes `elem(row,col)` at `col*4+row`, i.e. at `i*4+j` — the native
        // row-major flatten.
        let s = Self {
            matrix: Mat4::from_cols_array(&std::array::from_fn(|k| m[k / 4][k % 4])),
            gamma: Vec4::new(cc.gamma[0], cc.gamma[1], cc.gamma[2], blend),
        };
        (s, skipped)
    }
}

impl Default for ColorCorrectSettings {
    fn default() -> Self {
        Self { matrix: Mat4::IDENTITY, gamma: Vec4::new(1.0, 1.0, 1.0, 1.0) }
    }
}

pub struct Re6ColorCorrectPlugin;

impl Plugin for Re6ColorCorrectPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, COLOR_CORRECT_SHADER, "shaders/re6_color_correct.wgsl", Shader::from_wgsl);
        if !crate::shaders::feature_shader(app, "color_correct", &COLOR_CORRECT_SHADER, "NO_RE6_COLOR_CORRECT") {
            return;
        }
        app.add_plugins((
            ExtractComponentPlugin::<ColorCorrectSettings>::default(),
            UniformComponentPlugin::<ColorCorrectSettings>::default(),
        ));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        render_app
            .add_render_graph_node::<ViewNodeRunner<ColorCorrectNode>>(Core3d, ColorCorrectLabel)
            .add_render_graph_edges(
                Core3d,
                (Node3d::Tonemapping, ColorCorrectLabel, Node3d::EndMainPassPostProcessing),
            );
    }

    fn finish(&self, app: &mut App) {
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        render_app.init_resource::<ColorCorrectPipeline>();
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct ColorCorrectLabel;

#[derive(Default)]
struct ColorCorrectNode;

impl ViewNode for ColorCorrectNode {
    type ViewQuery = (
        &'static ViewTarget,
        &'static ColorCorrectSettings,
        &'static DynamicUniformIndex<ColorCorrectSettings>,
    );

    fn run(
        &self,
        _graph: &mut RenderGraphContext,
        render_context: &mut RenderContext,
        (view_target, _settings, index): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        let pipeline = world.resource::<ColorCorrectPipeline>();
        let Some(id) = pipeline.id(view_target.is_hdr()) else { return Ok(()) };
        let Some(render_pipeline) = world.resource::<PipelineCache>().get_render_pipeline(id) else {
            return Ok(());
        };
        let uniforms = world.resource::<ComponentUniforms<ColorCorrectSettings>>();
        let Some(binding) = uniforms.uniforms().binding() else { return Ok(()) };

        let post = view_target.post_process_write();
        let bind_group = render_context.render_device().create_bind_group(
            "color_correct_bind_group",
            &pipeline.layout,
            &BindGroupEntries::sequential((post.source, &pipeline.sampler, binding.clone())),
        );
        let mut pass = render_context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("color_correct_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post.destination,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_render_pipeline(render_pipeline);
        pass.set_bind_group(0, &bind_group, &[index.index()]);
        pass.draw(0..3, 0..1);
        Ok(())
    }
}

#[derive(Resource)]
struct ColorCorrectPipeline {
    layout: BindGroupLayout,
    sampler: Sampler,
    /// `(Rgba16Float, bevy_default())` — the destination inherits the view's format.
    ids: [Option<CachedRenderPipelineId>; 2],
}

impl ColorCorrectPipeline {
    fn id(&self, hdr: bool) -> Option<CachedRenderPipelineId> {
        self.ids[usize::from(!hdr)]
    }
}

impl FromWorld for ColorCorrectPipeline {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let layout = device.create_bind_group_layout(
            "color_correct_bind_group_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                    uniform_buffer::<ColorCorrectSettings>(true),
                ),
            ),
        );
        let sampler = device.create_sampler(&SamplerDescriptor::default());
        let cache = world.resource_mut::<PipelineCache>();
        let mut ids = [None, None];
        for (k, format) in [ViewTarget::TEXTURE_FORMAT_HDR, TextureFormat::bevy_default()].into_iter().enumerate() {
            ids[k] = Some(cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("color_correct_pipeline".into()),
                layout: vec![layout.clone()],
                vertex: fullscreen_shader_vertex_state(),
                fragment: Some(FragmentState {
                    shader: COLOR_CORRECT_SHADER,
                    shader_defs: vec![],
                    entry_point: "fragment".into(),
                    targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })],
                }),
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                push_constant_ranges: vec![],
                zero_initialize_workgroup_memory: false,
            }));
        }
        Self { layout, sampler, ids }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_match_native_matrix() {
        use crate::stage_light::Corrector;
        // Type 2 at 0.6 = contrast about 0.5; native `out = [r g b 1] · M`.
        let cc = crate::stage_light::ColorCorrect {
            correctors: vec![Corrector { kind: 2, factor: [0.6; 4], factor2: [1.0; 4] }],
            gamma: [1.0; 3],
        };
        let (s, skipped) = ColorCorrectSettings::new(&cc, 1.0);
        assert!(skipped.is_empty());
        let (m, _) = cc.matrix();
        let c = [0.2f32, 0.5, 0.8];
        let native: [f32; 3] = std::array::from_fn(|j| c[0] * m[0][j] + c[1] * m[1][j] + c[2] * m[2][j] + m[3][j]);
        let gpu = s.matrix * Vec4::new(c[0], c[1], c[2], 1.0);
        assert!((0..3).all(|k| (gpu[k] - native[k]).abs() < 1e-5), "{gpu:?} vs {native:?}");
    }
}
