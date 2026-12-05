struct Params { height: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let b = abs(sin(frame.time * 9.42477)) * (params.height * 0.0008);
    let p = vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * 0.92 + vec2<f32>(0.0, b);
    return sample(p);
}
