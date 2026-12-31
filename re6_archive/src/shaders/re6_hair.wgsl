// RE6 `FBRDFHair` (dual-lobe Kajiya-Kay) on top of Bevy's StandardMaterial lighting.
// Math: docs/SHADER_PIPELINE.md "FBRDFHair", disassembly docs/shader_dumps/hair_kajiya_ps.asm.
// Mods may replace this file (manifest `shaders: [{feature: "hair", file: ...}]`, docs/PLAYER_MODS.md);
// keep the `Re6Hair` uniform layout.
#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
}

struct Re6Hair {
    primary: vec4<f32>,   // fPrimaryColor.rgb, fPrimaryShift
    secondary: vec4<f32>, // fSecondaryColor.rgb, fSecondaryShift
    params: vec4<f32>,    // fShininess, fPrimaryExpo, fSecondaryExpo, fSpecularColor (scalar)
    strand: vec4<f32>,    // x: 0 = tangent is the strand axis (native), 1 = bitangent
}

@group(2) @binding(100) var<uniform> hair: Re6Hair;
@group(2) @binding(101) var hair_shift_map: texture_2d<f32>;
@group(2) @binding(102) var hair_shift_sampler: sampler;
@group(2) @binding(103) var hair_specular_map: texture_2d<f32>;
@group(2) @binding(104) var hair_specular_sampler: sampler;

fn kajiya(t: vec3<f32>, h: vec3<f32>, e: f32) -> f32 {
    let th = dot(t, h);
    return smoothstep(0.0, 1.0, saturate(th + 1.0)) * pow(max(1.0 - th * th, 0.0), e);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    let n = pbr_input.N;
    let v = pbr_input.V;
#ifdef VERTEX_TANGENTS
    var t = normalize(in.world_tangent.xyz);
    if hair.strand.x > 0.5 {
        t = normalize(cross(in.world_normal, in.world_tangent.xyz) * in.world_tangent.w);
    }
#else
    var t = normalize(cross(n, vec3(0.0, 1.0, 0.0)) + vec3(1e-4));
#endif
    let shift = textureSample(hair_shift_map, hair_shift_sampler, in.uv).g - 0.5;
    let t1 = normalize(t + n * (shift + hair.primary.w));
    let t2 = normalize(t + n * (shift + hair.secondary.w));
    let e1 = hair.params.x * hair.params.y * 0.5;
    let e2 = hair.params.x * hair.params.z * 0.5;
    var spec = vec3(0.0);
    let specular_mask = textureSample(hair_specular_map, hair_specular_sampler, in.uv).g;
    // ponytail: directional lights only; clustered point/spot lights still get Bevy's GGX lobe.
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let light = lights.directional_lights[i];
        let l = light.direction_to_light;
        let h = normalize(l + v);
        let s = kajiya(t1, h, e1) * hair.primary.rgb + kajiya(t2, h, e2) * hair.secondary.rgb;
        spec += s * specular_mask * smoothstep(0.0, 1.0, saturate(dot(n, l))) * light.color.rgb;
    }
    // Native F = lerp(fFresnelSchlick, 1, (1-N.E)^5) with fFresnelSchlick = 1 on every sampled hair mrl.
    out.color = vec4(out.color.rgb + spec * hair.params.w * view.exposure, out.color.a);

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
