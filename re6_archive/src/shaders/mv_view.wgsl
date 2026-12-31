// MV_VIEW debug overlay (src/frame.rs): shows the motion-vector prepass, |uv delta| * gain.
#import bevy_pbr::{forward_io::VertexOutput, prepass_utils}

@group(2) @binding(0) var<uniform> gain: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(sample_index) sample_index: u32) -> @location(0) vec4<f32> {
#ifdef MOTION_VECTOR_PREPASS
    let mv = prepass_utils::prepass_motion_vector(in.position, sample_index);
    return vec4(abs(mv) * gain.x, 0.0, 1.0);
#else
    return vec4(1.0, 0.0, 1.0, 1.0);
#endif
}
