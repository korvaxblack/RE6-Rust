// Native `uColorCorrectFilter` (docs/SHADER_PIPELINE.md, color_correct_ps.asm), run after
// tonemapping on linear colour. Mods may replace this file
// (manifest `shaders: [{feature: "color_correct", file: ...}]`, docs/PLAYER_MODS.md); keep the
// bindings. Native depth ramp (CBColorCorrectFilter) is not reproduced: weight 1 everywhere.
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct ColorCorrect {
    // Composed mCorrector0..3 matrices; column-vector form of the native row-vector matrix.
    matrix: mat4x4<f32>,
    // xyz = per-channel exponent (mGamma), w = blend toward corrected (native fColorCorrectColor.w).
    gamma: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> cc: ColorCorrect;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let src = textureSample(screen, screen_sampler, in.uv);
    let corrected = (cc.matrix * vec4(src.rgb, 1.0)).rgb;
    let c = max(mix(src.rgb, corrected, cc.gamma.w), vec3(0.0));
    return vec4(pow(c, cc.gamma.xyz), src.a);
}
