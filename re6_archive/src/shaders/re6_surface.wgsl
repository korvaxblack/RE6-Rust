// RE6 `FSpecularMap` (tSpecularMap.g mask) + `FReflectCubeMap` (tEnvMap) on top of Bevy's
// StandardMaterial lighting. Features `spec_mask` / `env_map` (docs/PLAYER_MODS.md §4); native
// combine from docs/SHADER_PIPELINE.md (FBRDFHair listing, shared lighting core):
//   col = alb*diffL + (env + spec*fSpecularColor) * tSpecularMap.g * occl * F
//   env = texCUBE(tEnvMap, reflect(-E, N)).rgb / a * fReflectiveColor,  F = 1 (fFresnelSchlick = 1)
// Mods may replace this file; keep the `Re6Surface` uniform and bindings 110–114.
#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
}

struct Re6Surface {
    flags: vec4<f32>,      // x: spec mask bound, y: env cube bound
    reflective: vec4<f32>, // fReflectiveColor.rgb, w: native→Bevy luminance (NATIVE_TO_NITS)
}

@group(2) @binding(110) var<uniform> surface: Re6Surface;
@group(2) @binding(111) var spec_map: texture_2d<f32>;
@group(2) @binding(112) var spec_sampler: sampler;
@group(2) @binding(113) var env_map: texture_cube<f32>;
@group(2) @binding(114) var env_sampler: sampler;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

    var mask = 1.0;
    if surface.flags.x > 0.5 {
        mask = textureSample(spec_map, spec_sampler, in.uv).g;
        // Bevy F0 = 0.16·reflectance², so √mask scales the GGX lobe linearly like the native mask.
        pbr_input.material.reflectance *= sqrt(mask);
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    if surface.flags.y > 0.5 {
        // Native samples the world-space reflection vector directly (no Bevy-style z flip).
        let r = reflect(-pbr_input.V, pbr_input.N);
        let c = textureSample(env_map, env_sampler, r);
        let env = c.rgb / max(c.a, 1e-3) * surface.reflective.rgb;
        out.color = vec4(out.color.rgb + env * mask * surface.reflective.w * view.exposure, out.color.a);
    }

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
