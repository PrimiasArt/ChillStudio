struct Params { spread: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let dx = params.spread * 0.0012;
    let r = sample(uv - vec2<f32>(dx, 0.0)).r;
    let g = sample(uv).g;
    let b = sample(uv + vec2<f32>(dx, 0.0)).b;
    let a = sample(uv).a;
    return vec4<f32>(r, g, b, a);
}
