struct Params { haze: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.haze * 0.00035 * uv.y;
    let dx = sin(uv.y * 28.0 + frame.time * 7.0) * k;
    return sample(uv + vec2<f32>(dx, 0.0));
}
