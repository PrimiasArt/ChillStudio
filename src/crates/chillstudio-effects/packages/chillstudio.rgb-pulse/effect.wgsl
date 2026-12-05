struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let beat = 0.4 + 0.6 * abs(sin(frame.time * 6.2831853));
    let off = (params.amount * 0.0008) * beat;
    let r = sample(uv + vec2<f32>(off, 0.0)).r;
    let g = sample(uv).g;
    let b = sample(uv - vec2<f32>(off, 0.0)).b;
    return vec4<f32>(r, g, b, sample(uv).a);
}
