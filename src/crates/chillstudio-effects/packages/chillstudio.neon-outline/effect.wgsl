struct Params { glow: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let step_uv = texel() * (1.0 + params.glow * 0.08);
    let a1 = sample(uv + vec2<f32>(step_uv.x, 0.0)).a;
    let a2 = sample(uv - vec2<f32>(step_uv.x, 0.0)).a;
    let a3 = sample(uv + vec2<f32>(0.0, step_uv.y)).a;
    let a4 = sample(uv - vec2<f32>(0.0, step_uv.y)).a;
    let max_a = max(max(a1, a2), max(a3, a4));
    let rim = clamp(max_a - c.a, 0.0, 1.0) * (params.glow * 0.01);
    let neon = mix(vec3<f32>(0.1, 0.9, 1.0), vec3<f32>(1.0, 0.2, 0.8), uv.x);
    let out_a = clamp(c.a + rim, 0.0, 1.0);
    let out_rgb = (c.rgb * c.a + neon * rim) / max(out_a, 0.0001);
    return vec4<f32>(out_rgb, out_a);
}
