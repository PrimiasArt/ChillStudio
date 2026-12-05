struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let inv = clamp(1.0 - luma(c.rgb), 0.0, 1.0);
    let xray = vec3<f32>(inv * 0.65, inv * 0.90, inv * 1.10);
    return vec4<f32>(mix(c.rgb, xray, params.amount * 0.01), c.a);
}
