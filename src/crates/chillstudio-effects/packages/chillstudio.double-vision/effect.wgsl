struct Params { spread: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let dx = params.spread * 0.0008;
    let a = sample(uv - vec2<f32>(dx, 0.0));
    let b = sample(uv + vec2<f32>(dx, 0.0));
    return mix(a, b, 0.45);
}
