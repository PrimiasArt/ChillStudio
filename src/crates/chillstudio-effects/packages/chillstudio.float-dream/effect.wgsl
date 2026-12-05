struct Params { drift: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.drift * 0.0007;
    let off = vec2<f32>(sin(frame.time * 1.5) * k, sin(frame.time * 3.0) * k * 0.6);
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * 0.92 + off);
}
