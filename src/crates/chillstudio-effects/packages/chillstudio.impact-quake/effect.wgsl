struct Params { power: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.power * 0.0009;
    let dx = sin(frame.time * 28.0) * k;
    let dy = cos(frame.time * 34.0) * k;
    let zoom = 1.0 - params.power * 0.0015;
    return sample(vec2<f32>(0.5) + (uv - vec2<f32>(0.5)) * zoom + vec2<f32>(dx, dy));
}
