struct Params { amount: f32 }

fn transition(uv: vec2<f32>, progress: f32) -> vec4<f32> {
    let p = smoothstep(0.0, 1.0, progress);
    let z = params.amount * 0.008;
    let c = vec2<f32>(0.5, 0.5);
    let uv_a = c + (uv - c) * (1.0 + p * z);
    let uv_b = c + (uv - c) * max(0.2, 1.0 - (1.0 - p) * z * 0.6);
    return mix(from_at(uv_a), to_at(uv_b), p);
}
