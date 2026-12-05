struct Params { glow: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let t = texel();
    let gx = luma(sample(uv + vec2<f32>(t.x, 0.0)).rgb) - luma(sample(uv - vec2<f32>(t.x, 0.0)).rgb);
    let gy = luma(sample(uv + vec2<f32>(0.0, t.y)).rgb) - luma(sample(uv - vec2<f32>(0.0, t.y)).rgb);
    let edge = clamp(sqrt(gx * gx + gy * gy) * 8.0, 0.0, 1.5);
    let neon = mix(vec3<f32>(0.0, 0.95, 1.0), vec3<f32>(1.0, 0.15, 0.85), uv.x) * edge;
    let dark = c.rgb * 0.18 + neon;
    return vec4<f32>(mix(c.rgb, dark, params.glow * 0.01), c.a);
}
