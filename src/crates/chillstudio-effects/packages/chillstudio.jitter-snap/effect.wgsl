struct Params { jitter: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let t = floor(frame.time * 24.0);
    let jx = (fract(t * 0.37) - 0.5) * params.jitter * 0.0008;
    let jy = (fract(t * 0.61) - 0.5) * params.jitter * 0.0008;
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * 0.94 + vec2<f32>(jx, jy));
}
