struct Params { wear: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let k = params.wear * 0.01;
    let shift = k * 0.008;
    let r = sample(uv + vec2<f32>(shift, 0.0)).r;
    let g = sample(uv).g;
    let b = sample(uv - vec2<f32>(shift, 0.0)).b;
    let a = sample(uv).a;
    let scan = 1.0 - (0.5 + 0.5 * sin(uv.y * 16.0)) * 0.14 * k;
    let col = vec3<f32>(r, g, b) * scan + vec3<f32>(0.018, 0.012, 0.025) * k;
    return vec4<f32>(col, a);
}
