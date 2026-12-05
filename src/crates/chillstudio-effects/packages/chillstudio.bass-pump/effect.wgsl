struct Params { pump: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let beat = pow(0.5 + 0.5 * sin(frame.time * 12.56637), 3.0);
    let scale = 1.0 - beat * (params.pump * 0.0025);
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * scale);
}
