struct Params { amount: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let t = clamp(luma(c.rgb), 0.0, 1.0);
    let duo = mix(vec3<f32>(0.08, 0.02, 0.28), vec3<f32>(1.0, 0.72, 0.12), t);
    return vec4<f32>(mix(c.rgb, duo, params.amount * 0.01), c.a);
}
