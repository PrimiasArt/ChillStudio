struct Params { ink: f32 }

fn effect(uv: vec2<f32>) -> vec4<f32> {
    let c = sample(uv);
    let t = texel();
    let gx = luma(sample(uv + vec2<f32>(t.x, 0.0)).rgb) - luma(sample(uv - vec2<f32>(t.x, 0.0)).rgb);
    let gy = luma(sample(uv + vec2<f32>(0.0, t.y)).rgb) - luma(sample(uv - vec2<f32>(0.0, t.y)).rgb);
    let edge = clamp(sqrt(gx * gx + gy * gy) * 6.0, 0.0, 1.0);
    let paper = smoothstep(0.18, 0.55, luma(c.rgb)) * (1.0 - edge);
    let k = params.ink * 0.01;
    return vec4<f32>(mix(c.rgb, vec3<f32>(paper), k), c.a);
}
