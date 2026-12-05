struct Params { wave: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.wave * 0.0004;
    let wx = sin(uv.y * 18.0 + frame.time * 3.2) * k;
    let wy = cos(uv.x * 16.0 + frame.time * 2.7) * k;
    return sample(uv + vec2<f32>(wx, wy));
}
