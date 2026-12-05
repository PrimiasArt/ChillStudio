struct Params { mix_amt: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let v = clamp(luma(c.rgb), 0.0, 1.0);
    let cold = mix(vec3<f32>(0.04, 0.02, 0.35), vec3<f32>(0.75, 0.08, 0.55), clamp(v * 2.0, 0.0, 1.0));
    let hot = mix(vec3<f32>(0.95, 0.38, 0.04), vec3<f32>(1.0, 0.96, 0.55), clamp((v - 0.5) * 2.0, 0.0, 1.0));
    let heat = mix(cold, hot, smoothstep(0.35, 0.65, v));
    return vec4<f32>(mix(c.rgb, heat, params.mix_amt * 0.01), c.a);
}
